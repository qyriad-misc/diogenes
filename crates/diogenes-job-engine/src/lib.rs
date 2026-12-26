//! The job engine: [`run_job`], the pipelines that read an archive and write
//! a destination, the planner that tells many small entries from one huge
//! one, and the primitives by which output leaves staging (0008 §2–§5).
//!
//! It knows no host and no toolkit (0008 §2). It runs every job among the
//! candidates of `diogenes-archive-candidates` ([`run_job`]), or among a set
//! a caller who knows better hands it ([`run_job_among`]) (0012 C3).
//!
//! A `List` job is written: `run` starts it, `pipeline::control` is its state
//! machine, `list` its work, on a thread of its own, and between them is
//! `pipeline::stage`. Whatever has no body yet says so when it is asked, naming the
//! package that owns it: M2.B to M2.D, M5.A or M6.C (`docs/roadmap.md`).
//!
//! **"No ruling fixes this"** means here what it means in `diogenes-archive`.

mod destination_name;
mod destination_root;
mod list;
mod local_archive;
mod pipeline;
mod plan;
mod resolve;
mod run;
mod sniff;

pub use destination_name::{
    DestinationCharacterRules, DestinationName, DestinationNameClaims, DestinationNameCollision, DestinationNameRefusal, DestinationNamingRules,
    destination_link_target, destination_name,
};
pub use destination_root::{DestinationError, DestinationRoot, DestinationSlot};
pub use plan::{
    JobDeviceAnswer, JobDeviceFacts, JobEntrySizeHistogram, JobExecutionPlanner, JobMachineFacts, JobOpenedArchiveFacts, JobOutputFacts,
    JobOutputKind, JobPlanFacts,
};
pub use run::{JobLink, run_job, run_job_among};
