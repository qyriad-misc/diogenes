//! The two ends between a job's threads: what a stage holds, and what the
//! control thread hears of it.
//!
//! A stage never touches the `JobLink` and the control thread never touches a
//! file, so a stage stuck in a system call stops nothing but itself (0008 §1.1,
//! §3).
//!
//! The first stage, `job-<id>/read`, starts the others and waits for them. Its end
//! is the job's.

use std::any::Any;
use std::collections::BTreeMap;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use diogenes_archive::{JobCancelled, JobChildToken, JobStageContext, JobStageControl, JobStageCounters, JobSyscallToken};
use diogenes_job_model::{JobId, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute, JobState, JobSyscallSite};
use diogenes_job_proto::{JobCommitReport, JobDiagnostic, JobError, JobEvent};

use super::ledger::JobLedger;
use super::threads::{JobThreadWaiting, JobThreads};
use crate::cancel::JobChildren;

/// What a stage has to say to the control thread, in order.
#[derive(Debug)]
pub(crate) enum JobStageMessage {
    /// Boxed, because the largest event is many times the others' size.
    Event(Box<JobEvent>),
    /// What the job does from now on, if nothing keeps it from it.
    Phase(JobState),
    /// The stage waits on `delivered`, which the control thread drops once the
    /// link has taken the diagnostic.
    Diagnostic { diagnostic: JobDiagnostic, delivered: SyncSender<()> },
    /// The stage waits for the answer.
    Asked { prompt: JobPromptId, question: JobPromptQuestion },
    /// Always the first stage's last one.
    Ended(JobStageEnd),
}

/// How a stage ended.
#[derive(Debug)]
pub(crate) enum JobStageEnd {
    Done(Box<Result<JobCommitReport, JobStop>>),
    /// With the payload `catch_unwind` gave.
    Panicked(Box<dyn Any + Send>),
}

/// Why a stage ended before its work was done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum JobStop {
    Cancelled,
    /// Boxed, so that a `Result` with this in it is not the size of the rarest
    /// error.
    Failed(Box<JobError>),
}

impl From<JobError> for JobStop {
    fn from(error: JobError) -> Self {
        Self::Failed(Box::new(error))
    }
}

impl From<JobCancelled> for JobStop {
    fn from(JobCancelled: JobCancelled) -> Self {
        Self::Cancelled
    }
}

/// What the engine's own code in a stage works with. A backend is handed
/// [`cx`](Self::cx) alone. A clone is the same.
#[derive(Debug, Clone)]
pub(crate) struct JobStage {
    pub(crate) cx: JobStageContext,
    counters: Arc<JobStageCounters>,
    control: Arc<EngineStageControl>,
}

impl JobStage {
    pub(crate) fn new(counters: Arc<JobStageCounters>, control: Arc<EngineStageControl>) -> Self {
        Self { cx: JobStageContext::new(counters.clone(), control.clone()), counters, control }
    }

    pub(crate) fn ledger(&self) -> &JobLedger {
        &self.control.ledger
    }

    /// Blocks while the control thread is behind, so that what is on its way
    /// stays a few messages however fast a stage is. `Err`: the control thread
    /// has stopped listening, because this thread was given up on.
    pub(crate) fn emit(&self, event: JobEvent) -> Result<(), JobCancelled> {
        self.send(JobStageMessage::Event(Box::new(event)))
    }

    /// Says what the job does now, as a state.
    pub(crate) fn enter_phase(&self, phase: JobState) -> Result<(), JobCancelled> {
        self.send(JobStageMessage::Phase(phase))
    }

    fn send(&self, message: JobStageMessage) -> Result<(), JobCancelled> {
        self.control.messages.send(message).map_err(|_| JobCancelled)
    }

    /// This thread can do nothing until another does something, for as long as the
    /// guard lives.
    pub(crate) fn waiting(&self) -> JobThreadWaiting {
        self.control.threads.waiting()
    }

    /// Whether to stop, without waiting for the end of a pause.
    pub(crate) fn is_ending(&self) -> bool {
        self.control.state().is_ending()
    }

    /// The same stage, which no cancel and no pause stops: for removing what the job
    /// made, which is what a cancelled job still has to do. While the job is `CleaningUp` it
    /// gets as long as it takes, unless a call does not come back within `cancel_grace`; so
    /// each call has to be marked by itself (0036 §5).
    pub(crate) fn undisturbed(&self) -> Self {
        let control = Arc::new(UndisturbedStageControl(self.control.clone()));
        Self { cx: JobStageContext::new(self.counters.clone(), control), counters: self.counters.clone(), control: self.control.clone() }
    }

    /// Does `work`, and says how it ended whatever happens in it. For the first
    /// stage.
    pub(crate) fn run(self, work: impl FnOnce(&Self) -> Result<JobCommitReport, JobStop>) {
        let at_work = self.control.threads.at_work();
        // Nothing that `work` could have left half changed is used afterwards.
        let end = catch_unwind(AssertUnwindSafe(|| work(&self))).map_or_else(JobStageEnd::Panicked, |end| JobStageEnd::Done(Box::new(end)));
        if let JobStageEnd::Panicked(_) = end {
            self.control.stop_the_others();
        }
        drop(at_work);
        // Nobody listens to a stage that was given up on.
        let _ = self.send(JobStageMessage::Ended(end));
    }

    /// Starts a thread `job-<id>/<role>` of this job. If its work fails or panics, so
    /// does the job, and all the others are told to stop.
    pub(crate) fn spawn(&self, role: &str, work: impl FnOnce(&Self) -> Result<(), JobStop> + Send + 'static) -> io::Result<JobStageThread> {
        let (stage, is_there) = (self.clone(), self.control.others.clone());
        let thread = std::thread::Builder::new().name(format!("{}/{role}", self.control.job_name)).spawn(move || {
            // Dropped last, and by whoever drops this if there can be no thread.
            let _is_there = is_there;
            let _at_work = stage.control.threads.at_work();
            match catch_unwind(AssertUnwindSafe(|| work(&stage))) {
                Ok(Ok(()) | Err(JobStop::Cancelled)) => {}
                Ok(Err(failed)) => stage.control.fail(JobStageEnd::Done(Box::new(Err(failed)))),
                Err(panic) => stage.control.fail(JobStageEnd::Panicked(panic)),
            }
        })?;
        Ok(JobStageThread(thread))
    }

    /// For the first stage, if it ends early: tells the others to stop, and why, and
    /// returns when each of them has ended, also those that nobody has joined. Until then
    /// they may still make files, and what they use is not to be cleaned up under them.
    pub(crate) fn end_the_others(&self, because: &JobStop) {
        self.control.fail(JobStageEnd::Done(Box::new(Err(because.clone()))));
        let _waiting = self.waiting();
        // One is the first stage's own.
        while Arc::strong_count(&self.control.others) > 1 {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// From [`JobStage::spawn`]. Dropping it lets the thread go on by itself.
#[derive(Debug)]
pub(crate) struct JobStageThread(JoinHandle<()>);

impl JobStageThread {
    /// Waits for its end, which may never come: then the control thread gives up on
    /// both.
    pub(crate) fn join(self, stage: &JobStage) {
        let _waiting = stage.waiting();
        // It catches its own panics.
        let _ = self.0.join();
    }
}

/// The engine's side of every [`JobStageContext`] of one job.
#[derive(Debug)]
pub(crate) struct EngineStageControl {
    /// `job-<id>`.
    job_name: String,
    messages: SyncSender<JobStageMessage>,
    prompts: JobPromptRoute,
    pub(crate) threads: JobThreads,
    pub(crate) ledger: JobLedger,
    children: JobChildren,
    /// Each thread that was started has a share, from before it is started until it ends.
    others: Arc<()>,
    /// Paused or ending: whether a checkpoint has to look any further. It is
    /// called for each of a million entries, and this is all that costs.
    interrupted: AtomicBool,
    state: Mutex<EngineStageState>,
    /// A command changed `state`.
    commanded: Condvar,
}

#[derive(Debug, Default)]
struct EngineStageState {
    paused: bool,
    cancelled: bool,
    /// A stage came to an end that ends the job.
    failed: Option<JobStageFailure>,
    /// Prompts asked so far.
    asked: u64,
    answers: BTreeMap<JobPromptId, JobPromptAnswer>,
}

/// The end of the job, brought about by one stage while others are at work.
#[derive(Debug)]
struct JobStageFailure {
    since: Instant,
    /// `None`: it is on its way to the control thread by itself, or has been taken.
    end: Option<JobStageEnd>,
}

impl EngineStageState {
    fn is_ending(&self) -> bool {
        self.cancelled || self.failed.is_some()
    }
}

impl EngineStageControl {
    pub(crate) fn new(job: JobId, messages: SyncSender<JobStageMessage>, prompts: JobPromptRoute) -> Self {
        Self {
            job_name: format!("job-{:032x}", job.0),
            messages,
            prompts,
            threads: JobThreads::new(),
            ledger: JobLedger::new(),
            children: JobChildren::default(),
            others: Arc::default(),
            interrupted: AtomicBool::new(false),
            state: Mutex::default(),
            commanded: Condvar::new(),
        }
    }

    pub(crate) fn set_paused(&self, paused: bool) {
        self.change(|state| state.paused = paused);
    }

    pub(crate) fn cancel(&self) {
        self.change(|state| state.cancelled = true);
        self.children.end_all();
    }

    pub(crate) fn answer(&self, prompt: JobPromptId, answer: JobPromptAnswer) {
        self.change(|state| {
            state.answers.insert(prompt, answer);
        });
    }

    /// Since when the job has been ending of itself.
    pub(crate) fn failing_since(&self) -> Option<Instant> {
        self.state().failed.as_ref().map(|failure| failure.since)
    }

    /// Why, if it was not the first stage's doing. The first reason there was.
    pub(crate) fn take_failure(&self) -> Option<JobStageEnd> {
        self.state().failed.as_mut()?.end.take()
    }

    fn stop_the_others(&self) {
        self.end_because_of(None);
    }

    fn fail(&self, end: JobStageEnd) {
        self.end_because_of(Some(end));
    }

    /// What goes wrong in a job that is ending already is a consequence, or late.
    fn end_because_of(&self, end: Option<JobStageEnd>) {
        self.change(|state| {
            if !state.is_ending() {
                state.failed = Some(JobStageFailure { since: Instant::now(), end });
            }
        });
        self.children.end_all();
    }

    fn change(&self, change: impl FnOnce(&mut EngineStageState)) {
        let mut state = self.state();
        change(&mut state);
        self.interrupted.store(state.paused || state.is_ending(), Ordering::Release);
        drop(state);
        self.commanded.notify_all();
    }

    /// A panic elsewhere does not spoil what is in here: no method leaves it
    /// half changed.
    fn state(&self) -> MutexGuard<'_, EngineStageState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'s>(&self, state: MutexGuard<'s, EngineStageState>) -> MutexGuard<'s, EngineStageState> {
        self.commanded.wait(state).unwrap_or_else(PoisonError::into_inner)
    }
}

impl JobStageControl for EngineStageControl {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        if !self.interrupted.load(Ordering::Acquire) {
            return Ok(());
        }

        let mut state = self.state();
        while state.paused && !state.is_ending() {
            state = self.wait(state);
        }
        if state.is_ending() { Err(JobCancelled) } else { Ok(()) }
    }

    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken {
        self.threads.entering(site)
    }

    fn left(&self, token: JobSyscallToken) {
        self.threads.left(token);
    }

    /// An unattended job's questions are answered here, as dismissed: there is
    /// nobody who could see them (0008 §3).
    fn ask(&self, question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        self.checkpoint()?;
        if self.prompts == JobPromptRoute::Unattended {
            return Ok(JobPromptAnswer::Dismissed);
        }

        let prompt = {
            let mut state = self.state();
            state.asked += 1;
            JobPromptId(state.asked)
        };
        self.messages.send(JobStageMessage::Asked { prompt, question }).map_err(|_| JobCancelled)?;

        let _waiting = self.threads.waiting();
        let mut state = self.state();
        loop {
            if state.is_ending() {
                return Err(JobCancelled);
            }
            if let Some(answer) = state.answers.remove(&prompt) {
                return Ok(answer);
            }
            state = self.wait(state);
        }
    }

    /// Returns when the diagnostic has left the job, whichever it is:
    /// `BackendAttempting` must have, before the candidate it names can take the
    /// process down (0007 D4.2), and none is so frequent that waiting costs.
    fn note(&self, diagnostic: JobDiagnostic) {
        let (delivered, wait_for_it) = sync_channel(0);
        if self.messages.send(JobStageMessage::Diagnostic { diagnostic, delivered }).is_ok() {
            // An `Err` in either case: the other end was dropped, which is the
            // signal.
            let _ = wait_for_it.recv();
        }
    }

    fn child_started(&self, pid: u32) -> JobChildToken {
        self.children.started(pid)
    }

    fn child_reaped(&self, token: JobChildToken) {
        self.children.reaped(token);
    }
}

/// Behind [`JobStage::undisturbed`].
#[derive(Debug)]
struct UndisturbedStageControl(Arc<EngineStageControl>);

impl JobStageControl for UndisturbedStageControl {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        Ok(())
    }

    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken {
        self.0.entering(site)
    }

    fn left(&self, token: JobSyscallToken) {
        self.0.left(token);
    }

    /// Nobody who cancelled a job wants to be asked about it.
    fn ask(&self, _question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        Ok(JobPromptAnswer::Dismissed)
    }

    fn note(&self, diagnostic: JobDiagnostic) {
        self.0.note(diagnostic);
    }

    fn child_started(&self, pid: u32) -> JobChildToken {
        self.0.child_started(pid)
    }

    fn child_reaped(&self, token: JobChildToken) {
        self.0.child_reaped(token);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::Command;

    use super::*;

    /// 0008 A3: a stage that waits for its child gets it back when the job is cancelled, and
    /// when another stage fails, and then the same way as anything else that is stopped.
    #[test]
    fn a_child_ends_with_its_job_however_that_ends() {
        let ends: [fn(&EngineStageControl); 2] = [EngineStageControl::cancel, EngineStageControl::stop_the_others];
        for end in ends {
            let (messages, _control_thread) = sync_channel(1);
            let control = Arc::new(EngineStageControl::new(JobId(1), messages, JobPromptRoute::Unattended));
            let stage = JobStage::new(Arc::default(), control.clone());

            let mut child = Command::new("sleep").arg("60").spawn().unwrap();
            let registered = stage.cx.register_child(child.id());
            end(&control);
            assert_eq!(child.wait().unwrap().signal(), Some(9));
            drop(registered);
            assert_eq!(stage.cx.checkpoint(), Err(JobCancelled));
        }
    }
}
