//! The settings in KDE's own file, and the dialog for them, on the real Qt and KConfig: `cargo test -p diogenes-realise-kde` in the dev
//! shell. Offscreen, and without a session bus, so what another program changes is found by reading again; `cargo xtask verify kde` has
//! it told over the bus.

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
    use std::path::PathBuf;
    use std::process::ExitCode;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeButtonMethods, KdeConfigDialogMethods, KdeSeen, KdeSettingsButton, KdeUiThread, KdeWidgetMethods, what_is_seen_in};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeIconName, KdeMessageType, KdePageDialogFace, KdePlan, KdeSettingChoicePlan, KdeSettingControl, KdeSettingRowPlan,
        KdeSettingsGroupPlan, KdeSettingsPagePlan, KdeSettingsPlan, KdeSettingsTaken, KdeStandardAction,
    };
    use diogenes_plan::{PlanLabel, PlanMessage, PlanMessageText};
    use diogenes_realise_kde::{KdeRealisedApp, KdeSettingControls, KdeSettingStorage};
    use diogenes_store::testing::{RecordingApplication, RecordingExecutor, SETTING_COPIES, SETTING_FOLDERS_FIRST, SETTING_OPENS_AS, SYNTHETIC_APP};
    use diogenes_store::{Intent, NoSettingStorage, SettingChange, SettingChanger, SettingKeeping, SettingStorage, SettingTarget, SettingValue, StoreHandle};
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, ChoiceId, SceneDeclaration, SettingsPageId};

    use crate::app::{BECAUSE, QUIT, SCENE, choose, plan, settings_file, settle, start_with_settings};

    const PREFERENCES: ActionId = ActionId("preferences");
    const NOT_STORED: &str = "Nothing can be remembered, so nothing can be changed. Whoever looks after this system may know why that is so, and what there is to do about it.";

    static DEFINITION: AppDefinition = AppDefinition {
        component: "settings",
        identity: AppIdentityDeclaration::new("org.example.Settings"),
        actions: &[
            ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) },
            ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(PREFERENCES) },
        ],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    #[derive(Debug)]
    struct App {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
    }

    #[derive(Debug, Clone, Copy)]
    struct Case {
        /// In the person's file before the app starts.
        own: &'static str,
        /// In the system's.
        of_the_system: &'static str,
        /// There is something that remembers them.
        remembers: bool,
        run: fn(App) -> ExitCode,
    }

    const NOTHING: Case = Case { own: "", of_the_system: "", remembers: true, run: |_| ExitCode::FAILURE };

    const CASES: &[(&str, Case)] = &[
        ("what is in the file is in force", Case { own: "[General]\nfolders-first=true\nopens-as=extract\ncopies=99\n", run: what_is_in_the_file_is_in_force, ..NOTHING }),
        ("a change is on the disk before it is called kept, and a default is nothing there", Case { run: a_change_is_on_the_disk, ..NOTHING }),
        ("the system's file lies beneath, and what it locks cannot be changed", Case { of_the_system: "[General]\nfolders-first=true\nopens-as[$i]=extract\n", run: the_systems_file_lies_beneath, ..NOTHING }),
        ("what cannot be written holds until the end, and why is said", Case { run: what_cannot_be_written_holds, ..NOTHING }),
        ("a lock that another program holds stops nobody but the thread", Case { run: a_held_lock_stops_nobody, ..NOTHING }),
        ("the dialog changes what somebody applies, and all of it at once", Case { run: the_dialog_changes_what_is_applied, ..NOTHING }),
        ("the dialog follows what changes elsewhere, until somebody has edited it", Case { run: the_dialog_follows, ..NOTHING }),
        ("a setting that is locked while the dialog is open costs the others nothing", Case { run: a_lock_costs_the_others_nothing, ..NOTHING }),
        ("if nothing can be stored, the dialog says so and has room for that", Case { remembers: false, run: the_dialog_says_that_nothing_is_stored, ..NOTHING }),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let file = settings_file(&DEFINITION);
            let system = system_file();
            std::fs::create_dir_all(system.parent().unwrap()).unwrap();
            for (file, holds) in [(&file, case.own), (&system, case.of_the_system)] {
                if !holds.is_empty() {
                    std::fs::write(file, holds).unwrap();
                }
            }
            // SAFETY: this is the process's only thread, before anything is started.
            unsafe { std::env::set_var("XDG_CONFIG_DIRS", system.parent().unwrap()) };
            let storage: Box<dyn SettingStorage> = if case.remembers { Box::new(KdeSettingStorage::new(Box::leak(Box::new(plan_with_settings())))) } else { Box::new(NoSettingStorage::new("this test wants none")) };
            let (ui, app, store) =
                start_with_settings(&DEFINITION, plan_with_settings(), RecordingApplication::default(), |_| RecordingExecutor::default(), storage);
            settle(ui);
            let status = (case.run)(App { ui, app, store: store.clone() });
            // As the app does when its loop has ended: a thread that still uses KConfig while the process takes that apart crashes.
            store.finish_settings();
            status
        })
    }

    fn system_file() -> PathBuf {
        let own = settings_file(&DEFINITION);
        own.parent().unwrap().join("system").join(own.file_name().unwrap())
    }

    const SHOW: ChoiceId = ChoiceId("show");
    const EXTRACT: ChoiceId = ChoiceId("extract");

    impl App {
        fn in_force(&self) -> (bool, i64, ChoiceId) {
            self.store.with(|store| (store.view().setting(SETTING_FOLDERS_FIRST), store.view().setting(SETTING_COPIES), store.view().setting(SETTING_OPENS_AS)))
        }

        fn ask_for(&self, changes: Vec<SettingChange>) {
            self.store.dispatch(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage });
        }

        fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
            let began = Instant::now();
            while !holds(self) {
                assert!(began.elapsed() < Duration::from_secs(20), "never came: {what}; in force {:?}, and in the file {:?}", self.in_force(), stored());
                std::thread::sleep(Duration::from_millis(2));
                settle(self.ui);
            }
        }

        fn is_underway(&self) -> bool {
            self.store.with(|store| store.view().setting_states().any(|state| matches!(state.keeping(), SettingKeeping::Underway { .. })))
        }

        fn is_everything_kept(&self) -> bool {
            self.store.with(|store| store.view().setting_states().all(|state| *state.keeping() == SettingKeeping::Kept))
        }

        /// What the dialog shows: the check box, and which of the two buttons is on.
        fn shown(&self) -> (bool, Option<usize>) {
            let open = self.app.settings().expect("the dialog is open");
            let (mut flag, mut chosen) = (None, None);
            for (_, control) in &open.controls {
                match control {
                    KdeSettingControls::CheckBox(widget) => flag = Some(widget.is_on(self.ui).unwrap()),
                    KdeSettingControls::RadioButtons(buttons) => chosen = buttons.iter().position(|button| button.is_on(self.ui).unwrap()),
                }
            }
            (flag.expect("there is a check box"), chosen)
        }

        fn check(&self, on: bool) {
            for (_, control) in self.app.settings().expect("the dialog is open").controls {
                if let KdeSettingControls::CheckBox(widget) = control {
                    widget.set_on(self.ui, on).unwrap();
                }
            }
        }

        fn choose(&self, nth: usize) {
            for (_, control) in self.app.settings().expect("the dialog is open").controls {
                if let KdeSettingControls::RadioButtons(buttons) = control {
                    buttons[nth].set_on(self.ui, true).unwrap();
                }
            }
        }

        fn press(&self, button: KdeSettingsButton) -> bool {
            let could = self.app.settings().expect("the dialog is open").dialog.press_settings_button(self.ui, button).unwrap();
            settle(self.ui);
            could
        }

        fn open_the_dialog(&self) {
            choose(self.ui, &self.app.windows()[0], "options_configure");
            settle(self.ui);
            // What it has read again as it opened.
            std::thread::sleep(Duration::from_millis(50));
            settle(self.ui);
        }
    }

    fn stored() -> String {
        std::fs::read_to_string(settings_file(&DEFINITION)).unwrap_or_default().replace('\n', ";")
    }

    fn flag(on: bool) -> SettingChange {
        SettingChange { setting: SETTING_FOLDERS_FIRST.id(), to: SettingTarget::Value(SettingValue::Flag(on)) }
    }

    fn opens(choice: ChoiceId) -> SettingChange {
        SettingChange { setting: SETTING_OPENS_AS.id(), to: SettingTarget::Value(SettingValue::Choice(choice)) }
    }

    /// It takes a thread that cannot be started, so nobody sees it by chance.
    fn the_dialog_says_that_nothing_is_stored(app: App) -> ExitCode {
        app.open_the_dialog();
        let seen = what_is_seen_in(app.ui, &app.app.settings().unwrap().dialog).unwrap();
        let says = seen.iter().filter_map(|seen| if let KdeSeen::Label { text, .. } = seen { Some(text.as_str()) } else { None }).find(|text| *text == NOT_STORED);
        assert!(says.is_some() && !app.press(KdeSettingsButton::Apply), "{seen:?}");
        assert!(!seen.contains(&KdeSeen::ScrollBar), "all of the page is to be in sight: {seen:?}");
        ExitCode::SUCCESS
    }

    /// 99 copies are more than there can be: what lies beneath is used, and the file is left as it is.
    fn what_is_in_the_file_is_in_force(app: App) -> ExitCode {
        assert_eq!(app.in_force(), (true, 1, EXTRACT));
        app.ask_for(vec![flag(false)]);
        app.until("the write", |_| stored().contains("folders-first=false"));
        assert!(stored().contains("copies=99") && stored().contains("opens-as=extract"), "{}", stored());
        ExitCode::SUCCESS
    }

    fn a_change_is_on_the_disk(app: App) -> ExitCode {
        app.ask_for(vec![flag(true), opens(EXTRACT)]);
        assert_eq!(app.in_force(), (true, 1, EXTRACT), "at once");
        assert!(app.is_underway(), "and nobody knows yet whether it will last");
        app.until("the answer", App::is_everything_kept);
        assert!(stored().contains("[General];folders-first=true;opens-as=extract;"), "{}", stored());

        app.ask_for(vec![SettingChange { setting: SETTING_FOLDERS_FIRST.id(), to: SettingTarget::Default }]);
        app.until("the answer", App::is_everything_kept);
        assert!(!stored().contains("folders-first") && !app.in_force().0, "{}", stored());
        assert_eq!(app.store.finish_settings(), [], "nothing is left over");
        ExitCode::SUCCESS
    }

    fn the_systems_file_lies_beneath(app: App) -> ExitCode {
        assert_eq!(app.in_force(), (true, 1, EXTRACT));
        app.ask_for(vec![flag(false)]);
        app.until("the answer", App::is_everything_kept);
        assert!(stored().contains("folders-first=false"), "{}", stored());
        app.ask_for(vec![SettingChange { setting: SETTING_FOLDERS_FIRST.id(), to: SettingTarget::Default }]);
        assert!(app.in_force().0, "without the person's own it is the system's");
        app.until("the answer", App::is_everything_kept);

        app.ask_for(vec![opens(SHOW)]);
        settle(app.ui);
        assert_eq!((app.in_force().2, app.app.refusals().len()), (EXTRACT, 1), "and they are told who has decided it");
        app.open_the_dialog();
        app.choose(0);
        assert!(app.press(KdeSettingsButton::Apply));
        assert_eq!((app.in_force().2, app.shown().1), (EXTRACT, Some(1)), "a control that is grey says nothing");
        assert_eq!(app.app.refusals().len(), 1, "and asks for nothing");
        ExitCode::SUCCESS
    }

    /// As a full disk or a file system that can only be read, which a test cannot have: there is no folder to write in.
    fn what_cannot_be_written_holds(app: App) -> ExitCode {
        let folder = settings_file(&DEFINITION).parent().unwrap().to_path_buf();
        std::fs::rename(&folder, folder.with_extension("away")).unwrap();
        std::fs::write(&folder, "in the way").unwrap();
        app.open_the_dialog();
        app.check(true);
        app.choose(1);
        assert!(app.press(KdeSettingsButton::Apply));
        app.until("the answer", |app| !app.app.refusals().is_empty());
        assert_eq!(app.in_force(), (true, 1, EXTRACT), "it holds all the same");
        assert_eq!(app.app.refusals().len(), 1, "one box for one Apply");
        assert!(!app.press(KdeSettingsButton::Apply), "nothing is left to apply");

        let lost = app.store.finish_settings();
        assert_eq!(lost.iter().map(|lost| lost.setting).collect::<Vec<_>>(), [SETTING_FOLDERS_FIRST.id(), SETTING_OPENS_AS.id()]);
        let place = folder.display();
        assert_eq!(lost[0].because, format!("not there: {place}"), "in the plan's words");
        std::fs::remove_file(&folder).unwrap();
        std::fs::rename(folder.with_extension("away"), &folder).unwrap();
        ExitCode::SUCCESS
    }

    /// `QLockFile` takes a lock for held if its process lives and is called so: here the one that has started this one.
    fn a_held_lock_stops_nobody(app: App) -> ExitCode {
        let (other, called) = (std::os::unix::process::parent_id(), std::env::current_exe().unwrap());
        let lock = settings_file(&DEFINITION).with_file_name(format!("{}.lock", settings_file(&DEFINITION).file_name().unwrap().to_string_lossy()));
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap();
        std::fs::write(&lock, format!("{other}\n{}\n{}\n", called.file_name().unwrap().to_string_lossy(), host.trim())).unwrap();

        app.ask_for(vec![flag(true)]);
        let (began, mut longest, mut last) = (Instant::now(), Duration::ZERO, Instant::now());
        while began.elapsed() < Duration::from_secs(1) {
            settle(app.ui);
            longest = longest.max(last.elapsed());
            last = Instant::now();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(app.is_underway(), "the lock did not hold, so this has shown nothing");
        assert!(longest < Duration::from_millis(200), "the app stood still for {longest:?}");
        assert!(app.in_force().0);

        std::fs::remove_file(&lock).unwrap();
        app.until("the write", App::is_everything_kept);
        assert!(stored().contains("folders-first=true"), "{}", stored());
        ExitCode::SUCCESS
    }

    fn the_dialog_changes_what_is_applied(app: App) -> ExitCode {
        app.open_the_dialog();
        assert_eq!(app.shown(), (false, Some(0)));
        assert!(!app.press(KdeSettingsButton::Help) && !app.press(KdeSettingsButton::Apply) && !app.press(KdeSettingsButton::Defaults), "there is no Help, and nothing to do for the others");
        app.check(true);
        app.choose(1);
        settle(app.ui);
        assert_eq!(app.in_force(), (false, 1, SHOW), "not before somebody says so");
        assert!(app.press(KdeSettingsButton::Apply));
        assert_eq!(app.in_force(), (true, 1, EXTRACT));
        app.until("the answer", App::is_everything_kept);
        assert!(stored().contains("folders-first=true;opens-as=extract"), "{}", stored());
        assert!(!app.press(KdeSettingsButton::Apply));

        // Asked for again it is the same one.
        app.open_the_dialog();
        assert_eq!(app.shown(), (true, Some(1)));

        assert!(app.press(KdeSettingsButton::Defaults));
        assert_eq!((app.shown(), app.in_force()), ((false, Some(0)), (true, 1, EXTRACT)));
        assert!(app.press(KdeSettingsButton::Ok));
        assert!(app.app.settings().is_none(), "OK closes it");
        assert_eq!(app.in_force(), (false, 1, SHOW));
        app.until("the answer", App::is_everything_kept);
        assert!(!stored().contains("folders-first") && !stored().contains("opens-as"), "a default is nothing: {}", stored());

        app.open_the_dialog();
        app.check(true);
        app.app.settings().unwrap().dialog.close(app.ui).unwrap();
        settle(app.ui);
        assert!(!app.in_force().0, "closed with an edit, it asks nothing and changes nothing");
        // With its window, which goes while it is open.
        app.open_the_dialog();
        app.app.windows()[0].close(app.ui).unwrap();
        settle(app.ui);
        assert!(app.app.settings().is_none());
        ExitCode::SUCCESS
    }

    fn the_dialog_follows(app: App) -> ExitCode {
        app.open_the_dialog();
        app.store.dispatch(Intent::SettingsChangeRequested { changes: vec![flag(true)], by: SettingChanger::Script });
        settle(app.ui);
        assert_eq!(app.shown(), (true, Some(0)));
        app.until("the answer", App::is_everything_kept);

        app.choose(1);
        app.store.dispatch(Intent::SettingsChangeRequested { changes: vec![flag(false)], by: SettingChanger::Script });
        settle(app.ui);
        assert_eq!(app.shown(), (true, Some(1)), "an edit that nobody has applied stays, and with it the form");
        assert!(app.press(KdeSettingsButton::Apply));
        assert_eq!(app.in_force(), (false, 1, EXTRACT), "what somebody else has changed is not put back");
        assert_eq!(app.shown(), (false, Some(1)));

        // Another program, that has told nobody.
        app.until("the answer", App::is_everything_kept);
        std::fs::write(settings_file(&DEFINITION), "[General]\nfolders-first=true\n").unwrap();
        app.store.read_settings_again();
        app.until("what is in the file now", |app| app.in_force() == (true, 1, SHOW));
        assert_eq!(app.shown(), (true, Some(0)));
        ExitCode::SUCCESS
    }

    fn a_lock_costs_the_others_nothing(app: App) -> ExitCode {
        app.open_the_dialog();
        app.check(true);
        app.choose(1);
        std::fs::write(system_file(), "[General]\nopens-as[$i]=show\n").unwrap();
        app.store.read_settings_again();
        app.until("the lock", |app| app.store.with(|store| !store.view().setting_state(SETTING_OPENS_AS.id()).unwrap().can_be_changed()));
        assert!(app.press(KdeSettingsButton::Apply));
        assert_eq!(app.in_force(), (true, 1, SHOW));
        assert_eq!((app.shown(), app.app.refusals().len()), ((true, Some(0)), 0));
        ExitCode::SUCCESS
    }

    fn plan_with_settings() -> KdePlan {
        let says = |text: &'static str| PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true };
        let row = |setting, control, label| KdeSettingRowPlan { setting, control, label: PlanLabel::platform(label), explanation: None, because: BECAUSE };
        let choices = [(SHOW, "Show it"), (EXTRACT, "Extract it")].map(|(choice, label)| KdeSettingChoicePlan { choice, label: PlanLabel::platform(label) });
        let mut plan = plan(KdeActionEffect::CloseWindow);
        plan.actions.to_mut().push(KdeActionPlan {
            action: PREFERENCES,
            name: KdeActionName(Cow::Borrowed("options_configure")),
            made_by: KdeActionMaker::KStandardAction(KdeStandardAction::Preferences),
            effect: KdeActionEffect::ShowConfigDialog,
            description: None,
            because: BECAUSE,
        });
        plan.settings = Some(KdeSettingsPlan {
            taken: KdeSettingsTaken::OnApply,
            face: KdePageDialogFace::Auto,
            has_help: false,
            least_width: 540,
            pages: Cow::Owned(vec![KdeSettingsPagePlan {
                page: SettingsPageId("general"),
                title: PlanLabel::platform("General"),
                icon: KdeIconName(Cow::Borrowed("configure")),
                groups: Cow::Owned(vec![KdeSettingsGroupPlan {
                    title: None,
                    rows: Cow::Owned(vec![
                        row(SETTING_FOLDERS_FIRST.id(), KdeSettingControl::CheckBox, "Folders first"),
                        row(SETTING_OPENS_AS.id(), KdeSettingControl::RadioButtons { choices: Cow::Owned(choices.to_vec()) }, "When it is opened"),
                    ]),
                }]),
            }]),
            locked: says("Somebody else has set this."),
            no_storage: says(NOT_STORED),
            no_storage_type: KdeMessageType::Warning,
            because: BECAUSE,
        });
        plan
    }
}
