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

use std::collections::BTreeSet;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::ThreadId;

use diogenes_ui_model::OperationId;

use crate::job::JobId;
use crate::{OperationCompletion, OperationRefusal, OperationRefusalReason};

#[derive(Debug)]
struct Reply {
    progress: Mutex<ReplyProgress>,
    answered: Condvar,
}

#[derive(Debug, Default)]
struct ReplyProgress {
    /// By item of the call; `None` for one that is over. A place and not a list to search, so that
    /// the end of one job among thousands costs what any other does.
    awaited: Vec<Option<AwaitedJob>>,
    outcome: Option<Result<OperationCompletion, OperationRefusal>>,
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
    (ReplySlot { operation, performed: false, reply: Arc::clone(&reply) }, PendingOutcome { reply, ui_thread })
}

/// A job that an answer waits for (0029 item 4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwaitedJob {
    /// Which.
    pub job: JobId,
    /// `false`: it was running already when the request came, for somebody else, such as the
    /// listing of an archive that is being opened. A caller that loses interest leaves it alone.
    pub begun_by_this_request: bool,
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

    /// The jobs the answer still waits for, in the order of what was asked for, each once. Empty
    /// until the store has begun, when it has answered, and for good if the request awaits none.
    ///
    /// With it a caller that has lost interest can cancel what was
    /// [begun by its request](AwaitedJob::begun_by_this_request), and nothing else (0010 D5.6), by
    /// [`Intent::JobControlRequested`](crate::Intent::JobControlRequested).
    pub fn jobs(&self) -> Vec<AwaitedJob> {
        let awaited: Vec<_> = self.reply.progress().awaited.iter().flatten().copied().collect();
        let mut named = BTreeSet::new();
        awaited.into_iter().filter(|awaited| named.insert(awaited.job)).collect()
    }
}

/// Where the store puts the answer. Completed by library code only
/// (0003 A22). If it is dropped without an answer, the caller is told that the
/// request was not done, or, if it had begun, that nobody knows; and is never left waiting.
#[derive(Debug)]
pub struct ReplySlot {
    operation: OperationId,
    /// Whether the application has been called for it, or may have been.
    performed: bool,
    reply: Arc<Reply>,
}

impl ReplySlot {
    pub(crate) fn complete(self, outcome: Result<OperationCompletion, OperationRefusal>) {
        self.answer(outcome);
    }

    /// From here on something may be done for it, so that it can no longer be said that nothing was.
    pub(crate) fn begins(&mut self) {
        self.performed = true;
    }

    /// Nobody holds the other end any more, so nobody will ever read an answer. (Whoever asked still
    /// counts as having asked: 0030 item 3.)
    pub(crate) fn is_abandoned(&self) -> bool {
        Arc::strong_count(&self.reply) == 1
    }

    /// The answer waits for these jobs, by item of the call. Says so to the caller now.
    pub(crate) fn awaits(&self, awaited: Vec<Option<AwaitedJob>>) {
        self.reply.progress().awaited = awaited;
    }

    /// The job of this item has ended.
    pub(crate) fn awaits_no_longer(&self, item: usize) {
        if let Some(awaited) = self.reply.progress().awaited.get_mut(item) {
            *awaited = None;
        }
    }

    /// Another job does what this item's was to do. It is as much the caller's as that was.
    pub(crate) fn awaits_instead(&self, item: usize, job: JobId) {
        if let Some(Some(awaited)) = self.reply.progress().awaited.get_mut(item) {
            awaited.job = job;
        }
    }

    fn answer(&self, outcome: Result<OperationCompletion, OperationRefusal>) {
        let mut progress = self.reply.progress();
        if progress.outcome.is_none() {
            progress.outcome = Some(outcome);
            self.reply.answered.notify_all();
        }
    }
}

impl Drop for ReplySlot {
    fn drop(&mut self) {
        let (reason, message) = if self.performed {
            (
                OperationRefusalReason::AnswerLost,
                "The app closed before it could say what came of this request. Look at what is open before you ask again.",
            )
        } else {
            (OperationRefusalReason::NotNow, "The app closed before it could answer this request. Open it and ask again.")
        };
        self.answer(Err(OperationRefusal { operation: self.operation, reason, message: message.to_owned() }));
    }
}
