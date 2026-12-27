//! Extracting archives that nobody has opened, by their paths (0044), as a script, a file manager or an
//! action asks for it: with the real engine, on a disk, and through a store that runs.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ids::PARAM_DESTINATION;
use archiver_definition::{ArchiverAction, ArchiverOperation};
use diogenes_store::{
    ActionContext, DocumentId, DocumentLocation, Intent, OpenedDocument, OperationCompletion, OperationItemCompletion, OperationSubject, ParamValue, PromptAnswer, PromptQuestion, RequestOrigin,
    StoreDiagnostic,
};
use session::{HeadlessSession, is_listed};

const PATIENCE: Duration = Duration::from_secs(60);

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip").join(name)
}

/// What is in `plain.zip`, at the top.
const WHAT_IS_IN_IT: [&str; 2] = ["deflated.txt", "folder"];

/// A folder of the test's own, which goes with it.
#[derive(Debug)]
struct Scene {
    session: HeadlessSession,
    place: PathBuf,
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.place);
    }
}

impl Scene {
    fn new(name: &str) -> Self {
        let place = std::env::temp_dir().join(format!("diogenes-archiver-core-{}-files-{name}", std::process::id()));
        std::fs::create_dir_all(&place).unwrap();
        Self { session: HeadlessSession::start(|_| {}), place }
    }

    /// A copy of `plain.zip`.
    fn archive(&self, path: &str) -> PathBuf {
        let archive = self.place.join(path);
        std::fs::create_dir_all(archive.parent().unwrap()).unwrap();
        std::fs::copy(fixture("plain.zip"), &archive).unwrap();
        archive
    }

    fn open(&mut self, path: &Path) -> DocumentId {
        let location = DocumentLocation::File(path.to_owned());
        self.session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::Recents, beside: None });
        let document = self.session.store.with(|store| store.view().document_at(&location)).unwrap();
        assert!(self.session.run_until(PATIENCE, |store, shown| is_listed(store, shown, document)));
        document
    }

    /// As a script does that waits for the answer.
    fn extract(&mut self, files: &[&Path]) -> Vec<OperationItemCompletion> {
        let subject = OperationSubject::Files(files.iter().map(|file| file.to_path_buf()).collect());
        let request = Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject, arguments: vec![], origin: RequestOrigin::Automation };
        let pending = self.session.store.inbox().request(request);
        assert!(self.session.run_until(PATIENCE, |_, _| pending.outcome().is_some()));
        match pending.outcome() {
            Some(Ok(OperationCompletion::ForEach(items))) => items,
            other => panic!("an answer for each file was expected: {other:?}"),
        }
    }

    fn documents(&self) -> Vec<DocumentId> {
        self.session.store.with(|store| store.view().documents().collect())
    }

    /// The names in a folder of the scene.
    fn names_in(&self, folder: &str) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(self.place.join(folder)).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    fn question(&self) -> (diogenes_store::PromptId, PromptQuestion) {
        let open: Vec<_> = self.session.store.with(|store| store.view().prompts().map(|(prompt, question)| (prompt, question.clone())).collect());
        let [one] = &open[..] else { panic!("one question was expected: {open:?}") };
        one.clone()
    }

    fn extract_to(&self, files: &[&Path]) {
        let context = ActionContext { document: None, locations: files.iter().map(|file| file.to_path_buf()).collect() };
        self.session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractAll.id(), context });
    }

    /// Of every extraction, once all are over.
    fn endings(&mut self) -> Vec<String> {
        assert!(self.session.run_until(PATIENCE, |store, _| store.view().jobs().all(|(_, job)| job.ending.is_some())));
        self.session.store.with(|store| store.view().jobs().map(|(_, job)| format!("{:?}", job.ending)).collect())
    }
}

fn words(items: &[OperationItemCompletion]) -> Vec<&'static str> {
    items.iter().map(OperationItemCompletion::status_word).collect()
}

fn beside(archive: &str) -> Vec<String> {
    let mut names: Vec<_> = WHAT_IS_IN_IT.iter().chain([&archive]).map(|name| (*name).to_owned()).collect();
    names.sort();
    names
}

#[test]
fn two_archives_in_two_folders_are_each_extracted_beside_itself_and_nothing_is_opened() {
    let mut scene = Scene::new("two");
    let (a, b) = (scene.archive("one/a.zip"), scene.archive("two/b.zip"));
    let open = scene.open(&a);
    let items = scene.extract(&[&a, &b]);
    assert_eq!(words(&items), ["done", "done"]);
    assert_eq!(items.iter().map(|item| item.document).collect::<Vec<_>>(), [OpenedDocument::AlreadyOpen(open), OpenedDocument::NotOpen]);
    assert_eq!((scene.names_in("one"), scene.names_in("two")), (beside("a.zip"), beside("b.zip")));
    assert_eq!(scene.documents(), [open]);
    let asked_for = scene.session.shown.platform_requests.iter().filter(|request| matches!(request, diogenes_store::StorePlatformRequest::BringForward { .. })).count();
    assert_eq!(asked_for, 0, "nor is what is open brought forward");
}

/// Each is its own item's failure, and the one good archive among them is extracted.
#[test]
fn what_is_wrong_with_one_file_is_that_ones_answer() {
    let mut scene = Scene::new("wrong");
    let good = scene.archive("one/a.zip");
    let folder = scene.place.join("one");
    let notes = scene.place.join("notes.txt");
    std::fs::write(&notes, "These are notes.").unwrap();
    let missing = scene.place.join("gone.zip");
    let items = scene.extract(&[Path::new("b.zip"), &missing, &folder, &notes, &good]);
    assert_eq!(words(&items), ["refused", "failed", "failed", "failed", "done"]);
    for item in &items[..4] {
        assert!(item.shortfall().is_some_and(|said| said.ends_with('.')), "{item:?}");
        assert_eq!(item.document, OpenedDocument::NotOpen);
    }
    assert!(items[0].shortfall().unwrap().contains("Give the whole path"));
    assert_eq!(scene.names_in("one"), beside("a.zip"));
    assert_eq!(scene.names_in(""), ["notes.txt", "one"], "nothing was made for the others");
    assert_eq!(scene.documents(), []);
}

/// Two jobs, which may run at once, in one folder. Nobody is there to be asked, so what one has made the
/// other leaves alone; between them everything is there, once, and whole.
#[test]
fn an_archive_that_is_named_twice_is_extracted_once_and_said_to_be_there_already() {
    for is_open in [false, true] {
        let mut scene = Scene::new(if is_open { "twice-open" } else { "twice" });
        let archive = scene.archive("one/a.zip");
        if is_open {
            scene.open(&archive);
        }
        let items = scene.extract(&[&archive, &archive]);
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|item| ["done", "incomplete"].contains(&item.status_word())), "{items:?}");
        assert_eq!(scene.names_in("one"), beside("a.zip"));
        assert_eq!(scene.names_in("one/folder"), ["stored.txt"]);
    }
}

/// As its platform reads it. The store looks for what is open by the path as it was given.
#[test]
fn a_path_with_two_dots_leads_where_it_leads() {
    let mut scene = Scene::new("dots");
    let archive = scene.archive("one/a.zip");
    std::fs::create_dir_all(scene.place.join("two")).unwrap();
    let open = scene.open(&archive);
    let items = scene.extract(&[&scene.place.join("two").join("..").join("one").join("a.zip")]);
    assert_eq!((words(&items), items[0].document), (vec!["done"], OpenedDocument::NotOpen));
    assert_eq!((scene.names_in("one"), scene.names_in("two"), scene.documents()), (beside("a.zip"), vec![], vec![open]));
}

/// "Extract To" on what was selected in a file manager (0044 section 4).
#[test]
fn extracting_two_files_to_a_folder_asks_once() {
    let mut scene = Scene::new("to");
    let (a, b) = (scene.archive("one/a.zip"), scene.place.join("two/b.zip"));
    std::fs::create_dir_all(b.parent().unwrap()).unwrap();
    // With other names in it, so that both fit into one folder.
    std::fs::copy(fixture("times.zip"), &b).unwrap();
    std::fs::create_dir_all(scene.place.join("out")).unwrap();

    // Closed without an answer: nothing is done to either.
    scene.extract_to(&[&a, &b]);
    let (prompt, question) = scene.question();
    let initial = vec![(PARAM_DESTINATION, ParamValue::Directory(scene.place.join("one")))];
    assert_eq!(question, PromptQuestion::Gather { action: ArchiverAction::ExtractAll.id(), asking: vec![PARAM_DESTINATION], initial });
    scene.session.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
    assert_eq!((scene.endings(), scene.names_in("out")), (vec![], vec![]));

    scene.extract_to(&[&a, &b]);
    let (prompt, _) = scene.question();
    let answer = PromptAnswer::Gathered(vec![(PARAM_DESTINATION, ParamValue::Directory(scene.place.join("out")))]);
    scene.session.store.dispatch(Intent::PromptAnswered { prompt, answer });
    let endings = scene.endings();
    assert_eq!(endings.len(), 2);
    assert!(endings.iter().all(|ending| ending.contains("Completed { entries_left_out: 0")), "{endings:?}");
    let out = scene.names_in("out");
    assert!(WHAT_IS_IN_IT.iter().all(|name| out.contains(&(*name).to_owned())) && out.len() > WHAT_IS_IN_IT.len(), "{out:?}");
    assert_eq!((scene.names_in("one"), scene.names_in("two"), scene.documents()), (vec!["a.zip".to_owned()], vec!["b.zip".to_owned()], vec![]));
}

/// Nobody holds it, and between the gesture and the job there is time for a person to answer.
#[test]
fn a_file_that_goes_while_the_question_is_open_fails_and_the_other_does_not() {
    let mut scene = Scene::new("vanishes");
    let (a, b) = (scene.archive("one/a.zip"), scene.archive("two/b.zip"));
    scene.extract_to(&[&a, &b]);
    let (prompt, _) = scene.question();
    std::fs::remove_file(&a).unwrap();
    let answer = PromptAnswer::Gathered(vec![(PARAM_DESTINATION, ParamValue::Directory(scene.place.join("two")))]);
    scene.session.store.dispatch(Intent::PromptAnswered { prompt, answer });
    let endings = scene.endings();
    assert!(endings.len() == 2 && endings[0].contains("Failed") && endings[1].contains("Completed"), "{endings:?}");
    assert_eq!(scene.names_in("two"), beside("b.zip"));
}

/// In a window they are about what is selected there.
#[test]
fn what_is_done_to_a_selection_is_not_offered_for_files() {
    let scene = Scene::new("offered");
    let offered = |action: ArchiverAction| scene.session.store.with(|store| store.view().is_available_for_files(action.id()));
    for action in ArchiverAction::ALL {
        assert_eq!(offered(*action), *action == ArchiverAction::ExtractAll, "{action:?}");
    }
    let context = ActionContext { document: None, locations: vec![scene.place.join("a.zip")] };
    scene.session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractHere.id(), context });
    let said: Vec<_> = scene.session.store.with(|store| store.diagnostics().cloned().collect());
    assert_eq!(said, [StoreDiagnostic::ActionNotEnabled { action: ArchiverAction::ExtractHere.id() }]);
}
