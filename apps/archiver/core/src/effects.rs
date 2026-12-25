//! Who carries out what `update` asks for (0003 D1.3).

use std::collections::BTreeMap;
use std::sync::Arc;

use diogenes_archive_model::{ArchiveOpenOptions, ArchiveVerb, BackendChoiceRequest, choose_backend};
use diogenes_job_host::{JobHandle, JobHost};
use diogenes_job_proto::{JobKind, JobOnSupervisorLoss, JobPlanOverrides, JobSpec, JobStagingPlan, JobTuning};
use diogenes_store::backend::backend_rule_platform;
use diogenes_store::job::{JobCommand, JobConflictPolicy, JobId, JobWireOsString, JobWirePath};
use diogenes_store::{DerivationWorkers, DocumentLocation, Effect, EffectExecutor, JobRequest, JobWorkKind, StoreInbox, StoreView};

use crate::ArchiverBackendRules;

/// Carries out the archiver's effects: jobs through a [`JobHost`], rows through the
/// store's [`DerivationWorkers`]. What comes of either arrives in the store's inbox.
///
/// It is called on the UI thread, so all it does is hand things on. Nothing here
/// touches a disk, and nothing here grows with an archive.
#[derive(Debug)]
pub struct ArchiverEffectExecutor {
    jobs: Arc<dyn JobHost>,
    derivations: DerivationWorkers,
    inbox: StoreInbox,
    backends: ArchiverBackendRules,
    /// To tell a job something. Those that have ended are let go of now and then.
    running: BTreeMap<JobId, JobHandle>,
    /// With this many it is time to. Twice what was left the last time, because looking for
    /// them goes through all, and one gesture can start hundreds of jobs.
    sweep_at: usize,
}

const FEWEST_TO_SWEEP: usize = 16;

impl ArchiverEffectExecutor {
    /// `inbox` is the one the store is made with, and `derivations` were made with.
    pub fn new(jobs: Arc<dyn JobHost>, derivations: DerivationWorkers, inbox: StoreInbox, backends: ArchiverBackendRules) -> Self {
        Self { jobs, derivations, inbox, backends, running: BTreeMap::new(), sweep_at: FEWEST_TO_SWEEP }
    }

    fn start(&mut self, request: &JobRequest, view: StoreView<'_>) {
        if self.running.len() >= self.sweep_at {
            self.running.retain(|job, _| view.job(*job).is_some_and(|known| known.ending.is_none()));
            self.sweep_at = (2 * self.running.len()).max(FEWEST_TO_SWEEP);
        }
        let spec = self.specification(request, view);
        // One observer for each job: it is what says whose events they are.
        let handle = self.jobs.start(spec, Arc::new(self.inbox.observer(request.id)));
        self.running.insert(request.id, handle);
    }

    /// What the app stated, and what only this side knows: which backends may be
    /// tried, and that a listing leaves nothing on the disk.
    ///
    /// # Panics
    ///
    /// For work the app does not start yet, naming the roadmap package that will.
    fn specification(&self, JobRequest { id, work }: &JobRequest, view: StoreView<'_>) -> JobSpec {
        let archive = match &work.archive {
            DocumentLocation::File(path) => JobWirePath {
                os: JobWireOsString::from_os_str(path.as_os_str()),
                // What a sandboxed macOS app needs, and it hands no work to another
                // process yet.
                access_grant: None,
            },
            DocumentLocation::Nested { .. } => {
                unimplemented!("{id:?} is to work on an archive inside another, which is roadmap package M5.C: {work:?}")
            }
        };
        let (verb, kind) = match &work.kind {
            JobWorkKind::List { reading } => {
                (ArchiveVerb::List, JobKind::List { archive, options: ArchiveOpenOptions { reading: *reading, ..ArchiveOpenOptions::default() } })
            }
            // Its entries are to be resolved off this thread, by
            // `DerivationWorkers::resolve`, and only then is it started.
            JobWorkKind::Extract { .. } => unimplemented!("{id:?} is to extract, which is roadmap package M2.H: {work:?}"),
        };

        let request = BackendChoiceRequest { platform: backend_rule_platform(view.platform()), verb, format: None };
        let known = work.document.and_then(|document| view.archive_state(document));
        let backend = choose_backend(&request, &self.backends.rules, &self.backends.exclusions, known.as_ref());

        JobSpec {
            id: *id,
            kind,
            backend,
            plan_overrides: JobPlanOverrides::default(),
            // A listing writes nothing, so this and the next mean nothing to it.
            staging: JobStagingPlan { directories: Vec::new() },
            conflicts: JobConflictPolicy::Ask,
            prompts: work.prompts,
            // The host's to decide, and it tells the job what it decided.
            isolation: None,
            on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
            tuning: JobTuning::default(),
        }
    }

    /// Nothing for a job that has ended, with a handle still or without: the click was on its
    /// way (0012 C8).
    fn command(&self, job: JobId, command: JobCommand) {
        let Some(running) = self.running.get(&job) else { return };
        match command {
            JobCommand::Pause => running.pause(),
            JobCommand::Resume => running.resume(),
            JobCommand::Cancel => running.cancel(),
            JobCommand::Answer { prompt, answer } => running.answer(prompt, answer),
        }
    }
}

impl EffectExecutor for ArchiverEffectExecutor {
    /// # Panics
    ///
    /// For a job of a kind that no operation of the archiver starts yet: extracting
    /// (roadmap package M2.H), and anything on an archive inside another (M5.C).
    fn execute(&mut self, effect: Effect, view: StoreView<'_>) {
        match effect {
            Effect::StartJob(request) => self.start(&request, view),
            Effect::CommandJob { job, command } => self.command(job, command),
            Effect::Derive(request) => self.derivations.submit(request),
        }
    }
}
