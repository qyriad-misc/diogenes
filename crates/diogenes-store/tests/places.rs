//! One file by two paths (0066), a job that is held to its document's place (0068), and what waits until a place is
//! known. Through `update`, with what the disk says given by hand.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use common::{extract_job, file, open};
use diogenes_store::job::JobId;
use diogenes_store::testing::{
    ACTION_OPEN, OPERATION_EXTRACT, OPERATION_OPEN, PARAM_DESTINATION, PARAM_FILE, SYNTHETIC_APP, answer_callers, answer_of_nothing_more, platform_requests, refusals,
    remote, whole_path,
};
use diogenes_store::{
    ActionContext, AppState, ChangeSet, CollectionArrangement, ComputedParamRequest, DocumentFileEvent, DocumentId, DocumentLocation, DocumentPlace, DocumentPlaceKnown, Effect, Intent,
    JobWork, JobWorkEntries, Message, NoticeAnswer, ObservableWriter, OpenedDocument, OperationCall, OperationCompletion, OperationItemOutcome, OperationItemStep, OperationOutcome,
    OperationRefusal, OperationSubject, OperationThing, ParamValue, PendingOutcome, PlaceNotFound, PlaceSearchId, PromptAnswer, RequestAttendance, RequestOrigin, StoreApplication,
    StoreDiagnostic, StoreInput, StoreNotice, StorePlatformRequest, StoreState, StoreUpdateScope, StoreView, update,
};
use diogenes_ui_model::{
    AppDefinition, CollectionId, OperationAnswers, OperationDeclaration, OperationId, OperationJobDoubts, OperationJobServes, OperationRuns, OperationTarget, ParamDeclaration, ParamType, PhraseKey,
};

// ---- an app -----------------------------------------------------------------------------------

/// Done to a document, at once.
const LOOK_AT: OperationId = OperationId("look-at");

/// The synthetic app, whose Open answers for each file as an archive manager's does.
static DEFINITION: LazyLock<&'static AppDefinition> = LazyLock::new(|| {
    let mut operations: Vec<_> = SYNTHETIC_APP.operations.iter().filter(|operation| operation.id != OPERATION_OPEN).cloned().collect();
    operations.push(OperationDeclaration {
        params: const { &[ParamDeclaration { value: ParamType::ExistingFiles { many: true }, ..ParamDeclaration::new(PARAM_FILE) }] },
        answers: OperationAnswers::ForEach { param: PARAM_FILE },
        runs: OperationRuns::AsJob { activity: PhraseKey("opening"), act: PhraseKey("open"), serves: OperationJobServes::TheDocument, doubts: OperationJobDoubts::Never },
        ..OperationDeclaration::new(OPERATION_OPEN)
    });
    operations.push(OperationDeclaration { target: OperationTarget::Document(diogenes_ui_model::DocumentKindId("document")), ..OperationDeclaration::new(LOOK_AT) });
    Box::leak(Box::new(AppDefinition { operations: operations.leak(), ..SYNTHETIC_APP }))
});

/// Opens what it is told to, and extracts beside the path that was named, as an archive manager does.
#[derive(Debug, Default)]
struct Archiver {
    /// Each operation on something, and by which other path it was named.
    done: Vec<(Option<DocumentId>, Option<PathBuf>)>,
    /// When it looks at something.
    also_opens: Vec<DocumentLocation>,
}

fn named(about: OperationThing<'_>, view: StoreView<'_>) -> DocumentLocation {
    match about {
        OperationThing::File(file) | OperationThing::Document { named: Some(file), .. } => DocumentLocation::File(file.to_owned()),
        OperationThing::Document { document, named: None } => view.location(document).expect("it is open").clone(),
        OperationThing::Application => panic!("it is done to something"),
    }
}

impl StoreApplication for Archiver {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        match call.operation {
            OPERATION_OPEN => {
                let each = |file: &Path| {
                    let resolution = scope.open_document(DocumentLocation::File(file.to_owned()), call.origin, None);
                    OperationItemOutcome { document: resolution.document, step: OperationItemStep::Done }
                };
                call.for_each(PARAM_FILE, each).unwrap_or_else(OperationOutcome::Refused)
            }
            OPERATION_EXTRACT => {
                let by = if let OperationThing::Document { named, .. } = call.about { named.map(Path::to_owned) } else { None };
                self.done.push((call.about.document(), by));
                let archive = named(call.about, scope.view());
                OperationOutcome::AwaitsJob(scope.start_job(JobWork { archive, ..extract_job(call.about.document(), call.origin.prompt_route()) }))
            }
            _ => {
                self.done.push((call.about.document(), None));
                for location in std::mem::take(&mut self.also_opens) {
                    scope.open_document(location, call.origin, None);
                }
                OperationOutcome::Completed
            }
        }
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        if request.param != PARAM_DESTINATION {
            return Ok(ParamValue::Entries(JobWorkEntries::All));
        }
        let location = named(request.about, view);
        Ok(ParamValue::Directory(location.folder_beside(None).expect("a file has one").to_owned()))
    }

    fn notice(&mut self, notice: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        answer_of_nothing_more(notice)
    }

    fn arrangement(&self, _: DocumentId, _: CollectionId, _: StoreView<'_>) -> CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        out.each_document(|_| {});
    }
}

// ---- a disk that says something only when it is told to ------------------------------------------

type Place = Result<DocumentPlace, PlaceNotFound>;

#[derive(Debug)]
struct Desk {
    state: AppState<Archiver>,
    /// Where the paths lead that do not lead to themselves.
    disk: BTreeMap<PathBuf, Place>,
    /// Not answered yet.
    searches: Vec<(PlaceSearchId, Vec<PathBuf>)>,
    jobs: Vec<(JobId, JobWork)>,
}

fn place(path: &str) -> DocumentPlace {
    DocumentPlace::as_resolved_by_the_system(whole_path(path))
}

impl Desk {
    fn new() -> Self {
        let state = AppState { store: StoreState::new(&DEFINITION, common::PLATFORM, common::NONCE), application: Archiver::default() };
        Self { state, disk: BTreeMap::new(), searches: Vec::new(), jobs: Vec::new() }
    }

    /// `path` leads there from now on.
    fn leads(&mut self, path: &str, to: &str) {
        self.disk.insert(whole_path(path), Ok(place(to)));
    }

    fn says_of(&mut self, path: &str, not_found: PlaceNotFound) {
        self.disk.insert(whole_path(path), Err(not_found));
    }

    fn feed(&mut self, input: StoreInput) {
        for effect in update(&mut self.state, input, &mut ChangeSet::new(&DEFINITION)) {
            match effect {
                Effect::FindPlaces { search, files, patience } => {
                    assert_eq!(patience, Duration::from_secs(1));
                    self.searches.push((search, files));
                }
                Effect::StartJob(request) => self.jobs.push((request.id, request.work)),
                _ => {}
            }
        }
        answer_callers(&mut self.state.store);
    }

    fn intent(&mut self, intent: Intent) {
        self.feed(StoreInput::Intent(intent));
    }

    fn call(&mut self, intent: Intent) -> PendingOutcome {
        let (input, pending) = remote(intent);
        self.feed(input);
        pending
    }

    /// Asks, and nothing is said yet.
    fn opens(&mut self, paths: &[&str]) {
        self.intent(opens(paths));
    }

    /// The disk says where the first of what was asked for is.
    fn answer_one(&mut self) {
        let (search, files) = self.searches.remove(0);
        self.answer_with(search, &files);
    }

    fn answer_last(&mut self) {
        let (search, files) = self.searches.pop().expect("something was asked");
        self.answer_with(search, &files);
    }

    fn answer_with(&mut self, search: PlaceSearchId, files: &[PathBuf]) {
        let places = files.iter().map(|file| self.disk.get(file).cloned().unwrap_or_else(|| Ok(DocumentPlace::as_resolved_by_the_system(file.clone())))).collect();
        self.feed(StoreInput::Message(Message::PlacesFound { search, places }));
    }

    fn answer_all(&mut self) {
        while !self.searches.is_empty() {
            self.answer_one();
        }
    }

    /// Asks, and the disk says all there is to say.
    fn open(&mut self, paths: &[&str]) {
        self.opens(paths);
        self.answer_all();
    }

    fn view(&self) -> StoreView<'_> {
        self.state.store.view()
    }

    fn documents(&self) -> Vec<DocumentId> {
        self.view().documents().collect()
    }

    /// What was said of each request that waited.
    fn served(&self) -> Vec<Vec<(DocumentLocation, OpenedDocument)>> {
        let served = platform_requests(&self.state.store).iter().filter_map(|request| if let StorePlatformRequest::OpenServed { items } = request { Some(items.clone()) } else { None });
        served.collect()
    }

    fn brought_forward(&self) -> usize {
        platform_requests(&self.state.store).iter().filter(|request| matches!(request, StorePlatformRequest::BringForward { .. })).count()
    }

    fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.state.store.diagnostics().cloned().collect()
    }

    fn extracted(&self) -> Vec<(Option<DocumentId>, DocumentLocation)> {
        self.jobs.iter().map(|(_, work)| (work.document, work.archive.clone())).collect()
    }
}

fn opens(paths: &[&str]) -> Intent {
    Intent::OpenRequested { locations: paths.iter().map(|path| file(path)).collect(), origin: RequestOrigin::FileManager, beside: None }
}

fn extract(subject: OperationSubject) -> Intent {
    Intent::OperationRequested { operation: OPERATION_EXTRACT, subject, arguments: vec![], origin: RequestOrigin::FileManager }
}

fn files(paths: &[&str]) -> OperationSubject {
    OperationSubject::Files(paths.iter().map(|path| whole_path(path)).collect())
}

fn already(document: DocumentId, path: &str) -> Vec<(DocumentLocation, OpenedDocument)> {
    vec![(file(path), OpenedDocument::AlreadyOpen(document))]
}

// ---- the rule (0066 section 1) --------------------------------------------------------------------

/// A symbolic link, another way round, other capitals: whatever the system makes one place of.
#[test]
fn whatever_leads_to_one_place_is_one_document() {
    let mut desk = Desk::new();
    desk.open(&["/share/set.zip"]);
    let [set] = desk.documents()[..] else { panic!() };
    for path in ["/downloads/link.zip", "/share/sub/../set.zip", "/share/SET.zip", "/share/set.zip"] {
        desk.leads(path, "/share/set.zip");
        desk.open(&[path]);
        assert_eq!(desk.documents(), [set], "{path}");
        assert_eq!(desk.served().last(), Some(&already(set, path)));
    }
    assert_eq!(desk.brought_forward(), 4, "each time its window comes forward");
    assert_eq!(desk.view().location(set), Some(&file("/share/set.zip")), "and it is called as it was");
    assert_eq!(desk.view().place(set), Some(&DocumentPlaceKnown::Found(place("/share/set.zip"))));
    assert_eq!(desk.view().document_at(&file("/downloads/link.zip")), None, "which is another question");
    assert_eq!(desk.diagnostics(), []);
}

#[test]
fn a_document_that_was_opened_by_a_link_is_found_by_the_file_and_by_another_link() {
    let mut desk = Desk::new();
    desk.leads("/a-link.zip", "/set.zip");
    desk.leads("/another.zip", "/set.zip");
    desk.open(&["/a-link.zip"]);
    let document = desk.documents()[0];
    desk.open(&["/set.zip"]);
    desk.open(&["/another.zip"]);
    assert_eq!(desk.documents(), [document]);
}

/// The place is the same, whatever file is there now.
#[test]
fn a_file_that_was_replaced_is_the_same_document() {
    let mut desk = Desk::new();
    desk.leads("/latest.zip", "/set.zip");
    desk.open(&["/latest.zip"]);
    // Somebody saves over it, and the platform says so: nothing is asked again (section 3, item 7).
    let document = desk.documents()[0];
    desk.feed(StoreInput::Message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }));
    assert!(desk.searches.is_empty());
    desk.open(&["/latest.zip"]);
    desk.open(&["/set.zip"]);
    assert_eq!(desk.documents(), [document]);
}

/// Until 0066 this showed yesterday's archive.
#[test]
fn a_link_that_leads_elsewhere_now_is_another_document() {
    let mut desk = Desk::new();
    desk.leads("/latest.zip", "/monday.zip");
    desk.open(&["/latest.zip"]);
    let monday = desk.documents()[0];
    desk.leads("/latest.zip", "/tuesday.zip");
    desk.open(&["/latest.zip"]);
    let [_, tuesday] = desk.documents()[..] else { panic!("{:?}", desk.documents()) };
    assert_eq!(desk.served(), [vec![(file("/latest.zip"), OpenedDocument::Created(tuesday))]]);

    // Both have the one path, and each is found by its place.
    desk.open(&["/latest.zip"]);
    assert_eq!(desk.served().last(), Some(&already(tuesday, "/latest.zip")));
    desk.open(&["/monday.zip"]);
    assert_eq!(desk.served().last(), Some(&already(monday, "/monday.zip")));
    // And when one of them closes, the other stays where it is.
    desk.intent(Intent::CloseRequested { documents: vec![tuesday] });
    desk.open(&["/tuesday.zip"]);
    assert_eq!(desk.documents().len(), 2);
}

/// On purpose: an edit replaces one of the two names.
#[test]
fn a_hard_link_is_another_document() {
    let mut desk = Desk::new();
    desk.open(&["/set.zip"]);
    desk.open(&["/twin.zip"]);
    assert_eq!(desk.documents().len(), 2);
}

#[test]
fn where_the_system_does_not_say_equal_paths_are_one_and_others_two() {
    for (not_found, is_said) in [(PlaceNotFound::NoAnswerInTime, true), (PlaceNotFound::Refused("not for you".to_owned()), true), (PlaceNotFound::NothingThere, false)] {
        // Of what is open, and then of what is asked for.
        let mut desk = Desk::new();
        desk.says_of("/nas/set.zip", not_found.clone());
        desk.open(&["/nas/set.zip"]);
        let document = desk.documents()[0];
        assert_eq!(desk.view().place(document), Some(&DocumentPlaceKnown::NotFound(not_found.clone())));
        desk.open(&["/nas/set.zip"]);
        assert_eq!(desk.documents(), [document]);
        desk.leads("/link.zip", "/nas/set.zip");
        desk.open(&["/link.zip"]);
        assert_eq!(desk.documents().len(), 2, "a second window is the worst that comes of it");

        // The disk is well again. Its document is asked about no more, and is found by its path.
        desk.disk.clear();
        desk.open(&["/nas/set.zip"]);
        assert_eq!((desk.documents().len(), desk.served().last().unwrap()[0].1), (2, OpenedDocument::AlreadyOpen(document)));

        let said = desk.diagnostics();
        let expected = StoreDiagnostic::PlaceNotFound { file: whole_path("/nas/set.zip"), because: not_found };
        assert_eq!(said, vec![expected; if is_said { 2 } else { 0 }], "whoever opens what is not there says so");
        for said in said {
            let words = said.to_string();
            for part in ["set.zip", "second window", "cannot be held to its place"] {
                assert!(words.contains(part), "{part:?} is missing from: {words}");
            }
        }
    }
}

#[test]
fn of_what_was_not_found_now_the_path_decides_though_the_document_s_place_is_known() {
    let mut desk = Desk::new();
    desk.open(&["/set.zip"]);
    desk.says_of("/set.zip", PlaceNotFound::NoAnswerInTime);
    desk.open(&["/set.zip"]);
    assert_eq!(desk.documents().len(), 1);
}

#[test]
fn two_files_of_one_request_that_are_one_place_are_one_document() {
    let mut desk = Desk::new();
    desk.leads("/link.zip", "/set.zip");
    desk.opens(&["/link.zip", "/set.zip", "/other.zip", "/link.zip"]);
    assert_eq!((desk.documents(), desk.searches.len()), (vec![], 1), "nothing is open, and there is something to compare all the same");
    assert_eq!(desk.searches[0].1, ["/link.zip", "/set.zip", "/other.zip"].map(whole_path), "each once");
    desk.answer_all();
    let [set, other] = desk.documents()[..] else { panic!("{:?}", desk.documents()) };
    let items = [
        (file("/link.zip"), OpenedDocument::Created(set)),
        (file("/set.zip"), OpenedDocument::AlreadyOpen(set)),
        (file("/other.zip"), OpenedDocument::Created(other)),
        (file("/link.zip"), OpenedDocument::AlreadyOpen(set)),
    ];
    assert_eq!(desk.served(), [items.to_vec()]);
    assert!(desk.searches.is_empty(), "what the request found out is not asked for once more");
    assert_eq!(desk.view().place(other), Some(&DocumentPlaceKnown::Found(place("/other.zip"))));
}

/// Two that are open are never merged, and the oldest answers for both.
#[test]
fn if_several_fit_the_oldest_answers() {
    let mut desk = Desk::new();
    desk.open(&["/a.zip", "/b.zip", "/c.zip"]);
    let [a, b, c] = desk.documents()[..] else { panic!() };
    desk.feed(StoreInput::Message(Message::DocumentFile { document: c, event: DocumentFileEvent::MovedTo(whole_path("/a.zip")) }));
    desk.feed(StoreInput::Message(Message::DocumentFile { document: b, event: DocumentFileEvent::MovedTo(whole_path("/a.zip")) }));
    desk.answer_all();
    assert_eq!(desk.documents(), [a, b, c]);
    for next in [a, b, c] {
        desk.open(&["/a.zip"]);
        assert_eq!(desk.served().last(), Some(&already(next, "/a.zip")));
        desk.intent(Intent::CloseRequested { documents: vec![next] });
    }
}

// ---- who waits, and for what (0066 section 3) ------------------------------------------------------

#[test]
fn a_first_open_does_not_wait() {
    let mut desk = Desk::new();
    let pending = desk.call(open("/set.zip", RequestOrigin::Automation));
    assert_eq!((desk.documents().len(), desk.view().is_a_request_waiting()), (1, false));
    assert!(matches!(pending.outcome(), Some(Ok(OperationCompletion::ForEach(_)))));
    assert_eq!(desk.view().place(desk.documents()[0]), Some(&DocumentPlaceKnown::BeingAskedFor));
    assert_eq!(desk.searches.len(), 1, "and is asked for afterwards");
    desk.answer_all();
    assert_eq!(desk.view().place(desk.documents()[0]), Some(&DocumentPlaceKnown::Found(place("/set.zip"))));
    assert_eq!(desk.served(), [] as [Vec<_>; 0], "nobody waited");

    // What an earlier request has found out is not taken for what is true now.
    desk.open(&["/latest.zip"]);
    desk.intent(Intent::CloseRequested { documents: desk.documents() });
    desk.leads("/latest.zip", "/tuesday.zip");
    desk.open(&["/latest.zip"]);
    assert_eq!(desk.view().place(desk.documents()[0]), Some(&DocumentPlaceKnown::Found(place("/tuesday.zip"))));
}

/// Before the first has been found, the second waits for it as well.
#[test]
fn two_quick_requests_for_one_file_make_one_window() {
    let mut desk = Desk::new();
    desk.leads("/link.zip", "/set.zip");
    desk.opens(&["/set.zip"]);
    desk.opens(&["/link.zip"]);
    let set = desk.documents()[0];
    // The place of the second is there first.
    desk.answer_last();
    assert!(desk.view().is_a_request_waiting());
    desk.answer_all();
    assert_eq!((desk.documents(), desk.served(), desk.view().is_a_request_waiting()), (vec![set], vec![already(set, "/link.zip")], false));

    // The same with the two that wait side by side.
    desk.opens(&["/x.zip"]);
    desk.leads("/y.zip", "/x.zip");
    desk.opens(&["/y.zip"]);
    desk.answer_last();
    desk.answer_all();
    assert_eq!(desk.documents().len(), 2);
    assert_eq!(desk.served().last().unwrap()[0], (file("/x.zip"), OpenedDocument::AlreadyOpen(desk.documents()[1])));
}

#[test]
fn a_stuck_request_does_not_hold_up_the_next() {
    let mut desk = Desk::new();
    desk.open(&["/set.zip"]);
    desk.opens(&["/nas/dead.zip"]);
    desk.opens(&["/b.zip"]);
    desk.answer_last();
    assert_eq!(desk.documents().len(), 2, "the second is there");
    assert!(desk.view().is_a_request_waiting());
    desk.says_of("/nas/dead.zip", PlaceNotFound::NoAnswerInTime);
    desk.answer_all();
    assert_eq!(desk.documents().len(), 3);
}

#[test]
fn a_request_that_waited_keeps_who_asked_and_where() {
    let mut desk = Desk::new();
    desk.open(&["/set.zip"]);
    let set = desk.documents()[0];
    let locations = vec![file("/b.zip")];
    let pending = desk.call(Intent::OpenRequested { locations, origin: RequestOrigin::Automation, beside: Some(set) });
    assert_eq!((pending.outcome(), pending.jobs().len()), (None, 0), "nobody is told of anything before it is done");
    // Something else happens meanwhile.
    desk.intent(Intent::ActionInvoked { action: ACTION_OPEN, context: ActionContext::default() });
    desk.answer_all();
    let b = desk.documents()[1];
    let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
    assert_eq!((items[0].document, items[0].status_word()), (OpenedDocument::Created(b), "done"));
    assert_eq!(desk.view().opening(b).unwrap().asked_beside, Some(set));

    // And a person hears of a refusal over the window that they asked in, though the disk had the last word.
    desk.intent(Intent::OpenRequested { locations: vec![file("/c.zip"), file("bare.zip")], origin: RequestOrigin::DragAndDrop, beside: Some(b) });
    assert_eq!(refusals(&desk.state.store), []);
    desk.answer_all();
    let [report] = refusals(&desk.state.store) else { panic!() };
    assert_eq!((report.beside, report.refused.len(), report.refused[0].about.clone()), (Some(b), 1, Some(file("bare.zip"))));
}

#[test]
fn a_relative_path_is_refused_before_anything_is_asked() {
    let mut desk = Desk::new();
    for origin in [RequestOrigin::Automation, RequestOrigin::FileManager] {
        let pending = desk.call(open("set.zip", origin));
        let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
        assert_eq!((items[0].document, items[0].status_word()), (OpenedDocument::NotOpen, "refused"));
        assert!(items[0].shortfall().unwrap().ends_with("Give the whole path of the file."));
    }
    assert!(desk.searches.is_empty() && desk.documents().is_empty());
    // The others of the request are done.
    desk.opens(&["set.zip", "/a.zip", "/b.zip"]);
    assert_eq!(desk.searches[0].1, ["/a.zip", "/b.zip"].map(whole_path));
    desk.answer_all();
    assert_eq!((desk.documents().len(), desk.served()[0][0].1), (2, OpenedDocument::NotOpen));
}

/// The same for the app's own Open, whose files are given as a parameter: to a script and to whoever chose them.
#[test]
fn an_operation_that_opens_files_waits_as_an_open_does() {
    let mut desk = Desk::new();
    desk.leads("/link.zip", "/set.zip");
    let open = |paths: &[&str]| Intent::OperationRequested {
        operation: OPERATION_OPEN,
        subject: OperationSubject::Application,
        arguments: vec![(PARAM_FILE, ParamValue::Files(paths.iter().map(|path| whole_path(path)).collect()))],
        origin: RequestOrigin::Automation,
    };
    let first = desk.call(open(&["/set.zip"]));
    assert!(first.outcome().is_some(), "nothing is open");
    let second = desk.call(open(&["/link.zip"]));
    assert_eq!(second.outcome(), None);
    desk.answer_all();
    let set = desk.documents()[0];
    let Some(Ok(OperationCompletion::ForEach(items))) = second.outcome() else { panic!("{second:?}") };
    assert_eq!((desk.documents().len(), items[0].document), (1, OpenedDocument::AlreadyOpen(set)));

    // In the window, where the question does not wait and what is done with the answer does.
    desk.intent(Intent::ActionInvoked { action: ACTION_OPEN, context: ActionContext::of_document(set) });
    let (prompt, _) = desk.view().prompts().next().expect("which files?");
    desk.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Gathered(vec![(PARAM_FILE, ParamValue::Files(vec![whole_path("/link.zip")]))]) });
    let (prompt, _) = desk.view().prompts().next().expect("everything in the synthetic app is destructive");
    desk.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
    assert!(desk.view().is_a_request_waiting());
    // The window closes meanwhile, which only said where to ask.
    desk.intent(Intent::CloseRequested { documents: vec![set] });
    desk.answer_all();
    assert_eq!(desk.documents().len(), 1, "it is opened anew");
    assert_eq!(refusals(&desk.state.store), []);
    assert_eq!(desk.served(), [] as [Vec<_>; 0], "that is said of `OpenRequested` alone");
}

#[test]
fn quitting_refuses_what_waits() {
    let mut desk = Desk::new();
    desk.open(&["/set.zip"]);
    let set = desk.documents()[0];
    let pending = desk.call(open("/b.zip", RequestOrigin::Automation));
    let extraction = desk.call(extract(files(&["/c.zip"])));
    desk.opens(&["/d.zip", "/e.zip"]);
    desk.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    for pending in [pending, extraction] {
        let Some(Err(refusal)) = pending.outcome() else { panic!("{pending:?}") };
        assert!(refusal.message.starts_with("This app is quitting."), "{refusal:?}");
    }
    let not_open = |paths: &[&str]| paths.iter().map(|path| (file(path), OpenedDocument::NotOpen)).collect::<Vec<_>>();
    assert_eq!(desk.served(), [not_open(&["/b.zip"]), not_open(&["/d.zip", "/e.zip"])]);
    assert_eq!(platform_requests(&desk.state.store).last(), Some(&StorePlatformRequest::QuitDecided { ends: true }), "after them");
    assert!(!desk.view().is_a_request_waiting());

    // The disk speaks, and nobody listens.
    desk.answer_all();
    assert_eq!((desk.documents(), desk.jobs.len()), (vec![], 0));
    assert_eq!(desk.view().place(set), None);
}

/// What GNOME, KDE and Windows do when somebody quits: the process may go on for a job, and then begins what is asked for later.
#[test]
fn a_quit_that_only_closes_the_windows_refuses_what_waits_too() {
    let mut desk = Desk::new();
    desk.open(&["/set.zip"]);
    let by_a_script = desk.call(open("/b.zip", RequestOrigin::Automation));
    let extraction = desk.call(extract(files(&["/c.zip"])));
    desk.opens(&["/d.zip"]);
    desk.intent(Intent::CloseEverythingRequested);
    for pending in [by_a_script, extraction] {
        let Some(Err(refusal)) = pending.outcome() else { panic!("{pending:?}") };
        assert!(refusal.message.starts_with("This app is quitting."), "{refusal:?}");
    }
    assert_eq!((desk.documents(), desk.view().is_a_request_waiting()), (vec![], false));
    let not_open = |path| vec![(file(path), OpenedDocument::NotOpen)];
    assert_eq!(desk.served(), [not_open("/b.zip"), not_open("/d.zip")]);
    assert_eq!(refusals(&desk.state.store), [], "nobody who quits is to read why what they opened is not there");
    desk.answer_all();
    assert_eq!((desk.documents(), desk.jobs.len()), (vec![], 0), "the disk speaks, and nobody listens");

    // It quits no more than that.
    desk.open(&["/set.zip"]);
    desk.open(&["/d.zip"]);
    assert_eq!(desk.documents().len(), 2);
    desk.intent(Intent::CloseEverythingRequested);
    desk.intent(Intent::CloseEverythingRequested);
    assert_eq!((desk.documents(), desk.diagnostics().len()), (vec![], 3), "and with nothing open there is nothing to complain of");
}

/// A document closes while it is being found out where it is; and one is asked for again at once.
#[test]
fn what_is_said_of_a_document_that_has_closed_is_not_heard() {
    let mut desk = Desk::new();
    desk.opens(&["/set.zip"]);
    let set = desk.documents()[0];
    desk.opens(&["/b.zip"]);
    desk.intent(Intent::CloseRequested { documents: vec![set] });
    // The one that was waited for has gone, so that only its own file is.
    desk.answer_last();
    let b = desk.documents()[0];
    assert_eq!(desk.view().location(b), Some(&file("/b.zip")));
    desk.answer_all();
    assert_eq!((desk.view().place(set), desk.diagnostics()), (None, vec![]));
    desk.open(&["/set.zip"]);
    assert_eq!(desk.documents().len(), 2, "and nothing is left of it");
}

#[test]
fn a_document_that_closes_lets_go_whoever_waited_for_it_alone() {
    let mut desk = Desk::new();
    desk.opens(&["/set.zip"]);
    desk.opens(&["/b.zip"]);
    desk.answer_last();
    assert!(desk.view().is_a_request_waiting());
    desk.intent(Intent::CloseRequested { documents: desk.documents() });
    assert_eq!((desk.documents().len(), desk.view().is_a_request_waiting()), (1, false), "with the closing, and not a second later");
}

#[test]
fn a_file_that_moved_is_asked_for_again_and_what_was_asked_before_is_not_heard() {
    let mut desk = Desk::new();
    desk.opens(&["/set.zip"]);
    let set = desk.documents()[0];
    desk.leads("/set.zip", "/old-place.zip");
    desk.feed(StoreInput::Message(Message::DocumentFile { document: set, event: DocumentFileEvent::MovedTo(whole_path("/moved.zip")) }));
    assert_eq!(desk.searches.len(), 2);
    desk.answer_last();
    desk.answer_one();
    assert_eq!(desk.view().place(set), Some(&DocumentPlaceKnown::Found(place("/moved.zip"))));

    desk.leads("/link.zip", "/moved.zip");
    desk.open(&["/link.zip"]);
    assert_eq!(desk.documents(), [set]);
    // Where it was before is free.
    desk.feed(StoreInput::Message(Message::DocumentFile { document: set, event: DocumentFileEvent::MovedTo(whole_path("/again.zip")) }));
    desk.answer_all();
    desk.open(&["/link.zip"]);
    assert_eq!(desk.documents().len(), 2);
}

#[test]
fn an_executor_that_does_not_answer_for_each_file_is_found_out_and_nobody_waits_for_ever() {
    let mut desk = Desk::new();
    desk.opens(&["/a.zip", "/b.zip"]);
    let (search, _) = desk.searches.remove(0);
    desk.feed(StoreInput::Message(Message::PlacesFound { search, places: vec![Ok(place("/a.zip"))] }));
    assert_eq!(desk.documents().len(), 2);
    let not_answered = StoreDiagnostic::PlaceNotFound { file: whole_path("/b.zip"), because: PlaceNotFound::NoAnswerInTime };
    assert_eq!(desk.diagnostics(), [not_answered, StoreDiagnostic::PlacesDoNotFit { asked: 2, answered: 1 }]);
    // Said twice.
    desk.feed(StoreInput::Message(Message::PlacesFound { search, places: vec![] }));
    assert_eq!(desk.documents().len(), 2);
}

// ---- something is done to files, or to what is open (0066 section 5; 0068) -------------------------------

#[test]
fn what_is_done_by_a_link_is_done_to_the_document_and_called_by_the_link() {
    let mut desk = Desk::new();
    desk.leads("/downloads/link.zip", "/share/set.zip");
    desk.opens(&["/share/set.zip"]);
    let set = desk.documents()[0];
    let pending = desk.call(extract(files(&["/downloads/link.zip", "/share/set.zip", "/other.zip"])));
    assert_eq!(desk.jobs, [], "it waits to know where they are");
    desk.answer_last();
    assert_eq!(desk.jobs, [], "and where that is which is open");
    desk.answer_all();
    assert_eq!(desk.extracted(), [(Some(set), file("/downloads/link.zip")), (Some(set), file("/share/set.zip")), (None, file("/other.zip"))]);
    assert_eq!(desk.state.application.done, [(Some(set), Some(whole_path("/downloads/link.zip"))), (Some(set), None), (None, None)]);
    let folder = |job: usize| desk.jobs[job].1.archive.folder_beside(None).unwrap().to_owned();
    assert_eq!((folder(0), folder(1)), (whole_path("/downloads"), whole_path("/share")));
    assert_eq!(pending.jobs().len(), 3);
    assert_eq!(desk.view().job(desk.jobs[0].0).unwrap().archive, file("/downloads/link.zip"), "what a person reads of it");
    assert_eq!(desk.served(), [] as [Vec<_>; 0]);

    // With the window closed the files go to the same folder, and nothing is waited for.
    desk.intent(Intent::CloseRequested { documents: vec![set] });
    desk.intent(extract(files(&["/downloads/link.zip", "/share/set.zip"])));
    assert_eq!(desk.extracted()[3..], [(None, file("/downloads/link.zip")), (None, file("/share/set.zip"))]);
    assert!(desk.searches.is_empty());
}

fn from_the_window(document: DocumentId) -> Intent {
    extract(OperationSubject::Document(document))
}

/// Motion 70: the job is to be held to the place, so it is not begun before that is known.
#[test]
fn an_extraction_from_the_window_waits_for_that_document_s_place_and_for_no_other() {
    let mut desk = Desk::new();
    desk.open(&["/a.zip"]);
    let a = desk.documents()[0];
    // One that came by a file that moved, and is stuck now.
    desk.open(&["/b.zip"]);
    let b = desk.documents()[1];
    desk.feed(StoreInput::Message(Message::DocumentFile { document: b, event: DocumentFileEvent::MovedTo(whole_path("/nas/b.zip")) }));
    desk.intent(from_the_window(b));
    assert_eq!((desk.jobs.len(), desk.view().is_a_request_waiting()), (0, true));
    desk.intent(from_the_window(a));
    assert_eq!(desk.extracted(), [(Some(a), file("/a.zip"))], "of a document whose place is known");
    // What starts no job is not held to anything.
    desk.intent(Intent::OperationRequested { operation: LOOK_AT, subject: OperationSubject::Document(b), arguments: vec![], origin: RequestOrigin::Automation });
    desk.intent(common::rename(RequestOrigin::Automation));
    assert_eq!(desk.state.application.done.len(), 3);

    // The other is asked about as well now, and nothing waits for that.
    desk.feed(StoreInput::Message(Message::DocumentFile { document: a, event: DocumentFileEvent::MovedTo(whole_path("/nas/a.zip")) }));
    desk.answer_one();
    assert_eq!(desk.extracted()[1..], [(Some(b), file("/nas/b.zip"))]);
    assert_eq!(desk.view().place(a), Some(&DocumentPlaceKnown::BeingAskedFor));
    assert_eq!(desk.view().place(b), Some(&DocumentPlaceKnown::Found(place("/nas/b.zip"))));
}

#[test]
fn an_extraction_whose_document_s_place_does_not_come_is_done_all_the_same() {
    let mut desk = Desk::new();
    desk.says_of("/nas/set.zip", PlaceNotFound::NoAnswerInTime);
    desk.opens(&["/nas/set.zip"]);
    let set = desk.documents()[0];
    let pending = desk.call(from_the_window(set));
    assert_eq!(pending.jobs().len(), 0);
    desk.answer_all();
    assert_eq!((desk.extracted(), pending.jobs().len()), (vec![(Some(set), file("/nas/set.zip"))], 1));
    assert_eq!(desk.view().place(set), Some(&DocumentPlaceKnown::NotFound(PlaceNotFound::NoAnswerInTime)));
}

#[test]
fn an_extraction_whose_document_closed_meanwhile_is_refused() {
    let mut desk = Desk::new();
    desk.opens(&["/set.zip"]);
    let set = desk.documents()[0];
    let pending = desk.call(from_the_window(set));
    desk.intent(Intent::CloseRequested { documents: vec![set] });
    let Some(Err(refusal)) = pending.outcome() else { panic!("{pending:?}") };
    assert_eq!(refusal.message, "What this is to be done to is not open any more. Open it again, and ask once more.");
    assert_eq!((desk.jobs.len(), desk.view().is_a_request_waiting()), (0, false));
}

/// An app may open something that nobody named. That is compared as it is given, and asked for afterwards.
#[test]
fn a_document_that_no_request_named_is_asked_for_afterwards() {
    let mut desk = Desk::new();
    desk.open(&["/a.zip"]);
    let a = desk.documents()[0];
    desk.state.application.also_opens = vec![file("/a.zip"), file("/found.zip")];
    desk.intent(Intent::OperationRequested { operation: LOOK_AT, subject: OperationSubject::Document(a), arguments: vec![], origin: RequestOrigin::Automation });
    let [_, found] = desk.documents()[..] else { panic!("{:?}", desk.documents()) };
    assert_eq!(desk.view().place(found), Some(&DocumentPlaceKnown::BeingAskedFor));
    desk.leads("/link.zip", "/found.zip");
    desk.open(&["/link.zip"]);
    assert_eq!(desk.served(), [already(found, "/link.zip")]);
}
