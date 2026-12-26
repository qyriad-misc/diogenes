//! `QFileDialog`, which the platform theme makes KDE's own dialog (0004 D1.5).

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::class::KdeUpcastsTo;
use crate::dialog::when_finished;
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

    /// `setLabelText(Accept, text)`: what its accepting button says instead of KDE's word.
    fn set_accept_label(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        const ACCEPT: c_int = sys::QFILEDIALOG_DIALOGLABEL_ACCEPT as c_int;
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::QFileDialog_SetLabelText(self.raw(ui)?.as_ptr(), ACCEPT, lent(text)) };
        Ok(())
    }

    /// Has `chosen` run once the dialog has closed, with the paths chosen, or with none if the
    /// person thought better of it; the dialog then deletes itself. It is shown by
    /// [`KdeDialogMethods`](crate::KdeDialogMethods).
    ///
    /// Paths are `QString`s: a name on disk that is not valid UTF-8 comes back with
    /// replacement characters in it, as in every program that uses Qt's dialog.
    fn on_chosen(&self, ui: KdeUiThread, chosen: impl FnOnce(KdeUiThread, Option<Vec<String>>) + 'static) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and Qt's to delete since `new_file_dialog`.
        let dialog: KdeQtParented<sys::QFileDialog> = unsafe { KdeQtParented::from_raw(ui, self.raw(ui)?.as_ptr()) };
        let asked = dialog.clone();
        when_finished(ui, &dialog.upcast(), move |ui, result| {
            const ACCEPTED: c_int = sys::QDIALOG_DIALOGCODE_ACCEPTED as c_int;
            let accepted = asked.as_ptr_now(ui).ok().filter(|_| result == ACCEPTED);
            // SAFETY: alive, for its deletion waits for the event loop. Each string of the list
            // and the list are ours to free.
            chosen(ui, accepted.map(|dialog| unsafe { take_strings(sys::QFileDialog_SelectedFiles(dialog)) }));
        })
    }
}

impl<H: KdeQtHandle<Class = sys::QFileDialog>> KdeFileDialogMethods for H {}

/// `texts` as a `QStringList`, for one call.
pub(crate) fn with_list<R>(texts: &[&str], call: impl FnOnce(sys::libqt_list) -> R) -> R {
    let mut views: Vec<sys::libqt_string> = texts.iter().map(|text| lent(text)).collect();
    call(sys::libqt_list { len: views.len(), data: sys::libqt_list__bindgen_ty_1 { ptr: views.as_mut_ptr().cast() } })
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
