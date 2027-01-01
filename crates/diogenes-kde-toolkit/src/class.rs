//! Which C++ classes exist here, and which pointer casts between them are sound.

use std::ffi::CStr;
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
    /// The same, for asking an object with `qt_metacast`.
    const CLASS_NAME_FOR_QT: &'static CStr;
}

/// A class whose objects Rust can delete.
///
/// # Safety
///
/// `DELETE` runs `delete` on a pointer to `Self::Raw`, and that is right for
/// any object of the class. `IS_AN_OBJECT` is true exactly if the class
/// starts with a QObject.
pub unsafe trait KdeQtDeletable: KdeQtClass {
    const DELETE: unsafe extern "C" fn(*mut Self::Raw);
    /// Whether Qt may be in the middle of one of its functions, so that it
    /// must not be deleted from a callback at once. Values are only copied.
    const IS_AN_OBJECT: bool;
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

/// Declares classes by the name both C++ and bindgen use, or with `, named` by C++'s for a class
/// in a namespace; one with
/// `, delete_value` or `, delete_object` names the function that deletes it,
/// and is one that this crate really does own somewhere.
macro_rules! qt_classes {
    (@name $class:ident) => { stringify!($class) };
    (@name $class:ident $name:literal) => { $name };
    ($($class:ident $(, named $name:literal)? $(, delete_value $delete_value:ident)? $(, delete_object $delete_object:ident)?;)*) => { $(
        // SAFETY: bindgen names the opaque type after the class it stands for.
        unsafe impl KdeQtClass for sys::$class {
            type Raw = sys::$class;
            const CLASS_NAME: &'static str = qt_classes!(@name $class $($name)?);
            const CLASS_NAME_FOR_QT: &'static CStr = match CStr::from_bytes_with_nul(concat!(qt_classes!(@name $class $($name)?), "\0").as_bytes()) {
                Ok(name) => name,
                Err(_) => panic!("a class name holds no NUL"),
            };
        }
        $(
            // SAFETY: the generated function is `delete self;` on this class, which is no QObject.
            unsafe impl KdeQtDeletable for sys::$class {
                const DELETE: unsafe extern "C" fn(*mut Self::Raw) = sys::$delete_value;
                const IS_AN_OBJECT: bool = false;
            }
        )?
        $(
            const _: () = starts_with_a_qobject::<sys::$class>();
            // SAFETY: the generated function is `delete self;` on this class; the line above.
            unsafe impl KdeQtDeletable for sys::$class {
                const DELETE: unsafe extern "C" fn(*mut Self::Raw) = sys::$delete_object;
                const IS_AN_OBJECT: bool = true;
            }
        )?
    )* };
}

const fn starts_with_a_qobject<T: KdeUpcastsTo<sys::QObject>>() {}

qt_classes! {
    QObject;
    QWidget, delete_object QWidget_Delete;
    QMainWindow;
    KMainWindow;
    // Not deletable: Qt deletes one when it is closed (`new_xml_gui_window`).
    KXmlGuiWindow;
    QCoreApplication;
    QGuiApplication;
    QApplication;
    QEventLoopLocker, delete_value QEventLoopLocker_Delete;
    KDBusService;
    KAboutData, delete_value KAboutData_Delete;
    KActionCollection;
    KActionCategory;
    KActionMenu;
    QActionGroup;
    QAction;
    QIcon, delete_value QIcon_Delete;
    QKeySequence, delete_value QKeySequence_Delete;
    QVariant, delete_value QVariant_Delete;
    QModelIndex, delete_value QModelIndex_Delete;
    QAbstractItemModel, delete_object QAbstractItemModel_Delete;
    QItemSelection, delete_value QItemSelection_Delete;
    QItemSelectionModel;
    QFrame;
    QAbstractScrollArea;
    QAbstractItemView;
    QTreeView, delete_object QTreeView_Delete;
    QTextEdit, delete_object QTextEdit_Delete;
    QAbstractTextDocumentLayout;
    QTextCursor, delete_value QTextCursor_Delete;
    QHeaderView;
    QPoint, delete_value QPoint_Delete;
    QRect, delete_value QRect_Delete;
    KFormat, delete_value KFormat_Delete;
    QLocale, delete_value QLocale_Delete;
    QDateTime, delete_value QDateTime_Delete;
    QDate, delete_value QDate_Delete;
    QTime, delete_value QTime_Delete;
    QMimeDatabase, delete_value QMimeDatabase_Delete;
    QMimeType, delete_value QMimeType_Delete;
    QMenuBar;
    QMenu;
    QWidgetAction;
    KHamburgerMenu;
    QLabel, delete_object QLabel_Delete;
    KSqueezedTextLabel, delete_object KSqueezedTextLabel_Delete;
    QToolButton, delete_object QToolButton_Delete;
    QAbstractButton;
    KTitleWidget, delete_object KTitleWidget_Delete;
    KMessageWidget, delete_object KMessageWidget_Delete;
    QStackedWidget, delete_object QStackedWidget_Delete;
    QTabWidget, delete_object QTabWidget_Delete;
    QTabBar;
    QLayout;
    QBoxLayout;
    QVBoxLayout;
    QHBoxLayout;
    QLineEdit, delete_object QLineEdit_Delete;
    QAbstractSlider;
    QScrollBar;
    QFont, delete_value QFont_Delete;
    QFontMetricsF, delete_value QFontMetricsF_Delete;
    QAccessibleEvent;
    QAccessibleAnnouncementEvent, delete_value QAccessibleAnnouncementEvent_Delete;
    QAccessibleTableModelChangeEvent, delete_value QAccessibleTableModelChangeEvent_Delete;
    QEvent;
    QInputEvent;
    QKeyEvent, delete_value QKeyEvent_Delete;
    QSinglePointEvent;
    QPointerEvent;
    QWheelEvent;
    QDialog;
    QFileDialog;
    KMessageDialog;
    QDialogButtonBox, delete_object QDialogButtonBox_Delete;
    QDockWidget;
    QScrollArea, delete_object QScrollArea_Delete;
    QPushButton;
    KGuiItem, delete_value KGuiItem_Delete;
    QPixmap, delete_value QPixmap_Delete;
    QSize, delete_value QSize_Delete;
    QStyleOption;
    QStyleOptionViewItem, delete_value QStyleOptionViewItem_Delete;
    KAboutLicense, delete_value KAboutLicense_Delete;
    KPageDialog;
    KConfigDialog;
    KCoreConfigSkeleton;
    QCheckBox, delete_object QCheckBox_Delete;
    QRadioButton, delete_object QRadioButton_Delete;
    QGroupBox, delete_object QGroupBox_Delete;
    QFormLayout;
    QGridLayout;
    KConfigBase;
    KConfig, delete_value KConfig_Delete;
    KConfigGroup, delete_value KConfigGroup_Delete;
    QUrl, delete_value QUrl_Delete;
    QMessageLogger, delete_value QMessageLogger_Delete;
    QDebug, delete_value QDebug_Delete;
    QTimer;
    // Not deletable: it deletes itself once it has finished (`KJob::setAutoDelete`).
    KJob;
    KJobTrackerInterface;
    KAbstractWidgetJobTracker;
    KStatusBarJobTracker;
    KCompositeJob;
    KIO__OpenUrlJob, named "KIO::OpenUrlJob";
    KToolBarPopupAction;
    KPasswordDialog;
    KIO__RenameDialog, named "KIO::RenameDialog";
    KIO__SkipDialog, named "KIO::SkipDialog";
}
