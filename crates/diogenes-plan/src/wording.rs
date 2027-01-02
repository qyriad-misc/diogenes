//! Wording: how a plan says what a thing is called and what the user is told,
//! and the shared functions that turn that into text.
//!
//! These types are the one thing besides ids and provenance that the four plans
//! have in common, because 0002 D8.2 rules one shared function over "a plan
//! label" and 0001 Deferred 3 wants no wording rule in a realiser. What a label
//! does *not* hold is what differs in kind between platforms: its shortcut and
//! icon are in each plan's own nouns, on the action.

use std::borrow::Cow;

use diogenes_ui_model::{MessageDeclaration, MessageKey, PhraseDeclaration, PhraseKey};

/// What something is called on this platform, with everything decided that the
/// phrase leaves open (0002 D8.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlanLabel {
    /// The words.
    pub text: PlanLabelText,
    /// Whether an ellipsis follows them. By the platform's rule, never by the
    /// author's: the three rules key on different things (0002 D3.2). A
    /// question's heading never has one (0015 "Consequences").
    pub ellipsis: bool,
    /// The letter that invokes it from the keyboard where the platform marks
    /// one: a mnemonic. Clashes within a surface are already resolved (0002
    /// Deferred 4). `None` also where the toolkit chooses, or where the platform
    /// has none (macOS).
    pub access_key: Option<char>,
}

impl PlanLabel {
    /// A declared phrase, with no ellipsis and no access key.
    pub const fn phrase(key: PhraseKey, casing: PlanCasing) -> Self {
        Self { text: PlanLabelText::Phrase { key, casing }, ellipsis: false, access_key: None }
    }

    /// The platform's own words, with no ellipsis and no access key.
    pub const fn platform(text: &'static str) -> Self {
        Self { text: PlanLabelText::Platform { text: Cow::Borrowed(text) }, ellipsis: false, access_key: None }
    }

    /// The phrase it names that `catalogue` does not have. A rule takes its keys
    /// from the definition, but an override can name any.
    pub fn undeclared_phrase(&self, catalogue: &[PhraseDeclaration]) -> Option<PhraseKey> {
        match &self.text {
            PlanLabelText::Phrase { key, .. } if !catalogue.iter().any(|phrase| phrase.key == *key) => Some(*key),
            PlanLabelText::Phrase { .. } | PlanLabelText::Platform { .. } => None,
        }
    }

    /// The same, followed by an ellipsis.
    pub const fn with_ellipsis(mut self) -> Self {
        self.ellipsis = true;
        self
    }

    /// The same, invoked by this letter.
    pub const fn with_access_key(mut self, key: char) -> Self {
        self.access_key = Some(key);
        self
    }
}

/// Whose words a label has.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlanLabelText {
    /// The app's: a declared phrase, in the casing this platform wants here.
    Phrase {
        /// The phrase.
        key: PhraseKey,
        /// Which of its two spellings.
        casing: PlanCasing,
    },
    /// The platform's, from its idiom crate's tables: "About Herbarium",
    /// "Cancel". Already in that platform's casing. (Words the *toolkit*
    /// supplies at run time, as `KStandardAction` does, are not a label at all:
    /// the plan names the toolkit's thing.)
    Platform {
        /// The words, without ellipsis or mnemonic marker.
        text: Cow<'static, str>,
    },
}

/// Which spelling of a phrase to show. Both are written by the author; nothing
/// computes one from the other (0002 D8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlanCasing {
    /// "Extract To".
    Title,
    /// "Extract to".
    Sentence,
}

/// Something the user is told, in sentences.
///
/// Not a label: it has one casing, no ellipsis and no access key, so none can
/// be written (0015 D2, "Consequences").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlanMessage {
    /// The sentences.
    pub text: PlanMessageText,
    /// Whether the final full stop is shown. GNOME leaves it out of a message
    /// of one sentence; the other three keep it. The resolver states the outcome
    /// here so that no realiser inspects the text (0015 D2.3).
    pub shows_final_full_stop: bool,
}

impl PlanMessage {
    /// The message it names that `catalogue` does not have.
    pub fn undeclared_message(&self, catalogue: &[MessageDeclaration]) -> Option<MessageKey> {
        match &self.text {
            PlanMessageText::Declared(key) if !catalogue.iter().any(|message| message.key == *key) => Some(*key),
            PlanMessageText::Declared(_) | PlanMessageText::Platform { .. } => None,
        }
    }
}

/// Whose sentences a message has.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlanMessageText {
    /// The app's: a declared message.
    Declared(MessageKey),
    /// The platform's, where the app declares nothing to say: what a
    /// destructive operation costs is derived and not authored (0002 D7.1), so
    /// "This cannot be undone." comes from the idiom crate. Written in full,
    /// like a declared one.
    Platform {
        /// The sentences, the last one closed.
        text: Cow<'static, str>,
    },
}

/// The text of a label, for a control that shows no mnemonic or takes it
/// separately (0002 D8.2).
///
/// `catalogue` is `AppDefinition::phrases` (0002 D8.3). Arguments (`{document}`)
/// are left as they stand: their values exist only at run time, and each
/// realiser formats them with its platform's formatters before it puts them in
/// (0003 D5.5).
///
/// A phrase missing from the catalogue is shown as `⟨its-key⟩`. No user should
/// ever see that: a resolver asks every label it puts in a plan
/// [`PlanLabel::undeclared_phrase`] and reports
/// [`IdiomDiagnostic::UndeclaredPhrase`](crate::IdiomDiagnostic::UndeclaredPhrase),
/// on which `cargo xtask plan --check` fails.
/// If it happens anyway, a visible key says what is missing and an empty button
/// would not.
pub fn render_label(label: &PlanLabel, catalogue: &[PhraseDeclaration]) -> String {
    let words = match &label.text {
        PlanLabelText::Platform { text } => text.to_string(),
        PlanLabelText::Phrase { key, casing } => match catalogue.iter().find(|phrase| phrase.key == *key) {
            Some(phrase) => match casing {
                PlanCasing::Title => phrase.title_style.to_owned(),
                PlanCasing::Sentence => phrase.sentence_style.to_owned(),
            },
            None => missing(key.0),
        },
    };

    if label.ellipsis { words + "…" } else { words }
}

/// The character with which a toolkit marks the letter after it as the
/// mnemonic, inside the label's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanMnemonicMarker {
    /// `_Open`: GTK, in a `GMenu` label or a widget with `use-underline`.
    Underscore,
    /// `&Open`: Qt, KXMLGUI's `<text>` and a Win32 `HMENU`.
    Ampersand,
}

impl PlanMnemonicMarker {
    const fn character(self) -> char {
        match self {
            Self::Underscore => '_',
            Self::Ampersand => '&',
        }
    }
}

/// `value` as it must be written into a text whose markers a toolkit reads:
/// every marker character doubled. For what replaces an argument in the result of
/// [`render_label_with_mnemonic`].
pub fn escape_mnemonic_markers(value: &str, marker: PlanMnemonicMarker) -> String {
    let marker = marker.character();
    value.replace(marker, &format!("{marker}{marker}"))
}

/// The text of a label with its access key marked, for a toolkit that reads the
/// mnemonic out of the text.
///
/// The first letter that matches the access key, in either case, is marked. A
/// marker character that is part of the words is doubled, which is how all of
/// these toolkits spell a literal one. A label without an access key still needs
/// the doubling, so a realiser whose toolkit parses markers always comes here
/// and never calls [`render_label`].
///
/// The name of an argument (`{document}`) is not among the words, so nothing in it
/// is marked. A value put in its place afterwards may itself contain the marker:
/// pass it through [`escape_mnemonic_markers`] first, or "R&D.zip" loses its "&"
/// and gains a mnemonic.
///
/// An access key that is not in the words is not marked. The resolver chose it,
/// so that is its mistake to make impossible, and there is nothing a realiser
/// could do better.
pub fn render_label_with_mnemonic(label: &PlanLabel, catalogue: &[PhraseDeclaration], marker: PlanMnemonicMarker) -> String {
    let marker = marker.character();
    let is_access_key = |letter: char| label.access_key.is_some_and(|key| letter.to_lowercase().eq(key.to_lowercase()));

    let words = render_label(label, catalogue);
    let mut marked = String::with_capacity(words.len() + 1);
    let mut is_marked = false;
    let mut in_argument_name = false;

    for letter in words.chars() {
        match letter {
            '{' => in_argument_name = true,
            '}' => in_argument_name = false,
            _ => {}
        }
        if in_argument_name {
            // Left as it stands: whoever fills it in looks for this very name.
        } else if letter == marker {
            marked.push(marker);
        } else if !is_marked && is_access_key(letter) {
            marked.push(marker);
            is_marked = true;
        }
        marked.push(letter);
    }
    marked
}

/// The text of a message, with or without its final full stop as the plan says
/// (0015 D2.3).
///
/// `catalogue` is `AppDefinition::messages`. A final `!` or `?` always stays:
/// it is part of what is said. Arguments and a missing message are treated as
/// in [`render_label`].
pub fn render_message(message: &PlanMessage, catalogue: &[MessageDeclaration]) -> String {
    let sentences = match &message.text {
        PlanMessageText::Platform { text } => text.to_string(),
        PlanMessageText::Declared(key) => match catalogue.iter().find(|declared| declared.key == *key) {
            Some(declared) => declared.text.to_owned(),
            None => return missing(key.0),
        },
    };

    if message.shows_final_full_stop {
        return sentences;
    }
    match sentences.strip_suffix('.') {
        Some(without) => without.to_owned(),
        None => sentences,
    }
}

fn missing(key: &str) -> String {
    format!("⟨{key}⟩")
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOGUE: &[PhraseDeclaration] = &[
        PhraseDeclaration { title_style: "Extract To", sentence_style: "Extract to", ..PhraseDeclaration::new(PhraseKey("extract-to")) },
        PhraseDeclaration { title_style: "{the_vial} Info", sentence_style: "{the_vial} info", ..PhraseDeclaration::new(PhraseKey("info")) },
        PhraseDeclaration { title_style: "R&D_Notes", sentence_style: "R&D_notes", ..PhraseDeclaration::new(PhraseKey("odd")) },
    ];

    const MESSAGES: &[MessageDeclaration] = &[
        MessageDeclaration { text: "It is locked.", ..MessageDeclaration::new(MessageKey("locked")) },
        MessageDeclaration { text: "Keep it?", ..MessageDeclaration::new(MessageKey("keep")) },
    ];

    fn extract_to(casing: PlanCasing) -> PlanLabel {
        PlanLabel::phrase(PhraseKey("extract-to"), casing).with_ellipsis().with_access_key('x')
    }

    #[test]
    fn a_label_is_rendered_as_the_plan_styles_it() {
        assert_eq!(render_label(&extract_to(PlanCasing::Title), CATALOGUE), "Extract To…");
        assert_eq!(render_label(&extract_to(PlanCasing::Sentence), CATALOGUE), "Extract to…");
        assert_eq!(render_label(&PlanLabel::platform("Cancel"), CATALOGUE), "Cancel");
    }

    #[test]
    fn a_mnemonic_is_marked_the_toolkits_way() {
        let label = extract_to(PlanCasing::Title);
        assert_eq!(render_label_with_mnemonic(&label, CATALOGUE, PlanMnemonicMarker::Underscore), "E_xtract To…");
        assert_eq!(render_label_with_mnemonic(&label, CATALOGUE, PlanMnemonicMarker::Ampersand), "E&xtract To…");

        // Only once, whichever case the letter has.
        let label = label.with_access_key('T');
        assert_eq!(render_label_with_mnemonic(&label, CATALOGUE, PlanMnemonicMarker::Ampersand), "Ex&tract To…");
    }

    #[test]
    fn a_marker_that_is_part_of_the_words_is_not_taken_for_a_mnemonic() {
        let odd = PlanLabel::phrase(PhraseKey("odd"), PlanCasing::Title);
        assert_eq!(render_label_with_mnemonic(&odd, CATALOGUE, PlanMnemonicMarker::Ampersand), "R&&D_Notes");
        assert_eq!(render_label_with_mnemonic(&odd, CATALOGUE, PlanMnemonicMarker::Underscore), "R&D__Notes");
    }

    #[test]
    fn an_argument_is_neither_marked_nor_able_to_mark() {
        let info = PlanLabel::phrase(PhraseKey("info"), PlanCasing::Title).with_access_key('i');
        let marked = render_label_with_mnemonic(&info, CATALOGUE, PlanMnemonicMarker::Underscore);
        assert_eq!(marked, "{the_vial} _Info");

        let vial = escape_mnemonic_markers("moss_2", PlanMnemonicMarker::Underscore);
        assert_eq!(marked.replace("{the_vial}", &vial), "moss__2 _Info");
    }

    #[test]
    fn only_a_final_full_stop_is_ever_left_out() {
        let shown = |key, shows_final_full_stop| {
            render_message(&PlanMessage { text: PlanMessageText::Declared(MessageKey(key)), shows_final_full_stop }, MESSAGES)
        };
        assert_eq!(shown("locked", true), "It is locked.");
        assert_eq!(shown("locked", false), "It is locked");
        assert_eq!(shown("keep", false), "Keep it?");
    }

    #[test]
    fn missing_wording_shows_its_key() {
        assert_eq!(render_label(&PlanLabel::phrase(PhraseKey("gone"), PlanCasing::Title), CATALOGUE), "⟨gone⟩");
        let gone = PlanMessage { text: PlanMessageText::Declared(MessageKey("gone")), shows_final_full_stop: true };
        assert_eq!(render_message(&gone, MESSAGES), "⟨gone⟩");
        assert_eq!(gone.undeclared_message(MESSAGES), Some(MessageKey("gone")));
        assert_eq!(PlanLabel::phrase(PhraseKey("gone"), PlanCasing::Title).undeclared_phrase(CATALOGUE), Some(PhraseKey("gone")));
        assert_eq!(PlanLabel::phrase(PhraseKey("odd"), PlanCasing::Title).undeclared_phrase(CATALOGUE), None);
        assert_eq!(PlanLabel::platform("Cancel").undeclared_phrase(CATALOGUE), None);
    }
}
