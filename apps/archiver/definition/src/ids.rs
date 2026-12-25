//! The archiver's ids. Two families are closed enums, because each member has to
//! be answered for: an action by being declared, an operation by being handled
//! (0001 D2.1; 0002 "Consequences"). The others are plain constants.
//!
//! A wire id ends up in files users keep, so it is written out, and renaming the
//! Rust name beside it changes nothing (0001 D2.1).

use diogenes_ui_model::{
    ActionGroupId, ActionId, CollectionId, ColumnId, DocumentKindId, MessageKey, Observable, ObservableId, OperationId, ParamId, PartId, PhraseKey,
    SceneId, closed_keys,
};

closed_keys! {
    /// Every way the archiver offers something to a person.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum ArchiverAction: ActionId {
        /// Asks for an archive and shows what is in it.
        Open = "open",
        /// What "open this" means for something *in* an archive.
        OpenEntry = "open-entry",
        /// Shows what is in an archive that was refused, because it leads to several contents.
        OpenAnyway = "open-anyway",
        About = "about",
        Quit = "quit",
    }
}

closed_keys! {
    /// Everything that can be done with an archive, whoever asks.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum ArchiverOperation: OperationId {
        /// Shows what is in an archive.
        Open = "open",
        /// Opens something in an archive, as if it were not in one.
        OpenEntry = "open-entry",
        /// Lists a refused archive once more, by the reading its backend prefers.
        OpenAnyway = "open-anyway",
    }
}

pub const ARCHIVE: DocumentKindId = DocumentKindId("archive");

pub const ENTRIES: CollectionId = CollectionId("entries");
pub const COLUMN_NAME: ColumnId = ColumnId("name");
pub const COLUMN_SIZE: ColumnId = ColumnId("size");
pub const COLUMN_MODIFIED: ColumnId = ColumnId("modified");

/// The archive an operation opens.
pub const PARAM_ARCHIVE: ParamId = ParamId("archive");
/// What an operation works on, of what is in the archive.
pub const PARAM_ENTRIES: ParamId = ParamId("entries");

pub const GROUP_LIFECYCLE: ActionGroupId = ActionGroupId("lifecycle");
pub const GROUP_ENTRY: ActionGroupId = ActionGroupId("entry");
pub const GROUP_APPLICATION: ActionGroupId = ActionGroupId("application");

pub const SCENE_BROWSER: SceneId = SceneId("browser");
pub const PART_ENTRY_LIST: PartId = PartId("entry-list");
pub const PART_NOTHING_OPEN: PartId = PartId("nothing-open");
pub const PART_UNREADABLE: PartId = PartId("unreadable");
pub const PART_IN_DOUBT: PartId = PartId("in-doubt");

/// Something is selected in this archive that can be opened. Until roadmap milestone
/// M5 can open an entry, it is always false.
pub const ENTRY_CAN_BE_OPENED: Observable<bool> = Observable::new(ObservableId("entry-can-be-opened"));

/// This archive was refused, and there is a way past that (0024 item 3).
pub const ARCHIVE_CAN_BE_OPENED_ANYWAY: Observable<bool> = Observable::new(ObservableId("archive-can-be-opened-anyway"));

pub const PHRASE_ARCHIVE: PhraseKey = PhraseKey("archive");
pub const PHRASE_ARCHIVES: PhraseKey = PhraseKey("archives");
pub const PHRASE_FILE: PhraseKey = PhraseKey("file");
pub const PHRASE_FILES: PhraseKey = PhraseKey("files");
pub const PHRASE_NAME: PhraseKey = PhraseKey("name");
pub const PHRASE_SIZE: PhraseKey = PhraseKey("size");
pub const PHRASE_MODIFIED: PhraseKey = PhraseKey("modified");
pub const PHRASE_OPENING: PhraseKey = PhraseKey("opening");
pub const PHRASE_OPEN_ENTRY: PhraseKey = PhraseKey("open-entry");
pub const PHRASE_OPEN_ANYWAY: PhraseKey = PhraseKey("open-anyway");
pub const PHRASE_NO_ARCHIVE_OPEN: PhraseKey = PhraseKey("no-archive-open");
pub const PHRASE_ARCHIVE_UNREADABLE: PhraseKey = PhraseKey("archive-unreadable");
pub const PHRASE_ARCHIVE_INCOMPLETE: PhraseKey = PhraseKey("archive-incomplete");

pub const MESSAGE_NO_ARCHIVE_OPEN: MessageKey = MessageKey("no-archive-open");
pub const MESSAGE_ARCHIVE_IN_DOUBT: MessageKey = MessageKey("archive-in-doubt");
