//! The gallery's application, defined: a collector's cabinet of shells, photographed. There is no such
//! program, and nothing here is about archives.
//!
//! `build.rs` includes this file and resolves it; the program includes it and runs it. So it may name only
//! what both have: `diogenes-ui-model` and `diogenes-ui-hints`.

use diogenes_ui_hints::{
    ActionGroupAbout, ActionProminence, CollectionShape, ColumnStanding, DetailSubject, OperationConsequence, OperationReversal, QuestionChoiceRole, SemanticIcon, ShortcutIntent,
    ShortcutKey, StandardActionRole,
};
use diogenes_ui_model::*;

closed_keys! {
    /// Every way the gallery offers something.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum GalleryAction: ActionId {
        /// Asks with KDE's dialog for files that are there.
        Open = "open",
        /// Asks with KDE's dialog for a file that is not there yet.
        New = "new",
        /// Asks with KDE's dialog for a folder, and starts the job that goes through everything.
        LendOut = "lend-out",
        /// The job that ends with something kept as chosen.
        LendAgain = "lend-again",
        /// The job that ends with something of every class to tell.
        LendCarelessly = "lend-carelessly",
        /// The job that fails.
        LendToNobody = "lend-to-nobody",
        /// The job whose worker dies.
        LendAtHighTide = "lend-at-high-tide",
        /// Asks with KDE's dialog for a password.
        Lock = "lock",
        /// Asks with a message box of the app's own.
        Swap = "swap",
        /// Is refused, with a reason.
        Appraise = "appraise",
        /// Asks with a message box that no app writes, because something is lost by it.
        ThrowAway = "throw-away",
        Look = "look",
        Find = "find",
        Properties = "properties",
        Preferences = "preferences",
        About = "about",
        Quit = "quit",
    }
}

closed_keys! {
    /// Everything that can be done with a cabinet.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum GalleryOperation: OperationId {
        Open = "open",
        New = "new",
        Lend = "lend",
        Lock = "lock",
        Swap = "swap",
        Appraise = "appraise",
        ThrowAway = "throw-away",
        Look = "look",
    }
}

pub const CABINET: DocumentKindId = DocumentKindId("cabinet");
pub const SHELLS: CollectionId = CollectionId("shells");
pub const COLUMN_NAME: ColumnId = ColumnId("name");
pub const COLUMN_SIZE: ColumnId = ColumnId("size");
pub const COLUMN_FOUND: ColumnId = ColumnId("found");
pub const COLUMN_KIND: ColumnId = ColumnId("kind");

pub const PARAM_CABINET: ParamId = ParamId("cabinet");
pub const PARAM_SHELLS: ParamId = ParamId("shells");
pub const PARAM_FOLDER: ParamId = ParamId("folder");
/// How the job is to go: one of the five below. Somebody who lends has no such choice; a gallery has.
pub const PARAM_GOES: ParamId = ParamId("goes");
pub const PARAM_PASSWORD: ParamId = ParamId("password");
/// Through every state, with every question, to a plain end.
pub const GOES_THROUGH_EVERYTHING: ChoiceId = ChoiceId("through-everything");
pub const GOES_AS_CHOSEN: ChoiceId = ChoiceId("as-chosen");
pub const GOES_WITH_LOSSES: ChoiceId = ChoiceId("with-losses");
pub const GOES_NOWHERE: ChoiceId = ChoiceId("nowhere");
pub const GOES_UNDER: ChoiceId = ChoiceId("under");

pub const QUESTION_SWAP: QuestionId = QuestionId("swap");
pub const CHOICE_SWAP: ChoiceId = ChoiceId("swap");
pub const CHOICE_GIVE: ChoiceId = ChoiceId("give");
pub const CHOICE_KEEP: ChoiceId = ChoiceId("keep");

pub const PAGE_CABINETS: SettingsPageId = SettingsPageId("cabinets");
/// Drawers stand before the shells that lie beside them.
pub const DRAWERS_FIRST: Setting<bool> = Setting::new(SettingId("drawers-first"));
pub const NUMBERS: Setting<ChoiceId> = Setting::new(SettingId("numbers"));
pub const NUMBERS_COUNT: ChoiceId = ChoiceId("count");
pub const NUMBERS_SPELL: ChoiceId = ChoiceId("spell");

pub const SHELLS_ARE_SELECTED: Observable<bool> = Observable::new(ObservableId("shells-are-selected"));
pub const CABINET_IS_LOCKED: Observable<bool> = Observable::new(ObservableId("cabinet-is-locked"));
pub const SHELLS_ARE_GONE: Observable<bool> = Observable::new(ObservableId("shells-are-gone"));

pub const SHEET_CABINET: FactSheetId = FactSheetId("cabinet-facts");
pub const SHEET_BESIDE: FactSheetId = FactSheetId("beside");
pub const FACT_NAME: FactId = FactId("name");
pub const FACT_SHELLS: FactId = FactId("shells");
pub const FACT_SIZE: FactId = FactId("size");

pub const PART_DETAILS: PartId = PartId("details");
pub const PART_PROPERTIES: PartId = PartId("properties-facts");
const SCENE_CABINET: SceneId = SceneId("cabinet");
const SCENE_PROPERTIES: SceneId = SceneId("properties");

const GROUP_LIFECYCLE: ActionGroupId = ActionGroupId("lifecycle");
const GROUP_CONTENT: ActionGroupId = ActionGroupId("content");
const GROUP_SHELL: ActionGroupId = ActionGroupId("shell");
const GROUP_APPLICATION: ActionGroupId = ActionGroupId("application");

const MESSAGE_LENDS_BESIDE: MessageKey = MessageKey("lends-beside");
const MESSAGE_NOTHING_OPEN: MessageKey = MessageKey("nothing-open");
const MESSAGE_LOCKED: MessageKey = MessageKey("locked");
const MESSAGE_GONE: MessageKey = MessageKey("gone");
const MESSAGE_NUMBERS: MessageKey = MessageKey("numbers");
const MESSAGE_SWAP: MessageKey = MessageKey("swap");

/// The second application there is for this library, and the first that has no archives.
pub static GALLERY: AppDefinition = AppDefinition {
    component: "diogenes-gallery",
    identity: AppIdentityDeclaration {
        display_name: "Shell Cabinet",
        version: "0.0.0",
        summary: "A gallery of what KDE shows, with invented shells in it",
        website: "https://github.com/qyriad-misc/diogenes",
        issue_tracker: "https://github.com/qyriad-misc/diogenes/issues",
        copyright: "© 2026 The Diogenes contributors",
        licence: "EUPL-1.2",
        credits: &["Qyriad"],
        ..AppIdentityDeclaration::new("me.qyriad.DiogenesGallery")
    },
    phrases: PHRASES,
    messages: MESSAGES,
    observables: &[
        ObservableDeclaration::new(SHELLS_ARE_SELECTED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(CABINET_IS_LOCKED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(SHELLS_ARE_GONE.id(), ObservableScope::OfADocument),
    ],
    documents: &[DocumentKindDeclaration {
        noun: NounPhrase { one: PhraseKey("cabinet"), many: PhraseKey("cabinets") },
        // A type that is known everywhere: the gallery is not installed, and could bring none along.
        content_types: &[ContentTypeDeclaration { extensions: &["csv"], ..ContentTypeDeclaration::new("text/csv") }],
        ..DocumentKindDeclaration::new(CABINET, DocumentContents::ItsOwn, DocumentWindowSharing::MayShare)
    }],
    collections: &[CollectionDeclaration {
        item: NounPhrase { one: PhraseKey("shell"), many: PhraseKey("shells") },
        shape: CollectionShape::Hierarchical,
        columns: &[
            ColumnDeclaration { title: PhraseKey("name"), standing: ColumnStanding::Identifying, ..ColumnDeclaration::new(COLUMN_NAME) },
            ColumnDeclaration { title: PhraseKey("found"), value: CellValueType::Timestamp, sort: ColumnSort::ByValue, ..ColumnDeclaration::new(COLUMN_FOUND) },
            ColumnDeclaration {
                title: PhraseKey("picture-size"),
                value: CellValueType::ByteCount,
                alignment: ColumnAlignment::Trailing,
                sort: ColumnSort::ByValue,
                summable: true,
                ..ColumnDeclaration::new(COLUMN_SIZE)
            },
            ColumnDeclaration { title: PhraseKey("kind"), value: CellValueType::Kind, standing: ColumnStanding::AvailableOnRequest, ..ColumnDeclaration::new(COLUMN_KIND) },
        ],
        default_sort: (COLUMN_NAME, SortDirection::Ascending),
        ..CollectionDeclaration::new(SHELLS)
    }],
    fact_sheets: &[
        FactSheetDeclaration {
            facts: &[
                fact(FACT_SHELLS, PhraseKey("shells"), CellValueType::Count),
                fact(FACT_SIZE, PhraseKey("picture-size"), CellValueType::ByteCount),
            ],
            ..FactSheetDeclaration::new(SHEET_CABINET)
        },
        FactSheetDeclaration {
            facts: &[
                fact(FACT_NAME, PhraseKey("name"), CellValueType::Text),
                fact(FACT_SHELLS, PhraseKey("shells"), CellValueType::Count),
                fact(FACT_SIZE, PhraseKey("picture-size"), CellValueType::ByteCount),
            ],
            ..FactSheetDeclaration::new(SHEET_BESIDE)
        },
    ],
    operations: &OPERATIONS,
    groups: &[
        ActionGroupDeclaration { about: ActionGroupAbout::DocumentLifecycle, ..ActionGroupDeclaration::new(GROUP_LIFECYCLE) },
        ActionGroupDeclaration { about: ActionGroupAbout::DocumentContent, noun: Some(PhraseKey("cabinet")), ..ActionGroupDeclaration::new(GROUP_CONTENT) },
        ActionGroupDeclaration { about: ActionGroupAbout::Selection, noun: Some(PhraseKey("shell")), ..ActionGroupDeclaration::new(GROUP_SHELL) },
        ActionGroupDeclaration { about: ActionGroupAbout::Application, ..ActionGroupDeclaration::new(GROUP_APPLICATION) },
    ],
    actions: &ACTIONS,
    app_actions: &[
        relevant(GalleryAction::Open, ActionProminence::InView),
        relevant(GalleryAction::New, ActionProminence::InViewIfRoom),
        relevant(GalleryAction::Preferences, ActionProminence::Reachable),
        relevant(GalleryAction::About, ActionProminence::Reachable),
        relevant(GalleryAction::Quit, ActionProminence::Reachable),
    ],
    scenes: &[
        SceneDeclaration::Browser(BrowserSceneDeclaration {
            document: CABINET,
            collection: CollectionPart {
                collection: SHELLS,
                activation: GalleryAction::Look.id(),
                selection_actions: &[relevant(GalleryAction::Look, ActionProminence::Reachable), relevant(GalleryAction::ThrowAway, ActionProminence::InViewIfRoom)],
                ..CollectionPart::new(PartId("shell-list"))
            },
            location: Some(LocationPart::new(PartId("location"))),
            filter: Some(FilterPart::new(PartId("filter"))),
            detail: Some(DetailPart { describes: DetailSubject::SelectionElseDocument, facts: SHEET_BESIDE, ..DetailPart::new(PART_DETAILS) }),
            placeholders: &[PlaceholderPart {
                shown_when: PlaceholderCondition::NoDocument,
                heading: PhraseKey("nothing-open"),
                explanation: Some(MESSAGE_NOTHING_OPEN),
                icon: SemanticIcon::Container,
                way_out: Some(GalleryAction::Open.id()),
                ..PlaceholderPart::new(PartId("nothing-open"))
            }],
            notices: &[
                NoticePart { shown_when: CABINET_IS_LOCKED, message: MESSAGE_LOCKED, ..NoticePart::new(PartId("locked")) },
                NoticePart { shown_when: SHELLS_ARE_GONE, message: MESSAGE_GONE, ..NoticePart::new(PartId("gone")) },
            ],
            actions: &[
                relevant(GalleryAction::LendOut, ActionProminence::InView),
                relevant(GalleryAction::Find, ActionProminence::InViewIfRoom),
                relevant(GalleryAction::LendAtHighTide, ActionProminence::Reachable),
                relevant(GalleryAction::LendAgain, ActionProminence::Reachable),
                relevant(GalleryAction::LendCarelessly, ActionProminence::Reachable),
                relevant(GalleryAction::LendToNobody, ActionProminence::Reachable),
                relevant(GalleryAction::Lock, ActionProminence::Reachable),
                relevant(GalleryAction::Swap, ActionProminence::Reachable),
                relevant(GalleryAction::Appraise, ActionProminence::Reachable),
                relevant(GalleryAction::Properties, ActionProminence::Reachable),
            ],
            ..BrowserSceneDeclaration::new(SCENE_CABINET)
        }),
        SceneDeclaration::FactSheet(FactSheetSceneDeclaration {
            document: CABINET,
            detail: DetailPart { facts: SHEET_CABINET, ..DetailPart::new(PART_PROPERTIES) },
            ..FactSheetSceneDeclaration::new(SCENE_PROPERTIES)
        }),
    ],
    questions: &[QuestionDeclaration {
        heading: PhraseKey("swap-a-shell"),
        body: Some(MESSAGE_SWAP),
        choices: &[
            QuestionChoiceDeclaration { label: PhraseKey("swap-it"), role: QuestionChoiceRole::Proceed, ..QuestionChoiceDeclaration::new(CHOICE_SWAP) },
            QuestionChoiceDeclaration { label: PhraseKey("give-it"), role: QuestionChoiceRole::Alternative, ..QuestionChoiceDeclaration::new(CHOICE_GIVE) },
            QuestionChoiceDeclaration { label: PhraseKey("cancel"), role: QuestionChoiceRole::Cancel, ..QuestionChoiceDeclaration::new(CHOICE_KEEP) },
        ],
        if_dismissed: CHOICE_KEEP,
        ..QuestionDeclaration::new(QUESTION_SWAP)
    }],
    settings: SettingsDeclaration {
        pages: &[SettingsPageDeclaration {
            title: PhraseKey("cabinets"),
            groups: &[SettingsGroupDeclaration {
                title: None,
                settings: &[
                    SettingDeclaration { label: PhraseKey("drawers-first"), default: ParamConstant::Flag(true), ..SettingDeclaration::new(DRAWERS_FIRST.id()) },
                    SettingDeclaration {
                        label: PhraseKey("numbers"),
                        explanation: Some(MESSAGE_NUMBERS),
                        value: SettingType::Choice(&[
                            ChoiceDeclaration { label: PhraseKey("numbers-count"), ..ChoiceDeclaration::new(NUMBERS_COUNT) },
                            ChoiceDeclaration { label: PhraseKey("numbers-spell"), ..ChoiceDeclaration::new(NUMBERS_SPELL) },
                        ]),
                        default: ParamConstant::Choice(NUMBERS_COUNT),
                        ..SettingDeclaration::new(NUMBERS.id())
                    },
                ],
                offered_on: PlatformSet::ALL,
            }],
            ..SettingsPageDeclaration::new(PAGE_CABINETS)
        }],
        without_page: &[],
    },
    automation: AutomationDeclaration { classes: &[] },
};

const _: () = GALLERY.assert_well_formed();

const fn fact(id: FactId, label: PhraseKey, value: CellValueType) -> FactDeclaration {
    FactDeclaration { label, value, ..FactDeclaration::new(id) }
}

const fn relevant(action: GalleryAction, prominence: ActionProminence) -> ActionRelevance {
    ActionRelevance { action: action.id(), prominence }
}

const NOT_SCRIPTED: OperationScripting = OperationScripting::NotScripted { reason: "the gallery is looked at, and no script has business with it" };

impl GalleryOperation {
    const fn declaration(self) -> OperationDeclaration {
        let declared = OperationDeclaration { target: OperationTarget::Document(CABINET), consequence: OperationConsequence::Benign, scripting: NOT_SCRIPTED, ..OperationDeclaration::new(self.id()) };
        match self {
            Self::Open => OperationDeclaration {
                target: OperationTarget::Application,
                params: const { &[ParamDeclaration { label: PhraseKey("cabinet"), value: ParamType::ExistingFiles { many: true }, ..ParamDeclaration::new(PARAM_CABINET) }] },
                answers: OperationAnswers::ForEach { param: PARAM_CABINET },
                ..declared
            },
            Self::New => OperationDeclaration {
                target: OperationTarget::Application,
                params: const { &[ParamDeclaration { label: PhraseKey("cabinet"), value: ParamType::NewFile { kind: CABINET }, ..ParamDeclaration::new(PARAM_CABINET) }] },
                ..declared
            },
            Self::Lend => OperationDeclaration {
                verb: Some(PhraseKey("lend")),
                params: const { &[
                    ParamDeclaration {
                        label: PhraseKey("folder"),
                        value: ParamType::DestinationDirectory,
                        default: ParamDefault::Computed { described: MESSAGE_LENDS_BESIDE },
                        ..ParamDeclaration::new(PARAM_FOLDER)
                    },
                    ParamDeclaration {
                        label: PhraseKey("goes"),
                        value: ParamType::Choice(&[
                            ChoiceDeclaration { label: PhraseKey("lend-out"), ..ChoiceDeclaration::new(GOES_THROUGH_EVERYTHING) },
                            ChoiceDeclaration { label: PhraseKey("lend-again"), ..ChoiceDeclaration::new(GOES_AS_CHOSEN) },
                            ChoiceDeclaration { label: PhraseKey("lend-carelessly"), ..ChoiceDeclaration::new(GOES_WITH_LOSSES) },
                            ChoiceDeclaration { label: PhraseKey("lend-to-nobody"), ..ChoiceDeclaration::new(GOES_NOWHERE) },
                            ChoiceDeclaration { label: PhraseKey("lend-at-high-tide"), ..ChoiceDeclaration::new(GOES_UNDER) },
                        ]),
                        default: ParamDefault::Fixed(ParamConstant::Choice(GOES_THROUGH_EVERYTHING)),
                        ..ParamDeclaration::new(PARAM_GOES)
                    },
                ] },
                runs: OperationRuns::AsJob { activity: PhraseKey("lending"), act: PhraseKey("lend"), serves: OperationJobServes::ThePerson, doubts: OperationJobDoubts::MayAsk { go_on: PhraseKey("lend-anyway") } },
                ..declared
            },
            Self::Lock => OperationDeclaration {
                verb: Some(PhraseKey("lock")),
                params: const { &[ParamDeclaration { label: PhraseKey("new-password"), value: ParamType::Secret, ..ParamDeclaration::new(PARAM_PASSWORD) }] },
                ..declared
            },
            Self::Swap | Self::Appraise => declared,
            Self::ThrowAway => OperationDeclaration {
                params: const { &[SELECTED_SHELLS] },
                consequence: OperationConsequence::Destructive { reversal: OperationReversal::Irreversible },
                ..declared
            },
            Self::Look => OperationDeclaration { params: const { &[SELECTED_SHELLS] }, ..declared },
        }
    }
}

const SELECTED_SHELLS: ParamDeclaration = ParamDeclaration { label: PhraseKey("shells"), value: ParamType::Entries { of: SHELLS }, ..ParamDeclaration::new(PARAM_SHELLS) };

const fn performs(operation: GalleryOperation, bindings: &'static [ParamBindingEntry]) -> ActionEffect {
    ActionEffect::Performs { operation: operation.id(), bindings }
}

const fn binding(param: ParamId, binding: ParamBinding) -> ParamBindingEntry {
    ParamBindingEntry { param, binding }
}

/// Lends into a folder that nobody is asked for.
const fn lends(goes: &'static [ParamBindingEntry]) -> ActionEffect {
    performs(GalleryOperation::Lend, goes)
}

impl GalleryAction {
    const fn declaration(self) -> ActionDeclaration {
        let declared = ActionDeclaration { group: GROUP_CONTENT, enabled: ActionAvailability::InADocument, ..ActionDeclaration::new(self.id()) };
        match self {
            Self::Open => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Open),
                group: GROUP_LIFECYCLE,
                effect: performs(GalleryOperation::Open, const { &[binding(PARAM_CABINET, ParamBinding::Ask)] }),
                enabled: ActionAvailability::Always,
                ..declared
            },
            Self::New => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::New),
                group: GROUP_LIFECYCLE,
                effect: performs(GalleryOperation::New, const { &[binding(PARAM_CABINET, ParamBinding::Ask)] }),
                enabled: ActionAvailability::Always,
                ..declared
            },
            Self::LendOut => ActionDeclaration {
                naming: ActionNaming::Named {
                    phrase: PhraseKey("lend-out"),
                    icon: SemanticIcon::Folder,
                    shortcut: Some(ShortcutIntent { primary: true, shift: false, alternate: false, key: ShortcutKey::Character('l') }),
                },
                effect: lends(const { &[binding(PARAM_FOLDER, ParamBinding::Ask), binding(PARAM_GOES, ParamBinding::Fixed(ParamConstant::Choice(GOES_THROUGH_EVERYTHING)))] }),
                ..declared
            },
            Self::LendAgain => ActionDeclaration {
                naming: named("lend-again", SemanticIcon::Folder),
                effect: lends(const { &[binding(PARAM_FOLDER, ParamBinding::Default), binding(PARAM_GOES, ParamBinding::Fixed(ParamConstant::Choice(GOES_AS_CHOSEN)))] }),
                ..declared
            },
            Self::LendCarelessly => ActionDeclaration {
                naming: named("lend-carelessly", SemanticIcon::Folder),
                effect: lends(const { &[binding(PARAM_FOLDER, ParamBinding::Default), binding(PARAM_GOES, ParamBinding::Fixed(ParamConstant::Choice(GOES_WITH_LOSSES)))] }),
                ..declared
            },
            Self::LendToNobody => ActionDeclaration {
                naming: named("lend-to-nobody", SemanticIcon::Folder),
                effect: lends(const { &[binding(PARAM_FOLDER, ParamBinding::Default), binding(PARAM_GOES, ParamBinding::Fixed(ParamConstant::Choice(GOES_NOWHERE)))] }),
                ..declared
            },
            Self::LendAtHighTide => ActionDeclaration {
                naming: named("lend-at-high-tide", SemanticIcon::Folder),
                effect: lends(const { &[binding(PARAM_FOLDER, ParamBinding::Default), binding(PARAM_GOES, ParamBinding::Fixed(ParamConstant::Choice(GOES_UNDER)))] }),
                ..declared
            },
            Self::Lock => ActionDeclaration {
                naming: named("lock", SemanticIcon::Verify),
                effect: performs(GalleryOperation::Lock, const { &[binding(PARAM_PASSWORD, ParamBinding::Ask)] }),
                ..declared
            },
            Self::Swap => ActionDeclaration { naming: named("swap", SemanticIcon::Insert), effect: performs(GalleryOperation::Swap, &[]), ..declared },
            Self::Appraise => ActionDeclaration { naming: named("appraise", SemanticIcon::Verify), effect: performs(GalleryOperation::Appraise, &[]), ..declared },
            Self::ThrowAway => ActionDeclaration {
                naming: named("throw-away", SemanticIcon::Container),
                group: GROUP_SHELL,
                effect: performs(GalleryOperation::ThrowAway, const { &[binding(PARAM_SHELLS, ParamBinding::CurrentSelection)] }),
                enabled: ActionAvailability::When(SHELLS_ARE_SELECTED),
                ..declared
            },
            Self::Look => ActionDeclaration {
                naming: named("look", SemanticIcon::Preview),
                group: GROUP_SHELL,
                effect: performs(GalleryOperation::Look, const { &[binding(PARAM_SHELLS, ParamBinding::CurrentSelection)] }),
                enabled: ActionAvailability::When(SHELLS_ARE_SELECTED),
                ..declared
            },
            Self::Find => ActionDeclaration { naming: ActionNaming::Standard(StandardActionRole::Find), effect: ActionEffect::RoleDefined, ..declared },
            Self::Properties => {
                ActionDeclaration { naming: ActionNaming::Standard(StandardActionRole::Properties), effect: ActionEffect::Presents(Presentable::Scene(SCENE_PROPERTIES)), ..declared }
            }
            Self::Preferences => of_the_app(self.id(), StandardActionRole::Preferences, ActionEffect::Presents(Presentable::Settings)),
            Self::About => of_the_app(self.id(), StandardActionRole::About, ActionEffect::Presents(Presentable::About)),
            Self::Quit => of_the_app(self.id(), StandardActionRole::Quit, ActionEffect::RoleDefined),
        }
    }
}

const fn named(phrase: &'static str, icon: SemanticIcon) -> ActionNaming {
    ActionNaming::Named { phrase: PhraseKey(phrase), icon, shortcut: None }
}

const fn of_the_app(id: ActionId, role: StandardActionRole, effect: ActionEffect) -> ActionDeclaration {
    ActionDeclaration { naming: ActionNaming::Standard(role), group: GROUP_APPLICATION, effect, ..ActionDeclaration::new(id) }
}

const OPERATIONS: [OperationDeclaration; GalleryOperation::ALL.len()] = {
    let mut table = [OperationDeclaration::new(OperationId("")); GalleryOperation::ALL.len()];
    let mut index = 0;
    while index < table.len() {
        table[index] = GalleryOperation::ALL[index].declaration();
        index += 1;
    }
    table
};

const ACTIONS: [ActionDeclaration; GalleryAction::ALL.len()] = {
    let mut table = [ActionDeclaration::new(ActionId("")); GalleryAction::ALL.len()];
    let mut index = 0;
    while index < table.len() {
        table[index] = GalleryAction::ALL[index].declaration();
        index += 1;
    }
    table
};

const fn phrase(key: &'static str, title_style: &'static str, sentence_style: &'static str, note: &'static str) -> PhraseDeclaration {
    PhraseDeclaration { title_style, sentence_style, note, ..PhraseDeclaration::new(PhraseKey(key)) }
}

const fn verb(key: &'static str, title_style: &'static str, sentence_style: &'static str, access_key: char) -> PhraseDeclaration {
    PhraseDeclaration { access_key: Some(access_key), ..phrase(key, title_style, sentence_style, "Verb: something that is done with a cabinet of shells") }
}

const PHRASES: &[PhraseDeclaration] = &[
    phrase("cabinet", "Cabinet", "cabinet", "Noun: a piece of furniture with drawers full of shells, and the file that describes it"),
    phrase("cabinets", "Cabinets", "cabinets", "Noun, several. Also the title of the page of settings"),
    phrase("shell", "Shell", "shell", "Noun: of a snail or a mussel"),
    phrase("shells", "Shells", "Shells", "Noun, several. Also a label, before their number"),
    phrase("name", "Name", "Name", "Column title and label: what a shell is called"),
    phrase("found", "Found", "Found", "Column title: when a shell was found"),
    phrase("picture-size", "Picture Size", "Picture size", "Column title and label: how large the photograph of a shell is"),
    phrase("kind", "Type", "Type", "Column title: what sort of file the photograph is"),
    phrase("folder", "Folder", "Folder", "Label: where the photographs go"),
    phrase("goes", "How It Goes", "How it goes", "Label: how the lending is to go. Nobody is asked for it"),
    phrase("new-password", "New Password", "New password for this cabinet", "Label of a field"),
    phrase("lending", "Lending", "Lending", "What the app is doing while it copies photographs of shells for somebody"),
    phrase("nothing-open", "No Cabinet Open", "No cabinet open", "Heading of a window that shows nothing yet. \"Open\" is an adjective"),
    phrase("cancel", "Cancel", "Cancel", "Verb: do neither"),
    phrase("swap-a-shell", "Swap a Shell?", "Swap a shell?", "Title of the box that asks how a shell is to leave the cabinet"),
    phrase("drawers-first", "Drawers First", "Drawers first", "Setting, a yes or no: drawers stand before single shells"),
    phrase("numbers", "Numbers in Names", "Numbers in names", "Setting. The choices follow"),
    phrase("numbers-count", "2 Before 10", "2 before 10", "Choice, of how names are ordered"),
    phrase("numbers-spell", "10 Before 2", "10 before 2", "Choice, of how names are ordered"),
    verb("lend", "Lend", "Lend", 'l'),
    verb("lend-anyway", "Lend Anyway", "Lend anyway", 'l'),
    verb("lend-out", "Lend Out", "Lend out", 'l'),
    verb("lend-again", "Lend Again", "Lend again", 'g'),
    verb("lend-carelessly", "Lend Carelessly", "Lend carelessly", 'c'),
    verb("lend-to-nobody", "Lend to Nobody", "Lend to nobody", 'n'),
    verb("lend-at-high-tide", "Lend at High Tide", "Lend at high tide", 't'),
    verb("lock", "Lock", "Lock", 'k'),
    verb("swap", "Swap", "Swap", 's'),
    verb("swap-it", "Swap It", "Swap it", 's'),
    verb("give-it", "Give It Away", "Give it away", 'g'),
    verb("appraise", "Appraise", "Appraise", 'a'),
    verb("throw-away", "Throw Away", "Throw away", 't'),
    verb("look", "Look At", "Look at", 'o'),
];

const MESSAGES: &[MessageDeclaration] = &[
    MessageDeclaration {
        text: "The photographs go to the folder that the cabinet's file is in.",
        note: "What comes of not saying where to",
        ..MessageDeclaration::new(MESSAGE_LENDS_BESIDE)
    },
    MessageDeclaration {
        text: "Open any file to see a cabinet full of invented shells.",
        note: "Below the heading \"No Cabinet Open\"",
        ..MessageDeclaration::new(MESSAGE_NOTHING_OPEN)
    },
    MessageDeclaration {
        text: "You have thrown shells away. As they are invented, they are still here.",
        note: "Above the list of shells",
        ..MessageDeclaration::new(MESSAGE_GONE)
    },
    MessageDeclaration { text: "This cabinet is locked.", note: "Above the list of shells", ..MessageDeclaration::new(MESSAGE_LOCKED) },
    MessageDeclaration {
        text: "This changes every cabinet that is open.",
        note: "Explains the setting \"Numbers in names\"",
        ..MessageDeclaration::new(MESSAGE_NUMBERS)
    },
    MessageDeclaration {
        text: "One shell leaves this cabinet for {partner}. Another comes back only if you swap.",
        note: "In the box titled \"Swap a Shell?\". {partner} is somebody's name",
        ..MessageDeclaration::new(MESSAGE_SWAP)
    },
];
