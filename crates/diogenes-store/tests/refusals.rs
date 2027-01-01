//! Who hears that something was refused (0030): row by row of its table, and that one gesture is told
//! once. Through `update`, with nothing running.

mod common;

use common::{Bench, extract_job, file, list_job, open, rename, started};
use diogenes_archive_model::{BackendCandidate, BackendId};
use diogenes_job_model::{JobEnd, JobOutcome, JobWorkerExit};
use diogenes_job_proto::ArchiveJobEnd;
use diogenes_store::job::{JobId, JobPromptRoute};
use diogenes_store::testing::{
    ACTION_RESET_NAME, OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_DESTINATION, QUESTION_KEEP, RecordingApplication, RecordingSink, SYNTHETIC_APP, SyntheticCollection, answer_callers, document_id, refusals, remote, job_ended, update_where_each_is_where_it_says,
};
use diogenes_store::{
    ActionContext, AppState, ChangeSet, ComputedParamRequest, DocumentFileEvent, DocumentId, Intent, Message, NoticeAnswer, ObservableWriter, OpenedDocument, OperationCall,
    OperationItemOutcome, OperationItemStep, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationSubject, ParamValue, PendingOutcome, PhraseArguments,
    PromptAnswer, RefusalHearer, RequestAttendance, RequestOrigin, StoreApplication, StoreDiagnostic, StoreInput, StoreNotice, StoreRefusalReport, StoreRefusedThing,
    StoreState, StoreTuning, StoreUpdateScope, StoreView,
};
use diogenes_ui_model::ChoiceId;

const GESTURES: [RequestOrigin; 5] =
    [RequestOrigin::FileManager, RequestOrigin::OpenPanel, RequestOrigin::Recents, RequestOrigin::DragAndDrop, RequestOrigin::Clipboard];
const NO_GESTURES: [RequestOrigin; 2] = [RequestOrigin::Automation, RequestOrigin::Restoration];

fn refusal(reason: OperationRefusalReason) -> OperationRefusal {
    OperationRefusal { operation: OPERATION_EXTRACT, reason, message: "Not now. Try tomorrow.".to_owned() }
}

fn not_now() -> OperationRefusal {
    refusal(OperationRefusalReason::NotNow)
}

fn item(step: OperationItemStep) -> NoticeAnswer {
    NoticeAnswer::Item(OperationItemOutcome { document: OpenedDocument::NotOpen, step })
}

fn refused_item() -> NoticeAnswer {
    item(OperationItemStep::Refused(not_now()))
}

/// An app that refuses the next `times` things it is told of.
fn refuses_opens(times: usize) -> Bench {
    Bench::new(RecordingApplication { answers_on_notice: vec![refused_item(); times].into(), ..Default::default() })
}

fn refuses_to_perform() -> Bench {
    Bench::new(RecordingApplication { outcomes: [OperationOutcome::Refused(not_now())].into(), ..Default::default() })
}

fn completed() -> JobEnd {
    JobEnd::Reported(JobOutcome::Completed { committed: Default::default(), account: Default::default() })
}

fn told(bench: &Bench) -> &[StoreRefusalReport] {
    refusals(&bench.state.store)
}

fn logged(bench: &Bench) -> usize {
    bench.diagnostics().iter().filter(|said| matches!(said, StoreDiagnostic::OperationRefused(_))).count()
}

fn ask(bench: &mut Bench, intent: Intent) -> PendingOutcome {
    let (input, pending) = remote(intent);
    bench.feed(input);
    answer_callers(&mut bench.state.store);
    pending
}

/// One thing, refused to the person, over the window of `beside`.
fn one(beside: Option<DocumentId>, about: Option<&str>) -> [StoreRefusalReport; 1] {
    [StoreRefusalReport { beside, refused: vec![StoreRefusedThing { about: about.map(file), refusal: not_now() }] }]
}

/// 0030 items 2.1 and 3, whole.
#[test]
fn who_hears_is_decided_by_these_three_things() {
    use OperationRefusalReason::*;
    let param = PARAM_DESTINATION;
    for reason in [Undeclared, BadArgument { param }, BadSubject, NoComputedValue { param }, NotNow, AnswerLost] {
        for is_a_gesture in [true, false] {
            assert_eq!(RefusalHearer::of(true, is_a_gesture, reason), RefusalHearer::Caller, "instead of the person");
        }
        assert_eq!(RefusalHearer::of(false, false, reason), RefusalHearer::LogAlone);
        let person = if reason == AnswerLost { RefusalHearer::LogAlone } else { RefusalHearer::Person };
        assert_eq!(RefusalHearer::of(false, true, reason), person);
    }
}

// ---- the table, row by row -----------------------------------------------------------------

/// Rows 1 and 2, for what is opened.
#[test]
fn what_is_refused_of_an_open_is_told_to_the_person_only_after_a_gesture() {
    for (origin, is_a_gesture) in GESTURES.map(|origin| (origin, true)).into_iter().chain(NO_GESTURES.map(|origin| (origin, false))) {
        let mut bench = refuses_opens(1);
        bench.intent(open("/a.zip", origin));
        assert_eq!(told(&bench), &one(None, Some("/a.zip"))[..usize::from(is_a_gesture)], "{origin:?}");
        assert_eq!(logged(&bench), 1, "{origin:?}");

        let mut bench = refuses_opens(1);
        let pending = ask(&mut bench, open("/a.zip", origin));
        assert_eq!((told(&bench), logged(&bench)), (&[][..], 1), "{origin:?}: the caller hears it, and no person");
        assert!(!pending.outcome().unwrap().unwrap().all_done());
    }
}

/// Rows 1 and 2, for what is asked for by name. This is the motion's own example: "Extract Here" in a
/// file manager never goes through `notice`.
#[test]
fn what_perform_refuses_is_told_to_the_person_only_after_a_gesture() {
    for (origin, is_a_gesture) in GESTURES.map(|origin| (origin, true)).into_iter().chain(NO_GESTURES.map(|origin| (origin, false))) {
        let mut bench = refuses_to_perform();
        bench.intent(rename(origin));
        assert_eq!(told(&bench), &one(None, None)[..usize::from(is_a_gesture)], "{origin:?}");
        assert_eq!(logged(&bench), 1, "{origin:?}");

        let mut bench = refuses_to_perform();
        let pending = ask(&mut bench, rename(origin));
        assert_eq!((pending.outcome(), told(&bench), logged(&bench)), (Some(Err(not_now())), &[][..], 1), "{origin:?}");
    }
}

/// Also if the library refuses it, before the application has heard of it.
#[test]
fn what_the_library_refuses_is_told_as_well() {
    let mut bench = Bench::new(RecordingApplication::default());
    let gone = bench.open("/a.zip");
    bench.intent(Intent::CloseRequested { documents: vec![gone] });
    let request = Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Document(gone), arguments: vec![], origin: RequestOrigin::FileManager };
    bench.intent(request);
    let [StoreRefusalReport { beside, refused }] = told(&bench) else { panic!("{:?}", told(&bench)) };
    assert_eq!((*beside, &refused[0].about), (Some(gone), &None), "the realiser finds that it has closed");
    assert_eq!(refused[0].refusal.reason, OperationRefusalReason::NotNow);
    let said = &refused[0].refusal.message;
    assert!(said.contains("not open any more") && !said.contains("DocumentId"), "{said}");
}

/// Row 3: an action of ours, at once, and after its question.
#[test]
fn what_is_refused_of_an_action_is_told_over_the_window_it_was_made_in() {
    let mut bench = refuses_to_perform();
    let document = bench.open("/a.zip");
    bench.intent(Intent::ActionInvoked { action: ACTION_RESET_NAME, context: ActionContext::of_document(document) });
    assert_eq!(told(&bench), [], "it is asked about first, as anything in the synthetic app is");
    let prompt = bench.view().prompts().next().unwrap().0;
    bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
    assert_eq!(told(&bench), one(Some(document), Some("/a.zip")));

    // Refused before anything could be asked, and in no window.
    let mut bench = Bench::new(RecordingApplication::default());
    let action = diogenes_store::testing::ACTION_EXTRACT_SELECTED;
    bench.intent(Intent::ActionInvoked { action, context: ActionContext::default() });
    let [StoreRefusalReport { beside: None, refused }] = told(&bench) else { panic!("{:?}", told(&bench)) };
    assert!(refused[0].refusal.message.contains("neither was named"), "{refused:?}");
}

/// Asks a question for everything that is opened, and refuses whatever is answered.
#[derive(Debug, Default)]
struct RefusesTheAnswer;

impl StoreApplication for RefusesTheAnswer {
    fn perform(&mut self, _: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        OperationOutcome::Completed
    }
    fn compute_param(&self, _: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        Err(not_now())
    }
    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        match notice {
            StoreNotice::QuestionChosen { .. } => refused_item(),
            StoreNotice::OpenResolved { resolution, .. } => {
                scope.ask(QUESTION_KEEP, PhraseArguments::NONE, resolution.document.id());
                item(OperationItemStep::Done)
            }
            _ => NoticeAnswer::Nothing,
        }
    }
    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
}

/// Rows 4 and 5.
#[test]
fn what_is_refused_of_an_answered_question_is_told_if_a_person_answered_it() {
    let new = || AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE), application: RefusesTheAnswer };
    let give = |state: &mut AppState<RefusesTheAnswer>, input| {
        update_where_each_is_where_it_says(state, input, &mut ChangeSet::new(&SYNTHETIC_APP));
        answer_callers(&mut state.store);
    };
    let refused = |state: &AppState<RefusesTheAnswer>| state.store.diagnostics().filter(|said| matches!(said, StoreDiagnostic::OperationRefused(_))).count();
    let answer = |state: &AppState<RefusesTheAnswer>| {
        let prompt = state.store.view().prompts().next().unwrap().0;
        Intent::PromptAnswered { prompt, answer: PromptAnswer::Chose(ChoiceId("drop")) }
    };

    let mut state = new();
    give(&mut state, StoreInput::Intent(open("/a.zip", RequestOrigin::FileManager)));
    let document = state.store.view().documents().next().unwrap();
    let intent = answer(&state);
    give(&mut state, StoreInput::Intent(intent));
    assert_eq!((refusals(&state.store), refused(&state)), (&one(Some(document), Some("/a.zip"))[..], 1));

    // From a thread that waits, it is the answer to that.
    let mut state = new();
    give(&mut state, StoreInput::Intent(open("/a.zip", RequestOrigin::FileManager)));
    let (input, pending) = remote(answer(&state));
    give(&mut state, input);
    assert_eq!((pending.outcome(), refusals(&state.store), refused(&state)), (Some(Err(not_now())), &[][..], 1));

    // Nobody was there to be asked.
    let mut state = new();
    give(&mut state, StoreInput::Intent(open("/a.zip", RequestOrigin::Automation)));
    assert_eq!((refusals(&state.store), refused(&state)), (&[][..], 1));
}

/// Rows 6 and 7.
#[test]
fn what_is_refused_when_a_job_ends_is_told_if_it_was_attended_and_nobody_waits() {
    let after_a_job_of = |origin, with_caller| {
        let mut bench = Bench::new(RecordingApplication { jobs_on_perform: [extract_job(None, JobPromptRoute::Unattended)].into(), ..Default::default() });
        let pending = if with_caller { Some(ask(&mut bench, rename(origin))) } else { bench.intent(rename(origin)); None };
        let job = bench.view().jobs().next().unwrap().0;
        bench.state.application.answers_on_notice = [refused_item()].into();
        bench.message(Message::JobEnded { job, end: completed(), archive: None });
        answer_callers(&mut bench.state.store);
        if let Some(pending) = pending {
            assert!(pending.outcome().unwrap().unwrap().all_done(), "the caller hears the job's end, as before");
        }
        assert_eq!(logged(&bench), 1);
        told(&bench).to_vec()
    };
    assert_eq!(after_a_job_of(RequestOrigin::FileManager, false), one(None, Some("/a.zip")), "with what the job worked on");
    assert_eq!(after_a_job_of(RequestOrigin::Automation, false), []);
    assert_eq!(after_a_job_of(RequestOrigin::FileManager, true), []);
    assert_eq!(after_a_job_of(RequestOrigin::Automation, true), []);
}

/// It is told where the job was begun, also if another took its place, and not where the archive
/// happens to be open.
#[test]
fn a_jobs_refusal_is_told_over_the_window_in_which_it_was_begun() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let begin = |bench: &mut Bench, intent| {
        bench.state.application.jobs_on_notice = [extract_job(Some(document), JobPromptRoute::Interactive)].into();
        bench.intent(intent);
        let job = bench.view().jobs().last().unwrap().0;
        bench.state.application.answers_on_notice = [refused_item()].into();
        bench.message(Message::JobEnded { job, end: completed(), archive: None });
        told(bench).last().unwrap().beside
    };
    let dropped = Intent::OpenRequested { locations: vec![file("/b.zip")], origin: RequestOrigin::DragAndDrop, beside: Some(document) };
    assert_eq!(begin(&mut bench, dropped), Some(document));
    assert_eq!(begin(&mut bench, open("/c.zip", RequestOrigin::FileManager)), None);
}

/// Row 8: the platform said something, and nobody asked for anything.
#[test]
fn what_is_refused_to_the_platform_is_only_logged() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    bench.state.application.answers_on_notice = [refused_item(), refused_item()].into();
    bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged });
    assert_eq!((told(&bench), logged(&bench)), (&[][..], 1));
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert_eq!((told(&bench), logged(&bench)), (&[][..], 2));
}

/// Row 9.
#[test]
fn a_quit_that_is_refused_is_told_to_whoever_waits_and_to_nobody_else() {
    let at_work = || {
        let mut bench = Bench::new(RecordingApplication { jobs_on_notice: [extract_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() });
        bench.open("/a.zip");
        bench
    };
    let quit = Intent::QuitRequested { attendance: RequestAttendance::Unattended };
    let mut bench = at_work();
    bench.intent(quit.clone());
    assert_eq!((told(&bench), logged(&bench)), (&[][..], 1));
    let mut bench = at_work();
    let pending = ask(&mut bench, quit);
    assert!(pending.outcome().unwrap().is_err());
    assert_eq!((told(&bench), logged(&bench)), (&[][..], 1));
}

// ---- after a job, whose it was ---------------------------------------------------------------

/// How many people were told when the app refused to go on after `job`.
fn told_after(bench: &mut Bench, job: JobId) -> usize {
    let before = told(bench).len();
    bench.state.application.answers_on_notice = [refused_item()].into();
    bench.message(Message::JobEnded { job, end: completed(), archive: None });
    told(bench).len() - before
}

fn begin(bench: &mut Bench, origin: RequestOrigin) -> JobId {
    bench.state.application.jobs_on_perform.push_back(extract_job(None, JobPromptRoute::Interactive));
    started(&bench.intent(rename(origin)))[0].0
}

fn died(job: JobId, candidate: Option<BackendCandidate>) -> Message {
    job_ended(job, ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new()))
}

/// Somebody opens an archive, and a script happens to ask for the same one meanwhile. The script is told
/// how the job ended, and of the refusal nothing (0030 "Deferred" 3): the person must be.
#[test]
fn a_script_that_waits_for_a_persons_job_does_not_keep_a_refusal_from_the_person() {
    let lister = || Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    let mut bench = lister();
    let persons = started(&bench.intent(open("/a.zip", RequestOrigin::FileManager)))[0].0;
    let script = ask(&mut bench, open("/a.zip", RequestOrigin::Automation));
    assert!(!script.jobs()[0].begun_by_this_request);
    assert_eq!(told_after(&mut bench, persons), 1);

    // The other way round it is the caller's, who said that somebody will be told.
    let mut bench = lister();
    let caller = ask(&mut bench, open("/a.zip", RequestOrigin::FileManager));
    let job = caller.jobs()[0].job;
    bench.intent(open("/a.zip", RequestOrigin::FileManager));
    assert_eq!(told_after(&mut bench, job), 0);

    // Also if it was done again, and if the caller has lost interest.
    let mut bench = lister();
    let caller = ask(&mut bench, open("/a.zip", RequestOrigin::FileManager));
    let effects = bench.message(died(caller.jobs()[0].job, Some(BackendCandidate::Backend(BackendId("x".to_owned())))));
    drop(caller);
    let again = started(&effects)[0].0;
    assert_eq!(told_after(&mut bench, again), 0);
}

/// Somebody may be there to be asked when a session is put back, or when a file is seen to change, and has not
/// just done anything (0030 "Why not `attendance()`").
#[test]
fn what_is_refused_after_a_job_that_no_gesture_began_is_told_to_nobody() {
    for (origin, told) in [(RequestOrigin::FileManager, 1), (RequestOrigin::Restoration, 0), (RequestOrigin::Automation, 0)] {
        let mut bench = Bench::new(RecordingApplication::default());
        let job = begin(&mut bench, origin);
        assert_eq!(told_after(&mut bench, job), told, "{origin:?}");
    }

    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    bench.state.application.jobs_on_notice = [extract_job(None, JobPromptRoute::Interactive), extract_job(None, JobPromptRoute::Interactive)].into();
    let after_a_change = started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0;
    // What follows from a job is as little a gesture as that was, and as much.
    let next = started(&bench.message(Message::JobEnded { job: after_a_change, end: completed(), archive: None }))[0].0;
    assert_eq!(told_after(&mut bench, next), 0);

    let gesture = begin(&mut bench, RequestOrigin::FileManager);
    bench.state.application.jobs_on_notice = [extract_job(None, JobPromptRoute::Interactive)].into();
    let next = started(&bench.message(Message::JobEnded { job: gesture, end: completed(), archive: None }))[0].0;
    assert_eq!(told_after(&mut bench, next), 1);
}

/// The window is still there, and shows the document that took the other's place.
#[test]
fn what_is_refused_is_told_in_the_window_whose_document_was_given_up() {
    let mut bench = Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    let failed = bench.open("/bad.zip");
    let listing = bench.view().jobs().next().unwrap().0;
    bench.message(died(listing, None));

    bench.state.application.answers_on_notice = [item(OperationItemStep::Done), refused_item()].into();
    let locations = vec![file("/good.zip"), file("/refused.zip")];
    bench.intent(Intent::OpenRequested { locations, origin: RequestOrigin::DragAndDrop, beside: Some(failed) });
    let good = bench.view().document_at(&file("/good.zip")).unwrap();
    assert_eq!(bench.view().opening(good).unwrap().instead_of, Some(failed));
    assert_eq!(told(&bench)[0].beside, Some(good));
}

// ---- what is told --------------------------------------------------------------------------

/// "Extract Here" on forty archives is one alert and not forty.
#[test]
fn whatever_one_gesture_asked_for_is_told_together_and_in_order() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/open.zip");
    // The first is done.
    bench.state.application.answers_on_notice = std::iter::once(item(OperationItemStep::Done)).chain(vec![refused_item(); 40]).collect();
    let locations: Vec<_> = (0..41).map(|nth| file(&format!("/{nth}.zip"))).collect();
    bench.intent(Intent::OpenRequested { locations: locations.clone(), origin: RequestOrigin::DragAndDrop, beside: Some(document) });

    let [StoreRefusalReport { beside, refused }] = told(&bench) else { panic!("{:?}", told(&bench)) };
    assert_eq!(*beside, Some(document));
    assert_eq!(refused.iter().map(|thing| thing.about.clone().unwrap()).collect::<Vec<_>>(), locations[1..]);
    assert_eq!(logged(&bench), 40);

    // The next gesture is told by itself, though it is in the same turn.
    bench.state.application.answers_on_notice = [refused_item()].into();
    bench.intent(open("/again.zip", RequestOrigin::FileManager));
    assert_eq!(told(&bench).len(), 2);
}

/// Forty that a script asked for are in its answer.
#[test]
fn what_a_caller_is_refused_is_in_its_answer_and_nowhere_else() {
    let mut bench = refuses_opens(40);
    let locations = (0..41).map(|nth| file(&format!("/{nth}.zip"))).collect();
    let pending = ask(&mut bench, Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
    let Some(Ok(diogenes_store::OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
    assert_eq!(items.iter().filter(|item| item.status_word() == "refused").count(), 40);
    assert_eq!((told(&bench), logged(&bench)), (&[][..], 40));
}

/// 0030 item 1.3: an app that says nothing of an open has made a mistake, and it is not known that
/// anything went wrong.
#[test]
fn an_open_that_the_app_says_nothing_of_is_lost() {
    let mut bench = Bench::new(RecordingApplication { answers_on_notice: vec![NoticeAnswer::Nothing; 2].into(), ..Default::default() });
    bench.intent(open("/a.zip", RequestOrigin::FileManager));
    assert_eq!(told(&bench), [], "it may well be open");
    assert!(matches!(&bench.diagnostics()[..], [StoreDiagnostic::OpenNotAnswered { location }, StoreDiagnostic::OperationRefused(refusal)]
        if *location == file("/a.zip") && refusal.reason == OperationRefusalReason::AnswerLost));

    let pending = ask(&mut bench, open("/b.zip", RequestOrigin::Automation));
    let Some(Ok(diogenes_store::OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
    assert!(matches!(&items[0].end, diogenes_store::OperationItemEnd::Refused(refusal) if refusal.reason == OperationRefusalReason::AnswerLost));
    assert!(matches!(items[0].document, OpenedDocument::Created(_)), "which the store knows by itself");
}

/// 0030 item 1.4: of what answers another notice only a refusal is of use.
#[test]
fn what_is_not_refused_when_a_job_ends_changes_nothing() {
    let mut bench = Bench::new(RecordingApplication { jobs_on_notice: [list_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() });
    bench.open("/a.zip");
    let job = bench.view().jobs().next().unwrap().0;
    let before = bench.diagnostics().len();
    bench.state.application.answers_on_notice = [item(OperationItemStep::AwaitsJob(JobId(1)))].into();
    bench.message(Message::JobEnded { job, end: completed(), archive: None });
    assert_eq!((told(&bench), bench.diagnostics().len()), (&[][..], before));
}

/// As a sink writes it to its log: what it was to be done to, and why not.
#[test]
fn a_refused_thing_can_be_read_in_a_log() {
    let mut bench = Bench::new(RecordingApplication::default());
    let outer = bench.open("/a.zip");
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(1).snapshot();
    let nested = diogenes_store::DocumentLocation::Nested { outer, entry: rows.child_at(None, diogenes_store::SnapshotRow::new(0)) };
    let line = |about| StoreRefusedThing { about, refusal: not_now() }.to_string();
    assert_eq!(line(Some(file("/a.zip"))), format!("“{}”: Not now. Try tomorrow.", diogenes_store::testing::whole_path("/a.zip").display()));
    assert_eq!(line(Some(nested)), "an archive inside another archive: Not now. Try tomorrow.");
    assert_eq!(line(None), "Not now. Try tomorrow.");
}

/// 0030 item 2.5: a click that was in flight is not refused.
#[test]
fn an_input_that_is_dropped_is_not_told() {
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(Intent::CloseRequested { documents: vec![document_id(9)] });
    assert_eq!((told(&bench), logged(&bench), bench.diagnostics().len()), (&[][..], 0, 1));
}

/// It is an event: in one turn and no other. And from another thread there is a way in that waits for
/// nothing, so that the person hears.
#[test]
fn it_is_told_in_one_turn_also_if_the_gesture_came_from_another_thread() {
    let rig = common::Rig::new(RecordingApplication { answers_on_notice: vec![refused_item(); 2].into(), ..Default::default() }, StoreTuning::default());
    let inbox = rig.store.inbox().clone();
    std::thread::spawn(move || {
        inbox.dispatch(open("/a.zip", RequestOrigin::FileManager));
        // A dropped answer is one that somebody asked for all the same.
        drop(inbox.request(open("/b.zip", RequestOrigin::FileManager)));
    })
    .join()
    .unwrap();
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns[0].refusals, one(None, Some("/a.zip")));
    rig.open_and_see("/c.zip", &mut sink);
    assert!(sink.turns.len() > 1 && sink.turns[1..].iter().all(|turn| turn.refusals.is_empty()), "{sink:?}");
}
