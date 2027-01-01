//! An archive that is open, and something that is done to it by another path: a link to it, or one with two dots
//! where no link can be made (0066 section 5; 0068). With the real engine, on a disk, and through a store that runs.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ids::{PARAM_ARCHIVE, PARAM_DESTINATION};
use archiver_definition::{ArchiverAction, ArchiverOperation};
use diogenes_store::{
    ActionContext, DocumentId, DocumentLocation, DocumentPlaceKnown, DocumentReach, Intent, Message, OpenedDocument, OperationCompletion, OperationItemCompletion, OperationSubject, ParamValue, PendingOutcome,
    PlaceNotFound, RequestOrigin, StoreDiagnostic, StoreJobEnding, StoreJobState,
};
use session::{HeadlessSession, is_listed};

const PATIENCE: Duration = Duration::from_secs(60);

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

/// `false`: this Windows lets nobody but an administrator make one.
fn link(to: &Path, at: &Path) -> bool {
    let _ = std::fs::remove_file(at);
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
    #[cfg(windows)]
    match std::os::windows::fs::symlink_file(to, at) {
        Err(error) if error.raw_os_error() == Some(1314) => return false,
        made => made.unwrap(),
    }
    true
}

impl Scene {
    fn new(name: &str) -> Self {
        let place = std::env::temp_dir().join(format!("diogenes-archiver-core-{}-link-{name}", std::process::id()));
        for folder in ["share", "downloads"] {
            std::fs::create_dir_all(place.join(folder)).unwrap();
        }
        let scene = Self { session: HeadlessSession::start(|_| {}), place };
        scene.put("plain.zip", "share/set.zip");
        scene
    }

    fn put(&self, fixture: &str, path: &str) {
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip").join(fixture), self.place.join(path)).unwrap();
    }

    fn path(&self, path: &str) -> PathBuf {
        self.place.join(path)
    }

    /// `downloads/latest.zip`, which leads to `share/set.zip`; or as good as.
    fn another_way(&self) -> PathBuf {
        let latest = self.path("downloads/latest.zip");
        if link(&self.path("share/set.zip"), &latest) { latest } else { self.path("downloads").join("..").join("share").join("set.zip") }
    }

    fn open(&mut self, path: &Path) -> DocumentId {
        let document = self.session.open_file(path, RequestOrigin::Recents);
        assert!(self.session.run_until(PATIENCE, |store, shown| is_listed(store, shown, document)));
        document
    }

    fn ask(&self, intent: Intent) -> PendingOutcome {
        self.session.store.inbox().request(intent)
    }

    fn extract(&mut self, file: &Path, to: Option<&Path>) -> OperationItemCompletion {
        let arguments = to.map(|folder| (PARAM_DESTINATION, ParamValue::Directory(folder.to_owned()))).into_iter().collect();
        let subject = OperationSubject::Files(vec![file.to_owned()]);
        let pending = self.ask(Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject, arguments, origin: RequestOrigin::Automation });
        assert!(self.session.run_until(PATIENCE, |_, _| pending.outcome().is_some()));
        let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
        items.into_iter().next().unwrap()
    }

    fn extract_here(&mut self, document: DocumentId) -> StoreJobState {
        self.session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractAll.id(), context: ActionContext::of_document(document) });
        let (prompt, _) = self.session.store.with(|store| store.view().prompts().next().map(|(prompt, question)| (prompt, question.clone()))).unwrap();
        let folder = self.path("out");
        self.session.store.dispatch(Intent::PromptAnswered { prompt, answer: diogenes_store::PromptAnswer::Gathered(vec![(PARAM_DESTINATION, ParamValue::Directory(folder))]) });
        assert!(self.session.run_until(PATIENCE, |store, _| extraction(store).is_some_and(|job| job.ending.is_some())));
        self.session.store.with(extraction).unwrap()
    }

    fn names_in(&self, folder: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.path(folder)) else { return Vec::new() };
        let mut names: Vec<_> = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.session.store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).cloned().collect())
    }
}

/// The last there was.
fn extraction(store: &diogenes_store::Store) -> Option<StoreJobState> {
    store.view().jobs().filter(|(_, job)| job.operation == ArchiverOperation::Extract.id()).last().map(|(_, job)| job.clone())
}

fn at(path: &Path) -> DocumentLocation {
    DocumentLocation::File(path.to_owned())
}

/// Opened by a file manager, by a script, and by both paths of it at once.
#[test]
fn one_archive_by_two_paths_is_one_document() {
    let mut scene = Scene::new("one");
    let (set, other) = (scene.path("share/set.zip"), scene.another_way());
    let document = scene.open(&set);
    let place = scene.session.store.with(|store| store.view().place(document).cloned());
    assert!(matches!(place, Some(DocumentPlaceKnown::Found(_))), "{place:?}");

    let intent = |locations| Intent::OpenRequested { locations, origin: RequestOrigin::Automation, beside: None };
    let pending = [vec![at(&other)], vec![at(&set), at(&other)], vec![at(&other), at(&set)]].map(|locations| scene.ask(intent(locations)));
    assert!(scene.session.run_until(PATIENCE, |_, _| pending.iter().all(|pending| pending.outcome().is_some())));
    for pending in pending {
        let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
        assert!(items.iter().all(|item| item.document == OpenedDocument::AlreadyOpen(document) && item.status_word() == "done"), "{items:?}");
    }
    assert_eq!(scene.session.store.with(|store| store.view().documents().count()), 1);
}

#[test]
fn what_is_done_by_a_link_goes_beside_the_link_and_by_its_name() {
    let mut scene = Scene::new("beside");
    let (set, other) = (scene.path("share/set.zip"), scene.another_way());
    let beside = |scene: &Scene| if other.ends_with("latest.zip") { scene.names_in("downloads") } else { scene.names_in("share") };
    let document = scene.open(&set);
    let item = scene.extract(&other, None);
    assert_eq!((item.document, item.status_word(), &item.asked_for), (OpenedDocument::AlreadyOpen(document), "done", &at(&other)));
    let job = scene.session.store.with(extraction).unwrap();
    assert_eq!((job.document, job.archive), (Some(document), at(&other)));
    assert!(beside(&scene).contains(&"deflated.txt".to_owned()), "{:?}", beside(&scene));
    if other.ends_with("latest.zip") {
        assert_eq!(scene.names_in("share"), ["set.zip"]);
    }
    assert_eq!(scene.diagnostics().iter().filter(|said| matches!(said, StoreDiagnostic::Job { diagnostic, .. } if format!("{diagnostic:?}").contains("GuaranteeDegraded"))).count(), 0);

    // A refusal is about what was named, too.
    let item = scene.extract(&other, Some(Path::new("somewhere")));
    assert_eq!((item.document, item.status_word(), item.asked_for.clone()), (OpenedDocument::AlreadyOpen(document), "refused", at(&other)));
}

/// What the platform said of how far the app reaches is about the folder that the document was opened in, and not about the link's (0066
/// section 5).
#[test]
fn how_far_the_app_reaches_is_about_the_document_s_own_folder() {
    let mut scene = Scene::new("reach");
    let (set, other) = (scene.path("share/set.zip"), scene.another_way());
    let document = scene.open(&set);
    scene.session.store.inbox().post(Message::DocumentReach { document, reach: DocumentReach::SingleFileGrant });
    assert!(scene.session.run_until(PATIENCE, |store, _| store.view().reach(document) == DocumentReach::SingleFileGrant.into()));
    let by_its_own = scene.extract(&set, None);
    let by_the_link = scene.extract(&other, None);
    assert_eq!((by_its_own.document, by_its_own.status_word()), (OpenedDocument::AlreadyOpen(document), "refused"));
    assert_eq!((by_the_link.document, by_the_link.status_word()), (OpenedDocument::AlreadyOpen(document), "done"));
}

/// It was opened by the link, and is asked for by the file itself.
#[test]
fn and_the_other_way_round() {
    let mut scene = Scene::new("round");
    let (set, other) = (scene.path("share/set.zip"), scene.another_way());
    let document = scene.open(&other);
    let item = scene.extract(&set, None);
    assert_eq!((item.document, item.status_word()), (OpenedDocument::AlreadyOpen(document), "done"));
    assert_eq!(scene.session.store.with(extraction).unwrap().archive, at(&set));
    assert!(scene.names_in("share").contains(&"deflated.txt".to_owned()));
    // From its window it goes by the document's own.
    assert_eq!(scene.extract_here(document).archive, at(&other));
}

/// 0068 section 2. The window shows Monday's, and the link leads to Tuesday's by the time somebody extracts.
#[cfg(unix)]
#[test]
fn a_link_that_was_moved_since_stops_the_job_and_says_the_link_s_name() {
    let mut scene = Scene::new("moved");
    let latest = scene.another_way();
    scene.put("times.zip", "share/tuesday.zip");
    let document = scene.open(&latest);
    assert_eq!(scene.extract_here(document).ending, Some(StoreJobEnding::Completed { entries_left_out: 0, account: Default::default() }));
    std::fs::remove_dir_all(scene.path("out")).unwrap();

    link(&scene.path("share/tuesday.zip"), &latest);
    let job = scene.extract_here(document);
    let Some(StoreJobEnding::Failed(failure)) = &job.ending else { panic!("{job:?}") };
    assert_eq!(failure.what, "This name leads to another file now than to the one that was opened, so nothing was done with it.");
    assert!(failure.to.as_ref().unwrap().0.ends_with("latest.zip"), "{failure:?}");
    assert_eq!(scene.names_in("out"), [] as [String; 0], "nothing is in the destination");
    let said = scene.diagnostics().iter().map(ToString::to_string).filter(|said| said.contains("leads to")).collect::<Vec<_>>();
    assert!(said.len() == 1 && said[0].contains("tuesday.zip") && said[0].contains("set.zip"), "both places are in the log: {said:?}");

    // Opened again it is another archive, though it goes by the same name.
    let opened = |scene: &Scene| scene.session.store.with(|store| store.view().documents().collect::<Vec<_>>());
    scene.session.store.dispatch(Intent::OpenRequested { locations: vec![at(&latest)], origin: RequestOrigin::Recents, beside: None });
    assert!(scene.session.run_until(PATIENCE, |store, _| store.view().documents().count() == 2), "{:?}", opened(&scene));
    assert_eq!(opened(&scene)[0], document);
}

/// Something is opened that was not there yet. Its place is not looked for again, so its jobs are not held to it,
/// and the log says so (0068 amendment 1).
#[test]
fn a_job_whose_document_s_place_is_not_known_goes_on_and_its_log_says_so() {
    let mut scene = Scene::new("unknown");
    let late = scene.path("share/late.zip");
    let document = scene.open(&late);
    assert_eq!(scene.session.store.with(|store| store.view().place(document).cloned()), Some(DocumentPlaceKnown::NotFound(PlaceNotFound::NothingThere)));
    scene.put("plain.zip", "share/late.zip");
    assert_eq!(scene.open(&late), document, "it is read again");
    let job = scene.extract_here(document);
    assert_eq!(job.ending, Some(StoreJobEnding::Completed { entries_left_out: 0, account: Default::default() }));
    let said: Vec<_> = scene.diagnostics().iter().map(ToString::to_string).filter(|said| said.contains("still the one that is open")).collect();
    assert!(said.len() == 1 && said[0].contains("nothing was there"), "{said:?}");
}

/// A listing serves the document and nobody else, so it is by that one's own path whoever asked for it to be opened again (0068 section 1).
#[test]
fn an_archive_that_is_read_again_is_read_by_its_own_path() {
    let mut scene = Scene::new("again");
    let (set, other) = (scene.path("share/set.zip"), scene.another_way());
    std::fs::write(&set, b"not yet").unwrap();
    let document = scene.open(&set);
    scene.put("plain.zip", "share/set.zip");
    let pending = scene.ask(Intent::OpenRequested { locations: vec![at(&other)], origin: RequestOrigin::Automation, beside: None });
    assert!(scene.session.run_until(PATIENCE, |_, _| pending.outcome().is_some()));
    let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
    assert_eq!((items[0].document, items[0].status_word()), (OpenedDocument::AlreadyOpen(document), "done"));
    let listings: Vec<_> = scene.session.store.with(|store| store.view().jobs().map(|(_, job)| job.archive.clone()).collect());
    assert!(!listings.is_empty() && listings.iter().all(|archive| *archive == at(&set)), "{listings:?}");
}

/// Of a script, whose current folder is not ours: by the operation as by the request (0066 section 3, item 9).
#[test]
fn a_path_that_is_not_whole_is_refused_and_says_what_to_do() {
    let mut scene = Scene::new("relative");
    let arguments = vec![(PARAM_ARCHIVE, ParamValue::Files(vec!["set.zip".into(), scene.path("share/set.zip")]))];
    let operation = Intent::OperationRequested { operation: ArchiverOperation::Open.id(), subject: OperationSubject::Application, arguments, origin: RequestOrigin::Automation };
    let locations = vec![at(Path::new("set.zip")), at(&scene.path("share/set.zip"))];
    let opened = Intent::OpenRequested { locations, origin: RequestOrigin::Automation, beside: None };
    for intent in [operation, opened] {
        let pending = scene.ask(intent);
        assert!(scene.session.run_until(PATIENCE, |_, _| pending.outcome().is_some()));
        let Some(Ok(OperationCompletion::ForEach(items))) = pending.outcome() else { panic!("{pending:?}") };
        assert_eq!(items.iter().map(OperationItemCompletion::status_word).collect::<Vec<_>>(), ["refused", "done"]);
        let said = format!("{:?}", items[0]);
        assert!(said.contains("BadSubject") && said.contains("whole path"), "{said}");
    }
}
