//! `KXmlGuiWindow`, the main window of a KDE application (0004 D1.1).

use std::ffi::c_int;
use std::fmt;
use std::ops::BitOr;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::{KdeQtDeletable, KdeUpcastsTo};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, as_title, lent};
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

    /// None of them.
    pub const NONE: Self = Self(0);

    /// These, and `option` if it is `wanted`.
    #[must_use]
    pub const fn with(self, wanted: bool, option: Self) -> Self {
        if wanted { Self(self.0 | option.0) } else { self }
    }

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
    ///
    /// For tests: a window whose size does not matter. The examples use it too.
    fn setup_gui(&self, ui: KdeUiThread, options: KdeStandardWindowOptions, ui_rc: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive and a KXmlGuiWindow, on its thread; the name is copied.
        unsafe { sys::KXmlGuiWindow_SetupGUI22(self.raw(ui)?.as_ptr(), options.for_abi(), lent(ui_rc)) };
        Ok(())
    }

    /// `setupGUI(const QSize& defaultSize, StandardWindowOptions, const QString& xmlfile)`:
    /// the same for a window that is this large until the user makes it another size.
    fn setup_gui_sized(&self, ui: KdeUiThread, default_size: (i32, i32), options: KdeStandardWindowOptions, ui_rc: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: a new value for us to delete; otherwise as for `setup_gui`.
        unsafe {
            let size: KdeQtOwned<sys::QSize> = KdeQtOwned::from_raw(sys::QSize_New4(default_size.0, default_size.1));
            sys::KXmlGuiWindow_SetupGUI3(self.raw(ui)?.as_ptr(), size.as_ptr(), options.for_abi(), lent(ui_rc));
        }
        Ok(())
    }

    /// `setCaption(const QString&)`: titled after a document; KDE adds the application's
    /// name. Empty: that name alone.
    fn set_caption(&self, ui: KdeUiThread, document: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::KXmlGuiWindow_SetCaption(self.raw(ui)?.as_ptr(), lent(&as_title(document))) };
        Ok(())
    }

    /// An override of `KMainWindow::queryClose()`: `may_close` is asked, however the
    /// closing came about, and `false` leaves the window open. At the end of a session
    /// `false` stops the logging out.
    fn on_close_asked(&self, ui: KdeUiThread, may_close: impl Fn(KdeUiThread) -> bool + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        callback::table(&CLOSE_ASKED).insert(ui, self, OnCloseAsked(Box::new(may_close)))?;
        // SAFETY: alive, on its thread, and made by `KXmlGuiWindow_New2`, the only
        // constructor this crate uses, which makes the overridable subclass.
        unsafe { sys::KXmlGuiWindow_OnQueryClose(raw, query_close) };
        Ok(())
    }

    /// `setSettingsDirty()`: what `Save` remembers of the window has changed. KDE
    /// writes it when the window closes.
    fn settings_changed(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its KMainWindow (upcasts.rs).
        unsafe { sys::KMainWindow_SetSettingsDirty(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `saveAutoSaveSettings()`: writes that now, for the next window to find.
    fn save_settings(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and constructed as the subclass this
        // protected function needs.
        unsafe { sys::KXmlGuiWindow_SaveAutoSaveSettings(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `readEntry(key)` of a group beside the window's own, in the file where `Save`
    /// remembers it. `None`: there is no such entry, or the window remembers nothing.
    fn note(&self, ui: KdeUiThread, group: &str, key: &str) -> Result<Option<String>, KdeQtObjectGone> {
        let Some(notes) = notes_group(ui, self, group)? else { return Ok(None) };
        // SAFETY: alive; returns a string for us to free.
        // readEntry(const QString& key, const QString& aDefault)
        let entry = unsafe { KdeReturnedString::from_raw(sys::KConfigGroup_ReadEntry3(notes.as_ptr(), lent(key), lent(""))) };
        Ok(Some(entry.as_str().into_owned()).filter(|entry| !entry.is_empty()))
    }

    /// `writeEntry(key, value)` there, and `sync()`. `false`: it could not be written.
    fn set_note(&self, ui: KdeUiThread, group: &str, key: &str, value: &str) -> Result<bool, KdeQtObjectGone> {
        let Some(notes) = notes_group(ui, self, group)? else { return Ok(false) };
        // writeEntry(const QString& key, const QString& value)
        // SAFETY: alive; both are copied.
        unsafe {
            sys::KConfigGroup_WriteEntry3(notes.as_ptr(), lent(key), lent(value));
            Ok(sys::KConfigGroup_Sync(notes.as_ptr()))
        }
    }

    /// `deleteEntry(key)` there, and `sync()`: the next [`note`](Self::note) finds none. `false`: it could not be written.
    fn forget_note(&self, ui: KdeUiThread, group: &str, key: &str) -> Result<bool, KdeQtObjectGone> {
        let Some(notes) = notes_group(ui, self, group)? else { return Ok(false) };
        // SAFETY: alive; the key is copied.
        unsafe {
            sys::KConfigGroup_DeleteEntry(notes.as_ptr(), lent(key));
            Ok(sys::KConfigGroup_Sync(notes.as_ptr()))
        }
    }

    /// `KXMLGUIClient::actionCollection()`, where every action of the
    /// application goes, before `setup_gui` (0004 D1.2).
    fn action_collection(&self, ui: KdeUiThread) -> Result<KdeQtParented<sys::KActionCollection>, KdeQtObjectGone> {
        // SAFETY: alive and a KXmlGuiWindow, on its thread. The client makes
        // its collection on demand and deletes it with itself.
        Ok(unsafe { KdeQtParented::from_raw(ui, sys::KXmlGuiWindow_ActionCollection(self.raw(ui)?.as_ptr())) })
    }
}

/// The group `group` of the file that the window's own settings are in.
fn notes_group<H>(ui: KdeUiThread, window: &H, group: &str) -> Result<Option<KdeQtOwned<sys::KConfigGroup>>, KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::KXmlGuiWindow> + ?Sized,
{
    // SAFETY: alive, on its thread, and starts with its KMainWindow (upcasts.rs).
    // `autoSaveConfigGroup` returns a value for us to delete; the KConfig it names is
    // KSharedConfig's, which lives as long as the process. A KConfig starts with its
    // KConfigBase, its only base.
    unsafe {
        let own: KdeQtOwned<sys::KConfigGroup> = KdeQtOwned::from_raw(sys::KMainWindow_AutoSaveConfigGroup(window.raw(ui)?.as_ptr().cast()));
        if !sys::KConfigGroup_IsValid(own.as_ptr()) {
            return Ok(None);
        }
        // KConfigGroup(KConfigBase* master, const QString& group)
        let file: *mut sys::KConfigBase = sys::KConfigGroup_Config(own.as_ptr()).cast();
        Ok(Some(KdeQtOwned::from_raw(sys::KConfigGroup_New2(file, lent(group)))))
    }
}

struct OnCloseAsked(Box<dyn Fn(KdeUiThread) -> bool>);

impl fmt::Debug for OnCloseAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnCloseAsked(…)")
    }
}

thread_local! {
    static CLOSE_ASKED: KdeCallbackState<OnCloseAsked> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn query_close(window: *mut sys::KXmlGuiWindow) -> bool {
    callback::enter("KXmlGuiWindow::queryClose", |ui| {
        callback::state_of::<sys::KXmlGuiWindow, _>(&CLOSE_ASKED, window).is_none_or(|asked| (asked.0)(ui))
    })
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
