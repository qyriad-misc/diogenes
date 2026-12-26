//! What a view is handed about a job, and what a remote caller is told of its
//! end.
//!
//! `cargo xtask layout --check` holds this file to one rule (0012 E5): nothing
//! here names a type of the wire protocol or of the archive data. A realiser,
//! and an app with no archives, can therefore show any job.

use diogenes_ui_model::OperationId;

use crate::{DocumentId, DocumentLocation};
use crate::job::{JobControl, JobFailure, JobProgressSnapshot, JobState, JobWirePath};

/// One job, as the store knows it (0012 C8). Every facility that shows a job
/// (Plasma's tracker, a taskbar button, an `NSProgress`, a row in the window)
/// is a view of this value and holds nothing of its own.
///
/// Read it with [`StoreView::job`](crate::StoreView::job) in every
/// [`ChangeSink::apply`](crate::ChangeSink::apply); no observable announces that
/// it changed. To pause, resume or cancel, dispatch
/// [`Intent::JobControlRequested`](crate::Intent::JobControlRequested).
///
/// No ruling fixes the fields but `control_pending` (0012 C8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreJobState {
    /// The operation whose `activity` phrase titles the job (0002 D6.3): what
    /// it is doing, which may not be what was asked for (0013 C12).
    pub operation: OperationId,
    /// The document it belongs to. That document may have been closed since.
    /// `None`: it never had one (extracting without opening a window).
    pub document: Option<DocumentId>,
    /// What it works on, as it was called when the job began. For a sentence that has to name
    /// it when there is no document any more, as where a job is shown that has outlived its
    /// window (0027 item 4.1).
    pub archive: DocumentLocation,
    /// The folder it writes to, for "show in folder" affordances (0008 A6).
    pub destination: Option<JobWirePath>,
    /// What it is doing now. `Planning` until the job first says otherwise.
    pub state: JobState,
    /// The latest sample; `None` before the first.
    pub progress: Option<JobProgressSnapshot>,
    /// What someone has asked of it and it has not yet confirmed. Show it at
    /// once and in every facility: a cancel can take seconds.
    pub control_pending: Option<JobControl>,
    /// How it ended. `None` while it runs. Once set it stays, until the store forgets the
    /// job as a whole ([`StoreTuning::ended_jobs_kept`](crate::StoreTuning::ended_jobs_kept)).
    pub ending: Option<StoreJobEnding>,
}

/// How a job ended, in what a view or a script needs (0013 C11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreJobEnding {
    /// It ran to its end.
    Completed {
        /// Entries it was asked to handle and did not, skipped or failed one
        /// by one. 0 is an unqualified success; anything else must not be shown
        /// or reported as a plain one.
        entries_left_out: u64,
    },
    /// It stopped because it was asked to.
    Cancelled {
        /// What it could not remove of what it had begun, and what becomes of that: ready to show,
        /// through [`legible_text`](crate::legible_text). `None` if it left nothing, as a
        /// rule. Say it where the end is said; it is not a failure.
        left_behind: Option<String>,
    },
    /// It could not go on. The words are ready to show.
    Failed(JobFailure),
}

/// What a request from another thread came to (0011 D3; 0013 C11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationCompletion {
    /// The state changed, and that was all there was to do.
    Done,
    /// It started a job, and this is how that job ended. A job that failed is a
    /// completed *request*: read the ending.
    JobEnded(StoreJobEnding),
}
