//! One job from its admission to its end, in whichever place it runs.
//!
//! Everything that is not transport is here, once for both hosts: naming what the job
//! may leave and writing it down, saying where the job runs, removing what it left, and the
//! end. What differs is `in_process` and `worker_process`: how `run_job` is called
//! and how its events come back (0008 §1.3).

use std::any::Any;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diogenes_archive_model::{BackendCandidate, EntryPath};
use diogenes_job_engine::JobLink;
use diogenes_job_model::{
    JobCommand, JobCommitReport, JobEnd, JobId, JobIsolation, JobIsolationReason, JobOutcome, JobQueueReason, JobStagingDebt, JobStartError,
    JobState, JobWireOsString, JobWirePath, JobWorkerExit,
};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, ArchiveJobOutcome, JobDiagnostic, JobEvent, JobObserver, JobOnSupervisorLoss, JobSpec};

use crate::device::DeviceQuestions;
use crate::handle::JobLine;
use crate::in_process::{StuckThreads, run_in_process};
use crate::journal::JobJournal;
use crate::scheduling::JobPlace;
use crate::shared::staging::{LeftInPlace, is_told_to_be_kept, name_staging, remove_staged, staged_places};
use crate::worker_process::run_in_worker;
use crate::{JobHostConfig, JobWorkerUnavailablePolicy};

/// The engine's entry, or what a test or a caller who knows better has put in its place.
pub(crate) type JobRunner = dyn Fn(JobSpec, &mut dyn JobLink) -> ArchiveJobOutcome + Send + Sync;

/// What a host is made of.
pub(crate) struct JobHosting {
    config: JobHostConfig,
    /// Runs a job in this process.
    pub(crate) run: Arc<JobRunner>,
    /// Whether this host can start workers at all.
    pub(crate) has_workers: bool,
    pub(crate) stuck: Mutex<StuckThreads>,
    /// One for all that is asked, so that what never answers is bounded for the host.
    pub(crate) questions: DeviceQuestions,
}

impl JobHosting {
    pub(crate) fn new(config: JobHostConfig, run: Arc<JobRunner>, has_workers: bool) -> Self {
        Self { config, run, has_workers, stuck: Mutex::default(), questions: DeviceQuestions::default() }
    }

    pub(crate) fn config(&self) -> &JobHostConfig {
        &self.config
    }

    fn decide(&self, spec: &JobSpec) -> (JobIsolation, JobIsolationReason) {
        match (self.has_workers, spec.isolation) {
            (true, asked_for) => self.config.isolation.decide(asked_for),
            (false, Some(JobIsolation::InProcess)) => (JobIsolation::InProcess, JobIsolationReason::CallerOverride),
            // The only place this host has.
            (false, Some(JobIsolation::WorkerProcess) | None) => (JobIsolation::InProcess, JobIsolationReason::DefaultPolicy),
        }
    }
}

impl fmt::Debug for JobHosting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobHosting").field("config", &self.config).field("has_workers", &self.has_workers).finish_non_exhaustive()
    }
}

/// A job that a host has been given.
#[derive(Debug)]
pub(crate) struct HostedJob {
    spec: JobSpec,
    told: JobTelling,
}

/// Where a job's events go, and what the host has to remember of them.
#[derive(Debug)]
pub(crate) struct JobTelling {
    pub(crate) line: Arc<JobLine>,
    observer: Arc<dyn JobObserver>,
    /// The last `Hosted`.
    hosted: Option<JobEvent>,
    /// Whose code is running, if it panics.
    in_observer: bool,
    /// The last that was announced (0007 D4.2).
    attempting: Option<BackendCandidate>,
    last_entry: Option<EntryPath>,
    /// From when it begins.
    place: Option<JobPlace>,
}

impl JobTelling {
    /// Has been told when this returns.
    pub(crate) fn tell(&mut self, event: &JobEvent) {
        // First: whoever is told that a job is paused may start another at once.
        if let Some(place) = &mut self.place {
            place.hear(event);
        }
        match event {
            JobEvent::Diagnostic(JobDiagnostic::BackendAttempting { candidate }) => self.attempting = Some(candidate.clone()),
            JobEvent::Entries(batch) => self.last_entry = batch.last().map(|record| record.metadata.path.clone()),
            JobEvent::Progress(snapshot) => self.line.set_progress(snapshot.clone()),
            _ => {}
        }

        self.in_observer = true;
        match event {
            JobEvent::Progress(snapshot) => self.observer.progress(snapshot),
            event => self.observer.event(event),
        }
        self.in_observer = false;
    }

    /// Where the job runs. Said again only if it has turned out otherwise: a job that waits
    /// says it before it waits, and whether there is a worker is known afterwards.
    pub(crate) fn tell_hosted(&mut self, isolation: JobIsolation, reason: JobIsolationReason) {
        let hosted = JobEvent::Hosted { isolation, reason };
        if self.hosted.as_ref() != Some(&hosted) {
            self.tell(&hosted);
            self.hosted = Some(hosted);
        }
    }

    pub(crate) fn tell_diagnostic(&mut self, diagnostic: JobDiagnostic) {
        self.tell(&JobEvent::Diagnostic(diagnostic));
    }

    /// Something about cleaning up. An observer that panics is no reason to stop with that.
    fn tell_in_the_log(&mut self, because: String) {
        let _ = catch_unwind(AssertUnwindSafe(|| self.tell_diagnostic(JobDiagnostic::GuaranteeDegraded { because })));
    }

    /// A job that went away without an outcome, as both hosts say it.
    pub(crate) fn died(&self, exit: JobWorkerExit, stderr_tail: String) -> ArchiveJobEnd {
        // An observer's panic is nobody's strike (0014 "Why", 2).
        let candidate = if self.in_observer { None } else { self.attempting.clone() };
        ArchiveJobEnd::worker_died(exit, candidate, self.last_entry.clone(), stderr_tail)
    }
}

impl HostedJob {
    pub(crate) fn new(spec: JobSpec, observer: Arc<dyn JobObserver>, line: Arc<JobLine>) -> Self {
        let told = JobTelling { line, observer, hosted: None, in_observer: false, attempting: None, last_entry: None, place: None };
        Self { spec, told }
    }

    pub(crate) fn id(&self) -> JobId {
        self.spec.id
    }

    pub(crate) fn spec(&self) -> &JobSpec {
        &self.spec
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.told.line.is_cancelled()
    }

    /// Where it is going to run, which is the first thing anybody hears of a job (0008
    /// §1.5), and why it does not yet. An observer that panics here has not heard it, and
    /// takes nobody else's place in the queue with it.
    pub(crate) fn tell_while_it_waits(&mut self, hosting: &JobHosting, reason: Option<JobQueueReason>) {
        let (isolation, why) = hosting.decide(&self.spec);
        let _ = catch_unwind(AssertUnwindSafe(|| {
            self.told.tell_hosted(isolation, why);
            if let Some(reason) = reason {
                self.told.tell(&JobEvent::StateChanged(JobState::Queued { reason }));
            }
        }));
        self.told.in_observer = false;
    }

    /// Tells the end, and lets everyone go who waits for it, even if the observer panics.
    pub(crate) fn end(self, end: ArchiveJobEnd) {
        // The panic has been reported by the hook, and there is nobody else to tell.
        let _ = catch_unwind(AssertUnwindSafe(|| self.told.observer.ended(&end.end, end.archive.as_ref())));
        self.told.line.end(end);
    }

    /// Runs it to its end on this thread. `place` is given back when the end has been told.
    pub(crate) fn host(mut self, hosting: &JobHosting, place: JobPlace) {
        self.told.place = Some(place);
        // Looked at after a panic: nothing in `told` is ever half changed.
        let ended = catch_unwind(AssertUnwindSafe(|| host_to_its_end(&mut self.spec, hosting, &mut self.told)));
        let end = ended.unwrap_or_else(|panic| self.told.died(EXIT_AFTER_A_PANIC, panic_message(&*panic)));
        self.end(end);
    }
}

/// What a worker process exits with if its main thread panics, so that both hosts say the
/// same.
pub(crate) const EXIT_AFTER_A_PANIC: JobWorkerExit = JobWorkerExit::Code(101);

fn host_to_its_end(spec: &mut JobSpec, hosting: &JobHosting, told: &mut JobTelling) -> ArchiveJobEnd {
    let (isolation, reason) = hosting.decide(spec);

    let journal = match write_journal(spec, hosting.config()) {
        Ok(journal) => journal,
        Err(error) => {
            told.tell_hosted(isolation, reason);
            return ArchiveJobEnd::not_started(error);
        }
    };

    // Whatever happens in there, a panic among it, what the job left is removed.
    let ran = catch_unwind(AssertUnwindSafe(|| run_somewhere(spec, hosting, journal.as_ref(), (isolation, reason), told)));
    let ran = ran.unwrap_or_else(|panic| JobRan { end: told.died(EXIT_AFTER_A_PANIC, panic_message(&*panic)), may_still_write: false });
    clean_up_after(ran, spec, journal, hosting.config().clean_within, told)
}

/// How it went, in either place.
#[derive(Debug)]
pub(crate) struct JobRan {
    pub(crate) end: ArchiveJobEnd,
    /// Something of the job is still there and may make files: a worker that cannot be
    /// ended, or a thread of ours that is stuck.
    pub(crate) may_still_write: bool,
}

fn run_somewhere(
    spec: &JobSpec,
    hosting: &JobHosting,
    journal: Option<&JobJournal>,
    (isolation, reason): (JobIsolation, JobIsolationReason),
    told: &mut JobTelling,
) -> JobRan {
    let not_started = |error| JobRan { end: ArchiveJobEnd::not_started(error), may_still_write: false };

    // Before it runs: what it is about is an app that does not live to say it.
    let tell_what_is_weaker = |told: &mut JobTelling| journal.into_iter().flat_map(JobJournal::is_weaker).for_each(|because| told.tell_in_the_log(because.clone()));

    if isolation == JobIsolation::InProcess {
        told.tell_hosted(isolation, reason);
        tell_what_is_weaker(told);
        if spec.isolation == Some(JobIsolation::WorkerProcess) {
            let because = "a process of its own was asked for, and this host runs jobs inside the app: a crash in a backend is the app's".to_owned();
            told.tell_diagnostic(JobDiagnostic::GuaranteeDegraded { because });
        }
        return run_in_process(spec, hosting, told);
    }

    // `Hosted` is told when there is a worker: until then it might have to say otherwise.
    match run_in_worker(spec, hosting.config(), journal, told, |told| {
        told.tell_hosted(isolation, reason);
        tell_what_is_weaker(told);
        if spec.on_supervisor_loss == JobOnSupervisorLoss::FinishHeadless {
            let because = "going on without the app is not written yet: if the app ends, the job is stopped and cleans up".to_owned();
            told.tell_diagnostic(JobDiagnostic::GuaranteeDegraded { because });
        }
    }) {
        Ok(ran) => ran,
        Err(error) => match hosting.config().on_worker_unavailable {
            JobWorkerUnavailablePolicy::Refuse => {
                told.tell_hosted(JobIsolation::WorkerProcess, hosting.decide(spec).1);
                not_started(error)
            }
            JobWorkerUnavailablePolicy::InProcessWithDiagnostic => {
                told.tell_hosted(JobIsolation::InProcess, JobIsolationReason::WorkerUnavailable { error: error.clone() });
                told.tell_diagnostic(JobDiagnostic::RanInProcess { error });
                tell_what_is_weaker(told);
                run_in_process(spec, hosting, told)
            }
        },
    }
}

/// `Ok(None)` for a job that writes nothing: there is nothing to clean up after it, and to
/// look into an archive must not depend on whether something can be written.
fn write_journal(spec: &mut JobSpec, config: &JobHostConfig) -> Result<Option<JobJournal>, JobStartError> {
    let id = spec.id;
    let not_written = |journal: &std::path::Path, error: String| JobStartError::JournalNotWritten {
        journal: JobWirePath { os: JobWireOsString::from_os_str(journal.as_os_str()), access_grant: None },
        error,
    };
    let state_directory = config.state_directory.as_deref();
    name_staging(spec).map_err(|error| not_written(state_directory.unwrap_or("jobs".as_ref()), error))?;
    if spec.staging.directories.is_empty() {
        return Ok(None);
    }

    let state_directory =
        state_directory.ok_or_else(|| not_written("jobs".as_ref(), "the system does not say where this app may keep it: there is no home folder".to_owned()))?;
    match JobJournal::write(state_directory, id, &spec.staging, &config.build_id) {
        Ok(journal) => Ok(Some(journal)),
        Err((path, error)) => Err(not_written(&path, error.to_string())),
    }
}

/// 0008 §3, rung 5; §5 G2: "Worker dies ⇒ host cleans now". For every end, since an engine
/// that failed may have failed to clean up, too.
fn clean_up_after(ran: JobRan, spec: &JobSpec, journal: Option<JobJournal>, within: Duration, told: &mut JobTelling) -> ArchiveJobEnd {
    let JobRan { mut end, may_still_write } = ran;
    let Some(journal) = journal else { return end };
    if let Some(ArchiveJobEnding::Reported(archive)) = &end.archive
        && is_told_to_be_kept(archive)
    {
        // The journal lets go of it, or the next launch would remove it.
        let path = journal.path().display().to_string();
        if let Err(error) = journal.forget() {
            let places: Vec<String> = staged_places(&spec.staging).iter().map(in_quotes).collect();
            told.tell_in_the_log(format!(
                "“{path}”, which says that {} may be removed, could not be deleted: {error}. Somebody was told to use what is there: delete that file, or move this away, before the app starts again",
                places.join(" and ")
            ));
        }
        return end;
    }

    // The outcome has been told already, and this is no news to a person. What cannot be removed is.
    if !matches!(end.end, JobEnd::Reported(_) | JobEnd::NotStarted { .. }) {
        let _ = catch_unwind(AssertUnwindSafe(|| told.tell(&JobEvent::StateChanged(JobState::CleaningUp))));
    }

    let places = staged_places(&spec.staging);
    let (left, why) = if may_still_write {
        // Whatever was removed now could be made again. The journal keeps it.
        (places, vec!["something of the job still runs, and could make them again".to_owned()])
    } else {
        // It takes the journal along, and forgets it when nothing is left, also if that is
        // long after anybody waits. Then nobody hears how it went, and the next launch looks again.
        let (done, is_done) = sync_channel(1);
        let everything = places.clone();
        let cleaning = std::thread::Builder::new().name(format!("job-{:032x}/clean", spec.id.0)).spawn(move || {
            let left = remove_staged(places).left;
            let path = journal.path().display().to_string();
            let forgotten = if left.is_empty() { journal.forget() } else { Ok(()) };
            let _ = done.send((left, forgotten.map_err(|error| format!("“{path}”, which says where this job kept unfinished files, could not be deleted: {error}. Nothing is left there"))));
        });
        match cleaning.map(|_| is_done.recv_timeout(within)) {
            Ok(Ok((left, forgotten))) => {
                if let Err(problem) = forgotten {
                    told.tell_in_the_log(problem);
                }
                left.into_iter().map(|LeftInPlace { place, error }| { let why = format!("{}: {error}", in_quotes(&place)); (place, why) }).unzip()
            }
            Ok(Err(RecvTimeoutError::Timeout)) => (everything, vec![format!("removing them was not done after {within:?}, and goes on for as long as the app runs")]),
            Ok(Err(RecvTimeoutError::Disconnected)) => (everything, vec!["whatever removes them has died".to_owned()]),
            Err(error) => (everything, vec![format!("the system gave no thread to remove them: {error}")]),
        }
    };

    if !left.is_empty() {
        let places: Vec<String> = left.iter().map(in_quotes).collect();
        told.tell_in_the_log(format!("unfinished files may be left in {}, and will be looked for when the app next starts. {}", places.join(", "), why.join("; ")));
    }
    match &mut end.end {
        JobEnd::Killed { staging_left, .. } => *staging_left = (!left.is_empty()).then_some(JobStagingDebt { directories: left }),
        JobEnd::Reported(JobOutcome::Cancelled { debris, .. } | JobOutcome::Failed { debris, .. }) => *debris = left,
        // It has no field for them: the log has them.
        JobEnd::Reported(JobOutcome::Completed { .. }) | JobEnd::NotStarted { .. } | JobEnd::WorkerDied { .. } => {}
    }
    end
}

fn in_quotes(place: &JobWirePath) -> String {
    format!("“{}”", place.os.to_string_lossy())
}

/// Nothing was done, because nobody wanted it any more. The engine says the same of a job
/// that it was told to stop at once.
pub(crate) fn cancelled_before_it_began() -> ArchiveJobEnd {
    let end = JobEnd::Reported(JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: Vec::new(), debris: Vec::new() });
    ArchiveJobEnd { end, archive: None }
}

/// What was said to `panic!`, which is a string of one of two types.
pub(crate) fn panic_message(panic: &(dyn Any + Send)) -> String {
    let message = panic.downcast_ref::<String>().map(String::as_str).or_else(|| panic.downcast_ref::<&str>().copied());
    message.unwrap_or("a panic without a message").to_owned()
}

/// When a job was told to stop, if it was, and since when it has been silent.
///
/// A job that is stopped has so long to stop. Once it says that it is cleaning up it has as
/// long as it takes, as long as it is heard of (0036 §5): it may have hundreds of thousands of
/// folders to take back, and nobody else knows which they are.
#[derive(Debug, Default)]
pub(crate) struct CancelClock {
    told: Option<Instant>,
    is_cleaning_up: bool,
    /// While it cleaned up.
    last_heard: Option<Instant>,
}

impl CancelClock {
    pub(crate) fn note(&mut self, command: &JobCommand) {
        if *command == JobCommand::Cancel && self.told.is_none() {
            self.told = Some(Instant::now());
        }
    }

    /// To be called when `event` has been told: how long that took is not the job's silence.
    pub(crate) fn heard(&mut self, event: &JobEvent) {
        match event {
            // It is still at it, and does not get on.
            JobEvent::StateChanged(JobState::Stalled { .. }) => {}
            JobEvent::StateChanged(state) => self.is_cleaning_up = *state == JobState::CleaningUp,
            _ => {}
        }
        if self.is_cleaning_up {
            self.last_heard = Some(Instant::now());
        }
    }

    /// Since it was told.
    pub(crate) fn running_for(&self) -> Option<Duration> {
        self.told.map(|since| since.elapsed())
    }

    /// How long it has been doing nothing that anybody knows of, though it was told to stop.
    pub(crate) fn silent_for(&self) -> Option<Duration> {
        let last_heard = self.last_heard.filter(|_| self.is_cleaning_up);
        self.told.map(|told| last_heard.map_or(told, |heard| heard.max(told)).elapsed())
    }
}
