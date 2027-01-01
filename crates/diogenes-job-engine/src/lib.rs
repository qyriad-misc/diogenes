//! The job engine: [`run_job`], the pipelines that read an archive and write
//! a destination, the planner that tells many small entries from one huge
//! one, and the primitives by which output leaves staging (0008 §2–§5).
//!
//! It knows no host and no toolkit (0008 §2). It runs every job among the
//! candidates of `diogenes-archive-candidates` ([`run_job`]), or among a set
//! a caller who knows better hands it ([`run_job_among`]) (0012 C3).
//!
//! `run` starts a job. `pipeline::control` is the state machine that supervises it on
//! the calling thread, `pipeline::stage` what its other threads work with, and `cancel`
//! how they are stopped. The work itself is `list` for a `List` job and
//! `pipeline::extract` for `Extract` and `Test`, shaped by `plan`; `commit` and
//! `destination_root` make, move and remove the files. Whatever has no body yet says so
//! when it is asked, naming the package that owns it: M5.A or M6.C (`docs/roadmap.md`).
//!
//! **"No ruling fixes this"** means here what it means in `diogenes-archive`.

mod cancel;
mod commit;
mod destination_name;
mod destination_root;
mod device;
mod list;
mod local_archive;
mod pipeline;
mod plan;
mod resolve;
mod resolved_place;
mod run;
mod sniff;

pub use commit::{
    JobArchiveCommit, JobArchiveCommitError, JobArchivePlace, JobDestination, JobDestinationEnding, JobDestinationFacts, JobDestinationReplaced, JobDestinationTree, remove_staged,
};
pub use destination_name::{
    DestinationCharacterRules, DestinationName, DestinationNameClaims, DestinationNameCollision, DestinationNameRefusal, DestinationNamingRules,
    destination_link_target, destination_name,
};
pub use destination_root::{DestinationAccess, DestinationError, DestinationRoot, DestinationSlot};
pub use device::{JobDeviceReport, device_facts, device_report};
pub use plan::{
    DefaultJobExecutionPlanner, JobDeviceAnswer, JobDeviceFacts, JobEntrySizeHistogram, JobExecutionPlanner, JobMachineFacts, JobOpenedArchiveFacts, JobOutputFacts,
    JobOutputKind, JobPlanFacts,
};
pub use resolved_place::resolved_place;
pub use run::{JobLink, run_job, run_job_among};
