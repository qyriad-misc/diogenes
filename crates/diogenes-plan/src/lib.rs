//! The plans: what a definition becomes on one platform, written in that
//! platform's own nouns, with a reason (`Because`) on every node.
//!
//! A plan is the only thing a realiser reads to learn what to build, which is
//! why the four plan types, their conditions, `IdiomRuleId` and `PlanDigest`
//! live here, below both the idiom crates that write plans and the realisers
//! that execute them (0001 D3.2, D4.2, D7).
//!
//! Nothing is implemented here yet: roadmap package M0.3a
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
