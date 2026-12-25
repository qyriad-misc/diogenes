//! The cast table: every pointer cast between Qt classes that is sound.
//!
//! A row is a class, its first base, that class's first base, and so on.
//! `cargo xtask kde-bindings --check` reads this file; keep the rows inside
//! `primary_base_chains! { … }` in the form `A => B => C;`.
//!
//! Two things check a row. Statically, a class with more than one base must
//! name the first, according to libqt6c's INHERITANCE.md. At run time, in a
//! debug build, a pointer that enters a handle is compared with what the
//! object's own `qt_metacast` returns for each class of its row
//! (`ownership::assert_is_a`), which would differ if a base did not start
//! where the object does.

use diogenes_kde_qt6c_sys::*;

use crate::class::{KdeQtClass, KdeUpcastsTo};

macro_rules! primary_base_chains {
    ($($first:ident $(=> $base:ident)+;)*) => { $(
        primary_base_chains!(@each $first; $($base)+);
    )* };
    (@each $derived:ident; $($base:ident)+) => { $(
        // SAFETY: stated by the row this expands from, and checked as the
        // head of the file says.
        unsafe impl KdeUpcastsTo<$base> for $derived {}
        const _: () = assert_is_a_class::<$base>();
    )+ };
}

// SAFETY: a pointer to a class is a pointer to that class.
unsafe impl<T: KdeQtClass> KdeUpcastsTo<T> for T {}

const fn assert_is_a_class<T: KdeQtClass>() {}

primary_base_chains! {
    QWidget => QObject;
    QMainWindow => QWidget => QObject;
    // Its other bases, KXMLGUIBuilder and (virtually) KXMLGUIClient, are not
    // reachable by a cast.
    KMainWindow => QMainWindow => QWidget => QObject;
    KXmlGuiWindow => KMainWindow => QMainWindow => QWidget => QObject;

    QCoreApplication => QObject;
    QGuiApplication => QCoreApplication => QObject;
    QApplication => QGuiApplication => QCoreApplication => QObject;

    // Not QWidget's second base, QPaintDevice, for any of these.
    QFrame => QWidget => QObject;
    QAbstractScrollArea => QFrame => QWidget => QObject;
    QAbstractItemView => QAbstractScrollArea => QFrame => QWidget => QObject;
    QTreeView => QAbstractItemView => QAbstractScrollArea => QFrame => QWidget => QObject;

    QAbstractItemModel => QObject;
    QItemSelectionModel => QObject;

    QAction => QObject;
    KActionCollection => QObject;
    KDBusService => QObject;
}
