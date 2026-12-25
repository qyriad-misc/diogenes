//! What every function that C++ calls has to do, and where it finds its state.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::thread::LocalKey;

use crate::class::{KdeQtClass, KdeUpcastsTo};
use crate::lifetime;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone};
use crate::thread::KdeUiThread;
use diogenes_kde_qt6c_sys as sys;

/// Runs the body of a callback from C++ (0004 D3.3).
///
/// Unwinding into C++ frames is undefined behaviour, and there is nothing
/// sensible to return for a body that did not finish. So a panic ends the
/// process here, after its own message, saying which callback it was in. So
/// does being called on another thread, which would mean that this crate
/// registered the callback on something it should not have.
pub(crate) fn enter<R>(running: &'static str, body: impl FnOnce(KdeUiThread) -> R) -> R {
    let Some(ui) = KdeUiThread::current() else {
        eprintln!("diogenes-kde-toolkit: Qt ran {running} on a thread that is not the UI thread. Aborting.");
        std::process::abort();
    };
    RUNNING.set(RUNNING.get() + 1);
    let returned = finish_or_abort(|| format!("{running}, called by Qt"), || body(ui));
    RUNNING.set(RUNNING.get() - 1);
    returned
}

/// [`enter`] for the virtual functions by which Qt asks a
/// `KdeItemModelSource` something. Views ask from the middle of loops over
/// their own layout, which nothing called from there may change; so until
/// the answer is given, the toolkit refuses to be used
/// ([`refuse_while_answering`]).
pub(crate) fn enter_to_answer<R>(running: &'static str, body: impl FnOnce(KdeUiThread) -> R) -> R {
    enter(running, |ui| {
        let outer = ANSWERING.replace(true);
        let answer = body(ui);
        ANSWERING.set(outer);
        answer
    })
}

/// Runs what must not be left half done, whatever it does.
pub(crate) fn finish_or_abort<R>(running: impl FnOnce() -> String, body: impl FnOnce() -> R) -> R {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(returned) => returned,
        Err(_payload) => {
            // The panic hook has printed the message and the place.
            eprintln!("diogenes-kde-toolkit: the panic above happened in {}. Aborting: Qt cannot be left in the middle of that.", running());
            std::process::abort();
        }
    }
}

// None has a destructor, so all can be read while the thread is ending.
thread_local! {
    /// How many callbacks are running, one inside another.
    static RUNNING: Cell<u32> = const { Cell::new(0) };
    static ANSWERING: Cell<bool> = const { Cell::new(false) };
    /// `KdeApplication::run` has begun. That it ends is the end of the process.
    static LOOP_RUNS: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn loop_begins() {
    LOOP_RUNS.set(true);
}

/// Whether what is deleted "later" now waits for the callback that is running to end.
pub(crate) fn is_loop_running() -> bool {
    LOOP_RUNS.get()
}

/// Whether there may be frames of Qt below the caller, whose objects must
/// not be deleted under them.
pub(crate) fn is_running() -> bool {
    RUNNING.get() > 0
}

/// Panics if a source is using the toolkit instead of answering. That panic
/// ends the process, because it is in a callback.
#[track_caller]
pub(crate) fn refuse_while_answering() {
    assert!(
        !ANSWERING.get(),
        "a KdeItemModelSource called the toolkit while Qt was waiting for its answer, in the middle of painting or laying \
         out a view. It may only answer; use a KdeUiThreadWaker to do something afterwards"
    );
}

/// Per-object Rust state for generated callbacks, which receive `self` and
/// no user data. Keyed by the object's address; an entry is removed when the
/// object is destroyed, before the address can be used again.
///
/// It is confined to the UI thread by holding `Rc`s.
#[derive(Debug)]
pub struct KdeCallbackTable<S: Debug> {
    by_object: RefCell<HashMap<usize, Rc<S>>>,
}

impl<S: Debug + 'static> KdeCallbackTable<S> {
    pub fn new() -> Rc<Self> {
        Rc::new(KdeCallbackTable { by_object: RefCell::new(HashMap::new()) })
    }

    /// Gives `object` its state, replacing any it had, until it is destroyed.
    pub fn insert<H>(self: &Rc<Self>, ui: KdeUiThread, object: &H, state: S) -> Result<Rc<S>, KdeQtObjectGone>
    where
        H: KdeQtHandle + ?Sized,
        H::Class: KdeUpcastsTo<sys::QObject>,
    {
        let address = object.raw(ui)?.as_ptr() as usize;
        let state = Rc::new(state);
        let previous = self.by_object.borrow_mut().insert(address, Rc::clone(&state));

        if previous.is_none() {
            // Weak, so that a table that is dropped first does not live on in Qt.
            let table = Rc::downgrade(self);
            lifetime::when_destroyed(ui, object, move || {
                if let Some(table) = table.upgrade() {
                    // Bound first: the state's own Drop runs after the borrow has ended.
                    let removed = table.by_object.borrow_mut().remove(&address);
                    drop(removed);
                }
            })?;
        }
        Ok(state)
    }

    /// The state of the object a callback was called for.
    ///
    /// Cloned out, so that nothing is borrowed while the caller goes on to
    /// call Qt, which may call back into this table (0004 D3.4).
    pub fn get<T: KdeQtClass>(&self, object: *const T::Raw) -> Option<Rc<S>> {
        self.by_object.borrow().get(&(object as usize)).cloned()
    }
}

/// The table of one kind of callback, in a `thread_local!`: a callback gets
/// no user data, so it has to know by itself where to look.
#[derive(Debug)]
pub(crate) struct KdeCallbackState<S: Debug>(RefCell<Option<Rc<KdeCallbackTable<S>>>>);

impl<S: Debug> KdeCallbackState<S> {
    pub(crate) const fn new() -> Self {
        KdeCallbackState(RefCell::new(None))
    }
}

/// The table, to register something in.
pub(crate) fn table<S: Debug + 'static>(state: &'static LocalKey<KdeCallbackState<S>>) -> Rc<KdeCallbackTable<S>> {
    state.with(|state| Rc::clone(state.0.borrow_mut().get_or_insert_with(KdeCallbackTable::new)))
}

/// The state of the object a callback was called for.
///
/// `None` also when the thread is ending and its table has gone: C++ may
/// still destroy objects then, and their callbacks find nothing to do.
pub(crate) fn state_of<T: KdeQtClass, S: Debug + 'static>(
    state: &'static LocalKey<KdeCallbackState<S>>,
    object: *const T::Raw,
) -> Option<Rc<S>> {
    state.try_with(|state| state.0.borrow().as_ref()?.get::<T>(object)).ok()?
}
