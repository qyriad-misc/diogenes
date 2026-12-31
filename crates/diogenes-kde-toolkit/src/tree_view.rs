//! `QTreeView`, and reading its selection as ranges (S2).

use std::ffi::{c_int, c_void};
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::item_model::{self, KdeItemModel, KdeRowId};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::page::{KdeColumnMethods, KdeRowFill, lay_out_as_column, new_centred_label};
use crate::tabs::KdeScreenPlace;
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

    /// `setAlternatingRowColors(bool)`
    fn set_alternating_row_colors(&self, ui: KdeUiThread, alternating: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
        unsafe { sys::QAbstractItemView_SetAlternatingRowColors(self.raw(ui)?.as_ptr().cast(), alternating) };
        Ok(())
    }

    /// `setAllColumnsShowFocus(bool)`: whether the frame of the current row goes
    /// across all of it, or around one cell.
    fn set_all_columns_show_focus(&self, ui: KdeUiThread, all: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTreeView_SetAllColumnsShowFocus(self.raw(ui)?.as_ptr(), all) };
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

    /// `isExpanded(index)`
    fn is_expanded(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<bool, KdeQtObjectGone> {
        let index = model.index_of(ui, row, 0);
        // SAFETY: both alive, on their thread.
        Ok(unsafe { sys::QTreeView_IsExpanded(self.raw(ui)?.as_ptr(), index.as_ptr()) })
    }

    /// `expandAll()`. Nobody hears of it by [`on_expansion_changed`](Self::on_expansion_changed). Its cost is that of every row.
    fn expand_all(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTreeView_ExpandAll(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `collapseAll()`. As [`expand_all`](Self::expand_all).
    fn collapse_all(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTreeView_CollapseAll(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// Runs `changed` with a row, and whether what is below it can be seen now: `expanded(index)` and `collapsed(index)`.
    fn on_expansion_changed(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread, KdeRowId, bool) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&EXPANSION_CHANGED);
        let already_connected = table.get::<sys::QTreeView>(raw).is_some();
        table.insert(ui, self, OnExpansionChanged(Box::new(changed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slots capture nothing.
            unsafe {
                sys::QTreeView_Connect_Expanded(raw, row_expanded);
                sys::QTreeView_Connect_Collapsed(raw, row_collapsed);
            }
        }
        Ok(())
    }

    /// `QAccessible::updateAccessibility` with a `QAccessibleTableModelChangeEvent`, `ModelReset`: whoever reads the rows for a screen reader is to
    /// forget those that it has. Qt says so itself whenever it lays the rows out, but not when a folder is closed.
    fn say_that_the_rows_are_others(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let object: *mut sys::QObject = self.raw(ui)?.as_ptr().cast();
        // SAFETY: alive, on its thread, and starts with its QObject (upcasts.rs). The event is a value for us to delete, is read before the call returns,
        // and starts with its QAccessibleEvent (upcasts.rs).
        unsafe {
            let reset = sys::QACCESSIBLETABLEMODELCHANGEEVENT_MODELCHANGETYPE_MODELRESET;
            let event: KdeQtOwned<sys::QAccessibleTableModelChangeEvent> = KdeQtOwned::from_raw(sys::QAccessibleTableModelChangeEvent_New(object, reset as c_int));
            sys::QAccessible_UpdateAccessibility(event.as_ptr().cast());
        }
        Ok(())
    }

    /// `setTextElideMode`
    fn set_text_elide(&self, ui: KdeUiThread, elide: KdeTextElideMode) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
        unsafe { sys::QAbstractItemView_SetTextElideMode(self.raw(ui)?.as_ptr().cast(), elide.mode()) };
        Ok(())
    }

    /// `viewport()->underMouse()`: whether the pointer is over its rows.
    fn is_under_the_pointer(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractScrollArea (upcasts.rs), which always has a viewport.
        Ok(unsafe { sys::QWidget_UnderMouse(sys::QAbstractScrollArea_Viewport(self.raw(ui)?.as_ptr().cast())) })
    }

    /// `viewport()->mapTo(window(), QPoint(0, 0)).y()`: how far below the top of its window its rows begin.
    fn top_in_its_window(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: as above. A widget is inside its window; the points are values for us to delete.
        unsafe {
            let viewport = sys::QAbstractScrollArea_Viewport(self.raw(ui)?.as_ptr().cast());
            let corner: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QPoint_New4(0, 0));
            let there: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QWidget_MapTo2(viewport, sys::QWidget_Window(viewport), corner.as_ptr()));
            Ok(sys::QPoint_Y(there.as_ptr()))
        }
    }

    /// `verticalScrollBar()->setValue(value() + by)`, which are pixels only after
    /// [`set_scrolls_by_pixels`](Self::set_scrolls_by_pixels), and else rows. As far as there is something to scroll to.
    fn scroll_down_by(&self, ui: KdeUiThread, by: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its QAbstractScrollArea, as a QScrollBar does with its QAbstractSlider
        // (upcasts.rs). The scroll bar is always there and is the view's.
        unsafe {
            let bar: *mut sys::QAbstractSlider = sys::QAbstractScrollArea_VerticalScrollBar(self.raw(ui)?.as_ptr().cast()).cast();
            sys::QAbstractSlider_SetValue(bar, sys::QAbstractSlider_Value(bar) + by);
        }
        Ok(())
    }

    /// `verticalScrollBar()->value()`
    ///
    /// For tests: how far a list has been scrolled for what came over it.
    fn scrolled_down_by(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: as for `scroll_down_by`.
        Ok(unsafe { sys::QAbstractSlider_Value(sys::QAbstractScrollArea_VerticalScrollBar(self.raw(ui)?.as_ptr().cast()).cast()) })
    }

    /// A `QLabel` in the middle of the view, over its rows and under its header, hidden, as Dolphin makes the one that says
    /// that a folder is empty (`DolphinView::createPlaceholderLabel`): in letters 1.3 times as large, half transparent, and
    /// without a part in what a click does. One for each view.
    fn add_placeholder(&self, ui: KdeUiThread) -> Result<KdeQtParented<sys::QLabel>, KdeQtObjectGone> {
        const LARGER: f64 = 1.3;
        const OPACITY: f64 = 0.5;
        const NO_MOUSE: c_int = sys::QT_WIDGETATTRIBUTE_WA_TRANSPARENTFORMOUSEEVENTS as c_int;
        // SAFETY: alive, on its thread; the viewport is the view's.
        let viewport = unsafe { KdeQtParented::<sys::QWidget>::from_raw(ui, sys::QAbstractScrollArea_Viewport(self.raw(ui)?.as_ptr().cast())) };
        let label = lay_out_as_column(ui, &viewport)?.add_row(ui, new_centred_label(ui, ""), 1, KdeRowFill::FullWidth)?;
        let raw = label.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QWidget and its QObject (upcasts.rs). The font is a value for us to
        // delete, and is copied. The effect is made with the label for its parent, which `setGraphicsEffect` takes over, and
        // starts with its QGraphicsEffect (qgraphicseffect.h).
        unsafe {
            let font: KdeQtOwned<sys::QFont> = KdeQtOwned::from_raw(sys::QFont_New());
            sys::QFont_SetPointSizeF(font.as_ptr(), (sys::QFont_PointSizeF(font.as_ptr()) * LARGER).round());
            sys::QWidget_SetFont(raw.cast(), font.as_ptr());
            sys::QLabel_SetAlignment(raw, sys::QT_ALIGNMENTFLAG_ALIGNCENTER as c_int);
            sys::QWidget_SetAttribute(raw.cast(), NO_MOUSE);
            let effect = sys::QGraphicsOpacityEffect_New2(raw.cast());
            sys::QGraphicsOpacityEffect_SetOpacity(effect, OPACITY);
            sys::QWidget_SetGraphicsEffect(raw.cast(), effect.cast());
            sys::QWidget_SetVisible(raw.cast(), false);
        }
        Ok(label)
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

    /// Selects exactly these rows, whole. For what somebody else keeps: the current
    /// row stays, and the cost is the number of ranges. Runs what
    /// [`on_selection_changed`](Self::on_selection_changed) registered.
    /// Nothing happens if the view shows another model.
    ///
    /// `clearSelection()`, then `select(QItemSelection, Select)`. In one call, with
    /// `ClearAndSelect`, Qt would compare every range with every one before. With
    /// `Rows`, it would widen the ranges to whole rows, which these are, by comparing
    /// each with all the others: 272,000 ranges had not ended after eight minutes.
    fn select_only_rows(&self, ui: KdeUiThread, model: &KdeItemModel, rows: &[KdeSelectedRows]) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
        let shown = unsafe { sys::QAbstractItemView_Model(self.raw(ui)?.as_ptr().cast()) };
        if shown != model.raw(ui)?.as_ptr() {
            return Ok(());
        }
        let Some(selected) = selection_model(ui, self)? else {
            return Ok(());
        };

        // SAFETY: a new value for us to delete.
        let selection: KdeQtOwned<sys::QItemSelection> = unsafe { KdeQtOwned::from_raw(sys::QItemSelection_New()) };
        for range in rows {
            if let Some((top, bottom)) = model.corners_of(ui, range.parent, range.top, range.bottom) {
                // SAFETY: all three are alive; the indexes are copied.
                unsafe { sys::QItemSelection_Select(selection.as_ptr(), top.as_ptr(), bottom.as_ptr()) };
            }
        }

        const SELECT: c_int = sys::QITEMSELECTIONMODEL_SELECTIONFLAG_SELECT as c_int;
        // SAFETY: alive, on its thread; the selection is copied.
        unsafe {
            sys::QItemSelectionModel_ClearSelection(selected.raw(ui)?.as_ptr());
            // Clearing ran a callback, which may have ended it all.
            sys::QItemSelectionModel_Select2(selected.raw(ui)?.as_ptr(), selection.as_ptr(), SELECT);
        }
        Ok(())
    }

    /// `currentIndex()`: the row the keyboard acts on. `None`: none is.
    fn current_row(&self, ui: KdeUiThread) -> Result<Option<KdeRowId>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns a value for us to delete.
        let index = unsafe { KdeQtOwned::from_raw(sys::QAbstractItemView_CurrentIndex(self.raw(ui)?.as_ptr().cast())) };
        Ok(item_model::row_named_by(&index))
    }

    /// `selectionModel()->setCurrentIndex(index, NoUpdate)`: moves the keyboard's
    /// place and selects nothing. Nothing happens if the row does not exist.
    fn set_current_row(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        const NO_UPDATE: c_int = sys::QITEMSELECTIONMODEL_SELECTIONFLAG_NOUPDATE as c_int;
        let index = model.index_of(ui, row, 0);
        if let (Some(_), Some(selection)) = (item_model::row_named_by(&index), selection_model(ui, self)?) {
            // SAFETY: alive, on its thread; the index is alive.
            unsafe { sys::QItemSelectionModel_SetCurrentIndex(selection.raw(ui)?.as_ptr(), index.as_ptr(), NO_UPDATE) };
        }
        Ok(())
    }

    /// Whether nothing of the height of this row is out of sight, once the view knows whether it has a scroll bar under its rows.
    fn is_as_high_as_it_is_in_view(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<bool, KdeQtObjectGone> {
        let view = self.raw(ui)?.as_ptr();
        let cell = model.index_of(ui, row, 0);
        // SAFETY: alive, on its thread, and starts with its QAbstractScrollArea (upcasts.rs); made by `QTreeView_New2`, which makes the overridable
        // subclass. The rectangle is a value for us to delete.
        unsafe {
            sys::QTreeView_UpdateGeometries(view);
            let place: KdeQtOwned<sys::QRect> = KdeQtOwned::from_raw(sys::QTreeView_VisualRect(view, cell.as_ptr()));
            let (top, height) = (sys::QRect_Y(place.as_ptr()), sys::QRect_Height(place.as_ptr()));
            // `scrollTo` leaves the last pixel of a row below the view (`qtreeview.cpp`: it takes `rect.bottom()` for the pixel after it).
            Ok(height > 0 && top >= 0 && top + height - 1 <= sys::QWidget_Height(sys::QAbstractScrollArea_Viewport(view.cast())))
        }
    }

    /// `selectionModel()->currentChanged(…)`: runs `changed` when the keyboard's place is another, whoever moved it, after the view has
    /// scrolled to it. For what is set as the view's model now, as [`on_selection_changed`](Self::on_selection_changed).
    fn on_current_row_changed(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let Some(model) = selection_model(ui, self)? else {
            return Ok(());
        };
        let raw = model.raw(ui)?.as_ptr();
        let table = callback::table(&CURRENT_CHANGED);
        let already_connected = table.get::<sys::QItemSelectionModel>(raw).is_some();
        table.insert(ui, &model, OnCurrentChanged(Box::new(changed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing. The view's own was connected before, in `setModel`.
            unsafe { sys::QItemSelectionModel_Connect_CurrentChanged(raw, current_changed) };
        }
        Ok(())
    }

    /// `verticalScrollBar()->valueChanged(int)`: runs `scrolled` whenever other rows come into view, whoever scrolled.
    fn on_scrolled_down(&self, ui: KdeUiThread, scrolled: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `scroll_down_by`.
        let bar: KdeQtParented<sys::QAbstractSlider> = unsafe { KdeQtParented::from_raw(ui, sys::QAbstractScrollArea_VerticalScrollBar(self.raw(ui)?.as_ptr().cast()).cast()) };
        let raw = bar.raw(ui)?.as_ptr();
        let table = callback::table(&SCROLLED_DOWN);
        let already_connected = table.get::<sys::QAbstractSlider>(raw).is_some();
        table.insert(ui, &bar, OnScrolledDown(Box::new(scrolled)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QAbstractSlider_Connect_ValueChanged(raw, value_changed) };
        }
        Ok(())
    }

    /// `setVerticalScrollMode`
    fn set_scrolls_by_pixels(&self, ui: KdeUiThread, by_pixels: bool) -> Result<(), KdeQtObjectGone> {
        let mode = if by_pixels { sys::QABSTRACTITEMVIEW_SCROLLMODE_SCROLLPERPIXEL } else { sys::QABSTRACTITEMVIEW_SCROLLMODE_SCROLLPERITEM };
        let mode = c_int::try_from(mode).expect("ScrollMode's values are small");
        // SAFETY: alive, on its thread; a QTreeView starts with its QAbstractItemView (upcasts.rs).
        unsafe { sys::QAbstractItemView_SetVerticalScrollMode(self.raw(ui)?.as_ptr().cast(), mode) };
        Ok(())
    }

    /// `-visualRect(indexAt(QPoint(0, 0))).y()`: how many pixels of the first row that can be seen are out of sight above it.
    fn hidden_above(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; all three are new values for us to delete. Of an index that is none the rectangle is empty,
        // and begins at 0.
        unsafe {
            let view = self.raw(ui)?.as_ptr();
            let corner: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QPoint_New4(0, 0));
            let index: KdeQtOwned<sys::QModelIndex> = KdeQtOwned::from_raw(sys::QTreeView_IndexAt(view, corner.as_ptr()));
            let place: KdeQtOwned<sys::QRect> = KdeQtOwned::from_raw(sys::QTreeView_VisualRect(view, index.as_ptr()));
            Ok(-sys::QRect_Y(place.as_ptr()))
        }
    }

    /// `indexAt(QPoint(0, 0))`: the first row that can be seen, if only in part.
    fn row_at_top(&self, ui: KdeUiThread) -> Result<Option<KdeRowId>, KdeQtObjectGone> {
        // QPoint(int xpos, int ypos)
        // SAFETY: a new value for us to delete; alive, on its thread; returns
        // another for us to delete.
        let index = unsafe {
            let corner: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QPoint_New4(0, 0));
            KdeQtOwned::from_raw(sys::QTreeView_IndexAt(self.raw(ui)?.as_ptr(), corner.as_ptr()))
        };
        Ok(item_model::row_named_by(&index))
    }

    /// `scrollTo(index, EnsureVisible)`: as little as shows the row, whose
    /// parents are expanded for it. Nothing happens if the view shows another
    /// model, or the row does not exist.
    fn scroll_to_row(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        scroll_to(ui, self, model, row, sys::QABSTRACTITEMVIEW_SCROLLHINT_ENSUREVISIBLE)
    }

    /// `scrollTo(index, PositionAtTop)`: so that the row is the first that can be
    /// seen, if there are enough below it. Otherwise as
    /// [`scroll_to_row`](Self::scroll_to_row).
    fn scroll_row_to_top(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        scroll_to(ui, self, model, row, sys::QABSTRACTITEMVIEW_SCROLLHINT_POSITIONATTOP)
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

    /// Emits `activated(index)`: as if the user had opened the row. Nothing happens if
    /// it does not exist.
    ///
    /// For tests: nobody is there to open it.
    fn activate_row(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId) -> Result<(), KdeQtObjectGone> {
        let index = model.index_of(ui, row, 0);
        if item_model::row_named_by(&index).is_some() {
            // SAFETY: alive, on its thread, and starts with its QAbstractItemView
            // (upcasts.rs); the index is alive.
            unsafe { sys::QAbstractItemView_Activated(self.raw(ui)?.as_ptr().cast(), index.as_ptr()) };
        }
        Ok(())
    }

    /// Runs `activated` when a row is opened by the gesture given. A view has
    /// one such function; another replaces the first.
    fn on_row_activated(&self, ui: KdeUiThread, gesture: KdeRowGesture, activated: impl Fn(KdeUiThread, KdeRowId) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&ROW_ACTIVATED);
        let already_connected = table.get::<sys::QTreeView>(raw).is_some();
        table.insert(ui, self, OnRowActivated { gesture, activated: Box::new(activated) })?;
        if !already_connected {
            // SAFETY: alive, on its thread, and starts with its QAbstractItemView
            // (upcasts.rs); the slots capture nothing.
            unsafe {
                sys::QAbstractItemView_Connect_Activated(raw.cast(), row_activated);
                sys::QAbstractItemView_Connect_DoubleClicked(raw.cast(), row_double_clicked);
            }
        }
        Ok(())
    }

    /// Runs `asked` when a menu is asked for, by a right click or by the Menu key, with the place
    /// on the screen: `customContextMenuRequested`. The view then shows none by itself.
    fn on_menu_asked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, KdeScreenPlace) + 'static) -> Result<(), KdeQtObjectGone> {
        const CUSTOM: c_int = sys::QT_CONTEXTMENUPOLICY_CUSTOMCONTEXTMENU as c_int;
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&MENU_ASKED);
        let already_connected = table.get::<sys::QTreeView>(raw).is_some();
        table.insert(ui, self, OnMenuAsked(Box::new(asked)))?;
        if !already_connected {
            // SAFETY: alive, on its thread, and starts with its QWidget (upcasts.rs); the slot
            // captures nothing.
            unsafe {
                sys::QWidget_SetContextMenuPolicy(raw.cast(), CUSTOM);
                sys::QWidget_Connect_CustomContextMenuRequested(raw.cast(), menu_requested);
            }
        }
        Ok(())
    }
}

/// `Qt::TextElideMode`: where a text is cut that its column has no room for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeTextElideMode {
    Right,
    Middle,
}

impl KdeTextElideMode {
    pub(crate) fn mode(self) -> c_int {
        let mode = match self {
            Self::Right => sys::QT_TEXTELIDEMODE_ELIDERIGHT,
            Self::Middle => sys::QT_TEXTELIDEMODE_ELIDEMIDDLE,
        };
        c_int::try_from(mode).expect("TextElideMode's values are small")
    }
}

/// Which click opens a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeRowGesture {
    /// `QAbstractItemView::activated`: a single or a double click, as the user has
    /// it in System Settings, and Return.
    AsTheUserHasSet,
    /// `QAbstractItemView::doubleClicked`, whatever the setting. Return then does
    /// nothing.
    DoubleClick,
}

impl<H: KdeQtHandle<Class = sys::QTreeView>> KdeTreeViewMethods for H {}

fn scroll_to<H>(ui: KdeUiThread, view: &H, model: &KdeItemModel, row: KdeRowId, hint: sys::QAbstractItemView__ScrollHint) -> Result<(), KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::QTreeView> + ?Sized,
{
    let index = model.index_of(ui, row, 0);
    let hint = c_int::try_from(hint).expect("ScrollHint's values are small");
    // SAFETY: both alive, on their thread.
    unsafe { sys::QTreeView_ScrollTo(view.raw(ui)?.as_ptr(), index.as_ptr(), hint) };
    Ok(())
}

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

struct OnCurrentChanged(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnCurrentChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnCurrentChanged(…)")
    }
}

struct OnScrolledDown(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnScrolledDown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnScrolledDown(…)")
    }
}

struct OnRowActivated {
    gesture: KdeRowGesture,
    activated: Box<dyn Fn(KdeUiThread, KdeRowId)>,
}

impl fmt::Debug for OnRowActivated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OnRowActivated").field("gesture", &self.gesture).finish_non_exhaustive()
    }
}

struct OnExpansionChanged(Box<dyn Fn(KdeUiThread, KdeRowId, bool)>);

impl fmt::Debug for OnExpansionChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnExpansionChanged(…)")
    }
}

struct OnMenuAsked(Box<dyn Fn(KdeUiThread, KdeScreenPlace)>);

impl fmt::Debug for OnMenuAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnMenuAsked(…)")
    }
}

thread_local! {
    static CURRENT_CHANGED: KdeCallbackState<OnCurrentChanged> = const { KdeCallbackState::new() };
    static EXPANSION_CHANGED: KdeCallbackState<OnExpansionChanged> = const { KdeCallbackState::new() };
    static MENU_ASKED: KdeCallbackState<OnMenuAsked> = const { KdeCallbackState::new() };
    static ROW_ACTIVATED: KdeCallbackState<OnRowActivated> = const { KdeCallbackState::new() };
    static SCROLLED_DOWN: KdeCallbackState<OnScrolledDown> = const { KdeCallbackState::new() };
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

unsafe extern "C" fn current_changed(model: *mut sys::QItemSelectionModel, _current: *mut sys::QModelIndex, _previous: *mut sys::QModelIndex) {
    callback::enter("the slot of QItemSelectionModel::currentChanged", |ui| {
        if let Some(changed) = callback::state_of::<sys::QItemSelectionModel, _>(&CURRENT_CHANGED, model) {
            (changed.0)(ui);
        }
    });
}

unsafe extern "C" fn value_changed(bar: *mut sys::QAbstractSlider, _value: c_int) {
    callback::enter("the slot of QAbstractSlider::valueChanged", |ui| {
        if let Some(scrolled) = callback::state_of::<sys::QAbstractSlider, _>(&SCROLLED_DOWN, bar) {
            (scrolled.0)(ui);
        }
    });
}

unsafe extern "C" fn row_expanded(view: *mut sys::QTreeView, index: *mut sys::QModelIndex) {
    // SAFETY: Qt lends a live index for the call.
    callback::enter("the slot of QTreeView::expanded", |ui| unsafe { expansion_changed(ui, view, index, true) });
}

unsafe extern "C" fn row_collapsed(view: *mut sys::QTreeView, index: *mut sys::QModelIndex) {
    // SAFETY: Qt lends a live index for the call.
    callback::enter("the slot of QTreeView::collapsed", |ui| unsafe { expansion_changed(ui, view, index, false) });
}

/// # Safety
///
/// `index` points to an index that is alive during the call.
unsafe fn expansion_changed(ui: KdeUiThread, view: *mut sys::QTreeView, index: *const sys::QModelIndex, expanded: bool) {
    // SAFETY: the caller's promise.
    let row = unsafe { item_model::row_of(index) };
    if let Some(registered) = callback::state_of::<sys::QTreeView, _>(&EXPANSION_CHANGED, view).filter(|_| row != KdeRowId::ROOT) {
        (registered.0)(ui, row, expanded);
    }
}

unsafe extern "C" fn row_activated(view: *mut sys::QAbstractItemView, index: *mut sys::QModelIndex) {
    callback::enter("the slot of QAbstractItemView::activated", |ui| {
        // SAFETY: Qt lends a live index for the call.
        unsafe { opened(ui, KdeRowGesture::AsTheUserHasSet, view, index) };
    });
}

unsafe extern "C" fn row_double_clicked(view: *mut sys::QAbstractItemView, index: *mut sys::QModelIndex) {
    callback::enter("the slot of QAbstractItemView::doubleClicked", |ui| {
        // SAFETY: Qt lends a live index for the call.
        unsafe { opened(ui, KdeRowGesture::DoubleClick, view, index) };
    });
}

/// # Safety
///
/// `index` points to an index that is alive during the call.
unsafe fn opened(ui: KdeUiThread, gesture: KdeRowGesture, view: *mut sys::QAbstractItemView, index: *const sys::QModelIndex) {
    // The address a QTreeView is registered under is its QAbstractItemView's too (upcasts.rs).
    let registered = callback::state_of::<sys::QTreeView, _>(&ROW_ACTIVATED, view.cast()).filter(|registered| registered.gesture == gesture);
    // SAFETY: the caller's promise.
    let row = unsafe { item_model::row_of(index) };
    if let Some(registered) = registered.filter(|_| row != KdeRowId::ROOT) {
        (registered.activated)(ui, row);
    }
}

unsafe extern "C" fn menu_requested(view: *mut sys::QWidget, place: *mut sys::QPoint) {
    callback::enter("the slot of QTreeView::customContextMenuRequested", |ui| {
        // Only `on_menu_asked` connects this, to tree views.
        let view: *mut sys::QTreeView = view.cast();
        let Some(asked) = callback::state_of::<sys::QTreeView, _>(&MENU_ASKED, view) else { return };
        // SAFETY: Qt passes the view that was asked, alive, and a point that outlives this call,
        // which for a scroll area is one of its viewport's.
        let on_screen = unsafe { KdeScreenPlace::of_viewport(view.cast(), place) };
        (asked.0)(ui, on_screen);
    });
}
