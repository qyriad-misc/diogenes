//! The menu bar, its menus, and the `KHamburgerMenu` that stands in for it.

use std::fmt;
use std::ptr;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::KdeUpcastsTo;
use crate::list::KdeReturnedList;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::lent;
use crate::tabs::KdeScreenPlace;
use crate::thread::KdeUiThread;

/// The menus of a window that KXmlGui has built.
pub trait KdeWindowMenuMethods: KdeQtHandle<Class = sys::KXmlGuiWindow> {
    /// `menuBar()`: makes one if the window has none.
    fn menu_bar(&self, ui: KdeUiThread) -> Result<KdeQtParented<sys::QMenuBar>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its QMainWindow (upcasts.rs),
        // which owns the menu bar.
        Ok(unsafe { KdeQtParented::from_raw(ui, sys::QMainWindow_MenuBar(self.raw(ui)?.as_ptr().cast())) })
    }

    /// `guiFactory()->container(name, nullptr)`, if that is a menu: one of the `.rc`
    /// files' `<Menu>`s by its name. `None`: there is none now, because nothing is in
    /// it, or `setup_gui` has not been called.
    ///
    /// Ask again rather than keep it: KXmlGui makes all menus anew when the user has
    /// edited a toolbar.
    fn menu_named(&self, ui: KdeUiThread, name: &str) -> Result<Option<KdeQtParented<sys::QMenu>>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread. Without a client it looks at every client's.
        let container = unsafe {
            let factory = sys::KXmlGuiWindow_GuiFactory(self.raw(ui)?.as_ptr());
            if factory.is_null() {
                return Ok(None);
            }
            sys::KXMLGUIFactory_Container(factory, lent(name), ptr::null_mut())
        };
        if container.is_null() {
            return Ok(None);
        }
        // SAFETY: a container of the factory's is alive, and the window's to delete.
        unsafe { KdeQtParented::<sys::QWidget>::from_raw(ui, container) }.downcast(ui)
    }
}

impl<H: KdeQtHandle<Class = sys::KXmlGuiWindow>> KdeWindowMenuMethods for H {}

/// `new QMenu(parent)`
pub fn new_menu<W>(ui: KdeUiThread, parent: &W) -> Result<KdeQtParented<sys::QMenu>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    // SAFETY: alive, on its thread, and a QWidget at this address; it owns the menu.
    Ok(unsafe { KdeQtParented::from_raw(ui, sys::QMenu_New(parent.raw(ui)?.as_ptr().cast())) })
}

/// `QMenu`'s methods.
pub trait KdeMenuMethods: KdeQtHandle<Class = sys::QMenu> {
    /// `clear()`: deletes the actions that are the menu's own and shown nowhere else;
    /// the others only leave it.
    fn clear(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QMenu_Clear(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `addAction(action)`: which stays whose it was.
    fn add_action<A: KdeQtHandle<Class = sys::QAction>>(&self, ui: KdeUiThread, action: &A) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread; a QMenu starts with its QWidget (upcasts.rs).
        unsafe { sys::QWidget_AddAction(self.raw(ui)?.as_ptr().cast(), action.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `addAction(QIcon::fromTheme(icon), text)`: an item of the menu's own, which
    /// [`clear`](Self::clear) deletes. `&` stands before its access key.
    fn add_item(&self, ui: KdeUiThread, text: &str, icon: Option<&str>) -> Result<KdeQtParented<sys::QAction>, KdeQtObjectGone> {
        let menu: *mut sys::QWidget = self.raw(ui)?.as_ptr().cast();
        // SAFETY: alive, on its thread, and a QMenu starts with its QWidget (upcasts.rs), which is
        // the new action's parent. The icon is a value for us to delete, and is copied.
        unsafe {
            let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(match icon {
                Some(name) => sys::QIcon_FromTheme(lent(name)),
                None => sys::QIcon_New(),
            });
            // addAction(const QIcon& icon, const QString& text)
            Ok(KdeQtParented::from_raw(ui, sys::QWidget_AddAction3(menu, icon.as_ptr(), lent(text))))
        }
    }

    /// `addAction(text)` and `setCheckable(true)`: an item of the menu's own, as for [`add_item`](Self::add_item), with a
    /// check mark while it is so.
    fn add_check_item(&self, ui: KdeUiThread, text: &str, is_so: bool) -> Result<KdeQtParented<sys::QAction>, KdeQtObjectGone> {
        let item = self.add_item(ui, text, None)?;
        let action = item.raw(ui)?.as_ptr();
        // SAFETY: just made, on this thread.
        unsafe {
            sys::QAction_SetCheckable(action, true);
            sys::QAction_SetChecked(action, is_so);
        }
        Ok(item)
    }

    /// `popup(place)`: shows it there and returns; what is chosen in it is triggered later.
    fn popup(&self, ui: KdeUiThread, KdeScreenPlace { x, y }: KdeScreenPlace) -> Result<(), KdeQtObjectGone> {
        let menu = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread; the point is a value for us to delete, and is copied.
        unsafe {
            // QPoint(int xpos, int ypos)
            let place: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QPoint_New4(x, y));
            sys::QMenu_Popup(menu, place.as_ptr());
        }
        Ok(())
    }

    /// `addSeparator()`
    fn add_separator(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the action returned is the menu's.
        unsafe { sys::QMenu_AddSeparator(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `addMenu(menu)`: which stays whose it was, and where else it is.
    fn add_submenu<M: KdeQtHandle<Class = sys::QMenu>>(&self, ui: KdeUiThread, menu: &M) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread; the action returned is the submenu's.
        unsafe { sys::QMenu_AddMenu(self.raw(ui)?.as_ptr(), menu.raw(ui)?.as_ptr()) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QMenu>> KdeMenuMethods for H {}

/// `KHamburgerMenu`'s methods. The action that `add_standard_action` makes for
/// `KStandardAction::HamburgerMenu` is one: [`KdeQtParented::downcast`].
///
/// It shows itself on its toolbar while the menu bar it was given is hidden.
pub trait KdeHamburgerMenuMethods: KdeQtHandle<Class = sys::KHamburgerMenu> {
    /// `setMenuBar(menuBar)`
    fn stand_in_for<B: KdeQtHandle<Class = sys::QMenuBar>>(&self, ui: KdeUiThread, menu_bar: &B) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread. It keeps a guarded pointer.
        unsafe { sys::KHamburgerMenu_SetMenuBar(self.raw(ui)?.as_ptr(), menu_bar.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `setShowMenuBarAction(action)`: what in it brings the menu bar back.
    fn set_show_menu_bar_action<A: KdeQtHandle<Class = sys::QAction>>(&self, ui: KdeUiThread, action: &A) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread. It keeps a guarded pointer.
        unsafe { sys::KHamburgerMenu_SetShowMenuBarAction(self.raw(ui)?.as_ptr(), action.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `setMenu(menu)` (S3): what it shows, beside what it adds by itself (Help, and "More"
    /// with everything else in the menu bar).
    fn set_menu<M: KdeQtHandle<Class = sys::QMenu>>(&self, ui: KdeUiThread, menu: &M) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread; a KHamburgerMenu starts with its
        // QAction (upcasts.rs), which does not own the menu and forgets one that is
        // destroyed.
        unsafe { sys::dio_kde_action_set_menu(self.raw(ui)?.as_ptr().cast(), menu.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `insertIntoMenuBefore(menu, …)`: is the first entry of `menu` from now on, with all it
    /// has, whenever neither its button nor the menu bar can be seen. For a context menu, as Ark
    /// has it: the way back for somebody who has hidden both. Once for each menu.
    fn lead_menu<M: KdeQtHandle<Class = sys::QMenu>>(&self, ui: KdeUiThread, menu: &M) -> Result<(), KdeQtObjectGone> {
        let menu = menu.raw(ui)?.as_ptr();
        // SAFETY: both alive, on their thread; a QMenu starts with its QWidget (upcasts.rs). What
        // is inserted is the hamburger menu's.
        unsafe {
            let entries: KdeReturnedList<sys::QAction> = KdeReturnedList::from_raw(sys::QWidget_Actions(menu.cast()));
            let first = entries.pointers().first().map_or(ptr::null_mut(), |first| *first);
            sys::KHamburgerMenu_InsertIntoMenuBefore(self.raw(ui)?.as_ptr(), menu, first);
        }
        Ok(())
    }

    /// `aboutToShowMenu()`: runs `fill` before the menu is shown, which is when to fill
    /// it.
    fn on_about_to_show_menu(&self, ui: KdeUiThread, fill: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&ABOUT_TO_SHOW);
        let already_connected = table.get::<sys::KHamburgerMenu>(raw).is_some();
        table.insert(ui, self, OnAboutToShow(Box::new(fill)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::KHamburgerMenu_Connect_AboutToShowMenu(raw, about_to_show_menu) };
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KHamburgerMenu>> KdeHamburgerMenuMethods for H {}

struct OnAboutToShow(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnAboutToShow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnAboutToShow(…)")
    }
}

thread_local! {
    static ABOUT_TO_SHOW: KdeCallbackState<OnAboutToShow> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn about_to_show_menu(menu: *mut sys::KHamburgerMenu) {
    callback::enter("the slot of KHamburgerMenu::aboutToShowMenu", |ui| {
        if let Some(fill) = callback::state_of::<sys::KHamburgerMenu, _>(&ABOUT_TO_SHOW, menu) {
            (fill.0)(ui);
        }
    });
}

