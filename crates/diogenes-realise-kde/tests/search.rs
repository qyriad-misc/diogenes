//! What a window makes of a tree that somebody searches in, and of one with nothing in it, on the real Qt and with the store's own
//! derivations: `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as `collection.rs`.

#[cfg(target_os = "linux")]
#[path = "common/app.rs"]
mod app;
#[cfg(target_os = "linux")]
mod common;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::borrow::Cow;
    use std::cell::RefCell;
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeCellValue, KdeLineEditMethods, KdeRowId, KdeTreeViewMethods, KdeUiThread, qt};
    use diogenes_plan::{PlanLabel, PlanTold};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeCollectionExtent, KdeKeySequence, KdePartPlan, KdePartRealisation, KdePlan, KdeStandardAction,
    };
    use diogenes_realise_kde::collection::KdeCollectionAdapter;
    use diogenes_realise_kde::{KdeRealisedApp, KdeWindowAndTabs};
    use diogenes_store::job::JobId;
    use diogenes_store::testing::{
        COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, OPERATION_OPEN, RecordingApplication, SYNTHETIC_APP, entry_record, job_finds, job_has_compared, job_has_listed,
    };
    use diogenes_store::{
        CellValue, DerivationWorkers, DocumentId, Effect, EffectExecutor, EntryArrangement, EntryFact, EntryId, EntryPresentation, Message, NoFactSource, SnapshotRow, StoreHandle, StoreTuning, StoreView,
    };
    use diogenes_ui_model::{ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, ColumnId, PartId, SceneDeclaration};

    use crate::app::{BECAUSE, QUIT, SCENE, choose, documents, open_from_outside, plan, settle, start_over};
    use crate::common;

    const FIND: ActionId = ActionId("find");
    const PART_SEARCH: PartId = PartId("search");

    static DEFINITION: AppDefinition = AppDefinition {
        component: "search",
        identity: AppIdentityDeclaration::new("org.example.Search"),
        actions: &[
            ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) },
            ActionDeclaration { effect: ActionEffect::RoleDefined, enabled: ActionAvailability::InADocument, ..ActionDeclaration::new(FIND) },
        ],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    const MOST_ROWS_OPENED: u32 = 10;
    const PATHS: &[&str] = &["readme.txt", "docs/", "docs/a.txt", "docs/letters/reply.txt", "docs/letters/draft.txt", "src/main.rs"];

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
                Effect::CommandJob { .. } => {}
            }
        }
    }

    #[derive(Debug)]
    struct Archive {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
        listing: JobId,
        document: DocumentId,
    }

    type Case = fn(Archive) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("a search opens the folders with what it finds, whatever the case, and closes them again", a_search_opens_folders_and_closes_them),
        ("what was found and is selected stays in sight", what_was_found_and_is_selected_stays_in_sight),
        ("rows that come later are searched too", rows_that_come_later_are_searched_too),
        ("more rows than the plan says are not opened", too_many_rows_are_not_opened),
        ("a folder that is alone is open, once everything is there", a_folder_that_is_alone_is_open),
        ("a view with nothing in it says why, once it is known", a_view_with_nothing_in_it_says_why),
        ("a row in doubt says so by an emblem and in words", a_row_in_doubt_says_so),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let facts = [(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size), (COLUMN_MODIFIED, EntryFact::Modified), (COLUMN_RATIO, EntryFact::PackedRatio), (ColumnId("kind"), EntryFact::Kind)];
            let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new(facts) };
            let lists: Rc<RefCell<Vec<JobId>>> = Rc::default();
            let recorded = Rc::clone(&lists);
            let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
            let (ui, app, store) = start_over(&DEFINITION, plan_with_a_search(), application, move |inbox| {
                let tuning = StoreTuning { listing_cadence: Duration::ZERO, ..Default::default() };
                let workers = DerivationWorkers::new(&DEFINITION, presentation, Arc::new(NoFactSource), inbox.clone(), &tuning);
                Deriving { workers: Rc::new(RefCell::new(workers)), lists: recorded }
            });
            open_from_outside(ui, &store, &["/shore.zip"]);
            let (listing, document) = (lists.borrow()[0], documents(&store)[0]);
            case(Archive { ui, app, store, listing, document })
        })
    }

    impl Archive {
        fn send(&self, message: Message) {
            self.store.inbox().post(message);
        }

        fn list(&self, first: u64, paths: &[&str]) {
            let batch = paths.iter().zip(first..).map(|(path, ordinal)| entry_record(ordinal, path)).collect();
            self.send(job_finds(self.listing, batch));
        }

        fn window(&self) -> KdeWindowAndTabs {
            self.app.windows_and_tabs().remove(0)
        }

        fn list_shown(&self) -> Rc<KdeCollectionAdapter> {
            self.window().list.expect("an archive is open")
        }

        /// Waits for what a worker makes.
        fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
            let began = Instant::now();
            while !holds(self) {
                assert!(began.elapsed() < Duration::from_secs(20), "never came: {what}; the rows are {:?}", self.rows());
                std::thread::sleep(Duration::from_millis(2));
                settle(self.ui);
            }
        }

        fn type_in(&self, text: &str) {
            self.window().search.expect("the line is there").set_line_text(self.ui, text).unwrap();
        }

        /// The rows as somebody sees them: `>` for a folder that is closed, and how deep each is.
        fn rows(&self) -> Vec<String> {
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

        fn row_called(&self, wanted: &str) -> KdeRowId {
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

    const AT_FIRST: [&str; 3] = ["docs>", "readme.txt", "src>"];

    fn a_search_opens_folders_and_closes_them(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        assert!(archive.window().search.is_none(), "it is there once it is asked for");
        let list = archive.list_shown();
        list.view().set_expanded(archive.ui, list.model(), archive.row_called("src"), true).unwrap();

        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("LETTER");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  draft.txt", "  reply.txt"]);
        archive.type_in("LETTERS/R");
        archive.until("what is found then", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        // One that somebody closes is closed, until something else is found.
        list.view().set_expanded(archive.ui, list.model(), archive.row_called("letters"), false).unwrap();
        settle(archive.ui);
        assert_eq!(archive.rows(), ["docs", " letters>"]);
        archive.type_in("reply");
        archive.until("the folder that was closed", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);

        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == ["docs>", "readme.txt", "src", " main.rs"]);

        // Every path has one, so the rows are the same, and only the folders open and close.
        archive.type_in(".");
        archive.until("all of it", |archive| archive.rows().len() == 8);
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == ["docs>", "readme.txt", "src", " main.rs"]);
        ExitCode::SUCCESS
    }

    fn what_was_found_and_is_selected_stays_in_sight(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("reply");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        let list = archive.list_shown();
        let found = archive.row_called("reply.txt");
        list.view().set_current_row(archive.ui, list.model(), found).unwrap();
        list.view().select_row(archive.ui, list.model(), found, false).unwrap();
        settle(archive.ui);

        archive.type_in("");
        let around_it = ["docs", " a.txt", " letters", "  draft.txt", "  reply.txt", "readme.txt", "src>"];
        archive.until("everything", |archive| archive.rows() == around_it);
        assert_eq!(list.view().current_row(archive.ui).unwrap(), Some(found));
        // And goes on doing so when more comes.
        archive.list(10, &["zebra.txt"]);
        archive.until("one more", |archive| archive.rows().last().is_some_and(|last| last == "zebra.txt"));
        assert_eq!(archive.rows()[..6], around_it[..6]);

        // Without having chosen anything, the keyboard is on what can be seen.
        archive.type_in("reply");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        list.view().select_only_rows(archive.ui, list.model(), &[]).unwrap();
        settle(archive.ui);
        for folder in ["docs", "letters"] {
            list.view().set_expanded(archive.ui, list.model(), archive.row_called(folder), false).unwrap();
        }
        settle(archive.ui);
        archive.type_in("reply.");
        archive.until("the same", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == ["docs>", "readme.txt", "src>", "zebra.txt"]);
        assert_eq!(list.view().current_row(archive.ui).unwrap(), Some(archive.row_called("docs")));
        ExitCode::SUCCESS
    }

    fn rows_that_come_later_are_searched_too(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("draft");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  draft.txt"]);
        archive.list(10, &["old/draft.txt", "old/other.txt", "docs/letters/draft 2.txt"]);
        archive.until("more", |archive| archive.rows() == ["docs", " letters", "  draft 2.txt", "  draft.txt", "old", " draft.txt"]);
        ExitCode::SUCCESS
    }

    /// To open the folders of a million rows holds everything up for more than a second.
    fn too_many_rows_are_not_opened(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("r");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  draft.txt", "  reply.txt", "readme.txt", "src", " main.rs"]);
        let others: Vec<String> = (0..4).map(|nth| format!("docs/letters/r{nth}.txt")).collect();
        archive.list(10, &others.iter().map(String::as_str).collect::<Vec<_>>());
        archive.until("more than are opened", |archive| archive.rows() == AT_FIRST);
        archive.type_in("r1");
        archive.until("few again", |archive| archive.rows() == ["docs", " letters", "  r1.txt"]);
        ExitCode::SUCCESS
    }

    fn a_folder_that_is_alone_is_open(archive: Archive) -> ExitCode {
        archive.list(0, &["project/readme.txt", "project/src/main.rs"]);
        archive.until("rows", |archive| archive.rows() == ["project>"]);
        settle(archive.ui);
        assert_eq!(archive.rows(), ["project>"], "more may come");
        archive.send(job_has_listed(archive.listing, 2));
        archive.until("the folder", |archive| archive.rows() == ["project", " readme.txt", " src>"]);

        let list = archive.list_shown();
        list.view().set_expanded(archive.ui, list.model(), archive.row_called("project"), false).unwrap();
        settle(archive.ui);
        assert_eq!(archive.rows(), ["project>"], "whoever closes it has it closed");
        ExitCode::SUCCESS
    }

    fn a_view_with_nothing_in_it_says_why(archive: Archive) -> ExitCode {
        let says = |archive: &Archive| archive.list_shown().says_that_it_is_empty(archive.ui);
        settle(archive.ui);
        assert_eq!(says(&archive), None, "nothing is known yet");
        archive.send(job_has_listed(archive.listing, 0));
        archive.until("that there is nothing", |archive| says(archive).as_deref() == Some("Nothing is in it"));

        // Then there is something after all: a second window has it, and nobody says that it is empty.
        open_from_outside(archive.ui, &archive.store, &["/other.zip"]);
        ExitCode::SUCCESS
    }

    fn a_row_in_doubt_says_so(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.send(job_has_listed(archive.listing, PATHS.len() as u64));
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        let list = archive.list_shown();
        archive.type_in("nowhere");
        archive.until("that nothing is found", |archive| archive.rows().is_empty() && list.says_that_it_is_empty(archive.ui).as_deref() == Some("Nothing found"));
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == AT_FIRST);
        assert_eq!(list.says_that_it_is_empty(archive.ui), None);

        let emblem = |archive: &Archive, name: &str| match list.answers().cell(archive.row_called(name), 0, qt::QT_ITEMDATAROLE_DECORATIONROLE) {
            KdeCellValue::ThemeIconUnder { emblem, .. } => Some(emblem),
            _ => None,
        };
        assert_eq!(emblem(&archive, "readme.txt"), None);
        archive.send(job_has_compared(archive.listing, PATHS.len() as u64, [0]));
        archive.until("the doubt", |archive| emblem(archive, "readme.txt").as_deref() == Some("emblem-warning"));
        for role in [qt::QT_ITEMDATAROLE_TOOLTIPROLE, qt::QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE] {
            let said = |name| list.answers().cell(archive.row_called(name), 0, role);
            assert_eq!((said("readme.txt"), said("src")), (KdeCellValue::Text("It is in doubt".to_owned()), KdeCellValue::Unset));
        }
        ExitCode::SUCCESS
    }

    fn plan_with_a_search() -> KdePlan {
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
        plan.windows.to_mut()[0].parts = Cow::Owned(vec![
            KdePartPlan { part: PartId("list"), realised_as: KdePartRealisation::TreeView(common::plan(KdeCollectionExtent::Tree)), because: BECAUSE },
            KdePartPlan {
                part: PART_SEARCH,
                realised_as: KdePartRealisation::FilterBar {
                    placeholder: PlanLabel::platform("Search"),
                    close: PlanLabel::platform("Hide Search Bar"),
                    leads_to_the_view: Cow::Borrowed(&[KdeKeySequence(Cow::Borrowed("Down"))]),
                    ignoring_case: true,
                    opens_folders_up_to: Some(MOST_ROWS_OPENED),
                    nothing_found: common::NOTHING_FOUND.clone(),
                    nothing_found_in_what_was_read: PlanTold::Told(common::NOTHING_FOUND.clone()),
                },
                because: BECAUSE,
            },
        ]);
        plan
    }
}
