use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use diogenes_ui_model::{CollectionId, ObservableId, PartId, SettingId};

use crate::inbox::operation_of;
use crate::remote::reply_pair;
use crate::{
    AppState, ChangeSet, ChangeSink, CollectionTransition, DocumentId, DocumentPlace, Effect, EffectExecutor, Intent, Message, PendingOutcome, Store, StoreInbox, StoreInput, StorePlatformRequest, StoreRefusalReport, StoreState, StoreTurn, StoreView, UiThreadWaker, update,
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
    finds_places_for: Rc<RefCell<Option<StoreInbox>>>,
}

impl RecordingExecutor {
    /// The effects since this was last called.
    pub fn take(&self) -> Vec<Effect> {
        self.effects.take()
    }

    /// From now on it answers every [`FindPlaces`](Effect::FindPlaces) itself, and does not keep it: each path is
    /// where it says ([`each_is_where_it_says`]). For a test that opens several things and is not about where
    /// they are. The answer arrives in the next turn of that store.
    pub fn find_places_for(&self, inbox: StoreInbox) {
        *self.finds_places_for.borrow_mut() = Some(inbox);
    }
}

/// The answer to a [`FindPlaces`](Effect::FindPlaces) on a disk without links, and nothing to any other effect.
pub fn each_is_where_it_says(effect: &Effect) -> Option<Message> {
    let Effect::FindPlaces { search, files, .. } = effect else { return None };
    let places = files.iter().map(|file| Ok(DocumentPlace::as_resolved_by_the_system(file.clone()))).collect();
    Some(Message::PlacesFound { search: *search, places })
}

/// [`update`](crate::update), where every file is where its path says and that is known at once: for a test through
/// `update` alone that opens several things and is not about where they are. The effects are those of both, less
/// the asking.
pub fn update_where_each_is_where_it_says(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect> {
    let mut left = update(state, input, changed);
    let mut effects = Vec::with_capacity(left.len());
    while !left.is_empty() {
        for effect in std::mem::take(&mut left) {
            match each_is_where_it_says(&effect) {
                Some(places) => left.extend(update(state, StoreInput::Message(places), changed)),
                None => effects.push(effect),
            }
        }
    }
    effects
}

/// A whole path on whichever system the test runs: Windows wants a drive before it. One that does not begin with
/// `/` stays as it is, and is not whole.
pub fn whole_path(path: &str) -> PathBuf {
    if cfg!(windows) && path.starts_with('/') { format!("C:{path}").into() } else { path.into() }
}

impl EffectExecutor for RecordingExecutor {
    fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
        match (&*self.finds_places_for.borrow(), each_is_where_it_says(&effect)) {
            (Some(inbox), Some(answer)) => inbox.post(answer),
            _ => self.effects.borrow_mut().push(effect),
        }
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
