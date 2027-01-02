//! The plans: what a definition becomes on one platform, written in that
//! platform's own nouns, with a reason ([`Because`]) on every node that is the
//! result of a decision.
//!
//! A plan is the only thing a realiser reads to learn what to build. If a
//! realiser has to choose something, or wishes it could see a hint, the plan is
//! missing a noun: add the noun (0001 D4.4).
//!
//! # The four plans are four, on purpose
//!
//! | Module | The plan | Speaks of |
//! |---|---|---|
//! | [`gnome`] | [`GnomePlan`](gnome::GnomePlan) | `GAction`s, header bars, the primary menu, `AdwBreakpoint` conditions |
//! | [`kde`] | [`KdePlan`](kde::KdePlan) | the action collection, `KStandardAction`, the KXMLGUI file's menus and toolbars, KDE's dialog classes |
//! | [`macos`] | [`MacosPlan`](macos::MacosPlan) | the menu bar, `NSToolbar` identifiers and priorities, sheets, the scripting dictionary |
//! | [`windows`] | [`WindowsPlan`](windows::WindowsPlan) | frames and their bands, command bar placements, accelerators, the classic menu bar |
//!
//! They share ids, provenance, the way wording is looked up, when a
//! placeholder is shown ([`PlanPlaceholderCondition`]) and how one says that it
//! has nothing for a case ([`PlanTold`]), all of it in this module, and two functions that evaluate a datum of theirs so that realisers go on
//! holding no rules: [`place_document`] (0001 D3.2, amended by 0021) and
//! [`PlanJobLineOrder::told`], which finds what a job's line tells of several things that
//! are true of it (0054). What each setting is until somebody sets it is said in one type too
//! ([`SettingDefaultPlan`]; 0048 section 3): it has no noun of a platform. Nor has
//! what a person does to a list's columns ([`PlannedSortOffer`],
//! [`PlannedColumnMemory`], and [`KeptColumns`], which is what is written of it; 0056).
//! Nothing else. Two of them having a type of
//! similar shape is not duplication to be factored out: a `KMessageBox` and an
//! `AdwAlertDialog` differ in what can be said about them, and a common type
//! would be the generic "concrete UI" layer this project exists to avoid.
//!
//! # Rules every plan type follows (0001 D3.2, D4)
//!
//! - `Debug + Clone + PartialEq + Eq`. Collections are `Cow<'static, [T]>` and
//!   computed strings `Cow<'static, str>`, so that a resolver can build the
//!   value (`Owned`) and a checked-in `static` can be it (`Borrowed`), and the
//!   two compare equal.
//! - Every node that is the result of a decision has a [`Because`], or is part of
//!   one that has: the nearest `because` around a node speaks for it.
//! - What a node's documentation says of it holds for every one of its kind, never
//!   varies, and is as much a part of the plan as its fields. A realiser that needs to
//!   know something neither says has found a missing noun.
//! - What picks among texts by the store's state is data (0054 section 1). Where several facts can
//!   hold together the plan has their order; where they exclude each other by what they
//!   mean, the store names the case and the plan has something for each. A lone yes or no
//!   may be in the documentation, with a link to the store's method that answers it.
//! - What varies at run time says so, with that platform's closed
//!   `<P>PlanCondition`, with a policy for the toolkit's own machinery, or with
//!   the id of a declared observable. A realiser evaluates; it does not decide.
//! - What the *definition* already states as a plain fact is not repeated: a
//!   column's value type and alignment, which observable enables an action, the
//!   app's name and version. A realiser is given the definition for those
//!   (0001 D4.1). What it may not learn there is anything a hint says, so where
//!   a hint matters (which role an action has, whether a collection is
//!   hierarchical) the plan states the outcome.
//!
//! # The questions a running job puts (0018 item 4)
//!
//! This crate does not know the job vocabulary (0001 D7), and a plan does not name
//! the *kinds* of question a job has. Roadmap packages M2.I–K give each plan one
//! struct with one field per kind (a name that is taken, a password, an entry that
//! failed), so that none can be left out. The realiser's exhaustive `match` over
//! `JobPromptQuestion` picks the field, and stops compiling when a kind is added.
//!
//! What the vocabulary holds so far, and what was left out for which later
//! package, is in `docs/research/plan-vocabulary.md`.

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

mod argument;
mod because;
mod columns;
mod condition;
mod digest;
pub mod gnome;
mod housing;
mod job_line;
pub mod kde;
pub mod macos;
mod resolution;
mod setting;
mod told;
pub mod windows;
mod wording;

pub use argument::{PlanArgument, PlanArgumentProblem, PlanSaid, PlanTextSlot, argument_faults};
pub use because::{Because, IdiomRuleId};
pub use columns::{
    ColumnThere, KeptColumn, KeptColumnProblem, KeptColumns, PlannedColumnMemory, PlannedSortOffer, PlannedWidthMemory, columns_remembered_as,
    has_a_widest_text,
};
pub use condition::PlanPlaceholderCondition;
pub use digest::{PlanDigest, PlanSealedArtifact};
pub use housing::{DocumentPlacement, DocumentPlacementPlan, DocumentToPlace, HousedWindow, PlacedIn, place_document};
pub use job_line::{PlanJobLineAnswer, PlanJobLineOrder, PlanJobLineStep, PlanJobLineWords, job_line_faults};
pub use resolution::{IdiomDiagnostic, IdiomResolution};
pub use setting::{SettingDefaultFault, SettingDefaultPlan, setting_default_faults};
pub use told::PlanTold;
pub use wording::{
    PlanCasing, PlanLabel, PlanLabelText, PlanMessage, PlanMessageText, PlanMnemonicMarker, escape_mnemonic_markers, render_label,
    render_label_with_mnemonic, render_message,
};
