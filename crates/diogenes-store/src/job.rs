//! The job vocabulary, for realisers: name job types as
//! `diogenes_store::job::…` and depend on no engine crate (0012 E4).
//!
//! This file may hold nothing but re-exports of `diogenes-job-model`, which
//! `cargo xtask layout --check` verifies; what the store itself knows of a job
//! is in `job_view` and `job_flow`.

pub use diogenes_job_model::{JobAccount, JobAccountCause, JobAccountClass, JobAccountCounts, JobAccountFate, JobAccountItem, JobAccountPart, JobEndStanding, JobInPlace};
pub use diogenes_job_model::{JobAccessGrant, JobWireOsString, JobWirePath};
pub use diogenes_job_model::{JobAmount, JobItemLabel, JobProgressSnapshot, JobTotal};
pub use diogenes_job_model::{JobCommand, JobControl};
pub use diogenes_job_model::{
    JobConflictChoice, JobConflictPolicy, JobDoubt, JobEntryFailedChoice, JobFailure, JobFailureWayPast, JobFileFacts, JobFileKind, JobPassword, JobPrompt, JobPromptAnswer,
    JobPromptQuestion, JobPromptRoute, JobPromptScope, JobRefusedName, JobRoomLacking, JobTimestamp, JobTypedName,
};
pub use diogenes_job_model::{JobId, JobPromptId};
pub use diogenes_job_model::{JobIsolation, JobIsolationReason, JobStartError};
pub use diogenes_job_model::{JobPauseOrigin, JobQueueReason, JobState, JobSyscall, JobSyscallSite};
pub use diogenes_job_model::{JobLeftBecause, JobLeftPlace, JobSweepFinding};
pub use diogenes_job_model::JobUnlistedFolderLimit;
