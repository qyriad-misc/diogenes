//! `QAbstractItemModel` with its virtual functions in Rust (0004 D5.2).
//!
//! The toolkit owns the protocol: indexes, heap values, bracketed changes.
//! What the rows are is a [`KdeItemModelSource`], which knows nothing of Qt.

use std::cell::Cell;
use std::ffi::c_int;
use std::fmt::Debug;
use std::ptr;
use std::rc::Rc;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::list::KdeReturnedValues;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned};
use crate::string::{KdeReturnedString, lent, shown_as_it_is};
use crate::theme_icon::icon_of_a_type;
use crate::thread::KdeUiThread;

/// What a row is called: the `internalId` of its `QModelIndex`. The invisible
/// root is [`KdeRowId::ROOT`]; no row may have that id.
///
/// It must name the same row for as long as the row exists, wherever the row
/// moves, because Qt hands ids back later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KdeRowId(pub usize);

impl KdeRowId {
    pub const ROOT: KdeRowId = KdeRowId(0);
}

/// Where a row is: its parent, and its place among the parent's rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeRowPlace {
    pub parent: KdeRowId,
    pub row: usize,
}

/// What a cell answers for one role.
#[derive(Debug, Clone, PartialEq)]
pub enum KdeCellValue {
    /// Nothing for this role: an invalid `QVariant`.
    Unset,
    Text(String),
    /// A freedesktop icon name, for the decoration role.
    ThemeIcon(String),
    /// The first of these that the user's icon theme has, and the theme's picture for any file if it has neither.
    ThemeIconOr { name: String, otherwise: String },
    /// The same, with this icon small over its lower right corner: `KIconUtils::addOverlay`.
    ThemeIconUnder { name: String, otherwise: String, emblem: String },
    /// Alignment, check state and other enums; also numbers a delegate formats.
    Integer(i32),
}

/// The rows behind a model, answered at any time on the UI thread.
///
/// Qt calls these while it is inside a call the realiser made
/// (`endInsertRows` asks for the row count before it returns). So a source
/// behind a `RefCell` must not be mutably borrowed across any call into this
/// crate (0004 D3.4). The compiler does not see that; the `RefCell` does, and
/// its panic ends the process.
///
/// It may only answer. A method that calls the toolkit (a handle's method, a
/// change of a model, `process_events`) ends the process, with a sentence:
/// Qt asks from the middle of loops over what such a call changes. Waking a
/// `KdeUiThreadWaker`, dropping things, and formatting a value with a
/// [`KdeLocaleFormat`](crate::KdeLocaleFormat) or a
/// [`KdeMimeDatabase`](crate::KdeMimeDatabase) are allowed.
///
/// What it answers has to change only inside a change of the model that shows
/// it ([`KdeItemModel::insert_rows`] and its neighbours).
pub trait KdeItemModelSource: Debug {
    /// The number of rows below `parent`.
    fn row_count(&self, parent: KdeRowId) -> usize;

    /// The same under every parent.
    fn column_count(&self) -> usize;

    /// The row at `row` below `parent`; `None` if there is none.
    fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId>;

    /// Where `row` is; `None` if it no longer exists. Its parent's own place
    /// is asked for next, so this is walked up and not only down.
    fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace>;

    /// `role` is one of `qt::QT_ITEMDATAROLE_*`. Qt asks for every role of
    /// every visible cell at each paint; answer the ones not meant first.
    fn cell(&self, row: KdeRowId, column: usize, role: sys::Qt__ItemDataRole) -> KdeCellValue;

    /// The heading of a column.
    fn heading(&self, column: usize, role: sys::Qt__ItemDataRole) -> KdeCellValue;
}

/// A `QAbstractItemModel` over a [`KdeItemModelSource`].
///
/// Dropping it deletes the model; a view that still shows it then shows
/// nothing, which Qt provides for. Dropped inside a callback, it is deleted
/// once the callback has returned (see [`KdeQtOwned`]), and the source is
/// asked until then.
#[derive(Debug)]
pub struct KdeItemModel {
    model: KdeQtOwned<sys::QAbstractItemModel>,
    source: Rc<dyn KdeItemModelSource>,
    /// See [`indexes_carried`](Self::indexes_carried).
    carried: Cell<u64>,
}

#[derive(Debug, Clone)]
struct ModelState {
    source: Rc<dyn KdeItemModelSource>,
}

thread_local! {
    static SOURCES: KdeCallbackState<ModelState> = const { KdeCallbackState::new() };
}

/// One of the indexes that views hold on to across changes.
#[derive(Debug, Clone, Copy)]
struct PersistentRow {
    row: KdeRowId,
    place: KdeRowPlace,
    column: c_int,
}

thread_local! {
    /// Of any model: a view reacts to a change of one by reading others.
    static CHANGING: Cell<bool> = const { Cell::new(false) };
}

/// Panics if Qt has been told that a change begins and not that it has ended,
/// or is waiting for an answer.
#[track_caller]
pub(crate) fn refuse_during_a_change() {
    callback::refuse_while_answering();
    assert!(
        !CHANGING.get(),
        "a callback asked for this while a model is being changed, and Qt's views are not ready for it. Do it afterwards, \
         with a KdeUiThreadWaker"
    );
}

/// Runs a change from its begin to its end. Being left in between would leave
/// Qt's views half told for good, so a panic ends the process.
fn in_one_change(change: impl FnOnce()) {
    CHANGING.set(true);
    callback::finish_or_abort(|| "a change of the item model's rows".to_owned(), change);
    CHANGING.set(false);
}

/// A source of which only the rows below the root count.
#[derive(Debug)]
struct FlatSource(Rc<dyn KdeItemModelSource>);

impl KdeItemModelSource for FlatSource {
    fn row_count(&self, parent: KdeRowId) -> usize {
        if parent == KdeRowId::ROOT { self.0.row_count(parent) } else { 0 }
    }
    fn column_count(&self) -> usize {
        self.0.column_count()
    }
    fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
        (parent == KdeRowId::ROOT).then(|| self.0.row_at(parent, row))?
    }
    fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
        self.0.place_of(row).filter(|place| place.parent == KdeRowId::ROOT)
    }
    fn cell(&self, row: KdeRowId, column: usize, role: sys::Qt__ItemDataRole) -> KdeCellValue {
        self.0.cell(row, column, role)
    }
    fn heading(&self, column: usize, role: sys::Qt__ItemDataRole) -> KdeCellValue {
        self.0.heading(column, role)
    }
}

impl KdeItemModel {
    /// A tree, or a list.
    pub fn new(ui: KdeUiThread, source: Rc<dyn KdeItemModelSource>) -> Self {
        // SAFETY: a new object without a parent.
        Self::over(ui, unsafe { sys::QAbstractItemModel_New() }, source)
    }

    /// A list: what `source` has below its rows is not there.
    ///
    /// For a source that has nothing there anyway, this is the same model as
    /// [`KdeItemModel::new`]'s and faster (S4): Qt asks for the parent of every cell it
    /// paints once for each range of the selection, and here Qt's own code answers.
    pub fn new_flat(ui: KdeUiThread, source: Rc<dyn KdeItemModelSource>) -> Self {
        // SAFETY: a new object without a parent.
        Self::over(ui, unsafe { sys::dio_kde_flat_item_model_new() }, Rc::new(FlatSource(source)))
    }

    /// `raw` is a new model that nothing else has, of the overridable subclass.
    fn over(ui: KdeUiThread, raw: *mut sys::QAbstractItemModel, source: Rc<dyn KdeItemModelSource>) -> Self {
        // SAFETY: as said above, for both callers.
        let model: KdeQtOwned<sys::QAbstractItemModel> = unsafe { KdeQtOwned::from_raw_object(ui, raw) };
        // Before the overrides: from the first of them on, Qt may ask.
        callback::table(&SOURCES)
            .insert(ui, &model, ModelState { source: Rc::clone(&source) })
            .expect("an owned object is there");

        let raw = model.as_ptr();
        // SAFETY: alive, on its thread, and constructed as the overridable subclass.
        // Unset, each of the first five ends the process ("pure virtual").
        unsafe {
            sys::QAbstractItemModel_OnIndex(raw, model_index);
            sys::QAbstractItemModel_OnParent(raw, model_parent);
            sys::QAbstractItemModel_OnRowCount(raw, model_row_count);
            sys::QAbstractItemModel_OnColumnCount(raw, model_column_count);
            sys::QAbstractItemModel_OnData(raw, model_data);
            sys::QAbstractItemModel_OnHeaderData(raw, model_header_data);
        }
        KdeItemModel { model, source, carried: Cell::new(0) }
    }

    /// Rows `first..=last` will exist below `parent`. `switch` makes the
    /// source show them; until it runs, the source must answer as before.
    ///
    /// # Panics
    ///
    /// If `parent` does not exist or `first..=last` is not a place to insert
    /// at. The process ends if `switch` panics, or if the source does not
    /// afterwards have exactly the rows announced: Qt's views would go on
    /// with memory of rows that are not there. The same holds for the other
    /// changes.
    ///
    /// Qt tells the view, and so perhaps a selection callback, while the
    /// change is under way. Another change, [`set_model`] and
    /// [`process_events`] are then refused, with a panic that ends the
    /// process; do them afterwards, from a [`KdeUiThreadWaker`].
    ///
    /// [`set_model`]: crate::KdeTreeViewMethods::set_model
    /// [`process_events`]: crate::KdeApplication::process_events
    /// [`KdeUiThreadWaker`]: crate::KdeUiThreadWaker
    pub fn insert_rows(&self, ui: KdeUiThread, parent: KdeRowId, first: usize, last: usize, switch: impl FnOnce()) {
        refuse_during_a_change();
        let before = self.row_count_below(parent);
        assert!(first <= last && first <= before, "rows {first}..={last} cannot be inserted below {parent:?}, which has {before}");
        let count = last - first + 1;
        let shifted = |place: KdeRowPlace| match place {
            KdeRowPlace { row, .. } if place.parent == parent && row >= first => Some(KdeRowPlace { row: row + count, ..place }),
            _ => Some(place),
        };

        let parent_index = self.index_of(ui, parent, 0);
        in_one_change(|| {
            // SAFETY: our model, on its thread, constructed as the subclass these
            // protected functions need; the index is alive. Each begin has its
            // end, because `in_one_change` returns only from the end of this.
            unsafe { sys::QAbstractItemModel_BeginInsertRows(self.model.as_ptr(), parent_index.as_ptr(), to_int(first), to_int(last)) };
            self.switch_as_announced(parent, before + count, shifted, switch);
            // SAFETY: as above.
            unsafe { sys::QAbstractItemModel_EndInsertRows(self.model.as_ptr()) };
        });
    }

    /// Rows `first..=last` below `parent`, and all below them, will be gone
    /// once `switch` has run. See [`KdeItemModel::insert_rows`] for the rules.
    pub fn remove_rows(&self, ui: KdeUiThread, parent: KdeRowId, first: usize, last: usize, switch: impl FnOnce()) {
        refuse_during_a_change();
        let before = self.row_count_below(parent);
        assert!(first <= last && last < before, "rows {first}..={last} cannot be removed below {parent:?}, which has {before}");
        let count = last - first + 1;
        let shifted = |place: KdeRowPlace| match place {
            KdeRowPlace { row, .. } if place.parent == parent && row > last => Some(KdeRowPlace { row: row - count, ..place }),
            KdeRowPlace { row, .. } if place.parent == parent && row >= first => None,
            _ => Some(place),
        };

        let parent_index = self.index_of(ui, parent, 0);
        in_one_change(|| {
            // SAFETY: as in `insert_rows`.
            unsafe { sys::QAbstractItemModel_BeginRemoveRows(self.model.as_ptr(), parent_index.as_ptr(), to_int(first), to_int(last)) };
            self.switch_as_announced(parent, before - count, shifted, switch);
            // SAFETY: as in `insert_rows`.
            unsafe { sys::QAbstractItemModel_EndRemoveRows(self.model.as_ptr()) };
        });
    }

    /// Column `at` will be there once `switch` has run, in every row. See [`KdeItemModel::insert_rows`] for the rules.
    ///
    /// Qt is told of it for the rows below the root, as it has no word for all. An index that a view holds on to in another
    /// row would keep its column, so have nothing selected meanwhile, and the current row in its first column.
    pub fn insert_column(&self, ui: KdeUiThread, at: usize, switch: impl FnOnce()) {
        self.change_columns(ui, at, 1, switch);
    }

    /// Column `at` will be gone once `switch` has run. See [`insert_column`](Self::insert_column).
    pub fn remove_column(&self, ui: KdeUiThread, at: usize, switch: impl FnOnce()) {
        self.change_columns(ui, at, -1, switch);
    }

    fn change_columns(&self, ui: KdeUiThread, at: usize, by: isize, switch: impl FnOnce()) {
        refuse_during_a_change();
        let before = self.source.column_count();
        let last = if by > 0 { before } else { before - 1 };
        assert!(at <= last, "column {at} is to come or go, and there are {before}");
        let after = before.checked_add_signed(by).expect("there was one to take away");

        let (root, model) = (self.index_of(ui, KdeRowId::ROOT, 0), self.model.as_ptr());
        in_one_change(|| {
            // SAFETY: as in `insert_rows`.
            unsafe {
                if by > 0 {
                    sys::QAbstractItemModel_BeginInsertColumns(model, root.as_ptr(), to_int(at), to_int(at));
                } else {
                    sys::QAbstractItemModel_BeginRemoveColumns(model, root.as_ptr(), to_int(at), to_int(at));
                }
            }
            switch();
            let now = self.source.column_count();
            assert_eq!(now, after, "the source has {now} columns after a change that announced {after}");
            // SAFETY: as in `insert_rows`.
            unsafe {
                if by > 0 {
                    sys::QAbstractItemModel_EndInsertColumns(model);
                } else {
                    sys::QAbstractItemModel_EndRemoveColumns(model);
                }
            }
        });
    }

    /// Everything may be different after `switch`, the number of columns
    /// included. The view loses selection, current row and expansion.
    pub fn reset(&self, _ui: KdeUiThread, switch: impl FnOnce()) {
        refuse_during_a_change();
        in_one_change(|| {
            // SAFETY: as in `insert_rows`.
            unsafe { sys::QAbstractItemModel_BeginResetModel(self.model.as_ptr()) };
            switch();
            // SAFETY: as in `insert_rows`.
            unsafe { sys::QAbstractItemModel_EndResetModel(self.model.as_ptr()) };
        });
    }

    /// The same rows under the same parents, in another order after `switch`:
    /// a sort. Selection, current row and expansion follow their rows, which
    /// are found again through [`KdeItemModelSource::place_of`]; a row that is
    /// then gone is dropped from all three.
    /// See [`KdeItemModel::insert_rows`] for the rules.
    pub fn permute_rows(&self, _ui: KdeUiThread, switch: impl FnOnce()) {
        refuse_during_a_change();
        let model = self.model.as_ptr();
        let all_parents = sys::libqt_list { len: 0, data: sys::libqt_list__bindgen_ty_1 { ptr: ptr::null_mut() } };
        const VERTICAL_SORT: c_int = sys::QABSTRACTITEMMODEL_LAYOUTCHANGEHINT_VERTICALSORTHINT as c_int;

        in_one_change(|| {
            // layoutAboutToBeChanged(parents, hint)
            // SAFETY: our model, on its thread. An empty list is not read.
            unsafe { sys::QAbstractItemModel_LayoutAboutToBeChanged2(model, all_parents, VERTICAL_SORT) };

            // Views made the persistent indexes they need just now, so the list is taken here.
            let from = self.persistent_indexes();
            let rows = self.rows_of(&from);
            switch();

            // One row in one column has one index before (`rows_of`), and so
            // has one after, which `changePersistentIndexList` relies on.
            let to: Vec<KdeQtOwned<sys::QModelIndex>> = rows
                .iter()
                .map(|persistent| match self.source.place_of(persistent.row) {
                    Some(place) => new_index(model, to_int(place.row), persistent.column, persistent.row),
                    None => no_index(),
                })
                .collect();
            let mut pointers: Vec<*mut sys::QModelIndex> = to.iter().map(KdeQtOwned::as_ptr).collect();
            let to_list = sys::libqt_list { len: pointers.len(), data: sys::libqt_list__bindgen_ty_1 { ptr: pointers.as_mut_ptr().cast() } };

            // SAFETY: both lists hold pointers to live indexes, equally many, and
            // both are copied before the call returns. Then the end of what was begun.
            unsafe {
                sys::QAbstractItemModel_ChangePersistentIndexList(model, from.as_raw(), to_list);
                // layoutChanged(parents, hint)
                sys::QAbstractItemModel_LayoutChanged2(model, all_parents, VERTICAL_SORT);
            }
        });
    }

    /// Runs `switch` and checks that the source then says what Qt was told.
    ///
    /// Qt keeps a table of the indexes that views hold on to, by place and
    /// id, and shifts those behind the change. If two of them come to say the
    /// same, one is forgotten, and later refers to a model that is deleted.
    /// They stay different as long as every row is where it is said to be.
    fn switch_as_announced(&self, parent: KdeRowId, rows_after: usize, moved: impl Fn(KdeRowPlace) -> Option<KdeRowPlace>, switch: impl FnOnce()) {
        let persistent = self.rows_of(&self.persistent_indexes());
        self.carried.set(self.carried.get() + persistent.len() as u64);
        let parent_place = self.source.place_of(parent);
        switch();

        let rows_now = self.source.row_count(parent);
        assert_eq!(rows_now, rows_after, "the source has {rows_now} rows below {parent:?} after a change that announced {rows_after}");
        if parent != KdeRowId::ROOT {
            assert_eq!(self.source.place_of(parent), parent_place, "{parent:?} moved while rows below it were changed");
        }
        for PersistentRow { row, place, .. } in persistent {
            // A row that is gone has no place to share: removed, or below one that was.
            if let (Some(expected), Some(now)) = (moved(place), self.source.place_of(row)) {
                assert_eq!(now, expected, "{row:?} is not where the change that was announced would put it");
            }
        }
    }

    /// `persistentIndexList().count()`: how many places views hold on to, which is what each change of the rows costs, whatever changes.
    /// A view holds on to what is selected, to the current row, and to every row it was told to open: after
    /// [`expand_all`](crate::KdeTreeViewMethods::expand_all) that is every row. The cost of asking is that number too.
    pub fn indexes_held_by_views(&self) -> usize {
        self.persistent_indexes().pointers().len()
    }

    /// How many indexes that views hold on to have been gone through so far, one after another, for rows that came and went.
    ///
    /// For tests: it is what a change of many folders at once costs, and unlike the time it takes the same on every machine.
    pub fn indexes_carried(&self) -> u64 {
        self.carried.get()
    }

    fn persistent_indexes(&self) -> KdeReturnedValues<sys::QModelIndex> {
        // SAFETY: our model, constructed as the subclass this protected
        // function needs; returns `QList<QModelIndex>` as copies for us to delete.
        unsafe { KdeReturnedValues::from_raw(sys::QAbstractItemModel_PersistentIndexList(self.model.as_ptr())) }
    }

    /// What each index is about, and the proof that no two are the same
    /// row's: a row that is not where its index says has been moved without
    /// the model being told.
    fn rows_of(&self, indexes: &KdeReturnedValues<sys::QModelIndex>) -> Vec<PersistentRow> {
        let read = |&index: &*mut sys::QModelIndex| {
            // SAFETY: an element of `indexes`, alive as long as that is.
            unsafe { (KdeRowId(sys::QModelIndex_InternalId(index)), sys::QModelIndex_Row(index), sys::QModelIndex_Column(index)) }
        };
        let rows = indexes.pointers().iter().map(read).map(|(row, stated, column)| {
            let place = self.source.place_of(row).filter(|place| to_int(place.row) == stated);
            let place = place.unwrap_or_else(|| {
                panic!(
                    "a view knows {row:?} as row {stated} of its parent, and the source now says {:?}: the rows were changed \
                     without the model being told (insert_rows, remove_rows, permute_rows, reset)",
                    self.source.place_of(row)
                )
            });
            PersistentRow { row, place, column }
        });
        rows.collect()
    }

    /// The rows below a parent that must exist: to Qt, one that does not is the root.
    #[track_caller]
    fn row_count_below(&self, parent: KdeRowId) -> usize {
        assert!(parent == KdeRowId::ROOT || self.source.place_of(parent).is_some(), "rows were to change below {parent:?}, which does not exist");
        self.source.row_count(parent)
    }

    /// The cells of rows `first..=last` below `parent` now answer
    /// differently; the rows are the same.
    pub fn cells_changed(&self, ui: KdeUiThread, parent: KdeRowId, first: usize, last: usize) {
        callback::refuse_while_answering();
        if first > last {
            return;
        }
        // A row that is not there has nothing on screen to refresh.
        if let Some((top_left, bottom_right)) = self.corners_of(ui, parent, first, last) {
            // SAFETY: our model, on its thread; both indexes are alive.
            unsafe { sys::QAbstractItemModel_DataChanged(self.model.as_ptr(), top_left.as_ptr(), bottom_right.as_ptr()) };
        }
    }

    /// `rowCount(parent)`, asked as a view asks it: across the ABI and back.
    ///
    /// For tests: that Qt sees as many rows as the source has.
    pub fn row_count_qt_sees(&self, ui: KdeUiThread, parent: KdeRowId) -> usize {
        callback::refuse_while_answering();
        let parent = self.index_of(ui, parent, 0);
        // SAFETY: our model, on its thread; the index is alive.
        let count = unsafe { sys::QAbstractItemModel_RowCount(self.model.as_ptr(), parent.as_ptr()) };
        usize::try_from(count).unwrap_or(0)
    }

    /// `data(index(row, column, parent), DisplayRole).toString()`, asked as a view asks
    /// it, with who the row then is. `None` if Qt gets no index for that place.
    ///
    /// For tests: that Qt sees the source's rows, in its order and with its texts.
    pub fn row_qt_sees(&self, ui: KdeUiThread, parent: KdeRowId, row: usize, column: usize) -> Option<(KdeRowId, String)> {
        self.text_qt_sees(ui, parent, row, column, sys::QT_ITEMDATAROLE_DISPLAYROLE)
    }

    /// What Qt is given for the tool tip there, with who the row then is.
    ///
    /// For tests: that no name from an archive reaches `QToolTip` as markup.
    pub fn tool_tip_qt_sees(&self, ui: KdeUiThread, parent: KdeRowId, row: usize, column: usize) -> Option<(KdeRowId, String)> {
        self.text_qt_sees(ui, parent, row, column, sys::QT_ITEMDATAROLE_TOOLTIPROLE)
    }

    fn text_qt_sees(&self, ui: KdeUiThread, parent: KdeRowId, row: usize, column: usize, role: sys::Qt__ItemDataRole) -> Option<(KdeRowId, String)> {
        callback::refuse_while_answering();
        let parent = self.index_of(ui, parent, 0);
        // SAFETY: our model, on its thread; every index is alive for the call it is
        // given to, and each returned value or string is ours to delete.
        unsafe {
            let index = KdeQtOwned::from_raw(sys::QAbstractItemModel_Index(self.model.as_ptr(), to_int(row), to_int(column), parent.as_ptr()));
            let found = row_named_by(&index)?;
            let value: KdeQtOwned<sys::QVariant> = KdeQtOwned::from_raw(sys::QAbstractItemModel_Data(self.model.as_ptr(), index.as_ptr(), role as c_int));
            let text = KdeReturnedString::from_raw(sys::QVariant_ToString(value.as_ptr()));
            Some((found, text.as_str().into_owned()))
        }
    }

    /// The first cell of the row `top` and the last one of the row `bottom`. `None`
    /// if either does not exist.
    pub(crate) fn corners_of(&self, _ui: KdeUiThread, parent: KdeRowId, top: usize, bottom: usize) -> Option<(KdeQtOwned<sys::QModelIndex>, KdeQtOwned<sys::QModelIndex>)> {
        let last_column = self.source.column_count().checked_sub(1)?;
        let corner = |row: usize, column: usize| Some(new_index(self.model.as_ptr(), to_int(row), to_int(column), self.source.row_at(parent, row)?));
        Some((corner(top, 0)?, corner(bottom, last_column)?))
    }

    /// The index of `row` where the source now says it is; an invalid one,
    /// which is what Qt calls the root, for the root and for a row that is gone.
    pub(crate) fn index_of(&self, _ui: KdeUiThread, row: KdeRowId, column: usize) -> KdeQtOwned<sys::QModelIndex> {
        match self.source.place_of(row) {
            Some(place) if row != KdeRowId::ROOT => new_index(self.model.as_ptr(), to_int(place.row), to_int(column), row),
            _ => no_index(),
        }
    }
}

// SAFETY: forwards to the handle of the model it owns.
unsafe impl KdeQtHandle for KdeItemModel {
    type Class = sys::QAbstractItemModel;

    fn raw(&self, ui: KdeUiThread) -> Result<ptr::NonNull<sys::QAbstractItemModel>, KdeQtObjectGone> {
        self.model.raw(ui)
    }
}

/// Qt counts rows and columns in `int`. A source with more rows than that
/// under one parent cannot be shown, and saying so beats showing a negative
/// number of them.
fn to_int(count: usize) -> c_int {
    c_int::try_from(count).unwrap_or_else(|_| panic!("{count} rows under one parent are more than Qt's item views can count"))
}

fn no_index() -> KdeQtOwned<sys::QModelIndex> {
    // QModelIndex()
    // SAFETY: returns a value for us to delete.
    unsafe { KdeQtOwned::from_raw(sys::QModelIndex_New3()) }
}

/// `model` is a live model of ours: the callers have it from `KdeItemModel`
/// or from the callback Qt is making on it.
fn new_index(model: *const sys::QAbstractItemModel, row: c_int, column: c_int, id: KdeRowId) -> KdeQtOwned<sys::QModelIndex> {
    // createIndex(int row, int column, quintptr id)
    // SAFETY: the callers' promise, just above; returns a value for us to delete.
    unsafe { KdeQtOwned::from_raw(sys::QAbstractItemModel_CreateIndex2(model, row, column, id.0)) }
}

/// `QToolTip` guesses whether it is given markup, and cannot be told. What a source says is never any, and may have a name from an archive in it.
fn as_it_is(role: sys::Qt__ItemDataRole, value: KdeCellValue) -> KdeCellValue {
    match value {
        KdeCellValue::Text(tip) if role == sys::QT_ITEMDATAROLE_TOOLTIPROLE => KdeCellValue::Text(shown_as_it_is(&tip).into_owned()),
        value => value,
    }
}

fn variant(value: KdeCellValue) -> KdeQtOwned<sys::QVariant> {
    // SAFETY: each constructor copies its argument and returns a value for us
    // to delete; the icon is alive for the length of the call that reads it.
    // Qt asks for a value on the application's thread.
    unsafe {
        KdeQtOwned::from_raw(match value {
            KdeCellValue::Unset => sys::QVariant_New(),
            // QVariant(const QString&)
            KdeCellValue::Text(text) => sys::QVariant_New24(lent(&text)),
            // QVariant(int)
            KdeCellValue::Integer(number) => sys::QVariant_New4(number),
            KdeCellValue::ThemeIcon(name) => {
                let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme(lent(&name)));
                sys::QIcon_ToQVariant(icon.as_ptr())
            }
            KdeCellValue::ThemeIconOr { name, otherwise } => sys::QIcon_ToQVariant(icon_of_a_type(&name, &otherwise).as_ptr()),
            KdeCellValue::ThemeIconUnder { name, otherwise, emblem } => {
                const LOWER_RIGHT: c_int = sys::QT_CORNER_BOTTOMRIGHTCORNER as c_int;
                let icon = icon_of_a_type(&name, &otherwise);
                let emblem: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme(lent(&emblem)));
                let both: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::KIconUtils_AddOverlay(icon.as_ptr(), emblem.as_ptr(), LOWER_RIGHT));
                sys::QIcon_ToQVariant(both.as_ptr())
            }
        })
    }
}

/// An index Qt passed to a callback: valid, or the root.
///
/// # Safety
///
/// `index` points to an index that is alive during the call.
pub(crate) unsafe fn row_of(index: *const sys::QModelIndex) -> KdeRowId {
    // SAFETY: the caller's promise.
    unsafe {
        if sys::QModelIndex_IsValid(index) { KdeRowId(sys::QModelIndex_InternalId(index)) } else { KdeRowId::ROOT }
    }
}

/// The row an index is about; `None` for an invalid one.
pub(crate) fn row_named_by(index: &KdeQtOwned<sys::QModelIndex>) -> Option<KdeRowId> {
    // SAFETY: alive as long as `index` is.
    Some(unsafe { row_of(index.as_ptr()) }).filter(|&row| row != KdeRowId::ROOT)
}

/// The state of the model a callback is for. It is there from before the
/// callbacks are set until `destroyed`; what Qt asks after that gets `None`,
/// and the callbacks answer as an empty model.
fn source_of(model: *const sys::QAbstractItemModel) -> Option<Rc<ModelState>> {
    callback::state_of::<sys::QAbstractItemModel, _>(&SOURCES, model)
}

// In each callback below: Qt passes `this` and references to live indexes,
// lent for the call. The two kinds of returned pointer must be new objects,
// never null: the generated code moves the value out and deletes it.

unsafe extern "C" fn model_index(model: *const sys::QAbstractItemModel, row: c_int, column: c_int, parent: *mut sys::QModelIndex) -> *mut sys::QModelIndex {
    callback::enter_to_answer("QAbstractItemModel::index", |_ui| {
        // SAFETY: lent by Qt, as said above.
        let parent = unsafe { row_of(parent) };
        let index = source_of(model).and_then(|state| {
            let wanted = usize::try_from(row).ok()?;
            let columns = state.source.column_count();
            usize::try_from(column).ok().filter(|&column| column < columns)?;
            Some(new_index(model, row, column, state.source.row_at(parent, wanted)?))
        });
        index.unwrap_or_else(no_index).give_up()
    })
}

unsafe extern "C" fn model_parent(model: *const sys::QAbstractItemModel, child: *mut sys::QModelIndex) -> *mut sys::QModelIndex {
    callback::enter_to_answer("QAbstractItemModel::parent", |_ui| {
        // SAFETY: lent by Qt, as said above.
        let child = unsafe { row_of(child) };
        let index = source_of(model).and_then(|state| {
            let parent = state.source.place_of(child)?.parent;
            if child == KdeRowId::ROOT || parent == KdeRowId::ROOT {
                return None;
            }
            // By Qt's convention children belong to the first column's index.
            Some(new_index(model, to_int(state.source.place_of(parent)?.row), 0, parent))
        });
        index.unwrap_or_else(no_index).give_up()
    })
}

unsafe extern "C" fn model_row_count(model: *const sys::QAbstractItemModel, parent: *mut sys::QModelIndex) -> c_int {
    callback::enter_to_answer("QAbstractItemModel::rowCount", |_ui| {
        // SAFETY: lent by Qt, as said above. An invalid index has column -1.
        let (row, column) = unsafe { (row_of(parent), sys::QModelIndex_Column(parent)) };
        if column > 0 {
            return 0;
        }
        source_of(model).map_or(0, |state| to_int(state.source.row_count(row)))
    })
}

unsafe extern "C" fn model_column_count(model: *const sys::QAbstractItemModel, _parent: *mut sys::QModelIndex) -> c_int {
    callback::enter_to_answer("QAbstractItemModel::columnCount", |_ui| source_of(model).map_or(0, |state| to_int(state.source.column_count())))
}

unsafe extern "C" fn model_data(model: *const sys::QAbstractItemModel, index: *mut sys::QModelIndex, role: c_int) -> *mut sys::QVariant {
    callback::enter_to_answer("QAbstractItemModel::data", |_ui| {
        // SAFETY: lent by Qt, as said above.
        let (row, column) = unsafe { (row_of(index), sys::QModelIndex_Column(index)) };
        let value = source_of(model).filter(|_| row != KdeRowId::ROOT).and_then(|state| {
            let role = sys::Qt__ItemDataRole::try_from(role).ok()?;
            Some(as_it_is(role, state.source.cell(row, usize::try_from(column).ok()?, role)))
        });
        variant(value.unwrap_or(KdeCellValue::Unset)).give_up()
    })
}

unsafe extern "C" fn model_header_data(model: *const sys::QAbstractItemModel, section: c_int, orientation: c_int, role: c_int) -> *mut sys::QVariant {
    callback::enter_to_answer("QAbstractItemModel::headerData", |_ui| {
        let horizontal = sys::Qt__Orientation::try_from(orientation) == Ok(sys::QT_ORIENTATION_HORIZONTAL);
        let value = source_of(model).filter(|_| horizontal).and_then(|state| {
            let column = usize::try_from(section).ok().filter(|&column| column < state.source.column_count())?;
            Some(state.source.heading(column, sys::Qt__ItemDataRole::try_from(role).ok()?))
        });
        variant(value.unwrap_or(KdeCellValue::Unset)).give_up()
    })
}
