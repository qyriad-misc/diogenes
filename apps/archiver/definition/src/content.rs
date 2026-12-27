//! What there is to show: archives, what is in them, and the window for both.

use diogenes_ui_hints::{CollectionShape, ColumnStanding, DetailSubject, SemanticIcon};
use diogenes_ui_model::{
    AutomationClassDeclaration, AutomationSubject, BrowserSceneDeclaration, CellValueType, CollectionDeclaration, CollectionPart, ColumnAlignment, ColumnId, ContentsInDoubtPart,
    ColumnDeclaration, ColumnSort, ContentTypeDeclaration, DetailPart, DocumentKindDeclaration, DocumentWindowSharing, FactDeclaration, FactId, FactSheetDeclaration,
    FactSheetSceneDeclaration, FilterPart, FourCharCode, LocationPart, NoticePart, NounPhrase, PhraseKey, PlaceholderCondition, PlaceholderPart, Platform, PlatformSet, SceneDeclaration,
    SortDirection, UnreadablePart,
};

use crate::ids::*;

pub(crate) const DOCUMENTS: &[DocumentKindDeclaration] = &[DocumentKindDeclaration {
    noun: NounPhrase { one: PHRASE_ARCHIVE, many: PHRASE_ARCHIVES },
    content_types: &[ContentTypeDeclaration {
        uniform_type_identifier: Some("public.zip-archive"),
        extensions: &["zip"],
        ..ContentTypeDeclaration::new("application/zip")
    }],
    ..DocumentKindDeclaration::new(ARCHIVE, DocumentWindowSharing::MayShare)
}];

/// A column that whoever wants it can ask for: a quantity, unless more is said.
const fn on_request(id: ColumnId, title: PhraseKey) -> ColumnDeclaration {
    ColumnDeclaration {
        title,
        alignment: ColumnAlignment::Trailing,
        sort: ColumnSort::ByValue,
        standing: ColumnStanding::AvailableOnRequest,
        offered_on: WHERE_COLUMNS_CAN_BE_CHOSEN,
        ..ColumnDeclaration::new(id)
    }
}

pub(crate) const COLLECTIONS: &[CollectionDeclaration] = &[CollectionDeclaration {
    item: NounPhrase { one: PHRASE_FILE, many: PHRASE_FILES },
    // Folders hold files and folders.
    shape: CollectionShape::Hierarchical,
    columns: &[
        ColumnDeclaration { title: PHRASE_NAME, standing: ColumnStanding::Identifying, ..ColumnDeclaration::new(COLUMN_NAME) },
        ColumnDeclaration {
            title: PHRASE_SIZE,
            value: CellValueType::ByteCount,
            alignment: ColumnAlignment::Trailing,
            sort: ColumnSort::ByValue,
            summable: true,
            ..ColumnDeclaration::new(COLUMN_SIZE)
        },
        ColumnDeclaration {
            title: PHRASE_MODIFIED,
            value: CellValueType::Timestamp,
            sort: ColumnSort::ByValue,
            ..ColumnDeclaration::new(COLUMN_MODIFIED)
        },
        ColumnDeclaration { title: PHRASE_KIND, value: CellValueType::Kind, offered_on: WHERE_THE_KIND_HAS_A_COLUMN, ..ColumnDeclaration::new(COLUMN_KIND) },
        ColumnDeclaration { value: CellValueType::ByteCount, summable: true, ..on_request(COLUMN_PACKED_SIZE, PHRASE_PACKED_SIZE) },
        ColumnDeclaration { value: CellValueType::Ratio, ..on_request(COLUMN_RATIO, PHRASE_RATIO) },
        ColumnDeclaration { value: CellValueType::Timestamp, alignment: ColumnAlignment::Leading, ..on_request(COLUMN_CREATED, PHRASE_CREATED) },
        ColumnDeclaration { value: CellValueType::Flag, alignment: ColumnAlignment::Leading, ..on_request(COLUMN_ENCRYPTED, PHRASE_ENCRYPTED) },
        ColumnDeclaration { alignment: ColumnAlignment::Leading, sort: ColumnSort::ByCollatedText, ..on_request(COLUMN_COMMENT, PHRASE_COMMENT) },
    ],
    default_sort: (COLUMN_NAME, SortDirection::Ascending),
    ..CollectionDeclaration::new(ENTRIES)
}];

/// Not a difference between platforms, but between plans: the other two have no node yet for
/// what is said of an archive that could not be read, or that is in doubt, and a part that is
/// offered must have one (0020 item 1.1; 0024 item 3). Each platform's rule removes its own
/// absence from here, and the last one this constant.
pub(crate) const WHERE_A_REFUSAL_HAS_A_PLACE: PlatformSet = PlatformSet::of(&[Platform::Kde, Platform::Gnome]);

// The next six are no difference between platforms either. All four plans have a node for each of
// these. The realisers of GNOME and KDE lack what they need for it, and there a command would be on the screen that does
// nothing, so it is held back. The other two have no realiser, and nobody can press what is only planned. Whoever
// writes one for a platform adds that platform here, and the last one takes the constant away. That the rules
// of every platform can place all of it already is held by a test (`xtask/tests/nothing_held_back.rs`).

/// The filter, and Find, which leads to it. Roadmap packages M3.G and M3.H.
pub(crate) const WHERE_A_LIST_CAN_BE_NARROWED: PlatformSet = NO_REALISER_YET;
/// The facts beside the list, the window of properties, and what opens that. M3.G and M3.H.
pub(crate) const WHERE_FACTS_ARE_SHOWN: PlatformSet = NO_REALISER_YET;
/// What brings up the settings. M3.G and M3.H, with a storage for them.
pub(crate) const WHERE_SETTINGS_HAVE_A_PAGE: PlatformSet = NO_REALISER_YET;
/// What is said over a list for as long as something is so. M3.G and M3.H.
const WHERE_A_CONDITION_IS_TOLD: PlatformSet = NO_REALISER_YET;
/// GNOME's rule that its icon says enough of what a file is (0043 section 2) is M3.D's. Until then this column
/// would take its place there from the names.
const WHERE_THE_KIND_HAS_A_COLUMN: PlatformSet = PlatformSet::of(&[Platform::Macos, Platform::Windows, Platform::Kde]);

/// KDE's list has no menu yet to choose columns by, and Qt tells a screen reader of those that are hidden as if
/// they were there (`docs/research/kde-first-window.md`). M3.H.
const WHERE_COLUMNS_CAN_BE_CHOSEN: PlatformSet = PlatformSet::of(&[Platform::Macos, Platform::Windows, Platform::Gnome]);

const NO_REALISER_YET: PlatformSet = PlatformSet::of(&[Platform::Macos, Platform::Windows]);

/// What is known of an archive: its Properties.
///
/// Nothing on it needs the disk, since whoever answers may not look there (0025 item 5.5). How large the archive's own
/// file is, and when it was changed, the job that listed it has seen: they are of the file that was listed.
pub(crate) const SHEET_ARCHIVE: FactSheetDeclaration = FactSheetDeclaration {
    facts: &[
        fact(FACT_FORMAT, PHRASE_FORMAT, CellValueType::Text),
        // There only while something is not known, and says so of all that is missing below. A fact
        // that is absent is not shown, and would be taken for "none" (0037 item 4.5).
        fact(FACT_CONTENTS, PHRASE_CONTENTS, CellValueType::Text),
        fact(FACT_ARCHIVE_SIZE, PHRASE_ARCHIVE_SIZE, CellValueType::ByteCount),
        fact(FACT_MODIFIED, PHRASE_MODIFIED, CellValueType::Timestamp),
        fact(FACT_FILES, PHRASE_FILES, CellValueType::Count),
        fact(FACT_FOLDERS, PHRASE_FOLDERS, CellValueType::Count),
        fact(FACT_SIZE, PHRASE_UNPACKED_SIZE, CellValueType::ByteCount),
        fact(FACT_PACKED_SIZE, PHRASE_PACKED_SIZE, CellValueType::ByteCount),
        fact(FACT_RATIO, PHRASE_RATIO, CellValueType::Ratio),
        fact(FACT_METHODS, PHRASE_METHODS, CellValueType::Text),
        fact(FACT_ENCRYPTION, PHRASE_ENCRYPTION, CellValueType::Text),
        // What is odd about it and changes nothing of what is listed: no notice is raised for these
        // (0024 item 3). Each is there only if it is so.
        fact(FACT_SAME_NAMES, PHRASE_SAME_NAMES, CellValueType::Count),
        fact(FACT_SHARED_DATA, PHRASE_SHARED_DATA, CellValueType::Count),
        fact(FACT_DATA_BEFORE, PHRASE_DATA_BEFORE, CellValueType::ByteCount),
        fact(FACT_DATA_AFTER, PHRASE_DATA_AFTER, CellValueType::ByteCount),
        fact(FACT_CONTRADICTIONS, PHRASE_CONTRADICTIONS, CellValueType::Text),
    ],
    ..FactSheetDeclaration::new(SHEET_ARCHIVE_FACTS)
};

/// What is told beside the list: of what is selected, or of the archive if nothing is. One sheet for
/// both, so what only one of them has is absent for the other.
///
/// How many are selected is not on it: a heading that counts them is the platform's (0025 item 5.4).
pub(crate) const SHEET_BESIDE_THE_LIST: FactSheetDeclaration = FactSheetDeclaration {
    facts: &[
        fact(FACT_NAME, PHRASE_NAME, CellValueType::Text),
        fact(FACT_KIND, PHRASE_KIND, CellValueType::Kind),
        fact(FACT_FORMAT, PHRASE_FORMAT, CellValueType::Text),
        fact(FACT_CONTENTS, PHRASE_CONTENTS, CellValueType::Text),
        fact(FACT_ARCHIVE_SIZE, PHRASE_ARCHIVE_SIZE, CellValueType::ByteCount),
        fact(FACT_FILES, PHRASE_FILES, CellValueType::Count),
        fact(FACT_FOLDERS, PHRASE_FOLDERS, CellValueType::Count),
        fact(FACT_SIZE, PHRASE_SIZE, CellValueType::ByteCount),
        fact(FACT_PACKED_SIZE, PHRASE_PACKED_SIZE, CellValueType::ByteCount),
        fact(FACT_RATIO, PHRASE_RATIO, CellValueType::Ratio),
        fact(FACT_MODIFIED, PHRASE_MODIFIED, CellValueType::Timestamp),
        fact(FACT_CREATED, PHRASE_CREATED, CellValueType::Timestamp),
        fact(FACT_ENCRYPTED, PHRASE_ENCRYPTED, CellValueType::Flag),
        fact(FACT_COMMENT, PHRASE_COMMENT, CellValueType::Text),
    ],
    ..FactSheetDeclaration::new(SHEET_DETAILS)
};

const fn fact(id: FactId, label: PhraseKey, value: CellValueType) -> FactDeclaration {
    FactDeclaration { label, value, ..FactDeclaration::new(id) }
}

pub(crate) const SCENES: &[SceneDeclaration] = &[SceneDeclaration::Browser(BROWSER), SceneDeclaration::FactSheet(PROPERTIES)];

/// Everything that is known of an archive, to be read.
const PROPERTIES: FactSheetSceneDeclaration = FactSheetSceneDeclaration {
    document: ARCHIVE,
    detail: DetailPart { facts: SHEET_ARCHIVE_FACTS, ..DetailPart::new(PART_PROPERTIES) },
    offered_on: WHERE_FACTS_ARE_SHOWN,
    ..FactSheetSceneDeclaration::new(SCENE_PROPERTIES)
};

const BROWSER: BrowserSceneDeclaration = BrowserSceneDeclaration {
    document: ARCHIVE,
    collection: CollectionPart {
        collection: ENTRIES,
        activation: ArchiverAction::OpenEntry.id(),
        selection_actions: crate::actions::SELECTION_ACTIONS,
        ..CollectionPart::new(PART_ENTRY_LIST)
    },
    location: Some(LocationPart::new(PART_LOCATION)),
    filter: Some(FilterPart { offered_on: WHERE_A_LIST_CAN_BE_NARROWED, ..FilterPart::new(PART_FILTER) }),
    detail: Some(DetailPart {
        // As Ark's information panel (0002 "What was checked").
        describes: DetailSubject::SelectionElseDocument,
        facts: SHEET_DETAILS,
        offered_on: WHERE_FACTS_ARE_SHOWN,
        ..DetailPart::new(PART_DETAILS)
    }),
    placeholders: &[PlaceholderPart {
        shown_when: PlaceholderCondition::NoDocument,
        heading: PHRASE_NO_ARCHIVE_OPEN,
        explanation: Some(MESSAGE_NO_ARCHIVE_OPEN),
        icon: SemanticIcon::Container,
        way_out: Some(ArchiverAction::Open.id()),
        ..PlaceholderPart::new(PART_NOTHING_OPEN)
    }],
    unreadable: Some(UnreadablePart {
        heading: PHRASE_ARCHIVE_UNREADABLE,
        incomplete: PHRASE_ARCHIVE_INCOMPLETE,
        way_out: Some(ArchiverAction::Open.id()),
        way_past: Some(ArchiverAction::OpenAnyway.id()),
        offered_on: WHERE_A_REFUSAL_HAS_A_PLACE,
        ..UnreadablePart::new(PART_UNREADABLE)
    }),
    in_doubt: Some(ContentsInDoubtPart {
        described_in_more_than_one_way: MESSAGE_ARCHIVE_DESCRIBED_IN_MORE_THAN_ONE_WAY,
        opened_though_damaged: MESSAGE_ARCHIVE_OPENED_THOUGH_DAMAGED,
        offered_on: WHERE_A_REFUSAL_HAS_A_PLACE,
        ..ContentsInDoubtPart::new(PART_IN_DOUBT)
    }),
    // That an archive cannot be changed is none yet: this app can change no archive, so it would stand over
    // every one. It comes with the first that can be (roadmap package M5.D).
    notices: &[NoticePart {
        shown_when: SOME_FILES_CANNOT_BE_EXTRACTED,
        message: MESSAGE_SOME_FILES_CANNOT_BE_EXTRACTED,
        offered_on: WHERE_A_CONDITION_IS_TOLD,
        ..NoticePart::new(PART_NOT_ALL_CAN_BE_EXTRACTED)
    }],
    actions: crate::actions::BROWSER_ACTIONS,
    ..BrowserSceneDeclaration::new(SCENE_BROWSER)
};

/// The app, for its one verb to belong to. What a script can read in it is
/// roadmap milestone M4's.
pub(crate) const AUTOMATION_CLASSES: &[AutomationClassDeclaration] = &[AutomationClassDeclaration {
    represents: AutomationSubject::Application,
    name: "application",
    // Apple's own code for an application object (docs/research/macos.md).
    code: FourCharCode(*b"capp"),
    properties: &[],
    elements: &[],
    offered_on: PlatformSet::ALL,
}];
