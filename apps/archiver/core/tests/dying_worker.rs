//! A worker that dies while it lists an archive, which is then listed again without what it died of
//! (0007 D4.6); and one that dies when it has listed everything, which costs nothing (0037 item
//! 4.3). The store decides it, and here is that the archiver's executor does as it is told.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use archiver_definition::ids::ENTRIES;
use archiver_definition::{ArchiverAction, ArchiverOperation};
use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, BackendChoice, BackendId, OwnHeaderComparisonEnd};
use diogenes_job_host::{InProcessJobHost, JobHandle, JobHost};
use diogenes_job_model::{JobEnd, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, JobEvent, JobKind, JobObserver, JobSpec};
use diogenes_store::job::{JobAccountCounts, JobProgressSnapshot};
use diogenes_store::{ActionContext, DocumentListing, DocumentLocation, Intent, RequestOrigin, SelectionEdit, SnapshotRow, StoreJobEnding};
use session::{HeadlessSession, is_listed, listing_of};

const PATIENCE: Duration = Duration::from_secs(60);

/// Has the first worker die of `rust-zip`, and runs the others.
#[derive(Debug, Default)]
struct DeadlyJobHost {
    survives: InProcessJobHost,
    asked_for: Mutex<Vec<JobSpec>>,
}

/// Tells of nothing.
#[derive(Debug)]
struct Unheard;

impl JobObserver for Unheard {
    fn progress(&self, _: &JobProgressSnapshot) {}
    fn event(&self, _: &JobEvent) {}
    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
}

impl JobHost for DeadlyJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        let mut asked_for = self.asked_for.lock().unwrap();
        asked_for.push(spec.clone());
        if asked_for.len() > 1 {
            return self.survives.start(spec, observer);
        }
        let candidate = Some(BackendCandidate::Backend(BackendId("rust-zip".to_owned())));
        let ArchiveJobEnd { end, archive } = ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new());
        observer.ended(&end, archive.as_ref());
        self.survives.start(spec, Arc::new(Unheard))
    }
}

/// Has each worker that lists die when it has sent everything, and does the other jobs.
#[derive(Debug, Default)]
struct JobHostWhoseWorkersDieListed {
    works: InProcessJobHost,
    asked_for: Mutex<Vec<JobSpec>>,
}

/// Hears no more after `Listed`, and then that the worker is gone.
#[derive(Debug)]
struct HearsNoMore {
    observer: Arc<dyn JobObserver>,
    is_dead: AtomicBool,
}

impl JobObserver for HearsNoMore {
    fn progress(&self, _: &JobProgressSnapshot) {}

    fn event(&self, event: &JobEvent) {
        if !self.is_dead.load(Ordering::Relaxed) {
            self.observer.event(event);
        }
        if let JobEvent::Listed(_) = event {
            self.is_dead.store(true, Ordering::Relaxed);
        }
    }

    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {
        let candidate = Some(BackendCandidate::Backend(BackendId("rust-zip".to_owned())));
        let ArchiveJobEnd { end, archive } = ArchiveJobEnd::worker_died(JobWorkerExit::Signal(9), candidate, None, String::new());
        self.observer.ended(&end, archive.as_ref());
    }
}

impl JobHost for JobHostWhoseWorkersDieListed {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        self.asked_for.lock().unwrap().push(spec.clone());
        match spec.kind {
            JobKind::List { .. } => self.works.start(spec, Arc::new(HearsNoMore { observer, is_dead: AtomicBool::new(false) })),
            _ => self.works.start(spec, observer),
        }
    }
}

/// 0037 item 8, test 4.
#[test]
fn a_worker_that_dies_when_it_has_listed_everything_leaves_a_whole_document() {
    let host = Arc::new(JobHostWhoseWorkersDieListed::default());
    let mut session = HeadlessSession::start(|composition| composition.jobs = host.clone());
    let folder = std::env::temp_dir().join(format!("diogenes-archiver-core-{}-listed-and-died", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("plain.zip");
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip/plain.zip"), &path).unwrap();
    session.store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File(path)], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().documents().next()).unwrap();
    let is_over = |store: &diogenes_store::Store| matches!(store.view().own_headers(document), Some(ArchiveOwnHeaders::Compared { end: OwnHeaderComparisonEnd::Stopped { .. }, .. }));
    assert!(session.run_until(PATIENCE, |store, shown| is_over(store) && is_listed(store, shown, document)));

    assert!(session.store.with(|store| store.view().listing(document) == Some(DocumentListing::Complete)));
    assert_eq!(session.rows(document).len(), 3);
    let generation = session.store.with(|store| store.view().snapshot(document, ENTRIES).unwrap().generation());
    let last = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(2)..SnapshotRow::new(3)].into_iter().collect())].into());
    session.store.dispatch(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit: last });
    session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractHere.id(), context: ActionContext::of_document(document) });
    let extraction = |store: &diogenes_store::Store| store.view().jobs().find(|(_, job)| job.operation == ArchiverOperation::Extract.id()).and_then(|(_, job)| job.ending.clone());
    assert!(session.run_until(PATIENCE, |store, _| extraction(store).is_some()));
    assert_eq!(session.store.with(extraction), Some(StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }));
    let mut left: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    left.sort();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(left.len(), 2, "the archive and what was selected: {left:?}");

    // One listing, and what follows is pinned to it: the backend is not left out.
    let asked_for = host.asked_for.lock().unwrap();
    let [listing, extraction] = &asked_for[..] else { panic!("{asked_for:?}") };
    assert!(matches!(listing.kind, JobKind::List { .. }));
    assert!(matches!(&extraction.backend, BackendChoice::Pinned { exclusions, .. } if exclusions.is_empty()), "{:?}", extraction.backend);
}

#[test]
fn an_archive_that_a_worker_died_of_is_tried_once_more_without_that_backend() {
    let host = Arc::new(DeadlyJobHost::default());
    let mut session = HeadlessSession::start(|composition| composition.jobs = host.clone());
    let path = std::path::absolute(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip/cdlh.zip")).unwrap();
    session.store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File(path)], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().documents().next()).unwrap();
    let ended = |store: &diogenes_store::Store| listing_of(store, document).and_then(|listing| listing.ending);
    assert!(session.run_until(Duration::from_secs(60), |store, _| ended(store).is_some()));

    let asked_for = host.asked_for.lock().unwrap();
    let excluded = |spec: &JobSpec| match &spec.backend {
        BackendChoice::Chain { exclusions, .. } => exclusions.iter().map(|exclusion| exclusion.candidate.clone()).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    let rust_zip = BackendCandidate::Backend(BackendId("rust-zip".to_owned()));
    assert_eq!(asked_for.iter().map(excluded).collect::<Vec<_>>(), [vec![], vec![rust_zip]]);

    // There is no other backend yet, and that is what is said: once, and of the second attempt.
    let Some(StoreJobEnding::Failed(failure)) = session.store.with(ended) else { panic!() };
    assert_eq!(failure.what, "The part of this app that could do this is not used for this archive: it stopped unexpectedly while it read this archive.");
    assert!(failure.remedy.unwrap().contains("Another app"));
}
