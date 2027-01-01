//! The job vocabulary a supervisor, a view and a commander read: job and
//! prompt ids, wire paths, commands and controls, states, progress, the
//! questions a job asks and the facts it shows about a file (0012, "The
//! crates"; C1, C5), the account of what did not come out as asked (0033),
//! and how a job ended (0052).
//!
//! A type lives here if and only if a realiser reads it through the store,
//! or a platform facility sends it, or the archive data crate must name it,
//! or any app must be able to say it, archives or not, to have a job shown,
//! **and** it names no type of `diogenes-archive-model`. Cargo proves the
//! second half: this crate has no workspace dependency (0012 E2), and
//! `cargo xtask layout --check` fails if it gains one. That is what lets a
//! realiser, and an application with no archives, show a job without
//! archive vocabulary in its closure. What only an archive's job can say of
//! its end does not compile here, and goes into `ArchiveJobReport`, beside
//! the end. An archive's fact dressed as a plain number would compile: that
//! takes a reader. Everything else that crosses the
//! worker boundary is in `diogenes-job-proto`.
//!
//! serde and std, like the other two data crates; no `Instant`, closure or
//! `Arc` (0012 C4). An `Instant` means nothing in another process, and the
//! other two cannot be sent to one; a contract that starts wanting them has
//! its boundary in the wrong place (0008, "Revisit if").
//!
//! The encoding is a contract between a build and itself: the worker ships
//! with the app, both ends compare build ids first, and there is no protocol
//! versioning (0008 §2). So fields and variants may change freely between
//! builds, and a value this build does not know is a decoding error, never a
//! default.
//!
//! **"No ruling fixes this shape"** in a doc comment marks a type (or a part
//! of one) that a ruling names without saying what is in it. It has the
//! smallest shape its description allows, and whoever first needs more of it
//! may change it (ARCHITECTURE.md G3; `docs/roadmap.md`, "seam types").
//!
//! The layer `engine` is 0012's.

mod account;
mod control;
mod ending;
mod id;
mod isolation;
mod path;
mod progress;
mod prompt;
mod state;
mod sweep;
mod unlisted_folders;
pub mod words;

pub use account::{JobAccount, JobAccountCause, JobAccountClass, JobAccountCounts, JobAccountFate, JobAccountItem, JobAccountPart, JobEndStanding};
pub use control::{JobCommand, JobControl};
pub use ending::{JobAbandonedWorker, JobCommitReport, JobEnd, JobInPlace, JobKillReason, JobOutcome, JobStagingDebt, JobWorkerExit};
pub use id::{JobId, JobPromptId};
pub use isolation::{JobIsolation, JobIsolationReason, JobStartError};
pub use path::{JobAccessGrant, JobWireOsString, JobWirePath};
pub use progress::{JobAmount, JobItemLabel, JobProgressSnapshot, JobTotal};
pub use prompt::{
    JobConflictChoice, JobConflictPolicy, JobDoubt, JobEntryFailedChoice, JobFailure, JobFailureWayPast, JobFileFacts, JobFileKind, JobPassword, JobPrompt, JobPromptAnswer,
    JobPromptQuestion, JobPromptRoute, JobPromptScope, JobRefusedName, JobRoomLacking, JobTimestamp, JobTypedName,
};
pub use state::{JobPauseOrigin, JobQueueReason, JobState, JobSyscall, JobSyscallSite, STAGING_NAME_BEGINS};
pub use sweep::{JobLeftBecause, JobLeftPlace, JobSweepFinding};
pub use unlisted_folders::JobUnlistedFolderLimit;
