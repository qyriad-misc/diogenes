//! The hints: what a definition says about an action, an operation or a
//! collection that a platform's idiom rules read in order to decide where and
//! how it is offered (how prominent, how consequential, which standard role).
//!
//! They live in a crate of their own so that a realiser cannot name one: a
//! realiser that could branch on a hint would be making an idiom decision,
//! and then a plan would no longer be the whole of what a platform shows
//! (0001 D4.4). `diogenes-ui-model` does not re-export this crate, and
//! `diogenes-realise-*` may not depend on it. `cargo xtask layout --check`
//! enforces the second from the manifests, and the first as far as a scan
//! of the vocabulary's source for `pub use` can.
//!
//! The list of hint types is 0002 D9.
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
