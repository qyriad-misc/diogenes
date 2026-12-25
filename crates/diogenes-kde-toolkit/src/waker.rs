//! Asking the UI thread, from any thread, to do something soon (0004 D5.3).

use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::ownership::KdeQtParented;
use crate::thread::KdeUiThread;

/// Has a function run on the UI thread, from the event loop.
///
/// It posts an event to a plain `QObject` whose `event()` is overridden.
/// `QCoreApplication::postEvent` "is thread-safe" and "returns immediately"
/// (<https://doc.qt.io/qt-6/qcoreapplication.html#postEvent>), so waking is
/// allowed on any thread, the UI thread included, and never runs the function
/// before it returns. Each call is one event and one run; none is lost while
/// the event loop runs.
#[derive(Debug, Clone, Copy)]
pub struct KdeUiThreadWaker {
    receiver: PostedEventReceiver,
}

/// The receiving object. It is never deleted: another thread may be about to
/// post to it at any moment, and nothing could tell that thread.
#[derive(Debug, Clone, Copy)]
struct PostedEventReceiver(*mut sys::QObject);

// SAFETY: the pointer is only ever given to `postEvent`, which is thread-safe
// and needs its receiver to exist, which this one always does.
unsafe impl Send for PostedEventReceiver {}
// SAFETY: as above; a shared one can do no more than an owned one.
unsafe impl Sync for PostedEventReceiver {}

struct OnWake(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnWake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnWake(…)")
    }
}

thread_local! {
    static WAKERS: KdeCallbackState<OnWake> = const { KdeCallbackState::new() };
}

impl KdeUiThreadWaker {
    /// `on_wake` runs on the UI thread once for each [`KdeUiThreadWaker::wake`],
    /// and lives as long as the process.
    pub fn new(ui: KdeUiThread, on_wake: impl Fn(KdeUiThread) + 'static) -> Self {
        // SAFETY: the application object exists. The object is new, has no
        // parent, and is deliberately never deleted, which makes its deletion
        // nobody's affair rather than Rust's.
        let receiver = unsafe { KdeQtParented::<sys::QObject>::from_raw(ui, sys::QObject_New()) };
        callback::table(&WAKERS).insert(ui, &receiver, OnWake(Box::new(on_wake))).expect("the object is never deleted");
        let receiver = receiver.as_ptr_now(ui).expect("the object is never deleted");
        // SAFETY: alive, on its thread, and constructed by `QObject_New`,
        // which makes the overridable subclass this function needs.
        unsafe { sys::QObject_OnEvent(receiver, receive_event) };
        KdeUiThreadWaker { receiver: PostedEventReceiver(receiver) }
    }

    /// Any thread. Returns before `on_wake` runs.
    pub fn wake(&self) {
        // QEvent(QEvent::Type). `postEvent` takes ownership of the event.
        // SAFETY: the receiver and the application object are never deleted
        // (see `PostedEventReceiver`, `KdeApplication`); the event is new.
        unsafe { sys::QCoreApplication_PostEvent(self.receiver.0, sys::QEvent_New(WAKE_EVENT)) };
    }
}

/// The receiver is ours alone, so the first of the types Qt leaves to
/// applications cannot be mistaken for anybody else's.
const WAKE_EVENT: c_int = sys::QEVENT_TYPE_USER as c_int;

/// `QObject::event` of the receiver.
unsafe extern "C" fn receive_event(receiver: *mut sys::QObject, event: *mut sys::QEvent) -> bool {
    callback::enter("QObject::event of the UI-thread waker", |ui| {
        // SAFETY: Qt passes a live event and the object it is for.
        if unsafe { sys::QEvent_Type(event) } != WAKE_EVENT {
            // SAFETY: as above; this is what `event` does when not overridden.
            return unsafe { sys::QObject_SuperEvent(receiver, event) };
        }
        if let Some(on_wake) = callback::state_of::<sys::QObject, _>(&WAKERS, receiver) {
            (on_wake.0)(ui);
        }
        true
    })
}
