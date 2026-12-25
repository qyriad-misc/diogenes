//! Who deletes a C++ object, as a type.

use std::fmt;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;
use std::rc::Rc;

use diogenes_kde_qt6c_sys as sys;

use crate::class::{KdeQtClass, KdeQtDeletable, KdeUpcastsTo};
use crate::lifetime::{self, Whereabouts};
use crate::thread::KdeUiThread;

/// Something that can say where its C++ object is, if it still is.
///
/// # Safety
///
/// `raw` returns a pointer to a live object of the class `Self::Class`, on
/// the UI thread, or an error. Every safe method in this crate relies on it.
pub unsafe trait KdeQtHandle {
    type Class: KdeQtClass;

    /// The object, alive at this moment. Any call into Qt may end that, so
    /// the pointer is for the very next call and is not kept.
    #[doc(hidden)]
    fn raw(&self, ui: KdeUiThread) -> Result<NonNull<<Self::Class as KdeQtClass>::Raw>, KdeQtObjectGone>;
}

/// A C++ object we own: a parentless QObject, or a value the ABI returned on
/// the heap. Dropping it deletes it.
///
/// Giving it to a function that adopts it consumes it and yields a
/// [`KdeQtParented`], so nothing can be deleted by both sides. It cannot
/// leave the UI thread, because it holds a `NonNull`.
#[derive(Debug)]
pub struct KdeQtOwned<T: KdeQtDeletable>(NonNull<T::Raw>);

impl<T: KdeQtDeletable> KdeQtOwned<T> {
    /// # Safety
    ///
    /// `raw` was just returned by a constructor of `T`, or by a function that
    /// returns a `T` on the heap for the caller to delete; nothing else owns
    /// it or will.
    pub(crate) unsafe fn from_raw(raw: *mut T::Raw) -> Self {
        // The generated constructors are `new T(…)`, which throws and does
        // not return null; C++ exceptions end the process at the boundary.
        KdeQtOwned(NonNull::new(raw).unwrap_or_else(|| panic!("the generated ABI returned no {}", T::CLASS_NAME)))
    }

    /// For values, which are not QObjects and have no thread. Valid while
    /// `self` lives and has not been given away.
    pub(crate) fn as_ptr(&self) -> *mut T::Raw {
        self.0.as_ptr()
    }

    /// For a function that deletes what it is given, or a callback whose
    /// caller deletes what it returns.
    #[must_use = "the object is leaked unless something takes the pointer"]
    pub(crate) fn give_up(self) -> *mut T::Raw {
        ManuallyDrop::new(self).0.as_ptr()
    }

    /// The object has just been given a parent by the call `adopt` makes.
    ///
    /// # Safety
    ///
    /// `adopt` makes something of Qt's the owner of the pointer it is given.
    pub(crate) unsafe fn adopted(self, ui: KdeUiThread, adopt: impl FnOnce(*mut T::Raw)) -> KdeQtParented<T>
    where
        T: KdeUpcastsTo<sys::QObject>,
    {
        let raw = self.give_up();
        // The handle first: adoption may already run callbacks, and one of
        // them could delete the object.
        // SAFETY: we owned it until the line above, so it is alive; its
        // deletion becomes Qt's affair with the next line.
        let handle = unsafe { KdeQtParented::from_raw(ui, raw) };
        adopt(raw);
        handle
    }
}

// SAFETY: we own the object, so it lives as long as `self`; a `KdeQtOwned`
// cannot leave the thread it was made on, which is the UI thread.
unsafe impl<T: KdeQtDeletable> KdeQtHandle for KdeQtOwned<T> {
    type Class = T;

    fn raw(&self, _ui: KdeUiThread) -> Result<NonNull<T::Raw>, KdeQtObjectGone> {
        Ok(self.0)
    }
}

impl<T: KdeQtDeletable> Drop for KdeQtOwned<T> {
    fn drop(&mut self) {
        // SAFETY: we own the object (`from_raw`), nothing adopted it (that
        // would have consumed `self` without dropping it), and this is its
        // thread, which a `KdeQtOwned` cannot leave.
        unsafe { T::DELETE(self.0.as_ptr()) };
    }
}

/// A QObject that Qt deletes: with its parent, or by its own rule, as a
/// `KMainWindow` does when it is closed (`Qt::WA_DeleteOnClose`).
///
/// The handle is cleared through `QObject::destroyed`. Clones refer to the
/// same object, and dropping the last deletes nothing.
#[derive(Debug)]
pub struct KdeQtParented<T: KdeQtClass> {
    /// As a pointer to its QObject, which a `T` starts with (`from_raw`).
    whereabouts: Whereabouts,
    class: PhantomData<*mut T::Raw>,
}

impl<T: KdeQtClass> Clone for KdeQtParented<T> {
    fn clone(&self) -> Self {
        KdeQtParented { whereabouts: Rc::clone(&self.whereabouts), class: PhantomData }
    }
}

impl<T: KdeUpcastsTo<sys::QObject>> KdeQtParented<T> {
    /// # Safety
    ///
    /// `raw` points to a live object of class `T`, on this thread, whose
    /// deletion is Qt's affair.
    pub(crate) unsafe fn from_raw(ui: KdeUiThread, raw: *mut T::Raw) -> Self {
        // SAFETY: the caller's promise; the cast is `KdeUpcastsTo`'s.
        let whereabouts = unsafe {
            assert_is_a::<T>(ui, raw);
            lifetime::whereabouts(ui, raw.cast())
        };
        KdeQtParented { whereabouts, class: PhantomData }
    }
}

impl<T: KdeQtClass> KdeQtParented<T> {
    /// [`KdeQtHandle::raw`] as a plain pointer.
    pub(crate) fn as_ptr_now(&self, ui: KdeUiThread) -> Result<*mut T::Raw, KdeQtObjectGone> {
        self.raw(ui).map(NonNull::as_ptr)
    }
}

// SAFETY: `whereabouts` is set to a live `T` on this thread (`from_raw`) and to
// null when that is destroyed.
unsafe impl<T: KdeQtClass> KdeQtHandle for KdeQtParented<T> {
    type Class = T;

    fn raw(&self, _ui: KdeUiThread) -> Result<NonNull<T::Raw>, KdeQtObjectGone> {
        NonNull::new(self.whereabouts.get().cast()).ok_or(KdeQtObjectGone { class: T::CLASS_NAME })
    }
}

/// The C++ object a handle referred to no longer exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeQtObjectGone {
    pub class: &'static str,
}

impl fmt::Display for KdeQtObjectGone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} this handle referred to has been deleted by Qt", self.class)
    }
}

impl std::error::Error for KdeQtObjectGone {}

/// In a debug build, asks the object itself whether it is a `T` that starts
/// where its QObject does; that is what the cast table claims of every class
/// between the two.
///
/// # Safety
///
/// `raw` points to a live QObject on this thread, at the address of its
/// QObject part.
unsafe fn assert_is_a<T: KdeUpcastsTo<sys::QObject>>(_ui: KdeUiThread, raw: *mut T::Raw) {
    if !cfg!(debug_assertions) {
        return;
    }
    let name = std::ffi::CString::new(T::CLASS_NAME).expect("a class name holds no NUL");
    // SAFETY: the caller's promise; `qt_metacast` is virtual, reads the name
    // and returns a pointer into the object or null.
    let as_class = unsafe { sys::QObject_Metacast(raw.cast(), name.as_ptr()) };
    assert_eq!(
        as_class.cast::<T::Raw>(),
        raw,
        "a pointer entered a handle for {} and Qt says the object is no {0}, or does not start with one: \
         the cast table (upcasts.rs) is wrong",
        T::CLASS_NAME
    );
}
