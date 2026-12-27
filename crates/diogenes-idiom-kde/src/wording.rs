//! What the resolver does with words: the plan's label for a declared phrase, and
//! what KDE says of its own accord.

use std::borrow::Cow;

use diogenes_plan::{PlanLabel, PlanLabelText, PlanMessage, PlanMessageText, render_label};
use diogenes_ui_model::{MessageKey, PhraseDeclaration};

/// The access key of `KStandardGuiItem::cancel()`, whose text is "&Cancel"
/// (<https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kstandardguiitem.cpp#L157>). KDE's translations have others.
pub(crate) const LETTER_OF_CANCEL: char = 'c';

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

/// `label`, whose access key gives way if another button has it: to the first letter of a word that is free, and failing that to any that is.
/// It has none if there is no such letter, and none if it had none: KDE gives that one by itself.
pub(crate) fn giving_way(label: PlanLabel, taken: char, phrases: &[PhraseDeclaration]) -> PlanLabel {
    if label.access_key.is_none_or(|key| !key.eq_ignore_ascii_case(&taken)) {
        return label;
    }
    let words = render_label(&label, phrases).to_lowercase();
    let is_free = |letter: &char| letter.is_alphanumeric() && *letter != taken;
    let first_letters = words.split_whitespace().filter_map(|word| word.chars().next());
    PlanLabel { access_key: first_letters.chain(words.chars()).find(is_free), ..label }
}
