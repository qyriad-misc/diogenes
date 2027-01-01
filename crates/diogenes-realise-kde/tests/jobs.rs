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

    use diogenes_kde_toolkit::{KdeApplication, KdeDialogMethods, KdeMessageWidgetMethods, KdeQtParented, KdeRenameDialogResult, KdeSkipDialogResult, KdeTabWidgetMethods, KdeMessageKind, KdeSeen, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, press_seen_button, qt, what_is_seen_in};
    use diogenes_plan::kde::{
        KdeActionEffect, KdeBeforeClosingSeveral, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction, KdeCloseSeveralPlan, KdeGuiItem, KdeHousing, KdeJobPlan, KdeJobQuestionCancel, KdeJobSurface, KdePlan, KdeTabsPlan, KdeWindowHousingPlan,
        KdeActionName,
    };
    use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, PlanLabel, PlanMessage, PlanMessageText};
    use diogenes_realise_kde::KdeRealisedApp;
    use diogenes_store::job::{
        JobAccount, JobAccountCause, JobAccountClass, JobAccountFate, JobAccountItem, JobAccountPart, JobCommand, JobConflictChoice, JobConflictPolicy, JobDoubt, JobEntryFailedChoice, JobFailure, JobFileFacts, JobFileKind, JobId, JobInPlace, JobItemLabel, JobLeftBecause, JobLeftPlace, JobPromptAnswer, JobPromptId, JobPromptQuestion,
        JobPromptRoute, JobPromptScope, JobRefusedName, JobState, JobSweepFinding, JobTypedName, JobWireOsString, JobWirePath,
    };
    use diogenes_store::testing::{account_of_damaged, job_accounted_for, OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_NAME, RecordingApplication, RecordingExecutor, CountingWaker, SYNTHETIC_APP, job_asks, job_cancelled, job_cancelled_having_finished, job_cancelled_leaving, job_completed, job_has_listed, job_is, job_takes_back, job_worker_died};
    use diogenes_store::{
        AppState, DocumentId, DocumentLocation, Effect, Intent, JobWork, JobWorkEntries, JobWorkKind, Message, OperationSubject, ParamValue, PromptQuestion, RequestOrigin, Store, StoreHandle, StoreInbox,
        StoreInstanceNonce, StoreState, StoreTuning,
    };
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, Platform, SceneDeclaration};

    use crate::app::{BECAUSE, QUIT, SCENE, TAB_NAMES, choose, documents, open_from_outside, plan, settle, start_with};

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
        ("a name that looks like markup stands in a question as it is", a_name_that_looks_like_markup_is_asked_about_as_it_is),
        ("a name that was refused is explained first, and then asked for again", a_refused_name_is_explained_first),
        ("a job's question outlives its window, and is put again in none", a_question_outlives_its_window),
        ("a window that closes with a job's question in it does not answer it", a_window_closes_with_a_question),
        ("a job's question goes along with a tab that is detached", a_question_goes_along_with_its_tab),
        ("a quit from outside closes every tab unasked, and the job keeps the app", a_quit_from_outside_loses_no_job),
        ("a job that was told to stop keeps the app until it has", a_job_that_stops_keeps_the_app),
        ("a listing that never ends keeps nothing", a_listing_keeps_nothing),
        ("a page tells how its jobs ended, the newest first, until somebody has closed that", a_page_tells_how_its_jobs_ended),
        ("what was kept as chosen is told until another job begins", what_was_chosen_is_told_until_the_next),
        ("what a cancelled job had finished stays in its page, also if the next extraction has begun before", what_was_finished_is_told_until_it_is_closed),
        ("what a cancelled job had finished comes before what it left unfinished, in one box", what_was_finished_comes_before_what_was_not),
        ("the folder of what a cancelled job had finished is gone, and KDE says so", the_folder_of_what_was_finished_is_gone),
        ("a job whose window has gone reports by itself", a_job_without_a_window_reports_by_itself),
        ("a job ends while its tab gets a window of its own", an_end_goes_along_with_its_tab),
        ("a page has for each end the words and the colour of what became of the things", each_end_has_its_own_words),
        ("the report is of the job whose details were asked for, and has each thing with its reason", the_report_is_of_that_job),
        ("a report without a window keeps the app until it has been read, and no longer", a_report_keeps_the_app_until_it_is_read),
        ("two jobs end in one turn, and each is told", two_jobs_end_at_once),
        ("a job ends while the message about another is being closed", a_job_ends_as_another_is_put_away),
        ("a report outlives the archive that it is about, and the window it was over takes it along", a_report_and_its_archive),
        ("a quit from outside closes a report with the window that it is over", a_quit_closes_a_report_over_its_window),
        ("a report without a window is read before a quit from outside ends the app", a_quit_and_a_report_without_a_window),
        ("a job that failed says so, and of which archive", a_job_that_failed_says_so),
        ("jobs that failed without a window are told apart by their titles", a_job_that_failed_without_a_window_is_told_by_its_title),
        ("what an earlier run left is above the tabs, and goes to another window with its own", leftovers_are_told_once),
        ("a leftover that somebody has put away stays away, and the others stay", a_leftover_is_put_away),
        ("a leftover on a disk that is away offers no folder", a_leftover_on_a_disk_that_is_away_offers_no_folder),
        ("a folder that is gone by the time it is asked for is told of over the window", a_folder_that_is_gone_is_told_of),
    ];

    /// The app, and the end of the wire where its workers would be.
    #[derive(Debug)]
    struct Rig {
        ui: KdeUiThread,
        app: KdeRealisedApp,
        store: StoreHandle,
        executor: RecordingExecutor,
    }

    /// So many jobs work on `/shore/first.zip`, and those that are started after them each on one of the others.
    const USUAL_JOBS: usize = 9;
    const LOOK_LIKE_MARKUP: [&str; 2] = ["/shore/<b>x.zip", "/shore/a&b.zip"];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| {
            let executor = RecordingExecutor::default();
            // Each document opened has one listing, and each `extract` below starts one of these.
            let jobs = (0..USUAL_JOBS).map(|_| extraction()).chain(LOOK_LIKE_MARKUP.map(|path| JobWork { archive: DocumentLocation::File(path.into()), ..extraction() }));
            let app = RecordingApplication { lists_for: Some(OPERATION_OPEN), jobs_on_perform: jobs.collect(), ..Default::default() };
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
            kind: JobFileKind::File,
            path: Some(JobWirePath { os: JobWireOsString::Unix(path.into()), access_grant: None }),
            size: Some(1),
            modified: None,
        };
        JobPromptQuestion::Conflict { existing: facts("/dev/null"), incoming: facts("/shore/.diogenes-staging-1/shell.txt"), refused: None }
    }

    /// The same, where a folder has the name.
    fn conflict_with_a_folder() -> JobPromptQuestion {
        let JobPromptQuestion::Conflict { existing, incoming, refused } = conflict() else { unreachable!("it is one") };
        JobPromptQuestion::Conflict { existing: JobFileFacts { kind: JobFileKind::Folder, ..existing }, incoming, refused }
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
        // Nothing offers to overwrite a folder.
        for (id, question, title, is_offered) in [(80, conflict(), "File Already Exists", true), (81, conflict_with_a_folder(), "Already Exists as Folder", false)] {
            rig.ask(job, id, question);
            let [(dialog, _)] = &rig.app.questions()[..] else { panic!("one question is asked") };
            assert!(dialog.window_title(rig.ui).unwrap().starts_with(title), "{:?}", dialog.window_title(rig.ui));
            let seen = what_is_seen_in(rig.ui, dialog).unwrap();
            assert_eq!(seen.iter().any(|seen| matches!(seen, KdeSeen::Button { text } if text.contains("Overwrite"))), is_offered, "{seen:?}");
            dialog.finish_with(rig.ui, KdeRenameDialogResult::Skip.number()).unwrap();
            assert_eq!(rig.told(job), answered(id, conflicts(JobConflictChoice::Skip, this)));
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
            // Which job it is stands above what is said of it, and its operation says what going on is (0051).
            let seen = what_is_seen_in(rig.ui, dialog).unwrap();
            assert!(seen.iter().any(|seen| format!("{seen:?}").contains("Collecting at first.zip\\n\\n")), "{seen:?}");
            assert!(seen.iter().any(|seen| matches!(seen, KdeSeen::Button { text } if text == "C&ollect Anyway")), "{seen:?}");
            assert_eq!(buttons(&seen).len(), 2, "{seen:?}");
            dialog.finish_with(rig.ui, PRIMARY).unwrap();
            assert_eq!(rig.told(job), [JobCommand::Answer { prompt: JobPromptId(id), answer: JobPromptAnswer::GoAhead }]);
        }
        rig.ask(job, 9, JobPromptQuestion::GoAhead { doubt: folders(true) });
        rig.app.questions()[0].0.close(rig.ui).unwrap();
        assert_eq!(rig.told(job), [JobCommand::Cancel], "it is the end of the job, and no answer");
        assert!(rig.app.questions().is_empty());
        rig.quit()
    }

    /// The archive's name stands in the text of the box, which Qt reads as markup if it looks like that.
    fn a_name_that_looks_like_markup_is_asked_about_as_it_is(rig: Rig) -> ExitCode {
        let room = JobDoubt::NotEnoughRoom { files: 2, folders: 71, bytes: Some(1500), free_files: None, free_bytes: Some(3) };
        for _ in 0..USUAL_JOBS {
            rig.extract(&["/shore/first.zip"]);
        }
        let shown_as = [
            "<p style=\"white-space:pre-wrap\">Collecting at &lt;b&gt;x.zip<br/><br/>",
            // Nothing in it that Qt takes for markup, so that it stays what it is.
            "Collecting at a&b.zip\n\n",
        ];
        for (path, text) in LOOK_LIKE_MARKUP.into_iter().zip(shown_as) {
            let job = rig.extract(&["/shore/first.zip"]);
            rig.told(job);
            rig.ask(job, 0, JobPromptQuestion::GoAhead { doubt: room });
            let [(dialog, _)] = &rig.app.questions()[..] else { panic!("one question is asked") };
            let seen = what_is_seen_in(rig.ui, dialog).unwrap();
            assert!(seen.iter().any(|seen| matches!(seen, KdeSeen::Label { text: shown, .. } if shown.starts_with(text))), "{path}: {seen:?}");
            dialog.close(rig.ui).unwrap();
            assert_eq!(rig.told(job), [JobCommand::Cancel]);
        }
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

    /// The parts of a job's account, in the order of the classes: for each how many, and the names of some.
    fn account(parts: &[(JobAccountCause, u64, &[&str])]) -> JobAccount {
        let part = |&(cause, count, named): &(JobAccountCause, u64, &[&str])| {
            let fate = |item: &str| match cause.class() {
                JobAccountClass::CalledOtherwise => JobAccountFate::NowAt(JobWireOsString::Unix(format!("_{item}").into_bytes())),
                _ => JobAccountFate::NotThere(JobFailure { what: format!("“{item}”: {cause:?}."), to: None, remedy: Some("Try again.".to_owned()), way_past: None }),
            };
            JobAccountPart { cause, count, named: named.iter().map(|item| JobAccountItem { item: JobItemLabel((*item).to_owned()), fate: fate(item) }).collect() }
        };
        JobAccount::of(parts.iter().map(part).collect())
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

        /// The buttons of that, and what kind of a message it is.
        fn offers(&self, window: usize) -> (Vec<String>, Option<KdeMessageKind>) {
            let message = self.app.windows_and_tabs()[window].job_ended.clone().expect("it says something");
            (buttons(&what_is_seen_in(self.ui, &message).unwrap()), message.message_kind(self.ui).unwrap())
        }

        /// The texts of the boxes that tell how a job ended, and the items in their lists.
        fn boxes(&self) -> Vec<(Vec<String>, Vec<String>)> {
            let read = |dialog| {
                let seen = what_is_seen_in(self.ui, dialog).unwrap();
                let texts = seen.iter().filter_map(|seen| if let KdeSeen::Label { text, .. } = seen { Some(text.clone()) } else { None });
                let items = seen.iter().flat_map(|seen| if let KdeSeen::List { items } = seen { items.clone() } else { Vec::new() });
                (texts.collect(), items.collect())
            };
            self.app.told().iter().map(read).collect()
        }

        fn close_message(&self) {
            self.app.windows_and_tabs()[0].job_ended.as_ref().unwrap().close_message(self.ui).unwrap();
            self.settle_for(Duration::from_secs(1));
        }

        /// For what KDE moves out of sight in its own time.
        fn settle_for(&self, wait: Duration) {
            let until = Instant::now() + wait;
            while Instant::now() < until {
                settle(self.ui);
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        fn is_put_away(&self, job: JobId) -> bool {
            self.store.with(|store| store.view().job(job).unwrap().put_away)
        }
    }

    /// Its buttons, but for the one that closes it, which shows an icon alone.
    fn buttons(seen: &[KdeSeen]) -> Vec<String> {
        seen.iter().filter_map(|seen| if let KdeSeen::Button { text } = seen { Some(text.replace('&', "")) } else { None }).filter(|text| text != "Close").collect()
    }

    /// 0033 section 4: what was kept because somebody chose that is never said to be left out, and nothing else is said to be as chosen.
    fn each_end_has_its_own_words(rig: Rig) -> ExitCode {
        use JobAccountCause::*;
        use KdeMessageKind::{Information, Warning};
        let ends = [
            (account(&[(Damaged, 1, &["a"])]), "One is missing.", true, Warning),
            (account(&[(Damaged, 1, &[]), (TakenAndNobodyAsked, 1, &[])]), "2 are missing.", false, Warning),
            (account(&[(IncompleteFileLeft, 1, &["a"])]), "One is unfinished.", true, Warning),
            (account(&[(IncompleteFileLeft, 2, &["a"])]), "2 are unfinished.", true, Warning),
            (account(&[(RenamedByRule, 1, &["a"])]), "One has another name.", true, Information),
            (account(&[(RenamedBecauseTaken, 2, &[]), (FoldersMerged, 1, &[])]), "3 have other names.", false, Information),
            (account(&[(KeptExistingAsChosen, 1, &[])]), "One was kept.", false, Information),
            (account(&[(KeptExistingAsChosen, 4, &[])]), "4 were kept.", false, Information),
            (
                account(&[(Damaged, 1, &["a"]), (IncompleteFileLeft, 2, &["b"]), (RenamedByRule, 3, &["c"]), (KeptExistingAsChosen, 1, &[])]),
                "One is missing. 2 are unfinished. 3 have other names. One was kept.",
                true,
                Warning,
            ),
        ];
        for (account, says, has_details, kind) in ends {
            let job = rig.extract(&["/shore/first.zip"]);
            rig.say(job_accounted_for(job, account));
            let details: &[&str] = if has_details { &["Details"] } else { &[] };
            assert_eq!(rig.says(0).as_deref(), Some(says));
            assert_eq!(rig.offers(0), (details.iter().map(ToString::to_string).collect(), Some(kind)), "{says}");
        }
        assert!(rig.boxes().is_empty(), "its page has said it");
        rig.quit()
    }

    fn the_report_is_of_that_job(rig: Rig) -> ExitCode {
        use JobAccountCause::*;
        let first = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(first, account(&[(Damaged, 3, &["fern", "<b>moss"]), (IncompleteFileLeft, 1, &["reed"]), (RenamedByRule, 1, &["aux"]), (KeptExistingAsChosen, 1, &[])])));
        let second = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(second, account(&[(NeedsPassword, 1, &["kelp"])])));
        let press_details = || {
            let message = rig.app.windows_and_tabs()[0].job_ended.clone().unwrap();
            assert!(press_seen_button(rig.ui, &message, "Details").unwrap());
            settle(rig.ui);
        };

        press_details();
        let of_the_second = (vec!["Not everything in first.zip:".to_owned()], vec!["One is missing.".to_owned(), "kelp\n“kelp”: NeedsPassword.\nTry again.".to_owned()]);
        assert_eq!(rig.boxes(), [of_the_second]);
        assert_eq!(rig.app.told()[0].window_title(rig.ui).unwrap(), "More on first.zip");
        rig.app.told()[0].close(rig.ui).unwrap();
        assert!(!rig.is_put_away(second), "to read it is not to put it away");

        // Then the older one's, though it is not the last.
        rig.close_message();
        press_details();
        let of_the_first = [
            "3 are missing.",
            "fern\n“fern”: Damaged.\nTry again.",
            "<b>moss\n“<b>moss”: Damaged.\nTry again.",
            "One more.",
            "One is unfinished.",
            "reed\n“reed”: IncompleteFileLeft.\nTry again.",
            "One has another name.",
            "aux\nNow _aux.",
            "One was kept.",
        ];
        assert_eq!(rig.boxes().iter().map(|(_, items)| items.clone()).collect::<Vec<_>>(), [of_the_first]);
        rig.quit()
    }

    fn a_page_tells_how_its_jobs_ended(rig: Rig) -> ExitCode {
        let first = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(first, account_of_damaged(1, ["shell.txt".to_owned()])));
        assert_eq!((rig.says(0).as_deref(), rig.app.questions().len()), (Some("One is missing."), 0));
        let second = rig.extract(&["/shore/first.zip"]);
        assert_eq!(rig.says(0).as_deref(), Some("One is missing."), "it stays while another runs");
        rig.say(job_accounted_for(second, renamed(1)));
        assert_eq!(rig.says(0).as_deref(), Some("One has another name."));

        rig.close_message();
        assert_eq!((rig.says(0).as_deref(), rig.is_put_away(first), rig.is_put_away(second)), (Some("One is missing."), false, true));
        rig.close_message();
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

    fn finished(things: u64, may_be_more: bool) -> JobInPlace {
        JobInPlace { things, may_be_more }
    }

    fn unfinished() -> Vec<JobWirePath> {
        vec![JobWirePath { os: JobWireOsString::Unix(b"/shore/.staging".to_vec()), access_grant: None }]
    }

    /// 0070 section 6. Somebody took the wrong folder, cancels, and begins again while the first still says that it cleans up.
    fn what_was_finished_is_told_until_it_is_closed(rig: Rig) -> ExitCode {
        let first = rig.extract(&["/shore/first.zip"]);
        rig.say(job_is(first, JobState::CleaningUp));
        let second = rig.extract(&["/shore/first.zip"]);
        rig.say(job_cancelled_having_finished(first, finished(412, false), vec![]));
        let told = (Some("412 were finished.".to_owned()), (vec!["Open Folder".to_owned()], Some(KdeMessageKind::Information)));
        assert_eq!((rig.says(0), rig.offers(0)), told, "the other still runs");
        rig.say(job_completed(second, 0));
        assert_eq!((rig.says(0), rig.offers(0), rig.boxes().len()), (told.0, told.1, 0), "both have ended, and no box comes");

        // Each of the other ways to say it, and one that needs attention for another reason in between.
        for (in_place, says) in [(finished(1, false), "One was finished."), (finished(3, true), "Some were finished."), (finished(0, true), "Some may have been finished.")] {
            let job = rig.extract(&["/shore/first.zip"]);
            rig.say(job_cancelled_having_finished(job, in_place, vec![]));
            assert_eq!(rig.says(0).as_deref(), Some(says));
        }
        let incomplete = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(incomplete, account_of_damaged(1, ["shell.txt".to_owned()])));
        assert_eq!(rig.offers(0).0, ["Details"]);
        rig.close_message();
        assert_eq!((rig.says(0).as_deref(), rig.offers(0).0), (Some("Some may have been finished."), vec!["Open Folder".to_owned()]), "the next has its own button");
        for left in ["Some were finished.", "One was finished.", "412 were finished."] {
            rig.close_message();
            assert_eq!(rig.says(0).as_deref(), Some(left));
        }
        rig.close_message();
        assert_eq!((rig.says(0), rig.is_put_away(first)), (None, true));
        let last = rig.extract(&["/shore/first.zip"]);
        rig.say(job_cancelled(last));
        assert_eq!(rig.says(0), None, "it is known to have left nothing");
        ExitCode::SUCCESS
    }

    /// Without a page there is the same box, and none for what is finished alone (0070 section 4).
    fn what_was_finished_comes_before_what_was_not(rig: Rig) -> ExitCode {
        let (job, [with_a_box, without]) = (rig.extract(&["/shore/first.zip"]), [(); 2].map(|()| rig.extract(&["/shore/first.zip"])));
        let says_both = |rig: &Rig| {
            let [(texts, _)] = &rig.boxes()[..] else { panic!("one box says it: {:?}", rig.boxes()) };
            assert!(texts[0].starts_with("first.zip: 2 were finished. Unfinished files were left in"), "{texts:?}");
        };
        rig.say(job_cancelled_having_finished(job, finished(2, false), unfinished()));
        says_both(&rig);
        assert_eq!(rig.says(0), None, "the page does not say it too");
        rig.app.told()[0].close(rig.ui).unwrap();
        settle(rig.ui);

        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        rig.say(job_cancelled_having_finished(without, finished(412, false), vec![]));
        assert_eq!((rig.app.windows().len(), rig.boxes().len()), (0, 0), "a window that comes by itself is louder than the fact");
        rig.say(job_cancelled_having_finished(with_a_box, finished(2, false), unfinished()));
        says_both(&rig);
        rig.quit()
    }

    /// KDE's box, as for what an earlier run left behind.
    fn the_folder_of_what_was_finished_is_gone(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.say(job_cancelled_having_finished(job, finished(412, false), vec![]));
        // KDE has a window of its own for the job that lists it, and that is another window too.
        let listings: Vec<_> = rig.store.with(|store| store.view().jobs().filter(|(_, job)| job.ending.is_none()).map(|(id, _)| id).collect());
        for listing in listings {
            rig.say(job_has_listed(listing, 0));
            rig.say(job_completed(listing, 0));
        }
        let (message, ours) = (rig.app.windows_and_tabs()[0].job_ended.clone().unwrap(), rig.app.windows()[0].upcast());
        let is_told = Rc::new(Cell::new(false));
        look_for_a_box(rig.ui, ours, Rc::clone(&is_told), 50);
        KdeApplication::run_after(rig.ui, Duration::ZERO, move |ui| assert!(press_seen_button(ui, &message, "Open Folder").unwrap()));
        let status = rig.app.run();
        assert!(is_told.get(), "nobody was told");
        status
    }

    fn a_job_without_a_window_reports_by_itself(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        assert_eq!(rig.app.windows().len(), 0);
        rig.say(job_accounted_for(job, account_of_damaged(1, ["shell.txt".to_owned()])));
        let [report] = &rig.app.told()[..] else { panic!("one box says it") };
        assert_eq!(report.window_title(rig.ui).unwrap(), "More on first.zip");
        let named = rig.boxes()[0].0.iter().any(|text| text == "Not everything in first.zip:");
        assert!(named && rig.app.windows().is_empty(), "nothing else says which archive it is about: {:?}", rig.boxes());
        ExitCode::SUCCESS
    }

    /// Nothing but the box is left of the app then.
    fn a_report_keeps_the_app_until_it_is_read(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.app.windows()[0].close(rig.ui).unwrap();
        rig.say(job_accounted_for(job, account_of_damaged(1, ["shell.txt".to_owned()])));
        let [report] = &rig.app.told()[..] else { panic!("one box says it") };
        let (report, Rig { ui, app, .. }) = (report.clone(), rig);
        let read = later(ui, WHILE, move |ui| assert!(report.close(ui).unwrap()));
        let never = later(ui, Duration::from_secs(20), |_ui| {});
        let status = app.run();
        assert!(read.get().is_some(), "the app ended before anybody had read it");
        assert!(never.get().is_none(), "it has been read, nothing is left, and the app stayed");
        status
    }

    fn two_jobs_end_at_once(rig: Rig) -> ExitCode {
        let first = rig.extract(&["/shore/first.zip"]);
        let second = rig.extract(&["/shore/first.zip"]);
        rig.store.inbox().post(job_accounted_for(first, account_of_damaged(1, ["shell.txt".to_owned()])));
        rig.say(job_accounted_for(second, renamed(1)));
        assert_eq!(rig.says(0).as_deref(), Some("One has another name."));
        rig.close_message();
        assert_eq!((rig.says(0).as_deref(), rig.is_put_away(first), rig.is_put_away(second)), (Some("One is missing."), false, true));

        // Without a window each has a report of its own.
        let jobs = [rig.extract(&["/shore/first.zip"]), rig.extract(&["/shore/first.zip"])];
        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        rig.store.inbox().post(job_accounted_for(jobs[0], account_of_damaged(1, ["shell.txt".to_owned()])));
        rig.say(job_accounted_for(jobs[1], account_of_damaged(2, ["pearl.txt".to_owned()])));
        assert_eq!(rig.boxes().iter().map(|(_, items)| items[0].as_str()).collect::<Vec<_>>(), ["One is missing.", "2 are missing."]);
        rig.app.told()[0].close(rig.ui).unwrap();
        assert_eq!(rig.boxes().iter().map(|(_, items)| items[0].as_str()).collect::<Vec<_>>(), ["2 are missing."]);
        rig.quit()
    }

    /// KDE takes a quarter of a second to move a message out of sight, and until then it is about the job that somebody has closed (0033 no. 34).
    fn a_job_ends_as_another_is_put_away(rig: Rig) -> ExitCode {
        let [first, second] = [(); 2].map(|()| rig.extract(&["/shore/first.zip"]));
        rig.say(job_accounted_for(first, account_of_damaged(1, ["shell.txt".to_owned()])));
        rig.app.windows_and_tabs()[0].job_ended.as_ref().unwrap().close_message(rig.ui).unwrap();
        rig.say(job_accounted_for(second, renamed(1)));
        rig.settle_for(Duration::from_secs(1));
        assert_eq!((rig.says(0).as_deref(), rig.is_put_away(first), rig.is_put_away(second)), (Some("One has another name."), true, false));
        rig.quit()
    }

    fn a_report_and_its_archive(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip", "/shore/second.zip"]);
        rig.app.windows_and_tabs()[0].tabs.show_tab(rig.ui, 0).unwrap();
        settle(rig.ui);
        rig.say(job_accounted_for(job, account_of_damaged(1, ["shell.txt".to_owned()])));
        let message = rig.app.windows_and_tabs()[0].job_ended.clone().unwrap();
        assert!(press_seen_button(rig.ui, &message, "Details").unwrap());
        settle(rig.ui);
        let before = rig.boxes();
        assert_eq!(before.len(), 1);

        // Its archive goes, and somebody is still reading.
        rig.store.dispatch(Intent::CloseRequested { documents: vec![first_document()] });
        settle(rig.ui);
        assert_eq!((rig.app.windows().len(), rig.boxes()), (1, before));
        assert_eq!(rig.says(0), None, "the other archive has nothing to tell");

        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        assert_eq!((rig.app.windows().len(), rig.app.told().len()), (0, 0));
        rig.quit()
    }

    /// It was asked for, and who quits has done with it.
    fn a_quit_closes_a_report_over_its_window(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.say(job_accounted_for(job, account_of_damaged(1, ["shell.txt".to_owned()])));
        let message = rig.app.windows_and_tabs()[0].job_ended.clone().unwrap();
        assert!(press_seen_button(rig.ui, &message, "Details").unwrap());
        settle(rig.ui);
        assert_eq!(rig.boxes().len(), 1);
        let Rig { ui, app, .. } = rig;
        KdeUiThreadWaker::new(ui, KdeApplication::ask_to_quit_as_from_outside).wake();
        let never = later(ui, Duration::from_secs(20), |_ui| {});
        let status = app.run();
        assert!(never.get().is_none(), "the app stayed");
        status
    }

    /// It came by itself, and is all that anybody is told of the job.
    fn a_quit_and_a_report_without_a_window(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        rig.say(job_accounted_for(job, account_of_damaged(1, ["shell.txt".to_owned()])));
        let report = rig.app.told()[0].clone();
        let Rig { ui, app, .. } = rig;
        KdeUiThreadWaker::new(ui, KdeApplication::ask_to_quit_as_from_outside).wake();
        let read = later(ui, WHILE, move |ui| assert!(report.close(ui).is_ok(), "the quit has taken it away"));
        let never = later(ui, Duration::from_secs(20), |_ui| {});
        let status = app.run();
        assert!(read.get().is_some(), "the app ended, and nobody has been told what is missing");
        assert!(never.get().is_none(), "the app stayed");
        status
    }

    fn a_job_that_failed_says_so(rig: Rig) -> ExitCode {
        let job = rig.extract(&["/shore/first.zip"]);
        rig.say(job_worker_died(job));
        let [(texts, items)] = &rig.boxes()[..] else { panic!("one box says it: {:?}", rig.boxes()) };
        assert!(texts[0].starts_with("first.zip: The part of the app that does this stopped unexpectedly") && texts[0].contains("\nTry again.") && items.is_empty(), "{texts:?}");
        let title = |rig: &Rig| rig.app.told()[0].window_title(rig.ui).unwrap();
        assert_eq!(title(&rig), "Cannot Collect first.zip");
        assert_eq!(rig.says(0), None, "it is said once");
        rig.app.told()[0].close(rig.ui).unwrap();

        // One that was cancelled says nothing, but for what it could not take back.
        let job = rig.extract(&["/shore/first.zip"]);
        rig.say(job_cancelled(job));
        assert!(rig.boxes().is_empty());
        let job = rig.extract(&["/shore/first.zip"]);
        rig.say(job_cancelled_leaving(job, vec![JobWirePath { os: JobWireOsString::Unix(b"/shore/<b>x".to_vec()), access_grant: None }]));
        let [(texts, _)] = &rig.boxes()[..] else { panic!("one box says it: {:?}", rig.boxes()) };
        assert!(texts[0].contains("first.zip: Unfinished files were left in “/shore/&lt;b&gt;x”"), "{texts:?}");
        assert_eq!(title(&rig), "Remains of first.zip");
        rig.quit()
    }

    /// Two of them can be told apart in a task bar, and nothing else says there which is which.
    fn a_job_that_failed_without_a_window_is_told_by_its_title(rig: Rig) -> ExitCode {
        // The names that look like markup are those of the last two.
        let jobs: Vec<_> = (0..USUAL_JOBS + LOOK_LIKE_MARKUP.len()).map(|_| rig.extract(&["/shore/first.zip"])).collect();
        rig.app.windows()[0].close(rig.ui).unwrap();
        settle(rig.ui);
        for job in &jobs[USUAL_JOBS - 1..] {
            rig.say(job_worker_died(*job));
        }
        let titles: Vec<_> = rig.app.told().iter().map(|told| told.window_title(rig.ui).unwrap()).collect();
        assert_eq!(titles, ["Cannot Collect first.zip", "Cannot Collect <b>x.zip", "Cannot Collect a&b.zip"]);
        rig.quit()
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
        rig.store.inbox().post(Message::EarlierRunSwept { finding: JobSweepFinding::CouldNotRemove { job: JobId(7), left: vec![JobLeftPlace { place, because: JobLeftBecause::NotRemoved("It is occupied.".to_owned()) }] } });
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

    fn a_leftover_on_a_disk_that_is_away_offers_no_folder(rig: Rig) -> ExitCode {
        let place = JobWirePath { os: JobWireOsString::Unix(b"/shore/x".to_vec()), access_grant: None };
        rig.store.inbox().post(Message::EarlierRunSwept { finding: JobSweepFinding::CouldNotRemove { job: JobId(7), left: vec![JobLeftPlace { place, because: JobLeftBecause::FolderNotThere }] } });
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip"]);
        let [message] = &rig.app.leftovers()[..] else { panic!("one is told") };
        assert_eq!(message.message_text(rig.ui).unwrap(), "<b>Left behind</b><br/>/shore/x<br/>No disk.");
        assert_eq!(buttons(&what_is_seen_in(rig.ui, message).unwrap()), [""; 0]);
        ExitCode::SUCCESS
    }

    /// KDE's box, and not a word of ours. It is there before anything is started, so that it needs no file manager.
    fn a_folder_that_is_gone_is_told_of(rig: Rig) -> ExitCode {
        let folder = std::env::temp_dir().join(format!("diogenes-folder-that-goes-{}", std::process::id()));
        let place = JobWirePath { os: JobWireOsString::Unix(folder.join(".staging").into_os_string().into_encoded_bytes()), access_grant: None };
        rig.store.inbox().post(Message::EarlierRunSwept { finding: JobSweepFinding::CouldNotRemove { job: JobId(7), left: vec![JobLeftPlace { place, because: JobLeftBecause::NotRemoved("It is occupied.".to_owned()) }] } });
        // Without an archive: KDE would have a window of its own for the job that lists it, and that is another window too.
        settle(rig.ui);
        let [message] = &rig.app.leftovers()[..] else { panic!("one is told") };
        let (message, ours) = (message.clone(), rig.app.windows()[0].upcast());
        let is_told = Rc::new(Cell::new(false));
        look_for_a_box(rig.ui, ours, Rc::clone(&is_told), 50);
        KdeApplication::run_after(rig.ui, Duration::ZERO, move |ui| assert!(press_seen_button(ui, &message, "Open Folder").unwrap()));
        // The box has an event loop of its own, and a quit has to get past that too.
        let status = rig.app.run();
        assert!(is_told.get(), "nobody was told");
        status
    }

    /// Looks every tenth of a second, so often at most, and has the app quit as from outside when there is one or it has looked in vain.
    fn look_for_a_box(ui: KdeUiThread, ours: KdeQtParented<qt::QWidget>, is_told: Rc<Cell<bool>>, times: u32) {
        KdeApplication::run_after(ui, Duration::from_millis(100), move |ui| {
            is_told.set(KdeApplication::is_another_window_active(ui, std::slice::from_ref(&ours)));
            if is_told.get() || times == 0 {
                KdeUiThreadWaker::new(ui, KdeApplication::ask_to_quit_as_from_outside).wake();
            } else {
                look_for_a_box(ui, ours, is_told, times - 1);
            }
        });
    }

    fn a_leftover_is_put_away(rig: Rig) -> ExitCode {
        let place = |path: &str| JobLeftPlace { place: JobWirePath { os: JobWireOsString::Unix(path.into()), access_grant: None }, because: JobLeftBecause::NotRemoved("It is occupied.".to_owned()) };
        rig.store.inbox().post(Message::EarlierRunSwept { finding: JobSweepFinding::CouldNotRemove { job: JobId(7), left: vec![place("/shore/a"), place("/shore/b")] } });
        rig.store.inbox().post(Message::EarlierRunSwept { finding: JobSweepFinding::GivenUp { job: JobId(8), places: vec![place("/shore/c").place] } });
        open_from_outside(rig.ui, &rig.store, &["/shore/first.zip"]);
        let told = || rig.app.leftovers().iter().map(|message| message.message_text(rig.ui).unwrap()).collect::<Vec<_>>();
        let of_the_first = "<b>Left behind</b><br/>/shore/a<br/>/shore/b<br/>Tried again.";
        let of_the_second = "<b>Left behind</b><br/>/shore/c<br/>Given up.";
        assert_eq!(told(), [of_the_first, of_the_second]);
        // The second is given up because its folder is not there.
        let offered: Vec<_> = rig.app.leftovers().iter().map(|message| buttons(&what_is_seen_in(rig.ui, message).unwrap())).collect();
        assert_eq!(offered, [vec!["Open Folder".to_owned()], vec![]]);

        rig.app.leftovers()[0].close_message(rig.ui).unwrap();
        rig.settle_for(Duration::from_secs(1));
        assert_eq!(told(), [of_the_second]);
        // Neither comes back, and none is told twice, with another window.
        open_from_outside(rig.ui, &rig.store, &["/shore/second.zip"]);
        assert_eq!(told(), [of_the_second]);
        rig.quit()
    }

    fn plan_with_jobs() -> KdePlan {
        let button = |text| KdeGuiItem::Custom { label: PlanLabel::platform(text), icon: None };
        let job = |operation| KdeJobPlan {
            operation,
            activity: PlanLabel::platform("Collecting"),
            act: PlanLabel::platform("Collect"),
            go_on: (operation == OPERATION_EXTRACT).then(|| PlanLabel::platform("Collect Anyway").with_access_key('o')),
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
            category: None,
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
                names: TAB_NAMES,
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
