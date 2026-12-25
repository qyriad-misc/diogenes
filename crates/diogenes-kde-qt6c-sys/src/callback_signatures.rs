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
