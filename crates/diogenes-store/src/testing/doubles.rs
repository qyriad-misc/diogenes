use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use diogenes_ui_model::{CollectionId, ObservableId, PartId, SettingId};

use crate::inbox::operation_of;
use crate::remote::reply_pair;
use crate::{
    ChangeSink, CollectionTransition, DocumentId, Effect, EffectExecutor, Intent, PendingOutcome, Store, StoreInput, StorePlatformRequest, StoreRefusalReport, StoreState, StoreTurn, StoreView, UiThreadWaker,
};

/// A waker that counts and wakes nobody: the test calls `run_turn` where a
/// platform's loop would.
#[derive(Debug, Default)]
pub struct CountingWaker {
    wakes: AtomicU64,
}

impl CountingWaker {
    /// How often it was asked to wake the UI thread.
    pub fn wakes(&self) -> u64 {
        self.wakes.load(Ordering::SeqCst)
    }
}

impl UiThreadWaker for CountingWaker {
    fn wake(&self) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

/// An executor that keeps effects and does nothing about them. Clones share one
/// list: keep one, give the other to the store.
#[derive(Debug, Clone, Default)]
pub struct RecordingExecutor {
    effects: Rc<RefCell<Vec<Effect>>>,
}

impl RecordingExecutor {
    /// The effects since this was last called.
    pub fn take(&self) -> Vec<Effect> {
        self.effects.take()
    }
}

impl EffectExecutor for RecordingExecutor {
    fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
        self.effects.borrow_mut().push(effect);
    }
}

/// A sink that keeps what each turn said.
#[derive(Debug, Default)]
pub struct RecordingSink {
    /// One for each call of `apply`.
    pub turns: Vec<RecordedTurn>,
}

/// What a [`RecordingSink`] kept of one [`StoreTurn`].
#[derive(Debug)]
pub struct RecordedTurn {
    /// The observables that changed: the app's, then each document's, in the order declared.
    pub changed: Vec<(Option<DocumentId>, ObservableId)>,
    /// The transitions.
    pub transitions: Vec<CollectionTransition>,
    /// The collections whose selection is to be given back.
    pub selections_set_by_store: Vec<(DocumentId, CollectionId)>,
    /// What the platform was asked to do.
    pub platform_requests: Vec<StorePlatformRequest>,
    /// What people are to be told was refused.
    pub refusals: Vec<StoreRefusalReport>,
    /// The settings that changed.
    pub settings_changed: Vec<SettingId>,
    /// The parts whose facts changed.
    pub facts_changed: Vec<(DocumentId, PartId)>,
}

impl ChangeSink for RecordingSink {
    fn apply(&mut self, _store: &Store, turn: &StoreTurn) {
        self.turns.push(RecordedTurn {
            changed: turn.changed.iter().collect(),
            transitions: turn.transitions.clone(),
            selections_set_by_store: turn.selections_set_by_store.clone(),
            platform_requests: turn.platform_requests.clone(),
            refusals: turn.refusals.clone(),
            settings_changed: turn.settings_changed.clone(),
            facts_changed: turn.facts_changed.clone(),
        });
    }
}

/// What the platform has been asked for since the last turn, or, of a state that is only ever given
/// to [`update`](crate::update), since it was made: so that a test needs no store and no turns.
pub fn platform_requests(state: &StoreState) -> &[StorePlatformRequest] {
    &state.outbox.platform_requests
}

/// What people are to be told was refused, since the last turn or, as [`platform_requests`], since the
/// state was made.
pub fn refusals(state: &StoreState) -> &[StoreRefusalReport] {
    &state.outbox.refusals
}

/// Hands the answers over that callers are to have by now, as a running store does after each input.
/// See [`remote`].
pub fn answer_callers(state: &mut StoreState) {
    for (reply, answer) in std::mem::take(&mut state.outbox.answers) {
        reply.complete(answer);
    }
}

/// An intent of somebody who waits for the answer, to give to [`update`](crate::update), and where the
/// answer arrives when [`answer_callers`] has been called.
pub fn remote(intent: Intent) -> (StoreInput, PendingOutcome) {
    let (reply, pending) = reply_pair(operation_of(&intent), Default::default());
    (StoreInput::Remote { intent, reply }, pending)
}
