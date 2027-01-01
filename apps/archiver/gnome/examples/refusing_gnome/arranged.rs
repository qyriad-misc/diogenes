//! How the app is brought to refuse something. For both desktops: the KDE example includes this file.
//!
//! No gesture that a person can make in the shipped app is refused by its operations today: whatever cannot be done
//! has no button that can be pressed. Its answers are there all the same, for what is still to come (0030 section 7), and here
//! they are asked for. Each arrangement changes one thing that the app is given, and nothing in the app.

use std::path::PathBuf;

use archiver_core::ArchiverComposition;
use archiver_definition::ArchiverOperation;
use archiver_definition::ids::ENTRIES;
use diogenes_store::{
    DocumentId, DocumentListing, DocumentLocation, DocumentReach, Intent, Message, OpenDisposition, OpenDispositionPolicy, OperationSubject, RequestOrigin, SnapshotRow, StoreHandle,
};

/// Which of [`Arranged`] it is: the name of one.
const VARIABLE: &str = "DIOGENES_REFUSES";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arranged {
    /// What a file manager opens is to be extracted to the best place (`OpenDispositionPolicy`), which the app cannot find
    /// yet: every file that it is started with is refused, and no window opens.
    EveryFileFromOutside,
    /// Of each archive only the file itself was shared with the app, as a sandbox does, and so "Extract Here" is refused.
    /// Nothing finds that out yet.
    NoFolderBesideIt,
    /// An archive from inside the first one is dropped on its window. No window takes a drop yet.
    AnArchiveInsideOneIsDropped,
    /// The same, asked for by a script, and by a window that is put back: nobody is there to be told.
    AnArchiveInsideOneForNobody,
    /// Nothing is refused here: once the first archive is listed, a file manager has `../downloads/latest.zip` beside its folder
    /// extracted, as the verb of one will (`OperationSubject::Files`). That is meant to be a link to it (0068 Deferred 2).
    ALinkToItIsExtracted,
}

impl Arranged {
    pub fn from_environment() -> Result<Self, String> {
        let all = [Self::EveryFileFromOutside, Self::NoFolderBesideIt, Self::AnArchiveInsideOneIsDropped, Self::AnArchiveInsideOneForNobody, Self::ALinkToItIsExtracted];
        let asked = std::env::var(VARIABLE).unwrap_or_default();
        all.into_iter().find(|arranged| format!("{arranged:?}") == asked).ok_or_else(|| format!("set {VARIABLE} to one of {all:?}; it is “{asked}”"))
    }

    pub fn arrange(self, composition: &mut ArchiverComposition) {
        if self == Self::EveryFileFromOutside {
            composition.open_policy = Some(OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractSmart });
        }
    }

    /// To be called now and then, on the UI thread, until it says that all is done.
    pub fn is_done(self, store: &StoreHandle) -> bool {
        let origins: &[RequestOrigin] = match self {
            Self::EveryFileFromOutside => return true,
            Self::NoFolderBesideIt | Self::ALinkToItIsExtracted => &[],
            Self::AnArchiveInsideOneIsDropped => &[RequestOrigin::DragAndDrop],
            Self::AnArchiveInsideOneForNobody => &[RequestOrigin::Automation, RequestOrigin::Restoration],
        };
        let Some((document, inside)) = first_entry_of_the_first_document(store) else { return false };
        if self == Self::NoFolderBesideIt {
            store.inbox().post(Message::DocumentReach { document, reach: DocumentReach::SingleFileGrant });
        }
        if self == Self::ALinkToItIsExtracted
            && let Some(link) = link_to_the_first_document(store, document)
        {
            let subject = OperationSubject::Files(vec![link]);
            store.dispatch(Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject, arguments: Vec::new(), origin: RequestOrigin::FileManager });
        }
        for &origin in origins {
            store.dispatch(Intent::OpenRequested { locations: vec![inside.clone()], origin, beside: Some(document) });
        }
        true
    }
}

/// `share/backup.zip` has it in `downloads/latest.zip`.
fn link_to_the_first_document(store: &StoreHandle, document: DocumentId) -> Option<PathBuf> {
    store.with(|store| match store.view().location(document) {
        Some(DocumentLocation::File(archive)) => Some(archive.parent()?.parent()?.join("downloads").join("latest.zip")),
        _ => None,
    })
}

/// Once the first document is listed.
fn first_entry_of_the_first_document(store: &StoreHandle) -> Option<(DocumentId, DocumentLocation)> {
    store.with(|store| {
        let view = store.view();
        let document = view.documents().next().filter(|document| matches!(view.listing(*document), Some(DocumentListing::Complete)))?;
        let entry = view.snapshot(document, ENTRIES).filter(|rows| rows.child_count(None) > 0)?.child_at(None, SnapshotRow::new(0));
        Some((document, DocumentLocation::Nested { outer: document, entry }))
    })
}
