//! What is in every cabinet, and who does what the store asks for.
//!
//! **Rows.** The store makes them of `EntryRecord`s, which are an archive's, and there is no other way to give it
//! any. The gallery may not name that type, so it has `diogenes_store::testing` make them: the names are ours, and
//! the sizes and dates come from the number of each. That stands in for rows of an app's own, which the store does not
//! take until some app is to ship that has them (0052 "Deferred", 2). And it has no job that lists, for the store's kind of one says
//! how an archive is to be read. It hands the workers the rows when they are first asked to put them in an order.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use diogenes_job_model::{JobCommand, JobId};
use diogenes_store::testing::entry_record;
use diogenes_store::{
    CellKind, CellValue, DerivationRequest, DerivationWorkers, DocumentId, DocumentPlace, Effect, EffectExecutor, EntryFact, EntryPresentation, FactBasis, FactSubject, Message, StoreFactSource, StoreInbox, StoreTuning, StoreView,
    StoredCellValue,
};
use diogenes_ui_model::{FactId, FactSheetId};

use crate::definition::{COLUMN_FOUND, COLUMN_KIND, COLUMN_NAME, COLUMN_SIZE, FACT_NAME, FACT_SHELLS, FACT_SIZE, GALLERY};
use crate::played_job::{HowJobsGo, PlayedJob};

/// Drawers end in `/`. The shells of all of them are named so that the order of numbers shows.
pub const EVERY_CABINET: &[&str] = &[
    "Cowries/",
    "Cowries/map cowrie.jpg",
    "Cowries/money cowrie.jpg",
    "Cowries/tiger cowrie.jpg",
    "Whelks/",
    "Whelks/common whelk.jpg",
    "Whelks/dog whelk.jpg",
    "Whelks/red whelk.jpg",
    "Winkles/",
    "Winkles/periwinkle 1.jpg",
    "Winkles/periwinkle 2.jpg",
    "Winkles/periwinkle 10.jpg",
    "Winkles/periwinkle 11.jpg",
    "found today 2.jpg",
    "found today 10.jpg",
];

/// In place of a listing's: any will do, if it is no job of the store's.
const NO_LISTING: JobId = JobId(0);

/// How the jobs of the gallery are kept going.
#[derive(Debug, Clone, Copy)]
pub enum JobPace {
    /// A thread for each, and so long between two beats.
    #[allow(dead_code, reason = "a test plays them by hand")]
    Every(Duration),
    /// By whoever holds the [`GalleryJobs`]: a test.
    #[allow(dead_code, reason = "the program has nobody to play them")]
    ByHand,
}

/// The jobs, for whoever plays them.
#[derive(Debug, Clone, Default)]
pub struct GalleryJobs(Arc<Mutex<BTreeMap<JobId, PlayedJob>>>);

impl GalleryJobs {
    /// Does something with the job that was started last.
    #[allow(dead_code, reason = "as `JobPace::ByHand`")]
    pub fn with_last<R>(&self, act: impl FnOnce(JobId, &mut PlayedJob) -> R) -> Option<R> {
        self.locked().iter_mut().next_back().map(|(id, job)| act(*id, job))
    }

    fn locked(&self) -> MutexGuard<'_, BTreeMap<JobId, PlayedJob>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Carries out the gallery's effects.
#[derive(Debug)]
pub struct GalleryExecutor {
    inbox: StoreInbox,
    derivations: DerivationWorkers,
    goes: HowJobsGo,
    pace: JobPace,
    by_hand: GalleryJobs,
    /// To tell a job that has a thread something.
    playing: BTreeMap<JobId, Sender<JobCommand>>,
    /// The cabinets whose rows the workers have.
    filled: BTreeSet<DocumentId>,
}

impl GalleryExecutor {
    pub fn new(inbox: StoreInbox, tuning: &StoreTuning, goes: HowJobsGo, pace: JobPace, by_hand: GalleryJobs) -> Self {
        let shown = [(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size), (COLUMN_FOUND, EntryFact::Modified), (COLUMN_KIND, EntryFact::Kind)];
        let derivations = DerivationWorkers::new(&GALLERY, EntryPresentation::new(shown), Arc::new(CabinetFacts), inbox.clone(), tuning);
        Self { inbox, derivations, goes, pace, by_hand, playing: BTreeMap::new(), filled: BTreeSet::new() }
    }

    fn start(&mut self, id: JobId) {
        let job = PlayedJob::new(Box::new(self.inbox.observer(id)), self.goes.score_of(id));
        match self.pace {
            JobPace::ByHand => drop(self.by_hand.locked().insert(id, job)),
            JobPace::Every(pause) => {
                let (say, hears) = channel();
                self.playing.insert(id, say);
                thread::spawn(move || play_through(job, &hears, pause));
            }
        }
    }

    fn command(&mut self, id: JobId, command: JobCommand) {
        if let Some(job) = self.by_hand.locked().get_mut(&id) {
            job.hear(command);
        } else if let Some(playing) = self.playing.get(&id) {
            // An error: it has ended, and the click was on its way.
            if playing.send(command).is_err() {
                self.playing.remove(&id);
            }
        }
    }
}

fn play_through(mut job: PlayedJob, hears: &Receiver<JobCommand>, pause: Duration) {
    while !job.has_ended() {
        match hears.recv_timeout(pause) {
            Ok(command) => job.hear(command),
            Err(RecvTimeoutError::Timeout) => drop(job.play()),
            // The app is gone, and nobody can be told anything.
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

impl EffectExecutor for GalleryExecutor {
    fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
        match effect {
            Effect::StartJob(request) => self.start(request.id),
            Effect::CommandJob { job, command } => self.command(job, command),
            Effect::DeriveFacts(request) => self.derivations.derive_facts(request),
            // No cabinet is on a disk, so each is where its path says, and there is nothing to wait for.
            Effect::FindPlaces { search, files, patience: _ } => {
                let places = files.into_iter().map(|file| Ok(DocumentPlace::as_resolved_by_the_system(file))).collect();
                self.inbox.post(Message::PlacesFound { search, places });
            }
            Effect::Derive(DerivationRequest::Present(basis)) if self.filled.insert(basis.document) => {
                // In place of the rows that these shells would be: see above.
                let batch = EVERY_CABINET.iter().zip(0..).map(|(path, number)| entry_record(number, path)).collect();
                self.derivations.submit(DerivationRequest::Ingest { basis, listing: NO_LISTING, batch });
            }
            Effect::Derive(request) => {
                if let DerivationRequest::Forget { document } = &request {
                    self.filled.remove(document);
                }
                self.derivations.submit(request);
            }
        }
    }
}

/// What the panel and Properties say.
#[derive(Debug)]
struct CabinetFacts;

impl StoreFactSource for CabinetFacts {
    fn facts(&self, _sheet: FactSheetId, basis: &FactBasis, cancelled: &AtomicBool) -> Vec<(FactId, StoredCellValue)> {
        let shown = &basis.publication.browser;
        let (mut shells, mut size) = (0, 0);
        let counted = basis.visit(cancelled, |entry| {
            // Not by whether it can be opened: a drawer that a search has emptied cannot.
            if !matches!(shown.kind(entry), Some(CellKind::Directory)) {
                shells += 1;
            }
            if let CellValue::ByteCount(bytes) = shown.cell(entry, COLUMN_SIZE) {
                size += bytes;
            }
        });
        if counted.is_err() {
            return Vec::new();
        }
        let mut facts = vec![(FACT_SHELLS, StoredCellValue::Count(shells)), (FACT_SIZE, StoredCellValue::ByteCount(size))];
        if let FactSubject::Entry(entry) = basis.subject
            && let CellValue::Text(name) = shown.cell(entry, COLUMN_NAME)
        {
            facts.push((FACT_NAME, StoredCellValue::Text(name.to_owned())));
        }
        facts
    }
}
