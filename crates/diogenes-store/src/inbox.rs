//! The way into the store from other threads, and the wake that follows
//! (0003 D4).

use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::ThreadId;

use diogenes_job_model::JobEnd;
use diogenes_job_proto::{ArchiveJobEnding, JobEvent, JobObserver};
use diogenes_ui_model::OperationId;

use crate::job::{JobId, JobProgressSnapshot};
use crate::remote::reply_pair;
use crate::{DocumentId, DocumentPublication, Intent, Message, PendingOutcome, StoreInput};

/// The one thing a platform must supply to the store: "have the UI thread call
/// [`StoreHandle::run_turn`](crate::StoreHandle::run_turn) soon" (0003 D4).
pub trait UiThreadWaker: Send + Sync + Debug {
    /// Callable from any thread, *including the UI thread*. Must return without
    /// running the callback: the callback runs later, on the UI thread, from the
    /// loop.
    ///
    /// One call asks for one turn. The store calls it again only after that turn
    /// has begun, however much arrives meanwhile, so an implementation needs no
    /// coalescing of its own and must not lose a call.
    ///
    /// Several obvious functions break the rule by running the callback at once
    /// when called on the UI thread: `g_main_context_invoke`, and
    /// `QMetaObject::invokeMethod` with its default connection (0003
    /// "Corrections to the briefs"). `run_turn` panics if that happens.
    fn wake(&self);
}

/// The store, as every other thread sees it: a place to put messages and
/// requests, and a shelf of published documents (0003 D4). `Send + Sync`, cheap
/// to clone; nothing here blocks but for the length of a push.
///
/// Make it first, before the platform's run loop and before the store
/// (0003 A13): job hosts and automation endpoints are built around it, and what
/// arrives early waits. Then hand it to [`Store::new`](crate::Store::new).
#[derive(Debug, Clone)]
pub struct StoreInbox {
    shared: Arc<InboxShared>,
}

#[derive(Debug)]
struct InboxShared {
    contents: Mutex<InboxContents>,
    /// A wake has been asked for and its turn has not begun.
    wake_pending: AtomicBool,
    waker: Arc<dyn UiThreadWaker>,
    publications: Mutex<BTreeMap<DocumentId, Arc<DocumentPublication>>>,
    ui_thread: Arc<OnceLock<ThreadId>>,
}

#[derive(Debug, Default)]
struct InboxContents {
    queue: VecDeque<StoreInput>,
    /// Latest wins, for each job.
    progress: BTreeMap<JobId, JobProgressSnapshot>,
    /// The store is gone; nothing will be read again.
    closed: bool,
}

thread_local! {
    /// This thread is inside a call of `UiThreadWaker::wake`.
    static INSIDE_WAKE: Cell<bool> = const { Cell::new(false) };
}

/// Which operation it asks for by name; empty if it asks for something else.
pub(crate) fn operation_of(intent: &Intent) -> OperationId {
    match intent {
        Intent::OperationRequested { operation, .. } => *operation,
        _ => OperationId(""),
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // No code of ours panics while holding one of these, and each is whole
    // between any two statements that write it.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl StoreInbox {
    /// An empty inbox that calls `waker` when something arrives.
    pub fn new(waker: Arc<dyn UiThreadWaker>) -> Self {
        Self {
            shared: Arc::new(InboxShared {
                contents: Mutex::default(),
                wake_pending: AtomicBool::new(false),
                waker,
                publications: Mutex::default(),
                ui_thread: Arc::default(),
            }),
        }
    }

    /// Puts a message in the queue. First in, first out, over all threads that
    /// post; never merged, never dropped while the store lives.
    pub fn post(&self, message: Message) {
        self.enqueue(StoreInput::Message(message));
    }

    /// Replaces the job's progress that nobody has looked at yet. The only way
    /// in that loses anything, and what it loses is out of date.
    pub fn post_latest_progress(&self, job: JobId, progress: JobProgressSnapshot) {
        {
            let mut contents = locked(&self.shared.contents);
            if contents.closed {
                return;
            }
            contents.progress.insert(job, progress);
        }
        self.request_wake();
    }

    /// Reports what a person did, from a thread other than the store's, where a platform calls back.
    /// There is no answer: what is refused is told to them (0030 item 3), as with
    /// [`StoreHandle::dispatch`](crate::StoreHandle::dispatch). It waits its turn with the messages.
    pub fn dispatch(&self, intent: Intent) {
        self.enqueue(StoreInput::Intent(intent));
    }

    /// Asks for what a user could ask for, from another thread (0003 D8.2), for whoever waits for
    /// the answer. It waits its turn with the messages.
    ///
    /// Who makes the request hears of what is refused, *instead of* the person who may have
    /// caused it, and also if they drop the result. So an entry point that states a person's
    /// origin calls this only if it can show them the answer itself. If it cannot, as one
    /// that a file manager starts, it calls [`dispatch`](Self::dispatch) (0030 item 3).
    pub fn request(&self, intent: Intent) -> PendingOutcome {
        let (reply, pending) = reply_pair(operation_of(&intent), Arc::clone(&self.shared.ui_thread));
        self.enqueue(StoreInput::Remote { intent, reply });
        pending
    }

    /// The document as last published. `None` if it is not open. Any thread; a
    /// lock is held only to clone an `Arc` (0003 D8.1).
    pub fn publication(&self, document: DocumentId) -> Option<Arc<DocumentPublication>> {
        locked(&self.shared.publications).get(&document).cloned()
    }

    /// What to give a job host along with this job (0003 D4.5). One for each
    /// job, because a [`JobObserver`] is not told which job it hears from.
    pub fn observer(&self, job: JobId) -> StoreJobObserver {
        StoreJobObserver { inbox: self.clone(), job }
    }

    fn enqueue(&self, input: StoreInput) {
        {
            let mut contents = locked(&self.shared.contents);
            if contents.closed {
                // Dropping a request answers it. Not under the lock: the
                // message may own a great deal.
                drop(contents);
                drop(input);
                return;
            }
            contents.queue.push_back(input);
        }
        self.request_wake();
    }

    /// One call of the waker for each turn, whatever arrives (0003 D4.1).
    pub(crate) fn request_wake(&self) {
        if self.shared.wake_pending.swap(true, Ordering::AcqRel) {
            return;
        }

        #[derive(Debug)]
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                INSIDE_WAKE.set(self.0);
            }
        }
        let _restore = Restore(INSIDE_WAKE.replace(true));
        self.shared.waker.wake();
    }

    /// From here on, whatever arrives asks for another wake. Before draining,
    /// so that nothing arrives unnoticed in between.
    pub(crate) fn wake_was_heard(&self) {
        self.shared.wake_pending.store(false, Ordering::Release);
    }

    pub(crate) fn assert_not_inside_wake(&self) {
        assert!(
            !INSIDE_WAKE.get(),
            "`StoreHandle::run_turn` was called from inside `UiThreadWaker::wake` ({:?}). A waker must return first and have the \
             loop call back later, or the store would be re-entered from wherever it was woken (0003 D4)",
            self.shared.waker,
        );
    }

    /// Called once, by the store, on its thread.
    pub(crate) fn belongs_to_this_thread(&self) {
        let first = self.shared.ui_thread.set(std::thread::current().id()).is_ok();
        assert!(first, "this `StoreInbox` already belongs to a store; a process has one store, and a store one inbox (0003 D1)");
    }

    pub(crate) fn take_next(&self) -> Option<StoreInput> {
        locked(&self.shared.contents).queue.pop_front()
    }

    pub(crate) fn take_progress(&self) -> BTreeMap<JobId, JobProgressSnapshot> {
        std::mem::take(&mut locked(&self.shared.contents).progress)
    }

    /// Samples that a turn had no time for. One that has come since is newer.
    pub(crate) fn put_back_progress(&self, left: impl Iterator<Item = (JobId, JobProgressSnapshot)>) {
        let mut contents = locked(&self.shared.contents);
        for (job, progress) in left {
            contents.progress.entry(job).or_insert(progress);
        }
    }

    pub(crate) fn has_waiting(&self) -> bool {
        let contents = locked(&self.shared.contents);
        !contents.queue.is_empty() || !contents.progress.is_empty()
    }

    pub(crate) fn publish(&self, publication: Arc<DocumentPublication>) {
        locked(&self.shared.publications).insert(publication.document, publication);
    }

    pub(crate) fn withdraw_publication(&self, document: DocumentId) {
        locked(&self.shared.publications).remove(&document);
    }

    /// The store is going. Whoever waits for an answer gets one.
    pub(crate) fn close(&self) {
        let left = {
            let mut contents = locked(&self.shared.contents);
            contents.closed = true;
            std::mem::take(&mut contents.queue)
        };
        drop(left);
        locked(&self.shared.publications).clear();
    }
}

/// The one [`JobObserver`] the app uses: it forwards what a job host says to
/// the store's inbox and does nothing else (0003 D4.5). Any thread.
#[derive(Debug, Clone)]
pub struct StoreJobObserver {
    inbox: StoreInbox,
    job: JobId,
}

impl JobObserver for StoreJobObserver {
    fn progress(&self, snap: &JobProgressSnapshot) {
        self.inbox.post_latest_progress(self.job, snap.clone());
    }

    fn event(&self, event: &JobEvent) {
        match event {
            // The stream's one lossy variant takes the lossy way, by whichever
            // method a host hands it over.
            JobEvent::Progress(progress) => self.progress(progress),
            // The host tells the end by itself, and may know better. This one has thousands of texts
            // in it, which would be copied, and freed on the UI thread, for nobody.
            JobEvent::Finished(_) => {}
            event => self.inbox.post(Message::JobEvent { job: self.job, event: event.clone() }),
        }
    }

    fn ended(&self, end: &JobEnd, archive: Option<&ArchiveJobEnding>) {
        self.inbox.post(Message::JobEnded { job: self.job, end: end.clone(), archive: archive.cloned().map(Box::new) });
    }
}
