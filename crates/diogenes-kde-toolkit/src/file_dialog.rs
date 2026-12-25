//! `QFileDialog`, which the platform theme makes KDE's own dialog (0004 D1.5).

use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::KdeUpcastsTo;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtParented};
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;

/// `QFileDialog::FileMode`, with the accept mode that goes with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeFileChoice {
    OneFile,
    SeveralFiles,
    Folder,
    /// A name to save under, which need not exist.
    NewFile,
}

/// `new QFileDialog(parent)`, not shown yet.
///
/// It offers files of this machine only (`setSupportedSchemes({"file"})`): what comes
/// back are paths, and a remote file would be left out of them without a word.
pub fn new_file_dialog<W>(ui: KdeUiThread, parent: &W, choice: KdeFileChoice) -> Result<KdeQtParented<sys::QFileDialog>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    let mode = match choice {
        KdeFileChoice::OneFile => sys::QFILEDIALOG_FILEMODE_EXISTINGFILE,
        KdeFileChoice::SeveralFiles => sys::QFILEDIALOG_FILEMODE_EXISTINGFILES,
        KdeFileChoice::Folder => sys::QFILEDIALOG_FILEMODE_DIRECTORY,
        KdeFileChoice::NewFile => sys::QFILEDIALOG_FILEMODE_ANYFILE,
    };
    let accept = if choice == KdeFileChoice::NewFile { sys::QFILEDIALOG_ACCEPTMODE_ACCEPTSAVE } else { sys::QFILEDIALOG_ACCEPTMODE_ACCEPTOPEN };
    // SAFETY: the parent is alive, on its thread, and a QWidget at this address; it
    // owns the dialog. Then alive; the list is copied.
    unsafe {
        let dialog = KdeQtParented::from_raw(ui, sys::QFileDialog_New(parent.raw(ui)?.as_ptr().cast()));
        let raw = dialog.as_ptr_now(ui)?;
        sys::QFileDialog_SetAcceptMode(raw, c_int::try_from(accept).expect("AcceptMode's values are small"));
        sys::QFileDialog_SetFileMode(raw, c_int::try_from(mode).expect("FileMode's values are small"));
        with_list(&["file"], |schemes| sys::QFileDialog_SetSupportedSchemes(raw, schemes));
        Ok(dialog)
    }
}

/// `QFileDialog`'s methods.
pub trait KdeFileDialogMethods: KdeQtHandle<Class = sys::QFileDialog> {
    /// `setMimeTypeFilters(const QStringList&)`: `application/octet-stream` is shown as
    /// "All files".
    fn set_mime_type_filters(&self, ui: KdeUiThread, mime_types: &[&str]) -> Result<(), KdeQtObjectGone> {
        let dialog = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread; the list is copied.
        with_list(mime_types, |list| unsafe { sys::QFileDialog_SetMimeTypeFilters(dialog, list) });
        Ok(())
    }

    /// `setDirectory(const QString&)`: where it begins.
    fn set_directory(&self, ui: KdeUiThread, path: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the path is copied.
        unsafe { sys::QFileDialog_SetDirectory(self.raw(ui)?.as_ptr(), lent(path)) };
        Ok(())
    }

    /// `selectFile(const QString&)`: what is chosen at first.
    fn select_file(&self, ui: KdeUiThread, path: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the path is copied.
        unsafe { sys::QFileDialog_SelectFile(self.raw(ui)?.as_ptr(), lent(path)) };
        Ok(())
    }

    /// `QDialog::open()`: shows it over its parent and returns. Once it has closed,
    /// `answered` runs with the paths chosen, or with none if the person thought better
    /// of it, and the dialog deletes itself.
    ///
    /// Paths are `QString`s: a name on disk that is not valid UTF-8 comes back with
    /// replacement characters in it, as in every program that uses Qt's dialog.
    fn open(&self, ui: KdeUiThread, answered: impl Fn(KdeUiThread, Option<Vec<String>>) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&ANSWERED);
        let already_connected = table.get::<sys::QFileDialog>(raw).is_some();
        table.insert(ui, self, OnAnswered(Box::new(answered)))?;
        // SAFETY: alive, on its thread, and starts with its QDialog (upcasts.rs); the
        // slot captures nothing.
        unsafe {
            if !already_connected {
                sys::QDialog_Connect_Finished(raw.cast(), dialog_finished);
            }
            sys::QDialog_Open(raw.cast());
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QFileDialog>> KdeFileDialogMethods for H {}

/// `texts` as a `QStringList`, for one call.
fn with_list<R>(texts: &[&str], call: impl FnOnce(sys::libqt_list) -> R) -> R {
    let mut views: Vec<sys::libqt_string> = texts.iter().map(|text| lent(text)).collect();
    call(sys::libqt_list { len: views.len(), data: sys::libqt_list__bindgen_ty_1 { ptr: views.as_mut_ptr().cast() } })
}

struct OnAnswered(Box<dyn Fn(KdeUiThread, Option<Vec<String>>)>);

impl fmt::Debug for OnAnswered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnAnswered(…)")
    }
}

thread_local! {
    static ANSWERED: KdeCallbackState<OnAnswered> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn dialog_finished(dialog: *mut sys::QDialog, result: c_int) {
    callback::enter("the slot of QDialog::finished", |ui| {
        const ACCEPTED: c_int = sys::QDIALOG_DIALOGCODE_ACCEPTED as c_int;
        // The address a QFileDialog is registered under is its QDialog's too (upcasts.rs).
        let dialog: *mut sys::QFileDialog = dialog.cast();
        let Some(answered) = callback::state_of::<sys::QFileDialog, _>(&ANSWERED, dialog) else { return };
        // SAFETY: Qt passes the dialog that has finished, alive and a QFileDialog,
        // because only `open` connects this. Each string of the list and the list
        // are ours to free. Deletion waits for the event loop.
        let chosen = unsafe {
            let chosen = (result == ACCEPTED).then(|| take_strings(sys::QFileDialog_SelectedFiles(dialog)));
            sys::QObject_DeleteLater(dialog.cast());
            chosen
        };
        (answered.0)(ui, chosen);
    });
}

/// # Safety
///
/// `list` was just returned by a function of the ABI whose C comment says `of
/// libqt_string`, and neither it nor a string in it has been freed.
unsafe fn take_strings(list: sys::libqt_list) -> Vec<String> {
    // SAFETY: the caller's promise: `len` strings, each malloc'd, and the array too.
    // Every member of the union is a pointer.
    unsafe {
        let strings: *mut sys::libqt_string = list.data.ptr.cast();
        let texts = (0..list.len).map(|nth| KdeReturnedString::from_raw(*strings.add(nth)).as_str().into_owned()).collect();
        sys::libqt_free(list.data.ptr);
        texts
    }
}
