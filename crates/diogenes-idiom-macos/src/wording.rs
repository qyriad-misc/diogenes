//! What the resolver does with words.

use std::borrow::Cow;

use diogenes_plan::{PlanCasing, PlanLabel, PlanLabelText, PlanMessage, PlanMessageText};
use diogenes_ui_model::{MessageKey, PhraseKey};

/// macOS's words, already in its capitals.
pub(crate) fn words(text: impl Into<Cow<'static, str>>) -> PlanLabel {
    PlanLabel { text: PlanLabelText::Platform { text: text.into() }, ellipsis: false, access_key: None }
}

/// The app's words. Never with the letter the author had in mind for other
/// platforms: macOS has no mnemonics.
pub(crate) fn phrase(key: PhraseKey, casing: PlanCasing) -> PlanLabel {
    PlanLabel::phrase(key, casing)
}

/// The same words with nothing after them: a toolbar's label, a heading, a button of
/// the very panel the ellipsis announced.
pub(crate) fn without_ellipsis(label: &PlanLabel) -> PlanLabel {
    PlanLabel { ellipsis: false, ..label.clone() }
}

/// A declared message: "complete sentences, sentence-style capitalization, and
/// appropriate punctuation" (`human-interface-guidelines/alerts`).
pub(crate) fn told(key: MessageKey) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Declared(key), shows_final_full_stop: true }
}

/// Something macOS says of its own accord.
pub(crate) fn platform_tells(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true }
}
