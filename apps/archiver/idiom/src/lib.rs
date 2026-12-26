//! The archive manager's overrides: one file per platform of typed changes
//! to what that platform's rules produced, each naming the rule it
//! supersedes and why (0001 D5.2).
//!
//! No shipped binary depends on this crate: overrides are applied when
//! plans are resolved, never at run time (0001 D4.4).
//!
//! The layer `ui-pure` is `ARCHITECTURE.md`'s assignment (G8); 0001 D7 marks
//! this crate pure.
//!
//! There are two, on KDE and about one action. A definition this small should need none, and wanting
//! one is a finding about a rule or about the vocabulary before it is an entry
//! here (0001 D5, "Revisit if"). What these found: a definition cannot say what it is
//! called where one command does something to the selection or else to everything.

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

mod gnome;
mod kde;
mod macos;
mod windows;

pub use gnome::GNOME_OVERRIDES;
pub use kde::KDE_OVERRIDES;
pub use macos::MACOS_OVERRIDES;
pub use windows::WINDOWS_OVERRIDES;
