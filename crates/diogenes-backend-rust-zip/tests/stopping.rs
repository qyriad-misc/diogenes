//! Trouble that is not the archive's: a disk that fails, a job that is
//! cancelled, a file that changes while it is open. None of it may be reported
//! as a malformed zip (0016 item 1).

use std::io::{self, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use diogenes_archive::{
    ArchiveBackend, ArchiveError, ArchiveSource, ArchiveSourceReader, BackendAttemptError, JobCancelled, JobChildToken, JobStageContext,
    JobStageControl, JobSyscallToken,
};
use diogenes_archive_model::{ArchiveOpenOptions, BackendRefusal};
use diogenes_backend_rust_zip::RustZipBackend;
use diogenes_job_model::{JobPromptAnswer, JobPromptQuestion, JobSyscall, JobSyscallSite, JobTimestamp, JobWireOsString, JobWirePath};
use diogenes_job_proto::JobDiagnostic;

const PLAIN: &[u8] = include_bytes!("../../../tests/corpus/zip/plain.zip");
/// Whoever looks for its end finds two and has to read for both.
const TWO_ENDS: &[u8] = include_bytes!("../../../tests/corpus/zip/two-ends.zip");

/// An archive whose bytes can change, and whose every read after the first
/// `reads_left` fails as a disk does.
#[derive(Debug, Clone)]
struct ShakySource {
    bytes: Arc<Mutex<Vec<u8>>>,
    len: u64,
    reads_left: Arc<AtomicU32>,
}

impl ShakySource {
    fn new(reads_left: u32) -> Self {
        Self::of(PLAIN, reads_left)
    }

    fn of(archive: &[u8], reads_left: u32) -> Self {
        Self { bytes: Arc::new(Mutex::new(archive.to_vec())), len: archive.len() as u64, reads_left: Arc::new(AtomicU32::new(reads_left)) }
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
        if self.source.reads_left.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1)).is_err() {
            return Err(ArchiveError::io(site(), &io::Error::other("host is down")).into());
        }
        let count = self.source.bytes.lock().unwrap().get(self.at..).unwrap_or_default().read(buffer)?;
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
    Ok(session.list(&mut |_| ControlFlow::Continue(()), cx)?.entries)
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
    assert!(matches!(&refused, Err(BackendAttemptError::Refused(BackendRefusal::Malformed { what, .. })) if what.contains("ends twice")), "{refused:?}");
    assert!(reads > 3, "it takes only {reads} reads");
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
