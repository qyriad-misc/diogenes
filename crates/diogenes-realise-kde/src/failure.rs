//! What a window says of an archive that could not be read, or not to its end (0020
//! item 1).
//!
//! The plan has no node for it yet: `UnreadablePart` is offered on GNOME alone until KDE's
//! rules have a row for it. The ruling says what is shown meanwhile, and this is that and
//! no more: the failure's own words, in a `KMessageWidget` over the list. When there is a
//! node, [`KdeListingFailure::new`] is given it, and with it a heading and a way out.

use std::cell::Cell;

use diogenes_kde_toolkit::{
    KdeColumnMethods, KdeMessageKind, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods,
    new_message_widget, qt,
};
use diogenes_store::job::{JobFailure, JobId};
use diogenes_store::{DocumentId, DocumentListing, StoreView, legible_text};

use crate::wording::report;

/// The message at the top of a window's content, hidden while there is nothing to say.
#[derive(Debug)]
pub(crate) struct KdeListingFailure {
    message: KdeQtParented<qt::KMessageWidget>,
    /// The listing it speaks of. An archive that is opened again is listed anew.
    said: Cell<Option<JobId>>,
}

impl KdeListingFailure {
    /// The next row of `column`.
    pub(crate) fn new(ui: KdeUiThread, column: &KdeQtParented<qt::QVBoxLayout>) -> Result<Self, KdeQtObjectGone> {
        let message = column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?;
        Ok(Self { message, said: Cell::new(None) })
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

        report("the plan has no node for an archive that could not be read (0020 item 1), so the reason is shown without a heading or a way out");
        let lines: Vec<_> = [Some(what), remedy.as_ref()].into_iter().flatten().map(|line| legible_text(line)).collect();
        self.message.set_message(ui, if nothing_listed { KdeMessageKind::Error } else { KdeMessageKind::Warning }, &lines.join("\n"))?;
        self.message.set_visible(ui, true)
    }
}
