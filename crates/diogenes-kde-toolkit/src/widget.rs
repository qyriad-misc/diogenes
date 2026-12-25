//! What every widget can do.

use diogenes_kde_qt6c_sys as sys;

use crate::class::KdeUpcastsTo;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone};
use crate::string::lent;
use crate::thread::KdeUiThread;

/// `QWidget`'s methods, on a handle to any widget.
pub trait KdeWidgetMethods: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>> {
    /// `QWidget::show()`
    fn show(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, and a QWidget at this address (`KdeUpcastsTo`), on its thread.
        unsafe { sys::QWidget_Show(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `QWidget::close()`: asks, and returns whether it closed.
    fn close(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `show`.
        Ok(unsafe { sys::QWidget_Close(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `QWidget::resize(int w, int h)`, in device-independent pixels.
    fn resize(&self, ui: KdeUiThread, width: i32, height: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`.
        unsafe { sys::QWidget_Resize(self.raw(ui)?.as_ptr().cast(), width, height) };
        Ok(())
    }

    /// `QWidget::setWindowTitle(const QString&)`
    fn set_window_title(&self, ui: KdeUiThread, title: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `show`; the title is copied.
        unsafe { sys::QWidget_SetWindowTitle(self.raw(ui)?.as_ptr().cast(), lent(title)) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>> KdeWidgetMethods for H {}
