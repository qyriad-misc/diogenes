//! The KDE Plasma idiom: the rule table that says what KDE Plasma does with
//! each kind of declared thing, [`resolve_kde`], which applies it to a
//! definition and yields that platform's plan, the override types an app may
//! use to supersede a rule, and the emitters for the platform's static
//! artifacts (0001 D3, D5, D6).
//!
//! It is pure: KDE Plasma is a value here, not the machine this runs on, so
//! the plan is resolved, checked in and reviewed on any host. Its `platform`
//! metadata is `kde` all the same, because this is code written for one
//! platform and `cargo xtask layout --report` counts it as such.
//!
//! | To see | Read |
//! |---|---|
//! | what KDE does, and what shows it | `standard.rs`: every row, with its citation |
//! | what can be a row | `rules.rs` |
//! | how rows are applied | `resolve.rs` and `resolve/` |
//! | what KXmlGui makes of its file and ours | `standards.rs` |
//! | how an app says otherwise | [`KdeOverride`], applied by `supersede.rs` |
//! | what every plan has to satisfy | [`kde_conformance`] |
//!
//! What was read and tried to write the rows, and what this makes of the archive
//! manager, is in `docs/research/kde-idiom-rules.md`. Of the emitters only the
//! KXMLGUI file's is written; each of the others says which roadmap package it
//! waits for.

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

mod artifacts;
mod conformance;
mod overrides;
mod resolve;
pub mod rules;
mod standard;
mod standards;
mod supersede;
mod undeclared;
mod wording;

pub use artifacts::{emit_kde_logging_categories, emit_kde_xmlgui_rc, emit_kde_introspection_xml, emit_kde_desktop_entry, emit_kde_dbus_service, emit_kde_metainfo};
pub use conformance::{KdeConformanceFailure, kde_conformance};
pub use overrides::{KdeAuthoredFragment, KdeOverride, KdeOverrideChange, KdeSurface};
pub use rules::KdeIdiomRules;
/// What an override is written with, for the app's own idiom crate, which depends on nothing below
/// this one (0001 D7).
#[doc(no_inline)]
pub use {diogenes_plan::{IdiomRuleId, PlanLabel}, diogenes_ui_model::DeclaredRef};

use diogenes_plan::IdiomResolution;
use diogenes_plan::kde::KdePlan;
use diogenes_ui_model::AppDefinition;

/// What `definition` becomes on KDE Plasma, by `rules`, and by `overrides` where the
/// app knows better (0001 D3.1).
///
/// Pure and total: the same arguments give the same plan on every host, and every
/// run-time variation is in the plan as a condition or a policy.
///
/// It may take the reference rule of 0015 D5 as given: a thing named in a *field*
/// exists wherever the field does. An entry in a *list* of references lapses where
/// its thing is not offered on KDE Plasma, so lists are filtered.
///
/// What no rule answers is a diagnostic, never a guess, and the plan is there all
/// the same. The definition must be well-formed; of one that is not, the plan is as
/// good as what could be looked up.
pub fn resolve_kde(definition: &AppDefinition, rules: &KdeIdiomRules, overrides: &[KdeOverride]) -> IdiomResolution<KdePlan> {
    resolve::resolve(definition, rules, overrides)
}
