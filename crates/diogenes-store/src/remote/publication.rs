use std::sync::Arc;
use std::thread::ThreadId;

use diogenes_archive_model::{ArchiveOwnHeaders, ArchiveSessionFacts, JobArchiveFingerprint};

use crate::{CollectionSnapshot, DocumentId, DocumentLocation, EntryTable, SelectionRef};

/// A document as other threads may read it: whole, consistent, and as old as
/// the `Arc` that holds it (0003 D8.1).
///
/// Get it with [`StoreInbox::publication`](crate::StoreInbox::publication). Bulk
/// reads by a D-Bus, COM or scripting thread use this and never reach the UI
/// thread. A new one is published whenever a snapshot is installed, the
/// selection changes, or something else is known of the archive.
#[derive(Debug)]
pub struct DocumentPublication {
    /// Which document.
    pub document: DocumentId,
    /// Counts up with each publication of the document. That it is a plain
    /// number is fixed by no ruling.
    pub revision: u64,
    /// Where it lives.
    pub location: DocumentLocation,
    /// How far the reading of it has come. `None`: nothing has asked for it yet.
    pub listing: Option<PublishedListing>,
    /// The archive's own file, as the last complete listing found it: how large it is, and when it was changed.
    /// `None` until the archive is listed. It is the file that was listed, whatever has become of it since, and nobody
    /// has to ask a disk for it (0047, on 0025 no. 15).
    pub archive_file: Option<JobArchiveFingerprint>,
    /// What the last listing observed about the archive, as
    /// [`StoreView::session_facts`](crate::StoreView::session_facts).
    pub session: Option<Arc<ArchiveSessionFacts>>,
    /// How far the entries' own headers have been compared, as
    /// [`StoreView::own_headers`](crate::StoreView::own_headers).
    pub own_headers: Option<ArchiveOwnHeaders>,
    /// The whole listing, whatever is being shown of it.
    pub entries: Arc<EntryTable>,
    /// What the browser shows. Of a definition with several collections, the
    /// first; 0003 D8.1 speaks of one, and no ruling of more.
    pub browser: Arc<CollectionSnapshot>,
    /// What is selected in it.
    pub selection: SelectionRef,
    /// The UI thread: whoever goes through a publication is on another.
    pub(crate) published_on: ThreadId,
}

/// A [`DocumentListing`](crate::DocumentListing) without the words for a person: whether what is published is all
/// there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishedListing {
    /// It is being read. What is there so far is right and not all.
    Underway,
    /// Everything there is, is there: `entries` has all that the archive lists. This is said a moment later
    /// than [`DocumentListing::Complete`](crate::DocumentListing::Complete), when the last rows have come.
    Complete,
    /// It failed or was stopped, has more than there can be rows for, or the threads that make rows of it
    /// have failed; and nothing more will come.
    NotToItsEnd,
}
