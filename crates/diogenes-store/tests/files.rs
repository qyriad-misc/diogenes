//! An operation that is done to something that is open or to files (0044): what is refused of a call as
//! a whole, what of one file, and what an action asks that was invoked on files. Through `update`, with
//! nothing running. That files come of it is `apps/archiver/core/tests/extract_files.rs`.

mod common;

use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use common::{Bench, extract_job, open};
use diogenes_job_proto::{JobEnd, JobOutcome};
use diogenes_store::job::JobId;
use diogenes_store::testing::{
    ACTION_EXTRACT_SELECTED, ACTION_OPEN, COLLECTION, DETAILS_SHOWN, OPERATION_EXTRACT, OPERATION_RENAME, PARAM_DESTINATION, PARAM_ENTRIES, PARAM_NAME,
    PARAM_OVERWRITE, PARAM_PASSWORD, RecordedApplicationCall, RecordedOperationThing, RecordingApplication, SYNTHETIC_APP, answer_callers, answer_of_nothing_more, refusals, remote,
};
use diogenes_store::{
    ActionContext, AppState, ChangeSet, CollectionArrangement, ComputedParamRequest, DocumentId, DocumentLocation, Intent, JobWork, JobWorkEntries, Message, NoticeAnswer, ObservableWriter,
    OpenedDocument, OperationCall, OperationCompletion, OperationItemCompletion, OperationItemOutcome, OperationItemStep, OperationOutcome, OperationRefusal, OperationRefusalReason,
    OperationSubject, ParamValue, PendingOutcome, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, StoreApplication, StoreDiagnostic, StoreInput, StoreNotice, StoreState,
    StoreUpdateScope, StoreView, update,
};
use diogenes_ui_model::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, CollectionId, DocumentKindId, Observable, ObservableDeclaration, ObservableId, ObservableScope, OperationDeclaration,
    OperationId, OperationTarget, ParamBinding, ParamBindingEntry, ParamDeclaration, ParamId, ParamType,
};

/// Whole on every platform.
fn whole(path: &str) -> PathBuf {
    if cfg!(windows) { format!("C:{path}").into() } else { path.into() }
}

fn files(paths: &[&str]) -> OperationSubject {
    OperationSubject::Files(paths.iter().map(|path| whole(path)).collect())
}

fn requested(operation: OperationId, subject: OperationSubject, arguments: Vec<(ParamId, ParamValue)>, origin: RequestOrigin) -> Intent {
    Intent::OperationRequested { operation, subject, arguments, origin }
}

// ---- an app -----------------------------------------------------------------------------------

const FILE_IN: OperationId = OperationId("file-in");
const PARAM_SHEETS: ParamId = ParamId("sheets");
const DOCUMENT: DocumentKindId = DocumentKindId("document");
const CLOSE_UP: OperationId = OperationId("close-up");
/// Of a document; false.
const TIDY: Observable<bool> = Observable::new(ObservableId("tidy"));
/// Asks for the folder and the password, and leaves the entries to the default, which is computed.
const EXTRACT_TO: ActionId = ActionId("extract-to");
/// Asks for nothing.
const EXTRACT: ActionId = ActionId("extract");
const EXTRACT_IF_TIDY: ActionId = ActionId("extract-if-tidy");
const EXTRACT_WITH_DETAILS: ActionId = ActionId("extract-with-details");

/// The synthetic app, with more that is done to files.
static DEFINITION: LazyLock<&'static AppDefinition> = LazyLock::new(|| {
    const fn extracts(id: ActionId, enabled: ActionAvailability, bindings: &'static [ParamBindingEntry]) -> ActionDeclaration {
        ActionDeclaration { effect: ActionEffect::Performs { operation: OPERATION_EXTRACT, bindings }, enabled, ..ActionDeclaration::new(id) }
    }
    let mut operations = SYNTHETIC_APP.operations.to_vec();
    operations.push(OperationDeclaration {
        target: OperationTarget::DocumentOrFiles(DOCUMENT),
        params: const { &[ParamDeclaration { value: ParamType::ExistingFiles { many: true }, ..ParamDeclaration::new(PARAM_SHEETS) }] },
        ..OperationDeclaration::new(FILE_IN)
    });
    operations.push(OperationDeclaration { target: OperationTarget::Document(DOCUMENT), ..OperationDeclaration::new(CLOSE_UP) });
    let mut actions = SYNTHETIC_APP.actions.to_vec();
    actions.extend([
        extracts(
            EXTRACT_TO,
            ActionAvailability::InADocument,
            &[
                ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask },
                ParamBindingEntry { param: PARAM_PASSWORD, binding: ParamBinding::Ask },
            ],
        ),
        extracts(EXTRACT, ActionAvailability::InADocument, &[]),
        extracts(EXTRACT_IF_TIDY, ActionAvailability::When(TIDY), &[]),
        extracts(EXTRACT_WITH_DETAILS, ActionAvailability::When(DETAILS_SHOWN), &[]),
    ]);
    let mut observables = SYNTHETIC_APP.observables.to_vec();
    observables.push(ObservableDeclaration::new(TIDY.id(), ObservableScope::OfADocument));
    Box::leak(Box::new(AppDefinition { operations: operations.leak(), actions: actions.leak(), observables: observables.leak(), ..SYNTHETIC_APP }))
});

/// What was asked of the app, in order: `compute_param` for a folder, or `perform` with one.
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    Folder(RecordedOperationThing),
    Extract(RecordedOperationThing, PathBuf),
}

/// Extracts everything, beside each thing it is given, as an archive manager does.
#[derive(Debug, Default)]
struct ExtractsBeside {
    asked: Mutex<Vec<Asked>>,
    /// Awaited for a file called "ended", instead of a job of its own.
    ended: Option<JobId>,
}

impl ExtractsBeside {
    fn note(&self, asked: Asked) {
        self.asked.lock().unwrap().push(asked);
    }
}

fn not_now(operation: OperationId, message: &str) -> OperationRefusal {
    OperationRefusal { operation, reason: OperationRefusalReason::NotNow, message: message.to_owned() }
}

fn place(about: &RecordedOperationThing, view: StoreView<'_>) -> PathBuf {
    match about {
        RecordedOperationThing::File(file) => file.clone(),
        RecordedOperationThing::Document(document) => match view.location(*document) {
            Some(DocumentLocation::File(file)) => file.clone(),
            other => panic!("{other:?}"),
        },
        RecordedOperationThing::Application => panic!("it is done to a document or to a file"),
    }
}

impl StoreApplication for ExtractsBeside {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        if call.operation == FILE_IN {
            // A form that it is not declared to answer in.
            let done = |_: &std::path::Path| OperationItemOutcome { document: OpenedDocument::NotOpen, step: OperationItemStep::Done };
            return call.for_each(PARAM_SHEETS, done).unwrap_or_else(OperationOutcome::Refused);
        }
        let about = RecordedOperationThing::from(call.about);
        let file = place(&about, scope.view());
        let folder = call.arguments.directory(PARAM_DESTINATION).expect("every parameter is there").to_owned();
        assert_eq!(call.arguments.entries_or_all(PARAM_ENTRIES), Ok(&JobWorkEntries::All));
        self.note(Asked::Extract(about, folder));
        match file.file_stem().and_then(|name| name.to_str()) {
            Some("refused") => OperationOutcome::Refused(not_now(call.operation, "Not this one.")),
            Some("at-once") => OperationOutcome::Completed,
            Some("ended") => OperationOutcome::AwaitsJob(self.ended.expect("the test names one")),
            _ => OperationOutcome::AwaitsJob(scope.start_job(JobWork { archive: DocumentLocation::File(file), ..extract_job(call.about.document(), call.origin.prompt_route()) })),
        }
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        if request.param == PARAM_ENTRIES {
            return Ok(ParamValue::Entries(JobWorkEntries::All));
        }
        let about = RecordedOperationThing::from(request.about);
        self.note(Asked::Folder(about.clone()));
        let folder = place(&about, view).parent().map(PathBuf::from).unwrap();
        if folder.ends_with("nowhere") {
            let reason = OperationRefusalReason::NoComputedValue { param: request.param };
            return Err(OperationRefusal { reason, ..not_now(request.operation, "There is no place beside it.") });
        }
        Ok(ParamValue::Directory(folder))
    }

    fn notice(&mut self, notice: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        answer_of_nothing_more(notice)
    }

    fn arrangement(&self, _: DocumentId, _: CollectionId, _: StoreView<'_>) -> CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        out.each_document(|out| out.set(TIDY, false));
    }
}

#[derive(Debug)]
struct App(AppState<ExtractsBeside>);

impl App {
    fn new() -> Self {
        Self(AppState { store: StoreState::new(&DEFINITION, common::PLATFORM, common::NONCE), application: ExtractsBeside::default() })
    }

    fn feed(&mut self, input: StoreInput) {
        update(&mut self.0, input, &mut ChangeSet::new(&DEFINITION));
        answer_callers(&mut self.0.store);
    }

    fn intent(&mut self, intent: Intent) {
        self.feed(StoreInput::Intent(intent));
    }

    /// Asks as one who waits.
    fn call(&mut self, intent: Intent) -> PendingOutcome {
        let (input, pending) = remote(intent);
        self.feed(input);
        pending
    }

    fn open(&mut self, path: &str) -> DocumentId {
        let path = whole(path);
        self.intent(open(path.to_str().unwrap(), RequestOrigin::Recents));
        self.view().document_at(&DocumentLocation::File(path)).unwrap()
    }

    fn end(&mut self, job: JobId) {
        let end = JobEnd::Reported(JobOutcome::Completed { committed: Default::default(), account: Default::default(), diagnostics: vec![] });
        self.feed(StoreInput::Message(Message::JobEnded { job, end }));
    }

    fn view(&self) -> StoreView<'_> {
        self.0.store.view()
    }

    fn asked(&self) -> Vec<Asked> {
        self.0.application.asked.lock().unwrap().clone()
    }

    fn extracted(&self) -> Vec<(RecordedOperationThing, PathBuf)> {
        self.asked().into_iter().filter_map(|asked| if let Asked::Extract(about, folder) = asked { Some((about, folder)) } else { None }).collect()
    }

    fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.0.store.diagnostics().cloned().collect()
    }

    fn question(&self) -> Option<(PromptId, PromptQuestion)> {
        let open: Vec<_> = self.view().prompts().map(|(prompt, question)| (prompt, question.clone())).collect();
        assert!(open.len() < 2, "it asks once: {open:?}");
        open.into_iter().next()
    }

    fn answer(&mut self, answer: PromptAnswer) {
        let (prompt, _) = self.question().expect("something is asked");
        self.intent(Intent::PromptAnswered { prompt, answer });
    }

    /// Everything in the synthetic app is destructive, for want of a word that says otherwise.
    fn answer_and_go_on(&mut self, answer: PromptAnswer) {
        self.answer(answer);
        let (_, question) = self.question().unwrap();
        assert!(matches!(question, PromptQuestion::Consequence { .. }), "{question:?}");
        self.answer(PromptAnswer::Proceed);
    }
}

#[track_caller]
fn items(pending: &PendingOutcome) -> Vec<OperationItemCompletion> {
    match pending.outcome() {
        Some(Ok(OperationCompletion::ForEach(items))) => items,
        other => panic!("an answer for each file was expected: {other:?}"),
    }
}

fn words(pending: &PendingOutcome) -> Vec<&'static str> {
    items(pending).iter().map(OperationItemCompletion::status_word).collect()
}

fn file(path: &str) -> RecordedOperationThing {
    RecordedOperationThing::File(whole(path))
}

// ---- each file by itself (0044 section 3) --------------------------------------------------------

/// One is open, one is named twice, one is not named in full, of one there is no place beside it, and one
/// the app refuses: each has its own answer, and none keeps the others from being done.
#[test]
fn each_file_is_done_by_itself_in_the_order_given() {
    let mut app = App::new();
    let a = app.open("/one/a.zip");
    let mut named = [whole("/one/a.zip"), whole("/two/b.zip"), "c.zip".into(), whole("/nowhere/d.zip"), whole("/one/refused.zip"), whole("/two/b.zip"), whole("/one/at-once.zip")].to_vec();
    let pending = app.call(requested(OPERATION_EXTRACT, OperationSubject::Files(named.clone()), vec![], RequestOrigin::Automation));

    let both = |thing: RecordedOperationThing, folder| [Asked::Folder(thing.clone()), Asked::Extract(thing, whole(folder))];
    let mut asked = both(RecordedOperationThing::Document(a), "/one").to_vec();
    asked.extend(both(file("/two/b.zip"), "/two"));
    asked.push(Asked::Folder(file("/nowhere/d.zip")));
    asked.extend(both(file("/one/refused.zip"), "/one"));
    asked.extend(both(file("/two/b.zip"), "/two"));
    asked.extend(both(file("/one/at-once.zip"), "/one"));
    assert_eq!(app.asked(), asked);
    assert_eq!(app.view().documents().collect::<Vec<_>>(), [a], "and nothing is opened");

    // A file that is named twice is two jobs.
    let jobs: Vec<_> = pending.jobs().iter().map(|awaited| (awaited.job, awaited.begun_by_this_request)).collect();
    let [(of_a, true), (of_b, true), (again, true)] = jobs[..] else { panic!("{jobs:?}") };
    [again, of_a].into_iter().for_each(|job| app.end(job));
    assert_eq!(pending.outcome(), None, "one still runs");
    app.end(of_b);
    assert_eq!(words(&pending), ["done", "done", "refused", "refused", "refused", "done", "done"]);
    let answered = items(&pending);
    assert_eq!(answered.iter().map(|item| item.document).collect::<Vec<_>>()[..2], [OpenedDocument::AlreadyOpen(a), OpenedDocument::NotOpen]);
    assert!(answered[1..].iter().all(|item| item.document == OpenedDocument::NotOpen));
    let asked_for: Vec<_> = named.drain(..).map(DocumentLocation::File).collect();
    assert_eq!(answered.iter().map(|item| item.asked_for.clone()).collect::<Vec<_>>(), asked_for, "as they were given");
    assert_eq!(answered[2].shortfall().unwrap(), "“c.zip” does not say from where it is meant. Give the whole path of the file.");
    assert_eq!([3, 4].map(|item: usize| answered[item].shortfall().unwrap()), ["There is no place beside it.", "Not this one."]);
}

/// A relative path is not looked up either: ours is not the folder that it is meant from.
#[test]
fn a_path_that_is_not_whole_is_refused_even_if_something_is_open_there() {
    let mut app = App::new();
    app.intent(open("c.zip", RequestOrigin::Recents));
    for path in ["c.zip", "./c.zip", "../c.zip", ""] {
        let pending = app.call(requested(OPERATION_EXTRACT, OperationSubject::Files(vec![path.into()]), vec![], RequestOrigin::Automation));
        let [item] = &items(&pending)[..] else { panic!("also for a list of one") };
        assert_eq!((item.status_word(), item.document), ("refused", OpenedDocument::NotOpen), "{path:?}");
        let Some(StoreDiagnostic::OperationRefused(refusal)) = app.diagnostics().pop() else { panic!() };
        assert_eq!((refusal.operation, refusal.reason), (OPERATION_EXTRACT, OperationRefusalReason::BadSubject));
    }
    assert_eq!(app.asked(), []);
}

/// The store asks the disk nothing, so another way to write the path of what is open is a file like
/// any other. It is passed on as it was written.
#[test]
fn a_path_that_leads_there_by_another_way_is_not_the_document() {
    let mut app = App::new();
    app.open("/one/a.zip");
    let pending = app.call(requested(OPERATION_EXTRACT, files(&["/two/../one/a.zip"]), vec![], RequestOrigin::Automation));
    assert_eq!(app.extracted(), [(file("/two/../one/a.zip"), whole("/two/../one"))]);
    app.end(pending.jobs()[0].job);
    assert_eq!((words(&pending), items(&pending)[0].document), (vec!["done"], OpenedDocument::NotOpen));
}

/// What was given holds for all, and is not worked out for any.
#[test]
fn a_folder_that_is_given_is_the_one_for_all() {
    let mut app = App::new();
    let given = vec![(PARAM_DESTINATION, ParamValue::Directory(whole("/out")))];
    app.intent(requested(OPERATION_EXTRACT, files(&["/one/a.zip", "/nowhere/b.zip"]), given, RequestOrigin::Automation));
    let out = whole("/out");
    assert_eq!(app.asked(), [Asked::Extract(file("/one/a.zip"), out.clone()), Asked::Extract(file("/nowhere/b.zip"), out)]);
}

/// The app names a job for one of them that is over already. That one is answered, and the answer waits
/// for the others alone.
#[test]
fn an_item_whose_job_has_ended_already_keeps_nobody_waiting() {
    let mut app = App::new();
    let first = app.call(requested(OPERATION_EXTRACT, files(&["/one/a.zip"]), vec![], RequestOrigin::Automation));
    let ended = first.jobs()[0].job;
    app.end(ended);
    app.0.application.ended = Some(ended);

    let pending = app.call(requested(OPERATION_EXTRACT, files(&["/one/ended.zip", "/one/b.zip"]), vec![], RequestOrigin::Automation));
    let [awaited] = pending.jobs()[..] else { panic!("{:?}", pending.jobs()) };
    assert_ne!(awaited.job, ended);
    app.end(awaited.job);
    assert_eq!(words(&pending), ["done", "done"]);

    // And if it is the only one, there is nothing to wait for.
    let pending = app.call(requested(OPERATION_EXTRACT, files(&["/one/ended.zip"]), vec![], RequestOrigin::Automation));
    assert_eq!((pending.jobs(), words(&pending)), (vec![], vec!["done"]));
}

/// Of each file it is not known what was done, which is that item's answer and a mistake of the app's.
#[test]
fn an_app_that_answers_in_another_form_loses_that_answer() {
    let mut app = App::new();
    let sheets = vec![(PARAM_SHEETS, ParamValue::Files(vec![whole("/x"), whole("/y")]))];
    let pending = app.call(requested(FILE_IN, files(&["/one/a.zip", "/one/b.zip"]), sheets, RequestOrigin::Automation));
    assert_eq!(words(&pending), ["refused", "refused"]);
    let said = app.diagnostics();
    let [StoreDiagnostic::AnswerOfAnotherForm { operation: FILE_IN, .. }, StoreDiagnostic::AnswerOfAnotherForm { .. }, StoreDiagnostic::OperationRefused(refusal), _] = &said[..] else {
        panic!("{said:?}")
    };
    assert_eq!(refusal.reason, OperationRefusalReason::AnswerLost);
}

/// A document that is named is one call, as it always was, with one answer.
#[test]
fn a_document_that_is_named_is_answered_as_one() {
    let mut app = App::new();
    let a = app.open("/one/a.zip");
    let pending = app.call(requested(OPERATION_EXTRACT, OperationSubject::Document(a), vec![], RequestOrigin::Automation));
    app.end(pending.jobs()[0].job);
    assert!(matches!(pending.outcome(), Some(Ok(OperationCompletion::JobEnded(_)))), "{pending:?}");
}

/// A gesture in a file manager is made in no window of ours, whatever is open, and is told once.
#[test]
fn whoever_asked_from_outside_is_told_of_each_file_that_was_refused_and_over_no_window() {
    let mut app = App::new();
    app.open("/one/refused.zip");
    let several = files(&["/one/refused.zip", "/one/a.zip", "/nowhere/b.zip"]);
    app.intent(requested(OPERATION_EXTRACT, several, vec![], RequestOrigin::FileManager));
    let [report] = refusals(&app.0.store) else { panic!("{:?}", refusals(&app.0.store)) };
    let about: Vec<_> = report.refused.iter().map(|thing| thing.about.clone().unwrap()).collect();
    assert_eq!((report.beside, about), (None, ["/one/refused.zip", "/nowhere/b.zip"].map(|path| DocumentLocation::File(whole(path))).to_vec()));
}

// ---- the call as a whole (0044 section 3.1) ------------------------------------------------------

#[test]
fn what_is_wrong_with_the_call_is_refused_before_anything_is_done() {
    use OperationRefusalReason::{BadArgument, BadSubject, NotNow};
    let two = || files(&["/one/a.zip", "/two/b.zip"]);
    let mut app = App::new();
    let a = app.open("/one/a.zip");
    let selected = ParamValue::Entries(JobWorkEntries::Selected(app.view().selection(a, COLLECTION).unwrap()));
    let name = (PARAM_NAME, ParamValue::Text("b".to_owned()));
    let flag = (PARAM_OVERWRITE, ParamValue::Flag(true));
    for (operation, subject, arguments, reason, said) in [
        // It is not done to files.
        (OPERATION_RENAME, two(), vec![name.clone()], BadSubject, "This is done to the app itself, and files were named."),
        (CLOSE_UP, two(), vec![], BadSubject, "This is done to something that is open, and files were named."),
        // There are none.
        (OPERATION_EXTRACT, files(&[]), vec![], BadSubject, "the list of them is empty"),
        (OPERATION_EXTRACT, OperationSubject::Application, vec![], BadSubject, "This is done to something that is open, or to files, and neither was named."),
        // A parameter is unknown, given twice, mistyped, given as nothing, or missing.
        (OPERATION_EXTRACT, two(), vec![name], BadArgument { param: PARAM_NAME }, "It has no parameter `name`."),
        (OPERATION_EXTRACT, two(), vec![flag.clone(), flag], BadArgument { param: PARAM_OVERWRITE }, "twice"),
        (OPERATION_EXTRACT, two(), vec![(PARAM_OVERWRITE, ParamValue::Number(1))], BadArgument { param: PARAM_OVERWRITE }, "takes Flag"),
        (OPERATION_EXTRACT, two(), vec![(PARAM_DESTINATION, ParamValue::NotGiven)], BadArgument { param: PARAM_DESTINATION }, "given as nothing"),
        (FILE_IN, two(), vec![], BadArgument { param: PARAM_SHEETS }, "Its parameter `sheets` is required and was not given."),
        // What is selected in a window is nothing in another archive, nor in that one if it is named as a file.
        (
            OPERATION_EXTRACT,
            two(),
            vec![(PARAM_ENTRIES, selected)],
            BadArgument { param: PARAM_ENTRIES },
            "These are from an archive that is open. Name that archive, or describe the files.",
        ),
        // As it was.
        (CLOSE_UP, OperationSubject::Application, vec![], NotNow, "Open it first."),
    ] {
        let pending = app.call(requested(operation, subject.clone(), arguments, RequestOrigin::Automation));
        let Some(Err(refusal)) = pending.outcome() else { panic!("{operation:?}, {subject:?}: {pending:?}") };
        assert_eq!((refusal.operation, refusal.reason), (operation, reason), "{refusal}");
        assert!(refusal.message.contains(said), "{refusal}");
        assert_eq!((app.asked(), app.view().jobs().count()), (vec![], 0), "nothing was done to the first of them either");
    }
}

/// An app that is being ended begins nothing.
#[test]
fn nothing_is_done_to_files_while_the_app_is_quitting() {
    let mut app = App::new();
    app.intent(Intent::QuitRequested { attendance: diogenes_store::RequestAttendance::Attended });
    let pending = app.call(requested(OPERATION_EXTRACT, files(&["/one/a.zip"]), vec![], RequestOrigin::Automation));
    assert!(matches!(pending.outcome(), Some(Err(OperationRefusal { reason: OperationRefusalReason::NotNow, .. }))), "{pending:?}");
    assert_eq!(app.asked(), []);
}

/// In which window something was asked of the application is for the store to know.
#[test]
fn an_operation_on_the_application_is_about_that_whoever_names_a_document() {
    let mut bench = Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    bench.intent(requested(OPERATION_RENAME, OperationSubject::Document(document), vec![(PARAM_NAME, ParamValue::Text("b".to_owned()))], RequestOrigin::Automation));
    let Some(RecordedApplicationCall::Perform { about, .. }) = bench.state.application.calls.to_vec().pop() else { panic!() };
    assert_eq!(about, RecordedOperationThing::Application);
}

// ---- an action on files (0044 section 4) -----------------------------------------------------------

fn invoked(action: ActionId, window: Option<DocumentId>, paths: &[&str]) -> Intent {
    Intent::ActionInvoked { action, context: ActionContext { document: window, locations: paths.iter().map(|path| whole(path)).collect() } }
}

fn gathered(folder: &str) -> PromptAnswer {
    PromptAnswer::Gathered(vec![(PARAM_DESTINATION, ParamValue::Directory(whole(folder))), (PARAM_PASSWORD, ParamValue::NotGiven)])
}

/// Of two files, begun with the folder of the first. The answer holds for both, and what is not asked for
/// is worked out for each.
#[test]
fn an_action_asks_once_however_many_files_it_is_done_to() {
    let mut app = App::new();
    app.intent(invoked(EXTRACT_TO, None, &["/one/a.zip", "/two/b.zip"]));
    let (_, question) = app.question().unwrap();
    let initial = vec![(PARAM_DESTINATION, ParamValue::Directory(whole("/one")))];
    assert_eq!(question, PromptQuestion::Gather { action: EXTRACT_TO, asking: vec![PARAM_DESTINATION, PARAM_PASSWORD], initial });
    assert_eq!(app.asked(), [Asked::Folder(file("/one/a.zip"))]);

    app.answer_and_go_on(gathered("/out"));
    assert_eq!(app.extracted(), [(file("/one/a.zip"), whole("/out")), (file("/two/b.zip"), whole("/out"))]);
    assert_eq!((app.question(), app.diagnostics(), app.view().documents().count()), (None, vec![], 0));
    assert_eq!(app.view().jobs().count(), 2);
}

/// Nor is a folder worked out from a path that is not whole. The person is asked all the same, and told.
#[test]
fn a_question_begins_with_the_folder_of_the_first_file_that_is_named_in_full() {
    for (second, initial) in [(whole("/two/b.zip"), vec![(PARAM_DESTINATION, ParamValue::Directory(whole("/two")))]), ("b.zip".into(), vec![])] {
        let mut app = App::new();
        let context = ActionContext { document: None, locations: vec!["sub/a.zip".into(), second] };
        app.intent(Intent::ActionInvoked { action: EXTRACT_TO, context });
        let Some((_, PromptQuestion::Gather { initial: begins_with, .. })) = app.question() else { panic!("{:?}", app.question()) };
        assert_eq!(begins_with, initial);
        app.answer_and_go_on(gathered("/out"));
        let refused = &refusals(&app.0.store)[0].refused;
        assert_eq!((refused.len(), app.extracted().len()), (2 - initial.len(), initial.len()));
        assert!(refused.iter().all(|thing| thing.refusal.reason == OperationRefusalReason::BadSubject));
    }
}

#[test]
fn a_question_that_is_dismissed_is_dismissed_for_every_file() {
    let mut app = App::new();
    app.intent(invoked(EXTRACT_TO, None, &["/one/a.zip", "/two/b.zip"]));
    app.answer(PromptAnswer::Dismissed);
    assert_eq!((app.question(), app.extracted(), app.view().jobs().count()), (None, vec![], 0));
}

/// Where nothing is asked, each has the folder that it is in, and is refused for itself.
#[test]
fn what_an_action_does_not_ask_is_worked_out_for_each_file() {
    let mut app = App::new();
    let b = app.open("/two/b.zip");
    app.intent(invoked(EXTRACT, None, &["/one/a.zip", "/nowhere/c.zip", "/two/b.zip"]));
    app.answer(PromptAnswer::Proceed);
    assert_eq!(app.extracted(), [(file("/one/a.zip"), whole("/one")), (RecordedOperationThing::Document(b), whole("/two"))]);
    let [report] = refusals(&app.0.store) else { panic!("{:?}", refusals(&app.0.store)) };
    assert_eq!((report.beside, report.refused.len(), &report.refused[0].about), (None, 1, &Some(DocumentLocation::File(whole("/nowhere/c.zip")))));
}

/// The document only says in which window it was, and that may have closed.
#[test]
fn files_come_before_the_document_in_whose_window_they_were_given() {
    let mut app = App::new();
    let window = app.open("/one/window.zip");
    app.intent(invoked(EXTRACT_TO, Some(window), &["/two/refused.zip"]));
    let (prompt, _) = app.question().unwrap();
    assert_eq!(app.view().prompt_document(prompt), Some(window));
    app.answer_and_go_on(gathered("/out"));
    assert_eq!(app.extracted(), [(file("/two/refused.zip"), whole("/out"))]);
    assert_eq!(refusals(&app.0.store)[0].beside, Some(window));

    app.intent(Intent::CloseRequested { documents: vec![window] });
    app.intent(invoked(EXTRACT_TO, Some(window), &["/two/b.zip"]));
    let (prompt, _) = app.question().unwrap();
    assert_eq!(app.view().prompt_document(prompt), None, "a question of a window that is gone would never be put");
    app.answer_and_go_on(gathered("/out"));
    assert_eq!(app.extracted().last(), Some(&(file("/two/b.zip"), whole("/out"))));
}

/// Of files that nobody has looked at no observable of a document says anything, and what is wrong with
/// one is that one's. What is about a selection needs one.
#[test]
fn an_action_can_be_done_to_files_unless_it_is_about_a_selection() {
    let mut app = App::new();
    let document = app.open("/one/a.zip");
    let can_be = |app: &App| [EXTRACT_TO, EXTRACT_IF_TIDY, EXTRACT_WITH_DETAILS, ACTION_EXTRACT_SELECTED, ACTION_OPEN, ActionId("unknown")].map(|action| app.view().is_available_for_files(action));
    assert_eq!(can_be(&app), [true, true, true, false, false, false]);
    assert!(!app.view().is_available(EXTRACT_IF_TIDY, Some(document)) && !app.view().is_available(EXTRACT_TO, None), "in a window it is as it was");
    app.intent(Intent::ActionInvoked { action: diogenes_store::testing::ACTION_SHOW_DETAILS, context: ActionContext::default() });
    assert_eq!(can_be(&app), [true, true, false, false, false, false]);

    // Even from a window in which something is open: that is not what it was invoked on.
    app.intent(invoked(ACTION_EXTRACT_SELECTED, Some(document), &["/two/b.zip"]));
    assert_eq!((app.question(), app.diagnostics()), (None, vec![StoreDiagnostic::ActionNotEnabled { action: ACTION_EXTRACT_SELECTED }]));
}

/// 0044 section 4.5.
#[test]
fn files_for_an_operation_that_is_not_done_to_files_stay_unused() {
    let mut app = App::new();
    app.intent(invoked(ACTION_OPEN, None, &["/one/a.zip"]));
    assert_eq!(app.diagnostics(), [StoreDiagnostic::LocationsNotUsed { action: ACTION_OPEN, count: 1 }]);
    assert!(matches!(app.question(), Some((_, PromptQuestion::Gather { action: ACTION_OPEN, .. }))));
}
