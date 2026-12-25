//! The columns of a `QTreeView`, which are its `QHeaderView`'s: how wide they
//! are, and the click that asks for another order.

use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtParented};
use crate::thread::KdeUiThread;

/// `Qt::SortOrder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSortOrder {
    Ascending,
    Descending,
}

impl KdeSortOrder {
    const fn for_abi(self) -> c_int {
        match self {
            Self::Ascending => sys::QT_SORTORDER_ASCENDINGORDER as c_int,
            Self::Descending => sys::QT_SORTORDER_DESCENDINGORDER as c_int,
        }
    }

    fn from_abi(order: c_int) -> Self {
        if order == Self::Descending.for_abi() { Self::Descending } else { Self::Ascending }
    }
}

/// `QTreeView`'s methods about its columns, and its header's.
pub trait KdeTreeViewColumnMethods: KdeQtHandle<Class = sys::QTreeView> {
    /// Clicks on the header move its arrow and run `asked`; nothing is sorted.
    ///
    /// `header()->setSectionsClickable(true)`, `setSortIndicatorShown(true)` and
    /// `sortIndicatorChanged`. Not `QTreeView::setSortingEnabled`, which calls
    /// `QAbstractItemModel::sort` as well, at once and at every click: here an
    /// order is asked for, and comes as a change of the model.
    ///
    /// `asked` runs for every change of the arrow, also one by
    /// [`set_sort_indicator`](Self::set_sort_indicator).
    fn on_sort_asked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, usize, KdeSortOrder) + 'static) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&SORT_ASKED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnSortAsked(Box::new(asked)))?;
        // SAFETY: alive, on its thread; the slot captures nothing.
        unsafe {
            sys::QHeaderView_SetSectionsClickable(raw, true);
            sys::QHeaderView_SetSortIndicatorShown(raw, true);
            if !already_connected {
                sys::QHeaderView_Connect_SortIndicatorChanged(raw, sort_indicator_changed);
            }
        }
        Ok(())
    }

    /// `header()->setSortIndicator(column, order)`: puts the arrow there. Says
    /// `sortIndicatorChanged` if it was elsewhere.
    fn set_sort_indicator(&self, ui: KdeUiThread, column: usize, order: KdeSortOrder) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QHeaderView_SetSortIndicator(header(ui, self)?.raw(ui)?.as_ptr(), to_section(column), order.for_abi()) };
        Ok(())
    }

    /// Where the arrow is. `None`: on no column.
    fn sort_indicator(&self, ui: KdeUiThread) -> Result<Option<(usize, KdeSortOrder)>, KdeQtObjectGone> {
        let header = header(ui, self)?.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread.
        let (section, order) = unsafe { (sys::QHeaderView_SortIndicatorSection(header), sys::QHeaderView_SortIndicatorOrder(header)) };
        Ok(usize::try_from(section).ok().map(|column| (column, KdeSortOrder::from_abi(order))))
    }

    /// `columnWidth(int)`
    fn column_width(&self, ui: KdeUiThread, column: usize) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::QTreeView_ColumnWidth(self.raw(ui)?.as_ptr(), to_section(column)) })
    }

    /// `setColumnHidden(int, bool)`
    fn set_column_hidden(&self, ui: KdeUiThread, column: usize, hidden: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a column that does not exist is ignored.
        unsafe { sys::QTreeView_SetColumnHidden(self.raw(ui)?.as_ptr(), to_section(column), hidden) };
        Ok(())
    }

    /// `isColumnHidden(int)`
    fn is_column_hidden(&self, ui: KdeUiThread, column: usize) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::QTreeView_IsColumnHidden(self.raw(ui)?.as_ptr(), to_section(column)) })
    }

    /// `header()->setStretchLastSection(bool)`. A tree view begins with it on,
    /// and the last column then takes what is left whatever width it is given.
    fn set_last_column_stretches(&self, ui: KdeUiThread, stretches: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QHeaderView_SetStretchLastSection(header(ui, self)?.raw(ui)?.as_ptr(), stretches) };
        Ok(())
    }

    /// `header()->sectionResized(logicalIndex, oldSize, newSize)`: runs `resized`
    /// with the column and its new width, whoever changed it.
    fn on_column_resized(&self, ui: KdeUiThread, resized: impl Fn(KdeUiThread, usize, i32) + 'static) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&COLUMN_RESIZED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnColumnResized(Box::new(resized)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QHeaderView_Connect_SectionResized(raw, section_resized) };
        }
        Ok(())
    }

    /// `viewport()->width()`: what the columns share, without scroll bars.
    fn viewport_width(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QTreeView starts with its
        // QAbstractScrollArea (upcasts.rs), which always has a viewport.
        Ok(unsafe { sys::QWidget_Width(sys::QAbstractScrollArea_Viewport(self.raw(ui)?.as_ptr().cast())) })
    }

    /// Runs `resized` after the viewport has another size: the window's, or a
    /// scroll bar came or went. An override of `resizeEvent`, which
    /// `QAbstractScrollArea` passes its viewport's resizing to.
    fn on_viewport_resized(&self, ui: KdeUiThread, resized: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        callback::table(&VIEWPORT_RESIZED).insert(ui, self, OnViewportResized(Box::new(resized)))?;
        // SAFETY: alive, on its thread, and made by `QTreeView_New2`, the only
        // constructor this crate uses, which makes the overridable subclass.
        unsafe { sys::QTreeView_OnResizeEvent(raw, tree_view_resized) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QTreeView>> KdeTreeViewColumnMethods for H {}

/// `header()`
fn header<H>(ui: KdeUiThread, view: &H) -> Result<KdeQtParented<sys::QHeaderView>, KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::QTreeView> + ?Sized,
{
    // SAFETY: alive, on its thread. A tree view always has a header, whose
    // parent it is.
    Ok(unsafe { KdeQtParented::from_raw(ui, sys::QTreeView_Header(view.raw(ui)?.as_ptr())) })
}

fn to_section(column: usize) -> c_int {
    c_int::try_from(column).unwrap_or(c_int::MAX)
}

struct OnSortAsked(Box<dyn Fn(KdeUiThread, usize, KdeSortOrder)>);
struct OnColumnResized(Box<dyn Fn(KdeUiThread, usize, i32)>);
struct OnViewportResized(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnSortAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnSortAsked(…)")
    }
}

impl fmt::Debug for OnColumnResized {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnColumnResized(…)")
    }
}

impl fmt::Debug for OnViewportResized {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnViewportResized(…)")
    }
}

thread_local! {
    static SORT_ASKED: KdeCallbackState<OnSortAsked> = const { KdeCallbackState::new() };
    static COLUMN_RESIZED: KdeCallbackState<OnColumnResized> = const { KdeCallbackState::new() };
    static VIEWPORT_RESIZED: KdeCallbackState<OnViewportResized> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn sort_indicator_changed(header: *mut sys::QHeaderView, section: c_int, order: c_int) {
    callback::enter("the slot of QHeaderView::sortIndicatorChanged", |ui| {
        // -1: the arrow was taken away.
        if let (Ok(column), Some(asked)) = (usize::try_from(section), callback::state_of::<sys::QHeaderView, _>(&SORT_ASKED, header)) {
            (asked.0)(ui, column, KdeSortOrder::from_abi(order));
        }
    });
}

unsafe extern "C" fn section_resized(header: *mut sys::QHeaderView, section: c_int, _old: c_int, new: c_int) {
    callback::enter("the slot of QHeaderView::sectionResized", |ui| {
        if let (Ok(column), Some(resized)) = (usize::try_from(section), callback::state_of::<sys::QHeaderView, _>(&COLUMN_RESIZED, header)) {
            (resized.0)(ui, column, new);
        }
    });
}

unsafe extern "C" fn tree_view_resized(view: *mut sys::QTreeView, event: *mut sys::QResizeEvent) {
    callback::enter("QTreeView::resizeEvent", |ui| {
        // SAFETY: Qt passes the view and a live event; this is what `resizeEvent`
        // does when not overridden.
        unsafe { sys::QTreeView_SuperResizeEvent(view, event) };
        if let Some(resized) = callback::state_of::<sys::QTreeView, _>(&VIEWPORT_RESIZED, view) {
            (resized.0)(ui);
        }
    });
}
