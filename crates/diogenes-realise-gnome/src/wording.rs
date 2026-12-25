//! The plan's words as GTK wants them, and what is said when the plan has a noun this
//! realiser cannot execute yet.

use std::borrow::Cow;

use diogenes_plan::{PlanLabel, PlanMessage, PlanMnemonicMarker, render_label, render_label_with_mnemonic, render_message};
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

    /// For what reads Pango markup out of the text.
    pub(crate) fn message_as_markup(self, message: &PlanMessage) -> String {
        glib::markup_escape_text(&render_message(message, self.messages)).into()
    }
}

/// `text` as GLib can hold it, for words that were made at run time and may quote a name from
/// an archive: a NUL shows as U+FFFD.
///
/// Such a name may contain one, and a C string cannot. The bindings panic, and in a callback
/// from GTK, which cannot unwind, that ends the process.
pub(crate) fn without_nul(text: &str) -> Cow<'_, str> {
    if text.contains('\0') { Cow::Owned(text.replace('\0', "\u{FFFD}")) } else { Cow::Borrowed(text) }
}

/// The plan asks for something that no roadmap package has written here yet. Said and not
/// passed over, so that a plan which has moved ahead of its realiser is noticed the first
/// time it is run.
pub(crate) fn warn_not_written(what: impl std::fmt::Display) {
    glib::g_warning!("diogenes", "the plan wants {what}, which the GNOME realiser cannot do yet; the app goes on without it");
}
