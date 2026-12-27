//! What the store keeps for one open document.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use diogenes_archive_model::{
    ArchiveListingSeal, ArchiveOwnHeaders, ArchiveSessionFacts, BackendCandidate, BackendResolution, EntryDisagreementCounts, OwnHeaderComparisonEnd,
};
use diogenes_ui_model::CollectionId;

use crate::collection::CollectionState;
use crate::fact::WatchedParts;
use crate::job::{JobFailure, JobId};
use crate::{DocumentLocation, DocumentReach, StoredCellValue};

/// Which open document. Assigned by the store and never reused while the app
/// runs: a document closed and opened again is another one. No ruling fixes
/// this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(pub(crate) u64);

/// Which request for documents. Assigned by the store, a number for each input it serves, and
/// never reused. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpenRequestNumber(pub(crate) u64);

/// How a document came to be asked for: what a realiser needs to choose its window (0021
/// item 3), which it does with `diogenes_plan::place_document`.
///
/// The library fills it in, whoever calls
/// [`open_document`](crate::StoreUpdateScope::open_document). The store knows of no window:
/// these are the facts about the request that it alone has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentOpening {
    /// Equal for all that one request opened.
    pub request: OpenRequestNumber,
    /// The document in whose window it was asked for. It may have closed since.
    pub asked_beside: Option<DocumentId>,
    /// The document that was given up for this one: nothing of it could be read. It has left
    /// the store, and this takes its place.
    pub instead_of: Option<DocumentId>,
}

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
    /// Everything there is, was read. The last rows may come a moment later than this, so a snapshot without any
    /// is of an empty document only if [`StoreView::has_every_row`](crate::StoreView::has_every_row). The job
    /// that read it may still be comparing what the archive says twice, which changes no row
    /// ([`StoreView::own_headers`](crate::StoreView::own_headers)).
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
    pub opening: DocumentOpening,
    pub reach: Option<DocumentReach>,
    /// Every declared collection. The definition does not say which kind of
    /// document holds which, nor a location which kind it is.
    pub collections: BTreeMap<CollectionId, CollectionState>,
    pub archive: DocumentArchiveState,
    /// Those that run and serve only whoever looks at this document: they are cancelled with it.
    pub jobs: BTreeSet<JobId>,
    /// The parts of it that are in view and show facts.
    pub facts: WatchedParts,
    /// One for each declared observable, in the order declared; the app's, which are not
    /// kept here, stay as they began.
    pub observables: Vec<StoredCellValue>,
}

/// What jobs have learnt about a document's archive (0003 A14; 0014 item 5).
#[derive(Debug, Default)]
pub(crate) struct DocumentArchiveState {
    /// The latest listing, running or ended. What an earlier one still says is not heard.
    pub listing: Option<JobId>,
    /// The listing whose entries are shown, or are on their way to be. Not always the latest:
    /// the snapshot keeps what an earlier one found until a later one finds something, or ends
    /// and has found that there is nothing.
    pub entries_of: Option<JobId>,
    /// Of the last listing that has sent every entry. `None` while there is none:
    /// no job can address an entry.
    pub seal: Option<ArchiveListingSeal>,
    /// The threads that make rows of the latest listing have failed, so no more may come, and nobody who reads the
    /// document may wait for them (0047, on 0025 no. 18). Until it is listed anew.
    pub rows_have_failed: bool,
    /// As the listing's backend observed them. Of no listing whose entries are neither shown
    /// nor to come.
    pub facts: Option<Arc<ArchiveSessionFacts>>,
    /// How far that listing has come with comparing the entries' own headers. `None` until its
    /// backend is known.
    pub own_headers: Option<ArchiveOwnHeaders>,
    /// An entry's own header was found to have another name, by that listing or by a later job
    /// on its entries, or the headers cannot all be true. For good, whatever is found out
    /// afterwards (0037 item 4.2).
    pub is_told_otherwise: bool,
    /// Of the latest job, whichever it was.
    pub resolution: Option<BackendResolution>,
    /// What a worker has died of while it listed this archive (0007 D4.6). Forgotten when the
    /// application has it listed anew: somebody wants it tried once more.
    pub deadly: Vec<BackendCandidate>,
}

impl DocumentArchiveState {
    /// Its listing has found a backend. Nothing is known of the entries' own headers yet.
    pub fn is_opened(&mut self, resolution: BackendResolution) {
        self.facts = resolution.facts.clone().map(Arc::new);
        let compares = resolution.facts.as_ref().map(|facts| facts.compares_descriptions);
        self.own_headers = compares.map(|compares| match compares {
            true => ArchiveOwnHeaders::Compared { entries: 0, disagree: EntryDisagreementCounts::default(), end: OwnHeaderComparisonEnd::Underway },
            false => ArchiveOwnHeaders::NotCompared,
        });
        self.is_told_otherwise = false;
        self.resolution = Some(resolution);
    }

    /// What is known of the entries' own headers now.
    pub fn own_headers_are(&mut self, own_headers: ArchiveOwnHeaders) {
        self.is_told_otherwise |= own_headers.others_may_show_different_files();
        self.own_headers = Some(own_headers);
    }

    /// Nobody compares them any more, for this reason.
    pub fn comparing_stopped(&mut self, because: String) {
        if let Some(ArchiveOwnHeaders::Compared { end: end @ OwnHeaderComparisonEnd::Underway, .. }) = &mut self.own_headers {
            *end = OwnHeaderComparisonEnd::Stopped { because };
        }
    }
}

/// Which document is where: what an open asks of every file it names. Going through the
/// documents instead would make a gesture that opens hundreds cost the square of their number
/// (0026 item 1).
#[derive(Debug, Default)]
pub(crate) struct OpenLocations {
    /// Oldest first. Mostly one; two if a file was moved over another that is open, and then
    /// the older one answers for the place.
    documents: HashMap<DocumentLocation, Vec<DocumentId>>,
}

impl OpenLocations {
    pub fn at(&self, location: &DocumentLocation) -> Option<DocumentId> {
        self.documents.get(location)?.first().copied()
    }

    pub fn add(&mut self, location: DocumentLocation, document: DocumentId) {
        let there = self.documents.entry(location).or_default();
        there.insert(there.partition_point(|other| *other < document), document);
    }

    pub fn remove(&mut self, location: &DocumentLocation, document: DocumentId) {
        let Some(there) = self.documents.get_mut(location) else { return };
        there.retain(|other| *other != document);
        if there.is_empty() {
            self.documents.remove(location);
        }
    }
}
