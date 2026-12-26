//! What a job says, for a crate whose tests are the job and that may not name the wire
//! protocol: a realiser (0012 E3).

use diogenes_job_proto::{JobCommitReport, JobEnd, JobEvent, JobOutcome};

use crate::Message;
use crate::job::{JobId, JobPrompt, JobPromptId, JobPromptQuestion, JobState};

/// It does something else now.
pub fn job_is(job: JobId, state: JobState) -> Message {
    Message::JobEvent { job, event: JobEvent::StateChanged(state) }
}

/// It asks this, by its own number for the question.
pub fn job_asks(job: JobId, id: JobPromptId, question: JobPromptQuestion) -> Message {
    Message::JobEvent { job, event: JobEvent::PromptRaised(JobPrompt { id, question }) }
}

/// It wants no answer to that question any more.
pub fn job_takes_back(job: JobId, id: JobPromptId) -> Message {
    Message::JobEvent { job, event: JobEvent::PromptWithdrawn(id) }
}

/// It ran to its end, and left out so many of the entries it was asked for.
pub fn job_completed(job: JobId, entries_left_out: u64) -> Message {
    let committed = JobCommitReport { entries_left_out, ..Default::default() };
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, diagnostics: vec![] }) }
}

/// It has stopped, as it was told to, and has left nothing behind.
pub fn job_cancelled(job: JobId) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: vec![], debris: vec![] }) }
}
