//! What every `QDialog` here has in common: it is shown now and answers later.

use std::cell::Cell;
use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::KdeUpcastsTo;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{as_title, lent};
use crate::thread::KdeUiThread;
use crate::widget::KdeWidgetMethods as _;

/// The window a dialog belongs to. `None`: it belongs to none and is a window by itself.
pub type KdeDialogParent<'a> = Option<&'a KdeQtParented<sys::QWidget>>;

/// What is given to a dialog's constructor.
pub(crate) fn parent_pointer(ui: KdeUiThread, parent: KdeDialogParent<'_>) -> Result<*mut sys::QWidget, KdeQtObjectGone> {
    parent.map_or(Ok(std::ptr::null_mut()), |parent| parent.as_ptr_now(ui))
}

/// `new QDialog(parent)` with this title, not shown: for what is only to be read. It deletes itself once it has closed.
pub fn new_dialog_to_read<W>(ui: KdeUiThread, parent: &W, title: &str) -> Result<KdeQtParented<sys::QDialog>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    const DELETE_ON_CLOSE: c_int = sys::QT_WIDGETATTRIBUTE_WA_DELETEONCLOSE as c_int;
    let parent: *mut sys::QWidget = parent.raw(ui)?.as_ptr().cast();
    // SAFETY: alive, on its thread, and a QWidget at this address (`KdeUpcastsTo`), which becomes the parent. A QDialog starts with
    // its QWidget. The title is copied.
    unsafe {
        let dialog = sys::QDialog_New(parent);
        sys::QWidget_SetAttribute(dialog.cast(), DELETE_ON_CLOSE);
        sys::QWidget_SetWindowTitle(dialog.cast(), lent(&as_title(title)));
        Ok(KdeQtParented::from_raw(ui, dialog))
    }
}

/// Runs `closed` once, when somebody has closed the dialog; never if it goes with its parent.
pub fn when_dialog_closed(ui: KdeUiThread, dialog: &KdeQtParented<sys::QDialog>, closed: impl FnOnce(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
    when_finished(ui, dialog, |ui, _| closed(ui))
}

/// `new QDialogButtonBox(QDialogButtonBox::Close)`, which closes the dialog that it is put in: `rejected` is connected to
/// `QDialog::reject`.
pub fn new_close_button(ui: KdeUiThread) -> KdeQtOwned<sys::QDialogButtonBox> {
    const CLOSE: c_int = sys::QDIALOGBUTTONBOX_STANDARDBUTTON_CLOSE as c_int;
    // SAFETY: the application object exists (`ui`); a new object without a parent. The slot captures nothing.
    unsafe {
        let buttons: KdeQtOwned<sys::QDialogButtonBox> = KdeQtOwned::from_raw_object(ui, sys::QDialogButtonBox_New4(CLOSE));
        sys::QDialogButtonBox_Connect_Rejected(buttons.as_ptr(), close_pressed);
        buttons
    }
}

unsafe extern "C" fn close_pressed(buttons: *mut sys::QDialogButtonBox) {
    callback::enter("the slot of QDialogButtonBox::rejected", |ui| {
        // SAFETY: Qt passes the box whose button was pressed, alive, on its thread. Its window is a widget, and whether that is a
        // dialog is asked before it is used as one.
        let window = unsafe { KdeQtParented::<sys::QObject>::from_raw(ui, sys::QWidget_Window(buttons.cast()).cast()) };
        if let Ok(Some(dialog)) = window.downcast::<sys::QDialog>(ui) {
            let _ = dialog.close(ui); // Gone: as asked for.
        }
    });
}

/// `QDialog`'s methods, on a handle to any dialog.
pub trait KdeDialogMethods: KdeQtHandle<Class: KdeUpcastsTo<sys::QDialog>> {
    /// `QDialog::open()` for a dialog that nobody may be expecting: it does not take the
    /// keyboard from whatever has it (`WA_ShowWithoutActivating`).
    fn open_without_activating(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        const WITHOUT_ACTIVATING: c_int = sys::QT_WIDGETATTRIBUTE_WA_SHOWWITHOUTACTIVATING as c_int;
        // SAFETY: alive, on its thread, and starts with its QDialog, and that with its QWidget.
        unsafe {
            sys::QWidget_SetAttribute(self.raw(ui)?.as_ptr().cast(), WITHOUT_ACTIVATING);
            sys::QDialog_Open(self.raw(ui)?.as_ptr().cast());
        }
        Ok(())
    }

    /// `QDialog::open()`: shows it over its parent and returns.
    fn open_over_its_parent(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QDialog_Open(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `QDialog::done(int)`: as if it had been answered with this result of its class's.
    ///
    /// For tests: nobody is there to press its buttons.
    fn finish_with(&self, ui: KdeUiThread, result: c_int) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QDialog_Done(self.raw(ui)?.as_ptr().cast(), result) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class: KdeUpcastsTo<sys::QDialog>>> KdeDialogMethods for H {}

/// Has `answered` run once, with the result, when the dialog has finished; the dialog deletes
/// itself then, once the event loop is reached. If it is deleted before, as with its parent,
/// `answered` never runs.
pub(crate) fn when_finished(ui: KdeUiThread, dialog: &KdeQtParented<sys::QDialog>, answered: impl FnOnce(KdeUiThread, c_int) + 'static) -> Result<(), KdeQtObjectGone> {
    let raw = dialog.as_ptr_now(ui)?;
    let table = callback::table(&FINISHED);
    let already_connected = table.get::<sys::QDialog>(raw).is_some();
    table.insert(ui, dialog, OnFinished(Cell::new(Some(Box::new(answered)))))?;
    if !already_connected {
        // SAFETY: alive, on its thread; the slot captures nothing.
        unsafe { sys::QDialog_Connect_Finished(raw, dialog_finished) };
    }
    Ok(())
}

type Finished = Box<dyn FnOnce(KdeUiThread, c_int)>;

/// Empty once it has run. Some dialogs finish twice: Escape makes a `KMessageDialog` answer
/// `rejected` with `done(Cancel)`, and Qt goes on to say `finished` of the first.
struct OnFinished(Cell<Option<Finished>>);

impl fmt::Debug for OnFinished {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnFinished(…)")
    }
}

thread_local! {
    static FINISHED: KdeCallbackState<OnFinished> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn dialog_finished(dialog: *mut sys::QDialog, result: c_int) {
    callback::enter("the slot of QDialog::finished", |ui| {
        let Some(answered) = callback::state_of::<sys::QDialog, _>(&FINISHED, dialog).and_then(|state| state.0.take()) else { return };
        // SAFETY: Qt passes the dialog that has finished, alive. Deletion waits for the event loop.
        unsafe { sys::QObject_DeleteLater(dialog.cast()) };
        answered(ui, result);
    });
}
