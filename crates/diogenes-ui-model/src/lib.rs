//! The vocabulary an application is defined in: `AppDefinition`, the
//! declarations it is made of, the wire-id families, `Platform` and
//! `closed_keys!`.
//!
//! A definition states what can be done and what there is to show, and
//! nothing about menus, buttons or windows. It is one `static` value, built
//! only from data, so that it can be resolved for all four platforms on any
//! host (0001 D1–D2; 0002 D1–D8).
//!
//! Nothing is implemented here yet: roadmap package M0.2a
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
