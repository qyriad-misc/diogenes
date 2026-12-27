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

    use diogenes_kde_toolkit::{KdeActionMethods, KdeUiThread, KdeWidgetMethods};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeBeforeClosingSeveral, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction, KdeCustomAction, KdeFactPlan, KdeHousing,
        KdeIconName, KdePanelHost, KdePartPlan, KdePartRealisation, KdePlan, KdeTabsPlan, KdeWindowFrame, KdeWindowHousingPlan, KdeWindowPlan,
    };
    use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, PlanLabel};
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_store::testing::{RecordingApplication, SYNTHETIC_APP};
    use diogenes_store::{DerivationRequest, DocumentId, Effect, EffectExecutor, Intent, Message, StoreHandle, StoreInbox, StoreView, StoredCellValue};
    use diogenes_ui_model::{
        ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, DetailPart, FactDeclaration,
        FactId, FactSheetDeclaration, FactSheetId, FactSheetSceneDeclaration, PartId, PhraseKey, SceneDeclaration, SceneId,
    };

    use crate::app::{BECAUSE, QUIT, SCENE, action, choose, documents, open_from_outside, plan, settle, start_over};

    const PROPERTIES: ActionId = ActionId("properties");
    const SCENE_TO_READ: SceneId = SceneId("to-read");
    const BESIDE: PartId = PartId("beside");
    const TO_READ: PartId = PartId("to-read-facts");
    const SHEET: FactSheetId = FactSheetId("known");
    const NUMBER: FactId = FactId("number");
    /// Which nothing here ever has a value for.
    const OWNER: FactId = FactId("owner");

    static DEFINITION: AppDefinition = AppDefinition {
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

    /// Knows of every document its number.
    #[derive(Debug)]
    struct Knowing {
        inbox: StoreInbox,
        asked: Asked,
    }

    impl EffectExecutor for Knowing {
        fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
            match effect {
                Effect::DeriveFacts(request) => {
                    let publication = &request.basis.publication;
                    let (document, revision) = (publication.document, publication.revision);
                    if !self.asked.borrow().contains(&(document, request.part)) {
                        self.asked.borrow_mut().push((document, request.part));
                    }
                    self.inbox.post(Message::FactsDerived { document, part: request.part, revision, values: vec![(NUMBER, StoredCellValue::Text(format!("{document:?}")))] });
                }
                Effect::Derive(DerivationRequest::ForgetFacts { document, part }) => self.asked.borrow_mut().retain(|asked| *asked != (document, part)),
                _ => {}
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

    type Case = fn(App) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("the panel is about the tab that is shown, and only that is worked out", the_panel_follows_the_tab),
        ("a panel that is hidden has nothing worked out, and is up to date when it is back", a_hidden_panel_watches_nothing),
        ("a window without a document has no panel, whatever somebody wants", an_empty_window_has_no_panel),
        ("a window to read is opened once, and goes with the tab that it is about", a_window_to_read_goes_with_its_tab),
        ("a window to read follows its tab to another window", a_window_to_read_follows_its_tab),
        ("a window to read that is closed has nothing worked out", a_closed_window_watches_nothing),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let asked = Asked::default();
            let kept = Rc::clone(&asked);
            let (ui, app, store) = start_over(&DEFINITION, plan_with_facts(), RecordingApplication::default(), |inbox| Knowing { inbox: inbox.clone(), asked });
            case(App { ui, app, store, asked: kept })
        })
    }

    impl App {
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

        /// Something was dispatched that the store could make nothing of.
        fn mistakes(&self) -> usize {
            self.store.with(|store| store.diagnostics().count())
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
        assert_eq!((app.beside(0), app.asked().contains(&(second, BESIDE)), app.mistakes()), (known(second), true, 0));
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
        assert_eq!((app.app.facts().len(), app.mistakes()), (0, 0));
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
        assert!(app.asked().contains(&(second, TO_READ)) && app.mistakes() == 0 && third != second);
        ExitCode::SUCCESS
    }

    fn a_closed_window_watches_nothing(app: App) -> ExitCode {
        let [only] = app.open(&["/first.zip"])[..] else { panic!("one file is open") };
        app.choose(0, "properties");
        assert_eq!(app.asked(), [(only, BESIDE), (only, TO_READ)]);
        app.app.facts()[0].dialog.close(app.ui).unwrap();
        settle(app.ui);
        assert_eq!((app.app.facts().len(), app.asked(), app.mistakes()), (0, vec![(only, BESIDE)], 0));
        app.choose(0, "properties");
        assert_eq!(app.app.facts()[0].shown, known(only));
        // With both open, the window and the app go as always.
        app.close(only);
        assert_eq!((app.app.facts().len(), app.app.windows_and_tabs().len(), app.mistakes()), (0, 0, 0));
        ExitCode::SUCCESS
    }

    fn plan_with_facts() -> KdePlan {
        let facts = || -> Cow<'static, [KdeFactPlan]> { [(NUMBER, "Number"), (OWNER, "Owner")].map(|(fact, label)| KdeFactPlan { fact, label: PlanLabel::platform(label) }).to_vec().into() };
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
            because: BECAUSE,
        };
        let mut plan = plan(KdeActionEffect::CloseWindow);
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
                before_closing_several: KdeBeforeClosingSeveral::Proceed,
            }),
            because: BECAUSE,
        });
        windows[0].parts = vec![part(
            BESIDE,
            KdePartRealisation::InfoPanel {
                host: KdePanelHost::DockWidget,
                title: PlanLabel::platform("Known"),
                shown_at_first: true,
                width_at_first: 200,
                icon_size: 48,
                several_selected: PlanLabel::platform("{count} of them"),
                icon_of_several: KdeIconName("dialog-information".into()),
                facts: facts(),
            },
        )]
        .into();
        windows.push(KdeWindowPlan {
            scene: SCENE_TO_READ,
            frame: KdeWindowFrame::Dialog { title: PlanLabel::platform("About {document}") },
            default_width: 300,
            default_height: 300,
            parts: vec![part(TO_READ, KdePartRealisation::FormRows { facts: facts() })].into(),
            housing: None,
            because: BECAUSE,
        });
        plan
    }
}
