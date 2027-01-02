//! The running store, and the turn (0003 D4; 0011 D6). The only file of this
//! crate that reads a clock.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use diogenes_ui_model::{ActionId, CollectionId, Observable, PartId, SettingId};

use crate::job::{JobId, JobUnlistedFolderLimit};
use crate::{
    AppState, ApplicationMethod, ApplicationShare, ChangeSet, CollectionArrangement, CollectionTransition, ComputedParamRequest, DocumentId, DocumentLocation, Effect, EffectExecutor, Intent, Message, NoticeAnswer,
    ObservableValue, ObservableWriter, OpenedDocument, OperationCall, OperationOutcome, OperationRefusal, ParamValue, SettingNotSaved, SettingStorage, StoreApplication, StoreDiagnostic,
    StoreInbox, StoreInput, StoreNotice, StoreRefusalReport, StoreUpdateScope, StoreView, update,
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
    /// How many folders that an archive does not list get a row of their own, where entries are
    /// shown in folders. For the derivation workers. What is beyond has no less to show, and is
    /// not as deep. 10,000, or four for each entry (0036 section 6).
    pub unlisted_folder_rows: JobUnlistedFolderLimit,
    /// Up to how many selected rows the store projects itself, where the user
    /// has overtaken a worker. 4096 (0003 D6.4).
    pub sync_projection_limit: u32,
    /// Up to how many ended jobs are kept that no document holds on to, and as many again
    /// of those that failed or have something else to tell; the oldest go first. A sink goes
    /// through all of them in every turn. 64, a number no ruling gives.
    pub ended_jobs_kept: usize,
    /// How much may be kept of what ended jobs tell by name, in bytes and for all of them together; the
    /// oldest go first, and how many there were stays. 8 MiB (0033 section 3).
    pub job_accounts_kept_bytes: usize,
    /// How long a request may wait to know where a file is. A longer one would seem lost, and a disk that has to
    /// wake up may need as much. 1 s (0066 section 2).
    pub place_patience: Duration,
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
            unlisted_folder_rows: JobUnlistedFolderLimit::default(),
            sync_projection_limit: 4096,
            ended_jobs_kept: 64,
            job_accounts_kept_bytes: 8 << 20,
            place_patience: Duration::from_secs(1),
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
    meter: ApplicationMeter,
    executor: Box<dyn EffectExecutor>,
    /// `None`: it has been told to finish, and the process is about to end.
    settings: Option<Box<dyn SettingStorage>>,
    inbox: StoreInbox,
    tuning: StoreTuning,
    /// Since the last turn.
    changed: ChangeSet,
    /// Any input at all since the last turn.
    touched: bool,
    measured: MeasuredUpdates,
    /// Whose sample was taken last. The next turn begins behind it, so that with many jobs
    /// none is left over every time.
    progress_taken_last: Option<JobId>,
    /// Only a scale session has one.
    thread_clock: Option<StoreThreadClock>,
    /// A thread owns this, whatever its fields come to be.
    not_send: PhantomData<*const ()>,
}

impl Store {
    /// Starts the store on this thread, which is from now on the UI thread. The
    /// observables are derived at once, so the first thing a realiser reads is
    /// right. So are the settings: `settings` is asked what it holds before anything else happens.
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
    pub fn new<A: StoreApplication>(
        state: AppState<A>,
        executor: Box<dyn EffectExecutor>,
        mut settings: Box<dyn SettingStorage>,
        inbox: StoreInbox,
        tuning: StoreTuning,
    ) -> Self {
        inbox.belongs_to_this_thread();
        let meter = ApplicationMeter::default();
        let application = MeteredApplication { application: state.application, meter: meter.clone() };
        let mut state: Box<AppState> = Box::new(AppState { store: state.store, application });
        state.store.diagnostics.set_limit(tuning.diagnostics_kept);
        state.store.sync_projection_limit = tuning.sync_projection_limit;
        state.store.place_patience = tuning.place_patience;
        state.store.job_accounts_kept_bytes = tuning.job_accounts_kept_bytes;
        state.store.begin_with_settings(settings.start(state.store.definition, inbox.clone()));
        let mut changed = ChangeSet::new(state.store.definition);
        crate::state::derive_observables(&mut state, &mut changed);

        let mut store = Self { state, meter, executor, settings: Some(settings), inbox, tuning, changed, touched: true, measured: MeasuredUpdates::default(), progress_taken_last: None, thread_clock: None, not_send: PhantomData };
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
        application.downcast_ref::<MeteredApplication<T>>().map(|metered| &metered.application)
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

    /// What every `update` so far has taken: for the scale session.
    pub(crate) fn measured(&self) -> &MeasuredUpdates {
        &self.measured
    }

    /// From now on [`MeasuredUpdate::taken_away`] is known: for the scale session, which can also leave out what
    /// it does thousands of times to get somewhere. The
    /// running app has no such clock, and its diagnostics go by the one on the wall.
    pub(crate) fn measure_what_is_taken_away(&mut self, clock: Option<StoreThreadClock>) -> Option<StoreThreadClock> {
        std::mem::replace(&mut self.thread_clock, clock)
    }

    fn handle(&mut self, input: StoreInput) {
        let name = input.name();
        let (effects, measured) = self.measure(name, |store| update(&mut store.state, input, &mut store.changed));
        self.measured.updates += 1;
        if measured.took > self.tuning.update_budget {
            let MeasuredUpdate { took, application, .. } = measured;
            let budget = self.tuning.update_budget;
            self.state.store.diagnostics.write(StoreDiagnostic::UpdateOverBudget { input: name, took, application, budget });
        }
        for effect in effects {
            self.executor.execute(effect, self.state.store.view());
        }
        for write in std::mem::take(&mut self.state.store.outbox.settings_writes) {
            match &self.settings {
                Some(settings) => settings.keep(write),
                None => self.inbox.post(write.failed("this app is closing")),
            }
        }
        // The last publication goes here, and with it what may be the last hold on a
        // snapshot. The interface waits for that as it does for the `update`.
        if self.thread_clock.is_some() {
            self.measure(PUBLISHING, Self::publish);
        } else {
            self.publish();
        }
        for request in std::mem::take(&mut self.state.store.outbox.facts_wanted) {
            self.executor.execute(Effect::DeriveFacts(request), self.state.store.view());
        }
        for (reply, outcome) in std::mem::take(&mut self.state.store.outbox.answers) {
            reply.complete(outcome);
        }
        self.touched = true;
    }

    fn measure<R>(&mut self, name: &'static str, work: impl FnOnce(&mut Self) -> R) -> (R, MeasuredUpdate) {
        self.meter.reset();
        let thread_before = self.thread_clock.map(|clock| (clock.start)());
        let began = Instant::now();
        let result = work(self);
        let took = began.elapsed();
        let StoreThreadShare { taken_away, waited, waits } =
            self.thread_clock.zip(thread_before).map(|(clock, before)| (clock.share)(before, took)).unwrap_or_default();
        self.measured.places += 1;
        let measured = MeasuredUpdate { input: name, place: self.measured.places, took, taken_away, waited, waits, application: self.meter.share() };

        if self.thread_clock.is_some() && self.measured.slowest.is_none_or(|slowest| measured.its_own() > slowest.its_own()) {
            self.measured.slowest = Some(measured);
        }
        if self.thread_clock.is_some() && took > self.tuning.update_budget {
            self.measured.over_budget.push(measured);
        }
        (result, measured)
    }

    /// Takes what has arrived, until there is no more or the turn's time is up.
    /// `true`: there is more. At least one input is handled, however slow.
    fn drain(&mut self) -> bool {
        let began = Instant::now();
        self.state.store.forget_ended_jobs(self.tuning.ended_jobs_kept);
        // First, so that a flood of messages cannot keep progress from showing. Of a hundred
        // jobs it could fill the turn, and a message is taken all the same.
        let mut samples: Vec<_> = self.inbox.take_progress().into_iter().collect();
        let begins = samples.partition_point(|(job, _)| Some(*job) <= self.progress_taken_last);
        samples.rotate_left(begins);
        let mut samples = samples.into_iter();
        while let Some((job, progress)) = samples.next() {
            // A job that has ended while its last sample lay here needs none.
            if !self.state.store.is_over(job) {
                self.handle(StoreInput::Message(Message::JobProgressed { job, progress }));
            }
            self.progress_taken_last = Some(job);
            if began.elapsed() >= self.tuning.turn_budget {
                self.inbox.put_back_progress(samples);
                break;
            }
        }
        while let Some(input) = self.inbox.take_next() {
            self.handle(input);
            if began.elapsed() >= self.tuning.turn_budget {
                break;
            }
        }
        self.inbox.has_waiting()
    }

    fn publish(&mut self) {
        for document in std::mem::take(&mut self.state.store.outbox.publish) {
            match self.state.store.publication_of(document) {
                Some(publication) => {
                    let publication = Arc::new(publication);
                    self.state.store.facts_of(&publication);
                    self.inbox.publish(publication);
                }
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
            platform_requests: outbox.platform_requests,
            refusals: outbox.refusals,
            settings_changed: self.state.store.settings.take_changed(),
            facts_changed: outbox.facts_changed.into_iter().collect(),
        })
    }
}

/// Whoever still waits for an answer is told that none will come.
impl Drop for Store {
    fn drop(&mut self) {
        self.inbox.close();
    }
}

/// What a scale session calls the store's own work after an `update`, which has the same
/// budget.
const PUBLISHING: &str = "publishing what an input changed";

/// How many inputs a store has handled, and the slowest of them.
#[derive(Debug, Clone, Default)]
pub(crate) struct MeasuredUpdates {
    pub updates: u64,
    /// By what was [its own](MeasuredUpdate::its_own).
    pub slowest: Option<MeasuredUpdate>,
    /// By the clock on the wall. Kept only for a scale session, which ends.
    pub over_budget: Vec<MeasuredUpdate>,
    /// How many stretches were measured: the updates, and in a scale session the publishing after each.
    pub places: u64,
}

impl MeasuredUpdates {
    pub fn slowest(&self) -> MeasuredUpdate {
        self.slowest.unwrap_or_else(|| unreachable!("a session has updates"))
    }
}

/// Knows how much of a stretch of time the machine did not let this thread run, though
/// it was ready to. The store reads no such thing itself: the scale session hands it one.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoreThreadClock {
    pub start: fn() -> StoreThreadTimes,
    /// Since when, and how long that is by the clock on the wall.
    pub share: fn(StoreThreadTimes, Duration) -> StoreThreadShare,
}

/// What a [`StoreThreadClock`] knows of a stretch of time.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct StoreThreadShare {
    pub taken_away: Duration,
    /// It neither ran nor stood ready: it had stopped to wait for something.
    pub waited: Duration,
    pub waits: u64,
}

/// Of this thread, in all its life.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoreThreadTimes {
    /// It ran.
    pub ran: Duration,
    /// It stood ready, and the system ran something else.
    pub queued: Duration,
    /// How often it stopped by itself, to wait for something: a lock, a disk, a thread.
    pub waits: u64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct MeasuredUpdate {
    pub input: &'static str,
    /// The how manieth it was. In a session that is run again the same one does the same, since
    /// `update` is pure.
    pub place: u64,
    pub took: Duration,
    /// How much of that the thread could have run and was not let. Zero where nobody
    /// measures it.
    pub taken_away: Duration,
    /// How long it had stopped, to wait for something, and how often. Zero where nobody measures it.
    pub waited: Duration,
    pub waits: u64,
    pub application: ApplicationShare,
}

impl MeasuredUpdate {
    /// What `update` is answerable for: the time it ran, *and* the time it waited for
    /// anything but a processor, such as a lock.
    pub fn its_own(&self) -> Duration {
        self.took.saturating_sub(self.taken_away)
    }

    /// Of that, what it worked. Where nobody measures waiting, all of it.
    pub fn worked(&self) -> Duration {
        self.its_own().saturating_sub(self.waited)
    }
}

/// How long the application has taken in the `update` under way. Shared by the
/// store, which reads it, and the [`MeteredApplication`] inside the state.
///
/// A lock and not a `Cell`, because an application is `Send`. Both ends are on the
/// store's thread, so it is never waited for.
#[derive(Debug, Clone, Default)]
struct ApplicationMeter(Arc<Mutex<Option<ApplicationShare>>>);

impl ApplicationMeter {
    fn reset(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// `update` ends with a call of the application, so of that there is always one.
    fn share(&self) -> ApplicationShare {
        let share = *self.0.lock().unwrap_or_else(PoisonError::into_inner);
        share.unwrap_or(ApplicationShare { took: Duration::ZERO, longest: ApplicationMethod::DeriveObservables, longest_took: Duration::ZERO })
    }

    fn time<R>(&self, method: ApplicationMethod, call: impl FnOnce() -> R) -> R {
        let began = Instant::now();
        let result = call();
        let took = began.elapsed();

        let mut share = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *share = Some(match *share {
            Some(before) if before.longest_took >= took => ApplicationShare { took: before.took + took, ..before },
            before => {
                let all = before.map_or(Duration::ZERO, |before| before.took) + took;
                ApplicationShare { took: all, longest: method, longest_took: took }
            }
        });
        result
    }
}

/// The app's application, timed (0011 D8.2). `update` reads no clock and does not
/// know that this one does; called directly, it has no meter.
#[derive(Debug)]
struct MeteredApplication<A> {
    application: A,
    meter: ApplicationMeter,
}

impl<A: StoreApplication> StoreApplication for MeteredApplication<A> {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        self.meter.time(ApplicationMethod::Perform(call.operation), || self.application.perform(call, scope))
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        let method = ApplicationMethod::ComputeParam { operation: request.operation, param: request.param };
        self.meter.time(method, || self.application.compute_param(request, view))
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        self.meter.time(ApplicationMethod::Notice(notice.name()), || self.application.notice(notice, scope))
    }

    fn arrangement(&self, document: DocumentId, collection: CollectionId, view: StoreView<'_>) -> CollectionArrangement {
        self.meter.time(ApplicationMethod::Arrangement, || self.application.arrangement(document, collection, view))
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        self.meter.time(ApplicationMethod::DeriveObservables, || self.application.derive_observables(out));
    }
}

/// What one turn changed (0003 D4). It covers everything since the last one,
/// `dispatch`es included.
///
/// Everything else a sink shows it compares, every turn, with what it is
/// showing; a turn is handed over whenever *any* input was handled, and each of
/// these is short or a single value (0017 item 1):
///
/// - [`StoreView::documents`], [`prompts`](StoreView::prompts) and
///   [`jobs`](StoreView::jobs): one that is new, one that has gone. Ids are never
///   reused, so comparing ids is enough. Of a job compare the
///   [`StoreJobState`](crate::StoreJobState) too;
/// - of a document that is new, [`opening`](StoreView::opening), to choose its window;
/// - for each document's window, [`location`](StoreView::location) for its
///   title;
/// - for each collection, [`sort_requested`](StoreView::sort_requested) for the
///   header's arrow, and in a view that shows one folder at a time
///   [`current_folder`](StoreView::current_folder).
#[derive(Debug)]
pub struct StoreTurn {
    /// The observables whose value differs, the app's and each document's.
    pub changed: ChangeSet,
    /// At most one for each collection of each document.
    pub transitions: Vec<CollectionTransition>,
    /// Collections, each of one document, whose toolkit-side selection may not be
    /// what the store has: give the toolkit the store's (0003 D6.2, D6.5).
    pub selections_set_by_store: Vec<(DocumentId, CollectionId)>,
    /// What only the platform can do, in the order it was asked for. Each once:
    /// it is not state, and is not in the next turn.
    pub platform_requests: Vec<StorePlatformRequest>,
    /// What people asked for and is not done, one for each gesture that has any, in their order
    /// (0030 item 2). Each once: show it as the plan says, or it is never told.
    pub refusals: Vec<StoreRefusalReport>,
    /// The settings of which the value, the lock or whether it is kept is another, in the order
    /// declared: what the controls of a page follow, and the ticks and the availability of actions
    /// that flip one (0045). Read each with [`StoreView::setting_state`].
    pub settings_changed: Vec<SettingId>,
    /// The parts whose facts are others, each of a document: read them with [`StoreView::facts`].
    pub facts_changed: Vec<(DocumentId, PartId)>,
}

/// Something the store has agreed to and cannot do, because it is about windows or
/// the process, and the store has neither (0017 item 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorePlatformRequest {
    /// An action was invoked whose effect is `Presents` or `RoleDefined`: the
    /// About panel, Settings, another scene, Close, Quit, Find. Do what the
    /// plan's node for this action says it makes the toolkit do. Do it here and
    /// not where the gesture arrived, which only dispatches
    /// [`ActionInvoked`](Intent::ActionInvoked): by now the store has checked
    /// that the action is offered and enabled.
    ///
    /// Where that is to close or to quit, dispatch
    /// [`CloseRequested`](Intent::CloseRequested),
    /// [`CloseEverythingRequested`](Intent::CloseEverythingRequested) or
    /// [`QuitRequested`](Intent::QuitRequested).
    CarryOut {
        /// Which action.
        action: ActionId,
        /// The document of the window it was invoked in: whose facts a fact
        /// sheet shows, which window closes. It may itself have closed since.
        document: Option<DocumentId>,
    },
    /// Someone asked to open what is open already: put its window in front, and in a window
    /// of several documents that one
    /// (0013, the policy table's second row).
    BringForward {
        /// Which document.
        document: DocumentId,
    },
    /// The answer to a [`QuitRequested`](Intent::QuitRequested), once for each that was not
    /// refused (0027 item 5).
    QuitDecided {
        /// `true`: end the process now. Every document has closed, and every job that was
        /// stopped for it has cleaned up. `false`: somebody would rather stay, and nothing has
        /// changed.
        ends: bool,
    },
    /// An [`OpenRequested`](Intent::OpenRequested) that had to wait until it was known where its files are has been
    /// served, or refused because the app quits (0066). One that was served at once says nothing here. While one
    /// waits the program may not end for want of a window: [`StoreView::is_a_request_waiting`].
    OpenServed {
        /// What was asked for, in that order, and what is open of it now. `NotOpen`: it was refused, or needed no
        /// window.
        items: Vec<(DocumentLocation, OpenedDocument)>,
    },
}

/// The realiser's half of a turn: brings widgets up to date with the store
/// (0003 D4, D9).
pub trait ChangeSink: Debug {
    /// Called on the UI thread, once for each turn in which anything happened.
    ///
    /// In this order (0021 item 4):
    ///
    /// 1. Place every document that has no window yet, one at a time and in the order of
    ///    [`StoreView::documents`], with `diogenes_plan::place_document`, and carry each
    ///    answer out before asking for the next. What it needs is in
    ///    [`StoreView::opening`]. This comes before anything closes, because a document may
    ///    take the place of one that has left. Raise no window yet.
    /// 2. Close what documents have left.
    /// 3. Apply the transitions; give back the selections of
    ///    `turn.selections_set_by_store`; in each window or tab, set what `turn.changed`
    ///    names of the document it shows, or, if that is another one than it was, everything
    ///    (0025 item 3).
    /// 4. Raise the windows that took documents. Show and take down prompts and jobs. Show
    ///    `turn.refusals`.
    /// 5. Do `turn.platform_requests`, which may be about a window just made.
    ///
    /// A widget that is made reads its first values itself, from the store as it
    /// is: `turn` says only what differs since the last turn. A transition or a
    /// selection for a document that was placed in *this* turn is therefore passed over:
    /// its view has it already. That holds for the first turn too.
    ///
    /// The store may be read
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

    /// An observable's value now, where `document` is: for a toolkit that *asks*, as
    /// `validateMenuItem:` does (0003 D7.1). Any time, `apply` included. For whether an
    /// action can be used, ask [`StoreView::is_available`] through [`with`](Self::with).
    ///
    /// # Panics
    ///
    /// As [`StoreView::get`]. And, as [`with`](Self::with), from inside an
    /// effect executor.
    pub fn read<T: ObservableValue>(&self, key: Observable<T>, document: Option<DocumentId>) -> T {
        self.with(|store| store.view().get(key, document))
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

    /// As [`Store::measure_what_is_taken_away`], in the middle of a session.
    pub(crate) fn measure_what_is_taken_away(&self, clock: Option<StoreThreadClock>) -> Option<StoreThreadClock> {
        self.store.borrow_mut().measure_what_is_taken_away(clock)
    }

    /// Where other threads post. Clone it.
    pub fn inbox(&self) -> &StoreInbox {
        &self.inbox
    }

    /// Has the storage of settings read everything again, for what a platform does not tell of by
    /// itself. When a surface with settings opens; on KDE also when the app is activated (0045). What
    /// is other than it was arrives in a later turn.
    pub fn read_settings_again(&self) {
        self.with(|store| {
            if let Some(settings) = &store.settings {
                settings.read_again();
            }
        });
    }

    /// Waits until what somebody has set is remembered, for 10 seconds at the most, and answers with
    /// what is not: log it. **Call it after the loop has ended and the windows are gone**, on every
    /// way out (0045 section 8): a setting that was changed just before Quit is lost otherwise. A
    /// second call has nothing to wait for.
    pub fn finish_settings(&self) -> Vec<SettingNotSaved> {
        self.apply_deferred();
        // The store is not borrowed while this waits.
        let settings = self.store.borrow_mut().settings.take();
        settings.map(SettingStorage::finish).unwrap_or_default()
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
