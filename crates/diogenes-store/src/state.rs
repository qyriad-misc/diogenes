//! The store's state, and the one function that changes it (0011 D1).
//!
//! `update` reads no clock and does no I/O. What a turn needs besides the
//! effects (transitions, selections to give back, documents to publish) it
//! leaves in the state's outbox, from which the running store takes it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use diogenes_job_proto::JobEvent;
use diogenes_ui_model::{
    ActionEffect, ActionId, AppDefinition, CollectionId, ObservableScope, ObservableSource, OperationId, PartId, Platform, QuestionId,
};

use crate::answering::{AskedItem, Audience, IntentOutcome, ParkedReplies, answer_lost, is_a_gesture};
use crate::application::OpenAsked;
use crate::collection::{CollectionState, EditRefusal, Going, InstallRefusal, Installation};
use crate::diagnostic::DiagnosticLog;
use crate::document::{DocumentState, OpenLocations, PlaceSearches, WaitingWork, give_the_whole_path};
use crate::job::{JobControl, JobEndStanding, JobId};
use crate::job_flow::{EndedJobs, JobAccountsKept, JobHasEnded, JobRecord, JobsStarted, QuitProgress, refused_while_quitting};
use crate::observable::{initial_values, position_of};
use crate::prompt::OpenPrompts;
use crate::setting::SettingStates;
use crate::{
    ActionContext, ChangeSet, CollectionTransition, DocumentListing, DocumentOpening, OpenRequestNumber, DerivationBasis, DerivationEpoch, DerivationRequest, DerivedSnapshot,
    DocumentFileEvent, DocumentId, DocumentLocation, DocumentPublication, Effect, FactRequest, Intent, JobWorkKind, Message, ObservableWriter,
    NoticeAnswer, OpenDispositionPolicy, OpenedDocument, OperationCompletion, OperationItemOutcome, OperationItemStep, OperationOrigin, OperationRefusal, OperationRefusalReason,
    OpenDispositionSetting, PromptAnswer, PromptId, PromptQuestion, PublishedListing, ReplySlot, RequestAttendance, RequestOrigin, SettingChange, SettingDefaults, SettingTarget, SettingValue, SettingsWrite,
    SnapshotGeneration, StoreApplication, StoreDiagnostic, StoreInput, StoreJobEnding, StoreLeftover, StoreLeftoverId, StoreNotice, StorePlatformRequest, StoreRefusalReport, StoreRefusedThing, StoreTuning, StoreUpdateScope, StoreView,
    StoredCellValue,
};

/// Tells this process's job ids from another instance's, which may share a
/// destination folder with it (0011 D1; 0008 §3). Random in a composition root;
/// fixed in a test, so that `update` is deterministic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreInstanceNonce(pub u64);

/// The library's half of what `update` may mutate (0011 D1): documents, what
/// each collection shows, selections, prompts, jobs, observables.
///
/// Bounded by the definition and by the user's gestures, never by the size of a
/// document (0003 D2.1); snapshots are held by `Arc`. Its fields are private and
/// only [`update`] changes it, in tests too: a test reaches a state by feeding
/// inputs, and reads it through [`view`](Self::view).
#[derive(Debug)]
pub struct StoreState {
    pub(crate) definition: &'static AppDefinition,
    /// Which of the four this process is (0017 item 5).
    pub(crate) platform: Platform,
    pub(crate) instance: StoreInstanceNonce,
    open_policy: OpenDispositionPolicy,
    /// What the person has set wins over `open_policy`, whose caller has then said nothing.
    open_policy_setting: Option<OpenDispositionSetting>,
    pub(crate) settings: SettingStates,
    /// Boxed, because one is most of a kilobyte, and a map moves its values when others come
    /// and go: with five hundred that was a third of what closing them cost.
    pub(crate) documents: BTreeMap<DocumentId, Box<DocumentState>>,
    /// Those that have been opened in this `update`, and of which nobody has said yet how their rows
    /// are arranged.
    pub(crate) not_arranged: Vec<DocumentId>,
    /// Where each of `documents` is; the same as their `location`s.
    pub(crate) locations: OpenLocations,
    /// What is being found out about where files are, and what waits for it.
    pub(crate) places: PlaceSearches,
    pub(crate) jobs: BTreeMap<JobId, JobRecord>,
    /// Of `jobs`, those that can be forgotten, and when.
    pub(crate) ended_jobs: EndedJobs,
    /// Of `jobs`, what did not come out as asked, by name.
    pub(crate) accounts: JobAccountsKept,
    /// What earlier runs have left behind and nobody has put away yet, in the order in which it was found.
    pub(crate) leftovers: Vec<StoreLeftover>,
    /// Of `jobs`, those that run and that closing a document does not stop (0027 item 1).
    pub(crate) jobs_for_the_person: BTreeSet<JobId>,
    pub(crate) prompts: OpenPrompts,
    /// Questions of the application's that nobody was there to be asked. It is told, in the same
    /// `update`, that they were dismissed.
    pub(crate) asked_of_nobody: Vec<(PromptId, QuestionId)>,
    /// One for each declared observable, in the order declared. A document's are not kept
    /// here and stay as they began, which is what one is where there is no document.
    pub(crate) observables: Vec<StoredCellValue>,
    /// That `DocumentObservablesNotDerived` has been said, which is said once.
    said_not_derived: bool,
    /// How far the end of the app has come, if somebody has asked for it.
    pub(crate) quit: QuitProgress,
    /// Remote callers waiting for the ends of jobs.
    pub(crate) parked: ParkedReplies,
    pub(crate) diagnostics: DiagnosticLog,
    /// As in `StoreTuning`, which a store brings (0003 D6.4).
    pub(crate) sync_projection_limit: u32,
    /// Likewise (0066 section 2).
    pub(crate) place_patience: Duration,
    /// Likewise (0033 section 3).
    pub(crate) job_accounts_kept_bytes: usize,
    pub(crate) outbox: TurnOutbox,
    counters: Counters,
}

/// What `update` leaves for the turn.
#[derive(Debug, Default)]
pub(crate) struct TurnOutbox {
    pub transitions: BTreeMap<(DocumentId, CollectionId), CollectionTransition>,
    pub selections_set_by_store: BTreeSet<(DocumentId, CollectionId)>,
    pub platform_requests: Vec<StorePlatformRequest>,
    pub publish: BTreeSet<DocumentId>,
    /// For the executor, once `publish` has been seen to: what the facts are about is what was published.
    pub facts_wanted: Vec<FactRequest>,
    pub facts_changed: BTreeSet<(DocumentId, PartId)>,
    /// What people are to be told of, one for each gesture.
    pub refusals: Vec<StoreRefusalReport>,
    /// For the storage, which is handed them right after the `update`.
    pub settings_writes: Vec<SettingsWrite>,
    /// Given only once `publish` has been seen to: whoever is told that
    /// something was done must find it done, on their own thread too.
    pub answers: Vec<(ReplySlot, Result<OperationCompletion, OperationRefusal>)>,
}

/// The last number given out for each kind of id. None is ever reused.
#[derive(Debug, Default)]
struct Counters {
    document: u64,
    open_request: u64,
    prompt: u64,
    job: u64,
    epoch: u64,
    empty_snapshot: u32,
    publication: u64,
    leftover: u64,
}

fn count(counter: &mut u64) -> u64 {
    *counter += 1;
    *counter
}

/// Everything [`update`] may mutate, the library's half and the app's side by
/// side (0011 D1). `A` is the app's own type wherever the app or a test holds
/// the value, and is erased (the default) wherever the library does.
#[derive(Debug)]
pub struct AppState<A: ?Sized = dyn StoreApplication> {
    /// The library's half.
    pub store: StoreState,
    /// The app's.
    pub application: A,
}

impl StoreState {
    /// No documents, no jobs, every observable at its initial value.
    ///
    /// `platform` is the one this binary is built for, which a composition root
    /// knows and a `cfg` does not: KDE and GNOME run on the same system. What
    /// the definition does not offer there does not exist for this store
    /// (0001 D1.3; 0017 item 5).
    pub fn new(definition: &'static AppDefinition, platform: Platform, instance: StoreInstanceNonce) -> Self {
        Self {
            definition,
            platform,
            instance,
            open_policy: OpenDispositionPolicy::STANDARD,
            open_policy_setting: None,
            settings: SettingStates::new(definition, platform),
            documents: BTreeMap::new(),
            not_arranged: Vec::new(),
            locations: OpenLocations::default(),
            places: PlaceSearches::default(),
            jobs: BTreeMap::new(),
            ended_jobs: EndedJobs::default(),
            accounts: JobAccountsKept::default(),
            leftovers: Vec::new(),
            jobs_for_the_person: BTreeSet::new(),
            prompts: OpenPrompts::default(),
            asked_of_nobody: Vec::new(),
            observables: initial_values(definition),
            said_not_derived: false,
            quit: QuitProgress::default(),
            parked: ParkedReplies::default(),
            diagnostics: DiagnosticLog::new(StoreTuning::default().diagnostics_kept),
            sync_projection_limit: StoreTuning::default().sync_projection_limit,
            place_patience: StoreTuning::default().place_patience,
            job_accounts_kept_bytes: StoreTuning::default().job_accounts_kept_bytes,
            outbox: TurnOutbox::default(),
            counters: Counters::default(),
        }
    }

    /// The same, but deciding what "open this" means by `policy`: for the caller
    /// who knows better than [`OpenDispositionPolicy::STANDARD`] (0013).
    #[must_use]
    pub fn with_open_disposition_policy(self, policy: OpenDispositionPolicy) -> Self {
        Self { open_policy: policy, open_policy_setting: None, ..self }
    }

    /// The same, but as the person has set it.
    ///
    /// # Panics
    ///
    /// If the setting is not declared as a choice, or one of its choices means nothing in `setting`.
    /// Both are mistakes in the app's own code.
    #[must_use]
    pub fn with_open_disposition_setting(self, setting: OpenDispositionSetting) -> Self {
        setting.assert_covers(self.definition);
        Self { open_policy_setting: Some(setting), ..self }
    }

    /// The same, but with these as what each setting is until somebody sets it: what a program's plan says of its
    /// platform (0048 section 4). Without this they are as declared.
    ///
    /// # Panics
    ///
    /// If they were made for another platform, on which some setting of this one does not exist.
    #[must_use]
    pub fn with_setting_defaults(mut self, defaults: SettingDefaults) -> Self {
        self.settings.begin_from(&defaults);
        self
    }

    /// What "open this" means now.
    pub(crate) fn open_disposition_policy(&self) -> OpenDispositionPolicy {
        self.open_policy_setting.map_or(self.open_policy, |setting| setting.policy(self.view()))
    }

    /// Everything that can be read.
    pub fn view(&self) -> StoreView<'_> {
        StoreView { state: self }
    }

    /// What has been recorded, oldest first.
    pub fn diagnostics(&self) -> impl Iterator<Item = &StoreDiagnostic> {
        self.diagnostics.iter()
    }

    pub(crate) fn next_job_id(&mut self) -> JobId {
        count(&mut self.counters.job);
        self.jobs_started().last
    }

    pub(crate) fn jobs_started(&self) -> JobsStarted {
        let numbered = |number: u64| JobId((u128::from(self.instance.0) << 64) | u128::from(number));
        JobsStarted { first: numbered(1), last: numbered(self.counters.job) }
    }

    pub(crate) fn next_prompt_id(&mut self) -> PromptId {
        PromptId(count(&mut self.counters.prompt))
    }

    pub(crate) fn next_leftover_id(&mut self) -> StoreLeftoverId {
        StoreLeftoverId(count(&mut self.counters.leftover))
    }

    pub(crate) fn create_document(&mut self, location: DocumentLocation, asked: OpenAsked, effects: &mut Vec<Effect>) -> DocumentId {
        let id = DocumentId(count(&mut self.counters.document));
        let mut collections = BTreeMap::new();
        for declared in self.definition.collections {
            self.counters.empty_snapshot += 1;
            let generation = SnapshotGeneration::of_empty(self.counters.empty_snapshot);
            let epoch = DerivationEpoch(count(&mut self.counters.epoch));
            collections.insert(declared.id, CollectionState::new(declared, generation, epoch));
        }
        let opening = DocumentOpening { request: asked.request, asked_beside: asked.beside, instead_of: None };
        let observables = initial_values(self.definition);
        self.locations.add(location.clone(), id);
        let state = DocumentState { location, place: None, opening, reach: None, collections, archive: Default::default(), facts: Default::default(), observables, jobs: BTreeSet::new() };
        self.documents.insert(id, Box::new(state));
        self.place_document(id, effects);
        self.not_arranged.push(id);
        self.outbox.publish.insert(id);
        id
    }

    /// The document in whose window this input asks for something, if it does so in one
    /// (0021 item 3.2).
    fn asked_beside(&self, input: &StoreInput) -> Option<DocumentId> {
        let (StoreInput::Intent(intent) | StoreInput::Remote { intent, .. }) = input else { return None };
        match intent {
            Intent::OpenRequested { beside, .. } => *beside,
            Intent::ActionInvoked { context, .. } => context.document,
            Intent::PromptAnswered { prompt, .. } => self.prompts.get(*prompt)?.invocation.as_ref()?.document(),
            _ => None,
        }
    }

    /// Whether a person has just done this, or did what led to it (0030 item 3): the end of a job
    /// carries on what began the job, and a file watcher carries on nothing.
    fn follows_from_a_gesture(&self, input: &StoreInput) -> bool {
        match input {
            StoreInput::Intent(intent) | StoreInput::Remote { intent, .. } => is_a_gesture(intent),
            StoreInput::Message(Message::JobEnded { job, .. }) => self.jobs.get(job).is_some_and(|record| record.begun.follows_from_a_gesture),
            StoreInput::Message(Message::SettingsKept { write, .. }) => self.settings.asked(*write).is_some_and(|asked| asked.is_a_gesture),
            StoreInput::Message(_) => false,
        }
    }

    /// The document in whose window a person did this, or did what has led to it: over which they are
    /// told what is refused (0030 item 2.3). Not where a verb from outside is about a document that
    /// happens to be open.
    fn made_in(&self, input: &StoreInput) -> Option<DocumentId> {
        match input {
            StoreInput::Message(Message::JobEnded { job, .. }) => self.jobs.get(job)?.begun.made_in,
            StoreInput::Message(Message::SettingsKept { write, .. }) => self.settings.asked(*write)?.beside,
            StoreInput::Intent(Intent::OperationRequested { subject, .. }) | StoreInput::Remote { intent: Intent::OperationRequested { subject, .. }, .. } => subject.document(),
            // A question of the app's own, which no invocation waits for.
            StoreInput::Intent(Intent::PromptAnswered { prompt, .. }) | StoreInput::Remote { intent: Intent::PromptAnswered { prompt, .. }, .. } => {
                self.prompts.get(*prompt)?.about
            }
            _ => self.asked_beside(input),
        }
    }

    /// With it go the jobs that serve only whoever looks at it, and the questions about it
    /// (0027 item 2). `false`: it was not open.
    pub(crate) fn drop_document(&mut self, document: DocumentId, effects: &mut Vec<Effect>) -> bool {
        let closed = self.documents.remove(&document);
        let was_open = closed.is_some();
        if let Some(closed) = closed {
            self.locations.remove(&closed.location, document);
            self.forget_place(document, closed.place.as_ref());
            for job in closed.jobs {
                effects.extend(self.control_job(job, JobControl::Cancel));
            }
            if let Some(listing) = closed.archive.listing {
                self.may_be_forgotten(listing);
            }
        }
        self.prompts.document_has_closed(document);
        self.outbox.transitions.retain(|(of, _), _| *of != document);
        self.outbox.selections_set_by_store.retain(|(of, _)| *of != document);
        self.outbox.facts_changed.retain(|(of, _)| *of != document);
        self.outbox.platform_requests.retain(|request| *request != StorePlatformRequest::BringForward { document });
        if was_open {
            self.outbox.publish.insert(document);
            effects.push(Effect::Derive(DerivationRequest::Forget { document }));
        }
        was_open
    }

    /// Of one of the app's.
    pub(crate) fn store_observable(&mut self, position: usize, value: StoredCellValue, changed: &mut ChangeSet) {
        if self.observables[position] != value {
            self.observables[position] = value;
            changed.insert_of_the_app(position);
        }
    }

    /// What the observable at `position` is where `document` is (0025 item 2).
    pub(crate) fn observable(&self, position: usize, document: Option<DocumentId>) -> &StoredCellValue {
        let of_document = match self.definition.observables[position].scope() {
            ObservableScope::OfTheApp => None,
            ObservableScope::OfADocument => document.and_then(|document| self.documents.get(&document)),
        };
        &of_document.map_or(&self.observables, |document| &document.observables)[position]
    }

    fn has_document_observables(&self) -> bool {
        let mut derived = self.definition.observables.iter().filter(|declared| declared.offered_on.contains(self.platform));
        derived.any(|declared| declared.scope() == ObservableScope::OfADocument)
    }

    /// What to publish of a document. `None`: it has closed, or there is no
    /// collection to publish.
    pub(crate) fn publication_of(&mut self, document: DocumentId) -> Option<DocumentPublication> {
        let entries = Arc::clone(self.documents.get(&document)?.collections.get(&self.listed_collection()?)?.snapshot.table());
        // Rows for all of it do not come, whatever the job still sends.
        let is_cut_short = entries.listed().is_cut_short || self.documents.get(&document)?.archive.rows_have_failed;
        let listing = self.view().listing(document).map(|listing| match listing {
            DocumentListing::Complete if self.view().has_every_row(document) => PublishedListing::Complete,
            // Or the job has read it all, and what it sent is on its way to the list.
            DocumentListing::Underway { .. } | DocumentListing::Complete if !is_cut_short => PublishedListing::Underway,
            DocumentListing::Underway { .. } | DocumentListing::Complete | DocumentListing::Stopped | DocumentListing::Failed { .. } => PublishedListing::NotToItsEnd,
        });
        let state = self.documents.get(&document)?;
        let shown = state.collections.get(&self.listed_collection()?)?;
        let (browser, selection) = (Arc::clone(&shown.snapshot), shown.selected());
        Some(DocumentPublication {
            document,
            revision: count(&mut self.counters.publication),
            location: state.location.clone(),
            listing,
            archive_file: state.archive.seal.as_ref().map(|seal| seal.archive.clone()),
            session: state.archive.facts.clone(),
            own_headers: state.archive.own_headers.clone(),
            entries,
            browser,
            selection,
            published_on: std::thread::current().id(),
        })
    }

    /// The document that this job lists, if it is one that lists: something else is known of it.
    fn publish_what_it_lists(&mut self, job: JobId) {
        let document = self.jobs.get(&job).and_then(|record| record.lists_for());
        self.outbox.publish.extend(document.filter(|document| self.documents.contains_key(document)));
    }

    /// The collection an input is about.
    fn collection_of(
        &mut self,
        input: &'static str,
        document: DocumentId,
        collection: CollectionId,
    ) -> Result<&mut CollectionState, StoreDiagnostic> {
        let open = self.documents.get_mut(&document).ok_or(StoreDiagnostic::UnknownDocument { input, document })?;
        open.collections.get_mut(&collection).ok_or(StoreDiagnostic::NoSuchCollection { input, collection })
    }

    /// Everything a derivation worker is told of a collection. O(1).
    fn basis_of(&self, document: DocumentId, collection: CollectionId) -> Option<DerivationBasis> {
        let state = self.documents.get(&document)?.collections.get(&collection)?;
        Some(DerivationBasis {
            document,
            collection,
            epoch: state.epoch,
            sort: state.sort,
            arrangement: state.arrangement,
            filter: state.filter.clone(),
            folder: state.folder,
            from: Arc::clone(&state.snapshot),
            selection: state.selection.clone(),
        })
    }

    /// Of the collection a listing fills. `None`: the document has closed, or
    /// the definition declares no collection.
    pub(crate) fn listing_basis(&self, document: DocumentId) -> Option<DerivationBasis> {
        self.basis_of(document, self.listed_collection()?)
    }

    /// The collection that a document's entries are in: of several declared, the
    /// first. No ruling speaks of more than one (0017 item 6).
    fn listed_collection(&self) -> Option<CollectionId> {
        self.definition.collections.first().map(|declared| declared.id)
    }

    /// Asks for the collection as it is now wanted. The old snapshot goes on
    /// answering until the new one is there (0003 D7.2).
    pub(crate) fn present_anew(&mut self, document: DocumentId, collection: CollectionId, effects: &mut Vec<Effect>) {
        let epoch = DerivationEpoch(count(&mut self.counters.epoch));
        let Some(state) = self.documents.get_mut(&document).and_then(|document| document.collections.get_mut(&collection)) else { return };
        state.expects(epoch);
        effects.extend(self.basis_of(document, collection).map(|basis| Effect::Derive(DerivationRequest::Present(basis))));
    }

    fn install(
        &mut self,
        document: DocumentId,
        collection: CollectionId,
        epoch: DerivationEpoch,
        derived: DerivedSnapshot,
        effects: &mut Vec<Effect>,
    ) -> Result<(), StoreDiagnostic> {
        // Not there: the user has closed the document since, or has asked for
        // something else, and the result is of no use (0003 D7.2).
        let state = self.documents.get_mut(&document).and_then(|document| document.collections.get_mut(&collection));
        let Some(state) = state.filter(|state| state.epoch == epoch) else { return Ok(()) };

        let to = Arc::clone(&derived.snapshot);
        let installed = state.install(derived, self.sync_projection_limit).map_err(|refusal| StoreDiagnostic::SnapshotRefused {
            document,
            collection,
            generation: to.generation(),
            because: match refusal {
                InstallRefusal::NotNewer => "it is not newer than the snapshot shown",
                InstallRefusal::SelectionOfAnotherSnapshot => "the selection it came with is not one of its rows; the worker projects it (0003 D6.3)",
            },
        })?;
        let (from, change) = match installed {
            Installation::Shown { from, change, is_selection_set } => {
                if is_selection_set {
                    self.outbox.selections_set_by_store.insert((document, collection));
                }
                (from, change)
            }
            Installation::Held(derived) => {
                let basis = self.basis_of(document, collection);
                effects.extend(basis.map(|basis| Effect::Derive(DerivationRequest::ProjectSelection { basis, derived })));
                return Ok(());
            }
            Installation::Overtaken => return Ok(()),
        };

        let pending = match self.outbox.transitions.remove(&(document, collection)) {
            Some(earlier) => earlier.then(to, change),
            None => CollectionTransition { document, collection, from, to, change },
        };
        self.outbox.transitions.insert((document, collection), pending);
        self.outbox.publish.insert(document);
        Ok(())
    }
}

/// Changes the state as one input says, and answers with what must be done
/// elsewhere (0003 D1.2; 0011 D1). Public, and all there is: a test of an app's
/// behaviour calls this, and so does the running [`Store`](crate::Store).
///
/// No I/O, no toolkit, no threads, no clock: the same state and input give the
/// same result. `changed` gains the observables whose value differs afterwards;
/// it must have been made for the same definition.
///
/// Not generic: `&mut AppState<YourApplication>` becomes `&mut AppState` where it
/// is passed.
pub fn update(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect> {
    let mut effects = Vec::new();
    let beside = state.store.asked_beside(&input);
    let made_in = state.store.made_in(&input);
    let follows_from_a_gesture = state.store.follows_from_a_gesture(&input);
    let asked = OpenAsked { request: OpenRequestNumber(count(&mut state.store.counters.open_request)), beside, made_in, follows_from_a_gesture };
    let last_job_before = state.store.jobs_started().last;
    let mut flow = Flow {
        store: &mut state.store, application: &mut state.application, effects: &mut effects, changed, asked, last_job_before, refused: Vec::new(),
    };

    match input {
        StoreInput::Intent(intent) => flow.intent_of(intent, None),
        StoreInput::Remote { intent, mut reply } => {
            reply.begins();
            flow.intent_of(intent, Some(reply));
        }
        StoreInput::Message(message) => {
            if let Err(diagnostic) = flow.message(message) {
                flow.store.diagnostics.write(diagnostic);
            }
        }
    }

    flow.finish();
    // Each is a gesture of its own, whose time has come with this input.
    while flow.serve_one_that_waited() {
        flow.finish();
    }

    // A listing that begins says something of its document: that it is being read.
    let read = effects.iter().filter_map(|effect| match effect {
        Effect::StartJob(request) => request.work.document.filter(|_| matches!(request.work.kind, JobWorkKind::List { .. })),
        _ => None,
    });
    let read: Vec<_> = read.filter(|document| state.store.documents.contains_key(document)).collect();
    state.store.outbox.publish.extend(read);

    changed.keep_only(|document| state.store.documents.contains_key(&document));
    // Last, on every input without exception (0011 D4.7).
    derive_observables(state, changed);
    effects
}

/// Has the application restate them: the app's, and those of every open document
/// (0025 item 2.2).
pub(crate) fn derive_observables(state: &mut AppState, changed: &mut ChangeSet) {
    let mut out = ObservableWriter::new(&mut state.store, changed);
    state.application.derive_observables(&mut out);
    let went_through_documents = out.went_through_documents();

    let store = &mut state.store;
    if !went_through_documents && !store.said_not_derived && !store.documents.is_empty() && store.has_document_observables() {
        store.said_not_derived = true;
        store.diagnostics.write(StoreDiagnostic::DocumentObservablesNotDerived);
    }
}

/// One `update` under way.
#[derive(Debug)]
pub(crate) struct Flow<'a> {
    pub store: &'a mut StoreState,
    pub application: &'a mut dyn StoreApplication,
    pub effects: &'a mut Vec<Effect>,
    changed: &'a mut ChangeSet,
    /// What every scope of this `update` records of a document it opens.
    pub asked: OpenAsked,
    /// Every later one is begun by this `update`.
    pub last_job_before: JobId,
    /// What the person who made this gesture is to be told of, in the order asked.
    pub refused: Vec<StoreRefusedThing>,
}

impl Flow<'_> {
    /// What follows from every request, once it has been served.
    fn finish(&mut self) {
        self.dismiss_what_was_asked_of_nobody();
        let took_the_place = self.give_up_a_failed_document();
        self.quit_if_nothing_is_left();
        self.arrange_documents();
        // One gesture is one report, so whatever it asked for is told together.
        let refused = std::mem::take(&mut self.refused);
        if !refused.is_empty() {
            let OpenAsked { beside, made_in, .. } = self.asked;
            // The window is still there, and shows another document now.
            let beside = took_the_place.filter(|_| made_in == beside).or(made_in);
            self.store.outbox.refusals.push(StoreRefusalReport { beside, refused });
        }
    }

    fn notice(&mut self, attendance: RequestAttendance, notice: StoreNotice<'_>) -> NoticeAnswer {
        self.application.notice(notice, &mut StoreUpdateScope::new(self.store, self.effects, attendance, self.asked))
    }

    fn intent_of(&mut self, intent: Intent, reply: Option<ReplySlot>) {
        // Before anything is done, which may close the document.
        let about = match &intent {
            Intent::OperationRequested { .. } | Intent::ActionInvoked { .. } | Intent::PromptAnswered { .. } => self.store.location_of(self.asked.made_in),
            _ => None,
        };
        let audience = Audience { reply, is_a_gesture: self.asked.follows_from_a_gesture, about };
        let outcome = match &intent {
            // A script is never asked, so it has nothing to leave or to come back to (0028 item 3.6).
            Intent::JobQuestionSetAside { .. } | Intent::JobQuestionsBroughtBack { .. } if audience.reply.is_some() => {
                Err(StoreDiagnostic::OnlyForThePersonAsked { input: intent.name() })
            }
            _ => self.intent(intent),
        };
        self.tell(outcome, audience);
    }

    /// `Err`: it was dropped, and nothing changed.
    fn intent(&mut self, intent: Intent) -> Result<IntentOutcome, StoreDiagnostic> {
        match intent {
            Intent::ActionInvoked { action, context } => return self.action(action, &context),
            Intent::PromptAnswered { prompt, answer } => return self.prompt_answered(prompt, answer),
            Intent::SortRequested { document, collection, sort } => {
                self.store.collection_of("Intent::SortRequested", document, collection)?.sort = sort;
                self.store.present_anew(document, collection, self.effects);
            }
            Intent::FilterEdited { document, collection, filter } => {
                self.store.collection_of("Intent::FilterEdited", document, collection)?.look_for(filter);
                self.store.present_anew(document, collection, self.effects);
            }
            Intent::SelectionEdited { document, collection, generation, edit } => {
                self.selection_edited(document, collection, generation, edit)?;
            }
            Intent::ExpansionChanged { document, collection, entry, expanded } => {
                let state = self.store.collection_of("Intent::ExpansionChanged", document, collection)?;
                if !expanded {
                    state.expanded.remove(&entry);
                } else if state.snapshot.is_expandable(entry) {
                    state.expanded.insert(entry);
                } else {
                    return Err(StoreDiagnostic::NotAFolderHere { input: "Intent::ExpansionChanged", entry });
                }
            }
            Intent::LocationRequested { document, collection, parent } => {
                let state = self.store.collection_of("Intent::LocationRequested", document, collection)?;
                if let Some(entry) = parent.filter(|entry| !state.snapshot.can_be_in(*entry)) {
                    return Err(StoreDiagnostic::NotAFolderHere { input: "Intent::LocationRequested", entry });
                }
                let going = state.go_to(parent);
                self.goes(document, collection, going);
            }
            Intent::FoundEntryShownInFolder { document, collection, entry } => {
                let state = self.store.collection_of("Intent::FoundEntryShownInFolder", document, collection)?;
                if state.snapshot.table().index_of(entry).is_none() {
                    return Err(StoreDiagnostic::NoSuchEntry { input: "Intent::FoundEntryShownInFolder", entry });
                }
                let going = state.show_in_its_folder(entry);
                self.goes(document, collection, going);
            }
            Intent::FactsWatched { document, part, watched } => {
                let effect = self.store.watch_facts(document, part, watched)?;
                self.effects.extend(effect);
            }
            Intent::OperationRequested { operation, subject, arguments, origin } => {
                return Ok(self.operation_requested(operation, subject, arguments, origin).unwrap_or_else(IntentOutcome::Refused));
            }
            Intent::OpenRequested { .. } if self.store.is_ending() => return Ok(IntentOutcome::Refused(refused_while_quitting())),
            Intent::OpenRequested { locations, origin, beside: _ } => return Ok(self.when_places_are_known(WaitingWork::Open { locations, origin })),
            Intent::CloseRequested { documents } => self.close_all(documents)?,
            Intent::CloseEverythingRequested => self.close_everything(),
            Intent::QuitRequested { attendance } => return Ok(self.quit_requested(attendance)),
            Intent::JobControlRequested { job, control } => {
                self.effects.extend(self.store.control_job(job, control));
            }
            Intent::JobQuestionSetAside { prompt } => self.store.set_job_question_aside(prompt)?,
            Intent::JobQuestionsBroughtBack { job } => self.store.bring_job_questions_back(job),
            Intent::EndedJobPutAway { job } => self.store.put_ended_job_away(job)?,
            Intent::LeftoverPutAway { leftover } => self.store.put_leftover_away(leftover)?,
            Intent::SettingsChangeRequested { changes, by: _ } => return Ok(self.change_settings(changes)),
        }
        Ok(IntentOutcome::Completed)
    }

    pub(crate) fn open_all(&mut self, locations: Vec<DocumentLocation>, origin: RequestOrigin) -> IntentOutcome {
        let by = OperationOrigin::Requested { origin };
        let mut items = Vec::with_capacity(locations.len());
        for location in locations {
            let refused = |document, refusal| OperationItemOutcome { document, step: OperationItemStep::Refused(refusal) };
            let outcome = match &location {
                DocumentLocation::File(path) if !path.is_absolute() => {
                    let (operation, reason, message) = (OperationId(""), OperationRefusalReason::BadSubject, give_the_whole_path(path));
                    refused(OpenedDocument::NotOpen, OperationRefusal { operation, reason, message })
                }
                location => {
                    let mut scope = StoreUpdateScope::new(self.store, self.effects, origin.attendance(), self.asked);
                    let resolution = scope.open_document(location.clone(), by, None);
                    match self.notice(origin.attendance(), StoreNotice::OpenResolved { location, origin, resolution }) {
                        NoticeAnswer::Item(outcome) => outcome,
                        NoticeAnswer::Nothing => {
                            self.store.diagnostics.write(StoreDiagnostic::OpenNotAnswered { location: location.clone() });
                            refused(resolution.document, answer_lost(OperationId("")))
                        }
                    }
                }
            };
            items.push(AskedItem { asked_for: location, outcome });
        }
        IntentOutcome::ForEach(items)
    }

    /// What has to follow from going somewhere.
    fn goes(&mut self, document: DocumentId, collection: CollectionId, going: Going) {
        match going {
            Going::IsThere | Going::OnTheWay => {}
            Going::HasGone => {
                self.store.outbox.selections_set_by_store.insert((document, collection));
                self.store.outbox.publish.insert(document);
            }
            Going::AfterTheSearch => self.store.present_anew(document, collection, self.effects),
        }
    }

    fn message(&mut self, message: Message) -> Result<(), StoreDiagnostic> {
        match message {
            Message::JobEvent { job, event } => {
                // What is known of the archive is published with its entries (0025 item 5.6).
                if matches!(event, JobEvent::Planned { .. } | JobEvent::Listed(_) | JobEvent::OwnHeaders { .. }) {
                    self.store.publish_what_it_lists(job);
                }
                let effect = self.store.job_event(job, event)?;
                self.effects.extend(effect);
            }
            Message::JobProgressed { job, progress } => self.store.job_progressed(job, progress)?,
            Message::JobEnded { job, end, archive: of_its_archive } => {
                self.store.publish_what_it_lists(job);
                let JobHasEnded { attendance, ending, listing_died_of } = self.store.job_ended(job, &end, of_its_archive.as_deref(), self.effects)?;
                let has_caller = self.store.jobs.get(&job).is_some_and(|record| record.begun.for_a_caller);
                let said = self.notice(attendance, StoreNotice::JobEnded { job, end: &end, archive: of_its_archive.as_deref() });
                let archive = self.store.view().job(job).map(|job| job.archive.clone());
                if let Some((refusal, about)) = self.refusal_in(said, archive) {
                    self.hear(&refusal, about, has_caller, self.asked.follows_from_a_gesture);
                }
                let instead = listing_died_of.and_then(|candidate| self.store.list_again_without(job, candidate, self.effects));
                // After the notice, so that whoever is answered finds the app's
                // reaction applied (0011 D4.4).
                match instead {
                    // What was asked for is still being done.
                    Some(instead) => self.store.parked.wait_instead(job, instead),
                    None => {
                        let answered = self.store.parked.job_has_ended(job, &ending);
                        self.store.outbox.answers.extend(answered.into_iter().map(|(reply, completion)| (reply, Ok(completion))));
                    }
                }
                match ending {
                    StoreJobEnding::Failed(_) => self.store.diagnostics.write(StoreDiagnostic::JobFailed { job, end: Box::new(end), archive: of_its_archive }),
                    // Moved, and not before the app has heard of the end, which has it until then.
                    StoreJobEnding::Completed { entries_left_out: _, account: counts } => {
                        if counts.standing() == JobEndStanding::NeedsAttention {
                            self.store.diagnostics.write(StoreDiagnostic::JobNotAllAsAsked { job, counts });
                        }
                        self.store.keep_account(job, end, of_its_archive);
                    }
                    StoreJobEnding::Cancelled { .. } => self.store.keep_account(job, end, of_its_archive),
                }
            }
            Message::SnapshotDerived { document, collection, epoch, derived } => {
                self.store.install(document, collection, epoch, derived, self.effects)?;
            }
            Message::DerivationFailed { document, collection, because } => {
                // Only if it still matters to someone.
                let is_listed_in = self.store.listed_collection() == Some(collection);
                if let Some(state) = self.store.documents.get_mut(&document) {
                    state.archive.rows_have_failed |= is_listed_in;
                    self.store.outbox.publish.insert(document);
                    return Err(StoreDiagnostic::DerivationFailed { document, collection, because });
                }
            }
            Message::UnlistedFoldersWithoutRows { document, collection, folders, entries } => {
                if self.store.documents.contains_key(&document) {
                    return Err(StoreDiagnostic::UnlistedFoldersWithoutRows { document, collection, folders, entries });
                }
            }
            Message::FactsDerived { document, part, revision, values } => self.store.facts_derived(document, part, revision, values)?,
            Message::FactsNotDerived { document, part, because } => {
                if self.store.documents.contains_key(&document) {
                    return Err(StoreDiagnostic::FactsNotDerived { document, part, because });
                }
            }
            Message::DocumentFile { document, event } => {
                self.expect_open("Message::DocumentFile", document)?;
                if let (DocumentFileEvent::MovedTo(path), Some(state)) = (&event, self.store.documents.get_mut(&document)) {
                    let from = std::mem::replace(&mut state.location, DocumentLocation::File(path.clone()));
                    let was_at = state.place.take();
                    self.store.locations.remove(&from, document);
                    self.store.locations.add(DocumentLocation::File(path.clone()), document);
                    self.store.forget_place(document, was_at.as_ref());
                    self.store.place_document(document, self.effects);
                    self.store.outbox.publish.insert(document);
                }
                let said = self.notice(RequestAttendance::Attended, StoreNotice::DocumentFile { document, event: &event });
                self.hear_what_nobody_asked_for(said, Some(document));
            }
            Message::PlacesFound { search, places } => self.store.places_found(search, places)?,
            Message::DocumentReach { document, reach } => {
                self.expect_open("Message::DocumentReach", document)?;
                if let Some(state) = self.store.documents.get_mut(&document) {
                    state.reach = Some(reach);
                }
            }
            Message::EarlierRunSwept { finding } => self.store.earlier_run_was_swept(finding),
            Message::SettingsKept { write, outcomes } => self.settings_kept(write, outcomes)?,
            Message::SettingsObserved { observed } => self.settings_observed(observed),
        }
        Ok(())
    }

    fn expect_open(&self, input: &'static str, document: DocumentId) -> Result<(), StoreDiagnostic> {
        if self.store.documents.contains_key(&document) { Ok(()) } else { Err(StoreDiagnostic::UnknownDocument { input, document }) }
    }

    /// One gesture, whatever it closes. `Err`: none of them was open, so that a script which
    /// asked for one is refused.
    fn close_all(&mut self, documents: Vec<DocumentId>) -> Result<(), StoreDiagnostic> {
        let (open, gone): (Vec<_>, Vec<_>) = documents.into_iter().partition(|document| self.store.documents.contains_key(document));
        let mut gone = gone.into_iter().map(|document| StoreDiagnostic::UnknownDocument { input: "Intent::CloseRequested", document });
        let refusal = if open.is_empty() { gone.next() } else { None };
        gone.for_each(|diagnostic| self.store.diagnostics.write(diagnostic));

        open.into_iter().for_each(|document| self.close(document));
        refusal.map_or(Ok(()), Err)
    }

    /// The least destructive answer to a question that a script may not be asked (0002 D2.3,
    /// D7.3). Once: what the application asks because of it is recorded, and gets no answer, or
    /// an application that asks again would do so for ever.
    fn dismiss_what_was_asked_of_nobody(&mut self) {
        for (prompt, question) in std::mem::take(&mut self.store.asked_of_nobody) {
            let declared = self.store.definition.questions.iter().find(|declared| declared.id == question);
            if let Some(choice) = declared.map(|declared| declared.if_dismissed) {
                let said = self.notice(RequestAttendance::Unattended, StoreNotice::QuestionChosen { prompt, question, choice });
                self.hear_what_nobody_asked_for(said, None);
            }
        }
        self.store.asked_of_nobody.clear();
    }

    /// 0021 item 3.4: a document of which nothing could be read is given up for the first
    /// one that this input opened in its window. Where nothing was opened (the file is open
    /// already, the open was refused, the question dismissed), or the same file is being
    /// listed again, it stays. The answer is the one that has its place.
    fn give_up_a_failed_document(&mut self) -> Option<DocumentId> {
        let failed = self.asked.beside?;
        if !matches!(self.store.view().listing(failed), Some(DocumentListing::Failed { nothing_listed: true, .. })) {
            return None;
        }
        // In the order of creation, because an id is a number that is counted up.
        let (&opened, document) = self.store.documents.iter_mut().find(|(_, document)| document.opening.request == self.asked.request)?;
        document.opening.instead_of = Some(failed);
        self.close(failed);
        Some(opened)
    }

    /// Nothing for one that is not open. It was, when this was asked for, but the app may have closed
    /// it since, when it heard of the closing of another.
    pub(crate) fn close(&mut self, document: DocumentId) {
        if !self.store.documents.contains_key(&document) {
            return;
        }
        let said = self.notice(RequestAttendance::Attended, StoreNotice::DocumentClosing { document });
        self.hear_what_nobody_asked_for(said, Some(document));
        self.store.drop_document(document, self.effects);
    }

    /// The platform said something, or nobody was there: it is recorded, and nobody waits for it.
    fn hear_what_nobody_asked_for(&mut self, said: NoticeAnswer, document: Option<DocumentId>) {
        if let Some((refusal, about)) = self.refusal_in(said, self.store.location_of(document)) {
            self.hear(&refusal, about, false, false);
        }
    }

    fn action(&mut self, action: ActionId, context: &ActionContext) -> Result<IntentOutcome, StoreDiagnostic> {
        let declared =
            self.store.definition.actions.iter().find(|declared| declared.id == action).ok_or(StoreDiagnostic::UnknownAction { action })?;
        if !declared.offered_on.contains(self.store.platform) {
            return Err(StoreDiagnostic::ActionNotOfferedHere { action, platform: self.store.platform });
        }
        let view = self.store.view();
        let is_available = match !context.locations.is_empty() && view.is_done_to_files(action) {
            true => view.is_available_for_files(action),
            // By the document it was invoked in, whichever window is in front.
            false => view.is_available(action, context.document),
        };
        if !is_available {
            return Err(StoreDiagnostic::ActionNotEnabled { action });
        }

        match declared.effect {
            ActionEffect::Toggles(observable) => {
                let now = self.store.view().get(observable, None);
                let position = position_of(self.store.definition, observable.id());
                debug_assert!(matches!(
                    position.map(|position| self.store.definition.observables[position].source),
                    Some(ObservableSource::ToggledByUser { .. })
                ));
                if let Some(position) = position {
                    self.store.store_observable(position, StoredCellValue::Flag(!now), self.changed);
                }
                Ok(IntentOutcome::Completed)
            }
            // In the store it is the same change as a page's (0045 section 6).
            ActionEffect::TogglesSetting(setting) => {
                let to = SettingTarget::Value(SettingValue::Flag(!self.store.view().setting(setting)));
                Ok(self.change_settings(vec![SettingChange { setting: setting.id(), to }]))
            }
            // What a window, a panel or a standard role does is the toolkit's,
            // and which it is stands in the plan (0017 item 4).
            ActionEffect::Presents(_) | ActionEffect::RoleDefined => {
                let request = StorePlatformRequest::CarryOut { action, document: context.document };
                self.store.outbox.platform_requests.push(request);
                Ok(IntentOutcome::Completed)
            }
            ActionEffect::Performs { operation, bindings } => {
                Ok(self.perform_action(action, operation, bindings, context).unwrap_or_else(IntentOutcome::Refused))
            }
        }
    }

    fn prompt_answered(&mut self, prompt: PromptId, answer: PromptAnswer) -> Result<IntentOutcome, StoreDiagnostic> {
        let open = self.store.prompts.get(prompt).ok_or(StoreDiagnostic::UnknownPrompt { prompt })?;
        let question = match &open.question {
            PromptQuestion::Declared { question, .. } => question,
            PromptQuestion::Gather { .. } | PromptQuestion::Consequence { .. } => return self.invocation_answered(prompt, answer),
            PromptQuestion::JobsUnfinished { .. } => return self.unfinished_jobs_answered(prompt, &answer),
            PromptQuestion::Job { .. } => {
                let effect = self.store.job_question_answered(prompt, answer)?;
                self.effects.extend(effect);
                return Ok(IntentOutcome::Completed);
            }
        };
        let question = *question;

        let declared = self.store.definition.questions.iter().find(|declared| declared.id == question);
        let choice = match (&answer, declared) {
            (PromptAnswer::Dismissed, Some(declared)) => Ok(declared.if_dismissed),
            (PromptAnswer::Chose(choice), Some(declared)) if declared.choices.iter().any(|offered| offered.id == *choice) => Ok(*choice),
            (PromptAnswer::Chose(choice), _) => Err(Some(*choice)),
            _ => Err(None),
        };
        let choice = choice.map_err(|chosen| StoreDiagnostic::AnswerDoesNotFit { prompt, question, chosen })?;

        self.store.prompts.remove(prompt);
        // What is refused now is refused to whoever answered.
        Ok(match self.notice(RequestAttendance::Attended, StoreNotice::QuestionChosen { prompt, question, choice }) {
            NoticeAnswer::Item(OperationItemOutcome { step: OperationItemStep::Refused(refusal), .. }) => IntentOutcome::Refused(refusal),
            NoticeAnswer::Item(_) | NoticeAnswer::Nothing => IntentOutcome::Completed,
        })
    }

    fn selection_edited(
        &mut self,
        document: DocumentId,
        collection: CollectionId,
        generation: SnapshotGeneration,
        edit: crate::SelectionEdit,
    ) -> Result<(), StoreDiagnostic> {
        let state = self.store.collection_of("Intent::SelectionEdited", document, collection)?;
        match state.edit_selection(generation, edit) {
            Ok(()) => {
                self.store.outbox.publish.insert(document);
                Ok(())
            }
            Err(refusal) => {
                self.store.outbox.selections_set_by_store.insert((document, collection));
                Err(match refusal {
                    EditRefusal::AnotherSnapshot => StoreDiagnostic::SelectionOfAnotherSnapshot { document, collection, generation },
                    EditRefusal::RowsNotThere(there) => StoreDiagnostic::SelectionOutOfRange {
                        document,
                        collection,
                        parent: there.parent,
                        asked: there.asked,
                        rows: there.rows,
                    },
                })
            }
        }
    }
}
