//! What a window says of an archive that could not be read, or not to its end: a
//! `KdeUnreadablePlan`.

use std::cell::Cell;

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeColumnMethods, KdeMessageKind, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods,
    new_message_widget, qt,
};
use diogenes_plan::kde::KdeUnreadablePlan;
use diogenes_store::job::{JobFailure, JobId};
use diogenes_store::{DocumentId, DocumentListing, StoreView, legible_text};

use crate::wording::{KdeWording, report};

/// The message at the top of a window's content, hidden while there is nothing to say.
#[derive(Debug)]
pub(crate) struct KdeUnreadable {
    message: KdeQtParented<qt::KMessageWidget>,
    heading: String,
    incomplete: String,
    button: Option<KdeQtParented<qt::QAction>>,
    /// The listing it speaks of. An archive that is opened again is listed anew.
    said: Cell<Option<JobId>>,
}

impl KdeUnreadable {
    /// The next row of `column`.
    pub(crate) fn new(
        ui: KdeUiThread,
        wording: KdeWording,
        plan: &KdeUnreadablePlan,
        column: &KdeQtParented<qt::QVBoxLayout>,
        actions: &KdeQtParented<qt::KActionCollection>,
    ) -> Result<Self, KdeQtObjectGone> {
        let button = match &plan.button {
            Some(name) => actions.action(ui, &name.0)?,
            None => None,
        };
        if let (Some(missing), None) = (&plan.button, &button) {
            report(format_args!("what says that an archive could not be read is to have a button for `{}`, and the window has no such action", missing.0));
        }
        Ok(Self {
            message: column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?,
            heading: wording.plain(&plan.heading),
            incomplete: wording.plain(&plan.incomplete),
            button,
            said: Cell::new(None),
        })
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let failed = match document.and_then(|document| view.listing(document)) {
            Some(DocumentListing::Failed { job, failure, nothing_listed }) => Some((job, failure, nothing_listed)),
            Some(DocumentListing::Underway { .. } | DocumentListing::Complete | DocumentListing::Stopped) | None => None,
        };
        if self.said.replace(failed.map(|(job, ..)| job)) == failed.map(|(job, ..)| job) {
            return Ok(());
        }
        let Some((_, JobFailure { what, remedy, .. }, nothing_listed)) = failed else {
            return self.message.set_visible(ui, false);
        };

        let (kind, first_line, button) =
            if nothing_listed { (KdeMessageKind::Error, &self.heading, self.button.as_ref()) } else { (KdeMessageKind::Warning, &self.incomplete, None) };
        let reasons = [Some(what), remedy.as_ref()].into_iter().flatten().map(|line| legible_text(line));
        let lines: Vec<_> = std::iter::once(first_line.as_str().into()).chain(reasons).collect();
        self.message.set_message(ui, kind, &lines.join("\n"))?;
        self.message.set_button(ui, button)?;
        self.message.set_visible(ui, true)
    }
}
