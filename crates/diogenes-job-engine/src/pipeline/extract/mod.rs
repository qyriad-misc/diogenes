//! `Extract` and `Test`: reading an archive's entries, and for the first writing them
//! where they are wanted (0008 §3, §4).
//!
//! ```text
//!   job-<id>/read ── opens, gathers, plans, starts the others, waits for them, cleans up
//!      ├─ /write-1 … /write-W ── an entry each, end to end (fan-out)          ┐ or, where the
//!      ├─ /decode ─▷ /write-W+1 ── the stream lane, for entries that are huge │ archive must be
//!      ├─ /close-1 … ── only close files, where that is slow                  ┘ read in order:
//!      │                                              /read itself ─▷ /write-1 … /write-W
//!      └─ /ask-name, /ask-password, /ask-failure ── one question of a kind at a time
//! ```
//!
//! **What stays bounded**, whatever the archive says about itself: `workers × chunk` for
//! the fan-out, `chunk × depth` for a lane, and what is remembered of each entry, 96
//! bytes for a file ([`GatheredEntries`]) and 16 for its name's hash, twice. Nothing is
//! allocated by a size that an archive states. What is on the disk and waits for an
//! answer is bounded by `max_staged_uncommitted`, give or take the entries already begun.
//!
//! **The order things are made in** does not depend on which thread is faster: folders;
//! files; files whose names others had first; hard links; links. So a link never exists
//! before what the archive has behind it, and an archive with two files of one name gives
//! the first of them that name every time.

mod entry;
mod intake;
mod lane;
mod listed_time;
mod makes;
mod names_told;
mod notes;
mod own_places;
mod places;
mod questions;
mod selection;
#[cfg(test)]
mod tests;
mod trouble;
mod typed_name;
mod work_list;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use diogenes_archive::{ArchiveCandidateSet, ArchiveError, ArchiveSecrets, ArchiveSequentialReader, ArchiveSession, ArchiveSource as _};
use diogenes_archive_model::{
    ArchiveOpenOptions, ArchiveOwnHeaders, ArchiveVerb, BackendChoice, BackendResolution, EntryDisagreementCounts, EntryPath, EntryRecord, EntryRef, EntrySelection,
    JobArchiveFingerprint, OwnHeaderComparisonEnd,
};
use diogenes_job_model::{
    JobCommitReport, JobConflictChoice, JobConflictPolicy, JobFileKind, JobIsolation, JobPromptRoute, JobState, JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath,
};
use diogenes_job_proto::{JobArchiveHold, JobCommitUnit, JobDiagnostic, JobError, JobEvent, JobExecutionPlan, JobPipelineShape, JobPlanOverrides, JobStagedLimit};

use self::entry::{Closers, EntryToWrite, Extraction, ExtractionOutput, ExtractionTicket, StagedEntry, StagedForTheRoot, aside, is_left_out, wire};
use self::intake::{EntryTask, ExtractionIntake, GatheredEntries, GatheredFolder, LinkToMake, RepeatedName, TopFolder};
use self::lane::ExtractionLane;
pub(crate) use self::makes::ExtractionLimits;
use self::makes::{FoldersAsTheyCome, ask_about_folders, asks_whether_to_go_ahead, what_it_makes};
use self::names_told::NameChosenBy;
use self::notes::ExtractionNotes;
use self::places::{ExtractionPlace, ExtractionPlaces, ExtractionPlacesFacts};
use self::questions::{AskedAbout, ExtractionQuestions};
use self::selection::ExtractionSelection;
use self::typed_name::{NameDecision, refused_by_the_disk};
use self::trouble::{EntryFailure, EntryTrouble, label, stop_for_destination};
use self::work_list::{ExtractionWork, ExtractionWorkList};
use super::ledger::JobExpected;
use super::queue::JobQueue;
use super::stage::{JobStage, JobStageThread, JobStop};
use crate::list::{not_opened, stop_for};
use crate::local_archive::LocalArchive;
use crate::plan::{
    DefaultJobExecutionPlanner, JobDeviceAnswer, JobEntrySizeHistogram, JobExecutionPlanner as _, JobMachineFacts, JobOpenedArchiveFacts, JobOutputFacts,
    JobOutputKind, JobPlanFacts, overridden,
};
use crate::resolve::{ArchiveToOpen, open_archive};
use crate::sniff::sniff_format;
use crate::{DestinationAccess, DestinationError, DestinationName, JobDestinationEnding, JobDestinationReplaced, destination_link_target, destination_name, device_report, resolved_place};

/// An `Extract` or `Test` job's own part of its specification.
#[derive(Debug)]
pub(crate) struct ExtractionRequest {
    pub(crate) archive: JobWirePath,
    pub(crate) fingerprint: Option<JobArchiveFingerprint>,
    pub(crate) held_to: JobArchiveHold,
    pub(crate) selection: EntrySelection,
    pub(crate) backend: BackendChoice,
    pub(crate) isolation: Option<JobIsolation>,
    pub(crate) plan_overrides: JobPlanOverrides,
    pub(crate) candidates: ArchiveCandidateSet,
    pub(crate) conflicts: JobConflictPolicy,
    pub(crate) prompts: JobPromptRoute,
    pub(crate) max_staged_uncommitted: JobStagedLimit,
    pub(crate) limits: ExtractionLimits,
    /// `None`: a `Test`.
    pub(crate) output: Option<ExtractionOutputRequest>,
    pub(crate) machine: JobMachineFacts,
}

/// Where an `Extract` job writes.
#[derive(Debug, Clone)]
pub(crate) struct ExtractionOutputRequest {
    pub(crate) destination: JobWirePath,
    pub(crate) places: Arc<dyn ExtractionPlaces>,
}

/// The whole job, on the first stage's thread.
pub(crate) fn extract_archive(request: ExtractionRequest, stage: &JobStage) -> Result<JobCommitReport, JobStop> {
    let (output, begun) = (request.output.clone(), &mut false);
    let ended = extract(request, begun, stage);
    if let Err(because) = &ended {
        stage.end_the_others(because);
    }

    // Whatever became of it.
    if let Some(output) = output.filter(|_| *begun) {
        let undisturbed = stage.undisturbed();
        // Nobody listens to a stage that was given up on, and it cleans up all the same.
        let _ = stage.enter_phase(JobState::CleaningUp);
        let ending = match &ended {
            Err(_) => JobDestinationEnding::Stopped,
            Ok(()) if stage.ledger().has_left_something_out() => JobDestinationEnding::SomethingLeftOut,
            Ok(()) => JobDestinationEnding::Complete,
        };
        if ending != JobDestinationEnding::Stopped {
            // A listed one is not taken back then, whatever becomes of the removal.
            stage.ledger().folders_stay(0);
        }
        stage.ledger().staging_ends(output.places.remove_what_is_not_kept(ending, &undisturbed.cx));
        stage.ledger().folders_there(output.places.folders_there());
        stage.ledger().folders_stay(output.places.entries_taken_back());
    }
    ended.map(|()| stage.ledger().report())
}

/// `begun`: something may have been made that has to be removed.
fn extract(request: ExtractionRequest, begun: &mut bool, stage: &JobStage) -> Result<(), JobStop> {
    let ExtractionRequest {
        archive, fingerprint, held_to, selection, backend, isolation, plan_overrides, candidates, conflicts, prompts, max_staged_uncommitted, limits, output, machine,
    } = request;
    let source_trouble = |error: ArchiveError| stop_for(error, &archive, None);

    let source = LocalArchive::open(&archive, &stage.cx).map_err(|error| not_opened(error, &archive))?;
    // First where it is, and then whether it is as it was: of another file nobody would say that it has been changed.
    leads_to_its_document(&archive, held_to, stage)?;
    let found = JobArchiveFingerprint { size: source.len(), modified: source.modified(), zip_central_directory: None };
    is_as_listed(&archive, fingerprint.as_ref(), found)?;
    let format = sniff_format(&source).map_err(source_trouble)?;
    let options = options_of(&backend);
    let verb = match (&output, &selection) {
        (None, _) => ArchiveVerb::Test,
        (Some(_), EntrySelection::All) => ArchiveVerb::ExtractAll,
        (Some(_), _) => ArchiveVerb::ReadEntries,
    };
    let wanted = ArchiveToOpen { archive: &archive, source: &source, format, options: &options, verb, isolation };
    let (mut session, resolution) = open_archive(&wanted, &backend, &candidates, stage)?;
    if session.facts().compares_descriptions {
        // Of those that are read, and as they are read.
        let (entries, disagree, end) = (0, EntryDisagreementCounts::default(), OwnHeaderComparisonEnd::Finished);
        stage.ledger().own_headers_are(ArchiveOwnHeaders::Compared { entries, disagree, end });
    }

    let place_facts = match &output {
        Some(output) => Some(output.places.facts(&stage.cx).map_err(|error| stop_for_destination(error, &output.destination))?),
        None => None,
    };
    let notes = ExtractionNotes::default();
    let selection = ExtractionSelection::new(&archive, selection)?;
    let intake = ExtractionIntake::new(selection, place_facts.map(|facts| facts.naming));
    let facts = JobOpenedArchiveFacts { independence: session.facts().independence, indexed: session.indexed().is_some() };

    // Whoever can only read from start to end would do so twice: once to say what there
    // is, and once for the data. So then the entries are sorted as they come by, and the
    // plan is made without knowing them.
    let (gathered, intake) = if facts.indexed {
        let keeps_both = conflicts == JobConflictPolicy::KeepBoth;
        let (gathered, seal) = gather(&mut *session, intake, keeps_both, &notes, &archive, &resolution, stage)?;
        if let Some(seal) = seal {
            is_as_listed(&archive, fingerprint.as_ref(), seal)?;
        }
        (Some(gathered), None)
    } else {
        (None, Some(intake))
    };

    let (output_facts, top) = match (&output, place_facts) {
        (Some(output), Some(facts)) => {
            let top = gathered.as_ref().and_then(|gathered| new_top_folder(&gathered.top, &*output.places, stage));
            let kind = if top.is_some() { JobOutputKind::NewFolder } else { JobOutputKind::ExistingFolder };
            let ExtractionPlacesFacts { device, can_stage, .. } = facts;
            (Some(JobOutputFacts { device, kind, can_stage }), top)
        }
        _ => (None, None),
    };
    let plan_facts = JobPlanFacts {
        archive: Some(facts),
        entry_sizes: gathered.as_ref().map_or(JobEntrySizeHistogram::EMPTY, |gathered| gathered.sizes.clone()),
        // What the archive lies on. Only a `Test` is planned by it.
        source: archive.os.to_os_string().map(|path| device_report(path.as_ref(), &stage.cx).facts).unwrap_or_default(),
        output: output_facts,
        machine,
    };
    let plan = overridden(DefaultJobExecutionPlanner.plan(&plan_facts), plan_overrides, &plan_facts);
    let left_out_already = stage.ledger().entries_left_out();
    let makes = match (&gathered, place_facts) {
        (Some(gathered), Some(facts)) => Some(what_it_makes(gathered, left_out_already, facts.naming, stage)?),
        _ => None,
    };
    stage.emit(JobEvent::Planned { plan: plan.clone(), resolution: resolution.clone(), makes })?;
    say_what_is_not_promised(&plan, output_facts, stage);

    let expected = gathered.as_ref();
    stage.ledger().expect(JobExpected {
        entries: expected.map(|gathered| gathered.entries + left_out_already),
        bytes: expected.and_then(|gathered| gathered.bytes),
        folders: if output_facts.is_some() { makes.map(|makes| makes.folders) } else { Some(0) },
    });
    if let (Some(gathered), Some(makes), Some(output), Some(facts)) = (&gathered, &makes, &output, &place_facts) {
        asks_whether_to_go_ahead(makes, limits, &gathered.first_names, &*output.places, facts, (&archive, &output.destination), stage)?;
    }

    let asks = prompts == JobPromptRoute::Interactive;
    let asks_about_names = asks && conflicts == JobConflictPolicy::Ask && output.is_some();
    let questions = ExtractionQuestions::new(conflicts, prompts, max_staged_uncommitted);
    let stages_files = plan.commit != JobCommitUnit::InPlaceBestEffort;
    let naming = place_facts.map(|facts| facts.naming);
    let destination = output.as_ref().map(|output| output.destination.clone());
    let output = output.zip(naming).map(|(output, naming)| ExtractionOutput { places: output.places, naming });
    if let (Some(output), Some(destination)) = (&output, &destination) {
        *begun = true;
        if plan.commit != JobCommitUnit::StagedRoot {
            stage.ledger().puts_things_into_place();
        }
        if stages_files {
            // First, in case it is made and then not answered for.
            stage.ledger().staging_begins(output.places.staging());
            output.places.begin(&stage.cx).map_err(|error| stop_for_destination(error, destination))?;
        }
    }

    let extraction = Arc::new(Extraction::new(archive.clone(), output, plan, questions, notes));
    let mut askers = Vec::new();
    if asks {
        if asks_about_names {
            let job = extraction.clone();
            askers.push(start(stage, "ask-name", move |stage| job.questions.ask_about_conflicts(&job, stage))?);
        }
        if gathered.is_some() {
            let job = extraction.clone();
            askers.push(start(stage, "ask-password", move |stage| job.questions.ask_for_passwords(stage))?);
            let job = extraction.clone();
            askers.push(start(stage, "ask-failure", move |stage| job.questions.ask_about_failures(&job, stage))?);
        }
    }

    let links = match (gathered, intake) {
        (Some(gathered), _) => extract_gathered(&extraction, gathered, session, stage)?,
        (None, Some(intake)) => {
            let folders = naming.and_then(|naming| FoldersAsTheyCome::new(limits.unlisted_folders, naming));
            let writers = match extraction.plan.shape {
                JobPipelineShape::SequentialDecode { writers } | JobPipelineShape::PerEntryFanOut { workers: writers, .. } => writers,
            };
            pass_through(&extraction, EntriesInOrder::AsTheyCome { intake, folders, links: Vec::new() }, session, writers, stage)?
        }
        (None, None) => unreachable!("one of them was made above"),
    };
    make_links(&extraction, links, stage)?;
    extraction.questions.close();
    askers.into_iter().for_each(|asker| asker.join(stage));
    stage.cx.checkpoint()?;

    if let Some((top, first)) = top.filter(|_| extraction.plan.commit == JobCommitUnit::StagedRoot) {
        commit_the_root(&extraction, top, &first, stage)?;
    }
    extraction.notes.finish(stage);
    Ok(())
}

/// The options the entries were listed with, by which alone their numbers mean anything
/// (0007 D5). An archive nobody listed is opened with the default ones.
fn options_of(choice: &BackendChoice) -> ArchiveOpenOptions {
    match choice {
        BackendChoice::Pinned { seal, .. } => seal.options.clone(),
        BackendChoice::Delegate { otherwise, .. } => options_of(otherwise),
        BackendChoice::Chain { .. } => ArchiveOpenOptions::default(),
    }
}

/// 0068 section 2: a job that belongs to an open document reads only what is at that document's place.
///
/// To be asked when the archive has been opened. If its path is made to lead elsewhere between the two, what was opened is
/// the document's still, and the job stops all the same: nobody can tell.
fn leads_to_its_document(archive: &JobWirePath, held_to: JobArchiveHold, stage: &JobStage) -> Result<(), JobStop> {
    let not_known = |because: &str| {
        let because = format!("whether the archive is still the one that is open could not be found out: {because}");
        stage.cx.note(JobDiagnostic::GuaranteeDegraded { because });
    };
    let held_to = match held_to {
        JobArchiveHold::NoDocument => return Ok(()),
        JobArchiveHold::PlaceNotFound { because } => {
            not_known(&because);
            return Ok(());
        }
        JobArchiveHold::To(place) => place,
    };
    // It has been opened, so it is a path of this system's.
    let Some(path) = archive.os.to_os_string() else { return Ok(()) };
    let marked = stage.cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: archive.clone() });
    let found = resolved_place(path.as_ref());
    drop(marked);
    match found.map(|place| JobWireOsString::from_os_str(place.as_os_str())) {
        Ok(found) if found == held_to => {}
        Ok(found) => return Err(JobError::ArchiveLeadsElsewhere { archive: archive.clone(), held_to, found }.into()),
        Err(error) => not_known(&error.to_string()),
    }
    Ok(())
}

/// `found` without a directory's place: nobody has looked for it yet.
fn is_as_listed(archive: &JobWirePath, listed: Option<&JobArchiveFingerprint>, found: JobArchiveFingerprint) -> Result<(), JobStop> {
    let Some(listed) = listed else { return Ok(()) };
    let comparable = JobArchiveFingerprint {
        zip_central_directory: found.zip_central_directory.and(listed.zip_central_directory),
        ..listed.clone()
    };
    if comparable == found {
        return Ok(());
    }
    Err(JobError::ArchiveChangedSinceListed { archive: archive.clone(), listed: listed.clone(), found }.into())
}

/// Looks at every entry the job is about, and at the others only if there is no way
/// round: one that is named is looked up (0016 item 9).
///
/// With the archive's fingerprint, if it was listed for this.
fn gather(
    session: &mut dyn ArchiveSession,
    mut intake: ExtractionIntake,
    keeps_both: bool,
    notes: &ExtractionNotes,
    archive: &JobWirePath,
    resolution: &BackendResolution,
    stage: &JobStage,
) -> Result<(GatheredEntries, Option<JobArchiveFingerprint>), JobStop> {
    let named = intake.selection().named();
    let mut gathered = GatheredEntries::new(keeps_both);
    let mut sort = |record: EntryRecord| -> Result<(), JobStop> {
        match intake.take(&record, notes, stage)? {
            EntryTask::LeftOut(failure) => leave_out_at_once(&record.metadata.path, failure, notes, stage),
            task => gathered.add(&record, task),
        }
        Ok(())
    };

    let mut seal = None;
    if let Some(named) = named {
        let reader = session.indexed().expect("the caller has seen that there is an index");
        for entry in named {
            stage.cx.checkpoint()?;
            sort(reader.record(&entry).map_err(|error| stop_for(error, archive, Some(resolution)))?)?;
        }
    } else {
        let mut stopped = None;
        let listed = session.list(
            &mut |record| match sort(record) {
                Ok(()) => ControlFlow::Continue(()),
                Err(error) => {
                    stopped = Some(error);
                    ControlFlow::Break(())
                }
            },
            &stage.cx,
        );
        if let Some(error) = stopped {
            return Err(error);
        }
        seal = Some(listed.map_err(|error| stop_for(error, archive, Some(resolution)))?.seal.archive);
    }
    intake.finish()?;
    Ok((gathered, seal))
}

/// Before there is anything to be undone.
fn leave_out_at_once(path: &EntryPath, failure: EntryFailure, notes: &ExtractionNotes, stage: &JobStage) {
    is_left_out(path, failure, notes, stage);
    stage.cx.add_entry();
}

/// The one folder that everything lies in, if there is one and its name is free: then
/// all of it can appear at once.
fn new_top_folder(top: &TopFolder, places: &dyn ExtractionPlaces, stage: &JobStage) -> Option<(OsString, EntryPath)> {
    let TopFolder::One(top, first) = top else { return None };
    let path = places.path(ExtractionPlace::Destination, &named(top.clone()));
    let marked = stage.cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: wire(&path) });
    let looked = std::fs::symlink_metadata(&path);
    drop(marked);
    // Not on any other error: that would be a guess.
    looked.is_err_and(|error| error.kind() == io::ErrorKind::NotFound).then(|| (top.clone(), (**first).clone()))
}

fn named(name: OsString) -> DestinationName {
    DestinationName { components: vec![name], changes: Vec::new() }
}

/// 0008 §5 G4: "the plan says so in `reasons` and a `JobDiagnostic`; never silently".
fn say_what_is_not_promised(plan: &JobExecutionPlan, output: Option<JobOutputFacts>, stage: &JobStage) {
    let Some(output) = output else { return };
    if plan.commit == JobCommitUnit::InPlaceBestEffort {
        let because = "files are written under their final names, because nothing can be staged beside them or because that was asked for: if the job is ended by force, one can be left incomplete";
        stage.cx.note(JobDiagnostic::GuaranteeDegraded { because: because.to_owned() });
    } else if output.device.atomic_no_replace == JobDeviceAnswer::No {
        let because = "the destination cannot give a file a name only if it is free, in one step: a file that another program makes under the same name in that moment can be lost";
        stage.cx.note(JobDiagnostic::GuaranteeDegraded { because: because.to_owned() });
    }
}

/// A thread without which the job cannot be done.
fn start(stage: &JobStage, role: &str, work: impl FnOnce(&JobStage) -> Result<(), JobStop> + Send + 'static) -> Result<JobStageThread, JobStop> {
    stage.spawn(role, work).map_err(|error| no_thread(role, &error))
}

fn no_thread(role: &str, error: &io::Error) -> JobStop {
    let site = JobSyscallSite { call: JobSyscall::Open, path: wire(role.as_ref()) };
    JobError::Io { site, error: format!("there could be no thread for it: {error}") }.into()
}

/// `wanted` threads of one kind, or as many as there can be: fewer do the same work in
/// more time. None would not do it.
fn start_several(stage: &JobStage, role: &str, wanted: u32, work: impl Fn(&JobStage) -> Result<(), JobStop> + Clone + Send + 'static) -> Result<Vec<JobStageThread>, JobStop> {
    let mut started = Vec::new();
    for number in 1..=wanted {
        let work = work.clone();
        match stage.spawn(&format!("{role}-{number}"), move |stage| work(stage)) {
            Ok(thread) => started.push(thread),
            Err(error) if started.is_empty() => return Err(no_thread(role, &error)),
            Err(error) => {
                let because = format!("{} threads work where {wanted} were planned, because there could be no more: {error}", started.len());
                stage.cx.note(JobDiagnostic::GuaranteeDegraded { because });
                break;
            }
        }
    }
    Ok(started)
}

// ---- an archive with an index -----------------------------------------------------------

/// Everything but the links, which it gives back.
fn extract_gathered(job: &Arc<Extraction>, gathered: GatheredEntries, mut session: Box<dyn ArchiveSession>, stage: &JobStage) -> Result<Vec<LinkToMake>, JobStop> {
    let GatheredEntries { mut files, repeated, links, folder_entries, folders, .. } = gathered;
    if job.output.is_some() {
        make_folders(job, folder_entries, folders, stage)?;
    } else {
        // There is nothing in them to test, and they were looked at.
        (0..folder_entries.len() + links.len()).for_each(|_| stage.cx.add_entry());
    }

    let (workers, closers) = match job.plan.shape {
        JobPipelineShape::PerEntryFanOut { workers, closers } => (workers, closers),
        JobPipelineShape::SequentialDecode { writers } => {
            let files = files.into_iter().map(|entry| (entry.ordinal, None));
            let repeated = repeated.into_iter().map(|(entry, repeated)| (entry.ordinal, Some(repeated)));
            pass_through(job, EntriesInOrder::Gathered(files.chain(repeated).collect()), session, writers, stage)?;
            return Ok(links);
        }
    };

    // In the order the entries lie in the archive: one worker then reads straight on, and
    // several stay close to each other (0008 §4, "in archive-offset order").
    files.sort_unstable_by_key(|entry| (entry::reported(entry.check.entry_offset), entry.ordinal));
    let is_large = |entry: &EntryRef| entry::reported(entry.check.size).is_some_and(|size| size >= job.plan.stream_threshold);
    // Taken out where they are: there may be a million others, and no need for them twice.
    let large: Vec<EntryRef> = files.extract_if(.., |entry| is_large(entry)).collect();
    let small = files;

    let queue: Closers = (closers > 0 && job.output.is_some()).then(|| Arc::new(JobQueue::holding(closers as usize)));
    let closing = match &queue {
        Some(queue) => {
            let (job, queue) = (job.clone(), queue.clone());
            start_several(stage, "close", closers, move |stage| job.close_all(&queue, stage))?
        }
        None => Vec::new(),
    };

    let mut at_work = Vec::new();
    if !small.is_empty() {
        let list = Arc::new(ExtractionWorkList::new(small));
        // A handle on the archive for each, made here: `ArchiveSession` moves between
        // threads and is not shared.
        let sessions = Arc::new(Mutex::new(Vec::new()));
        for _ in 0..workers {
            sessions.lock().unwrap_or_else(PoisonError::into_inner).push(session.try_clone().map_err(|error| stop_for(error, &job.archive, None))?);
        }
        let (job, closers) = (job.clone(), queue.clone());
        at_work = start_several(stage, "write", workers, move |stage| {
            let session = sessions.lock().unwrap_or_else(PoisonError::into_inner).pop();
            let mut session = session.expect("there is one for each worker");
            let reader = session.indexed().expect("a clone can do what its original can");
            job.work_through(&list, reader, &closers, stage)
        })?;
    }
    if !large.is_empty() {
        if workers == 1 {
            // One at a time was the point of one worker: two would have the disk go to and
            // fro between them.
            at_work.drain(..).for_each(|thread| thread.join(stage));
            stage.cx.checkpoint()?;
        }
        let lane = Arc::new(ExtractionLane::new(job.plan.chunk, job.plan.depth));
        let list = Arc::new(ExtractionWorkList::new(large));
        let mut session = session.try_clone().map_err(|error| stop_for(error, &job.archive, None))?;
        at_work.push({
            let (job, lane) = (job.clone(), lane.clone());
            start(stage, "decode", move |stage| {
                let reader = session.indexed().expect("a clone can do what its original can");
                let fed = job.feed_through(&list, reader, &lane, stage);
                lane.close();
                fed
            })?
        });
        let (job, closers) = (job.clone(), queue.clone());
        at_work.push(start(stage, &format!("write-{}", workers.saturating_add(1)), move |stage| job.write_from(&lane, &closers, stage))?);
    }
    at_work.into_iter().for_each(|thread| thread.join(stage));
    stage.cx.checkpoint()?;
    if let Some(queue) = queue {
        queue.close();
        closing.into_iter().for_each(|thread| thread.join(stage));
        stage.cx.checkpoint()?;
    }

    // The first of each name has it by now, or never will. One after another, on this
    // thread: which of them is second must not be a matter of speed either.
    if !repeated.is_empty() {
        let reader = session.indexed().expect("it was there before");
        job.work_through(&Arc::new(ExtractionWorkList::of_repeated(repeated)), reader, &None, stage)?;
    }
    Ok(links)
}

/// "Skeleton created once, up front, sorted, by one thread" (0008 §4).
fn make_folders(job: &Extraction, entries: Vec<(EntryPath, DestinationName)>, folders: BTreeMap<Vec<OsString>, GatheredFolder>, stage: &JobStage) -> Result<(), JobStop> {
    for (components, GatheredFolder { access, .. }) in folders {
        stage.cx.checkpoint()?;
        job.names_told.comes_to(&components);
        // If it cannot be made, whatever belongs in it will say so, each by its name, and
        // so will its own entry below.
        let _ = job.places().create_folder(job.final_place(), &DestinationName { components, changes: Vec::new() }, access, &stage.cx);
    }
    for (path, name) in entries {
        // They have the access they are to have.
        make_folder(job, &path, &name, DestinationAccess::AS_USUAL, stage)?;
    }
    Ok(())
}

/// Makes the folder that an entry will be in, if its name could be another's as well: which of two
/// spellings it gets must not depend on which of the writers is faster. If it cannot be made, the entry
/// will say so.
fn make_way(job: &Extraction, name: &DestinationName, stage: &JobStage) {
    if job.output.is_some()
        && let Some((_, folder @ [_, ..])) = name.components.split_last()
        && job.names_told.comes_to(folder)
    {
        let folder = DestinationName { components: folder.to_vec(), changes: Vec::new() };
        let _ = job.places().create_folder(job.final_place(), &folder, DestinationAccess::AS_USUAL, &stage.cx);
    }
}

fn make_folder(job: &Extraction, path: &EntryPath, name: &DestinationName, access: DestinationAccess, stage: &JobStage) -> Result<(), JobStop> {
    stage.cx.checkpoint()?;
    // The destination itself (`./`), which is there.
    job.names_told.comes_to(&name.components);
    let made = if name.components.is_empty() { Ok(()) } else { job.places().create_folder(job.final_place(), name, access, &stage.cx) };
    match made {
        Ok(()) => {
            job.places().keep_folder(job.final_place(), name);
            job.has_a_folder(stage);
            job.names_told.folder_is_there(path, name, &job.notes, stage);
        }
        Err(error) => leave_out(job, EntryTrouble::of_destination(error, path, &job.archive), path, stage)?,
    }
    Ok(())
}

/// For what has no data, and so nothing to try again.
fn leave_out(job: &Extraction, trouble: EntryTrouble, path: &EntryPath, stage: &JobStage) -> Result<(), JobStop> {
    if stage.is_ending() {
        return Err(JobStop::Cancelled);
    }
    match trouble {
        EntryTrouble::Stop(stop) => Err(stop),
        EntryTrouble::Locked => {
            job.give_up(path, EntryFailure::needs_a_password(path, &job.archive), None, stage);
            Ok(())
        }
        EntryTrouble::Failed(failure) => {
            job.give_up(path, failure, None, stage);
            Ok(())
        }
    }
}

// ---- an archive that is read in order ------------------------------------------------------

/// What one pass through the archive is to find.
#[derive(Debug)]
enum EntriesInOrder {
    /// By number, and whether another entry had the name first. Everything else about
    /// them is done.
    Gathered(BTreeMap<u64, Option<RepeatedName>>),
    /// Nobody has seen them before.
    /// `folders`: `None` once nobody has to agree to how many there are.
    AsTheyCome { intake: ExtractionIntake, folders: Option<Box<FoldersAsTheyCome>>, links: Vec<LinkToMake> },
}

impl EntriesInOrder {
    /// The entry whose data is wanted, if that is what `record` is. If it is anything
    /// else, it has been dealt with.
    fn sort(&mut self, record: &EntryRecord, job: &Extraction, stage: &JobStage) -> Result<Option<EntryToWrite>, JobStop> {
        let path = &record.metadata.path;
        let (intake, folders, links) = match self {
            // A name that is refused was refused when it was gathered.
            Self::Gathered(wanted) => return Ok(wanted.remove(&record.ordinal).and_then(|repeated| job.entry_to_write(record, repeated).ok())),
            Self::AsTheyCome { intake, folders, links } => (intake, folders, links),
        };
        let task = intake.take(record, &job.notes, stage)?;
        let doubt = match (&task, &mut *folders) {
            (EntryTask::NotAsked, _) | (_, None) => None,
            (EntryTask::LeftOut(_), Some(counted)) => {
                counted.passes_by();
                None
            }
            (EntryTask::Folder(name, _), Some(counted)) => counted.come_to(name, true).err(),
            (EntryTask::File { name, .. }, Some(counted)) => counted.come_to(name, false).err(),
            (EntryTask::Link(link), Some(counted)) => counted.come_to(&link.name, false).err(),
        };
        if let Some(doubt) = doubt {
            ask_about_folders(doubt, &job.archive, stage)?;
            // Whoever agrees does so for the rest of the job.
            *folders = None;
        }
        match task {
            EntryTask::NotAsked => {}
            EntryTask::LeftOut(failure) => job.give_up(path, failure, None, stage),
            EntryTask::Folder(name, access) if job.output.is_some() => make_folder(job, path, &name, access, stage)?,
            EntryTask::Link(link) if job.output.is_some() => {
                make_way(job, &link.name, stage);
                links.push(*link);
            }
            EntryTask::Folder(..) | EntryTask::Link(_) => stage.cx.add_entry(),
            EntryTask::File { name, repeated } => {
                make_way(job, &name, stage);
                return Ok(job.entry_to_write(record, repeated).ok());
            }
        }
        Ok(None)
    }

    /// Whether to ask for a password for an entry that nobody could look at.
    fn wants(&self, ordinal: u64, path: Option<&EntryPath>) -> bool {
        match self {
            Self::Gathered(wanted) => wanted.contains_key(&ordinal),
            Self::AsTheyCome { intake, .. } => path.is_none_or(|path| intake.selection().wants(ordinal, &path.decoded)),
        }
    }

    /// Whether there is no reason to read any further.
    fn is_all_done(&self) -> bool {
        matches!(self, Self::Gathered(wanted) if wanted.is_empty())
    }

    fn finish(self) -> Result<Vec<LinkToMake>, JobStop> {
        match self {
            Self::Gathered(_) => Ok(Vec::new()),
            Self::AsTheyCome { intake, links, .. } => {
                intake.finish()?;
                Ok(links)
            }
        }
    }
}

/// One decoder, on this thread, from the archive's start to its end, and `writers` behind
/// it (0008 §4, "Solid / sequential formats"). Gives back the links it met.
fn pass_through(job: &Arc<Extraction>, mut entries: EntriesInOrder, session: Box<dyn ArchiveSession>, writers: u32, stage: &JobStage) -> Result<Vec<LinkToMake>, JobStop> {
    let trouble = |error| stop_for(error, &job.archive, None);
    let mut reader = session.into_sequential().map_err(trouble)?;
    let lane = job.output.is_some().then(|| Arc::new(ExtractionLane::new(job.plan.chunk, job.plan.depth)));
    let writing = match &lane {
        Some(lane) => {
            let (job, lane) = (job.clone(), lane.clone());
            start_several(stage, "write", writers, move |stage| job.write_from(&lane, &None, stage))?
        }
        None => Vec::new(),
    };
    let read = read_in_order(job, &mut entries, &mut *reader, lane.as_deref(), stage);
    stage.ledger().own_headers_met(reader.own_headers_met());
    read?;

    if let Some(lane) = lane {
        lane.close();
        writing.into_iter().for_each(|thread| thread.join(stage));
        stage.cx.checkpoint()?;
    }
    settle_repeated(job, stage)?;
    entries.finish()
}

/// The reading half of it: all entries that are wanted, as they come by.
fn read_in_order(job: &Extraction, entries: &mut EntriesInOrder, reader: &mut dyn ArchiveSequentialReader, lane: Option<&ExtractionLane>, stage: &JobStage) -> Result<(), JobStop> {
    let trouble = |error| stop_for(error, &job.archive, None);
    let mut buffer = if lane.is_none() { vec![0; job.plan.chunk as usize] } else { Vec::new() };
    let mut ordinal = 0;
    // For the entry that comes next, and whether that is an answer about it.
    let mut secrets = job.questions.secrets_for_all();
    let mut attempts = u32::from(matches!(secrets, ArchiveSecrets::Password(_)));
    while !entries.is_all_done() {
        stage.cx.checkpoint()?;
        job.questions.wait_for_room(stage)?;
        match reader.next_entry(&secrets) {
            Ok(None) => break,
            Ok(Some((record, data))) => {
                if let Some(entry) = entries.sort(&record, job, stage)? {
                    stage.ledger().working_on(|| label(&entry.path));
                    // It comes by once: whatever goes wrong with it, there is no second time.
                    let work = ExtractionWork { repeated: entry.repeated, ..ExtractionWork::new(EntryRef { ordinal, check: record.check }) };
                    let ticket = ExtractionTicket { work, list: None };
                    match lane {
                        // There is nowhere to lay the second of a name until the first has it, and
                        // two that are written side by side are whichever is slower.
                        Some(lane) if entry.repeated.is_some() && job.writes_in_place() => {
                            lane.wait_until_all_is_done(stage)?;
                            lane.feed(entry, ticket, data, stage)?;
                        }
                        Some(lane) => lane.feed(entry, ticket, data, stage)?,
                        None => job.receive_here(entry, ticket, data, &mut buffer, stage)?,
                    }
                }
                ordinal += 1;
                secrets = job.questions.secrets_for_all();
                attempts = u32::from(matches!(secrets, ArchiveSecrets::Password(_)));
            }
            Err(ArchiveError::PasswordRequired { for_entry }) => {
                let path = for_entry.as_deref();
                if attempts > 0 && secrets == ArchiveSecrets::Declined {
                    // It asks for what it was told it will not get.
                    return Err(trouble(ArchiveError::PasswordRequired { for_entry }));
                }
                secrets = if entries.wants(ordinal, path) { job.questions.ask_for_password_at_once(path, attempts, stage)? } else { ArchiveSecrets::Declined };
                attempts += 1;
            }
            Err(error) => return Err(trouble(error)),
        }
    }
    Ok(())
}

/// Entries whose names others had first, now that those have them.
fn settle_repeated(job: &Extraction, stage: &JobStage) -> Result<(), JobStop> {
    let mut repeated = std::mem::take(&mut *job.repeated.lock().unwrap_or_else(PoisonError::into_inner));
    repeated.sort_by_key(|staged| staged.ordinal);
    for staged in repeated {
        stage.cx.checkpoint()?;
        let (path, bytes) = (staged.path.clone(), staged.bytes);
        if let Err(trouble) = job.settle(staged, stage) {
            stage.ledger().wasted(bytes);
            leave_out(job, trouble, &path, stage)?;
        }
    }
    Ok(())
}

// ---- links ---------------------------------------------------------------------------------

fn make_links(job: &Extraction, links: Vec<LinkToMake>, stage: &JobStage) -> Result<(), JobStop> {
    if job.output.is_none() || links.is_empty() {
        return Ok(());
    }
    let (hard, soft): (Vec<LinkToMake>, Vec<LinkToMake>) = links.into_iter().partition(|link| link.is_hard);
    if !hard.is_empty() {
        // A second name for a file needs the file to have its first.
        job.questions.wait_until_decided(stage)?;
    }
    for link in hard.into_iter().chain(soft) {
        stage.cx.checkpoint()?;
        let path = link.path.clone();
        if let Err(trouble) = make_link(job, link, stage) {
            leave_out(job, trouble, &path, stage)?;
        }
    }
    Ok(())
}

/// What a link is made from.
#[derive(Debug)]
enum LinkTo {
    /// The file that has this name now.
    File(DestinationName),
    Text(PathBuf),
}

fn make_link(job: &Extraction, link: LinkToMake, stage: &JobStage) -> Result<(), EntryTrouble> {
    let LinkToMake { ordinal, path, modified, name, repeated, target, is_hard } = link;
    let output = job.output.as_ref().expect("a test makes no links");
    let refused = |refusal| EntryTrouble::Failed(EntryFailure::refused_name(&path, refusal));
    let to = if is_hard {
        let target = destination_name(&target, &output.naming).map_err(refused)?;
        // It may be a link itself, whose name is being decided about.
        if job.name_given_to(&target).is_none() {
            job.questions.wait_until_decided(stage)?;
        }
        // Of this job's, or it would be a name for a file of the person's.
        LinkTo::File(job.name_given_to(&target).ok_or_else(|| EntryTrouble::Failed(EntryFailure::link_to_nothing(&path)))?)
    } else {
        // For its final name, wherever it is made first: how far it may climb is a matter
        // of how deep it lies.
        LinkTo::Text(destination_link_target(&name, &target, &output.naming).map_err(refused)?)
    };
    let make = |place, name: &DestinationName| match &to {
        LinkTo::File(existing) => output.places.create_hard_link(place, name, job.final_place(), existing, &stage.cx),
        LinkTo::Text(target) => output.places.create_link(place, name, target, &stage.cx),
    };
    let trouble = |error| EntryTrouble::of_destination(error, &path, &job.archive);
    let kind = if is_hard { JobFileKind::File } else { JobFileKind::Link };

    if job.plan.commit == JobCommitUnit::InPlaceBestEffort {
        // A link is there whole or not at all, so nothing is lost by it.
        let place = ExtractionPlace::Destination;
        // The name that is taken, and one that somebody typed instead.
        let mut asked_about = name.clone();
        let mut typed: Option<DestinationName> = None;
        let mut chosen_by = NameChosenBy::TheCaller;
        let mut replaced = JobDestinationReplaced::Nothing;
        let given = loop {
            let refused = match make(place, typed.as_ref().unwrap_or(&name)) {
                Ok(()) => break typed.unwrap_or_else(|| name.clone()),
                Err(DestinationError::Taken { .. }) => {
                    asked_about = typed.take().unwrap_or(asked_about);
                    None
                }
                Err(DestinationError::NoSuchName { .. }) if typed.is_some() => typed.as_ref().map(refused_by_the_disk),
                Err(error) => return Err(trouble(error)),
            };
            // Every file has been done, so there is nothing else to go on with.
            match job.questions.ask_at_once(job, AskedAbout { path: &path, name: &asked_about, kind, size: None, modified, staged: None }, refused, stage)? {
                NameDecision::Under(name) => typed = Some(name),
                NameDecision::Choice(JobConflictChoice::Skip) => {
                    job.skip(&path, &asked_about, None, stage);
                    return Ok(());
                }
                // What is there stays until there is a link: not every disk, nor every Windows,
                // lets one be made.
                NameDecision::Choice(JobConflictChoice::Overwrite) => {
                    let ((), beside) = job.beside(&asked_about, ordinal, |beside| make(place, beside)).map_err(trouble)?;
                    let moved = output.places.replace_from_beside(&beside, &asked_about, &stage.cx);
                    replaced = moved.inspect_err(|_| job.discard_unmoved(&path, place, &beside, stage)).map_err(trouble)?;
                    break asked_about;
                }
                decided @ (NameDecision::Choice(JobConflictChoice::KeepBoth) | NameDecision::WhateverIsFree) => {
                    if matches!(decided, NameDecision::WhateverIsFree) {
                        chosen_by = NameChosenBy::TheJob;
                    }
                    break job.under_a_free_name(place, &asked_about, |name| make(place, name)).map_err(trouble)?.1;
                }
            }
        };
        job.takes_its_place(&given, replaced, stage);
        job.is_called(&path, &name, &given, chosen_by, repeated, stage);
        job.is_there(0, stage);
        return Ok(());
    }

    let place = ExtractionPlace::Staging;
    let aside = aside(ordinal, &name);
    let staged = match if repeated.is_some() { Err(None) } else { make(place, &name).map_err(Some) } {
        Ok(()) => name.clone(),
        Err(None | Some(DestinationError::Taken { .. })) => {
            make(place, &aside).map_err(trouble)?;
            aside
        }
        Err(Some(error)) => return Err(trouble(error)),
    };
    job.settle(StagedEntry::of_link(ordinal, path, modified, staged, name, repeated), stage)
}

// ---- the end -------------------------------------------------------------------------------

/// All of it at once (0008 §5, `StagedRoot`).
///
/// Its name was free when the job was planned. If it is not any more, the folder gets
/// another: whoever took it did not know of this job, a folder is never replaced, and
/// throwing away what is finished helps nobody. What is asked is about files; this is
/// said.
fn commit_the_root(job: &Extraction, top: OsString, first: &EntryPath, stage: &JobStage) -> Result<(), JobStop> {
    let StagedForTheRoot { entries, bytes, files } = job.staged_for_the_root();
    let [entries, bytes, files] = [entries, bytes, files].map(|amount| amount.load(Ordering::Relaxed));
    if entries == 0 {
        return Ok(());
    }
    stage.enter_phase(JobState::Committing)?;
    let (places, top) = (job.places(), named(top));
    if stage.ledger().has_left_something_out() {
        places.drop_unlisted_folders_from_staging(&stage.cx).map_err(|error| stop_for_destination(error, &wire(&places.path(ExtractionPlace::Staging, &top))))?;
        stage.cx.checkpoint()?;
    }
    stage.ledger().puts_things_into_place();
    let commit = |name: &DestinationName| places.commit(&top, ExtractionPlace::Destination, name, &stage.cx);
    let committed = match commit(&top) {
        Err(DestinationError::Taken { .. }) => job.under_a_free_name(ExtractionPlace::Destination, &top, commit).map(|((), name)| {
            job.note_new_name(first, &name, None, stage);
            job.names_told.top_folder_is(first, &top.components[0], &name.components[0], stage);
        }),
        committed => committed,
    };
    committed.map_err(|error| {
        // As of one file: an error does not always mean that it was not done.
        if !job.is_still_at(ExtractionPlace::Staging, &top, stage) {
            stage.ledger().more_may_be_there();
        }
        stop_for_destination(error, &wire(&places.path(ExtractionPlace::Destination, &top)))
    })?;
    stage.ledger().have_their_places(files);
    stage.ledger().committed(entries, bytes);
    Ok(())
}
