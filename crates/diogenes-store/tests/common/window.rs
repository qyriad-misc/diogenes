//! A window whose rows are made by the derivation threads, and what may be said of its changes.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use diogenes_archive_model::{EntryRecord, EntryRef};
use diogenes_job_proto::JobEvent;
use diogenes_store::job::{JobId, JobPromptRoute};
use diogenes_store::testing::{
    ACTION_RESET_NAME, COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, CountingWaker, OPERATION_OPEN, RecordingApplication, RecordingSink, SETTING_FOLDERS_FIRST, SYNTHETIC_APP,
    entry_record,
};
use diogenes_store::{
    ActionContext, AppState, CellValue, CollectionChange, CollectionSnapshot, CollectionTransition, DerivationWorkers, DocumentId, Effect, EffectExecutor, EntryArrangement, EntryFact, EntryId,
    EntryPresentation, FilterSpec, Intent, Message, NoFactSource, PromptAnswer, PublishedListing, RequestOrigin, SelectionEdit, SnapshotRow, SortSpec, Store, StoreDiagnostic, StoreHandle, StoreInbox, StoreState, StoreTuning, StoreView,
};
use diogenes_ui_model::{ColumnId, SortDirection};

use super::file;

pub const FACTS: [(ColumnId, EntryFact); 5] = [
    (COLUMN_NAME, EntryFact::Name),
    (COLUMN_SIZE, EntryFact::Size),
    (COLUMN_MODIFIED, EntryFact::Modified),
    (COLUMN_RATIO, EntryFact::PackedRatio),
    (ColumnId("kind"), EntryFact::Kind),
];

pub fn in_folders() -> EntryPresentation {
    EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new(FACTS) }
}

/// What an app's composition root makes of its derivations.
#[derive(Debug, Clone)]
pub struct WorkingExecutor {
    pub workers: Rc<RefCell<DerivationWorkers>>,
    pub lists: Rc<RefCell<Vec<JobId>>>,
}

impl EffectExecutor for WorkingExecutor {
    fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
        match effect {
            Effect::Derive(request) => self.workers.borrow_mut().submit(request),
            Effect::DeriveFacts(request) => self.workers.borrow_mut().derive_facts(request),
            Effect::StartJob(request) => self.lists.borrow_mut().push(request.id),
            // Of one document, which nothing is compared with.
            Effect::CommandJob { .. } | Effect::FindPlaces { .. } => {}
        }
    }
}

/// A store whose documents are listed by the test.
#[derive(Debug)]
pub struct Window {
    pub store: StoreHandle,
    pub executor: WorkingExecutor,
    pub document: DocumentId,
    pub sink: RecordingSink,
}

impl Window {
    pub fn new(presentation: EntryPresentation, cadence: Duration) -> Self {
        Self::tuned(presentation, StoreTuning { listing_cadence: cadence, ..Default::default() })
    }

    pub fn tuned(presentation: EntryPresentation, tuning: StoreTuning) -> Self {
        let inbox = StoreInbox::new(std::sync::Arc::new(CountingWaker::default()));
        let workers = DerivationWorkers::new(&SYNTHETIC_APP, presentation, std::sync::Arc::new(NoFactSource), inbox.clone(), &tuning);
        let executor = WorkingExecutor { workers: Rc::new(RefCell::new(workers)), lists: Rc::default() };
        // Read it once more, whenever an operation is performed. Its id is what it is in any
        // store that has opened one document.
        let first = super::Bench::new(RecordingApplication::default()).open("/a.zip");
        let again = super::list_job(Some(first), JobPromptRoute::Interactive);
        let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), jobs_on_perform: std::iter::repeat_n(again, 3).collect(), folders_first: Some(SETTING_FOLDERS_FIRST), ..Default::default() };
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, super::PLATFORM, super::NONCE), application };
        let store = StoreHandle::new(Store::new(state, Box::new(executor.clone()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, tuning));
        store.dispatch(super::open("/a.zip", RequestOrigin::FileManager));
        let document = store.with(|store| store.view().document_at(&file("/a.zip"))).unwrap();
        Self { store, executor, document, sink: RecordingSink::default() }
    }

    pub fn job(&self) -> JobId {
        *self.executor.lists.borrow().last().expect("the application lists what it opens")
    }

    pub fn send(&self, batch: Vec<EntryRecord>) {
        self.store.inbox().post(Message::JobEvent { job: self.job(), event: JobEvent::Entries(batch) });
    }

    /// Takes turns until this holds of what is shown.
    pub fn until(&mut self, what: &str, holds: impl Fn(StoreView<'_>, &CollectionSnapshot) -> bool) {
        let began = Instant::now();
        loop {
            self.store.run_turn(&mut self.sink);
            let document = self.document;
            if self.store.with(|store| holds(store.view(), store.view().snapshot(document, COLLECTION).unwrap())) {
                return;
            }
            assert!(began.elapsed() < Duration::from_secs(60), "never came: {what}; {:?}", self.diagnostics());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn list(&mut self, batch: Vec<EntryRecord>) {
        let last = batch.last().map(|record| shown_name(&record.metadata.path.decoded)).unwrap_or_default();
        self.send(batch);
        self.until("the listing", |_, shown| every_entry(shown).iter().any(|entry| last.ends_with(&name(shown, *entry))));
    }

    pub fn sort(&mut self, column: ColumnId, direction: SortDirection) {
        let sort = SortSpec { column, direction };
        self.store.dispatch(Intent::SortRequested { document: self.document, collection: COLLECTION, sort });
        self.until("the order", |_, shown| *shown.sort() == sort);
    }

    /// Asks for this, and does not wait.
    pub fn ask_for(&self, text: &str) -> FilterSpec {
        let filter = FilterSpec { text: text.to_owned(), ignoring_case: false, ..FilterSpec::default() };
        self.store.dispatch(Intent::FilterEdited { document: self.document, collection: COLLECTION, filter: filter.clone() });
        filter
    }

    pub fn filter(&mut self, text: &str) {
        let filter = self.ask_for(text);
        self.until("the filter", |_, shown| *shown.filter() == filter);
    }

    pub fn shown(&self) -> std::sync::Arc<CollectionSnapshot> {
        self.store.with(|store| store.view().shared_snapshot(self.document, COLLECTION)).unwrap()
    }

    pub fn select(&self, parent: Option<EntryId>, rows: std::ops::Range<u32>) {
        let edit = SelectionEdit::Add { parent, rows: SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end) };
        let generation = self.shown().generation();
        self.store.dispatch(Intent::SelectionEdited { document: self.document, collection: COLLECTION, generation, edit });
    }

    pub fn selected(&self) -> Vec<String> {
        let shown = self.shown();
        let selection = self.store.with(|store| store.view().collection_selection(self.document, COLLECTION).unwrap().clone());
        assert_eq!(selection.generation, shown.generation());
        let mut names: Vec<_> = every_entry(&shown)
            .into_iter()
            .filter(|entry| shown.locate(*entry).is_some_and(|(parent, row)| selection.contains(parent, row)))
            .map(|entry| name(&shown, entry))
            .collect();
        names.sort();
        assert_eq!(selection.summary.rows, names.len() as u64);
        names
    }

    pub fn resolved(&self) -> Vec<EntryRef> {
        let selection = self.store.with(|store| store.view().selection(self.document, COLLECTION)).unwrap();
        let (send, receive) = mpsc::channel();
        self.executor.workers.borrow().resolve(selection, move |entries| send.send(entries).unwrap()).unwrap();
        receive.recv_timeout(Duration::from_secs(60)).unwrap()
    }

    /// Has the application list the archive once more. `job` is then the job that does.
    pub fn read_again(&mut self) {
        self.store.dispatch(Intent::ActionInvoked { action: ACTION_RESET_NAME, context: ActionContext::of_document(self.document) });
        let (prompt, _) = self.store.with(|store| store.view().prompts().next().map(|(prompt, question)| (prompt, question.clone()))).unwrap();
        self.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
        self.store.run_turn(&mut self.sink);
    }

    /// How far the document says that it is read, to another thread.
    pub fn published_listing(&self) -> Option<PublishedListing> {
        self.store.inbox().publication(self.document).unwrap().listing
    }

    pub fn transitions(&self) -> Vec<CollectionTransition> {
        self.sink.turns.iter().flat_map(|turn| turn.transitions.clone()).collect()
    }

    pub fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).cloned().collect())
    }
}

pub fn shown_name(path: &str) -> String {
    path.strip_suffix('/').unwrap_or(path).to_owned()
}

pub fn children(shown: &CollectionSnapshot, parent: Option<EntryId>) -> Vec<EntryId> {
    (0..shown.child_count(parent)).map(|row| shown.child_at(parent, SnapshotRow::new(row))).collect()
}

pub fn every_entry(shown: &CollectionSnapshot) -> Vec<EntryId> {
    let mut all = children(shown, None);
    let mut next = 0;
    while next < all.len() {
        all.extend(children(shown, Some(all[next])));
        next += 1;
    }
    all
}

pub fn name(shown: &CollectionSnapshot, entry: EntryId) -> String {
    match shown.cell(entry, COLUMN_NAME) {
        CellValue::Text(name) => name.to_owned(),
        other => panic!("{other:?}"),
    }
}

/// `a[b c] d`: a folder, what is in it, and what is beside it.
pub fn tree(shown: &CollectionSnapshot, parent: Option<EntryId>) -> String {
    let rows = children(shown, parent).into_iter().map(|entry| {
        let inside = if shown.is_expandable(entry) { format!("[{}]", tree(shown, Some(entry))) } else { String::new() };
        name(shown, entry) + &inside
    });
    rows.collect::<Vec<_>>().join(" ")
}

pub fn records(paths: &[&str]) -> Vec<EntryRecord> {
    paths.iter().enumerate().map(|(ordinal, path)| entry_record(ordinal as u64, path)).collect()
}

/// What `change` claims of the two, checked against both, for every parent.
pub fn assert_claim_holds(from: &CollectionSnapshot, transition: &CollectionTransition) {
    let to = &*transition.to;
    match &transition.change {
        CollectionChange::Spliced(splices) => {
            assert_eq!(splices.iter().map(|splice| splice.parent).collect::<BTreeSet<_>>().len(), splices.len(), "one for each parent: {splices:?}");
            let mut parents = vec![None];
            while let Some(parent) = parents.pop() {
                let (mut rows, new) = (children(from, parent), children(to, parent));
                let mut kept = rows.clone();
                if let Some(splice) = splices.iter().find(|splice| splice.parent == parent) {
                    let at = splice.at.get() as usize;
                    let gone = at..at + splice.removed as usize;
                    kept.drain(gone.clone());
                    rows.splice(gone, new[at..at + splice.inserted as usize].iter().copied());
                }
                assert!(rows == new, "under {parent:?}: {splices:?}");
                parents.extend(kept.into_iter().map(Some));
            }
            let reachable = |splice: &diogenes_store::Splice| splice.parent.is_none_or(|parent| from.is_expandable(parent) && to.is_expandable(parent));
            assert!(splices.iter().all(reachable), "{splices:?}");
        }
        CollectionChange::Permuted => {
            for parent in every_entry(from).into_iter().map(Some).chain([None]) {
                let set = |snapshot| children(snapshot, parent).into_iter().collect::<BTreeSet<_>>();
                assert_eq!(set(from), set(to));
            }
        }
        CollectionChange::Rebuilt => {}
        CollectionChange::CellsChanged(spans) => {
            assert_eq!(spans.iter().map(|span| span.parent).collect::<BTreeSet<_>>().len(), spans.len(), "one for each parent: {spans:?}");
            for parent in every_entry(from).into_iter().map(Some).chain([None]) {
                let rows = children(from, parent);
                assert_eq!(rows, children(to, parent), "nothing has moved under {parent:?}");
                let differs = |entry| says(from, entry) != says(to, entry);
                let span = spans.iter().find(|span| span.parent == parent).map_or(0..0, |span| span.rows.start.get() as usize..span.rows.end.get() as usize);
                assert!(rows.iter().enumerate().all(|(row, entry)| span.contains(&row) || !differs(*entry)), "{spans:?}");
                assert!(span.is_empty() || (differs(rows[span.start]) && differs(rows[span.end - 1])), "no more than from the first that differs to the last: {spans:?}");
            }
        }
    }
}

/// All that a row shows.
pub fn says(shown: &CollectionSnapshot, entry: EntryId) -> String {
    let cells = SYNTHETIC_APP.collections[0].columns.iter().map(|column| shown.cell(entry, column.id));
    format!("{:?} {} {:?}", cells.collect::<Vec<_>>(), shown.is_in_doubt(entry), shown.shown_part_of(entry))
}

/// That each transition follows from the one before, and says the truth. Answers with what is shown then.
pub fn assert_transitions_hold(mut shown: std::sync::Arc<CollectionSnapshot>, transitions: &[CollectionTransition]) -> std::sync::Arc<CollectionSnapshot> {
    for transition in transitions {
        assert_eq!(transition.from, shown.generation());
        assert_claim_holds(&shown, transition);
        shown = transition.to.clone();
    }
    shown
}
