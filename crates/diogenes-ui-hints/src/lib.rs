//! The hints: what a definition says about an action, an operation or a
//! collection that a platform's idiom rules read in order to decide where and
//! how it is offered (how prominent, how consequential, which standard role).
//!
//! A hint states a fact only the author knows, in words no platform owns. It
//! never says where something goes. "A user would be surprised not to see
//! this" ([`ActionProminence::InView`]) is a hint; "in the toolbar" is not,
//! because what that fact turns into is each platform's to say.
//!
//! They live in a crate of their own so that a realiser cannot name one: a
//! realiser that could branch on a hint would be making an idiom decision,
//! and then a plan would no longer be the whole of what a platform shows
//! (0001 D4.4). `diogenes-ui-model` does not re-export this crate, and
//! `diogenes-realise-*` may not depend on it. `cargo xtask layout --check`
//! enforces the second from the manifests, and the first as far as a scan
//! of the vocabulary's source for `pub use` can.
//!
//! The list of hint types is 0002 D9; each is defined in the section its own
//! documentation cites. Every enum here is closed on purpose: rule tables
//! match it exhaustively, so a new member is a compile error in each of the
//! four idiom crates until that platform has an answer for it.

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

mod action;
mod collection;
mod consequence;
mod icon;
mod setting;
mod shortcut;

pub use action::{ActionGroupAbout, ActionProminence, StandardActionRole};
pub use collection::{CollectionShape, ColumnStanding, DetailSubject};
pub use consequence::{OperationConsequence, OperationReversal, QuestionChoiceRole};
pub use icon::SemanticIcon;
pub use setting::StandardSettingRole;
pub use shortcut::{ShortcutIntent, ShortcutKey};
