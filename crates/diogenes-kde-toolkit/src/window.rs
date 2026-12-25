//! `KXmlGuiWindow`, the main window of a KDE application (0004 D1.1).

use std::ffi::c_int;
use std::ops::BitOr;

use diogenes_kde_qt6c_sys as sys;

use crate::class::{KdeQtDeletable, KdeUpcastsTo};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::lent;
use crate::thread::KdeUiThread;

/// `KXmlGuiWindow::StandardWindowOptions`: which of the things every KDE
/// window has `setup_gui` sets up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeStandardWindowOptions(sys::KXmlGuiWindow__StandardWindowOption);

impl KdeStandardWindowOptions {
    /// The toolbar editor and the menu entry that shows and hides toolbars.
    pub const TOOL_BAR: Self = Self(sys::KXMLGUIWINDOW_STANDARDWINDOWOPTION_TOOLBAR);
    /// The shortcut editor.
    pub const KEYS: Self = Self(sys::KXMLGUIWINDOW_STANDARDWINDOWOPTION_KEYS);
    /// A status bar, and the menu entry that shows and hides it.
    pub const STATUS_BAR: Self = Self(sys::KXMLGUIWINDOW_STANDARDWINDOWOPTION_STATUSBAR);
    /// Size, position and toolbar state remembered in the config file.
    pub const SAVE: Self = Self(sys::KXMLGUIWINDOW_STANDARDWINDOWOPTION_SAVE);
    /// Menus and toolbars built from the `.rc` file, by `createGUI`.
    /// **Without this, `setupGUI` ignores the file name it is given** and
    /// the window has no menus until something calls `createGUI`
    /// (kxmlguiwindow.cpp, `KXmlGuiWindow::setupGUI`).
    pub const CREATE: Self = Self(sys::KXMLGUIWINDOW_STANDARDWINDOWOPTION_CREATE);
    /// All of them.
    pub const DEFAULT: Self = Self(sys::KXMLGUIWINDOW_STANDARDWINDOWOPTION_DEFAULT);

    fn for_abi(self) -> c_int {
        c_int::try_from(self.0).expect("StandardWindowOption's flags are small")
    }
}

impl BitOr for KdeStandardWindowOptions {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// `new KXmlGuiWindow(nullptr)`: a top-level window, hidden.
///
/// It is Qt's from the start, although it has no parent: `KMainWindow` sets
/// `Qt::WA_DeleteOnClose`, so closing it deletes it. One that is never shown
/// and never closed lives until the process ends.
pub fn new_xml_gui_window(ui: KdeUiThread) -> KdeQtParented<sys::KXmlGuiWindow> {
    // SAFETY: the application object exists (`ui`), which a widget needs. The
    // object is new, and its deletion is Qt's affair, as said above.
    unsafe { KdeQtParented::from_raw(ui, sys::KXmlGuiWindow_New2()) }
}

/// `KXmlGuiWindow`'s own methods, and the ones it has from `KXMLGUIClient`,
/// called through the window's own functions because that base is virtual.
pub trait KdeXmlGuiWindowMethods: KdeQtHandle<Class = sys::KXmlGuiWindow> {
    /// `setupGUI(StandardWindowOptions, const QString& xmlfile)`.
    ///
    /// `ui_rc` is a relative name, `<component>ui.rc`, looked up as
    /// `kxmlgui5/<component>/<name>` in the user's and the system's data
    /// directories (0004 D1.3). It is not an error if there is none: the
    /// window then has the standard menus only.
    fn setup_gui(&self, ui: KdeUiThread, options: KdeStandardWindowOptions, ui_rc: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive and a KXmlGuiWindow, on its thread; the name is copied.
        unsafe { sys::KXmlGuiWindow_SetupGUI22(self.raw(ui)?.as_ptr(), options.for_abi(), lent(ui_rc)) };
        Ok(())
    }

    /// `KXMLGUIClient::actionCollection()`, where every action of the
    /// application goes, before `setup_gui` (0004 D1.2).
    fn action_collection(&self, ui: KdeUiThread) -> Result<KdeQtParented<sys::KActionCollection>, KdeQtObjectGone> {
        // SAFETY: alive and a KXmlGuiWindow, on its thread. The client makes
        // its collection on demand and deletes it with itself.
        Ok(unsafe { KdeQtParented::from_raw(ui, sys::KXmlGuiWindow_ActionCollection(self.raw(ui)?.as_ptr())) })
    }
}

/// `QMainWindow`'s methods, on a handle to any main window.
pub trait KdeMainWindowMethods: KdeQtHandle<Class: KdeUpcastsTo<sys::QMainWindow>> {
    /// `QMainWindow::setCentralWidget(QWidget*)`: the window adopts the
    /// widget, and deletes the one it had.
    fn set_central_widget<W>(&self, ui: KdeUiThread, widget: KdeQtOwned<W>) -> Result<KdeQtParented<W>, KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let window = self.raw(ui)?.as_ptr().cast();
        // SAFETY: the window is alive, on its thread, and a QMainWindow at
        // this address; it becomes the widget's parent.
        Ok(unsafe { widget.adopted(ui, |widget| sys::QMainWindow_SetCentralWidget(window, widget.cast())) })
    }
}

impl<H: KdeQtHandle<Class: KdeUpcastsTo<sys::QMainWindow>>> KdeMainWindowMethods for H {}

impl<H: KdeQtHandle<Class = sys::KXmlGuiWindow>> KdeXmlGuiWindowMethods for H {}
