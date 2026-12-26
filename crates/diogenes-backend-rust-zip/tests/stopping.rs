//! Trouble that is not the archive's: a disk that fails, a job that is
//! cancelled, a file that changes while it is open. None of it may be reported
//! as a malformed zip (0016 item 1).

use std::io::{self, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use diogenes_archive::{
    ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSession, ArchiveSource, ArchiveSourceReader, BackendAttemptError, JobCancelled, JobChildToken, JobStageContext,
    JobStageControl, JobSyscallToken, OwnHeaderComparison,
};
use diogenes_archive_model::{ArchiveOpenOptions, ArchiveReadingChoice, EntryDisagreementCounts, EntryOwnHeaderDisagreement, EntryRecord, EntryRef};
use diogenes_backend_rust_zip::RustZipBackend;
use diogenes_job_model::{JobPromptAnswer, JobPromptQuestion, JobSyscall, JobSyscallSite, JobTimestamp, JobWireOsString, JobWirePath};
use diogenes_job_proto::JobDiagnostic;

const DEFLATED: &[u8] = include_bytes!("../../../tests/corpus/zip/deflate.zip");
const PLAIN: &[u8] = include_bytes!("../../../tests/corpus/zip/plain.zip");
/// Whoever looks for its end finds two and has to read for both.
const TWO_ENDS: &[u8] = include_bytes!("../../../tests/corpus/zip/two-ends.zip");

/// An archive whose bytes can change, and whose every read after the first
/// `reads_left` goes wrong: it fails as a disk does, if nothing else is said.
#[derive(Debug, Clone)]
struct ShakySource {
    bytes: Arc<Mutex<Vec<u8>>>,
    len: u64,
    reads_left: Arc<AtomicU32>,
    then: ShakyTrouble,
}

#[derive(Debug, Clone)]
enum ShakyTrouble {
    Fails(ArchiveError),
    /// As if somebody had cut it off here, after it was opened.
    EndsAt(usize),
}

impl ShakySource {
    fn new(reads_left: u32) -> Self {
        Self::of(PLAIN, reads_left)
    }

    fn of(archive: &[u8], reads_left: u32) -> Self {
        Self { bytes: Arc::new(Mutex::new(archive.to_vec())), len: archive.len() as u64, reads_left: Arc::new(AtomicU32::new(reads_left)), then: ShakyTrouble::Fails(ArchiveError::io(site(), &io::Error::other("host is down"))) }
    }
}

impl ArchiveSource for ShakySource {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(ShakyReader { source: self.clone(), at: 0 }))
    }

    fn local_path(&self) -> Option<&Path> {
        None
    }

    fn len(&self) -> u64 {
        self.len
    }

    fn modified(&self) -> Option<JobTimestamp> {
        None
    }
}

#[derive(Debug)]
struct ShakyReader {
    source: ShakySource,
    at: usize,
}

fn site() -> JobSyscallSite {
    JobSyscallSite { call: JobSyscall::Read, path: JobWirePath { os: JobWireOsString::from_os_str("a.zip".as_ref()), access_grant: None } }
}

impl Read for ShakyReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let is_well = self.source.reads_left.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1)).is_ok();
        let bytes = self.source.bytes.lock().unwrap();
        let bytes = match &self.source.then {
            ShakyTrouble::Fails(error) if !is_well => return Err(error.clone().into()),
            ShakyTrouble::EndsAt(end) if !is_well => &bytes[..*end],
            _ => &bytes[..],
        };
        let count = bytes.get(self.at..).unwrap_or_default().read(buffer)?;
        self.at += count;
        Ok(count)
    }
}

impl Seek for ShakyReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let SeekFrom::Start(at) = to else { unimplemented!("nothing here seeks from elsewhere") };
        self.at = at as usize;
        Ok(at)
    }
}

impl ArchiveSourceReader for ShakyReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        self.source.open_seekable()
    }
}

/// Cancels at a checkpoint: the first after `left` that go through.
#[derive(Debug)]
struct CancelsAfter {
    left: AtomicU32,
}

impl JobStageControl for CancelsAfter {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        self.left.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1)).map(drop).map_err(|_| JobCancelled)
    }

    fn entering(&self, _: JobSyscallSite) -> JobSyscallToken {
        JobSyscallToken(0)
    }

    fn left(&self, _: JobSyscallToken) {}

    fn ask(&self, _: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        panic!("nothing in a listing is a question")
    }

    fn note(&self, _: JobDiagnostic) {}

    fn child_started(&self, _: u32) -> JobChildToken {
        JobChildToken(0)
    }

    fn child_reaped(&self, _: JobChildToken) {}
}

fn cancels_after(left: u32) -> JobStageContext {
    JobStageContext::new(Arc::default(), Arc::new(CancelsAfter { left: AtomicU32::new(left) }))
}

/// Opens and lists, as one: the first thing that goes wrong, or the number of
/// entries.
fn go_through(source: &ShakySource, cx: &JobStageContext) -> Result<u64, BackendAttemptError> {
    let mut session = RustZipBackend.open(source, &ArchiveOpenOptions::default(), cx)?;
    Ok(session.list(&mut |_| ControlFlow::Continue(()), cx)?.seal.entries)
}

#[test]
fn a_failing_disk_is_reported_as_one_wherever_it_fails() {
    let failed = BackendAttemptError::Io { site: site(), error: "host is down".to_owned() };
    let mut reads = 0;
    while let Err(error) = go_through(&ShakySource::new(reads), &JobStageContext::detached()) {
        assert_eq!(error, failed, "after {reads} reads");
        reads += 1;
    }
    assert!(reads > 3, "it takes only {reads} reads");
}

/// Also when it fails while looking for a second end, where whatever is wrong with
/// a record that only looks like one is not trouble.
#[test]
fn a_disk_that_fails_while_the_end_is_looked_for_does_not_settle_which_it_is() {
    let failed = BackendAttemptError::Io { site: site(), error: "host is down".to_owned() };
    let mut reads = 0;
    let refused = loop {
        match go_through(&ShakySource::of(TWO_ENDS, reads), &JobStageContext::detached()) {
            Err(error) if error == failed => reads += 1,
            other => break other,
        }
    };
    assert!(matches!(&refused, Err(BackendAttemptError::Disputed(dispute)) if dispute.readings.len() == 2), "{refused:?}");
    assert!(reads > 3, "it takes only {reads} reads");
}

/// 0031 item 1.4: trouble that would be a refusal of an archive with one directory, met
/// anywhere after a second one was found, is no refusal of a disputed one. It takes out
/// the reading it was met in.
#[test]
fn whatever_else_goes_wrong_after_a_dispute_was_found_is_not_a_refusal() {
    let troubles = [
        ShakyTrouble::Fails(ArchiveError::FacilityFailed { what: "it gave up".to_owned() }),
        ShakyTrouble::Fails(ArchiveError::Damaged { what: "it makes no sense".to_owned() }),
        ShakyTrouble::EndsAt(0),
        ShakyTrouble::EndsAt(300),
    ];
    // More in front than is read at once to find the ends, so that each is looked up. And
    // the same with a third end in front of the two, which is looked at when the dispute
    // has been found, and leads nowhere.
    const FIRST_END: usize = 471;
    let padded = |extra_end: &[u8]| {
        let mut archive = [&[0; 70_000], &TWO_ENDS[..FIRST_END], extra_end, &TWO_ENDS[FIRST_END..]].concat();
        // Its length and its place, both of which lead there again.
        let says_at = 70_000 + FIRST_END + extra_end.len() + 12;
        assert_eq!(archive[says_at..says_at + 8], [252u32, 219].map(u32::to_le_bytes).concat());
        archive[says_at..says_at + 8].copy_from_slice(&[252 + extra_end.len() as u32, 70_000 + 219].map(u32::to_le_bytes).concat());
        archive
    };
    let after = (TWO_ENDS.len() - FIRST_END) as u16;
    let three_ends = padded(&[b"PK\x05\x06\0\0\0\0\x01\0\x01\0\x07\0\0\0\x07\0\0\0", &after.to_le_bytes()[..]].concat());

    /// How often it could read before the trouble began, for the trouble to be no refusal.
    fn reads_until_disputed(archive: &[u8], trouble: &ShakyTrouble, reading: ArchiveReadingChoice) -> u32 {
        let mut offered = Vec::new();
        for reads in 0.. {
            let source = ShakySource { then: trouble.clone(), ..ShakySource::of(archive, reads) };
            let opened = RustZipBackend.open(&source, &ArchiveOpenOptions { reading, ..Default::default() }, &JobStageContext::detached());
            let is_through = source.reads_left.load(Ordering::Relaxed) > 0;
            match opened {
                Err(BackendAttemptError::Disputed(dispute)) => offered.push((dispute.readings.len(), reads)),
                Ok(_) if reading == ArchiveReadingChoice::Preferred => offered.push((usize::MAX, reads)),
                Err(BackendAttemptError::Refused(_)) if offered.is_empty() => {}
                other => panic!("after {reads} reads, {trouble:?}: {:?}", other.map(|_| "opened")),
            }
            if is_through {
                break;
            }
        }
        assert_eq!(offered[0].0, 0, "it went wrong while the first reading was tried, {trouble:?}: {offered:?}");
        assert!(offered.is_sorted(), "{trouble:?}: {offered:?}");
        offered[0].1
    }

    for trouble in troubles {
        for reading in [ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred] {
            reads_until_disputed(TWO_ENDS, &trouble, reading);
            let of_two = reads_until_disputed(&padded(b""), &trouble, reading);
            assert_eq!(reads_until_disputed(&three_ends, &trouble, reading), of_two, "a third end changes nothing about it: {trouble:?}");
        }
    }
}

#[test]
fn a_cancelled_job_is_cancelled_wherever_it_is() {
    let mut checkpoints = 0;
    while let Err(error) = go_through(&ShakySource::new(u32::MAX), &cancels_after(checkpoints)) {
        assert_eq!(error, BackendAttemptError::Cancelled, "at checkpoint {checkpoints}");
        checkpoints += 1;
    }
    assert!(checkpoints >= 2 * 3, "one for each entry, each time: {checkpoints}");
}

#[test]
fn a_file_that_changes_while_it_is_open_is_an_error_and_not_a_shorter_listing() {
    let source = ShakySource::new(u32::MAX);
    let cx = JobStageContext::detached();
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();

    for changed in [vec![0; PLAIN.len()], Vec::new()] {
        *source.bytes.lock().unwrap() = changed;
        let error = session.list(&mut |_| ControlFlow::Continue(()), &cx).unwrap_err();
        assert!(matches!(&error, ArchiveError::Damaged { what } if what.contains("when it was opened")), "{error}");
    }
}

#[test]
fn a_listing_that_was_stopped_has_no_seal() {
    let cx = JobStageContext::detached();
    let mut session = RustZipBackend.open(&ShakySource::new(u32::MAX), &ArchiveOpenOptions::default(), &cx).unwrap();
    let mut seen = 0;
    let mut two = |_| {
        seen += 1;
        if seen == 2 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    };
    assert_eq!(session.list(&mut two, &cx), Err(ArchiveError::ListingStopped));
    assert_eq!(seen, 2);
}

// ---- comparing own headers --------------------------------------------------------------

/// Nobody takes it for the archive's fault, and whoever stops it is obeyed at each entry.
#[test]
fn a_comparison_ends_where_the_disk_fails_or_somebody_stops_it() {
    let source = ShakySource::new(u32::MAX);
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let mut compare = |reads, cx: &JobStageContext, most: u32| {
        source.reads_left.store(reads, Ordering::Relaxed);
        let mut seen = 0;
        let mut count = |ordinal, disagrees: EntryOwnHeaderDisagreement| {
            assert!(ordinal == u64::from(seen) && !disagrees.is_any());
            seen += 1;
            if seen == most { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
        };
        (session.compare_own_headers(&mut count, cx), seen)
    };
    let mut reads = 0;
    let ended = loop {
        match compare(reads, &JobStageContext::detached(), u32::MAX) {
            (Err(error), _) => assert_eq!(error, ArchiveError::Io { site: site(), error: "host is down".to_owned() }, "after {reads} reads"),
            ended => break ended,
        }
        reads += 1;
    };
    assert_eq!(ended, (Ok(OwnHeaderComparison::Finished), 3));
    assert!(reads > 1, "it takes only {reads} reads");
    for checkpoints in 0..3 {
        assert_eq!(compare(u32::MAX, &cancels_after(checkpoints), u32::MAX), (Err(ArchiveError::Cancelled), checkpoints));
        assert_eq!(compare(u32::MAX, &JobStageContext::detached(), checkpoints + 1), (Err(ArchiveError::ListingStopped), checkpoints + 1));
    }
}

/// Between the listing and somebody's wanting an entry, with the archive open all the while. Its
/// own header is read when it is wanted, so what that says then is what counts.
#[test]
fn a_header_that_changes_after_the_listing_is_met_when_its_entry_is_read() {
    let source = ShakySource::new(u32::MAX);
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let entries = listed(&mut *session);
    // `folder/` is 30 + 7 bytes and what extra fields it has.
    let header = PLAIN.windows(4).enumerate().filter(|(_, bytes)| bytes == b"PK\x03\x04").nth(1).unwrap().0;
    source.bytes.lock().unwrap()[header + 30] ^= 1;
    let mut read = |entry| {
        let reader = session.indexed().unwrap();
        let read = reader.open_entry(&entries[entry], &ArchiveSecrets::NotAsked).map(|mut data| io::copy(&mut data, &mut io::sink()).map_err(ArchiveError::from_read_error));
        (read, reader.own_headers_met())
    };
    let other_name = EntryDisagreementCounts { name: 1, ..Default::default() };
    assert_eq!(read(1), (Ok(Ok(7)), (1, other_name)));
    source.bytes.lock().unwrap()[header] ^= 1;
    let (read, met) = read(1);
    assert!(matches!(read, Err(ArchiveError::Damaged { what }) if what.contains("there is no header")));
    assert_eq!(met, (2, EntryDisagreementCounts { absent: 1, ..other_name }));
}

// ---- reading ----------------------------------------------------------------------------

fn listed(session: &mut dyn ArchiveSession) -> Vec<EntryRef> {
    let mut entries = Vec::new();
    let mut keep = |record: EntryRecord| {
        entries.push(EntryRef { ordinal: record.ordinal, check: record.check });
        ControlFlow::Continue(())
    };
    session.list(&mut keep, &JobStageContext::detached()).unwrap();
    entries
}

/// The first thing that goes wrong in reading all, one by one and then in one pass, or the
/// number of bytes.
fn read_everything(mut session: Box<dyn ArchiveSession>, entries: &[EntryRef]) -> Result<u64, ArchiveError> {
    let mut bytes = 0;
    for entry in entries {
        let mut data = session.indexed().unwrap().open_entry(entry, &ArchiveSecrets::NotAsked)?;
        bytes += io::copy(&mut data, &mut io::sink()).map_err(ArchiveError::from_read_error)?;
    }
    let mut reader = session.into_sequential()?;
    while let Some((_, data)) = reader.next_entry(&ArchiveSecrets::NotAsked)? {
        bytes += io::copy(data, &mut io::sink()).map_err(ArchiveError::from_read_error)?;
    }
    Ok(bytes)
}

/// Not as damage to the entry: another try may do better, and only then is somebody asked.
#[test]
fn a_disk_that_fails_under_an_entry_is_reported_as_one_wherever_it_fails() {
    let source = ShakySource::of(DEFLATED, u32::MAX);
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let entries = listed(&mut *session);
    let mut reads = 0;
    let bytes = loop {
        let clone = session.try_clone().unwrap();
        source.reads_left.store(reads, Ordering::Relaxed);
        let read = read_everything(clone, &entries);
        source.reads_left.store(u32::MAX, Ordering::Relaxed);
        match read {
            Err(error) => assert_eq!(error, ArchiveError::Io { site: site(), error: "host is down".to_owned() }, "after {reads} reads"),
            Ok(bytes) => break bytes,
        }
        reads += 1;
    };
    assert_eq!(bytes, 2 * (3 * 21 + 2 * 1984));
    assert!(reads > 2 * 5, "one for each entry that has data, each time: {reads}");
}

#[test]
fn a_file_that_shrinks_under_an_entry_is_damage_and_not_an_end() {
    let source = ShakySource::of(DEFLATED, u32::MAX);
    let mut session = RustZipBackend.open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let entries = listed(&mut *session);
    let mut data = session.indexed().unwrap().open_entry(&entries[1], &ArchiveSecrets::NotAsked).unwrap();
    source.bytes.lock().unwrap().truncate(200);
    let error = io::copy(&mut data, &mut io::sink()).map_err(ArchiveError::from_read_error).unwrap_err();
    assert!(matches!(&error, ArchiveError::Damaged { what } if what.contains("the file ends")), "{error}");
}

/// Compressed data can go on for as long as it likes and make nothing: here a million
/// blocks that are empty. One read goes through them all, so it has to look for a
/// cancel by itself.
#[test]
fn a_cancel_is_heard_inside_a_single_read() {
    let empty_blocks = b"\0\0\0\xff\xff".repeat(1_000_000);
    let len = empty_blocks.len() as u32;
    let header = [b"PK\x03\x04\x14\0\0\0\x08\0\0\0\0\0\0\0\0\0", &len.to_le_bytes()[..], b"\x01\0\0\0\x01\0\0\0f"].concat();
    let record = [b"PK\x01\x02\x14\0\x14\0\0\0\x08\0\0\0\0\0\0\0\0\0", &len.to_le_bytes()[..], b"\x01\0\0\0\x01\0", &[0; 16], b"f"].concat();
    let directory_at = (header.len() + empty_blocks.len()) as u32;
    let end = [b"PK\x05\x06\0\0\0\0\x01\0\x01\0", &(record.len() as u32).to_le_bytes()[..], &directory_at.to_le_bytes(), b"\0\0"].concat();
    let archive = [header, empty_blocks, record, end].concat();

    let ends = |checkpoints| {
        let mut session = RustZipBackend.open(&ShakySource::of(&archive, u32::MAX), &ArchiveOpenOptions::default(), &cancels_after(checkpoints)).unwrap();
        let [entry] = &listed(&mut *session)[..] else { panic!("one entry") };
        let mut data = session.indexed().unwrap().open_entry(entry, &ArchiveSecrets::NotAsked).unwrap();
        data.read(&mut [0; 16]).map_err(ArchiveError::from_read_error).unwrap_err()
    };
    assert!(matches!(ends(u32::MAX), ArchiveError::Damaged { what } if what.contains("ends after 0 bytes")));
    // Some are for opening it. Five megabytes are 39 pieces.
    for checkpoints in [10, 20, 30] {
        assert_eq!(ends(checkpoints), ArchiveError::Cancelled, "after {checkpoints}");
    }
}
