//! Holding on to a job that was started.

use diogenes_job_model::{JobId, JobProgressSnapshot, JobPromptAnswer, JobPromptId};
use diogenes_job_proto::JobEnd;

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
/// The methods panic until roadmap package M1.I gives them a job to reach.
#[derive(Debug)]
pub struct JobHandle {
    id: JobId,
}

impl JobHandle {
    /// The one its specification named.
    pub fn id(&self) -> JobId {
        self.id
    }

    /// Always the latest snapshot, whether or not an observer was told of it.
    /// Before the first: nothing done, of an unknown total.
    pub fn progress(&self) -> JobProgressSnapshot {
        self.not_yet("progress")
    }

    /// Asks the job to pause: cooperatively, between chunks or entries. The host
    /// never suspends a process that holds file handles (0008 §3).
    pub fn pause(&self) {
        self.not_yet("pause")
    }

    pub fn resume(&self) {
        self.not_yet("resume")
    }

    /// Asks the job to stop, and starts the ladder that ends it if it does not
    /// (0008 §3).
    pub fn cancel(&self) {
        self.not_yet("cancel")
    }

    /// Answers a question the job raised. An answer to one that was withdrawn
    /// meanwhile is dropped.
    pub fn answer(&self, prompt: JobPromptId, answer: JobPromptAnswer) {
        let _ = (prompt, answer);
        self.not_yet("answer")
    }

    /// Blocks until the job has ended, and says how; as often as it is asked.
    /// For a command line, automation verbs and tests. Never on the UI thread
    /// (0008 §3), nor from the job's own observer, which would wait for itself.
    pub fn wait(&self) -> JobEnd {
        self.not_yet("wait")
    }

    fn not_yet(&self, method: &str) -> ! {
        unimplemented!("JobHandle::{method} has only its signature until roadmap package M1.I; asked of {:?}", self.id)
    }
}
