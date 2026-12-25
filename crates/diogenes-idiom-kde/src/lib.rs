//! The KDE Plasma idiom: the rule table that says what KDE Plasma does with
//! each kind of declared thing, `resolve_kde`, which applies it to a
//! definition and yields that platform's plan, the override types an app may
//! use to supersede a rule, and the emitters for the platform's static
//! artifacts (0001 D3, D5, D6).
//!
//! It is pure: KDE Plasma is a value here, not the machine this runs on, so
//! the plan is resolved, checked in and reviewed on any host. Its `platform`
//! metadata is `kde` all the same, because this is code written for one
//! platform and `cargo xtask layout --report` counts it as such.
//!
//! Nothing is implemented here yet: roadmap package M0.3a (signatures), M1.C
//! (`docs/roadmap.md`).

// A pure crate (0001 D1.4): nothing here may observe the machine it runs on.
// The deny-list these lints read is the `clippy.toml` at the repository root;
// `cargo xtask layout --check` fails if this attribute is removed.
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    clippy::iter_over_hash_type
)]
