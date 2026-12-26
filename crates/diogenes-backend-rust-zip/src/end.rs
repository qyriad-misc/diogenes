//! Finding a zip's directory, from the end of the file (APPNOTE.TXT 4.3.14 to
//! 4.3.16).
//!
//! A zip says where its directory is in up to three records at its end, each
//! able to contradict the others and the file. What matters is whether readers that
//! believe different ones get to different places, so what is counted is **starts**
//! (0024 item 1): where some reader begins to read a directory. One start is one set
//! of files, and whatever else is said about it is opened and reported as false.
//! With two, the archive is `Disputed`, and which of them is opened, if any, is for
//! `ArchiveOpenOptions::reading` to say.
//!
//! A start counts also if what begins there is not a whole directory: a reader that
//! begins there does so before it knows. One that is whole is a *reading*.
//!
//! Of a disputed archive each reading is tried, whichever is asked for, and those that
//! open are what is offered (0031 item 1). Nothing that is found wrong with one is passed
//! on as the archive's trouble: it would be a refusal, and the next candidate, which does
//! not look, would answer a question that it never heard.

use std::fmt;

use diogenes_archive::{ArchiveSourceReader, JobStageContext};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveDispute, ArchiveEncryptionScheme, ArchiveEndStatement, ArchiveFeature, ArchiveOpenOptions, ArchiveReading, ArchiveReadingChoice,
    JobArchiveCentralDirectory,
};

use crate::fields::{u16_at, u32_at, u64_at};
use crate::problem::ZipProblem;
use crate::record::{self, directory_signature_len, read_record};
use crate::session::{ZipIndex, read_index};
use crate::window::{ArchiveWindow, CHUNK};

const END: &[u8] = b"PK\x05\x06";
const END_LEN: usize = 22;
const ZIP64_LOCATOR: &[u8] = b"PK\x06\x07";
const ZIP64_LOCATOR_LEN: usize = 20;
const ZIP64_END: &[u8] = b"PK\x06\x06";
const ZIP64_END_LEN: usize = 56;
/// "Archive extra data": what an encrypted directory begins with (4.3.11).
const ENCRYPTED_DIRECTORY: &[u8] = b"PK\x06\x08";

/// Counting stops here, so no archive has more directories read than this. Two are
/// enough to refuse it; the others are for whoever wants to know.
const MOST_STARTS: usize = 4;

/// Where a directory is, in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ZipDirectoryPlace {
    /// In the file, also if something was put before the zip.
    pub(crate) offset: u64,
    pub(crate) len: u64,
    /// What the archive's own offsets have to be moved by: the length of
    /// something put before it without telling it.
    pub(crate) shift: u64,
}

impl From<ZipDirectoryPlace> for JobArchiveCentralDirectory {
    fn from(place: ZipDirectoryPlace) -> Self {
        Self { offset: place.offset, len: place.len }
    }
}

/// The directory to read, and what the end of the file says about it, to be compared
/// with what is found there.
#[derive(Debug)]
pub(crate) struct ZipFoundDirectory {
    pub(crate) place: ZipDirectoryPlace,
    /// Those whose statements are about this directory; the first is the one that led
    /// to it.
    ends: Vec<ZipEnd>,
    /// If it leads elsewhere too.
    dispute: Option<ArchiveDispute>,
    /// What came of trying it, if it had to be tried to know that it opens. For whoever
    /// opens it to take, so that nothing is indexed twice.
    pub(crate) index: Option<ZipIndex>,
}

/// Looks for the end record, whose place depends on the length of a comment after it
/// that may hold anything, also something like an end record.
///
/// So each place that could be one is tried, the last first, and the first that leads
/// somewhere is followed. So is each before it whose comment reaches exactly to the
/// end of the file, over the later one; one whose comment does not is that of a zip
/// inside this one. If the last one's own comment is cut off, nothing tells the two
/// apart, and all are followed.
pub(crate) fn find_directory(
    reader: &mut dyn ArchiveSourceReader,
    archive_len: u64,
    options: &ArchiveOpenOptions,
    cx: &JobStageContext,
) -> Result<ZipFoundDirectory, ZipProblem> {
    let mut window = ArchiveWindow::new(archive_len);
    let tail_len = archive_len.min((END_LEN + usize::from(u16::MAX)) as u64);
    let tail_at = archive_len - tail_len;
    let tail = window.get(reader, tail_at, tail_len as usize, 0)?.ok_or_else(|| shorter_than_it_was(archive_len))?.to_vec();

    let mut ends: Vec<ZipEnd> = Vec::new();
    let mut starts: Vec<ZipStart> = Vec::new();
    let mut leads_nowhere = None;
    let mut not_counted = None;
    for at in (0..(tail.len() + 1).saturating_sub(END_LEN)).rev().filter(|at| tail[*at..].starts_with(END)) {
        cx.checkpoint()?;
        let bytes_after = (tail.len() - at - END_LEN) as u64;
        let comment_len = u64::from(u16_at(&tail[at..], 20));
        if ends.first().is_some_and(|last| comment_len != bytes_after && !last.comment_is_cut_off()) {
            continue;
        }

        let end = ZipEnd::read(&tail[at..at + END_LEN], tail_at + at as u64, bytes_after, reader, &mut window);
        let (end, named) = match end.and_then(|end| Ok((end.starts(reader, &mut window)?, end))) {
            // It is disputed already, and what is wrong with one more end does not change
            // that.
            Err(problem) if starts.len() > 1 && !problem.ends_the_job() => {
                not_counted = Some(format!("; what is before that could not be read: {problem}"));
                break;
            }
            read => read.map(|(named, end)| (end, named))?,
        };
        // A locator is taken for the sign of a real end, whatever is wrong with it.
        let is_followed = !named.is_empty() || (ends.is_empty() && end.has_locator);
        if !is_followed {
            leads_nowhere.get_or_insert(end);
            continue;
        }
        for (offset, shift, is_encrypted, by) in named {
            let index = ends.len();
            if let Some(known) = starts.iter_mut().find(|start| (start.offset, start.shift) == (offset, shift)) {
                if known.named_by.last() != Some(&index) {
                    known.named_by.push(index);
                }
            } else if starts.len() < MOST_STARTS {
                starts.push(ZipStart { offset, shift, is_encrypted, by, named_by: vec![index] });
            }
        }
        ends.push(end);
        if starts.len() == MOST_STARTS {
            break;
        }
    }

    match &starts[..] {
        [] => Err(match ends.into_iter().next().or(leads_nowhere) {
            Some(end) => end.without_a_directory(),
            None => without_an_end(reader, &mut window, archive_len)?,
        }),
        [start] => {
            if ends.iter().any(|end| end.volumes.is_some()) {
                return Err(ZipProblem::Unsupported(ArchiveFeature::MultiVolume));
            }
            if start.is_encrypted {
                return Err(ZipProblem::Unsupported(ArchiveFeature::Encryption(ArchiveEncryptionScheme::EncryptedHeaders)));
            }
            // Read once, by whoever opens it, unless it takes reading to know where
            // it ends. If it ends nowhere, opening it says what is wrong with it.
            let directory_ends = start.directory_ends(&ends);
            let reached = match directory_ends[..] {
                [_] => None,
                _ => start.read(reader, &mut window, &directory_ends, cx)?.map(|(end, _)| end),
            };
            let first = start.named_by[0];
            let led_there = reached.and_then(|reached| start.named_by.iter().copied().find(|index| ends[*index].directory_end == reached)).unwrap_or(first);
            let Some(place) = start.place(ends[led_there].directory_end) else {
                return malformed(format!("its directory is said to start here, after the end record at {}", ends[led_there].at), start.offset);
            };
            ends.swap(0, led_there);
            Ok(ZipFoundDirectory { place, ends, dispute: None, index: None })
        }
        _ => {
            let mut what = Vec::new();
            let mut readings: Vec<ArchiveReading> = Vec::new();
            let mut chosen = None;
            for start in &starts {
                let whole = start.try_reading(reader, &mut window, &ends, options, cx)?;
                what.push(start.in_words(&ends, &whole));
                let ZipTriedStart::Opens { place, led_there, index } = whole else { continue };
                // Two that differ in the shift alone have one name, and `At` can
                // only mean the first.
                let reading = ArchiveReading { directory: place.into(), entries: index.entries.len() as u64 };
                if readings.iter().any(|known| known.directory == reading.directory) {
                    continue;
                }
                let is_chosen = match options.reading {
                    ArchiveReadingChoice::Undisputed => false,
                    ArchiveReadingChoice::Preferred => readings.is_empty(),
                    ArchiveReadingChoice::At(directory) => reading.directory == directory,
                };
                readings.push(reading);
                // The other indexes go here: there may be a million entries in each.
                if is_chosen {
                    chosen = Some((place, led_there, index));
                }
            }

            let count = if starts.len() == MOST_STARTS { "at least four".to_owned() } else { starts.len().to_string() };
            let dispute = ArchiveDispute { what: format!("it leads to {count} places: {}{}", what.join("; "), not_counted.unwrap_or_default()), readings };
            let Some((place, led_there, index)) = chosen else { return Err(ZipProblem::Disputed(Box::new(dispute))) };
            // What the other ends say is about other directories, and is the dispute.
            Ok(ZipFoundDirectory { place, ends: vec![ends.swap_remove(led_there)], dispute: Some(dispute), index: Some(index) })
        }
    }
}

impl ZipFoundDirectory {
    /// Whether it is the one that was asked for, which only an archive with one
    /// directory leaves to be seen here: it has `entries`.
    pub(crate) fn check_choice(&self, choice: ArchiveReadingChoice, entries: u64) -> Result<(), ZipProblem> {
        let found = JobArchiveCentralDirectory::from(self.place);
        match choice {
            ArchiveReadingChoice::At(directory) if directory != found => Err(ZipProblem::Disputed(Box::new(ArchiveDispute {
                what: format!(
                    "it leads to one directory, at {} ({} bytes), and the one that was asked for is at {} ({} bytes)",
                    found.offset, found.len, directory.offset, directory.len
                ),
                readings: vec![ArchiveReading { directory: found, entries }],
            }))),
            _ => Ok(()),
        }
    }

    /// Bytes after the zip that its comment does not account for.
    pub(crate) fn trailing(&self) -> u64 {
        self.ends[0].bytes_after.saturating_sub(self.ends[0].comment_len)
    }

    /// That it is disputed, and what its end says of it that is not so, now that it
    /// is known to hold `entries`.
    pub(crate) fn anomalies(&self, entries: u64) -> Vec<ArchiveAnomaly> {
        // At most one for each, and of any number the first in full: hundreds of end
        // records can be wrong about one directory.
        let mut wrong: Vec<(ArchiveEndStatement, String, u64)> = Vec::new();
        for end in &self.ends {
            end.false_statements(&self.place, entries, &mut |about, what| match wrong.iter_mut().find(|(known, ..)| *known == about) {
                Some((.., more)) => *more += 1,
                None => wrong.push((about, what.to_string(), 0)),
            });
        }
        let in_words = |(about, what, more)| ArchiveAnomaly::EndRecordWrong { about, what: if more > 0 { format!("{what}; and {more} more like it") } else { what } };
        self.dispute.clone().map(ArchiveAnomaly::Disputed).into_iter().chain(wrong.into_iter().map(in_words)).collect()
    }
}

/// A place where some reader begins to read a directory.
#[derive(Debug)]
struct ZipStart {
    offset: u64,
    shift: u64,
    /// What begins here cannot be read, and is a directory all the same.
    is_encrypted: bool,
    /// Who led here first, for a person to look it up.
    by: ZipLead,
    /// Indices of the ends that lead here, the last in the file first.
    named_by: Vec<usize>,
}

/// What is at a start of an archive that has several, found by trying to open it.
#[derive(Debug)]
enum ZipTriedStart {
    Encrypted,
    /// No whole directory. The problem, if it was one other than that.
    NotWhole(Option<ZipProblem>),
    /// A whole directory that cannot be opened all the same.
    CannotBeOpened { entries: u64, because: ZipProblem },
    Opens {
        place: ZipDirectoryPlace,
        /// The index of the end whose directory it is.
        led_there: usize,
        index: ZipIndex,
    },
}

/// One of the four ways an end has of saying where its directory starts.
#[derive(Debug, Clone, Copy)]
struct ZipLead {
    record: ZipEndRecordPlace,
    how: ZipLeadKind,
}

#[derive(Debug, Clone, Copy)]
enum ZipLeadKind {
    /// It says at which offset the directory starts.
    Place,
    /// It says how long the directory is, which ends where the end records begin.
    Length,
}

/// Which record says something, and where that is.
#[derive(Debug, Clone, Copy)]
enum ZipEndRecordPlace {
    Zip64(u64),
    Old(u64),
}

impl fmt::Display for ZipEndRecordPlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zip64(at) => write!(f, "the zip64 end record at {at}"),
            Self::Old(at) => write!(f, "the end record at {at}"),
        }
    }
}

impl ZipStart {
    /// Where its directory may end: where the records that lead to it begin.
    fn directory_ends(&self, ends: &[ZipEnd]) -> Vec<u64> {
        let mut found: Vec<u64> = self.named_by.iter().map(|index| ends[*index].directory_end).collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// `None` if it starts after its end.
    fn place(&self, directory_end: u64) -> Option<ZipDirectoryPlace> {
        Some(ZipDirectoryPlace { offset: self.offset, len: directory_end.checked_sub(self.offset)?, shift: self.shift })
    }

    /// Reads whole records from here on until one of `directory_ends`, in ascending
    /// order: which one, and how many records. `None` if they do not lead to any, so
    /// that this is no reading.
    ///
    /// Once is enough, however many ends there are: where one is, is a signature that
    /// is not a record's.
    fn read(
        &self,
        reader: &mut dyn ArchiveSourceReader,
        window: &mut ArchiveWindow,
        directory_ends: &[u64],
        cx: &JobStageContext,
    ) -> Result<Option<(u64, u64)>, ZipProblem> {
        let Some(up_to_the_last) = directory_ends.last().and_then(|end| self.place(*end)) else { return Ok(None) };
        let is_end = |at: u64| directory_ends.binary_search(&at).is_ok();
        let mut at = self.offset;
        let mut entries = 0;
        loop {
            cx.checkpoint()?;
            if is_end(at) {
                return Ok(Some((at, entries)));
            }
            if let Some(len) = directory_signature_len(reader, window, at)? {
                return Ok(Some(at + len).filter(|end| is_end(*end)).map(|end| (end, entries)));
            }
            match read_record(reader, window, &up_to_the_last, at, entries, CHUNK) {
                Ok(Some(record)) => at += record.len as u64,
                Ok(None) => return Ok(None),
                Err(stopped @ ZipProblem::Stopped(_)) => return Err(stopped),
                Err(_) => return Ok(None),
            }
            entries += 1;
        }
    }

    /// Reads all that it takes to open what begins here. Only what is no reading's own
    /// fault is an error ([`ZipProblem::ends_the_job`]).
    fn try_reading(
        &self,
        reader: &mut dyn ArchiveSourceReader,
        window: &mut ArchiveWindow,
        ends: &[ZipEnd],
        options: &ArchiveOpenOptions,
        cx: &JobStageContext,
    ) -> Result<ZipTriedStart, ZipProblem> {
        if self.is_encrypted {
            return Ok(ZipTriedStart::Encrypted);
        }
        let reached = match self.read(reader, window, &self.directory_ends(ends), cx) {
            Err(problem) if problem.ends_the_job() => return Err(problem),
            Err(problem) => return Ok(ZipTriedStart::NotWhole(Some(problem))),
            Ok(reached) => reached,
        };
        let Some((place, end, entries)) = reached.and_then(|(end, entries)| Some((self.place(end)?, end, entries))) else {
            return Ok(ZipTriedStart::NotWhole(None));
        };
        let led_there = self.named_by.iter().copied().find(|index| ends[*index].directory_end == end).expect("one of them ends there");
        match read_index(reader, window.archive_len(), &place, options, cx) {
            Ok(index) => Ok(ZipTriedStart::Opens { place, led_there, index }),
            Err(problem) if problem.ends_the_job() => Err(problem),
            Err(because) => Ok(ZipTriedStart::CannotBeOpened { entries, because }),
        }
    }

    fn in_words(&self, ends: &[ZipEnd], tried: &ZipTriedStart) -> String {
        let ZipLead { record, how } = self.by;
        let says = match how {
            ZipLeadKind::Place => "gives that place",
            ZipLeadKind::Length => "gives a length that leads there",
        };
        let is_empty = self.named_by.iter().any(|index| ends[*index].directory_end == self.offset);
        let directory_of = |entries: u64| match entries {
            0 if is_empty => "a directory without entries".to_owned(),
            1 => "a directory of 1 entry".to_owned(),
            entries => format!("a directory of {entries} entries"),
        };
        let what = match tried {
            ZipTriedStart::Encrypted => "an encrypted directory".to_owned(),
            ZipTriedStart::NotWhole(_) => "the beginning of a directory that is not whole".to_owned(),
            ZipTriedStart::CannotBeOpened { entries, .. } => directory_of(*entries),
            ZipTriedStart::Opens { index, .. } => directory_of(index.entries.len() as u64),
        };
        let shift = if self.shift > 0 { format!(", with {} bytes before the archive", self.shift) } else { String::new() };
        let trouble = match tried {
            ZipTriedStart::NotWhole(Some(because)) => format!(", which could not be read: {because}"),
            ZipTriedStart::CannotBeOpened { because, .. } => format!(", which cannot be opened: {because}"),
            ZipTriedStart::Encrypted | ZipTriedStart::NotWhole(None) | ZipTriedStart::Opens { .. } => String::new(),
        };
        format!("at {} is {what}{shift} ({record} {says}){trouble}", self.offset)
    }
}

/// An end record, with the zip64 records before it: what they say, unjudged.
#[derive(Debug)]
struct ZipEnd {
    at: u64,
    comment_len: u64,
    /// How many bytes there are, whatever `comment_len` says.
    bytes_after: u64,
    has_locator: bool,
    /// What the locator says is where the zip64 end record is, and where there is
    /// one: there, or straight before the locator, or both.
    zip64: Option<(u64, Vec<u64>)>,
    /// Where the first of its records begins, and so its directory ends.
    directory_end: u64,
    /// In the order in which they are believed: zip64 before the old record.
    claims: Vec<ZipEndClaim>,
    /// What it says about other volumes, if it does.
    volumes: Option<String>,
}

/// What one record says of the directory. `None`: it leaves that to another by
/// setting all bits (4.4.1.4).
#[derive(Debug, Clone, Copy)]
struct ZipEndClaim {
    record: ZipEndRecordPlace,
    offset: Option<u64>,
    len: Option<u64>,
    entries: Option<ZipEntryCount>,
    /// The first two, with what is left to the zip64 record taken from there. As Go
    /// has it, field by field, so that a number of one can meet one of the other.
    together: (Option<u64>, Option<u64>),
}

/// How many entries a record says there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZipEntryCount {
    /// In 16 bits, which some writers let overflow instead of writing zip64.
    Low16Bits(u16),
    All(u64),
}

impl ZipEntryCount {
    fn agrees_with(self, found: u64) -> bool {
        match self {
            Self::Low16Bits(count) => u64::from(count) == found & 0xffff,
            Self::All(count) => count == found,
        }
    }

    fn claimed(self) -> u64 {
        match self {
            Self::Low16Bits(count) => count.into(),
            Self::All(count) => count,
        }
    }
}

impl ZipEnd {
    /// `end`: the fixed part of the record at `at`.
    fn read(end: &[u8], at: u64, bytes_after: u64, reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow) -> Result<Self, ZipProblem> {
        let mut volumes = None;
        let mut on_volumes = |disk: u32, directory_disk: u32, entries_here: u64, entries: u64, record: ZipEndRecordPlace| {
            if disk != 0 || directory_disk != 0 || entries_here != entries {
                volumes.get_or_insert_with(|| {
                    format!("{record} says that this is disk {disk}, that the directory is on disk {directory_disk}, and that {entries_here} of {entries} entries are here")
                });
            }
        };

        let mut claims = Vec::new();
        let mut zip64 = None;
        let mut directory_end = at;
        let mut locator_volumes = None;
        // The first record there is, whose word an all-ones field of the old one is.
        let mut wide: Option<[u8; ZIP64_END_LEN]> = None;
        if let Some((locator_at, locator)) = zip64_locator(at, reader, window)? {
            let declared = u64_at(&locator, 8);
            if u32_at(&locator, 16) > 1 {
                locator_volumes = Some(format!("the zip64 locator at {locator_at} says that there are {} disks", u32_at(&locator, 16)));
            }
            directory_end = locator_at;
            let mut found = Vec::new();
            for (record_at, record) in zip64_ends(declared, locator_at, reader, window)? {
                let place = ZipEndRecordPlace::Zip64(record_at);
                on_volumes(u32_at(&record, 16), u32_at(&record, 20), u64_at(&record, 24), u64_at(&record, 32), place);
                let (len, offset) = (Some(u64_at(&record, 40)), Some(u64_at(&record, 48)));
                claims.push(ZipEndClaim { record: place, offset, len, entries: Some(ZipEntryCount::All(u64_at(&record, 32))), together: (offset, len) });
                directory_end = directory_end.min(record_at);
                found.push(record_at);
                wide.get_or_insert(record);
            }
            zip64 = Some((declared, found));
        }

        let place = ZipEndRecordPlace::Old(at);
        // An all-ones field is a number like any other for 16 bits, if nothing is
        // there to say it better: 65535 entries need no zip64.
        let either = |field: u64, all_set: u64, in_wide: fn(&[u8]) -> u64| match &wide {
            Some(wide) if field == all_set => in_wide(wide),
            _ => field,
        };
        let disk = either(u16_at(end, 4).into(), 0xffff, |wide| u32_at(wide, 16).into()) as u32;
        let directory_disk = either(u16_at(end, 6).into(), 0xffff, |wide| u32_at(wide, 20).into()) as u32;
        let entries_here = either(u16_at(end, 8).into(), 0xffff, |wide| u64_at(wide, 24));
        on_volumes(disk, directory_disk, entries_here, either(u16_at(end, 10).into(), 0xffff, |wide| u64_at(wide, 32)), place);

        let stated = |field: u32| (field != u32::MAX).then_some(u64::from(field));
        let (len, offset) = (stated(u32_at(end, 12)), stated(u32_at(end, 16)));
        let entries = Some(u16_at(end, 10)).filter(|count| *count != u16::MAX || wide.is_none()).map(ZipEntryCount::Low16Bits);
        // With each zip64 record there is, since it may take one to complete it; what
        // it states itself, it states once. Without one, all bits set lead nowhere and
        // are a number like any other, and a false one.
        let itself = |field: Option<u64>| if wide.is_none() { field.or(Some(u32::MAX.into())) } else { field };
        let to_complete: Vec<_> = if claims.is_empty() { vec![(None, None)] } else { claims.iter().map(|claim| claim.together).collect() };
        for (index, (wide_offset, wide_len)) in to_complete.into_iter().enumerate() {
            let together = (offset.or(wide_offset), len.or(wide_len));
            claims.push(match index {
                0 => ZipEndClaim { record: place, offset: itself(offset), len: itself(len), entries, together },
                _ => ZipEndClaim { record: place, offset: None, len: None, entries: None, together },
            });
        }

        Ok(Self {
            at,
            comment_len: u16_at(end, 20).into(),
            bytes_after,
            has_locator: zip64.is_some(),
            zip64,
            directory_end,
            claims,
            volumes: volumes.or(locator_volumes),
        })
    }

    fn comment_is_cut_off(&self) -> bool {
        self.comment_len > self.bytes_after
    }

    /// Where a reader that believes one of its claims begins: offset, shift, whether
    /// it is encrypted, and who says so. In the order in which they are preferred.
    fn starts(&self, reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow) -> Result<Vec<(u64, u64, bool, ZipLead)>, ZipProblem> {
        let mut found = Vec::new();
        for claim in &self.claims {
            let (offset, len) = claim.together;
            let by_length = len.and_then(|len| self.directory_end.checked_sub(len)).map(|start| {
                // Something in front explains why it is not where it is said to be.
                // Nothing explains that it is before that.
                let shift = offset.and_then(|offset| start.checked_sub(offset)).unwrap_or(0);
                (start, shift, ZipLeadKind::Length)
            });
            for (start, shift, how) in offset.map(|offset| (offset, 0, ZipLeadKind::Place)).into_iter().chain(by_length) {
                let signature = window.get(reader, start, 4, 0)?;
                let is_encrypted = signature == Some(ENCRYPTED_DIRECTORY);
                // An empty one starts where it ends.
                if is_encrypted || signature == Some(record::SIGNATURE) || start == self.directory_end {
                    found.push((start, shift, is_encrypted, ZipLead { record: claim.record, how }));
                }
            }
        }
        Ok(found)
    }

    /// What is wrong with it, if it leads nowhere.
    fn without_a_directory(self) -> ZipProblem {
        if self.volumes.is_some() {
            // Then it is in another one.
            return ZipProblem::Unsupported(ArchiveFeature::MultiVolume);
        }
        let claims: Vec<String> = self
            .claims
            .iter()
            .filter(|claim| claim.offset.is_some() || claim.len.is_some())
            .map(|claim| {
                let stated = |number: Option<u64>| number.map_or("a number it does not say".to_owned(), |number| number.to_string());
                format!("{} says that it starts at {} and is {} bytes long", claim.record, stated(claim.offset), stated(claim.len))
            })
            .collect();
        let zip64 = match &self.zip64 {
            Some((declared, found)) if found.is_empty() => format!("; and there is no zip64 end record at {declared}, where one is said to be"),
            _ => String::new(),
        };
        let what = format!("its directory cannot be found, which ends at {} at the latest: {}{zip64}", self.directory_end, claims.join("; "));
        ZipProblem::Malformed { what, at: self.at }
    }

    /// Tells `wrong` each thing it says that is not so, if its directory is `place`
    /// and holds `entries`.
    fn false_statements(&self, place: &ZipDirectoryPlace, entries: u64, wrong: &mut dyn FnMut(ArchiveEndStatement, fmt::Arguments<'_>)) {
        for ZipEndClaim { record, offset, len, entries: count, together: _ } in &self.claims {
            if let Some(count) = count.filter(|count| !count.agrees_with(entries)) {
                wrong(ArchiveEndStatement::EntryCount, format_args!("{record} says that the number of entries is {}, and it is {entries}", count.claimed()));
            }
            if let Some(offset) = offset.filter(|offset| offset.checked_add(place.shift) != Some(place.offset)) {
                wrong(ArchiveEndStatement::DirectoryPlace, format_args!("{record} says that the directory starts at {offset}, and it starts at {}", place.offset));
            }
            if let Some(len) = len.filter(|len| *len != place.len) {
                wrong(ArchiveEndStatement::DirectoryLength, format_args!("{record} says that the directory is {len} bytes long, and it is {}", place.len));
            }
        }
        if self.comment_is_cut_off() {
            let (at, comment_len, bytes_after) = (self.at, self.comment_len, self.bytes_after);
            wrong(
                ArchiveEndStatement::CommentLength,
                format_args!("the end record at {at} says that a comment of {comment_len} bytes follows, and the file ends after {bytes_after}"),
            );
        }
        if let Some(volumes) = &self.volumes {
            wrong(ArchiveEndStatement::Volumes, format_args!("{volumes}, and all of it is here"));
        }
        match &self.zip64 {
            Some((declared, found)) if found.is_empty() => {
                wrong(ArchiveEndStatement::Zip64, format_args!("its locator says that there is a zip64 end record at {declared}, and there is none"));
            }
            Some((_, found)) if found.len() > 1 => {
                wrong(ArchiveEndStatement::Zip64, format_args!("it has two zip64 end records, at {} and at {}", found[0], found[1]));
            }
            Some((declared, found)) if declared.checked_add(place.shift) != Some(found[0]) => {
                wrong(ArchiveEndStatement::Zip64, format_args!("its locator says that the zip64 end record is at {declared}, and it is at {}", found[0]));
            }
            _ => {}
        }
    }
}

/// The locator of a zip64 end record, straight before the end record at `end_at`, if
/// there is one, and its place.
fn zip64_locator(end_at: u64, reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow) -> Result<Option<(u64, [u8; ZIP64_LOCATOR_LEN])>, ZipProblem> {
    let Some(locator_at) = end_at.checked_sub(ZIP64_LOCATOR_LEN as u64) else { return Ok(None) };
    let locator = window.get(reader, locator_at, ZIP64_LOCATOR_LEN, 0)?.ok_or_else(|| shorter_than_it_was(end_at))?;
    Ok(locator.starts_with(ZIP64_LOCATOR).then(|| (locator_at, locator.try_into().expect("the length asked for"))))
}

/// The zip64 end records of the locator at `locator_at`, each with its place.
///
/// One is looked for where it is said to be, and, since that is wrong when something
/// was put before the archive, straight before the locator. Either way it must end
/// where the locator begins. A record can be longer than it needs to be and hold a
/// second one at its end, so both can be there, and a reader that looks in one of the
/// two places only never learns of the other.
fn zip64_ends(
    declared: u64,
    locator_at: u64,
    reader: &mut dyn ArchiveSourceReader,
    window: &mut ArchiveWindow,
) -> Result<Vec<(u64, [u8; ZIP64_END_LEN])>, ZipProblem> {
    let mut ends: Vec<(u64, [u8; ZIP64_END_LEN])> = Vec::new();
    for at in [Some(declared), locator_at.checked_sub(ZIP64_END_LEN as u64)].into_iter().flatten() {
        let Some(found) = window.get(reader, at, ZIP64_END_LEN, 0)? else { continue };
        // Its length field counts what comes after that field.
        let ends_at = at.checked_add(12).and_then(|from| from.checked_add(u64_at(found, 4)));
        if found.starts_with(ZIP64_END) && ends_at == Some(locator_at) && ends.iter().all(|(known, _)| *known != at) {
            ends.push((at, found.try_into().expect("the length asked for")));
        }
    }
    Ok(ends)
}

/// What it is, if nothing in it looks like an end record.
fn without_an_end(reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow, archive_len: u64) -> Result<ZipProblem, ZipProblem> {
    Ok(match window.get(reader, 0, 4, 0)? {
        Some(b"PK\x03\x04" | b"PK\x07\x08") => ZipProblem::Malformed {
            what: "it begins like a zip, but its directory, which is at the end, is missing: the file is probably cut short".to_owned(),
            at: archive_len,
        },
        _ => ZipProblem::NotAZip,
    })
}

fn shorter_than_it_was(archive_len: u64) -> ZipProblem {
    ZipProblem::Malformed { what: "the file is shorter than it was when the job began".to_owned(), at: archive_len }
}

fn malformed<T>(what: String, at: u64) -> Result<T, ZipProblem> {
    Err(ZipProblem::Malformed { what, at })
}
