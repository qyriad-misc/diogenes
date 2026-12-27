//! What the toy definition (`crates/diogenes-ui-model/tests/toy/`) becomes on
//! each platform, written by hand.
//!
//! They show that the plan vocabulary can say everything the toy asks for, and
//! they are what plans look like until resolvers write real ones. They are *not*
//! the idiom: where one of them and a rule table disagree, the table is right.
//!
//! Each plan is one expression, in a file of its own, and is compiled twice:
//!
//! - in [`written`], as a `static`, every collection `Cow::Borrowed`, as a
//!   checked-in `plans/<platform>/plan.rs` is;
//! - in [`built`], as a function, every collection `Cow::Owned`, as a resolver
//!   builds it.
//!
//! `list!` and `text!` mean one or the other, and `helper!` is what makes a
//! `const fn` in the first and a plain one in the second. An idiom crate's tests
//! include this file by path.

#![allow(dead_code, unused_imports, reason = "each test crate that includes this uses its own part of it")]

#[path = "../../../diogenes-ui-model/tests/toy/ids.rs"]
pub mod ids;

/// What every plan file uses.
mod vocabulary {
    pub use std::borrow::Cow;

    pub use diogenes_plan::{Because, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanJobLineOrder, PlanJobLineStep, PlanLabel, PlanLabelText, PlanMessage, PlanMessageText, PlanPlaceholderCondition, PlannedColumnMemory, PlannedSortOffer, PlannedWidthMemory, PlanTold, SettingDefaultPlan};
    pub use diogenes_ui_model::*;

    pub use super::ids::*;

    /// A rule of nobody's, with a citation that is somebody's.
    pub const fn rule(id: &'static str, cites: &'static str) -> Because {
        Because::Rule { rule: IdiomRuleId(id), cites }
    }

    /// What a job's line does with one circumstance.
    pub const fn step(circumstance: JobCircumstance, answer: PlanJobLineAnswer, because: Because) -> PlanJobLineStep {
        PlanJobLineStep { circumstance, answer, because }
    }

    /// The phrase's title casing.
    pub const fn title(key: &'static str) -> PlanLabel {
        PlanLabel::phrase(PhraseKey(key), PlanCasing::Title)
    }

    /// The phrase's sentence casing.
    pub const fn sentence(key: &'static str) -> PlanLabel {
        PlanLabel::phrase(PhraseKey(key), PlanCasing::Sentence)
    }

    /// A declared message.
    pub const fn told(key: &'static str, shows_final_full_stop: bool) -> PlanMessage {
        PlanMessage { text: PlanMessageText::Declared(MessageKey(key)), shows_final_full_stop }
    }
}

/// The plans as checked-in ones are: `static`, borrowing everything.
pub mod written {
    use super::vocabulary::*;

    macro_rules! list {
        ($($item:expr),* $(,)?) => { Cow::Borrowed(const { &[$($item),*] }) };
    }
    macro_rules! text {
        ($text:expr) => { Cow::Borrowed($text) };
    }
    macro_rules! helper {
        ($($signature_and_body:tt)*) => { const $($signature_and_body)* };
    }

    use diogenes_plan::{gnome::GnomePlan, kde::KdePlan, macos::MacosPlan, windows::WindowsPlan};

    helper! {
        fn words(text: &'static str) -> PlanLabel {
            PlanLabel { text: PlanLabelText::Platform { text: text!(text) }, ellipsis: false, access_key: None }
        }
    }
    helper! {
        fn platform_says(text: &'static str) -> PlanMessage {
            PlanMessage { text: PlanMessageText::Platform { text: text!(text) }, shows_final_full_stop: true }
        }
    }

    pub static GNOME_PLAN: GnomePlan = include!("gnome.rs");
    pub static KDE_PLAN: KdePlan = include!("kde.rs");
    pub static MACOS_PLAN: MacosPlan = include!("macos.rs");
    pub static WINDOWS_PLAN: WindowsPlan = include!("windows.rs");
}

/// The plans as resolvers make them: values, owning everything.
pub mod built {
    use super::vocabulary::*;

    macro_rules! list {
        ($($item:expr),* $(,)?) => { Cow::Owned(vec![$($item),*]) };
    }
    macro_rules! text {
        ($text:expr) => { Cow::Owned(String::from($text)) };
    }
    macro_rules! helper {
        ($($signature_and_body:tt)*) => { $($signature_and_body)* };
    }

    use diogenes_plan::{gnome::GnomePlan, kde::KdePlan, macos::MacosPlan, windows::WindowsPlan};

    helper! {
        fn words(text: &'static str) -> PlanLabel {
            PlanLabel { text: PlanLabelText::Platform { text: text!(text) }, ellipsis: false, access_key: None }
        }
    }
    helper! {
        fn platform_says(text: &'static str) -> PlanMessage {
            PlanMessage { text: PlanMessageText::Platform { text: text!(text) }, shows_final_full_stop: true }
        }
    }

    pub fn gnome_plan() -> GnomePlan {
        include!("gnome.rs")
    }
    pub fn kde_plan() -> KdePlan {
        include!("kde.rs")
    }
    pub fn macos_plan() -> MacosPlan {
        include!("macos.rs")
    }
    pub fn windows_plan() -> WindowsPlan {
        include!("windows.rs")
    }
}
