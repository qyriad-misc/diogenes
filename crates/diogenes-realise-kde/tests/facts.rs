//! Facts beside a list and in a window to be read, on the real Qt: `cargo test -p diogenes-realise-kde` in the dev shell.
//! Offscreen, as `collection.rs`.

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
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeActionMethods, KdeQtClass, KdeQtParented, KdeSeen, KdeUpcastsTo, qt, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods, what_is_seen_in};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeBeforeClosingSeveral, KdeCollectionExtent, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction, KdeCustomAction, KdeFactPlan, KdeFactValueLines, KdeFactValuePlace, KdeHousing,
        KdeIconName, KdePartPlan, KdePartRealisation, KdePlan, KdeTabsPlan, KdeWindowFrame, KdeWindowHousingPlan, KdeWindowPlan,
    };
    use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, PlanLabel};
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_realise_kde::collection::KdeCollectionAdapter;
    use diogenes_store::job::JobId;
    use diogenes_store::testing::{COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, OPERATION_OPEN, RecordingApplication, SYNTHETIC_APP, each_is_where_it_says, entry_record, job_finds};
    use diogenes_store::{
        CellKind, CellValue, DerivationRequest, DerivationWorkers, DocumentId, DocumentLocation, Effect, EffectExecutor, EntryFact, EntryPresentation, FactBasis, FactSubject, Intent, Message, SnapshotRow,
        StoreDiagnostic, StoreFactSource, StoreHandle, StoreInbox, StoreTuning, StoreView, StoredCellKind, StoredCellValue, fit_for_a_tooltip,
    };
    use diogenes_ui_model::{
        ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, CellValueType, CollectionPart, ColumnId, DetailPart, FactDeclaration,
        FactId, FactSheetDeclaration, FactSheetId, FactSheetSceneDeclaration, PartId, PhraseKey, SceneDeclaration, SceneId,
    };

    use crate::app::{BECAUSE, QUIT, SCENE, TAB_NAMES, action, choose, documents, judged_by_its_budget, open_from_outside, plan, settle, start_over};
    use crate::common;

    const PROPERTIES: ActionId = ActionId("properties");
    const SCENE_TO_READ: SceneId = SceneId("to-read");
    const BESIDE: PartId = PartId("beside");
    const TO_READ: PartId = PartId("to-read-facts");
    const SHEET: FactSheetId = FactSheetId("known");
    const NUMBER: FactId = FactId("number");
    /// Which nothing here has a value for but the archives with a [`LONG`] one and a [`WORDY`] one.
    const OWNER: FactId = FactId("owner");

    const KIND: FactId = FactId("kind");
    /// No place in it where a line could end, and at each end what tells it from others.
    const LONG: &str = "first_<b>nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn_last";

    fn endless() -> String {
        "a⟨U+200F⟩".repeat(16_383)
    }

    /// Many places, and no less long.
    const WORDY: &str = "the fern and the moss and the reeds and the kelp and the shells and the sand and the stones and the tide and the gulls and the crabs";

    static DEFINITION: AppDefinition = DECLARED;
    /// The same, but for the panel, which is about what is selected.
    static OF_THE_SELECTION: AppDefinition = AppDefinition {
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration {
            collection: CollectionPart { collection: COLLECTION, ..CollectionPart::new(PartId("list")) },
            detail: Some(DetailPart { facts: SHEET, ..DetailPart::of_the_selection(BESIDE) }),
            ..BrowserSceneDeclaration::new(SCENE)
        })],
        ..DECLARED
    };
    const DECLARED: AppDefinition = AppDefinition {
        component: "facts",
        identity: AppIdentityDeclaration::new("org.example.Facts"),
        actions: &[
            ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) },
            ActionDeclaration { effect: ActionEffect::RoleDefined, enabled: ActionAvailability::InADocument, ..ActionDeclaration::new(PROPERTIES) },
        ],
        fact_sheets: &[FactSheetDeclaration {
            facts: &[
                FactDeclaration { label: PhraseKey("number"), ..FactDeclaration::new(NUMBER) },
                FactDeclaration { label: PhraseKey("owner"), ..FactDeclaration::new(OWNER) },
                FactDeclaration { label: PhraseKey("kind"), value: CellValueType::Kind, ..FactDeclaration::new(KIND) },
            ],
            ..FactSheetDeclaration::new(SHEET)
        }],
        scenes: &[
            SceneDeclaration::Browser(BrowserSceneDeclaration { detail: Some(DetailPart { facts: SHEET, ..DetailPart::new(BESIDE) }), ..BrowserSceneDeclaration::new(SCENE) }),
            SceneDeclaration::FactSheet(FactSheetSceneDeclaration { detail: DetailPart { facts: SHEET, ..DetailPart::new(TO_READ) }, ..FactSheetSceneDeclaration::new(SCENE_TO_READ) }),
        ],
        ..SYNTHETIC_APP
    };

    /// What is being worked out, as far as the store has asked: each once, in order.
    type Asked = Rc<RefCell<Vec<(DocumentId, PartId)>>>;

    /// Knows of every document its number, and of some an owner.
    #[derive(Debug)]
    struct Knowing {
        inbox: StoreInbox,
        asked: Asked,
    }

    impl EffectExecutor for Knowing {
        fn execute(&mut self, effect: Effect, view: StoreView<'_>) {
            match effect {
                Effect::DeriveFacts(request) => {
                    let publication = &request.basis.publication;
                    let (document, revision) = (publication.document, publication.revision);
                    if !self.asked.borrow().contains(&(document, request.part)) {
                        self.asked.borrow_mut().push((document, request.part));
                    }
                    let is_called = |name: &str| matches!(view.location(document), Some(DocumentLocation::File(path)) if path.ends_with(name));
                    let owner = [("long.zip", LONG), ("wordy.zip", WORDY), ("endless.zip", &endless())].into_iter().find(|(name, _)| is_called(name)).map(|(_, owner)| (OWNER, StoredCellValue::Text(owner.to_owned())));
                    let values = [(NUMBER, StoredCellValue::Text(format!("{document:?}")))].into_iter().chain(owner).collect();
                    self.inbox.post(Message::FactsDerived { document, part: request.part, revision, values });
                }
                Effect::Derive(DerivationRequest::ForgetFacts { document, part }) => self.asked.borrow_mut().retain(|asked| *asked != (document, part)),
                other => each_is_where_it_says(&other).into_iter().for_each(|found| self.inbox.post(found)),
            }
        }
    }

    #[derive(Debug)]
    struct App {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
        asked: Asked,
    }

    /// Whose facts are asked for, in words. What it is of one thing, its name tells.
    #[derive(Debug)]
    struct TellingWhose;

    impl StoreFactSource for TellingWhose {
        fn facts(&self, _: FactSheetId, basis: &FactBasis, _: &AtomicBool) -> Vec<(FactId, StoredCellValue)> {
            let text = |text: String| (NUMBER, StoredCellValue::Text(text));
            match &basis.subject {
                FactSubject::Document => panic!("the panel is about what is selected"),
                FactSubject::Entries { summary, .. } => vec![text(format!("{} together", summary.rows))],
                FactSubject::Entry(entry) => {
                    let list = &basis.publication.browser;
                    let CellValue::Text(name) = list.cell(*entry, COLUMN_NAME) else { panic!("it has a name") };
                    let kind = match list.kind(*entry) {
                        Some(CellKind::Directory) => StoredCellKind::Directory,
                        _ => StoredCellKind::File { name: name.to_owned() },
                    };
                    vec![text(name.to_owned()), (KIND, StoredCellValue::Kind(kind))]
                }
            }
        }
    }

    /// Works everything out as an app's composition root has it done. Whoever tests lists the archive.
    #[derive(Debug)]
    struct Deriving {
        workers: DerivationWorkers,
        lists: Rc<RefCell<Vec<JobId>>>,
    }

    impl EffectExecutor for Deriving {
        fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
            match effect {
                Effect::Derive(request) => self.workers.submit(request),
                Effect::DeriveFacts(request) => self.workers.derive_facts(request),
                Effect::StartJob(request) => self.lists.borrow_mut().push(request.id),
                // It opens one archive, and nothing waits to be told where that is.
                Effect::CommandJob { .. } | Effect::FindPlaces { .. } => {}
            }
        }
    }

    /// A case, and what works the facts out for it.
    #[derive(Debug, Clone, Copy)]
    enum Case {
        /// [`Knowing`], for archives that have no rows.
        OfDocuments(fn(App) -> ExitCode),
        /// [`TellingWhose`], for one that is listed.
        OfRows(fn(App) -> ExitCode),
        /// As `OfDocuments`, with an owner of whom nothing is cut in the panel.
        WholeBelowItsLabel(fn(App) -> ExitCode),
    }
    use Case::{OfDocuments, OfRows, WholeBelowItsLabel};

    const CASES: &[(&str, Case)] = &[
        ("the panel is about the tab that is shown, and only that is worked out", OfDocuments(the_panel_follows_the_tab)),
        ("a panel that is hidden has nothing worked out, and is up to date when it is back", OfDocuments(a_hidden_panel_watches_nothing)),
        ("a window without a document has no panel, whatever somebody wants", OfDocuments(an_empty_window_has_no_panel)),
        ("a window to read is opened once, and goes with the tab that it is about", OfDocuments(a_window_to_read_goes_with_its_tab)),
        ("a window to read follows its tab to another window", OfDocuments(a_window_to_read_follows_its_tab)),
        ("a window to read that is closed has nothing worked out", OfDocuments(a_closed_window_watches_nothing)),
        ("each fact that has a value stands beside its own label, and the others have no row", OfDocuments(each_fact_has_its_label)),
        ("a long value is one line in the panel, cut in its middle, and all there in the window to read", OfDocuments(a_long_value_is_cut_in_the_panel_only)),
        ("a long value that may not be cut is whole below its label, as wide as the panel", WholeBelowItsLabel(a_value_below_its_label_is_whole)),
        ("the next window has the panel as somebody left it, and not as the last one ended", OfDocuments(the_next_window_has_the_panel_as_it_was_left)),
        ("the panel has the icon and the facts of what is selected, and counts several", OfRows(a_selection_is_what_the_panel_is_about)),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let (case, plan) = match case {
                OfDocuments(case) => (case, plan_with_facts()),
                WholeBelowItsLabel(case) => (case, plan_with_a_whole()),
                OfRows(case) => return within_its_budget(case, app_that_lists()),
            };
            let asked = Asked::default();
            let kept = Rc::clone(&asked);
            let (ui, app, store) = start_over(&DEFINITION, plan, RecordingApplication::default(), |inbox| Knowing { inbox: inbox.clone(), asked });
            within_its_budget(case, App { ui, app, store, asked: kept })
        })
    }

    fn within_its_budget(case: fn(App) -> ExitCode, app: App) -> ExitCode {
        let store = app.store.clone();
        let outcome = case(app);
        if outcome == ExitCode::SUCCESS { judged_by_its_budget(&store) } else { outcome }
    }

    /// With rows, and facts that are worked out from them. It has one archive open, and in `asked` the job that lists that.
    fn app_that_lists() -> App {
        let lists: Rc<RefCell<Vec<JobId>>> = Rc::default();
        let recorded = Rc::clone(&lists);
        let mut plan = plan_with_facts();
        plan.row_in_doubt = common::row_in_doubt();
        plan.windows.to_mut()[0].parts.to_mut().push(KdePartPlan { part: PartId("list"), realised_as: KdePartRealisation::TreeView(common::plan(KdeCollectionExtent::Tree)), because: BECAUSE });
        let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
        let (ui, app, store) = start_over(&OF_THE_SELECTION, plan, application, move |inbox| {
            let tuning = StoreTuning { listing_cadence: Duration::ZERO, ..Default::default() };
            let presentation = EntryPresentation::new([(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size), (COLUMN_MODIFIED, EntryFact::Modified), (COLUMN_RATIO, EntryFact::PackedRatio), (ColumnId("kind"), EntryFact::Kind)]);
            Deriving { workers: DerivationWorkers::new(&OF_THE_SELECTION, presentation, Arc::new(TellingWhose), inbox.clone(), &tuning), lists: recorded }
        });
        open_from_outside(ui, &store, &["/shore.zip"]);
        let batch = ["fern.txt", "moss.png", "reeds/"].into_iter().zip(0..).map(|(path, ordinal)| entry_record(ordinal, path)).collect();
        store.inbox().post(job_finds(lists.borrow()[0], batch));
        App { ui, app, store, asked: Asked::default() }
    }

    impl App {
        /// What stands in a widget of the facts: its labels, each with its tool tip.
        fn read<W: KdeQtClass + KdeUpcastsTo<qt::QWidget> + KdeUpcastsTo<qt::QObject>>(&self, widget: &KdeQtParented<W>) -> Vec<(String, String)> {
            let seen = what_is_seen_in(self.ui, widget).unwrap();
            seen.into_iter().filter_map(|seen| if let KdeSeen::Label { text, tool_tip, .. } = seen { Some((text, tool_tip)) } else { None }).collect()
        }

        /// How wide the last of them is.
        fn width_of_the_last<W: KdeQtClass + KdeUpcastsTo<qt::QWidget> + KdeUpcastsTo<qt::QObject>>(&self, widget: &KdeQtParented<W>) -> i32 {
            let seen = what_is_seen_in(self.ui, widget).unwrap();
            seen.iter().rev().find_map(|seen| if let KdeSeen::Label { width, .. } = seen { Some(*width) } else { None }).expect("there is a label")
        }

        fn open(&self, files: &[&str]) -> Vec<DocumentId> {
            open_from_outside(self.ui, &self.store, files);
            settle(self.ui);
            documents(&self.store)
        }

        fn choose(&self, window: usize, name: &str) {
            choose(self.ui, &self.app.windows_and_tabs()[window].widget, name);
            settle(self.ui);
            settle(self.ui);
        }

        /// The facts in the panel of this window.
        fn beside(&self, window: usize) -> Vec<(FactId, String)> {
            self.app.windows_and_tabs()[window].panel.as_ref().expect("the plan has one").shown.clone()
        }

        fn asked(&self) -> Vec<(DocumentId, PartId)> {
            let mut asked = self.asked.borrow().clone();
            asked.sort();
            asked
        }

        /// Something was dispatched that the store could make nothing of. That an `update` took long is none: that is judged at the end of the case, by
        /// more than one of them.
        fn mistakes(&self) -> Vec<String> {
            self.store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).map(ToString::to_string).collect())
        }

        fn close(&self, document: DocumentId) {
            self.store.dispatch(Intent::CloseRequested { documents: vec![document] });
            settle(self.ui);
        }
    }

    fn known(document: DocumentId) -> Vec<(FactId, String)> {
        vec![(NUMBER, format!("{document:?}"))]
    }

    fn the_panel_follows_the_tab(app: App) -> ExitCode {
        let [first, second] = app.open(&["/first.zip", "/second.zip"])[..] else { panic!("two files are open") };
        assert_eq!((app.beside(0), app.asked()), (known(second), vec![(second, BESIDE)]), "a fact without a value has no row");
        app.choose(0, "activate_next_tab");
        assert_eq!((app.beside(0), app.asked()), (known(first), vec![(first, BESIDE)]));
        app.close(first);
        assert_eq!((app.beside(0), app.asked().contains(&(second, BESIDE)), app.mistakes()), (known(second), true, vec![]));
        ExitCode::SUCCESS
    }

    fn a_hidden_panel_watches_nothing(app: App) -> ExitCode {
        let [first, second] = app.open(&["/first.zip", "/second.zip"])[..] else { panic!("two files are open") };
        let window = app.app.windows_and_tabs().remove(0);
        let panel = window.panel.unwrap().panel;
        let is_checked = || action(app.ui, &window.widget, "show_information_panel").is_checked(app.ui).unwrap();
        assert!(is_checked());
        app.choose(0, "show_information_panel");
        assert_eq!((panel.is_wanted_visible(app.ui).unwrap(), is_checked(), app.asked()), (false, false, vec![]));
        app.choose(0, "activate_next_tab");
        assert_eq!(app.asked(), []);
        app.choose(0, "show_information_panel");
        assert_eq!((is_checked(), app.beside(0), app.asked()), (true, known(first), vec![(first, BESIDE)]));
        assert_ne!(first, second);
        ExitCode::SUCCESS
    }

    fn an_empty_window_has_no_panel(app: App) -> ExitCode {
        settle(app.ui);
        let window = app.app.windows_and_tabs().remove(0);
        assert_eq!(window.current, None);
        let panel = window.panel.unwrap().panel;
        let command = action(app.ui, &window.widget, "show_information_panel");
        let now = || (panel.is_wanted_visible(app.ui).unwrap(), command.is_enabled(app.ui).unwrap(), command.is_checked(app.ui).unwrap());
        assert_eq!(now(), (false, false, false));
        let [only] = app.open(&["/first.zip"])[..] else { panic!("one file is open") };
        assert_eq!((app.app.windows_and_tabs().len(), now(), app.beside(0)), (1, (true, true, true), known(only)));
        ExitCode::SUCCESS
    }

    fn a_window_to_read_goes_with_its_tab(app: App) -> ExitCode {
        let [first, second] = app.open(&["/first.zip", "/second & more.zip"])[..] else { panic!("two files are open") };
        app.choose(0, "properties");
        app.choose(0, "properties");
        let open = app.app.facts();
        assert_eq!(open.iter().map(|open| (open.document, open.shown.clone())).collect::<Vec<_>>(), [(second, known(second))]);
        assert_eq!(open[0].dialog.window_title(app.ui).unwrap(), "About second & more.zip");
        assert_eq!(app.asked(), [(second, BESIDE), (second, TO_READ)]);

        // It is about its document and not about the tab that is shown.
        app.choose(0, "activate_next_tab");
        assert_eq!((app.app.facts()[0].shown.clone(), app.asked()), (known(second), vec![(first, BESIDE), (second, TO_READ)]));
        app.close(second);
        assert_eq!((app.app.facts().len(), app.mistakes()), (0, vec![]));
        assert!(open[0].dialog.window_title(app.ui).is_err(), "it is about nothing any more");
        ExitCode::SUCCESS
    }

    fn a_window_to_read_follows_its_tab(app: App) -> ExitCode {
        let [first, second] = app.open(&["/first.zip", "/second.zip"])[..] else { panic!("two files are open") };
        app.choose(0, "properties");
        app.choose(0, "detach_tab");
        assert_eq!(app.app.windows_and_tabs().iter().map(|window| window.documents.clone()).collect::<Vec<_>>(), [[first], [second]]);
        assert_eq!((app.beside(0), app.beside(1)), (known(first), known(second)));
        let watched = [(first, BESIDE), (second, BESIDE), (second, TO_READ)];
        assert_eq!(app.asked(), watched, "neither window has taken back what the other said");

        // The window that it was opened over goes, and it does not.
        app.close(first);
        assert_eq!(app.app.facts().iter().map(|open| (open.document, open.shown.clone())).collect::<Vec<_>>(), [(second, known(second))]);

        // And back again: that window closes with its last tab taken out of it.
        let third = *app.open(&["/third.zip"]).last().unwrap();
        app.choose(1, "merge_all_windows");
        assert_eq!(app.app.windows_and_tabs().len(), 1);
        assert_eq!(app.app.facts().iter().map(|open| (open.document, open.shown.clone())).collect::<Vec<_>>(), [(second, known(second))]);
        assert!(app.asked().contains(&(second, TO_READ)) && app.mistakes().is_empty() && third != second);
        ExitCode::SUCCESS
    }

    fn a_closed_window_watches_nothing(app: App) -> ExitCode {
        let [only] = app.open(&["/first.zip"])[..] else { panic!("one file is open") };
        app.choose(0, "properties");
        assert_eq!(app.asked(), [(only, BESIDE), (only, TO_READ)]);
        app.app.facts()[0].dialog.close(app.ui).unwrap();
        settle(app.ui);
        assert_eq!((app.app.facts().len(), app.asked(), app.mistakes()), (0, vec![(only, BESIDE)], vec![]));
        app.choose(0, "properties");
        assert_eq!(app.app.facts()[0].shown, known(only));
        // With both open, the window and the app go as always.
        app.close(only);
        assert_eq!((app.app.facts().len(), app.app.windows_and_tabs().len(), app.mistakes()), (0, 0, vec![]));
        ExitCode::SUCCESS
    }

    /// Read off the labels themselves: that the app has the right values in its books says nothing of where they stand.
    fn each_fact_has_its_label(app: App) -> ExitCode {
        let [first, second] = app.open(&["/first.zip", "/long.zip"])[..] else { panic!("two files are open") };
        let texts = |seen: Vec<(String, String)>| seen.into_iter().map(|(text, _)| text).collect::<Vec<_>>();
        let panel = || texts(app.read(&app.app.windows_and_tabs()[0].panel.as_ref().unwrap().panel));
        assert_eq!((&panel()[..3], panel().len()), (&["Number:".to_owned(), format!("{second:?}"), "Owner:".to_owned()][..], 4));
        app.choose(0, "properties");
        let window = || texts(app.read(&app.app.facts()[0].dialog));
        assert_eq!(window(), ["Number:", &format!("{second:?}"), "Owner:", LONG]);

        app.choose(0, "activate_next_tab");
        assert_eq!(panel(), ["Number:", &format!("{first:?}")], "a fact without a value has no row, nor an old one a value");
        assert_eq!(window()[3], LONG, "that one is about the other");
        assert_eq!(app.app.windows_and_tabs()[0].panel.as_ref().unwrap().icon, "application-zip");
        ExitCode::SUCCESS
    }

    fn a_long_value_is_cut_in_the_panel_only(app: App) -> ExitCode {
        app.open(&["/long.zip"]);
        app.choose(0, "properties");
        let panel = app.app.windows_and_tabs()[0].panel.as_ref().unwrap().panel.clone();
        let (cut, tool_tip) = app.read(&panel).pop().unwrap();
        let (begins, ends) = cut.split_once('…').expect("it does not fit");
        assert!(!begins.is_empty() && LONG.starts_with(begins) && !ends.is_empty() && LONG.ends_with(ends), "{cut}");
        assert_eq!(tool_tip, "<p style=\"white-space:pre-wrap\">".to_owned() + &LONG.replace('<', "&lt;").replace('>', "&gt;") + "</p>", "all of it, and never as markup");
        // It is cut anew when there is another width.
        app.app.windows()[0].resize(app.ui, 900, 300).unwrap();
        settle(app.ui);
        assert_eq!(app.read(&panel).pop().unwrap().1, tool_tip);
        assert_eq!(app.read(&app.app.facts()[0].dialog).pop().unwrap(), (LONG.to_owned(), String::new()));

        // The window is 300 wide in this plan, and the panel no wider than that.
        app.open(&["/wordy.zip"]);
        app.choose(1, "properties");
        let panel = app.app.windows_and_tabs()[1].panel.as_ref().unwrap().panel.clone();
        let window = app.app.facts().pop().unwrap().dialog;
        let read = |widget: &_| app.read(widget).pop().unwrap().0;
        assert_eq!(read(&window), WORDY);
        assert!((1..300).contains(&app.width_of_the_last(&window)), "its lines should break: it is {} wide", app.width_of_the_last(&window));
        assert!(app.read(&panel).pop().unwrap().0.contains('…') && app.width_of_the_last(&panel) < 300);
        ExitCode::SUCCESS
    }

    /// In a window as wide as the plan has it. The number beside its label has all the width that its own label leaves.
    fn a_value_below_its_label_is_whole(app: App) -> ExitCode {
        app.open(&["/long.zip", "/first.zip"]);
        let panel = app.app.windows_and_tabs()[0].panel.as_ref().unwrap().panel.clone();
        let seen = || what_is_seen_in(app.ui, &panel).unwrap();
        assert!(seen().iter().all(|seen| !matches!(seen, KdeSeen::TextInLines { .. })), "the other archive has no owner: {:?}", seen());

        app.choose(0, "activate_next_tab");
        let seen = seen();
        let at = seen.iter().position(|seen| matches!(seen, KdeSeen::TextInLines { .. })).expect("the owner is there");
        let [KdeSeen::Label { text: number, .. }, KdeSeen::Label { width: beside, .. }, KdeSeen::Label { text: label, width: over, .. }, KdeSeen::TextInLines { text, width }] = &seen[at - 3..=at] else { panic!("{seen:?}") };
        assert_eq!((&**number, &**label, &**text), ("Number:", "Owner:", LONG), "as it is, and never as markup");
        assert!(width == over && width > beside && *width < 300, "the label is {over} wide and the value {width}, and the one beside its label {beside}");

        // So long as no name on a disk can be, and the window would stand still for it.
        app.open(&["/endless.zip"]);
        let panel = app.app.windows_and_tabs()[1].panel.as_ref().unwrap().panel.clone();
        let text = what_is_seen_in(app.ui, &panel).unwrap().into_iter().find_map(|seen| if let KdeSeen::TextInLines { text, .. } = seen { Some(text) } else { None }).expect("the owner is there");
        assert_eq!(text, fit_for_a_tooltip(&endless()), "it has both of its ends");
        assert!(text.len() < 3_000);
        ExitCode::SUCCESS
    }

    /// It goes with the last archive, which is not to say that nobody wants it (0025 no. 45).
    fn the_next_window_has_the_panel_as_it_was_left(app: App) -> ExitCode {
        let is_there = || app.app.windows_and_tabs()[0].panel.as_ref().unwrap().panel.is_wanted_visible(app.ui).unwrap();
        let [first] = app.open(&["/first.zip"])[..] else { panic!("one file is open") };
        assert!(is_there());
        app.close(first);
        assert!(app.app.windows().is_empty());
        let [second] = app.open(&["/second.zip"])[..] else { panic!("one file is open") };
        assert!(is_there(), "nobody has put it away");

        app.choose(0, "show_information_panel");
        app.close(second);
        let [third] = app.open(&["/third.zip"])[..] else { panic!("one file is open") };
        assert!(!is_there(), "somebody has");
        app.choose(0, "show_information_panel");
        app.close(third);
        app.open(&["/fourth.zip"]);
        assert!(is_there());
        ExitCode::SUCCESS
    }

    fn a_selection_is_what_the_panel_is_about(app: App) -> ExitCode {
        let document = documents(&app.store)[0];
        let list = app.app.windows_and_tabs()[0].list.clone().expect("the plan has one");
        let until = |what: &str, icon: &str, reads: &[&str]| {
            let now = || {
                let panel = app.app.windows_and_tabs().remove(0).panel.unwrap();
                // Where one is cut, all of it is in the tool tip.
                let all_of = |(text, tool_tip): (String, String)| if tool_tip.is_empty() { text } else { tool_tip };
                (panel.icon, app.read(&panel.panel).into_iter().map(all_of).collect::<Vec<_>>())
            };
            let began = Instant::now();
            while now() != (icon.to_owned(), reads.iter().map(ToString::to_string).collect()) {
                assert!(began.elapsed() < Duration::from_secs(20), "never came: {what}; it is {:?}", now());
                std::thread::sleep(Duration::from_millis(2));
                settle(app.ui);
            }
        };
        let select = |name: &str, too: bool| {
            let snapshot = app.store.with(|store| store.view().shared_snapshot(document, COLLECTION)).unwrap();
            let entry = (0..snapshot.child_count(None)).map(|row| snapshot.child_at(None, SnapshotRow::new(row))).find(|entry| snapshot.cell(*entry, COLUMN_NAME) == CellValue::Text(name));
            list.view().select_row(app.ui, list.model(), KdeCollectionAdapter::row_of(entry.expect("it is listed")), too).unwrap();
            settle(app.ui);
        };
        until("nothing", "application-zip", &[]);
        let began = Instant::now();
        while app.store.with(|store| store.view().shared_snapshot(document, COLLECTION)).is_none_or(|snapshot| snapshot.child_count(None) < 3) {
            assert!(began.elapsed() < Duration::from_secs(20), "the rows never came");
            std::thread::sleep(Duration::from_millis(2));
            settle(app.ui);
        }
        select("fern.txt", false);
        until("a text's", "text-plain", &["Number:", "fern.txt", "Kind:", "Plain text document"]);
        select("moss.png", false);
        until("a picture's", "image-png", &["Number:", "moss.png", "Kind:", "PNG image"]);
        select("fern.txt", true);
        until("both", "dialog-information", &["2 of them", "Number:", "2 together"]);
        select("reeds", true);
        until("all", "dialog-information", &["3 of them", "Number:", "3 together"]);
        list.view().select_only_rows(app.ui, list.model(), &[]).unwrap();
        settle(app.ui);
        until("nothing again", "application-zip", &[]);
        ExitCode::SUCCESS
    }

    fn plan_with_a_whole() -> KdePlan {
        let mut plan = plan_with_facts();
        let KdePartRealisation::InfoPanel { facts, .. } = &mut plan.windows.to_mut()[0].parts.to_mut()[0].realised_as else { panic!("it is the first part") };
        let owner = facts.to_mut().iter_mut().find(|fact| fact.fact == OWNER).unwrap();
        (owner.value, owner.place) = (Some(KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight: 12, without_its_middle_if_longer_than_a_tool_tip: true }), KdeFactValuePlace::BelowItsLabel);
        plan
    }

    fn plan_with_facts() -> KdePlan {
        // The owner stands for a name: in the panel it has one line.
        let facts = |owner| -> Cow<'static, [KdeFactPlan]> {
            let fact = |fact, label, value| KdeFactPlan { fact, label: PlanLabel::platform(label), value, place: KdeFactValuePlace::BesideItsLabel };
            vec![fact(NUMBER, "Number", None), fact(OWNER, "Owner", owner), fact(KIND, "Kind", None)].into()
        };
        let part = |part, realised_as| KdePartPlan { part, realised_as, because: BECAUSE };
        let ours = |name: &'static str, effect| KdeCatalogActionPlan {
            name: KdeActionName(name.into()),
            made_by: KdeCatalogActionMaker::Custom(KdeCatalogCustomAction {
                label: PlanLabel::platform(name),
                icon: None,
                keys_of: None,
                default_shortcuts: Cow::Borrowed(&[]),
            }),
            effect,
            category: None,
            because: BECAUSE,
        };
        let mut plan = plan(KdeActionEffect::CloseWindow);
        if let KdeWindowFrame::XmlGuiWindow(gui) = &mut plan.windows.to_mut()[0].frame {
            // Or KDE keeps nothing of a window, nor what is noted beside it.
            gui.setup_gui.save = true;
        }
        plan.actions.to_mut().push(KdeActionPlan {
            action: PROPERTIES,
            name: KdeActionName("properties".into()),
            made_by: KdeActionMaker::Custom(KdeCustomAction { label: PlanLabel::platform("Properties"), icon: None, default_shortcuts: Cow::Borrowed(&[]), without_a_selection: None, tool_bar_menu: None }),
            effect: KdeActionEffect::ShowWindow(SCENE_TO_READ),
            description: None,
            because: BECAUSE,
        });
        plan.catalog_actions = vec![
            ours("show_information_panel", KdeActionEffect::ToggleInfoPanel),
            ours("detach_tab", KdeActionEffect::DetachTab),
            ours("merge_all_windows", KdeActionEffect::MergeAllWindows),
            ours("activate_next_tab", KdeActionEffect::ShowNextTab),
        ]
        .into();
        let windows = plan.windows.to_mut();
        windows[0].housing = Some(KdeWindowHousingPlan {
            housing: KdeHousing::Tabs(KdeTabsPlan {
                placement: DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow },
                detach: KdeActionName("detach_tab".into()),
                merge_all: KdeActionName("merge_all_windows".into()),
                tab_menu: Cow::Borrowed(&[]),
                names: TAB_NAMES,
                before_closing_several: KdeBeforeClosingSeveral::Proceed,
            }),
            because: BECAUSE,
        });
        windows[0].parts = vec![part(
            BESIDE,
            KdePartRealisation::InfoPanel {
                title: PlanLabel::platform("Known"),
                shown_at_first: true,
                characters_at_first: 25,
                icon_size: 48,
                several_selected: Some(PlanLabel::platform("{count} of them")),
                icon_of_several: KdeIconName("dialog-information".into()),
                values: KdeFactValueLines::AsManyAsItTakes,
                facts: facts(Some(KdeFactValueLines::OneLineCutInItsMiddle)),
            },
        )]
        .into();
        windows.push(KdeWindowPlan {
            scene: SCENE_TO_READ,
            frame: KdeWindowFrame::Dialog { title: PlanLabel::platform("About {document}") },
            default_width: 300,
            default_height: 300,
            parts: vec![part(TO_READ, KdePartRealisation::FormRows { values: KdeFactValueLines::AsManyAsItTakes, facts: facts(None) })].into(),
            housing: None,
            because: BECAUSE,
        });
        plan
    }
}
