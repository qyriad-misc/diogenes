//! The raw KDE binding: the vendored, generated C ABI over Qt 6 and KDE
//! Frameworks 6 (libqt6c units, unedited and hash-checked), the small
//! hand-written C++ supplement with its line budget, and the raw Rust
//! declarations for both (0004 D2, D4).
//!
//! Nothing here is safe to call, and nothing here says why a call would be:
//! `diogenes-kde-toolkit` is the crate that does. The names are the generated
//! ABI's own. An overload suffix (`_New2`, `SetupGUI22`) is a position in
//! upstream's list and may move when the pin does.
//!
//! With the feature `core`, only what links no GUI library exists, which is
//! what lets the job worker use KIO (0004 D2.8). With `gui`, everything. With
//! neither, nothing, and no SDK is needed.
//!
//! The layer `ui-toolkit` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
#![cfg(feature = "core")]
// The names are C++'s, on purpose: they are what Qt's documentation is searched by.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{c_char, c_void};

#[rustfmt::skip]
mod bindings;
#[rustfmt::skip]
mod callback_signatures;
#[cfg(feature = "gui")]
#[rustfmt::skip]
mod supplement;

pub use bindings::*;
pub use callback_signatures::*;
#[cfg(feature = "gui")]
pub use supplement::*;

unsafe extern "C" {
    /// The version of Qt that is running, as a static NUL-terminated string.
    /// Qt declares it `extern "C"` itself (`qtversion.h`), so it needs no
    /// wrapper; it may be called before anything else of Qt.
    pub safe fn qVersion() -> *const c_char;

    /// Exported by QtCore, once per minor version, so that a binary records
    /// the oldest Qt it may run on. C++ code refers to it from every object;
    /// see `diogenes-kde-toolkit`, which must do so by hand (0009
    /// "Consequences", 0004). Its address is all that is ever used.
    pub safe static qt_version_tag: c_char;

    /// The allocator of every string and list the ABI returns.
    #[link_name = "free"]
    pub fn libqt_free(memory: *mut c_void);
}

/// The Qt whose headers the C++ was compiled with; `None` in a build with
/// `DIOGENES_KDE_DECLARATIONS_ONLY`, which has no C++.
pub const BUILT_AGAINST_QT: Option<&str> = option_env!("DIOGENES_KDE_BUILT_AGAINST_QT");

/// The KDE Frameworks whose headers the C++ was compiled with.
pub const BUILT_AGAINST_KF: Option<&str> = option_env!("DIOGENES_KDE_BUILT_AGAINST_KF");

/// Which member of the union is meant is known only to the function that
/// returned the list, so the pointer is shown and the elements are not.
impl std::fmt::Debug for libqt_list__bindgen_ty_1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // SAFETY: every member is a pointer, so reading any of them as `ptr`
        // reads initialised bytes that are valid as a pointer.
        let elements = unsafe { self.ptr };
        f.debug_tuple("libqt_list elements").field(&elements).finish()
    }
}

impl std::fmt::Debug for libqt_list {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("libqt_list").field("len", &self.len).field("elements", &self.data).finish()
    }
}
