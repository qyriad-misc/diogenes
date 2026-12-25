//! Which C++ classes exist here, and which pointer casts between them are sound.

use std::fmt::Debug;

use diogenes_kde_qt6c_sys as sys;

/// A C++ class of the raw ABI.
///
/// # Safety
///
/// `Raw` is the bindgen opaque type of the C++ class named `CLASS_NAME`.
pub unsafe trait KdeQtClass: Debug + 'static {
    type Raw: Debug;
    const CLASS_NAME: &'static str;
}

/// A class whose objects Rust can delete.
///
/// # Safety
///
/// `DELETE` runs `delete` on a pointer to `Self::Raw`, and that is right for
/// any object of the class.
pub unsafe trait KdeQtDeletable: KdeQtClass {
    const DELETE: unsafe extern "C" fn(*mut Self::Raw);
}

/// `Self` has `Base` as its **first, non-virtual base at every step**, so
/// that a pointer to one is, unchanged, a pointer to the other.
///
/// # Safety
///
/// That. It is implemented only by the table in `upcasts.rs`, which `cargo
/// xtask kde-bindings --check` compares with libqt6c's INHERITANCE.md; and
/// `cargo xtask` refuses an implementation anywhere else (0004 D3.2). A
/// method of a second or virtual base is called through the derived class's
/// own function (`KXmlGuiWindow_ActionCollection`), never by a cast.
pub unsafe trait KdeUpcastsTo<Base: KdeQtClass>: KdeQtClass {}

/// Declares classes by the name both C++ and bindgen use; one with
/// `, delete` names the function that deletes it, and is one that this crate
/// really does own somewhere.
macro_rules! qt_classes {
    ($($class:ident $(, delete $delete:ident)?;)*) => { $(
        // SAFETY: bindgen names the opaque type after the class it stands for.
        unsafe impl KdeQtClass for sys::$class {
            type Raw = sys::$class;
            const CLASS_NAME: &'static str = stringify!($class);
        }
        $(
            // SAFETY: the generated function is `delete self;` on this class.
            unsafe impl KdeQtDeletable for sys::$class {
                const DELETE: unsafe extern "C" fn(*mut Self::Raw) = sys::$delete;
            }
        )?
    )* };
}

qt_classes! {
    QObject;
    QWidget;
    QMainWindow;
    KMainWindow;
    // Not deletable: Qt deletes one when it is closed (`new_xml_gui_window`).
    KXmlGuiWindow;
    QCoreApplication;
    QGuiApplication;
    QApplication;
    KDBusService;
    KAboutData, delete KAboutData_Delete;
    KActionCollection;
    QAction;
    QIcon, delete QIcon_Delete;
    QKeySequence, delete QKeySequence_Delete;
    QVariant, delete QVariant_Delete;
    QModelIndex, delete QModelIndex_Delete;
    QAbstractItemModel, delete QAbstractItemModel_Delete;
    QItemSelection, delete QItemSelection_Delete;
    QItemSelectionModel;
    QFrame;
    QAbstractScrollArea;
    QAbstractItemView;
    QTreeView, delete QTreeView_Delete;
}
