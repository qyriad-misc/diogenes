//! The archive manager, defined: `ARCHIVER`, the one `static`
//! `AppDefinition` every platform's interface, scripting surface and
//! artifacts are resolved from, and the app's closed enums of ids
//! (0001 D1–D2).
//!
//! The layer `ui-pure` is `ARCHITECTURE.md`'s assignment (G8); 0001 D7 marks
//! this crate pure.
//!
//! It holds what roadmap milestone M1 can use and no more: an archive can be
//! opened and what is in it is listed (`docs/roadmap.md`, "The definition for
//! M1"). It names no platform. How it looks on one is in `plans/`.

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

mod actions;
mod content;
#[allow(missing_docs, reason = "an id's name is its documentation, where it has none")]
pub mod ids;
mod wording;

pub use ids::{ArchiverAction, ArchiverOperation};

use diogenes_ui_model::{AppDefinition, AppIdentityDeclaration, AutomationDeclaration, ObservableDeclaration, SettingsDeclaration};

/// The archive manager.
pub static ARCHIVER: AppDefinition = AppDefinition {
    component: "diogenes",
    identity: IDENTITY,
    phrases: wording::PHRASES,
    messages: wording::MESSAGES,
    observables: &[ObservableDeclaration::new(ids::NOTHING_OPEN.id()), ObservableDeclaration::new(ids::ENTRY_CAN_BE_OPENED.id())],
    documents: content::DOCUMENTS,
    collections: content::COLLECTIONS,
    fact_sheets: &[],
    operations: &actions::OPERATIONS,
    groups: actions::GROUPS,
    actions: &actions::ACTIONS,
    app_actions: actions::APP_ACTIONS,
    scenes: content::SCENES,
    questions: &[],
    settings: SettingsDeclaration { pages: &[], without_page: &[] },
    automation: AutomationDeclaration { classes: content::AUTOMATION_CLASSES },
};

const _: () = ARCHIVER.assert_well_formed();

/// **The owner has decided neither the id nor the licence.**
///
/// The id is provisional. It is in the form Flathub asks of an app hosted on
/// GitHub, for the owner's own account and not the organisation's: a bundle
/// identifier takes no `_` and a D-Bus interface name no `-`, so `qyriad-misc` has
/// no spelling that is an id everywhere. It has to be settled before anything is
/// installed under it, since users' settings are.
///
/// The licence is left unstated, because a wrong one would be a promise.
const IDENTITY: AppIdentityDeclaration = AppIdentityDeclaration {
    display_name: "Diogenes",
    // The workspace's, which a test compares: a pure crate may not read it from
    // the environment.
    version: "0.0.0",
    summary: "Look inside archives",
    website: "https://github.com/qyriad-misc/diogenes",
    issue_tracker: "https://github.com/qyriad-misc/diogenes/issues",
    copyright: "© 2026 The Diogenes contributors",
    ..AppIdentityDeclaration::new("io.github.qyriad.Diogenes")
};
