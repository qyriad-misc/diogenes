//! Jobs in processes of their own: with the real `diogenes-job`, and with one that breaks
//! every rule (`examples/unruly_worker.rs`).

#[allow(dead_code, reason = "each test file uses some of it")]
mod processes;
#[allow(dead_code, unused_imports, reason = "shared with diogenes-job-engine's tests")]
#[path = "../../diogenes-job-engine/tests/shared/mod.rs"]
mod shared;

use std::fs::File;
use std::path::Path;
use std::time::{Duration, Instant};

use diogenes_archive_model::{ArchiveReported, EntryCheck, EntryRef, EntrySelection};
use diogenes_job_host::{InProcessJobHost, JobHost, JobHostConfig, JobWorkerLocation, WorkerProcessJobHost};
use diogenes_job_model::{JobEnd, JobIsolation, JobIsolationReason, JobKillReason, JobOutcome, JobStartError, JobState, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, JobArchiveHold, JobDiagnostic, JobEvent, JobKind, JobOnSupervisorLoss, JobSpec, JobStagingPlan};

use processes::{Folder, Heard, Listener, events, example, names_in, until, worker};
use shared::{backend, chain, check_transcript, comparable, corpus, list_spec, wire};

fn zip_spec(archive: &Path) -> JobSpec {
    list_spec(archive, chain([backend("rust-zip")], vec![]))
}

fn hosted_by_default() -> JobEvent {
    JobEvent::Hosted { isolation: JobIsolation::WorkerProcess, reason: JobIsolationReason::DefaultPolicy }
}

/// The program's path needs quoting, and is not ASCII.
#[test]
fn a_real_zip_is_listed_by_a_worker_as_the_transcript_says() {
    let folder = Folder::new();
    let worker = folder.link(worker(), "diogenes-job");
    let archive = corpus().join("zip/dup.zip");

    let (observer, heard) = Listener::new();
    let handle = WorkerProcessJobHost::with(folder.config(&worker)).start(zip_spec(&archive), observer);
    let end = handle.wait();
    let told = events(&heard);
    assert_eq!(told[0], hosted_by_default());
    assert!(matches!(&end.end, JobEnd::Reported(JobOutcome::Completed { .. })), "{end:?}");
    let Some(JobEvent::Finished(outcome)) = told.last() else { panic!("{told:?}") };
    assert_eq!(end, ArchiveJobEnd::reported(outcome.clone()), "both sides of it");
    assert_eq!(handle.progress().entries.done, 2);
    check_transcript("list-zip.txt", &wire(&archive), &told);

    let (observer, heard) = Listener::new();
    InProcessJobHost::with(folder.config(&worker)).start(zip_spec(&archive), observer);
    assert_eq!(comparable(&events(&heard)), comparable(&told), "the other host says the same");
    assert_eq!(folder.journals(), [""; 0], "a job that writes nothing leaves no journal");
}

#[test]
fn a_worker_does_as_it_is_told() {
    let folder = Folder::new();
    let host = WorkerProcessJobHost::with(folder.config(worker()));
    let is = |state: JobState| move |heard: &Heard| matches!(heard, Heard::Event(JobEvent::StateChanged(now)) if *now == state);

    let (observer, heard) = Listener::new();
    let handle = host.start(zip_spec(&corpus().join("zip/dup.zip")), observer);
    handle.pause();
    let is_paused = |heard: &Heard| matches!(heard, Heard::Event(JobEvent::StateChanged(JobState::Paused { .. })));
    assert!(heard.iter().any(|heard| is_paused(&heard)));
    handle.resume();
    assert!(matches!(handle.wait().end, JobEnd::Reported(JobOutcome::Completed { .. })));

    let (observer, heard) = Listener::new();
    let handle = host.start(zip_spec(&corpus().join("zip/dup.zip")), observer);
    handle.pause();
    assert!(heard.iter().any(|heard| is_paused(&heard)));
    handle.cancel();
    assert!(heard.iter().any(|heard| is(JobState::Cancelling)(&heard)));
    assert!(matches!(handle.wait().end, JobEnd::Reported(JobOutcome::Cancelled { .. })));
}

/// 0014 Deferred 1. What becomes of it is the engine's to say; that it hears of it is this
/// test's.
#[test]
fn a_selection_that_fills_more_than_a_frame_arrives() {
    let folder = Folder::new();
    let number = |ordinal| ArchiveReported::Reported(u64::MAX - ordinal);
    let entry = |ordinal| EntryRef {
        ordinal: u64::MAX - ordinal,
        check: EntryCheck { stored_name_hash: u64::MAX, size: number(ordinal), checksum: ArchiveReported::NotStored, entry_offset: number(ordinal) },
    };
    let archive = wire(&folder.join("no such.zip"));
    let kind = JobKind::Extract {
        archive: archive.clone(),
        fingerprint: None,
        held_to: JobArchiveHold::NoDocument,
        selection: EntrySelection::Refs((0..700_000).map(entry).collect()),
        destination: wire(&folder.0),
    };
    let spec = JobSpec { kind, ..zip_spec(Path::new("")) };
    assert!(postcard::to_stdvec(&spec).unwrap().len() > 16 * 1024 * 1024);

    let (observer, heard) = Listener::new();
    let end = WorkerProcessJobHost::with(folder.config(worker())).start(spec, observer).wait();
    assert!(matches!(&end.end, JobEnd::Reported(JobOutcome::Failed { .. })), "{end:?}");
    assert_eq!(events(&heard)[0], hosted_by_default());
    assert_eq!(folder.journals(), [""; 0]);
}

/// With the real one, which refuses as well.
#[test]
fn a_worker_of_another_build_is_refused_and_it_is_said_what_to_do() {
    let folder = Folder::new();
    let config = JobHostConfig { build_id: "0.0.0+of-tomorrow".to_owned(), ..folder.config(worker()) };
    let (observer, heard) = Listener::new();
    let end = WorkerProcessJobHost::with(config.clone()).start(zip_spec(&corpus().join("zip/dup.zip")), observer).wait();
    let JobEnd::NotStarted { error: JobStartError::BuildMismatch { host, worker } } = &end.end else { panic!("{end:?}") };
    assert_eq!(host, "0.0.0+of-tomorrow");
    assert_eq!(*worker, JobHostConfig::default().build_id, "this test and the worker are of one build");
    let failure = end.end.failure().unwrap();
    assert!(failure.remedy.unwrap().contains("Quit the app and open it again"));
    assert_eq!(events(&heard), [hosted_by_default()]);

    // By default the person gets their listing all the same, and it is said how.
    let config = JobHostConfig { on_worker_unavailable: Default::default(), ..config };
    let (observer, heard) = Listener::new();
    let end = WorkerProcessJobHost::with(config).start(zip_spec(&corpus().join("zip/dup.zip")), observer).wait();
    assert!(matches!(end.end, JobEnd::Reported(JobOutcome::Completed { .. })), "{end:?}");
    let told = events(&heard);
    let JobEvent::Hosted { isolation: JobIsolation::InProcess, reason: JobIsolationReason::WorkerUnavailable { error } } = &told[0] else { panic!("{told:?}") };
    assert!(matches!(error, JobStartError::BuildMismatch { .. }));
    assert_eq!(told[1], JobEvent::Diagnostic(JobDiagnostic::RanInProcess { error: error.clone() }));
}

#[test]
fn whatever_is_no_worker_of_ours_is_refused_with_what_it_did() {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    let start_error = |config: JobHostConfig| {
        let (observer, _heard) = Listener::new();
        match WorkerProcessJobHost::with(config).start(zip_spec(Path::new("nowhere")), observer).wait().end {
            JobEnd::NotStarted { error } => error,
            end => panic!("{end:?}"),
        }
    };

    let missing = folder.join("no such worker");
    let error = start_error(folder.config(&missing));
    assert!(matches!(&error, JobStartError::WorkerNotSpawned { program, .. } if *program == wire(&missing)), "{error:?}");

    for (name, says) in [
        ("ends-at-once", "it ended at once, with exit code 7, saying: cannot open shared object file: libmissing.so.1"),
        ("is-another-program", "what it said is not in this app's format"),
        ("says-nothing", "it said nothing for 0.5 seconds"),
    ] {
        let mut config = folder.config(&folder.link(&unruly, name));
        if name == "says-nothing" {
            config.hello_within = Duration::from_millis(500);
        }
        match start_error(config) {
            JobStartError::WorkerSaidNoHello { error, .. } => assert!(error.contains(says), "{name}: {error}"),
            other => panic!("{name}: {other:?}"),
        }
    }
    let error = start_error(folder.config(&folder.link(&unruly, "is-of-another-build")));
    assert!(matches!(&error, JobStartError::BuildMismatch { worker, .. } if worker == "0.0.0+of-yesterday"), "{error:?}");
}

/// A job of the unruly worker: its staging is in `folder`, and what it has started
/// locks `locked` there.
fn unruly_job(folder: &Folder) -> JobSpec {
    let mut spec = zip_spec(&folder.join("locked"));
    let staging = folder.join(&format!(".diogenes-staging-{:032x}", spec.id.0));
    spec.staging = JobStagingPlan { directories: vec![wire(&staging)] };
    spec
}

fn is_free(locked: &Path) -> bool {
    File::open(locked).is_ok_and(|file| file.try_lock().is_ok())
}

#[test]
fn a_worker_that_dies_is_told_with_its_culprit_and_leaves_nothing() {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    folder.link(&unruly, "child");
    let (observer, heard) = Listener::new();
    let end = WorkerProcessJobHost::with(folder.config(&folder.link(&unruly, "crashes"))).start(unruly_job(&folder), observer).wait();

    let (JobEnd::WorkerDied { exit, stderr_tail, .. }, Some(ArchiveJobEnding::WorkerDied { candidate, .. })) = (&end.end, &end.archive) else { panic!("{end:?}") };
    assert_eq!(*candidate, Some(backend("faulty")));
    #[cfg(unix)]
    assert_eq!(*exit, JobWorkerExit::Signal(6));
    #[cfg(windows)]
    assert!(!matches!(exit, JobWorkerExit::Code(0)), "{exit:?}");
    let lines: Vec<&str> = stderr_tail.lines().collect();
    assert_eq!((lines.len(), lines[0], lines[63]), (64, "line 36", "line 99"));

    assert!(matches!(events(&heard).last(), Some(JobEvent::StateChanged(JobState::CleaningUp))));
    assert_eq!(names_in(&folder.0).into_iter().filter(|name| name.starts_with(".diogenes")).count(), 0, "what it had staged");
    assert_eq!(folder.journals(), [""; 0]);
    until("what the worker had started is ended with it", || is_free(&folder.join("locked")));
}

#[test]
fn a_worker_that_does_not_stop_is_ended_with_all_it_started() {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    folder.link(&unruly, "child");
    let config = JobHostConfig { kill_after: Duration::from_millis(300), ..folder.config(&folder.link(&unruly, "does-not-stop")) };
    let (observer, heard) = Listener::new();
    let handle = WorkerProcessJobHost::with(config).start(unruly_job(&folder), observer);
    let has_begun = |heard: &Heard| matches!(heard, Heard::Event(JobEvent::Diagnostic(_)));
    assert!(heard.iter().any(|heard| has_begun(&heard)));
    assert!(!is_free(&folder.join("locked")));
    assert_eq!(folder.journals(), ["00000000000000000123456789abcdef.journal"]);

    let before = Instant::now();
    handle.cancel();
    let end = handle.wait();
    let JobEnd::Killed { waited, why: JobKillReason::CancelNotHonoured, staging_left: None } = end.end else { panic!("{end:?}") };
    // 200 ms are the job's own patience with its threads.
    assert!(waited >= Duration::from_millis(500), "{waited:?}");
    assert!(before.elapsed() < Duration::from_secs(10), "{:?}", before.elapsed());
    until("what the worker had started is ended with it", || is_free(&folder.join("locked")));
    assert_eq!(names_in(&folder.0).into_iter().filter(|name| name.starts_with(".diogenes")).count(), 0, "what it had staged");
    assert_eq!(folder.journals(), [""; 0]);
}

/// Cancelled as soon as it has begun, by a host that waits for a second in all.
fn cancelled_unruly(how: &str) -> (ArchiveJobEnd, Duration, Vec<JobEvent>) {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    folder.link(&unruly, "child");
    let config = JobHostConfig { kill_after: Duration::from_millis(800), ..folder.config(&folder.link(&unruly, how)) };
    let (observer, heard) = Listener::new();
    let handle = WorkerProcessJobHost::with(config).start(unruly_job(&folder), observer);
    assert!(heard.iter().any(|heard| matches!(heard, Heard::Event(JobEvent::Diagnostic(_)))));
    let cancelled = Instant::now();
    handle.cancel();
    let end = handle.wait();
    let took = cancelled.elapsed();
    assert_eq!(folder.journals(), [""; 0]);
    (end, took, events(&heard))
}

/// 0036 §5, 2. The host counts from the last thing that it heard of a worker that is cleaning up,
/// and not from the cancel: else it would end it in the middle of tens of thousands of folders,
/// of which nobody else knows.
#[test]
fn a_worker_that_is_busy_cleaning_up_is_let_finish_and_a_silent_one_is_ended() {
    let (end, took, _) = cancelled_unruly("takes-long-to-clean-up");
    assert!(matches!(end.end, JobEnd::Reported(JobOutcome::Cancelled { .. })), "{end:?}");
    assert!(took >= Duration::from_millis(2500), "{took:?}");

    let (end, took, told) = cancelled_unruly("falls-silent-while-it-cleans-up");
    let JobEnd::Killed { waited, why: JobKillReason::CancelNotHonoured, staging_left: None } = end.end else { panic!("{end:?}") };
    assert!(told.contains(&JobEvent::StateChanged(JobState::CleaningUp)));
    // A second and a half of removing, and one of silence. All of it is what somebody waited.
    assert!(waited >= Duration::from_millis(2450) && took >= waited, "{waited:?} of {took:?}");
    assert!(took < Duration::from_secs(20), "{took:?}");

    // What it says while it does anything else buys it no time.
    let (end, ..) = cancelled_unruly("has-cleaned-up-before");
    let JobEnd::Killed { waited, .. } = end.end else { panic!("{end:?}") };
    assert!((Duration::from_secs(1)..Duration::from_secs(10)).contains(&waited), "{waited:?}");
}

#[test]
fn a_worker_that_talks_nonsense_is_ended_and_it_is_said_why() {
    let folder = Folder::new();
    let unruly = example("unruly_worker");
    folder.link(&unruly, "child");
    let (observer, _heard) = Listener::new();
    let end = WorkerProcessJobHost::with(folder.config(&folder.link(&unruly, "talks-nonsense"))).start(unruly_job(&folder), observer).wait();
    let JobEnd::WorkerDied { stderr_tail, .. } = &end.end else { panic!("{end:?}") };
    assert!(stderr_tail.contains("the app stopped it: what it said is not in this app's format"), "{stderr_tail}");
}

#[test]
fn a_caller_decides_where_its_job_runs_and_is_told_what_is_not_written() {
    let folder = Folder::new();
    // It would find no worker.
    let host = WorkerProcessJobHost::with(JobHostConfig { worker: JobWorkerLocation::At(folder.join("none")), ..folder.config(worker()) });
    let (observer, heard) = Listener::new();
    host.start(JobSpec { isolation: Some(JobIsolation::InProcess), ..zip_spec(&corpus().join("zip/dup.zip")) }, observer).wait();
    assert_eq!(events(&heard)[0], JobEvent::Hosted { isolation: JobIsolation::InProcess, reason: JobIsolationReason::CallerOverride });

    let (observer, heard) = Listener::new();
    let spec = JobSpec { on_supervisor_loss: JobOnSupervisorLoss::FinishHeadless, ..zip_spec(&corpus().join("zip/dup.zip")) };
    WorkerProcessJobHost::with(folder.config(worker())).start(spec, observer).wait();
    assert!(matches!(&events(&heard)[1], JobEvent::Diagnostic(JobDiagnostic::GuaranteeDegraded { because }) if because.contains("not written yet")));
}
