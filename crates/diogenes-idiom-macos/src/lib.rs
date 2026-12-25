//! The macOS idiom: the rule table that says what macOS does with
//! each kind of declared thing, [`resolve_macos`], which applies it to a
//! definition and yields that platform's plan, the override types an app may
//! use to supersede a rule, and the emitters for the platform's static
//! artifacts (0001 D3, D5, D6).
//!
//! It is pure: macOS is a value here, not the machine this runs on, so
//! the plan is resolved, checked in and reviewed on any host. Its `platform`
//! metadata is `macos` all the same, because this is code written for one
//! platform and `cargo xtask layout --report` counts it as such.
//!
//! **Only the signatures are written.** The rule tables and the resolver are
//! roadmap package M1.D's; each emitter's documentation names its package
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

pub use artifacts::{emit_macos_scripting_definition, emit_macos_info_plist_fragment, emit_macos_runtime_class_list, emit_macos_app_intents_swift};
pub use overrides::{MacosAuthoredFragment, MacosOverride, MacosOverrideChange, MacosSurface};
pub use rules::MacosIdiomRules;

use diogenes_plan::IdiomResolution;
use diogenes_plan::macos::MacosPlan;
use diogenes_ui_model::AppDefinition;

/// What `definition` becomes on macOS, by `rules`, and by `overrides` where the
/// app knows better (0001 D3.1).
///
/// Pure and total: the same arguments give the same plan on every host, and every
/// run-time variation is in the plan as a condition or a policy.
///
/// It may take the reference rule of 0015 D5 as given: a thing named in a *field*
/// exists wherever the field does. An entry in a *list* of references lapses where
/// its thing is not offered on macOS, so lists are filtered.
///
/// # Panics
///
/// Always, until roadmap package M1.D writes it.
pub fn resolve_macos(definition: &AppDefinition, rules: &MacosIdiomRules, overrides: &[MacosOverride]) -> IdiomResolution<MacosPlan> {
    let _ = (definition, rules, overrides);
    unimplemented!("macOS's rules are not written yet: roadmap package M1.D (docs/roadmap.md)")
}
