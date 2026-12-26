//! The two ends between a job's threads: what a stage holds, and what the
//! control thread hears of it.
//!
//! A stage never touches the `JobLink` and the control thread never touches a
//! file, so a stage stuck in a system call stops nothing but itself (0008 §1.1,
//! §3).

use std::any::Any;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use diogenes_archive::{JobCancelled, JobChildToken, JobStageContext, JobStageControl, JobStageCounters, JobSyscallToken};
use diogenes_job_model::{JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute, JobSyscallSite};
use diogenes_job_proto::{JobAbandonedWorker, JobCommitReport, JobDiagnostic, JobError, JobEvent};

/// What a stage has to say to the control thread, in order.
#[derive(Debug)]
pub(crate) enum JobStageMessage {
    /// Boxed, because the largest event is many times the others' size.
    Event(Box<JobEvent>),
    /// The stage waits on `delivered`, which the control thread drops once the
    /// link has taken the diagnostic.
    Diagnostic { diagnostic: JobDiagnostic, delivered: SyncSender<()> },
    /// The stage waits for the answer.
    Asked { prompt: JobPromptId, question: JobPromptQuestion },
    /// Always the last one.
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
/// [`cx`](Self::cx) alone.
#[derive(Debug)]
pub(crate) struct JobStage {
    pub(crate) cx: JobStageContext,
    messages: SyncSender<JobStageMessage>,
}

impl JobStage {
    pub(crate) fn new(counters: Arc<JobStageCounters>, control: Arc<EngineStageControl>) -> Self {
        Self { messages: control.messages.clone(), cx: JobStageContext::new(counters, control) }
    }

    /// Blocks while the control thread is behind, so that what is on its way
    /// stays a few messages however fast a stage is. `Err`: the control thread
    /// has stopped listening, because this thread was given up on.
    pub(crate) fn emit(&self, event: JobEvent) -> Result<(), JobCancelled> {
        self.messages.send(JobStageMessage::Event(Box::new(event))).map_err(|_| JobCancelled)
    }

    /// Does `work`, and says how it ended whatever happens in it.
    pub(crate) fn run(self, work: impl FnOnce(&Self) -> Result<JobCommitReport, JobStop>) {
        // Nothing that `work` could have left half changed is used afterwards.
        let end = catch_unwind(AssertUnwindSafe(|| work(&self))).map_or_else(JobStageEnd::Panicked, |end| JobStageEnd::Done(Box::new(end)));
        // Nobody listens to a stage that was given up on.
        let _ = self.messages.send(JobStageMessage::Ended(end));
    }
}

/// The engine's side of every [`JobStageContext`] of one job.
#[derive(Debug)]
pub(crate) struct EngineStageControl {
    messages: SyncSender<JobStageMessage>,
    prompts: JobPromptRoute,
    /// Paused or cancelled: whether a checkpoint has to look any further. It is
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
    /// The next number for a prompt or for a system call; both only have to
    /// differ from others of their kind.
    next: u64,
    answers: BTreeMap<JobPromptId, JobPromptAnswer>,
    /// Oldest first, since tokens count up.
    inside: BTreeMap<u64, InsideSyscall>,
    /// How many calls have been entered or left: something is happening.
    syscalls: u64,
}

/// A thread inside a call that may never return.
#[derive(Debug, Clone)]
pub(crate) struct InsideSyscall {
    thread: String,
    pub(crate) site: JobSyscallSite,
    since: Instant,
}

impl InsideSyscall {
    pub(crate) fn abandoned(self) -> JobAbandonedWorker {
        JobAbandonedWorker { thread: self.thread, site: self.site, for_: self.since.elapsed() }
    }

    pub(crate) fn elapsed(&self) -> Duration {
        self.since.elapsed()
    }
}

impl EngineStageControl {
    pub(crate) fn new(messages: SyncSender<JobStageMessage>, prompts: JobPromptRoute) -> Self {
        Self { messages, prompts, interrupted: AtomicBool::new(false), state: Mutex::default(), commanded: Condvar::new() }
    }

    pub(crate) fn set_paused(&self, paused: bool) {
        self.command(|state| state.paused = paused);
    }

    pub(crate) fn cancel(&self) {
        self.command(|state| state.cancelled = true);
    }

    pub(crate) fn answer(&self, prompt: JobPromptId, answer: JobPromptAnswer) {
        self.command(|state| {
            state.answers.insert(prompt, answer);
        });
    }

    /// Every thread inside a system call, longest first.
    pub(crate) fn inside(&self) -> Vec<InsideSyscall> {
        self.state().inside.values().cloned().collect()
    }

    /// Differs from the last time if a system call was entered or left since.
    pub(crate) fn syscalls(&self) -> u64 {
        self.state().syscalls
    }

    fn command(&self, change: impl FnOnce(&mut EngineStageState)) {
        let mut state = self.state();
        change(&mut state);
        self.interrupted.store(state.paused || state.cancelled, Ordering::Release);
        drop(state);
        self.commanded.notify_all();
    }

    /// A panic elsewhere does not spoil what is in here: no method leaves it
    /// half changed. And `left` must not panic.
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
        while state.paused && !state.cancelled {
            state = self.wait(state);
        }
        if state.cancelled { Err(JobCancelled) } else { Ok(()) }
    }

    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken {
        let thread = std::thread::current().name().unwrap_or("a thread without a name").to_owned();
        let mut state = self.state();
        let token = state.next;
        state.next += 1;
        state.syscalls += 1;
        state.inside.insert(token, InsideSyscall { thread, site, since: Instant::now() });
        JobSyscallToken(token)
    }

    fn left(&self, token: JobSyscallToken) {
        let mut state = self.state();
        state.syscalls += 1;
        state.inside.remove(&token.0);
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
            state.next += 1;
            JobPromptId(state.next)
        };
        self.messages.send(JobStageMessage::Asked { prompt, question }).map_err(|_| JobCancelled)?;

        let mut state = self.state();
        loop {
            if state.cancelled {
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

    /// Nothing that lists an archive starts a process. Whoever writes something
    /// that does would find its child outliving a cancel, in silence, if this did
    /// nothing.
    fn child_started(&self, pid: u32) -> JobChildToken {
        unimplemented!("ending a child process with its job is roadmap package M2.B's; asked to look after process {pid}")
    }

    fn child_reaped(&self, _token: JobChildToken) {}
}
