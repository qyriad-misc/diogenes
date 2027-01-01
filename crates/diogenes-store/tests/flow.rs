//! `update`, called directly: what each input does to the state, which effects
//! it causes, and what the application is called for. No store, waker or
//! executor (0011 D7).

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::{Bench, facts, file, list_job, open, plan, started, rename};
use diogenes_archive_model::{
    ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveListing, ArchiveListingSeal, BackendBuildIdentity, BackendCandidate, BackendId, BackendResolution, JobArchiveFingerprint,
};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome};
use diogenes_job_proto::JobEvent;
use diogenes_store::job::{
    JobCommand, JobControl, JobId, JobPauseOrigin, JobPromptRoute, JobStartError, JobState, JobSyscall, JobSyscallSite, JobWireOsString,
    JobWirePath,
};
use diogenes_store::testing::{answer_of_nothing_more, 
    COLLECTION, COLUMN_NAME, COLUMN_SIZE, OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_DESTINATION, PARAM_ENTRIES, PARAM_FILE,
    PARAM_NAME, PARAM_OVERWRITE, PARAM_PASSWORD, PROTECTED, QUESTION_KEEP, RecordedApplicationCall, RecordedOperationThing, RecordingApplication, SUMMARY, SYNTHETIC_APP,
    SyntheticCollection, SyntheticStep, derived, rebuilt, update_where_each_is_where_it_says,
};
use diogenes_store::{
    ActionContext, AppState, CellValue, ChangeSet, ComputedParamRequest, DerivationBasis, DerivationRequest, DocumentFileEvent, DocumentId, DocumentListing, DocumentLocation, DocumentReach, Effect, FilterSpec, Intent,
    JobWorkEntries, Message, NoticeAnswer, ObservableWriter, OpenDisposition, OpenDispositionPolicy, OpenResolution, OpenedDocument, OperationArguments,
    OperationCall, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationSubject, ParamSecret, ParamValue, PhraseArguments,
    PromptAnswer, PromptId, RequestAttendance, RequestOrigin, RowRanges, SelectionEdit, SnapshotRow, SortSpec, Splice, StoreApplication, StoreDiagnostic,
    StoreInput, StoreJobEnding, StoreNotice, StoreState, StoreUpdateScope, StoreView, StoredCellValue,
};
use diogenes_ui_model::{ActionId, ChoiceId, CollectionId, Observable, QuestionId, SortDirection};

const ALL_ORIGINS: [RequestOrigin; 7] = [
    RequestOrigin::FileManager,
    RequestOrigin::OpenPanel,
    RequestOrigin::Recents,
    RequestOrigin::Restoration,
    RequestOrigin::Automation,
    RequestOrigin::DragAndDrop,
    RequestOrigin::Clipboard,
];

fn rows(range: std::ops::Range<u32>) -> std::ops::Range<SnapshotRow> {
    SnapshotRow::new(range.start)..SnapshotRow::new(range.end)
}

fn completed(committed: JobCommitReport) -> JobEnd {
    JobEnd::Reported(JobOutcome::Completed { committed, account: Default::default() })
}

fn route_of(origin: RequestOrigin) -> JobPromptRoute {
    if origin == RequestOrigin::Automation { JobPromptRoute::Unattended } else { JobPromptRoute::Interactive }
}

// ---- opening ---------------------------------------------------------------

#[test]
fn opening_twice_opens_once() {
    for origin in ALL_ORIGINS {
        let mut bench = Bench::new(RecordingApplication::default());
        bench.intent(open("/a.zip", origin));
        bench.intent(open("/a.zip", origin));
        let document = bench.view().documents().next().unwrap();
        let resolved = |document| RecordedApplicationCall::OpenResolved {
            location: file("/a.zip"),
            origin,
            resolution: OpenResolution { disposition: OpenDisposition::Browse, document },
        };
        assert_eq!(
            bench.state.application.calls,
            [resolved(OpenedDocument::Created(document)), resolved(OpenedDocument::AlreadyOpen(document))],
        );
        assert_eq!(bench.view().documents().count(), 1);
    }
}

#[test]
fn an_extracting_policy_opens_nothing() {
    let policy = OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractSmart };
    let store = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_open_disposition_policy(policy);
    let mut bench = Bench::with_store(store, RecordingApplication::default());
    bench.intent(open("/a.zip", RequestOrigin::FileManager));
    assert_eq!(bench.view().documents().count(), 0);
    let RecordedApplicationCall::OpenResolved { resolution, .. } = &bench.state.application.calls.to_vec()[0] else { panic!() };
    assert_eq!(*resolution, OpenResolution { disposition: OpenDisposition::ExtractSmart, document: OpenedDocument::NotOpen });
}

#[test]
fn an_archive_inside_a_closed_one_is_not_opened() {
    let mut bench = Bench::new(RecordingApplication::default());
    let outer = bench.open("/a.zip");
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(1).snapshot();
    let message = rebuilt(bench.view(), outer, COLLECTION, rows);
    bench.message(message);
    let entry = bench.view().snapshot(outer, COLLECTION).unwrap().child_at(None, SnapshotRow::new(0));
    let nested = Intent::OpenRequested { locations: vec![DocumentLocation::Nested { outer, entry }], origin: RequestOrigin::Recents, beside: None };
    bench.intent(Intent::CloseRequested { documents: vec![outer] });
    bench.intent(nested);
    assert_eq!(bench.view().documents().count(), 0);
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::OuterDocumentClosed { outer }]);
}

#[test]
fn closing_and_quitting_tell_the_app_while_the_document_is_there() {
    let mut bench = Bench::new(RecordingApplication::default());
    let first = bench.open("/a.zip");
    let second = bench.open("/b.zip");
    bench.intent(Intent::CloseRequested { documents: vec![first] });
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [second]);
    let third = bench.open("/c.zip");
    assert!(third > second, "an id is never used again");
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    assert_eq!(bench.view().documents().count(), 0);

    let closing: Vec<_> =
        bench.state.application.calls.to_vec().into_iter().filter(|call| matches!(call, RecordedApplicationCall::DocumentClosing { .. })).collect();
    assert_eq!(closing, [first, second, third].map(|document| RecordedApplicationCall::DocumentClosing { document }));

    bench.intent(Intent::CloseRequested { documents: vec![first] });
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::UnknownDocument { input: "Intent::CloseRequested", document: first }]);
}

#[test]
fn what_the_platform_says_of_a_file_is_kept_and_passed_on() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    assert_eq!(bench.view().reach(document), None);
    bench.message(Message::DocumentReach { document, reach: DocumentReach::SingleFileGrant });
    assert_eq!(bench.view().reach(document), Some(DocumentReach::SingleFileGrant));

    let event = DocumentFileEvent::MovedTo(diogenes_store::testing::whole_path("/b.zip"));
    bench.message(Message::DocumentFile { document, event: event.clone() });
    assert_eq!(bench.view().location(document), Some(&file("/b.zip")));
    assert_eq!(bench.state.application.calls.to_vec()[1], RecordedApplicationCall::DocumentFile { document, event });
}

// ---- the cap on prompt routes (0013 C9.3) ------------------------------------

#[test]
fn a_job_may_ask_only_if_the_request_it_serves_is_attended() {
    for origin in ALL_ORIGINS {
        // Through `notice(OpenResolved)`, and then through the end of that job.
        let ask = list_job(None, JobPromptRoute::Interactive);
        let mut bench = Bench::new(RecordingApplication { jobs_on_notice: [ask.clone(), ask.clone()].into(), ..Default::default() });
        let first = started(&bench.intent(open("/a.zip", origin)));
        assert_eq!(first[0].1, route_of(origin), "{origin:?}");
        let second = started(&bench.message(Message::JobEnded { job: first[0].0, end: completed(JobCommitReport::default()), archive: None }));
        assert_eq!(second[0].1, route_of(origin), "{origin:?}, inherited at the end of the first");
        let corrected = bench.diagnostics();
        assert_eq!(corrected.len(), if origin == RequestOrigin::Automation { 2 } else { 0 }, "{corrected:?}");

        // Through `perform`.
        let mut bench = Bench::new(RecordingApplication { jobs_on_perform: [ask].into(), ..Default::default() });
        let effects = bench.intent(rename(origin));
        assert_eq!(started(&effects)[0].1, route_of(origin), "{origin:?}");
    }
}

#[test]
fn an_app_may_choose_silence_and_a_document_event_is_attended() {
    let quiet = list_job(None, JobPromptRoute::Unattended);
    let asking = list_job(None, JobPromptRoute::Interactive);
    let mut bench = Bench::new(RecordingApplication { jobs_on_notice: [quiet, asking.clone(), asking].into(), ..Default::default() });
    let effects = bench.intent(open("/a.zip", RequestOrigin::FileManager));
    assert_eq!(started(&effects)[0].1, JobPromptRoute::Unattended, "never raised to `Interactive`");

    let document = bench.view().documents().next().unwrap();
    let effects = bench.message(Message::DocumentFile { document, event: DocumentFileEvent::Vanished });
    assert_eq!(started(&effects)[0].1, JobPromptRoute::Interactive);
    let effects = bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert_eq!(started(&effects)[0].1, JobPromptRoute::Interactive);
}

// ---- job controls (0012 C8) --------------------------------------------------

fn bench_with_job() -> (Bench, JobId) {
    let mut bench =
        Bench::new(RecordingApplication { jobs_on_notice: [list_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() });
    let job = started(&bench.intent(open("/a.zip", RequestOrigin::FileManager)))[0].0;
    (bench, job)
}

fn control(bench: &mut Bench, job: JobId, control: JobControl) -> Vec<JobCommand> {
    let effects = bench.intent(Intent::JobControlRequested { job, control });
    effects
        .into_iter()
        .map(|effect| match effect {
            Effect::CommandJob { job: told, command } if told == job => command,
            effect => panic!("{effect:?}"),
        })
        .collect()
}

#[test]
fn a_control_for_a_job_that_is_not_running_is_no_effect_and_no_error() {
    let (mut bench, job) = bench_with_job();
    assert_eq!(control(&mut bench, JobId(7), JobControl::Pause), []);
    bench.message(Message::JobEnded { job, end: completed(JobCommitReport::default()), archive: None });
    assert_eq!(control(&mut bench, job, JobControl::Cancel), []);
    assert_eq!(bench.view().job(job).unwrap().control_pending, None);
    assert_eq!(bench.diagnostics(), []);
}

#[test]
fn a_pending_cancel_absorbs_every_later_control() {
    let (mut bench, job) = bench_with_job();
    assert_eq!(control(&mut bench, job, JobControl::Pause), [JobCommand::Pause]);
    assert_eq!(control(&mut bench, job, JobControl::Cancel), [JobCommand::Cancel], "but a cancel is not absorbed by a pause");
    for later in [JobControl::Pause, JobControl::Resume, JobControl::Cancel] {
        assert_eq!(control(&mut bench, job, later), []);
        assert_eq!(bench.view().job(job).unwrap().control_pending, Some(JobControl::Cancel));
    }
}

#[test]
fn a_control_equal_to_the_pending_one_does_nothing_until_the_job_confirms() {
    let (mut bench, job) = bench_with_job();
    let state = |bench: &mut Bench, state: JobState| {
        bench.message(Message::JobEvent { job, event: JobEvent::StateChanged(state) });
        bench.view().job(job).unwrap().control_pending
    };

    assert_eq!(control(&mut bench, job, JobControl::Pause), [JobCommand::Pause]);
    assert_eq!(control(&mut bench, job, JobControl::Pause), []);
    assert_eq!(state(&mut bench, JobState::Running), Some(JobControl::Pause), "that does not say it has paused");
    assert_eq!(state(&mut bench, JobState::Paused { by: JobPauseOrigin::Command }), None);
    assert_eq!(control(&mut bench, job, JobControl::Resume), [JobCommand::Resume]);
    assert_eq!(state(&mut bench, JobState::Running), None);
    assert_eq!(control(&mut bench, job, JobControl::Cancel), [JobCommand::Cancel]);
    assert_eq!(state(&mut bench, JobState::Cancelling), None);

    let (mut bench, job) = bench_with_job();
    assert_eq!(control(&mut bench, job, JobControl::Pause), [JobCommand::Pause]);
    bench.message(Message::JobEnded { job, end: JobEnd::NotStarted { error: start_error() }, archive: None });
    let view = bench.view().job(job).unwrap();
    assert_eq!(view.control_pending, None, "or on the end");
    assert!(matches!(&view.ending, Some(StoreJobEnding::Failed(_))));
}

fn start_error() -> JobStartError {
    let path = JobWirePath { os: JobWireOsString::Unix(b"/mnt/nas".to_vec()), access_grant: None };
    JobStartError::DestinationDeviceStuck { stuck: JobId(1), site: JobSyscallSite { call: JobSyscall::Write, path } }
}

// ---- declared questions --------------------------------------------------------

/// Asks whether to keep a document whenever one opens, and starts a job that may
/// ask when told.
#[derive(Debug, Default)]
struct AskingApplication {
    asked: Vec<PromptId>,
    chosen: Vec<(PromptId, ChoiceId)>,
}

impl StoreApplication for AskingApplication {
    fn perform(&mut self, _: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        OperationOutcome::Completed
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        panic!("{request:?}")
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        match notice {
            StoreNotice::OpenResolved { resolution, .. } => {
                let about = resolution.document.id();
                self.asked.push(scope.ask(QUESTION_KEEP, PhraseArguments::NONE, about));
                scope.ask(QuestionId("no-such"), PhraseArguments::NONE, about);
            }
            StoreNotice::QuestionChosen { prompt, choice, .. } => {
                self.chosen.push((prompt, choice));
                scope.start_job(list_job(None, JobPromptRoute::Interactive));
            }
            StoreNotice::DocumentClosing { .. } | StoreNotice::DocumentFile { .. } | StoreNotice::JobEnded { .. } => {}
        }
        answer_of_nothing_more(notice)
    }

    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
}

#[test]
fn a_declared_question_is_asked_answered_and_goes_with_its_document() {
    let mut state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE), application: AskingApplication::default() };
    let mut changed = ChangeSet::new(&SYNTHETIC_APP);
    let mut feed = |state: &mut AppState<AskingApplication>, intent| update_where_each_is_where_it_says(state, StoreInput::Intent(intent), &mut changed);
    for path in ["/a.zip", "/b.zip", "/c.zip"] {
        feed(&mut state, open(path, RequestOrigin::FileManager));
    }
    let [first, second, third] = state.application.asked[..] else { panic!("{:?}", state.application) };
    assert_eq!(state.store.view().prompts().map(|(prompt, _)| prompt).collect::<Vec<_>>(), [first, second, third]);

    let answer = |prompt, answer| Intent::PromptAnswered { prompt, answer };
    feed(&mut state, answer(first, PromptAnswer::Chose(ChoiceId("burn"))));
    feed(&mut state, answer(first, PromptAnswer::Proceed));
    assert_eq!(state.store.view().prompts().count(), 3, "it stays open until an answer fits");
    let effects = feed(&mut state, answer(first, PromptAnswer::Chose(ChoiceId("drop"))));
    assert_eq!(started(&effects)[0].1, JobPromptRoute::Interactive, "a person has just answered (0013 C9.3)");
    feed(&mut state, answer(second, PromptAnswer::Dismissed));
    assert_eq!(state.application.chosen, [(first, ChoiceId("drop")), (second, ChoiceId("keep"))]);

    let document = state.store.view().prompt_document(third).unwrap();
    feed(&mut state, Intent::CloseRequested { documents: vec![document] });
    assert_eq!(state.store.view().prompts().count(), 0);
    feed(&mut state, answer(third, PromptAnswer::Dismissed));

    let undeclared = StoreDiagnostic::UndeclaredQuestion { question: QuestionId("no-such") };
    let misfit = |chosen| StoreDiagnostic::AnswerDoesNotFit { prompt: first, question: QUESTION_KEEP, chosen };
    let said: Vec<_> = state.store.diagnostics().cloned().collect();
    let gone = StoreDiagnostic::UnknownPrompt { prompt: third };
    assert_eq!(said, [undeclared.clone(), undeclared.clone(), undeclared, misfit(Some(ChoiceId("burn"))), misfit(None), gone]);
}

// ---- the seal (0014 item 5) ----------------------------------------------------

#[test]
fn a_seal_is_kept_from_a_listing_that_has_sent_everything_only() {
    let build = BackendBuildIdentity { version: "test 1".to_owned(), loaded_from: None, codecs: vec![] };
    let seal = ArchiveListingSeal {
        backend: BackendId("rust-zip".to_owned()),
        build: build.clone(),
        options: Default::default(),
        archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
        entries: 3,
        digest: 9,
    };
    let resolution = BackendResolution {
        chosen: BackendCandidate::Backend(seal.backend.clone()),
        build,
        facts: Some(facts()),
        passed_over: vec![],
        governed_by: None,
        hand_off: None,
    };
    let findings = ArchiveContentsFindings { methods: vec![], apple_double: ArchiveAppleDoublePresence::Inline, anomalies: vec![] };
    let listed = |job| Message::JobEvent { job, event: JobEvent::Listed(ArchiveListing { seal: seal.clone(), findings: findings.clone() }) };

    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let list_again = |bench: &mut Bench| {
        bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
        started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0
    };
    let planned = |job| Message::JobEvent { job, event: JobEvent::Planned { plan: plan(), resolution: resolution.clone(), makes: None } };

    let job = list_again(&mut bench);
    bench.message(planned(job));
    assert_eq!(bench.view().session_facts(document), Some(&facts()));
    assert!(bench.view().archive_state(document).is_none(), "nothing can be addressed before the end");
    bench.message(listed(job));
    let known = bench.view().archive_state(document).unwrap();
    assert_eq!((known.seal, known.resolution), (seal.clone(), resolution.clone()));
    assert_eq!(known.facts.contents, ArchiveContentsFacts::Known(findings.clone()), "what the listing found, whatever was known before");
    bench.message(Message::JobEnded { job, end: completed(JobCommitReport::default()), archive: None });
    assert!(bench.view().archive_state(document).is_some());

    let job = list_again(&mut bench);
    assert!(bench.view().archive_state(document).is_none(), "it is being listed again: the old numbers mean nothing");
    let cancelled = JobEnd::Reported(JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: vec![], debris: vec![] });
    bench.message(Message::JobEnded { job, end: cancelled, archive: None });
    assert!(bench.view().archive_state(document).is_none());
    assert_eq!(bench.view().job(job).unwrap().ending, Some(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }));
}

/// 0014 Deferred 3: whoever is told how the job ended is told, and the log says it as well.
#[test]
fn what_a_cancelled_job_left_behind_is_said_with_its_end() {
    for left in [vec![], vec![JobWirePath { os: JobWireOsString::Unix(b"/out/.staging-1".to_vec()), access_grant: None }]] {
        let (mut bench, job) = bench_with_job();
        let cancelled = JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: left.clone() };
        bench.message(Message::JobEnded { job, end: JobEnd::Reported(cancelled), archive: None });
        let Some(StoreJobEnding::Cancelled { left_behind, .. }) = &bench.view().job(job).unwrap().ending else { panic!() };
        assert_eq!(left_behind.as_ref().is_some_and(|words| words.contains("“/out/.staging-1”")), !left.is_empty(), "{left_behind:?}");
        assert!(left_behind.is_some() || left.is_empty());
        let said: Vec<String> = bench.diagnostics().iter().map(ToString::to_string).collect();
        assert_eq!(said.len(), left.len(), "{said:?}");
        assert!(said.iter().all(|said| said.contains("/out/.staging-1")), "{said:?}");
    }
}

/// 0020 item 1. The end of a job and the entries it sent before are told apart here, because
/// the rows made of them arrive later still.
#[test]
fn a_document_says_whether_it_could_be_read() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    assert_eq!(bench.view().listing(document), None, "nobody has asked for one");
    let list = |bench: &mut Bench| {
        bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
        started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0
    };
    let entries = |job, batch| Message::JobEvent { job, event: JobEvent::Entries(batch) };
    let fails = |job| Message::JobEnded { job, end: JobEnd::NotStarted { error: start_error() }, archive: None };
    let nothing_listed = |bench: &Bench| match bench.view().listing(document) {
        Some(DocumentListing::Failed { failure, nothing_listed, .. }) => {
            assert!(!failure.what.is_empty());
            nothing_listed
        }
        other => panic!("{other:?}"),
    };

    let job = list(&mut bench);
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job }));
    bench.message(entries(job, vec![]));
    bench.message(fails(job));
    assert!(nothing_listed(&bench));

    // Read again, as far as it goes.
    let job = list(&mut bench);
    bench.message(entries(job, diogenes_store::testing::entry_records(0..3)));
    bench.message(fails(job));
    assert!(!nothing_listed(&bench));
    // The rows of that attempt stay until there are others.
    let job = list(&mut bench);
    bench.message(fails(job));
    assert!(!nothing_listed(&bench));

    let job = list(&mut bench);
    bench.message(Message::JobEnded { job, end: completed(JobCommitReport::default()), archive: None });
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Complete));
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert_eq!(bench.view().listing(document), None);
}

// ---- entries -------------------------------------------------------------------

#[test]
fn entries_are_moved_on_to_a_worker_and_never_kept_or_logged() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
    let job = started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0;

    let message = || Message::JobEvent { job, event: JobEvent::Entries(vec![]) };
    assert_eq!(format!("{:?}", message()), format!("JobEvent {{ job: {job:?}, event: Entries(0 records) }}"));
    let effects = bench.message(message());
    assert!(matches!(&effects[..], [Effect::Derive(DerivationRequest::Ingest { basis, listing, batch })]
        if basis.document == document && *listing == job && batch.is_empty()));

    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert!(bench.message(message()).is_empty(), "nobody wants them any more");
}

/// The first listing has an epoch before anyone sorts, and follows a sort made
/// while it runs (0017 item 6).
#[test]
fn a_batch_says_what_its_answer_must_carry() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
    let job = started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0;
    let ingest = |bench: &mut Bench| {
        let mut effects = bench.message(Message::JobEvent { job, event: JobEvent::Entries(vec![]) });
        let Some(Effect::Derive(DerivationRequest::Ingest { basis, .. })) = effects.pop() else { panic!("{effects:?}") };
        basis
    };
    let answer = |bench: &mut Bench, basis: &DerivationBasis| {
        let Message::SnapshotDerived { document, collection, derived, .. } =
            rebuilt(bench.view(), document, COLLECTION, SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(3).snapshot())
        else {
            unreachable!()
        };
        bench.message(Message::SnapshotDerived { document, collection, epoch: basis.epoch, derived });
        bench.view().snapshot(document, COLLECTION).unwrap().child_count(None)
    };

    let first = ingest(&mut bench);
    assert_eq!((first.collection, first.from.child_count(None)), (COLLECTION, 0));
    let sort = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending };
    bench.intent(Intent::SortRequested { document, collection: COLLECTION, sort });
    let second = ingest(&mut bench);
    assert_eq!(second.sort, sort);
    assert_eq!(answer(&mut bench, &first), 0, "in an order nobody wants any more");
    assert_eq!(answer(&mut bench, &second), 3);
    assert_eq!(bench.diagnostics(), []);
}

// ---- collections -----------------------------------------------------------------

fn bench_with_rows(entries: u32) -> (Bench, DocumentId) {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let snapshot = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(entries).folder_every(10).snapshot();
    let message = rebuilt(bench.view(), document, COLLECTION, snapshot);
    bench.message(message);
    (bench, document)
}

fn edit(bench: &mut Bench, document: DocumentId, edit: SelectionEdit) {
    let generation = bench.view().snapshot(document, COLLECTION).unwrap().generation();
    bench.intent(Intent::SelectionEdited { document, collection: COLLECTION, generation, edit });
}

#[test]
fn selecting_all_of_a_million_is_one_range_and_a_known_sum() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let snapshot = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(1_000_000).snapshot();
    let message = rebuilt(bench.view(), document, COLLECTION, snapshot.clone());
    bench.message(message);
    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(0..1_000_000) });

    let selection = bench.view().collection_selection(document, COLLECTION).unwrap();
    assert_eq!(selection.by_parent[&None].iter().len(), 1);
    let bytes: u64 = (0..1_000_000)
        .map(|row| match snapshot.cell(snapshot.child_at(None, SnapshotRow::new(row)), COLUMN_SIZE) {
            CellValue::ByteCount(bytes) => bytes,
            _ => 0,
        })
        .sum();
    assert_eq!((selection.summary.rows, selection.summary.directories, selection.summary.bytes), (1_000_000, 0, Some(bytes)));
}

#[test]
fn the_summary_follows_every_edit() {
    let (mut bench, document) = bench_with_rows(200);
    let folder = bench.view().snapshot(document, COLLECTION).unwrap().child_at(None, SnapshotRow::new(1));
    for one in [
        SelectionEdit::Add { parent: None, rows: rows(0..5) },
        SelectionEdit::Add { parent: None, rows: rows(3..9) },
        SelectionEdit::Add { parent: Some(folder), rows: rows(0..9) },
        SelectionEdit::Remove { parent: None, rows: rows(4..6) },
        SelectionEdit::Remove { parent: Some(folder), rows: rows(0..9) },
        SelectionEdit::ReplaceAll(BTreeMap::from([(None, RowRanges::from_ranges([rows(2..4), rows(10..20)])), (Some(folder), RowRanges::EMPTY)])),
    ] {
        edit(&mut bench, document, one.clone());
        let view = bench.view();
        let selection = view.collection_selection(document, COLLECTION).unwrap();
        let snapshot = view.snapshot(document, COLLECTION).unwrap();
        let mut counted = diogenes_store::SelectionSummary::default();
        for (parent, rows) in selection.by_parent.iter() {
            assert!(!rows.is_empty());
            for range in rows.iter() {
                let sum = snapshot.summarise(*parent, range);
                counted.rows += sum.rows;
                counted.directories += sum.directories;
                counted.bytes = counted.bytes.zip(sum.bytes).map(|(counted, sum)| counted + sum);
            }
        }
        assert_eq!(selection.summary, counted, "after {one:?}");
    }
    assert_eq!(bench.view().selection_summary(document, COLLECTION).rows, 12);
}

/// What an app's tests compare the arguments of a call by: two are the same only if they are the
/// same rows of the same snapshot.
#[test]
fn two_selections_are_told_apart_by_their_rows_and_by_their_snapshot() {
    let (mut bench, document) = bench_with_rows(20);
    let selected = |bench: &Bench| bench.view().selection(document, COLLECTION).unwrap();
    let nothing = selected(&bench);
    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(1..1) });
    assert_eq!(selected(&bench), nothing);
    assert!(selected(&bench).by_parent.is_empty(), "a folder without anything selected is not a key");

    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(0..1) });
    let first = selected(&bench);
    assert_ne!(first, nothing);
    let all = SelectionEdit::ReplaceAll([(None, [rows(0..2)].into_iter().collect())].into());
    edit(&mut bench, document, all.clone());
    let both = selected(&bench);
    assert_ne!(both, first);
    let message = derived(bench.view(), document, COLLECTION, &SyntheticStep::Reverse);
    bench.message(message);
    edit(&mut bench, document, all);
    assert_eq!(selected(&bench).by_parent, both.by_parent);
    assert_ne!(selected(&bench), both, "the same numbers, of other rows");
}

#[test]
fn a_selection_that_cannot_be_right_is_refused() {
    let (mut bench, document) = bench_with_rows(20);
    let stale = bench.view().snapshot(document, COLLECTION).unwrap().generation();
    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(0..3) });
    assert_eq!(bench.view().selection_summary(document, COLLECTION).rows, 0, "there are two rows, not three");

    let message = derived(bench.view(), document, COLLECTION, &SyntheticStep::Reverse);
    bench.message(message);
    let edit = SelectionEdit::Add { parent: None, rows: rows(0..1) };
    bench.intent(Intent::SelectionEdited { document, collection: COLLECTION, generation: stale, edit });
    assert_eq!(bench.view().selection_summary(document, COLLECTION).rows, 0);
    assert_eq!(
        bench.diagnostics(),
        [
            StoreDiagnostic::SelectionOutOfRange { document, collection: COLLECTION, parent: None, asked: 3, rows: 2 },
            StoreDiagnostic::SelectionOfAnotherSnapshot { document, collection: COLLECTION, generation: stale },
        ],
    );
}

#[test]
fn the_selection_goes_with_its_entries() {
    let (mut bench, document) = bench_with_rows(100);
    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(2..4) });
    let entries = |bench: &Bench| -> Vec<_> {
        let selection = bench.view().selection(document, COLLECTION).unwrap();
        let mut entries: Vec<_> = selection.by_parent[&None]
            .iter()
            .flat_map(|range| range.start.get()..range.end.get())
            .map(|row| selection.snapshot.child_at(None, SnapshotRow::new(row)))
            .collect();
        entries.sort();
        entries
    };
    let before = entries(&bench);
    let message = derived(bench.view(), document, COLLECTION, &SyntheticStep::Reverse);
    bench.message(message);
    assert_eq!(entries(&bench), before);

    // Take one of them away: what cannot be seen is not selected. Of ten rows,
    // 2 and 3 are now 7 and 6.
    let gone = SyntheticStep::Splice(Splice { parent: None, at: SnapshotRow::new(6), removed: 1, inserted: 0 });
    let message = derived(bench.view(), document, COLLECTION, &gone);
    bench.message(message);
    assert_eq!(entries(&bench), before[..1]);
    assert_eq!(bench.view().selection_summary(document, COLLECTION).rows, 1);
}

#[test]
fn sorting_and_filtering_are_recorded_at_once_and_a_late_answer_is_dropped() {
    let (mut bench, document) = bench_with_rows(20);
    let late = derived(bench.view(), document, COLLECTION, &SyntheticStep::Reverse);
    let shown = bench.view().snapshot(document, COLLECTION).unwrap().generation();

    let sort = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending };
    let effects = bench.intent(Intent::SortRequested { document, collection: COLLECTION, sort });
    let [Effect::Derive(DerivationRequest::Present(DerivationBasis { sort: asked, .. }))] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!(*asked, sort);
    assert_eq!(bench.view().sort_requested(document, COLLECTION), Some(&sort));
    assert_eq!(bench.view().snapshot(document, COLLECTION).unwrap().sort().column, COLUMN_NAME, "the old one goes on answering");

    let filter = FilterSpec { text: "rs".into(), ignoring_case: false, ..FilterSpec::default() };
    let effects = bench.intent(Intent::FilterEdited { document, collection: COLLECTION, filter: filter.clone() });
    let [Effect::Derive(DerivationRequest::Present(DerivationBasis { sort: asked, filter: text, .. }))] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!((*asked, text), (sort, &filter), "a request states everything that is wanted");

    bench.message(late);
    assert_eq!(bench.view().snapshot(document, COLLECTION).unwrap().generation(), shown);
    assert_eq!(bench.diagnostics(), []);
}

#[test]
fn folders_are_opened_and_entered_and_files_are_not() {
    let (mut bench, document) = bench_with_rows(20);
    let snapshot = bench.view().shared_snapshot(document, COLLECTION).unwrap();
    let folder = snapshot.child_at(None, SnapshotRow::new(0));
    let inside = snapshot.child_at(Some(folder), SnapshotRow::new(0));

    bench.intent(Intent::ExpansionChanged { document, collection: COLLECTION, entry: folder, expanded: true });
    bench.intent(Intent::LocationRequested { document, collection: COLLECTION, parent: Some(folder) });
    assert!(bench.view().is_expanded(document, COLLECTION, folder));
    assert_eq!(bench.view().expanded(document, COLLECTION).collect::<Vec<_>>(), [folder]);
    assert_eq!(bench.view().current_folder(document, COLLECTION), Some(folder));

    bench.intent(Intent::ExpansionChanged { document, collection: COLLECTION, entry: inside, expanded: true });
    bench.intent(Intent::LocationRequested { document, collection: COLLECTION, parent: Some(inside) });
    assert_eq!(bench.diagnostics().len(), 2);
    assert_eq!(bench.view().current_folder(document, COLLECTION), Some(folder));

    let gone = SyntheticStep::Splice(Splice { parent: None, at: SnapshotRow::new(0), removed: 1, inserted: 0 });
    let message = derived(bench.view(), document, COLLECTION, &gone);
    bench.message(message);
    assert_eq!(bench.view().current_folder(document, COLLECTION), None, "the folder has gone");
}

/// What cannot be seen is not selected (0003 D6.3): one folder at a time is shown, and an
/// action on the selection must not reach what is in another (0020 item 3).
#[test]
fn nothing_stays_selected_in_a_folder_one_has_left() {
    let (mut bench, document) = bench_with_rows(20);
    let folder = bench.view().snapshot(document, COLLECTION).unwrap().child_at(None, SnapshotRow::new(0));
    let go_to = |bench: &mut Bench, parent| bench.intent(Intent::LocationRequested { document, collection: COLLECTION, parent });
    let selected = |bench: &Bench| bench.view().selection_summary(document, COLLECTION).rows;

    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(0..2) });
    go_to(&mut bench, None);
    assert_eq!(selected(&bench), 2, "it was there already");
    go_to(&mut bench, Some(folder));
    assert_eq!(selected(&bench), 0);
    edit(&mut bench, document, SelectionEdit::Add { parent: Some(folder), rows: rows(0..1) });
    assert_eq!(selected(&bench), 1);
    go_to(&mut bench, None);
    assert_eq!(selected(&bench), 0);

    // Refused, and nothing is lost for it.
    edit(&mut bench, document, SelectionEdit::Add { parent: None, rows: rows(0..1) });
    let inside = bench.view().snapshot(document, COLLECTION).unwrap().child_at(Some(folder), SnapshotRow::new(0));
    go_to(&mut bench, Some(inside));
    assert_eq!(selected(&bench), 1);
}

/// A declared collection is the same id in every document, so every input names
/// both (0017 item 1).
#[test]
fn an_input_about_one_document_leaves_the_other_alone() {
    let (mut bench, first) = bench_with_rows(20);
    let second = bench.open("/b.zip");
    let at_first = *bench.view().sort_requested(second, COLLECTION).unwrap();
    let sort = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending };
    let filter = FilterSpec { text: "rs".into(), ignoring_case: false, ..FilterSpec::default() };
    let folder = bench.view().snapshot(first, COLLECTION).unwrap().child_at(None, SnapshotRow::new(0));

    let message = derived(bench.view(), first, COLLECTION, &SyntheticStep::Reverse);
    bench.message(message);
    let document = first;
    bench.intent(Intent::ExpansionChanged { document, collection: COLLECTION, entry: folder, expanded: true });
    bench.intent(Intent::LocationRequested { document, collection: COLLECTION, parent: Some(folder) });
    edit(&mut bench, first, SelectionEdit::Add { parent: Some(folder), rows: rows(0..1) });
    let effects = bench.intent(Intent::SortRequested { document, collection: COLLECTION, sort });
    assert!(matches!(&effects[..], [Effect::Derive(DerivationRequest::Present(basis))] if basis.document == first));
    bench.intent(Intent::FilterEdited { document, collection: COLLECTION, filter: filter.clone() });
    assert_eq!(bench.diagnostics(), []);

    let view = bench.view();
    assert_eq!(view.sort_requested(first, COLLECTION), Some(&sort));
    assert_eq!(view.filter_requested(first, COLLECTION), Some(&filter));
    assert_eq!(view.current_folder(first, COLLECTION), Some(folder));
    assert_eq!(view.selection_summary(first, COLLECTION).rows, 1);
    assert_eq!(view.sort_requested(second, COLLECTION), Some(&at_first));
    assert_eq!(view.filter_requested(second, COLLECTION), Some(&FilterSpec::default()));
    assert_eq!((view.current_folder(second, COLLECTION), view.expanded(second, COLLECTION).count()), (None, 0));
    assert_eq!(view.selection_summary(second, COLLECTION).rows, 0);
    assert_eq!(view.snapshot(second, COLLECTION).unwrap().child_count(None), 0);

    bench.intent(Intent::CloseRequested { documents: vec![document] });
    bench.intent(Intent::SortRequested { document, collection: COLLECTION, sort });
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::UnknownDocument { input: "Intent::SortRequested", document }]);
}

#[test]
fn a_collection_nobody_has_is_named() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let collection = CollectionId("shelves");
    bench.intent(Intent::FilterEdited { document, collection, filter: FilterSpec::default() });
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::NoSuchCollection { input: "Intent::FilterEdited", collection }]);
}

// ---- operations a script asks for (0011 D4.2) ----------------------------------------

fn requested(operation: diogenes_ui_model::OperationId, arguments: Vec<(diogenes_ui_model::ParamId, ParamValue)>, origin: RequestOrigin) -> Intent {
    Intent::OperationRequested { operation, subject: OperationSubject::Application, arguments, origin }
}

/// The same, done to what is open; an operation on the application is so asked for in its window.
fn requested_of(document: DocumentId, operation: diogenes_ui_model::OperationId, arguments: Vec<(diogenes_ui_model::ParamId, ParamValue)>, origin: RequestOrigin) -> Intent {
    Intent::OperationRequested { operation, subject: OperationSubject::Document(document), arguments, origin }
}

#[test]
fn defaults_are_filled_in_and_the_app_is_called_once() {
    let mut bench = Bench::new(RecordingApplication {
        computed: vec![(PARAM_ENTRIES, ParamValue::Entries(JobWorkEntries::All))],
        ..Default::default()
    });
    let given = (PARAM_DESTINATION, ParamValue::Directory("/out".into()));
    let origin = OperationOrigin::Requested { origin: RequestOrigin::Automation };
    let document = bench.open("/a.zip");
    bench.intent(requested_of(document, OPERATION_EXTRACT, vec![given.clone()], RequestOrigin::Automation));

    let entries = (PARAM_ENTRIES, ParamValue::Entries(JobWorkEntries::All));
    let overwrite = (PARAM_OVERWRITE, ParamValue::Flag(false));
    let with = |values: &[_]| OperationArguments::new(OPERATION_EXTRACT, values.to_vec());
    let compute = |param, known| RecordedApplicationCall::ComputeParam { operation: OPERATION_EXTRACT, param, about: RecordedOperationThing::Document { document, named: None }, known, origin };
    let all = with(&[given.clone(), entries.clone(), overwrite.clone(), (PARAM_PASSWORD, ParamValue::NotGiven)]);
    assert_eq!(
        bench.state.application.calls.to_vec()[1..],
        [
            compute(PARAM_ENTRIES, with(std::slice::from_ref(&given))),
            RecordedApplicationCall::Perform { operation: OPERATION_EXTRACT, about: RecordedOperationThing::Document { document, named: None }, arguments: all.clone(), origin },
        ],
    );

    assert_eq!(all.directory(PARAM_DESTINATION), Ok(Path::new("/out")));
    assert_eq!(all.entries_or_all(PARAM_ENTRIES), Ok(&JobWorkEntries::All));
    assert_eq!(all.secret(PARAM_PASSWORD), Ok(None));
    assert_eq!(all.entries(PARAM_ENTRIES).unwrap_err().reason, OperationRefusalReason::BadArgument { param: PARAM_ENTRIES });
    let wrong = all.flag(PARAM_DESTINATION).unwrap_err();
    assert_eq!(wrong.reason, OperationRefusalReason::BadArgument { param: PARAM_DESTINATION });
}

#[test]
fn a_request_that_does_not_fit_is_refused_without_a_call() {
    use OperationRefusalReason::{BadArgument, NoComputedValue, Undeclared};
    let destination = (PARAM_DESTINATION, ParamValue::Directory("/out".into()));
    let two_files = ParamValue::Files(vec!["/a".into(), "/b".into()]);
    for (operation, arguments, reason) in [
        (diogenes_ui_model::OperationId("burn"), vec![], Undeclared),
        (OPERATION_RENAME, vec![], BadArgument { param: PARAM_NAME }),
        (OPERATION_RENAME, vec![(PARAM_NAME, ParamValue::Number(4))], BadArgument { param: PARAM_NAME }),
        (OPERATION_RENAME, vec![(PARAM_FILE, ParamValue::Flag(true))], BadArgument { param: PARAM_FILE }),
        (OPERATION_OPEN, vec![(PARAM_FILE, two_files)], BadArgument { param: PARAM_FILE }),
        (OPERATION_EXTRACT, vec![destination.clone(), destination.clone()], BadArgument { param: PARAM_DESTINATION }),
        (OPERATION_EXTRACT, vec![destination], NoComputedValue { param: PARAM_ENTRIES }),
    ] {
        let mut bench = Bench::new(RecordingApplication::default());
        let document = bench.open("/a.zip");
        bench.intent(requested_of(document, operation, arguments, RequestOrigin::FileManager));
        let [StoreDiagnostic::OperationRefused(refusal)] = &bench.diagnostics()[..] else { panic!("{:?}", bench.diagnostics()) };
        assert_eq!((refusal.operation, refusal.reason), (operation, reason));
        let performed = bench.state.application.calls.to_vec().iter().any(|call| matches!(call, RecordedApplicationCall::Perform { .. }));
        assert!(!performed);
    }
}

#[test]
fn no_debug_output_shows_a_secret() {
    let secret = || ParamValue::Secret(ParamSecret::new("hunter2".into()));
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let intent = requested_of(document, OPERATION_EXTRACT, vec![(PARAM_PASSWORD, secret()), (PARAM_NAME, secret())], RequestOrigin::Automation);
    assert!(!format!("{intent:?}").contains("hunter2"));

    bench.intent(intent);
    bench.intent(requested(OPERATION_RENAME, vec![(PARAM_NAME, secret())], RequestOrigin::Automation));
    let said = bench.diagnostics();
    assert_eq!(said.len(), 2);
    for line in said.iter().flat_map(|diagnostic| [format!("{diagnostic:?}"), diagnostic.to_string()]) {
        assert!(!line.contains("hunter2"), "{line}");
    }
    assert!(!format!("{bench:?}").contains("hunter2"));
}

// ---- observables --------------------------------------------------------------------

#[test]
fn observables_are_derived_once_for_every_input_and_change_only_if_they_differ() {
    let summary = |text: &str| (SUMMARY, StoredCellValue::Text(text.into()));
    let mut bench = Bench::new(RecordingApplication { derived: vec![summary("one")], ..Default::default() });
    let document = bench.open("/a.zip");
    assert!(bench.changed.contains(SUMMARY, Some(document)));
    assert!(!bench.changed.contains(PROTECTED, None));

    bench.changed = diogenes_store::ChangeSet::new(&SYNTHETIC_APP);
    bench.message(Message::DocumentFile { document, event: DocumentFileEvent::Vanished });
    bench.intent(Intent::ActionInvoked { action: ActionId("no-such"), context: ActionContext::of_document(document) });
    assert!(bench.changed.is_empty());
    assert_eq!(bench.state.application.calls.derivations(), 4, "the open, where the file is, and for the input that was dropped, too");
}

#[test]
fn what_is_not_the_apps_to_say_is_not_stored() {
    let as_stored = |key: Observable<bool>| Observable::new(key.id());
    let derived = vec![
        (as_stored(diogenes_store::testing::DETAILS_SHOWN), StoredCellValue::Flag(false)),
        (as_stored(PROTECTED), StoredCellValue::Count(1)),
        (as_stored(PROTECTED), StoredCellValue::Absent),
        (Observable::new(diogenes_ui_model::ObservableId("no-such")), StoredCellValue::Absent),
    ];
    let mut bench = Bench::new(RecordingApplication { derived, ..Default::default() });
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    assert!(bench.view().get(diogenes_store::testing::DETAILS_SHOWN, None));
    assert!(!bench.view().get(PROTECTED, None));
    assert_eq!(bench.diagnostics().len(), 4);
}

const SYNTHETIC_TEMPLATE: diogenes_ui_model::AppDefinition = diogenes_ui_model::AppDefinition {
    component: "template",
    identity: diogenes_ui_model::AppIdentityDeclaration::new("org.example.Template"),
    phrases: &[],
    messages: &[],
    observables: &[],
    documents: &[],
    collections: &[],
    fact_sheets: &[],
    operations: &[],
    groups: &[],
    actions: &[],
    app_actions: &[],
    scenes: &[],
    questions: &[],
    settings: diogenes_ui_model::SettingsDeclaration { pages: &[], without_page: &[] },
    automation: diogenes_ui_model::AutomationDeclaration { classes: &[] },
};

// ---- the platform (0017 item 5) --------------------------------------------------------

#[test]
fn what_is_not_offered_here_does_not_exist_here() {
    use diogenes_ui_model::{ActionDeclaration, OperationDeclaration, ParamDeclaration, Platform, PlatformSet};
    const ELSEWHERE: PlatformSet = PlatformSet::of(&[Platform::Macos]);
    const ACTION: ActionId = ActionId("quit");
    static WITHHOLDING: diogenes_ui_model::AppDefinition = diogenes_ui_model::AppDefinition {
        actions: &[ActionDeclaration { offered_on: ELSEWHERE, ..ActionDeclaration::new(ACTION) }],
        operations: &[
            OperationDeclaration { offered_on: ELSEWHERE, ..OperationDeclaration::new(OPERATION_OPEN) },
            OperationDeclaration {
                params: &[ParamDeclaration { offered_on: ELSEWHERE, ..ParamDeclaration::new(PARAM_NAME) }],
                ..OperationDeclaration::new(OPERATION_RENAME)
            },
        ],
        ..SYNTHETIC_TEMPLATE
    };
    let bench_on = |platform| Bench::with_store(StoreState::new(&WITHHOLDING, platform, common::NONCE), RecordingApplication::default());
    let named = || vec![(PARAM_NAME, ParamValue::Text("b".into()))];
    let quit = || Intent::ActionInvoked { action: ACTION, context: ActionContext::default() };

    let mut there = bench_on(Platform::Macos);
    there.intent(quit());
    there.intent(requested(OPERATION_OPEN, vec![], RequestOrigin::Automation));
    there.intent(requested(OPERATION_RENAME, named(), RequestOrigin::Automation));
    assert_eq!(there.state.application.calls.to_vec().len(), 2);
    assert_eq!(there.diagnostics(), []);

    let mut here = bench_on(Platform::Kde);
    here.intent(quit());
    here.intent(requested(OPERATION_OPEN, vec![], RequestOrigin::Automation));
    here.intent(requested(OPERATION_RENAME, named(), RequestOrigin::Automation));
    here.intent(requested(OPERATION_RENAME, vec![], RequestOrigin::Automation));
    let origin = OperationOrigin::Requested { origin: RequestOrigin::Automation };
    let arguments = OperationArguments::new(OPERATION_RENAME, vec![]);
    assert_eq!(here.state.application.calls, [RecordedApplicationCall::Perform { operation: OPERATION_RENAME, about: RecordedOperationThing::Application, arguments, origin }]);
    let said = here.diagnostics();
    let [no_action, StoreDiagnostic::OperationRefused(no_operation), StoreDiagnostic::OperationRefused(no_param)] = &said[..] else {
        panic!("{said:?}")
    };
    assert_eq!(*no_action, StoreDiagnostic::ActionNotOfferedHere { action: ACTION, platform: Platform::Kde });
    assert_eq!(no_operation.reason, OperationRefusalReason::Undeclared);
    assert_eq!(no_param.reason, OperationRefusalReason::BadArgument { param: PARAM_NAME });
}
