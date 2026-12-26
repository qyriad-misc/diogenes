//! Between the store's turns and Qt's view.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use diogenes_kde_toolkit::{
    KdeItemModel, KdeItemModelSource, KdeQtObjectGone, KdeQtOwned, KdeQtParented, KdeRowGesture, KdeRowId, KdeSelectedRows, KdeSortOrder,
    KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, new_tree_view, qt,
};
use diogenes_plan::kde::{KdeActivationGesture, KdeCollectionExtent, KdeTreeViewPlan};
use diogenes_store::{
    ActionContext, CollectionChange, CollectionSnapshot, CollectionTransition, DocumentId, EntryId, Intent, RowRanges, SelectionEdit, SnapshotRow,
    Splice, Store, StoreHandle, StoreTurn,
};
use diogenes_ui_model::{ActionId, CollectionDeclaration, PhraseDeclaration};

use super::KdeCellFormat;
use super::columns::KdeCollectionColumns;
use super::rows::{KdeCollectionRows, entry_of, row_id};

/// Below this either way of sorting with a selection takes a few milliseconds.
const MOST_ROWS_QT_CARRIES: u64 = 1_000;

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
    /// The words the plan's labels name: `AppDefinition::phrases`.
    pub phrases: &'a [PhraseDeclaration],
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
    model: KdeItemModel,
    view: KdeQtParented<qt::QTreeView>,
    columns: Rc<KdeCollectionColumns>,
    /// What Qt says of the selection now is not the user's doing (0003 D6.6).
    replaying: Cell<bool>,
}

/// What the user is looking at, in what outlives a snapshot (0003 D6.8).
#[derive(Debug, Clone, Copy)]
struct KdeListPlace {
    /// The row the keyboard acts on.
    current: Option<EntryId>,
    /// The first row that can be seen, unless that is the first there is: a list
    /// that has not been scrolled stays at its top, whatever comes there.
    top: Option<EntryId>,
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
        let KdeCollectionAdapterParts { store, document, declaration, plan, phrases } = parts;
        let shown = store.with(|store| store.view().shared_snapshot(document, declaration.id));
        let shown = shown.unwrap_or_else(|| panic!("{document:?} is not open, so there is nothing to show of it"));
        if plan.shows != KdeCollectionExtent::Flat {
            eprintln!(
                "diogenes: the plan wants `{}` shown as {:?}, which is written only in part (roadmap package M3.H): the rows are right, \
                 and which folder is open is not reported",
                declaration.id.0, plan.shows
            );
        }

        let rows = Rc::new(KdeCollectionRows::new(shown, declaration, &plan.columns, phrases, KdeCellFormat::new(ui)));
        let source = Rc::clone(&rows) as Rc<dyn KdeItemModelSource>;
        let model = match plan.shows {
            KdeCollectionExtent::Flat => KdeItemModel::new_flat(ui, source),
            KdeCollectionExtent::Tree | KdeCollectionExtent::OneFolder => KdeItemModel::new(ui, source),
        };

        let view = new_tree_view(ui);
        // What `KdeTreeViewPlan` says of every one of its kind.
        view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION)?;
        view.set_alternating_row_colors(ui, true)?;
        view.set_all_columns_show_focus(ui, true)?;
        view.set_root_is_decorated(ui, plan.shows == KdeCollectionExtent::Tree)?;
        // Else a view measures every row there is (0004 D5.2).
        view.set_uniform_row_heights(ui, true)?;
        view.set_model(ui, &model)?;
        let view = adopt(view)?;

        let columns = KdeCollectionColumns::new(ui, view.clone(), declaration, &plan.columns)?;
        let state = Rc::new(KdeAdapterState {
            store: store.clone(),
            document,
            declaration,
            activation: plan.activation,
            rows,
            model,
            view,
            columns,
            replaying: Cell::new(false),
        });
        state.connect(ui, plan.activation_gesture)?;
        store.with(|store| {
            state.take_selection_back(ui, store)?;
            state.show_requested_sort(ui, store)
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
        self.view.on_sort_asked(ui, move |ui, column, order| {
            if let Some(state) = weak.upgrade() {
                let _ = state.sort_asked(ui, column, order); // As above.
            }
        })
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
    /// may be pressed on one that is not selected, and means that one.
    fn activated(&self, ui: KdeUiThread, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        let place = entry_of(row).and_then(|entry| self.rows.shown().locate(entry));
        let Some((parent, position)) = place else { return Ok(()) };
        let is_selected = self.store.with(|store| {
            store.view().collection_selection(self.document, self.declaration.id).is_some_and(|selection| selection.contains(parent, position))
        });
        if !is_selected {
            self.view.select_row(ui, &self.model, row, false)?;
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

    fn apply(&self, ui: KdeUiThread, store: &Store, turn: &StoreTurn) -> Result<(), KdeQtObjectGone> {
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
        self.show_requested_sort(ui, store)
    }

    fn replay(&self, ui: KdeUiThread, store: &Store, transition: &CollectionTransition) -> Result<(), KdeQtObjectGone> {
        let CollectionTransition { from, to, change, .. } = transition;
        let shown = self.rows.shown();
        let change = if shown.generation() == *from {
            change
        } else {
            // Never guess (0003 D5.4).
            eprintln!(
                "diogenes: the collection `{}` shows {:?} and was given a step from {from:?}; it is shown anew. This is a mistake in the store \
                 or in who calls the adapter: it must be called in every turn.",
                self.declaration.id.0,
                shown.generation()
            );
            &CollectionChange::Rebuilt
        };

        match change {
            CollectionChange::CellsChanged(spans) => {
                self.rows.show(Arc::clone(to));
                for span in spans.iter().filter(|span| span.rows.start < span.rows.end) {
                    self.model.cells_changed(ui, row_id(span.parent), span.rows.start.get() as usize, span.rows.end.get() as usize - 1);
                }
                Ok(())
            }
            CollectionChange::Spliced(splices) => {
                let place = self.place(ui, &shown)?;
                self.rows.begin_splices(Arc::clone(to));
                splices.iter().for_each(|splice| self.splice(ui, *splice));
                self.rows.show(Arc::clone(to));
                self.return_to(ui, place, to)
            }
            CollectionChange::Permuted => {
                let place = self.place(ui, &shown)?;
                let is_untouched = self.is_untouched(store, place, &shown);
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
                let place = self.place(ui, &shown)?;
                self.model.reset(ui, || self.rows.show(Arc::clone(to)));
                self.return_to(ui, place, to)
            }
        }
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
            top: top.filter(|top| shown.locate(*top) != Some((None, SnapshotRow::new(0)))),
        })
    }

    /// What Qt has kept is left alone. An entry that has gone is not looked for: Qt
    /// has gone on to its neighbour.
    fn return_to(&self, ui: KdeUiThread, KdeListPlace { current, top }: KdeListPlace, shown: &CollectionSnapshot) -> Result<(), KdeQtObjectGone> {
        let still_there = |entry: &EntryId| shown.locate(*entry).is_some();
        let current = current.filter(still_there);
        if let Some(current) = current
            && self.view.current_row(ui)? != Some(row_id(Some(current)))
        {
            self.view.set_current_row(ui, &self.model, row_id(Some(current)))?;
        }
        match top.filter(still_there) {
            Some(top) => self.view.scroll_row_to_top(ui, &self.model, row_id(Some(top))),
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
