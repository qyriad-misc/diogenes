//! The archive manager, defined: `ARCHIVER`, the one `static`
//! `AppDefinition` every platform's interface, scripting surface and
//! artifacts are resolved from, and the app's closed enums of ids
//! (0001 D1–D2).
//!
//! The layer `ui-pure` is `ARCHITECTURE.md`'s assignment (G8); 0001 D7 marks
//! this crate pure.
//!
//! Nothing is implemented here yet: roadmap package M1.A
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
