//! What the store keeps for one open document.

use std::collections::BTreeMap;

use diogenes_archive_model::{ArchiveListingSeal, ArchiveSessionFacts, BackendResolution};
use diogenes_ui_model::CollectionId;

use crate::collection::CollectionState;
use crate::{DocumentLocation, DocumentReach};

/// Which open document. Assigned by the store and never reused while the app
/// runs: a document closed and opened again is another one. No ruling fixes
/// this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(pub(crate) u64);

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
    /// Of the last listing that ran to its end. `None` while there is none:
    /// no job can address an entry.
    pub seal: Option<ArchiveListingSeal>,
    /// As the listing's backend observed them.
    pub facts: Option<ArchiveSessionFacts>,
    /// Of the latest job, whichever it was.
    pub resolution: Option<BackendResolution>,
}
