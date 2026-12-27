//! Select All, then Extract Here, on a million entries: what the UI thread spends on it, in
//! `update` and in the executor together (0003 D1.3, D2.5).
//!
//! The entries are listed by a host that makes them up; the store, the derivation workers and the
//! executor are the archiver's own. Alone in its binary, so that nothing competes with it.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use archiver_definition::ArchiverAction;
use archiver_definition::ids::ENTRIES;
use diogenes_archive_model::{
    ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveListing, ArchiveContainer, ArchiveFormat, ArchiveListingSeal, ArchiveModifiability, ArchiveOwnHeaders, ArchiveReported, ArchiveSessionFacts, BackendBuildIdentity,
    BackendCandidate, BackendId, BackendResolution, EntryIndependence, EntrySelection, JobArchiveFingerprint,
};
use diogenes_job_host::{InProcessJobHost, JobHandle, JobHost};
use diogenes_job_proto::{ArchiveJobFindings, ArchiveJobOutcome, JobCommitUnit, JobDurability, JobEvent, JobExecutionPlan, JobKind, JobObserver, JobPipelineShape, JobSpec};
use diogenes_store::testing::entry_records;
use diogenes_store::{ActionContext, DocumentId, DocumentLocation, Intent, RequestOrigin, SelectionEdit, SnapshotRow, StoreTuning};
use session::{HeadlessSession, is_listed};

const A_MILLION: u32 = 1_000_000;
const PATIENCE: Duration = Duration::from_secs(300);

#[derive(Debug)]
struct MadeUpJobHost {
    host: InProcessJobHost,
    /// How many entries each extraction names, `None` for "all", and which thread asked for it.
    extractions: Mutex<Vec<(Option<usize>, ThreadId)>>,
}

impl JobHost for MadeUpJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        if let JobKind::Extract { selection, .. } = &spec.kind {
            let named = match selection {
                EntrySelection::All => None,
                EntrySelection::Refs(entries) => Some(entries.len()),
                other => panic!("{other:?}"),
            };
            self.extractions.lock().unwrap().push((named, std::thread::current().id()));
        }
        self.host.start(spec, observer)
    }
}

fn planned() -> JobEvent {
    let build = BackendBuildIdentity { version: String::new(), loaded_from: None, codecs: vec![] };
    let facts = ArchiveSessionFacts {
        format: ArchiveFormat { container: ArchiveContainer::Zip, filters: vec![] },
        independence: EntryIndependence::Independent,
        modifiability: ArchiveModifiability::CarryOverRewrite,
        encryption: ArchiveReported::NotStored,
        reports: Default::default(),
        compares_descriptions: true,
        anomalies: vec![],
        contents: ArchiveContentsFacts::Known(findings()),
    };
    let chosen = BackendCandidate::Backend(BackendId("made-up".to_owned()));
    JobEvent::Planned {
        plan: JobExecutionPlan {
            shape: JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 },
            stream_threshold: 0,
            chunk: 1,
            depth: 1,
            commit: JobCommitUnit::PerFile,
            durability: JobDurability::None,
            reasons: vec![],
        },
        resolution: BackendResolution { chosen, build, facts: Some(facts), passed_over: vec![], governed_by: None, hand_off: None },
        makes: None,
    }
}

fn findings() -> ArchiveContentsFindings {
    ArchiveContentsFindings { methods: vec![], apple_double: ArchiveAppleDoublePresence::None, anomalies: vec![] }
}

fn seal() -> ArchiveListingSeal {
    ArchiveListingSeal {
        backend: BackendId("made-up".to_owned()),
        build: BackendBuildIdentity { version: String::new(), loaded_from: None, codecs: vec![] },
        options: Default::default(),
        archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
        entries: u64::from(A_MILLION),
        digest: 0,
    }
}

#[test]
fn a_million_selected_entries_cost_the_ui_thread_nothing_to_extract() {
    let host = InProcessJobHost::running(|spec, link| {
        if let JobKind::List { .. } = spec.kind {
            link.emit(planned());
            (0..u64::from(A_MILLION)).step_by(4096).for_each(|from| link.emit(JobEvent::Entries(entry_records(from..(from + 4096).min(u64::from(A_MILLION))))));
            link.emit(JobEvent::Listed(ArchiveListing { seal: seal(), findings: findings() }));
        }
        ArchiveJobOutcome::completed(Default::default(), Default::default(), vec![], ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared })
    });
    let host = Arc::new(MadeUpJobHost { host, extractions: Mutex::default() });
    let mut session = HeadlessSession::start(|composition| composition.jobs = host.clone());
    let path = std::env::temp_dir().join("a-million.zip");
    let location = DocumentLocation::File(path);
    session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().document_at(&location)).unwrap();
    assert!(session.run_until(PATIENCE, |store, shown| is_listed(store, shown, document)));

    // Everything, and everything but one, which is the longest list there can be.
    let budget = StoreTuning::default().update_budget;
    for (rows, named) in [(A_MILLION, None), (A_MILLION - 1, Some(A_MILLION as usize - 1))] {
        // The quickest of some: whatever else the machine does only ever adds to one, and what
        // grows with the entries is in each.
        let took: Vec<Duration> = (0..5).map(|_| select_and_extract(&mut session, document, rows)).collect();
        println!("Select All and Extract Here with {rows} of {A_MILLION} rows: {took:?}");
        assert!(took.iter().min().unwrap() < &budget, "{rows} rows: each of {took:?} is over {budget:?}: something on the UI thread goes through the entries");

        let extractions = std::mem::take(&mut *host.extractions.lock().unwrap());
        assert_eq!(extractions.iter().map(|(entries, _)| *entries).collect::<Vec<_>>(), [named; 5]);
        assert!(extractions.iter().all(|(_, thread)| *thread != std::thread::current().id()));
    }
}

/// Both gestures, until the UI thread is free again; then waits for the job's end.
fn select_and_extract(session: &mut HeadlessSession, document: DocumentId, rows: u32) -> Duration {
    let generation = session.store.with(|store| store.view().snapshot(document, ENTRIES).unwrap().generation());
    let edit = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(0)..SnapshotRow::new(rows)].into_iter().collect())].into());
    let began = Instant::now();
    session.store.dispatch(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit });
    session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractHere.id(), context: ActionContext::of_document(document) });
    let took = began.elapsed();
    assert!(session.run_until(PATIENCE, |store, _| store.view().jobs().all(|(_, job)| job.ending.is_some())));
    took
}
