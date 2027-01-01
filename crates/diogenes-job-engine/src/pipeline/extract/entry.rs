//! One entry, end to end: its data into staging, closed, and to its final name, or to
//! whoever has to decide first (0008 §4, "takes an entry end to end").

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::ffi::OsString;
use std::fs::File;
use std::hash::BuildHasher as _;
use std::io;
use std::io::{Read, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use diogenes_archive::{ArchiveError, ArchiveIndexedReader, ArchiveSecrets, JobCancelled};
use diogenes_archive_model::{ArchiveReported, EntryEncryption, EntryPath, EntryRecord, EntryTimestamp};
use diogenes_job_model::{JobAccountCause, JobConflictChoice, JobFileKind, JobRefusedName, JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath};
use diogenes_job_proto::{JobCommitUnit, JobDiagnostic, JobDurability, JobExecutionPlan};

use super::intake::RepeatedName;
use super::lane::{LaneEntry, LanePiece};
use super::names_told::{NameChosenBy, NamesTold};
use super::notes::ExtractionNotes;
use super::own_places::{OwnPlace, OwnPlaces};
use super::places::{ExtractionPlace, ExtractionPlaces};
use super::questions::{AskedAbout, ConflictToDecide, ExtractionQuestions};
use super::typed_name::{NameDecision, refused_by_the_disk};
use super::trouble::{EntryFailure, EntryTrouble, label};
use super::work_list::{ExtractionWork, ExtractionWorkList};
use crate::pipeline::queue::JobQueue;
use crate::pipeline::stage::{JobStage, JobStop};
use crate::destination_root::REPLACING;
use crate::{DestinationAccess, DestinationError, DestinationName, DestinationNamingRules, JobDestinationReplaced, destination_name};

/// What all threads of one extraction share.
#[derive(Debug)]
pub(crate) struct Extraction {
    pub(crate) archive: JobWirePath,
    /// `None`: a `Test` job, which reads everything and writes nothing.
    pub(crate) output: Option<ExtractionOutput>,
    pub(crate) plan: JobExecutionPlan,
    pub(crate) questions: ExtractionQuestions,
    pub(crate) notes: ExtractionNotes,
    pub(crate) names_told: NamesTold,
    /// Second entries of a name, staged before the first may have been committed. Only
    /// where the archive cannot be read in another order.
    pub(crate) repeated: Mutex<Vec<StagedEntry>>,
    /// Where nothing is committed before everything is: what will be.
    staged_for_the_root: StagedForTheRoot,
    given: GivenNames,
    own_places: OwnPlaces,
}

/// Where the files go.
#[derive(Debug)]
pub(crate) struct ExtractionOutput {
    pub(crate) places: Arc<dyn ExtractionPlaces>,
    pub(crate) naming: DestinationNamingRules,
}

#[derive(Debug, Default)]
pub(crate) struct StagedForTheRoot {
    pub(crate) entries: AtomicU64,
    pub(crate) bytes: AtomicU64,
    /// Names there that files and links have.
    pub(crate) files: AtomicU64,
}

/// An entry whose data is wanted.
#[derive(Debug)]
pub(crate) struct EntryToWrite {
    pub(crate) ordinal: u64,
    pub(crate) path: EntryPath,
    /// As the archive says. It is held to it, and nothing is allocated by it.
    pub(crate) size: Option<u64>,
    pub(crate) packed_size: Option<u64>,
    /// As the archive says, for whoever is asked about its name.
    pub(crate) modified: Option<EntryTimestamp>,
    pub(crate) access: DestinationAccess,
    /// Empty if nothing is written.
    pub(crate) name: DestinationName,
    pub(crate) repeated: Option<RepeatedName>,
}

/// An entry's file, complete and closed, that does not have its final name.
#[derive(Debug)]
pub(crate) struct StagedEntry {
    pub(crate) ordinal: u64,
    pub(crate) path: EntryPath,
    pub(crate) bytes: u64,
    pub(crate) modified: Option<EntryTimestamp>,
    /// Below the staging directory; or, if it was written in place, in the destination, and
    /// then nearly always its final name.
    staged: DestinationName,
    /// What it is to be called: the archive's name for it, or the last that somebody typed.
    pub(crate) name: DestinationName,
    /// If that is not the archive's.
    name_chosen_by: NameChosenBy,
    /// The archive's, by which hard links ask for it.
    in_the_archive: DestinationName,
    pub(crate) repeated: Option<RepeatedName>,
}

/// Where an entry came from, so that it can go back there.
#[derive(Debug)]
pub(crate) struct ExtractionTicket {
    pub(crate) work: ExtractionWork,
    /// `None`: it came by once, in a stream, and cannot be had again.
    pub(crate) list: Option<Arc<ExtractionWorkList>>,
}

/// A file that has been written and is still open.
#[derive(Debug)]
pub(crate) struct FileToClose {
    file: File,
    staged: StagedEntry,
    size: Option<u64>,
    ticket: ExtractionTicket,
}

/// The closing threads' queue (0008 §4, "Close pool"), or `None`: close it where it was
/// written.
pub(crate) type Closers = Option<Arc<JobQueue<FileToClose>>>;

/// An entry's data, a piece at a time, wherever it is decoded.
trait EntryData {
    /// `None` after the last.
    fn next(&mut self, stage: &JobStage) -> Result<Option<&[u8]>, ArchiveError>;
}

/// Decoded on this thread.
#[derive(Debug)]
struct DataDecodedHere<'d, R: ?Sized> {
    data: &'d mut R,
    buffer: &'d mut [u8],
}

impl<R: Read + ?Sized> EntryData for DataDecodedHere<'_, R> {
    fn next(&mut self, stage: &JobStage) -> Result<Option<&[u8]>, ArchiveError> {
        let len = fill(self.data, self.buffer, stage)?;
        Ok((len > 0).then(|| &self.buffer[..len]))
    }
}

/// Decoded on another.
#[derive(Debug)]
struct DataFromLane<'l> {
    pieces: &'l JobQueue<LanePiece>,
    current: Option<super::lane::PooledChunk>,
    has_ended: bool,
}

impl EntryData for DataFromLane<'_> {
    fn next(&mut self, stage: &JobStage) -> Result<Option<&[u8]>, ArchiveError> {
        // Back to the pool first, or a lane of one chunk would wait for itself.
        self.current = None;
        if self.has_ended {
            return Ok(None);
        }
        match self.pieces.pop(stage)? {
            Some(LanePiece::Chunk(chunk)) => Ok(Some(self.current.insert(chunk).data())),
            Some(LanePiece::LastChunk(chunk)) => {
                self.has_ended = true;
                Ok(Some(self.current.insert(chunk).data()))
            }
            Some(LanePiece::End) => Ok(None),
            Some(LanePiece::Failed(error)) => Err(error),
            None => Err(ArchiveError::Cancelled),
        }
    }
}

/// Reads until `buffer` is full or the data ends, so that small reads of a decoder's do
/// not become small writes. If it is not full, the data has ended, and was found sound.
pub(crate) fn fill<R: Read + ?Sized>(data: &mut R, buffer: &mut [u8], stage: &JobStage) -> Result<usize, ArchiveError> {
    let mut len = 0;
    while len < buffer.len() {
        stage.cx.checkpoint()?;
        match data.read(&mut buffer[len..]) {
            Ok(0) => break,
            Ok(count) => len += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(ArchiveError::from_read_error(error)),
        }
    }
    Ok(len)
}

/// How writing an entry's data ended, if nothing went wrong.
#[derive(Debug)]
enum Written {
    /// Nothing was made: this was a test.
    Tested,
    Staged(File, Box<StagedEntry>),
    /// The name is taken where the file would have been written at once, so somebody
    /// has to decide before there is a file.
    NameTaken { name: DestinationName, refused: Option<JobRefusedName> },
    /// It is taken, and somebody has decided for that.
    Skipped,
}

/// What making a file under its final name came to.
#[derive(Debug)]
enum Made {
    /// Where it was made, and what it is to be called.
    File { file: File, staged: DestinationName, name: DestinationName, chosen_by: NameChosenBy },
    Nothing(Written),
}

impl Extraction {
    pub(crate) fn new(archive: JobWirePath, output: Option<ExtractionOutput>, plan: JobExecutionPlan, questions: ExtractionQuestions, notes: ExtractionNotes) -> Self {
        let naming = output.as_ref().map_or(DestinationNamingRules::UNIX, |output| output.naming);
        let (names_told, own_places) = (NamesTold::new(naming), OwnPlaces::new(&naming));
        Self { archive, output, plan, questions, notes, names_told, repeated: Mutex::default(), staged_for_the_root: Default::default(), given: GivenNames::default(), own_places }
    }

    fn output(&self) -> &ExtractionOutput {
        self.output.as_ref().expect("only an extraction has files to place")
    }

    pub(crate) fn naming(&self) -> &DestinationNamingRules {
        &self.output().naming
    }

    pub(crate) fn places(&self) -> &dyn ExtractionPlaces {
        &*self.output().places
    }

    /// Where a finished entry goes from staging. If the whole tree is committed at
    /// once, its place until then is in the tree.
    pub(crate) fn final_place(&self) -> ExtractionPlace {
        match self.plan.commit {
            JobCommitUnit::StagedRoot => ExtractionPlace::Staging,
            _ => ExtractionPlace::Destination,
        }
    }

    pub(crate) fn writes_in_place(&self) -> bool {
        self.plan.commit == JobCommitUnit::InPlaceBestEffort
    }

    // ---- one entry of an archive with an index ------------------------------------

    /// What is on `list`, until all of it is done: a fan-out worker's whole life, and all that
    /// is read with `reader`.
    pub(crate) fn work_through(self: &Arc<Self>, list: &Arc<ExtractionWorkList>, reader: &mut dyn ArchiveIndexedReader, closers: &Closers, stage: &JobStage) -> Result<(), JobStop> {
        let ended = self.receive_each(list, reader, closers, stage);
        stage.ledger().own_headers_met(reader.own_headers_met());
        ended
    }

    fn receive_each(self: &Arc<Self>, list: &Arc<ExtractionWorkList>, reader: &mut dyn ArchiveIndexedReader, closers: &Closers, stage: &JobStage) -> Result<(), JobStop> {
        let mut buffer = Vec::new();
        while let Some(work) = list.take(stage)? {
            self.questions.wait_for_room(stage)?;
            if buffer.is_empty() {
                buffer.resize(self.plan.chunk as usize, 0);
            }
            let ticket = ExtractionTicket { work, list: Some(list.clone()) };
            self.open_and(ticket, reader, stage, |entry, ticket, data| {
                let mut data = DataDecodedHere { data, buffer: &mut buffer };
                self.receive(entry, ticket, &mut data, closers, stage)
            })?;
        }
        Ok(())
    }

    /// The same for the lane's decoder: what is on `list` goes to the lane's writer.
    pub(crate) fn feed_through(self: &Arc<Self>, list: &Arc<ExtractionWorkList>, reader: &mut dyn ArchiveIndexedReader, lane: &super::lane::ExtractionLane, stage: &JobStage) -> Result<(), JobStop> {
        let ended = self.feed_each(list, reader, lane, stage);
        stage.ledger().own_headers_met(reader.own_headers_met());
        ended
    }

    fn feed_each(self: &Arc<Self>, list: &Arc<ExtractionWorkList>, reader: &mut dyn ArchiveIndexedReader, lane: &super::lane::ExtractionLane, stage: &JobStage) -> Result<(), JobStop> {
        while let Some(work) = list.take(stage)? {
            self.questions.wait_for_room(stage)?;
            let ticket = ExtractionTicket { work, list: Some(list.clone()) };
            self.open_and(ticket, reader, stage, |entry, ticket, data| Ok(lane.feed(entry, ticket, data, stage)?))?;
        }
        Ok(())
    }

    /// Finds the entry `ticket` is for and opens its data for `then`, unless it is
    /// locked, cannot be read, or would only be skipped.
    fn open_and(
        &self,
        ticket: ExtractionTicket,
        reader: &mut dyn ArchiveIndexedReader,
        stage: &JobStage,
        then: impl FnOnce(EntryToWrite, ExtractionTicket, &mut dyn Read) -> Result<(), JobStop>,
    ) -> Result<(), JobStop> {
        let record = match reader.record(&ticket.work.entry) {
            Ok(record) => record,
            Err(error) => {
                let nameless = nameless(ticket.work.entry.ordinal);
                let trouble = EntryTrouble::of_archive(error, &nameless, &self.archive);
                return self.not_done(trouble, &nameless, reported(ticket.work.entry.check.size), ticket, 0, stage);
            }
        };
        let entry = match self.entry_to_write(&record, ticket.work.repeated) {
            Ok(entry) => entry,
            Err(failure) => return self.not_done(EntryTrouble::Failed(failure), &record.metadata.path, None, ticket, 0, stage),
        };
        stage.ledger().working_on(|| label(&entry.path));
        // Not if somebody has decided about this one, whatever holds for all since.
        if ticket.work.decided.is_none() && self.is_only_skipped(&entry, stage)? {
            self.skip(&entry.path, &entry.name, entry.size, stage);
            ticket.end();
            return Ok(());
        }

        let (secrets, known_then) = self.secrets_for(&record, &ticket.work, reader);
        match reader.open_entry(&ticket.work.entry, &secrets) {
            Ok(mut data) => then(entry, ticket, &mut *data),
            Err(error) => {
                let trouble = EntryTrouble::of_archive(error, &entry.path, &self.archive);
                let ticket = ExtractionTicket { work: ExtractionWork { known_then, ..ticket.work }, list: ticket.list };
                self.not_done(trouble, &entry.path, entry.size, ticket, 0, stage)
            }
        }
    }

    /// What `record` is to be called was decided when the entries were gathered; it is
    /// a function of the record, so it is not kept but asked for again.
    pub(crate) fn entry_to_write(&self, record: &EntryRecord, repeated: Option<RepeatedName>) -> Result<EntryToWrite, EntryFailure> {
        let path = record.metadata.path.clone();
        let name = match &self.output {
            Some(output) => destination_name(&path, &output.naming).map_err(|refusal| EntryFailure::refused_name(&path, refusal))?,
            None => DestinationName { components: Vec::new(), changes: Vec::new() },
        };
        let (size, packed_size, modified) = (reported(record.metadata.size), reported(record.metadata.packed_size), reported(record.metadata.modified));
        Ok(EntryToWrite { ordinal: record.ordinal, path, size, packed_size, modified, access: DestinationAccess::listed(&record.metadata), name, repeated })
    }

    /// The password to try, of those that somebody gave, and how many there were.
    fn secrets_for(&self, record: &EntryRecord, work: &ExtractionWork, reader: &mut dyn ArchiveIndexedReader) -> (ArchiveSecrets, u32) {
        let (passwords, known_then) = self.questions.known_secrets();
        if work.password != ArchiveSecrets::NotAsked {
            return (work.password.clone(), known_then);
        }
        let is_open = record.metadata.encryption == ArchiveReported::Reported(EntryEncryption::Unencrypted);
        let secrets = match &passwords[..] {
            _ if is_open => ArchiveSecrets::NotAsked,
            [only] => only.clone(),
            // Each once more than is needed for the one that fits, since what it opens
            // cannot be kept while others are tried.
            several => several.iter().find(|secrets| reader.open_entry(&work.entry, secrets).is_ok()).unwrap_or(&several[0]).clone(),
        };
        (secrets, known_then)
    }

    // ---- its data -------------------------------------------------------------------

    /// A lane's writer: whole entries, one after another.
    pub(crate) fn write_from(&self, lane: &super::lane::ExtractionLane, closers: &Closers, stage: &JobStage) -> Result<(), JobStop> {
        while let Some(LaneEntry { entry, ticket, data }) = lane.next(stage)? {
            stage.ledger().working_on(|| label(&entry.path));
            let received = self.receive(entry, ticket, &mut DataFromLane { pieces: &data, current: None, has_ended: false }, closers, stage);
            // If it was given up, the decoder need not go on with it.
            data.close();
            while data.try_pop().is_some() {}
            received?;
            lane.done();
        }
        Ok(())
    }

    /// For the decoder of a stream that has no writers: a test.
    pub(crate) fn receive_here(&self, entry: EntryToWrite, ticket: ExtractionTicket, data: &mut dyn Read, buffer: &mut [u8], stage: &JobStage) -> Result<(), JobStop> {
        self.receive(entry, ticket, &mut DataDecodedHere { data, buffer }, &None, stage)
    }

    /// Writes an entry's data, and sees the entry to its end or to whoever has it next.
    fn receive(&self, entry: EntryToWrite, mut ticket: ExtractionTicket, data: &mut dyn EntryData, closers: &Closers, stage: &JobStage) -> Result<(), JobStop> {
        let mut written = 0;
        loop {
            return match self.write(&entry, &ticket.work, data, &mut written, stage) {
                Ok(Written::Tested) => {
                    stage.cx.add_entry();
                    ticket.end();
                    Ok(())
                }
                Ok(Written::Staged(file, staged)) => {
                    let to_close = FileToClose { file, staged: *staged, size: entry.size, ticket };
                    match closers {
                        Some(closers) => closers.push(to_close, stage).map_err(|_| JobStop::Cancelled),
                        None => self.close_and_settle(to_close, stage),
                    }
                }
                Ok(Written::Skipped) => {
                    self.skip(&entry.path, &entry.name, entry.size, stage);
                    ticket.end();
                    Ok(())
                }
                Ok(Written::NameTaken { name, refused }) => match &ticket.list {
                    Some(list) => {
                        list.set_aside();
                        ticket.work.asked_about = Some(Box::new(name.clone()));
                        self.questions.decide(ConflictToDecide::BeforeWriting { path: entry.path, name, size: entry.size, modified: entry.modified, refused, ticket });
                        Ok(())
                    }
                    // It comes by once, in a stream, and there is no staging to keep it
                    // in. So the stream waits, with none of the entry read yet.
                    None => {
                        let about = AskedAbout { path: &entry.path, name: &name, kind: JobFileKind::File, size: entry.size, modified: entry.modified, staged: None };
                        ticket.work.decided = Some(self.questions.ask_at_once(self, about, refused, stage)?);
                        ticket.work.asked_about = Some(Box::new(name));
                        continue;
                    }
                },
                Err(trouble) => self.not_done(trouble, &entry.path, entry.size, ticket, written, stage),
            };
        }
    }

    /// `written` counts also if this fails.
    fn write(&self, entry: &EntryToWrite, work: &ExtractionWork, data: &mut dyn EntryData, written: &mut u64, stage: &JobStage) -> Result<Written, EntryTrouble> {
        let Some(output) = &self.output else {
            while let Some(piece) = data.next(stage).map_err(|error| self.reading_failed(error, entry))? {
                self.check_there_may_be_more(entry, *written, piece.len())?;
                count(piece.len(), written, stage);
            }
            self.check_length(entry, *written)?;
            return Ok(Written::Tested);
        };

        let place = if self.writes_in_place() { ExtractionPlace::Destination } else { ExtractionPlace::Staging };
        let made = if self.writes_in_place() { self.make_file_in_place(output, entry, work, stage)? } else { self.make_staged_file(output, entry, stage)? };
        let (mut file, staged, name, name_chosen_by) = match made {
            Made::File { file, staged, name, chosen_by } => (file, staged, name, chosen_by),
            Made::Nothing(why) => return Ok(why),
        };
        let filled = (|| {
            let site = JobSyscallSite { call: JobSyscall::Write, path: wire(&output.places.path(place, &staged)) };
            reserve(&file, entry, &site, stage).map_err(|error| EntryTrouble::of_archive(error, &entry.path, &self.archive))?;
            while let Some(piece) = data.next(stage).map_err(|error| self.reading_failed(error, entry))? {
                self.check_there_may_be_more(entry, *written, piece.len())?;
                write_all(&mut file, piece, &site, stage).map_err(|error| EntryTrouble::of_archive(error, &entry.path, &self.archive))?;
                count(piece.len(), written, stage);
            }
            self.check_length(entry, *written)
        })();
        if let Err(trouble) = filled {
            // Before it is removed: Windows would not.
            drop(file);
            self.discard(&entry.path, place, &staged, stage);
            return Err(trouble);
        }

        let staged = StagedEntry {
            ordinal: entry.ordinal,
            path: entry.path.clone(),
            bytes: *written,
            modified: entry.modified,
            name,
            name_chosen_by,
            in_the_archive: entry.name.clone(),
            staged,
            repeated: entry.repeated,
        };
        Ok(Written::Staged(file, Box::new(staged)))
    }

    /// What the archive says an entry's size is, is what the person was shown and what
    /// room was made for. One that goes on beyond it is a lie at best, and at worst a
    /// file of a few bytes that fills the disk.
    fn check_there_may_be_more(&self, entry: &EntryToWrite, written: u64, more: usize) -> Result<(), EntryTrouble> {
        match entry.size {
            Some(size) if written.saturating_add(more as u64) > size => Err(self.wrong_length(entry)),
            _ => Ok(()),
        }
    }

    fn check_length(&self, entry: &EntryToWrite, written: u64) -> Result<(), EntryTrouble> {
        match entry.size {
            Some(size) if written != size => Err(self.wrong_length(entry)),
            _ => Ok(()),
        }
    }

    fn wrong_length(&self, entry: &EntryToWrite) -> EntryTrouble {
        let what = format!("“{}” does not unpack to the size it is listed with", entry.path.decoded);
        EntryTrouble::of_archive(ArchiveError::Damaged { what }, &entry.path, &self.archive)
    }

    fn reading_failed(&self, error: ArchiveError, entry: &EntryToWrite) -> EntryTrouble {
        EntryTrouble::of_archive(error, &entry.path, &self.archive)
    }

    /// The new file, in staging.
    fn make_staged_file(&self, output: &ExtractionOutput, entry: &EntryToWrite, stage: &JobStage) -> Result<Made, EntryTrouble> {
        let create = |name: DestinationName| output.places.create_file(ExtractionPlace::Staging, &name, entry.access, &stage.cx).map(|file| (file, name));
        let made = match entry.repeated {
            Some(_) => create(aside(entry.ordinal, &entry.name)),
            None => create(entry.name.clone()).or_else(|error| match error {
                // The file system takes for one name what the rules took for two.
                DestinationError::Taken { .. } => create(aside(entry.ordinal, &entry.name)),
                error => Err(error),
            }),
        };
        let made = made.map(|(file, staged)| Made::File { file, staged, name: entry.name.clone(), chosen_by: NameChosenBy::TheCaller });
        made.map_err(|error| EntryTrouble::of_destination(error, &entry.path, &self.archive))
    }

    /// The new file, where there is no staging: under its final name, unless that is another's
    /// who is to be replaced. That one stays until this is complete, or an entry that turns out
    /// to be damaged would have cost the person both.
    fn make_file_in_place(&self, output: &ExtractionOutput, entry: &EntryToWrite, work: &ExtractionWork, stage: &JobStage) -> Result<Made, EntryTrouble> {
        let place = ExtractionPlace::Destination;
        let create = |name: &DestinationName| output.places.create_file(place, name, entry.access, &stage.cx);
        let asked_about = work.asked_about.as_deref().unwrap_or(&entry.name);
        let (name, choice, is_typed) = match &work.decided {
            Some(NameDecision::Under(typed)) => (typed, None, true),
            Some(NameDecision::Choice(choice)) => (asked_about, Some(*choice), false),
            Some(NameDecision::WhateverIsFree) => (asked_about, Some(JobConflictChoice::KeepBoth), false),
            None => (asked_about, None, false),
        };
        let chosen_by = NameChosenBy::TheCaller;
        // Of a number that nobody asked for.
        let numbered_by = if matches!(work.decided, Some(NameDecision::WhateverIsFree)) { NameChosenBy::TheJob } else { chosen_by };
        let made = match create(name) {
            Ok(file) => Ok(Made::File { file, staged: name.clone(), name: name.clone(), chosen_by }),
            Err(DestinationError::Taken { .. }) => match choice.or(self.questions.standing_choice()) {
                None => return Ok(Made::Nothing(Written::NameTaken { name: name.clone(), refused: None })),
                Some(JobConflictChoice::Skip) => return Ok(Made::Nothing(Written::Skipped)),
                Some(JobConflictChoice::Overwrite) => self.beside(name, entry.ordinal, create).map(|(file, staged)| Made::File { file, staged, name: name.clone(), chosen_by }),
                Some(JobConflictChoice::KeepBoth) => self.under_a_free_name(place, name, create).map(|(file, name)| Made::File { file, staged: name.clone(), name, chosen_by: numbered_by }),
            },
            // The name that was asked about is taken as before.
            Err(DestinationError::NoSuchName { .. }) if is_typed => {
                return Ok(Made::Nothing(Written::NameTaken { name: asked_about.clone(), refused: Some(refused_by_the_disk(name)) }));
            }
            Err(error) => Err(error),
        };
        made.map_err(|error| EntryTrouble::of_destination(error, &entry.path, &self.archive))
    }

    // ---- its file ---------------------------------------------------------------------

    /// A closing thread's whole life.
    pub(crate) fn close_all(&self, closers: &JobQueue<FileToClose>, stage: &JobStage) -> Result<(), JobStop> {
        while let Some(file) = closers.pop(stage)? {
            self.close_and_settle(file, stage)?;
        }
        Ok(())
    }

    fn close_and_settle(&self, to_close: FileToClose, stage: &JobStage) -> Result<(), JobStop> {
        let FileToClose { file, staged, size, ticket } = to_close;
        let place = if self.writes_in_place() { ExtractionPlace::Destination } else { ExtractionPlace::Staging };
        let path = wire(&self.places().path(place, &staged.staged));
        if let Err(error) = close(file, self.plan.durability, &path, stage) {
            self.discard(&staged.path, place, &staged.staged, stage);
            let trouble = EntryTrouble::of_archive(error, &staged.path, &self.archive);
            return self.not_done(trouble, &staged.path, size, ticket, staged.bytes, stage);
        }
        // Roadmap package M6.G's appliers work on it here: complete, closed, and nobody
        // else's to see yet (0007 D6).

        if staged.repeated.is_some() && ticket.list.is_none() && !self.writes_in_place() {
            self.repeated.lock().unwrap_or_else(PoisonError::into_inner).push(staged);
            ticket.end();
            return Ok(());
        }
        let (path, bytes) = (staged.path.clone(), staged.bytes);
        match self.settle(staged, stage) {
            Ok(()) => {
                ticket.end();
                Ok(())
            }
            Err(trouble) => self.not_done(trouble, &path, size, ticket, bytes, stage),
        }
    }

    /// Gives a staged entry its final name if that is free, and otherwise does what was
    /// decided, or hands it to be decided. It has left the caller's hands either way.
    pub(crate) fn settle(&self, staged: StagedEntry, stage: &JobStage) -> Result<(), EntryTrouble> {
        let mut replaced = JobDestinationReplaced::Nothing;
        if self.writes_in_place() && staged.staged != staged.name {
            // Somebody has decided already.
            replaced = match self.places().replace_from_beside(&staged.staged, &staged.name, &stage.cx) {
                Ok(replaced) => replaced,
                Err(error) => {
                    self.discard_unmoved(&staged.path, ExtractionPlace::Destination, &staged.staged, stage);
                    return Err(EntryTrouble::of_destination(error, &staged.path, &self.archive));
                }
            }
        }
        if self.writes_in_place() || (self.final_place() == ExtractionPlace::Staging && staged.staged == staged.name) {
            self.has_its_place(&staged, &staged.name, replaced, stage);
            return Ok(());
        }
        match self.places().commit(&staged.staged, self.final_place(), &staged.name, &stage.cx) {
            Ok(()) => {
                self.has_its_place(&staged, &staged.name, JobDestinationReplaced::Nothing, stage);
                Ok(())
            }
            Err(DestinationError::Taken { .. }) => match self.questions.standing_choice() {
                Some(choice) => self.settle_as(choice, staged, stage),
                None => {
                    self.questions.decide(ConflictToDecide::Staged(staged));
                    Ok(())
                }
            },
            Err(error) => {
                self.discard_unmoved(&staged.path, ExtractionPlace::Staging, &staged.staged, stage);
                Err(EntryTrouble::of_destination(error, &staged.path, &self.archive))
            }
        }
    }

    /// What had its name is gone. If the name is taken again by now, somebody is fighting
    /// over it, and the person is not asked in turns: it gets another.
    pub(crate) fn settle_or_number(&self, staged: StagedEntry, stage: &JobStage) -> Result<(), EntryTrouble> {
        match self.places().commit(&staged.staged, self.final_place(), &staged.name, &stage.cx) {
            Ok(()) => {
                self.has_its_place(&staged, &staged.name, JobDestinationReplaced::Nothing, stage);
                Ok(())
            }
            Err(_) => self.settle_as(JobConflictChoice::KeepBoth, StagedEntry { name_chosen_by: NameChosenBy::TheJob, ..staged }, stage),
        }
    }

    /// Under a name that somebody typed. Gives the entry back if that cannot be, to be asked
    /// about again: about the typed name if that is taken, and otherwise about the same as before,
    /// with the reason why there can be no such file (0028 items 6.2, 6.4).
    pub(crate) fn settle_under(&self, typed: DestinationName, mut staged: StagedEntry, stage: &JobStage) -> Result<Option<(StagedEntry, Option<JobRefusedName>)>, EntryTrouble> {
        match self.places().commit(&staged.staged, self.final_place(), &typed, &stage.cx) {
            Ok(()) => {
                self.has_its_place(&staged, &typed, JobDestinationReplaced::Nothing, stage);
                Ok(None)
            }
            Err(DestinationError::Taken { .. }) => {
                staged.name = typed;
                Ok(Some((staged, None)))
            }
            Err(DestinationError::NoSuchName { .. }) => Ok(Some((staged, Some(refused_by_the_disk(&typed))))),
            Err(error) => {
                self.discard_unmoved(&staged.path, ExtractionPlace::Staging, &staged.staged, stage);
                Err(EntryTrouble::of_destination(error, &staged.path, &self.archive))
            }
        }
    }

    /// Its name is taken, and this is what to do.
    pub(crate) fn settle_as(&self, choice: JobConflictChoice, staged: StagedEntry, stage: &JobStage) -> Result<(), EntryTrouble> {
        let (places, place) = (self.places(), self.final_place());
        let settled = match choice {
            JobConflictChoice::Skip => {
                self.discard(&staged.path, ExtractionPlace::Staging, &staged.staged, stage);
                self.skip(&staged.path, &staged.name, None, stage);
                return Ok(());
            }
            JobConflictChoice::Overwrite => places.replace(&staged.staged, place, &staged.name, &stage.cx).map(|replaced| (staged.name.clone(), replaced)),
            JobConflictChoice::KeepBoth => {
                self.under_a_free_name(place, &staged.name, |name| places.commit(&staged.staged, place, name, &stage.cx)).map(|((), name)| (name, JobDestinationReplaced::Nothing))
            }
        };
        match settled {
            Ok((name, replaced)) => {
                self.has_its_place(&staged, &name, replaced, stage);
                Ok(())
            }
            Err(error) => {
                self.discard_unmoved(&staged.path, ExtractionPlace::Staging, &staged.staged, stage);
                Err(EntryTrouble::of_destination(error, &staged.path, &self.archive))
            }
        }
    }

    fn has_its_place(&self, staged: &StagedEntry, name: &DestinationName, replaced: JobDestinationReplaced, stage: &JobStage) {
        self.takes_its_place(name, replaced, stage);
        self.is_called(&staged.path, &staged.in_the_archive, name, staged.name_chosen_by, staged.repeated, stage);
        self.is_there(staged.bytes, stage);
    }

    /// A file or a link is at `name` for good, whole. First of all that is said of it: a thread that is given up
    /// on between the two has put there what nobody counts.
    pub(crate) fn takes_its_place(&self, name: &DestinationName, replaced: JobDestinationReplaced, stage: &JobStage) {
        match self.final_place() {
            // In there is nobody else's, whatever its name and its age.
            ExtractionPlace::Staging => {
                let is_one_more = replaced == JobDestinationReplaced::Nothing;
                self.staged_for_the_root.files.fetch_add(u64::from(is_one_more), Ordering::Relaxed);
            }
            ExtractionPlace::Destination => match self.own_places.take(name, replaced) {
                OwnPlace::OneMore => stage.ledger().have_their_places(1),
                OwnPlace::TheSame => {}
                OwnPlace::PerhapsOneMore => stage.ledger().more_may_be_there(),
            },
        }
    }

    /// The entry that the archive calls `wanted` is there, with the name `given`. Hard links to it
    /// find it by the first, and if they differ, whoever gave it the second, the log says so. What a
    /// person is told is another matter ([`NamesTold`]).
    pub(crate) fn is_called(&self, path: &EntryPath, wanted: &DestinationName, given: &DestinationName, by: NameChosenBy, repeated: Option<RepeatedName>, stage: &JobStage) {
        self.given.remember(wanted, given);
        if wanted.components != given.components {
            self.note_new_name(path, given, repeated, stage);
        }
        self.names_told.file_is_there(path, wanted, given, by, &self.notes, stage);
    }

    /// One more entry is where it belongs, or will be when the whole tree is.
    pub(crate) fn is_there(&self, bytes: u64, stage: &JobStage) {
        if self.plan.commit == JobCommitUnit::StagedRoot {
            self.staged_for_the_root.entries.fetch_add(1, Ordering::Relaxed);
            self.staged_for_the_root.bytes.fetch_add(bytes, Ordering::Relaxed);
        } else {
            stage.ledger().committed(1, bytes);
        }
        stage.cx.add_entry();
    }

    /// One more entry has its folder. Where that is made in its place, it is known only at the end
    /// whether it stays there.
    pub(crate) fn has_a_folder(&self, stage: &JobStage) {
        if self.plan.commit == JobCommitUnit::StagedRoot {
            self.is_there(0, stage);
        } else {
            stage.ledger().has_a_folder();
            stage.cx.add_entry();
        }
    }

    /// What one rename will commit.
    pub(crate) fn staged_for_the_root(&self) -> &StagedForTheRoot {
        &self.staged_for_the_root
    }

    /// The name that this job gave the file which the archive calls `name`, if it did.
    pub(crate) fn name_given_to(&self, name: &DestinationName) -> Option<DestinationName> {
        self.given.find(name)
    }

    // ---- what does not get there --------------------------------------------------------

    /// Skipping is all that is left to do with it, so its data is not wanted.
    fn is_only_skipped(&self, entry: &EntryToWrite, stage: &JobStage) -> Result<bool, JobCancelled> {
        if self.output.is_none() || self.questions.standing_choice() != Some(JobConflictChoice::Skip) {
            return Ok(false);
        }
        // Looking costs less than extracting, and is not the last word: if the name is
        // taken by the time of the commit, the commit finds it so.
        let path = self.places().path(self.final_place(), &entry.name);
        let marked = stage.cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: wire(&path) });
        let is_there = std::fs::symlink_metadata(&path).is_ok();
        drop(marked);
        stage.cx.checkpoint()?;
        Ok(is_there)
    }

    /// The name is taken, and what has it stays. `not_written`: of its data, if none was.
    pub(crate) fn skip(&self, path: &EntryPath, name: &DestinationName, not_written: Option<u64>, stage: &JobStage) {
        if self.questions.nobody_was_asked() {
            // Where it is, or will be once the whole tree is.
            let existing = wire(&self.places().path(ExtractionPlace::Destination, name));
            self.notes.note(path, || JobDiagnostic::ConflictSkipped { entry: path.clone(), existing }, stage);
            stage.ledger().left_out(JobAccountCause::TakenAndNobodyAsked, || EntryFailure::taken_and_nobody_asked(path).into_item(path));
        } else {
            // By an answer, by one for all, by a question that was dismissed, or beforehand.
            stage.ledger().kept_as_chosen();
        }
        self.will_not_come(not_written.unwrap_or(0), stage);
    }

    pub(crate) fn give_up(&self, path: &EntryPath, failure: EntryFailure, size: Option<u64>, stage: &JobStage) {
        is_left_out(path, failure, &self.notes, stage);
        self.will_not_come(size.unwrap_or(0), stage);
    }

    fn will_not_come(&self, bytes: u64, stage: &JobStage) {
        stage.ledger().will_not_come(bytes);
        stage.cx.add_entry();
    }

    /// An attempt ended without a file. `Err` if the job does too.
    fn not_done(&self, trouble: EntryTrouble, path: &EntryPath, size: Option<u64>, ticket: ExtractionTicket, written: u64, stage: &JobStage) -> Result<(), JobStop> {
        // On Windows a call that was interrupted because of a cancel fails like any
        // other.
        if stage.is_ending() {
            return Err(JobStop::Cancelled);
        }
        stage.ledger().wasted(written);
        match trouble {
            EntryTrouble::Stop(stop) => return Err(stop),
            EntryTrouble::Locked => match ticket.list {
                Some(list) if !self.questions.no_password_will_come() => self.questions.unlock(ticket.work, list, path),
                list => {
                    self.give_up(path, EntryFailure::needs_a_password(path, &self.archive), size, stage);
                    ExtractionTicket { work: ticket.work, list }.end();
                }
            },
            EntryTrouble::Failed(failure) => {
                if let Some((failure, ticket)) = self.questions.retry(failure, path, size, ticket) {
                    self.give_up(path, failure, size, stage);
                    ticket.end();
                }
            }
        }
        Ok(())
    }

    /// Could not be moved to its name, as the system says. That is not always so: on a network disk a rename can
    /// have been done and its answer lost, and the second try then finds nothing to move. So if it is gone from
    /// where it was, it may be there.
    pub(crate) fn discard_unmoved(&self, path: &EntryPath, place: ExtractionPlace, name: &DestinationName, stage: &JobStage) {
        if self.final_place() == ExtractionPlace::Destination && !self.is_still_at(place, name, stage) {
            stage.ledger().more_may_be_there();
        }
        self.discard(path, place, name, stage);
    }

    /// Also if it cannot be looked at, no.
    pub(crate) fn is_still_at(&self, place: ExtractionPlace, name: &DestinationName, stage: &JobStage) -> bool {
        let path = self.places().path(place, name);
        let _marked = stage.cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: wire(&path) });
        std::fs::symlink_metadata(&path).is_ok()
    }

    /// What was made for the entry `path`. If that fails there is debris, in staging, which is
    /// removed as a whole; or, where there is no staging, a half-written file, which the plan has
    /// warned of and the account names.
    pub(crate) fn discard(&self, path: &EntryPath, place: ExtractionPlace, name: &DestinationName, stage: &JobStage) {
        if let Err(error) = self.places().discard(place, name, &stage.undisturbed().cx)
            && place == ExtractionPlace::Destination
        {
            let left = wire(&self.places().path(place, name));
            self.notes.note(path, || JobDiagnostic::IncompleteFileLeft { entry: path.clone(), left, error: format!("{error:?}") }, stage);
            self.names_told.incomplete_file_is_left(path, name, stage);
        }
    }

    // ---- names --------------------------------------------------------------------------

    /// `make` under the first of `name (2)`, `name (3)`, … that is free.
    pub(crate) fn under_a_free_name<T>(&self, place: ExtractionPlace, name: &DestinationName, mut make: impl FnMut(&DestinationName) -> Result<T, DestinationError>) -> Result<(T, DestinationName), DestinationError> {
        loop {
            let numbered = numbered(name, self.given.next_number(name));
            match make(&numbered) {
                Ok(made) => return Ok((made, numbered)),
                Err(DestinationError::Taken { path }) => {
                    // Something in the way that is not the name itself: no number helps.
                    if std::fs::symlink_metadata(self.places().path(place, &numbered)).is_err() {
                        return Err(DestinationError::Taken { path });
                    }
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// `make` in the same folder as `name`, in the destination, for what is to take the place of
    /// the file there when it is complete.
    pub(crate) fn beside<T>(&self, name: &DestinationName, ordinal: u64, make: impl Fn(&DestinationName) -> Result<T, DestinationError>) -> Result<(T, DestinationName), DestinationError> {
        let mut beside = name.clone();
        if let Some(last) = beside.components.last_mut() {
            *last = format!("{REPLACING}{ordinal}").into();
        }
        match make(&beside) {
            // What somebody was killed over.
            Err(DestinationError::Taken { .. }) => self.under_a_free_name(ExtractionPlace::Destination, &beside, make),
            made => made.map(|made| (made, beside)),
        }
    }

    pub(crate) fn note_new_name(&self, path: &EntryPath, name: &DestinationName, repeated: Option<RepeatedName>, stage: &JobStage) {
        let renamed = || JobDiagnostic::DestinationNameChanged {
            entry: path.clone(),
            name: JobWireOsString::from_os_str(name.relative_path().as_os_str()),
            changes: repeated.and_then(|repeated| repeated.only_because).into_iter().collect(),
        };
        self.notes.note(path, renamed, stage);
    }
}

/// It is given up on, and that is counted and said.
pub(crate) fn is_left_out(path: &EntryPath, failure: EntryFailure, notes: &ExtractionNotes, stage: &JobStage) {
    notes.note(path, || JobDiagnostic::EntryFailed { entry: path.clone(), error: failure.failure.clone(), diagnosis: failure.diagnosis.clone() }, stage);
    stage.ledger().left_out(failure.cause, || failure.into_item(path));
}

impl ExtractionTicket {
    /// Nobody wants the entry again.
    pub(crate) fn end(self) {
        if let Some(list) = self.list {
            list.done();
        }
    }
}

impl StagedEntry {
    pub(crate) fn of_link(ordinal: u64, path: EntryPath, modified: Option<EntryTimestamp>, staged: DestinationName, name: DestinationName, repeated: Option<RepeatedName>) -> Self {
        Self { ordinal, path, bytes: 0, modified, staged, in_the_archive: name.clone(), name, name_chosen_by: NameChosenBy::TheCaller, repeated }
    }

    pub(crate) fn staged(&self) -> &DestinationName {
        &self.staged
    }
}

/// Which names this job has given out, by the names the archive uses: for hard links,
/// which name another entry, and for numbering.
///
/// Hashes, keyed anew for each job, so that a million names are 16 MB. Only for a name
/// that had to be changed is the new one kept.
#[derive(Debug, Default)]
struct GivenNames {
    keys: RandomState,
    given: Mutex<HashMap<u64, Option<Box<DestinationName>>>>,
    /// Of names that were taken: the last number tried. Without it a thousand entries of
    /// one name would try half a million.
    numbers: Mutex<HashMap<u64, u32>>,
}

impl GivenNames {
    fn remember(&self, wanted: &DestinationName, given: &DestinationName) {
        let changed = (wanted.components != given.components).then(|| Box::new(given.clone()));
        // The first of a name is what the archive means by it.
        self.given.lock().unwrap_or_else(PoisonError::into_inner).entry(self.keys.hash_one(&wanted.components)).or_insert(changed);
    }

    fn find(&self, wanted: &DestinationName) -> Option<DestinationName> {
        let given = self.given.lock().unwrap_or_else(PoisonError::into_inner);
        let given = given.get(&self.keys.hash_one(&wanted.components))?;
        Some(given.as_deref().unwrap_or(wanted).clone())
    }

    fn next_number(&self, name: &DestinationName) -> u32 {
        let mut numbers = self.numbers.lock().unwrap_or_else(PoisonError::into_inner);
        let number = numbers.entry(self.keys.hash_one(&name.components)).or_insert(1);
        *number = number.saturating_add(1);
        *number
    }
}

/// `report.txt` and 2 are `report (2).txt`: before the ending, by which the system knows
/// what the file is.
fn numbered(name: &DestinationName, number: u32) -> DestinationName {
    let mut numbered = name.clone();
    if let Some(last) = numbered.components.last_mut() {
        let path = Path::new(&*last);
        let mut with_number = OsString::from(path.file_stem().unwrap_or(last));
        with_number.push(format!(" ({number})"));
        if let Some(extension) = path.extension() {
            with_number.push(".");
            with_number.push(extension);
        }
        *last = with_number;
    }
    numbered
}

/// A place in staging outside the tree that mirrors the destination, for an entry whose
/// place there another has. If the archive has a name like that too, the file system
/// says so.
pub(crate) fn aside(ordinal: u64, name: &DestinationName) -> DestinationName {
    let last = name.components.last().cloned().into_iter();
    DestinationName { components: std::iter::once(OsString::from(format!(".diogenes-again-{ordinal}"))).chain(last).collect(), changes: Vec::new() }
}

/// A piece that is done with, in this entry and in the job (0016 item 9: the engine
/// counts).
fn count(bytes: usize, written: &mut u64, stage: &JobStage) {
    *written += bytes as u64;
    stage.cx.add_bytes(bytes as u64);
}

pub(crate) fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

pub(crate) fn reported<T>(fact: ArchiveReported<T>) -> Option<T> {
    match fact {
        ArchiveReported::Reported(fact) => Some(fact),
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => None,
    }
}

/// For an entry of which nothing could be read, so not its name either.
fn nameless(ordinal: u64) -> EntryPath {
    use diogenes_archive_model::{EntryNameDecoding, EntryNameDecodingBasis, EntryNameEncoding};
    EntryPath {
        stored: ArchiveReported::NotReportedByBackend,
        alternates: Vec::new(),
        decoded: format!("entry number {ordinal}"),
        decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::DecodedByBackend, lossy: true },
        hazards: Vec::new(),
    }
}

/// `write_all`, with each call marked: a write may never return, and one that returns a
/// little at a time is not stuck.
fn write_all(file: &mut File, mut data: &[u8], site: &JobSyscallSite, stage: &JobStage) -> Result<(), ArchiveError> {
    while !data.is_empty() {
        let marked = stage.cx.entering(site.clone());
        let count = file.write(data);
        drop(marked);
        match count {
            Ok(0) => return Err(ArchiveError::io(site.clone(), &io::ErrorKind::WriteZero.into())),
            Ok(count) => data = &data[count..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(ArchiveError::io(site.clone(), &error)),
        }
    }
    Ok(())
}

/// Room for a large file before its first byte, so that a disk that is too small says so
/// in the first second and not in the last (0008 §4).
///
/// Only if the archive holds enough data for it to be true: the most that deflate can
/// make of a byte is 1032. Whoever says that a kilobyte unpacks to a terabyte gets no
/// terabyte on trust. Another method can do more, and then the disk is found full when
/// it is.
fn reserve(file: &File, entry: &EntryToWrite, site: &JobSyscallSite, stage: &JobStage) -> Result<(), ArchiveError> {
    /// Below that the last second is the first.
    const WORTH_RESERVING: u64 = 16 * 1024 * 1024;

    let is_plausible = |size: &u64| entry.packed_size.is_some_and(|packed| *size / 1032 <= packed);
    let Some(size) = entry.size.filter(|size| *size >= WORTH_RESERVING).filter(is_plausible) else { return Ok(()) };
    let marked = stage.cx.entering(site.clone());
    let reserved = reserve_without_filling(file, size);
    drop(marked);
    match reserved {
        Err(error) if matches!(error.kind(), io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded) => Err(ArchiveError::io(site.clone(), &error)),
        // A file system that cannot do it without filling the file with zeros, which
        // would be writing it twice. Nothing is lost but the early warning.
        Err(_) | Ok(()) => Ok(()),
    }
}

/// The file's length stays what it is.
#[cfg(target_os = "linux")]
fn reserve_without_filling(file: &File, size: u64) -> io::Result<()> {
    Ok(rustix::fs::fallocate(file, rustix::fs::FallocateFlags::KEEP_SIZE, 0, size)?)
}

/// macOS (`F_PREALLOCATE`) and Windows (`FileAllocationInfo`) have a way of their own,
/// which nobody has tried here yet.
#[cfg(not(target_os = "linux"))]
fn reserve_without_filling(_file: &File, _size: u64) -> io::Result<()> {
    Ok(())
}

/// Closes a complete file, and believes it to be written only if closing says so: on a
/// network file system that is where a full disk is reported.
fn close(file: File, durability: JobDurability, path: &JobWirePath, stage: &JobStage) -> Result<(), ArchiveError> {
    let marked = |call, act: &mut dyn FnMut() -> io::Result<()>| {
        let site = JobSyscallSite { call, path: path.clone() };
        let marked = stage.cx.entering(site.clone());
        let result = act();
        drop(marked);
        result.map_err(|error| ArchiveError::io(site, &error))
    };
    match durability {
        JobDurability::None => {}
        // A name is given to a file only when its contents are on the disk: with one
        // rename for each file, these two are the same.
        JobDurability::SyncOnCommit | JobDurability::SyncEveryFile => marked(JobSyscall::Sync, &mut || file.sync_all())?,
    }
    let mut file = Some(file);
    marked(JobSyscall::Close, &mut || close_heeding(file.take().expect("this is called once")))
}

#[cfg(unix)]
fn close_heeding(file: File) -> io::Result<()> {
    use std::os::fd::IntoRawFd as _;

    // SAFETY: the descriptor was the file's alone and is given up to this call. It is
    // gone whatever the call says, so nobody closes it again.
    let closed = unsafe { rustix::io::try_close(file.into_raw_fd()) };
    match closed {
        // The rest of the close goes on by itself; the data was handed over.
        Err(rustix::io::Errno::INTR) => Ok(()),
        closed => Ok(closed?),
    }
}

/// `CloseHandle` has nothing to say about the data.
#[cfg(not(unix))]
fn close_heeding(file: File) -> io::Result<()> {
    drop(file);
    Ok(())
}
