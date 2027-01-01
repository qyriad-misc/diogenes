//! Between the store's turns and Qt's view.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{
    KdeActionMethods, KdeApplication, KdeItemModel, KdeItemModelSource, KdeLabelMethods, KdeMenuMethods, KdeQtObjectGone, KdeQtOwned, KdeQtParented, KdeRowGesture, KdeRowId, KdeScreenPlace, KdeSelectedRows,
    KdeSortOrder, KdeTextElideMode, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods, new_menu, new_tree_view, qt,
};
use diogenes_plan::kde::{KdeActivationGesture, KdeCollectionExtent, KdeCurrentRowReveal, KdeOutwardArrowOnOpenFolder, KdePartlyShownPlan, KdeRowInDoubtPlan, KdeScrollStep, KdeSpelledNamePlan, KdeTextElide, KdeTreeViewPlan, KdeViewPlaceholderPlan};
use diogenes_plan::{ColumnThere, KeptColumns, PlannedSortOffer, render_label};
use diogenes_store::{
    ActionContext, CollectionChange, CollectionSnapshot, CollectionTransition, DocumentId, EntryId, Intent, RowRanges, SelectionEdit, SnapshotRow,
    SortSpec, Splice, Store, StoreHandle, StoreTurn, StoreView,
};
use diogenes_ui_model::{EmptyListCase, ActionId, CollectionDeclaration, ColumnId, MessageDeclaration, PhraseDeclaration};

use super::KdeCellFormat;
use super::columns::{KdeCollectionColumns, KdeColumnsThere, KdeNamesMeasured};
use super::rows::{KdeCollectionRows, KdeRowInDoubt, KdeRowPartlyShown, KdeRowRemarks, KdeRowSentence, entry_of, row_id};
use super::spelled::KdeSpelledNameWords;
use crate::wording::report;

/// Below this either way of sorting with a selection takes a few milliseconds.
const MOST_ROWS_QT_CARRIES: u64 = 1_000;

/// To put rows in or take them out, Qt goes through every index that views hold on to, and so does the toolkit: some 0.6 µs each. `QTreeView::expandAll`
/// holds on to every row there is, files too. So splices cost their number times that, and past this one that begins anew costs less
/// (`docs/research/kde.md`, "Closing a search in a large archive").
const MOST_INDEXES_CARRIED_THROUGH_SPLICES: usize = 50_000;

/// How long nobody has to have scrolled up or down before a list is taken to have come to rest (0062 section 3).
const UNTIL_AT_REST: Duration = Duration::from_millis(150);

/// How long after a look at a folder that is closing it is looked again whether it has: a picture on most screens.
const UNTIL_LOOKED_AGAIN: Duration = Duration::from_millis(16);

/// What an adapter is made from.
#[derive(Debug)]
pub struct KdeCollectionAdapterParts<'a> {
    /// The store.
    pub store: StoreHandle,
    /// The document whose collection it is, which is open.
    pub document: DocumentId,
    /// The collection, as declared.
    pub declaration: &'static CollectionDeclaration,
    /// The view, as planned.
    pub plan: &'a KdeTreeViewPlan,
    /// How a row says that it is in doubt.
    pub row_in_doubt: &'a KdeRowInDoubtPlan,
    /// How a row says what is hidden in its name.
    pub spelled_name: &'a KdeSpelledNamePlan,
    /// What becomes of the view while something is searched for in it. `None`: nobody can.
    pub search: Option<KdeCollectionSearch<'a>>,
    /// What stands in place of the rows, by why there are none, for each case of which the plan tells something: `KdeWindowPlan::text_without_rows`.
    pub without_rows: Vec<(EmptyListCase, &'a KdeViewPlaceholderPlan)>,
    /// The words the plan's labels name: `AppDefinition::phrases`.
    pub phrases: &'a [PhraseDeclaration],
    /// The sentences: `AppDefinition::messages`.
    pub messages: &'a [MessageDeclaration],
}

/// What a `KdePartRealisation::FilterBar` says of the view.
#[derive(Debug, Clone, Copy)]
pub struct KdeCollectionSearch<'a> {
    /// The folders in which something is found are open meanwhile, unless there are more rows than this. `None`: they never are.
    pub opens_folders_up_to: Option<u32>,
    /// How the row of a folder that is only on the way to what was found says how much of it is shown.
    pub partly_shown: Option<&'a KdePartlyShownPlan>,
}

/// Shows one collection of one document in a `QTreeView`, and is the only thing that
/// makes its model signal (0003 D9; 0004 D5.2).
///
/// | Change | Signals |
/// |---|---|
/// | `CellsChanged` | `dataChanged` per span |
/// | `Spliced` | for each parent `beginRemoveRows`/`endRemoveRows`, `beginInsertRows`/`endInsertRows` |
/// | `Permuted` | `layoutAboutToBeChanged(VerticalSortHint)`, `changePersistentIndexList`, `layoutChanged` |
/// | `Rebuilt` | `beginResetModel`/`endResetModel` |
///
/// Splices in many folders while a view holds on to many rows, as when a search is narrowed or closed, are shown as `Rebuilt` is.
///
/// Then the current row, the place scrolled to and the selection are compared with
/// what they should be, by entry, and put right where Qt has lost them (0003 D6.3,
/// D6.8). That is what a covering splice does to a row that it takes out and brings
/// back, and a reset to everything.
///
/// A sort has Qt carry a small selection, and one of everything. Any other is taken off
/// before and put back after, as 0003 Deferred 4 expected
/// (`docs/research/kde-collections-at-scale.md`).
#[derive(Debug)]
pub struct KdeCollectionAdapter {
    state: Rc<KdeAdapterState>,
}

/// What the view's handlers need. They hold it weakly.
#[derive(Debug)]
struct KdeAdapterState {
    store: StoreHandle,
    document: DocumentId,
    declaration: &'static CollectionDeclaration,
    activation: ActionId,
    rows: Rc<KdeCollectionRows>,
    model: Rc<KdeItemModel>,
    view: KdeQtParented<qt::QTreeView>,
    columns: Rc<KdeCollectionColumns>,
    /// The words of the columns that can be asked for, by their place in the plan.
    columns_on_offer: Vec<(usize, String)>,
    /// What becomes of the order if its column is put away.
    sort_offer: PlannedSortOffer,
    header_menu: RefCell<Option<KdeQtParented<qt::QMenu>>>,
    /// What Qt says of the selection and of open folders now is not the user's doing (0003 D6.6).
    replaying: Cell<bool>,
    placeholder: KdeQtParented<qt::QLabel>,
    /// What it can say, for each case for which the plan has something.
    says: Vec<(EmptyListCase, String)>,
    /// What the placeholder says, if it is there.
    said: RefCell<Option<String>>,
    opens_folders_up_to: Option<u32>,
    /// Still to be done, once every row is there (`KdeTreeViewPlan::opens_a_lone_folder`).
    is_to_open_a_lone_folder: Cell<bool>,
    /// The folders are all open for a search, and not because somebody opened them.
    opened_for_a_search: Cell<bool>,
    /// The names are to be measured once this turn has brought everything: something has changed which rows there are to be seen.
    names_to_measure: Cell<Option<KdeNamesMeasured>>,
    /// They will be, once no folder is closing any more.
    measures_later: Cell<bool>,
    /// Every row was there when it was last looked.
    had_every_row: Cell<bool>,
    reveals: KdeCurrentRowReveal,
    /// Where the list is to stand sideways once the columns have their widths.
    sideways: Cell<Option<KdeSideways>>,
    /// The row whose name was brought into view last, unless the pointer has been somewhere since.
    revealed: Cell<Option<KdeRowId>>,
    /// When it was last scrolled up or down, while that is not over.
    scrolled: Cell<Option<Instant>>,
}

/// Where a list goes sideways after its rows have changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KdeSideways {
    /// Where it was. What Qt does to bring a row back to its height scrolls to the beginning of a wide column too.
    Back(i32),
    /// To the name of the current row, which is another, or stands elsewhere.
    ToTheName,
}

/// What a view has made of its folders in the change that has just been.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KdeFoldersNow {
    /// It began anew.
    AllClosed,
    /// Those are open that were and are still there.
    AsBefore,
}

/// What the user is looking at, in what outlives a snapshot (0003 D6.8).
#[derive(Debug, Clone, Copy)]
struct KdeListPlace {
    /// The row the keyboard acts on.
    current: Option<EntryId>,
    /// The first row that can be seen, unless that is the first there is: a list
    /// that has not been scrolled stays at its top, whatever comes there.
    top: Option<EntryId>,
    /// How much of that is out of sight.
    hidden_above: i32,
}

impl KdeCollectionAdapter {
    /// Makes the view, has `adopt` put it in the window, and shows what the store has
    /// now.
    ///
    /// # Errors
    ///
    /// If the window it was put in is gone already.
    ///
    /// # Panics
    ///
    /// If the document is not open.
    pub fn new(
        ui: KdeUiThread,
        parts: KdeCollectionAdapterParts<'_>,
        adopt: impl FnOnce(KdeQtOwned<qt::QTreeView>) -> Result<KdeQtParented<qt::QTreeView>, KdeQtObjectGone>,
    ) -> Result<Self, KdeQtObjectGone> {
        let KdeCollectionAdapterParts { store, document, declaration, plan, row_in_doubt, spelled_name, search, without_rows, phrases, messages } = parts;
        let shown = store.with(|store| store.view().shared_snapshot(document, declaration.id));
        let shown = shown.unwrap_or_else(|| panic!("{document:?} is not open, so there is nothing to show of it"));
        if plan.shows == KdeCollectionExtent::OneFolder {
            report(format_args!("the plan wants `{}` shown a folder at a time, which the KDE realiser cannot do yet; it is shown as a tree", declaration.id.0));
        }

        let in_doubt = KdeRowInDoubt { emblem: row_in_doubt.emblem.0.to_string(), description: KdeRowSentence::of(&row_in_doubt.description, messages) };
        let partly_shown = search.and_then(|search| search.partly_shown).map(|plan| KdeRowPartlyShown { column: plan.in_a_cell.as_ref().map(|cell| cell.column), text: KdeRowSentence::of(&plan.text, messages) });
        let there = KdeColumnsThere::at_first(&plan.columns);
        let rows = Rc::new(KdeCollectionRows::new(shown, declaration, &plan.columns, Rc::clone(&there), phrases, KdeCellFormat::new(ui), KdeRowRemarks { in_doubt, spelled_name: KdeSpelledNameWords::of(spelled_name, phrases), partly_shown }));
        let source = Rc::clone(&rows) as Rc<dyn KdeItemModelSource>;
        let model = match plan.shows {
            KdeCollectionExtent::Flat => KdeItemModel::new_flat(ui, source),
            KdeCollectionExtent::Tree | KdeCollectionExtent::OneFolder => KdeItemModel::new(ui, source),
        };
        let model = Rc::new(model);

        let view = new_tree_view(ui);
        // What `KdeTreeViewPlan` says of every one of its kind.
        view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION)?;
        view.set_alternating_row_colors(ui, true)?;
        view.set_all_columns_show_focus(ui, true)?;
        view.set_root_is_decorated(ui, plan.shows != KdeCollectionExtent::Flat)?;
        view.set_scrolls_by_pixels(ui, plan.scrolls_by == KdeScrollStep::Pixels)?;
        view.set_text_elide(ui, elide(plan.elides))?;
        // Else a view measures every row there is (0004 D5.2).
        view.set_uniform_row_heights(ui, true)?;
        view.set_model(ui, &model)?;
        let view = adopt(view)?;

        let columns = KdeCollectionColumns::new(ui, view.clone(), Rc::clone(&model), declaration, &plan.columns, there, Rc::clone(&rows))?;
        let columns_on_offer = columns.on_offer().map(|(at, planned, _)| (at, render_label(&planned.title, phrases))).collect();
        let placeholder = view.add_placeholder(ui)?;
        let state = Rc::new(KdeAdapterState {
            store: store.clone(),
            document,
            declaration,
            activation: plan.activation,
            rows,
            model,
            view,
            columns,
            columns_on_offer,
            sort_offer: plan.sort_offer,
            header_menu: RefCell::default(),
            replaying: Cell::new(false),
            placeholder,
            says: without_rows.into_iter().map(|(case, says)| (case, render_label(&says.text, phrases))).collect(),
            said: RefCell::default(),
            opens_folders_up_to: search.and_then(|search| search.opens_folders_up_to),
            is_to_open_a_lone_folder: Cell::new(plan.opens_a_lone_folder),
            opened_for_a_search: Cell::new(false),
            names_to_measure: Cell::new(Some(KdeNamesMeasured::Anew)),
            measures_later: Cell::new(false),
            had_every_row: Cell::new(store.with(|store| store.view().has_every_row(document))),
            reveals: plan.reveals,
            sideways: Cell::new(None),
            revealed: Cell::new(None),
            scrolled: Cell::new(None),
        });
        state.connect(ui, plan.activation_gesture)?;
        if plan.outward_arrow_on_open_folder == KdeOutwardArrowOnOpenFolder::ClosesIt {
            state.close_folders_by_the_outward_arrow(ui)?;
        }
        store.with(|store| {
            state.open_folders(ui, store.view(), KdeFoldersNow::AllClosed)?;
            state.take_selection_back(ui, store)?;
            state.show_requested_sort(ui, store)?;
            state.open_a_lone_folder(ui, store.view())?;
            state.say_why_it_is_empty(ui, store.view())?;
            state.measure_names(ui)
        })?;
        Ok(Self { state })
    }

    /// The view: to give it the focus, or to put it in front of others.
    pub fn view(&self) -> &KdeQtParented<qt::QTreeView> {
        &self.state.view
    }

    /// The model behind the view.
    pub fn model(&self) -> &KdeItemModel {
        &self.state.model
    }

    /// What the model answers Qt, without Qt: for a test, which compares it with the
    /// snapshot.
    pub fn answers(&self) -> &dyn KdeItemModelSource {
        &*self.state.rows
    }

    /// The columns in the menu of the header, each with whether it is there. For whoever drives the app from its own process.
    pub fn columns_on_offer(&self) -> Vec<(ColumnId, bool)> {
        self.state.columns.on_offer().map(|(_, planned, is_there)| (planned.column, is_there)).collect()
    }

    /// As if this one had been chosen in that menu. Nothing happens if it is not in there.
    ///
    /// # Errors
    ///
    /// If the view has been deleted, with its window.
    pub fn put_column(&self, ui: KdeUiThread, column: ColumnId, there: bool) -> Result<(), KdeQtObjectGone> {
        let at = self.state.columns.on_offer().find(|(_, planned, _)| planned.column == column).map(|(at, ..)| at);
        at.map_or(Ok(()), |at| self.state.put_column(ui, at, there))
    }

    /// Every column, those that are not there too, in the order in which somebody has them, each as wide as they made it.
    /// One that nobody has dragged has no width of its own.
    pub fn columns_as_they_stand(&self) -> Vec<ColumnThere> {
        self.state.columns.as_they_stand()
    }

    /// How often Qt was asked how wide the names are, and how long it took the last time. For a test, and for `kde-names-at-scale`: it is the one thing
    /// about the columns that costs something, and unlike the time, the number is the same on every machine.
    pub fn names_measured(&self) -> (usize, Duration) {
        self.state.columns.names_measured()
    }

    /// Has the columns be what was kept of another view, or with nothing kept what the plan says. `complain` is told what in it makes
    /// no sense. Nobody who [follows](Self::follow_columns) them hears of it.
    ///
    /// # Errors
    ///
    /// If the view has been deleted, with its window.
    pub fn begin_with_columns(&self, ui: KdeUiThread, kept: &KeptColumns, complain: impl Fn(&dyn std::fmt::Display)) -> Result<(), KdeQtObjectGone> {
        self.state.change_columns(ui, || self.state.columns.begin_with(ui, kept, complain))
    }

    /// Runs `changed` whenever somebody has put a column away or asked for it, moved it, or changed how wide it is: once for each
    /// pixel of a drag.
    pub fn follow_columns(&self, changed: impl Fn(KdeUiThread) + 'static) {
        self.state.columns.follow(changed);
    }

    /// Why there is nothing in it, if it says so.
    pub fn says_that_it_is_empty(&self, ui: KdeUiThread) -> Option<String> {
        self.state.placeholder.label_text(ui).ok().filter(|_| self.state.said.borrow().is_some())
    }

    /// Whose collection it shows.
    pub fn document(&self) -> DocumentId {
        self.state.document
    }

    /// What Qt calls this entry.
    pub fn row_of(entry: EntryId) -> KdeRowId {
        row_id(Some(entry))
    }

    /// Brings the view up to date. To be called from
    /// [`ChangeSink::apply`](diogenes_store::ChangeSink::apply) in every turn, whatever
    /// is in it; `store` is what that was given.
    ///
    /// It does nothing if the document has closed.
    ///
    /// # Errors
    ///
    /// If the view has been deleted, with its window.
    pub fn apply(&self, ui: KdeUiThread, store: &Store, turn: &StoreTurn) -> Result<(), KdeQtObjectGone> {
        self.state.apply(ui, store, turn)
    }
}

impl KdeAdapterState {
    /// The view's gestures become intents. Nothing here changes what is shown.
    fn connect(self: &Rc<Self>, ui: KdeUiThread, gesture: KdeActivationGesture) -> Result<(), KdeQtObjectGone> {
        let weak = Rc::downgrade(self);
        self.view.on_selection_changed(ui, move |ui| {
            if let Some(state) = weak.upgrade() {
                let _ = state.selection_edited(ui); // Gone: closing the window cleared it.
            }
        })?;

        let gesture = match gesture {
            KdeActivationGesture::SystemSetting => KdeRowGesture::AsTheUserHasSet,
            KdeActivationGesture::DoubleClick => KdeRowGesture::DoubleClick,
        };
        let weak = Rc::downgrade(self);
        self.view.on_row_activated(ui, gesture, move |ui, row| {
            if let Some(state) = weak.upgrade() {
                let _ = state.activated(ui, row); // Gone: with the window, which was closed.
            }
        })?;

        let weak = Rc::downgrade(self);
        self.view.on_expansion_changed(ui, move |ui, row, expanded| {
            if !expanded && let Some(state) = weak.upgrade() {
                // Whoever closed it. A screen reader would read what was in it for the rows behind it (`docs/research/kde.md`).
                let _ = state.view.say_that_the_rows_are_others(ui); // Gone: with the window, which was closed.
            }
            if let Some(state) = weak.upgrade().filter(|state| !state.replaying.get())
                && let Some(entry) = entry_of(row)
            {
                // Not here: with `*` Qt opens many folders one after the other. The turn that follows measures once.
                state.names_are_to_be_measured(if expanded { KdeNamesMeasured::OnlyWider } else { KdeNamesMeasured::Anew });
                state.store.dispatch(Intent::ExpansionChanged { document: state.document, collection: state.declaration.id, entry, expanded });
            }
        })?;

        let weak = Rc::downgrade(self);
        self.view.on_current_row_changed(ui, move |ui| {
            // What a replay does with the current row, `return_to` knows.
            if let Some(state) = weak.upgrade().filter(|state| !state.replaying.get()) {
                let _ = state.reveal_the_name(ui); // Gone: as above.
            }
        })?;

        let weak = Rc::downgrade(self);
        self.view.on_scrolled_down(ui, move |ui| {
            if let Some(state) = weak.upgrade()
                && state.scrolled.replace(Some(Instant::now())).is_none()
            {
                state.look_when_at_rest(ui, UNTIL_AT_REST);
            }
        })?;

        let weak = Rc::downgrade(self);
        self.view.on_header_menu_asked(ui, move |ui, place| {
            if let Some(state) = weak.upgrade() {
                let _ = state.offer_columns(ui, place); // Gone: as above.
            }
        })?;

        let weak = Rc::downgrade(self);
        self.view.on_sort_asked(ui, move |ui, column, order| {
            if let Some(state) = weak.upgrade() {
                let _ = state.sort_asked(ui, column, order); // As above.
            }
        })
    }

    /// With its name in view, so that somebody who has scrolled to the dates sees which one it was (0072).
    fn close_folders_by_the_outward_arrow(self: &Rc<Self>, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let weak = Rc::downgrade(self);
        self.view.close_open_folders_by_the_outward_arrow(ui, move |ui| {
            if let Some(state) = weak.upgrade() {
                let _ = state.reveal_the_name(ui); // Gone: with the window, which was closed.
            }
        })
    }

    /// An occasion after which what is measured counts for more takes the place of one after which it counts for less.
    fn names_are_to_be_measured(&self, how: KdeNamesMeasured) {
        self.names_to_measure.set(self.names_to_measure.get().max(Some(how)));
    }

    /// If there was an occasion for it.
    fn measure_names(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.names_to_measure.take().map_or(Ok(()), |how| self.with_the_current_row_in_view(ui, || self.columns.measure_names(ui, how)))
    }

    /// While Qt shows how a folder closes, it has everything below that in a picture. Room that is given back then takes the rows above it sideways, and
    /// the whole list up, and not the picture.
    fn measure_names_once_it_has_closed(self: &Rc<Self>, ui: KdeUiThread) {
        if self.measures_later.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        KdeApplication::run_after(ui, UNTIL_LOOKED_AGAIN, move |ui| {
            if let Some(state) = weak.upgrade() {
                state.measures_later.set(false);
                let _ = state.may_have_closed(ui); // Gone: the window has closed meanwhile.
            }
        });
    }

    fn may_have_closed(self: &Rc<Self>, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        if self.view.is_animating(ui)? {
            self.measure_names_once_it_has_closed(ui);
            return Ok(());
        }
        let before = self.view.column_width(ui, 0)?;
        self.measure_names(ui)?;
        self.reveal_what_had_no_room(ui, self.view.column_width(ui, 0)? > before)
    }

    /// Where the columns do not fit any more, Qt puts a scroll bar over the last row, and that may be the one the keyboard is on. It does so once it
    /// is back in the event loop, so that is where this looks.
    fn with_the_current_row_in_view<R>(&self, ui: KdeUiThread, lay_out: impl FnOnce() -> Result<R, KdeQtObjectGone>) -> Result<R, KdeQtObjectGone> {
        let current = self.view.current_row(ui)?;
        let in_view = match current {
            Some(current) if self.view.is_as_high_as_it_is_in_view(ui, &self.model, current)? => Some(current),
            _ => None,
        };
        let done = lay_out()?;
        if let Some(row) = in_view {
            let (view, model) = (self.view.clone(), Rc::clone(&self.model));
            KdeApplication::run_after(ui, Duration::ZERO, move |ui| {
                let _ = bring_back(ui, &view, &model, row); // Gone: the window has closed meanwhile.
            });
        }
        Ok(done)
    }

    /// The icon and the name of the row the keyboard is on, unless it was the pointer that went there: a click scrolls nothing (0062 section 5).
    fn reveal_the_name(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.revealed.set(None);
        if self.reveals == KdeCurrentRowReveal::StartOfColumn || KdeApplication::is_pointer_pressed(ui) {
            return Ok(());
        }
        let Some(current) = self.view.current_row(ui)? else { return Ok(()) };
        self.revealed.set(Some(current));
        // Whoever goes on while a folder is still closing has seen it. Qt has scrolled to the row, and the picture of those below would stand beside it.
        self.view.show_rows_where_they_are(ui)?;
        self.view.reveal_cell(ui, &self.model, current, 0)
    }

    /// One timer, however often it is scrolled meanwhile.
    fn look_when_at_rest(self: &Rc<Self>, ui: KdeUiThread, wait: Duration) {
        let weak = Rc::downgrade(self);
        KdeApplication::run_after(ui, wait, move |ui| {
            let Some(state) = weak.upgrade() else { return };
            let quiet_for = state.scrolled.get().map_or(UNTIL_AT_REST, |scrolled| scrolled.elapsed());
            match UNTIL_AT_REST.checked_sub(quiet_for).filter(|left| !left.is_zero()) {
                // A millisecond more, for a timer goes by whole ones and may be early.
                Some(left) => state.look_when_at_rest(ui, left + Duration::from_millis(1)),
                // Nothing rests while a folder opens or closes.
                None if state.view.is_animating(ui).unwrap_or(false) => state.look_when_at_rest(ui, UNTIL_LOOKED_AGAIN),
                None => {
                    state.scrolled.set(None);
                    let _ = state.has_come_to_rest(ui); // Gone: the window has closed meanwhile.
                }
            }
        });
    }

    fn has_come_to_rest(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let is_wider = self.with_the_current_row_in_view(ui, || self.columns.scrolling_has_come_to_rest(ui))?;
        self.reveal_what_had_no_room(ui, is_wider)
    }

    /// A name that was beyond the end of its column could not be brought into view when the keyboard came to it, and now can.
    fn reveal_what_had_no_room(&self, ui: KdeUiThread, is_wider: bool) -> Result<(), KdeQtObjectGone> {
        if is_wider && self.revealed.get().is_some() && self.revealed.get() == self.view.current_row(ui)? {
            self.view.reveal_cell(ui, &self.model, self.revealed.get().unwrap_or(KdeRowId::ROOT), 0)?;
        }
        Ok(())
    }

    /// The menu of the header, as Dolphin's: every column but the one that says which row is what.
    fn offer_columns(self: &Rc<Self>, ui: KdeUiThread, place: KdeScreenPlace) -> Result<(), KdeQtObjectGone> {
        let kept = self.header_menu.borrow().clone();
        let menu = match kept {
            Some(menu) => menu,
            None => self.header_menu.borrow_mut().insert(new_menu(ui, &self.view)?).clone(),
        };
        menu.clear(ui)?;
        for (column, title) in &self.columns_on_offer {
            // Each time anew: it is about now.
            let is_there = self.columns.on_offer().any(|(at, _, is_there)| at == *column && is_there);
            // The words of a header have no access key, and an ampersand in them is one.
            let item = menu.add_check_item(ui, &title.replace('&', "&&"), is_there)?;
            let (weak, column) = (Rc::downgrade(self), *column);
            item.on_triggered(ui, move |ui| {
                if let Some(state) = weak.upgrade() {
                    let _ = state.put_column(ui, column, !is_there); // Gone: as above.
                }
            })?;
        }
        menu.popup(ui, place)
    }

    fn put_column(&self, ui: KdeUiThread, column: usize, there: bool) -> Result<(), KdeQtObjectGone> {
        self.change_columns(ui, || self.columns.put(ui, column, there))
    }

    /// What is selected, and where the keyboard is, stay. So does the order, unless the plan wants none whose column is not there.
    fn change_columns(&self, ui: KdeUiThread, change: impl FnOnce() -> Result<(), KdeQtObjectGone>) -> Result<(), KdeQtObjectGone> {
        let (current, sideways) = (self.view.current_row(ui)?, self.view.scrolled_sideways_by(ui)?);
        self.replaying.set(true);
        let put = self.view.select_only_rows(ui, &self.model, &[]).and_then(|()| {
            // In its first column, which stays.
            current.map_or(Ok(()), |current| self.view.set_current_row(ui, &self.model, current))?;
            change()
        });
        self.replaying.set(false);
        put?;
        self.view.scroll_sideways_to(ui, sideways)?;
        self.store.with(|store| {
            self.take_selection_back(ui, store)?;
            self.show_requested_sort(ui, store)
        })?;
        self.sort_by_what_is_there();
        Ok(())
    }

    /// If the plan does not want the list to stay sorted by a column that has gone (0063).
    fn sort_by_what_is_there(&self) {
        let sorted_by = self.store.with(|store| store.view().sort_requested(self.document, self.declaration.id).map(|sort| sort.column));
        let (Some(sorted_by), Some(identifying)) = (sorted_by, self.columns.identifying()) else { return };
        let instead = self.sort_offer.sort_instead(sorted_by, &self.columns.as_they_stand(), self.declaration.default_sort, identifying);
        if let Some((column, direction)) = instead {
            self.store.dispatch(Intent::SortRequested { document: self.document, collection: self.declaration.id, sort: SortSpec { column, direction } });
        }
    }

    /// Positionally, against what is shown, and whole: reading all of it costs what
    /// reading the difference would (0003 D6.1).
    fn selection_edited(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        if self.replaying.get() {
            return Ok(());
        }
        let edit = SelectionEdit::ReplaceAll(self.selection_in_the_view(ui)?);
        let generation = self.rows.shown().generation();
        self.store.dispatch(Intent::SelectionEdited { document: self.document, collection: self.declaration.id, generation, edit });
        Ok(())
    }

    /// The planned action acts on the selection. A click has selected its row; Return
    /// may be pressed on one that is not selected, and means that one. While the action cannot be used, a row is one that
    /// nothing opens, as an item in a menu would be grey.
    fn activated(&self, ui: KdeUiThread, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        let place = entry_of(row).and_then(|entry| self.rows.shown().locate(entry));
        let Some((parent, position)) = place else { return Ok(()) };
        let is_selected = self.store.with(|store| {
            store.view().collection_selection(self.document, self.declaration.id).is_some_and(|selection| selection.contains(parent, position))
        });
        if !is_selected {
            self.view.select_row(ui, &self.model, row, false)?;
        }
        if !self.store.with(|store| store.view().is_available(self.activation, Some(self.document))) {
            return Ok(());
        }
        self.store.dispatch(Intent::ActionInvoked { action: self.activation, context: ActionContext::of_document(self.document) });
        Ok(())
    }

    fn sort_asked(&self, ui: KdeUiThread, column: usize, order: KdeSortOrder) -> Result<(), KdeQtObjectGone> {
        let requested = self.store.with(|store| store.view().sort_requested(self.document, self.declaration.id).copied());
        match self.columns.sort_asked(column, order) {
            Some(sort) if Some(sort) != requested => {
                self.store.dispatch(Intent::SortRequested { document: self.document, collection: self.declaration.id, sort });
                Ok(())
            }
            Some(_) => Ok(()),
            // It cannot be sorted by, and Qt has moved the arrow there already.
            None => requested.map_or(Ok(()), |sort| self.columns.show_sort(ui, sort)),
        }
    }

    fn apply(self: &Rc<Self>, ui: KdeUiThread, store: &Store, turn: &StoreTurn) -> Result<(), KdeQtObjectGone> {
        let transition = turn.transitions.iter().find(|next| next.document == self.document && next.collection == self.declaration.id);
        // An adapter made between the store's update and this turn began with the
        // snapshot that the turn now brings.
        let transition = transition.filter(|next| self.rows.shown().generation() != next.to.generation());
        if let Some(transition) = transition {
            self.replaying.set(true);
            let replayed = self.replay(ui, store, transition);
            self.replaying.set(false);
            replayed?;
        }

        if transition.is_some() || turn.selections_set_by_store.contains(&(self.document, self.declaration.id)) {
            self.take_selection_back(ui, store)?;
        }
        self.show_requested_sort(ui, store)?;
        self.open_a_lone_folder(ui, store.view())?;
        self.say_why_it_is_empty(ui, store.view())?;

        let has_every_row = store.view().has_every_row(self.document);
        if has_every_row && !self.had_every_row.replace(has_every_row) {
            self.names_are_to_be_measured(KdeNamesMeasured::Anew);
        }
        self.had_every_row.set(has_every_row);
        // Last, and once, whatever has been. Rows that are others are shown at once, and a folder that is closing has to wait for nobody then.
        if transition.is_none() && self.names_to_measure.get() == Some(KdeNamesMeasured::Anew) && self.view.is_animating(ui)? {
            self.measure_names_once_it_has_closed(ui);
        } else {
            self.measure_names(ui)?;
        }
        match self.sideways.take() {
            Some(KdeSideways::Back(sideways)) => self.view.scroll_sideways_to(ui, sideways),
            Some(KdeSideways::ToTheName) => self.reveal_the_name(ui),
            None => Ok(()),
        }
    }

    /// What a step from one snapshot to the next is for the width of the names (0062 section 3). `None`: rows that a listing brings, or that a job
    /// has changed. The end of the listing is an occasion again.
    fn asks_for_a_measurement(from: &CollectionSnapshot, to: &CollectionSnapshot) -> Option<KdeNamesMeasured> {
        let first_rows = from.child_count(None) == 0 && to.child_count(None) > 0;
        if from.filter() != to.filter() {
            Some(if is_searched(to) { KdeNamesMeasured::OnlyWider } else { KdeNamesMeasured::Anew })
        } else if from.sort() != to.sort() {
            Some(KdeNamesMeasured::OnlyWider)
        } else {
            first_rows.then_some(KdeNamesMeasured::Anew)
        }
    }

    /// As if the person had opened it, so that it stays.
    fn open_a_lone_folder(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        if !self.is_to_open_a_lone_folder.get() || !view.has_every_row(self.document) {
            return Ok(());
        }
        self.is_to_open_a_lone_folder.set(false);
        let shown = self.rows.shown();
        // Of a search that is on already nobody knows what else there is.
        if shown.child_count(None) != 1 || is_searched(&shown) {
            return Ok(());
        }
        let alone = shown.child_at(None, SnapshotRow::new(0));
        if shown.is_expandable(alone) { self.view.set_expanded(ui, &self.model, row_id(Some(alone)), true) } else { Ok(()) }
    }

    /// Compared in every turn: that there is no more to come is no change of the rows.
    fn say_why_it_is_empty(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let shown = self.rows.shown();
        // Of a tree, whatever is open in it. The plan says that the last answer stays until the rows for what was typed last have come.
        let why = view.empty_list_case(self.document, &shown, None);
        let text = why.and_then(|why| self.says.iter().find(|(case, _)| *case == why)).map(|(_, text)| text);
        if self.said.borrow().as_ref() == text {
            return Ok(());
        }
        self.said.replace(text.cloned());
        // Qt tells a screen reader of a view's rows and of no widget that lies over them.
        self.view.set_accessible_description(ui, text.map_or("", String::as_str))?;
        if let Some(text) = text {
            self.placeholder.set_label_text(ui, text)?;
            self.view.announce(ui, text)?;
        }
        self.placeholder.set_visible(ui, text.is_some())
    }

    /// The folders that somebody has open, or while something is searched for all of them, if that is not too much. Qt closes those of rows that are
    /// taken out and brought back, and knows none of rows that are new.
    fn open_folders(&self, ui: KdeUiThread, view: StoreView<'_>, now: KdeFoldersNow) -> Result<(), KdeQtObjectGone> {
        let shown = self.rows.shown();
        // The caller may be in the middle of a change already.
        let was_replaying = self.replaying.replace(true);
        let opened = if is_searched(&shown) && self.opens_folders_up_to.is_some_and(|most| !has_more_rows_than(&shown, most)) {
            self.opened_for_a_search.set(true);
            self.view.expand_all(ui)
        } else {
            (|| {
                // Not if there is nothing to close: it has Qt lay out all rows at once, and then again for each folder that is opened.
                if self.opened_for_a_search.take() && now == KdeFoldersNow::AsBefore {
                    self.view.collapse_all(ui)?;
                }
                for folder in view.expanded(self.document, self.declaration.id).filter(|folder| shown.locate(*folder).is_some()) {
                    let folder = row_id(Some(folder));
                    if !self.view.is_expanded(ui, &self.model, folder)? {
                        self.view.set_expanded(ui, &self.model, folder, true)?;
                    }
                }
                Ok(())
            })()
        };
        self.replaying.set(was_replaying);
        opened
    }

    fn replay(&self, ui: KdeUiThread, store: &Store, transition: &CollectionTransition) -> Result<(), KdeQtObjectGone> {
        let CollectionTransition { from, to, change, .. } = transition;
        let shown = self.rows.shown();
        let change = if shown.generation() == *from {
            change
        } else {
            // Never guess (0003 D5.4).
            report(format_args!(
                "the collection `{}` shows {:?} and was given a step from {from:?}; it is shown anew. This is a mistake in the store \
                 or in who calls the adapter: it must be called in every turn.",
                self.declaration.id.0,
                shown.generation()
            ));
            &CollectionChange::Rebuilt
        };
        if let Some(how) = Self::asks_for_a_measurement(&shown, to) {
            self.names_are_to_be_measured(how);
        }
        let change = match change {
            CollectionChange::Spliced(splices) if self.is_slow_to_splice(splices) => &CollectionChange::Rebuilt,
            as_it_is => as_it_is,
        };

        let was = (self.view.current_row(ui)?, self.view.scrolled_sideways_by(ui)?);
        self.replay_change(ui, store, change, &shown, to)?;
        let stands_elsewhere = shown.filter() != to.filter() || shown.sort() != to.sort() || self.view.current_row(ui)? != was.0;
        self.sideways.set(Some(if stands_elsewhere && self.reveals == KdeCurrentRowReveal::Name { KdeSideways::ToTheName } else { KdeSideways::Back(was.1) }));
        Ok(())
    }

    fn replay_change(&self, ui: KdeUiThread, store: &Store, change: &CollectionChange, shown: &CollectionSnapshot, to: &Arc<CollectionSnapshot>) -> Result<(), KdeQtObjectGone> {
        match change {
            CollectionChange::CellsChanged(spans) => {
                self.rows.show(Arc::clone(to));
                for span in spans.iter().filter(|span| span.rows.start < span.rows.end) {
                    self.model.cells_changed(ui, row_id(span.parent), span.rows.start.get() as usize, span.rows.end.get() as usize - 1);
                }
                // Another text that finds the same rows, and also none where all had been found.
                if shown.filter() == to.filter() {
                    return Ok(());
                }
                let place = self.place(ui, shown)?;
                let place = self.open_folders_around(ui, store, place, to, KdeFoldersNow::AsBefore)?;
                self.return_to(ui, place, to)
            }
            CollectionChange::Spliced(splices) => {
                let place = self.place(ui, shown)?;
                self.rows.begin_splices(Arc::clone(to));
                splices.iter().for_each(|splice| self.splice(ui, *splice));
                self.rows.show(Arc::clone(to));
                // A folder that stays may say of another number of its files that they are shown, and Qt paints nothing for a row that is put
                // into a folder that is closed.
                self.view.paint_rows_again(ui)?;
                let place = self.open_folders_around(ui, store, place, to, KdeFoldersNow::AsBefore)?;
                self.return_to(ui, place, to)
            }
            CollectionChange::Permuted => {
                let place = self.place(ui, shown)?;
                let is_untouched = self.is_untouched(store, place, shown);
                if self.is_slow_for_qt_to_carry(store, to) {
                    self.view.select_only_rows(ui, &self.model, &[])?;
                }
                self.model.permute_rows(ui, || self.rows.show(Arc::clone(to)));
                if is_untouched {
                    return self.show_the_beginning(ui, to);
                }
                // Sorted anew, the row that was at the top means nothing any more; the
                // one the keyboard is on does.
                self.return_to(ui, KdeListPlace { top: None, ..place }, to)
            }
            CollectionChange::Rebuilt => {
                let place = self.place(ui, shown)?;
                self.model.reset(ui, || self.rows.show(Arc::clone(to)));
                let place = self.open_folders_around(ui, store, place, to, KdeFoldersNow::AllClosed)?;
                self.return_to(ui, place, to)
            }
        }
    }

    /// [`open_folders`](Self::open_folders), and what becomes of the place if folders have closed over it. What was found, and is
    /// selected, stays in sight (`KdePartRealisation::FilterBar`).
    fn open_folders_around(&self, ui: KdeUiThread, store: &Store, place: KdeListPlace, shown: &CollectionSnapshot, now: KdeFoldersNow) -> Result<KdeListPlace, KdeQtObjectGone> {
        let was_searching = self.opened_for_a_search.get();
        self.open_folders(ui, store.view(), now)?;
        if !was_searching || self.opened_for_a_search.get() {
            return Ok(place);
        }
        let selection = store.view().collection_selection(self.document, self.declaration.id);
        let is_selected = |entry: EntryId| shown.locate(entry).is_some_and(|(parent, row)| selection.is_some_and(|selection| selection.contains(parent, row)));
        if let Some(found) = place.current.filter(|current| is_selected(*current)) {
            for folder in Self::way_to(found, shown) {
                self.view.set_expanded(ui, &self.model, row_id(Some(folder)), true)?;
                // Somebody's from now on, or the next change of the rows would close it.
                self.store.dispatch(Intent::ExpansionChanged { document: self.document, collection: self.declaration.id, entry: folder, expanded: true });
            }
        }
        let in_sight = |entry: Option<EntryId>| -> Result<Option<EntryId>, KdeQtObjectGone> {
            let Some(entry) = entry else { return Ok(None) };
            for folder in Self::way_to(entry, shown) {
                if !self.view.is_expanded(ui, &self.model, row_id(Some(folder)))? {
                    return Ok(Some(folder));
                }
            }
            Ok(Some(entry))
        };
        // Where the view was scrolled to means nothing any more.
        Ok(KdeListPlace { current: in_sight(place.current)?, top: None, hidden_above: 0 })
    }

    /// The folders that an entry is in, outermost first.
    fn way_to(entry: EntryId, shown: &CollectionSnapshot) -> Vec<EntryId> {
        let mut way: Vec<_> = std::iter::successors(shown.locate(entry).and_then(|(parent, _)| parent), |folder| shown.locate(*folder).and_then(|(parent, _)| parent)).collect();
        way.reverse();
        way
    }

    /// Whether nobody has put the keyboard's place anywhere: nothing is selected, and it is at the first row, where Qt
    /// puts it by itself. To follow that row through a sort would lead to wherever it goes, the far end for one, and hide what
    /// the person has sorted for. Ark's list stays at its beginning, too (as GNOME's: 0010 amendment 7).
    fn is_untouched(&self, store: &Store, place: KdeListPlace, shown: &CollectionSnapshot) -> bool {
        let is_first = place.current.is_none_or(|current| shown.locate(current) == Some((None, SnapshotRow::new(0))));
        is_first && store.view().collection_selection(self.document, self.declaration.id).is_none_or(|selection| selection.summary.rows == 0)
    }

    fn show_the_beginning(&self, ui: KdeUiThread, shown: &CollectionSnapshot) -> Result<(), KdeQtObjectGone> {
        if shown.child_count(None) == 0 {
            return Ok(());
        }
        let first = row_id(Some(shown.child_at(None, SnapshotRow::new(0))));
        self.view.set_current_row(ui, &self.model, first)?;
        self.view.scroll_row_to_top(ui, &self.model, first)
    }

    /// Qt carries a selection through a sort one row at a time, by making a persistent
    /// index of each. Off before and back on after costs what the *ranges* cost instead;
    /// the caller of `replay` puts it back. All selected is a case Qt has thought of.
    fn is_slow_for_qt_to_carry(&self, store: &Store, shown: &CollectionSnapshot) -> bool {
        let Some(selection) = store.view().collection_selection(self.document, self.declaration.id) else { return false };
        let selected: u64 = selection.by_parent.values().map(RowRanges::row_count).sum();
        let everything = selection.by_parent.iter().all(|(parent, rows)| rows.row_count() == u64::from(shown.child_count(*parent)));
        selected > MOST_ROWS_QT_CARRIES && !everything
    }

    /// One folder at a time, or a few, is what a listing brings, and there nothing is lost by it. A search that is narrowed or closed changes every folder.
    fn is_slow_to_splice(&self, splices: &[Splice]) -> bool {
        splices.len() > 1 && splices.len().saturating_mul(self.model.indexes_held_by_views()) > MOST_INDEXES_CARRIED_THROUGH_SPLICES
    }

    fn splice(&self, ui: KdeUiThread, splice: Splice) {
        let (parent, first) = (row_id(splice.parent), splice.at.get() as usize);
        let last = |count: u32| first + count as usize - 1;
        match (splice.removed, splice.inserted) {
            (0, 0) => self.rows.switch(splice),
            (0, inserted) => self.model.insert_rows(ui, parent, first, last(inserted), || self.rows.switch(splice)),
            (removed, 0) => self.model.remove_rows(ui, parent, first, last(removed), || self.rows.switch(splice)),
            (removed, inserted) => {
                self.model.remove_rows(ui, parent, first, last(removed), || self.rows.take_out(splice));
                self.model.insert_rows(ui, parent, first, last(inserted), || self.rows.switch(splice));
            }
        }
    }

    fn place(&self, ui: KdeUiThread, shown: &CollectionSnapshot) -> Result<KdeListPlace, KdeQtObjectGone> {
        let top = self.view.row_at_top(ui)?.and_then(entry_of);
        Ok(KdeListPlace {
            current: self.view.current_row(ui)?.and_then(entry_of),
            hidden_above: self.view.hidden_above(ui)?,
            top: top.filter(|top| shown.locate(*top) != Some((None, SnapshotRow::new(0)))),
        })
    }

    /// What Qt has kept is left alone. An entry that has gone is not looked for: Qt
    /// has gone on to its neighbour.
    fn return_to(&self, ui: KdeUiThread, KdeListPlace { current, top, hidden_above }: KdeListPlace, shown: &CollectionSnapshot) -> Result<(), KdeQtObjectGone> {
        let still_there = |entry: &EntryId| shown.locate(*entry).is_some();
        let current = current.filter(still_there);
        if let Some(current) = current
            && self.view.current_row(ui)? != Some(row_id(Some(current)))
        {
            self.view.set_current_row(ui, &self.model, row_id(Some(current)))?;
        }
        match top.filter(still_there) {
            Some(top) => {
                self.view.scroll_row_to_top(ui, &self.model, row_id(Some(top)))?;
                self.view.scroll_down_by(ui, hidden_above)
            }
            None => current.map_or(Ok(()), |current| self.view.scroll_to_row(ui, &self.model, row_id(Some(current)))),
        }
    }

    /// The store's selection, if the view has another.
    fn take_selection_back(&self, ui: KdeUiThread, store: &Store) -> Result<(), KdeQtObjectGone> {
        let Some(selection) = store.view().collection_selection(self.document, self.declaration.id) else { return Ok(()) };
        if self.selection_in_the_view(ui)? == *selection.by_parent {
            return Ok(());
        }
        let ranges: Vec<_> = selection
            .by_parent
            .iter()
            .flat_map(|(parent, rows)| {
                rows.iter().map(|rows| KdeSelectedRows { parent: row_id(*parent), top: rows.start.get() as usize, bottom: rows.end.get() as usize - 1 })
            })
            .collect();
        self.replaying.set(true);
        let selected = self.view.select_only_rows(ui, &self.model, &ranges);
        self.replaying.set(false);
        selected
    }

    fn selection_in_the_view(&self, ui: KdeUiThread) -> Result<BTreeMap<Option<EntryId>, RowRanges>, KdeQtObjectGone> {
        let mut by_parent: BTreeMap<Option<EntryId>, Vec<_>> = BTreeMap::new();
        for KdeSelectedRows { parent, top, bottom } in self.view.selected_rows(ui)? {
            let row = |row: usize| SnapshotRow::new(u32::try_from(row).expect("a snapshot has fewer rows than u32 can count"));
            by_parent.entry(entry_of(parent)).or_default().push(row(top)..row(bottom + 1));
        }
        Ok(by_parent.into_iter().map(|(parent, rows)| (parent, RowRanges::from_ranges(rows))).collect())
    }

    fn show_requested_sort(&self, ui: KdeUiThread, store: &Store) -> Result<(), KdeQtObjectGone> {
        let requested = store.view().sort_requested(self.document, self.declaration.id);
        requested.map_or(Ok(()), |sort| self.columns.show_sort(ui, *sort))
    }
}

/// Into view up and down, if the keyboard is still on it, and nowhere else sideways.
fn bring_back(ui: KdeUiThread, view: &KdeQtParented<qt::QTreeView>, model: &KdeItemModel, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
    if view.current_row(ui)? != Some(row) || view.is_as_high_as_it_is_in_view(ui, model, row)? {
        return Ok(());
    }
    let sideways = view.scrolled_sideways_by(ui)?;
    view.scroll_to_row(ui, model, row)?;
    view.scroll_sideways_to(ui, sideways)
}

/// Where Qt is to cut a text, as the plan has it.
pub(crate) const fn elide(planned: KdeTextElide) -> KdeTextElideMode {
    match planned {
        KdeTextElide::Middle => KdeTextElideMode::Middle,
        KdeTextElide::Right => KdeTextElideMode::Right,
    }
}

/// Whether a text narrows it. How it is compared is in the filter too, and says nothing of that.
fn is_searched(shown: &CollectionSnapshot) -> bool {
    !shown.filter().text.is_empty()
}

/// Its cost is that of `most` rows, whatever there are.
fn has_more_rows_than(shown: &CollectionSnapshot, most: u32) -> bool {
    let (mut folders, mut rows) = (vec![None], 0_u32);
    while let Some(folder) = folders.pop() {
        let inside = shown.child_count(folder);
        rows = rows.saturating_add(inside);
        if rows > most {
            return true;
        }
        folders.extend((0..inside).map(|row| shown.child_at(folder, SnapshotRow::new(row))).filter(|entry| shown.is_expandable(*entry)).map(Some));
    }
    false
}
