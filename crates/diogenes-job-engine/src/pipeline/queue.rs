//! A bounded queue between two of a job's threads.

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diogenes_archive::JobCancelled;

use super::stage::JobStage;

/// How often a thread that waits for another looks whether the job was cancelled.
/// A cancel need not know who waits for whom.
pub(crate) const LOOK_AGAIN: Duration = Duration::from_millis(20);

/// Holds at most `capacity`, which is what bounds the memory between the two.
///
/// Not `std::sync::mpsc`: its senders wait without end if the receiver is stuck in
/// a system call, and a wait of either end has to be known to
/// [`JobThreads`](super::threads::JobThreads).
pub(crate) struct JobQueue<T> {
    capacity: usize,
    state: Mutex<JobQueueState<T>>,
    changed: Condvar,
}

struct JobQueueState<T> {
    items: VecDeque<T>,
    closed: bool,
}

/// Why something was not put in the queue. It is given back.
#[derive(Debug)]
pub(crate) enum JobQueueRefusal<T> {
    /// By the other end: it wants no more.
    Closed(T),
    Cancelled,
}

impl<T> JobQueue<T> {
    pub(crate) fn holding(capacity: usize) -> Self {
        let state = JobQueueState { items: VecDeque::new(), closed: false };
        Self { capacity: capacity.max(1), state: Mutex::new(state), changed: Condvar::new() }
    }

    /// Waits for room.
    pub(crate) fn push(&self, item: T, stage: &JobStage) -> Result<(), JobQueueRefusal<T>> {
        let mut state = self.state();
        let mut waiting = None;
        loop {
            if state.closed {
                return Err(JobQueueRefusal::Closed(item));
            }
            if state.items.len() < self.capacity {
                state.items.push_back(item);
                self.changed.notify_all();
                return Ok(());
            }
            waiting.get_or_insert_with(|| stage.waiting());
            state = self.wait(state, stage).map_err(|JobCancelled| JobQueueRefusal::Cancelled)?;
        }
    }

    /// `None`: it is closed, and nothing is left in it.
    pub(crate) fn pop(&self, stage: &JobStage) -> Result<Option<T>, JobCancelled> {
        let mut state = self.state();
        let mut waiting = None;
        loop {
            if let Some(item) = state.items.pop_front() {
                self.changed.notify_all();
                return Ok(Some(item));
            }
            if state.closed {
                return Ok(None);
            }
            waiting.get_or_insert_with(|| stage.waiting());
            state = self.wait(state, stage)?;
        }
    }

    /// Without waiting.
    pub(crate) fn try_pop(&self) -> Option<T> {
        let item = self.state().items.pop_front();
        self.changed.notify_all();
        item
    }

    /// Nothing more goes in. From either end.
    pub(crate) fn close(&self) {
        self.state().closed = true;
        self.changed.notify_all();
    }

    fn wait<'q>(&'q self, state: MutexGuard<'q, JobQueueState<T>>, stage: &JobStage) -> Result<MutexGuard<'q, JobQueueState<T>>, JobCancelled> {
        let (state, _) = self.changed.wait_timeout(state, LOOK_AGAIN).unwrap_or_else(PoisonError::into_inner);
        // A paused job stands still in there, and the other end wants the lock.
        drop(state);
        stage.cx.checkpoint()?;
        Ok(self.state())
    }

    fn state(&self) -> MutexGuard<'_, JobQueueState<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// How many and not which: they may be megabytes.
impl<T> fmt::Debug for JobQueue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state();
        f.debug_struct("JobQueue").field("capacity", &self.capacity).field("holds", &state.items.len()).field("closed", &state.closed).finish_non_exhaustive()
    }
}
