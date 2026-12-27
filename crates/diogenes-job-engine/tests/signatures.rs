//! That the ruled signatures are the ruled signatures.

use std::path::{Path, PathBuf};

use diogenes_archive::{ArchiveCandidateSet, JobStageContext};
use diogenes_archive_model::EntryPath;
use diogenes_job_engine::{
    DestinationError, DestinationName, DestinationNameClaims, DestinationNameCollision, DestinationNameRefusal, DestinationNamingRules,
    DestinationRoot, DestinationSlot, JobExecutionPlanner, JobLink, destination_link_target, destination_name, run_job, run_job_among,
};
use diogenes_job_proto::{ArchiveJobOutcome, JobSpec};

#[test]
fn the_signatures_are_as_ruled() {
    let _: fn(JobSpec, &mut dyn JobLink) -> ArchiveJobOutcome = run_job;
    let _: fn(JobSpec, &mut dyn JobLink, &ArchiveCandidateSet) -> ArchiveJobOutcome = run_job_among;
    let _: fn(&EntryPath, &DestinationNamingRules) -> Result<DestinationName, DestinationNameRefusal> = destination_name;
    let _: fn(&DestinationName, &EntryPath, &DestinationNamingRules) -> Result<PathBuf, DestinationNameRefusal> = destination_link_target;
    let _: fn(&mut DestinationNameClaims, &DestinationName, bool, u64) -> Result<(), DestinationNameCollision> = DestinationNameClaims::claim;
    let _: fn(&Path, &JobStageContext) -> Result<DestinationRoot, DestinationError> = DestinationRoot::open;
    let _: fn(&DestinationRoot, &DestinationName, &JobStageContext) -> Result<DestinationSlot, DestinationError> = DestinationRoot::enter;
    let _: fn(&DestinationRoot, &JobStageContext) -> Result<(), DestinationError> = DestinationRoot::vet;
    fn object_safe(_: Option<&dyn JobExecutionPlanner>) {}
    object_safe(None);
}
