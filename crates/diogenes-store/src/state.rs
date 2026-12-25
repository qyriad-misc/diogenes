//! The store's state, and the one function that changes it (0011 D1).
//!
//! `update` reads no clock and does no I/O. What a turn needs besides the
//! effects (transitions, selections to give back, documents to publish) it
//! leaves in the state's outbox, from which the running store takes it.

use std::collections::{BTreeMap, BTreeSet};

use diogenes_ui_model::{
    ActionAvailability, ActionEffect, ActionId, AppDefinition, CollectionId, ObservableSource, OperationId, OperationTarget, ParamConstant, ParamDeclaration,
    ParamDefault, ParamId, Platform, SettingDeclaration, SettingId,
};

use crate::collection::{CollectionState, EditRefusal, InstallRefusal};
use crate::diagnostic::DiagnosticLog;
use crate::document::DocumentState;
use crate::job::JobId;
use crate::job_flow::JobRecord;
use crate::observable::{initial_value, position_of};
use crate::{
    ActionContext, ChangeSet, CollectionTransition, ComputedParamRequest, DerivationBasis, DerivationEpoch, DerivationRequest, DerivedSnapshot,
    DocumentFileEvent, DocumentId, DocumentLocation, DocumentPublication, Effect, Intent, Message, ObservableWriter,
    OpenDispositionPolicy, OperationArguments, OperationCall, OperationCompletion, OperationOrigin, OperationOutcome, OperationRefusal,
    OperationRefusalReason, ParamValue, PromptAnswer, PromptId, PromptQuestion, ReplySlot, RequestAttendance, RequestOrigin,
    SnapshotGeneration, StoreApplication, StoreDiagnostic, StoreInput, StoreNotice, StorePlatformRequest, StoreTuning, StoreUpdateScope, StoreView,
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
    pub(crate) open_policy: OpenDispositionPolicy,
    pub(crate) documents: BTreeMap<DocumentId, DocumentState>,
    pub(crate) jobs: BTreeMap<JobId, JobRecord>,
    pub(crate) prompts: BTreeMap<PromptId, OpenPrompt>,
    /// One for each declared observable, in the order declared.
    pub(crate) observables: Vec<StoredCellValue>,
    /// Remote callers waiting for a job's end.
    pub(crate) parked: BTreeMap<JobId, ReplySlot>,
    pub(crate) diagnostics: DiagnosticLog,
    pub(crate) outbox: TurnOutbox,
    counters: Counters,
}

/// A prompt, and whose window it belongs in.
#[derive(Debug)]
pub(crate) struct OpenPrompt {
    pub question: PromptQuestion,
    pub about: Option<DocumentId>,
}

/// What `update` leaves for the turn.
#[derive(Debug, Default)]
pub(crate) struct TurnOutbox {
    pub transitions: BTreeMap<(DocumentId, CollectionId), CollectionTransition>,
    pub selections_set_by_store: BTreeSet<(DocumentId, CollectionId)>,
    pub platform_requests: Vec<StorePlatformRequest>,
    pub publish: BTreeSet<DocumentId>,
    /// Given only once `publish` has been seen to: whoever is told that
    /// something was done must find it done, on their own thread too.
    pub answers: Vec<(ReplySlot, Result<OperationCompletion, OperationRefusal>)>,
}

/// The last number given out for each kind of id. None is ever reused.
#[derive(Debug, Default)]
struct Counters {
    document: u64,
    prompt: u64,
    job: u64,
    epoch: u64,
    empty_snapshot: u32,
    publication: u64,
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
            documents: BTreeMap::new(),
            jobs: BTreeMap::new(),
            prompts: BTreeMap::new(),
            observables: definition.observables.iter().map(initial_value).collect(),
            parked: BTreeMap::new(),
            diagnostics: DiagnosticLog::new(StoreTuning::default().diagnostics_kept),
            outbox: TurnOutbox::default(),
            counters: Counters::default(),
        }
    }

    /// The same, but deciding what "open this" means by `policy`: for the caller
    /// who knows better than [`OpenDispositionPolicy::STANDARD`] (0013).
    #[must_use]
    pub fn with_open_disposition_policy(self, policy: OpenDispositionPolicy) -> Self {
        Self { open_policy: policy, ..self }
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
        JobId((u128::from(self.instance.0) << 64) | u128::from(count(&mut self.counters.job)))
    }

    pub(crate) fn next_prompt_id(&mut self) -> PromptId {
        PromptId(count(&mut self.counters.prompt))
    }

    pub(crate) fn create_document(&mut self, location: DocumentLocation) -> DocumentId {
        let id = DocumentId(count(&mut self.counters.document));
        let mut collections = BTreeMap::new();
        for declared in self.definition.collections {
            self.counters.empty_snapshot += 1;
            let generation = SnapshotGeneration::of_empty(self.counters.empty_snapshot);
            let epoch = DerivationEpoch(count(&mut self.counters.epoch));
            collections.insert(declared.id, CollectionState::new(declared, generation, epoch));
        }
        self.documents.insert(id, DocumentState { location, reach: None, collections, archive: Default::default() });
        self.outbox.publish.insert(id);
        id
    }

    /// `false`: it was not open.
    pub(crate) fn drop_document(&mut self, document: DocumentId) -> bool {
        let was_open = self.documents.remove(&document).is_some();
        self.prompts.retain(|_, open| open.about != Some(document));
        self.outbox.transitions.retain(|(of, _), _| *of != document);
        self.outbox.selections_set_by_store.retain(|(of, _)| *of != document);
        self.outbox.platform_requests.retain(|request| *request != StorePlatformRequest::BringForward { document });
        if was_open {
            self.outbox.publish.insert(document);
        }
        was_open
    }

    pub(crate) fn store_observable(&mut self, position: usize, value: StoredCellValue, changed: &mut ChangeSet) {
        if self.observables[position] != value {
            self.observables[position] = value;
            changed.insert(position);
        }
    }

    /// What to publish of a document. `None`: it has closed, or there is no
    /// collection to publish.
    pub(crate) fn publication_of(&mut self, document: DocumentId) -> Option<DocumentPublication> {
        let shown = self.documents.get(&document)?.collections.get(&self.listed_collection()?)?;
        let (browser, selection) = (std::sync::Arc::clone(&shown.snapshot), shown.selected());
        let revision = count(&mut self.counters.publication);
        Some(DocumentPublication { document, revision, entries: std::sync::Arc::clone(browser.table()), browser, selection })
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
            filter: state.filter.clone(),
            from: std::sync::Arc::clone(&state.snapshot),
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
    fn present_anew(&mut self, document: DocumentId, collection: CollectionId, effects: &mut Vec<Effect>) {
        let epoch = DerivationEpoch(count(&mut self.counters.epoch));
        let Some(state) = self.documents.get_mut(&document).and_then(|document| document.collections.get_mut(&collection)) else { return };
        state.epoch = epoch;
        effects.extend(self.basis_of(document, collection).map(|basis| Effect::Derive(DerivationRequest::Present(basis))));
    }

    fn install(
        &mut self,
        document: DocumentId,
        collection: CollectionId,
        epoch: DerivationEpoch,
        derived: DerivedSnapshot,
    ) -> Result<(), StoreDiagnostic> {
        // Not there: the user has closed the document since, or has asked for
        // something else, and the result is of no use (0003 D7.2).
        let state = self.documents.get_mut(&document).and_then(|document| document.collections.get_mut(&collection));
        let Some(state) = state.filter(|state| state.epoch == epoch) else { return Ok(()) };

        let to = std::sync::Arc::clone(&derived.snapshot);
        let (from, change) = state.install(derived).map_err(|refusal| StoreDiagnostic::SnapshotRefused {
            document,
            collection,
            generation: to.generation(),
            because: match refusal {
                InstallRefusal::NotNewer => "it is not newer than the snapshot shown",
                InstallRefusal::SelectionOfAnotherSnapshot => "the selection it came with is not one of its rows; the worker projects it (0003 D6.3)",
            },
        })?;

        let pending = match self.outbox.transitions.remove(&(document, collection)) {
            Some(earlier) => earlier.then(to, change),
            None => CollectionTransition { document, collection, from, to, change },
        };
        self.outbox.transitions.insert((document, collection), pending);
        self.outbox.publish.insert(document);
        Ok(())
    }

    fn setting(&self, id: SettingId) -> Option<&'static SettingDeclaration> {
        let settings = &self.definition.settings;
        let on_pages = settings.pages.iter().flat_map(|page| page.groups).flat_map(|group| group.settings);
        on_pages.chain(settings.without_page).find(|declared| declared.id == id)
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
///
/// # Panics
///
/// For what is not written yet, naming the roadmap package that writes it: an
/// `ActionInvoked` whose effect is `Performs` (M1.F), a job's prompts (M2.G)
/// and probe results (M6.C), and a snapshot derived while the user was editing
/// the selection (M1.G).
pub fn update(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect> {
    let mut effects = Vec::new();
    let mut flow = Flow { store: &mut state.store, application: &mut state.application, effects: &mut effects, changed };

    match input {
        StoreInput::Intent(intent) => match flow.intent(intent) {
            Ok(OperationOutcome::Completed | OperationOutcome::AwaitsJob(_)) => {}
            Ok(OperationOutcome::Refused(refusal)) => flow.store.diagnostics.write(StoreDiagnostic::OperationRefused(refusal)),
            Err(diagnostic) => flow.store.diagnostics.write(diagnostic),
        },
        StoreInput::Remote { intent, reply } => {
            let outcome = flow.intent(intent);
            flow.answer(outcome, reply);
        }
        StoreInput::Message(message) => {
            if let Err(diagnostic) = flow.message(message) {
                flow.store.diagnostics.write(diagnostic);
            }
        }
    }

    // Last, on every input without exception (0011 D4.7).
    state.application.derive_observables(&mut ObservableWriter::new(&mut state.store, changed));
    effects
}

/// One `update` under way.
#[derive(Debug)]
struct Flow<'a> {
    store: &'a mut StoreState,
    application: &'a mut dyn StoreApplication,
    effects: &'a mut Vec<Effect>,
    changed: &'a mut ChangeSet,
}

impl Flow<'_> {
    fn notice(&mut self, attendance: RequestAttendance, notice: StoreNotice<'_>) {
        self.application.notice(notice, &mut StoreUpdateScope::new(self.store, self.effects, attendance));
    }

    /// `Err`: it was dropped, and nothing changed.
    fn intent(&mut self, intent: Intent) -> Result<OperationOutcome, StoreDiagnostic> {
        match intent {
            Intent::ActionInvoked { action, context } => self.action(action, &context)?,
            Intent::PromptAnswered { prompt, answer } => self.prompt_answered(prompt, answer)?,
            Intent::SortRequested { document, collection, sort } => {
                self.store.collection_of("Intent::SortRequested", document, collection)?.sort = sort;
                self.store.present_anew(document, collection, self.effects);
            }
            Intent::FilterEdited { document, collection, filter } => {
                self.store.collection_of("Intent::FilterEdited", document, collection)?.filter = filter;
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
                if let Some(entry) = parent.filter(|entry| !state.snapshot.is_expandable(*entry)) {
                    return Err(StoreDiagnostic::NotAFolderHere { input: "Intent::LocationRequested", entry });
                }
                state.folder = parent;
            }
            Intent::OperationRequested { operation, document, arguments, origin } => {
                return Ok(self.operation_requested(operation, document, arguments, origin).unwrap_or_else(OperationOutcome::Refused));
            }
            Intent::OpenRequested { location, origin } => {
                let by = OperationOrigin::Requested { origin };
                let mut scope = StoreUpdateScope::new(self.store, self.effects, origin.attendance());
                let resolution = scope.open_document(location.clone(), by, None);
                self.notice(origin.attendance(), StoreNotice::OpenResolved { location: &location, origin, resolution });
            }
            Intent::CloseRequested { document } => {
                self.expect_open("Intent::CloseRequested", document)?;
                self.close(document);
            }
            Intent::QuitRequested => {
                let open: Vec<_> = self.store.documents.keys().copied().collect();
                open.into_iter().for_each(|document| self.close(document));
            }
            Intent::JobControlRequested { job, control } => {
                self.effects.extend(self.store.control_job(job, control));
            }
        }
        Ok(OperationOutcome::Completed)
    }

    fn message(&mut self, message: Message) -> Result<(), StoreDiagnostic> {
        match message {
            Message::JobEvent { job, event } => {
                let effect = self.store.job_event(job, event)?;
                self.effects.extend(effect);
            }
            Message::JobProgressed { job, progress } => self.store.job_progressed(job, progress)?,
            Message::JobEnded { job, end } => {
                let (attendance, ending) = self.store.job_ended(job, &end)?;
                self.notice(attendance, StoreNotice::JobEnded { job, end: &end });
                // After the notice, so that whoever is answered finds the app's
                // reaction applied (0011 D4.4).
                if let Some(reply) = self.store.parked.remove(&job) {
                    self.store.outbox.answers.push((reply, Ok(OperationCompletion::JobEnded(ending))));
                }
            }
            Message::SnapshotDerived { document, collection, epoch, derived } => {
                self.store.install(document, collection, epoch, derived)?;
            }
            Message::DocumentFile { document, event } => {
                self.expect_open("Message::DocumentFile", document)?;
                if let (DocumentFileEvent::MovedTo(path), Some(state)) = (&event, self.store.documents.get_mut(&document)) {
                    state.location = DocumentLocation::File(path.clone());
                }
                self.notice(RequestAttendance::Attended, StoreNotice::DocumentFile { document, event: &event });
            }
            Message::DocumentReach { document, reach } => {
                self.expect_open("Message::DocumentReach", document)?;
                if let Some(state) = self.store.documents.get_mut(&document) {
                    state.reach = Some(reach);
                }
            }
        }
        Ok(())
    }

    fn expect_open(&self, input: &'static str, document: DocumentId) -> Result<(), StoreDiagnostic> {
        if self.store.documents.contains_key(&document) { Ok(()) } else { Err(StoreDiagnostic::UnknownDocument { input, document }) }
    }

    fn close(&mut self, document: DocumentId) {
        self.notice(RequestAttendance::Attended, StoreNotice::DocumentClosing { document });
        self.store.drop_document(document);
    }

    fn action(&mut self, action: ActionId, context: &ActionContext) -> Result<(), StoreDiagnostic> {
        let declared =
            self.store.definition.actions.iter().find(|declared| declared.id == action).ok_or(StoreDiagnostic::UnknownAction { action })?;
        if !declared.offered_on.contains(self.store.platform) {
            return Err(StoreDiagnostic::ActionNotOfferedHere { action, platform: self.store.platform });
        }
        if let ActionAvailability::When(enabled) = declared.enabled
            && !self.store.view().get(enabled)
        {
            return Err(StoreDiagnostic::ActionNotEnabled { action });
        }

        match declared.effect {
            ActionEffect::Toggles(observable) => {
                let now = self.store.view().get(observable);
                let position = position_of(self.store.definition, observable.id());
                debug_assert!(matches!(
                    position.map(|position| self.store.definition.observables[position].source),
                    Some(ObservableSource::ToggledByUser { .. })
                ));
                if let Some(position) = position {
                    self.store.store_observable(position, StoredCellValue::Flag(!now), self.changed);
                }
                Ok(())
            }
            // What a window, a panel or a standard role does is the toolkit's,
            // and which it is stands in the plan (0017 item 4).
            ActionEffect::Presents(_) | ActionEffect::RoleDefined => {
                let request = StorePlatformRequest::CarryOut { action, document: context.document };
                self.store.outbox.platform_requests.push(request);
                Ok(())
            }
            effect @ ActionEffect::Performs { .. } => unimplemented!(
                "the action `{}` was invoked in {context:?}; what the store does for {effect:?} (0011 D4.1) is roadmap package M1.F",
                action.0
            ),
        }
    }

    fn prompt_answered(&mut self, prompt: PromptId, answer: PromptAnswer) -> Result<(), StoreDiagnostic> {
        let open = self.store.prompts.get(&prompt).ok_or(StoreDiagnostic::UnknownPrompt { prompt })?;
        let PromptQuestion::Declared { question, .. } = &open.question else {
            unimplemented!(
                "{prompt:?} is {:?}, and only declared questions are raised yet; the others are roadmap packages M1.F and M2.G",
                open.question
            )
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

        self.store.prompts.remove(&prompt);
        self.notice(RequestAttendance::Attended, StoreNotice::QuestionChosen { prompt, question, choice });
        Ok(())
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

    /// 0011 D4.2: validate, fill in defaults, perform.
    ///
    /// What is not offered on this platform does not exist here: the operation
    /// is undeclared, and a parameter is neither accepted nor filled in
    /// (0017 item 5).
    ///
    /// Not checked: whether the document is of the kind the operation is for,
    /// because nothing says which kind a document is.
    fn operation_requested(
        &mut self,
        operation: OperationId,
        document: Option<DocumentId>,
        given: Vec<(ParamId, ParamValue)>,
        origin: RequestOrigin,
    ) -> Result<OperationOutcome, OperationRefusal> {
        let refuse = |reason, message| OperationRefusal { operation, reason, message };
        let declared = self.store.definition.operations.iter().find(|declared| declared.id == operation).ok_or_else(|| {
            refuse(OperationRefusalReason::Undeclared, "There is no such operation. Look for its name in the scripting dictionary.".to_owned())
        })?;
        let platform = self.store.platform;
        if !declared.offered_on.contains(platform) {
            return Err(refuse(OperationRefusalReason::Undeclared, format!("It is not offered on {platform:?}. No other call replaces it here.")));
        }
        if let Some(document) = document.filter(|document| !self.store.documents.contains_key(document)) {
            return Err(refuse(OperationRefusalReason::NotNow, format!("{document:?} is not open. Open it first.")));
        }
        if matches!(declared.target, OperationTarget::Document(_)) && document.is_none() {
            return Err(refuse(OperationRefusalReason::NotNow, "It is done to an open document, and the request names none.".to_owned()));
        }

        let mut arguments = OperationArguments::new(operation, Vec::new());
        for (param, value) in given {
            let bad = |what: String| refuse(OperationRefusalReason::BadArgument { param }, what);
            let declared = declared
                .params
                .iter()
                .find(|declared| declared.id == param && declared.offered_on.contains(platform))
                .ok_or_else(|| bad(format!("It has no parameter `{}`.", param.0)))?;
            if arguments.get(param).is_some() {
                return Err(bad(format!("The parameter `{}` was given twice.", param.0)));
            }
            if !value.fits(declared.value) {
                return Err(bad(format!("The parameter `{}` was given {value:?}, and takes {:?}.", param.0, declared.value)));
            }
            arguments.push(param, value);
        }

        let origin = OperationOrigin::Requested { origin };
        for declared in declared.params.iter().filter(|declared| declared.offered_on.contains(platform)) {
            if arguments.get(declared.id).is_none() {
                let value = self.default_of(declared, document, &arguments, origin)?;
                arguments.push(declared.id, value);
            }
        }

        let call = OperationCall { operation, document, arguments: &arguments, origin };
        Ok(self.application.perform(call, &mut StoreUpdateScope::new(self.store, self.effects, origin.attendance())))
    }

    fn default_of(
        &self,
        param: &ParamDeclaration,
        document: Option<DocumentId>,
        known: &OperationArguments,
        origin: OperationOrigin,
    ) -> Result<ParamValue, OperationRefusal> {
        let operation = known.operation();
        let constant = match param.default {
            ParamDefault::Required => {
                let message = format!("Its parameter `{}` is required and was not given.", param.id.0);
                return Err(OperationRefusal { operation, reason: OperationRefusalReason::BadArgument { param: param.id }, message });
            }
            ParamDefault::Computed => {
                let request = ComputedParamRequest { operation, param: param.id, document, known, origin };
                let value = self.application.compute_param(request, self.store.view())?;
                return if value.fits(param.value) {
                    Ok(value)
                } else {
                    let message = format!("The app computed {value:?} for the parameter `{}`, which takes {:?}.", param.id.0, param.value);
                    Err(OperationRefusal { operation, reason: OperationRefusalReason::NoComputedValue { param: param.id }, message })
                };
            }
            ParamDefault::Fixed(constant) => Some(constant),
            // Nothing can set a setting before roadmap package M3.B, so what it
            // is declared to be is what it is. That package reads the value here
            // instead (0017 item 7).
            ParamDefault::FromSetting(setting) => self.store.setting(setting).map(|declared| declared.default),
        };
        match constant {
            Some(ParamConstant::Flag(flag)) => Ok(ParamValue::Flag(flag)),
            Some(ParamConstant::Choice(choice)) => Ok(ParamValue::Choice(choice)),
            Some(ParamConstant::Number(number)) => Ok(ParamValue::Number(number)),
            Some(ParamConstant::Text(text)) => Ok(ParamValue::Text(text.to_owned())),
            Some(ParamConstant::NoDirectoryChosen) | None => {
                let message = format!("Its parameter `{}` was not given, and the setting it is taken from is not set.", param.id.0);
                Err(OperationRefusal { operation, reason: OperationRefusalReason::BadArgument { param: param.id }, message })
            }
        }
    }

    /// 0011 D4.3: a remote caller is told now, or when the job ends.
    fn answer(&mut self, outcome: Result<OperationOutcome, StoreDiagnostic>, reply: ReplySlot) {
        let answer = match outcome {
            Ok(OperationOutcome::Completed) => Ok(OperationCompletion::Done),
            Ok(OperationOutcome::AwaitsJob(job)) => match self.store.jobs.get(&job) {
                Some(record) => match &record.view.ending {
                    Some(ending) => Ok(OperationCompletion::JobEnded(ending.clone())),
                    None => {
                        reply.awaits(job);
                        self.store.parked.insert(job, reply);
                        return;
                    }
                },
                // A mistake of the app's. Not left waiting for an end that cannot come.
                None => {
                    let unknown = StoreDiagnostic::UnknownJob { input: "OperationOutcome::AwaitsJob", job };
                    let refusal = refused_as(&unknown);
                    self.store.diagnostics.write(unknown);
                    Err(refusal)
                }
            },
            Ok(OperationOutcome::Refused(refusal)) => {
                self.store.diagnostics.write(StoreDiagnostic::OperationRefused(refusal.clone()));
                Err(refusal)
            }
            Err(dropped) => {
                let refusal = refused_as(&dropped);
                self.store.diagnostics.write(dropped);
                Err(refusal)
            }
        };
        self.store.outbox.answers.push((reply, answer));
    }
}

/// What a remote caller is told of something that was dropped.
fn refused_as(dropped: &StoreDiagnostic) -> OperationRefusal {
    OperationRefusal { operation: OperationId(""), reason: OperationRefusalReason::NotNow, message: dropped.to_string() }
}
