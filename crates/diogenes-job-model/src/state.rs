//! What a job is doing, and why it is not doing it.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{JobPromptId, JobWirePath};

/// The one thing a job is doing now (0008 §3). A state that means "no
/// progress" says why, because "it is stuck" and "it is waiting for you" ask
/// different things of the person looking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobState {
    /// Admitted by the host and not started.
    Queued { reason: JobQueueReason },
    /// Opening the archive and probing the devices, in the worker.
    Planning,
    Running,
    Paused { by: JobPauseOrigin },
    /// Parked: nothing can go on until one of `prompts` is answered. A job
    /// that has a question open and other work to do is still `Running`
    /// (0008 §3 "Prompts").
    AwaitingDecision { prompts: Vec<JobPromptId> },
    /// Nothing has progressed for `JobTuning::stall_after` and at least one
    /// thread is inside a call that may never return. Not an error and not a
    /// timeout: if the device comes back, so does the job (0008 §3 "Stall").
    Stalled { site: JobSyscallSite, stalled_for: Duration },
    Cancelling,
    /// Moving finished work out of staging to its final names (0008 §5).
    Committing,
    /// Removing what the job staged and did not commit, and the folders it made that nothing
    /// came of. A job that was told to stop says so too, when its threads have stopped; it has
    /// as long as that takes (0036 §5).
    CleaningUp,
}

/// Which of the host's limits a queued job is waiting behind (0034 item 2), each with the
/// configured number, which is for logs and scripts. The words of a view say why and not how many.
///
/// If a job waits behind several, it is the first of them in this order: `JobsAtOnce`,
/// `JobsUnfinished`, `JobsOnDestinationDevice`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobQueueReason {
    /// As many jobs of its class as may be are at work. Listings are one class, and all other jobs
    /// the other.
    JobsAtOnce { limit: u32 },
    /// As many jobs as the host allows are writing to this job's destination
    /// device, which seeks slowly or does not say.
    JobsOnDestinationDevice { limit: u32 },
    /// As many of its class as may be have begun and not ended, and some of them stand still:
    /// they are paused, wait for an answer, or are stalled.
    JobsUnfinished { limit: u32 },
}

/// Who paused a job. No ruling fixes this shape.
///
/// One variant, because a job has one way to be paused: 0008 §3 gives pause
/// to [`JobCommand`](crate::JobCommand) alone, and a command does not say who
/// sent it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobPauseOrigin {
    /// A `JobCommand::Pause` arrived.
    Command,
}

/// A call that may never return, and on what: "Write on /mnt/nas/…" (0008
/// §3). A stage names it before entering, because afterwards may not come.
/// It is what a stalled job, and a thread given up on, show the person: the
/// path is usually the answer. No ruling fixes this shape beyond that example.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobSyscallSite {
    pub call: JobSyscall,
    pub path: JobWirePath,
}

/// The kinds of blocking call a job makes on a path. Not the system calls'
/// names, which differ by platform. No ruling fixes this list; it is the
/// calls 0008 §3–§5 describe stages making.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobSyscall {
    Open,
    Read,
    Write,
    /// Listed apart because on Windows this is where a virus scanner's
    /// latency lands (0008 §4, "Close pool").
    Close,
    /// Forcing written data to the device (0008 §5 G3).
    Sync,
    Rename,
    Remove,
    CreateDirectory,
    /// Asking about a file or a device without opening its contents.
    ReadMetadata,
}
