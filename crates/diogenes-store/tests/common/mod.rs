//! What several of these test crates start from.

#![allow(dead_code, reason = "each test crate uses its own part of it")]

use std::sync::Arc;

use diogenes_store::job::{JobId, JobPromptRoute};
use diogenes_ui_model::Platform;
use diogenes_store::testing::{CountingWaker, OPERATION_OPEN, RecordingApplication, RecordingExecutor, SYNTHETIC_APP};
use diogenes_store::{
    AppState, ChangeSet, DocumentId, DocumentLocation, Effect, Intent, JobWork, JobWorkKind, RequestOrigin, Store, StoreDiagnostic,
    StoreHandle, StoreInbox, StoreInput, StoreInstanceNonce, StoreState, StoreTuning, StoreView, update,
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
        update(&mut self.state, input, &mut self.changed)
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
    DocumentLocation::File(path.into())
}

pub fn open(path: &str, origin: RequestOrigin) -> Intent {
    Intent::OpenRequested { locations: vec![file(path)], origin, beside: None }
}

pub fn list_job(document: Option<DocumentId>, prompts: JobPromptRoute) -> JobWork {
    JobWork { operation: OPERATION_OPEN, document, archive: file("/a.zip"), kind: JobWorkKind::List { reading: Default::default() }, prompts }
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

/// A store with a fake waker and a recording executor.
#[derive(Debug)]
pub struct Rig {
    pub store: StoreHandle,
    pub waker: Arc<CountingWaker>,
    pub executor: RecordingExecutor,
}

impl Rig {
    pub fn new(application: RecordingApplication, tuning: StoreTuning) -> Self {
        let waker = Arc::new(CountingWaker::default());
        let executor = RecordingExecutor::default();
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, PLATFORM, NONCE), application };
        let store = Store::new(state, Box::new(executor.clone()), StoreInbox::new(waker.clone()), tuning);
        Self { store: StoreHandle::new(store), waker, executor }
    }

    pub fn open(&self, path: &str) -> DocumentId {
        self.store.dispatch(open(path, RequestOrigin::FileManager));
        self.store.with(|store| store.view().document_at(&file(path))).expect("browsing opens a document")
    }
}
