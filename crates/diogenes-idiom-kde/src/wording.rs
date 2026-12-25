//! What the resolver does with words: the plan's label for a declared phrase, and
//! what KDE says of its own accord.

use std::borrow::Cow;

use diogenes_plan::{PlanLabel, PlanLabelText, PlanMessage, PlanMessageText};
use diogenes_ui_model::MessageKey;

/// KDE's words, already in its capitals.
pub(crate) fn words(text: impl Into<Cow<'static, str>>) -> PlanLabel {
    PlanLabel { text: PlanLabelText::Platform { text: text.into() }, ellipsis: false, access_key: None }
}

/// The same words with nothing after them: a title, where the ellipsis of the
/// command has nothing left to announce.
pub(crate) fn without_ellipsis(label: &PlanLabel) -> PlanLabel {
    PlanLabel { ellipsis: false, access_key: None, ..label.clone() }
}

/// A declared message. KDE keeps its full stop (0015 D2.3).
pub(crate) fn told(key: MessageKey) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Declared(key), shows_final_full_stop: true }
}

/// Something KDE says of its own accord.
pub(crate) fn platform_tells(text: impl Into<Cow<'static, str>>) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true }
}
