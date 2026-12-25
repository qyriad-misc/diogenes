//! Hearing that Qt has deleted an object.
//!
//! `destroyed` is emitted by `~QWidget` before it deletes the children, and
//! for other objects by `~QObject`: in either case after the destructors of
//! the derived classes have run. In between, the object is no longer what its
//! handle says, and does not say so here. The handle notices by asking the
//! object for its class at every use (`ownership::where_as`): from a base's
//! destructor on, C++ answers virtual calls as that base.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
use crate::class::KdeUpcastsTo;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone};
use crate::thread::KdeUiThread;

/// Where an object is, or null once it has been destroyed. All handles to an
/// object share one, so making a handle again and again costs nothing that
/// stays.
pub(crate) type Whereabouts = Rc<Cell<*mut sys::QObject>>;

/// One object whose `destroyed` is connected to `object_destroyed`.
struct Watched {
    whereabouts: Whereabouts,
    upon_destruction: Vec<Box<dyn FnOnce()>>,
}

impl fmt::Debug for Watched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Watched")
            .field("whereabouts", &self.whereabouts)
            .field("upon_destruction", &self.upon_destruction.len())
            .finish()
    }
}

thread_local! {
    /// By the object's address. An entry goes when its object does, before
    /// another object can have the address. Never dropped: a handle in some
    /// other thread-local may outlive it, and must still hear of a deletion.
    static WATCHED: ManuallyDrop<RefCell<HashMap<usize, Watched>>> = ManuallyDrop::new(RefCell::default());
}

/// The shared record of where `object` is, watching it from now on.
///
/// # Safety
///
/// `object` points to a live QObject that belongs to this thread.
pub(crate) unsafe fn whereabouts(_ui: KdeUiThread, object: *mut sys::QObject) -> Whereabouts {
    let known = WATCHED.with(|all| all.borrow().get(&(object as usize)).map(|watched| Rc::clone(&watched.whereabouts)));
    if let Some(known) = known {
        return known;
    }

    let whereabouts = Rc::new(Cell::new(object));
    let watched = Watched { whereabouts: Rc::clone(&whereabouts), upon_destruction: Vec::new() };
    WATCHED.with(|all| all.borrow_mut().insert(object as usize, watched));
    // SAFETY: the caller's promise, and `_ui`. The slot captures nothing. No
    // borrow is held: connecting calls the virtual `connectNotify`.
    unsafe { sys::QObject_Connect_Destroyed(object, object_destroyed) };
    whereabouts
}

/// Runs `action` once, when `object` has been destroyed by whomever. It must
/// not use the object.
pub(crate) fn when_destroyed<H>(ui: KdeUiThread, object: &H, action: impl FnOnce() + 'static) -> Result<(), KdeQtObjectGone>
where
    H: KdeQtHandle + ?Sized,
    H::Class: KdeUpcastsTo<sys::QObject>,
{
    let object: *mut sys::QObject = object.raw(ui)?.as_ptr().cast();
    // SAFETY: alive (`raw` said so just now), and a QObject at this address
    // (`KdeUpcastsTo`), on its thread.
    unsafe { whereabouts(ui, object) };
    WATCHED.with(|all| {
        let mut all = all.borrow_mut();
        let watched = all.get_mut(&(object as usize)).expect("watched since the line above");
        watched.upon_destruction.push(Box::new(action));
    });
    Ok(())
}

/// Slot of `QObject::destroyed`. The object is already past use; only its
/// address means anything.
unsafe extern "C" fn object_destroyed(object: *mut sys::QObject) {
    callback::enter("the slot of QObject::destroyed", |_ui| {
        // Taken out first: an action may watch or destroy another object.
        // A widget says it twice, from ~QWidget and from ~QObject; the second finds nothing.
        let watched = WATCHED.with(|all| all.borrow_mut().remove(&(object as usize)));
        if let Some(watched) = watched {
            watched.whereabouts.set(std::ptr::null_mut());
            for action in watched.upon_destruction {
                action();
            }
        }
    });
}
