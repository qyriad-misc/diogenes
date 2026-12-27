//! A toy application: a herbarium, a collection of pressed plants kept in one
//! file. It is nobody's product. It exists to use every kind of declaration
//! the vocabulary has, at least once, in one well-formed `static`.
//!
//! A crate that may depend on both `diogenes-ui-model` and `diogenes-ui-hints`
//! can use it in its own tests with
//! `#[path = "../../diogenes-ui-model/tests/toy/mod.rs"] mod toy;`.

#![allow(dead_code, reason = "each test crate that includes this uses its own part of it")]

pub mod ids;

use diogenes_ui_hints::{
    ActionGroupAbout, ActionProminence, CollectionShape, ColumnStanding, DetailSubject, OperationConsequence, OperationReversal,
    QuestionChoiceRole, SemanticIcon, ShortcutIntent, ShortcutKey, StandardActionRole,
};
use diogenes_ui_model::*;
use ids::*;

/// The herbarium, defined.
pub static HERBARIUM_APP: AppDefinition = AppDefinition {
    component: "herbarium",
    identity: AppIdentityDeclaration {
        display_name: "Herbarium",
        version: "0.0.0",
        summary: "Keep pressed plants",
        website: "https://example.org/herbarium",
        issue_tracker: "https://example.org/herbarium/issues",
        licence: "MPL-2.0",
        copyright: "© 2026 Nobody in particular",
        credits: &["Nobody in particular"],
        ..AppIdentityDeclaration::new("org.example.Herbarium")
    },
    phrases: PHRASES,
    messages: MESSAGES,
    observables: OBSERVABLES,
    documents: &[DocumentKindDeclaration {
        noun: NounPhrase { one: PHRASE_HERBARIUM, many: PHRASE_HERBARIA },
        content_types: &[ContentTypeDeclaration {
            uniform_type_identifier: Some("org.example.herbarium"),
            extensions: &["herbarium"],
            ..ContentTypeDeclaration::new("application/vnd.example.herbarium")
        }],
        commit_policy: DocumentCommitPolicy::WriteThrough,
        ..DocumentKindDeclaration::new(HERBARIUM, DocumentContents::ItsOwn, DocumentWindowSharing::MayShare)
    }],
    collections: &[SPECIMEN_COLLECTION],
    fact_sheets: &[FactSheetDeclaration {
        facts: &[
            FactDeclaration { label: PhraseKey("curator"), ..FactDeclaration::new(FACT_CURATOR) },
            FactDeclaration {
                label: PhraseKey("total-size"),
                value: CellValueType::ByteCount,
                ..FactDeclaration::new(FACT_TOTAL_SIZE)
            },
            FactDeclaration {
                label: PHRASE_SPECIMENS,
                value: CellValueType::Count,
                ..FactDeclaration::new(FactId("specimen-count"))
            },
            FactDeclaration {
                label: PhraseKey("identified"),
                value: CellValueType::Ratio,
                ..FactDeclaration::new(FactId("identified"))
            },
            FactDeclaration {
                label: PhraseKey("locked"),
                value: CellValueType::Flag,
                ..FactDeclaration::new(FactId("locked"))
            },
        ],
        ..FactSheetDeclaration::new(HERBARIUM_FACTS)
    }],
    operations: &OPERATIONS,
    groups: GROUPS,
    actions: &ACTIONS,
    app_actions: &[
        ActionRelevance { action: HerbariumAction::Open.id(), prominence: ActionProminence::InView },
        ActionRelevance { action: HerbariumAction::OpenRecent.id(), prominence: ActionProminence::InViewIfRoom },
        ActionRelevance { action: HerbariumAction::Preferences.id(), prominence: ActionProminence::Reachable },
        ActionRelevance { action: HerbariumAction::About.id(), prominence: ActionProminence::Reachable },
        ActionRelevance { action: HerbariumAction::Quit.id(), prominence: ActionProminence::Reachable },
    ],
    scenes: &[SceneDeclaration::Browser(BROWSER), SceneDeclaration::FactSheet(PROPERTIES)],
    questions: &QUESTIONS,
    settings: SettingsDeclaration {
        pages: &[EXPORT_PAGE],
        without_page: &[SettingDeclaration {
            label: PhraseKey("trusted-sources"),
            value: SettingType::Text,
            default: ParamConstant::Text(""),
            ..SettingDeclaration::new(SETTING_TRUSTED_SOURCES)
        }],
    },
    automation: AutomationDeclaration { classes: AUTOMATION_CLASSES },
};

const _: () = HERBARIUM_APP.assert_well_formed();

/// Assembles a table from a closed enum's exhaustive `declaration`
/// (0001 D2.1's "const loop over ALL").
macro_rules! declare_all {
    ($keys:ident -> $declaration:ident, $id:ident) => {{
        let mut table = [$declaration::new($id("")); $keys::ALL.len()];
        let mut index = 0;
        while index < table.len() {
            table[index] = $keys::ALL[index].declaration();
            index += 1;
        }
        table
    }};
}

const ACTIONS: [ActionDeclaration; HerbariumAction::ALL.len()] = declare_all!(HerbariumAction -> ActionDeclaration, ActionId);
const OPERATIONS: [OperationDeclaration; HerbariumOperation::ALL.len()] =
    declare_all!(HerbariumOperation -> OperationDeclaration, OperationId);
const QUESTIONS: [QuestionDeclaration; HerbariumQuestion::ALL.len()] =
    declare_all!(HerbariumQuestion -> QuestionDeclaration, QuestionId);

const OBSERVABLES: &[ObservableDeclaration] = &[
    ObservableDeclaration::new(ANYTHING_SELECTED.id(), ObservableScope::OfADocument),
    ObservableDeclaration::new(LOCKED.id(), ObservableScope::OfADocument),
    ObservableDeclaration {
        source: ObservableSource::ToggledByUser { initially: true },
        ..ObservableDeclaration::new(DETAILS_SHOWN.id(), ObservableScope::OfTheApp)
    },
    ObservableDeclaration { value: CellValueType::Timestamp, ..ObservableDeclaration::new(LAST_CHANGED, ObservableScope::OfADocument) },
];

const SPECIMEN_COLLECTION: CollectionDeclaration = CollectionDeclaration {
    item: NounPhrase { one: PHRASE_SPECIMEN, many: PHRASE_SPECIMENS },
    // Families contain genera contain species.
    shape: CollectionShape::Hierarchical,
    columns: &[
        ColumnDeclaration {
            title: PhraseKey("name"),
            standing: ColumnStanding::Identifying,
            ..ColumnDeclaration::new(COLUMN_NAME)
        },
        ColumnDeclaration {
            title: PhraseKey("scan-size"),
            value: CellValueType::ByteCount,
            alignment: ColumnAlignment::Trailing,
            sort: ColumnSort::ByValue,
            summable: true,
            ..ColumnDeclaration::new(COLUMN_SCAN_SIZE)
        },
        ColumnDeclaration {
            title: PhraseKey("collected"),
            value: CellValueType::Timestamp,
            sort: ColumnSort::ByValue,
            ..ColumnDeclaration::new(COLUMN_COLLECTED)
        },
        ColumnDeclaration {
            title: PhraseKey("kind"),
            value: CellValueType::Kind,
            sort: ColumnSort::NotSortable,
            standing: ColumnStanding::AvailableOnRequest,
            ..ColumnDeclaration::new(COLUMN_KIND)
        },
    ],
    default_sort: (COLUMN_NAME, SortDirection::Ascending),
    ..CollectionDeclaration::new(SPECIMENS)
};

impl HerbariumOperation {
    /// Exhaustive: a new operation does not compile until it is declared.
    pub const fn declaration(self) -> OperationDeclaration {
        const fn scripted(event: &[u8; 4], in_shortcuts: bool) -> OperationScripting {
            OperationScripting::Scripted {
                apple_event: AppleEventCode { class: FourCharCode(*b"Herb"), event: FourCharCode(*event) },
                in_shortcuts,
            }
        }
        const SPECIMENS_PARAM: ParamDeclaration = ParamDeclaration {
            label: PHRASE_SPECIMENS,
            value: ParamType::Entries { of: SPECIMENS },
            ..ParamDeclaration::new(PARAM_SPECIMENS)
        };

        match self {
            Self::Open => OperationDeclaration {
                params: const { &[ParamDeclaration {
                    label: PHRASE_HERBARIUM,
                    value: ParamType::ExistingFiles { many: false },
                    ..ParamDeclaration::new(PARAM_FILE)
                }] },
                consequence: OperationConsequence::Benign,
                runs: OperationRuns::AsJob { activity: PhraseKey("opening"), act: PhraseKey("open"), serves: OperationJobServes::TheDocument, doubts: OperationJobDoubts::Never },
                scripting: scripted(b"Open", false),
                ..OperationDeclaration::new(self.id())
            },
            Self::AddSpecimens => OperationDeclaration {
                verb: Some(PhraseKey("add")),
                target: OperationTarget::Document(HERBARIUM),
                params: const { &[
                    ParamDeclaration {
                        label: PhraseKey("scans"),
                        value: ParamType::ExistingFiles { many: true },
                        ..ParamDeclaration::new(PARAM_SOURCES)
                    },
                    ParamDeclaration {
                        label: PhraseKey("label"),
                        value: ParamType::Text(TextRule::EntryName),
                        default: ParamDefault::Fixed(ParamConstant::Text("Unnamed")),
                        ..ParamDeclaration::new(PARAM_LABEL)
                    },
                ] },
                consequence: OperationConsequence::Benign,
                // The herbarium is a file, and the scans go into it.
                runs: OperationRuns::AsJob {
                    // Not "Add", as on the button: what is named after it is the herbarium.
                    activity: PhraseKey("updating"),
                    act: PhraseKey("update"),
                    serves: OperationJobServes::ThePerson,
                    doubts: OperationJobDoubts::MayAsk { go_on: PhraseKey("add-anyway") },
                },
                scripting: scripted(b"AddS", true),
                ..OperationDeclaration::new(self.id())
            },
            Self::Export => OperationDeclaration {
                verb: Some(PhraseKey("export")),
                target: OperationTarget::Document(HERBARIUM),
                params: const { &[
                    SPECIMENS_PARAM,
                    ParamDeclaration {
                        label: PhraseKey("destination"),
                        value: ParamType::DestinationDirectory,
                        default: ParamDefault::Computed { described: MessageKey("exports-beside-the-herbarium") },
                        ..ParamDeclaration::new(PARAM_DESTINATION)
                    },
                    ParamDeclaration {
                        label: PhraseKey("content"),
                        value: ParamType::Choice(EXPORT_CONTENTS),
                        default: ParamDefault::Fixed(ParamConstant::Choice(HerbariumChoice::Scans.id())),
                        ..ParamDeclaration::new(PARAM_CONTENT)
                    },
                    ParamDeclaration {
                        label: PhraseKey("resolution"),
                        value: ParamType::Number { min: 72, max: 1200 },
                        default: ParamDefault::FromSetting(SETTING_RESOLUTION.id()),
                        ..ParamDeclaration::new(PARAM_RESOLUTION)
                    },
                    ParamDeclaration {
                        label: PhraseKey("with-notes"),
                        value: ParamType::Flag,
                        default: ParamDefault::FromSetting(SETTING_WITH_NOTES.id()),
                        ..ParamDeclaration::new(PARAM_WITH_NOTES)
                    },
                ] },
                consequence: OperationConsequence::Benign,
                runs: OperationRuns::AsJob {
                    activity: PhraseKey("exporting"),
                    act: PhraseKey("export"),
                    serves: OperationJobServes::ThePerson,
                    doubts: OperationJobDoubts::MayAsk { go_on: PhraseKey("export-anyway") },
                },
                scripting: scripted(b"Expt", true),
                ..OperationDeclaration::new(self.id())
            },
            Self::View => OperationDeclaration {
                target: OperationTarget::Document(HERBARIUM),
                params: &[SPECIMENS_PARAM],
                consequence: OperationConsequence::Benign,
                scripting: OperationScripting::NotScripted { reason: "it only shows a window; a script reads the item's properties" },
                ..OperationDeclaration::new(self.id())
            },
            Self::Discard => OperationDeclaration {
                target: OperationTarget::Document(HERBARIUM),
                params: &[SPECIMENS_PARAM],
                consequence: OperationConsequence::Destructive { reversal: OperationReversal::Irreversible },
                runs: OperationRuns::AsJob { activity: PhraseKey("discarding"), act: PhraseKey("discard"), serves: OperationJobServes::ThePerson, doubts: OperationJobDoubts::Never },
                scripting: scripted(b"Disc", false),
                ..OperationDeclaration::new(self.id())
            },
            Self::Unlock => OperationDeclaration {
                verb: Some(PhraseKey("unlock")),
                target: OperationTarget::Document(HERBARIUM),
                params: const { &[ParamDeclaration {
                    label: PhraseKey("password"),
                    value: ParamType::Secret,
                    ..ParamDeclaration::new(PARAM_PASSWORD)
                }] },
                consequence: OperationConsequence::Benign,
                scripting: scripted(b"Unlk", false),
                ..OperationDeclaration::new(self.id())
            },
        }
    }
}

const EXPORT_CONTENTS: &[ChoiceDeclaration] = &[
    ChoiceDeclaration { label: PhraseKey("scans"), ..ChoiceDeclaration::new(HerbariumChoice::Scans.id()) },
    ChoiceDeclaration { label: PhraseKey("labels-only"), ..ChoiceDeclaration::new(HerbariumChoice::LabelsOnly.id()) },
];

const GROUPS: &[ActionGroupDeclaration] = &[
    ActionGroupDeclaration { about: ActionGroupAbout::DocumentLifecycle, ..ActionGroupDeclaration::new(GROUP_LIFECYCLE) },
    ActionGroupDeclaration {
        about: ActionGroupAbout::DocumentContent,
        noun: Some(PHRASE_HERBARIUM),
        ..ActionGroupDeclaration::new(GROUP_HERBARIUM)
    },
    ActionGroupDeclaration {
        about: ActionGroupAbout::Selection,
        noun: Some(PHRASE_SPECIMEN),
        ..ActionGroupDeclaration::new(GROUP_SPECIMEN)
    },
    ActionGroupDeclaration { about: ActionGroupAbout::Presentation, ..ActionGroupDeclaration::new(GROUP_PRESENTATION) },
    ActionGroupDeclaration { about: ActionGroupAbout::Application, ..ActionGroupDeclaration::new(GROUP_APPLICATION) },
];

impl HerbariumAction {
    /// Exhaustive: a new action does not compile until it is declared.
    pub const fn declaration(self) -> ActionDeclaration {
        const SELECTED: ParamBindingEntry = ParamBindingEntry { param: PARAM_SPECIMENS, binding: ParamBinding::CurrentSelection };

        match self {
            Self::Open => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Open),
                group: GROUP_LIFECYCLE,
                effect: ActionEffect::Performs {
                    operation: HerbariumOperation::Open.id(),
                    bindings: &[ParamBindingEntry { param: PARAM_FILE, binding: ParamBinding::Ask }],
                },
                ..ActionDeclaration::new(self.id())
            },
            Self::OpenRecent => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::OpenRecent),
                group: GROUP_LIFECYCLE,
                effect: ActionEffect::RoleDefined,
                ..ActionDeclaration::new(self.id())
            },
            Self::Close => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Close),
                group: GROUP_LIFECYCLE,
                effect: ActionEffect::RoleDefined,
                ..ActionDeclaration::new(self.id())
            },
            Self::Quit => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Quit),
                group: GROUP_APPLICATION,
                effect: ActionEffect::RoleDefined,
                ..ActionDeclaration::new(self.id())
            },
            Self::About => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::About),
                group: GROUP_APPLICATION,
                effect: ActionEffect::Presents(Presentable::About),
                ..ActionDeclaration::new(self.id())
            },
            Self::Preferences => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Preferences),
                group: GROUP_APPLICATION,
                effect: ActionEffect::Presents(Presentable::Settings),
                ..ActionDeclaration::new(self.id())
            },
            Self::AddSpecimens => ActionDeclaration {
                naming: ActionNaming::Named {
                    phrase: PhraseKey("add-specimens"),
                    icon: SemanticIcon::Insert,
                    shortcut: Some(ShortcutIntent { primary: true, shift: true, alternate: false, key: ShortcutKey::Character('a') }),
                },
                group: GROUP_HERBARIUM,
                effect: ActionEffect::Performs {
                    operation: HerbariumOperation::AddSpecimens.id(),
                    bindings: &[
                        ParamBindingEntry { param: PARAM_SOURCES, binding: ParamBinding::Ask },
                        ParamBindingEntry { param: PARAM_LABEL, binding: ParamBinding::Default },
                    ],
                },
                enabled: ActionAvailability::InADocument,
                ..ActionDeclaration::new(self.id())
            },
            Self::ExportTo => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PhraseKey("export-to"), icon: SemanticIcon::Extract, shortcut: None },
                group: GROUP_SPECIMEN,
                effect: ActionEffect::Performs {
                    operation: HerbariumOperation::Export.id(),
                    bindings: &[SELECTED, ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask }],
                },
                enabled: ActionAvailability::When(ANYTHING_SELECTED),
                ..ActionDeclaration::new(self.id())
            },
            Self::ExportHere => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PhraseKey("export-here"), icon: SemanticIcon::Extract, shortcut: None },
                group: GROUP_SPECIMEN,
                effect: ActionEffect::Performs {
                    operation: HerbariumOperation::Export.id(),
                    bindings: &[
                        SELECTED,
                        ParamBindingEntry { param: PARAM_WITH_NOTES, binding: ParamBinding::Fixed(ParamConstant::Flag(true)) },
                    ],
                },
                enabled: ActionAvailability::When(ANYTHING_SELECTED),
                ..ActionDeclaration::new(self.id())
            },
            Self::ViewSpecimen => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PhraseKey("view-specimen"), icon: SemanticIcon::Preview, shortcut: None },
                group: GROUP_SPECIMEN,
                effect: ActionEffect::Performs { operation: HerbariumOperation::View.id(), bindings: &[SELECTED] },
                enabled: ActionAvailability::When(ANYTHING_SELECTED),
                ..ActionDeclaration::new(self.id())
            },
            Self::Discard => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Delete),
                group: GROUP_SPECIMEN,
                effect: ActionEffect::Performs { operation: HerbariumOperation::Discard.id(), bindings: &[SELECTED] },
                enabled: ActionAvailability::When(ANYTHING_SELECTED),
                ..ActionDeclaration::new(self.id())
            },
            Self::Unlock => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PhraseKey("unlock"), icon: SemanticIcon::Container, shortcut: None },
                group: GROUP_HERBARIUM,
                effect: ActionEffect::Performs {
                    operation: HerbariumOperation::Unlock.id(),
                    bindings: &[ParamBindingEntry { param: PARAM_PASSWORD, binding: ParamBinding::Ask }],
                },
                enabled: ActionAvailability::When(LOCKED),
                ..ActionDeclaration::new(self.id())
            },
            Self::Properties => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Properties),
                group: GROUP_HERBARIUM,
                effect: ActionEffect::Presents(Presentable::Scene(SCENE_PROPERTIES)),
                enabled: ActionAvailability::InADocument,
                ..ActionDeclaration::new(self.id())
            },
            Self::Find => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Find),
                group: GROUP_HERBARIUM,
                effect: ActionEffect::RoleDefined,
                ..ActionDeclaration::new(self.id())
            },
            Self::ShowDetails => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PhraseKey("show-details"), icon: SemanticIcon::Document, shortcut: None },
                group: GROUP_PRESENTATION,
                effect: ActionEffect::Toggles(DETAILS_SHOWN),
                ..ActionDeclaration::new(self.id())
            },
        }
    }
}

/// The toy with an action that is named as the way past an unreadable herbarium and nowhere
/// else (0024 item 3).
pub fn with_a_way_past() -> AppDefinition {
    let mut open_anyway = HerbariumAction::AddSpecimens.declaration();
    open_anyway.id = OPEN_ANYWAY;
    open_anyway.naming = ActionNaming::Named { phrase: PhraseKey("open-anyway"), icon: SemanticIcon::Preview, shortcut: None };
    open_anyway.effect = ActionEffect::Performs { operation: HerbariumOperation::Unlock.id(), bindings: &[] };
    let mut unlock = HerbariumOperation::Unlock.declaration();
    unlock.params = &[];
    unlock.id = OperationId("open-anyway");
    open_anyway.effect = ActionEffect::Performs { operation: unlock.id, bindings: &[] };
    unlock.scripting = OperationScripting::NotScripted { reason: "a test" };

    let mut browser = BROWSER;
    browser.unreadable.as_mut().unwrap().way_past = Some(OPEN_ANYWAY);
    AppDefinition {
        phrases: [PHRASES, &[phrase("open-anyway", "Open Anyway", "Open anyway")]].concat().leak(),
        operations: [&OPERATIONS[..], &[unlock]].concat().leak(),
        actions: [&ACTIONS[..], &[open_anyway]].concat().leak(),
        scenes: vec![SceneDeclaration::Browser(browser), SceneDeclaration::FactSheet(PROPERTIES)].leak(),
        ..HERBARIUM_APP
    }
}

const BROWSER: BrowserSceneDeclaration = BrowserSceneDeclaration {
    document: HERBARIUM,
    collection: CollectionPart {
        collection: SPECIMENS,
        activation: HerbariumAction::ViewSpecimen.id(),
        selection_actions: &[
            ActionRelevance { action: HerbariumAction::ViewSpecimen.id(), prominence: ActionProminence::InView },
            ActionRelevance { action: HerbariumAction::ExportTo.id(), prominence: ActionProminence::InViewIfRoom },
            ActionRelevance { action: HerbariumAction::ExportHere.id(), prominence: ActionProminence::Reachable },
            ActionRelevance { action: HerbariumAction::Discard.id(), prominence: ActionProminence::Reachable },
        ],
        drag_out: Some(DragOutDeclaration {
            performs: HerbariumOperation::Export.id(),
            destination: PARAM_DESTINATION,
            entries: PARAM_SPECIMENS,
            offered_on: PlatformSet::ALL,
        }),
        drop_in: Some(DropInDeclaration {
            performs: HerbariumOperation::AddSpecimens.id(),
            sources: PARAM_SOURCES,
            offered_on: PlatformSet::ALL,
        }),
        ..CollectionPart::new(PART_SPECIMENS)
    },
    location: Some(LocationPart::new(PART_LOCATION)),
    filter: Some(FilterPart::new(PART_FILTER)),
    detail: Some(DetailPart {
        describes: DetailSubject::SelectionElseDocument,
        facts: HERBARIUM_FACTS,
        ..DetailPart::new(PART_DETAILS)
    }),
    placeholders: &[PlaceholderPart {
        shown_when: PlaceholderCondition::NoDocument,
        heading: PhraseKey("nothing-open"),
        explanation: Some(MessageKey("nothing-open")),
        icon: SemanticIcon::Container,
        way_out: Some(HerbariumAction::Open.id()),
        ..PlaceholderPart::new(PART_NOTHING_OPEN)
    }],
    unreadable: Some(UnreadablePart {
        heading: PhraseKey("herbarium-unreadable"),
        incomplete: PhraseKey("herbarium-incomplete"),
        way_out: Some(HerbariumAction::Open.id()),
        ..UnreadablePart::new(PART_UNREADABLE)
    }),
    in_doubt: Some(ContentsInDoubtPart {
        described_in_more_than_one_way: MessageKey("herbarium-in-doubt"),
        opened_though_damaged: MessageKey("herbarium-though-damaged"),
        ..ContentsInDoubtPart::new(PART_IN_DOUBT)
    }),
    notices: &[NoticePart {
        shown_when: LOCKED,
        message: MessageKey("herbarium-is-locked"),
        remedy: Some(HerbariumAction::Unlock.id()),
        ..NoticePart::new(PART_LOCKED)
    }],
    hand_written: &[HandWrittenPart {
        purpose: "draws the selected specimen's scan, which no fact or column can say",
        reads: &[ANYTHING_SELECTED.id()],
        invokes: &[HerbariumAction::ViewSpecimen.id()],
        offered_on: PlatformSet::of(&[Platform::Macos, Platform::Gnome]),
        ..HandWrittenPart::new(PART_PRESSED_FLOWER)
    }],
    actions: &[
        ActionRelevance { action: HerbariumAction::AddSpecimens.id(), prominence: ActionProminence::InView },
        ActionRelevance { action: HerbariumAction::Find.id(), prominence: ActionProminence::InViewIfRoom },
        ActionRelevance { action: HerbariumAction::Properties.id(), prominence: ActionProminence::Reachable },
        ActionRelevance { action: HerbariumAction::ShowDetails.id(), prominence: ActionProminence::Reachable },
        ActionRelevance { action: HerbariumAction::Close.id(), prominence: ActionProminence::Reachable },
    ],
    ..BrowserSceneDeclaration::new(SCENE_BROWSER)
};

const PROPERTIES: FactSheetSceneDeclaration = FactSheetSceneDeclaration {
    document: HERBARIUM,
    detail: DetailPart { facts: HERBARIUM_FACTS, ..DetailPart::new(PART_PROPERTIES) },
    actions: &[ActionRelevance { action: HerbariumAction::Close.id(), prominence: ActionProminence::Reachable }],
    ..FactSheetSceneDeclaration::new(SCENE_PROPERTIES)
};

impl HerbariumQuestion {
    /// Exhaustive: a new question does not compile until it is declared.
    pub const fn declaration(self) -> QuestionDeclaration {
        match self {
            Self::UnknownSpecies => QuestionDeclaration {
                heading: PhraseKey("keep-unknown-species"),
                body: Some(MessageKey("unknown-species")),
                choices: const { &[
                    QuestionChoiceDeclaration {
                        label: PhraseKey("keep-as-unknown"),
                        role: QuestionChoiceRole::Proceed,
                        ..QuestionChoiceDeclaration::new(HerbariumChoice::KeepAsUnknown.id())
                    },
                    QuestionChoiceDeclaration {
                        label: PhraseKey("drop-specimens"),
                        role: QuestionChoiceRole::ProceedDestructively,
                        ..QuestionChoiceDeclaration::new(HerbariumChoice::DropSpecimens.id())
                    },
                    QuestionChoiceDeclaration {
                        label: PhraseKey("cancel-adding"),
                        role: QuestionChoiceRole::Cancel,
                        ..QuestionChoiceDeclaration::new(HerbariumChoice::CancelAdding.id())
                    },
                ] },
                if_dismissed: HerbariumChoice::CancelAdding.id(),
                ..QuestionDeclaration::new(self.id())
            },
        }
    }
}

const EXPORT_PAGE: SettingsPageDeclaration = SettingsPageDeclaration {
    title: PhraseKey("exporting"),
    icon: SemanticIcon::Extract,
    groups: &[
        SettingsGroupDeclaration {
            title: Some(PhraseKey("scans")),
            settings: &[
                SettingDeclaration {
                    label: PhraseKey("resolution"),
                    explanation: Some(MessageKey("resolution")),
                    value: SettingType::Number { min: 72, max: 1200 },
                    default: ParamConstant::Number(300),
                    ..SettingDeclaration::new(SETTING_RESOLUTION.id())
                },
                SettingDeclaration { label: PhraseKey("with-notes"), ..SettingDeclaration::new(SETTING_WITH_NOTES.id()) },
            ],
            offered_on: PlatformSet::ALL,
        },
        SettingsGroupDeclaration {
            title: None,
            settings: &[
                SettingDeclaration {
                    label: PhraseKey("content"),
                    value: SettingType::Choice(EXPORT_CONTENTS),
                    default: ParamConstant::Choice(HerbariumChoice::Scans.id()),
                    ..SettingDeclaration::new(SETTING_CONTENT)
                },
                SettingDeclaration {
                    label: PhraseKey("destination"),
                    value: SettingType::Directory,
                    default: ParamConstant::NoDirectoryChosen,
                    ..SettingDeclaration::new(SETTING_FOLDER)
                },
                SettingDeclaration {
                    label: PhraseKey("label"),
                    value: SettingType::Text,
                    default: ParamConstant::Text(""),
                    ..SettingDeclaration::new(SETTING_CAPTION)
                },
            ],
            offered_on: PlatformSet::ALL,
        },
    ],
    ..SettingsPageDeclaration::new(PAGE_EXPORT)
};

const AUTOMATION_CLASSES: &[AutomationClassDeclaration] = &[
    AutomationClassDeclaration {
        represents: AutomationSubject::Application,
        name: "application",
        code: FourCharCode(*b"capp"),
        properties: &[AutomationPropertyDeclaration {
            name: "trusted sources",
            code: FourCharCode(*b"HeTr"),
            reads: AutomationPropertySource::Setting(SETTING_TRUSTED_SOURCES),
            offered_on: PlatformSet::ALL,
        }],
        elements: &[AutomationSubject::Document(HERBARIUM)],
        offered_on: PlatformSet::ALL,
    },
    AutomationClassDeclaration {
        represents: AutomationSubject::Document(HERBARIUM),
        name: "herbarium",
        code: FourCharCode(*b"HeDo"),
        properties: &[
            AutomationPropertyDeclaration {
                name: "locked",
                code: FourCharCode(*b"HeLk"),
                reads: AutomationPropertySource::Observable(LOCKED.id()),
                offered_on: PlatformSet::ALL,
            },
            AutomationPropertyDeclaration {
                name: "curator",
                code: FourCharCode(*b"HeCu"),
                reads: AutomationPropertySource::Fact { sheet: HERBARIUM_FACTS, fact: FACT_CURATOR },
                offered_on: PlatformSet::ALL,
            },
        ],
        elements: &[AutomationSubject::Item(SPECIMENS)],
        offered_on: PlatformSet::ALL,
    },
    AutomationClassDeclaration {
        represents: AutomationSubject::Item(SPECIMENS),
        name: "specimen",
        code: FourCharCode(*b"HeSp"),
        properties: &[AutomationPropertyDeclaration {
            name: "scan size",
            code: FourCharCode(*b"HeSz"),
            reads: AutomationPropertySource::Column(COLUMN_SCAN_SIZE),
            offered_on: PlatformSet::ALL,
        }],
        elements: &[],
        offered_on: PlatformSet::ALL,
    },
];

/// A phrase, tersely: this table is the one place a definition is mostly text.
const fn phrase(key: &'static str, title_style: &'static str, sentence_style: &'static str) -> PhraseDeclaration {
    PhraseDeclaration { title_style, sentence_style, ..PhraseDeclaration::new(PhraseKey(key)) }
}

const PHRASES: &[PhraseDeclaration] = &[
    PhraseDeclaration { note: "Noun: a file of pressed plants. Also a menu title", ..phrase("herbarium", "Herbarium", "herbarium") },
    phrase("herbaria", "Herbaria", "herbaria"),
    phrase("specimen", "Specimen", "specimen"),
    phrase("specimens", "Specimens", "specimens"),
    phrase("name", "Name", "Name"),
    phrase("scan-size", "Scan Size", "Scan size"),
    phrase("collected", "Collected", "Collected"),
    phrase("kind", "Kind", "Kind"),
    phrase("curator", "Curator", "Curator"),
    phrase("total-size", "Total Size", "Total size"),
    phrase("identified", "Identified", "Identified"),
    phrase("locked", "Locked", "Locked"),
    phrase("opening", "Opening", "Opening"),
    phrase("open", "Open", "Open"),
    phrase("updating", "Updating", "Updating"),
    phrase("update", "Update", "Update"),
    phrase("exporting", "Exporting", "Exporting"),
    phrase("discarding", "Discarding", "Discarding"),
    phrase("discard", "Discard", "Discard"),
    phrase("destination", "Destination", "Destination"),
    phrase("content", "What to Export", "What to export"),
    phrase("scans", "Scans", "Scans"),
    phrase("labels-only", "Labels Only", "Labels only"),
    phrase("label", "Label", "Label"),
    phrase("resolution", "Resolution", "Resolution"),
    phrase("with-notes", "Include Field Notes", "Include field notes"),
    phrase("trusted-sources", "Trusted Sources", "Trusted sources"),
    phrase("password", "Password", "Password"),
    PhraseDeclaration { access_key: Some('a'), ..phrase("add-specimens", "Add Specimens", "Add specimens") },
    PhraseDeclaration { access_key: Some('x'), ..phrase("export-to", "Export To", "Export to") },
    phrase("export-here", "Export Here", "Export here"),
    PhraseDeclaration { access_key: Some('d'), ..phrase("add", "Add", "Add") },
    PhraseDeclaration { access_key: Some('e'), ..phrase("export", "Export", "Export") },
    PhraseDeclaration { access_key: Some('a'), ..phrase("add-anyway", "Add Anyway", "Add anyway") },
    PhraseDeclaration { access_key: Some('e'), ..phrase("export-anyway", "Export Anyway", "Export anyway") },
    phrase("view-specimen", "View", "View"),
    phrase("unlock", "Unlock", "Unlock"),
    phrase("show-details", "Show Details", "Show details"),
    phrase("nothing-open", "No Herbarium Open", "No herbarium open"),
    phrase("herbarium-unreadable", "Could Not Open Herbarium", "Could not open herbarium"),
    phrase("herbarium-incomplete", "Some Specimens Could Not Be Read", "Some specimens could not be read"),
    phrase("keep-unknown-species", "Keep Unknown Species?", "Keep unknown species?"),
    phrase("keep-as-unknown", "Keep as Unknown", "Keep as unknown"),
    phrase("drop-specimens", "Drop Specimens", "Drop specimens"),
    phrase("cancel-adding", "Cancel", "Cancel"),
];

const fn message(key: &'static str, text: &'static str) -> MessageDeclaration {
    MessageDeclaration { text, ..MessageDeclaration::new(MessageKey(key)) }
}

const MESSAGES: &[MessageDeclaration] = &[
    message("nothing-open", "Open a herbarium to see its specimens."),
    MessageDeclaration { note: "{herbarium}: the document's name", ..message("herbarium-is-locked", "{herbarium} is locked.") },
    message("herbarium-in-doubt", "Other apps may show other specimens."),
    message("herbarium-though-damaged", "This herbarium appears to be damaged."),
    message("unknown-species", "{count} specimens match no known species. You can name them later."),
    message("resolution", "In dots per inch."),
    message("exports-beside-the-herbarium", "The files go to the folder that the herbarium is in, or to a new folder there if something has their names."),
];
