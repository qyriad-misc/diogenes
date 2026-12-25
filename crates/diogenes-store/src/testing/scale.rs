#![expect(
    clippy::disallowed_methods,
    reason = "a test session: it waits for its other thread between the updates, and nothing here is called by `update`"
)]

use std::sync::{Arc, mpsc};
use std::time::Duration;

use diogenes_archive_model::{ArchiveListingSeal, BackendBuildIdentity, BackendId, JobArchiveFingerprint};
use diogenes_job_proto::{JobCommitReport, JobEnd, JobEvent, JobOutcome};
use diogenes_ui_model::{
    ActionEffect, AppDefinition, CellValueType, CollectionDeclaration, CollectionId, ColumnSort, ParamType, Platform, SortDirection,
};

use super::{CountingWaker, RecordingExecutor, RecordingSink, entry_records};
use crate::collection::{CollectionPresenter, EntryFact, EntryListing, EntryPresentation, carried_over};
use crate::job::JobId;
use crate::{
    ActionContext, AppState, ApplicationShare, DerivationBasis, DerivationRequest, DocumentId, DocumentLocation, Effect, Intent, JobWorkEntries,
    JobWorkKind, Message, ParamValue, PromptAnswer, PromptQuestion, RequestOrigin, RowRanges, SelectionEdit, SnapshotGeneration, SnapshotRow,
    SortSpec, Store, StoreApplication, StoreDiagnostic, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
};

/// How many entries the scale session lists: 10⁶ (0003 D2.5).
const ENTRIES: u32 = 1_000_000;
/// Of a listing's batch, at most (0008).
const BATCH: u32 = 4096;
/// The session has no clock. A listing of this size takes about a second
/// (`docs/research/listing-job-scale.md`) and sends 245 batches, so this many go by
/// in a cadence.
const BATCHES_IN_A_CADENCE: usize = 60;

/// What a scale session measured. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaleSessionReport {
    /// The slowest `update`, by the name of its input.
    pub slowest: &'static str,
    /// How long that took.
    pub took: Duration,
    /// How much of that was the application's.
    pub application: ApplicationShare,
    /// How many there were.
    pub updates: u64,
    /// What the listing's table occupies, in bytes for each entry.
    pub table_bytes_per_entry: usize,
    /// What one snapshot of it does, beside the table.
    pub snapshot_bytes_per_entry: usize,
}

/// The required scale test (0003 D2.5; 0011 D8.4): a scripted session over a
/// document of 10⁶ entries, which fails if any `update` goes over
/// `tuning.update_budget`, the application's share included.
///
/// The script: open; a listing, with the selection changed while it runs; its end;
/// select all, and sort both ways; sort by every sortable column, both ways, with
/// half the rows selected in a thousand ranges; change a large selection while a sort is under way;
/// invoke every action that performs something, and answer what it asks; close.
/// Filtering joins it with roadmap package M3.A.
///
/// # Who allocates
///
/// The records and the derivations are made on another thread, as job hosts and
/// [`DerivationWorkers`](crate::DerivationWorkers) make them in the app, while this one
/// waits, so that they do not compete with what is measured. They must not be made on
/// this one: a snapshot's memory goes back to the allocator arena it came from, and if that
/// is the store's own, `update` waits in `malloc` while it is given back
/// (`docs/research/store-collections-at-scale.md`). Put the test in a test binary of its
/// own, so that no other test competes either.
///
/// `diogenes-store` runs it with a [`RecordingApplication`](super::RecordingApplication),
/// `archiver-core` with its own application, both in a plain `cargo test`. The
/// store runs as [`Platform::Gnome`]; the application must start a `List` job for a
/// document that is created.
///
/// # Panics
///
/// If an `update` is over budget, with every one that was. Also if the application
/// starts no listing, and if the definition's first collection has a column of a
/// type that no archive entry can fill (a count).
pub fn run_scale_session<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning) -> ScaleSessionReport {
    let tuning = StoreTuning { diagnostics_kept: 100_000, ..tuning };
    let budget = tuning.update_budget;
    let mut session = Session::new(definition, application, tuning);

    session.open_and_list();
    let bytes = session.bytes_per_entry();
    session.sort_every_way();
    session.edit_during_a_sort();
    session.invoke_every_action();
    session.dispatch(Intent::CloseRequested { document: session.document });
    session.settle();

    session.store.with(|store| {
        let over: Vec<_> =
            store.diagnostics().filter(|said| matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).map(ToString::to_string).collect();
        assert!(over.is_empty(), "over the budget of {budget:?} with {ENTRIES} entries:\n{}", over.join("\n"));
        let measured = store.measured();
        let slowest = measured.slowest.unwrap_or_else(|| unreachable!("a session has updates"));
        ScaleSessionReport {
            slowest: slowest.input,
            took: slowest.took,
            application: slowest.application,
            updates: measured.updates,
            table_bytes_per_entry: bytes.0,
            snapshot_bytes_per_entry: bytes.1,
        }
    })
}

#[derive(Debug)]
struct Session {
    definition: &'static AppDefinition,
    collection: &'static CollectionDeclaration,
    store: StoreHandle,
    effects: RecordingExecutor,
    document: DocumentId,
    elsewhere: Elsewhere,
}

/// What the derivation workers of the app keep between requests.
#[derive(Debug)]
struct Derivations {
    listing: EntryListing,
    presenter: CollectionPresenter,
}

type Errand = Box<dyn FnOnce(&mut Derivations) + Send>;

/// The one other thread, on which everything as large as the document is allocated.
#[derive(Debug)]
struct Elsewhere(mpsc::Sender<Errand>);

impl Elsewhere {
    fn new(mut derivations: Derivations) -> Self {
        let (errands, received) = mpsc::channel::<Errand>();
        let work = move || {
            while let Ok(errand) = received.recv() {
                errand(&mut derivations);
            }
        };
        std::thread::Builder::new().name("scale-derivations".to_owned()).spawn(work).expect("a thread can be had");
        Self(errands)
    }

    /// Does it there, and waits for it.
    fn run<R: Send + 'static>(&self, errand: impl FnOnce(&mut Derivations) -> R + Send + 'static) -> R {
        let (answer, answered) = mpsc::channel();
        let errand = move |derivations: &mut Derivations| drop(answer.send(errand(derivations)));
        self.0.send(Box::new(errand)).expect("the derivation thread has panicked, see above");
        answered.recv().expect("the derivation thread has panicked, see above")
    }
}

impl Session {
    fn new<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning) -> Self {
        let collection = definition.collections.first().expect("a scale session needs a definition with a collection");
        let presentation = EntryPresentation::new(collection.columns.iter().filter_map(|column| {
            let fact = match column.value {
                CellValueType::Text => EntryFact::Name,
                CellValueType::ByteCount => EntryFact::Size,
                CellValueType::Timestamp => EntryFact::Modified,
                CellValueType::Kind => EntryFact::Kind,
                CellValueType::Ratio => EntryFact::PackedRatio,
                CellValueType::Flag => EntryFact::Encrypted,
                CellValueType::Count => return None,
            };
            Some((column.id, fact))
        }));
        presentation.assert_covers(collection);

        let state = AppState { store: StoreState::new(definition, Platform::Gnome, StoreInstanceNonce(0)), application };
        let effects = RecordingExecutor::default();
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let store = StoreHandle::new(Store::new(state, Box::new(effects.clone()), inbox, tuning));

        let location = DocumentLocation::File("/scale.zip".into());
        store.dispatch(Intent::OpenRequested { location: location.clone(), origin: RequestOrigin::FileManager });
        let document = store.with(|store| store.view().document_at(&location)).expect("the application's policy shows what is opened");
        let presenter = CollectionPresenter::new(Arc::clone(&presentation.collation));
        let elsewhere = Elsewhere::new(Derivations { listing: EntryListing::new(collection, presentation), presenter });
        Self { definition, collection, store, effects, document, elsewhere }
    }

    fn dispatch(&self, intent: Intent) {
        self.store.dispatch(intent);
    }

    fn post(&self, message: Message) {
        self.store.inbox().post(message);
    }

    fn turn(&self) {
        self.store.run_turn(&mut RecordingSink::default());
    }

    /// Does what was asked of the derivation workers, and shows it, until nothing
    /// more is asked. Answers with the listing that was to be started, if one was.
    fn settle(&mut self) -> Option<JobId> {
        let mut lists = None;
        loop {
            self.turn();
            let mut latest: Option<DerivationBasis> = None;
            for effect in self.effects.take() {
                match effect {
                    Effect::StartJob(request) if matches!(request.work.kind, JobWorkKind::List) => lists = Some(request.id),
                    Effect::Derive(DerivationRequest::Ingest { basis, listing, batch }) => {
                        self.elsewhere.run(move |derivations| derivations.listing.take(listing, batch).expect("a million entries fit"));
                        latest = Some(basis);
                    }
                    Effect::Derive(DerivationRequest::Present(basis)) => latest = Some(basis),
                    Effect::Derive(DerivationRequest::ProjectSelection { basis, derived }) => {
                        let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
                        let derived = self.elsewhere.run(move |_| carried_over(&basis, derived.snapshot, derived.change));
                        self.post(Message::SnapshotDerived { document, collection, epoch, derived });
                    }
                    Effect::Derive(DerivationRequest::Forget { .. }) | Effect::StartJob(_) | Effect::CommandJob { .. } => {}
                }
            }
            if let Some(basis) = latest {
                let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
                let presented = self.elsewhere.run(move |Derivations { listing, presenter }| {
                    presenter.present(listing.table(), &basis, &|| false).expect("nobody overtakes it")
                });
                self.post(Message::SnapshotDerived { document, collection, epoch, derived: presented.derived });
            } else if !self.store.inbox().has_waiting() {
                return lists;
            }
        }
    }

    fn open_and_list(&mut self) {
        let job = self.settle().expect("the application starts a `List` job for a document that is created");
        let batches: Vec<_> = (0..ENTRIES).step_by(BATCH as usize).collect();
        for of_a_cadence in batches.chunks(BATCHES_IN_A_CADENCE) {
            for begins in of_a_cadence {
                let records = u64::from(*begins)..u64::from((begins + BATCH).min(ENTRIES));
                let batch = self.elsewhere.run(move |_| entry_records(records));
                self.post(Message::JobEvent { job, event: JobEvent::Entries(batch) });
                self.turn();
            }
            self.settle();
            // Half of what is there, so that the next step has something to carry.
            self.select(|rows| rows_of(std::iter::once(0..rows / 2)));
        }
        let seal = ArchiveListingSeal {
            backend: BackendId("scale-session".to_owned()),
            build: BackendBuildIdentity { version: String::new(), loaded_from: None, codecs: vec![] },
            options: Default::default(),
            archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
            entries: u64::from(ENTRIES),
            digest: 0,
        };
        let committed = JobCommitReport { listing: Some(seal), ..Default::default() };
        self.post(Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, diagnostics: vec![] }) });
        self.settle();
    }

    fn sort_every_way(&mut self) {
        let sortable = self.collection.columns.iter().filter(|column| column.sort != ColumnSort::NotSortable);
        let sorts: Vec<_> = sortable
            .flat_map(|column| [SortDirection::Descending, SortDirection::Ascending].map(|direction| SortSpec { column: column.id, direction }))
            .collect();
        for sort in sorts.iter().take(2) {
            self.select(|rows| rows_of(std::iter::once(0..rows)));
            self.sort(*sort);
        }
        for sort in sorts {
            // A thousand gestures' worth, which a sort by something else scatters
            // into hundreds of thousands of ranges.
            self.select(|rows| rows_of((0..rows / 1000).map(|n| n * 1000..n * 1000 + 500)));
            self.sort(sort);
            self.add_and_remove_one();
        }
    }

    /// The user goes on selecting while a snapshot is on its way (0003 D6.4).
    fn edit_during_a_sort(&mut self) {
        let (column, _) = self.collection.default_sort;
        self.select(|rows| rows_of(std::iter::once(0..rows)));
        let (document, collection) = (self.document, self.collection.id);
        self.dispatch(Intent::SortRequested { document, collection, sort: SortSpec { column, direction: SortDirection::Descending } });
        self.add_and_remove_one();
        self.settle();
    }

    fn invoke_every_action(&mut self) {
        self.select(|rows| rows_of(std::iter::once(0..rows)));
        for action in self.definition.actions.iter().filter(|action| matches!(action.effect, ActionEffect::Performs { .. })) {
            self.dispatch(Intent::ActionInvoked { action: action.id, context: ActionContext::of_document(self.document) });
            // An action that is not enabled now asks nothing.
            while let Some((prompt, question)) = self.store.with(|store| store.view().prompts().next().map(|(id, asked)| (id, asked.clone()))) {
                let answer = self.answer_to(&question);
                self.dispatch(Intent::PromptAnswered { prompt, answer });
            }
            self.settle();
        }
    }

    fn answer_to(&self, question: &PromptQuestion) -> PromptAnswer {
        match question {
            PromptQuestion::Gather { action, asking, .. } => {
                let action = self.definition.actions.iter().find(|declared| declared.id == *action);
                let Some(ActionEffect::Performs { operation, .. }) = action.map(|action| action.effect) else { return PromptAnswer::Dismissed };
                let params = self.definition.operations.iter().filter(|declared| declared.id == operation).flat_map(|declared| declared.params);
                PromptAnswer::Gathered(params.filter(|param| asking.contains(&param.id)).map(|param| (param.id, some_value(param.value))).collect())
            }
            PromptQuestion::Consequence { .. } => PromptAnswer::Proceed,
            PromptQuestion::Declared { .. } | PromptQuestion::Job { .. } => PromptAnswer::Dismissed,
        }
    }

    fn sort(&mut self, sort: SortSpec) {
        self.dispatch(Intent::SortRequested { document: self.document, collection: self.collection.id, sort });
        self.settle();
    }

    /// Of the root's rows, which are all there are where they are side by side.
    fn select(&self, rows: impl FnOnce(u32) -> RowRanges) {
        let (generation, count) = self.shown();
        self.edit(generation, SelectionEdit::ReplaceAll([(None, rows(count))].into()));
    }

    fn add_and_remove_one(&self) {
        let (generation, count) = self.shown();
        let one = SnapshotRow::new(count / 2)..SnapshotRow::new(count / 2 + 1);
        self.edit(generation, SelectionEdit::Remove { parent: None, rows: one.clone() });
        self.edit(generation, SelectionEdit::Add { parent: None, rows: one });
    }

    fn edit(&self, generation: SnapshotGeneration, edit: SelectionEdit) {
        self.dispatch(Intent::SelectionEdited { document: self.document, collection: self.collection_id(), generation, edit });
    }

    fn collection_id(&self) -> CollectionId {
        self.collection.id
    }

    fn shown(&self) -> (SnapshotGeneration, u32) {
        self.store.with(|store| {
            let shown = store.view().snapshot(self.document, self.collection.id).expect("the document is open");
            (shown.generation(), shown.child_count(None))
        })
    }

    fn bytes_per_entry(&self) -> (usize, usize) {
        self.store.with(|store| {
            let shown = store.view().snapshot(self.document, self.collection.id).expect("the document is open");
            assert!(shown.table().entry_count() >= ENTRIES, "{shown:?}");
            (shown.table().heap_bytes() / ENTRIES as usize, shown.heap_bytes() / ENTRIES as usize)
        })
    }
}

fn rows_of(ranges: impl IntoIterator<Item = std::ops::Range<u32>>) -> RowRanges {
    ranges.into_iter().map(|range| SnapshotRow::new(range.start)..SnapshotRow::new(range.end)).collect()
}

/// Something that fits.
fn some_value(param: ParamType) -> ParamValue {
    match param {
        ParamType::ExistingFiles { .. } => ParamValue::Files(vec!["/another.zip".into()]),
        ParamType::DestinationDirectory => ParamValue::Directory("/".into()),
        ParamType::NewFile { .. } => ParamValue::NewFile("/new.zip".into()),
        ParamType::Entries { .. } => ParamValue::Entries(JobWorkEntries::All),
        ParamType::Flag => ParamValue::Flag(true),
        ParamType::Choice(choices) => ParamValue::Choice(choices.first().expect("a choice has choices").id),
        ParamType::Number { min, .. } => ParamValue::Number(min),
        ParamType::Text(_) => ParamValue::Text("a name".to_owned()),
        ParamType::Secret => ParamValue::Secret(None),
    }
}
