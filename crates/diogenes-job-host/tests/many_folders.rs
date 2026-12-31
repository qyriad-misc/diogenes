//! An archive that has many times more folders made than it has entries, cancelled on the way
//! (0036 §5, §7 test 3): whatever was made is taken back, however long it takes, by both hosts.
//!
//! What the engine does for that is tested there, call by call, and that the host does not end a
//! worker that is at it, in `worker_process.rs`. This is the whole of it as it happens. In
//! memory it takes less than the three seconds after which a job used to be given up on; on the
//! disks of the hosted Windows and macOS runners it is to take what it takes.

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use diogenes_archive_model::{ArchiveOwnHeaders, EntrySelection, OwnHeaderComparisonEnd};
use diogenes_job_host::{InProcessJobHost, JobHost, WorkerProcessJobHost};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome, JobState, JobUnlistedFolderLimit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome, JobArchiveHold, JobDiagnostic, JobEvent, JobKind, JobSpec, JobTuning};

use processes::{Folder, Heard, Listener, names_in, worker, zip};
use shared::{backend, chain, list_spec, wire};

/// Folders in each other, below each of the topmost. As deep as a path can say: the systems
/// have different ideas of that.
const DEEP: usize = if cfg!(target_os = "macos") { 380 } else { 1901 };
/// Fewer where one takes milliseconds: 3.3 of them to make each, on the hosted Windows runner.
const TOPMOST: usize = if cfg!(windows) { 5 } else { 98_852 / DEEP };

/// Past the test harness, which keeps what a passing test prints to itself.
#[expect(clippy::explicit_write, reason = "`eprintln!` is what the harness keeps")]
fn observed(what: &str) {
    writeln!(std::io::stderr(), "observed: {what}").unwrap();
}

/// Where a hundred thousand folders can be made and removed in seconds. A disk may take
/// minutes, as the one of the machine that this was written on did, and which it is does not
/// matter here; elsewhere it is the system's folder for such things.
#[derive(Debug)]
struct Destination(PathBuf);

impl Destination {
    fn new() -> Self {
        let in_memory = Path::new("/dev/shm");
        let beside = if in_memory.is_dir() { in_memory.to_owned() } else { std::env::temp_dir() };
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let folder = beside.join(format!("diogenes-many-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(folder.join("theirs")).unwrap();
        Self(folder)
    }
}

impl Drop for Destination {
    fn drop(&mut self) {
        // The standard library's own would hold each folder of a way that was left open.
        let _ = diogenes_job_engine::remove_staged(&self.0);
    }
}

fn topmost(number: usize) -> String {
    format!("{number:03}")
}

/// As anybody's job is: with the patience that is the default. Whoever starts it knows how many it makes.
fn extraction(folder: &Folder, destination: &Path) -> JobSpec {
    let archive = folder.join("folders.zip");
    let way = "/d".repeat(DEEP - 1);
    let entries: Vec<_> = (0..TOPMOST).map(|number| zip::Entry::file(format!("{}{way}/f", topmost(number)), "")).collect();
    std::fs::write(&archive, zip::Zip::of(entries).bytes()).unwrap();
    let kind = JobKind::Extract { archive: wire(&archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(destination) };
    JobSpec { kind, tuning: JobTuning { unlisted_folders: JobUnlistedFolderLimit::Unlimited, ..JobTuning::default() }, ..list_spec(&archive, chain([backend("rust-zip")], vec![])) }
}

#[derive(Debug, PartialEq, Eq)]
struct Ended {
    states: Vec<JobState>,
    degraded: Vec<String>,
    end: ArchiveJobEnd,
}

/// Cancelled when the folder `at` is there. How many things were removed, and in what time, by
/// itself: they are another number each time.
fn cancelled_at(at: usize, host: &dyn JobHost, spec: &JobSpec, destination: &Path) -> (Ended, u64, Duration) {
    let (observer, heard) = Listener::new();
    let job = host.start(spec.clone(), observer);
    let (mut states, mut degraded, mut removed, mut cleans_since) = (Vec::new(), Vec::new(), 0, Instant::now());
    loop {
        match heard.recv_timeout(Duration::from_secs(300)).expect("it goes on or ends") {
            Heard::Event(JobEvent::StateChanged(state)) => {
                if state == JobState::Running {
                    // It says nothing of folders on the way.
                    let since = Instant::now();
                    while !destination.join(topmost(at)).exists() {
                        assert!(since.elapsed() < Duration::from_secs(600), "folder {at} is not made");
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    job.cancel();
                }
                if state == JobState::CleaningUp {
                    cleans_since = Instant::now();
                }
                states.push(state);
            }
            Heard::Event(JobEvent::Diagnostic(JobDiagnostic::GuaranteeDegraded { because })) => degraded.push(because),
            Heard::Event(_) => {}
            Heard::Progress(progress) => removed = progress.removed,
            Heard::Ended(end) => return (Ended { states, degraded, end }, removed, cleans_since.elapsed()),
        }
    }
}

#[test]
fn a_job_that_is_cancelled_takes_back_every_folder_it_made_under_both_hosts() {
    let (folder, destination) = (Folder::new(), Destination::new());
    let spec = extraction(&folder, &destination.0);
    let config = folder.config(worker());
    let hosts: [(&str, &dyn JobHost); 2] = [("in the app", &InProcessJobHost::with(config.clone())), ("in a worker", &WorkerProcessJobHost::with(config))];
    let ended = hosts.map(|(place, host)| {
        let (ended, removed, took) = cancelled_at(TOPMOST / 2, host, &spec, &destination.0);
        observed(&format!("{place}, {removed} things were taken back in {took:.1?}"));
        assert_eq!(names_in(&destination.0), ["theirs"], "{place}: {ended:?}");
        assert!(removed as usize >= (TOPMOST / 2 - 1) * DEEP, "{place}: {removed}");
        assert_eq!(folder.journals(), [""; 0], "{place}");
        ended
    });
    let [here, there] = ended;
    assert_eq!(here, there);
    assert_eq!(here.states, [JobState::Planning, JobState::Running, JobState::Cancelling, JobState::CleaningUp], "never `Stalled`");
    // It read no entry, whose own header it would have compared.
    let own_headers = ArchiveOwnHeaders::Compared { entries: 0, disagree: Default::default(), end: OwnHeaderComparisonEnd::Finished };
    let nothing = ArchiveJobOutcome::cancelled(JobCommitReport::default(), vec![], vec![], ArchiveJobFindings { changed: None, own_headers });
    assert_eq!((here.end, here.degraded), (ArchiveJobEnd::reported(nothing), vec![]));
}

/// 0036 "Deferred", 4: what removing many folders takes where this runs.
#[test]
fn how_long_it_takes_to_take_back_many_folders() {
    let (folder, destination) = (Folder::new(), Destination::new());
    let spec = extraction(&folder, &destination.0);
    let begun = Instant::now();
    let (ended, removed, took) = cancelled_at(TOPMOST - 1, &WorkerProcessJobHost::with(folder.config(worker())), &spec, &destination.0);
    observed(&format!("{}: {removed} things were taken back in {took:.1?}, {:.1?} after the job began", std::env::consts::OS, begun.elapsed()));
    assert!(matches!(ended.end.end, JobEnd::Reported(JobOutcome::Cancelled { .. })), "{ended:?}");
}
