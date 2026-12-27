//! `QTabWidget`: several pages in one window, each with a tab (0021 item 2).

use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::{KdeQtClass, KdeQtDeletable, KdeUpcastsTo};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::page::refuse_a_circle;
use crate::string::{KdeReturnedString, lent, never_taken_for_markup};
use crate::thread::KdeUiThread;
use crate::tree_view::KdeTextElideMode;

/// `new QTabWidget()`, without a page.
pub fn new_tab_widget(ui: KdeUiThread) -> KdeQtOwned<sys::QTabWidget> {
    // SAFETY: the application object exists (`ui`); a new object without a parent.
    unsafe { KdeQtOwned::from_raw_object(ui, sys::QTabWidget_New2()) }
}

/// `QTabWidget`'s methods. A tab is counted from 0, and has another number once the user has
/// moved it or one before it has gone: ask [`tab_of`](Self::tab_of) for the number of a page
/// each time.
pub trait KdeTabWidgetMethods: KdeQtHandle<Class = sys::QTabWidget> {
    /// `setDocumentMode(bool)`: no frame around the page, for one that is the window's content.
    fn set_document_mode(&self, ui: KdeUiThread, is_document: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTabWidget_SetDocumentMode(self.raw(ui)?.as_ptr(), is_document) };
        Ok(())
    }

    /// `setTabBarAutoHide(bool)`: no tabs are shown while there is one page.
    fn set_tab_bar_auto_hide(&self, ui: KdeUiThread, hides: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QTabWidget_SetTabBarAutoHide(self.raw(ui)?.as_ptr(), hides) };
        Ok(())
    }

    /// Takes the tabs' widget itself out of what the Tab key goes through, and leaves the bar in: `setFocusProxy(nullptr)`, `setFocusPolicy(Qt::NoFocus)`.
    ///
    /// Qt has the bar for its proxy. While [that is hidden](Self::set_tab_bar_auto_hide) the keyboard goes to the widget, from there to a bar that cannot take it,
    /// and so stays where it was: nothing behind the tabs is ever reached.
    fn let_tab_go_past_a_hidden_bar(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        const NO_FOCUS: c_int = sys::QT_FOCUSPOLICY_NOFOCUS as c_int;
        let tabs = self.raw(ui)?.as_ptr().cast();
        // SAFETY: as above, and a QTabWidget starts with its QWidget (upcasts.rs). In this order: a policy goes on to a proxy.
        unsafe {
            sys::QWidget_SetFocusProxy(tabs, std::ptr::null_mut());
            sys::QWidget_SetFocusPolicy(tabs, NO_FOCUS);
        }
        Ok(())
    }

    /// `setMovable(bool)`: the user can drag tabs into another order.
    fn set_movable(&self, ui: KdeUiThread, is_movable: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QTabWidget_SetMovable(self.raw(ui)?.as_ptr(), is_movable) };
        Ok(())
    }

    /// `setElideMode(mode)`: where a tab's text is cut if there is no room for all of them. Without it the style decides, and Breeze cuts none: a
    /// tab is then as wide as its text, wider than the window too.
    fn set_tab_elide(&self, ui: KdeUiThread, elide: KdeTextElideMode) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QTabWidget_SetElideMode(self.raw(ui)?.as_ptr(), elide.mode()) };
        Ok(())
    }

    /// `KAcceleratorManager::setNoAccel(tabBar())`: KDE makes no letter of a tab's text a key with Alt. Dolphin says it of the tabs' widget, and so of
    /// what is on its pages too; here the buttons on those keep their keys.
    fn give_tabs_no_access_keys(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above; the bar is a child of the widget's, and starts with its QWidget (upcasts.rs). KDE keeps its address to compare
        // with others, also when it is gone, and never follows it.
        unsafe { sys::KAcceleratorManager_SetNoAccel(sys::QTabWidget_TabBar(self.raw(ui)?.as_ptr()).cast()) };
        Ok(())
    }

    /// `setTabsClosable(bool)`: each tab has a button for it, which asks
    /// ([`on_tab_close_asked`](Self::on_tab_close_asked)) and closes nothing.
    fn set_tabs_closable(&self, ui: KdeUiThread, are_closable: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QTabWidget_SetTabsClosable(self.raw(ui)?.as_ptr(), are_closable) };
        Ok(())
    }

    /// `addTab(page, QString())`: the last tab, whose page the widget adopts. It is shown if it is
    /// the only one.
    ///
    /// # Panics
    ///
    /// If the tab widget is somewhere inside `page`.
    fn add_tab<W>(&self, ui: KdeUiThread, page: KdeQtOwned<W>) -> Result<KdeQtParented<W>, KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let tabs = self.raw(ui)?.as_ptr();
        // SAFETY: both alive, on their thread; a QTabWidget starts with its QWidget (upcasts.rs).
        unsafe { refuse_a_circle(page.as_ptr().cast(), tabs.cast()) };
        // SAFETY: alive, on its thread; the widget the tabs have for their pages becomes the parent.
        Ok(unsafe {
            page.adopted(ui, |page| {
                sys::QTabWidget_AddTab(tabs, page.cast(), lent(""));
            })
        })
    }

    /// Has `page`, which is a tab of `other`, as the last tab here, just as it is:
    /// `other->removeTab(…)`, which deletes nothing, and `addTab(page, QString())`. All that is
    /// inside it stays what and where it was, handles to it too.
    ///
    /// # Panics
    ///
    /// If this tab widget is somewhere inside `page`.
    fn take_tab_from<T, W>(&self, ui: KdeUiThread, other: &T, page: &KdeQtParented<W>) -> Result<(), KdeQtObjectGone>
    where
        T: KdeQtHandle<Class = sys::QTabWidget>,
        W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let tabs = self.raw(ui)?.as_ptr();
        // SAFETY: as for `add_tab`.
        unsafe { refuse_a_circle(page.raw(ui)?.as_ptr().cast(), tabs.cast()) };
        if let Some(tab) = other.tab_of(ui, page)? {
            // SAFETY: alive, on its thread. The page stays a child of what `other` had it in.
            unsafe { sys::QTabWidget_RemoveTab(other.raw(ui)?.as_ptr(), number(tab)) };
        }
        // SAFETY: each asked anew, because removing ran handlers; this one's becomes the parent.
        unsafe { sys::QTabWidget_AddTab(self.raw(ui)?.as_ptr(), page.raw(ui)?.as_ptr().cast(), lent("")) };
        Ok(())
    }

    /// `removeTab(…)`, and `page->deleteLater()`: it goes when the event loop is reached, as
    /// with [`remove_page`](crate::KdeStackedWidgetMethods::remove_page).
    fn remove_tab<W>(&self, ui: KdeUiThread, page: &KdeQtParented<W>) -> Result<(), KdeQtObjectGone>
    where
        W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        if let Some(tab) = self.tab_of(ui, page)? {
            // SAFETY: both alive, on their thread. The page is Qt's to delete (`KdeQtParented`),
            // and is deleted from the event loop; asked anew, because removing ran handlers.
            unsafe {
                sys::QTabWidget_RemoveTab(self.raw(ui)?.as_ptr(), number(tab));
                sys::QObject_DeleteLater(page.raw(ui)?.as_ptr().cast());
            }
        }
        Ok(())
    }

    /// `indexOf(page)`. `None`: it is no page of these.
    fn tab_of<W>(&self, ui: KdeUiThread, page: &W) -> Result<Option<usize>, KdeQtObjectGone>
    where
        W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
    {
        // SAFETY: both alive, on their thread, and the page a QWidget at this address.
        let tab = unsafe { sys::QTabWidget_IndexOf(self.raw(ui)?.as_ptr(), page.raw(ui)?.as_ptr().cast()) };
        Ok(usize::try_from(tab).ok())
    }

    /// `count()`
    fn tab_count(&self, ui: KdeUiThread) -> Result<usize, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        let count = unsafe { sys::QTabWidget_Count(self.raw(ui)?.as_ptr()) };
        Ok(usize::try_from(count).unwrap_or_default())
    }

    /// `currentIndex()`: the tab whose page is shown. `None`: there is none.
    fn current_tab(&self, ui: KdeUiThread) -> Result<Option<usize>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        let tab = unsafe { sys::QTabWidget_CurrentIndex(self.raw(ui)?.as_ptr()) };
        Ok(usize::try_from(tab).ok())
    }

    /// `setCurrentIndex(tab)`: nothing happens if there is no such tab.
    fn show_tab(&self, ui: KdeUiThread, tab: usize) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QTabWidget_SetCurrentIndex(self.raw(ui)?.as_ptr(), number(tab)) };
        Ok(())
    }

    /// `setTabText(tab, text)`, as it is: an `&` in it is one, and makes no access key.
    fn set_tab_text(&self, ui: KdeUiThread, tab: usize, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::QTabWidget_SetTabText(self.raw(ui)?.as_ptr(), number(tab), lent(&text.replace('&', "&&"))) };
        Ok(())
    }

    /// `tabText(tab)`: what [`set_tab_text`](Self::set_tab_text) was given.
    ///
    /// For tests: which document each tab is said to be of.
    fn tab_text(&self, ui: KdeUiThread, tab: usize) -> Result<String, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::QTabWidget_TabText(self.raw(ui)?.as_ptr(), number(tab))) };
        Ok(text.as_str().replace("&&", "&"))
    }

    /// `setTabToolTip(tab, tip)`, as it is. `QToolTip` reads markup where it finds any, and Qt gives the same text to a screen reader as the
    /// tab's description, which it does not read as markup and for which it has nothing else (`QAccessibleTabButton::text`). So neither
    /// finds any.
    fn set_tab_tool_tip(&self, ui: KdeUiThread, tab: usize, tip: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_tab_text`.
        unsafe { sys::QTabWidget_SetTabToolTip(self.raw(ui)?.as_ptr(), number(tab), lent(&never_taken_for_markup(tip))) };
        Ok(())
    }

    /// `tabToolTip(tab)`, which is also what a screen reader is given as the tab's description.
    ///
    /// For tests: that all of a name is there of which the tab has a part.
    fn tab_tool_tip(&self, ui: KdeUiThread, tab: usize) -> Result<String, KdeQtObjectGone> {
        // SAFETY: as for `tab_text`.
        let tip = unsafe { KdeReturnedString::from_raw(sys::QTabWidget_TabToolTip(self.raw(ui)?.as_ptr(), number(tab))) };
        Ok(tip.as_str().into_owned())
    }

    /// Runs `changed` after another page is shown than before, whoever has brought that about,
    /// or none any more: `currentChanged`. A widget has one; another replaces it.
    ///
    /// Moving the tab that is shown says it too, for the number has changed.
    fn on_current_tab_changed(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&CURRENT_CHANGED);
        let already_connected = table.get::<sys::QTabWidget>(raw).is_some();
        table.insert(ui, self, OnCurrentChanged(Box::new(changed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QTabWidget_Connect_CurrentChanged(raw, current_changed) };
        }
        Ok(())
    }

    /// Runs `asked` with the tab whose button was pressed: `tabCloseRequested`. A widget has
    /// one; another replaces it.
    fn on_tab_close_asked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, usize) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&CLOSE_ASKED);
        let already_connected = table.get::<sys::QTabWidget>(raw).is_some();
        table.insert(ui, self, OnTabCloseAsked(Box::new(asked)))?;
        if !already_connected {
            // SAFETY: as above.
            unsafe { sys::QTabWidget_Connect_TabCloseRequested(raw, tab_close_requested) };
        }
        Ok(())
    }

    /// `tabCloseRequested(tab)`: as if its button had been pressed.
    ///
    /// For tests: nobody is there to press it.
    fn ask_to_close_tab(&self, ui: KdeUiThread, tab: usize) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a signal may be emitted by anybody.
        unsafe { sys::QTabWidget_TabCloseRequested(self.raw(ui)?.as_ptr(), number(tab)) };
        Ok(())
    }

    /// Runs `asked` when a menu is asked for on a tab, with that tab and the place on the
    /// screen: `customContextMenuRequested` of `tabBar()`, which then shows none by itself. A
    /// widget has one; another replaces it.
    fn on_tab_menu_asked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, usize, KdeScreenPlace) + 'static) -> Result<(), KdeQtObjectGone> {
        const CUSTOM: c_int = sys::QT_CONTEXTMENUPOLICY_CUSTOMCONTEXTMENU as c_int;
        // SAFETY: alive, on its thread; the bar is a child of the widget's.
        let bar: KdeQtParented<sys::QTabBar> = unsafe { KdeQtParented::from_raw(ui, sys::QTabWidget_TabBar(self.raw(ui)?.as_ptr())) };
        let raw = bar.as_ptr_now(ui)?;
        let table = callback::table(&MENU_ASKED);
        let already_connected = table.get::<sys::QTabBar>(raw).is_some();
        table.insert(ui, &bar, OnTabMenuAsked(Box::new(asked)))?;
        if !already_connected {
            // SAFETY: alive, on its thread, and starts with its QWidget (upcasts.rs); the slot
            // captures nothing.
            unsafe {
                sys::QWidget_SetContextMenuPolicy(raw.cast(), CUSTOM);
                sys::QWidget_Connect_CustomContextMenuRequested(raw.cast(), menu_requested);
            }
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QTabWidget>> KdeTabWidgetMethods for H {}

/// A point of the screen, as Qt counts, for [`popup`](crate::KdeMenuMethods::popup). On
/// Wayland it means something only in relation to a window of the same program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeScreenPlace {
    pub x: i32,
    pub y: i32,
}

impl KdeScreenPlace {
    /// `viewport()->mapToGlobal(place)`: where on the screen a point is that a scroll area has named.
    ///
    /// # Safety
    ///
    /// Both are alive, on this thread.
    pub(crate) unsafe fn of_viewport(area: *mut sys::QAbstractScrollArea, place: *const sys::QPoint) -> Self {
        // SAFETY: the caller's promise; a scroll area always has a viewport. `mapToGlobal` returns a value for us to delete.
        unsafe {
            let on_screen: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QWidget_MapToGlobal2(sys::QAbstractScrollArea_Viewport(area), place));
            Self { x: sys::QPoint_X(on_screen.as_ptr()), y: sys::QPoint_Y(on_screen.as_ptr()) }
        }
    }
}

fn number(tab: usize) -> c_int {
    c_int::try_from(tab).unwrap_or(c_int::MAX)
}

struct OnCurrentChanged(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnCurrentChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnCurrentChanged(…)")
    }
}

struct OnTabCloseAsked(Box<dyn Fn(KdeUiThread, usize)>);

impl fmt::Debug for OnTabCloseAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnTabCloseAsked(…)")
    }
}

struct OnTabMenuAsked(Box<dyn Fn(KdeUiThread, usize, KdeScreenPlace)>);

impl fmt::Debug for OnTabMenuAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnTabMenuAsked(…)")
    }
}

thread_local! {
    static CURRENT_CHANGED: KdeCallbackState<OnCurrentChanged> = const { KdeCallbackState::new() };
    static CLOSE_ASKED: KdeCallbackState<OnTabCloseAsked> = const { KdeCallbackState::new() };
    static MENU_ASKED: KdeCallbackState<OnTabMenuAsked> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn current_changed(tabs: *mut sys::QTabWidget, _tab: c_int) {
    callback::enter("the slot of QTabWidget::currentChanged", |ui| {
        if let Some(changed) = callback::state_of::<sys::QTabWidget, _>(&CURRENT_CHANGED, tabs) {
            (changed.0)(ui);
        }
    });
}

unsafe extern "C" fn tab_close_requested(tabs: *mut sys::QTabWidget, tab: c_int) {
    callback::enter("the slot of QTabWidget::tabCloseRequested", |ui| {
        if let (Some(asked), Ok(tab)) = (callback::state_of::<sys::QTabWidget, _>(&CLOSE_ASKED, tabs), usize::try_from(tab)) {
            (asked.0)(ui, tab);
        }
    });
}

unsafe extern "C" fn menu_requested(bar: *mut sys::QWidget, place: *mut sys::QPoint) {
    callback::enter("the slot of QTabBar::customContextMenuRequested", |ui| {
        // Only `on_tab_menu_asked` connects this, to tab bars.
        let bar: *mut sys::QTabBar = bar.cast();
        let Some(asked) = callback::state_of::<sys::QTabBar, _>(&MENU_ASKED, bar) else { return };
        // SAFETY: Qt passes the bar that was asked, alive, and a point that outlives this call.
        // `mapToGlobal` returns a value for us to delete.
        let (tab, on_screen) = unsafe {
            let on_screen: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QWidget_MapToGlobal2(bar.cast(), place));
            let on_screen = KdeScreenPlace { x: sys::QPoint_X(on_screen.as_ptr()), y: sys::QPoint_Y(on_screen.as_ptr()) };
            (sys::QTabBar_TabAt(bar, place), on_screen)
        };
        // Beside the tabs there is nothing to offer.
        if let Ok(tab) = usize::try_from(tab) {
            (asked.0)(ui, tab, on_screen);
        }
    });
}
