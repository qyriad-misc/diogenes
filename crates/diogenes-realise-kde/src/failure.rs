//! What a window says over the list of an archive: that it could not be read, or not to its end (`KdeUnreadablePlan`), that it
//! is in doubt (`KdeInDoubtPlan`), and what else is so of it (`KdeMessageWidgetPlan`).

use std::cell::{Cell, RefCell};

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeColumnMethods, KdeMessageKind, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods,
    new_message_widget, qt,
};
use diogenes_plan::kde::{KdeActionName, KdeInDoubtPlan, KdeMessageType, KdeMessageWidgetPlan, KdeUnreadablePlan};
use diogenes_store::job::JobId;
use diogenes_store::{DocumentId, DocumentListing, StoreView};
use diogenes_ui_model::{ContentsDoubt, Observable};

use crate::wording::{KdeWording, failure_in_words, report, report_not_written};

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
    /// What its button does, if it has one now.
    has_button: RefCell<Option<KdeQtParented<qt::QAction>>>,
}

/// The actions of the window that the message is in, behind its buttons.
#[derive(Debug)]
struct KdeUnreadableActions {
    button: Option<KdeQtParented<qt::QAction>>,
    /// Offered instead of `button`, if the failure names a way past it.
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
            has_button: RefCell::default(),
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
        let Some((_, failure, nothing_listed)) = failed else {
            return self.message.set_visible(ui, false);
        };

        let (kind, first_line) = if nothing_listed { (KdeMessageKind::Error, &self.heading) } else { (KdeMessageKind::Warning, &self.incomplete) };
        let offers = self.offers.borrow();
        let way_past = offers.way_past.as_ref().filter(|_| failure.way_past.is_some());
        let button = way_past.or(offers.button.as_ref()).filter(|_| nothing_listed);
        self.message.set_message(ui, kind, Some(first_line), &failure_in_words(failure))?;
        self.message.set_buttons(ui, button)?;
        *self.has_button.borrow_mut() = button.cloned();
        self.message.set_visible(ui, true)
    }

    /// Gives its button the keyboard, if it is there and has one. Then there is nothing in the list below it.
    pub(crate) fn focus_on_button(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        let button = self.has_button.borrow().clone().filter(|_| self.said.get().is_some());
        button.map_or(Ok(false), |action| self.message.focus_on_button_for(ui, &action))
    }
}

/// What is said over the list for as long as something is so: a `KdeMessageWidgetPlan`.
#[derive(Debug)]
pub(crate) struct KdeNotice {
    message: KdeQtParented<qt::KMessageWidget>,
    plan: &'static KdeMessageWidgetPlan,
    text: String,
    is_said: Cell<bool>,
}

impl KdeNotice {
    /// The next row of `column`.
    pub(crate) fn new(
        ui: KdeUiThread,
        wording: KdeWording,
        plan: &'static KdeMessageWidgetPlan,
        column: &KdeQtParented<qt::QVBoxLayout>,
        actions: &KdeQtParented<qt::KActionCollection>,
    ) -> Result<Self, KdeQtObjectGone> {
        if plan.closable {
            report_not_written("a message that can be closed");
        }
        let message = column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?;
        let notice = Self { message, plan, text: wording.message(&plan.text), is_said: Cell::new(false) };
        notice.offer_actions_of(ui, actions)?;
        Ok(notice)
    }

    /// See [`KdeUnreadable::offer_actions_of`].
    pub(crate) fn offer_actions_of(&self, ui: KdeUiThread, actions: &KdeQtParented<qt::KActionCollection>) -> Result<(), KdeQtObjectGone> {
        let Some(name) = &self.plan.button else { return Ok(()) };
        let action = actions.action(ui, &name.0)?;
        if action.is_none() {
            report(format_args!("a message is to have a button for `{}`, and the window has no such action", name.0));
        }
        self.message.set_buttons(ui, &action)
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let is_so = document.is_some() && view.get(Observable::new(self.plan.shown_when), document);
        if self.is_said.replace(is_so) == is_so {
            return Ok(());
        }
        if is_so {
            self.message.set_message(ui, kind_of(self.plan.message_type), None, &self.text)?;
        }
        self.message.set_visible(ui, is_so)
    }
}

pub(crate) const fn kind_of(message_type: KdeMessageType) -> KdeMessageKind {
    match message_type {
        KdeMessageType::Information => KdeMessageKind::Information,
        KdeMessageType::Warning => KdeMessageKind::Warning,
        KdeMessageType::Error => KdeMessageKind::Error,
    }
}

/// What says that other programs may show other contents: a `KdeInDoubtPlan`.
#[derive(Debug)]
pub(crate) struct KdeInDoubt {
    message: KdeQtParented<qt::KMessageWidget>,
    wording: KdeWording,
    plan: &'static KdeInDoubtPlan,
    /// Why, if it is shown.
    said: Cell<Option<ContentsDoubt>>,
}

impl KdeInDoubt {
    /// The next row of `column`.
    pub(crate) fn new(
        ui: KdeUiThread,
        wording: KdeWording,
        plan: &'static KdeInDoubtPlan,
        column: &KdeQtParented<qt::QVBoxLayout>,
    ) -> Result<Self, KdeQtObjectGone> {
        if plan.closable {
            report_not_written("a message that can be closed");
        }
        let message = column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?;
        Ok(Self { message, wording, plan, said: Cell::new(None) })
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let doubt = document.and_then(|document| view.contents_doubt(document));
        if self.said.replace(doubt) == doubt {
            return Ok(());
        }
        let Some(doubt) = doubt else {
            return self.message.set_visible(ui, false);
        };
        self.message.set_message(ui, kind_of(self.plan.message_type), None, &self.wording.message(self.plan.message(doubt)))?;
        self.message.set_visible(ui, true)
    }
}
