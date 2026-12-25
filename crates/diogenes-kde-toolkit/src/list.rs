//! Lists the ABI returns: a malloc'd array of pointers, in two kinds that
//! differ in who owns what is pointed to.

use std::marker::PhantomData;
use std::ptr::NonNull;

use diogenes_kde_qt6c_sys::{libqt_free, libqt_list};

use crate::class::{KdeQtClass, KdeQtDeletable};

/// A returned list of objects that stay Qt's (`QList<QAction*>`). The array
/// is ours to free.
#[derive(Debug)]
pub struct KdeReturnedList<T: KdeQtClass> {
    list: libqt_list,
    elements: PhantomData<*mut T::Raw>,
}

impl<T: KdeQtClass> KdeReturnedList<T> {
    /// # Safety
    ///
    /// `list` was just returned by a function of the ABI whose C comment says
    /// `of T*`, and has not been freed.
    pub(crate) unsafe fn from_raw(list: libqt_list) -> Self {
        KdeReturnedList { list, elements: PhantomData }
    }

    /// The array itself, for a function that takes such a list back.
    pub(crate) fn as_raw(&self) -> libqt_list {
        self.list
    }

    /// The elements. Whether one is alive is the caller's to know.
    pub(crate) fn pointers(&self) -> &[*mut T::Raw] {
        if self.list.len == 0 {
            return &[];
        }
        // SAFETY: `from_raw`: the array holds `len` pointers to `T`, and
        // lives as long as `self`. The empty case, where `malloc(0)` may have
        // returned null, returned above. Every member of the union is a pointer.
        unsafe { std::slice::from_raw_parts(self.list.data.ptr.cast(), self.list.len) }
    }
}

impl<T: KdeQtClass> Drop for KdeReturnedList<T> {
    fn drop(&mut self) {
        // SAFETY: `from_raw`: allocated with `malloc` and ours; `free` accepts null.
        unsafe { libqt_free(self.list.data.ptr) };
    }
}

/// A returned list of values (`QList<QModelIndex>`), each a copy on the heap.
/// The array and every element are ours to free.
#[derive(Debug)]
pub struct KdeReturnedValues<T: KdeQtDeletable>(KdeReturnedList<T>);

impl<T: KdeQtDeletable> KdeReturnedValues<T> {
    /// # Safety
    ///
    /// As for [`KdeReturnedList::from_raw`], and each element was made with
    /// `new` for the caller to delete.
    pub(crate) unsafe fn from_raw(list: libqt_list) -> Self {
        // SAFETY: the caller's promise.
        KdeReturnedValues(unsafe { KdeReturnedList::from_raw(list) })
    }

    pub(crate) fn as_raw(&self) -> libqt_list {
        self.0.as_raw()
    }

    pub(crate) fn pointers(&self) -> &[*mut T::Raw] {
        self.0.pointers()
    }
}

impl<T: KdeQtDeletable> Drop for KdeReturnedValues<T> {
    fn drop(&mut self) {
        for element in self.0.pointers().iter().copied().filter_map(NonNull::new) {
            // SAFETY: `from_raw`: ours, made with `new`, deleted only here.
            unsafe { T::DELETE(element.as_ptr()) };
        }
        // The array goes with the inner list, after this.
    }
}
