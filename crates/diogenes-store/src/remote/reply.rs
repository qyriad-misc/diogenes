//! The two ends of a request from another thread.
//!
//! This is the one place in the store where a thread may block. It is the
//! *caller's* thread, never the UI thread, and `PendingOutcome::wait` asserts
//! that; hence the two lints it is excused from, here and nowhere else.
#![expect(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "a remote caller waits on its own thread (0003 D8.2); `wait` panics on the UI thread"
)]

use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::ThreadId;

use diogenes_ui_model::OperationId;

use crate::job::JobId;
use crate::{OperationCompletion, OperationRefusal, OperationRefusalReason};

type Outcome = Result<OperationCompletion, OperationRefusal>;

#[derive(Debug)]
struct Reply {
    progress: Mutex<ReplyProgress>,
    answered: Condvar,
}

#[derive(Debug, Default)]
struct ReplyProgress {
    job: Option<JobId>,
    outcome: Option<Outcome>,
}

impl Reply {
    fn progress(&self) -> MutexGuard<'_, ReplyProgress> {
        // Nothing here can panic while holding it, and half an answer is not a
        // state it can be in.
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(crate) fn reply_pair(operation: OperationId, ui_thread: Arc<OnceLock<ThreadId>>) -> (ReplySlot, PendingOutcome) {
    let reply = Arc::new(Reply { progress: Mutex::default(), answered: Condvar::new() });
    (ReplySlot { operation, reply: Arc::clone(&reply) }, PendingOutcome { reply, ui_thread })
}

/// What a request from another thread will come to (0003 D8.2).
///
/// `Send`, `Sync` and `Clone`, so that one thread can wait while another watches
/// for the job (0010 "Consequences"). Dropping it abandons the answer and not
/// the request, which is done all the same.
#[derive(Debug, Clone)]
pub struct PendingOutcome {
    reply: Arc<Reply>,
    ui_thread: Arc<OnceLock<ThreadId>>,
}

impl PendingOutcome {
    /// Blocks the calling thread until the request is answered: at once for a
    /// change of state, and when the job ends for a verb that starts one, which
    /// can be hours. What was done is published by then, so
    /// [`StoreInbox::publication`](crate::StoreInbox::publication) shows it. Always answered: a request the store never got to, because
    /// the app was closing, is refused.
    ///
    /// Never on a thread that serves other callers too (0010 D3.5).
    ///
    /// # Errors
    ///
    /// The refusal, if it was not done. Its `operation` is empty if the request
    /// was not for an operation.
    ///
    /// # Panics
    ///
    /// On the store's thread, which would then wait for itself for ever. An
    /// endpoint the platform calls there dispatches through its
    /// [`StoreHandle`](crate::StoreHandle) and uses the platform's own deferred
    /// reply (0003 D8.3).
    pub fn wait(&self) -> Result<OperationCompletion, OperationRefusal> {
        assert!(
            self.ui_thread.get() != Some(&std::thread::current().id()),
            "`PendingOutcome::wait` was called on the UI thread, which is the thread that would answer; \
             dispatch through `StoreHandle` there, and reply later with the platform's own means (0003 D8.3)"
        );
        let progress = self.reply.answered.wait_while(self.reply.progress(), |progress| progress.outcome.is_none());
        progress.unwrap_or_else(PoisonError::into_inner).outcome.clone().expect("the wait ends when there is an outcome")
    }

    /// The outcome, if there is one yet. Never blocks.
    pub fn outcome(&self) -> Option<Result<OperationCompletion, OperationRefusal>> {
        self.reply.progress().outcome.clone()
    }

    /// The job the answer is waiting for. `None` until the store has started
    /// one, and for good if the request starts none. With it a caller that has
    /// lost interest can cancel (0010 D5.6), by
    /// [`Intent::JobControlRequested`](crate::Intent::JobControlRequested).
    pub fn job(&self) -> Option<JobId> {
        self.reply.progress().job
    }
}

/// Where the store puts the answer. Completed by library code only
/// (0003 A22). If it is dropped without an answer, the caller is told that the
/// request was not done, and is never left waiting.
#[derive(Debug)]
pub struct ReplySlot {
    operation: OperationId,
    reply: Arc<Reply>,
}

impl ReplySlot {
    pub(crate) fn complete(self, outcome: Outcome) {
        self.answer(outcome);
    }

    /// The answer will be this job's end. Says so to the caller now.
    pub(crate) fn awaits(&self, job: JobId) {
        self.reply.progress().job = Some(job);
    }

    fn answer(&self, outcome: Outcome) {
        let mut progress = self.reply.progress();
        if progress.outcome.is_none() {
            progress.outcome = Some(outcome);
            self.reply.answered.notify_all();
        }
    }
}

impl Drop for ReplySlot {
    fn drop(&mut self) {
        self.answer(Err(OperationRefusal {
            operation: self.operation,
            reason: OperationRefusalReason::NotNow,
            message: "The app closed before it could answer this request. Open it and ask again.".to_owned(),
        }));
    }
}
