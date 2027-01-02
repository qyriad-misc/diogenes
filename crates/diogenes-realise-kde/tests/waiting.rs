//! What the app does while it is still being found out where a file is that somebody opens (0066 section 6), on the real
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
    use std::cell::Cell;
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::time::Duration;

    use diogenes_kde_toolkit::{KdeApplication, KdeUiThread, KdeWidgetMethods};
    use diogenes_plan::kde::KdeActionEffect;
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_store::{Intent, StoreHandle};
    use diogenes_store::testing::{RecordingApplication, RecordingExecutor, SYNTHETIC_APP, each_is_where_it_says};
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, SceneDeclaration};

    use crate::app::{QUIT, SCENE, documents, open_from_outside, plan, settle, start_over};

    static DEFINITION: AppDefinition = AppDefinition {
        component: "waiting",
        identity: AppIdentityDeclaration::new("org.example.Waiting"),
        actions: &[ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) }],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    /// An app whose disk answers when it is told to.
    #[derive(Debug)]
    struct Rig {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
        disk: Disk,
    }

    #[derive(Debug, Clone)]
    struct Disk(RecordingExecutor, StoreHandle);

    impl Disk {
        /// Says of everything that it was asked where that is.
        fn answers(&self) {
            self.0.take().iter().filter_map(each_is_where_it_says).for_each(|found| self.1.inbox().post(found));
        }
    }

    type Case = fn(Rig) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("started with two files, it has no window until it is known where they are, and no empty one beside theirs", no_empty_window),
        ("the last window that closes does not end it while something waits to be opened", stays_for_what_waits),
        ("asked to end from outside, it does not wait", ends_when_asked),
        ("asked to end from outside while a job keeps it, it opens nothing that waited", opens_nothing_after_it),
        ("asked to end from outside before it has a window, it shows none", shows_no_empty_window_after_it),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let executor = RecordingExecutor::default();
            let (ui, app, store) = start_over(&DEFINITION, plan(KdeActionEffect::CloseWindow), RecordingApplication::default(), |_| executor.clone());
            case(Rig { ui, app, disk: Disk(executor, store.clone()), store })
        })
    }

    const A_MOMENT: Duration = Duration::from_millis(300);

    fn no_empty_window(Rig { ui, app, store, disk }: Rig) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/second.zip"]);
        assert_eq!((documents(&store).len(), app.windows().len()), (0, 0));
        disk.answers();
        settle(ui);
        assert_eq!((documents(&store).len(), app.windows().len()), (2, 2));
        ExitCode::SUCCESS
    }

    fn stays_for_what_waits(Rig { ui, app, store, disk }: Rig) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip"]);
        disk.answers();
        settle(ui);
        let window = app.windows().remove(0);
        open_from_outside(ui, &store, &["/second.zip"]);
        assert_eq!(documents(&store).len(), 1, "the second waits");

        let opened = Rc::new(Cell::new(0));
        KdeApplication::run_after(ui, A_MOMENT, {
            let (opened, store) = (Rc::clone(&opened), store.clone());
            move |ui| {
                assert!(window.close(ui).expect("it is open"));
                KdeApplication::run_after(ui, A_MOMENT, move |ui| {
                    assert_eq!(documents(&store), [], "the first has gone, and nothing has a window");
                    disk.answers();
                    KdeApplication::run_after(ui, A_MOMENT, move |ui| {
                        opened.set(documents(&store).len());
                        KdeApplication::quit(ui);
                    });
                });
            }
        });
        let status = app.run();
        assert_eq!(opened.get(), 1, "the second was opened");
        status
    }

    fn ends_when_asked(Rig { ui, app, store, disk }: Rig) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip"]);
        disk.answers();
        settle(ui);
        open_from_outside(ui, &store, &["/second.zip"]);
        KdeApplication::run_after(ui, A_MOMENT, KdeApplication::ask_to_quit_as_from_outside);
        // It has to end by that alone: `run` in `common/app.rs` gives it a minute.
        let status = app.run();
        assert_eq!(documents(&store), []);
        status
    }
    /// `then` is called when the disk has answered, and what comes of that has come. **A window that is there by then fails the case:** nothing
    /// closes it, and the program does not end, for which `run` in `common/app.rs` gives it a minute.
    fn asks_to_end_and_then_answers(Rig { ui, app, store: _, disk }: Rig, then: impl FnOnce(KdeUiThread) + 'static) -> ExitCode {
        let is_done = Rc::new(Cell::new(false));
        KdeApplication::run_after(ui, A_MOMENT, {
            let is_done = Rc::clone(&is_done);
            move |ui| {
                // As a job does that somebody still wants.
                let job = KdeApplication::hold(ui);
                KdeApplication::ask_to_quit_as_from_outside(ui);
                KdeApplication::run_after(ui, A_MOMENT, move |ui| {
                    disk.answers();
                    KdeApplication::run_after(ui, A_MOMENT, move |ui| {
                        then(ui);
                        is_done.set(true);
                        drop(job);
                    });
                });
            }
        });
        let status = app.run();
        assert!(is_done.get(), "it ended though something kept it");
        status
    }

    fn opens_nothing_after_it(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/first.zip"]);
        rig.disk.answers();
        settle(rig.ui);
        open_from_outside(rig.ui, &rig.store, &["/second.zip"]);
        let (store, disk) = (rig.store.clone(), rig.disk.clone());
        asks_to_end_and_then_answers(rig, move |ui| {
            assert_eq!(documents(&store), []);
            // What somebody opens from now on is opened.
            open_from_outside(ui, &store, &["/third.zip"]);
            disk.answers();
            settle(ui);
            assert_eq!(documents(&store).len(), 1);
            store.dispatch(Intent::CloseRequested { documents: documents(&store) });
            settle(ui);
        })
    }

    fn shows_no_empty_window_after_it(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/first.zip", "/second.zip"]);
        let store = rig.store.clone();
        asks_to_end_and_then_answers(rig, move |_| assert_eq!(documents(&store), []))
    }
}
