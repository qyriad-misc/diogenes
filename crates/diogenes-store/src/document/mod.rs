//! What the store keeps for one open document.

use std::collections::BTreeMap;

use diogenes_archive_model::{ArchiveListingSeal, ArchiveSessionFacts, BackendResolution};
use diogenes_ui_model::CollectionId;

use crate::collection::CollectionState;
use crate::job::{JobFailure, JobId};
use crate::{DocumentLocation, DocumentReach};

/// Which open document. Assigned by the store and never reused while the app
/// runs: a document closed and opened again is another one. No ruling fixes
/// this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(pub(crate) u64);

/// How far the reading of a document's contents has come: what a window must know to tell a
/// document that is empty from one that could not be read (0020 item 1).
///
/// Ask [`StoreView::listing`](crate::StoreView::listing) in every turn; like a job's state it is
/// compared and not announced. Nobody has to look among the jobs for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentListing<'a> {
    /// It is being read. What the snapshot has so far is right and not all.
    Underway {
        /// The job that reads.
        job: JobId,
    },
    /// Everything there is, is there. A snapshot without rows is of an empty document.
    Complete,
    /// Somebody stopped it. What the snapshot has is right and not all.
    Stopped,
    /// It could not be read to its end.
    ///
    /// **Do not leave an empty list to speak for this.** Show the scene's
    /// [`UnreadablePart`](diogenes_ui_model::UnreadablePart) as the plan has it, with these
    /// words.
    Failed {
        /// The job that failed. Its row, where jobs have rows, would say the same again.
        job: JobId,
        /// Why, and what can be done. Ready to show, through
        /// [`legible_text`](crate::legible_text).
        failure: &'a JobFailure,
        /// No entry was ever read, so that there is nothing to show but the failure. If `false`,
        /// the list has some of the entries, and what must be said is that it has not all.
        /// The rows may come a moment later than this.
        nothing_listed: bool,
    },
}

#[derive(Debug)]
pub(crate) struct DocumentState {
    pub location: DocumentLocation,
    pub reach: Option<DocumentReach>,
    /// Every declared collection. The definition does not say which kind of
    /// document holds which, nor a location which kind it is.
    pub collections: BTreeMap<CollectionId, CollectionState>,
    pub archive: DocumentArchiveState,
}

/// What jobs have learnt about a document's archive (0003 A14; 0014 item 5).
#[derive(Debug, Default)]
pub(crate) struct DocumentArchiveState {
    /// The latest listing, running or ended.
    pub listing: Option<JobId>,
    /// Whether any listing has yielded an entry: the snapshot keeps what an earlier one found
    /// until a later one finds something.
    pub has_entries: bool,
    /// Of the last listing that ran to its end. `None` while there is none:
    /// no job can address an entry.
    pub seal: Option<ArchiveListingSeal>,
    /// As the listing's backend observed them.
    pub facts: Option<ArchiveSessionFacts>,
    /// Of the latest job, whichever it was.
    pub resolution: Option<BackendResolution>,
}
