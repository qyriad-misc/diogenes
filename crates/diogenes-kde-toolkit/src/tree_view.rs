//! `QTreeView`, and reading its selection as ranges (S2).

use std::ffi::{c_int, c_void};
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::item_model::{self, KdeItemModel, KdeRowId};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::thread::KdeUiThread;

/// `new QTreeView()`: ours until something adopts it.
pub fn new_tree_view(ui: KdeUiThread) -> KdeQtOwned<sys::QTreeView> {
    // SAFETY: the application object exists (`ui`); a new object without a parent.
    unsafe { KdeQtOwned::from_raw_object(ui, sys::QTreeView_New2()) }
}

/// Selected rows `top..=bottom` below `parent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeSelectedRows {
    pub parent: KdeRowId,
    pub top: usize,
    pub bottom: usize,
}

/// `QTreeView`'s methods.
pub trait KdeTreeViewMethods: KdeQtHandle<Class = sys::QTreeView> {
    /// `setModel(QAbstractItemModel*)`. The view does not own the model; keep
    /// it for as long as the view should show it. Qt gives the view a new
    /// selection model, so [`KdeTreeViewMethods::on_selection_changed`] comes
    /// after this.
    ///
    /// Refused, with a panic, while any model is being changed: a view cannot
    /// swap its model in the middle of being told of a change.
    fn set_model(&self, ui: KdeUiThread, model: &KdeItemModel) -> Result<(), KdeQtObjectGone> {
        item_model::refuse_during_a_change();
        // SAFETY: both alive, on their thread. A view forgets a model that is destroyed.
        unsafe { sys::QTreeView_SetModel(self.raw(ui)?.as_ptr(), model.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `setUniformRowHeights(bool)`: without it, a view measures every row.
    fn set_uniform_row_heights(&self, ui: KdeUiThread, uniform: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTreeView_SetUniformRowHeights(self.raw(ui)?.as_ptr(), uniform) };
        Ok(())
    }

    /// `setRootIsDecorated(bool)`: whether top-level rows have expanders. Off
    /// for a list without children.
    fn set_root_is_decorated(&self, ui: KdeUiThread, decorated: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTreeView_SetRootIsDecorated(self.raw(ui)?.as_ptr(), decorated) };
        Ok(())
    }

    /// `setColumnWidth(int column, int width)`, in device-independent pixels.
    /// Only once the view has a model with that column.
    fn set_column_width(&self, ui: KdeUiThread, column: usize, width: i32) -> Result<(), KdeQtObjectGone> {
        let column = c_int::try_from(column).unwrap_or(c_int::MAX);
        // SAFETY: alive, on its thread; a column that does not exist is ignored.
        unsafe { sys::QTreeView_SetColumnWidth(self.raw(ui)?.as_ptr(), column, width) };
        Ok(())
    }

    /// `setSelectionMode`: one of `qt::QABSTRACTITEMVIEW_SELECTIONMODE_*`, or a panic.
    fn set_selection_mode(&self, ui: KdeUiThread, mode: sys::QAbstractItemView__SelectionMode) -> Result<(), KdeQtObjectGone> {
        assert!(mode <= sys::QABSTRACTITEMVIEW_SELECTIONMODE_CONTIGUOUSSELECTION, "{mode} is not one of Qt's selection modes");
        let mode = c_int::try_from(mode).expect("SelectionMode's values are small");
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
        unsafe { sys::QAbstractItemView_SetSelectionMode(self.raw(ui)?.as_ptr().cast(), mode) };
        Ok(())
    }

    /// `setExpanded(index, bool)`. Nothing happens if the view shows another
    /// model, or the row does not exist.
    fn set_expanded(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId, expanded: bool) -> Result<(), KdeQtObjectGone> {
        let index = model.index_of(ui, row, 0);
        // SAFETY: both alive, on their thread.
        unsafe { sys::QTreeView_SetExpanded(self.raw(ui)?.as_ptr(), index.as_ptr(), expanded) };
        Ok(())
    }

    /// `selectionModel()->select(index, ClearAndSelect or Select, with Rows)`.
    /// Nothing happens if the view shows another model; Qt itself would
    /// select that model's row here. A row that does not exist clears the
    /// selection, unless `keep_others`.
    fn select_row(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId, keep_others: bool) -> Result<(), KdeQtObjectGone> {
        let how = if keep_others { sys::QITEMSELECTIONMODEL_SELECTIONFLAG_SELECT } else { sys::QITEMSELECTIONMODEL_SELECTIONFLAG_CLEARANDSELECT };
        let how = c_int::try_from(how | sys::QITEMSELECTIONMODEL_SELECTIONFLAG_ROWS).expect("SelectionFlag's values are small");
        let index = model.index_of(ui, row, 0);
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
        let shown = unsafe { sys::QAbstractItemView_Model(self.raw(ui)?.as_ptr().cast()) };
        if shown != model.raw(ui)?.as_ptr() {
            return Ok(());
        }
        if let Some(selection) = selection_model(ui, self)? {
            // SAFETY: alive, on its thread; the index is alive.
            unsafe { sys::QItemSelectionModel_Select(selection.raw(ui)?.as_ptr(), index.as_ptr(), how) };
        }
        Ok(())
    }

    /// `scrollTo(index, EnsureVisible)`: as little as shows the row, whose
    /// parents are expanded for it. Nothing happens if the view shows another
    /// model, or the row does not exist.
    fn scroll_to_row(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        let index = model.index_of(ui, row, 0);
        let hint = c_int::try_from(sys::QABSTRACTITEMVIEW_SCROLLHINT_ENSUREVISIBLE).expect("ScrollHint's values are small");
        // SAFETY: both alive, on their thread.
        unsafe { sys::QTreeView_ScrollTo(self.raw(ui)?.as_ptr(), index.as_ptr(), hint) };
        Ok(())
    }

    /// `selectAll()`
    fn select_all(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTreeView_SelectAll(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// What is selected, as Qt keeps it: ranges, in no particular order. Its
    /// cost is the number of ranges, not of rows.
    fn selected_rows(&self, ui: KdeUiThread) -> Result<Vec<KdeSelectedRows>, KdeQtObjectGone> {
        let mut ranges: Vec<KdeSelectedRows> = Vec::new();
        if let Some(model) = selection_model(ui, self)? {
            // SAFETY: the model is alive, on its thread, and returns a copy
            // for us to delete. The sink is called before the function
            // returns, and only with the pointer to `ranges` given here.
            unsafe {
                let selection: KdeQtOwned<sys::QItemSelection> =
                    KdeQtOwned::from_raw(sys::QItemSelectionModel_Selection(model.raw(ui)?.as_ptr()));
                sys::dio_kde_item_selection_ranges(selection.as_ptr(), (&raw mut ranges).cast(), Some(take_range));
            }
        }
        Ok(ranges)
    }

    /// Runs `changed` after the selection has changed. Call it after
    /// [`KdeTreeViewMethods::set_model`], and again after setting another model.
    ///
    /// Removing selected rows changes the selection too, and runs `changed`
    /// from the middle of [`KdeItemModel::remove_rows`]. It may read there,
    /// and must leave changing a model for later (see that function).
    fn on_selection_changed(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let Some(model) = selection_model(ui, self)? else {
            return Ok(());
        };
        let raw = model.raw(ui)?.as_ptr();
        let table = callback::table(&SELECTION_CHANGED);
        let already_connected = table.get::<sys::QItemSelectionModel>(raw).is_some();
        table.insert(ui, &model, OnSelectionChanged(Box::new(changed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QItemSelectionModel_Connect_SelectionChanged(raw, selection_changed) };
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QTreeView>> KdeTreeViewMethods for H {}

/// `selectionModel()`; none until the view has a model.
fn selection_model<H>(ui: KdeUiThread, view: &H) -> Result<Option<KdeQtParented<sys::QItemSelectionModel>>, KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::QTreeView> + ?Sized,
{
    // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
    let model = unsafe { sys::QAbstractItemView_SelectionModel(view.raw(ui)?.as_ptr().cast()) };
    // SAFETY: the view's selection model is alive as long as it is the
    // view's; the view made it and is its parent.
    Ok((!model.is_null()).then(|| unsafe { KdeQtParented::from_raw(ui, model) }))
}

unsafe extern "C" fn take_range(ranges: *mut c_void, parent: usize, top: c_int, bottom: c_int) {
    callback::enter("the sink of QItemSelection's ranges", |_ui| {
        // A range whose rows were removed under it reports -1.
        if let (Ok(top), Ok(bottom)) = (usize::try_from(top), usize::try_from(bottom)) {
            // SAFETY: the `Vec` that `selected_rows` passed, which nothing
            // else touches while it waits for this call to return.
            let ranges = unsafe { &mut *ranges.cast::<Vec<KdeSelectedRows>>() };
            ranges.push(KdeSelectedRows { parent: KdeRowId(parent), top, bottom });
        }
    });
}

struct OnSelectionChanged(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnSelectionChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnSelectionChanged(…)")
    }
}

thread_local! {
    static SELECTION_CHANGED: KdeCallbackState<OnSelectionChanged> = const { KdeCallbackState::new() };
}

/// Slot of `QItemSelectionModel::selectionChanged`. The two differences it is
/// passed are not used: `selected_rows` reads the whole, which costs as little.
unsafe extern "C" fn selection_changed(model: *mut sys::QItemSelectionModel, _selected: *mut sys::QItemSelection, _deselected: *mut sys::QItemSelection) {
    callback::enter("the slot of QItemSelectionModel::selectionChanged", |ui| {
        if let Some(changed) = callback::state_of::<sys::QItemSelectionModel, _>(&SELECTION_CHANGED, model) {
            (changed.0)(ui);
        }
    });
}
