//! What is still begun, asked or told while the app ends, by an application that reacts to its end and by
//! whoever has not heard of it (0027 item 5). Through `update`. The rest about quitting is in `jobs.rs`.

mod common;

use common::{Bench, extract_job, open, rename, started};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome};
use diogenes_store::job::{JobCommand, JobId, JobPromptRoute};
use diogenes_store::testing::{OPERATION_OPEN, RecordingApplication, SYNTHETIC_APP, answer_callers, answer_of_nothing_more, platform_requests, remote, update_where_each_is_where_it_says};
use diogenes_store::{
    AppState, ChangeSet, ComputedParamRequest, DocumentId, Effect, Intent, Message, NoticeAnswer, ObservableWriter, OperationCall, OperationOutcome, OperationRefusal,
    OperationRefusalReason, ParamValue, PendingOutcome, RequestAttendance, RequestOrigin, StoreApplication, StoreInput, StoreNotice, StorePlatformRequest, StoreState,
    StoreUpdateScope, StoreView,
};

const ROUTE: JobPromptRoute = JobPromptRoute::Interactive;

fn completed(job: JobId) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed: JobCommitReport::default(), account: Default::default() }), archive: None }
}

fn ask(bench: &mut Bench, intent: Intent) -> PendingOutcome {
    let (input, pending) = remote(intent);
    bench.feed(input);
    answer_callers(&mut bench.state.store);
    pending
}

fn begin(bench: &mut Bench, origin: RequestOrigin) -> JobId {
    bench.state.application.jobs_on_perform.push_back(extract_job(None, ROUTE));
    started(&bench.intent(rename(origin)))[0].0
}

fn quit_decided(bench: &Bench) -> Vec<bool> {
    let decided = |request: &StorePlatformRequest| if let StorePlatformRequest::QuitDecided { ends } = request { Some(*ends) } else { None };
    platform_requests(&bench.state.store).iter().filter_map(decided).collect()
}

/// The last job ends while the question is open, so everything closes; and the app reacts to a
/// closing with a job of its own. That one is waited for as any other is.
#[test]
fn a_job_that_a_closing_begins_is_waited_for_also_if_the_others_ended_by_themselves() {
    let mut bench = Bench::new(RecordingApplication::default());
    let job = begin(&mut bench, RequestOrigin::FileManager);
    bench.open("/a.zip");
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });

    // Nothing when it hears of the end, and then a job when it hears that the document closes.
    #[derive(Debug)]
    struct OnClosing(RecordingApplication);
    impl StoreApplication for OnClosing {
        fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
            self.0.perform(call, scope)
        }
        fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
            self.0.compute_param(request, view)
        }
        fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
            if let StoreNotice::DocumentClosing { .. } = notice {
                scope.start_job(extract_job(None, ROUTE));
            }
            NoticeAnswer::Nothing
        }
        fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
            Default::default()
        }

        fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
    }
    let Bench { state: AppState { store, application }, mut changed } = bench;
    let mut state = AppState { store, application: OnClosing(application) };
    let decided = |state: &AppState<OnClosing>| platform_requests(&state.store).iter().any(|request| matches!(request, StorePlatformRequest::QuitDecided { ends: true }));

    let effects = update_where_each_is_where_it_says(&mut state, StoreInput::Message(completed(job)), &mut changed);
    let [(begun, _)] = started(&effects)[..] else { panic!("{effects:?}") };
    assert!(effects.iter().any(|effect| matches!(effect, Effect::CommandJob { job, command: JobCommand::Cancel } if *job == begun)));
    assert!(!decided(&state), "it is still cleaning up");
    update_where_each_is_where_it_says(&mut state, StoreInput::Message(completed(begun)), &mut changed);
    assert!(decided(&state));
}

/// Until the process has ended there may be inputs, some of them in the very same turn.
#[test]
fn nothing_is_begun_once_it_is_decided_that_the_app_ends() {
    let mut bench = Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    assert_eq!(quit_decided(&bench), [true]);

    for intent in [open("/a.zip", RequestOrigin::Automation), rename(RequestOrigin::Automation)] {
        let refusal = ask(&mut bench, intent).outcome().expect("it is answered").expect_err("the process may be gone before anything comes of it");
        assert_eq!(refusal.reason, OperationRefusalReason::NotNow);
        assert!(refusal.message.contains("is quitting"), "{refusal}");
    }
    assert_eq!((bench.view().documents().count(), bench.view().jobs().count()), (0, 0));
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Unattended });
    assert_eq!(quit_decided(&bench), [true, true], "each that asks is answered");
}

/// Its state can still be read when the app hears of a closing, or it is not told.
#[test]
fn the_app_is_told_of_no_closing_of_what_it_has_closed_itself() {
    #[derive(Debug, Default)]
    struct ClosesAll(Vec<(DocumentId, bool)>);
    impl StoreApplication for ClosesAll {
        fn perform(&mut self, _: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
            OperationOutcome::Completed
        }
        fn compute_param(&self, request: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
            panic!("{request:?}")
        }
        fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
            if let StoreNotice::DocumentClosing { document } = notice {
                self.0.push((document, scope.view().location(document).is_some()));
                let others: Vec<_> = scope.view().documents().filter(|other| *other != document).collect();
                others.into_iter().for_each(|other| scope.close_document(other));
            }
            answer_of_nothing_more(notice)
        }
        fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
            Default::default()
        }

        fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
    }
    let mut state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE), application: ClosesAll::default() };
    let mut changed = ChangeSet::new(&SYNTHETIC_APP);
    for path in ["/a.zip", "/b.zip"] {
        update_where_each_is_where_it_says(&mut state, StoreInput::Intent(open(path, RequestOrigin::FileManager)), &mut changed);
    }
    let first = state.store.view().documents().next().unwrap();
    update_where_each_is_where_it_says(&mut state, StoreInput::Intent(Intent::QuitRequested { attendance: RequestAttendance::Attended }), &mut changed);
    assert_eq!(state.application.0, [(first, true)]);
}

/// Opened once more and closed before a turn came: there is no window to put in front, and what else was
/// asked of the platform stands, the answer to a Quit above all.
#[test]
fn closing_a_document_takes_back_that_it_was_to_be_brought_forward_and_nothing_else() {
    let mut bench = Bench::new(RecordingApplication::default());
    let [first, second] = ["/a.zip", "/b.zip"].map(|path| bench.open(path));
    for path in ["/a.zip", "/b.zip"] {
        bench.intent(open(path, RequestOrigin::FileManager));
    }
    let is_about_a_window = |request: &StorePlatformRequest| !matches!(request, StorePlatformRequest::OpenServed { .. });
    let asked = |bench: &Bench| platform_requests(&bench.state.store).iter().filter(|request| is_about_a_window(request)).cloned().collect::<Vec<_>>();
    let forward = |document| StorePlatformRequest::BringForward { document };
    assert_eq!(asked(&bench), [forward(first), forward(second)]);
    bench.intent(Intent::CloseRequested { documents: vec![first] });
    assert_eq!(asked(&bench), [forward(second)]);
}
