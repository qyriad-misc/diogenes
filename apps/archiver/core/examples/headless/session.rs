//! The archiver running with no window: a loop, and a sink that holds on to what a
//! list would show. The tests run the same (`tests/open.rs` includes this file), so
//! what they show of it is true of the driver.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use archiver_core::ArchiverComposition;
use archiver_definition::{ARCHIVER, ArchiverOperation};
use archiver_definition::ids::{COLUMN_MODIFIED, COLUMN_NAME, COLUMN_SIZE, ENTRIES};
use diogenes_job_host::InProcessJobHost;
use diogenes_store::job::JobTimestamp;
use diogenes_store::testing::RecordingSettingStorage;
use diogenes_store::{
    CellValue, ChangeSink, CollectionSnapshot, DocumentId, DocumentLocation, DocumentPlaceKnown, EntryArrangement, Intent, RequestOrigin, SettingDefaults, SnapshotRow, Store, StoreDiagnostic, StoreHandle, StoreJobEnding, StoreJobState, StorePlatformRequest,
    StoreRefusalReport, StoreTurn, UiThreadWaker,
};
use diogenes_ui_model::Platform;

/// A platform's half of the archiver, for no platform.
#[derive(Debug)]
pub struct HeadlessSession {
    pub store: StoreHandle,
    pub shown: ShownLists,
    wakes: Receiver<()>,
}

/// Has the loop in [`HeadlessSession::run_until`] go round, as a toolkit's waker has
/// the toolkit's.
#[derive(Debug)]
struct LoopWaker(Sender<()>);

impl UiThreadWaker for LoopWaker {
    fn wake(&self) {
        // An error: the loop is gone, and so is whoever would be shown anything.
        let _ = self.0.send(());
    }
}

/// What each document's list shows, by what the turns said and by nothing else: as an
/// adapter for a toolkit knows it.
#[derive(Debug, Default)]
pub struct ShownLists {
    pub lists: BTreeMap<DocumentId, Arc<CollectionSnapshot>>,
    pub transitions: usize,
    pub platform_requests: Vec<StorePlatformRequest>,
    /// What a person would have been told was refused.
    pub refusals: Vec<StoreRefusalReport>,
}

impl ChangeSink for ShownLists {
    fn apply(&mut self, store: &Store, turn: &StoreTurn) {
        let view = store.view();
        self.lists.retain(|document, _| view.location(*document).is_some());
        for transition in &turn.transitions {
            self.transitions += 1;
            self.lists.insert(transition.document, Arc::clone(&transition.to));
        }
        for document in view.documents() {
            self.lists.entry(document).or_insert_with(|| view.shared_snapshot(document, ENTRIES).expect("the archiver declares its entries"));
        }
        self.platform_requests.extend(turn.platform_requests.iter().cloned());
        self.refusals.extend(turn.refusals.iter().cloned());
    }
}

/// One line of the list.
#[derive(Debug, Clone, PartialEq)]
pub struct ShownRow {
    pub name: String,
    pub size: Option<u64>,
    pub modified: Option<JobTimestamp>,
}

impl HeadlessSession {
    /// Starts the archiver on this thread, with `adjust` to change how it is put
    /// together. Every entry is a row of one list, as on no platform, so that whoever counts the rows knows whether all of an
    /// archive is there ([`is_listed`]); `adjust` may have the entries in folders, as they are everywhere.
    pub fn start(adjust: impl FnOnce(&mut ArchiverComposition)) -> Self {
        let (waker, wakes) = channel();
        let mut composition = ArchiverComposition::new(Platform::Gnome, SettingDefaults::as_declared(&ARCHIVER, Platform::Gnome), Arc::new(LoopWaker(waker)), Arc::new(InProcessJobHost::new()), Box::new(RecordingSettingStorage::default()));
        composition.presentation.arrangement = EntryArrangement::SideBySide;
        adjust(&mut composition);
        Self { store: composition.start(), shown: ShownLists::default(), wakes }
    }

    /// The loop: a turn for every wake, until `is_done` says so after one. `false`:
    /// nothing has happened for `patience`.
    pub fn run_until(&mut self, patience: Duration, mut is_done: impl FnMut(&Store, &ShownLists) -> bool) -> bool {
        while !self.store.with(|store| is_done(store, &self.shown)) {
            match self.wakes.recv_timeout(patience) {
                Ok(()) => self.store.run_turn(&mut self.shown),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return false,
            }
        }
        true
    }

    /// Asks for this file to be opened, and waits until it is and until it is known where that is. It is being read then.
    ///
    /// # Panics
    ///
    /// If it takes a minute.
    pub fn open_file(&mut self, path: &Path, origin: RequestOrigin) -> DocumentId {
        let location = DocumentLocation::File(path.to_owned());
        self.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin, beside: None });
        let opened = |store: &Store| store.view().document_at(&location).filter(|_| !store.view().is_a_request_waiting());
        let is_placed = |store: &Store| opened(store).is_some_and(|document| store.view().place(document) != Some(&DocumentPlaceKnown::BeingAskedFor));
        assert!(self.run_until(Duration::from_secs(60), |store, _| is_placed(store)), "{} is not opened", path.display());
        self.store.with(opened).expect("it was, a moment ago")
    }

    /// What the list of this document shows, from the top.
    pub fn rows(&self, document: DocumentId) -> Vec<ShownRow> {
        let list = &self.shown.lists[&document];
        let row = |row| {
            let entry = list.child_at(None, SnapshotRow::new(row));
            let CellValue::Text(name) = list.cell(entry, COLUMN_NAME) else { panic!("{entry:?} has no name") };
            let size = match list.cell(entry, COLUMN_SIZE) {
                CellValue::ByteCount(size) => Some(size),
                _ => None,
            };
            let modified = match list.cell(entry, COLUMN_MODIFIED) {
                CellValue::Timestamp(modified) => Some(modified),
                _ => None,
            };
            ShownRow { name: name.to_owned(), size, modified }
        };
        (0..list.child_count(None)).map(row).collect()
    }
}

/// Is there nothing more to come of this document's listing? Either it came to
/// nothing, or every entry it counted has a row.
pub fn is_listed(store: &Store, shown: &ShownLists, document: DocumentId) -> bool {
    match listing_of(store, document).and_then(|listing| listing.ending) {
        None => false,
        Some(StoreJobEnding::Cancelled { .. } | StoreJobEnding::Failed(_)) => true,
        Some(StoreJobEnding::Completed { .. }) => {
            let sealed = store.view().archive_state(document).map(|archive| archive.seal.entries);
            let rows = shown.lists.get(&document).map(|list| u64::from(list.child_count(None)));
            rows == sealed || store.diagnostics().any(|said| matches!(said, StoreDiagnostic::DerivationFailed { .. }))
        }
    }
}

/// The latest listing of this document. Kept when the document has closed.
pub fn listing_of(store: &Store, document: DocumentId) -> Option<StoreJobState> {
    store.view().jobs().filter(|(_, job)| job.document == Some(document) && job.operation == ArchiverOperation::Open.id()).last().map(|(_, job)| job.clone())
}
