//! What a job asks, what closing and quitting do to one, and how long the process lives for it,
//! on the real Qt: `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as
//! `collection.rs`. The test is the job: it says what a worker would, and reads what one would be told.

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
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeApplication, KdeDialogMethods, KdeMessageWidgetMethods, KdeRenameDialogResult, KdeSkipDialogResult, KdeTabWidgetMethods, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeBeforeClosingSeveral, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction, KdeCloseSeveralPlan, KdeGuiItem, KdeHousing, KdeJobPlan, KdeJobQuestionCancel, KdeJobSurface, KdePlan, KdeTabsPlan, KdeWindowHousingPlan,
        KdeActionName,
    };
    use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, PlanLabel, PlanMessage, PlanMessageText};
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_store::job::{
        JobAccount, JobAccountCause, JobAccountPart, JobCommand, JobConflictChoice, JobConflictPolicy, JobDoubt, JobEntryFailedChoice, JobFailure, JobFileFacts, JobId, JobItemLabel, JobPromptAnswer, JobPromptId, JobPromptQuestion,
        JobPromptRoute, JobPromptScope, JobRefusedName, JobState, JobSweepFinding, JobTypedName, JobWireOsString, JobWirePath,
    };
    use diogenes_store::testing::{account_of_damaged, job_accounted_for, OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_NAME, RecordingApplication, RecordingExecutor, CountingWaker, SYNTHETIC_APP, job_asks, job_cancelled, job_completed, job_is, job_takes_back};
    use diogenes_store::{
        AppState, DocumentId, DocumentLocation, Effect, Intent, JobWork, JobWorkEntries, JobWorkKind, Message, OperationSubject, ParamValue, PromptQuestion, RequestOrigin, Store, StoreHandle, StoreInbox,
        StoreInstanceNonce, StoreState, StoreTuning,
    };
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, Platform, SceneDeclaration};

    use crate::app::{BECAUSE, QUIT, SCENE, choose, documents, open_from_outside, plan, settle, start_with};

    static DEFINITION: AppDefinition = AppDefinition {
        component: "jobs",
        identity: AppIdentityDeclaration::new("org.example.Jobs"),
        actions: &[ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) }],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    type Case = fn(Rig) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("each result of KDE's dialogs reaches the job as the plan says", each_result_reaches_the_job),
        ("whether to go ahead is asked with the numbers, and only one button does", whether_to_go_ahead_is_asked),
        ("a name that was refused is explained first, and then asked for again", a_refused_name_is_explained_first),
        ("a job's question outlives its window, and is put again in none", a_question_outlives_its_window),
        ("a window that closes with a job's question in it does not answer it", a_window_closes_with_a_question),
        ("a job's question goes along with a tab that is detached", a_question_goes_along_with_its_tab),
        ("a quit from outside closes every tab unasked, and the job keeps the app", a_quit_from_outside_loses_no_job),
        ("a job that was told to stop keeps the app until it has", a_job_that_stops_keeps_the_app),
        ("a listing that never ends keeps nothing", a_listing_keeps_nothing),
        ("a page tells how its jobs ended, the newest first, until somebody has closed that", a_page_tells_how_its_jobs_ended),
        ("what was kept as chosen is told until another job begins", what_was_chosen_is_told_until_the_next),
        ("a job whose window has gone reports by itself", a_job_without_a_window_reports_by_itself),
        ("a job ends while its tab gets a window of its own", an_end_goes_along_with_its_tab),
        ("what an earlier run left is above the tabs, and goes to another window with its own", leftovers_are_told_once),
    ];

    /// The app, and the end of the wire where its workers would be.
    #[derive(Debug)]
    struct Rig {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
        executor: RecordingExecutor,
    }

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let executor = RecordingExecutor::default();
            // Each document opened has one listing, and each `extract` below starts one of these.
            let app = RecordingApplication { lists_for: Some(OPERATION_OPEN), jobs_on_perform: (0..3).map(|_| extraction()).collect(), ..Default::default() };
            let (ui, app, store) = start_with(&DEFINITION, plan_with_jobs(), app, executor.clone());
            case(Rig { ui, app, store, executor })
        })
    }

    /// The first document that a store opens is always the same: here is what it is called.
    fn first_document() -> DocumentId {
        let state = AppState { store: StoreState::new(&DEFINITION, Platform::Kde, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let store = Store::new(state, Box::new(RecordingExecutor::default()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), StoreInbox::new(Arc::new(CountingWaker::default())), StoreTuning::default());
        let store = StoreHandle::new(store);
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/shore/first.zip".into())], origin: RequestOrigin::FileManager, beside: None });
        documents(&store)[0]
    }

    /// Of what is in the first document, whichever window that is in by then.
    fn extraction() -> JobWork {
        let destination = JobWirePath { os: JobWireOsString::Unix(b"/shore".to_vec()), access_grant: None };
        let kind = JobWorkKind::Extract { entries: JobWorkEntries::All, destination, conflicts: JobConflictPolicy::Ask };
        JobWork { operation: OPERATION_EXTRACT, document: Some(first_document()), archive: DocumentLocation::File("/shore/first.zip".into()), kind, prompts: JobPromptRoute::Interactive }
    }

    impl Rig {
        /// Opens these, and starts a job for the person that works on the first.
        fn extract(&self, files: &[&str]) -> JobId {
            open_from_outside(self.ui, &self.store, files);
            let document = documents(&self.store)[0];
            assert_eq!(document, first_document(), "what the app starts is about this one");
            let arguments = vec![(PARAM_NAME, ParamValue::Text("b".to_owned()))];
            self.store.dispatch(Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Document(document), arguments, origin: RequestOrigin::FileManager });
            settle(self.ui);
            let mut started = self.executor.take().into_iter().filter_map(|effect| match effect {
                Effect::StartJob(request) if request.work.operation == OPERATION_EXTRACT => Some(request.id),
                _ => None,
            });
            started.next_back().expect("the app starts a job")
        }

        fn say(&self, message: Message) {
            self.store.inbox().post(message);
            settle(self.ui);
        }

        fn ask(&self, job: JobId, id: u64, question: JobPromptQuestion) {
            self.say(job_asks(job, JobPromptId(id), question));
        }

        /// Whatever still runs. What has been closed is deleted by the event loop only.
        ///
        /// Not at once: a `KIO::RenameDialog` has a thread of KIO's look at the file, and if the
        /// process ends in the middle of that it crashes on what its libraries have destroyed
        /// (docs/research/kde-binding.md, trap 20). A person cannot be so quick.
        fn quit(self) -> ExitCode {
            KdeApplication::run_after(self.ui, WHILE, KdeApplication::quit);
            self.app.run()
        }

        /// What the job has been told since.
        fn told(&self, job: JobId) -> Vec<JobCommand> {
            settle(self.ui);
            let commands = self.executor.take().into_iter().filter_map(|effect| match effect {
                Effect::CommandJob { job: other, command } if other == job => Some(command),
                _ => None,
            });
            commands.collect()
        }
    }

    fn conflict() -> JobPromptQuestion {
        let facts = |path: &str| JobFileFacts {
            label: JobItemLabel("shell.txt".to_owned()),
            path: Some(JobWirePath { os: JobWireOsString::Unix(path.into()), access_grant: None }),
            size: Some(1),
            modified: None,
        };
        JobPromptQuestion::Conflict { existing: facts("/dev/null"), incoming: facts("/shore/.diogenes-staging-1/shell.txt"), refused: None }
    }

    /// The same, after somebody has typed "..".
    fn conflict_again() -> JobPromptQuestion {
        let JobPromptQuestion::Conflict { existing, incoming, .. } = conflict() else { unreachable!("it is one") };
        let because = JobFailure { what: "That is the folder above.".to_owned(), to: None, remedy: None, way_past: None };
        JobPromptQuestion::Conflict { existing, incoming, refused: Some(JobRefusedName { typed: JobTypedName("..".to_owned()), because }) }
    }

    fn entry_failed() -> JobPromptQuestion {
        let error = JobFailure { what: "It is occupied.".to_owned(), to: None, remedy: None, way_past: None };
        JobPromptQuestion::EntryFailed { entry: JobItemLabel("shell.txt".to_owned()), error }
    }

    fn each_result_reaches_the_job(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.told(job);
        let answered = |id, answer| vec![JobCommand::Answer { prompt: JobPromptId(id), answer }];
        let conflicts = |choice, scope| JobPromptAnswer::Conflict { choice, scope };
        let failures = |choice, scope| JobPromptAnswer::EntryFailed { choice, scope };
        let (this, all) = (JobPromptScope::ThisOne, JobPromptScope::AllOfThisKind);

        let presses = [
            (conflict(), KdeRenameDialogResult::Skip.number(), conflicts(JobConflictChoice::Skip, this)),
            (conflict(), KdeRenameDialogResult::AutoSkip.number(), conflicts(JobConflictChoice::Skip, all)),
            (conflict(), KdeRenameDialogResult::Overwrite.number(), conflicts(JobConflictChoice::Overwrite, this)),
            (conflict(), KdeRenameDialogResult::OverwriteAll.number(), conflicts(JobConflictChoice::Overwrite, all)),
            // Nobody has typed here, and so it is the name that is taken.
            (conflict(), KdeRenameDialogResult::Rename { name: String::new() }.number(), JobPromptAnswer::KeepBothAs { name: JobTypedName("null".to_owned()) }),
            (conflict(), KdeRenameDialogResult::AutoRename.number(), conflicts(JobConflictChoice::KeepBoth, all)),
            (entry_failed(), KdeSkipDialogResult::Retry.number(), failures(JobEntryFailedChoice::Retry, this)),
            (entry_failed(), KdeSkipDialogResult::Skip.number(), failures(JobEntryFailedChoice::Skip, this)),
            (entry_failed(), KdeSkipDialogResult::AutoSkip.number(), failures(JobEntryFailedChoice::Skip, all)),
        ];
        for (id, (question, press, expected)) in (0..).zip(presses) {
            rig.ask(job, id, question);
            let [(dialog, _)] = &rig.app.questions()[..] else { panic!("one question is asked") };
            dialog.finish_with(rig.ui, press).unwrap();
            assert_eq!(rig.told(job), answered(id, expected));
        }
        // In the plan of this test, "Cancel" of a password stops nothing. A click on it, or Escape.
        rig.ask(job, 90, JobPromptQuestion::Password { for_entry: Some(JobItemLabel("<b>shell".to_owned())), attempt: 2 });
        rig.app.questions()[0].0.close(rig.ui).unwrap();
        assert_eq!(rig.told(job), answered(90, JobPromptAnswer::Dismissed));

        // What the job takes back is taken down, and answers nothing.
        rig.ask(job, 91, conflict());
        rig.say(job_takes_back(job, JobPromptId(91)));
        assert!(rig.app.questions().is_empty() && rig.told(job).is_empty());

        rig.ask(job, 92, conflict());
        rig.app.questions()[0].0.close(rig.ui).unwrap();
        assert_eq!(rig.told(job), [JobCommand::Cancel], "it is the end of the job, and no answer");
        assert!(rig.app.questions().is_empty());
        rig.quit()
    }

    /// 0036 section 4: in KDE's message box, each doubt under its own title; Escape stops the job.
    fn whether_to_go_ahead_is_asked(rig: Rig) -> ExitCode {
        /// `KMessageDialog::PrimaryAction`.
        const PRIMARY: i32 = 3;
        let job = rig.extract(&["/shore/first.zip"]);
        rig.told(job);
        let folders = |is_all| JobDoubt::ManyUnlistedFolders { entries: 2, folders: 71, is_all };
        let room = |free_files, free_bytes| JobDoubt::NotEnoughRoom { files: 2, folders: 71, bytes: Some(1500), free_files, free_bytes };
        for (id, (doubt, title)) in (0..).zip([(folders(true), "71"), (folders(false), "more than 71"), (room(None, Some(3)), "1.5 KiB into shore"), (room(Some(4), Some(2000)), "73 of first.zip, 4")]) {
            rig.ask(job, id, JobPromptQuestion::GoAhead { doubt });
            let [(dialog, _)] = &rig.app.questions()[..] else { panic!("one question is asked") };
            assert_eq!(dialog.window_title(rig.ui).unwrap(), title);
            dialog.finish_with(rig.ui, PRIMARY).unwrap();
            assert_eq!(rig.told(job), [JobCommand::Answer { prompt: JobPromptId(id), answer: JobPromptAnswer::GoAhead }]);
        }
        rig.ask(job, 9, JobPromptQuestion::GoAhead { doubt: folders(true) });
        rig.app.questions()[0].0.close(rig.ui).unwrap();
        assert_eq!(rig.told(job), [JobCommand::Cancel], "it is the end of the job, and no answer");
        assert!(rig.app.questions().is_empty());
        rig.quit()
    }

    fn a_refused_name_is_explained_first(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip", "/shore/second.zip"]);
        rig.told(job);
        let one = |rig: &Rig| match &rig.app.questions()[..] {
            [(dialog, window)] => (dialog.clone(), window.is_some()),
            others => panic!("one thing is asked, and not {others:?}"),
        };
        rig.ask(job, 1, conflict_again());
        let (explains, _) = one(&rig);
        // Escape, or its one button.
        explains.close(rig.ui).unwrap();
        settle(rig.ui);
        let (asks, is_in_the_window) = one(&rig);
        assert!(!asks.is_same_object(&explains) && is_in_the_window && asks.is_wanted_visible(rig.ui).unwrap());
        assert!(rig.told(job).is_empty(), "reading is no answer");
        asks.finish_with(rig.ui, KdeRenameDialogResult::AutoRename.number()).unwrap();
        assert!(matches!(rig.told(job)[..], [JobCommand::Answer { prompt: JobPromptId(1), answer: JobPromptAnswer::Conflict { choice: JobConflictChoice::KeepBoth, .. } }]));

        // Taken back while it is explained, nothing is asked after that.
        rig.ask(job, 2, conflict_again());
        rig.say(job_takes_back(job, JobPromptId(2)));
        assert!(rig.app.questions().is_empty() && rig.told(job).is_empty());

        // The document closes in between: it begins anew, in no window.
        rig.ask(job, 3, conflict_again());
        one(&rig).0.close(rig.ui).unwrap();
        settle(rig.ui);
        rig.store.dispatch(Intent::CloseRequested { documents: vec![first_document()] });
        settle(rig.ui);
        let (explains, is_in_a_window) = one(&rig);
        assert!(!is_in_a_window);
        explains.close(rig.ui).unwrap();
        settle(rig.ui);
        let (asks, is_in_a_window) = one(&rig);
        assert!(!is_in_a_window && asks.is_wanted_visible(rig.ui).unwrap());
        asks.close(rig.ui).unwrap();
        assert_eq!(rig.told(job), [JobCommand::Cancel]);
        rig.quit()
    }

    fn a_question_outlives_its_window(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip", "/shore/second.zip"]);
        rig.told(job);
        rig.ask(job, 1, conflict());
        let [window] = &rig.app.windows()[..] else { panic!("both are in one window") };
        let [(in_the_window, Some(asked_in))] = &rig.app.questions()[..] else { panic!("it is asked where the job's document is") };
        assert!(asked_in.is_same_object(window) && in_the_window.is_wanted_visible(rig.ui).unwrap());

        // Only its document goes. The window is another's now, and not the place to ask.
        rig.store.dispatch(Intent::CloseRequested { documents: vec![first_document()] });
        settle(rig.ui);
        assert_eq!(rig.app.windows().len(), 1);
        let [(by_itself, None)] = &rig.app.questions()[..] else { panic!("closing answers nothing: it is put again, in no window") };
        assert!(!by_itself.is_same_object(in_the_window) && by_itself.is_wanted_visible(rig.ui).unwrap());

        // Somebody may be in the middle of answering that one.
        rig.store.dispatch(Intent::CloseRequested { documents: documents(&rig.store) });
        settle(rig.ui);
        assert!(rig.app.windows().is_empty());
        assert!(matches!(&rig.app.questions()[..], [(still, None)] if still.is_same_object(by_itself)));
        assert!(rig.told(job).is_empty(), "closing told the job something");

        by_itself.finish_with(rig.ui, KdeRenameDialogResult::Overwrite.number()).unwrap();
        assert!(matches!(rig.told(job)[..], [JobCommand::Answer { .. }]));
        rig.quit()
    }

    fn a_window_closes_with_a_question(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.told(job);
        rig.ask(job, 1, entry_failed());
        assert!(matches!(rig.app.questions()[..], [(_, Some(_))]));
        assert!(rig.app.windows()[0].close(rig.ui).unwrap());
        settle(rig.ui);
        assert!(rig.app.windows().is_empty());
        let [(by_itself, None)] = &rig.app.questions()[..] else { panic!("it is put again, in no window") };
        assert!(by_itself.is_wanted_visible(rig.ui).unwrap());
        assert!(rig.told(job).is_empty(), "closing told the job something");
        rig.quit()
    }

    fn a_question_goes_along_with_its_tab(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip", "/shore/second.zip"]);
        rig.told(job);
        rig.ask(job, 1, conflict());
        // Shows the tab it is about, which is what is detached.
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip"]);
        choose(rig.ui, &rig.app.windows()[0], "detach_tab");
        let [_, detached] = &rig.app.windows()[..] else { panic!("the tab has a window of its own") };
        let [(asked, Some(asked_in))] = &rig.app.questions()[..] else { panic!("it is asked in a window") };
        assert!(asked_in.is_same_object(detached), "the question stayed where its document is no more");
        assert!(asked.is_wanted_visible(rig.ui).unwrap());
        assert!(rig.told(job).is_empty(), "detaching told the job something");
        rig.quit()
    }

    /// Runs `then` in the event loop after a while. Returns what time it was then.
    fn later(ui: KdeUiThread, wait: Duration, then: impl FnOnce(KdeUiThread) + 'static) -> Rc<Cell<Option<Instant>>> {
        let done = Rc::new(Cell::new(None));
        let noted = Rc::clone(&done);
        KdeApplication::run_after(ui, wait, move |ui| {
            noted.set(Some(Instant::now()));
            then(ui);
        });
        done
    }

    const WHILE: Duration = Duration::from_millis(700);

    fn a_quit_from_outside_loses_no_job(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip", "/shore/second.zip"]);
        let Rig { ui, app, store, executor } = rig;
        KdeUiThreadWaker::new(ui, KdeApplication::ask_to_quit_as_from_outside).wake();
        let ended = later(ui, WHILE, {
            let store = store.clone();
            move |_ui| {
                assert!(documents(&store).is_empty(), "with several tabs too, nobody is asked");
                store.inbox().post(job_completed(job, 0));
            }
        });
        let status = app.run();
        assert!(ended.get().is_some(), "the app ended before its job");
        let stopped = executor.take().into_iter().any(|effect| matches!(effect, Effect::CommandJob { job: other, .. } if other == job));
        assert!(!stopped, "the job was told something, and was to be left alone");
        status
    }

    fn a_job_that_stops_keeps_the_app(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.store.dispatch(Intent::JobControlRequested { job, control: diogenes_store::job::JobControl::Cancel });
        settle(rig.ui);
        assert_eq!(rig.told(job), [JobCommand::Cancel], "once, though what shows it was told as well");
        let Rig { ui, app, store, .. } = rig;
        for window in app.windows() {
            window.close(ui).unwrap();
        }
        let ended = later(ui, WHILE, {
            let store = store.clone();
            move |_ui| {
                store.inbox().post(job_is(job, JobState::CleaningUp));
                store.inbox().post(job_cancelled(job));
            }
        });
        let status = app.run();
        assert!(ended.get().is_some(), "the app ended before the job had cleaned up");
        status
    }

    fn a_listing_keeps_nothing(rig: Rig) -> ExitCode {
        open_from_outside(rig.ui, &rig.store, &["/dead/first.zip"]);
        let is_listed = rig.store.with(|store| store.view().jobs().filter(|(_, job)| job.ending.is_none()).count());
        assert_eq!(is_listed, 1);
        assert!(rig.store.with(|store| store.view().prompts().all(|(_, question)| !matches!(question, PromptQuestion::Job { .. }))));
        let Rig { ui, app, .. } = rig;
        let windows = app.windows();
        KdeUiThreadWaker::new(ui, move |ui| assert!(windows[0].close(ui).unwrap())).wake();
        let never = later(ui, Duration::from_secs(20), |_ui| {});
        let status = app.run();
        assert!(never.get().is_none(), "the app stayed for a listing that never ends");
        status
    }

    fn renamed(count: u64) -> JobAccount {
        JobAccount::of(vec![JobAccountPart { cause: JobAccountCause::RenamedByRule, count, named: vec![] }])
    }

    fn kept(count: u64) -> JobAccount {
        JobAccount::of(vec![JobAccountPart { cause: JobAccountCause::KeptExistingAsChosen, count, named: vec![] }])
    }

    impl Rig {
        /// What the page in front of this window says of a job that has ended.
        fn says(&self, window: usize) -> Option<String> {
            Some(self.app.windows_and_tabs()[window].job_ended.as_ref()?.message_text(self.ui).unwrap())
        }

        fn is_put_away(&self, job: JobId) -> bool {
            self.store.with(|store| store.view().job(job).unwrap().put_away)
        }
    }

    fn a_page_tells_how_its_jobs_ended(rig: Rig) -> ExitCode {
        let first = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(first, account_of_damaged(1, ["shell.txt".to_owned()])));
        assert_eq!((rig.says(0).as_deref(), rig.app.questions().len()), (Some("One is missing."), 0));
        let second = rig.extract(&["/shore/first.zip"]);
        assert_eq!(rig.says(0).as_deref(), Some("One is missing."), "it stays while another runs");
        rig.say(job_accounted_for(second, renamed(1)));
        assert_eq!(rig.says(0).as_deref(), Some("One has another name."));

        let close = || {
            rig.app.windows_and_tabs()[0].job_ended.as_ref().unwrap().close_message(rig.ui).unwrap();
            let until = Instant::now() + Duration::from_secs(1);
            while Instant::now() < until {
                settle(rig.ui);
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        close();
        assert_eq!((rig.says(0).as_deref(), rig.is_put_away(first), rig.is_put_away(second)), (Some("One is missing."), false, true));
        close();
        assert_eq!((rig.says(0), rig.is_put_away(first)), (None, true));
        ExitCode::SUCCESS
    }

    fn what_was_chosen_is_told_until_the_next(rig: Rig) -> ExitCode {
        let first = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(first, account_of_damaged(2, [])));
        let second = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(second, kept(3)));
        assert_eq!(rig.says(0).as_deref(), Some("3 were kept."));
        let third = rig.extract(&["/shore/first.zip"]);
        assert_eq!(rig.says(0).as_deref(), Some("2 are missing."), "nobody has closed that one yet");
        rig.say(job_completed(third, 0));
        assert_eq!(rig.says(0).as_deref(), Some("2 are missing."), "all is well with the last, and nothing is said of it");
        ExitCode::SUCCESS
    }

    fn a_job_without_a_window_reports_by_itself(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        assert_eq!(rig.app.windows().len(), 0);
        rig.say(job_accounted_for(job, account_of_damaged(1, ["shell.txt".to_owned()])));
        let [report] = &rig.app.told()[..] else { panic!("one box says it") };
        assert_eq!(report.window_title(rig.ui).unwrap(), "Collecting");
        // While it is open the app is there, though nothing else is.
        assert_eq!(rig.app.windows().len(), 0);
        ExitCode::SUCCESS
    }

    fn an_end_goes_along_with_its_tab(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip", "/shore/second.zip"]);
        rig.app.windows_and_tabs()[0].tabs.show_tab(rig.ui, 0).unwrap();
        settle(rig.ui);
        choose(rig.ui, &rig.app.windows()[0], "detach_tab");
        rig.say(job_accounted_for(job, account_of_damaged(1, [])));
        assert_eq!(rig.app.windows_and_tabs().iter().map(|window| window.documents.contains(&first_document())).collect::<Vec<_>>(), [false, true]);
        assert_eq!((rig.says(0), rig.says(1).as_deref()), (None, Some("One is missing.")));
        ExitCode::SUCCESS
    }

    fn leftovers_are_told_once(rig: Rig) -> ExitCode {
        let place = JobWirePath { os: JobWireOsString::Unix(b"/shore/<b>x".to_vec()), access_grant: None };
        // Before there is a window at all.
        rig.store.inbox().post(Message::EarlierRunSwept { finding: JobSweepFinding::CouldNotRemove { job: JobId(7), left: vec![(place, "It is occupied.".to_owned())] } });
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip"]);
        open_from_outside(rig.ui, &rig.store, &["/shore/second.zip"]);
        let told = || rig.app.leftovers().iter().map(|message| message.message_text(rig.ui).unwrap()).collect::<Vec<_>>();
        assert_eq!((rig.app.windows().len(), told().len()), (2, 1));
        assert!(told()[0].contains("<b>Left behind</b>") && told()[0].contains("/shore/&lt;b&gt;x") && told()[0].contains("Tried again."), "{:?}", told());
        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        assert_eq!((rig.app.windows().len(), told().len()), (1, 1));
        ExitCode::SUCCESS
    }

    fn plan_with_jobs() -> KdePlan {
        let button = |text| KdeGuiItem::Custom { label: PlanLabel::platform(text), icon: None };
        let job = |operation| KdeJobPlan {
            operation,
            activity: PlanLabel::platform("Collecting"),
            about_label: PlanLabel::platform("Shore"),
            destination_label: PlanLabel::platform("Destination"),
            with_window: Cow::Borrowed(&[KdeJobSurface::KioJobTracker, KdeJobSurface::WindowJobTracker]),
            without_window: Cow::Borrowed(&[KdeJobSurface::KioJobTracker]),
            reports_progress_immediately: true,
            because: BECAUSE,
        };
        let mut plan = plan(KdeActionEffect::CloseWindow);
        plan.catalog_actions = Cow::Owned(vec![KdeCatalogActionPlan {
            name: KdeActionName(Cow::Borrowed("detach_tab")),
            made_by: KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label: PlanLabel::platform("Detach Tab"), icon: None, keys_of: None, default_shortcuts: Cow::Borrowed(&[]) }),
            effect: KdeActionEffect::DetachTab,
            because: BECAUSE,
        }]);
        plan.jobs = Cow::Owned(vec![job(OPERATION_OPEN), job(OPERATION_EXTRACT)]);
        plan.job_questions.name_taken.cancel = KdeJobQuestionCancel::StopJob;
        plan.windows.to_mut()[0].housing = Some(KdeWindowHousingPlan {
            housing: KdeHousing::Tabs(KdeTabsPlan {
                placement: DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow },
                detach: KdeActionName(Cow::Borrowed("detach_tab")),
                merge_all: KdeActionName(Cow::Borrowed("merge_all_windows")),
                tab_menu: Cow::Borrowed(&[]),
                before_closing_several: KdeBeforeClosingSeveral::Ask(KdeCloseSeveralPlan {
                    title: PlanLabel::platform("Confirm Close"),
                    message: PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("Close all of them?") }, shows_final_full_stop: true },
                    close_window: button("Close Window"),
                    close_tab: button("Close Current Tab"),
                    do_not_ask_again: PlanLabel::platform("Do not ask again"),
                    remembered_as: Cow::Borrowed("CloseWindowWithSeveralTabs"),
                    because: BECAUSE,
                }),
            }),
            because: BECAUSE,
        });
        plan
    }
}
