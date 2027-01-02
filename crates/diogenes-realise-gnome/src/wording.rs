//! The plan's words as GTK wants them, and what is said when the plan has a noun this
//! realiser cannot execute yet.

use diogenes_plan::{PlanArgument, PlanLabel, PlanMessage, PlanMnemonicMarker, render_label, render_label_with_mnemonic, render_message};
use diogenes_store::job::JobFailure;
use diogenes_store::{DocumentLocation, legible_text};
use diogenes_ui_model::{AppDefinition, MessageDeclaration, PhraseDeclaration};
use gtk::glib;

/// Renders labels and messages with the app's catalogues.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GnomeWording {
    pub(crate) phrases: &'static [PhraseDeclaration],
    pub(crate) messages: &'static [MessageDeclaration],
}

impl GnomeWording {
    pub(crate) const fn of(definition: &AppDefinition) -> Self {
        Self { phrases: definition.phrases, messages: definition.messages }
    }

    /// For what shows no access key: a tooltip, a title.
    pub(crate) fn plain(self, label: &PlanLabel) -> String {
        render_label(label, self.phrases)
    }

    /// For what reads one out of the text: a `GMenu` item, a button with `use-underline`.
    pub(crate) fn with_mnemonic(self, label: &PlanLabel) -> String {
        render_label_with_mnemonic(label, self.phrases, PlanMnemonicMarker::Underscore)
    }

    /// For what takes plain text.
    pub(crate) fn message(self, message: &PlanMessage) -> String {
        render_message(message, self.messages)
    }

    /// For what reads Pango markup out of the text.
    pub(crate) fn message_as_markup(self, message: &PlanMessage) -> String {
        glib::markup_escape_text(&render_message(message, self.messages)).into()
    }

    /// What happened and, in a paragraph of its own, what can be done, for what reads Pango
    /// markup out of the text. The words are the job's: they were made at run time and may quote a
    /// name from an archive.
    pub(crate) fn failure_as_markup(self, failure: &JobFailure) -> String {
        glib::markup_escape_text(&failure_in_words(failure)).into()
    }
}

/// `text`, which is a plan's, with the value of each argument in its place (0003 D5.5). One that nobody has a value for stays as it is,
/// and is noticed: conformance check C21 refuses a plan that has one (0065 section 3).
pub(crate) fn fill(text: &str, arguments: &[(PlanArgument, &str)]) -> String {
    let arguments: Vec<_> = arguments.iter().map(|(argument, value)| (argument.name(), *value)).collect();
    fill_by_name(text, &arguments)
}

/// The same of a text of the app's own, in a question that it declares: what an argument is called is then up to the app.
///
/// In one pass, because a value may have an argument's name in it: an archive may be called
/// `{count}.zip`.
pub(crate) fn fill_by_name(text: &str, arguments: &[(&str, &str)]) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(from) = rest.find('{') {
        filled.push_str(&rest[..from]);
        rest = &rest[from..];
        let found = arguments.iter().find_map(|(name, value)| Some((value, rest.strip_prefix('{')?.strip_prefix(name)?.strip_prefix('}')?)));
        match found {
            Some((value, after)) => {
                filled.push_str(value);
                rest = after;
            }
            None => {
                filled.push('{');
                rest = &rest[1..];
            }
        }
    }
    filled + rest
}

/// What a person calls the archive at `location`, fit to be shown. `None` for one inside another
/// archive, whose temporary file must not be shown (0006 D1.2) and whose name the store does not say.
pub(crate) fn name_of(location: &DocumentLocation) -> Option<String> {
    match location {
        DocumentLocation::File(path) => {
            let name = path.file_name().unwrap_or(path.as_os_str());
            Some(legible_text(&name.to_string_lossy()).into_owned())
        }
        DocumentLocation::Nested { .. } => None,
    }
}

/// What happened and, in a paragraph of its own, what can be done, as plain text.
pub(crate) fn failure_in_words(failure: &JobFailure) -> String {
    let paragraphs = [Some(failure.what.as_str()), failure.remedy.as_deref()];
    // Each by itself: the break between them is ours, and one inside is the archive's.
    paragraphs.into_iter().flatten().map(legible_text).collect::<Vec<_>>().join("\n\n")
}

/// The plan asks for something that no roadmap package has written here yet. Said and not
/// passed over, so that a plan which has moved ahead of its realiser is noticed the first
/// time it is run.
pub(crate) fn warn_not_written(what: impl std::fmt::Display) {
    glib::g_warning!("diogenes", "the plan wants {what}, which the GNOME realiser cannot do yet; the app goes on without it");
}

/// For the tests of what fills a text (0065 section 4): texts with everything that their slots take.
#[cfg(test)]
pub(crate) mod in_slots {
    use diogenes_plan::{PlanLabelText, PlanMessageText, PlanTextSlot};

    use super::*;

    pub(crate) fn label_of(slot: &PlanTextSlot) -> PlanLabel {
        PlanLabel { text: PlanLabelText::Platform { text: slot.text_with_all().into() }, ..PlanLabel::platform("") }
    }

    pub(crate) fn message_of(slot: &PlanTextSlot) -> PlanMessage {
        PlanMessage { text: PlanMessageText::Platform { text: slot.text_with_all().into() }, shows_final_full_stop: false }
    }

    /// The values that the test has put in are in no braces.
    pub(crate) fn assert_filled(slot: &PlanTextSlot, text: &str) {
        assert!(slot.takes().next().is_some() && !text.is_empty() && !text.contains(['{', '}']), "{}: “{text}”", slot.what);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_put_in_once_whatever_is_in_it() {
        assert_eq!(fill("{activity} “{worked_on}”", &[(PlanArgument::Activity, "Extracting"), (PlanArgument::WorkedOn, "{activity}{.zip")]), "Extracting “{activity}{.zip”");
        assert_eq!(fill("{done} of {total}", &[(PlanArgument::Done, "1 MB")]), "1 MB of {total}");
        assert_eq!(fill("nothing", &[(PlanArgument::Done, "1 MB")]), "nothing");
        // No argument of a plan's: an app calls its own as it likes.
        assert_eq!(fill_by_name("“{partner}”", &[("partner", "{partner}")]), "“{partner}”");
    }

    #[test]
    fn a_failure_quotes_an_archive_without_obeying_it() {
        let failure = JobFailure { what: "“a\nb\u{202E}” is <b>damaged</b>.".to_owned(), to: None, remedy: Some("Get it again.".to_owned()), way_past: None };
        assert_eq!(failure_in_words(&failure), "“a⏎b�” is <b>damaged</b>.\n\nGet it again.");
    }
}
