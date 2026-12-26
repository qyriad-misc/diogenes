//! What closing one of two windows does, by Quit and by the window's own button, on the real
//! Qt: `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as `collection.rs`.
//!
//! An app ends once in a process, so each case is one: this program starts itself for each.

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::borrow::Cow;
    use std::process::{Command, ExitCode, Stdio};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{
        KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeQtParented, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, KdeXmlGuiWindowMethods, qt,
    };
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeAutomationPlan, KdeEmptyStartPlan, KdeEntryFailedPlan, KdeHamburgerMenuPlan, KdeJobEndingsPlan, KdeJobPasswordPlan,
        KdeJobQuestionCancel, KdeJobQuestionsPlan, KdeNameTakenPlan, KdePlan, KdeSetupGuiOptions, KdeStandardAction, KdeWindowFrame, KdeWindowPlan, KdeXmlGuiPlan,
    };
    use diogenes_plan::{Because, PlanDigest, PlanLabel, PlanMessage, PlanMessageText};
    use diogenes_realise_kde::{KdeRealisedApp, realise_kde, start_kde};
    use diogenes_store::testing::{RecordedApplicationCall, RecordingApplication, RecordingExecutor, SYNTHETIC_APP};
    use diogenes_store::{
        AppState, DocumentId, DocumentLocation, Intent, RequestOrigin, Store, StoreDiagnostic, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
    };
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, Platform, SceneDeclaration, SceneId};

    const CASE: &str = "DIOGENES_CLOSING_CASE";
    const QUIT: ActionId = ActionId("quit");
    const SCENE: SceneId = SceneId("browser");
    const BECAUSE: Because = Because::Authored { reason: "a test has no definition a plan could be resolved from" };

    static DEFINITION: AppDefinition = AppDefinition {
        component: "closing",
        identity: AppIdentityDeclaration::new("org.example.Closing"),
        // Without the role that would say so: hints are not for a realiser, nor for its tests.
        actions: &[ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) }],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    /// How the first of the two windows is closed.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Closing {
        /// Quit, with the effect that KDE's rules give it.
        ByQuit,
        /// By Quit, and from its title bar before the app has got round to that.
        ByQuitAndItsButton,
        /// As from its title bar.
        ByItsButton,
        /// Quit, in a plan that has it end the app.
        WithTheWholeApp,
    }

    const CASES: &[(&str, Closing)] = &[
        ("Quit closes the window it was invoked in, and the last one ends the app", Closing::ByQuit),
        ("Quit in a window that has closed meanwhile closes no other", Closing::ByQuitAndItsButton),
        ("the window's own button does what Quit does", Closing::ByItsButton),
        ("Quit ends every window where the plan says so", Closing::WithTheWholeApp),
    ];

    pub fn run() -> ExitCode {
        if let Ok(asked) = std::env::var(CASE) {
            let (_, closing) = CASES.iter().find(|(name, _)| *name == asked).expect("this program names its own cases");
            return close(*closing);
        }

        // KDE remembers the size of a window. Not in the files of whoever runs this.
        let config = std::env::temp_dir().join(format!("diogenes-closing-{}", std::process::id()));
        std::fs::create_dir_all(&config).expect("there is room for a test's files");
        let mut all_passed = true;
        for (name, _) in CASES {
            let outcome = run_in_its_own_process(name, &config);
            println!("{}  {name}", if outcome.is_ok() { "ok" } else { "FAILED" });
            if let Err(problem) = outcome {
                println!("    {problem}");
                all_passed = false;
            }
        }
        std::fs::remove_dir_all(&config).expect("the directory is this test's own");
        if all_passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    }

    fn run_in_its_own_process(name: &str, config: &std::path::Path) -> Result<(), String> {
        const DEADLINE: Duration = Duration::from_secs(60);
        let mut command = Command::new(std::env::current_exe().map_err(|problem| problem.to_string())?);
        command.env(CASE, name).env("XDG_CONFIG_HOME", config).stdin(Stdio::null());
        if std::env::var_os("QT_QPA_PLATFORM").is_none() {
            command.env("QT_QPA_PLATFORM", "offscreen");
        }
        let mut app = command.spawn().map_err(|problem| problem.to_string())?;
        let started = Instant::now();
        loop {
            match app.try_wait().map_err(|problem| problem.to_string())? {
                Some(status) if status.success() => return Ok(()),
                Some(status) => return Err(format!("the app ended with {status}")),
                None if started.elapsed() > DEADLINE => {
                    app.kill().and_then(|()| app.wait()).map_err(|problem| problem.to_string())?;
                    return Err(format!("the app still ran after {DEADLINE:?}"));
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    fn close(closing: Closing) -> ExitCode {
        let application = start_kde(&DEFINITION, std::env::args_os().take(1)).expect("the application starts");
        let state = AppState { store: StoreState::new(&DEFINITION, Platform::Kde, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), StoreInbox::new(Arc::new(application.waker())), StoreTuning::default()));
        let effect = if closing == Closing::WithTheWholeApp { KdeActionEffect::Quit } else { KdeActionEffect::CloseWindow };
        let app = realise_kde(Box::leak(Box::new(plan(effect))), &DEFINITION, store.clone(), application, &PlanDigest(Cow::Borrowed("none")));
        // There is a thread to prove: this one, with an application.
        let ui = KdeUiThread::current().expect("this is the thread the application was made on");

        let files = ["/first.zip", "/second.zip"].map(|path| DocumentLocation::File(path.into()));
        store.dispatch(Intent::OpenRequested { locations: files.to_vec(), origin: RequestOrigin::FileManager, beside: None });
        settle(ui);
        let [first, second] = documents(&store)[..] else { panic!("both files are open") };
        let [window, other] = &app.windows()[..] else { panic!("each has a window") };

        match closing {
            Closing::ByItsButton => assert!(window.close(ui).expect("it is open")),
            Closing::ByQuitAndItsButton => {
                choose_quit(ui, window);
                assert!(window.close(ui).expect("it is open"));
            }
            Closing::ByQuit | Closing::WithTheWholeApp => choose_quit(ui, window),
        }
        settle(ui);

        if closing == Closing::WithTheWholeApp {
            assert_eq!((documents(&store), app.windows().len()), (Vec::new(), 0));
            // The loop it asked to end had not begun.
            KdeUiThreadWaker::new(ui, KdeApplication::quit).wake();
            return app.run();
        }

        // However it was closed, the store has heard the same.
        assert_eq!(closed(&store), [first]);
        assert_eq!(documents(&store), [second]);
        let left = the_only_window(&app);
        assert!(left.is_wanted_visible(ui).expect("it is open") && !window.is_wanted_visible(ui).unwrap_or(false));
        assert!(other.is_wanted_visible(ui).expect("it is open"));
        let said = store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).map(ToString::to_string).collect::<Vec<_>>());
        assert!(said.is_empty(), "{said:?}");

        // And the last one, from inside the event loop, which has to end by that alone.
        KdeUiThreadWaker::new(ui, move |ui| match closing {
            Closing::ByItsButton => assert!(left.close(ui).expect("it is open")),
            _ => choose_quit(ui, &left),
        })
        .wake();
        let status = app.run();
        assert_eq!(closed(&store), [first, second]);
        status
    }

    /// What a turn dispatches is the next turn's, and its event the next round's.
    fn settle(ui: KdeUiThread) {
        for _ in 0..4 {
            KdeApplication::process_events(ui);
        }
    }

    fn choose_quit(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>) {
        let actions = window.action_collection(ui).expect("the window is open");
        actions.action(ui, "file_quit").expect("the window is open").expect("the plan has it").trigger(ui).expect("it was there just now");
    }

    fn the_only_window(app: &KdeRealisedApp) -> KdeQtParented<qt::KXmlGuiWindow> {
        let mut windows = app.windows();
        assert_eq!(windows.len(), 1);
        windows.remove(0)
    }

    fn documents(store: &StoreHandle) -> Vec<DocumentId> {
        store.with(|store| store.view().documents().collect())
    }

    /// The documents that the app was told are closing.
    fn closed(store: &StoreHandle) -> Vec<DocumentId> {
        let calls = store.with(|store| store.application::<RecordingApplication>().expect("it was given one").calls.to_vec());
        let closing = calls.into_iter().filter_map(|call| match call {
            RecordedApplicationCall::DocumentClosing { document } => Some(document),
            _ => None,
        });
        closing.collect()
    }

    fn plan(quit: KdeActionEffect) -> KdePlan {
        // There is no job here, and nothing of this is ever said.
        let nothing = || PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("") }, shows_final_full_stop: true };
        let cancel = KdeJobQuestionCancel::Dismiss;
        KdePlan {
            actions: Cow::Owned(vec![KdeActionPlan {
                action: QUIT,
                name: KdeActionName(Cow::Borrowed("file_quit")),
                made_by: KdeActionMaker::KStandardAction(KdeStandardAction::Quit),
                effect: quit,
                description: Some(PlanLabel::platform("Close this window")),
                because: BECAUSE,
            }]),
            catalog_actions: Cow::Borrowed(&[]),
            windows: Cow::Owned(vec![KdeWindowPlan {
                scene: SCENE,
                frame: KdeWindowFrame::XmlGuiWindow(KdeXmlGuiPlan {
                    xml_file: Cow::Borrowed("closingui.rc"),
                    setup_gui: KdeSetupGuiOptions { tool_bar: false, keys: false, status_bar: false, save: false, create: true },
                    menu_bar_initially_visible: true,
                    hamburger_menu: KdeHamburgerMenuPlan { items: Cow::Borrowed(&[]), because: BECAUSE },
                    menu_bar: Cow::Borrowed(&[]),
                    tool_bars: Cow::Borrowed(&[]),
                    because: BECAUSE,
                }),
                default_width: 400,
                default_height: 300,
                parts: Cow::Borrowed(&[]),
                housing: None,
                because: BECAUSE,
            }]),
            empty_start: KdeEmptyStartPlan { window: SCENE, because: BECAUSE },
            gathering: Cow::Borrowed(&[]),
            consequences: Cow::Borrowed(&[]),
            questions: Cow::Borrowed(&[]),
            jobs: Cow::Borrowed(&[]),
            job_questions: KdeJobQuestionsPlan {
                name_taken: KdeNameTakenPlan { title: PlanLabel::platform(""), cancel, because: BECAUSE },
                password: KdeJobPasswordPlan { prompt_for_entry: nothing(), prompt_for_archive: nothing(), after_a_wrong_one: nothing(), cancel, because: BECAUSE },
                entry_failed: KdeEntryFailedPlan { cancel, because: BECAUSE },
                while_unanswered: PlanLabel::platform(""),
            },
            job_endings: KdeJobEndingsPlan { left_out: nothing(), because: BECAUSE },
            quit_with_jobs: None,
            automation: KdeAutomationPlan {
                interface: Cow::Borrowed("org.example.Closing"),
                object_path: Cow::Borrowed("/Closing"),
                methods: Cow::Borrowed(&[]),
                because: BECAUSE,
            },
        }
    }
}
