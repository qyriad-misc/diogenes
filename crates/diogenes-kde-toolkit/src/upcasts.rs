//! The cast table: every pointer cast between Qt classes that is sound.
//!
//! A row is a class, its first base, that class's first base, and so on.
//! `cargo xtask kde-bindings --check` reads this file; keep the rows inside
//! `primary_base_chains! { … }` in the form `A => B => C;`.
//!
//! Two things check a row. Statically, a class with more than one base must
//! name the first, according to libqt6c's INHERITANCE.md. At run time, in
//! every build, a QObject that enters a handle, and one that is about to be
//! used through a `KdeQtParented`, is asked where its part of the handle's
//! class is (`ownership::where_as`), and that must be where its QObject part
//! is. One question answers for the whole row: each base lies inside the
//! class derived from it and none at a negative offset, so if the two ends
//! start at one address, everything between them does too.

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
    QHeaderView => QAbstractItemView => QAbstractScrollArea => QFrame => QWidget => QObject;

    QMenuBar => QWidget => QObject;
    QMenu => QWidget => QObject;
    QLabel => QFrame => QWidget => QObject;
    KSqueezedTextLabel => QLabel => QFrame => QWidget => QObject;
    QAbstractButton => QWidget => QObject;
    QToolButton => QAbstractButton => QWidget => QObject;
    QLineEdit => QWidget => QObject;
    QAbstractSlider => QWidget => QObject;
    QScrollBar => QAbstractSlider => QWidget => QObject;
    KTitleWidget => QWidget => QObject;
    KMessageWidget => QFrame => QWidget => QObject;
    QStackedWidget => QFrame => QWidget => QObject;
    QTabWidget => QWidget => QObject;
    QTabBar => QWidget => QObject;
    QDialog => QWidget => QObject;
    QDialogButtonBox => QWidget => QObject;
    QDockWidget => QWidget => QObject;
    QScrollArea => QAbstractScrollArea => QFrame => QWidget => QObject;
    QTextEdit => QAbstractScrollArea => QFrame => QWidget => QObject;
    QPushButton => QAbstractButton => QWidget => QObject;
    QCheckBox => QAbstractButton => QWidget => QObject;
    QRadioButton => QAbstractButton => QWidget => QObject;
    QGroupBox => QWidget => QObject;
    KPageDialog => QDialog => QWidget => QObject;
    KConfigDialog => KPageDialog => QDialog => QWidget => QObject;
    KCoreConfigSkeleton => QObject;
    KMessageDialog => QDialog => QWidget => QObject;
    QFileDialog => QDialog => QWidget => QObject;
    KPasswordDialog => QDialog => QWidget => QObject;
    KIO__RenameDialog => QDialog => QWidget => QObject;
    KIO__SkipDialog => QDialog => QWidget => QObject;

    // Not QLayout's second base, QLayoutItem.
    QLayout => QObject;
    QBoxLayout => QLayout => QObject;
    QVBoxLayout => QBoxLayout => QLayout => QObject;
    QHBoxLayout => QBoxLayout => QLayout => QObject;
    QFormLayout => QLayout => QObject;
    QGridLayout => QLayout => QObject;

    QAbstractTextDocumentLayout => QObject;
    QAbstractItemModel => QObject;
    QItemSelectionModel => QObject;

    QAction => QObject;
    QWidgetAction => QAction => QObject;
    KHamburgerMenu => QWidgetAction => QAction => QObject;
    KToolBarPopupAction => QWidgetAction => QAction => QObject;
    KActionMenu => QWidgetAction => QAction => QObject;
    KActionCollection => QObject;
    KActionCategory => QObject;
    QActionGroup => QObject;
    KJob => QObject;
    KCompositeJob => KJob => QObject;
    KIO__OpenUrlJob => KCompositeJob => KJob => QObject;
    KJobTrackerInterface => QObject;
    KAbstractWidgetJobTracker => KJobTrackerInterface => QObject;
    KStatusBarJobTracker => KAbstractWidgetJobTracker => KJobTrackerInterface => QObject;
    QTimer => QObject;
    KDBusService => QObject;

    // Values, and no QObjects.
    QAccessibleAnnouncementEvent => QAccessibleEvent;
    QAccessibleTableModelChangeEvent => QAccessibleEvent;
    QKeyEvent => QInputEvent => QEvent;
    QWheelEvent => QSinglePointEvent => QPointerEvent => QInputEvent => QEvent;
    KConfig => KConfigBase;
    QStyleOptionViewItem => QStyleOption;
}
