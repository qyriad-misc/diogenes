//! An archive that a worker dies of, listed again without what it died of (0007 D4.6): the store
//! decides it, and here is that the archiver's executor does as it is told.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diogenes_archive_model::{BackendCandidate, BackendChoice, BackendId};
use diogenes_job_host::{InProcessJobHost, JobHandle, JobHost};
use diogenes_job_proto::{JobEnd, JobEvent, JobObserver, JobSpec, JobWorkerExit};
use diogenes_store::job::JobProgressSnapshot;
use diogenes_store::{DocumentLocation, Intent, RequestOrigin, StoreJobEnding};
use session::{HeadlessSession, listing_of};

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
    fn ended(&self, _: &JobEnd) {}
}

impl JobHost for DeadlyJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        let mut asked_for = self.asked_for.lock().unwrap();
        asked_for.push(spec.clone());
        if asked_for.len() > 1 {
            return self.survives.start(spec, observer);
        }
        let candidate = Some(BackendCandidate::Backend(BackendId("rust-zip".to_owned())));
        observer.ended(&JobEnd::WorkerDied { exit: JobWorkerExit::Signal(11), candidate, last_entry: None, stderr_tail: String::new() });
        self.survives.start(spec, Arc::new(Unheard))
    }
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
