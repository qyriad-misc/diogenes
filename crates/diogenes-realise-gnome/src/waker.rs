//! How another thread has GTK's loop run a turn of the store (0003 D4.1, D9).

use std::cell::RefCell;
use std::fmt;

use diogenes_store::UiThreadWaker;
use gtk::glib;

thread_local! {
    /// What a turn is, on the thread that has one. There is one store in a process
    /// (0003 D1.1) and one thread that may touch it, so this is that thread's.
    ///
    /// Not in the waker itself: clones of it sit in job threads, and the last of them to
    /// go would drop GTK's objects there.
    static TURN: RefCell<Option<std::rc::Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Has GLib's default main context run a turn of the store soon.
///
/// Make it first and give it to the store; what it wakes is filled in by
/// [`realise_gnome`](crate::realise_gnome), which needs the store. A wake that comes in
/// between is not lost, because of the next paragraph.
///
/// **It never runs the turn inside `wake`**, on whichever thread that is called: it adds an
/// idle source, and a source runs from the loop alone. `g_main_context_invoke`
/// would not do, for on the UI thread it calls at once (0003 "Corrections to the briefs").
///
/// The source has GLib's idle priority, below input and below drawing. A listing that keeps
/// the store busy asks for turn after turn, and at the default priority those would
/// come before every frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct GnomeUiThreadWaker;

impl UiThreadWaker for GnomeUiThreadWaker {
    fn wake(&self) {
        glib::idle_add_once(|| {
            // Out of the cell first: a turn may end the app, which empties it.
            let turn = TURN.with_borrow(Clone::clone);
            if let Some(turn) = turn {
                turn();
            }
        });
    }
}

/// While it lives, a wake runs `turn` on this thread.
pub(crate) struct GnomeTurnRegistration(());

impl GnomeTurnRegistration {
    /// # Panics
    ///
    /// If there is one already: the first store's turns would silently stop.
    pub(crate) fn new(turn: impl Fn() + 'static) -> Self {
        TURN.with_borrow_mut(|registered| {
            assert!(registered.is_none(), "an app is already realised on this thread; a process has one store and one realiser");
            *registered = Some(std::rc::Rc::new(turn));
        });
        Self(())
    }
}

impl Drop for GnomeTurnRegistration {
    fn drop(&mut self) {
        // Dropped outside the cell, because what it holds may be the last of something large.
        let registered = TURN.with_borrow_mut(Option::take);
        drop(registered);
    }
}

impl fmt::Debug for GnomeTurnRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GnomeTurnRegistration")
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    /// On the UI thread too, where `g_main_context_invoke` would call at once and `run_turn` panic.
    #[test]
    fn a_wake_runs_a_turn_later_and_never_inside_itself() {
        let context = glib::MainContext::default();
        let _ui_thread = context.acquire().expect("no other test runs the default context");
        let turns = Rc::new(Cell::new(0));
        let counted = Rc::clone(&turns);
        let registration = GnomeTurnRegistration::new(move || counted.set(counted.get() + 1));

        GnomeUiThreadWaker.wake();
        std::thread::spawn(|| GnomeUiThreadWaker.wake()).join().expect("a wake does not panic");
        assert_eq!(turns.get(), 0);
        while context.iteration(false) {}
        assert_eq!(turns.get(), 2, "one turn for each wake: none is lost and none is doubled");

        GnomeUiThreadWaker.wake();
        drop(registration);
        while context.iteration(false) {}
        assert_eq!(turns.get(), 2, "a wake that comes after the app has gone finds nothing to run");
    }
}
