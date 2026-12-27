//! What was not done, told to whoever asked for it (0030 item 4), on the real Qt:
//! `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as `collection.rs`. What a box
//! says is tested beside the code; here is where it is, how long, and what it keeps.

#[cfg(target_os = "linux")]
#[path = "common/app.rs"]
mod app;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::borrow::Cow;
    use std::cell::Cell;
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::time::Duration;

    use diogenes_kde_toolkit::{KdeApplication, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionName, KdeBeforeClosingSeveral, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction, KdeHousing, KdePlan, KdeTabsPlan, KdeWindowHousingPlan,
    };
    use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, PlanLabel};
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_store::testing::{OPERATION_OPEN, OPERATION_RENAME, PARAM_NAME, RecordingExecutor, SYNTHETIC_APP};
    use diogenes_store::{
        ComputedParamRequest, DocumentId, DocumentLocation, Intent, NoticeAnswer, ObservableWriter, OpenedDocument, OperationCall, OperationItemOutcome, OperationItemStep, OperationOutcome,
        OperationRefusal, OperationRefusalReason, OperationSubject, ParamValue, RequestOrigin, StoreApplication, StoreHandle, StoreNotice, StoreUpdateScope, StoreView,
    };
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, OperationId, SceneDeclaration};

    use crate::app::{BECAUSE, QUIT, SCENE, TAB_NAMES, choose, documents, open_from_outside, plan, settle, start_with};

    static DEFINITION: AppDefinition = AppDefinition {
        component: "refusals",
        identity: AppIdentityDeclaration::new("org.example.Refusals"),
        actions: &[ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) }],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    #[derive(Debug, Clone, Copy)]
    struct Case {
        /// What the plan has Quit do.
        quit: KdeActionEffect,
        run: fn(Rig) -> ExitCode,
    }

    const fn case(run: fn(Rig) -> ExitCode) -> Case {
        Case { quit: KdeActionEffect::CloseWindow, run }
    }

    const CASES: &[(&str, Case)] = &[
        ("it is over the window of the gesture, and stays there when its tab goes", case(it_stays_over_the_window_of_the_gesture)),
        ("a window that becomes tabs of another waits until it has been read", case(a_window_is_not_merged_away_under_it)),
        ("without a window it is by itself, opens none, and keeps the app until it has been read", case(it_keeps_the_app_until_it_has_been_read)),
        ("it is over no window that happens to be open", case(it_is_over_no_window_that_happens_to_be_open)),
        ("forty things that were not done are one box", case(forty_are_one_box)),
        ("a script and a restored window are told nothing on the screen", case(nobody_who_made_no_gesture_is_told)),
        ("an app that is told to quit does not wait for it", Case { quit: KdeActionEffect::Quit, ..case(a_quit_does_not_wait_for_it) }),
    ];

    #[derive(Debug)]
    struct Rig {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
    }

    /// An app that renames nothing, and opens every file but one whose name begins with "no".
    #[derive(Debug, Default)]
    struct Tide {
        /// How often it was asked to do something.
        asked: usize,
    }

    impl StoreApplication for Tide {
        fn perform(&mut self, call: OperationCall<'_>, _scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
            self.asked += 1;
            OperationOutcome::Refused(refusal(call.operation))
        }

        fn compute_param(&self, request: ComputedParamRequest<'_>, _view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
            Err(refusal(request.operation))
        }

        fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
            self.asked += 1;
            let StoreNotice::OpenResolved { location: DocumentLocation::File(path), resolution, .. } = notice else { return NoticeAnswer::Nothing };
            let is_opened = !path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("no"));
            NoticeAnswer::Item(match resolution.document {
                document if is_opened => OperationItemOutcome { document, step: OperationItemStep::Done },
                document => {
                    document.id().into_iter().for_each(|document| scope.close_document(document));
                    OperationItemOutcome { document: OpenedDocument::NotOpen, step: OperationItemStep::Refused(refusal(OPERATION_OPEN)) }
                }
            })
        }

        fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
            Default::default()
        }

        fn derive_observables(&self, _out: &mut ObservableWriter<'_>) {}
    }

    fn refusal(operation: OperationId) -> OperationRefusal {
        OperationRefusal { operation, reason: OperationRefusalReason::NotNow, message: "The tide is in. Wait for it to go.".to_owned() }
    }

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |Case { quit, run }| {
            let (ui, app, store) = start_with(&DEFINITION, plan_with_tabs(quit), Tide::default(), RecordingExecutor::default());
            run(Rig { ui, app, store })
        })
    }

    const WHILE: Duration = Duration::from_millis(700);

    impl Rig {
        fn rename(&self, document: DocumentId) {
            let arguments = vec![(PARAM_NAME, ParamValue::Text("b".to_owned()))];
            self.store.dispatch(Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Document(document), arguments, origin: RequestOrigin::DragAndDrop });
            settle(self.ui);
        }

        fn open(&self, origin: RequestOrigin) {
            self.store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/shore/no.zip".into())], origin, beside: None });
            settle(self.ui);
        }

        fn asked(&self) -> usize {
            self.store.with(|store| store.application::<Tide>().expect("it was given one").asked)
        }
    }

    fn it_stays_over_the_window_of_the_gesture(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip", "/shore/second.zip"]);
        let [_, second] = documents(&rig.store)[..] else { panic!("two files are open") };
        let window = rig.app.windows().remove(0);
        rig.rename(second);
        let [(told, Some(over))] = &rig.app.refusals()[..] else { panic!("it is told over the window: {:?}", rig.app.refusals()) };
        assert!(over.is_same_object(&window) && told.is_wanted_visible(rig.ui).unwrap());
        assert!(rig.app.questions().is_empty(), "it asks nothing");

        // By a shortcut of the app's own, say. A click cannot get there.
        choose(rig.ui, &window, "detach_tab");
        let [old, detached] = &rig.app.windows_and_tabs()[..] else { panic!("the tab has a window of its own") };
        assert_eq!((detached.documents.as_slice(), old.widget.is_same_object(&window)), (&[second][..], true));
        assert!(matches!(&rig.app.refusals()[..], [(still, Some(over))] if still.is_same_object(told) && over.is_same_object(&window)), "it was told in that window, and is no part of the tab");
        assert!(told.is_wanted_visible(rig.ui).unwrap());

        let asked = rig.asked();
        told.close(rig.ui).unwrap();
        settle(rig.ui);
        assert!(rig.app.refusals().is_empty());
        assert_eq!((rig.asked(), rig.app.windows().len()), (asked, 2), "reading it does nothing");
        ExitCode::SUCCESS
    }

    fn a_window_is_not_merged_away_under_it(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip"]);
        open_from_outside(rig.ui, &rig.store, &["/shore/second.zip"]);
        let [first, _] = documents(&rig.store)[..] else { panic!("two files are open") };
        rig.rename(first);
        let [with_it, other] = &rig.app.windows()[..] else { panic!("each has a window") };
        choose(rig.ui, other, "merge_all_windows");
        assert_eq!(rig.app.windows().len(), 2, "nobody has read what is over the one");
        let [(told, Some(over))] = &rig.app.refusals()[..] else { panic!("it is still there") };
        assert!(over.is_same_object(with_it));

        told.close(rig.ui).unwrap();
        settle(rig.ui);
        choose(rig.ui, other, "merge_all_windows");
        settle(rig.ui);
        assert_eq!(rig.app.windows().len(), 1);
        ExitCode::SUCCESS
    }

    fn it_keeps_the_app_until_it_has_been_read(rig: Rig) -> ExitCode {
        rig.open(RequestOrigin::FileManager);
        assert!(rig.app.windows().is_empty(), "no empty window beside it");
        let [(told, None)] = &rig.app.refusals()[..] else { panic!("it is told by itself: {:?}", rig.app.refusals()) };
        assert!(told.is_wanted_visible(rig.ui).unwrap());

        let told = told.clone();
        let is_read = Rc::new(Cell::new(false));
        let noted = Rc::clone(&is_read);
        KdeApplication::run_after(rig.ui, WHILE, move |ui| {
            noted.set(true);
            told.close(ui).unwrap();
        });
        let status = rig.app.run();
        assert!(is_read.get(), "the app ended before anybody had read it");
        status
    }

    fn it_is_over_no_window_that_happens_to_be_open(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip", "/shore/second.zip"]);
        rig.open(RequestOrigin::FileManager);
        assert!(matches!(rig.app.refusals()[..], [(_, None)]), "the gesture was made in none of ours");

        // Made in one that has closed by now.
        let gone = documents(&rig.store)[0];
        rig.store.dispatch(Intent::CloseRequested { documents: vec![gone] });
        rig.rename(gone);
        assert!(matches!(rig.app.refusals()[..], [(_, None), (_, None)]), "{:?}", rig.app.refusals());
        assert_eq!(rig.app.windows().len(), 1);
        ExitCode::SUCCESS
    }

    fn forty_are_one_box(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip", "/shore/second.zip"]);
        let files: Vec<_> = (0..40).map(|at| format!("/shore/no {at}.zip")).collect();
        open_from_outside(rig.ui, &rig.store, &files.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(rig.app.refusals().len(), 1);
        // And another gesture is another.
        rig.open(RequestOrigin::Clipboard);
        assert_eq!(rig.app.refusals().len(), 2);
        ExitCode::SUCCESS
    }

    fn nobody_who_made_no_gesture_is_told(rig: Rig) -> ExitCode {
        for origin in [RequestOrigin::Automation, RequestOrigin::Restoration] {
            rig.open(origin);
            assert!(rig.app.refusals().is_empty(), "{origin:?}");
        }
        // It was started with nothing that a person is told of, and so with its window.
        assert_eq!(rig.app.windows().len(), 1);
        ExitCode::SUCCESS
    }

    fn a_quit_does_not_wait_for_it(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip", "/shore/second.zip"]);
        rig.rename(documents(&rig.store)[0]);
        rig.open(RequestOrigin::FileManager);
        assert!(matches!(rig.app.refusals()[..], [(_, Some(_)), (_, None)]));
        // `quit` on the session bus: all of its windows are closed, and no `Intent::QuitRequested` comes of it.
        let Rig { ui, app, store: _ } = rig;
        KdeUiThreadWaker::new(ui, KdeApplication::ask_to_quit_as_from_outside).wake();
        // `run` in `common/app.rs` kills what does not end.
        app.run()
    }

    fn plan_with_tabs(quit: KdeActionEffect) -> KdePlan {
        let mut plan = plan(quit);
        let command = |name, effect| KdeCatalogActionPlan {
            name: KdeActionName(Cow::Borrowed(name)),
            made_by: KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label: PlanLabel::platform(name), icon: None, keys_of: None, default_shortcuts: Cow::Borrowed(&[]) }),
            effect,
            category: None,
            because: BECAUSE,
        };
        plan.catalog_actions = Cow::Owned(vec![command("detach_tab", KdeActionEffect::DetachTab), command("merge_all_windows", KdeActionEffect::MergeAllWindows)]);
        plan.windows.to_mut()[0].housing = Some(KdeWindowHousingPlan {
            housing: KdeHousing::Tabs(KdeTabsPlan {
                placement: DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow },
                detach: KdeActionName(Cow::Borrowed("detach_tab")),
                merge_all: KdeActionName(Cow::Borrowed("merge_all_windows")),
                tab_menu: Cow::Borrowed(&[]),
                names: TAB_NAMES,
                before_closing_several: KdeBeforeClosingSeveral::Proceed,
            }),
            because: BECAUSE,
        });
        plan
    }
}
