//! Hearing that Qt has deleted an object.
//!
//! `QObject::destroyed` is emitted from `~QObject`, that is, after the
//! destructors of the derived classes have run. Between the two, a handle
//! still says that the object is alive although only its QObject part is.
//! Nothing here closes that gap: a callback that Qt runs from the destructor
//! of a derived class must not use a handle to the object being destroyed.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
use crate::class::KdeUpcastsTo;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone};
use crate::thread::KdeUiThread;

/// What to do when one object has gone.
#[derive(Default)]
struct UponDestruction(Vec<Box<dyn FnOnce()>>);

impl fmt::Debug for UponDestruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UponDestruction({} actions)", self.0.len())
    }
}

thread_local! {
    /// By the object's address. An entry exists exactly while `destroyed` of
    /// that object is connected to `object_destroyed`.
    static WATCHED: RefCell<HashMap<usize, UponDestruction>> = RefCell::default();
}

/// Runs `action` once, when `object` has been destroyed by whomever. It must
/// not use the object.
pub(crate) fn when_destroyed<H>(ui: KdeUiThread, object: &H, action: impl FnOnce() + 'static) -> Result<(), KdeQtObjectGone>
where
    H: KdeQtHandle,
    H::Class: KdeUpcastsTo<sys::QObject>,
{
    let object: *mut sys::QObject = object.raw(ui)?.as_ptr().cast();
    let newly_watched = WATCHED.with_borrow_mut(|watched| {
        let known = watched.contains_key(&(object as usize));
        watched.entry(object as usize).or_default().0.push(Box::new(action));
        !known
    });
    if newly_watched {
        // SAFETY: `object` is alive (`raw` said so) and is a QObject at this
        // address (`KdeUpcastsTo`), and `ui` proves this is its thread. The
        // slot captures nothing. No borrow is held: connecting calls the
        // virtual `connectNotify`.
        unsafe { sys::QObject_Connect_Destroyed(object, object_destroyed) };
    }
    Ok(())
}

/// Slot of `QObject::destroyed`. The object is already past use; only its
/// address means anything.
unsafe extern "C" fn object_destroyed(object: *mut sys::QObject) {
    callback::enter("the slot of QObject::destroyed", |_ui| {
        // Taken out first: an action may watch or destroy another object.
        let actions = WATCHED.with_borrow_mut(|watched| watched.remove(&(object as usize)));
        for action in actions.unwrap_or_default().0 {
            action();
        }
    });
}
