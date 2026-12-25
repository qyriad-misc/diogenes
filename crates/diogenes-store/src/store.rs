//! The running store, and the turn (0003 D4; 0011 D6). The only file of this
//! crate that reads a clock.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::rc::Rc;
use std::time::{Duration, Instant};

use diogenes_ui_model::{CollectionId, Observable};

use crate::{
    AppState, ChangeSet, CollectionTransition, EffectExecutor, Intent, Message, ObservableValue, ObservableWriter, StoreApplication,
    StoreDiagnostic, StoreInbox, StoreInput, StoreView, update,
};

/// The store's patience and pace (0003 "Decision"). Defaults, not ceilings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreTuning {
    /// What one `update` may take before a diagnostic is written. 2 ms, stated
    /// for release builds (0003 D2.5).
    pub update_budget: Duration,
    /// How long one turn goes on taking messages before it lets the platform's
    /// loop run. 4 ms (0003 D2.5).
    pub turn_budget: Duration,
    /// A streamed listing arrives as at most one transition in this time. For
    /// the derivation workers. 250 ms (0003 D7.4).
    pub listing_cadence: Duration,
    /// Up to how many selected rows the store projects itself, where the user
    /// has overtaken a worker. 4096 (0003 D6.4). Not used before M1.G.
    pub sync_projection_limit: u32,
    /// How many diagnostics are kept; the oldest go first. 256, a number no
    /// ruling gives.
    pub diagnostics_kept: usize,
}

impl Default for StoreTuning {
    fn default() -> Self {
        Self {
            update_budget: Duration::from_millis(2),
            turn_budget: Duration::from_millis(4),
            listing_cadence: Duration::from_millis(250),
            sync_projection_limit: 4096,
            diagnostics_kept: 256,
        }
    }
}

/// All state of the running app, confined to the UI thread (0003 D1.1). One per
/// process. Made there, wrapped in a [`StoreHandle`], and `!Send`.
#[derive(Debug)]
pub struct Store {
    /// The application, erased here and nowhere earlier (0011 D6).
    state: Box<AppState>,
    executor: Box<dyn EffectExecutor>,
    inbox: StoreInbox,
    tuning: StoreTuning,
    /// Since the last turn.
    changed: ChangeSet,
    /// Any input at all since the last turn.
    touched: bool,
    /// A thread owns this, whatever its fields come to be.
    not_send: PhantomData<*const ()>,
}

impl Store {
    /// Starts the store on this thread, which is from now on the UI thread. The
    /// observables are derived once at once, so the first thing a realiser reads
    /// is right.
    ///
    /// `inbox` was made before, with the platform's waker: whoever has a clone of
    /// it may have posted already, and that is handled in the first turn. (0011
    /// D6 lists the arguments as "executor, waker, tuning". The inbox holds the
    /// waker and is passed in its place, because the executor, made earlier, has
    /// to know where to post.)
    ///
    /// # Panics
    ///
    /// If the inbox already belongs to a store.
    pub fn new<A: StoreApplication>(state: AppState<A>, executor: Box<dyn EffectExecutor>, inbox: StoreInbox, tuning: StoreTuning) -> Self {
        inbox.belongs_to_this_thread();
        let mut state: Box<AppState> = Box::new(state);
        state.store.diagnostics.set_limit(tuning.diagnostics_kept);
        let mut changed = ChangeSet::new(state.store.definition);
        state.application.derive_observables(&mut ObservableWriter::new(&mut state.store, &mut changed));

        let mut store = Self { state, executor, inbox, tuning, changed, touched: true, not_send: PhantomData };
        store.publish();
        store.inbox.request_wake();
        store
    }

    /// Everything there is to read.
    pub fn view(&self) -> StoreView<'_> {
        self.state.store.view()
    }

    /// The application, if it is a `T`. The one sanctioned downcast, for
    /// hand-written parts in a composition root (0011 D6). Two callers wanting
    /// the same fact want an observable.
    pub fn application<T: StoreApplication>(&self) -> Option<&T> {
        let application: &dyn Any = &self.state.application;
        application.downcast_ref()
    }

    /// Where other threads post. Clone it.
    pub fn inbox(&self) -> &StoreInbox {
        &self.inbox
    }

    /// What the store did not do, or did otherwise than asked: the latest,
    /// oldest first. A composition root should show them somewhere; the store
    /// prints nothing.
    pub fn diagnostics(&self) -> impl Iterator<Item = &StoreDiagnostic> {
        self.state.store.diagnostics.iter()
    }

    /// How many older ones have been dropped to keep the list bounded.
    pub fn diagnostics_forgotten(&self) -> u64 {
        self.state.store.diagnostics.forgotten()
    }

    fn handle(&mut self, input: StoreInput) {
        let name = input.name();
        let began = Instant::now();
        let effects = update(&mut self.state, input, &mut self.changed);
        let took = began.elapsed();

        if took > self.tuning.update_budget {
            let budget = self.tuning.update_budget;
            self.state.store.diagnostics.write(StoreDiagnostic::UpdateOverBudget { input: name, took, budget });
        }
        for effect in effects {
            self.executor.execute(effect, self.state.store.view());
        }
        self.publish();
        for (reply, outcome) in std::mem::take(&mut self.state.store.outbox.answers) {
            reply.complete(outcome);
        }
        self.touched = true;
    }

    /// Takes what has arrived, until there is no more or the turn's time is up.
    /// `true`: there is more. At least one input is handled, however slow.
    fn drain(&mut self) -> bool {
        let began = Instant::now();
        // First, so that a flood of messages cannot keep progress from showing.
        for (job, progress) in self.inbox.take_progress() {
            // A job that has ended while its last sample lay here needs none.
            if self.view().job(job).is_none_or(|known| known.ending.is_none()) {
                self.handle(StoreInput::Message(Message::JobProgressed { job, progress }));
            }
        }
        while let Some(input) = self.inbox.take_next() {
            self.handle(input);
            if began.elapsed() >= self.tuning.turn_budget {
                return self.inbox.has_waiting();
            }
        }
        false
    }

    fn publish(&mut self) {
        for document in std::mem::take(&mut self.state.store.outbox.publish) {
            match self.state.store.publication_of(document) {
                Some(publication) => self.inbox.publish(publication),
                None => self.inbox.withdraw_publication(document),
            }
        }
    }

    /// `None`: nothing has happened since the last one.
    fn take_turn(&mut self) -> Option<StoreTurn> {
        if !std::mem::take(&mut self.touched) {
            return None;
        }
        let nothing = ChangeSet::new(self.state.store.definition);
        let outbox = std::mem::take(&mut self.state.store.outbox);
        Some(StoreTurn {
            changed: std::mem::replace(&mut self.changed, nothing),
            transitions: outbox.transitions.into_values().collect(),
            selections_set_by_store: outbox.selections_set_by_store.into_iter().collect(),
        })
    }
}

/// Whoever still waits for an answer is told that none will come.
impl Drop for Store {
    fn drop(&mut self) {
        self.inbox.close();
    }
}

/// What one turn changed (0003 D4). It covers everything since the last one,
/// `dispatch`es included.
///
/// Prompts, jobs and documents are not in it, because no ruling gives them a
/// place: a turn is handed over whenever *any* input was handled, and a sink
/// compares [`StoreView::prompts`], [`jobs`](StoreView::jobs) and
/// [`documents`](StoreView::documents), each of which is short, with what it is
/// showing.
#[derive(Debug)]
pub struct StoreTurn {
    /// The observables whose value differs.
    pub changed: ChangeSet,
    /// At most one for each collection of each document.
    pub transitions: Vec<CollectionTransition>,
    /// Collections whose toolkit-side selection may not be what the store has:
    /// give the toolkit the store's, in every document that shows one
    /// (0003 D6.2, D6.5).
    pub selections_set_by_store: Vec<CollectionId>,
}

/// The realiser's half of a turn: brings widgets up to date with the store
/// (0003 D4, D9).
pub trait ChangeSink: Debug {
    /// Called on the UI thread, once for each turn in which anything happened.
    ///
    /// Apply the transitions, then what `turn.changed` names, then open and
    /// close what prompts, jobs and documents call for. The store may be read
    /// throughout, by toolkit callbacks that this sets off too; what they
    /// [`dispatch`](StoreHandle::dispatch) is applied after this returns.
    ///
    /// Do not wait in here, and run no nested event loop: no turn can begin
    /// until it returns. A dialog is shown now and answered later.
    fn apply(&mut self, store: &Store, turn: &StoreTurn);
}

/// What realisers hold: the store, shared by everything on the UI thread
/// (0003 D4). Cheap to clone, and cannot leave the thread.
#[derive(Debug, Clone)]
pub struct StoreHandle {
    store: Rc<RefCell<Store>>,
    /// Dispatched while the store was being read, in order.
    deferred: Rc<RefCell<VecDeque<Intent>>>,
    /// A turn was asked for while the store was being read.
    turn_missed: Rc<Cell<bool>>,
    inbox: StoreInbox,
}

impl StoreHandle {
    /// Takes the store over. Clone the handle to share it.
    pub fn new(store: Store) -> Self {
        let inbox = store.inbox.clone();
        Self { store: Rc::new(RefCell::new(store)), deferred: Rc::default(), turn_missed: Rc::default(), inbox }
    }

    /// Reports what the user did. Applied before this returns, so a read
    /// straight after sees it; effects are with the executor by then. Widgets
    /// are updated in the turn that follows, never in here (0003 D4.2).
    ///
    /// From inside [`ChangeSink::apply`] or [`with`](Self::with) it is queued
    /// instead, and applied, in order, as soon as that is over (0003 D4.3). It
    /// never panics for having been called at the wrong time.
    pub fn dispatch(&self, intent: Intent) {
        self.deferred.borrow_mut().push_back(intent);
        self.apply_deferred();
        self.make_up_for_missed_turn();
        self.inbox.request_wake();
    }

    /// An observable's value now: for a toolkit that *asks*, as
    /// `validateMenuItem:` does (0003 D7.1). Any time, `apply` included.
    ///
    /// # Panics
    ///
    /// As [`StoreView::get`]. And, as [`with`](Self::with), from inside an
    /// effect executor.
    pub fn read<T: ObservableValue>(&self, key: Observable<T>) -> T {
        self.with(|store| store.view().get(key))
    }

    /// Reads anything else.
    ///
    /// # Panics
    ///
    /// If called from inside [`EffectExecutor::execute`], which is handed a view
    /// of its own.
    pub fn with<R>(&self, read: impl FnOnce(&Store) -> R) -> R {
        let result = {
            let store = self.store.try_borrow().expect(
                "the store was read through its handle in the middle of an `update`; an effect executor reads the view it is given",
            );
            read(&store)
        };
        self.apply_deferred();
        self.make_up_for_missed_turn();
        result
    }

    /// Where other threads post. Clone it.
    pub fn inbox(&self) -> &StoreInbox {
        &self.inbox
    }

    /// One turn: takes what has arrived through `update`, then hands `sink` what
    /// changed (0003 D4.3). This is what the platform's loop calls when the
    /// [`UiThreadWaker`](crate::UiThreadWaker) has asked it to, and nothing else
    /// does.
    ///
    /// If there is more than a turn has time for, or something was dispatched
    /// from inside `apply`, it asks for another. Called from inside `apply` or
    /// [`with`](Self::with), by an event loop that ran there, it does nothing and
    /// is made up for.
    ///
    /// # Panics
    ///
    /// If called from inside `UiThreadWaker::wake`.
    pub fn run_turn(&self, sink: &mut dyn ChangeSink) {
        self.inbox.assert_not_inside_wake();
        let Ok(mut store) = self.store.try_borrow_mut() else {
            self.turn_missed.set(true);
            return;
        };

        self.inbox.wake_was_heard();
        self.drain_deferred(&mut store);
        let mut more = store.drain();
        let turn = store.take_turn();
        drop(store);

        if let Some(turn) = turn {
            sink.apply(&self.store.borrow(), &turn);
        }

        more |= self.apply_deferred();
        self.make_up_for_missed_turn();
        if more {
            self.inbox.request_wake();
        }
    }

    /// A turn began while the store was being read, and could do nothing. The
    /// platform has spent the wake that was pending, so another is asked for:
    /// without it none would ever come again.
    fn make_up_for_missed_turn(&self) {
        // Still being read, further out: whoever reads there makes up for it.
        if self.store.try_borrow_mut().is_ok() && self.turn_missed.take() {
            self.inbox.wake_was_heard();
            self.inbox.request_wake();
        }
    }

    /// Applies what was dispatched while the store was being read, unless it
    /// still is. `true`: there was something.
    fn apply_deferred(&self) -> bool {
        match self.store.try_borrow_mut() {
            Ok(mut store) => self.drain_deferred(&mut store),
            Err(_) => false,
        }
    }

    fn drain_deferred(&self, store: &mut Store) -> bool {
        let mut any = false;
        loop {
            // The queue is not borrowed while the store works: an executor may
            // dispatch.
            let next = self.deferred.borrow_mut().pop_front();
            let Some(intent) = next else { return any };
            store.handle(StoreInput::Intent(intent));
            any = true;
        }
    }
}
