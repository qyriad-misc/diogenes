//! What several of these test crates start from.

#![allow(dead_code, reason = "each test crate uses its own part of it")]

pub mod window;

use std::sync::Arc;
use std::time::Duration;

use diogenes_archive_model::{
    ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveContainer, ArchiveFormat, ArchiveModifiability, ArchiveReported, ArchiveSessionFacts, EntryIndependence,
    EntryMetadataSurface,
};
use diogenes_job_proto::{JobCommitUnit, JobDurability, JobExecutionPlan, JobPipelineShape};
use diogenes_store::job::{JobAmount, JobConflictPolicy, JobId, JobProgressSnapshot, JobPromptRoute, JobTotal, JobWireOsString, JobWirePath};
use diogenes_ui_model::Platform;
use diogenes_store::testing::{CountingWaker, OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_NAME, RecordingApplication, RecordingExecutor, RecordingSink, SYNTHETIC_APP, update_where_each_is_where_it_says, whole_path};
use diogenes_store::{
    AppState, ChangeSet, DocumentId, DocumentLocation, Effect, Intent, JobWork, JobWorkEntries, JobWorkKind, OperationSubject, ParamValue, RequestOrigin, Store, StoreDiagnostic,
    StoreApplication, StoreHandle, StoreInbox, StoreInput, StoreInstanceNonce, StoreState, StoreTuning, StoreView,
};

pub const PLATFORM: Platform = Platform::Gnome;
pub const NONCE: StoreInstanceNonce = StoreInstanceNonce(0xD10_6E4E5);

/// `update` over a recording application, and nothing else.
#[derive(Debug)]
pub struct Bench {
    pub state: AppState<RecordingApplication>,
    pub changed: ChangeSet,
}

impl Bench {
    pub fn new(application: RecordingApplication) -> Self {
        Self::with_store(StoreState::new(&SYNTHETIC_APP, PLATFORM, NONCE), application)
    }

    pub fn with_store(store: StoreState, application: RecordingApplication) -> Self {
        Self { state: AppState { store, application }, changed: ChangeSet::new(&SYNTHETIC_APP) }
    }

    pub fn feed(&mut self, input: StoreInput) -> Vec<Effect> {
        update_where_each_is_where_it_says(&mut self.state, input, &mut self.changed)
    }

    pub fn intent(&mut self, intent: Intent) -> Vec<Effect> {
        self.feed(StoreInput::Intent(intent))
    }

    pub fn message(&mut self, message: diogenes_store::Message) -> Vec<Effect> {
        self.feed(StoreInput::Message(message))
    }

    pub fn open(&mut self, path: &str) -> DocumentId {
        self.intent(open(path, RequestOrigin::FileManager));
        self.view().document_at(&file(path)).expect("browsing opens a document")
    }

    pub fn view(&self) -> StoreView<'_> {
        self.state.store.view()
    }

    pub fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.state.store.diagnostics().cloned().collect()
    }
}

pub fn file(path: &str) -> DocumentLocation {
    DocumentLocation::File(whole_path(path))
}

pub fn open(path: &str, origin: RequestOrigin) -> Intent {
    Intent::OpenRequested { locations: vec![file(path)], origin, beside: None }
}

/// An operation that is done in `perform`, for which a [`RecordingApplication`] starts the next of
/// its `jobs_on_perform`.
pub fn rename(origin: RequestOrigin) -> Intent {
    let arguments = vec![(PARAM_NAME, ParamValue::Text("b".to_owned()))];
    Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Application, arguments, origin }
}

pub fn list_job(document: Option<DocumentId>, prompts: JobPromptRoute) -> JobWork {
    JobWork { operation: OPERATION_OPEN, document, archive: file("/a.zip"), kind: JobWorkKind::List { reading: Default::default() }, prompts }
}

/// Everything in `/a.zip`, to `/out`: a job for the person, whatever becomes of the document.
pub fn extract_job(document: Option<DocumentId>, prompts: JobPromptRoute) -> JobWork {
    let destination = JobWirePath { os: JobWireOsString::Unix(b"/out".to_vec()), access_grant: None };
    let kind = JobWorkKind::Extract { entries: JobWorkEntries::All, destination, conflicts: JobConflictPolicy::Ask };
    JobWork { operation: OPERATION_EXTRACT, document, archive: file("/a.zip"), kind, prompts }
}

/// The jobs these effects start, and how each may ask.
pub fn started(effects: &[Effect]) -> Vec<(JobId, JobPromptRoute)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::StartJob(request) => Some((request.id, request.work.prompts)),
            _ => None,
        })
        .collect()
}

/// Of a zip with nothing odd about it.
pub fn facts() -> ArchiveSessionFacts {
    ArchiveSessionFacts {
        format: ArchiveFormat { container: ArchiveContainer::Zip, filters: vec![] },
        independence: EntryIndependence::Independent,
        modifiability: ArchiveModifiability::CarryOverRewrite,
        encryption: ArchiveReported::NotStored,
        reports: EntryMetadataSurface(vec![]),
        compares_descriptions: true,
        anomalies: vec![],
        contents: ArchiveContentsFacts::Known(ArchiveContentsFindings { methods: vec![], apple_double: ArchiveAppleDoublePresence::None, anomalies: vec![] }),
    }
}

/// How a listing goes about it.
pub fn plan() -> JobExecutionPlan {
    JobExecutionPlan {
        shape: JobPipelineShape::SequentialDecode { writers: 1 },
        stream_threshold: 0,
        chunk: 1,
        depth: 1,
        commit: JobCommitUnit::PerFile,
        durability: JobDurability::None,
        reasons: vec![],
    }
}

/// So far, of everything it counts.
pub fn progress(done: u64) -> JobProgressSnapshot {
    let amount = JobAmount { done, total: JobTotal::Unknown };
    JobProgressSnapshot { bytes: amount, entries: amount, current_entry: None, bytes_per_second: None, folders: amount, removed: 0 }
}

/// A store with a fake waker and a recording executor.
#[derive(Debug)]
pub struct Rig {
    pub store: StoreHandle,
    pub waker: Arc<CountingWaker>,
    pub executor: RecordingExecutor,
}

impl Rig {
    /// Has the budgets of the running app, 2 ms for an `update` and 4 ms for a turn, only if the test says so. They go by the clock on the
    /// wall: on a machine that is held up for a moment there is a [`StoreDiagnostic::UpdateOverBudget`], or a turn that ends before it has
    /// taken everything, in a test that is about something else. A test about a budget sets another than the app's.
    pub fn new(application: impl StoreApplication, tuning: StoreTuning) -> Self {
        // Longer than any test here runs, so no pause of a machine is over it.
        const PATIENCE: Duration = Duration::from_secs(600);
        let of_the_app = StoreTuning::default();
        let unless_chosen = |budget: Duration, of_the_app: Duration| if budget == of_the_app { PATIENCE } else { budget };
        let tuning = StoreTuning {
            update_budget: unless_chosen(tuning.update_budget, of_the_app.update_budget),
            turn_budget: unless_chosen(tuning.turn_budget, of_the_app.turn_budget),
            ..tuning
        };
        let waker = Arc::new(CountingWaker::default());
        let executor = RecordingExecutor::default();
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, PLATFORM, NONCE), application };
        let inbox = StoreInbox::new(waker.clone());
        executor.find_places_for(inbox.clone());
        let store = Store::new(state, Box::new(executor.clone()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, tuning);
        Self { store: StoreHandle::new(store), waker, executor }
    }

    /// With the turns that it takes, one at least.
    pub fn open_and_see(&self, path: &str, sink: &mut RecordingSink) {
        self.store.dispatch(open(path, RequestOrigin::FileManager));
        self.store.run_turn(sink);
        while self.store.with(|store| store.view().is_a_request_waiting()) {
            self.store.run_turn(sink);
        }
    }

    pub fn open(&self, path: &str) -> DocumentId {
        self.store.dispatch(open(path, RequestOrigin::FileManager));
        // The first waits for nothing.
        while self.store.with(|store| store.view().is_a_request_waiting()) {
            self.store.run_turn(&mut RecordingSink::default());
        }
        self.store.with(|store| store.view().document_at(&file(path))).expect("browsing opens a document")
    }
}
