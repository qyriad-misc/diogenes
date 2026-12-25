//! Proof of being on the thread Qt widgets may be used from.

use std::cell::Cell;
use std::marker::PhantomData;

/// Proof of being on the Qt GUI thread: the one that made the application
/// object. `!Send + !Sync`, so it cannot leave that thread, and made only by
/// `KdeApplication::new` and, for a callback Qt runs, from the fact that this
/// is that thread.
///
/// It stays true for the rest of the thread's life because the application
/// object is never destroyed (see `KdeApplication`).
#[derive(Debug, Clone, Copy)]
pub struct KdeUiThread(PhantomData<*const ()>);

thread_local! {
    static IS_UI_THREAD: Cell<bool> = const { Cell::new(false) };
}

impl KdeUiThread {
    /// Makes the calling thread the UI thread.
    ///
    /// # Safety
    ///
    /// The calling thread has just constructed the process's only
    /// `QApplication`, which is never destroyed.
    pub(crate) unsafe fn claim() -> Self {
        IS_UI_THREAD.set(true);
        KdeUiThread(PhantomData)
    }

    /// The proof, if the calling thread is the UI thread.
    pub fn current() -> Option<Self> {
        // `try_with`: a C++ destructor may run while the thread is ending.
        IS_UI_THREAD.try_with(Cell::get).unwrap_or(false).then_some(KdeUiThread(PhantomData))
    }
}
