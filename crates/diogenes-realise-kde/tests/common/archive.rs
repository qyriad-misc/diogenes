//! An app with one archive open, which whoever tests lists, and the store's own derivations.

#![allow(dead_code, reason = "each binary that includes this uses a part of it")]

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{KdeLineEditMethods, KdeRowId, KdeTreeViewMethods, KdeUiThread};
use diogenes_plan::kde::{
    KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeCollectionExtent, KdeKeySequence, KdePartPlan, KdePartRealisation, KdePlan, KdeStandardAction,
};
use diogenes_plan::{PlanLabel, PlanTold};
use diogenes_realise_kde::collection::KdeCollectionAdapter;
use diogenes_realise_kde::{KdeRealisedApp, KdeWindowAndTabs};
use diogenes_store::job::JobId;
use diogenes_store::testing::{
    COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, OPERATION_OPEN, RecordingApplication, SYNTHETIC_APP, entry_record, job_finds,
};
use diogenes_store::{
    CellValue, DerivationWorkers, DocumentId, Effect, EffectExecutor, EntryArrangement, EntryFact, EntryId, EntryPresentation, Message, NoFactSource, SnapshotRow, StoreHandle, StoreTuning, StoreView,
};
use diogenes_ui_model::{ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, ColumnId, PartId, SceneDeclaration};

use crate::app::{BECAUSE, QUIT, SCENE, documents, open_from_outside, plan, settle, start_over};
use crate::common;

pub const FIND: ActionId = ActionId("find");
pub const PART_SEARCH: PartId = PartId("search");

pub static DEFINITION: AppDefinition = AppDefinition {
    component: "listed-archive",
    identity: AppIdentityDeclaration::new("org.example.ListedArchive"),
    actions: &[
        ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) },
        ActionDeclaration { effect: ActionEffect::RoleDefined, enabled: ActionAvailability::InADocument, ..ActionDeclaration::new(FIND) },
    ],
    scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
    ..SYNTHETIC_APP
};

/// What an app's composition root makes of its derivations. Whoever tests lists the archive.
#[derive(Debug, Clone)]
struct Deriving {
    workers: Rc<RefCell<DerivationWorkers>>,
    lists: Rc<RefCell<Vec<JobId>>>,
}

impl EffectExecutor for Deriving {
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

/// A window with one archive open, of which nothing has been listed yet.
#[derive(Debug)]
pub struct Archive {
    pub ui: KdeUiThread,
    pub app: KdeRealisedApp,
    pub store: StoreHandle,
    pub listing: JobId,
    pub document: DocumentId,
    workers: Rc<RefCell<DerivationWorkers>>,
}

/// Starts the app and opens the archive.
pub fn start(plan: KdePlan) -> Archive {
    let facts = [(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size), (COLUMN_MODIFIED, EntryFact::Modified), (COLUMN_RATIO, EntryFact::PackedRatio), (ColumnId("kind"), EntryFact::Kind)];
    let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new(facts) };
    let lists: Rc<RefCell<Vec<JobId>>> = Rc::default();
    let recorded = Rc::clone(&lists);
    let made: Rc<RefCell<Option<Rc<RefCell<DerivationWorkers>>>>> = Rc::default();
    let kept = Rc::clone(&made);
    let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
    let (ui, app, store) = start_over(&DEFINITION, plan, application, move |inbox| {
        let tuning = StoreTuning { listing_cadence: Duration::ZERO, ..Default::default() };
        let workers = DerivationWorkers::new(&DEFINITION, presentation, Arc::new(NoFactSource), inbox.clone(), &tuning);
        let workers = Rc::new(RefCell::new(workers));
        *kept.borrow_mut() = Some(Rc::clone(&workers));
        Deriving { workers, lists: recorded }
    });
    open_from_outside(ui, &store, &["/shore.zip"]);
    let (listing, document) = (lists.borrow()[0], documents(&store)[0]);
    let workers = made.borrow_mut().take().expect("the store has been made");
    Archive { ui, app, store, listing, document, workers }
}

impl Archive {
    pub fn send(&self, message: Message) {
        self.store.inbox().post(message);
    }

    pub fn list(&self, first: u64, paths: &[&str]) {
        let batch = paths.iter().zip(first..).map(|(path, ordinal)| entry_record(ordinal, path)).collect();
        self.send(job_finds(self.listing, batch));
    }

    pub fn window(&self) -> KdeWindowAndTabs {
        self.app.windows_and_tabs().remove(0)
    }

    pub fn list_shown(&self) -> Rc<KdeCollectionAdapter> {
        self.window().list.expect("an archive is open")
    }

    /// Waits for what a worker makes.
    pub fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        while !holds(self) {
            assert!(began.elapsed() < Duration::from_secs(20), "never came: {what}; the rows are {:?}", self.rows());
            std::thread::sleep(Duration::from_millis(2));
            settle(self.ui);
        }
    }

    /// Which entries a job would be given for what is selected, by their places in the listing.
    pub fn taken(&self) -> Vec<u64> {
        let selection = self.store.with(|store| store.view().selection(self.document, COLLECTION)).expect("the archive is open");
        let (send, receive) = std::sync::mpsc::channel();
        self.workers.borrow().resolve(selection, move |entries| send.send(entries).unwrap()).unwrap();
        receive.recv_timeout(Duration::from_secs(20)).unwrap().iter().map(|entry| entry.ordinal).collect()
    }

    pub fn type_in(&self, text: &str) {
        self.window().search.expect("the line is there").set_line_text(self.ui, text).unwrap();
    }

    /// The rows as somebody sees them: `>` for a folder that is closed, and how deep each is.
    pub fn rows(&self) -> Vec<String> {
        let list = self.list_shown();
        let mut rows = Vec::new();
        self.rows_below(&list, None, 0, &mut rows);
        rows
    }

    fn rows_below(&self, list: &KdeCollectionAdapter, parent: Option<EntryId>, depth: usize, rows: &mut Vec<String>) {
        let snapshot = self.store.with(|store| store.view().shared_snapshot(self.document, COLLECTION)).unwrap();
        for row in 0..snapshot.child_count(parent) {
            let entry = snapshot.child_at(parent, SnapshotRow::new(row));
            let CellValue::Text(name) = snapshot.cell(entry, COLUMN_NAME) else { panic!("it has a name") };
            let is_open = list.view().is_expanded(self.ui, list.model(), KdeCollectionAdapter::row_of(entry)).unwrap();
            rows.push(format!("{}{name}{}", " ".repeat(depth), if snapshot.is_expandable(entry) && !is_open { ">" } else { "" }));
            if is_open {
                self.rows_below(list, Some(entry), depth + 1, rows);
            }
        }
    }

    pub fn row_called(&self, wanted: &str) -> KdeRowId {
        let snapshot = self.store.with(|store| store.view().shared_snapshot(self.document, COLLECTION)).unwrap();
        let mut folders = vec![None];
        while let Some(parent) = folders.pop() {
            for row in 0..snapshot.child_count(parent) {
                let entry = snapshot.child_at(parent, SnapshotRow::new(row));
                if snapshot.cell(entry, COLUMN_NAME) == CellValue::Text(wanted) {
                    return KdeCollectionAdapter::row_of(entry);
                }
                folders.push(Some(entry));
            }
        }
        panic!("there is no `{wanted}`")
    }
}

/// One list, a tree as the rules have it, with a line to search in that opens the folders of up to so many rows.
pub fn plan_with_a_search(opens_folders_up_to: u32) -> KdePlan {
    let mut plan = plan(KdeActionEffect::CloseWindow);
    plan.actions.to_mut().push(KdeActionPlan {
        action: FIND,
        name: KdeActionName(Cow::Borrowed("edit_find")),
        made_by: KdeActionMaker::KStandardAction(KdeStandardAction::Find),
        effect: KdeActionEffect::ShowFilterBar(PART_SEARCH),
        description: None,
        because: BECAUSE,
    });
    plan.row_in_doubt = common::row_in_doubt();
    plan.spelled_name = common::spelled_name();
    plan.windows.to_mut()[0].parts = Cow::Owned(vec![
        KdePartPlan { part: PartId("list"), realised_as: KdePartRealisation::TreeView(common::plan(KdeCollectionExtent::Tree)), because: BECAUSE },
        KdePartPlan {
            part: PART_SEARCH,
            realised_as: KdePartRealisation::FilterBar {
                placeholder: PlanLabel::platform("Search"),
                close: PlanLabel::platform("Hide Search Bar"),
                leads_to_the_view: Cow::Borrowed(&[KdeKeySequence(Cow::Borrowed("Down"))]),
                ignoring_case: true,
                opens_folders_up_to: Some(opens_folders_up_to),
                partly_shown: Some(common::partly_shown()),
                nothing_found: common::NOTHING_FOUND.clone(),
                nothing_found_in_what_was_read: PlanTold::Told(common::NOTHING_FOUND.clone()),
            },
            because: BECAUSE,
        },
    ]);
    plan
}
