//! What jobs ask, whose they are, and what closing and dying do to them (0008 §3; 0007 D4.6;
//! 0027). Through `update` alone.

mod common;

use common::{Bench, extract_job, file, list_job, started};
use diogenes_archive_model::{BackendCandidate, BackendExclusionOrigin, BackendId};
use diogenes_job_proto::{JobCommitReport, JobEnd, JobEvent, JobOutcome, JobWorkerExit};
use diogenes_store::job::{
    JobCommand, JobConflictChoice, JobControl, JobEntryFailedChoice, JobFailure, JobFileFacts, JobId, JobItemLabel, JobPassword, JobPrompt, JobPromptAnswer, JobPromptId,
    JobPromptQuestion, JobPromptRoute, JobPromptScope, JobStartError, JobState,
};
use diogenes_store::testing::{OPERATION_OPEN, OPERATION_RENAME, PARAM_NAME, QUESTION_KEEP, RecordedApplicationCall, RecordingApplication};
use diogenes_store::{
    DocumentFileEvent, DocumentId, DocumentListing, Effect, Intent, JobWork, Message, ParamValue, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, StoreDiagnostic,
    StoreJobEnding,
};
use diogenes_ui_model::ChoiceId;

/// An app that lists what it opens, as an archive manager does.
fn lister() -> Bench {
    Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() })
}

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
    let arguments = vec![(PARAM_NAME, ParamValue::Text("x".to_owned()))];
    bench.intent(Intent::OperationRequested { operation: OPERATION_RENAME, document: None, arguments, origin })
}

/// A job for the person, that may ask.
fn extracting(bench: &mut Bench, document: Option<DocumentId>) -> JobId {
    start(bench, extract_job(document, JobPromptRoute::Interactive), RequestOrigin::FileManager)
}

fn completed(job: JobId) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed: JobCommitReport::default(), diagnostics: vec![] }) }
}

fn asks(job: JobId, id: u64, question: JobPromptQuestion) -> Message {
    Message::JobEvent { job, event: JobEvent::PromptRaised(JobPrompt { id: JobPromptId(id), question }) }
}

fn password() -> JobPromptQuestion {
    JobPromptQuestion::Password { for_entry: None, attempt: 1 }
}

fn conflict() -> JobPromptQuestion {
    let facts = JobFileFacts { label: JobItemLabel("a.txt".to_owned()), path: None, size: Some(1), modified: None };
    JobPromptQuestion::Conflict { existing: facts.clone(), incoming: facts }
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
        Effect::Derive(_) => None,
        effect @ Effect::StartJob(_) => panic!("{effect:?}"),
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
    let misfits = [PromptAnswer::Job(overwrite()), PromptAnswer::Proceed, PromptAnswer::Chose(ChoiceId("keep")), PromptAnswer::Gathered(vec![])];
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
        fn notice(&mut self, notice: diogenes_store::StoreNotice<'_>, scope: &mut diogenes_store::StoreUpdateScope<'_>) {
            if let diogenes_store::StoreNotice::QuestionChosen { prompt, choice, .. } = notice {
                self.0.push((prompt, Some(choice)));
            }
            self.0.push((scope.ask(QUESTION_KEEP, diogenes_store::PhraseArguments::NONE, None), None));
        }
        fn derive_observables(&self, _: &mut diogenes_store::ObservableWriter<'_>) {}
    }

    let store = diogenes_store::StoreState::new(&diogenes_store::testing::SYNTHETIC_APP, common::PLATFORM, common::NONCE);
    let mut state = diogenes_store::AppState { store, application: Asking::default() };
    let mut changed = diogenes_store::ChangeSet::new(&diogenes_store::testing::SYNTHETIC_APP);
    let mut open = |state: &mut diogenes_store::AppState<Asking>, path, origin| {
        diogenes_store::update(state, diogenes_store::StoreInput::Intent(common::open(path, origin)), &mut changed);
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

    bench.message(completed(extraction));
    assert_eq!(outliving(&bench), []);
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
    bench.message(Message::JobEnded { job: listing, end: JobEnd::NotStarted { error } });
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
    let next = started(&bench.message(Message::JobEnded { job: listing, end: cancelled.clone() }))[0].0;
    assert_eq!(outliving(&bench), [extraction, next], "one for the person goes on");
    let ended = RecordedApplicationCall::JobEnded { job: listing, end: cancelled };
    assert_eq!(bench.state.application.calls.to_vec().last(), Some(&ended), "the app is told, closed or not");

    let effects = bench.message(completed(extraction));
    let [Effect::StartJob(request), Effect::CommandJob { job, command: JobCommand::Cancel }] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!(request.id, *job, "one that only whoever looks would want is stopped at once");
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::JobForClosedDocument { job: *job, document }]);
    assert_eq!(outliving(&bench), [next]);
    let job = *job;
    bench.message(completed(job));
    assert_eq!(bench.view().job(job).unwrap().ending, Some(StoreJobEnding::Completed { entries_left_out: 0 }));
}

// ---- a worker that died of an archive (0007 D4.6) -------------------------------------------------

fn died(job: JobId, of: &str) -> Message {
    let candidate = Some(BackendCandidate::Backend(BackendId(of.to_owned())));
    Message::JobEnded { job, end: JobEnd::WorkerDied { exit: JobWorkerExit::Signal(11), candidate, last_entry: None, stderr_tail: String::new() } }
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
    bench.message(Message::DocumentFile { document, event: DocumentFileEvent::MovedTo("/moved.zip".into()) });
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
    let end = JobEnd::WorkerDied { exit: JobWorkerExit::Code(1), candidate: None, last_entry: None, stderr_tail: String::new() };
    assert!(bench.message(Message::JobEnded { job, end }).is_empty());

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
