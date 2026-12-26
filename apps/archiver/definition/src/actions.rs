//! What can be done with an archive, and the ways a person is offered it.

use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, OperationConsequence, SemanticIcon, StandardActionRole};
use diogenes_ui_model::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionGroupDeclaration, ActionId, ActionNaming, ActionRelevance, AppleEventCode, FourCharCode,
    OperationDeclaration, OperationId, OperationJobServes, OperationRuns, OperationScripting, OperationTarget, ParamBinding, ParamBindingEntry, ParamDeclaration, ParamType,
    Presentable,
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
                runs: OperationRuns::AsJob { activity: PHRASE_OPENING, serves: OperationJobServes::TheDocument },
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
                // It has to be taken out of the archive first.
                runs: OperationRuns::AsJob { activity: PHRASE_OPENING, serves: OperationJobServes::TheDocument },
                scripting: OperationScripting::NotScripted { reason: "it cannot open anything yet: roadmap milestone M5" },
                ..OperationDeclaration::new(self.id())
            },
            Self::OpenAnyway => OperationDeclaration {
                target: OperationTarget::Document(ARCHIVE),
                // It reads, and changes nothing. What it risks is that somebody believes the list.
                consequence: OperationConsequence::Benign,
                runs: OperationRuns::AsJob { activity: PHRASE_OPENING, serves: OperationJobServes::TheDocument },
                scripting: OperationScripting::NotScripted {
                    reason: "a script says how to read an archive when it opens it: the parameter `reading` of `open`, roadmap package M4.B",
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
                offered_on: crate::content::WHERE_A_REFUSAL_HAS_A_PLACE,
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
    ActionGroupDeclaration { about: ActionGroupAbout::Selection, noun: Some(PHRASE_FILE), ..ActionGroupDeclaration::new(GROUP_ENTRY) },
    ActionGroupDeclaration { about: ActionGroupAbout::Application, ..ActionGroupDeclaration::new(GROUP_APPLICATION) },
];

/// What matters whatever is in front, most important first.
pub(crate) const APP_ACTIONS: &[ActionRelevance] = &[
    // There is nothing to do here without an archive.
    ActionRelevance { action: ArchiverAction::Open.id(), prominence: ActionProminence::InView },
    ActionRelevance { action: ArchiverAction::About.id(), prominence: ActionProminence::Reachable },
    ActionRelevance { action: ArchiverAction::Quit.id(), prominence: ActionProminence::Reachable },
];
