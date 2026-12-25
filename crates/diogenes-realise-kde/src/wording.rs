//! The plan's words as Qt wants them, and what is said when the plan has a noun this
//! realiser cannot execute yet.

use std::fmt;

use diogenes_plan::{PlanLabel, PlanMessage, PlanMnemonicMarker, render_label, render_label_with_mnemonic, render_message};
use diogenes_store::legible_text;
use diogenes_ui_model::{AppDefinition, MessageDeclaration, PhraseDeclaration};

/// Renders labels and messages with the app's catalogues.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KdeWording {
    pub(crate) phrases: &'static [PhraseDeclaration],
    messages: &'static [MessageDeclaration],
}

impl KdeWording {
    pub(crate) const fn of(definition: &AppDefinition) -> Self {
        Self { phrases: definition.phrases, messages: definition.messages }
    }

    /// For what shows no access key: a heading, a title.
    pub(crate) fn plain(self, label: &PlanLabel) -> String {
        render_label(label, self.phrases)
    }

    /// For what reads one out of the text: a `QAction`.
    pub(crate) fn with_mnemonic(self, label: &PlanLabel) -> String {
        render_label_with_mnemonic(label, self.phrases, PlanMnemonicMarker::Ampersand)
    }

    pub(crate) fn message(self, message: &PlanMessage) -> String {
        render_message(message, self.messages)
    }
}

/// For whoever maintains the app or packages it. Never for its user: that goes in a
/// window.
pub(crate) fn report(what: impl fmt::Display) {
    // May quote a name out of an archive, and a terminal obeys control characters.
    eprintln!("diogenes: {}", legible_text(&what.to_string()));
}

/// The plan asks for something that no roadmap package has written here yet. Said and not
/// passed over, so that a plan which has moved ahead of its realiser is noticed the first
/// time it is run.
pub(crate) fn report_not_written(what: impl fmt::Display) {
    report(format_args!("the plan wants {what}, which the KDE realiser cannot do yet; the app goes on without it"));
}
