//! How an app overrides a rule of GNOME's (0001 D5).

use std::borrow::Cow;

use diogenes_plan::{IdiomRuleId, PlanLabel};
use diogenes_plan::gnome::{GnomeAccelerator, GnomeMenuPlan, GnomePartRealisation, GnomePlanCondition, GnomeSelectionIdiom, GnomeWindowPlan};
use diogenes_ui_model::{ActionId, DeclaredRef};

/// "Not that rule, here; this instead, because."
///
/// Written as a `const` in the app's own idiom crate, one file per platform, so
/// that the definition stays free of platform nouns. An override that no longer
/// changes anything, or whose rule no longer decides its subject, fails
/// `cargo xtask plan --check` (0001 D5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeOverride {
    /// The declared thing it is about (0001 "Amendments", 9).
    pub subject: DeclaredRef,
    /// The rule that decides this without it.
    pub supersedes: IdiomRuleId,
    /// What happens instead.
    pub change: GnomeOverrideChange,
    /// Why the rule is wrong here.
    pub reason: &'static str,
    /// The first-party app, guideline or research entry that shows it.
    pub cites: &'static str,
}

/// What an override does instead of the rule (0001 D5.2–D5.3).
///
/// All of it is arrangement. Nothing here can declare an action or take an
/// offered one off the platform: that is `offered_on`, in the definition.
#[expect(clippy::large_enum_variant, reason = "overrides are a few constants, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GnomeOverrideChange {
    /// Put an action on this surface: move it, reorder it, or add it there.
    Place {
        /// Where.
        on: GnomeSurface,
        /// In front of this one; at the end if `None`.
        before: Option<ActionId>,
        /// When it is there. Only a header bar has a say in this.
        shown_when: GnomePlanCondition,
    },
    /// Keep an action off this surface. It must still be somewhere (0001 D3.6).
    WithholdFrom(GnomeSurface),
    /// Call the subject this.
    Relabel(PlanLabel),
    /// Give an action these keys.
    Accelerators(Cow<'static, [GnomeAccelerator]>),
    /// Let a collection part be selected from like this: the way to selection
    /// mode (0002 "Consequences").
    Selection(GnomeSelectionIdiom),
    /// Replace what the rules made of the subject with a hand-written fragment.
    /// It will be marked `Because::Authored` (0001 D5.3).
    Authored(GnomeAuthoredFragment),
}

/// The surfaces an action can be placed on by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeSurface {
    /// The start of the scene's header bar.
    HeaderBarStart,
    /// Its end.
    HeaderBarEnd,
    /// The primary menu.
    PrimaryMenu,
    /// The context menu of the scene's collection.
    ContextMenu,
}

/// A hand-written piece of a [`GnomePlan`](diogenes_plan::gnome::GnomePlan).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GnomeAuthoredFragment {
    /// For a scene: its whole window.
    Window(GnomeWindowPlan),
    /// For a scene: its primary menu.
    PrimaryMenu(GnomeMenuPlan),
    /// For a part: what it is here.
    Part(GnomePartRealisation),
}
