//! The archive manager, defined: `ARCHIVER`, the one `static`
//! `AppDefinition` every platform's interface, scripting surface and
//! artifacts are resolved from, and the app's closed enums of ids
//! (0001 D1–D2).
//!
//! The layer `ui-pure` is `ARCHITECTURE.md`'s assignment (G8); 0001 D7 marks
//! this crate pure.
//!
//! It holds what roadmap milestones M1 to M3 can use and no more: an archive can be opened, what is in it is
//! listed in its folders, narrowed and described, and that can be extracted. It names no platform, but where a part waits for the
//! plans or the realisers of some (`content.rs`). How it looks on one is in `plans/`.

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
mod settings;
#[allow(missing_docs, reason = "an id's name is its documentation, where it has none")]
pub mod ids;
mod wording;

pub use ids::{ArchiverAction, ArchiverOperation};

use diogenes_ui_model::{AppDefinition, AppIdentityDeclaration, AutomationDeclaration, ObservableDeclaration, ObservableScope};

/// The archive manager.
pub static ARCHIVER: AppDefinition = AppDefinition {
    component: "diogenes",
    identity: IDENTITY,
    phrases: wording::PHRASES,
    messages: wording::MESSAGES,
    observables: &[
        ObservableDeclaration::new(ids::ARCHIVE_CAN_BE_EXTRACTED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(ids::ARCHIVE_HAS_A_LIST.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(ids::ENTRIES_ARE_SELECTED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(ids::SOME_FILES_CANNOT_BE_EXTRACTED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(ids::ENTRY_CAN_BE_OPENED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(ids::ARCHIVE_CAN_BE_OPENED_ANYWAY.id(), ObservableScope::OfADocument),
    ],
    documents: content::DOCUMENTS,
    collections: content::COLLECTIONS,
    fact_sheets: &[content::SHEET_ARCHIVE, content::SHEET_BESIDE_THE_LIST],
    operations: &actions::OPERATIONS,
    groups: actions::GROUPS,
    actions: &actions::ACTIONS,
    app_actions: actions::APP_ACTIONS,
    scenes: content::SCENES,
    questions: &[],
    settings: settings::SETTINGS,
    automation: AutomationDeclaration { classes: content::AUTOMATION_CLASSES },
};

const _: () = ARCHIVER.assert_well_formed();

/// The id and the licence are the owner's decisions (2026-12-25).
///
/// The id is reverse-DNS under a domain the owner holds, `qyriad.me`. It names
/// the app everywhere an id is wanted (bundle identifier, D-Bus name, settings
/// schema, desktop file), which is why it avoids `_` and `-`: a bundle
/// identifier takes no `_` and a D-Bus interface name no `-`. Users' settings
/// are stored under it, so it must not change once anything is installed.
///
/// The licence is the European Union Public Licence 1.2, whose text is the
/// repository's `LICENSE`.
const IDENTITY: AppIdentityDeclaration = AppIdentityDeclaration {
    display_name: "Diogenes",
    // The workspace's, which a test compares: a pure crate may not read it from
    // the environment.
    version: "0.0.0",
    summary: "Look inside archives",
    website: "https://github.com/qyriad-misc/diogenes",
    issue_tracker: "https://github.com/qyriad-misc/diogenes/issues",
    copyright: "© 2026 The Diogenes contributors",
    licence: "EUPL-1.2",
    // The one name, by the owner's direction (0019 D9). No other is added by agents.
    credits: &["Qyriad"],
    ..AppIdentityDeclaration::new("me.qyriad.Diogenes")
};
