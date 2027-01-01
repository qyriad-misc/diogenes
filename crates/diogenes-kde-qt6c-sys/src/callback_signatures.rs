// Written by `cargo xtask kde-bindings --write` from the vendored units. Do not edit.
//
// The generated ABI takes every callback as `intptr_t` and casts it back. Each
// registration below is declared with the function type its C++ body really
// casts to, quoted above it (0004 D2.6). A registration that `wrappers.toml`
// does not list does not exist in Rust.

#![allow(unused_imports)] // which C types are used depends on the list

use std::ffi::{c_char, c_int};

use crate::bindings::*;

/// `void (*)(QObject*)`
pub type QObject_Connect_Destroyed_Callback = unsafe extern "C" fn(*mut QObject);
unsafe extern "C" {
    /// Casts its slot to `void (*)(QObject*)`.
    pub fn QObject_Connect_Destroyed(self_: *mut QObject, slot: QObject_Connect_Destroyed_Callback);
}

/// `bool (*)(QObject*, QEvent*)`
pub type QObject_Event_Callback = unsafe extern "C" fn(*mut QObject, *mut QEvent) -> bool;
unsafe extern "C" {
    /// Casts its slot to `bool (*)(QObject*, QEvent*)`.
    pub fn QObject_OnEvent(self_: *mut QObject, slot: QObject_Event_Callback);
}

/// `bool (*)(QObject*, QObject*, QEvent*)`
pub type QObject_EventFilter_Callback = unsafe extern "C" fn(*mut QObject, *mut QObject, *mut QEvent) -> bool;
unsafe extern "C" {
    /// Casts its slot to `bool (*)(QObject*, QObject*, QEvent*)`.
    pub fn QObject_OnEventFilter(self_: *mut QObject, slot: QObject_EventFilter_Callback);
}

/// `void (*)(QWidget*, QPoint*)`
#[cfg(feature = "gui")]
pub type QWidget_Connect_CustomContextMenuRequested_Callback = unsafe extern "C" fn(*mut QWidget, *mut QPoint);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QWidget*, QPoint*)`.
    pub fn QWidget_Connect_CustomContextMenuRequested(self_: *mut QWidget, slot: QWidget_Connect_CustomContextMenuRequested_Callback);
}

/// `bool (*)(KXmlGuiWindow*)`
#[cfg(feature = "gui")]
pub type KXmlGuiWindow_QueryClose_Callback = unsafe extern "C" fn(*mut KXmlGuiWindow) -> bool;
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `bool (*)(KXmlGuiWindow*)`.
    pub fn KXmlGuiWindow_OnQueryClose(self_: *mut KXmlGuiWindow, slot: KXmlGuiWindow_QueryClose_Callback);
}

/// `void (*)(QAction*)`
#[cfg(feature = "gui")]
pub type QAction_Connect_Triggered_Callback = unsafe extern "C" fn(*mut QAction);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QAction*)`.
    pub fn QAction_Connect_Triggered(self_: *mut QAction, slot: QAction_Connect_Triggered_Callback);
}

/// `QModelIndex* (*)(const QAbstractItemModel*, int, int, QModelIndex*)`
pub type QAbstractItemModel_Index_Callback = unsafe extern "C" fn(*const QAbstractItemModel, c_int, c_int, *mut QModelIndex) -> *mut QModelIndex;
unsafe extern "C" {
    /// Casts its slot to `QModelIndex* (*)(const QAbstractItemModel*, int, int, QModelIndex*)`.
    pub fn QAbstractItemModel_OnIndex(self_: *mut QAbstractItemModel, slot: QAbstractItemModel_Index_Callback);
}

/// `QModelIndex* (*)(const QAbstractItemModel*, QModelIndex*)`
pub type QAbstractItemModel_Parent_Callback = unsafe extern "C" fn(*const QAbstractItemModel, *mut QModelIndex) -> *mut QModelIndex;
unsafe extern "C" {
    /// Casts its slot to `QModelIndex* (*)(const QAbstractItemModel*, QModelIndex*)`.
    pub fn QAbstractItemModel_OnParent(self_: *mut QAbstractItemModel, slot: QAbstractItemModel_Parent_Callback);
}

/// `int (*)(const QAbstractItemModel*, QModelIndex*)`
pub type QAbstractItemModel_RowCount_Callback = unsafe extern "C" fn(*const QAbstractItemModel, *mut QModelIndex) -> c_int;
unsafe extern "C" {
    /// Casts its slot to `int (*)(const QAbstractItemModel*, QModelIndex*)`.
    pub fn QAbstractItemModel_OnRowCount(self_: *mut QAbstractItemModel, slot: QAbstractItemModel_RowCount_Callback);
}

/// `int (*)(const QAbstractItemModel*, QModelIndex*)`
pub type QAbstractItemModel_ColumnCount_Callback = unsafe extern "C" fn(*const QAbstractItemModel, *mut QModelIndex) -> c_int;
unsafe extern "C" {
    /// Casts its slot to `int (*)(const QAbstractItemModel*, QModelIndex*)`.
    pub fn QAbstractItemModel_OnColumnCount(self_: *mut QAbstractItemModel, slot: QAbstractItemModel_ColumnCount_Callback);
}

/// `QVariant* (*)(const QAbstractItemModel*, QModelIndex*, int)`
pub type QAbstractItemModel_Data_Callback = unsafe extern "C" fn(*const QAbstractItemModel, *mut QModelIndex, c_int) -> *mut QVariant;
unsafe extern "C" {
    /// Casts its slot to `QVariant* (*)(const QAbstractItemModel*, QModelIndex*, int)`.
    pub fn QAbstractItemModel_OnData(self_: *mut QAbstractItemModel, slot: QAbstractItemModel_Data_Callback);
}

/// `QVariant* (*)(const QAbstractItemModel*, int, int, int)`
pub type QAbstractItemModel_HeaderData_Callback = unsafe extern "C" fn(*const QAbstractItemModel, c_int, c_int, c_int) -> *mut QVariant;
unsafe extern "C" {
    /// Casts its slot to `QVariant* (*)(const QAbstractItemModel*, int, int, int)`.
    pub fn QAbstractItemModel_OnHeaderData(self_: *mut QAbstractItemModel, slot: QAbstractItemModel_HeaderData_Callback);
}

/// `void (*)(QItemSelectionModel*, QItemSelection*, QItemSelection*)`
pub type QItemSelectionModel_Connect_SelectionChanged_Callback = unsafe extern "C" fn(*mut QItemSelectionModel, *mut QItemSelection, *mut QItemSelection);
unsafe extern "C" {
    /// Casts its slot to `void (*)(QItemSelectionModel*, QItemSelection*, QItemSelection*)`.
    pub fn QItemSelectionModel_Connect_SelectionChanged(self_: *mut QItemSelectionModel, slot: QItemSelectionModel_Connect_SelectionChanged_Callback);
}

/// `void (*)(QItemSelectionModel*, QModelIndex*, QModelIndex*)`
pub type QItemSelectionModel_Connect_CurrentChanged_Callback = unsafe extern "C" fn(*mut QItemSelectionModel, *mut QModelIndex, *mut QModelIndex);
unsafe extern "C" {
    /// Casts its slot to `void (*)(QItemSelectionModel*, QModelIndex*, QModelIndex*)`.
    pub fn QItemSelectionModel_Connect_CurrentChanged(self_: *mut QItemSelectionModel, slot: QItemSelectionModel_Connect_CurrentChanged_Callback);
}

/// `void (*)(QAbstractItemView*, QModelIndex*)`
#[cfg(feature = "gui")]
pub type QAbstractItemView_Connect_Activated_Callback = unsafe extern "C" fn(*mut QAbstractItemView, *mut QModelIndex);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QAbstractItemView*, QModelIndex*)`.
    pub fn QAbstractItemView_Connect_Activated(self_: *mut QAbstractItemView, slot: QAbstractItemView_Connect_Activated_Callback);
}

/// `void (*)(QAbstractItemView*, QModelIndex*)`
#[cfg(feature = "gui")]
pub type QAbstractItemView_Connect_DoubleClicked_Callback = unsafe extern "C" fn(*mut QAbstractItemView, *mut QModelIndex);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QAbstractItemView*, QModelIndex*)`.
    pub fn QAbstractItemView_Connect_DoubleClicked(self_: *mut QAbstractItemView, slot: QAbstractItemView_Connect_DoubleClicked_Callback);
}

/// `void (*)(QTreeView*, QResizeEvent*)`
#[cfg(feature = "gui")]
pub type QTreeView_ResizeEvent_Callback = unsafe extern "C" fn(*mut QTreeView, *mut QResizeEvent);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTreeView*, QResizeEvent*)`.
    pub fn QTreeView_OnResizeEvent(self_: *mut QTreeView, slot: QTreeView_ResizeEvent_Callback);
}

/// `void (*)(QTreeView*, QEvent*)`
#[cfg(feature = "gui")]
pub type QTreeView_ChangeEvent_Callback = unsafe extern "C" fn(*mut QTreeView, *mut QEvent);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTreeView*, QEvent*)`.
    pub fn QTreeView_OnChangeEvent(self_: *mut QTreeView, slot: QTreeView_ChangeEvent_Callback);
}

/// `QModelIndex* (*)(QTreeView*, int, int)`
#[cfg(feature = "gui")]
pub type QTreeView_MoveCursor_Callback = unsafe extern "C" fn(*mut QTreeView, c_int, c_int) -> *mut QModelIndex;
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `QModelIndex* (*)(QTreeView*, int, int)`.
    pub fn QTreeView_OnMoveCursor(self_: *mut QTreeView, slot: QTreeView_MoveCursor_Callback);
}

/// `void (*)(QTreeView*, QKeyEvent*)`
#[cfg(feature = "gui")]
pub type QTreeView_KeyPressEvent_Callback = unsafe extern "C" fn(*mut QTreeView, *mut QKeyEvent);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTreeView*, QKeyEvent*)`.
    pub fn QTreeView_OnKeyPressEvent(self_: *mut QTreeView, slot: QTreeView_KeyPressEvent_Callback);
}

/// `void (*)(QTreeView*, QModelIndex*)`
#[cfg(feature = "gui")]
pub type QTreeView_Connect_Expanded_Callback = unsafe extern "C" fn(*mut QTreeView, *mut QModelIndex);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTreeView*, QModelIndex*)`.
    pub fn QTreeView_Connect_Expanded(self_: *mut QTreeView, slot: QTreeView_Connect_Expanded_Callback);
}

/// `void (*)(QTreeView*, QModelIndex*)`
#[cfg(feature = "gui")]
pub type QTreeView_Connect_Collapsed_Callback = unsafe extern "C" fn(*mut QTreeView, *mut QModelIndex);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTreeView*, QModelIndex*)`.
    pub fn QTreeView_Connect_Collapsed(self_: *mut QTreeView, slot: QTreeView_Connect_Collapsed_Callback);
}

/// `void (*)(QHeaderView*, int, int)`
#[cfg(feature = "gui")]
pub type QHeaderView_Connect_SortIndicatorChanged_Callback = unsafe extern "C" fn(*mut QHeaderView, c_int, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QHeaderView*, int, int)`.
    pub fn QHeaderView_Connect_SortIndicatorChanged(self_: *mut QHeaderView, slot: QHeaderView_Connect_SortIndicatorChanged_Callback);
}

/// `void (*)(QHeaderView*, int, int, int)`
#[cfg(feature = "gui")]
pub type QHeaderView_Connect_SectionResized_Callback = unsafe extern "C" fn(*mut QHeaderView, c_int, c_int, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QHeaderView*, int, int, int)`.
    pub fn QHeaderView_Connect_SectionResized(self_: *mut QHeaderView, slot: QHeaderView_Connect_SectionResized_Callback);
}

/// `void (*)(QHeaderView*, int, int, int)`
#[cfg(feature = "gui")]
pub type QHeaderView_Connect_SectionMoved_Callback = unsafe extern "C" fn(*mut QHeaderView, c_int, c_int, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QHeaderView*, int, int, int)`.
    pub fn QHeaderView_Connect_SectionMoved(self_: *mut QHeaderView, slot: QHeaderView_Connect_SectionMoved_Callback);
}

/// `void (*)(QHeaderView*, int)`
#[cfg(feature = "gui")]
pub type QHeaderView_Connect_SectionHandleDoubleClicked_Callback = unsafe extern "C" fn(*mut QHeaderView, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QHeaderView*, int)`.
    pub fn QHeaderView_Connect_SectionHandleDoubleClicked(self_: *mut QHeaderView, slot: QHeaderView_Connect_SectionHandleDoubleClicked_Callback);
}

/// `void (*)(KHamburgerMenu*)`
#[cfg(feature = "gui")]
pub type KHamburgerMenu_Connect_AboutToShowMenu_Callback = unsafe extern "C" fn(*mut KHamburgerMenu);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(KHamburgerMenu*)`.
    pub fn KHamburgerMenu_Connect_AboutToShowMenu(self_: *mut KHamburgerMenu, slot: KHamburgerMenu_Connect_AboutToShowMenu_Callback);
}

/// `void (*)(KMessageWidget*)`
#[cfg(feature = "gui")]
pub type KMessageWidget_Connect_HideAnimationFinished_Callback = unsafe extern "C" fn(*mut KMessageWidget);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(KMessageWidget*)`.
    pub fn KMessageWidget_Connect_HideAnimationFinished(self_: *mut KMessageWidget, slot: KMessageWidget_Connect_HideAnimationFinished_Callback);
}

/// `void (*)(QDialog*, int)`
#[cfg(feature = "gui")]
pub type QDialog_Connect_Finished_Callback = unsafe extern "C" fn(*mut QDialog, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QDialog*, int)`.
    pub fn QDialog_Connect_Finished(self_: *mut QDialog, slot: QDialog_Connect_Finished_Callback);
}

/// `void (*)(QTabWidget*, int)`
#[cfg(feature = "gui")]
pub type QTabWidget_Connect_CurrentChanged_Callback = unsafe extern "C" fn(*mut QTabWidget, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTabWidget*, int)`.
    pub fn QTabWidget_Connect_CurrentChanged(self_: *mut QTabWidget, slot: QTabWidget_Connect_CurrentChanged_Callback);
}

/// `void (*)(QTabWidget*, int)`
#[cfg(feature = "gui")]
pub type QTabWidget_Connect_TabCloseRequested_Callback = unsafe extern "C" fn(*mut QTabWidget, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTabWidget*, int)`.
    pub fn QTabWidget_Connect_TabCloseRequested(self_: *mut QTabWidget, slot: QTabWidget_Connect_TabCloseRequested_Callback);
}

/// `void (*)(QDialogButtonBox*)`
#[cfg(feature = "gui")]
pub type QDialogButtonBox_Connect_Rejected_Callback = unsafe extern "C" fn(*mut QDialogButtonBox);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QDialogButtonBox*)`.
    pub fn QDialogButtonBox_Connect_Rejected(self_: *mut QDialogButtonBox, slot: QDialogButtonBox_Connect_Rejected_Callback);
}

/// `bool (*)(KJob*)`
pub type KJob_DoKill_Callback = unsafe extern "C" fn(*mut KJob) -> bool;
unsafe extern "C" {
    /// Casts its slot to `bool (*)(KJob*)`.
    pub fn KJob_OnDoKill(self_: *mut KJob, slot: KJob_DoKill_Callback);
}

/// `bool (*)(KJob*)`
pub type KJob_DoSuspend_Callback = unsafe extern "C" fn(*mut KJob) -> bool;
unsafe extern "C" {
    /// Casts its slot to `bool (*)(KJob*)`.
    pub fn KJob_OnDoSuspend(self_: *mut KJob, slot: KJob_DoSuspend_Callback);
}

/// `bool (*)(KJob*)`
pub type KJob_DoResume_Callback = unsafe extern "C" fn(*mut KJob) -> bool;
unsafe extern "C" {
    /// Casts its slot to `bool (*)(KJob*)`.
    pub fn KJob_OnDoResume(self_: *mut KJob, slot: KJob_DoResume_Callback);
}

/// `void (*)(KJob*, KJob*)`
pub type KJob_Connect_Result_Callback = unsafe extern "C" fn(*mut KJob, *mut KJob);
unsafe extern "C" {
    /// Casts its slot to `void (*)(KJob*, KJob*)`.
    pub fn KJob_Connect_Result(self_: *mut KJob, slot: KJob_Connect_Result_Callback);
}

/// `void (*)(QTimer*)`
pub type QTimer_Connect_Timeout_Callback = unsafe extern "C" fn(*mut QTimer);
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTimer*)`.
    pub fn QTimer_Connect_Timeout(self_: *mut QTimer, slot: QTimer_Connect_Timeout_Callback);
}

/// `void (*)(QLineEdit*, const char*)`
#[cfg(feature = "gui")]
pub type QLineEdit_Connect_TextChanged_Callback = unsafe extern "C" fn(*mut QLineEdit, *const c_char);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QLineEdit*, const char*)`.
    pub fn QLineEdit_Connect_TextChanged(self_: *mut QLineEdit, slot: QLineEdit_Connect_TextChanged_Callback);
}

/// `void (*)(QLineEdit*)`
#[cfg(feature = "gui")]
pub type QLineEdit_Connect_ReturnPressed_Callback = unsafe extern "C" fn(*mut QLineEdit);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QLineEdit*)`.
    pub fn QLineEdit_Connect_ReturnPressed(self_: *mut QLineEdit, slot: QLineEdit_Connect_ReturnPressed_Callback);
}

/// `void (*)(QAbstractSlider*, int, int)`
#[cfg(feature = "gui")]
pub type QAbstractSlider_Connect_RangeChanged_Callback = unsafe extern "C" fn(*mut QAbstractSlider, c_int, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QAbstractSlider*, int, int)`.
    pub fn QAbstractSlider_Connect_RangeChanged(self_: *mut QAbstractSlider, slot: QAbstractSlider_Connect_RangeChanged_Callback);
}

/// `void (*)(QAbstractSlider*, int)`
#[cfg(feature = "gui")]
pub type QAbstractSlider_Connect_ValueChanged_Callback = unsafe extern "C" fn(*mut QAbstractSlider, c_int);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QAbstractSlider*, int)`.
    pub fn QAbstractSlider_Connect_ValueChanged(self_: *mut QAbstractSlider, slot: QAbstractSlider_Connect_ValueChanged_Callback);
}

/// `void (*)(KConfigDialog*, const char*)`
#[cfg(feature = "gui")]
pub type KConfigDialog_Connect_SettingsChanged_Callback = unsafe extern "C" fn(*mut KConfigDialog, *const c_char);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(KConfigDialog*, const char*)`.
    pub fn KConfigDialog_Connect_SettingsChanged(self_: *mut KConfigDialog, slot: KConfigDialog_Connect_SettingsChanged_Callback);
}

/// `void (*)(QDockWidget*, bool)`
#[cfg(feature = "gui")]
pub type QDockWidget_Connect_VisibilityChanged_Callback = unsafe extern "C" fn(*mut QDockWidget, bool);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QDockWidget*, bool)`.
    pub fn QDockWidget_Connect_VisibilityChanged(self_: *mut QDockWidget, slot: QDockWidget_Connect_VisibilityChanged_Callback);
}

/// `void (*)(QDockWidget*, QEvent*)`
#[cfg(feature = "gui")]
pub type QDockWidget_ChangeEvent_Callback = unsafe extern "C" fn(*mut QDockWidget, *mut QEvent);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QDockWidget*, QEvent*)`.
    pub fn QDockWidget_OnChangeEvent(self_: *mut QDockWidget, slot: QDockWidget_ChangeEvent_Callback);
}

/// `QMimeData* (*)(const QTextEdit*)`
#[cfg(feature = "gui")]
pub type QTextEdit_CreateMimeDataFromSelection_Callback = unsafe extern "C" fn(*const QTextEdit) -> *mut QMimeData;
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `QMimeData* (*)(const QTextEdit*)`.
    pub fn QTextEdit_OnCreateMimeDataFromSelection(self_: *mut QTextEdit, slot: QTextEdit_CreateMimeDataFromSelection_Callback);
}

/// `void (*)(QTextEdit*, QWheelEvent*)`
#[cfg(feature = "gui")]
pub type QTextEdit_WheelEvent_Callback = unsafe extern "C" fn(*mut QTextEdit, *mut QWheelEvent);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QTextEdit*, QWheelEvent*)`.
    pub fn QTextEdit_OnWheelEvent(self_: *mut QTextEdit, slot: QTextEdit_WheelEvent_Callback);
}

/// `void (*)(QAbstractTextDocumentLayout*, QSizeF*)`
#[cfg(feature = "gui")]
pub type QAbstractTextDocumentLayout_Connect_DocumentSizeChanged_Callback = unsafe extern "C" fn(*mut QAbstractTextDocumentLayout, *mut QSizeF);
#[cfg(feature = "gui")]
unsafe extern "C" {
    /// Casts its slot to `void (*)(QAbstractTextDocumentLayout*, QSizeF*)`.
    pub fn QAbstractTextDocumentLayout_Connect_DocumentSizeChanged(self_: *mut QAbstractTextDocumentLayout, slot: QAbstractTextDocumentLayout_Connect_DocumentSizeChanged_Callback);
}
