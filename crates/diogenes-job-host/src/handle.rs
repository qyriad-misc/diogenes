//! Holding on to a job that was started.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use diogenes_job_model::{JobAmount, JobCommand, JobId, JobProgressSnapshot, JobPromptAnswer, JobPromptId, JobTotal};
use diogenes_job_proto::ArchiveJobEnd;

/// A job that was started (0008 §3). Dropping it does not stop the job (no
/// ruling says so; a job is stopped by asking, and its observer goes on).
///
/// Every method but [`wait`](Self::wait) returns at once. A command to a job
/// that has ended does nothing, and that is not an error: the click was on its
/// way (0012 C8). That a command took effect is seen in the job's events.
///
/// No realiser holds one: a view of a job reads the store, and its controls
/// dispatch an intent (0012 C8).
///
/// Only a host makes one, and how it reaches its host is private to this crate.
#[derive(Debug)]
pub struct JobHandle {
    id: JobId,
    line: Arc<JobLine>,
}

impl JobHandle {
    pub(crate) fn new(id: JobId, line: Arc<JobLine>) -> Self {
        Self { id, line }
    }

    /// The one its specification named.
    pub fn id(&self) -> JobId {
        self.id
    }

    /// Always the latest snapshot, whether or not an observer was told of it.
    /// Before the first: nothing done, of an unknown total.
    pub fn progress(&self) -> JobProgressSnapshot {
        self.line.state().progress.clone()
    }

    /// Asks the job to pause: cooperatively, between chunks or entries. The host
    /// never suspends a process that holds file handles (0008 §3).
    pub fn pause(&self) {
        self.line.command(JobCommand::Pause);
    }

    pub fn resume(&self) {
        self.line.command(JobCommand::Resume);
    }

    /// Asks the job to stop, and starts the ladder that ends it if it does not
    /// (0008 §3).
    pub fn cancel(&self) {
        self.line.command(JobCommand::Cancel);
    }

    /// Answers a question the job raised. An answer to one that was withdrawn
    /// meanwhile is dropped.
    pub fn answer(&self, prompt: JobPromptId, answer: JobPromptAnswer) {
        self.line.command(JobCommand::Answer { prompt, answer });
    }

    /// Blocks until the job has ended, and says how; as often as it is asked.
    /// For a command line, automation verbs and tests. Never on the UI thread
    /// (0008 §3), nor from the job's own observer, which would wait for itself.
    ///
    /// The observer has been told of the end by the time this returns.
    pub fn wait(&self) -> ArchiveJobEnd {
        let mut state = self.line.state();
        loop {
            if let Some(end) = &state.end {
                return end.clone();
            }
            state = self.line.ended.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// What a handle and its host both hold: commands one way, progress and the end
/// the other. Neither holds the lock for longer than it takes to look, so no
/// method of a handle waits for a job except `wait`.
#[derive(Debug)]
pub(crate) struct JobLine {
    state: Mutex<JobLineState>,
    ended: Condvar,
}

#[derive(Debug)]
struct JobLineState {
    commands: VecDeque<JobCommand>,
    progress: JobProgressSnapshot,
    end: Option<ArchiveJobEnd>,
}

impl JobLine {
    pub(crate) fn new() -> Self {
        let nothing = JobAmount { done: 0, total: JobTotal::Unknown };
        let progress = JobProgressSnapshot { bytes: nothing, entries: nothing, current_entry: None, bytes_per_second: None, folders: nothing, removed: 0 };
        Self { state: Mutex::new(JobLineState { commands: VecDeque::new(), progress, end: None }), ended: Condvar::new() }
    }

    /// The oldest command that was not taken yet.
    pub(crate) fn take_command(&self) -> Option<JobCommand> {
        self.state().commands.pop_front()
    }

    /// Whether the job has been told to stop and has not taken the command yet.
    pub(crate) fn is_cancelled(&self) -> bool {
        self.state().commands.contains(&JobCommand::Cancel)
    }

    pub(crate) fn set_progress(&self, progress: JobProgressSnapshot) {
        self.state().progress = progress;
    }

    /// Lets everyone go who waits, now or later. After the observer was told.
    pub(crate) fn end(&self, end: ArchiveJobEnd) {
        let mut state = self.state();
        state.commands.clear();
        state.end = Some(end);
        drop(state);
        self.ended.notify_all();
    }

    fn command(&self, command: JobCommand) {
        let mut state = self.state();
        // Nobody will take it, and an answer can be a password.
        if state.end.is_none() {
            state.commands.push_back(command);
        }
    }

    /// Nothing panics while it holds the lock, so there is nothing to distrust.
    fn state(&self) -> MutexGuard<'_, JobLineState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
