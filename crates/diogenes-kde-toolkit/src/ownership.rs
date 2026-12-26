//! Who deletes a C++ object, as a type.

use std::cell::RefCell;
use std::fmt;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;
use std::rc::Rc;

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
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
/// the heap. Dropping it deletes it: a QObject at once, except inside a
/// callback, where Qt may be in the middle of using the very object. There it
/// is deleted by the event loop once the callback has returned
/// (`QObject::deleteLater`), and until then may still be seen and asked. Before
/// [`KdeApplication::run`](crate::KdeApplication::run) that waits for it.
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

    /// [`KdeQtOwned::from_raw`] for a QObject.
    ///
    /// # Safety
    ///
    /// As for `from_raw`; and the object belongs to this thread.
    pub(crate) unsafe fn from_raw_object(_ui: KdeUiThread, raw: *mut T::Raw) -> Self
    where
        T: KdeUpcastsTo<sys::QObject>,
    {
        // SAFETY: the caller's promise, for both.
        unsafe {
            let owned = Self::from_raw(raw);
            assert_is_a::<T>(raw);
            owned
        }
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
        callback::refuse_while_answering();
        Ok(self.0)
    }
}

impl<T: KdeQtDeletable> Drop for KdeQtOwned<T> {
    fn drop(&mut self) {
        if T::IS_AN_OBJECT && callback::is_running() {
            // A class with `IS_AN_OBJECT` starts with its QObject. This is the last use
            // of the pointer by Rust, but for the list's.
            let object: *mut sys::QObject = self.0.as_ptr().cast();
            if callback::is_loop_running() {
                // SAFETY: as below.
                unsafe { sys::QObject_DeleteLater(object) };
            } else {
                DROPPED_BEFORE_THE_LOOP.with(|dropped| dropped.borrow_mut().push(object));
            }
            return;
        }
        // SAFETY: we own the object (`from_raw`), nothing adopted it (that
        // would have consumed `self` without dropping it), and this is its
        // thread, which a `KdeQtOwned` cannot leave.
        unsafe { T::DELETE(self.0.as_ptr()) };
    }
}

thread_local! {
    /// Dropped in a callback while no event loop ran. Qt takes what is given to
    /// `deleteLater` then to be free for the first loop there is, which may be a dialog's
    /// that the same callback opens, with Qt's use of the object still below it.
    static DROPPED_BEFORE_THE_LOOP: ManuallyDrop<RefCell<Vec<*mut sys::QObject>>> = const { ManuallyDrop::new(RefCell::new(Vec::new())) };
}

/// Has the event loop that is about to begin, outside any callback, delete what waited
/// for it.
pub(crate) fn delete_what_was_dropped_before_the_loop(_ui: KdeUiThread) {
    for object in DROPPED_BEFORE_THE_LOOP.with(|dropped| dropped.take()) {
        // SAFETY: owned by a `KdeQtOwned` until it was dropped, and by this list since.
        unsafe { sys::QObject_DeleteLater(object) };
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
            assert_is_a::<T>(raw);
            lifetime::whereabouts(ui, raw.cast())
        };
        KdeQtParented { whereabouts, class: PhantomData }
    }
}

impl<T: KdeUpcastsTo<sys::QObject>> KdeQtParented<T> {
    /// `qobject_cast<D*>`: the same object, if it is a `D`.
    pub fn downcast<D>(&self, ui: KdeUiThread) -> Result<Option<KdeQtParented<D>>, KdeQtObjectGone>
    where
        D: KdeUpcastsTo<T> + KdeUpcastsTo<sys::QObject>,
    {
        let object = self.raw(ui)?.as_ptr();
        // SAFETY: alive one line above, on its thread; what is a `D` in Qt's words is
        // one, and is deleted by whoever deletes it now.
        unsafe {
            let as_derived = where_as::<D>(object.cast());
            Ok((!as_derived.is_null()).then(|| KdeQtParented::from_raw(ui, as_derived)))
        }
    }
}

impl<T: KdeQtClass> KdeQtParented<T> {
    /// The same object, as one of the classes it is derived from.
    pub fn upcast<B: KdeQtClass>(&self) -> KdeQtParented<B>
    where
        T: KdeUpcastsTo<B>,
    {
        KdeQtParented { whereabouts: Rc::clone(&self.whereabouts), class: PhantomData }
    }

    /// Whether both are handles to one object, or were while it was there.
    pub fn is_same_object<B: KdeQtClass>(&self, other: &KdeQtParented<B>) -> bool {
        Rc::ptr_eq(&self.whereabouts, &other.whereabouts)
    }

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
        callback::refuse_while_answering();
        let gone = KdeQtObjectGone { class: T::CLASS_NAME };
        let object = NonNull::new(self.whereabouts.get()).ok_or(gone)?;
        // Null while the destructor of one of T's bases runs: what is left is not a T.
        // SAFETY: not yet through `~QObject`, or `whereabouts` would be null.
        let as_class = NonNull::new(unsafe { where_as::<T>(object.as_ptr()) }).ok_or(gone)?;
        assert_eq!(as_class.cast(), object, "{}", TableIsWrong(T::CLASS_NAME));
        Ok(as_class)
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

/// Where the object's part of class `T` is, in its own words; null if it is
/// not a `T`, or no longer one because a base's destructor is running.
///
/// # Safety
///
/// `object` points to a QObject on this thread that has not been through `~QObject`.
unsafe fn where_as<T: KdeQtClass>(object: *mut sys::QObject) -> *mut T::Raw {
    // SAFETY: the caller's promise; `qt_metacast` is virtual, reads the name
    // and returns a pointer into the object or null.
    unsafe { sys::QObject_Metacast(object, T::CLASS_NAME_FOR_QT.as_ptr()).cast() }
}

/// Asks the object itself whether it is a `T` that starts where its QObject
/// does; that is what the cast table claims of every class between the two.
///
/// # Safety
///
/// `raw` points to a live QObject on this thread, at the address of its
/// QObject part.
unsafe fn assert_is_a<T: KdeUpcastsTo<sys::QObject>>(raw: *mut T::Raw) {
    // SAFETY: the caller's promise.
    let as_class = unsafe { where_as::<T>(raw.cast()) };
    assert_eq!(as_class, raw, "{}", TableIsWrong(T::CLASS_NAME));
}

/// What a pointer that is not what its handle says means.
#[derive(Debug)]
struct TableIsWrong(&'static str);

impl fmt::Display for TableIsWrong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a handle for {} has a pointer of which Qt says that it is no {0}, or that a {0} does not start with its QObject: \
             the cast table (upcasts.rs) is wrong",
            self.0
        )
    }
}
