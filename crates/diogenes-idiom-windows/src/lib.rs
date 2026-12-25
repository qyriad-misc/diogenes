//! The Windows idiom: the rule table that says what Windows does with
//! each kind of declared thing, [`resolve_windows`], which applies it to a
//! definition and yields that platform's plan, the override types an app may
//! use to supersede a rule, and the emitters for the platform's static
//! artifacts (0001 D3, D5, D6).
//!
//! It is pure: Windows is a value here, not the machine this runs on, so
//! the plan is resolved, checked in and reviewed on any host. Its `platform`
//! metadata is `windows` all the same, because this is code written for one
//! platform and `cargo xtask layout --report` counts it as such.
//!
//! | To see | Read |
//! |---|---|
//! | what Windows does, and what shows it | `standard.rs`: every row, with its citation |
//! | what can be a row | `rules.rs` |
//! | how rows are applied | `resolve.rs` and `resolve/` |
//! | how an app says otherwise | [`WindowsOverride`], applied by `supersede.rs` |
//! | what every plan has to satisfy | [`windows_conformance`] |
//!
//! What was read to write the rows, and what this makes of the archive manager, is
//! in `docs/research/windows-idiom-rules.md`. The emitters are not written yet, and
//! each says which roadmap package it waits for.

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

pub use artifacts::{emit_windows_identity_manifest_extensions, emit_windows_app_actions_definition, emit_windows_registry_verbs, emit_windows_dispid_table};
pub use conformance::{WindowsConformanceFailure, windows_conformance};
pub use overrides::{WindowsAuthoredFragment, WindowsOverride, WindowsOverrideChange};
pub use rules::WindowsIdiomRules;

use diogenes_plan::IdiomResolution;
use diogenes_plan::windows::WindowsPlan;
use diogenes_ui_model::AppDefinition;

/// What `definition` becomes on Windows, by `rules`, and by `overrides` where the
/// app knows better (0001 D3.1).
///
/// Pure and total: the same arguments give the same plan on every host, and every
/// run-time variation is in the plan as a condition or a policy.
///
/// It may take the reference rule of 0015 D5 as given: a thing named in a *field*
/// exists wherever the field does. An entry in a *list* of references lapses where
/// its thing is not offered on Windows, so lists are filtered.
///
/// What no rule answers is a diagnostic, never a guess, and the plan is there all
/// the same. The definition must be well-formed; of one that is not, the plan is as
/// good as what could be looked up.
pub fn resolve_windows(definition: &AppDefinition, rules: &WindowsIdiomRules, overrides: &[WindowsOverride]) -> IdiomResolution<WindowsPlan> {
    resolve::resolve(definition, rules, overrides)
}
