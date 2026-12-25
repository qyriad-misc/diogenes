//! Strings across the ABI: UTF-8 with a length, both ways (0004 D3.7).

use std::borrow::Cow;

use diogenes_kde_qt6c_sys::{libqt_free, libqt_string};

/// A string argument. The ABI copies it before the call returns, so it is
/// only ever made in the argument list of the call that uses it.
pub(crate) fn lent(text: &str) -> libqt_string {
    libqt_string { len: text.len(), data: text.as_ptr().cast() }
}

/// Reads a string that belongs to C++ and is valid now.
///
/// `QString::toUtf8` always yields valid UTF-8 (a lone surrogate becomes a
/// replacement), but a `QByteArray` crosses the same way and need not.
///
/// # Safety
///
/// `text.data` points to `text.len` bytes that nothing changes for `'a`, or
/// `text.len` is 0.
pub(crate) unsafe fn read<'a>(text: libqt_string) -> Cow<'a, str> {
    if text.len == 0 {
        return Cow::Borrowed("");
    }
    // SAFETY: the caller's promise; the empty case, where the pointer may be
    // null, returned above.
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(text.data.cast(), text.len) })
}

/// A string the ABI returned: malloc'd, ours to free.
#[derive(Debug)]
pub struct KdeReturnedString(libqt_string);

impl KdeReturnedString {
    /// # Safety
    ///
    /// `text` was just returned by a function of the ABI that returns
    /// `libqt_string` by value, and has not been freed.
    pub(crate) unsafe fn from_raw(text: libqt_string) -> Self {
        KdeReturnedString(text)
    }

    pub fn as_str(&self) -> Cow<'_, str> {
        // SAFETY: the buffer is ours, holds `len` bytes, and lives as long as `self`.
        unsafe { read(self.0) }
    }
}

impl Drop for KdeReturnedString {
    fn drop(&mut self) {
        // SAFETY: allocated by the ABI with `malloc` and owned by us; `free`
        // accepts null.
        unsafe { libqt_free(self.0.data.cast_mut().cast()) };
    }
}
