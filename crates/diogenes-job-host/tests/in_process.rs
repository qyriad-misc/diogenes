//! Jobs in this process: that nothing a job does holds up whoever started it,
//! and that both hosts will tell the same story.

#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diogenes_archive_model::ArchiveOwnHeaders;
use diogenes_job_host::{InProcessJobHost, JobHost};
use diogenes_job_model::{
    JobCommand, JobEnd, JobIsolation, JobIsolationReason, JobOutcome, JobProgressSnapshot, JobPromptAnswer, JobPromptId, JobTotal, JobWorkerExit,
};
#[cfg(unix)]
use diogenes_job_model::{JobState, JobSyscall};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, ArchiveJobFindings, ArchiveJobOutcome, JobDiagnostic, JobEvent, JobObserver, JobSpec, diagnosis_of_end};

#[cfg(unix)]
use shared::TemporaryFile;
use shared::{backend, chain, check_transcript, corpus, list_spec, wire};

fn found_nothing() -> ArchiveJobFindings {
    ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared }
}

/// What an engine says that was told to stop at once.
fn cancelled() -> ArchiveJobOutcome {
    ArchiveJobOutcome::cancelled(Default::default(), vec![], vec![], found_nothing())
}

/// What an observer hears, in order, and on which thread.
#[derive(Debug)]
#[expect(clippy::large_enum_variant, reason = "a test makes a few dozen")]
enum Heard {
    Progress(JobProgressSnapshot),
    Event(JobEvent),
    Ended(ArchiveJobEnd),
}

#[derive(Debug)]
struct ForwardingObserver(Mutex<Sender<(String, Heard)>>);

impl ForwardingObserver {
    fn new() -> (Arc<Self>, Receiver<(String, Heard)>) {
        let (sender, receiver) = channel();
        (Arc::new(Self(Mutex::new(sender))), receiver)
    }

    fn forward(&self, heard: Heard) {
        let thread = std::thread::current().name().unwrap().to_owned();
        let _ = self.0.lock().unwrap().send((thread, heard));
    }
}

impl JobObserver for ForwardingObserver {
    fn progress(&self, snap: &JobProgressSnapshot) {
        self.forward(Heard::Progress(snap.clone()));
    }

    fn event(&self, event: &JobEvent) {
        self.forward(Heard::Event(event.clone()));
    }

    fn ended(&self, end: &JobEnd, archive: Option<&ArchiveJobEnding>) {
        self.forward(Heard::Ended(ArchiveJobEnd { end: end.clone(), archive: archive.cloned() }));
    }
}

fn zip_spec(archive: &Path) -> JobSpec {
    list_spec(archive, chain([backend("rust-zip")], vec![]))
}

fn events(heard: Receiver<(String, Heard)>) -> Vec<JobEvent> {
    heard.into_iter().filter_map(|(_, heard)| if let Heard::Event(event) = heard { Some(event) } else { None }).collect()
}

/// The transcript is the engine's own (`diogenes-job-engine/tests/list.rs`), and
/// is what roadmap package M2.A holds the worker's host to.
#[test]
fn a_real_zip_is_listed_as_the_transcript_says_and_the_end_comes_last_and_once() {
    let archive = corpus().join("zip/dup.zip");
    let (observer, heard) = ForwardingObserver::new();
    let handle = InProcessJobHost::new().start(zip_spec(&archive), observer.clone());
    let end = handle.wait();
    drop(observer);

    let heard: Vec<(String, Heard)> = heard.try_iter().collect();
    assert!(heard.iter().all(|(thread, _)| thread == "job-00000000000000000123456789abcdef/control"), "never on the caller's thread");
    let is_end = |heard: &(String, Heard)| matches!(heard.1, Heard::Ended(_));
    assert_eq!(heard.iter().position(is_end), Some(heard.len() - 1));

    let mut told = Vec::new();
    let mut last_progress = None;
    for (_, heard) in heard {
        match heard {
            Heard::Event(event) => told.push(event),
            Heard::Progress(snapshot) => last_progress = Some(snapshot),
            Heard::Ended(told) => assert_eq!(told, end),
        }
    }
    assert_eq!(told[0], JobEvent::Hosted { isolation: JobIsolation::InProcess, reason: JobIsolationReason::DefaultPolicy });
    let Some(JobEvent::Finished(outcome)) = told.last() else { panic!("{told:?}") };
    assert_eq!(end, ArchiveJobEnd::reported(outcome.clone()), "both sides of it");
    assert_eq!(handle.progress(), last_progress.unwrap());
    assert_eq!(handle.progress().entries.total, JobTotal::Known(2));
    assert_eq!(handle.wait(), end, "as often as it is asked");
    // The job is over; these reach nobody.
    handle.cancel();
    handle.resume();
    check_transcript("list-zip.txt", &wire(&archive), &told);
}

#[test]
fn a_caller_who_wanted_a_process_is_told_that_it_did_not_get_one() {
    let start = |isolation| {
        let (observer, heard) = ForwardingObserver::new();
        InProcessJobHost::new().start(JobSpec { isolation, ..zip_spec(&corpus().join("zip/dup.zip")) }, observer).wait();
        events(heard)
    };

    let hosted = |reason| JobEvent::Hosted { isolation: JobIsolation::InProcess, reason };
    assert_eq!(start(Some(JobIsolation::InProcess))[0], hosted(JobIsolationReason::CallerOverride));
    let events = start(Some(JobIsolation::WorkerProcess));
    assert_eq!(events[0], hosted(JobIsolationReason::DefaultPolicy));
    assert!(matches!(&events[1], JobEvent::Diagnostic(JobDiagnostic::GuaranteeDegraded { because }) if because.contains("process of its own")));
}

/// Whatever the engine does, or does not.
#[test]
fn an_engine_that_is_stuck_holds_up_nobody() {
    let (let_go, stuck) = channel::<()>();
    let stuck = Mutex::new(stuck);
    let host = InProcessJobHost::running(move |_, _| {
        let _ = stuck.lock().unwrap().recv();
        cancelled()
    });

    let (observer, heard) = ForwardingObserver::new();
    let before = Instant::now();
    let handle = host.start(zip_spec(Path::new("nowhere")), observer);
    handle.pause();
    handle.cancel();
    assert_eq!(handle.progress().entries.total, JobTotal::Unknown);
    assert!(before.elapsed() < Duration::from_millis(500), "{:?}", before.elapsed());

    drop(let_go);
    assert!(matches!(handle.wait().end, JobEnd::Reported(JobOutcome::Cancelled { .. })));
    assert_eq!(heard.iter().count(), 2, "that it is hosted, and its end");
}

/// A disk that does not answer, with a real system call that never returns:
/// opening a FIFO that nobody writes to. The observer goes on hearing, the cancel
/// is acknowledged, and the job ends although its thread does not.
#[cfg(unix)]
#[test]
fn an_open_that_never_returns_is_abandoned_where_it_is() {
    let fifo = TemporaryFile::named("fifo.zip");
    assert!(std::process::Command::new("mkfifo").arg(&fifo.0).status().unwrap().success());
    let mut spec = zip_spec(&fifo.0);
    spec.tuning.stall_after = Duration::from_millis(50);

    let (observer, heard) = ForwardingObserver::new();
    let handle = InProcessJobHost::new().start(spec, observer);
    let is_stalled = |(_, heard): &(String, Heard)| matches!(heard, Heard::Event(JobEvent::StateChanged(JobState::Stalled { .. })));
    assert!(heard.iter().any(|heard| is_stalled(&heard)));

    let before = Instant::now();
    handle.cancel();
    let (_, acknowledged) = heard.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(matches!(acknowledged, Heard::Event(JobEvent::StateChanged(JobState::Cancelling))), "{acknowledged:?}");
    let acknowledged_after = before.elapsed();

    let JobEnd::Reported(JobOutcome::Cancelled { abandoned, .. }) = handle.wait().end else { panic!() };
    println!("cancel acknowledged after {acknowledged_after:?}, ended after {:?}", before.elapsed());
    let site = &abandoned[0].site;
    assert_eq!((site.call, &site.path), (JobSyscall::Open, &wire(&fifo.0)));

    // Let the thread go: a writer that comes and leaves.
    drop(std::fs::OpenOptions::new().write(true).open(&fifo.0).unwrap());
}

/// 0014 item 2: named. That a backend's panic comes out of the engine like this is
/// `diogenes-job-engine/tests/list.rs`'s to show, where there are fake backends.
#[test]
fn a_backend_that_panics_ends_its_job_and_not_the_app() {
    let host = InProcessJobHost::running(|_, link| {
        for candidate in ["innocent", "faulty"].map(backend) {
            link.emit(JobEvent::Diagnostic(JobDiagnostic::BackendAttempting { candidate }));
        }
        panic!("index out of bounds: the len is 3 but the index is {}", 7)
    });
    let (observer, heard) = ForwardingObserver::new();
    let end = host.start(zip_spec(Path::new("nowhere")), observer).wait();

    let (JobEnd::WorkerDied { exit, stderr_tail, .. }, Some(ArchiveJobEnding::WorkerDied { candidate, last_entry })) = (&end.end, &end.archive) else { panic!("{end:?}") };
    assert_eq!((exit, candidate, last_entry), (&JobWorkerExit::Code(101), &Some(backend("faulty")), &None));
    assert!(stderr_tail.contains("index is 7"), "{stderr_tail}");
    assert!(diagnosis_of_end(&end.end, end.archive.as_ref()).unwrap().contains("faulty"));
    assert_eq!(heard.try_iter().filter(|(_, heard)| matches!(heard, Heard::Ended(_))).count(), 1);
}

/// The last thing that was read is where to look for what killed it.
#[test]
fn a_backend_that_dies_half_way_is_told_with_its_last_entry() {
    let host = InProcessJobHost::running(|spec, link| {
        diogenes_job_engine::run_job(spec, link);
        panic!("one entry too many")
    });
    let (observer, _heard) = ForwardingObserver::new();
    let end = host.start(zip_spec(&corpus().join("zip/rev.zip")), observer).wait();
    let Some(ArchiveJobEnding::WorkerDied { last_entry: Some(last), .. }) = &end.archive else { panic!("{end:?}") };
    assert_eq!(last.decoded, "a.txt", "the last of its directory");
}

/// In order, and each as what it is.
#[test]
fn what_a_handle_is_told_arrives_at_the_job() {
    let (arrived, commands) = channel();
    let arrived = Mutex::new(arrived);
    let host = InProcessJobHost::running(move |_, link| {
        loop {
            match link.poll() {
                Some(command) => {
                    let is_last = command == JobCommand::Cancel;
                    arrived.lock().unwrap().send(command).unwrap();
                    if is_last {
                        return cancelled();
                    }
                }
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        }
    });
    let (observer, _heard) = ForwardingObserver::new();
    let handle = host.start(zip_spec(Path::new("nowhere")), observer);
    handle.pause();
    handle.answer(JobPromptId(7), JobPromptAnswer::Dismissed);
    handle.resume();
    handle.cancel();
    handle.wait();

    let answer = JobCommand::Answer { prompt: JobPromptId(7), answer: JobPromptAnswer::Dismissed };
    assert_eq!(commands.try_iter().collect::<Vec<_>>(), [JobCommand::Pause, answer, JobCommand::Resume, JobCommand::Cancel]);
}

/// An observer that breaks its own contract.
#[derive(Debug)]
struct PanickingObserver;

impl JobObserver for PanickingObserver {
    fn progress(&self, _: &JobProgressSnapshot) {}

    fn event(&self, event: &JobEvent) {
        assert!(!matches!(event, JobEvent::Planned { .. }), "the observer has a bug");
    }

    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {
        panic!("and another");
    }
}

#[test]
fn a_panic_in_the_observer_is_no_candidates_fault_and_nobody_waits_for_ever() {
    let end = InProcessJobHost::new().start(zip_spec(&corpus().join("zip/dup.zip")), Arc::new(PanickingObserver)).wait();
    assert!(matches!(&end.archive, Some(ArchiveJobEnding::WorkerDied { candidate: None, .. })), "{end:?}");
}

/// Dropping a handle is not a way to stop a job.
#[test]
fn a_job_goes_on_without_its_handle() {
    let (observer, heard) = ForwardingObserver::new();
    drop(InProcessJobHost::new().start(zip_spec(&corpus().join("zip/dup.zip")), observer));
    let end = heard.iter().find_map(|(_, heard)| if let Heard::Ended(end) = heard { Some(end) } else { None });
    assert!(matches!(end, Some(ArchiveJobEnd { end: JobEnd::Reported(JobOutcome::Completed { .. }), archive: Some(ArchiveJobEnding::Reported(_)) })));
}

/// What the host does after a job, it says in the log if it cannot: which file, and the system's reason. A person is told no more of it than that
/// something is left.
#[cfg(unix)]
mod cleaning_up {
    use diogenes_job_host::JobHostConfig;
    use diogenes_job_proto::{JobError, JobKind};

    use super::*;

    /// How a job ends, and what the log has of the cleaning up after it. `spoil` is given the state directory while the job runs.
    fn after(name: &str, destination: impl FnOnce(&Path) -> std::path::PathBuf, spoil: impl Fn(&Path) + Send + Sync + 'static, outcome: ArchiveJobOutcome) -> (ArchiveJobEnd, Vec<String>) {
        let folder = std::env::temp_dir().join(format!("diogenes-cleaning-up-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let state = folder.clone();
        let config = JobHostConfig { state_directory: Some(folder.clone()), ..JobHostConfig::default() };
        let host = InProcessJobHost::running_with(move |_, _| { spoil(&state); outcome.clone() }, config);
        let mut spec = zip_spec(Path::new("a.zip"));
        spec.kind = JobKind::Extract { archive: wire(Path::new("a.zip")), fingerprint: None, held_to: diogenes_job_proto::JobArchiveHold::NoDocument, selection: diogenes_archive_model::EntrySelection::All, destination: wire(&destination(&folder)) };
        let (observer, heard) = ForwardingObserver::new();
        let end = host.start(spec, observer).wait();
        let said = events(heard).into_iter().filter_map(|event| if let JobEvent::Diagnostic(JobDiagnostic::GuaranteeDegraded { because }) = event { Some(because) } else { None }).collect();
        std::fs::remove_dir_all(&folder).unwrap();
        (end, said)
    }

    /// A folder in place of the journal cannot be removed as a file is, by anybody.
    fn in_place_of_the_journal(state: &Path) {
        for journal in std::fs::read_dir(state.join("jobs")).unwrap() {
            let journal = journal.unwrap().path();
            std::fs::remove_file(&journal).unwrap();
            std::fs::create_dir(&journal).unwrap();
        }
    }

    #[test]
    fn what_cannot_be_removed_is_in_the_log_with_the_reason() {
        let a_link_to_itself = |folder: &Path| {
            let link = folder.join("round and round");
            std::os::unix::fs::symlink(&link, &link).unwrap();
            link
        };
        let (end, said) = after("stays", a_link_to_itself, |_| {}, cancelled());
        assert!(matches!(&end.end, JobEnd::Reported(JobOutcome::Cancelled { debris, .. }) if !debris.is_empty()), "{end:?}");
        let reason = std::io::Error::from_raw_os_error(number_of_a_loop()).to_string();
        assert!(matches!(&said[..], [said] if said.contains("round and round") && said.contains(&reason)), "{said:?}");
    }

    /// `ELOOP`, by asking for it.
    fn number_of_a_loop() -> i32 {
        let link = std::env::temp_dir().join(format!("diogenes-cleaning-up-{}-eloop", std::process::id()));
        std::os::unix::fs::symlink(&link, &link).unwrap();
        let error = std::fs::File::open(&link).unwrap_err();
        std::fs::remove_file(&link).unwrap();
        error.raw_os_error().unwrap()
    }

    #[test]
    fn a_journal_that_cannot_be_deleted_is_in_the_log() {
        let (_, said) = after("journal", |folder| folder.join("out"), in_place_of_the_journal, cancelled());
        assert!(matches!(&said[..], [said] if said.contains(".journal”") && said.contains("could not be deleted")), "{said:?}");
        let (_, said) = after("plain", |folder| folder.join("out"), |_| {}, cancelled());
        assert_eq!(said, [""; 0], "and nothing if all is well");
    }

    /// Somebody is told that their archive is there under another name. The next start would remove it.
    #[test]
    fn a_journal_that_still_names_what_is_to_be_kept_is_in_the_log() {
        let path = wire(Path::new("a.zip"));
        let error = JobError::ReplaceLeftOriginal { archive: path.clone(), staged: path, error: "it is in use".to_owned() };
        let (_, said) = after("kept", |folder| folder.join("out"), in_place_of_the_journal, ArchiveJobOutcome::failed(error, Default::default(), vec![], vec![], found_nothing()));
        assert!(matches!(&said[..], [said] if said.contains("could not be deleted") && said.contains("before the app starts again")), "{said:?}");
    }
}
