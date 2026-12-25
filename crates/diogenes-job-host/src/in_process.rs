//! A job on a thread of this process.

use std::any::Any;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use diogenes_archive_model::{BackendCandidate, EntryPath};
use diogenes_job_engine::{JobLink, run_job};
use diogenes_job_model::{JobCommand, JobIsolation, JobIsolationReason, JobStartError, JobWireOsString, JobWirePath};
use diogenes_job_proto::{JobDiagnostic, JobEnd, JobEvent, JobObserver, JobOutcome, JobSpec, JobWorkerExit};

use crate::handle::JobLine;
use crate::{JobHandle, JobHost};

/// Runs each job on threads of the calling process (0008 §1.3): for tests, for
/// a platform rule that forbids the worker, and when the worker cannot be
/// started.
///
/// # What it can promise, and what it cannot
///
/// - **A stuck disk** stops neither `start` nor a command nor the observer. But a
///   thread cannot be killed: one that is stuck in the kernel when its job is
///   cancelled is reported in the outcome (`JobAbandonedWorker`) and leaks until
///   its call returns (0008 §3, rung 3). The ruling caps such threads at 4 for each device;
///   that is part of host scheduling and not here yet (roadmap package M2.A).
/// - **A backend that panics** ends its job as [`JobEnd::WorkerDied`], as it does
///   in a worker, with the candidate named and the panic's message as
///   `stderr_tail`. The app goes on.
/// - **Any other crash** is the app's: a stack overflow, memory that cannot be
///   allocated, a fault in foreign code, a panic in a build that aborts on one
///   (0008 "Why"). Nothing here can catch those. It is why the worker process is
///   the default, and why foreign code is refused here (0007 D4.8).
pub struct InProcessJobHost {
    run: Arc<JobRunner>,
}

type JobRunner = dyn Fn(JobSpec, &mut dyn JobLink) -> JobOutcome + Send + Sync;

impl InProcessJobHost {
    /// Runs jobs with [`run_job`], among the candidates this build carries.
    pub fn new() -> Self {
        Self::running(run_job)
    }

    /// Runs them with `run` instead: `run_job_among` with a caller's own
    /// candidates, which is the real choice that function is (0012 C3).
    pub fn running(run: impl Fn(JobSpec, &mut dyn JobLink) -> JobOutcome + Send + Sync + 'static) -> Self {
        Self { run: Arc::new(run) }
    }
}

impl Default for InProcessJobHost {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for InProcessJobHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InProcessJobHost").finish_non_exhaustive()
    }
}

impl JobHost for InProcessJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        let id = spec.id;
        let line = Arc::new(JobLine::new());
        let name = format!("job-{:032x}/control", id.0);
        let spawned = std::thread::Builder::new().name(name.clone()).spawn({
            let (run, line, observer) = (self.run.clone(), line.clone(), observer.clone());
            move || {
                let end = run_to_its_end(&*run, spec, &line, &*observer);
                tell_the_end(end, &line, &*observer);
            }
        });

        if let Err(error) = spawned {
            // Told on this thread, since it is another that cannot be had. The
            // error is the nearest there is: it was made for a process.
            let program = JobWirePath { os: JobWireOsString::from_os_str(name.as_ref()), access_grant: None };
            let error = JobStartError::WorkerNotSpawned { program, error: format!("no thread for it in the app: {error}") };
            tell_the_end(JobEnd::NotStarted { error }, &line, &*observer);
        }
        JobHandle::new(id, line)
    }
}

/// Whoever waits is let go even if the observer panics.
fn tell_the_end(end: JobEnd, line: &JobLine, observer: &dyn JobObserver) {
    // The panic has been reported by the hook, and there is nobody else to tell.
    let _ = catch_unwind(AssertUnwindSafe(|| observer.ended(&end)));
    line.end(end);
}

fn run_to_its_end(run: &JobRunner, mut spec: JobSpec, line: &JobLine, observer: &dyn JobObserver) -> JobEnd {
    let mut link = InProcessJobLink { line, observer, in_observer: false, attempting: None, last_entry: None };

    // `link` is looked at after a panic, and none of its fields is ever half
    // changed.
    let ran = catch_unwind(AssertUnwindSafe(|| {
        let asked_for = spec.isolation.replace(JobIsolation::InProcess);
        let reason = match asked_for {
            Some(JobIsolation::InProcess) => JobIsolationReason::CallerOverride,
            // The only place this host has.
            Some(JobIsolation::WorkerProcess) | None => JobIsolationReason::DefaultPolicy,
        };
        link.emit(JobEvent::Hosted { isolation: JobIsolation::InProcess, reason });
        if asked_for == Some(JobIsolation::WorkerProcess) {
            let because = "a process of its own was asked for, and this host runs jobs inside the app: a crash in a backend is the app's".to_owned();
            link.emit(JobEvent::Diagnostic(JobDiagnostic::GuaranteeDegraded { because }));
        }
        run(spec, &mut link)
    }));

    match ran {
        Ok(outcome) => JobEnd::Reported(outcome),
        Err(panic) => JobEnd::WorkerDied {
            // What a worker process exits with if its main thread panics, so that
            // both hosts say the same.
            exit: JobWorkerExit::Code(101),
            // An observer's panic is nobody's strike (0014 "Why", 2).
            candidate: if link.in_observer { None } else { link.attempting },
            last_entry: link.last_entry,
            stderr_tail: panic_message(&*panic),
        },
    }
}

/// The engine's link to a handle and an observer in the same process. Everything
/// is delivered before `emit` returns.
#[derive(Debug)]
struct InProcessJobLink<'j> {
    line: &'j JobLine,
    observer: &'j dyn JobObserver,
    /// Whose code is running, if it panics.
    in_observer: bool,
    attempting: Option<BackendCandidate>,
    last_entry: Option<EntryPath>,
}

impl JobLink for InProcessJobLink<'_> {
    fn emit(&mut self, event: JobEvent) {
        match &event {
            JobEvent::Diagnostic(JobDiagnostic::BackendAttempting { candidate }) => self.attempting = Some(candidate.clone()),
            JobEvent::Entries(batch) => self.last_entry = batch.last().map(|record| record.metadata.path.clone()),
            JobEvent::Progress(snapshot) => self.line.set_progress(snapshot.clone()),
            _ => {}
        }

        self.in_observer = true;
        match &event {
            JobEvent::Progress(snapshot) => self.observer.progress(snapshot),
            event => self.observer.event(event),
        }
        self.in_observer = false;
    }

    fn poll(&mut self) -> Option<JobCommand> {
        self.line.take_command()
    }
}

/// What was said to `panic!`, which is a string of one of two types.
fn panic_message(panic: &(dyn Any + Send)) -> String {
    let message = panic.downcast_ref::<String>().map(String::as_str).or_else(|| panic.downcast_ref::<&str>().copied());
    message.unwrap_or("a panic without a message").to_owned()
}
