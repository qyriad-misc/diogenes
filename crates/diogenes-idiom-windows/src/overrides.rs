//! How an app overrides a rule of Windows's (0001 D5).

use std::borrow::Cow;

use diogenes_plan::{IdiomRuleId, PlanLabel};
use diogenes_plan::windows::{WindowsAccelerator, WindowsAccessKey, WindowsPartRealisation, WindowsPlacement, WindowsScenePlan};
use diogenes_ui_model::{ActionId, DeclaredRef, ParamConstant};

/// "Not that rule, here; this instead, because."
///
/// Written as a `const` in the app's own idiom crate, one file per platform, so
/// that the definition stays free of platform nouns. An override that no longer
/// changes anything, or whose rule no longer decides its subject, fails
/// `cargo xtask plan --check` (0001 D5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsOverride {
    /// The declared thing it is about (0001 "Amendments", 9).
    pub subject: DeclaredRef,
    /// The rule that decides this without it.
    pub supersedes: IdiomRuleId,
    /// What happens instead.
    pub change: WindowsOverrideChange,
    /// Why the rule is wrong here.
    pub reason: &'static str,
    /// The first-party app, guideline or research entry that shows it.
    pub cites: &'static str,
}

impl WindowsOverride {
    /// Whether it is about an access key, which is settled when everything else is.
    pub(crate) fn is_of_an_access_key(&self) -> bool {
        matches!(self.change, WindowsOverrideChange::AccessKey(_))
    }
}

/// What an override does instead of the rule (0001 D5.2–D5.3).
///
/// All of it is arrangement. Nothing here can declare an action or take an
/// offered one off the platform: that is `offered_on`, in the definition.
#[expect(clippy::large_enum_variant, reason = "overrides are a few constants, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsOverrideChange {
    /// Put an action exactly here and nowhere else. The classic menu bar is not
    /// a choice: every action is in it (0005 D5.5).
    Place(Cow<'static, [WindowsPlacement]>),
    /// Move an action, on every surface it is on, in front of this one.
    Before(ActionId),
    /// Call the subject this. For a group, this titles its classic menu.
    Relabel(PlanLabel),
    /// Give an action these keys, or none.
    Accelerator(Option<WindowsAccelerator>),
    /// Give an action this key tip, or none.
    AccessKey(Option<WindowsAccessKey>),
    /// Let a setting be this until somebody sets it (0048 section 2).
    SettingDefault(ParamConstant),
    /// Replace what the rules made of the subject with a hand-written fragment.
    /// It will be marked `Because::Authored` (0001 D5.3).
    Authored(WindowsAuthoredFragment),
}

/// A hand-written piece of a [`WindowsPlan`](diogenes_plan::windows::WindowsPlan).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsAuthoredFragment {
    /// For a scene: its whole frame, and what its parts are.
    Scene(WindowsScenePlan),
    /// For a part: what it is here.
    Part(WindowsPartRealisation),
}
