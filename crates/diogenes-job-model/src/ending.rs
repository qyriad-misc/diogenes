//! How a job ended, whatever it was about (0052). What an archive's job says besides goes beside
//! it, in `diogenes-job-proto`: no field here has a meaning for archives alone.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::words::{of_left_behind, of_start_error};
use crate::{JobAccount, JobFailure, JobStartError, JobSyscallSite, JobWirePath};

/// What whoever does the work says about itself (0008 §3). Every ending says what was
/// committed, since cancelling or failing does not undo what already has its
/// final name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobOutcome {
    /// It ran to its end. Not the same as "everything worked": ask
    /// [`JobCommitReport::entries_left_out`]. `account` is for a person: what did not come out as
    /// asked, and why (0033). No other ending has an account: of those the log has what there is.
    Completed { committed: JobCommitReport, account: JobAccount },
    /// `abandoned`: threads that never came back from a system call. `debris`:
    /// what the job staged and could not remove, for the next launch to sweep
    /// up. Something finished that a person is told to keep is therefore never in it.
    Cancelled { committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
    /// `failure` is about the cause alone. What was left behind is added by [`JobEnd::failure`]
    /// when it is asked, since a host may change `debris` after this was said.
    Failed { failure: JobFailure, committed: JobCommitReport, abandoned: Vec<JobAbandonedWorker>, debris: Vec<JobWirePath> },
}

/// What the host concludes: a superset of what any worker can say (0008 §3),
/// because a worker cannot report its own death.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobEnd {
    Reported(JobOutcome),
    NotStarted { error: JobStartError },
    /// It went away without an outcome. `failure` is what a person is told, from whoever knows
    /// what the worker was doing. `stderr_tail` is at most the last 64 lines.
    WorkerDied { failure: JobFailure, exit: JobWorkerExit, stderr_tail: String },
    /// The host ended it. `staging_left` is what the host then could not
    /// remove; the journal keeps it for the next launch.
    Killed { waited: Duration, why: JobKillReason, staging_left: Option<JobStagingDebt> },
}

impl JobEnd {
    /// What to tell a person. `None` for an end that is not a failure: the job
    /// completed, or stopped because it was asked to.
    ///
    /// A completed job that left entries out is not a failure either; that is
    /// [`JobCommitReport::entries_left_out`]'s
    /// to say. A *killed* one is, although someone did ask it to stop: it died
    /// before it could say what it had finished, and its debris must be shown
    /// (0008 "Consequences"), which a plain "cancelled" has no room for.
    pub fn failure(&self) -> Option<JobFailure> {
        match self {
            Self::Reported(JobOutcome::Completed { .. } | JobOutcome::Cancelled { .. }) => None,
            Self::Reported(JobOutcome::Failed { failure, debris, .. }) => {
                let mut failure = failure.clone();
                if !debris.is_empty() {
                    let left_behind = of_left_behind(debris);
                    failure.remedy = Some(match failure.remedy {
                        Some(remedy) => format!("{remedy} {left_behind}"),
                        None => left_behind,
                    });
                }
                Some(failure)
            }
            Self::NotStarted { error } => Some(of_start_error(error)),
            Self::WorkerDied { failure, .. } => Some(failure.clone()),
            Self::Killed { waited, why: JobKillReason::CancelNotHonoured, staging_left } => Some(JobFailure {
                what: format!(
                    "The job did not stop when it was cancelled, and was ended after {} seconds. It could not report what it had finished.",
                    waited.as_secs()
                ),
                to: None,
                remedy: staging_left.as_ref().map(|debt| of_left_behind(&debt.directories)),
                way_past: None,
            }),
        }
    }

    /// What to tell a person of a job that stopped because it was asked to, and could not remove
    /// all it had begun (0014 Deferred 3). `None` for one that left nothing, and for every other
    /// end: a failure says it in its own words.
    pub fn left_behind(&self) -> Option<String> {
        match self {
            Self::Reported(JobOutcome::Cancelled { debris, .. }) if !debris.is_empty() => Some(of_left_behind(debris)),
            _ => None,
        }
    }
}

/// What has its final name now, in numbers. No ruling fixes the whole shape; it answers what
/// 0008 A20 asks. What an archive's job learnt of its archive is not here, and does not come here:
/// see `ArchiveJobReport` in `diogenes-job-proto` (0052).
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
}

impl JobCommitReport {
    /// Entries the job was asked to handle and did not, skipped or failed one
    /// by one (0013 C11). 0 is an unqualified success; anything else must not
    /// be shown as a plain one. A `List` job reports 0. Of a job that ran to its end it is
    /// what the account's counts come to
    /// ([`JobAccountCounts::entries_left_out`](crate::JobAccountCounts::entries_left_out)).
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JobWireOsString;

    /// A host cleans up after the outcome was said, and then says anew what is left (0052).
    #[test]
    fn what_a_failed_job_left_behind_is_told_as_it_is_when_asked() {
        let cause = JobFailure { what: "The shells do not fit.".to_owned(), to: None, remedy: Some("Take fewer.".to_owned()), way_past: None };
        let place = |name: &str| JobWirePath { os: JobWireOsString::Unix(name.into()), access_grant: None };
        let failed_leaving = |debris| JobEnd::Reported(JobOutcome::Failed { failure: cause.clone(), committed: JobCommitReport::default(), abandoned: Vec::new(), debris });

        let mut end = failed_leaving(vec![place("/first")]);
        let remedy = end.failure().and_then(|failure| failure.remedy).expect("something is left");
        assert!(remedy.starts_with("Take fewer. ") && remedy.contains("“/first”"), "{remedy}");

        let JobEnd::Reported(JobOutcome::Failed { debris, .. }) = &mut end else { unreachable!("it failed") };
        *debris = Vec::new();
        assert_eq!(end.failure(), Some(cause.clone()));
    }
}
