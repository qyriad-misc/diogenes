//! What a window says of an archive that could not be read, or not to its end, and of one that
//! is in doubt: a `KdeUnreadablePlan` and a `KdeInDoubtPlan`.

use std::cell::{Cell, RefCell};

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeColumnMethods, KdeMessageKind, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods,
    new_message_widget, qt,
};
use diogenes_plan::kde::{KdeActionName, KdeInDoubtPlan, KdeMessageType, KdeUnreadablePlan};
use diogenes_store::job::{JobFailure, JobId};
use diogenes_store::{DocumentId, DocumentListing, StoreView, legible_text};

use crate::wording::{KdeWording, report, report_not_written};

/// The message at the top of a window's content, hidden while there is nothing to say.
#[derive(Debug)]
pub(crate) struct KdeUnreadable {
    message: KdeQtParented<qt::KMessageWidget>,
    heading: String,
    incomplete: String,
    plan: &'static KdeUnreadablePlan,
    offers: RefCell<KdeUnreadableActions>,
    /// The listing it speaks of. An archive that is opened again is listed anew.
    said: Cell<Option<JobId>>,
}

/// The actions of the window that the message is in, behind its buttons.
#[derive(Debug)]
struct KdeUnreadableActions {
    button: Option<KdeQtParented<qt::QAction>>,
    /// Offered after `button`, if the failure names a way past it.
    way_past: Option<KdeQtParented<qt::QAction>>,
}

impl KdeUnreadableActions {
    fn find(ui: KdeUiThread, plan: &KdeUnreadablePlan, actions: &KdeQtParented<qt::KActionCollection>) -> Result<Self, KdeQtObjectGone> {
        let find = |planned: &Option<KdeActionName>| {
            let Some(name) = planned else { return Ok(None) };
            let action = actions.action(ui, &name.0)?;
            if action.is_none() {
                report(format_args!("what says that an archive could not be read is to have a button for `{}`, and the window has no such action", name.0));
            }
            Ok(action)
        };
        Ok(Self { button: find(&plan.button)?, way_past: find(&plan.way_past)? })
    }
}

impl KdeUnreadable {
    /// The next row of `column`.
    pub(crate) fn new(
        ui: KdeUiThread,
        wording: KdeWording,
        plan: &'static KdeUnreadablePlan,
        column: &KdeQtParented<qt::QVBoxLayout>,
        actions: &KdeQtParented<qt::KActionCollection>,
    ) -> Result<Self, KdeQtObjectGone> {
        Ok(Self {
            message: column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?,
            heading: wording.plain(&plan.heading),
            incomplete: wording.plain(&plan.incomplete),
            plan,
            offers: RefCell::new(KdeUnreadableActions::find(ui, plan, actions)?),
            said: Cell::new(None),
        })
    }

    /// From now on its buttons are for these, as its page has gone to their window. It says
    /// everything anew when it is next shown.
    pub(crate) fn offer_actions_of(&self, ui: KdeUiThread, actions: &KdeQtParented<qt::KActionCollection>) -> Result<(), KdeQtObjectGone> {
        *self.offers.borrow_mut() = KdeUnreadableActions::find(ui, self.plan, actions)?;
        self.said.set(None);
        Ok(())
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let failed = match document.and_then(|document| view.listing(document)) {
            Some(DocumentListing::Failed { job, failure, nothing_listed }) => Some((job, failure, nothing_listed)),
            Some(DocumentListing::Underway { .. } | DocumentListing::Complete | DocumentListing::Stopped) | None => None,
        };
        if self.said.replace(failed.map(|(job, ..)| job)) == failed.map(|(job, ..)| job) {
            return Ok(());
        }
        let Some((_, JobFailure { what, remedy, way_past, .. }, nothing_listed)) = failed else {
            return self.message.set_visible(ui, false);
        };

        let (kind, first_line) = if nothing_listed { (KdeMessageKind::Error, &self.heading) } else { (KdeMessageKind::Warning, &self.incomplete) };
        let offers = self.offers.borrow();
        let way_past = offers.way_past.as_ref().filter(|_| way_past.is_some());
        let reasons = [Some(what), remedy.as_ref()].into_iter().flatten().map(|line| legible_text(line));
        let lines: Vec<_> = std::iter::once(first_line.as_str().into()).chain(reasons).collect();
        self.message.set_message(ui, kind, &lines.join("\n"))?;
        self.message.set_buttons(ui, offers.button.iter().chain(way_past).filter(|_| nothing_listed))?;
        self.message.set_visible(ui, true)
    }
}

/// What says that other programs may show other contents: a `KdeInDoubtPlan`.
#[derive(Debug)]
pub(crate) struct KdeInDoubt(KdeQtParented<qt::KMessageWidget>);

impl KdeInDoubt {
    /// The next row of `column`.
    pub(crate) fn new(
        ui: KdeUiThread,
        wording: KdeWording,
        plan: &KdeInDoubtPlan,
        column: &KdeQtParented<qt::QVBoxLayout>,
    ) -> Result<Self, KdeQtObjectGone> {
        if plan.closable {
            report_not_written("a message that can be closed");
        }
        let kind = match plan.message_type {
            KdeMessageType::Information => KdeMessageKind::Information,
            KdeMessageType::Warning => KdeMessageKind::Warning,
            KdeMessageType::Error => KdeMessageKind::Error,
        };
        let message = column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?;
        message.set_message(ui, kind, &wording.message(&plan.text))?;
        Ok(Self(message))
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        self.0.set_visible(ui, document.is_some_and(|document| view.is_in_doubt(document)))
    }
}
