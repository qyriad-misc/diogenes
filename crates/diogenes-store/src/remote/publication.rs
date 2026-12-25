use std::sync::Arc;

use crate::{CollectionSnapshot, DocumentId, EntryTable, SelectionRef};

/// A document as other threads may read it: whole, consistent, and as old as
/// the `Arc` that holds it (0003 D8.1).
///
/// Get it with [`StoreInbox::publication`](crate::StoreInbox::publication). Bulk
/// reads by a D-Bus, COM or scripting thread use this and never reach the UI
/// thread. A new one is published whenever a snapshot is installed or the
/// selection changes.
#[derive(Debug)]
pub struct DocumentPublication {
    /// Which document.
    pub document: DocumentId,
    /// Counts up with each publication of the document. That it is a plain
    /// number is fixed by no ruling.
    pub revision: u64,
    /// The whole listing, whatever is being shown of it.
    pub entries: Arc<EntryTable>,
    /// What the browser shows. Of a definition with several collections, the
    /// first; 0003 D8.1 speaks of one, and no ruling of more.
    pub browser: Arc<CollectionSnapshot>,
    /// What is selected in it.
    pub selection: SelectionRef,
}
