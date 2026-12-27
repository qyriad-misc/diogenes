//! How a job ended: what the engine says, and what the host concludes.

use std::time::Duration;

use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, EntryPath, JobArchiveFingerprint};
use diogenes_job_model::{JobAccount, JobStartError, JobSyscallSite, JobWirePath};
use serde::{Deserialize, Serialize};

use crate::{JobDiagnostic, JobError};

/// What the engine says about itself (0008 §3). Every ending says what was
/// committed, since cancelling or failing does not undo what already has its
/// final name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(clippy::large_enum_variant, reason = "as 0008 §3 writes it; there is one per job")]
pub enum JobOutcome {
    /// It ran to its end. Not the same as "everything worked": ask
    /// [`JobCommitReport::entries_left_out`]. `account` is for a person: what did not come out as
    /// asked, and why (0033). `diagnostics` are for the log, and nothing is told from them. No other
    /// ending has an account: of those the log has what there is.
    Completed { committed: JobCommitReport, account: JobAccount, diagnostics: Vec<JobDiagnostic> },
    /// `abandoned`: threads that never came back from a system call. `debris`:
    /// what the job staged and could not remove, for the next launch to sweep
    /// up. A finished archive that a `JobError::ReplaceLeft…` tells the person
    /// to keep is therefore never in it.
    Cancelled { committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
    Failed { error: JobError, committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
}

/// What the host concludes: a superset of what any worker can say (0008 §3),
/// because a worker cannot report its own death.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(clippy::large_enum_variant, reason = "as 0008 §3 writes it; there is one per job")]
pub enum JobEnd {
    Reported(JobOutcome),
    NotStarted { error: JobStartError },
    /// It went away without an outcome. `candidate` is from the last
    /// `JobDiagnostic::BackendAttempting` the host saw, and an input to that
    /// candidate's health (0007 D4.6). `None` if the worker died before trying
    /// any, which is nobody's strike (0014 item 2). `last_entry` is from the last
    /// progress seen, so near the culprit and not proof of it. `stderr_tail` is
    /// at most the last 64 lines.
    WorkerDied { exit: JobWorkerExit, candidate: Option<BackendCandidate>, last_entry: Option<EntryPath>, stderr_tail: String },
    /// The host ended it. `staging_left` is what the host then could not
    /// remove; the journal keeps it for the next launch.
    Killed { waited: Duration, why: JobKillReason, staging_left: Option<JobStagingDebt> },
}

/// What has its final name now, and what the job learnt that outlives it. No
/// ruling fixes the whole shape; three require what it can answer (0008 A7,
/// A20; 0037 item 1).
///
/// `Default` is a job that committed nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobCommitReport {
    /// Entries committed. One that stands for a folder is, if the folder is there when the job has ended:
    /// a job that is stopped takes back those that nothing came into. Of a job whose threads were given up
    /// on, only those are counted that cannot be taken back any more: there the number says "at least",
    /// since a rename that comes back after the job was given up on is not counted either (0036 no. 34).
    pub entries: u64,
    /// Their uncompressed size.
    pub bytes: u64,
    /// Folders that this job made and that are there still, whether an entry stands for them or not.
    /// Of a job whose threads were given up on it is not known, and 0.
    pub folders: u64,
    /// See [`JobCommitReport::entries_left_out`].
    pub entries_left_out: u64,
    /// The archive as this job left it, if it changed or created it: its new
    /// modification time reaches the platform shell from here, without asking
    /// the disk (0008 A7; 0006 D2.4).
    pub archive: Option<JobArchiveFingerprint>,
    /// How the entries' own headers compared with the index: of a `List` job those of every
    /// entry, and of another those whose data it read. For the log and for scripts, which see
    /// from its end whether a zero means that there is nothing (0037 items 4.6 and 5.4).
    pub own_headers: ArchiveOwnHeaders,
}

impl JobCommitReport {
    /// Entries the job was asked to handle and did not, skipped or failed one
    /// by one (0013 C11). 0 is an unqualified success; anything else must not
    /// be shown as a plain one. A `List` job reports 0. Of a job that ran to its end it is
    /// what the account's counts come to
    /// ([`JobAccountCounts::entries_left_out`](diogenes_job_model::JobAccountCounts::entries_left_out)).
    pub fn entries_left_out(&self) -> u64 {
        self.entries_left_out
    }
}

/// A thread given up on: still inside a system call when the grace period
/// ended (0008 §3 "Cancel ladder"). In the app's own process it is still
/// there, leaking, until the call returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAbandonedWorker {
    /// The thread's name: `job-<id>/write-2`.
    pub thread: String,
    pub site: JobSyscallSite,
    /// How long it had been in that call.
    pub for_: Duration,
}

/// How a worker process went away. No ruling fixes this shape: it is what the
/// two families of operating system can say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobWorkerExit {
    /// Windows reports a crash this way too, as an `NTSTATUS` seen as `i32`:
    /// `0xC0000005` is an access violation.
    Code(i32),
    /// Unix only.
    Signal(i32),
}

/// Why the host killed a worker. No ruling fixes this shape. One variant,
/// because 0008 §3 gives the host one occasion to: rung 4 of the cancel ladder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobKillReason {
    /// Told to cancel, it had still not exited 2 s after it should have given
    /// up on its own threads.
    CancelNotHonoured,
}

/// Staging directories that are still there and should not be (0008 §3, §5):
/// the volume is unreachable, or the removal did not finish. No ruling fixes
/// this shape beyond "names the path"; plural, because a job has one staging
/// directory per destination directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobStagingDebt {
    pub directories: Vec<JobWirePath>,
}
