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
