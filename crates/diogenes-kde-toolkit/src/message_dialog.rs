//! `KMessageDialog`: a `KMessageBox` that is shown now and answers later, and KDE's memory of
//! what need not be asked again.
//!
//! The functions of `KMessageBox` that ask run an event loop until there is an answer, which
//! nothing here may do inside a callback.

use std::cell::Cell;
use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::KdeUpcastsTo;
use crate::list::KdeReturnedList;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::lent;
use crate::thread::KdeUiThread;

/// Which icon it has, and which button Return presses at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessageDialogKind {
    /// `QuestionTwoActionsCancel`: the first action, also after the check box was used. KDE
    /// leaves that to the order of the widgets, by which it is the second.
    Question,
    /// `WarningTwoActionsCancel`: Cancel.
    Warning,
}

/// A `KGuiItem`: what a button says and shows. `&` stands before its access key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeGuiItemText<'a> {
    pub text: &'a str,
    /// Its icon's name in the theme.
    pub icon: Option<&'a str>,
}

/// The button that ended it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessageDialogAnswer {
    Primary,
    Secondary,
    /// Also Escape, and closing the dialog.
    Cancel,
}

/// `new KMessageDialog(type, text, parent)` with these two buttons and KDE's own "Cancel",
/// not shown yet.
///
/// Its label reads markup if it finds any and has no way to be told not to; so give it an app's
/// own words and no file's name.
pub fn new_message_dialog<W>(
    ui: KdeUiThread,
    parent: &W,
    kind: KdeMessageDialogKind,
    text: &str,
    primary: KdeGuiItemText<'_>,
    secondary: KdeGuiItemText<'_>,
) -> Result<KdeQtParented<sys::KMessageDialog>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    let is_question = kind == KdeMessageDialogKind::Question;
    let kind = match kind {
        KdeMessageDialogKind::Question => sys::KMESSAGEDIALOG_TYPE_QUESTIONTWOACTIONSCANCEL,
        KdeMessageDialogKind::Warning => sys::KMESSAGEDIALOG_TYPE_WARNINGTWOACTIONSCANCEL,
    };
    // SAFETY: the parent is alive, on its thread, and a QWidget at this address; it owns the
    // dialog, which has its button box from birth and that its buttons from `setButtons`. The items and the icon are values for us to delete, and are copied.
    unsafe {
        // KMessageDialog(Type, const QString& text, QWidget* parent)
        let raw = sys::KMessageDialog_New3(c_int::try_from(kind).expect("Type's values are small"), lent(text), parent.raw(ui)?.as_ptr().cast());
        let dialog = KdeQtParented::from_raw(ui, raw);
        let item = |KdeGuiItemText { text, icon }: KdeGuiItemText<'_>| -> KdeQtOwned<sys::KGuiItem> {
            // KGuiItem(const QString& text, const QString& iconName)
            KdeQtOwned::from_raw(sys::KGuiItem_New5(lent(text), lent(icon.unwrap_or_default())))
        };
        let (primary, secondary) = (item(primary), item(secondary));
        let cancel: KdeQtOwned<sys::KGuiItem> = KdeQtOwned::from_raw(sys::KStandardGuiItem_Cancel());
        // setButtons(const KGuiItem& primary, const KGuiItem& secondary, const KGuiItem& cancel)
        sys::KMessageDialog_SetButtons3(raw, primary.as_ptr(), secondary.as_ptr(), cancel.as_ptr());
        // One that is null stands for the kind's own.
        let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_New());
        sys::KMessageDialog_SetIcon(raw, icon.as_ptr());
        if is_question {
            const YES: c_int = sys::QDIALOGBUTTONBOX_STANDARDBUTTON_YES as c_int;
            let children: KdeReturnedList<sys::QObject> = KdeReturnedList::from_raw(sys::QObject_Children(raw.cast()));
            for child in children.pointers() {
                if let Some(buttons) = KdeQtParented::<sys::QObject>::from_raw(ui, *child).downcast::<sys::QDialogButtonBox>(ui)? {
                    let first = sys::QDialogButtonBox_Button(buttons.as_ptr_now(ui)?, YES);
                    if !first.is_null() {
                        sys::QPushButton_SetDefault(first, true);
                    }
                }
            }
        }
        Ok(dialog)
    }
}

/// `KMessageDialog`'s methods.
pub trait KdeMessageDialogMethods: KdeQtHandle<Class = sys::KMessageDialog> {
    /// `setCaption(const QString&)`: its title.
    fn set_message_caption(&self, ui: KdeUiThread, caption: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::KMessageDialog_SetCaption(self.raw(ui)?.as_ptr(), lent(caption)) };
        Ok(())
    }

    /// `setDontAskAgainText(const QString&)`: gives it a check box with this text.
    fn offer_not_to_ask_again(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::KMessageDialog_SetDontAskAgainText(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `setDontAskAgainChecked(bool)`
    fn check_not_to_ask_again(&self, ui: KdeUiThread, is_checked: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::KMessageDialog_SetDontAskAgainChecked(self.raw(ui)?.as_ptr(), is_checked) };
        Ok(())
    }

    /// `QDialog::open()`: shows it over its parent and returns. Once it is answered `answered`
    /// runs, once, with whether not to be asked again was checked, and the dialog deletes itself.
    /// If it is deleted before, with its parent, `answered` never runs.
    fn ask(&self, ui: KdeUiThread, answered: impl FnOnce(KdeUiThread, KdeMessageDialogAnswer, bool) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&ANSWERED);
        let already_connected = table.get::<sys::KMessageDialog>(raw).is_some();
        table.insert(ui, self, OnAnswered(Cell::new(Some(Box::new(answered)))))?;
        // SAFETY: alive, on its thread, and starts with its QDialog (upcasts.rs); the slot
        // captures nothing.
        unsafe {
            if !already_connected {
                sys::QDialog_Connect_Finished(raw.cast(), message_dialog_finished);
            }
            sys::QDialog_Open(raw.cast());
        }
        Ok(())
    }

    /// `QDialog::done(int)`: as if this button had been pressed.
    fn answer(&self, ui: KdeUiThread, answer: KdeMessageDialogAnswer) -> Result<(), KdeQtObjectGone> {
        let button = match answer {
            KdeMessageDialogAnswer::Primary => sys::KMESSAGEDIALOG_BUTTONTYPE_PRIMARYACTION,
            KdeMessageDialogAnswer::Secondary => sys::KMESSAGEDIALOG_BUTTONTYPE_SECONDARYACTION,
            KdeMessageDialogAnswer::Cancel => sys::KMESSAGEDIALOG_BUTTONTYPE_CANCEL,
        };
        // SAFETY: as for `ask`.
        unsafe { sys::QDialog_Done(self.raw(ui)?.as_ptr().cast(), c_int::try_from(button).expect("ButtonType's values are small")) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KMessageDialog>> KdeMessageDialogMethods for H {}

/// `KMessageBox::shouldBeShownTwoActions(name, …)`: whether what goes by `name` is still to be
/// asked. KDE keeps it in the app's settings, under "Notification Messages".
///
/// It is KDE's integration plugin that does, which every Plasma desktop has. Without it KDE
/// remembers until the process ends.
pub fn is_still_to_be_asked(_ui: KdeUiThread, name: &str) -> bool {
    callback::refuse_while_answering();
    let mut kept_answer = 0;
    // SAFETY: a function of KDE's that needs the application object only; writes the answer
    // that was kept with it.
    unsafe { sys::KMessageBox_ShouldBeShownTwoActions(lent(name), &raw mut kept_answer) }
}

/// `KMessageBox::saveDontShowAgainTwoActions(name, PrimaryAction)`: it is not to be asked again,
/// and the first action is what is done.
pub fn never_ask_again(_ui: KdeUiThread, name: &str) {
    callback::refuse_while_answering();
    const PRIMARY: c_int = sys::KMESSAGEBOX_BUTTONCODE_PRIMARYACTION as c_int;
    // SAFETY: as above; the name is copied.
    unsafe { sys::KMessageBox_SaveDontShowAgainTwoActions(lent(name), PRIMARY) };
}

type Answered = Box<dyn FnOnce(KdeUiThread, KdeMessageDialogAnswer, bool)>;

/// Empty once it has run.
struct OnAnswered(Cell<Option<Answered>>);

impl fmt::Debug for OnAnswered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnAnswered(…)")
    }
}

thread_local! {
    static ANSWERED: KdeCallbackState<OnAnswered> = const { KdeCallbackState::new() };
}

/// Escape makes it finish twice: `KMessageDialog` answers `rejected` with `done(Cancel)`, and Qt
/// goes on to say `finished` of the first.
unsafe extern "C" fn message_dialog_finished(dialog: *mut sys::QDialog, result: c_int) {
    callback::enter("the slot of KMessageDialog::finished", |ui| {
        const PRIMARY: c_int = sys::KMESSAGEDIALOG_BUTTONTYPE_PRIMARYACTION as c_int;
        const SECONDARY: c_int = sys::KMESSAGEDIALOG_BUTTONTYPE_SECONDARYACTION as c_int;
        // The address a KMessageDialog is registered under is its QDialog's too (upcasts.rs).
        let dialog: *mut sys::KMessageDialog = dialog.cast();
        let Some(answered) = callback::state_of::<sys::KMessageDialog, _>(&ANSWERED, dialog).and_then(|state| state.0.take()) else { return };
        // SAFETY: Qt passes the dialog that has finished, alive and a KMessageDialog, because
        // only `ask` connects this. Deletion waits for the event loop.
        let not_again = unsafe {
            sys::QObject_DeleteLater(dialog.cast());
            sys::KMessageDialog_IsDontAskAgainChecked(dialog)
        };
        let answer = match result {
            PRIMARY => KdeMessageDialogAnswer::Primary,
            SECONDARY => KdeMessageDialogAnswer::Secondary,
            _ => KdeMessageDialogAnswer::Cancel,
        };
        answered(ui, answer, not_again);
    });
}
