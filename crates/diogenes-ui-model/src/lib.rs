//! The vocabulary an application is defined in: [`AppDefinition`], the
//! declarations it is made of, the wire-id families, [`Platform`] and
//! [`closed_keys!`].
//!
//! A definition states what can be done and what there is to show, and
//! nothing about menus, buttons or windows. It is one `static` value, built
//! only from data, so that it can be resolved for all four platforms on any
//! host (0001 D1–D2; 0002 D1–D8).
//!
//! # Where to start
//!
//! | To say | Write |
//! |---|---|
//! | what can be done, by a person or a script | an [`OperationDeclaration`] with its [`ParamDeclaration`]s |
//! | one way of offering that to a person | an [`ActionDeclaration`], whose [`ActionEffect`] performs it |
//! | where an action matters, and how much | an [`ActionRelevance`] in the list of that context |
//! | what a document holds | a [`CollectionDeclaration`], or a [`FactSheetDeclaration`] |
//! | that there is a window for it | a [`SceneDeclaration`], whose slots are parts |
//! | when something holds, of the app or of a document | an [`Observable<bool>`](Observable) and its [`ObservableDeclaration`] |
//! | that something needs a document, or stands where there is none | [`ActionAvailability::InADocument`], [`PlaceholderCondition::NoDocument`] |
//! | what something is called | a [`PhraseDeclaration`], referred to by [`PhraseKey`] |
//! | what the user is told, in sentences | a [`MessageDeclaration`], referred to by [`MessageKey`] |
//! | what the user can set | a [`SettingDeclaration`] |
//! | what a script can look at | an [`AutomationClassDeclaration`] |
//!
//! # Conventions of every declaration
//!
//! - It is `Debug + Clone + Copy + PartialEq + Eq` and can be built in a
//!   `const` (0002 "Decision").
//! - `offered_on` says on which platforms it exists; the default is all four.
//!   The three that describe the app as a whole ([`AppIdentityDeclaration`],
//!   [`SettingsDeclaration`], [`AutomationDeclaration`]) have none, and say
//!   why. That is a reading of 0002 "Decision", which says "every".
//! - `new(id)` fills in defaults, so that a declaration says only what is
//!   particular to it: `ActionDeclaration { group: …, ..ActionDeclaration::new(id) }`.
//!   What only the author can know is left referring to nothing, and is
//!   reported if it stays that way. A declaration without an id has no `new`.
//! - What it refers to, it names by id. Ids are declared once, checked by
//!   [`AppDefinition::assert_well_formed`] when the app is compiled.
//!
//! Hints, the values that idiom rules read, are in `diogenes-ui-hints`. This
//! crate uses them in its fields and deliberately does not re-export them: a
//! realiser depends on this crate and must not be able to name one
//! (0001 D4.4). An app's definition crate depends on both.
//!
//! Types that a ruling names without giving a shape say so in their
//! documentation ("no ruling fixes this shape"; 0002 "Amendments", G3).

// A pure crate (0001 D1.4): nothing here may observe the machine it runs on.
// The deny-list these lints read is the `clippy.toml` at the repository root;
// `cargo xtask layout --check` fails if this attribute is removed.
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    clippy::iter_over_hash_type
)]
#![deny(missing_docs)]

mod action;
mod app;
mod automation;
mod circumstance;
mod collection;
mod document;
mod ids;
mod operation;
mod phrase;
mod platform;
mod problem;
mod question;
mod scene;
mod settings;
mod well_formed;

pub use action::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionGroupDeclaration, ActionNaming, ActionRelevance, ParamBinding,
    ParamBindingEntry, Presentable,
};
pub use app::{AppDefinition, AppIdentityDeclaration, ObservableDeclaration, ObservableScope, ObservableSource};
pub use automation::{
    AutomationClassDeclaration, AutomationDeclaration, AutomationPropertyDeclaration, AutomationPropertySource, AutomationSubject,
    FourCharCode,
};
pub use circumstance::{EmptyListCase, JobCircumstance, JobCircumstances};
pub use collection::{
    CellValueType, CollectionDeclaration, ColumnAlignment, ColumnDeclaration, ColumnSort, FactDeclaration, FactSheetDeclaration,
    SortDirection,
};
pub use document::{ContentTypeDeclaration, DocumentCommitPolicy, DocumentContents, DocumentKindDeclaration, DocumentWindowSharing};
pub use ids::{
    ActionGroupId, ActionId, ChoiceId, CollectionId, ColumnId, DeclaredRef, DocumentKindId, FactId, FactSheetId, MessageKey, Observable,
    ObservableId, OperationId, ParamId, PartId, PhraseKey, QuestionId, SceneId, Setting, SettingId, SettingsPageId, WireIdFamily,
};
pub use operation::{
    AppleEventCode, ChoiceDeclaration, OperationAnswers, OperationDeclaration, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, OperationTarget,
    ParamConstant, ParamDeclaration, ParamDefault, ParamType, TextRule,
};
pub use phrase::{MessageDeclaration, NounPhrase, PhraseDeclaration};
pub use platform::{Platform, PlatformSet};
pub use problem::{
    ColumnClaim, ConstantTaken, DeclaredName, DeclaredWithin, DefinitionHolder, DefinitionProblem, DefinitionSite, MessageBreach,
    PhraseBreach, PhraseStyle, SuppliedValue,
};
pub use question::{QuestionChoiceDeclaration, QuestionDeclaration};
pub use scene::{
    BrowserSceneDeclaration, CollectionPart, ContentsDoubt, ContentsInDoubtPart, DetailDescribes, DetailPart, DragOutDeclaration, DropInDeclaration, FactSheetSceneDeclaration, FilterPart,
    HandWrittenPart, LocationPart, NoticePart, PlaceholderCondition, PlaceholderPart, SceneDeclaration, UnreadablePart,
};
pub use settings::{SettingDeclaration, SettingType, SettingsDeclaration, SettingsGroupDeclaration, SettingsPageDeclaration};
