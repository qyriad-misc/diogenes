//! What the archiver does, through `update` and with nothing running: input in, effects
//! and state out (0011 D7.1).

use archiver_core::ArchiverApplication;
use archiver_definition::ids::{ENTRIES, ENTRY_CAN_BE_OPENED, PARAM_ARCHIVE, PARAM_ENTRIES};
use archiver_definition::{ARCHIVER, ArchiverAction, ArchiverOperation};
use diogenes_job_proto::{JobEnd, JobOutcome};
use diogenes_store::job::{JobCommand, JobControl, JobPromptRoute, JobStartError};
use diogenes_store::testing::{SyntheticCollection, rebuilt};
use diogenes_store::{
    ActionContext, AppState, ChangeSet, DocumentId, DocumentListing, DocumentLocation, Effect, Intent, JobRequest, JobWork, JobWorkEntries, JobWorkKind, Message,
    OpenDisposition, OpenDispositionPolicy, OperationRefusalReason, ParamValue, PromptAnswer, PromptQuestion, RequestOrigin, SnapshotRow,
    StoreDiagnostic, StoreInput, StoreInstanceNonce, StoreState, StoreView, update,
};
use diogenes_ui_model::Platform;

const ALL_ORIGINS: [RequestOrigin; 7] = [
    RequestOrigin::FileManager,
    RequestOrigin::OpenPanel,
    RequestOrigin::Recents,
    RequestOrigin::Restoration,
    RequestOrigin::Automation,
    RequestOrigin::DragAndDrop,
    RequestOrigin::Clipboard,
];

#[derive(Debug)]
struct Bench(AppState<ArchiverApplication>);

impl Bench {
    fn new() -> Self {
        Self::with_policy(OpenDispositionPolicy::STANDARD)
    }

    fn with_policy(policy: OpenDispositionPolicy) -> Self {
        let store = StoreState::new(&ARCHIVER, Platform::Kde, StoreInstanceNonce(7)).with_open_disposition_policy(policy);
        Self(AppState { store, application: ArchiverApplication::default() })
    }

    fn give(&mut self, input: StoreInput) -> Vec<Effect> {
        update(&mut self.0, input, &mut ChangeSet::new(&ARCHIVER))
    }

    fn intent(&mut self, intent: Intent) -> Vec<Effect> {
        self.give(StoreInput::Intent(intent))
    }

    fn view(&self) -> StoreView<'_> {
        self.0.store.view()
    }

    fn open(&mut self, path: &str) -> DocumentId {
        self.intent(Intent::OpenRequested { locations: vec![file(path)], origin: RequestOrigin::FileManager, beside: None });
        self.view().document_at(&file(path)).unwrap()
    }

    fn diagnostics(&self) -> Vec<&StoreDiagnostic> {
        self.0.store.diagnostics().collect()
    }

    /// The only thing that was recorded, which is a refusal.
    #[track_caller]
    fn refusal(&self) -> (OperationRefusalReason, &str) {
        let said = self.diagnostics();
        let [StoreDiagnostic::OperationRefused(refusal)] = said[..] else { panic!("one refusal was expected: {said:?}") };
        (refusal.reason, &refusal.message)
    }
}

fn file(path: &str) -> DocumentLocation {
    DocumentLocation::File(path.into())
}

fn requested(files: &[&str], origin: RequestOrigin) -> Intent {
    Intent::OperationRequested {
        operation: ArchiverOperation::Open.id(),
        document: None,
        arguments: vec![(PARAM_ARCHIVE, ParamValue::Files(files.iter().map(Into::into).collect()))],
        origin,
    }
}

#[track_caller]
fn started(effects: &[Effect]) -> &JobRequest {
    let [Effect::StartJob(request)] = effects else { panic!("one job was expected: {effects:?}") };
    request
}

#[test]
fn opening_lists_the_archive_into_its_document() {
    let mut bench = Bench::new();
    let effects = bench.intent(Intent::OpenRequested { locations: vec![file("/a.zip")], origin: RequestOrigin::OpenPanel, beside: None });
    let document = bench.view().document_at(&file("/a.zip")).unwrap();
    let work = JobWork {
        operation: ArchiverOperation::Open.id(),
        document: Some(document),
        archive: file("/a.zip"),
        kind: JobWorkKind::List { reading: Default::default() },
        // Until roadmap package M2.G, whoever asks.
        prompts: JobPromptRoute::Unattended,
    };
    assert_eq!(started(&effects).work, work);
    assert_eq!(bench.diagnostics(), Vec::<&StoreDiagnostic>::new(), "the operation is declared to run as a job");
}

/// Roadmap M1.J: the two ways to ask are one (0013 C10.3).
#[test]
fn whoever_asks_and_however_they_get_the_same() {
    for origin in ALL_ORIGINS {
        let (mut opened, mut performed) = (Bench::new(), Bench::new());
        // The second time it is there already.
        for time in ["first", "second"] {
            let by_open = opened.intent(Intent::OpenRequested { locations: vec![file("/a.zip")], origin, beside: None });
            let by_operation = performed.intent(requested(&["/a.zip"], origin));
            assert_eq!(format!("{by_open:?}"), format!("{by_operation:?}"), "{origin:?}, the {time} time");
            assert_eq!(by_open.len(), usize::from(time == "first"));
            assert!(opened.view().prompts().next().is_none() && performed.view().prompts().next().is_none(), "nobody is asked anything");
        }
        assert_eq!(opened.view().documents().count(), 1);
        assert_eq!(performed.view().documents().count(), 1);
    }
}

/// The store's own tests may not name what makes an operation benign, so they leave
/// this to the app (`diogenes-store/tests/invocations.rs`).
#[test]
fn our_own_open_asks_for_the_file_and_then_asks_no_more() {
    let mut bench = Bench::new();
    let effects = bench.intent(Intent::ActionInvoked { action: ArchiverAction::Open.id(), context: ActionContext::default() });
    assert!(effects.is_empty(), "{effects:?}");

    let (prompt, question) = bench.view().prompts().next().map(|(id, question)| (id, question.clone())).unwrap();
    assert_eq!(question, PromptQuestion::Gather { action: ArchiverAction::Open.id(), asking: vec![PARAM_ARCHIVE], initial: vec![] });

    let answer = PromptAnswer::Gathered(vec![(PARAM_ARCHIVE, ParamValue::Files(vec!["/a.zip".into()]))]);
    let effects = bench.intent(Intent::PromptAnswered { prompt, answer });
    // At once: opening costs nobody anything, so there is no `Consequence`.
    assert_eq!(bench.view().prompts().count(), 0);
    assert_eq!(started(&effects).work.archive, file("/a.zip"));
}

/// 0021 item 1.3: one document each, in the order in which they were chosen.
#[test]
fn several_files_are_several_archives() {
    let mut bench = Bench::new();
    bench.open("/b.zip");
    let effects = bench.intent(requested(&["/c.zip", "/b.zip", "/a.zip"], RequestOrigin::Automation));
    let listed: Vec<_> = effects
        .iter()
        .map(|effect| match effect {
            Effect::StartJob(request) => request.work.archive.clone(),
            other => panic!("only listings were expected: {other:?}"),
        })
        .collect();
    assert_eq!(listed, [file("/c.zip"), file("/a.zip")], "and the one that is open is not listed again");
    let open: Vec<_> = bench.view().documents().map(|document| bench.view().location(document).unwrap().clone()).collect();
    assert_eq!(open, [file("/b.zip"), file("/c.zip"), file("/a.zip")]);
    assert_eq!(bench.diagnostics(), Vec::<&StoreDiagnostic>::new());
}

/// 0021 item 3: our own Open, in the window of something that is no archive. What was asked for
/// takes its place, and a closed dialog leaves it alone.
#[test]
fn opening_from_the_window_of_a_file_that_is_no_archive_gives_that_up() {
    let mut bench = Bench::new();
    let effects = bench.intent(Intent::OpenRequested { locations: vec![file("/not-a-zip")], origin: RequestOrigin::FileManager, beside: None });
    let (failed, listing) = (bench.view().documents().next().unwrap(), started(&effects).id);
    let end = JobEnd::NotStarted { error: JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() } };
    bench.give(StoreInput::Message(Message::JobEnded { job: listing, end }));

    let ask = |bench: &mut Bench, answer: PromptAnswer| {
        bench.intent(Intent::ActionInvoked { action: ArchiverAction::Open.id(), context: ActionContext::of_document(failed) });
        let prompt = bench.view().prompts().next().unwrap().0;
        bench.intent(Intent::PromptAnswered { prompt, answer });
    };
    ask(&mut bench, PromptAnswer::Dismissed);
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [failed]);

    let chosen = ParamValue::Files(vec!["/a.zip".into(), "/b.zip".into()]);
    ask(&mut bench, PromptAnswer::Gathered(vec![(PARAM_ARCHIVE, chosen)]));
    let open: Vec<_> = bench.view().documents().collect();
    assert_eq!(open.iter().map(|document| bench.view().location(*document).unwrap().clone()).collect::<Vec<_>>(), [file("/a.zip"), file("/b.zip")]);
    let openings: Vec<_> = open.iter().map(|document| bench.view().opening(*document).unwrap()).collect();
    assert_eq!(openings.iter().map(|opening| opening.instead_of).collect::<Vec<_>>(), [Some(failed), None]);
    assert!(openings.iter().all(|opening| opening.asked_beside == Some(failed) && opening.request == openings[0].request));
}

#[test]
fn a_dialog_that_is_closed_opens_nothing() {
    let mut bench = Bench::new();
    bench.intent(Intent::ActionInvoked { action: ArchiverAction::Open.id(), context: ActionContext::default() });
    let (prompt, _) = bench.view().prompts().next().unwrap();
    assert!(bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed }).is_empty());
    assert_eq!((bench.view().documents().count(), bench.view().jobs().count()), (0, 0));
}

#[test]
fn closing_an_archive_stops_its_listing_and_no_other() {
    let mut bench = Bench::new();
    let (first, second) = (bench.open("/a.zip"), bench.open("/b.zip"));
    let listing_of = |bench: &Bench, document| bench.view().jobs().find(|(_, job)| job.document == Some(document)).unwrap().0;
    let (first_listing, second_listing) = (listing_of(&bench, first), listing_of(&bench, second));

    let effects = bench.intent(Intent::CloseRequested { documents: vec![first] });
    let cancelled = |effects: &[Effect]| -> Vec<_> {
        let commands = effects.iter().filter_map(|effect| match effect {
            Effect::CommandJob { job, command: JobCommand::Cancel } => Some(*job),
            _ => None,
        });
        commands.collect()
    };
    assert_eq!(cancelled(&effects), [first_listing]);
    assert_eq!(cancelled(&bench.intent(Intent::QuitRequested { attendance: diogenes_store::RequestAttendance::Attended })), [second_listing]);
}

/// 0026 item 3. Whoever stopped the reading has a list that ends somewhere, or none, and the only
/// way to the rest that anybody would try is to open the file again.
#[test]
fn an_archive_whose_reading_was_stopped_is_read_when_it_is_opened_again() {
    let mut bench = Bench::new();
    let open = Intent::OpenRequested { locations: vec![file("/a.zip")], origin: RequestOrigin::FileManager, beside: None };
    let job = started(&bench.intent(open.clone())).id;
    assert!(bench.intent(open.clone()).is_empty(), "it is being read");
    bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel });
    let stopped = JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] });
    bench.give(StoreInput::Message(Message::JobEnded { job, end: stopped }));
    let document = bench.view().documents().next().unwrap();
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Stopped));

    let again = started(&bench.intent(open.clone())).id;
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job: again }));
    let done = JobEnd::Reported(JobOutcome::Completed { committed: Default::default(), diagnostics: vec![] });
    bench.give(StoreInput::Message(Message::JobEnded { job: again, end: done }));
    assert!(bench.intent(open).is_empty(), "it was read");
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [document]);
}

// ---- what it refuses --------------------------------------------------------

/// Every operation, so that one added to the definition and not thought about fails
/// here as well as to compile.
#[test]
fn an_operation_that_is_not_there_yet_says_so_and_what_to_do() {
    let mut bench = Bench::new();
    let document = bench.open("/holiday.zip");
    for operation in ArchiverOperation::ALL {
        match operation {
            // The second is `an_archive_that_was_not_refused_is_not_opened_anyway`, the third `extract.rs`.
            ArchiverOperation::Open | ArchiverOperation::OpenAnyway | ArchiverOperation::Extract => {}
            ArchiverOperation::OpenEntry => {
                let arguments = vec![(PARAM_ENTRIES, ParamValue::Entries(JobWorkEntries::All))];
                let origin = RequestOrigin::Automation;
                bench.intent(Intent::OperationRequested { operation: operation.id(), document: Some(document), arguments, origin });
                let (reason, message) = bench.refusal();
                assert_eq!(reason, OperationRefusalReason::NotNow);
                for part in ["/holiday.zip", "M5.C", "Extract it"] {
                    assert!(message.contains(part), "{part:?} is missing from: {message}");
                }
            }
        }
    }
    assert!(!bench.view().get(ENTRY_CAN_BE_OPENED, Some(document)), "and so no person is offered it");
    assert!(!bench.view().is_available(ArchiverAction::OpenEntry.id(), Some(document)));
}

/// Neither a person nor a script reads one again that was not refused, and nobody is told of a
/// listing that never began.
#[test]
fn an_archive_that_was_not_refused_is_not_opened_anyway() {
    let mut bench = Bench::new();
    let document = bench.open("/holiday.zip");
    let action = Intent::ActionInvoked { action: ArchiverAction::OpenAnyway.id(), context: ActionContext::of_document(document) };
    assert!(bench.intent(action).is_empty());
    assert!(matches!(bench.diagnostics()[..], [StoreDiagnostic::ActionNotEnabled { .. }]));

    let mut bench = Bench::new();
    let document = bench.open("/holiday.zip");
    let (operation, origin) = (ArchiverOperation::OpenAnyway.id(), RequestOrigin::Automation);
    assert!(bench.intent(Intent::OperationRequested { operation, document: Some(document), arguments: vec![], origin }).is_empty());
    assert_eq!(bench.refusal().0, OperationRefusalReason::NotNow);
}

/// 0013 Deferred 3 with 0021 Deferred 3: a refusal among several is told, with its file.
#[test]
fn of_several_that_were_to_extract_each_is_named() {
    let mut bench = Bench::with_policy(OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractSmart });
    bench.intent(requested(&["/a.zip", "/b.zip"], RequestOrigin::FileManager));
    let (reason, message) = bench.refusal();
    assert_eq!(reason, OperationRefusalReason::NotNow);
    assert!(message.contains("/a.zip") && message.contains("/b.zip"), "{message}");
}

/// 0013 Deferred 3: nothing is extracted by guesswork, and it does not go unsaid. To extract beside
/// the archive is no guess, and is in `extract.rs`.
#[test]
fn an_open_that_was_to_extract_where_it_suits_is_refused() {
    for from_file_manager in [OpenDisposition::ExtractSmart, OpenDisposition::Ask] {
        let mut bench = Bench::with_policy(OpenDispositionPolicy { from_file_manager });
        assert!(bench.intent(Intent::OpenRequested { locations: vec![file("/a.zip")], origin: RequestOrigin::FileManager, beside: None }).is_empty());
        let refused = bench.0.application.refused_open().unwrap();
        assert_eq!(refused.reason, OperationRefusalReason::NotNow);
        assert!(refused.message.contains("/a.zip") && refused.message.contains("M5.B"), "{refused:?}");

        // A script that is refused is told, by the store.
        bench.intent(requested(&["/a.zip"], RequestOrigin::FileManager));
        assert_eq!(bench.refusal().0, OperationRefusalReason::NotNow);
        assert_eq!(bench.view().documents().count(), 0);
    }
}

/// No window that looks as if there were nothing in it.
#[test]
fn an_archive_inside_another_is_refused_and_leaves_no_document() {
    let mut bench = Bench::new();
    let outer = bench.open("/a.zip");
    let rows = SyntheticCollection::new(&ARCHIVER.collections[0]).entries(1).snapshot();
    let shown = rebuilt(bench.view(), outer, ENTRIES, rows);
    bench.give(StoreInput::Message(shown));
    let entry = bench.view().snapshot(outer, ENTRIES).unwrap().child_at(None, SnapshotRow::new(0));

    let effects = bench.intent(Intent::OpenRequested { locations: vec![DocumentLocation::Nested { outer, entry }], origin: RequestOrigin::DragAndDrop, beside: None });
    assert!(!effects.iter().any(|effect| matches!(effect, Effect::StartJob(_))), "{effects:?}");
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [outer]);
    assert!(bench.0.application.refused_open().unwrap().message.contains("M5.C"));
}
