//! `QAbstractItemModel` with its virtual functions in Rust (0004 D5.2).
//!
//! The toolkit owns the protocol: indexes, heap values, bracketed changes.
//! What the rows are is a [`KdeItemModelSource`], which knows nothing of Qt.

use std::ffi::c_int;
use std::fmt::Debug;
use std::ptr;
use std::rc::Rc;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::list::KdeReturnedValues;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned};
use crate::string::lent;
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
    /// Alignment, check state and other enums; also numbers a delegate formats.
    Integer(i32),
}

/// The rows behind a model, answered at any time on the UI thread.
///
/// Qt calls these while it is inside a call the realiser made
/// (`endInsertRows` asks for the row count before it returns). So a source
/// behind a `RefCell` must not be borrowed across any call into this crate
/// (0004 D3.4).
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
/// nothing, which Qt provides for.
#[derive(Debug)]
pub struct KdeItemModel {
    model: KdeQtOwned<sys::QAbstractItemModel>,
    source: Rc<dyn KdeItemModelSource>,
}

#[derive(Debug, Clone)]
struct ModelState {
    source: Rc<dyn KdeItemModelSource>,
}

thread_local! {
    static SOURCES: KdeCallbackState<ModelState> = const { KdeCallbackState::new() };
}

impl KdeItemModel {
    pub fn new(ui: KdeUiThread, source: Rc<dyn KdeItemModelSource>) -> Self {
        // SAFETY: a new object without a parent, which we keep.
        let model: KdeQtOwned<sys::QAbstractItemModel> = unsafe { KdeQtOwned::from_raw(sys::QAbstractItemModel_New()) };
        // Before the overrides: from the first of them on, Qt may ask.
        callback::table(&SOURCES)
            .insert(ui, &model, ModelState { source: Rc::clone(&source) })
            .expect("an owned object is there");

        let raw = model.as_ptr();
        // SAFETY: alive, on its thread, and constructed by
        // `QAbstractItemModel_New`, which makes the overridable subclass.
        // Unset, each of the first five ends the process ("pure virtual").
        unsafe {
            sys::QAbstractItemModel_OnIndex(raw, model_index);
            sys::QAbstractItemModel_OnParent(raw, model_parent);
            sys::QAbstractItemModel_OnRowCount(raw, model_row_count);
            sys::QAbstractItemModel_OnColumnCount(raw, model_column_count);
            sys::QAbstractItemModel_OnData(raw, model_data);
            sys::QAbstractItemModel_OnHeaderData(raw, model_header_data);
        }
        KdeItemModel { model, source }
    }

    /// Rows `first..=last` will exist below `parent`. `switch` makes the
    /// source show them; until it runs, the source must answer as before.
    ///
    /// `parent` must exist in both states.
    pub fn insert_rows(&self, ui: KdeUiThread, parent: KdeRowId, first: usize, last: usize, switch: impl FnOnce()) {
        let parent = self.index_of(ui, parent, 0);
        // SAFETY: our model, on its thread, constructed as the subclass these
        // protected functions need; the index is alive. Each begin has its end.
        unsafe { sys::QAbstractItemModel_BeginInsertRows(self.model.as_ptr(), parent.as_ptr(), to_int(first), to_int(last)) };
        switch();
        // SAFETY: as above.
        unsafe { sys::QAbstractItemModel_EndInsertRows(self.model.as_ptr()) };
    }

    /// Rows `first..=last` below `parent` will be gone once `switch` has run.
    pub fn remove_rows(&self, ui: KdeUiThread, parent: KdeRowId, first: usize, last: usize, switch: impl FnOnce()) {
        let parent = self.index_of(ui, parent, 0);
        // SAFETY: as in `insert_rows`.
        unsafe { sys::QAbstractItemModel_BeginRemoveRows(self.model.as_ptr(), parent.as_ptr(), to_int(first), to_int(last)) };
        switch();
        // SAFETY: as in `insert_rows`.
        unsafe { sys::QAbstractItemModel_EndRemoveRows(self.model.as_ptr()) };
    }

    /// Everything may be different after `switch`. The view loses selection,
    /// current row and expansion.
    pub fn reset(&self, _ui: KdeUiThread, switch: impl FnOnce()) {
        // SAFETY: as in `insert_rows`.
        unsafe { sys::QAbstractItemModel_BeginResetModel(self.model.as_ptr()) };
        switch();
        // SAFETY: as in `insert_rows`.
        unsafe { sys::QAbstractItemModel_EndResetModel(self.model.as_ptr()) };
    }

    /// The same rows under the same parents, in another order after `switch`:
    /// a sort. Selection, current row and expansion follow their rows, which
    /// are found again through [`KdeItemModelSource::place_of`]; a row that is
    /// then gone is dropped from all three.
    pub fn permute_rows(&self, _ui: KdeUiThread, switch: impl FnOnce()) {
        let model = self.model.as_ptr();
        let all_parents = sys::libqt_list { len: 0, data: sys::libqt_list__bindgen_ty_1 { ptr: ptr::null_mut() } };
        const VERTICAL_SORT: c_int = sys::QABSTRACTITEMMODEL_LAYOUTCHANGEHINT_VERTICALSORTHINT as c_int;

        // layoutAboutToBeChanged(parents, hint)
        // SAFETY: our model, on its thread. An empty list is not read.
        unsafe { sys::QAbstractItemModel_LayoutAboutToBeChanged2(model, all_parents, VERTICAL_SORT) };

        // Views made the persistent indexes they need just now, so the list is taken here.
        // SAFETY: our model, constructed as the subclass this protected
        // function needs; returns `QList<QModelIndex>` as copies for us to delete.
        let from: KdeReturnedValues<sys::QModelIndex> =
            unsafe { KdeReturnedValues::from_raw(sys::QAbstractItemModel_PersistentIndexList(model)) };
        switch();

        let to: Vec<KdeQtOwned<sys::QModelIndex>> = from
            .pointers()
            .iter()
            .map(|&index| {
                // SAFETY: an element of `from`, alive until `from` is dropped.
                let (row, column) = unsafe { (KdeRowId(sys::QModelIndex_InternalId(index)), sys::QModelIndex_Column(index)) };
                match self.source.place_of(row) {
                    Some(place) => new_index(model, to_int(place.row), column, row),
                    None => no_index(),
                }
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
    }

    /// The cells of rows `first..=last` below `parent` now answer
    /// differently; the rows are the same.
    pub fn cells_changed(&self, _ui: KdeUiThread, parent: KdeRowId, first: usize, last: usize) {
        let last_column = self.source.column_count().saturating_sub(1);
        let corner = |row: usize, column: usize| self.source.row_at(parent, row).map(|id| new_index(self.model.as_ptr(), to_int(row), to_int(column), id));
        // A row that is not there has nothing on screen to refresh.
        if let (Some(top_left), Some(bottom_right)) = (corner(first, 0), corner(last, last_column)) {
            // SAFETY: our model, on its thread; both indexes are alive.
            unsafe { sys::QAbstractItemModel_DataChanged(self.model.as_ptr(), top_left.as_ptr(), bottom_right.as_ptr()) };
        }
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

fn variant(value: KdeCellValue) -> KdeQtOwned<sys::QVariant> {
    // SAFETY: each constructor copies its argument and returns a value for us
    // to delete; the icon is alive for the length of the call that reads it.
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
        })
    }
}

/// An index Qt passed to a callback: valid, or the root.
///
/// # Safety
///
/// `index` points to an index that is alive during the call.
unsafe fn row_of(index: *const sys::QModelIndex) -> KdeRowId {
    // SAFETY: the caller's promise.
    unsafe {
        if sys::QModelIndex_IsValid(index) { KdeRowId(sys::QModelIndex_InternalId(index)) } else { KdeRowId::ROOT }
    }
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
    callback::enter("QAbstractItemModel::index", |_ui| {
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
    callback::enter("QAbstractItemModel::parent", |_ui| {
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
    callback::enter("QAbstractItemModel::rowCount", |_ui| {
        // SAFETY: lent by Qt, as said above. An invalid index has column -1.
        let (row, column) = unsafe { (row_of(parent), sys::QModelIndex_Column(parent)) };
        if column > 0 {
            return 0;
        }
        source_of(model).map_or(0, |state| to_int(state.source.row_count(row)))
    })
}

unsafe extern "C" fn model_column_count(model: *const sys::QAbstractItemModel, _parent: *mut sys::QModelIndex) -> c_int {
    callback::enter("QAbstractItemModel::columnCount", |_ui| source_of(model).map_or(0, |state| to_int(state.source.column_count())))
}

unsafe extern "C" fn model_data(model: *const sys::QAbstractItemModel, index: *mut sys::QModelIndex, role: c_int) -> *mut sys::QVariant {
    callback::enter("QAbstractItemModel::data", |_ui| {
        // SAFETY: lent by Qt, as said above.
        let (row, column) = unsafe { (row_of(index), sys::QModelIndex_Column(index)) };
        let value = source_of(model).filter(|_| row != KdeRowId::ROOT).and_then(|state| {
            Some(state.source.cell(row, usize::try_from(column).ok()?, sys::Qt__ItemDataRole::try_from(role).ok()?))
        });
        variant(value.unwrap_or(KdeCellValue::Unset)).give_up()
    })
}

unsafe extern "C" fn model_header_data(model: *const sys::QAbstractItemModel, section: c_int, orientation: c_int, role: c_int) -> *mut sys::QVariant {
    callback::enter("QAbstractItemModel::headerData", |_ui| {
        let horizontal = sys::Qt__Orientation::try_from(orientation) == Ok(sys::QT_ORIENTATION_HORIZONTAL);
        let value = source_of(model).filter(|_| horizontal).and_then(|state| {
            let column = usize::try_from(section).ok().filter(|&column| column < state.source.column_count())?;
            Some(state.source.heading(column, sys::Qt__ItemDataRole::try_from(role).ok()?))
        });
        variant(value.unwrap_or(KdeCellValue::Unset)).give_up()
    })
}
