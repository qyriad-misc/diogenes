//! The gallery against its own plan, on the real Qt: `cargo test -p diogenes-kde-gallery` in the dev shell, offscreen
//! unless it runs in a session. What a job says is played by hand here, one beat after the other. How it looks is in
//! `cargo xtask verify kde`, which runs the program.
//!
//! An app ends once in a process, so each case is one: this program starts itself for each.

#[cfg(target_os = "linux")]
#[path = "../src/application.rs"]
mod application;
#[cfg(target_os = "linux")]
#[path = "../src/cabinet.rs"]
mod cabinet;
#[cfg(target_os = "linux")]
#[path = "../src/definition.rs"]
mod definition;
#[cfg(target_os = "linux")]
#[path = "../src/gallery.rs"]
mod gallery;
#[cfg(target_os = "linux")]
#[path = "../src/played_job.rs"]
mod played_job;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::Cell;
    use std::collections::BTreeSet;
    use std::path::PathBuf;
    use std::process::{Command, ExitCode, Stdio};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use diogenes_job_model::{
        JobAccount, JobAccountCause, JobAccountPart, JobCommand, JobConflictChoice, JobControl, JobEnd, JobId, JobInPlace, JobKillReason, JobPromptAnswer, JobPromptId,
        JobPromptQuestion, JobQueueReason, JobStartError, JobState,
    };
    use diogenes_kde_toolkit::{
        KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeButtonMethods, KdeDialogMethods, KdeMessageWidgetMethods, KdeRenameDialogResult, KdeSettingsButton, KdeConfigDialogMethods, KdeSkipDialogResult, KdeUiThread,
        KdeWidgetMethods, KdeXmlGuiWindowMethods,
    };
    use diogenes_plan::kde::KdeGatheringDialog;
    use diogenes_realise_kde::{KdeSettingControls, KdeSettingStorage, start_kde};
    use diogenes_store::{
        CellValue, DocumentId, DocumentLocation, FilterSpec, Intent, NoSettingStorage, RequestOrigin, SelectionEdit, SettingStorage, SnapshotRow, StoreJobEnding,
    };

    use crate::application::GalleryApplication;
    use crate::cabinet::JobPace;
    use crate::definition::{CHOICE_GIVE, COLUMN_NAME, DRAWERS_FIRST, GALLERY, GalleryAction, SHELLS};
    use crate::gallery::{Gallery, planned::GALLERY_PLAN};
    use crate::played_job::{as_chosen, cancelled, completed, failed, through_everything, with_losses, worker_died, JobBeat};

    type Case = fn(Rig) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("the window has the actions of the plan, and no other", the_actions_are_the_plans),
        ("the rows are ours, and are sorted, narrowed and arranged like any", the_rows_are_like_any),
        ("each stock dialog asks, and what is said reaches the app", each_stock_dialog_asks),
        ("the job goes through every state, control and question", the_job_goes_through_everything),
        ("each end is told as loudly as it is, twice", each_end_is_told_twice),
        ("a refusal says why", a_refusal_says_why),
        ("a quit with everything open ends the app", a_quit_with_everything_open_ends_it),
        ("a window that closes under a job leaves it its question", a_job_outlives_its_window),
        ("a setting holds, and is in KDE's file", a_setting_holds),
        ("a setting that cannot be written holds, and somebody is told", a_setting_that_cannot_be_written_holds),
        ("without a storage nothing can be set", without_a_storage_nothing_can_be_set),
    ];
    /// Of the cases above, those in which settings go nowhere from the start.
    const WITHOUT_STORAGE: &str = "without a storage nothing can be set";
    const CASE: &str = "DIOGENES_GALLERY_TEST_CASE";
    const DEADLINE: Duration = Duration::from_secs(60);

    /// `QDialog::Accepted`, and `KMessageDialog::PrimaryAction` and `SecondaryAction`.
    const ACCEPTED: i32 = 1;
    const PRIMARY: i32 = 3;
    const SECONDARY: i32 = 4;

    pub fn run() -> ExitCode {
        if let Ok(asked) = std::env::var(CASE) {
            let (name, case) = CASES.iter().find(|(name, _)| *name == asked).expect("this program names its own cases");
            let settings: Box<dyn SettingStorage> = if *name == WITHOUT_STORAGE { Box::new(NoSettingStorage::new("a test has taken it away")) } else { Box::new(KdeSettingStorage::new(&GALLERY_PLAN)) };
            let application = start_kde(&GALLERY, std::env::args_os().take(1)).expect("the application starts");
            let gallery = Gallery::new(application, settings, JobPace::ByHand);
            let rig = Rig { ui: KdeUiThread::current().expect("this is the thread the application was made on"), gallery };
            rig.settle();
            return case(rig);
        }

        let all_settings = std::env::temp_dir().join(format!("diogenes-gallery-test-{}", std::process::id()));
        let mut all_passed = true;
        for (nth, (name, _)) in CASES.iter().enumerate() {
            let settings = all_settings.join(nth.to_string());
            std::fs::create_dir_all(&settings).expect("there is room for a test's files");
            let outcome = run_in_its_own_process(name, &settings);
            println!("{}  {name}", if outcome.is_ok() { "ok" } else { "FAILED" });
            if let Err(problem) = outcome {
                println!("    {problem}");
                all_passed = false;
            }
        }
        std::fs::remove_dir_all(&all_settings).expect("the directory is this test's own");
        if all_passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    }

    fn run_in_its_own_process(name: &str, settings: &std::path::Path) -> Result<(), String> {
        let mut command = Command::new(std::env::current_exe().map_err(|problem| problem.to_string())?);
        // Where KXmlGui finds our menus, as `main` has it.
        let others = std::env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        let directories = std::env::join_paths(std::iter::once(PathBuf::from(crate::gallery::DATA_DIRECTORY)).chain(std::env::split_paths(&others))).map_err(|problem| problem.to_string())?;
        command.env(CASE, name).env("XDG_CONFIG_HOME", settings).env("XDG_DATA_DIRS", directories).stdin(Stdio::null());
        if std::env::var_os("QT_QPA_PLATFORM").is_none() {
            command.env("QT_QPA_PLATFORM", "offscreen");
        }
        let printed = settings.join("printed");
        command.stderr(std::fs::File::create(&printed).map_err(|problem| problem.to_string())?);
        let mut app = command.spawn().map_err(|problem| problem.to_string())?;
        let started = Instant::now();
        let ended = loop {
            match app.try_wait().map_err(|problem| problem.to_string())? {
                Some(status) if status.success() => break Ok(()),
                Some(status) => break Err(format!("the app ended with {status}")),
                None if started.elapsed() > DEADLINE => {
                    app.kill().and_then(|()| app.wait()).map_err(|problem| problem.to_string())?;
                    break Err(format!("the app still ran after {DEADLINE:?}"));
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        };
        let printed = String::from_utf8_lossy(&std::fs::read(&printed).map_err(|problem| problem.to_string())?).into_owned();
        eprint!("{printed}");
        ended.and_then(|()| says_whose_it_is(&printed))
    }

    /// What the library prints begins with the name of the app that runs, and not with another's (0052 section 5).
    fn says_whose_it_is(printed: &str) -> Result<(), String> {
        let ours = format!("{}: ", GALLERY.component);
        match printed.lines().find(|line| line.starts_with("diogenes") && !line.starts_with(&ours)) {
            Some(line) => Err(format!("a line should begin with “{ours}”: {line}")),
            None => Ok(()),
        }
    }

    #[derive(Debug)]
    struct Rig {
        ui: KdeUiThread,
        gallery: Gallery,
    }

    impl Rig {
        fn settle(&self) {
            for _ in 0..4 {
                KdeApplication::process_events(self.ui);
            }
        }

        fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
            let began = Instant::now();
            while !holds(self) {
                assert!(began.elapsed() < Duration::from_secs(20), "never came: {what}");
                std::thread::sleep(Duration::from_millis(2));
                self.settle();
            }
        }

        fn wait(&self, time: Duration) {
            let until = Instant::now() + time;
            while Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
                self.settle();
            }
        }

        /// One cabinet, with its rows.
        fn open(&self, file: &str) -> DocumentId {
            self.gallery.store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File(file.into())], origin: RequestOrigin::FileManager, beside: None });
            self.settle();
            let document = self.documents().pop().expect("it has opened");
            self.until("the rows of a cabinet", |rig| !rig.rows(document).is_empty());
            document
        }

        fn documents(&self) -> Vec<DocumentId> {
            self.gallery.store.with(|store| store.view().documents().collect())
        }

        /// What is in no drawer, as it stands in the list.
        fn rows(&self, document: DocumentId) -> Vec<String> {
            self.gallery.store.with(|store| {
                let shown = store.view().snapshot(document, SHELLS).expect("it is open");
                let name = |row| match shown.cell(shown.child_at(None, SnapshotRow::new(row)), COLUMN_NAME) {
                    CellValue::Text(name) => name.to_owned(),
                    other => panic!("a name is text, and not {other:?}"),
                };
                (0..shown.child_count(None)).map(name).collect()
            })
        }

        /// As if it had been chosen in the menu.
        fn choose(&self, action: GalleryAction) {
            let planned = GALLERY_PLAN.actions.iter().find(|planned| planned.action == action.id()).expect("the plan has every action");
            let actions = self.gallery.app.windows()[0].action_collection(self.ui).unwrap();
            let action = actions.action(self.ui, &planned.name.0).unwrap().unwrap_or_else(|| panic!("the window has no `{}`", planned.name.0));
            assert!(action.is_enabled(self.ui).unwrap(), "`{}` cannot be used", planned.name.0);
            action.trigger(self.ui).unwrap();
            self.settle();
        }

        /// Answers the only question there is, which has this title.
        fn answer(&self, title: &str, result: i32) {
            let [(dialog, Some(_))] = &self.gallery.app.questions()[..] else { panic!("“{title}” is asked in the window, and nothing else: {:?}", self.gallery.app.questions()) };
            assert_eq!(dialog.window_title(self.ui).unwrap(), title);
            assert!(dialog.is_wanted_visible(self.ui).unwrap());
            dialog.finish_with(self.ui, result).unwrap();
            self.settle();
        }

        fn job(&self) -> JobId {
            self.gallery.jobs.with_last(|id, _| id).expect("a job was started")
        }

        fn state(&self) -> JobState {
            let job = self.job();
            self.gallery.store.with(|store| store.view().job(job).expect("the store knows it").state.clone())
        }

        fn ending(&self) -> Option<StoreJobEnding> {
            let job = self.job();
            self.gallery.store.with(|store| store.view().job(job).expect("the store knows it").ending.clone())
        }

        /// The next beat. `false`: it stands still.
        fn play(&self) -> bool {
            let went_on = self.gallery.jobs.with_last(|_, job| job.play()).expect("a job was started");
            self.settle();
            went_on
        }

        fn play_to_the_end(&self) {
            while self.play() {}
        }

        fn heard(&self) -> Vec<JobCommand> {
            self.gallery.jobs.with_last(|_, job| std::mem::take(&mut job.heard)).expect("a job was started")
        }

        fn control(&self, control: JobControl) {
            self.gallery.store.dispatch(Intent::JobControlRequested { job: self.job(), control });
            self.settle();
        }

        /// What the page in front says of a job that has ended.
        fn says(&self) -> Option<String> {
            Some(self.gallery.app.windows_and_tabs()[0].job_ended.as_ref()?.message_text(self.ui).unwrap())
        }

        fn close_what_it_says(&self) {
            self.gallery.app.windows_and_tabs()[0].job_ended.as_ref().expect("it says something").close_message(self.ui).unwrap();
            self.wait(Duration::from_millis(700));
        }

        /// Ends what still runs, as Quit in the File menu does not: that closes a window.
        fn quit(self) -> ExitCode {
            // A `KIO::RenameDialog` has a thread look at its file (docs/research/kde-binding.md, trap 20).
            KdeApplication::run_after(self.ui, Duration::from_secs(1), KdeApplication::quit);
            self.gallery.run()
        }
    }

    fn the_actions_are_the_plans(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        let mut planned: Vec<String> = GALLERY_PLAN.actions.iter().map(|action| action.name.0.to_string()).collect();
        planned.extend(GALLERY_PLAN.catalog_actions.iter().map(|action| action.name.0.to_string()));
        planned.sort();
        let mut there = rig.gallery.app.windows()[0].action_collection(rig.ui).unwrap().action_names(rig.ui).unwrap();
        there.sort();
        assert_eq!(there, planned);
        assert_eq!(GALLERY_PLAN.actions.len(), GalleryAction::ALL.len(), "each that is declared is in the plan");
        rig.quit()
    }

    fn the_rows_are_like_any(rig: Rig) -> ExitCode {
        let document = rig.open("/shore/north.csv");
        assert_eq!(rig.rows(document), ["Winkles", "Whelks", "Cowries", "found today 10.jpg", "found today 2.jpg"], "what was found last is first");
        let shown = rig.gallery.app.windows_and_tabs()[0].list.clone().expect("there is a list");
        assert_eq!(shown.document(), document);

        let by_name = diogenes_store::SortSpec { column: COLUMN_NAME, direction: diogenes_ui_model::SortDirection::Ascending };
        rig.gallery.store.dispatch(Intent::SortRequested { document, collection: SHELLS, sort: by_name });
        rig.until("the order of names", |rig| rig.rows(document) == ["Cowries", "Whelks", "Winkles", "found today 2.jpg", "found today 10.jpg"]);
        let filter = |text: &str| Intent::FilterEdited { document, collection: SHELLS, filter: FilterSpec { text: text.to_owned(), ..FilterSpec::default() } };
        rig.gallery.store.dispatch(filter("whelk"));
        rig.until("the drawer with whelks", |rig| rig.rows(document) == ["Whelks"]);
        rig.gallery.store.dispatch(filter(""));
        rig.until("everything again", |rig| rig.rows(document).len() == 5);
        // Both of a second one, with rows of its own.
        let other = rig.open("/shore/south.csv");
        assert_eq!((rig.documents().len(), rig.rows(document).len(), rig.rows(other).len()), (2, 5, 5));
        rig.quit()
    }

    /// One of each kind that the plan has a dialog for (0004 D7).
    fn each_stock_dialog_asks(rig: Rig) -> ExitCode {
        let document = rig.open("/shore/north.csv");
        let kinds: BTreeSet<_> = GALLERY_PLAN.gathering.iter().map(|planned| match &planned.dialog {
            KdeGatheringDialog::FileDialog(file) => format!("{:?}", file.mode),
            KdeGatheringDialog::PasswordDialog { .. } => "Password".to_owned(),
            other => panic!("the realiser has no such dialog yet: {other:?}"),
        }).collect();
        assert_eq!(kinds.iter().map(String::as_str).collect::<Vec<_>>(), ["Directory", "ExistingFiles", "Password", "SaveFile"]);

        let nothing_came_of_it = |rig: &Rig| rig.gallery.app.questions().is_empty() && rig.documents() == [document] && rig.gallery.jobs.with_last(|_, _| ()).is_none();
        for (action, title) in [(GalleryAction::Open, "Open Cabinet"), (GalleryAction::New, "New Cabinet"), (GalleryAction::LendOut, "Lend Out"), (GalleryAction::Lock, "Password")] {
            // Twice: that it was left once must not keep it away.
            for _ in 0..2 {
                rig.choose(action);
                rig.answer(title, 0);
                assert!(nothing_came_of_it(&rig), "{title}");
            }
        }

        let swaps = |rig: &Rig| rig.gallery.store.with(|store| store.application::<GalleryApplication>().expect("it is ours").swaps.clone());
        rig.choose(GalleryAction::Swap);
        rig.answer("Swap a Shell?", SECONDARY);
        rig.choose(GalleryAction::Swap);
        rig.answer("Swap a Shell?", 0);
        assert_eq!(swaps(&rig), [CHOICE_GIVE], "Escape chooses neither");

        // Only what is selected can be thrown away, and only after a warning.
        rig.gallery.store.dispatch(Intent::SelectionEdited {
            document,
            collection: SHELLS,
            generation: rig.gallery.store.with(|store| store.view().snapshot(document, SHELLS).unwrap().generation()),
            edit: SelectionEdit::Add { parent: None, rows: SnapshotRow::new(0)..SnapshotRow::new(2) },
        });
        rig.settle();
        let is_thrown = |rig: &Rig| rig.gallery.store.with(|store| store.view().get(crate::definition::SHELLS_ARE_GONE, Some(document)));
        rig.choose(GalleryAction::ThrowAway);
        rig.answer("Throw Away", 0);
        assert!(!is_thrown(&rig));
        rig.choose(GalleryAction::ThrowAway);
        rig.answer("Throw Away", PRIMARY);
        assert!(is_thrown(&rig));

        // Named by the program, and not typed: that is for `verify`.
        rig.choose(GalleryAction::LendOut);
        rig.answer("Lend Out", ACCEPTED);
        rig.quit()
    }

    /// 0012 C5.5: every `JobState`, an item that is at work, pause, resume and cancel, one question of each kind, and
    /// each is seen by the store, which is what KDE's job view shows.
    fn the_job_goes_through_everything(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        for round in 0..2 {
            rig.choose(GalleryAction::LendAgain);
            // The score is the long one, whatever the app has asked for: no folder can be chosen offscreen.
            rig.gallery.jobs.with_last(|_, job| job.begin_with(through_everything()));
            let (mut states, mut items, mut questions) = (BTreeSet::new(), 0, Vec::new());
            loop {
                let went_on = rig.play();
                states.insert(name_of(&rig.state()));
                let job = rig.job();
                items += usize::from(rig.gallery.store.with(|store| store.view().job(job).unwrap().progress.as_ref().is_some_and(|progress| progress.current_entry.is_some())));
                if rig.ending().is_some() {
                    break;
                }
                let asked = rig.gallery.store.with(|store| {
                    store.view().prompts().find_map(|(_, question)| match question {
                        diogenes_store::PromptQuestion::Job { question, .. } => Some(question.clone()),
                        _ => None,
                    })
                });
                let Some(question) = asked else {
                    assert!(went_on, "it stands still in {:?}, and asks nothing", rig.state());
                    continue;
                };
                // Paused in the middle of a question, it goes on with that.
                rig.control(JobControl::Pause);
                states.insert(name_of(&rig.state()));
                assert!(!rig.play(), "it is paused");
                rig.control(JobControl::Resume);
                assert_eq!(name_of(&rig.state()), "AwaitingDecision");
                assert_eq!(rig.heard(), [JobCommand::Pause, JobCommand::Resume]);

                let prompt = JobPromptId(questions.len() as u64 + 1);
                let (kind, title, result, expected) = answer_to(&question);
                rig.answer(&title, result);
                assert_eq!(rig.heard(), [JobCommand::Answer { prompt, answer: expected }], "{question:?}");
                questions.push(kind);
            }
            assert_eq!(questions, ["GoAhead", "Conflict", "Password", "EntryFailed"], "in round {round}");
            assert!(items > 0, "an item was at work");
            assert!(matches!(rig.ending(), Some(StoreJobEnding::Completed { entries_left_out: 0, .. })));
            assert_eq!(rig.says(), None, "nothing is said of a plain end");

            // `Cancelling` is for whoever asks for it.
            rig.choose(GalleryAction::LendAgain);
            assert!(rig.play());
            rig.control(JobControl::Cancel);
            states.insert(name_of(&rig.state()));
            rig.play_to_the_end();
            assert_eq!(rig.ending(), Some(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }));
            assert_eq!(rig.heard(), [JobCommand::Cancel]);
            assert_eq!(rig.says(), None, "it had lent nothing");
            assert_eq!(states.into_iter().collect::<Vec<_>>(), EVERY_STATE, "in round {round}");
        }
        rig.quit()
    }

    /// In the order of the alphabet, as a set has them.
    const EVERY_STATE: &[&str] = &[
        "AwaitingDecision", "Cancelling", "CleaningUp", "Committing", "Paused", "Planning", "Queued: JobsAtOnce", "Queued: JobsOnDestinationDevice", "Queued: JobsUnfinished", "Running", "Stalled",
    ];

    /// Without a wildcard: a state that is added has to get into the score, and into the list above.
    fn name_of(state: &JobState) -> &'static str {
        match state {
            JobState::Queued { reason: JobQueueReason::JobsAtOnce { .. } } => "Queued: JobsAtOnce",
            JobState::Queued { reason: JobQueueReason::JobsOnDestinationDevice { .. } } => "Queued: JobsOnDestinationDevice",
            JobState::Queued { reason: JobQueueReason::JobsUnfinished { .. } } => "Queued: JobsUnfinished",
            JobState::Planning => "Planning",
            JobState::Running => "Running",
            JobState::Paused { .. } => "Paused",
            JobState::AwaitingDecision { .. } => "AwaitingDecision",
            JobState::Stalled { .. } => "Stalled",
            JobState::Cancelling => "Cancelling",
            JobState::Committing => "Committing",
            JobState::CleaningUp => "CleaningUp",
        }
    }

    /// Without a wildcard, too. What its dialog is titled (by the plan, or by KDE), how it is answered here, and what the job then has to hear.
    fn answer_to(question: &JobPromptQuestion) -> (&'static str, String, i32, JobPromptAnswer) {
        use diogenes_job_model::{JobEntryFailedChoice, JobPromptScope};
        let asked = &GALLERY_PLAN.job_questions;
        let titled = |title| diogenes_plan::render_label(title, GALLERY.phrases);
        match question {
            JobPromptQuestion::GoAhead { .. } => ("GoAhead", titled(&asked.go_ahead.lacks_bytes.title), PRIMARY, JobPromptAnswer::GoAhead),
            JobPromptQuestion::Conflict { .. } => {
                ("Conflict", titled(&asked.name_taken.title), KdeRenameDialogResult::AutoSkip.number(), JobPromptAnswer::Conflict { choice: JobConflictChoice::Skip, scope: JobPromptScope::AllOfThisKind })
            }
            // Escape, which says that nobody knows it. So it is not asked for once more.
            JobPromptQuestion::Password { .. } => ("Password", "Password".to_owned(), 0, JobPromptAnswer::Dismissed),
            JobPromptQuestion::EntryFailed { .. } => {
                ("EntryFailed", "Information".to_owned(), KdeSkipDialogResult::Retry.number(), JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Retry, scope: JobPromptScope::ThisOne })
            }
        }
    }

    fn each_end_is_told_twice(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        let one = |cause| completed(JobAccount::of(vec![JobAccountPart { cause, count: 1, named: Vec::new() }]));
        let one_left_out = "One item was left out.";
        let ends: [(&str, JobEnd, Option<&str>); 12] = [
            ("plain", completed(JobAccount::default()), None),
            ("as chosen", completed(as_chosen()), Some("3 items that were there already were kept, as you chose.")),
            ("left out", one(JobAccountCause::Damaged), Some(one_left_out)),
            ("left incomplete", one(JobAccountCause::IncompleteFileLeft), Some("One unfinished file could not be removed.")),
            ("called otherwise", one(JobAccountCause::FoldersMerged), Some("One item has another name here.")),
            ("failed", failed(), None),
            ("failed, as its worker died", worker_died(), None),
            ("failed, as it never started", JobEnd::NotStarted { error: JobStartError::NotPrepared { error: "nobody holds the ladder".to_owned() } }, None),
            ("failed, as it had to be killed", JobEnd::Killed { waited: Duration::from_secs(5), why: JobKillReason::CancelNotHonoured, staging_left: None }, None),
            (
                "cancelled when some was done",
                cancelled(JobInPlace { things: 12, may_be_more: false }),
                Some("12 items were finished before this stopped, and were not removed."),
            ),
            ("cancelled, and nobody knows", cancelled(JobInPlace { things: 0, may_be_more: true }), Some("Some items may have been finished before this stopped.")),
            (
                "of every class",
                completed(with_losses()),
                Some(
                    "3 items were left out. One unfinished file could not be removed. One item has another name here. 2 items that were there already were kept, as you chose.",
                ),
            ),
        ];
        for round in 0..2 {
            for (what, end, says) in ends.clone() {
                rig.choose(GalleryAction::LendAgain);
                rig.gallery.jobs.with_last(|_, job| job.begin_with(vec![JobBeat::Is(JobState::Running), JobBeat::Ends(end)]));
                rig.play_to_the_end();
                assert_eq!(rig.says().as_deref(), says, "{what}, in round {round}");
                let told = rig.gallery.app.told();
                if what.starts_with("failed") {
                    let [box_of_kde] = &told[..] else { panic!("a failure is told in one box: {told:?}") };
                    assert_eq!(box_of_kde.window_title(rig.ui).unwrap(), "Could Not Lend north.csv");
                    box_of_kde.close(rig.ui).unwrap();
                    rig.settle();
                } else {
                    assert!(told.is_empty(), "{what}: the page says it, and nothing beside it: {told:?}");
                }
                if says.is_some() {
                    rig.close_what_it_says();
                    assert_eq!(rig.says(), None, "{what}, closed");
                }
            }
        }

        // The report comes by itself if there is no page that could have a button for it.
        rig.choose(GalleryAction::LendCarelessly);
        rig.gallery.app.windows()[0].close(rig.ui).unwrap();
        rig.settle();
        assert!(rig.gallery.app.windows().is_empty());
        rig.play_to_the_end();
        let [report] = &rig.gallery.app.told()[..] else { panic!("one report says it") };
        assert_eq!(report.window_title(rig.ui).unwrap(), "Details for north.csv");
        rig.quit()
    }

    fn a_refusal_says_why(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        for _ in 0..2 {
            rig.choose(GalleryAction::Appraise);
            let [(told, Some(_))] = &rig.gallery.app.refusals()[..] else { panic!("one box over the window: {:?}", rig.gallery.app.refusals()) };
            told.close(rig.ui).unwrap();
            rig.settle();
            assert!(rig.gallery.app.refusals().is_empty());
        }
        rig.quit()
    }

    /// `quit` on the session bus, which closes every window (0027 item 5): with a dialog that asks, KDE's settings, facts, and a
    /// job that asks something as well. The job ends, and then the app does.
    fn a_quit_with_everything_open_ends_it(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        rig.choose(GalleryAction::Preferences);
        assert!(rig.gallery.app.settings().is_some());
        rig.choose(GalleryAction::Properties);
        assert_eq!(rig.gallery.app.facts().len(), 1);
        rig.choose(GalleryAction::LendAgain);
        rig.gallery.jobs.with_last(|_, job| job.begin_with(through_everything()));
        while rig.play() {}
        rig.choose(GalleryAction::Lock);
        assert_eq!(rig.gallery.app.questions().len(), 2, "the app's, and the job's");

        rig.gallery.app.windows()[0].close(rig.ui).unwrap();
        rig.settle();
        assert!(rig.gallery.app.windows().is_empty() && rig.gallery.app.settings().is_none() && rig.gallery.app.facts().is_empty());
        let [(asks, None)] = &rig.gallery.app.questions()[..] else { panic!("only the job still asks, in no window: {:?}", rig.gallery.app.questions()) };
        // Escape: to go on without the room for it is refused, and that is the end of the job.
        asks.close(rig.ui).unwrap();
        rig.settle();
        assert_eq!(rig.heard(), [JobCommand::Cancel]);

        // Only the job keeps the app now. If anything else did, this would never return.
        let jobs = rig.gallery.jobs.clone();
        let has_ended = Rc::new(Cell::new(false));
        let ends = Rc::clone(&has_ended);
        KdeApplication::run_after(rig.ui, Duration::from_millis(300), move |_ui| {
            jobs.with_last(|_, job| while job.play() {});
            ends.set(true);
        });
        let status = rig.gallery.run();
        assert!(has_ended.get(), "the app ended before its job had");
        status
    }

    fn a_job_outlives_its_window(rig: Rig) -> ExitCode {
        let document = rig.open("/shore/north.csv");
        rig.choose(GalleryAction::LendAgain);
        rig.gallery.jobs.with_last(|_, job| job.begin_with(through_everything()));
        while rig.play() {}
        rig.gallery.store.dispatch(Intent::CloseRequested { documents: vec![document] });
        rig.settle();
        assert_eq!(rig.heard(), [], "to close a cabinet is no answer");
        let [(asks, None)] = &rig.gallery.app.questions()[..] else { panic!("it is asked again, in no window") };
        asks.finish_with(rig.ui, PRIMARY).unwrap();
        rig.settle();
        assert_eq!(rig.heard(), [JobCommand::Answer { prompt: JobPromptId(1), answer: JobPromptAnswer::GoAhead }]);
        rig.control(JobControl::Cancel);
        rig.play_to_the_end();
        rig.quit()
    }

    impl Rig {
        fn open_settings(&self) {
            self.choose(GalleryAction::Preferences);
            // What it has read again as it opened.
            self.wait(Duration::from_millis(50));
        }

        fn check_box(&self) -> diogenes_kde_toolkit::KdeQtParented<diogenes_kde_toolkit::qt::QCheckBox> {
            let controls = self.gallery.app.settings().expect("the dialog is open").controls;
            let [(setting, KdeSettingControls::CheckBox(drawers)), (_, KdeSettingControls::RadioButtons(numbers))] = &controls[..] else { panic!("one of each: {controls:?}") };
            assert_eq!((*setting, numbers.len()), (DRAWERS_FIRST.id(), 2));
            drawers.clone()
        }

        fn press(&self, button: KdeSettingsButton) -> bool {
            let could = self.gallery.app.settings().expect("the dialog is open").dialog.press_settings_button(self.ui, button).unwrap();
            self.settle();
            could
        }

        fn drawers_first(&self) -> bool {
            self.gallery.store.with(|store| store.view().setting(DRAWERS_FIRST))
        }
    }

    fn settings_file() -> PathBuf {
        PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").expect("`run` sets it")).join(format!("{}rc", GALLERY.component))
    }

    fn a_setting_holds(rig: Rig) -> ExitCode {
        let document = rig.open("/shore/north.csv");
        rig.open_settings();
        rig.check_box().set_on(rig.ui, false).unwrap();
        rig.settle();
        assert!(rig.drawers_first(), "nothing before Apply");
        assert!(rig.press(KdeSettingsButton::Apply));
        assert!(!rig.drawers_first());
        rig.until("drawers among the shells", |rig| rig.rows(document) == ["Winkles", "found today 10.jpg", "Whelks", "found today 2.jpg", "Cowries"]);
        rig.until("KDE's file", |_| std::fs::read_to_string(settings_file()).is_ok_and(|text| text.contains("drawers-first=false")));
        rig.quit()
    }

    fn a_setting_that_cannot_be_written_holds(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        // KDE has written there how large the window is.
        let _ = std::fs::remove_file(settings_file());
        std::fs::create_dir(settings_file()).expect("a folder can be where the file should");
        // What is as declared needs no saving, and nobody is told of that.
        for (on, is_told) in [(false, true), (true, false), (false, true)] {
            rig.open_settings();
            rig.check_box().set_on(rig.ui, on).unwrap();
            rig.settle();
            assert!(rig.press(KdeSettingsButton::Apply));
            assert_eq!(rig.drawers_first(), on);
            if is_told {
                rig.until("that it was not saved", |rig| !rig.gallery.app.refusals().is_empty());
                rig.gallery.app.refusals()[0].0.close(rig.ui).unwrap();
            } else {
                rig.wait(Duration::from_millis(300));
            }
            rig.settle();
            assert!(rig.gallery.app.refusals().is_empty());
            rig.gallery.app.settings().expect("it stays").dialog.close(rig.ui).unwrap();
            rig.settle();
            assert_eq!(rig.drawers_first(), on, "it holds until the app closes");
        }
        rig.quit()
    }

    fn without_a_storage_nothing_can_be_set(rig: Rig) -> ExitCode {
        rig.open("/shore/north.csv");
        rig.open_settings();
        rig.check_box().set_on(rig.ui, false).unwrap();
        rig.settle();
        rig.press(KdeSettingsButton::Apply);
        assert!(rig.drawers_first(), "as declared");
        rig.quit()
    }
}
