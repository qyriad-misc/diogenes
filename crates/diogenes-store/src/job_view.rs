//! What a view is handed about a job, and what a remote caller is told of its
//! end.
//!
//! `cargo xtask layout --check` holds this file to one rule (0012 E5): nothing
//! here names a type of the wire protocol or of the archive data. A realiser,
//! and an app with no archives, can therefore show any job.

use diogenes_job_model::words::of_things_in_place;
use diogenes_ui_model::OperationId;

use crate::{DocumentId, DocumentLocation, OpenedDocument, OperationRefusal};
use crate::job::{JobAccountCounts, JobControl, JobEndStanding, JobFailure, JobInPlace, JobProgressSnapshot, JobState, JobWirePath};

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
    /// What it works on, as the request called it when the job began: not always the document's own path (0068). For a sentence that has to name
    /// it when there is no document any more, as where a job is shown that has outlived its
    /// window (0027 item 4.1). In a plan's words this is `{worked_on}`.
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
    /// How it ended. `None` while it runs. A listing has ended when it has sent every entry:
    /// what its worker still does then changes no row, nobody waits for it, and nothing that
    /// becomes of it is a failure (0037 item 4). Once set it stays, until the store forgets the
    /// job as a whole ([`StoreTuning::ended_jobs_kept`](crate::StoreTuning::ended_jobs_kept)).
    pub ending: Option<StoreJobEnding>,
    /// Somebody has closed its row ([`Intent::EndedJobPutAway`](crate::Intent::EndedJobPutAway)): no
    /// view shows such a job any more. A script can still ask about it, until it is forgotten as
    /// any other.
    pub put_away: bool,
}

/// How a job ended, in what a view or a script needs (0013 C11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreJobEnding {
    /// It ran to its end.
    Completed {
        /// Entries it was asked to handle and did not, skipped or failed one
        /// by one. 0 is an unqualified success; anything else must not be shown
        /// or reported as a plain one. For a program: a person is told by `account`, of which this
        /// is `left_out` and `kept_as_chosen` together.
        entries_left_out: u64,
        /// How many of each class did not come out as asked, whoever chose that. How loud the end is
        /// said is [`StoreJobEnding::standing`], and nobody else decides it. Which they are, and
        /// why, is in [`StoreView::job_account`](crate::StoreView::job_account).
        account: JobAccountCounts,
    },
    /// It stopped because it was asked to.
    Cancelled {
        /// What it had finished by then: whole, under its final name, and never removed by the app. No
        /// unfinished thing is among it (0070).
        in_place: JobInPlace,
        /// What it could not remove of what it had begun, and what becomes of that: ready to show,
        /// through [`legible_text`](crate::legible_text). `None` if it left nothing, as a
        /// rule. Say it where the end is said; it is not a failure.
        left_behind: Option<String>,
    },
    /// It could not go on. The words are ready to show.
    Failed(JobFailure),
}

/// What a job of an earlier run has left behind, where a person can do something about it (0033
/// section 6). It is about no document and no job of this run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreLeftover {
    /// This store's name for it.
    pub id: StoreLeftoverId,
    /// Folders in which unfinished files are, or may be.
    pub places: Vec<JobWirePath>,
    /// What becomes of them.
    pub standing: StoreLeftoverStanding,
    /// What a person can be shown: the folder *around* the first of the places that has one. A place
    /// itself may be a file, which would be opened by some application. `None`: none of those folders was
    /// there when the app looked, or can be named here, so nothing is offered that cannot be done.
    pub folder_to_show: Option<JobWirePath>,
}

/// This store's name for a [`StoreLeftover`]. Never given twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StoreLeftoverId(pub u64);

/// What becomes of something that was left behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoreLeftoverStanding {
    /// It could not be removed, and the app tries again when it next starts.
    WillTryAgain,
    /// The folders that all of them are in were not there, so nobody knows whether anything is left:
    /// the disk may not be connected. The app looks again when it next starts.
    FolderNotThere,
    /// Its folders have not been there for a long time, and nobody looks for them any more. If they
    /// come back, a person has to remove what is in them.
    GivenUp,
}

/// What a request from another thread came to (0011 D3; 0013 C11; 0029 item 3).
///
/// Not everything need have been done: ask [`all_done`](Self::all_done).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationCompletion {
    /// The state changed, and that was all there was to do.
    Done,
    /// It started a job, and this is how that job ended. A job that failed is a
    /// completed *request*: read the ending.
    JobEnded(StoreJobEnding),
    /// What became of each thing it was to be done to, in the order asked. Of everything that is
    /// opened, and also if it was one thing, or if every one was refused: so a caller reads one
    /// form.
    ForEach(Vec<OperationItemCompletion>),
}

/// What became of one of the things that were asked for in one call (0029 item 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationItemCompletion {
    /// What was asked for, as it was given. Filled in by the library. Its place in the list is its
    /// place in the call, which tells two equal paths apart.
    pub asked_for: DocumentLocation,
    /// `Created`: this item opened it. `AlreadyOpen`: it was open before this item was
    /// reached. It may have been closed since.
    pub document: OpenedDocument,
    /// How it ended.
    pub end: OperationItemEnd,
}

/// How one of several things ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationItemEnd {
    /// It is done, or was so already.
    Done,
    /// It took a job, and this is how that ended.
    JobEnded(StoreJobEnding),
    /// It was not done.
    Refused(OperationRefusal),
}

impl StoreJobEnding {
    /// How loud an end is, whichever it is. Whoever tells of one asks this, and has no `match` of their own.
    pub fn standing(&self) -> JobEndStanding {
        match self {
            Self::Completed { account, .. } => account.standing(),
            Self::Cancelled { in_place, left_behind: None } if in_place.is_nothing() => JobEndStanding::Plain,
            Self::Cancelled { .. } | Self::Failed(_) => JobEndStanding::NeedsAttention,
        }
    }

    /// The word for it on every surface that a program reads.
    fn status_word(&self) -> &'static str {
        match self {
            Self::Completed { entries_left_out: 0, .. } => "done",
            Self::Completed { .. } => "incomplete",
            Self::Cancelled { .. } => "cancelled",
            Self::Failed(_) => "failed",
        }
    }

    fn is_unqualified_success(&self) -> bool {
        matches!(self, Self::Completed { entries_left_out: 0, .. })
    }
}

impl OperationCompletion {
    /// Was everything done that was asked for? `false` if any item was refused, or any job failed,
    /// was cancelled or left entries out. The only place that decides this.
    pub fn all_done(&self) -> bool {
        match self {
            Self::Done => true,
            Self::JobEnded(ending) => ending.is_unqualified_success(),
            Self::ForEach(items) => items.iter().all(|item| match &item.end {
                OperationItemEnd::Done => true,
                OperationItemEnd::JobEnded(ending) => ending.is_unqualified_success(),
                OperationItemEnd::Refused(_) => false,
            }),
        }
    }
}

impl OperationItemCompletion {
    /// What is missing, in words: the refusal's message; the failure and its remedy; that it was
    /// cancelled, and what is there all the same; how many entries were left out. `None` if nothing is. Every endpoint says this and
    /// not its own words, beside [`asked_for`](Self::asked_for), which it need not name.
    pub fn shortfall(&self) -> Option<String> {
        let (what, more) = match &self.end {
            OperationItemEnd::Done | OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out: 0, .. }) => return None,
            OperationItemEnd::Refused(refusal) => (refusal.message.clone(), None),
            OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out: 1, .. }) => ("One item was left out.".to_owned(), None),
            OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out, .. }) => (format!("{entries_left_out} items were left out."), None),
            OperationItemEnd::JobEnded(StoreJobEnding::Cancelled { in_place, left_behind }) => {
                let more: Vec<String> = of_things_in_place(*in_place).into_iter().chain(left_behind.clone()).collect();
                ("This was cancelled.".to_owned(), (!more.is_empty()).then(|| more.join(" ")))
            }
            OperationItemEnd::JobEnded(StoreJobEnding::Failed(failure)) => (failure.what.clone(), failure.remedy.clone()),
        };
        Some(match more {
            Some(more) => format!("{what} {more}"),
            None => what,
        })
    }

    /// `done`, `incomplete`, `failed`, `cancelled` or `refused`. The same word on every surface, and
    /// for a program: a person reads [`shortfall`](Self::shortfall).
    pub fn status_word(&self) -> &'static str {
        match &self.end {
            OperationItemEnd::Done => "done",
            OperationItemEnd::JobEnded(ending) => ending.status_word(),
            OperationItemEnd::Refused(_) => "refused",
        }
    }
}
