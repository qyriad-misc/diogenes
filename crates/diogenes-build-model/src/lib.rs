//! The build as data: what a target is (platform, architecture, and what
//! it is compiled against), the table of build steps, and `resolve_build`,
//! the pure function that says what a host can produce for a target and
//! which holes it leaves (0009 D5–D6).
//!
//! It is pure in 0001 D1.4's sense, with the ui-pure crates (0009 D4.4): no
//! environment, file system, clock or process (0009 D5).
//!
//! Nothing is implemented here yet: roadmap package M1.P, M9.A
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
