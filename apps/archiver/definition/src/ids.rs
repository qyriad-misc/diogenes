//! The archiver's ids. Two families are closed enums, because each member has to
//! be answered for: an action by being declared, an operation by being handled
//! (0001 D2.1; 0002 "Consequences"). The others are plain constants.
//!
//! A wire id ends up in files users keep, so it is written out, and renaming the
//! Rust name beside it changes nothing (0001 D2.1).

use diogenes_ui_model::{
    ActionGroupId, ActionId, ChoiceId, CollectionId, ColumnId, DocumentKindId, FactId, FactSheetId, MessageKey, Observable, ObservableId, OperationId, ParamId, PartId, PhraseKey,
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
        /// Shows only the entries whose names have what is typed.
        Find = "find",
        /// Shows what is known of the archive.
        Properties = "properties",
        /// Shows what a person can set.
        Preferences = "preferences",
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
/// What sort of file it is.
pub const COLUMN_KIND: ColumnId = ColumnId("kind");
/// How much room it takes in the archive.
pub const COLUMN_PACKED_SIZE: ColumnId = ColumnId("packed-size");
/// The packed size as a part of the size.
pub const COLUMN_RATIO: ColumnId = ColumnId("ratio");
pub const COLUMN_CREATED: ColumnId = ColumnId("created");
/// Whether a password is needed for it.
pub const COLUMN_ENCRYPTED: ColumnId = ColumnId("encrypted");
/// What someone wrote about it, in the archive.
pub const COLUMN_COMMENT: ColumnId = ColumnId("comment");

/// About an archive, for its Properties.
pub const SHEET_ARCHIVE_FACTS: FactSheetId = FactSheetId("archive-facts");
/// About what is selected, or else the archive, for beside the list.
pub const SHEET_DETAILS: FactSheetId = FactSheetId("details");

// Those that a column has too are what the column says; of several entries, their sum, or nothing.
pub const FACT_NAME: FactId = FactId("name");
pub const FACT_NAME_SPELLED: FactId = FactId("name-spelled");
pub const FACT_KIND: FactId = FactId("kind");
pub const FACT_SIZE: FactId = FactId("size");
pub const FACT_PACKED_SIZE: FactId = FactId("packed-size");
pub const FACT_RATIO: FactId = FactId("ratio");
/// When it was last changed: of the archive, its own file.
pub const FACT_MODIFIED: FactId = FactId("modified");
pub const FACT_CREATED: FactId = FactId("created");
pub const FACT_ENCRYPTED: FactId = FactId("encrypted");
pub const FACT_COMMENT: FactId = FactId("comment");
/// What sort of archive: "ZIP".
pub const FACT_FORMAT: FactId = FactId("format");
/// That not everything is known yet, or never will be, and why. Absent when it is.
pub const FACT_CONTENTS: FactId = FactId("contents");
/// How large the archive's own file is. Absent until the archive is listed.
pub const FACT_ARCHIVE_SIZE: FactId = FactId("archive-size");
/// How many files the archive holds, whatever is in folders included.
pub const FACT_FILES: FactId = FactId("files");
/// How many folders there are, those too that only the names of what is in them speak of.
pub const FACT_FOLDERS: FactId = FactId("folders");
/// By which methods its files are compressed.
pub const FACT_METHODS: FactId = FactId("methods");
/// How much of it is encrypted.
pub const FACT_ENCRYPTION: FactId = FactId("encryption");
/// How many files have a name that another has too. Absent if none.
pub const FACT_SAME_NAMES: FactId = FactId("same-names");
/// How many files have their data, or part of it, in common with another. Absent if none.
pub const FACT_SHARED_DATA: FactId = FactId("shared-data");
/// How much there is in the file in front of the archive. Absent if nothing.
pub const FACT_DATA_BEFORE: FactId = FactId("data-before");
/// How much there is behind it. Absent if nothing.
pub const FACT_DATA_AFTER: FactId = FactId("data-after");
/// How far the two descriptions of each entry have been compared, and what came of it (0037 item 4.5).
/// Absent if the format has only one.
pub const FACT_CONTRADICTIONS: FactId = FactId("contradictions");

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
pub const SCENE_PROPERTIES: SceneId = SceneId("properties");
pub const PART_LOCATION: PartId = PartId("location");
pub const PART_FILTER: PartId = PartId("filter");
pub const PART_DETAILS: PartId = PartId("details");
pub const PART_PROPERTIES: PartId = PartId("properties-facts");
pub const PART_NOT_ALL_CAN_BE_EXTRACTED: PartId = PartId("not-all-can-be-extracted");
pub const PART_NOTHING_OPEN: PartId = PartId("nothing-open");
pub const PART_UNREADABLE: PartId = PartId("unreadable");
pub const PART_IN_DOUBT: PartId = PartId("in-doubt");

// What a person has set is stored under these ids, so a new meaning or a narrower choice is a new
// id, and none is ever renamed (0045, point 5).

pub const SETTINGS_PAGE_GENERAL: SettingsPageId = SettingsPageId("general");
/// Folders stand before everything else in a list, whatever it is sorted by.
pub const GROUP_FOLDERS_FIRST: Setting<bool> = Setting::new(SettingId("group-folders-first"));
/// How two names compare in a list: one of the two below (0047 item 10; 0048 section 5).
pub const ORDER_OF_NAMES: Setting<ChoiceId> = Setting::new(SettingId("order-of-names"));
/// A run of digits counts as the number it writes, so 2 comes before 10.
pub const CHOICE_NUMBERS_BY_VALUE: ChoiceId = ChoiceId("numbers-by-value");
/// Digits are characters like any other, so 10 comes before 2.
pub const CHOICE_DIGIT_BY_DIGIT: ChoiceId = ChoiceId("digit-by-digit");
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

/// There is a list of this archive to look through, or one may still come: false only if nothing of it could be read. That it can then
/// be extracted is another matter, though for now both are false at the same times.
pub const ARCHIVE_HAS_A_LIST: Observable<bool> = Observable::new(ObservableId("archive-has-a-list"));

/// This archive holds files that the app cannot unpack: encrypted ones, until roadmap milestone M6, and
/// those that are compressed by a method which it does not know.
pub const SOME_FILES_CANNOT_BE_EXTRACTED: Observable<bool> = Observable::new(ObservableId("some-files-cannot-be-extracted"));

/// Something is selected in this archive that can be opened. Until roadmap milestone
/// M5 can open an entry, it is always false.
pub const ENTRY_CAN_BE_OPENED: Observable<bool> = Observable::new(ObservableId("entry-can-be-opened"));

/// This archive was refused, and there is a way past that (0024 item 3).
pub const ARCHIVE_CAN_BE_OPENED_ANYWAY: Observable<bool> = Observable::new(ObservableId("archive-can-be-opened-anyway"));

pub const PHRASE_ARCHIVE: PhraseKey = PhraseKey("archive");
pub const PHRASE_ARCHIVES: PhraseKey = PhraseKey("archives");
pub const PHRASE_FILE: PhraseKey = PhraseKey("file");
pub const PHRASE_FILES: PhraseKey = PhraseKey("files");
pub const PHRASE_FILE_COUNT: PhraseKey = PhraseKey("file-count");
pub const PHRASE_NAME: PhraseKey = PhraseKey("name");
pub const PHRASE_NAME_SPELLED: PhraseKey = PhraseKey("name-spelled");
pub const PHRASE_SIZE: PhraseKey = PhraseKey("size");
pub const PHRASE_MODIFIED: PhraseKey = PhraseKey("modified");
pub const PHRASE_KIND: PhraseKey = PhraseKey("kind");
pub const PHRASE_PACKED_SIZE: PhraseKey = PhraseKey("packed-size");
pub const PHRASE_ARCHIVE_SIZE: PhraseKey = PhraseKey("archive-size");
pub const PHRASE_UNPACKED_SIZE: PhraseKey = PhraseKey("unpacked-size");
pub const PHRASE_RATIO: PhraseKey = PhraseKey("ratio");
pub const PHRASE_CREATED: PhraseKey = PhraseKey("created");
pub const PHRASE_ENCRYPTED: PhraseKey = PhraseKey("encrypted");
pub const PHRASE_COMMENT: PhraseKey = PhraseKey("comment");
pub const PHRASE_FORMAT: PhraseKey = PhraseKey("format");
pub const PHRASE_CONTENTS: PhraseKey = PhraseKey("contents");
pub const PHRASE_FOLDERS: PhraseKey = PhraseKey("folders");
pub const PHRASE_METHODS: PhraseKey = PhraseKey("methods");
pub const PHRASE_STORED: PhraseKey = PhraseKey("stored");
pub const PHRASE_ENCRYPTION: PhraseKey = PhraseKey("encryption");
pub const PHRASE_SAME_NAMES: PhraseKey = PhraseKey("same-names");
pub const PHRASE_SHARED_DATA: PhraseKey = PhraseKey("shared-data");
pub const PHRASE_DATA_BEFORE: PhraseKey = PhraseKey("data-before");
pub const PHRASE_DATA_AFTER: PhraseKey = PhraseKey("data-after");
pub const PHRASE_CONTRADICTIONS: PhraseKey = PhraseKey("contradictions");
pub const PHRASE_OPENING: PhraseKey = PhraseKey("opening");
pub const PHRASE_OPEN: PhraseKey = PhraseKey("open");
pub const PHRASE_OPEN_ENTRY: PhraseKey = PhraseKey("open-entry");
pub const PHRASE_OPEN_ANYWAY: PhraseKey = PhraseKey("open-anyway");
pub const PHRASE_OPEN_ENTRY_ANYWAY: PhraseKey = PhraseKey("open-entry-anyway");
pub const PHRASE_DESTINATION: PhraseKey = PhraseKey("destination");
pub const PHRASE_EXTRACTING: PhraseKey = PhraseKey("extracting");
pub const PHRASE_EXTRACT: PhraseKey = PhraseKey("extract");
pub const PHRASE_EXTRACT_ANYWAY: PhraseKey = PhraseKey("extract-anyway");
pub const PHRASE_EXTRACT_ALL: PhraseKey = PhraseKey("extract-all");
pub const PHRASE_EXTRACT_HERE: PhraseKey = PhraseKey("extract-here");
pub const PHRASE_EXTRACT_TO: PhraseKey = PhraseKey("extract-to");
pub const PHRASE_NO_ARCHIVE_OPEN: PhraseKey = PhraseKey("no-archive-open");
pub const PHRASE_ARCHIVE_UNREADABLE: PhraseKey = PhraseKey("archive-unreadable");
pub const PHRASE_ARCHIVE_INCOMPLETE: PhraseKey = PhraseKey("archive-incomplete");
pub const PHRASE_GENERAL: PhraseKey = PhraseKey("general");
pub const PHRASE_GROUP_FOLDERS_FIRST: PhraseKey = PhraseKey("group-folders-first");
pub const PHRASE_ORDER_OF_NAMES: PhraseKey = PhraseKey("order-of-names");
pub const PHRASE_NUMBERS_BY_VALUE: PhraseKey = PhraseKey("numbers-by-value");
pub const PHRASE_DIGIT_BY_DIGIT: PhraseKey = PhraseKey("digit-by-digit");
pub const PHRASE_WHEN_A_FILE_MANAGER_OPENS: PhraseKey = PhraseKey("when-a-file-manager-opens");
pub const PHRASE_SHOW_ITS_FILES: PhraseKey = PhraseKey("show-its-files");
pub const PHRASE_EXTRACT_IT_HERE: PhraseKey = PhraseKey("extract-it-here");

pub const MESSAGE_NO_ARCHIVE_OPEN: MessageKey = MessageKey("no-archive-open");
pub const MESSAGE_ARCHIVE_DESCRIBED_IN_MORE_THAN_ONE_WAY: MessageKey = MessageKey("archive-described-in-more-than-one-way");
pub const MESSAGE_ARCHIVE_OPENED_THOUGH_DAMAGED: MessageKey = MessageKey("archive-opened-though-damaged");
pub const MESSAGE_SOME_FILES_CANNOT_BE_EXTRACTED: MessageKey = MessageKey("some-files-cannot-be-extracted");
pub const MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE: MessageKey = MessageKey("extracts-beside-the-archive");
pub const MESSAGE_WHEN_A_FILE_MANAGER_OPENS: MessageKey = MessageKey("when-a-file-manager-opens");

// What a fact says where a number would not do. Whoever works the facts out fills in the arguments
// (`archiver_core::ArchiverFactSource`).
pub const MESSAGE_STILL_READING: MessageKey = MessageKey("still-reading");
pub const MESSAGE_NOT_READ_TO_ITS_END: MessageKey = MessageKey("not-read-to-its-end");
pub const MESSAGE_NOT_READ_AS_AN_ARCHIVE: MessageKey = MessageKey("not-read-as-an-archive");
pub const MESSAGE_MORE_THAN_CAN_BE: MessageKey = MessageKey("more-than-can-be");
pub const MESSAGE_NOTHING_ENCRYPTED: MessageKey = MessageKey("nothing-encrypted");
pub const MESSAGE_SOME_FILES_ENCRYPTED: MessageKey = MessageKey("some-files-encrypted");
pub const MESSAGE_NAMES_ENCRYPTED_TOO: MessageKey = MessageKey("names-encrypted-too");
pub const MESSAGE_COMPARED_SO_FAR: MessageKey = MessageKey("compared-so-far");
pub const MESSAGE_STILL_COMPARED: MessageKey = MessageKey("still-compared");
pub const MESSAGE_FOUND_AND_COMPARED_SO_FAR: MessageKey = MessageKey("found-and-compared-so-far");
pub const MESSAGE_FOUND_AT_LEAST_AND_COMPARED_SO_FAR: MessageKey = MessageKey("found-at-least-and-compared-so-far");
pub const MESSAGE_NONE_FOUND: MessageKey = MessageKey("none-found");
pub const MESSAGE_FOUND: MessageKey = MessageKey("found");
pub const MESSAGE_FOUND_AT_LEAST: MessageKey = MessageKey("found-at-least");
pub const MESSAGE_NOT_KNOWN_FOR_ALL: MessageKey = MessageKey("not-known-for-all");
pub const MESSAGE_FOUND_AND_NOT_KNOWN_FOR_ALL: MessageKey = MessageKey("found-and-not-known-for-all");
pub const MESSAGE_CANNOT_ALL_BE_TRUE: MessageKey = MessageKey("cannot-all-be-true");
