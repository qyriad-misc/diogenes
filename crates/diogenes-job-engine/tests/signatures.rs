//! That the ruled signatures are the ruled signatures, and that a set of fakes
//! goes in through `run_job_among` (0012 C3). When roadmap package M1.I writes
//! the body, its tests replace the second of these.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use diogenes_archive::testing::ToyArchiveBackend;
use diogenes_archive::{ArchiveBackend as _, ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet};
use diogenes_archive_model::{BackendCandidate, BackendChoice, EntryPath};
use diogenes_job_engine::{
    DestinationName, DestinationNameRefusal, DestinationNamingRules, JobExecutionPlanner, JobLink, destination_name, run_job, run_job_among,
};
use diogenes_job_model::{JobCommand, JobConflictPolicy, JobId, JobPromptRoute};
use diogenes_job_proto::{JobEvent, JobKind, JobOnSupervisorLoss, JobOutcome, JobSpec, JobStagingPlan};

#[test]
fn the_signatures_are_as_ruled() {
    let _: fn(JobSpec, &mut dyn JobLink) -> JobOutcome = run_job;
    let _: fn(JobSpec, &mut dyn JobLink, &ArchiveCandidateSet) -> JobOutcome = run_job_among;
    let _: fn(&EntryPath, &DestinationNamingRules) -> Result<DestinationName, DestinationNameRefusal> = destination_name;
    fn object_safe(_: Option<&dyn JobExecutionPlanner>) {}
    object_safe(None);
}

#[test]
fn a_job_that_cannot_run_yet_says_so_and_names_who_will_write_it() {
    let toy = ToyArchiveBackend::new("toy-that-was-handed-in");
    let row = ArchiveCandidateRow { candidate: BackendCandidate::Backend(toy.id()), linkage: ArchiveCandidateLinkage::Backend(Arc::new(toy)) };
    let candidates = ArchiveCandidateSet::new(vec![row], vec![]).unwrap();
    let mut link = RecordingLink::default();

    let panic = catch_unwind(AssertUnwindSafe(|| run_job_among(probe(), &mut link, &candidates))).unwrap_err();

    let message = panic.downcast_ref::<String>().unwrap();
    assert!(message.contains("roadmap package M1.I"), "{message}");
    assert!(message.contains("toy-that-was-handed-in"), "the set reaches the engine: {message}");
    assert!(link.events.is_empty(), "nothing was pretended");
}

#[derive(Debug, Default)]
struct RecordingLink {
    events: Vec<JobEvent>,
}

impl JobLink for RecordingLink {
    fn emit(&mut self, event: JobEvent) {
        self.events.push(event);
    }

    fn poll(&mut self) -> Option<JobCommand> {
        None
    }
}

fn probe() -> JobSpec {
    JobSpec {
        id: JobId(1),
        kind: JobKind::ProbeBackends,
        backend: BackendChoice::Chain { rules: vec![], exclusions: vec![] },
        plan_overrides: Default::default(),
        staging: JobStagingPlan { directories: vec![] },
        conflicts: JobConflictPolicy::Ask,
        prompts: JobPromptRoute::Unattended,
        isolation: None,
        on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
        tuning: Default::default(),
    }
}
