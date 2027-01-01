//! The line that narrows a list: a `KdePartRealisation::FilterBar`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{
    KdeActionMethods, KdeColumnMethods, KdeLineEditMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeRowMethods, KdeUiThread, KdeWidgetMethods, lay_out_as_row, new_action_within,
    new_flat_icon_button, new_line_edit, new_widget, qt,
};
use diogenes_plan::PlanLabel;
use diogenes_plan::kde::KdeKeySequence;
use diogenes_store::{DocumentId, FilterSpec, FoundRowsLayout, Intent, StoreHandle};
use diogenes_ui_model::{CollectionId, PartId};

use crate::collection::KdeCollectionAdapter;
use crate::wording::KdeWording;

/// As Ark's (`Part::Part`, <https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L146>), of which the plan's
/// node says that it is one.
const MARGIN: i32 = 2;
const CLOSE_ICON: &str = "dialog-close";
const CLOSE_KEYS: &str = "Esc";

/// What the plan says of it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KdeSearchBarPlan {
    pub(crate) part: PartId,
    pub(crate) placeholder: &'static PlanLabel,
    pub(crate) close: &'static PlanLabel,
    pub(crate) leads_to_the_view: &'static [KdeKeySequence],
    pub(crate) ignoring_case: bool,
    pub(crate) found_rows: FoundRowsLayout,
}

/// The line of one page, hidden until it is asked for. It is about the document of the page, and goes with the page to
/// another window as it is.
#[derive(Debug)]
pub(crate) struct KdeSearchBar {
    state: Rc<KdeSearchBarState>,
}

#[derive(Debug)]
struct KdeSearchBarState {
    part: PartId,
    bar: KdeQtParented<qt::QWidget>,
    line: KdeQtParented<qt::QLineEdit>,
    /// Its button, and Escape in the whole page.
    close: KdeQtParented<qt::QAction>,
    store: StoreHandle,
    ignoring_case: bool,
    found_rows: FoundRowsLayout,
    collection: CollectionId,
    document: Cell<Option<DocumentId>>,
    list: RefCell<Weak<KdeCollectionAdapter>>,
}

impl KdeSearchBar {
    /// The next row of `column`, which is that of `page`.
    pub(crate) fn new(
        ui: KdeUiThread,
        store: &StoreHandle,
        wording: KdeWording,
        plan: KdeSearchBarPlan,
        collection: CollectionId,
        page: &KdeQtParented<qt::QWidget>,
        column: &KdeQtParented<qt::QVBoxLayout>,
    ) -> Result<Self, KdeQtObjectGone> {
        let bar = column.add_row(ui, new_widget(ui), 0, KdeRowFill::FullWidth)?;
        let row = lay_out_as_row(ui, &bar, MARGIN)?;
        let close = new_action_within(ui, page, &wording.plain(plan.close), CLOSE_ICON, CLOSE_KEYS)?;
        close.set_enabled(ui, false)?;
        row.add_beside(ui, new_flat_icon_button(ui, &close)?, 0)?;
        let line = row.add_beside(ui, new_line_edit(ui, &wording.plain(plan.placeholder)), 1)?;
        bar.set_visible(ui, false)?;

        let state = Rc::new(KdeSearchBarState {
            part: plan.part,
            bar,
            line,
            close,
            store: store.clone(),
            ignoring_case: plan.ignoring_case,
            found_rows: plan.found_rows,
            collection,
            document: Cell::default(),
            list: RefCell::default(),
        });
        // Gone, below: with the page, whose tab was closed.
        let weak = Rc::downgrade(&state);
        state.line.on_text_changed(ui, move |ui| {
            if let Some(state) = weak.upgrade() {
                let _ = state.narrow(ui);
            }
        })?;
        let weak = Rc::downgrade(&state);
        let leads = move |ui| {
            if let Some(state) = weak.upgrade() {
                let _ = state.lead_to_the_list(ui);
            }
        };
        state.line.on_return_pressed(ui, leads.clone())?;
        for KdeKeySequence(keys) in plan.leads_to_the_view {
            new_action_within(ui, &state.line, "", "", keys)?.on_triggered(ui, leads.clone())?;
        }
        let weak = Rc::downgrade(&state);
        state.close.on_triggered(ui, move |ui| {
            if let Some(state) = weak.upgrade() {
                let _ = state.close(ui);
            }
        })?;
        Ok(Self { state })
    }

    pub(crate) fn part(&self) -> PartId {
        self.state.part
    }

    /// It is about this document from now on, of which nobody has searched anything yet.
    pub(crate) fn take_document(&self, ui: KdeUiThread, document: DocumentId, list: &Rc<KdeCollectionAdapter>) -> Result<(), KdeQtObjectGone> {
        self.state.document.set(None);
        self.state.put_away(ui)?;
        self.state.document.set(Some(document));
        // Else Tab goes by the order in which things were made, and the first page of a window is there before its list and the window's toolbar.
        self.state.line.leads_on_to(ui, list.view())?;
        *self.state.list.borrow_mut() = Rc::downgrade(list);
        Ok(())
    }

    /// Shows it, for somebody to type in. What is there already, they may type over.
    pub(crate) fn open(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let KdeSearchBarState { bar, line, close, .. } = &*self.state;
        close.set_enabled(ui, true)?;
        bar.set_visible(ui, true)?;
        line.select_line(ui)?;
        line.set_focus(ui)
    }

    /// The line, if it is there.
    pub(crate) fn line(&self, ui: KdeUiThread) -> Option<KdeQtParented<qt::QLineEdit>> {
        self.state.bar.is_wanted_visible(ui).is_ok_and(|shown| shown).then(|| self.state.line.clone())
    }
}

impl KdeSearchBarState {
    fn narrow(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let filter = FilterSpec { text: self.line.line_text(ui)?, ignoring_case: self.ignoring_case, found_rows: self.found_rows };
        if let Some(document) = self.document.get() {
            self.store.dispatch(Intent::FilterEdited { document, collection: self.collection, filter });
        }
        Ok(())
    }

    fn close(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // First, or Qt gives the keyboard to whatever is next.
        self.lead_to_the_list(ui)?;
        self.put_away(ui)
    }

    fn put_away(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.close.set_enabled(ui, false)?;
        self.bar.set_visible(ui, false)?;
        self.line.set_line_text(ui, "")
    }

    fn lead_to_the_list(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let list = self.list.borrow().upgrade();
        list.map_or(Ok(()), |list| list.view().set_focus(ui))
    }
}
