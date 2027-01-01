//! Who carries out what `update` asks for (0003 D1.3).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use diogenes_job_host::{FilePlaceNotFound, FilePlaces, JobHost};
use diogenes_job_proto::JobArchiveHold;
use diogenes_store::backend::backend_rule_platform;
use diogenes_store::job::{JobCommand, JobId, JobWireOsString};
use diogenes_store::{
    DerivationWorkers, DocumentPlace, DocumentPlaceKnown, Effect, EffectExecutor, JobRequest, JobWorkEntries, JobWorkKind, Message, PlaceNotFound, PlaceSearchId, StoreInbox, StoreView,
};

use crate::ArchiverBackendRules;
use crate::job_preparation::{JobPreparation, JobPreparationThread, PreparedJobLine};

/// Carries out the archiver's effects: jobs through a [`JobHost`], rows through the
/// store's [`DerivationWorkers`], and where files are through [`FilePlaces`]. What comes of either arrives in the store's inbox.
///
/// It is called on the UI thread, so all it does is hand things on. Nothing here
/// touches a disk, and nothing here grows with an archive. A job's specification is built, and
/// its host called, on other threads.
#[derive(Debug)]
pub struct ArchiverEffectExecutor {
    jobs: Arc<dyn JobHost>,
    derivations: DerivationWorkers,
    inbox: StoreInbox,
    backends: Arc<ArchiverBackendRules>,
    preparing: JobPreparationThread,
    places: FilePlaces,
    /// To tell a job something. Those that have ended are let go of now and then.
    running: BTreeMap<JobId, Arc<PreparedJobLine>>,
    /// With this many it is time to. Twice what was left the last time, because looking for
    /// them goes through all, and one gesture can start hundreds of jobs.
    sweep_at: usize,
}

const FEWEST_TO_SWEEP: usize = 16;

impl ArchiverEffectExecutor {
    /// `inbox` is the one the store is made with, and `derivations` were made with.
    pub fn new(jobs: Arc<dyn JobHost>, derivations: DerivationWorkers, inbox: StoreInbox, backends: ArchiverBackendRules) -> Self {
        Self {
            jobs,
            derivations,
            inbox,
            backends: Arc::new(backends),
            preparing: JobPreparationThread::default(),
            places: FilePlaces::default(),
            running: BTreeMap::new(),
            sweep_at: FEWEST_TO_SWEEP,
        }
    }

    /// Copies what the job needs of the store's small state, which no other thread can read, and
    /// passes it on.
    fn start(&mut self, request: JobRequest, view: StoreView<'_>) {
        if self.running.len() >= self.sweep_at {
            self.running.retain(|job, _| view.is_at_work(*job));
            self.sweep_at = (2 * self.running.len()).max(FEWEST_TO_SWEEP);
        }

        let line = Arc::new(PreparedJobLine::default());
        self.running.insert(request.id, Arc::clone(&line));
        let (known, selection) = match &request.work.kind {
            // A file is listed because it may be another one now, so nothing is known of it.
            JobWorkKind::List { .. } => (None, None),
            JobWorkKind::Extract { entries, .. } => {
                let selection = match entries {
                    JobWorkEntries::All => None,
                    JobWorkEntries::Selected(selection) => Some(selection.clone()),
                };
                (request.work.document.and_then(|document| view.archive_state(document)), selection)
            }
        };
        let preparation = JobPreparation {
            known,
            held_to: request.work.document.map_or(JobArchiveHold::NoDocument, |document| held_to(view.place(document))),
            deadly: request.work.document.into_iter().flat_map(|document| view.deadly_backends(document)).collect(),
            platform: backend_rule_platform(view.platform()),
            backends: Arc::clone(&self.backends),
            jobs: Arc::clone(&self.jobs),
            observer: Arc::new(self.inbox.observer(request.id)),
            line,
            request,
            is_handed_on: false,
        };
        match selection {
            None => self.preparing.submit(preparation),
            // An error: no thread could be had, and the preparation that was dropped has said so.
            Some(selection) => drop(self.derivations.resolve(selection, move |entries| preparation.start(Some(entries)))),
        }
    }

    fn find_places(&self, search: PlaceSearchId, files: Vec<PathBuf>, patience: Duration) {
        let inbox = self.inbox.clone();
        self.places.find(files, patience, move |places| {
            let places = places.into_iter().map(|place| match place {
                Ok(path) => Ok(DocumentPlace::as_resolved_by_the_system(path)),
                Err(FilePlaceNotFound::NothingThere) => Err(PlaceNotFound::NothingThere),
                Err(FilePlaceNotFound::NoAnswerInTime) => Err(PlaceNotFound::NoAnswerInTime),
                Err(FilePlaceNotFound::Refused(words)) => Err(PlaceNotFound::Refused(words)),
            });
            inbox.post(Message::PlacesFound { search, places: places.collect() });
        });
    }

    /// Nothing for a job that has ended, still remembered here or not: the click was on its
    /// way (0012 C8).
    fn command(&self, job: JobId, command: JobCommand) {
        if let Some(running) = self.running.get(&job) {
            running.command(command);
        }
    }
}

/// What a job on a document with this place is held to.
fn held_to(place: Option<&DocumentPlaceKnown>) -> JobArchiveHold {
    let because = match place {
        Some(DocumentPlaceKnown::Found(place)) => return JobArchiveHold::To(JobWireOsString::from_os_str(place.as_path().as_os_str())),
        Some(DocumentPlaceKnown::NotFound(because)) => because.to_string(),
        // An operation waits for it (0066 section 3). A listing does not, which is held to nothing.
        Some(DocumentPlaceKnown::BeingAskedFor) => "it was still being found out where that is when the job was asked for".to_owned(),
        // Nothing takes an archive out of another yet.
        None => "it has no path of its own".to_owned(),
    };
    JobArchiveHold::PlaceNotFound { because }
}

impl EffectExecutor for ArchiverEffectExecutor {
    fn execute(&mut self, effect: Effect, view: StoreView<'_>) {
        match effect {
            Effect::StartJob(request) => self.start(request, view),
            Effect::CommandJob { job, command } => self.command(job, command),
            Effect::FindPlaces { search, files, patience } => self.find_places(search, files, patience),
            Effect::Derive(request) => self.derivations.submit(request),
            Effect::DeriveFacts(request) => self.derivations.derive_facts(request),
        }
    }
}
