//! What every widget can do.

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::class::{KdeQtClass, KdeUpcastsTo};
use crate::list::KdeReturnedList;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, as_title, lent};
use crate::thread::KdeUiThread;

/// `QWidget`'s methods, on a handle to any widget.
pub trait KdeWidgetMethods: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>> {
    /// `QWidget::show()`
    fn show(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, and a QWidget at this address (`KdeUpcastsTo`), on its thread.
        unsafe { sys::QWidget_Show(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `QWidget::setVisible(bool)`
    fn set_visible(&self, ui: KdeUiThread, visible: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_SetVisible(self.raw(ui)?.as_ptr().cast(), visible) };
        Ok(())
    }

    /// `!QWidget::isHidden()`: whether it is shown as far as it is up to itself, also
    /// before its window is.
    fn is_wanted_visible(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `show`.
        Ok(unsafe { !sys::QWidget_IsHidden(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `QWidget::isActiveWindow()`: whether the keyboard is in its window.
    fn is_active_window(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `show`.
        Ok(unsafe { sys::QWidget_IsActiveWindow(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `show()`, `raise()` and `activateWindow()`: asks for the window to be in front.
    /// Whether it gets there is the compositor's to say. On Wayland it wants the token
    /// that came with the request to open something, which `KDBusService` leaves where
    /// Qt finds it.
    fn bring_to_front(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.show(ui)?;
        // SAFETY: as for `show`, asked anew because showing runs handlers.
        unsafe {
            sys::QWidget_Raise(self.raw(ui)?.as_ptr().cast());
            sys::QWidget_ActivateWindow(self.raw(ui)?.as_ptr().cast());
        }
        Ok(())
    }

    /// `QWidget::setFocus()`
    fn set_focus(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_SetFocus(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `QWidget::setTabOrder(this, next)`: from this one the Tab key leads to that. Both are in one window.
    fn leads_on_to<W>(&self, ui: KdeUiThread, next: &W) -> Result<(), KdeQtObjectGone>
    where
        W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
    {
        // SAFETY: as for `show`, both.
        unsafe { sys::QWidget_SetTabOrder(self.raw(ui)?.as_ptr().cast(), next.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `focusWidget()->hasFocus()`: whether the keyboard is in it or in something inside it.
    fn has_the_keyboard(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `show`; what has the focus in a widget that is alive is alive.
        Ok(unsafe {
            let place = sys::QWidget_FocusWidget(self.raw(ui)?.as_ptr().cast());
            !place.is_null() && sys::QWidget_HasFocus(place)
        })
    }

    /// `QWidget::focusWidget()`: whether anything in it had the keyboard last and is still there.
    fn has_a_place_for_the_keyboard(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `show`.
        Ok(!unsafe { sys::QWidget_FocusWidget(self.raw(ui)?.as_ptr().cast()) }.is_null())
    }

    /// `QWidget::setAccessibleDescription(const QString&)`: what a screen reader says of it beside its name.
    fn set_accessible_description(&self, ui: KdeUiThread, description: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`; the text is copied.
        unsafe { sys::QWidget_SetAccessibleDescription(self.raw(ui)?.as_ptr().cast(), lent(description)) };
        Ok(())
    }

    /// `QAccessible::updateAccessibility` with a `QAccessibleAnnouncementEvent` about it: a screen reader, if there is one,
    /// says this now.
    fn announce(&self, ui: KdeUiThread, message: &str) -> Result<(), KdeQtObjectGone> {
        let object: *mut sys::QObject = self.raw(ui)?.as_ptr().cast();
        // SAFETY: as for `show`; a QWidget starts with its QObject (upcasts.rs). The event is a value for us to delete, is read
        // before the call returns, and starts with its QAccessibleEvent (upcasts.rs).
        unsafe {
            let event: KdeQtOwned<sys::QAccessibleAnnouncementEvent> = KdeQtOwned::from_raw(sys::QAccessibleAnnouncementEvent_New(object, lent(message)));
            sys::QAccessible_UpdateAccessibility(event.as_ptr().cast());
        }
        Ok(())
    }

    /// `QWidget::close()`: asks, and returns whether it closed.
    fn close(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `show`.
        Ok(unsafe { sys::QWidget_Close(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `QObject::deleteLater()`: it is hidden, and goes with all in it once the event loop is
    /// reached.
    fn discard(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.set_visible(ui, false)?;
        // SAFETY: as for `show`; a QWidget starts with its QObject (upcasts.rs).
        unsafe { sys::QObject_DeleteLater(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `QWidget::resize(int w, int h)`, in device-independent pixels.
    ///
    /// For tests: how much of a list is on screen, and that a view hears of a change of its size.
    fn resize(&self, ui: KdeUiThread, width: i32, height: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_Resize(self.raw(ui)?.as_ptr().cast(), width, height) };
        Ok(())
    }

    /// Sends it a `QKeyEvent`, as if this key had been pressed while the keyboard was in it, and returns whether anybody has answered:
    /// `isAccepted()`. Qt offers a key that a widget does not answer to the one around it, up to the window.
    ///
    /// For tests: nobody is there to press it.
    fn press_key(&self, ui: KdeUiThread, key: sys::Qt__Key) -> Result<bool, KdeQtObjectGone> {
        const PRESSED: c_int = sys::QEVENT_TYPE_KEYPRESS as c_int;
        const NO_MODIFIER: c_int = 0;
        let receiver: *mut sys::QObject = self.raw(ui)?.as_ptr().cast();
        // SAFETY: as for `show`; a QWidget starts with its QObject (upcasts.rs). The event is a value for us to delete, which is read before the
        // call returns, and starts with its QEvent (upcasts.rs).
        unsafe {
            let event: KdeQtOwned<sys::QKeyEvent> = KdeQtOwned::from_raw(sys::QKeyEvent_New(PRESSED, key as c_int, NO_MODIFIER));
            sys::QCoreApplication_SendEvent(receiver, event.as_ptr().cast());
            Ok(sys::QEvent_IsAccepted(event.as_ptr().cast()))
        }
    }

    /// `KAcceleratorManager::manage(widget)`: gives everything in it that can have an access key one, no letter twice, and keeps those
    /// that are there.
    fn share_out_access_keys(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::KAcceleratorManager_Manage(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `QWidget::setMinimumWidth(int)`
    fn set_least_width(&self, ui: KdeUiThread, width: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_SetMinimumWidth(self.raw(ui)?.as_ptr().cast(), width) };
        Ok(())
    }

    /// `QWidget::setMinimumHeight(int)`: 0 for what is in it to say.
    fn set_least_height(&self, ui: KdeUiThread, height: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_SetMinimumHeight(self.raw(ui)?.as_ptr().cast(), height) };
        Ok(())
    }

    /// `QWidget::setFixedHeight(int)`: for one that is there for the room it takes.
    fn set_fixed_height(&self, ui: KdeUiThread, height: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_SetFixedHeight(self.raw(ui)?.as_ptr().cast(), height) };
        Ok(())
    }

    /// `QWidget::width()`, in device-independent pixels, without a window's frame.
    ///
    /// For tests: whether the compositor has let a window keep the size it was given.
    fn width(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: as for `show`.
        Ok(unsafe { sys::QWidget_Width(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `QWidget::setWindowTitle(const QString&)`, as it is
    fn set_window_title(&self, ui: KdeUiThread, title: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`; the title is copied.
        unsafe { sys::QWidget_SetWindowTitle(self.raw(ui)?.as_ptr().cast(), lent(&as_title(title))) };
        Ok(())
    }

    /// `QWidget::windowTitle()`, as it reads: without what the platform adds.
    ///
    /// For tests: that a window is named after the tab it shows.
    fn window_title(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: as for `show`; returns a string for us to free.
        let title = unsafe { KdeReturnedString::from_raw(sys::QWidget_WindowTitle(self.raw(ui)?.as_ptr().cast())) };
        // Two are one that is shown, and one alone is the place of a mark that is not there.
        Ok(title.as_str().split("[*][*]").map(|part| part.replace("[*]", "")).collect::<Vec<_>>().join("[*]"))
    }
}

impl<H: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>> KdeWidgetMethods for H {}

/// The measures of its font, once the style has had its say in that (`ensurePolished`).
///
/// # Safety
///
/// The widget is alive, on its thread.
pub(crate) unsafe fn measures_of_its_font(widget: *const sys::QWidget) -> KdeQtOwned<sys::QFontMetricsF> {
    // SAFETY: the caller's promise. The font is the widget's own, and is copied; the measures are a value for us to delete.
    unsafe {
        sys::QWidget_EnsurePolished(widget);
        KdeQtOwned::from_raw(sys::QFontMetricsF_New(sys::QWidget_Font(widget)))
    }
}

/// As many as have room for all of it.
pub(crate) fn whole_pixels(width: f64) -> i32 {
    width.ceil() as i32
}

/// Whether an event of this `QEvent::Type` tells a widget that texts have another width in it now.
pub(crate) fn changes_the_look(event: c_int) -> bool {
    [sys::QEVENT_TYPE_FONTCHANGE, sys::QEVENT_TYPE_STYLECHANGE, sys::QEVENT_TYPE_LOCALECHANGE].into_iter().any(|kind| event == kind as c_int)
}

/// `findChildren<D>()`: every object of this class below that one, however deep and whether or not it is hidden.
pub(crate) fn every_below<D>(ui: KdeUiThread, object: &KdeQtParented<sys::QObject>) -> Result<Vec<KdeQtParented<D>>, KdeQtObjectGone>
where
    D: KdeQtClass + KdeUpcastsTo<sys::QObject>,
{
    // SAFETY: alive, on its thread; the list is ours to free, and what is in it is not.
    let children: KdeReturnedList<sys::QObject> = unsafe { KdeReturnedList::from_raw(sys::QObject_Children(object.as_ptr_now(ui)?)) };
    let mut found = Vec::new();
    for child in children.pointers() {
        // SAFETY: a child that Qt has just named, alive, on its thread.
        let child = unsafe { KdeQtParented::<sys::QObject>::from_raw(ui, *child) };
        found.extend(child.downcast::<D>(ui)?);
        found.extend(every_below::<D>(ui, &child)?);
    }
    Ok(found)
}
