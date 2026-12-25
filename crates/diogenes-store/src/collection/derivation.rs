//! What derivation workers are asked for and what they answer (0003 D7). The
//! workers themselves are roadmap packages M1.G and M3.A.

use std::fmt;
use std::sync::Arc;

use diogenes_job_proto::JobEntryBatch;
use diogenes_ui_model::CollectionId;

use super::{CollectionChange, CollectionSelection, CollectionSnapshot, FilterSpec, SelectionRevision, SortSpec};
use crate::DocumentId;
use crate::job::JobId;

/// Which request a derived snapshot answers. A new one with every change of
/// sort or filter; an answer to an older one is dropped (0003 D7.2).
///
/// Unique over all documents of a store. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DerivationEpoch(pub(crate) u64);

/// Work for the derivation workers (0003 D1.3). They are apart from the threads
/// that do jobs, run at most one derivation per collection, and answer with
/// [`Message::SnapshotDerived`](crate::Message::SnapshotDerived) (0003 D7.3).
///
/// Every request states everything that is wanted, as a [`DerivationBasis`], so
/// a worker that has fallen behind may skip to the latest one of a collection
/// (0017 item 6). Batches are the exception: each is needed.
#[derive(Clone)]
pub enum DerivationRequest {
    /// Turn these records into rows of the document's table and present them
    /// (0003 D3).
    Ingest {
        /// The collection the entries go into, and how it is to be presented.
        /// The epoch in it is the document's first until the user sorts or
        /// filters.
        basis: DerivationBasis,
        /// The job that lists. Records of another job than the last begin the
        /// table anew: the archive is being listed again.
        listing: JobId,
        /// The records, in listing order. To be turned into columns and
        /// dropped.
        batch: JobEntryBatch,
    },
    /// Present the collection by this sort and filter from now on.
    Present(DerivationBasis),
    /// Project a newer selection onto a snapshot that is ready but was derived
    /// with an older one (0003 D6.4). Answered with `derived`, its selection
    /// replaced.
    ProjectSelection {
        /// The collection, and the newer selection.
        basis: DerivationBasis,
        /// What is waiting to be shown.
        derived: DerivedSnapshot,
    },
}

/// One collection as the store has it, and as it wants it, at the moment of a
/// request: all that a worker needs and cannot read for itself (0017 item 6).
/// O(1) to make and to clone.
#[derive(Clone)]
pub struct DerivationBasis {
    /// The document.
    pub document: DocumentId,
    /// Its collection.
    pub collection: CollectionId,
    /// What the answer must carry.
    pub epoch: DerivationEpoch,
    /// The order wanted.
    pub sort: SortSpec,
    /// The narrowing wanted.
    pub filter: FilterSpec,
    /// What the store shows now. The worker's own last snapshot may be ahead of
    /// it.
    pub from: Arc<CollectionSnapshot>,
    /// What is selected in `from`, to be projected onto the result.
    pub selection: CollectionSelection,
}

/// Which snapshot and how much is selected; not the ranges.
impl fmt::Debug for DerivationBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DerivationBasis")
            .field("document", &self.document)
            .field("collection", &self.collection)
            .field("epoch", &self.epoch)
            .field("sort", &self.sort)
            .field("filter", &self.filter)
            .field("from", &self.from.generation())
            .field("selected", &self.selection.summary)
            .finish()
    }
}

/// `Ingest` shows how many records and not the records.
impl fmt::Debug for DerivationRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ingest { basis, listing, batch } => f
                .debug_struct("Ingest")
                .field("basis", basis)
                .field("listing", listing)
                .field("batch", &format_args!("{} records", batch.len()))
                .finish(),
            Self::Present(basis) => f.debug_tuple("Present").field(basis).finish(),
            Self::ProjectSelection { basis, derived } => {
                f.debug_struct("ProjectSelection").field("basis", basis).field("to", &derived.snapshot.generation()).finish()
            }
        }
    }
}

/// A new presentation, how it relates to the one before, and the selection
/// carried over to it (0003 D6.3).
#[derive(Debug, Clone)]
pub struct DerivedSnapshot {
    /// The new presentation.
    pub snapshot: Arc<CollectionSnapshot>,
    /// How it relates to the snapshot the store has installed. A worker derives
    /// each snapshot from its last, and the store installs them in order.
    pub change: CollectionChange,
    /// The selection, as rows of `snapshot`.
    pub selection: CollectionSelection,
    /// The state of the selection that this was projected from. If the user has
    /// edited it since, the snapshot waits (0003 D6.4).
    pub from_revision: SelectionRevision,
}

/// A platform's own order of names, as a sort key (0003 Deferred 1).
///
/// `key` is appended to; two keys compared byte by byte order as the platform's
/// file manager orders the two names. Called on derivation workers, once per
/// text per sort: a comparator called through FFI some 2 × 10⁷ times would be
/// too slow. Optional: without one the core's portable natural order is used
/// (roadmap M3.A).
pub trait TextCollation: Send + Sync + fmt::Debug {
    /// Appends the key of `text`.
    fn sort_key(&self, text: &str, key: &mut Vec<u8>);
}
