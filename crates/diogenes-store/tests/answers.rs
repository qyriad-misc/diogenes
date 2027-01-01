//! What a caller is told who asked for several things at once: one answer, thing by thing, when all of
//! them are over (0029). Through `update`, with nothing running.

mod common;

use common::{Bench, file, rename};
use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, BackendId};
use diogenes_job_model::{JobCommitReport, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome};
use diogenes_store::job::{JobAccountCounts, JobCommand, JobFailure, JobId, JobStartError};
use diogenes_store::testing::{
    OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_ENTRIES, PARAM_FILE, PARAM_NAME, RecordingApplication, SYNTHETIC_APP, answer_callers, answer_of_nothing_more, job_has_listed, refusals, remote, job_ended, update_where_each_is_where_it_says,
};
use diogenes_store::{
    AppState, AwaitedJob, ChangeSet, ComputedParamRequest, Effect, Intent, NoticeAnswer, ObservableWriter, OpenedDocument, OperationCall, OperationCompletion,
    OperationItemCompletion, OperationItemEnd, OperationItemOutcome, OperationItemStep, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationSubject, OperationThing, ParamValue,
    PendingOutcome, RequestOrigin, StoreApplication, StoreDiagnostic, StoreJobEnding, StoreNotice, StoreState, StoreUpdateScope, StoreView,
};
use diogenes_ui_model::{AppDefinition, OperationAnswers, ParamId, ParamType};

/// Lists whatever it opens, and awaits the listing that is under way, as an archive manager does.
fn lists_what_it_opens() -> Bench {
    Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() })
}

/// A script asks for these to be opened, and waits.
fn call(bench: &mut Bench, paths: &[&str]) -> PendingOutcome {
    let locations = paths.iter().map(|path| file(path)).collect();
    let (input, pending) = remote(Intent::OpenRequested { locations, origin: RequestOrigin::Automation, beside: None });
    bench.feed(input);
    answer_callers(&mut bench.state.store);
    pending
}

fn end(bench: &mut Bench, job: JobId, end: ArchiveJobEnd) -> Vec<Effect> {
    let effects = bench.message(job_ended(job, end));
    answer_callers(&mut bench.state.store);
    effects
}

fn found_nothing() -> ArchiveJobFindings {
    ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared }
}

fn done() -> ArchiveJobEnd {
    ArchiveJobEnd::reported(ArchiveJobOutcome::completed(JobCommitReport::default(), Default::default(), vec![], found_nothing()))
}

fn never_started() -> ArchiveJobEnd {
    ArchiveJobEnd::not_started(JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() })
}

fn is_dead_of(backend: &str) -> ArchiveJobEnd {
    let candidate = Some(BackendCandidate::Backend(BackendId(backend.to_owned())));
    ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new())
}

#[track_caller]
fn items(pending: &PendingOutcome) -> Vec<OperationItemCompletion> {
    match pending.outcome() {
        Some(Ok(OperationCompletion::ForEach(items))) => items,
        other => panic!("an answer for each thing was expected: {other:?}"),
    }
}

fn words(pending: &PendingOutcome) -> Vec<&'static str> {
    items(pending).iter().map(OperationItemCompletion::status_word).collect()
}

fn jobs_of(pending: &PendingOutcome) -> Vec<JobId> {
    pending.jobs().iter().map(|awaited| awaited.job).collect()
}

const COMPLETED: OperationItemEnd = OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE });

#[test]
fn one_answer_comes_when_the_last_of_them_is_over_and_in_the_order_asked() {
    let mut bench = lists_what_it_opens();
    let open = bench.open("/open.zip");
    let listing = bench.view().jobs().next().unwrap().0;
    end(&mut bench, listing, done());

    let pending = call(&mut bench, &["/a.zip", "/open.zip", "/b.zip"]);
    let [a, b] = pending.jobs()[..] else { panic!("{:?}", pending.jobs()) };
    assert!(a.begun_by_this_request && b.begun_by_this_request);
    assert_eq!(pending.outcome(), None);

    // The later one ends first, and one of nobody's in between.
    end(&mut bench, b.job, never_started());
    assert_eq!((pending.outcome(), pending.jobs()), (None, vec![a]), "those still awaited");
    end(&mut bench, a.job, done());
    assert_eq!(pending.jobs(), []);

    let items = items(&pending);
    let asked: Vec<_> = items.iter().map(|item| item.asked_for.clone()).collect();
    assert_eq!(asked, [file("/a.zip"), file("/open.zip"), file("/b.zip")]);
    assert_eq!((items[0].document, &items[0].end), (OpenedDocument::Created(bench.view().document_at(&file("/a.zip")).unwrap()), &COMPLETED));
    assert_eq!((items[1].document, &items[1].end), (OpenedDocument::AlreadyOpen(open), &OperationItemEnd::Done));
    assert!(matches!(items[2].end, OperationItemEnd::JobEnded(StoreJobEnding::Failed(_))));
    assert!(!pending.outcome().unwrap().unwrap().all_done());
}

#[test]
fn one_thing_is_a_list_of_one_and_none_a_list_of_none() {
    let mut bench = Bench::new(RecordingApplication::default());
    let pending = call(&mut bench, &["/a.zip"]);
    assert_eq!(words(&pending), ["done"]);
    let pending = call(&mut bench, &[]);
    assert_eq!(items(&pending), []);
}

/// What was asked for is done when everything is listed (0037 item 4.1): on a share the rest may take
/// half a minute more, and what becomes of that is no answer to an open. Whoever asks meanwhile
/// need not wait at all.
#[test]
fn who_waits_for_a_listing_is_answered_when_it_has_sent_everything() {
    let mut bench = lists_what_it_opens();
    let pending = call(&mut bench, &["/a.zip"]);
    let [AwaitedJob { job, .. }] = pending.jobs()[..] else { panic!("{:?}", pending.jobs()) };
    bench.message(job_has_listed(job, 0));
    answer_callers(&mut bench.state.store);
    assert_eq!((words(&pending), pending.jobs()), (vec!["done"], vec![]));
    assert_eq!(words(&call(&mut bench, &["/a.zip"])), ["done"]);
    end(&mut bench, job, is_dead_of("x"));
    assert_eq!(words(&pending), ["done"]);
}

/// The fault that 0029's judge found: the second was told `Done` of a file that then failed.
#[test]
fn two_callers_for_one_file_hear_the_same_when_it_is_over() {
    let mut bench = lists_what_it_opens();
    let first = call(&mut bench, &["/bad.zip"]);
    let second = call(&mut bench, &["/bad.zip"]);
    let [AwaitedJob { job, begun_by_this_request: true }] = first.jobs()[..] else { panic!("{:?}", first.jobs()) };
    assert_eq!(second.jobs(), [AwaitedJob { job, begun_by_this_request: false }], "it is the other's, and not to be cancelled");
    assert_eq!((first.outcome(), second.outcome()), (None, None));

    end(&mut bench, job, never_started());
    assert_eq!((words(&first), words(&second)), (vec!["failed"], vec!["failed"]));
    assert!(matches!(items(&first)[0].document, OpenedDocument::Created(_)));
    assert!(matches!(items(&second)[0].document, OpenedDocument::AlreadyOpen(_)));
}

#[test]
fn a_path_given_twice_is_answered_twice() {
    let mut bench = lists_what_it_opens();
    let pending = call(&mut bench, &["/a.zip", "/a.zip"]);
    let [awaited] = pending.jobs()[..] else { panic!("each job once: {:?}", pending.jobs()) };
    assert!(awaited.begun_by_this_request, "by the one, for both");
    end(&mut bench, awaited.job, done());
    let items = items(&pending);
    assert_eq!((&items[0].end, &items[1].end), (&COMPLETED, &COMPLETED));
    assert!(matches!((items[0].document, items[1].document), (OpenedDocument::Created(new), OpenedDocument::AlreadyOpen(old)) if new == old));
}

/// 0007 D4.6: a worker died, and the listing is done again without what it died of.
#[test]
fn an_item_whose_listing_is_done_again_waits_for_the_other() {
    let mut bench = lists_what_it_opens();
    let theirs = call(&mut bench, &["/a.zip"]);
    let mine = call(&mut bench, &["/a.zip", "/b.zip"]);
    let [a, b] = jobs_of(&mine)[..] else { panic!() };

    let effects = end(&mut bench, a, is_dead_of("x"));
    let [(again, _)] = common::started(&effects)[..] else { panic!("{effects:?}") };
    assert_eq!((theirs.outcome(), mine.outcome()), (None, None), "it is still being done");
    assert_eq!(theirs.jobs(), [AwaitedJob { job: again, begun_by_this_request: true }], "as much theirs as the first was");
    assert_eq!(mine.jobs(), [AwaitedJob { job: again, begun_by_this_request: false }, AwaitedJob { job: b, begun_by_this_request: true }]);

    end(&mut bench, b, done());
    end(&mut bench, again, done());
    assert_eq!((words(&theirs), words(&mine)), (vec!["done"], vec!["done", "done"]));
}

/// 0027: closing a document stops its listing, and nobody is left waiting for it.
#[test]
fn an_item_whose_document_is_closed_meanwhile_was_cancelled() {
    let mut bench = lists_what_it_opens();
    let pending = call(&mut bench, &["/a.zip", "/b.zip"]);
    let [a, b] = jobs_of(&pending)[..] else { panic!() };
    let closed = bench.view().document_at(&file("/a.zip")).unwrap();
    let effects = bench.intent(Intent::CloseRequested { documents: vec![closed] });
    assert!(effects.iter().any(|effect| matches!(effect, Effect::CommandJob { job, command: JobCommand::Cancel } if *job == a)), "{effects:?}");

    end(&mut bench, b, done());
    assert_eq!(pending.outcome(), None);
    end(&mut bench, a, ArchiveJobEnd::reported(ArchiveJobOutcome::cancelled(Default::default(), vec![], vec![], found_nothing())));
    assert_eq!(words(&pending), ["cancelled", "done"]);
    assert_eq!(items(&pending)[0].document, OpenedDocument::Created(closed), "it has been closed since");
}

/// What was refused does not keep the others from being done, nor is it the whole call that was.
#[test]
fn a_refused_item_is_one_answer_among_others_also_if_there_are_no_others() {
    let refused = |reason| NoticeAnswer::Item(OperationItemOutcome { document: OpenedDocument::NotOpen, step: OperationItemStep::Refused(refusal(reason)) });
    let mut bench = lists_what_it_opens();
    bench.state.application.answers_on_notice = [refused(OperationRefusalReason::NotNow)].into();
    let pending = call(&mut bench, &["/a.zip", "/b.zip"]);
    let job = jobs_of(&pending)[0];
    end(&mut bench, job, done());
    assert_eq!(words(&pending), ["refused", "done"]);

    bench.state.application.answers_on_notice = [refused(OperationRefusalReason::NotNow)].into();
    assert_eq!(words(&call(&mut bench, &["/c.zip"])), ["refused"]);
}

/// 0029 item 4.2 and 4.5.
#[test]
fn a_job_that_is_over_answers_at_once_and_one_that_never_was_loses_its_own_answer_alone() {
    let mut bench = lists_what_it_opens();
    bench.open("/a.zip");
    let known = bench.view().jobs().next().unwrap().0;
    end(&mut bench, known, never_started());

    let awaits = |job| NoticeAnswer::Item(OperationItemOutcome { document: OpenedDocument::NotOpen, step: OperationItemStep::AwaitsJob(job) });
    bench.state.application.answers_on_notice = [awaits(known), awaits(JobId(1))].into();
    bench.state.application.lists_for = None;
    let pending = call(&mut bench, &["/b.zip", "/c.zip", "/d.zip"]);
    let items = items(&pending);
    assert_eq!(words(&pending), ["failed", "refused", "done"]);
    assert!(matches!(&items[1].end, OperationItemEnd::Refused(refusal) if refusal.reason == OperationRefusalReason::AnswerLost));
    assert!(bench.diagnostics().iter().any(|said| matches!(said, StoreDiagnostic::UnknownJob { job: JobId(1), .. })));
}

// ---- an operation that answers for each ----------------------------------------------------

fn refusal(reason: OperationRefusalReason) -> OperationRefusal {
    OperationRefusal { operation: OPERATION_OPEN, reason, message: "It was not to be.".to_owned() }
}

/// The synthetic app, whose `open` takes several files and answers for each.
fn opens_several() -> &'static AppDefinition {
    static DEFINITION: std::sync::LazyLock<&'static AppDefinition> = std::sync::LazyLock::new(|| {
        let mut operations = SYNTHETIC_APP.operations.to_vec();
        let mut params = operations[0].params.to_vec();
        params[0].value = ParamType::ExistingFiles { many: true };
        operations[0].params = params.leak();
        operations[0].answers = OperationAnswers::ForEach { param: PARAM_FILE };
        Box::leak(Box::new(AppDefinition { operations: operations.leak(), ..SYNTHETIC_APP }))
    });
    &DEFINITION
}

/// Answers a call as the test says.
#[derive(Debug)]
struct Answering(fn(OperationCall<'_>) -> OperationOutcome);

impl StoreApplication for Answering {
    fn perform(&mut self, call: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        self.0(call)
    }
    fn compute_param(&self, _: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        Err(refusal(OperationRefusalReason::NotNow))
    }
    fn notice(&mut self, notice: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        answer_of_nothing_more(notice)
    }
    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
}

fn is_done(_: &std::path::Path) -> OperationItemOutcome {
    OperationItemOutcome { document: OpenedDocument::NotOpen, step: OperationItemStep::Done }
}

fn answered(intent: Intent, how: fn(OperationCall<'_>) -> OperationOutcome) -> (Result<OperationCompletion, OperationRefusal>, Vec<StoreDiagnostic>) {
    let store = StoreState::new(opens_several(), common::PLATFORM, common::NONCE);
    let mut state = AppState { store, application: Answering(how) };
    let (input, pending) = remote(intent);
    update_where_each_is_where_it_says(&mut state, input, &mut ChangeSet::new(opens_several()));
    answer_callers(&mut state.store);
    assert_eq!(refusals(&state.store), [], "a caller hears of it, and nobody else");
    (pending.outcome().expect("it is over"), state.store.diagnostics().cloned().collect())
}

fn open_files(files: &[&str]) -> Intent {
    let arguments = vec![(PARAM_FILE, ParamValue::Files(files.iter().map(|file| diogenes_store::testing::whole_path(file)).collect()))];
    Intent::OperationRequested { operation: OPERATION_OPEN, subject: OperationSubject::Application, arguments, origin: RequestOrigin::Automation }
}

#[test]
fn an_operation_is_answered_for_each_value_that_was_given() {
    let (answer, said) = answered(open_files(&["/b", "/a", "/b"]), |call| call.for_each(PARAM_FILE, is_done).unwrap());
    let Ok(OperationCompletion::ForEach(items)) = answer else { panic!("{answer:?}") };
    assert_eq!(items.iter().map(|item| item.asked_for.clone()).collect::<Vec<_>>(), [file("/b"), file("/a"), file("/b")]);
    assert_eq!(said, []);

    // What is no list of files has no answers.
    let refused = |call: OperationCall<'_>| call.for_each(PARAM_ENTRIES, |_| panic!("there is nothing to call it for")).unwrap_or_else(OperationOutcome::Refused);
    let (answer, _) = answered(open_files(&["/a"]), refused);
    assert_eq!(answer.unwrap_err().reason, OperationRefusalReason::BadArgument { param: PARAM_ENTRIES });
    // And an empty list is a mistake in the call.
    let (answer, _) = answered(open_files(&[]), |_| panic!("the app is not called"));
    assert_eq!(answer.unwrap_err().reason, OperationRefusalReason::BadArgument { param: PARAM_FILE });
}

/// 0029 item 4.5: something may have been done, and to say `Refused` for `NotNow` would deny it.
#[test]
fn an_answer_of_another_form_than_declared_is_lost_and_not_refused() {
    let lost = |intent, how| {
        let (answer, said) = answered(intent, how);
        let refusal = answer.unwrap_err();
        assert_eq!(refusal.reason, OperationRefusalReason::AnswerLost);
        assert!(refusal.message.ends_with("Look at what is open before you ask again."), "{refusal}");
        assert!(matches!(said[0], StoreDiagnostic::AnswerOfAnotherForm { .. }), "{said:?}");
        assert!(said[0].to_string().contains("for_each"), "{}", said[0]);
    };
    lost(open_files(&["/a"]), |_| OperationOutcome::Completed);
    lost(open_files(&["/a"]), |_| OperationOutcome::AwaitsJob(JobId(1)));
    // As one: the reverse. No parameter of `rename` is files, so the answer is to a call of the test's own.
    lost(rename(RequestOrigin::Automation), |_| {
        let arguments = diogenes_store::OperationArguments::new(OPERATION_RENAME, vec![(PARAM_FILE, ParamValue::Files(vec!["/a".into()]))]);
        let origin = diogenes_store::OperationOrigin::Requested { origin: RequestOrigin::Automation };
        OperationCall { operation: OPERATION_RENAME, about: OperationThing::Application, arguments: &arguments, origin }.for_each(PARAM_FILE, is_done).unwrap()
    });
    // Of another parameter, and of a call with fewer files.
    fn of(param: ParamId) -> OperationOutcome {
        let arguments = diogenes_store::OperationArguments::new(OPERATION_EXTRACT, vec![(param, ParamValue::Files(vec!["/a".into()]))]);
        let origin = diogenes_store::OperationOrigin::Requested { origin: RequestOrigin::Automation };
        OperationCall { operation: OPERATION_EXTRACT, about: OperationThing::Application, arguments: &arguments, origin }.for_each(param, is_done).unwrap()
    }
    lost(open_files(&["/a"]), |_| of(PARAM_ENTRIES));
    lost(open_files(&["/a", "/b"]), |_| of(PARAM_FILE));

    // Of the call as a whole: nothing was done, whatever the form.
    let (answer, _) = answered(open_files(&["/a"]), |_| OperationOutcome::Refused(refusal(OperationRefusalReason::NotNow)));
    assert_eq!(answer.unwrap_err().reason, OperationRefusalReason::NotNow);
}

/// The store goes while the job runs: nobody can say any more what came of it. One that was never begun
/// is `whoever_waits_for_a_store_that_goes_away_is_told`, in `turns.rs`.
#[test]
fn an_answer_that_goes_away_after_something_was_done_does_not_deny_it() {
    let mut bench = lists_what_it_opens();
    let pending = call(&mut bench, &["/a.zip"]);
    drop(bench);
    let refusal = pending.outcome().unwrap().unwrap_err();
    assert_eq!(refusal.reason, OperationRefusalReason::AnswerLost);
    assert!(refusal.message.ends_with("Look at what is open before you ask again."), "{refusal}");
}

/// A script that asks again and again for an archive on a drive that does not answer, and gives up
/// each time, leaves nothing that grows.
#[test]
fn callers_who_have_given_up_are_let_go_of() {
    let mut bench = lists_what_it_opens();
    let stays = call(&mut bench, &["/a.zip"]);
    let job = stays.jobs()[0].job;
    for _ in 0..10_000 {
        drop(call(&mut bench, &["/a.zip"]));
    }
    let late = call(&mut bench, &["/a.zip"]);
    let held = format!("{:?}", bench.state.store).matches("ParkedReply {").count();
    assert!(held < 200, "{held} of 10002 are still held");
    end(&mut bench, job, done());
    assert_eq!([stays, late].map(|pending| words(&pending)), [["done"], ["done"]], "those that wait are told what came of it");
}

/// It is kept with 255 others, and is made in `update`.
#[test]
fn what_a_script_gives_that_does_not_fit_is_not_kept_whole() {
    let mut bench = Bench::new(RecordingApplication::default());
    let files = (0..100_000).map(|nth| format!("/home/somebody/Downloads/{nth}.zip").into()).collect();
    let arguments = vec![(PARAM_NAME, ParamValue::Files(files))];
    let (input, pending) = remote(Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Application, arguments, origin: RequestOrigin::Automation });
    bench.feed(input);
    answer_callers(&mut bench.state.store);
    let refusal = pending.outcome().unwrap().unwrap_err();
    assert!(refusal.message.contains("/home/somebody/Downloads/0.zip") && refusal.message.contains("…"), "{}", &refusal.message[..500]);
    assert!(refusal.message.len() < 1000, "{} bytes", refusal.message.len());
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::OperationRefused(refusal)]);
}

// ---- in words ------------------------------------------------------------------------------

/// 0029 item 3: decided and worded here, once, for every endpoint.
#[test]
fn whether_all_was_done_and_what_is_missing() {
    let failure = |remedy: Option<&str>| JobFailure { what: "It is broken.".to_owned(), to: None, remedy: remedy.map(Into::into), way_past: None };
    let cases = [
        (OperationItemEnd::Done, "done", None),
        (COMPLETED, "done", None),
        (OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out: 1, account: JobAccountCounts { left_out: 1, ..JobAccountCounts::NONE } }), "incomplete", Some("One item was left out.")),
        (OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out: 7, account: JobAccountCounts { left_out: 7, ..JobAccountCounts::NONE } }), "incomplete", Some("7 items were left out.")),
        (OperationItemEnd::JobEnded(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }), "cancelled", Some("This was cancelled.")),
        (
            OperationItemEnd::JobEnded(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: Some("A file is left.".to_owned()) }),
            "cancelled",
            Some("This was cancelled. A file is left."),
        ),
        (OperationItemEnd::JobEnded(StoreJobEnding::Failed(failure(None))), "failed", Some("It is broken.")),
        (OperationItemEnd::JobEnded(StoreJobEnding::Failed(failure(Some("Mend it.")))), "failed", Some("It is broken. Mend it.")),
        (OperationItemEnd::Refused(refusal(OperationRefusalReason::NotNow)), "refused", Some("It was not to be.")),
    ];
    for (end, word, shortfall) in cases {
        let item = OperationItemCompletion { asked_for: file("/a.zip"), document: OpenedDocument::NotOpen, end };
        assert_eq!((item.status_word(), item.shortfall().as_deref()), (word, shortfall));
        let fine = OperationItemCompletion { end: OperationItemEnd::Done, ..item.clone() };
        assert_eq!(OperationCompletion::ForEach(vec![fine, item.clone()]).all_done(), shortfall.is_none(), "{item:?}");
        if let OperationItemEnd::JobEnded(ending) = item.end {
            assert_eq!(OperationCompletion::JobEnded(ending).all_done(), shortfall.is_none());
        }
    }
    assert!(OperationCompletion::Done.all_done());
}
