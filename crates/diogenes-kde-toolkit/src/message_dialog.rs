//! `KMessageDialog`: a `KMessageBox` that is shown now and answers later, and KDE's memory of
//! what need not be asked again.
//!
//! The functions of `KMessageBox` that ask run an event loop until there is an answer, which
//! nothing here may do inside a callback.

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
use crate::dialog::{KdeDialogParent, parent_pointer, when_finished};
use crate::file_dialog::with_list;
use crate::list::KdeReturnedList;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{as_title, lent, shown_as_it_is};
use crate::thread::KdeUiThread;

/// Which icon and sound it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessageDialogKind {
    Question,
    Warning,
}

/// Which button Return presses at first, also after the check box was used. KDE has it by the kind, and for a question by the order of the widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessageDialogReturn {
    /// The first action.
    GoesAhead,
    /// The button that Escape presses too: the last.
    DoesNothing,
}

/// A `KGuiItem`: what a button says and shows. `&` stands before its access key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeGuiItemText<'a> {
    pub text: &'a str,
    /// Its icon's name in the theme.
    pub icon: Option<&'a str>,
}

/// What a button has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeGuiItemOf<'a> {
    /// `KStandardGuiItem::cancel()`
    KdeCancel,
    /// `KStandardGuiItem::del()`
    KdeDelete,
    App(KdeGuiItemText<'a>),
}

impl KdeGuiItemOf<'_> {
    fn gui_item(self) -> KdeQtOwned<sys::KGuiItem> {
        // SAFETY: each returns a value for us to delete; the texts are copied.
        unsafe {
            KdeQtOwned::from_raw(match self {
                KdeGuiItemOf::KdeCancel => sys::KStandardGuiItem_Cancel(),
                KdeGuiItemOf::KdeDelete => sys::KStandardGuiItem_Del(),
                // KGuiItem(const QString& text, const QString& iconName)
                KdeGuiItemOf::App(KdeGuiItemText { text, icon }) => sys::KGuiItem_New5(lent(text), lent(icon.unwrap_or_default())),
            })
        }
    }
}

/// The buttons a `KMessageDialog` can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeMessageDialogButtons<'a> {
    pub primary: KdeGuiItemOf<'a>,
    pub secondary: Option<KdeGuiItemOf<'a>>,
    /// What Escape presses. `None`: Escape is the second action, which there then is.
    pub cancel: Option<KdeGuiItemOf<'a>>,
}

/// The button that ended it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessageDialogAnswer {
    Primary,
    Secondary,
    /// Also Escape, and closing the dialog.
    Cancel,
}

/// `new KMessageDialog(type, text, parent)` with these buttons, not shown yet. It shows `text`
/// as it is, and never as markup.
pub fn new_message_dialog(
    ui: KdeUiThread,
    parent: KdeDialogParent<'_>,
    kind: KdeMessageDialogKind,
    on_return: KdeMessageDialogReturn,
    text: &str,
    KdeMessageDialogButtons { primary, secondary, cancel }: KdeMessageDialogButtons<'_>,
) -> Result<KdeQtParented<sys::KMessageDialog>, KdeQtObjectGone> {
    let has_three = secondary.is_some() && cancel.is_some();
    let kind = match (kind, has_three) {
        (KdeMessageDialogKind::Question, true) => sys::KMESSAGEDIALOG_TYPE_QUESTIONTWOACTIONSCANCEL,
        (KdeMessageDialogKind::Question, false) => sys::KMESSAGEDIALOG_TYPE_QUESTIONTWOACTIONS,
        (KdeMessageDialogKind::Warning, true) => sys::KMESSAGEDIALOG_TYPE_WARNINGTWOACTIONSCANCEL,
        (KdeMessageDialogKind::Warning, false) => sys::KMESSAGEDIALOG_TYPE_WARNINGTWOACTIONS,
    };
    let dialog = new_dialog(ui, parent, kind, text)?;
    let raw = dialog.as_ptr_now(ui)?;
    // SAFETY: alive, on its thread; it has its button box from birth and that its buttons from
    // `setButtons`. The items are values for us to delete, and are copied.
    unsafe {
        let cancel = cancel.unwrap_or(KdeGuiItemOf::KdeCancel).gui_item();
        let primary = primary.gui_item();
        // KDE has no question with one action and Cancel: Cancel is then the second of two.
        let secondary = secondary.map(KdeGuiItemOf::gui_item);
        // setButtons(const KGuiItem& primary, const KGuiItem& secondary, const KGuiItem& cancel)
        sys::KMessageDialog_SetButtons3(raw, primary.as_ptr(), secondary.as_ref().unwrap_or(&cancel).as_ptr(), cancel.as_ptr());
        let pressed = match on_return {
            KdeMessageDialogReturn::GoesAhead => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_YES,
            KdeMessageDialogReturn::DoesNothing if has_three => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_CANCEL,
            KdeMessageDialogReturn::DoesNothing => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_NO,
        } as c_int;
        let children: KdeReturnedList<sys::QObject> = KdeReturnedList::from_raw(sys::QObject_Children(raw.cast()));
        for child in children.pointers() {
            if let Some(buttons) = KdeQtParented::<sys::QObject>::from_raw(ui, *child).downcast::<sys::QDialogButtonBox>(ui)? {
                let button = sys::QDialogButtonBox_Button(buttons.as_ptr_now(ui)?, pressed);
                if !button.is_null() {
                    // Both, as KDE does it (`kmessagebox.cpp`, 6.33.0, 353 to 362): `setButtons` has given the first button the keyboard,
                    // and a button that gets that is the default from then on. With Qt 6.11 the first was so as the dialog came, whatever was said here.
                    sys::QPushButton_SetDefault(button, true);
                    sys::QWidget_SetFocus(button.cast());
                }
            }
        }
    }
    Ok(dialog)
}

/// What is to be told and not asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeNoticeKind {
    Information,
    Error,
}

/// What stands in the title bar of a notice, before the app's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeNoticeTitle<'a> {
    /// KDE's own for the notice's kind, "Error" or "Information": `setCaption` with an empty text.
    OfItsKind,
    Ours(&'a str),
}

/// `new KMessageDialog(type, text, parent)` with KDE's own "OK", not shown yet; `read` runs once it
/// has been read, and it deletes itself then. It shows `text` as it is, and never as markup, and
/// `list`, unless that is empty, below it in a box that scrolls.
pub fn new_notice_dialog(
    ui: KdeUiThread,
    parent: KdeDialogParent<'_>,
    kind: KdeNoticeKind,
    title: KdeNoticeTitle<'_>,
    text: &str,
    list: &[&str],
    read: impl FnOnce(KdeUiThread) + 'static,
) -> Result<KdeQtParented<sys::QDialog>, KdeQtObjectGone> {
    let kind = match kind {
        KdeNoticeKind::Information => sys::KMESSAGEDIALOG_TYPE_INFORMATION,
        KdeNoticeKind::Error => sys::KMESSAGEDIALOG_TYPE_ERROR,
    };
    let dialog = new_dialog(ui, parent, kind, text)?;
    let raw = dialog.as_ptr_now(ui)?;
    // SAFETY: alive, on its thread. Without items its one button is "OK". The list is copied, and
    // one that is empty shows none.
    unsafe {
        sys::KMessageDialog_SetButtons(raw);
        with_list(list, |list| sys::KMessageDialog_SetListWidgetItems(raw, list));
    }
    dialog.set_message_caption(ui, match title {
        KdeNoticeTitle::OfItsKind => "",
        KdeNoticeTitle::Ours(title) => title,
    })?;
    let dialog = dialog.upcast();
    when_finished(ui, &dialog, move |ui, _| read(ui))?;
    Ok(dialog)
}

fn new_dialog(ui: KdeUiThread, parent: KdeDialogParent<'_>, kind: sys::KMessageDialog__Type, text: &str) -> Result<KdeQtParented<sys::KMessageDialog>, KdeQtObjectGone> {
    let parent = parent_pointer(ui, parent)?;
    // SAFETY: the parent is null or alive, on this thread. The dialog is deleted by it or by
    // `when_finished`. The icon is a value for us to delete, and is copied; one that is null
    // stands for the kind's own.
    unsafe {
        // KMessageDialog(Type, const QString& text, QWidget* parent)
        let raw = sys::KMessageDialog_New3(c_int::try_from(kind).expect("Type's values are small"), lent(&shown_as_it_is(text)), parent);
        let dialog = KdeQtParented::from_raw(ui, raw);
        let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_New());
        sys::KMessageDialog_SetIcon(raw, icon.as_ptr());
        Ok(dialog)
    }
}

/// `result` is what it was done with.
fn answer_of(result: c_int) -> KdeMessageDialogAnswer {
    const PRIMARY: c_int = sys::KMESSAGEDIALOG_BUTTONTYPE_PRIMARYACTION as c_int;
    const SECONDARY: c_int = sys::KMESSAGEDIALOG_BUTTONTYPE_SECONDARYACTION as c_int;
    match result {
        PRIMARY => KdeMessageDialogAnswer::Primary,
        SECONDARY => KdeMessageDialogAnswer::Secondary,
        _ => KdeMessageDialogAnswer::Cancel,
    }
}

/// `KMessageDialog`'s methods.
pub trait KdeMessageDialogMethods: KdeQtHandle<Class = sys::KMessageDialog> {
    /// `setCaption(const QString&)`: its title.
    fn set_message_caption(&self, ui: KdeUiThread, caption: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::KMessageDialog_SetCaption(self.raw(ui)?.as_ptr(), lent(&as_title(caption))) };
        Ok(())
    }

    /// `setDontAskAgainText(const QString&)`: gives it a check box with this text.
    fn offer_not_to_ask_again(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::KMessageDialog_SetDontAskAgainText(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `setDontAskAgainChecked(bool)`
    ///
    /// For tests: nobody is there to tick the box.
    fn check_not_to_ask_again(&self, ui: KdeUiThread, is_checked: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::KMessageDialog_SetDontAskAgainChecked(self.raw(ui)?.as_ptr(), is_checked) };
        Ok(())
    }

    /// Has `answered` run once; the dialog then deletes itself. If it is deleted before, with its
    /// parent, `answered` never runs. It is shown by [`KdeDialogMethods`](crate::KdeDialogMethods).
    fn on_answered(&self, ui: KdeUiThread, answered: impl FnOnce(KdeUiThread, KdeMessageDialogAnswer) + 'static) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and Qt's to delete since `new_dialog`.
        let dialog: KdeQtParented<sys::KMessageDialog> = unsafe { KdeQtParented::from_raw(ui, self.raw(ui)?.as_ptr()) };
        when_finished(ui, &dialog.upcast(), move |ui, result| answered(ui, answer_of(result)))
    }

    /// The same of one that has [the check box](Self::offer_not_to_ask_again), with whether that was
    /// checked. KDE prints a complaint if it is asked that of one without.
    fn on_answered_or_not_again(&self, ui: KdeUiThread, answered: impl FnOnce(KdeUiThread, KdeMessageDialogAnswer, bool) + 'static) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and Qt's to delete since `new_dialog`.
        let dialog: KdeQtParented<sys::KMessageDialog> = unsafe { KdeQtParented::from_raw(ui, self.raw(ui)?.as_ptr()) };
        let asked = dialog.clone();
        when_finished(ui, &dialog.upcast(), move |ui, result| {
            // SAFETY: alive, for its deletion waits for the event loop.
            let not_again = asked.as_ptr_now(ui).is_ok_and(|dialog| unsafe { sys::KMessageDialog_IsDontAskAgainChecked(dialog) });
            answered(ui, answer_of(result), not_again);
        })
    }

    /// As if this button had been pressed.
    ///
    /// For tests: nobody is there to press it.
    fn answer(&self, ui: KdeUiThread, answer: KdeMessageDialogAnswer) -> Result<(), KdeQtObjectGone> {
        let button = match answer {
            KdeMessageDialogAnswer::Primary => sys::KMESSAGEDIALOG_BUTTONTYPE_PRIMARYACTION,
            KdeMessageDialogAnswer::Secondary => sys::KMESSAGEDIALOG_BUTTONTYPE_SECONDARYACTION,
            KdeMessageDialogAnswer::Cancel => sys::KMESSAGEDIALOG_BUTTONTYPE_CANCEL,
        };
        // SAFETY: alive, on its thread, and starts with its QDialog (upcasts.rs).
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
