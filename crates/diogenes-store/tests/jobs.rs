//! What jobs ask, whose they are, and what closing and dying do to them (0008 §3; 0007 D4.6;
//! 0027). Through `update` alone.

mod common;

use common::{Bench, extract_job, file, list_job, started};
use diogenes_archive_model::{ArchiveDispute, ArchiveOwnHeaders, ArchiveReading, ArchiveReadingChoice, BackendCandidate, BackendExclusionOrigin, BackendId, BackendProbe, BackendRefusal, JobArchiveCentralDirectory};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome, JobError, JobEvent};
use diogenes_store::job::{
    JobAccountCounts, JobCommand, JobConflictChoice, JobControl, JobDoubt, JobEntryFailedChoice, JobFailure, JobFileFacts, JobFileKind, JobId, JobItemLabel, JobPassword, JobPrompt, JobPromptAnswer, JobPromptId,
    JobPromptQuestion, JobPromptRoute, JobPromptScope, JobStartError, JobState, JobTypedName, JobWireOsString, JobWirePath,
};
use diogenes_store::testing::{
    ACTION_OPEN, OPERATION_OPEN, OPERATION_RENAME, QUESTION_KEEP, RecordedApplicationCall, RecordingApplication, SYNTHETIC_APP, platform_requests, job_ended,
};
use diogenes_store::{
    ActionContext, DocumentFileEvent, DocumentId, DocumentListing, Effect, Intent, JobWork, JobWorkKind, Message, OperationRefusalReason, ParamValue, PromptAnswer, PromptId,
    PromptQuestion, RequestAttendance, RequestOrigin, StoreDiagnostic, StoreJobEnding, StorePlatformRequest, StoreState,
};
use RequestAttendance::{Attended, Unattended};
use diogenes_ui_model::{AppDefinition, ChoiceId, OperationId, PhraseDeclaration, PhraseKey};

/// An app that lists what it opens, as an archive manager does.
fn lister() -> Bench {
    let store = StoreState::new(&WITH_PHRASES, common::PLATFORM, common::NONCE);
    Bench::with_store(store, RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() })
}

/// So that what a job does can be named.
static WITH_PHRASES: AppDefinition = AppDefinition {
    phrases: &[
        PhraseDeclaration { title_style: "OPENING", sentence_style: "Opening", ..PhraseDeclaration::new(PhraseKey("opening")) },
        PhraseDeclaration { title_style: "EXTRACTING", sentence_style: "Extracting", ..PhraseDeclaration::new(PhraseKey("extracting")) },
    ],
    ..SYNTHETIC_APP
};

fn open_and_list(bench: &mut Bench, path: &str) -> (DocumentId, JobId) {
    let effects = bench.intent(common::open(path, RequestOrigin::FileManager));
    let [(job, _)] = started(&effects)[..] else { panic!("one listing was expected: {effects:?}") };
    (bench.view().document_at(&file(path)).unwrap(), job)
}

/// Has the app start `work` for a request from `origin`.
fn start(bench: &mut Bench, work: JobWork, origin: RequestOrigin) -> JobId {
    started(&start_with_effects(bench, work, origin))[0].0
}

fn start_with_effects(bench: &mut Bench, work: JobWork, origin: RequestOrigin) -> Vec<Effect> {
    bench.state.application.jobs_on_perform.push_back(work);
    bench.intent(common::rename(origin))
}

/// A job for the person, that may ask.
fn extracting(bench: &mut Bench, document: Option<DocumentId>) -> JobId {
    start(bench, extract_job(document, JobPromptRoute::Interactive), RequestOrigin::FileManager)
}

fn completed(job: JobId) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed: JobCommitReport::default(), account: Default::default() }), archive: None }
}

fn asks(job: JobId, id: u64, question: JobPromptQuestion) -> Message {
    Message::JobEvent { job, event: JobEvent::PromptRaised(JobPrompt { id: JobPromptId(id), question }) }
}

fn password() -> JobPromptQuestion {
    JobPromptQuestion::Password { for_entry: None, attempt: 1 }
}

fn conflict() -> JobPromptQuestion {
    let facts = JobFileFacts { label: JobItemLabel("a.txt".to_owned()), kind: JobFileKind::File, path: None, size: Some(1), modified: None };
    JobPromptQuestion::Conflict { existing: facts.clone(), incoming: facts, refused: None }
}

fn entry_failed() -> JobPromptQuestion {
    let error = JobFailure { what: "It is damaged.".to_owned(), to: None, remedy: None, way_past: None };
    JobPromptQuestion::EntryFailed { entry: JobItemLabel("b.txt".to_owned()), error }
}

const SCOPE: JobPromptScope = JobPromptScope::AllOfThisKind;

fn overwrite() -> JobPromptAnswer {
    JobPromptAnswer::Conflict { choice: JobConflictChoice::Overwrite, scope: SCOPE }
}

fn open_prompts(bench: &Bench) -> Vec<(PromptId, PromptQuestion)> {
    bench.view().prompts().map(|(id, question)| (id, question.clone())).collect()
}

/// The commands among the effects, which must be all there is.
fn commands(effects: Vec<Effect>) -> Vec<(JobId, JobCommand)> {
    let command = |effect| match effect {
        Effect::CommandJob { job, command } => Some((job, command)),
        Effect::Derive(_) | Effect::DeriveFacts(_) => None,
        effect @ (Effect::StartJob(_) | Effect::FindPlaces { .. }) => panic!("{effect:?}"),
    };
    effects.into_iter().filter_map(command).collect()
}

fn answer(bench: &mut Bench, prompt: PromptId, answer: PromptAnswer) -> Vec<(JobId, JobCommand)> {
    commands(bench.intent(Intent::PromptAnswered { prompt, answer }))
}

fn cancel(job: JobId) -> (JobId, JobCommand) {
    (job, JobCommand::Cancel)
}

fn outliving(bench: &Bench) -> Vec<JobId> {
    bench.view().jobs_that_outlive_windows().map(|(job, _)| job).collect()
}

// ---- what a job asks --------------------------------------------------------------------

#[test]
fn a_jobs_question_is_put_and_its_answer_goes_back_to_it() {
    let mut bench = lister();
    let (document, _) = open_and_list(&mut bench, "/a.zip");
    let (one, other) = (extracting(&mut bench, Some(document)), extracting(&mut bench, None));

    // The numbers are each job's own.
    let answers = [
        (conflict(), overwrite()),
        (password(), JobPromptAnswer::Password { password: JobPassword("open sesame".to_owned()), scope: SCOPE }),
        (entry_failed(), JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Retry, scope: SCOPE }),
        (JobPromptQuestion::GoAhead { doubt: JobDoubt::ManyUnlistedFolders { entries: 1, folders: 10_001, is_all: true } }, JobPromptAnswer::GoAhead),
    ];
    for (id, (question, given)) in (1..).zip(answers) {
        assert!(bench.message(asks(one, id, question.clone())).is_empty());
        bench.message(asks(other, id, question.clone()));
        let asked = |job| PromptQuestion::Job { job, prompt: JobPromptId(id), question: question.clone() };
        let [(first, of_one), (second, of_other)] = &open_prompts(&bench)[..] else { panic!("{:?}", open_prompts(&bench)) };
        assert_eq!((of_one, of_other), (&asked(one), &asked(other)), "as the job put it");
        assert_eq!([*first, *second].map(|prompt| bench.view().prompt_document(prompt)), [Some(document), None]);

        let told = |job, answer| vec![(job, JobCommand::Answer { prompt: JobPromptId(id), answer })];
        assert_eq!(answer(&mut bench, *second, PromptAnswer::Job(given.clone())), told(other, given));
        assert_eq!(answer(&mut bench, *first, PromptAnswer::Dismissed), told(one, JobPromptAnswer::Dismissed));
        assert_eq!(open_prompts(&bench), []);
    }
    assert_eq!(bench.diagnostics(), []);
}

#[test]
fn an_answer_to_another_question_leaves_a_jobs_question_open() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    bench.message(asks(job, 1, password()));
    let [(prompt, _)] = open_prompts(&bench)[..] else { panic!() };
    let misfits = [PromptAnswer::Job(overwrite()), PromptAnswer::Job(JobPromptAnswer::GoAhead), PromptAnswer::Proceed, PromptAnswer::Chose(ChoiceId("keep")), PromptAnswer::Gathered(vec![])];
    let count = misfits.len();
    for misfit in misfits {
        assert_eq!(answer(&mut bench, prompt, misfit), [], "the engine would take it for `Dismissed`");
        assert_eq!(open_prompts(&bench).len(), 1);
    }
    assert_eq!(bench.diagnostics(), vec![StoreDiagnostic::JobAnswerDoesNotFit { prompt }; count]);
}

/// By the job itself, by the cancel, and by its end: a worker that has died withdraws nothing.
#[test]
fn a_question_goes_when_its_job_no_longer_waits() {
    let mut bench = lister();
    let (job, bystander) = (extracting(&mut bench, None), extracting(&mut bench, None));
    bench.message(asks(bystander, 1, conflict()));
    let left = open_prompts(&bench);

    bench.message(asks(job, 1, conflict()));
    bench.message(asks(job, 2, password()));
    bench.message(Message::JobEvent { job, event: JobEvent::PromptWithdrawn(JobPromptId(1)) });
    let [_, (late, PromptQuestion::Job { prompt: JobPromptId(2), .. })] = open_prompts(&bench)[..] else { panic!("{:?}", open_prompts(&bench)) };

    assert_eq!(commands(bench.intent(Intent::JobControlRequested { job, control: JobControl::Pause })), [(job, JobCommand::Pause)]);
    assert_eq!(open_prompts(&bench).len(), 2, "a job that pauses goes on waiting");
    assert_eq!(commands(bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel })), [cancel(job)]);
    assert_eq!(open_prompts(&bench), left);
    assert_eq!(answer(&mut bench, late, PromptAnswer::Dismissed), []);
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::UnknownPrompt { prompt: late }]);

    // One that was on its way when the cancel was sent, and its withdrawal; also once the job has
    // confirmed.
    bench.message(asks(job, 3, conflict()));
    bench.message(Message::JobEvent { job, event: JobEvent::PromptWithdrawn(JobPromptId(3)) });
    bench.message(Message::JobEvent { job, event: JobEvent::StateChanged(JobState::Cancelling) });
    assert_eq!(bench.view().job(job).unwrap().control_pending, None);
    bench.message(asks(job, 4, conflict()));
    assert_eq!(open_prompts(&bench), left);

    let dying = extracting(&mut bench, None);
    bench.message(asks(dying, 1, password()));
    bench.message(died(dying, "x"));
    assert_eq!(open_prompts(&bench), left);
    assert_eq!(bench.view().job(bystander).unwrap().ending, None);
}

/// 0012 C7.3: whether anybody can be asked follows from who asked, and from nothing else.
#[test]
fn a_script_is_never_asked_and_a_file_manager_is() {
    for origin in [RequestOrigin::Automation, RequestOrigin::FileManager] {
        let is_attended = origin == RequestOrigin::FileManager;
        let mut bench = lister();
        let job = start(&mut bench, extract_job(None, JobPromptRoute::Interactive), origin);
        // As a backend might that does not look whether it may.
        let effects = commands(bench.message(asks(job, 1, conflict())));
        assert_eq!(open_prompts(&bench).len(), usize::from(is_attended), "{origin:?}");
        let dismissed = (job, JobCommand::Answer { prompt: JobPromptId(1), answer: JobPromptAnswer::Dismissed });
        assert_eq!(effects, if is_attended { vec![] } else { vec![dismissed] }, "or it would wait for ever");
        assert_eq!(bench.diagnostics().contains(&StoreDiagnostic::UnattendedJobAsked { job }), !is_attended);
    }
}

/// 0051 section 1: no button could say what going on would be. In each way in which it may be missing; and
/// other questions of the same jobs need no such button.
#[test]
fn a_doubt_that_no_operation_declares_is_told_to_nobody_and_ends_its_job() {
    let too_much = JobPromptQuestion::GoAhead { doubt: JobDoubt::NotEnoughRoom { files: 2, folders: 0, bytes: Some(2), free_files: None, free_bytes: Some(1) } };
    // Never, no job at all, and not in the definition.
    for operation in [OPERATION_OPEN, OPERATION_RENAME, OperationId("unheard-of")] {
        let mut bench = lister();
        let job = start(&mut bench, JobWork { operation, ..extract_job(None, JobPromptRoute::Interactive) }, RequestOrigin::FileManager);
        let dismissed = (job, JobCommand::Answer { prompt: JobPromptId(1), answer: JobPromptAnswer::Dismissed });
        assert_eq!(commands(bench.message(asks(job, 1, too_much.clone()))), [dismissed], "{operation:?}: or it would wait for ever");
        assert_eq!(open_prompts(&bench), []);
        assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::JobDoubtNotDeclared { job, operation }));
        assert!(bench.diagnostics().last().unwrap().to_string().contains("OperationJobDoubts::MayAsk"), "what to do about it");

        assert_eq!(commands(bench.message(asks(job, 2, conflict()))), []);
        assert_eq!(open_prompts(&bench).len(), 1);
    }
}

/// Nor by the app itself. It hears that the question was dismissed, in the same `update`.
#[test]
fn a_question_of_the_apps_is_not_put_to_a_script_either() {
    #[derive(Debug, Default)]
    struct Asking(Vec<(PromptId, Option<ChoiceId>)>);
    impl diogenes_store::StoreApplication for Asking {
        fn perform(&mut self, _: diogenes_store::OperationCall<'_>, _: &mut diogenes_store::StoreUpdateScope<'_>) -> diogenes_store::OperationOutcome {
            diogenes_store::OperationOutcome::Completed
        }
        fn compute_param(&self, request: diogenes_store::ComputedParamRequest<'_>, _: diogenes_store::StoreView<'_>) -> Result<ParamValue, diogenes_store::OperationRefusal> {
            panic!("{request:?}")
        }
        /// Asks when it is told of an open, and again whatever the answer.
        fn notice(&mut self, notice: diogenes_store::StoreNotice<'_>, scope: &mut diogenes_store::StoreUpdateScope<'_>) -> diogenes_store::NoticeAnswer {
            if let diogenes_store::StoreNotice::QuestionChosen { prompt, choice, .. } = notice {
                self.0.push((prompt, Some(choice)));
            }
            self.0.push((scope.ask(QUESTION_KEEP, diogenes_store::PhraseArguments::NONE, None), None));
            diogenes_store::testing::answer_of_nothing_more(notice)
        }
        fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: diogenes_store::StoreView<'_>) -> diogenes_store::CollectionArrangement {
            Default::default()
        }

        fn derive_observables(&self, _: &mut diogenes_store::ObservableWriter<'_>) {}
    }

    let store = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE);
    let mut state = diogenes_store::AppState { store, application: Asking::default() };
    let mut changed = diogenes_store::ChangeSet::new(&SYNTHETIC_APP);
    let mut open = |state: &mut diogenes_store::AppState<Asking>, path, origin| {
        diogenes_store::testing::update_where_each_is_where_it_says(state, diogenes_store::StoreInput::Intent(common::open(path, origin)), &mut changed);
        std::mem::take(&mut state.application.0)
    };
    let [(asked, None), (answered, Some(ChoiceId("keep"))), (_, None)] = open(&mut state, "/a.zip", RequestOrigin::Automation)[..] else { panic!("{state:?}") };
    assert_eq!(asked, answered);
    assert_eq!(state.store.view().prompts().count(), 0);
    let nobody = StoreDiagnostic::QuestionNobodyAttends { question: QUESTION_KEEP };
    assert_eq!(state.store.diagnostics().cloned().collect::<Vec<_>>(), [nobody.clone(), nobody], "and that was the end of it");

    let [(asked, None)] = open(&mut state, "/b.zip", RequestOrigin::FileManager)[..] else { panic!("{state:?}") };
    assert_eq!(state.store.view().prompts().map(|(prompt, _)| prompt).collect::<Vec<_>>(), [asked]);
}

// ---- questions that are left for later (0028 item 3) ---------------------------------------

fn set_aside(bench: &mut Bench, prompt: PromptId) {
    assert_eq!(commands(bench.intent(Intent::JobQuestionSetAside { prompt })), [], "the worker never hears of it");
}

/// Whether it waits, whether "Answer…" is offered, and which of its questions are put.
fn waiting(bench: &Bench, job: JobId) -> (bool, bool, Vec<PromptId>) {
    let put = open_prompts(bench).into_iter().filter(|(_, question)| matches!(question, PromptQuestion::Job { job: of, .. } if *of == job));
    (bench.view().is_waiting_for_an_answer(job), bench.view().has_questions_set_aside(job), put.map(|(prompt, _)| prompt).collect())
}

fn is_now(job: JobId, state: JobState) -> Message {
    Message::JobEvent { job, event: JobEvent::StateChanged(state) }
}

#[test]
fn a_question_that_is_left_stays_open_and_can_be_asked_for() {
    let mut bench = lister();
    let (job, other) = (extracting(&mut bench, None), extracting(&mut bench, None));
    assert_eq!(waiting(&bench, job), (false, false, vec![]));
    for asked in [asks(job, 1, conflict()), asks(job, 2, entry_failed()), asks(other, 1, conflict())] {
        bench.message(asked);
    }
    let [(first, _), (second, _), (of_other, _)] = open_prompts(&bench)[..] else { panic!() };
    let before = open_prompts(&bench);

    set_aside(&mut bench, first);
    assert_eq!(waiting(&bench, job), (true, true, vec![second]));
    assert_eq!(bench.view().job(job).unwrap().control_pending, None, "the job goes on");
    // The click may come twice.
    set_aside(&mut bench, first);
    set_aside(&mut bench, second);
    set_aside(&mut bench, of_other);
    assert_eq!(waiting(&bench, job), (true, true, vec![]));

    // All of this job's, under the ids they had, and of no other's.
    assert_eq!(commands(bench.intent(Intent::JobQuestionsBroughtBack { job })), []);
    assert_eq!(waiting(&bench, job), (true, false, vec![first, second]));
    assert_eq!(waiting(&bench, other), (true, true, vec![]));
    assert_eq!(open_prompts(&bench), before[..2]);

    let told = JobCommand::Answer { prompt: JobPromptId(1), answer: overwrite() };
    assert_eq!(answer(&mut bench, first, PromptAnswer::Job(overwrite())), [(job, told)]);
    // An answer that was on its way is one, whatever came between.
    set_aside(&mut bench, second);
    let told = JobCommand::Answer { prompt: JobPromptId(2), answer: JobPromptAnswer::Dismissed };
    assert_eq!(answer(&mut bench, second, PromptAnswer::Dismissed), [(job, told)]);
    assert_eq!(waiting(&bench, job), (false, false, vec![]));
    bench.intent(Intent::JobQuestionsBroughtBack { job });
    assert_eq!(waiting(&bench, job), (false, false, vec![]));
    assert_eq!(bench.diagnostics(), []);
}

/// In a small extraction that would be at once, and Escape would seem broken.
#[test]
fn a_question_that_is_left_is_not_put_again_because_nothing_else_is_left_to_do() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    bench.message(asks(job, 1, conflict()));
    let [(left, _)] = open_prompts(&bench)[..] else { panic!() };
    set_aside(&mut bench, left);

    for state in [JobState::Running, JobState::AwaitingDecision { prompts: vec![JobPromptId(1)] }] {
        bench.message(is_now(job, state));
        bench.message(Message::JobProgressed { job, progress: common::progress(1) });
        assert_eq!(waiting(&bench, job), (true, true, vec![]));
    }
    // Another kind of question is put, and brings nothing back.
    bench.message(asks(job, 2, password()));
    let (_, true, put) = waiting(&bench, job) else { panic!("{:?}", waiting(&bench, job)) };
    assert_eq!(put.len(), 1);
    assert_ne!(put, [left]);
    answer(&mut bench, put[0], PromptAnswer::Dismissed);
    assert_eq!(waiting(&bench, job), (true, true, vec![]));
}

#[test]
fn a_question_that_is_left_goes_with_its_job() {
    type End = fn(&mut Bench, JobId);
    let ends: [End; 4] = [
        |bench, job| drop(bench.message(completed(job))),
        |bench, job| drop(bench.message(died(job, "x"))),
        |bench, job| assert_eq!(commands(bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel })), [cancel(job)]),
        |bench, job| drop(bench.message(Message::JobEvent { job, event: JobEvent::PromptWithdrawn(JobPromptId(1)) })),
    ];
    for end in ends {
        let mut bench = lister();
        let job = extracting(&mut bench, None);
        bench.message(asks(job, 1, conflict()));
        let [(left, _)] = open_prompts(&bench)[..] else { panic!() };
        set_aside(&mut bench, left);
        end(&mut bench, job);
        assert_eq!(waiting(&bench, job), (false, false, vec![]));
        bench.intent(Intent::JobQuestionsBroughtBack { job });
        assert_eq!(waiting(&bench, job), (false, false, vec![]));

        // A dialog that is closed as its question goes.
        set_aside(&mut bench, left);
        assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::UnknownPrompt { prompt: left }));
    }
}

/// 0028 item 3.3 with 0027 item 4.5: it is put in a window without a parent.
#[test]
fn a_question_that_is_left_is_put_again_when_its_document_closes() {
    let mut bench = lister();
    let (document, _) = open_and_list(&mut bench, "/a.zip");
    let (other, _) = open_and_list(&mut bench, "/b.zip");
    let (job, of_other) = (extracting(&mut bench, Some(document)), extracting(&mut bench, Some(other)));
    bench.message(asks(job, 1, conflict()));
    bench.message(asks(of_other, 1, conflict()));
    let [(left, _), (left_of_other, _)] = open_prompts(&bench)[..] else { panic!() };
    set_aside(&mut bench, left);
    set_aside(&mut bench, left_of_other);

    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert_eq!(waiting(&bench, job), (true, false, vec![left]));
    assert_eq!(bench.view().prompt_document(left), None);
    assert_eq!(waiting(&bench, of_other), (true, true, vec![]));
    assert_eq!(bench.view().prompt_document(left_of_other), Some(other));

    // There, too, it can be left. The job's row is in the list of all jobs then.
    set_aside(&mut bench, left);
    assert_eq!(waiting(&bench, job), (true, true, vec![]));
    assert_eq!(bench.diagnostics(), []);
}

/// Nothing goes on while these wait, so to leave one would be to lose it.
#[test]
fn only_a_jobs_question_can_be_left() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    bench.intent(Intent::QuitRequested { attendance: Attended });
    let [(unfinished, PromptQuestion::JobsUnfinished { .. })] = open_prompts(&bench)[..] else { panic!("{:?}", open_prompts(&bench)) };
    set_aside(&mut bench, unfinished);
    assert_eq!(open_prompts(&bench).len(), 1);
    assert!(!bench.view().is_waiting_for_an_answer(job), "it is about the job and not of it");

    bench.intent(Intent::ActionInvoked { action: ACTION_OPEN, context: ActionContext::default() });
    let [_, (gathering, PromptQuestion::Gather { .. })] = open_prompts(&bench)[..] else { panic!("{:?}", open_prompts(&bench)) };
    set_aside(&mut bench, gathering);
    assert_eq!(open_prompts(&bench).len(), 2);
    assert_eq!(bench.diagnostics(), [unfinished, gathering].map(|prompt| StoreDiagnostic::OnlyJobQuestionsCanBeSetAside { prompt }));
}

#[test]
fn a_script_can_neither_leave_a_question_nor_ask_for_one() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    bench.message(asks(job, 1, conflict()));
    bench.message(asks(job, 2, password()));
    let [(first, _), (second, _)] = open_prompts(&bench)[..] else { panic!() };
    set_aside(&mut bench, first);

    for (intent, input) in [
        (Intent::JobQuestionSetAside { prompt: second }, "Intent::JobQuestionSetAside"),
        (Intent::JobQuestionsBroughtBack { job }, "Intent::JobQuestionsBroughtBack"),
    ] {
        let (request, pending) = diogenes_store::testing::remote(intent);
        assert_eq!(commands(bench.feed(request)), []);
        assert_eq!(waiting(&bench, job), (true, true, vec![second]));
        assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::OnlyForThePersonAsked { input }));
        diogenes_store::testing::answer_callers(&mut bench.state.store);
        assert!(matches!(pending.outcome(), Some(Err(_))), "{pending:?}");
    }
}

/// A name that somebody typed is an answer to a taken one and to nothing else (0028 item 6.7), and
/// goes on as it was typed: the engine alone knows what can be a name there.
#[test]
fn a_typed_name_answers_a_taken_one_alone_and_is_not_looked_into() {
    for typed in ["b.txt", "", "..", "a/b"] {
        let mut bench = lister();
        let job = extracting(&mut bench, None);
        let given = JobPromptAnswer::KeepBothAs { name: JobTypedName(typed.to_owned()) };
        for (id, question) in [(1, password()), (2, entry_failed()), (3, conflict())] {
            bench.message(asks(job, id, question));
        }
        let [(locked, _), (failed, _), (taken, _)] = open_prompts(&bench)[..] else { panic!() };
        for other in [locked, failed] {
            assert_eq!(answer(&mut bench, other, PromptAnswer::Job(given.clone())), []);
        }
        assert_eq!(open_prompts(&bench).len(), 3);
        assert_eq!(bench.diagnostics(), [locked, failed].map(|prompt| StoreDiagnostic::JobAnswerDoesNotFit { prompt }));
        let told = JobCommand::Answer { prompt: JobPromptId(3), answer: given.clone() };
        assert_eq!(answer(&mut bench, taken, PromptAnswer::Job(given)), [(job, told)]);
    }
}

// ---- a job that is stopping, and one that is not ours -----------------------------------------

/// 0012 C8: a cancel absorbs what comes after it, also when the job has said that it is stopping. Else its
/// row would say "Pausing" until the end, and the worker would be told to stand still.
#[test]
fn a_job_that_is_stopping_is_told_nothing_more() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    assert_eq!(bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel }).len(), 1);
    for state in [JobState::Cancelling, JobState::CleaningUp] {
        bench.message(is_now(job, state));
        for control in [JobControl::Pause, JobControl::Resume, JobControl::Cancel] {
            assert!(bench.intent(Intent::JobControlRequested { job, control }).is_empty(), "{control:?}");
            assert_eq!(bench.view().job(job).unwrap().control_pending, None);
        }
    }

    // One that ran to its end cleans up as well, and was told nothing yet.
    let job = extracting(&mut bench, None);
    bench.message(is_now(job, JobState::CleaningUp));
    assert_eq!(commands(bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel })), [cancel(job)]);
}

/// One that stops without having been told to has nobody to answer to either.
#[test]
fn what_a_stopping_job_asked_goes_when_somebody_stops_it() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    bench.message(asks(job, 1, conflict()));
    bench.message(is_now(job, JobState::Cancelling));
    bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel });
    assert_eq!(open_prompts(&bench), []);
}

/// A worker reads files of strangers. Nothing it says may end the app, and with it every other job.
#[test]
fn an_event_that_no_job_of_ours_sends_is_recorded_and_ends_nothing() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    let refusal = BackendRefusal::NeedsWorkerIsolation;
    let probe = BackendProbe::Backend { id: BackendId("x".to_owned()), found: Err(refusal) };
    assert!(bench.message(Message::JobEvent { job, event: JobEvent::BackendProbed(probe) }).is_empty());
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::EventOfAnotherKindOfJob { job, event: "BackendProbed" }]);
    assert_eq!(bench.view().job(job).unwrap().ending, None);
}

/// Whatever has ended is not held on to: a document can be open for weeks.
#[test]
fn an_ended_job_is_no_longer_its_documents() {
    let mut bench = lister();
    let (document, _) = open_and_list(&mut bench, "/a.zip");
    let jobs = || list_job(Some(document), JobPromptRoute::Interactive);
    for _ in 0..3 {
        bench.state.application.jobs_on_perform.push_back(jobs());
        let job = started(&bench.intent(common::rename(RequestOrigin::FileManager)))[0].0;
        bench.message(completed(job));
    }
    let state = format!("{:?}", bench.state.store);
    let held = state.split("DocumentState {").nth(1).and_then(|state| state.split(" jobs: {").nth(1)).and_then(|jobs| jobs.split('}').next()).unwrap();
    assert_eq!(held.matches("JobId").count(), 1, "the first listing, which has not ended: {held}");
}

// ---- whose a job is (0027 items 1 and 2) ------------------------------------------------------

#[test]
fn closing_a_document_cancels_what_serves_it_and_nothing_else() {
    let mut bench = lister();
    let (closing, listing) = open_and_list(&mut bench, "/a.zip");
    let (other, other_listing) = open_and_list(&mut bench, "/b.zip");
    let extraction = extracting(&mut bench, Some(closing));
    assert_eq!(outliving(&bench), [extraction], "a listing keeps no process alive");

    assert_eq!(commands(bench.intent(Intent::CloseRequested { documents: vec![closing] })), [cancel(listing)]);
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [other], "closed at once, and nobody was asked");
    assert_eq!(open_prompts(&bench), []);
    let archive = |job| bench.view().job(job).unwrap().archive.clone();
    assert_eq!([listing, other_listing, extraction].map(archive), ["/a.zip", "/b.zip", "/a.zip"].map(file), "and it can still be named");
    let pending = |job| bench.view().job(job).unwrap().control_pending;
    assert_eq!([listing, other_listing, extraction].map(pending), [Some(JobControl::Cancel), None, None]);
    assert_eq!(outliving(&bench), [extraction]);

    let serves = |bench: &Bench| [listing, extraction].map(|job| bench.view().serves_the_person(job));
    assert_eq!(serves(&bench), [false, true]);
    bench.message(completed(extraction));
    assert_eq!(outliving(&bench), []);
    assert_eq!(serves(&bench), [false, true], "whom it served is still so when it has ended");
    // One that has ended is told nothing.
    bench.message(completed(other_listing));
    assert_eq!(commands(bench.intent(Intent::CloseRequested { documents: vec![other] })), []);
    assert_eq!(bench.diagnostics(), []);
}

/// 0021 item 3.4 closes one as well.
#[test]
fn a_failed_document_that_is_given_up_takes_its_jobs_with_it() {
    let mut bench = lister();
    let (failed, listing) = open_and_list(&mut bench, "/a.zip");
    let error = JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() };
    bench.message(Message::JobEnded { job: listing, end: JobEnd::NotStarted { error }, archive: None });
    let serving = JobWork { kind: extract_job(None, JobPromptRoute::Interactive).kind, ..list_job(Some(failed), JobPromptRoute::Interactive) };
    let (serving, extraction) = (start(&mut bench, serving, RequestOrigin::FileManager), extracting(&mut bench, Some(failed)));

    let effects = bench.intent(Intent::OpenRequested { locations: vec![file("/b.zip")], origin: RequestOrigin::FileManager, beside: Some(failed) });
    let told: Vec<_> = effects.iter().filter_map(|effect| if let Effect::CommandJob { job, .. } = effect { Some(*job) } else { None }).collect();
    assert_eq!(told, [serving]);
    assert_eq!(outliving(&bench), [extraction]);
}

#[test]
fn a_job_that_nobody_can_place_serves_the_person() {
    let mut bench = lister();
    let document = open_and_list(&mut bench, "/a.zip").0;
    let of_no_document = start(&mut bench, list_job(None, JobPromptRoute::Interactive), RequestOrigin::FileManager);
    let undeclared = JobWork { operation: OPERATION_RENAME, ..extract_job(Some(document), JobPromptRoute::Interactive) };
    let undeclared = start(&mut bench, undeclared, RequestOrigin::FileManager);
    assert_eq!(outliving(&bench), [of_no_document, undeclared]);
    assert!([of_no_document, undeclared].iter().all(|job| bench.view().serves_the_person(*job)));
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert_eq!(outliving(&bench), [of_no_document, undeclared]);
    assert!([of_no_document, undeclared].iter().all(|job| bench.view().job(*job).unwrap().control_pending.is_none()));
}

/// 0027 item 2.3.
#[test]
fn a_jobs_question_outlives_its_document_unless_the_job_does_not() {
    let mut bench = lister();
    let (document, listing) = open_and_list(&mut bench, "/a.zip");
    let extraction = extracting(&mut bench, Some(document));
    bench.message(asks(extraction, 1, conflict()));
    bench.message(asks(listing, 1, password()));
    let [(stays, _), (goes, _)] = open_prompts(&bench)[..] else { panic!() };

    let effects = commands(bench.intent(Intent::CloseRequested { documents: vec![document] }));
    assert_eq!(effects, [cancel(listing)], "closing does not answer the question");
    assert_eq!(open_prompts(&bench).iter().map(|(prompt, _)| *prompt).collect::<Vec<_>>(), [stays]);
    assert_eq!(bench.view().prompt_document(stays), None, "there is no window of its document");
    assert_eq!(bench.view().prompt_document(goes), None);

    // And it asks on, with nobody's window to do it in.
    bench.message(asks(extraction, 2, password()));
    let [_, (second, _)] = open_prompts(&bench)[..] else { panic!() };
    assert_eq!(bench.view().prompt_document(second), None);
    let told = JobCommand::Answer { prompt: JobPromptId(1), answer: overwrite() };
    assert_eq!(answer(&mut bench, stays, PromptAnswer::Job(overwrite())), [(extraction, told)]);
    assert_eq!(bench.diagnostics(), []);
}

/// An app's reaction to an end can come after the document has gone.
#[test]
fn an_end_and_what_follows_from_it_cope_with_a_closed_document() {
    let mut bench = lister();
    let (document, listing) = open_and_list(&mut bench, "/a.zip");
    let extraction = extracting(&mut bench, Some(document));
    bench.intent(Intent::CloseRequested { documents: vec![document] });

    let relisting = list_job(Some(document), JobPromptRoute::Interactive);
    bench.state.application.jobs_on_notice = [extract_job(Some(document), JobPromptRoute::Interactive), relisting].into();
    let cancelled = JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] });
    let next = started(&bench.message(Message::JobEnded { job: listing, end: cancelled.clone(), archive: None }))[0].0;
    assert_eq!(outliving(&bench), [extraction, next], "one for the person goes on");
    let ended = RecordedApplicationCall::JobEnded { job: listing, end: cancelled, archive: None };
    assert_eq!(bench.state.application.calls.to_vec().last(), Some(&ended), "the app is told, closed or not");

    let effects = bench.message(completed(extraction));
    let [Effect::StartJob(request), Effect::CommandJob { job, command: JobCommand::Cancel }] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!(request.id, *job, "one that only whoever looks would want is stopped at once");
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::JobForClosedDocument { job: *job, document }]);
    assert_eq!(outliving(&bench), [next]);
    let job = *job;
    bench.message(completed(job));
    assert_eq!(bench.view().job(job).unwrap().ending, Some(StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }));
}

// ---- a worker that died of an archive (0007 D4.6) -------------------------------------------------

fn died(job: JobId, of: &str) -> Message {
    let candidate = Some(BackendCandidate::Backend(BackendId(of.to_owned())));
    job_ended(job, ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new()))
}

fn deadly(bench: &Bench, document: DocumentId) -> Vec<String> {
    let name = |candidate| match candidate {
        BackendCandidate::Backend(id) => id.0,
        BackendCandidate::Delegate(id) => id.0,
    };
    bench.view().deadly_backends(document).map(|exclusion| {
        assert_eq!(exclusion.origin, BackendExclusionOrigin::HealthLedger);
        name(exclusion.candidate)
    }).collect()
}

#[test]
fn an_archive_whose_listing_killed_its_worker_is_listed_without_what_it_died_of() {
    let mut bench = lister();
    let (document, first) = open_and_list(&mut bench, "/a.zip");
    bench.message(Message::DocumentFile { document, event: DocumentFileEvent::MovedTo(diogenes_store::testing::whole_path("/moved.zip")) });
    assert_eq!(deadly(&bench, document), [""; 0]);

    let effects = bench.message(died(first, "x"));
    let [Effect::StartJob(request)] = &effects[..] else { panic!("{effects:?}") };
    let again = JobWork { archive: file("/moved.zip"), ..list_job(Some(document), JobPromptRoute::Interactive) };
    assert_eq!(request.work, again, "as it was, where the file is now");
    let second = request.id;
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job: second }), "no failure is shown in between");
    assert!(bench.view().is_overtaken_listing(first));
    assert_eq!(deadly(&bench, document), ["x"]);

    let third = started(&bench.message(died(second, "y")))[0].0;
    assert_eq!(deadly(&bench, document), ["x", "y"]);
    // Left out in vain: it would go on for ever.
    assert!(bench.message(died(third, "x")).is_empty());
    assert!(matches!(bench.view().listing(document), Some(DocumentListing::Failed { job, .. }) if job == third));
    let retries = bench.diagnostics().iter().filter(|said| matches!(said, StoreDiagnostic::ListedAgainWithout { .. })).count();
    assert_eq!(retries, 2, "each is recorded");

    // Somebody wants to know whether it still does.
    let once_more = start(&mut bench, list_job(Some(document), JobPromptRoute::Interactive), RequestOrigin::FileManager);
    assert_eq!(deadly(&bench, document), [""; 0]);
    assert_eq!(started(&bench.message(died(once_more, "x"))).len(), 1);
}

/// The end has the words for a person, which name no backend. Whoever looks into it needs what stands beside it (0052).
#[test]
fn the_app_and_the_log_hear_of_a_failure_with_its_typed_cause() {
    let mut bench = lister();
    let job = extracting(&mut bench, None);
    let archive = JobWirePath { os: JobWireOsString::Unix(b"/a.zip".to_vec()), access_grant: None };
    let error = JobError::ArchiveDamaged { archive, what: "unexpected end at offset 7".to_owned() };
    let found = ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
    let whole = ArchiveJobEnd::reported(ArchiveJobOutcome::failed(error, JobCommitReport::default(), vec![], vec![], found));
    bench.message(job_ended(job, whole.clone()));

    let ArchiveJobEnd { end, archive } = whole;
    assert_eq!(bench.state.application.calls.to_vec().last(), Some(&RecordedApplicationCall::JobEnded { job, end, archive }));
    let Some(StoreJobEnding::Failed(failure)) = bench.view().job(job).unwrap().ending.clone() else { panic!("it failed") };
    assert!(!failure.what.contains("offset"), "{failure:?}");
    let logged = bench.diagnostics().last().expect("it is in the log").to_string();
    assert!(logged.contains("unexpected end at offset 7"), "{logged}");
}

/// 0031 item 2.2: what was agreed to is a reading of the backend that found the dispute, and
/// the next one would open another without a word.
#[test]
fn a_listing_of_a_chosen_reading_that_killed_its_worker_is_not_done_by_another_backend() {
    let place = JobArchiveCentralDirectory { offset: 219, len: 252 };
    for reading in [ArchiveReadingChoice::Preferred, ArchiveReadingChoice::At(place)] {
        let mut bench = lister();
        let (document, disputed) = open_and_list(&mut bench, "/a.zip");
        let dispute = Box::new(ArchiveDispute { what: String::new(), readings: vec![ArchiveReading { directory: place, entries: 3 }] });
        let by = BackendCandidate::Backend(BackendId("careful".to_owned()));
        let error = JobError::ArchiveDisputed { archive: JobWirePath { os: JobWireOsString::Unix(b"/a.zip".to_vec()), access_grant: None }, by, asked: ArchiveReadingChoice::Undisputed, dispute };
        let found = ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
        bench.message(job_ended(disputed, ArchiveJobEnd::reported(ArchiveJobOutcome::failed(error, JobCommitReport::default(), vec![], vec![], found))));
        let anyway = JobWork { kind: JobWorkKind::List { reading }, ..list_job(Some(document), JobPromptRoute::Interactive) };
        let job = start(&mut bench, anyway, RequestOrigin::FileManager);

        assert!(bench.message(died(job, "careful")).is_empty(), "{reading:?}");
        assert!(matches!(bench.view().listing(document), Some(DocumentListing::Failed { job: failed, .. }) if failed == job), "it is told as any other");
        assert_eq!(deadly(&bench, document), [""; 0], "the next job asks it again, and hears of the dispute");
        assert!(!bench.diagnostics().iter().any(|said| matches!(said, StoreDiagnostic::ListedAgainWithout { .. })));
    }
}

#[test]
fn nothing_is_listed_again_that_nobody_wants_or_that_wrote_something() {
    // Closed.
    let mut bench = lister();
    let (document, listing) = open_and_list(&mut bench, "/a.zip");
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert!(bench.message(died(listing, "x")).is_empty());

    // Told to stop, by somebody who still looks at it.
    let (document, listing) = open_and_list(&mut bench, "/b.zip");
    bench.intent(Intent::JobControlRequested { job: listing, control: JobControl::Cancel });
    assert!(bench.message(died(listing, "x")).is_empty());
    assert_eq!(deadly(&bench, document), [""; 0]);

    // Overtaken, by the app's own reaction to the end or before it.
    let (document, listing) = open_and_list(&mut bench, "/c.zip");
    bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
    let effects = bench.message(died(listing, "x"));
    let [(job, _)] = started(&effects)[..] else { panic!("one and not two: {effects:?}") };
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job }));

    // Before it tried any backend there is nothing to do without.
    let end = ArchiveJobEnd::worker_died(JobWorkerExit::Code(1), None, None, String::new());
    assert!(bench.message(job_ended(job, end)).is_empty());

    let extraction = extracting(&mut bench, Some(document));
    assert!(bench.message(died(extraction, "x")).is_empty(), "what it has written is there");
}

/// Who asked first is who is not there to be asked.
#[test]
fn a_listing_that_is_begun_again_asks_no_more_than_the_first() {
    let mut bench = lister();
    let effects = bench.intent(common::open("/a.zip", RequestOrigin::Automation));
    let (first, _) = started(&effects)[0];
    let again = started(&bench.message(died(first, "x")));
    assert_eq!(again[0].1, JobPromptRoute::Unattended);
}

// ---- the end of the app (0027 item 5) -----------------------------------------------------------

fn quit_decided(bench: &Bench) -> Vec<bool> {
    let decided = |request: &StorePlatformRequest| if let StorePlatformRequest::QuitDecided { ends } = request { Some(*ends) } else { None };
    platform_requests(&bench.state.store).iter().filter_map(decided).collect()
}

fn quit(bench: &mut Bench, attendance: RequestAttendance) -> Vec<Effect> {
    bench.intent(Intent::QuitRequested { attendance })
}

/// Two documents being listed, and two jobs for the person, one of them of the first.
fn busy() -> (Bench, [DocumentId; 2], [JobId; 2], [JobId; 2]) {
    let mut bench = lister();
    let [(first, listing), (second, other_listing)] = ["/a.zip", "/b.zip"].map(|path| open_and_list(&mut bench, path));
    let working = [extracting(&mut bench, Some(first)), extracting(&mut bench, None)];
    (bench, [first, second], [listing, other_listing], working)
}

/// Item 5.1. A listing stands against nothing, and is not waited for.
#[test]
fn quitting_with_nothing_to_lose_asks_nobody() {
    for attendance in [Attended, Unattended] {
        let mut bench = lister();
        let (_, listing) = open_and_list(&mut bench, "/a.zip");
        assert_eq!(commands(quit(&mut bench, attendance)), [cancel(listing)]);
        assert_eq!((bench.view().documents().count(), open_prompts(&bench)), (0, vec![]));
        assert_eq!(quit_decided(&bench), [true], "at once");
        assert_eq!(bench.diagnostics(), []);
    }
}

/// Items 5.2 and 5.3.
#[test]
fn quitting_asks_once_and_ends_when_each_stopped_job_has() {
    let (mut bench, _, listings, working) = busy();
    let on_its_own = extracting(&mut bench, None);
    bench.message(asks(working[0], 1, conflict()));
    assert!(quit(&mut bench, Attended).is_empty());
    assert!(quit(&mut bench, Attended).is_empty(), "it was asked already");
    let [_, (prompt, question)] = &open_prompts(&bench)[..] else { panic!("{:?}", open_prompts(&bench)) };
    let prompt = *prompt;
    assert_eq!(*question, PromptQuestion::JobsUnfinished { jobs: vec![working[0], working[1], on_its_own] });
    assert_eq!(bench.view().prompt_document(prompt), None);
    assert_eq!((bench.view().documents().count(), quit_decided(&bench)), (2, vec![]), "nothing has happened yet");

    // What it says stays true.
    bench.message(completed(on_its_own));
    let begun = extracting(&mut bench, None);
    let jobs = vec![working[0], working[1], begun];
    assert_eq!(open_prompts(&bench)[1].1, PromptQuestion::JobsUnfinished { jobs });

    assert_eq!(answer(&mut bench, prompt, PromptAnswer::Chose(ChoiceId("keep"))), []);
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::JobAnswerDoesNotFit { prompt }]);

    let stopped = [working[0], working[1], begun, listings[0], listings[1]].map(cancel);
    assert_eq!(answer(&mut bench, prompt, PromptAnswer::Proceed), stopped);
    assert_eq!((bench.view().documents().count(), open_prompts(&bench)), (0, vec![]));
    for job in [begun, working[0]] {
        bench.message(completed(job));
        assert_eq!(quit_decided(&bench), [], "one of them is still cleaning up");
    }
    // The listings have not ended.
    bench.message(died(working[1], "x"));
    assert_eq!(quit_decided(&bench), [true, true], "once for each that asked");
}

/// Item 5.3, "Until then opens are refused", in every way that leads to one, and whatever else
/// would begin something.
#[test]
fn nothing_is_begun_while_the_app_waits_for_its_jobs_to_stop() {
    let (mut bench, _, _, working) = busy();
    // Asked about no document, and so not gone with one.
    bench.intent(Intent::ActionInvoked { action: ACTION_OPEN, context: ActionContext::default() });
    quit(&mut bench, Attended);
    let (prompt, _) = *open_prompts(&bench).last().unwrap();
    // The app reacts to a closing with more work, which nobody will wait for either.
    bench.state.application.jobs_on_notice = [extract_job(None, JobPromptRoute::Interactive)].into();
    let effects = bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
    let [(begun, _)] = started(&effects)[..] else { panic!("{effects:?}") };
    assert!(effects.iter().any(|effect| matches!(effect, Effect::CommandJob { job, command: JobCommand::Cancel } if *job == begun)));
    assert_eq!(open_prompts(&bench), [], "the file dialog, too");

    let calls = bench.state.application.calls.to_vec().len();
    for intent in [
        common::open("/c.zip", RequestOrigin::FileManager),
        common::rename(RequestOrigin::Automation),
        Intent::ActionInvoked { action: ACTION_OPEN, context: ActionContext::default() },
    ] {
        let said = bench.diagnostics().len();
        assert!(bench.intent(intent).is_empty());
        let [StoreDiagnostic::OperationRefused(refusal)] = &bench.diagnostics()[said..] else { panic!("{:?}", bench.diagnostics()) };
        assert_eq!(refusal.reason, OperationRefusalReason::NotNow);
        assert!(refusal.message.contains("is quitting"), "{refusal}");
    }
    assert_eq!((bench.view().documents().count(), open_prompts(&bench), bench.state.application.calls.to_vec().len()), (0, vec![], calls));

    // It is on its way, so nobody is refused, and nobody is asked.
    quit(&mut bench, Unattended);
    quit(&mut bench, Attended);
    assert_eq!(open_prompts(&bench), []);
    for job in working {
        bench.message(completed(job));
    }
    assert_eq!(quit_decided(&bench), []);
    bench.message(completed(begun));
    assert_eq!(quit_decided(&bench), [true; 3]);
}

/// Item 5.4.
#[test]
fn whoever_would_rather_stay_loses_nothing() {
    let (mut bench, documents, _, working) = busy();
    let before = format!("{:?}", bench.view().jobs().collect::<Vec<_>>());
    quit(&mut bench, Attended);
    let [(prompt, _)] = open_prompts(&bench)[..] else { panic!() };
    assert_eq!(answer(&mut bench, prompt, PromptAnswer::Dismissed), []);
    assert_eq!((quit_decided(&bench), open_prompts(&bench)), (vec![false], vec![]));
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), documents);
    assert_eq!(format!("{:?}", bench.view().jobs().collect::<Vec<_>>()), before);
    // And nothing of it is left to happen later.
    for job in working {
        bench.message(completed(job));
    }
    assert_eq!(quit_decided(&bench), [false]);
    open_and_list(&mut bench, "/c.zip");
    quit(&mut bench, Attended);
    assert_eq!(quit_decided(&bench), [false, true]);
}

/// Item 5.5.
#[test]
fn jobs_that_end_while_it_is_asked_let_the_app_quit() {
    let (mut bench, _, listings, working) = busy();
    quit(&mut bench, Attended);
    bench.message(completed(working[1]));
    assert_eq!((open_prompts(&bench).len(), quit_decided(&bench)), (1, vec![]));
    assert_eq!(commands(bench.message(completed(working[0]))), listings.map(cancel));
    assert_eq!((open_prompts(&bench), bench.view().documents().count()), (vec![], 0));
    assert_eq!(quit_decided(&bench), [true]);
}

/// Item 5.6.
#[test]
fn a_script_is_refused_and_told_what_is_being_done() {
    let (mut bench, documents, _, _) = busy();
    let refusal = |bench: &mut Bench| {
        assert!(quit(bench, Unattended).is_empty());
        let Some(StoreDiagnostic::OperationRefused(refusal)) = bench.diagnostics().pop() else { panic!("{:?}", bench.diagnostics()) };
        assert_eq!(refusal.reason, OperationRefusalReason::NotNow);
        refusal.message
    };
    let why = "This app was not closed, because it is still at work";
    let then = "Wait until that is done, or cancel it, and ask again.";
    assert_eq!(refusal(&mut bench), format!("{why}: Extracting “a.zip”, Extracting “a.zip”. {then}"));
    for _ in 0..3 {
        extracting(&mut bench, None);
    }
    assert_eq!(refusal(&mut bench), format!("{why}: {}, and 2 more. {then}", ["Extracting “a.zip”"; 3].join(", ")));
    assert_eq!(quit_decided(&bench), [], "it was told already");
    assert_eq!((bench.view().documents().collect::<Vec<_>>(), open_prompts(&bench)), (documents.to_vec(), vec![]));

    // A person has been asked. The script is no answer to that, and is not told of the outcome.
    quit(&mut bench, Attended);
    refusal(&mut bench);
    let [(prompt, _)] = open_prompts(&bench)[..] else { panic!() };
    answer(&mut bench, prompt, PromptAnswer::Dismissed);
    assert_eq!(quit_decided(&bench), [false]);
}

/// 0027 item 2.1, and what `CloseEveryWindow` will dispatch: whatever runs.
#[test]
fn closing_everything_is_not_quitting() {
    let (mut bench, documents, listings, working) = busy();
    assert_eq!(commands(bench.intent(Intent::CloseRequested { documents: documents.to_vec() })), listings.map(cancel));
    assert_eq!((open_prompts(&bench), quit_decided(&bench)), (vec![], vec![]));
    assert_eq!(outliving(&bench), working);
}
