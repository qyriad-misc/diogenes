//! The GNOME idiom: the rule table that says what GNOME does with
//! each kind of declared thing, [`resolve_gnome`], which applies it to a
//! definition and yields that platform's plan, the override types an app may
//! use to supersede a rule, and the emitters for the platform's static
//! artifacts (0001 D3, D5, D6).
//!
//! It is pure: GNOME is a value here, not the machine this runs on, so
//! the plan is resolved, checked in and reviewed on any host. Its `platform`
//! metadata is `gnome` all the same, because this is code written for one
//! platform and `cargo xtask layout --report` counts it as such.
//!
//! | To see | Read |
//! |---|---|
//! | what GNOME does, and what shows it | `standard.rs`: every row, with its citation |
//! | what can be a row | `rules.rs` |
//! | how rows are applied | `resolve.rs` and `resolve/` |
//! | how an app says otherwise | [`GnomeOverride`], applied by `supersede.rs` |
//! | what every plan has to satisfy | [`gnome_conformance`] |
//!
//! What was read to write the rows, and what this makes of the archive manager, is
//! in `docs/research/gnome-idiom-rules.md`. Of the emitters that of the settings schema is
//! written, and each other says which roadmap package it waits for.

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
mod supersede;
mod undeclared;
mod wording;

pub use artifacts::{
    GNOME_PLAN_DIGEST_KEY, emit_gnome_dbus_service, emit_gnome_desktop_entry, emit_gnome_gsettings_schema, emit_gnome_introspection_xml, emit_gnome_metainfo,
    gnome_gsettings_schema_file,
};
pub use conformance::{GnomeConformanceFailure, gnome_conformance};
pub use overrides::{GnomeAuthoredFragment, GnomeOverride, GnomeOverrideChange, GnomeSurface};
pub use rules::GnomeIdiomRules;

use diogenes_plan::IdiomResolution;
use diogenes_plan::gnome::GnomePlan;
use diogenes_ui_model::AppDefinition;

/// What `definition` becomes on GNOME, by `rules`, and by `overrides` where the
/// app knows better (0001 D3.1).
///
/// Pure and total: the same arguments give the same plan on every host, and every
/// run-time variation is in the plan as a condition or a policy.
///
/// It may take the reference rule of 0015 D5 as given: a thing named in a *field*
/// exists wherever the field does. An entry in a *list* of references lapses where
/// its thing is not offered on GNOME, so lists are filtered.
///
/// What no rule answers is a diagnostic, never a guess, and the plan is there all
/// the same. The definition must be well-formed; of one that is not, the plan is as
/// good as what could be looked up.
pub fn resolve_gnome(definition: &AppDefinition, rules: &GnomeIdiomRules, overrides: &[GnomeOverride]) -> IdiomResolution<GnomePlan> {
    resolve::resolve(definition, rules, overrides)
}
