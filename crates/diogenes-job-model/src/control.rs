//! What a supervisor may tell a running job.

use serde::{Deserialize, Serialize};

use crate::{JobPromptAnswer, JobPromptId};

/// Everything that can be said to a job once it has started (0008 §3). It is
/// the only traffic from the host to the engine after the specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobCommand {
    /// Cooperative: stages stop at their next checkpoint. The process is
    /// never suspended, because it holds file handles (0008 §3 "Pause").
    Pause,
    Resume,
    /// Starts the cancel ladder: a token first, and only then harder means,
    /// each recorded in how the job ends (0008 §3 "Cancel ladder"). What has its final
    /// name keeps it. In a job that makes one new folder nothing has, until the end: all of
    /// it is staged, and is removed (0008 §5; 0028 item 7). So no text may promise that
    /// stopping keeps what was done.
    Cancel,
    Answer {
        prompt: JobPromptId,
        answer: JobPromptAnswer,
    },
}

/// All a tracker entry, a taskbar button or a notification can ask for. It
/// cannot spell an answer to a prompt (0012 C8), so a platform facility
/// cannot be made to give one: a question is answered where it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobControl {
    Pause,
    Resume,
    Cancel,
}

impl From<JobControl> for JobCommand {
    fn from(control: JobControl) -> Self {
        match control {
            JobControl::Pause => Self::Pause,
            JobControl::Resume => Self::Resume,
            JobControl::Cancel => Self::Cancel,
        }
    }
}
