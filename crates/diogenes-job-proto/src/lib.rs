//! The job boundary as data: the specification of a job, its one typed
//! event stream and what its end says of the archive, whether the job runs in a worker process
//! or in-process; and the `JobObserver` trait. All of the data is `Debug +
//! Clone + Serialize + Deserialize`, with no closure, `Arc` or `Instant`;
//! no I/O and no threads happen here (0008 §2–§3; 0012 C4).
//!
//! What a view or a commander reads about a job is not here but below, in
//! `diogenes-job-model`, which names no archive type. This crate depends on
//! both data crates and re-exports neither (0012 "The crates", E1).
//!
//! A job, in the order its data crosses:
//!
//! ```text
//! JobHello  <->  JobHello        each way, before anything else
//! JobSpec    ->                  once
//! JobCommand ->                  any number (diogenes-job-model)
//!            <-  JobEvent        any number; the last is Finished(ArchiveJobOutcome)
//!                ArchiveJobEnd   what the host concludes, which may be that
//!                                no outcome ever came
//! ```
//!
//! **An end has two sides.** How a job ended is a `JobEnd` of `diogenes-job-model`, which names no
//! archive, and what an archive's job learnt stands beside it, in the same message: an
//! [`ArchiveJobReport`]. A new fact about an archive goes there (0052).
//!
//! **Two builds.** The first frame each way is a [`JobHello`], and a different
//! build id ends the conversation (0008 §2). There is no protocol versioning,
//! so nothing in this crate tries to stay readable by another build, with one
//! exception: `JobHello` itself, which has to be read *before* the builds are
//! known to agree. The tests pin its bytes.
//!
//! **"No ruling fixes this shape"** means here what it means in
//! `diogenes-job-model`: a ruling names the type and does not say what is in
//! it, so it has the smallest shape its description allows.

mod diagnostic;
mod error;
mod event;
mod failure;
mod hello;
mod observer;
mod outcome;
mod plan;
mod spec;

pub use diagnostic::{DestinationApplied, DestinationApplierId, DestinationNameChange, JobDiagnostic};
pub use error::JobError;
pub use event::{EntryOwnHeaderRemark, JobEntryBatch, JobEvent, JobMakes};
pub use failure::diagnosis_of_end;
pub use hello::JobHello;
pub use observer::JobObserver;
pub use outcome::{ArchiveJobEnd, ArchiveJobEnding, ArchiveJobFindings, ArchiveJobOutcome, ArchiveJobReport};
pub use plan::{JobCommitUnit, JobDurability, JobExecutionPlan, JobPipelineShape, JobPlanOverrides, JobPlanReason};
pub use spec::{JobArchiveHold, JobKind, JobOnSupervisorLoss, JobRoomPolicy, JobSpec, JobStagedLimit, JobStagingPlan, JobTuning};
