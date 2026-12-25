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
//! **Only the signatures are written.** The rule tables and the resolver are
//! roadmap package M1.B's; each emitter's documentation names its package
//! (`docs/roadmap.md`). Until then every function here panics and says which
//! package it waits for: a plan that was made up would look like a decision.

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
mod overrides;
mod rules;

pub use artifacts::{emit_gnome_desktop_entry, emit_gnome_dbus_service, emit_gnome_metainfo, emit_gnome_gsettings_schema, emit_gnome_introspection_xml};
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
/// # Panics
///
/// Always, until roadmap package M1.B writes it.
pub fn resolve_gnome(definition: &AppDefinition, rules: &GnomeIdiomRules, overrides: &[GnomeOverride]) -> IdiomResolution<GnomePlan> {
    let _ = (definition, rules, overrides);
    unimplemented!("GNOME's rules are not written yet: roadmap package M1.B (docs/roadmap.md)")
}
