//! What closing one of two windows does, by Quit and by the window's own button, on the real
//! Qt: `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as `collection.rs`.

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
    use std::process::ExitCode;

    use diogenes_kde_toolkit::{KdeApplication, KdeQtParented, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, qt};
    use diogenes_plan::kde::KdeActionEffect;
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_store::StoreDiagnostic;
    use diogenes_store::testing::SYNTHETIC_APP;
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, SceneDeclaration};

    use crate::app::{QUIT, SCENE, choose, closed, documents, open_from_outside, plan, settle, start};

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
        crate::app::run(CASES, close)
    }

    fn close(closing: Closing) -> ExitCode {
        let effect = if closing == Closing::WithTheWholeApp { KdeActionEffect::Quit } else { KdeActionEffect::CloseWindow };
        let (ui, app, store) = start(&DEFINITION, plan(effect));
        // The plan has no tabs, so that each has a window.
        open_from_outside(ui, &store, &["/first.zip", "/second.zip"]);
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

    fn choose_quit(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>) {
        choose(ui, window, "file_quit");
    }

    fn the_only_window(app: &KdeRealisedApp) -> KdeQtParented<qt::KXmlGuiWindow> {
        let mut windows = app.windows();
        assert_eq!(windows.len(), 1);
        windows.remove(0)
    }
}
