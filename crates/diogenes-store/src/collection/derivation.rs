//! What derivation workers are asked for and what they answer (0003 D7). The
//! workers themselves are roadmap packages M1.G and M3.A.

use std::fmt;
use std::sync::Arc;

use diogenes_job_proto::JobEntryBatch;
use diogenes_ui_model::CollectionId;

use super::{CollectionChange, CollectionSelection, CollectionSnapshot, FilterSpec, SelectionRevision, SortSpec};
use crate::DocumentId;

/// Which request a derived snapshot answers. A new one with every change of
/// sort or filter; an answer to an older one is dropped (0003 D7.2).
///
/// Unique over all documents of a store, which is how
/// [`Message::SnapshotDerived`](crate::Message::SnapshotDerived), which names no
/// document, finds its own. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DerivationEpoch(pub(crate) u64);

/// Work for the derivation workers (0003 D1.3). They are apart from the threads
/// that do jobs, run at most one derivation per collection, and answer with
/// [`Message::SnapshotDerived`](crate::Message::SnapshotDerived) (0003 D7.3).
///
/// Ruled are `Ingest` and that a sort, a filter and a projection are asked for
/// here; no ruling fixes the shape of the last two.
#[derive(Clone)]
pub enum DerivationRequest {
    /// Turn these records into rows of the document's table and present them
    /// (0003 D3).
    Ingest {
        /// The document being listed.
        document: DocumentId,
        /// The records, in listing order. To be turned into columns and
        /// dropped.
        batch: JobEntryBatch,
    },
    /// Present the collection by this sort and filter from now on.
    Present {
        /// The document.
        document: DocumentId,
        /// Its collection.
        collection: CollectionId,
        /// What the answer must carry.
        epoch: DerivationEpoch,
        /// The order wanted.
        sort: SortSpec,
        /// The narrowing wanted.
        filter: FilterSpec,
        /// What is shown now.
        from: Arc<CollectionSnapshot>,
        /// What is selected now, to be projected onto the result.
        selection: CollectionSelection,
    },
    /// Project a newer selection onto a snapshot that is ready but was derived
    /// with an older one (0003 D6.4). Answered with `derived`, its selection
    /// replaced.
    ProjectSelection {
        /// The document.
        document: DocumentId,
        /// Its collection.
        collection: CollectionId,
        /// What the answer must carry.
        epoch: DerivationEpoch,
        /// What is waiting to be shown.
        derived: DerivedSnapshot,
        /// What is shown now.
        from: Arc<CollectionSnapshot>,
        /// What is selected now.
        selection: CollectionSelection,
    },
}

/// `Ingest` shows how many records and not the records.
impl fmt::Debug for DerivationRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ingest { document, batch } => {
                f.debug_struct("Ingest").field("document", document).field("batch", &format_args!("{} records", batch.len())).finish()
            }
            Self::Present { document, collection, epoch, sort, filter, from, selection } => f
                .debug_struct("Present")
                .field("document", document)
                .field("collection", collection)
                .field("epoch", epoch)
                .field("sort", sort)
                .field("filter", filter)
                .field("from", &from.generation())
                .field("selected", &selection.summary)
                .finish(),
            Self::ProjectSelection { document, collection, epoch, derived, from, selection } => f
                .debug_struct("ProjectSelection")
                .field("document", document)
                .field("collection", collection)
                .field("epoch", epoch)
                .field("to", &derived.snapshot.generation())
                .field("from", &from.generation())
                .field("selected", &selection.summary)
                .finish(),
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
