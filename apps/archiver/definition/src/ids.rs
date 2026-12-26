//! The archiver's ids. Two families are closed enums, because each member has to
//! be answered for: an action by being declared, an operation by being handled
//! (0001 D2.1; 0002 "Consequences"). The others are plain constants.
//!
//! A wire id ends up in files users keep, so it is written out, and renaming the
//! Rust name beside it changes nothing (0001 D2.1).

use diogenes_ui_model::{
    ActionGroupId, ActionId, ChoiceId, CollectionId, ColumnId, DocumentKindId, MessageKey, Observable, ObservableId, OperationId, ParamId, PartId, PhraseKey,
    SceneId, Setting, SettingId, SettingsPageId, closed_keys,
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
        /// Takes everything out of an archive, into a folder that is asked for.
        ExtractAll = "extract-all",
        /// Takes what is selected out of an archive, to where the archive is.
        ExtractHere = "extract-here",
        /// The same, into a folder that is asked for.
        ExtractTo = "extract-to",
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
        /// Makes files of what is in an archive.
        Extract = "extract",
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
/// The folder that an operation puts files in.
pub const PARAM_DESTINATION: ParamId = ParamId("destination");

pub const GROUP_LIFECYCLE: ActionGroupId = ActionGroupId("lifecycle");
pub const GROUP_CONTENT: ActionGroupId = ActionGroupId("content");
pub const GROUP_ENTRY: ActionGroupId = ActionGroupId("entry");
pub const GROUP_APPLICATION: ActionGroupId = ActionGroupId("application");

pub const SCENE_BROWSER: SceneId = SceneId("browser");
pub const PART_ENTRY_LIST: PartId = PartId("entry-list");
pub const PART_LOCATION: PartId = PartId("location");
pub const PART_NOTHING_OPEN: PartId = PartId("nothing-open");
pub const PART_UNREADABLE: PartId = PartId("unreadable");
pub const PART_IN_DOUBT: PartId = PartId("in-doubt");

// What a person has set is stored under these ids, so a new meaning or a narrower choice is a new
// id, and none is ever renamed (0045, point 5).

pub const SETTINGS_PAGE_GENERAL: SettingsPageId = SettingsPageId("general");
/// Folders stand before everything else in a list, whatever it is sorted by.
pub const GROUP_FOLDERS_FIRST: Setting<bool> = Setting::new(SettingId("group-folders-first"));
/// What to do with an archive that a file manager hands over and that is not open yet: one of the two
/// below (0013).
pub const WHEN_A_FILE_MANAGER_OPENS: Setting<ChoiceId> = Setting::new(SettingId("when-a-file-manager-opens"));
/// Show what is in it.
pub const CHOICE_SHOW: ChoiceId = ChoiceId("show");
/// Take everything out of it, to where the archive is, and show nothing of it.
pub const CHOICE_EXTRACT_HERE: ChoiceId = ChoiceId("extract-here");

/// Entries of this archive are selected, and something can be done to them. While the archive is
/// being read, or if it could not be read to its end, nothing can: a job finds an entry by the
/// complete listing it is from (0014 item 5).
pub const ENTRIES_ARE_SELECTED: Observable<bool> = Observable::new(ObservableId("entries-are-selected"));

/// Something can come of extracting this archive: false only if nothing of it could be read (0040
/// item 8). While it is being read, and if somebody stopped that, an extraction reads it by itself.
pub const ARCHIVE_CAN_BE_EXTRACTED: Observable<bool> = Observable::new(ObservableId("archive-can-be-extracted"));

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
pub const PHRASE_DESTINATION: PhraseKey = PhraseKey("destination");
pub const PHRASE_EXTRACTING: PhraseKey = PhraseKey("extracting");
pub const PHRASE_EXTRACT: PhraseKey = PhraseKey("extract");
pub const PHRASE_EXTRACT_ALL: PhraseKey = PhraseKey("extract-all");
pub const PHRASE_EXTRACT_HERE: PhraseKey = PhraseKey("extract-here");
pub const PHRASE_EXTRACT_TO: PhraseKey = PhraseKey("extract-to");
pub const PHRASE_NO_ARCHIVE_OPEN: PhraseKey = PhraseKey("no-archive-open");
pub const PHRASE_ARCHIVE_UNREADABLE: PhraseKey = PhraseKey("archive-unreadable");
pub const PHRASE_ARCHIVE_INCOMPLETE: PhraseKey = PhraseKey("archive-incomplete");
pub const PHRASE_GENERAL: PhraseKey = PhraseKey("general");
pub const PHRASE_GROUP_FOLDERS_FIRST: PhraseKey = PhraseKey("group-folders-first");
pub const PHRASE_WHEN_A_FILE_MANAGER_OPENS: PhraseKey = PhraseKey("when-a-file-manager-opens");
pub const PHRASE_SHOW_ITS_FILES: PhraseKey = PhraseKey("show-its-files");
pub const PHRASE_EXTRACT_IT_HERE: PhraseKey = PhraseKey("extract-it-here");

pub const MESSAGE_NO_ARCHIVE_OPEN: MessageKey = MessageKey("no-archive-open");
pub const MESSAGE_ARCHIVE_DESCRIBED_IN_MORE_THAN_ONE_WAY: MessageKey = MessageKey("archive-described-in-more-than-one-way");
pub const MESSAGE_ARCHIVE_OPENED_THOUGH_DAMAGED: MessageKey = MessageKey("archive-opened-though-damaged");
pub const MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE: MessageKey = MessageKey("extracts-beside-the-archive");
pub const MESSAGE_WHEN_A_FILE_MANAGER_OPENS: MessageKey = MessageKey("when-a-file-manager-opens");
