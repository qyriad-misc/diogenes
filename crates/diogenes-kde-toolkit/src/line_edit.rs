//! `QLineEdit`: a line that somebody types in.

use std::ffi::c_char;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned};
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;

/// `new QLineEdit()` with this placeholder text, and with a button in it that empties it while there is something in it.
pub fn new_line_edit(ui: KdeUiThread, placeholder: &str) -> KdeQtOwned<sys::QLineEdit> {
    // SAFETY: the application object exists (`ui`); a new object without a parent. Then alive, on its thread; the text is copied.
    unsafe {
        let line: KdeQtOwned<sys::QLineEdit> = KdeQtOwned::from_raw_object(ui, sys::QLineEdit_New2());
        sys::QLineEdit_SetPlaceholderText(line.as_ptr(), lent(placeholder));
        sys::QLineEdit_SetClearButtonEnabled(line.as_ptr(), true);
        line
    }
}

/// `QLineEdit`'s methods.
pub trait KdeLineEditMethods: KdeQtHandle<Class = sys::QLineEdit> {
    /// `text()`
    fn line_text(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::QLineEdit_Text(self.raw(ui)?.as_ptr())) };
        Ok(text.as_str().into_owned())
    }

    /// `setText(const QString&)`. Runs what [`on_text_changed`](Self::on_text_changed) registered, if it is another.
    fn set_line_text(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::QLineEdit_SetText(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `selectAll()`: what is typed next takes the place of it all.
    fn select_line(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QLineEdit_SelectAll(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// Runs `changed` whenever its text is another, whoever changed it: `textChanged`. It reads the new one with
    /// [`line_text`](Self::line_text).
    fn on_text_changed(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&TEXT_CHANGED);
        let already_connected = table.get::<sys::QLineEdit>(raw).is_some();
        table.insert(ui, self, OnLineEvent(Box::new(changed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QLineEdit_Connect_TextChanged(raw, text_changed) };
        }
        Ok(())
    }

    /// Runs `pressed` when Return or Enter is pressed in it: `returnPressed`.
    fn on_return_pressed(&self, ui: KdeUiThread, pressed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&RETURN_PRESSED);
        let already_connected = table.get::<sys::QLineEdit>(raw).is_some();
        table.insert(ui, self, OnLineEvent(Box::new(pressed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QLineEdit_Connect_ReturnPressed(raw, return_pressed) };
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QLineEdit>> KdeLineEditMethods for H {}

struct OnLineEvent(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnLineEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnLineEvent(…)")
    }
}

thread_local! {
    static TEXT_CHANGED: KdeCallbackState<OnLineEvent> = const { KdeCallbackState::new() };
    static RETURN_PRESSED: KdeCallbackState<OnLineEvent> = const { KdeCallbackState::new() };
}

/// The text it is passed ends at the first NUL, and so is not used.
unsafe extern "C" fn text_changed(line: *mut sys::QLineEdit, _text: *const c_char) {
    callback::enter("the slot of QLineEdit::textChanged", |ui| {
        if let Some(changed) = callback::state_of::<sys::QLineEdit, _>(&TEXT_CHANGED, line) {
            (changed.0)(ui);
        }
    });
}

unsafe extern "C" fn return_pressed(line: *mut sys::QLineEdit) {
    callback::enter("the slot of QLineEdit::returnPressed", |ui| {
        if let Some(pressed) = callback::state_of::<sys::QLineEdit, _>(&RETURN_PRESSED, line) {
            (pressed.0)(ui);
        }
    });
}
