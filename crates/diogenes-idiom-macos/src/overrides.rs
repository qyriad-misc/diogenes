//! How an app overrides a rule of macOS's (0001 D5).

use diogenes_plan::{IdiomRuleId, PlanLabel};
use diogenes_plan::macos::{MacosKeyEquivalent, MacosMenuPlan, MacosPartRealisation, MacosVisibilityPriority, MacosWindowPlan};
use diogenes_ui_model::{ActionGroupId, ActionId, DeclaredRef, ParamConstant};

/// "Not that rule, here; this instead, because."
///
/// Written as a `const` in the app's own idiom crate, one file per platform, so
/// that the definition stays free of platform nouns. An override that no longer
/// changes anything, or whose rule no longer decides its subject, fails
/// `cargo xtask plan --check` (0001 D5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosOverride {
    /// The declared thing it is about (0001 "Amendments", 9).
    pub subject: DeclaredRef,
    /// The rule that decides this without it.
    pub supersedes: IdiomRuleId,
    /// What happens instead.
    pub change: MacosOverrideChange,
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
pub enum MacosOverrideChange {
    /// Put an action on this surface: move it, reorder it, or add it there.
    Place {
        /// Where.
        on: MacosSurface,
        /// In front of this one; at the end if `None`.
        before: Option<ActionId>,
    },
    /// Keep an action off this surface. It must still be in the menu bar
    /// (0001 D3.6).
    WithholdFrom(MacosSurface),
    /// Call the subject this. For a group, this titles its menu.
    Relabel(PlanLabel),
    /// Give an action this key equivalent, or none.
    KeyEquivalent(Option<MacosKeyEquivalent>),
    /// Let a toolbar item give way sooner or later.
    VisibilityPriority(MacosVisibilityPriority),
    /// Let a setting be this until somebody sets it (0048 section 2).
    SettingDefault(ParamConstant),
    /// Replace what the rules made of the subject with a hand-written fragment.
    /// It will be marked `Because::Authored` (0001 D5.3).
    Authored(MacosAuthoredFragment),
}

/// The surfaces an action can be placed on by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosSurface {
    /// The menu of the menu bar that holds this group.
    MenuOf(ActionGroupId),
    /// The toolbar's default set.
    ToolbarDefault,
    /// The toolbar's allowed set only: in the customisation sheet.
    ToolbarAllowed,
    /// The context menu of the scene's collection.
    ContextMenu,
}

/// A hand-written piece of a [`MacosPlan`](diogenes_plan::macos::MacosPlan).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacosAuthoredFragment {
    /// For a scene: its whole window.
    Window(MacosWindowPlan),
    /// For a group: its menu.
    Menu(MacosMenuPlan),
    /// For a part: what it is here.
    Part(MacosPartRealisation),
}
