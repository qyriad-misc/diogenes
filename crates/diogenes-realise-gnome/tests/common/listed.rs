//! An archive whose rows are laid out by the store's own threads, as in an app, and an adapter that shows them.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use diogenes_plan::gnome::GnomeColumnViewPlan;
use diogenes_realise_gnome::collection::{GnomeCollectionAdapter, GnomeCollectionAdapterParts};
use diogenes_store::job::JobId;
use diogenes_store::testing::{
    COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, CountingWaker, OPERATION_OPEN, RecordingApplication, RecordingSettingStorage, SYNTHETIC_APP, entry_record, entry_records, job_finds,
};
use diogenes_store::{
    AppState, CollectionSnapshot, DerivationWorkers, DocumentId, DocumentLocation, Effect, EffectExecutor, EntryArrangement, EntryFact, EntryId, EntryPresentation, FilterSpec, FirstFind, FoundRowsLayout, Intent,
    NoFactSource, RequestOrigin, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning, StoreView,
};
use diogenes_ui_model::{ColumnId, Platform};

use super::{AdapterSink, DECLARATION, found, plan, row_in_doubt, spelled_name};

/// What an app's composition root makes of its derivations.
#[derive(Debug, Clone)]
pub struct WorkingExecutor {
    workers: Rc<RefCell<DerivationWorkers>>,
    lists: Rc<RefCell<Vec<JobId>>>,
}

impl EffectExecutor for WorkingExecutor {
    fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
        match effect {
            Effect::Derive(request) => self.workers.borrow_mut().submit(request),
            Effect::DeriveFacts(request) => self.workers.borrow_mut().derive_facts(request),
            Effect::StartJob(request) => self.lists.borrow_mut().push(request.id),
            // It opens one archive, and nothing waits to be told where that is.
            Effect::CommandJob { .. } | Effect::FindPlaces { .. } => {}
        }
    }
}

/// Called "synthetic.zip". Whoever has it says what is in it.
#[derive(Debug, Clone)]
pub struct ListedArchive {
    pub store: StoreHandle,
    pub document: DocumentId,
    pub adapter: Rc<GnomeCollectionAdapter>,
    executor: WorkingExecutor,
}

impl ListedArchive {
    pub fn new(tuning: StoreTuning) -> Self {
        Self::planned(tuning, &plan())
    }

    /// The same, with a list that somebody has planned otherwise.
    pub fn planned(tuning: StoreTuning, plan: &GnomeColumnViewPlan) -> Self {
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let facts = [(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size), (COLUMN_MODIFIED, EntryFact::Modified), (COLUMN_RATIO, EntryFact::PackedRatio), (ColumnId("kind"), EntryFact::Kind)];
        let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new(facts) };
        let workers = DerivationWorkers::new(&SYNTHETIC_APP, presentation, Arc::new(NoFactSource), inbox.clone(), &tuning);
        let executor = WorkingExecutor { workers: Rc::new(RefCell::new(workers)), lists: Rc::default() };
        let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), ..RecordingApplication::default() };
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application };
        let store = StoreHandle::new(Store::new(state, Box::new(executor.clone()), Box::new(RecordingSettingStorage::default()), inbox, tuning));
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/synthetic.zip".into())], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().documents().next()).expect("the recording application opens what it is asked to");
        let adapter = Rc::new(GnomeCollectionAdapter::new(GnomeCollectionAdapterParts {
            store: store.clone(),
            document,
            declaration: DECLARATION,
            plan,
            phrases: SYNTHETIC_APP.phrases,
            row_in_doubt: &row_in_doubt(),
            spelled_name: &spelled_name(),
            found: Some(&found()),
            messages: SYNTHETIC_APP.messages,
        }));
        Self { store, document, adapter, executor }
    }

    fn job(&self) -> JobId {
        *self.executor.lists.borrow().last().expect("the application lists what it opens")
    }

    /// More of the listing, from the entry `first` on.
    pub fn send(&self, first: u64, paths: &[&str]) {
        let batch = paths.iter().zip(first..).map(|(path, ordinal)| entry_record(ordinal, path)).collect();
        self.store.inbox().post(job_finds(self.job(), batch));
    }

    /// `entries` of them, as a job sends them.
    pub fn send_many(&self, entries: u64) {
        for begins in (0..entries).step_by(4096) {
            self.store.inbox().post(job_finds(self.job(), entry_records(begins..entries.min(begins + 4096))));
        }
    }

    pub fn shown(&self) -> Arc<CollectionSnapshot> {
        self.store.with(|store| store.view().shared_snapshot(self.document, COLLECTION)).expect("the document is open")
    }

    pub fn folder(&self) -> Option<EntryId> {
        self.store.with(|store| store.view().current_folder(self.document, COLLECTION))
    }

    pub fn turn(&self) {
        self.store.run_turn(&mut AdapterSink(Rc::clone(&self.adapter)));
    }

    /// Asks for what the text finds, laid out as GNOME's plan has it, and does not wait.
    pub fn ask_for(&self, text: &str) -> FilterSpec {
        let filter = FilterSpec { text: text.to_owned(), found_rows: FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsSelectedUntilSomebodyChooses }, ..FilterSpec::default() };
        self.store.dispatch(Intent::FilterEdited { document: self.document, collection: COLLECTION, filter: filter.clone() });
        filter
    }
}
