//! What can be done with an archive, and the ways a person is offered it.

use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, OperationConsequence, SemanticIcon, ShortcutIntent, ShortcutKey, StandardActionRole};
use diogenes_ui_model::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionGroupDeclaration, ActionId, ActionNaming, ActionRelevance, AppleEventCode, FourCharCode,
    OperationAnswers, OperationDeclaration, OperationId, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, OperationTarget, ParamBinding, ParamBindingEntry, ParamConstant, ParamDeclaration, ParamDefault,
    ParamType, Presentable,
};

use crate::ids::*;

impl ArchiverOperation {
    /// Exhaustive: a new operation does not compile until it is declared.
    pub const fn declaration(self) -> OperationDeclaration {
        match self {
            Self::Open => OperationDeclaration {
                target: OperationTarget::Application,
                params: const { &[ParamDeclaration {
                    label: PHRASE_ARCHIVE,
                    // Each is opened as a document of its own.
                    value: ParamType::ExistingFiles { many: true },
                    ..ParamDeclaration::new(PARAM_ARCHIVE)
                }] },
                consequence: OperationConsequence::Benign,
                // It reads, and makes nothing.
                runs: OperationRuns::AsJob { activity: PHRASE_OPENING, act: PHRASE_OPEN, serves: OperationJobServes::TheDocument, doubts: OperationJobDoubts::Never },
                answers: OperationAnswers::ForEach { param: PARAM_ARCHIVE },
                scripting: OperationScripting::Scripted {
                    apple_event: AppleEventCode { class: FourCharCode(*b"DgAr"), event: FourCharCode(*b"Open") },
                    in_shortcuts: false,
                },
                ..OperationDeclaration::new(self.id())
            },
            // Here because the list must say what "open this" means, and what an
            // action means is an operation. M5 implements it.
            Self::OpenEntry => OperationDeclaration {
                target: OperationTarget::Document(ARCHIVE),
                params: const { &[ParamDeclaration {
                    label: PHRASE_FILES,
                    value: ParamType::Entries { of: ENTRIES },
                    ..ParamDeclaration::new(PARAM_ENTRIES)
                }] },
                consequence: OperationConsequence::Benign,
                // It has to be taken out of the archive first, and may be more than there is room for.
                runs: OperationRuns::AsJob {
                    activity: PHRASE_OPENING,
                    act: PHRASE_OPEN,
                    serves: OperationJobServes::TheDocument,
                    doubts: OperationJobDoubts::MayAsk { go_on: PHRASE_OPEN_ENTRY_ANYWAY },
                },
                scripting: OperationScripting::NotScripted { reason: "it cannot open anything yet: roadmap milestone M5" },
                ..OperationDeclaration::new(self.id())
            },
            Self::OpenAnyway => OperationDeclaration {
                target: OperationTarget::Document(ARCHIVE),
                // It reads, and changes nothing. What it risks is that somebody believes the list.
                consequence: OperationConsequence::Benign,
                runs: OperationRuns::AsJob { activity: PHRASE_OPENING, act: PHRASE_OPEN, serves: OperationJobServes::TheDocument, doubts: OperationJobDoubts::Never },
                scripting: OperationScripting::NotScripted {
                    reason: "a script says how to read an archive when it opens it: the parameter `reading` of `open`, roadmap package M4.B",
                },
                ..OperationDeclaration::new(self.id())
            },
            Self::Extract => OperationDeclaration {
                verb: Some(PHRASE_EXTRACT),
                // Whether an archive is open is a fact about us, and not about what is wanted (0044).
                target: OperationTarget::DocumentOrFiles(ARCHIVE),
                params: const { &[
                    ParamDeclaration {
                        label: PHRASE_FILES,
                        value: ParamType::Entries { of: ENTRIES },
                        default: ParamDefault::Fixed(ParamConstant::Everything),
                        ..ParamDeclaration::new(PARAM_ENTRIES)
                    },
                    ParamDeclaration {
                        label: PHRASE_DESTINATION,
                        value: ParamType::DestinationDirectory,
                        // Beside the archive. How that is worked out is the app's, and is to get
                        // smarter (roadmap package M5.B), which then changes what is said of it here.
                        default: ParamDefault::Computed { described: MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE },
                        ..ParamDeclaration::new(PARAM_DESTINATION)
                    },
                ] },
                // Nothing the user had is lost: a name that is taken is asked about, or left alone if
                // nobody is there to be asked.
                consequence: OperationConsequence::Benign,
                // Whoever closes the window still wants the files.
                runs: OperationRuns::AsJob {
                    activity: PHRASE_EXTRACTING,
                    act: PHRASE_EXTRACT,
                    serves: OperationJobServes::ThePerson,
                    doubts: OperationJobDoubts::MayAsk { go_on: PHRASE_EXTRACT_ANYWAY },
                },
                scripting: OperationScripting::Scripted {
                    apple_event: AppleEventCode { class: FourCharCode(*b"DgAr"), event: FourCharCode(*b"Extr") },
                    // A shortcut has files, and needs none of them open.
                    in_shortcuts: true,
                },
                ..OperationDeclaration::new(self.id())
            },
        }
    }
}

impl ArchiverAction {
    /// Exhaustive: a new action does not compile until it is declared.
    pub const fn declaration(self) -> ActionDeclaration {
        match self {
            Self::Open => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Open),
                group: GROUP_LIFECYCLE,
                effect: ActionEffect::Performs {
                    operation: ArchiverOperation::Open.id(),
                    bindings: &[ParamBindingEntry { param: PARAM_ARCHIVE, binding: ParamBinding::Ask }],
                },
                ..ActionDeclaration::new(self.id())
            },
            // Not the standard role: that one opens a document.
            Self::OpenEntry => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PHRASE_OPEN_ENTRY, icon: SemanticIcon::Preview, shortcut: None },
                group: GROUP_ENTRY,
                effect: ActionEffect::Performs {
                    operation: ArchiverOperation::OpenEntry.id(),
                    bindings: &[ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::CurrentSelection }],
                },
                enabled: ActionAvailability::When(ENTRY_CAN_BE_OPENED),
                ..ActionDeclaration::new(self.id())
            },
            // Named only as the way past a refusal, and so placed nowhere else.
            Self::OpenAnyway => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PHRASE_OPEN_ANYWAY, icon: SemanticIcon::Preview, shortcut: None },
                group: GROUP_LIFECYCLE,
                effect: ActionEffect::Performs { operation: ArchiverOperation::OpenAnyway.id(), bindings: &[] },
                enabled: ActionAvailability::When(ARCHIVE_CAN_BE_OPENED_ANYWAY),
                ..ActionDeclaration::new(self.id())
            },
            // Asks, since nobody has looked at what would land beside the archive.
            Self::ExtractAll => ActionDeclaration {
                naming: ActionNaming::Named {
                    phrase: PHRASE_EXTRACT_ALL,
                    icon: SemanticIcon::Extract,
                    shortcut: Some(ShortcutIntent { primary: true, shift: false, alternate: false, key: ShortcutKey::Character('e') }),
                },
                group: GROUP_CONTENT,
                effect: ActionEffect::Performs {
                    operation: ArchiverOperation::Extract.id(),
                    bindings: &[
                        ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::Fixed(ParamConstant::Everything) },
                        ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask },
                    ],
                },
                enabled: ActionAvailability::When(ARCHIVE_CAN_BE_EXTRACTED),
                ..ActionDeclaration::new(self.id())
            },
            Self::ExtractHere => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PHRASE_EXTRACT_HERE, icon: SemanticIcon::Extract, shortcut: None },
                group: GROUP_ENTRY,
                effect: ActionEffect::Performs {
                    operation: ArchiverOperation::Extract.id(),
                    bindings: &[
                        ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::CurrentSelection },
                        ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Default },
                    ],
                },
                enabled: ActionAvailability::When(ENTRIES_ARE_SELECTED),
                ..ActionDeclaration::new(self.id())
            },
            Self::ExtractTo => ActionDeclaration {
                naming: ActionNaming::Named { phrase: PHRASE_EXTRACT_TO, icon: SemanticIcon::Extract, shortcut: None },
                group: GROUP_ENTRY,
                effect: ActionEffect::Performs {
                    operation: ArchiverOperation::Extract.id(),
                    bindings: &[
                        ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::CurrentSelection },
                        ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask },
                    ],
                },
                enabled: ActionAvailability::When(ENTRIES_ARE_SELECTED),
                ..ActionDeclaration::new(self.id())
            },
            // In a window without an archive there is nothing to look through, and neither is there in one whose archive could not be read.
            Self::Find => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Find),
                group: GROUP_CONTENT,
                effect: ActionEffect::RoleDefined,
                enabled: ActionAvailability::When(ARCHIVE_HAS_A_LIST),
                ..ActionDeclaration::new(self.id())
            },
            Self::Properties => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Properties),
                group: GROUP_CONTENT,
                effect: ActionEffect::Presents(Presentable::Scene(SCENE_PROPERTIES)),
                enabled: ActionAvailability::InADocument,
                ..ActionDeclaration::new(self.id())
            },
            Self::Preferences => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Preferences),
                group: GROUP_APPLICATION,
                effect: ActionEffect::Presents(Presentable::Settings),
                ..ActionDeclaration::new(self.id())
            },
            Self::About => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::About),
                group: GROUP_APPLICATION,
                effect: ActionEffect::Presents(Presentable::About),
                ..ActionDeclaration::new(self.id())
            },
            Self::Quit => ActionDeclaration {
                naming: ActionNaming::Standard(StandardActionRole::Quit),
                group: GROUP_APPLICATION,
                effect: ActionEffect::RoleDefined,
                ..ActionDeclaration::new(self.id())
            },
        }
    }
}

/// Assembles a table from a closed enum's exhaustive `declaration` (0001 D2.1).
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

pub(crate) const OPERATIONS: [OperationDeclaration; ArchiverOperation::ALL.len()] =
    declare_all!(ArchiverOperation -> OperationDeclaration, OperationId);
pub(crate) const ACTIONS: [ActionDeclaration; ArchiverAction::ALL.len()] = declare_all!(ArchiverAction -> ActionDeclaration, ActionId);

pub(crate) const GROUPS: &[ActionGroupDeclaration] = &[
    ActionGroupDeclaration { about: ActionGroupAbout::DocumentLifecycle, ..ActionGroupDeclaration::new(GROUP_LIFECYCLE) },
    ActionGroupDeclaration { about: ActionGroupAbout::DocumentContent, noun: Some(PHRASE_ARCHIVE), ..ActionGroupDeclaration::new(GROUP_CONTENT) },
    ActionGroupDeclaration { about: ActionGroupAbout::Selection, noun: Some(PHRASE_FILE), ..ActionGroupDeclaration::new(GROUP_ENTRY) },
    ActionGroupDeclaration { about: ActionGroupAbout::Application, ..ActionGroupDeclaration::new(GROUP_APPLICATION) },
];

/// What matters whatever is in front, most important first.
pub(crate) const APP_ACTIONS: &[ActionRelevance] = &[
    // There is nothing to do here without an archive.
    ActionRelevance { action: ArchiverAction::Open.id(), prominence: ActionProminence::InView },
    ActionRelevance { action: ArchiverAction::Preferences.id(), prominence: ActionProminence::Reachable },
    ActionRelevance { action: ArchiverAction::About.id(), prominence: ActionProminence::Reachable },
    ActionRelevance { action: ArchiverAction::Quit.id(), prominence: ActionProminence::Reachable },
];

/// What matters while an archive is in front.
pub(crate) const BROWSER_ACTIONS: &[ActionRelevance] = &[
    // It is what most people open an archive for.
    ActionRelevance { action: ArchiverAction::ExtractAll.id(), prominence: ActionProminence::InView },
    ActionRelevance { action: ArchiverAction::Find.id(), prominence: ActionProminence::InViewIfRoom },
    ActionRelevance { action: ArchiverAction::Properties.id(), prominence: ActionProminence::Reachable },
];

/// What one does to the selected files, most important first.
pub(crate) const SELECTION_ACTIONS: &[ActionRelevance] = &[
    ActionRelevance { action: ArchiverAction::ExtractHere.id(), prominence: ActionProminence::InView },
    ActionRelevance { action: ArchiverAction::ExtractTo.id(), prominence: ActionProminence::InViewIfRoom },
];
