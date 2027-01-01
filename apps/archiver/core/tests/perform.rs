//! What the archiver does, through `update` and with nothing running: input in, effects
//! and state out (0011 D7.1).

use archiver_core::ArchiverApplication;
use archiver_definition::ids::{ENTRIES, ENTRY_CAN_BE_OPENED, PARAM_ARCHIVE, PARAM_ENTRIES};
use archiver_definition::{ARCHIVER, ArchiverAction, ArchiverOperation};
use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, BackendId};
use diogenes_job_model::JobWorkerExit;
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome};
use diogenes_store::job::{JobCommand, JobControl, JobId, JobPromptRoute, JobStartError};
use diogenes_store::testing::{SyntheticCollection, answer_callers, job_ended, rebuilt, refusals, remote, update_where_each_is_where_it_says, whole_path};
use diogenes_store::{
    ActionContext, AppState, AwaitedJob, ChangeSet, DocumentId, DocumentListing, DocumentLocation, Effect, Intent, JobRequest, JobWork, JobWorkEntries, JobWorkKind,
    OpenDisposition, OpenDispositionPolicy, OpenedDocument, OperationCompletion, OperationRefusal, OperationRefusalReason, OperationSubject, ParamValue, PendingOutcome, PromptAnswer, PromptQuestion, RequestOrigin, SnapshotRow,
    StoreDiagnostic, StoreInput, StoreInstanceNonce, StoreRefusalReport, StoreState, StoreView,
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

/// Over which window, and of each thing what it is and why it was not done.
type Told = (Option<DocumentId>, Vec<(Option<DocumentLocation>, OperationRefusal)>);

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
        update_where_each_is_where_it_says(&mut self.0, input, &mut ChangeSet::new(&ARCHIVER))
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
        assert_is_for_a_person(refusal);
        (refusal.reason, &refusal.message)
    }

    /// Asks as one who waits, and hands over what can be answered.
    fn call(&mut self, intent: Intent) -> (Vec<Effect>, PendingOutcome) {
        let (input, pending) = remote(intent);
        let effects = self.give(input);
        answer_callers(&mut self.0.store);
        (effects, pending)
    }

    fn end(&mut self, job: JobId, end: ArchiveJobEnd) -> Vec<Effect> {
        let effects = self.give(StoreInput::Message(job_ended(job, end)));
        answer_callers(&mut self.0.store);
        effects
    }

    /// The first thing in an open archive.
    fn inside(&mut self, outer: DocumentId) -> DocumentLocation {
        let rows = SyntheticCollection::new(&ARCHIVER.collections[0]).entries(1).snapshot();
        let shown = rebuilt(self.view(), outer, ENTRIES, rows);
        self.give(StoreInput::Message(shown));
        DocumentLocation::Nested { outer, entry: self.view().snapshot(outer, ENTRIES).unwrap().child_at(None, SnapshotRow::new(0)) }
    }

    /// What people are to be told.
    fn told(&self) -> Vec<Told> {
        let things = |report: &StoreRefusalReport| report.refused.iter().map(|thing| (thing.about.clone(), thing.refusal.clone())).collect();
        refusals(&self.0.store).iter().map(|report| (report.beside, things(report))).collect()
    }
}

/// 0030 item 5.2: whoever reads it made a gesture, and knows of no package, id or parameter of ours. Nor
/// of the folder, in a sandbox: the file's name is enough.
#[track_caller]
fn assert_is_for_a_person(refusal: &OperationRefusal) {
    for ours in ["roadmap", "package", "M5", "`", "parameter", "DocumentId", "operation", "/"] {
        assert!(!refusal.message.contains(ours), "{ours:?} means nothing to a person: {}", refusal.message);
    }
}

fn found_nothing() -> ArchiveJobFindings {
    ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared }
}

fn completed() -> ArchiveJobEnd {
    ArchiveJobEnd::reported(ArchiveJobOutcome::completed(Default::default(), Default::default(), vec![], found_nothing()))
}

/// What became of each, or `None` while something still runs.
fn words(pending: &PendingOutcome) -> Option<Vec<&'static str>> {
    match pending.outcome()? {
        Ok(OperationCompletion::ForEach(items)) => Some(items.iter().map(|item| item.status_word()).collect()),
        other => panic!("an answer for each file was expected: {other:?}"),
    }
}

fn file(path: &str) -> DocumentLocation {
    DocumentLocation::File(whole_path(path))
}

fn requested(files: &[&str], origin: RequestOrigin) -> Intent {
    Intent::OperationRequested {
        operation: ArchiverOperation::Open.id(),
        subject: OperationSubject::Application,
        arguments: vec![(PARAM_ARCHIVE, ParamValue::Files(files.iter().map(|file| whole_path(file)).collect()))],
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
        prompts: JobPromptRoute::Interactive,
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

    let answer = PromptAnswer::Gathered(vec![(PARAM_ARCHIVE, ParamValue::Files(vec![whole_path("/a.zip")]))]);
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
    let end = ArchiveJobEnd::not_started(JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() });
    bench.give(StoreInput::Message(job_ended(listing, end)));

    let ask = |bench: &mut Bench, answer: PromptAnswer| {
        bench.intent(Intent::ActionInvoked { action: ArchiverAction::Open.id(), context: ActionContext::of_document(failed) });
        let prompt = bench.view().prompts().next().unwrap().0;
        bench.intent(Intent::PromptAnswered { prompt, answer });
    };
    ask(&mut bench, PromptAnswer::Dismissed);
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [failed]);

    let chosen = ParamValue::Files(vec![whole_path("/a.zip"), whole_path("/b.zip")]);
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
    let stopped = ArchiveJobEnd::reported(ArchiveJobOutcome::cancelled(Default::default(), vec![], vec![], found_nothing()));
    bench.give(StoreInput::Message(job_ended(job, stopped)));
    let document = bench.view().documents().next().unwrap();
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Stopped));

    let again = started(&bench.intent(open.clone())).id;
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job: again }));
    let done = completed();
    bench.give(StoreInput::Message(job_ended(again, done)));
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
                bench.intent(Intent::OperationRequested { operation: operation.id(), subject: OperationSubject::Document(document), arguments, origin });
                let (reason, message) = bench.refusal();
                assert_eq!(reason, OperationRefusalReason::NotNow);
                for part in ["“holiday.zip”", "not possible yet", "Extract it"] {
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
    assert!(bench.intent(Intent::OperationRequested { operation, subject: OperationSubject::Document(document), arguments: vec![], origin }).is_empty());
    assert_eq!(bench.refusal().0, OperationRefusalReason::NotNow);
}

/// 0013 Deferred 3: nothing is extracted by guesswork, and it does not go unsaid. To extract beside
/// the archive is no guess, and is in `extract.rs`.
#[test]
fn an_open_that_was_to_extract_where_it_suits_is_refused_and_told() {
    for (from_file_manager, operation) in [(OpenDisposition::ExtractSmart, ArchiverOperation::Extract), (OpenDisposition::Ask, ArchiverOperation::Open)] {
        let by_name = |origin| requested(&["/a.zip", "/b.zip"], origin);
        let by_open = |origin| Intent::OpenRequested { locations: vec![file("/a.zip"), file("/b.zip")], origin, beside: None };
        for intent in [by_name(RequestOrigin::FileManager), by_open(RequestOrigin::FileManager)] {
            let mut bench = Bench::with_policy(OpenDispositionPolicy { from_file_manager });
            assert!(bench.intent(intent.clone()).is_empty());
            let [(None, refused)] = &bench.told()[..] else { panic!("one alert for both: {:?}", bench.told()) };
            for ((about, refusal), path) in refused.iter().zip(["/a.zip", "/b.zip"]) {
                assert_eq!((about, refusal.operation, refusal.reason), (&Some(file(path)), operation.id(), OperationRefusalReason::NotNow));
                assert_is_for_a_person(refusal);
            }
            assert_eq!((refused.len(), bench.diagnostics().len(), bench.view().documents().count()), (2, 2, 0));

            // Whoever waits is told instead, of each.
            let mut bench = Bench::with_policy(OpenDispositionPolicy { from_file_manager });
            let (_, pending) = bench.call(intent);
            assert_eq!((words(&pending), bench.told()), (Some(vec!["refused", "refused"]), vec![]));
        }
    }
}

/// No window that looks as if there were nothing in it. 0030 item 6: told over the window that it was
/// dropped on.
#[test]
fn an_archive_inside_another_is_refused_and_leaves_no_document() {
    let mut bench = Bench::new();
    let outer = bench.open("/a.zip");
    let inner = bench.inside(outer);
    let dropped = Intent::OpenRequested { locations: vec![inner.clone()], origin: RequestOrigin::DragAndDrop, beside: Some(outer) };

    let effects = bench.intent(dropped.clone());
    assert!(!effects.iter().any(|effect| matches!(effect, Effect::StartJob(_))), "{effects:?}");
    assert_eq!(bench.view().documents().collect::<Vec<_>>(), [outer]);
    let (reason, message) = bench.refusal();
    assert!(reason == OperationRefusalReason::NotNow && message.contains("Extract it"), "{message}");
    assert!(matches!(&bench.told()[..], [(Some(beside), refused)] if *beside == outer && refused[0].0 == Some(inner)), "{:?}", bench.told());

    // Whoever waits is told that nothing is open.
    let (_, pending) = bench.call(dropped.clone());
    let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
    assert_eq!((items[0].document, items[0].status_word()), (OpenedDocument::NotOpen, "refused"));

    // Its archive has closed: nothing is opened, and that is not called done either.
    bench.intent(Intent::CloseRequested { documents: vec![outer] });
    bench.intent(dropped);
    let told = bench.told();
    let (beside, refused) = told.last().unwrap();
    assert_eq!((told.len(), *beside), (2, Some(outer)), "the realiser finds that it is gone");
    assert!(refused[0].1.message.contains("has been closed"), "{refused:?}");
    assert_is_for_a_person(&refused[0].1);
}

/// 0030 item 6: "Extract Here" on three archives, beside one of which there is no folder.
#[test]
fn of_several_to_extract_the_others_are_extracted_and_the_one_is_told() {
    // Whole paths, or there would be no folder beside any: "/a.zip" is none on Windows.
    let [a, c] = if cfg!(windows) { ["C:\\a.zip", "C:\\c.zip"] } else { ["/a.zip", "/c.zip"] }.map(file);
    let three = |origin| {
        let mut bench = Bench::with_policy(OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractBeside });
        bench.intent(Intent::OpenRequested { locations: vec![file("/outer.zip")], origin: RequestOrigin::Recents, beside: None });
        let outer = bench.view().document_at(&file("/outer.zip")).unwrap();
        let inner = bench.inside(outer);
        (bench, inner.clone(), Intent::OpenRequested { locations: vec![a.clone(), inner, c.clone()], origin, beside: None })
    };

    let (mut bench, inner, several) = three(RequestOrigin::FileManager);
    let effects = bench.intent(several);
    let started: Vec<_> = effects.iter().filter_map(|effect| if let Effect::StartJob(request) = effect { Some(&request.work.archive) } else { None }).collect();
    assert_eq!(started, [&a, &c]);
    let (reason, message) = bench.refusal();
    assert!(reason == OperationRefusalReason::NotNow && message.contains("Choose where to extract to"), "{message}");
    let [(None, refused)] = &bench.told()[..] else { panic!("the gesture was made in no window of ours: {:?}", bench.told()) };
    assert_eq!((refused.len(), &refused[0].0, refused[0].1.operation), (1, &Some(inner), ArchiverOperation::Extract.id()));

    // Whoever waits for the same has nothing on the screen, and `refused` in second place.
    let (mut bench, _, several) = three(RequestOrigin::FileManager);
    let (_, pending) = bench.call(several);
    assert_eq!(pending.jobs().len(), 2);
    for awaited in pending.jobs() {
        assert!(awaited.begun_by_this_request && words(&pending).is_none());
        bench.end(awaited.job, completed());
    }
    assert_eq!((words(&pending), bench.told()), (Some(vec!["done", "refused", "done"]), vec![]));
}

/// 0044 section 6: there is one place that says what the default is. Whether a double-click means it or a
/// verb says so, the same file gets the same job, open or not.
#[test]
fn an_open_that_extracts_beside_does_what_extract_does_when_nothing_is_said() {
    let path = if cfg!(windows) { "C:\\in\\a.zip" } else { "/in/a.zip" };
    let origin = RequestOrigin::FileManager;
    for is_open in [false, true] {
        let work = |intent| {
            let mut bench = Bench::with_policy(OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractBeside });
            if is_open {
                bench.intent(Intent::OpenRequested { locations: vec![file(path)], origin: RequestOrigin::Recents, beside: None });
            }
            let work = started(&bench.intent(intent)).work.clone();
            assert_eq!((bench.view().documents().count(), work.document.is_some()), (usize::from(is_open), is_open));
            work
        };
        let subject = OperationSubject::Files(vec![path.into()]);
        let extracted = work(Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject, arguments: vec![], origin });
        assert!(matches!(&extracted.kind, JobWorkKind::Extract { entries: JobWorkEntries::All, .. }), "{extracted:?}");
        if !is_open {
            assert_eq!(work(Intent::OpenRequested { locations: vec![file(path)], origin, beside: None }), extracted);
        }
    }
}

/// The operation `extract` itself, which a file manager's verb asks for by name: `perform` refuses it.
#[test]
fn an_extraction_that_a_file_manager_asked_for_and_that_is_refused_reaches_the_person() {
    for (origin, is_told) in [(RequestOrigin::FileManager, true), (RequestOrigin::Automation, false)] {
        let mut bench = Bench::new();
        let document = bench.open("/a.zip");
        let none = ParamValue::Entries(JobWorkEntries::Selected(bench.view().selection(document, ENTRIES).unwrap()));
        let arguments = vec![(PARAM_ENTRIES, none)];
        let subject = OperationSubject::Document(document);
        bench.intent(Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject, arguments, origin });
        assert!(bench.refusal().1.contains("Nothing is selected"));
        assert_eq!(bench.told().len(), usize::from(is_told), "{origin:?}");
        assert!(bench.told().iter().all(|(beside, refused)| *beside == Some(document) && refused[0].0 == Some(file("/a.zip"))));
    }
}

/// Whatever the store says before the archiver is called.
#[test]
fn what_is_refused_for_want_of_an_archive_is_said_for_a_person() {
    let mut bench = Bench::new();
    let gone = bench.open("/a.zip");
    bench.intent(Intent::CloseRequested { documents: vec![gone] });
    for subject in [OperationSubject::Application, OperationSubject::Document(gone)] {
        let operation = ArchiverOperation::Extract.id();
        bench.intent(Intent::OperationRequested { operation, subject, arguments: vec![], origin: RequestOrigin::FileManager });
    }
    let told = bench.told();
    let reasons: Vec<_> = told.iter().map(|(_, refused)| refused[0].1.reason).collect();
    // The first is a mistake of whoever made the call, for which a plan has its own words.
    assert_eq!(reasons, [OperationRefusalReason::BadSubject, OperationRefusalReason::NotNow]);
    told.iter().for_each(|(_, refused)| assert_is_for_a_person(&refused[0].1));
}

// ---- whoever waits hears of each file (0029) ------------------------------------------------

/// Two scripts open the same file that is no archive. The second used to hear `Done` while the first's
/// listing still ran, and it then failed.
#[test]
fn two_callers_for_one_bad_file_both_hear_that_it_failed() {
    for by_open in [false, true] {
        let intent = |origin| match by_open {
            true => Intent::OpenRequested { locations: vec![file("/notes.txt")], origin, beside: None },
            false => requested(&["/notes.txt"], origin),
        };
        let mut bench = Bench::new();
        let (effects, first) = bench.call(intent(RequestOrigin::Automation));
        let job = started(&effects).id;
        let (effects, second) = bench.call(intent(RequestOrigin::Automation));
        assert!(!effects.iter().any(|effect| matches!(effect, Effect::StartJob(_))), "it is being read already");
        assert_eq!((words(&first), words(&second)), (None, None), "it is not done while it is being read");
        assert_eq!(second.jobs(), [AwaitedJob { job, begun_by_this_request: false }]);

        bench.end(job, ArchiveJobEnd::not_started(JobStartError::BuildMismatch { host: "a".into(), worker: "b".into() }));
        assert_eq!((words(&first), words(&second)), (Some(vec!["failed"]), Some(vec!["failed"])));
    }
}

/// One document, and one listing that both wait for.
#[test]
fn one_path_twice_in_one_call_is_answered_twice() {
    let mut bench = Bench::new();
    let (effects, pending) = bench.call(requested(&["/a.zip", "/a.zip"], RequestOrigin::Automation));
    let job = started(&effects).id;
    assert_eq!(pending.jobs(), [AwaitedJob { job, begun_by_this_request: true }]);
    bench.end(job, completed());
    let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
    let document = bench.view().document_at(&file("/a.zip")).unwrap();
    assert_eq!(items.iter().map(|item| item.document).collect::<Vec<_>>(), [OpenedDocument::Created(document), OpenedDocument::AlreadyOpen(document)]);
    assert_eq!(words(&pending), Some(vec!["done", "done"]));
}

/// 0007 D4.6. What the caller waits for is that the archive is listed, by whichever backend.
#[test]
fn an_item_whose_listing_is_done_again_by_another_backend_waits_for_that() {
    let mut bench = Bench::new();
    let (_, pending) = bench.call(requested(&["/a.zip", "/b.zip"], RequestOrigin::Automation));
    let [a, b] = pending.jobs()[..] else { panic!("{:?}", pending.jobs()) };
    let candidate = Some(BackendCandidate::Backend(BackendId("deadly".to_owned())));
    let died = ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new());
    let again = started(&bench.end(a.job, died)).id;
    assert_eq!(pending.jobs(), [AwaitedJob { job: again, begun_by_this_request: true }, b]);
    bench.end(b.job, completed());
    assert_eq!(words(&pending), None);
    bench.end(again, completed());
    assert_eq!(words(&pending), Some(vec!["done", "done"]));
}

/// 0027 item 2.
#[test]
fn an_item_whose_window_is_closed_meanwhile_was_cancelled() {
    let mut bench = Bench::new();
    let (_, pending) = bench.call(requested(&["/a.zip", "/b.zip"], RequestOrigin::Automation));
    let [a, b] = pending.jobs()[..] else { panic!("{:?}", pending.jobs()) };
    let closed = bench.view().document_at(&file("/a.zip")).unwrap();
    bench.intent(Intent::CloseRequested { documents: vec![closed] });
    bench.end(a.job, ArchiveJobEnd::reported(ArchiveJobOutcome::cancelled(Default::default(), vec![], vec![], found_nothing())));
    bench.end(b.job, completed());
    assert_eq!(words(&pending), Some(vec!["cancelled", "done"]));
}
