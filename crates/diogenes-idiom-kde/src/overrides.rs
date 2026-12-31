//! How an app overrides a rule of KDE Plasma's (0001 D5).

use std::borrow::Cow;

use diogenes_plan::{IdiomRuleId, PlanLabel};
use diogenes_plan::kde::{KdeKeySequence, KdeMenuPlan, KdePartRealisation, KdeToolBarPriority, KdeWindowPlan};
use diogenes_ui_model::{ActionId, DeclaredRef, ParamConstant};

/// "Not that rule, here; this instead, because."
///
/// Written as a `const` in the app's own idiom crate, one file per platform, so
/// that the definition stays free of platform nouns. An override that no longer
/// changes anything, or whose rule no longer decides its subject, fails
/// `cargo xtask plan --check` (0001 D5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeOverride {
    /// The declared thing it is about (0001 "Amendments", 9).
    pub subject: DeclaredRef,
    /// The rule that decides this without it.
    pub supersedes: IdiomRuleId,
    /// What happens instead.
    pub change: KdeOverrideChange,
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
pub enum KdeOverrideChange {
    /// Put an action on this surface: move it, reorder it, or add it there. It
    /// leaves the surface where the superseded rule had put it. If that rule had
    /// left it out, it is added and stays where it otherwise is.
    ///
    /// Only what our `.rc` places can be moved, in all of these: a standard action
    /// is where KXmlGui's `ui_standards.rc` puts it.
    Place {
        /// Where.
        on: KdeSurface,
        /// In front of this one; at the end of the app's own if `None`.
        before: Option<ActionId>,
    },
    /// Keep an action off this surface. It must still be in a menu (0001 D3.6).
    WithholdFrom(KdeSurface),
    /// Give a group a menu of its own in the menu bar, titled so: how Ark's
    /// "Archive" and "File" come about without an authored menu bar
    /// (0002 "Consequences"). Its standard actions stay where KDE has them, so of
    /// Ark's two only one can be had so (`docs/research/kde-idiom-rules.md`).
    TopLevelMenu {
        /// The menu's `name` in the `.rc`. In files users keep.
        name: &'static str,
        /// Its title.
        title: PlanLabel,
    },
    /// Call the subject this. Not a standard action: KDE names it. A job is called by two words: [`RelabelJob`](Self::RelabelJob).
    Relabel(PlanLabel),
    /// Call the job of an operation this, while it runs and if it has failed.
    RelabelJob {
        /// "Extracting".
        activity: PlanLabel,
        /// The same act as a bare verb: "Extract".
        act: PlanLabel,
    },
    /// Give the dialog in which an action asks for a file or a folder this title. Its button keeps
    /// what it says. For an action whose name does not say enough of what will happen.
    RelabelDialog(PlanLabel),
    /// Give an action these default shortcuts. Not a standard action: KDE binds it.
    DefaultShortcuts(Cow<'static, [KdeKeySequence]>),
    /// Let an action keep or lose its text on toolbars.
    ToolBarPriority(KdeToolBarPriority),
    /// Let a setting be this until somebody sets it (0048 section 2).
    SettingDefault(ParamConstant),
    /// Replace what the rules made of the subject with a hand-written fragment.
    /// It will be marked `Because::Authored` (0001 D5.3).
    Authored(KdeAuthoredFragment),
}

/// The surfaces an action can be placed on by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSurface {
    /// A menu of the menu bar, by its `name` in the `.rc`: `settings`.
    Menu(&'static str),
    /// `mainToolBar`.
    MainToolBar,
    /// The context menu of the scene's collection.
    ContextMenu,
}

/// A hand-written piece of a [`KdePlan`](diogenes_plan::kde::KdePlan).
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(clippy::large_enum_variant, reason = "as above")]
pub enum KdeAuthoredFragment {
    /// For a scene: its whole window.
    Window(KdeWindowPlan),
    /// For a group: its menu.
    Menu(KdeMenuPlan),
    /// For a part: what it is here.
    Part(KdePartRealisation),
}
