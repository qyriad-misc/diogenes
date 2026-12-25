//! What there is to show: archives, what is in them, and the window for both.

use diogenes_ui_hints::{ColumnStanding, SemanticIcon};
use diogenes_ui_model::{
    AutomationClassDeclaration, AutomationSubject, BrowserSceneDeclaration, CellValueType, CollectionDeclaration, CollectionPart, ColumnAlignment,
    ColumnDeclaration, ColumnSort, ContentTypeDeclaration, DocumentKindDeclaration, DocumentWindowSharing, FourCharCode, NounPhrase, PlaceholderCondition, PlaceholderPart, Platform, PlatformSet, SceneDeclaration,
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

pub(crate) const COLLECTIONS: &[CollectionDeclaration] = &[CollectionDeclaration {
    // Flat until M5: a hierarchy needs a part that says where in it one is
    // (0002 D5.3), and M1's window has only the list.
    item: NounPhrase { one: PHRASE_FILE, many: PHRASE_FILES },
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
    ],
    default_sort: (COLUMN_NAME, SortDirection::Ascending),
    ..CollectionDeclaration::new(ENTRIES)
}];

pub(crate) const SCENES: &[SceneDeclaration] = &[SceneDeclaration::Browser(BrowserSceneDeclaration {
    document: ARCHIVE,
    collection: CollectionPart {
        collection: ENTRIES,
        activation: ArchiverAction::OpenEntry.id(),
        ..CollectionPart::new(PART_ENTRY_LIST)
    },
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
        // Not a difference between platforms, but between plans: the other two have no
        // node for it yet, and a part that is offered must have one. Each platform's rule
        // (0020 item 1) removes its own absence from here, and the last one this line.
        offered_on: PlatformSet::of(&[Platform::Kde, Platform::Gnome]),
        ..UnreadablePart::new(PART_UNREADABLE)
    }),
    ..BrowserSceneDeclaration::new(SCENE_BROWSER)
})];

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
