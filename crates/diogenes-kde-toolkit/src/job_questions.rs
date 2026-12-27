//! KDE's own dialogs for what a running job asks: a name is taken, a password is needed, one
//! thing could not be done (0004 D1.5).

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::dialog::{KdeDialogParent, parent_pointer, when_finished};
use crate::ownership::{KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::page::keep_tool_tip_as_it_is;
use crate::string::{KdeReturnedString, escaped, lent};
use crate::thread::KdeUiThread;
use crate::widget::every_below;

/// The file that wants the name, which is in no folder a person knows: in an archive, say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeIncomingFile<'a> {
    /// Shown before the path, as `zip:`. If a KIO worker has it, KDE looks for the file's date there, and for a preview; else
    /// for nothing.
    pub scheme: &'a str,
    /// An absolute path, as it is to be read.
    pub path: &'a str,
    pub size: Option<u64>,
}

/// What has the name: a path of this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeNameHolder<'a> {
    /// A file, or a link, which can be overwritten.
    File(&'a str),
    /// A folder, which KDE overwrites with no file. `times`: when the incoming file and the folder were last changed, in seconds
    /// since 1970, if both are known.
    Folder { path: &'a str, times: Option<[i64; 2]> },
}

/// `KProtocolManager::protocolForArchiveMimetype(mimeType)`: the scheme under which KDE's file managers go into an
/// archive of this type, as `zip`. `None`: no KIO worker that is installed can.
pub fn scheme_of_archives(_ui: KdeUiThread, mime_type: &str) -> Option<String> {
    // SAFETY: a static function that needs the application object; returns a string for us to free.
    let scheme = unsafe { KdeReturnedString::from_raw(sys::dio_kde_archive_scheme(lent(mime_type))) };
    Some(scheme.as_str().into_owned()).filter(|scheme| !scheme.is_empty())
}

/// How a `KIO::RenameDialog` ended: `KIO::RenameDialog_Result`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KdeRenameDialogResult {
    Skip,
    /// With "Apply to All" checked.
    AutoSkip,
    Overwrite,
    /// With "Apply to All" checked.
    OverwriteAll,
    /// The file name of `newDestUrl()`, which is what was typed, but with U+2044 for each `/`.
    Rename { name: String },
    /// With "Apply to All" checked: a name is to be found for each.
    AutoRename,
    /// Escape too, and closing it: `QDialog::reject` gives the same number.
    Cancel,
}

impl KdeRenameDialogResult {
    /// KIO's number for it, for [`finish_with`](crate::KdeDialogMethods::finish_with).
    pub const fn number(&self) -> c_int {
        (match self {
            Self::Skip => sys::KIO_RENAMEDIALOG_RESULT_RESULT_SKIP,
            Self::AutoSkip => sys::KIO_RENAMEDIALOG_RESULT_RESULT_AUTOSKIP,
            Self::Rename { .. } => sys::KIO_RENAMEDIALOG_RESULT_RESULT_RENAME,
            Self::AutoRename => sys::KIO_RENAMEDIALOG_RESULT_RESULT_AUTORENAME,
            Self::Overwrite => sys::KIO_RENAMEDIALOG_RESULT_RESULT_OVERWRITE,
            Self::OverwriteAll => sys::KIO_RENAMEDIALOG_RESULT_RESULT_OVERWRITEALL,
            Self::Cancel => sys::KIO_RENAMEDIALOG_RESULT_RESULT_CANCEL,
        }) as c_int
    }

    /// `name` is what the dialog has for one.
    fn of(result: c_int, name: String) -> Self {
        [Self::Skip, Self::AutoSkip, Self::Overwrite, Self::OverwriteAll, Self::Rename { name }, Self::AutoRename].into_iter().find(|known| known.number() == result).unwrap_or(Self::Cancel)
    }
}

/// `new KIO::RenameDialog(…)` with the options `Overwrite`, `MultipleItems` and `Skip`, or with `DestIsDirectory` for the first of these if a folder has
/// the name; not shown yet. `answered` runs once.
///
/// Of a file that is there KDE looks up the size and the date by itself. It is
/// told no date. With one alone it says that this file is the more recent, whatever the other is
/// (run, Qt 6.12.1: a time counts as later than none), and with two it offers to overwrite what is
/// older. Of a folder it says its path and which of the two is the older, by the times that it is told, and nothing else.
pub fn new_rename_dialog(
    ui: KdeUiThread,
    parent: KdeDialogParent<'_>,
    title: &str,
    incoming: KdeIncomingFile<'_>,
    existing: KdeNameHolder<'_>,
    answered: impl FnOnce(KdeUiThread, KdeRenameDialogResult) + 'static,
) -> Result<KdeQtParented<sys::QDialog>, KdeQtObjectGone> {
    const ALWAYS: c_int = (sys::KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_MULTIPLEITEMS | sys::KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_SKIP) as c_int;
    // What KIO takes for "not known".
    const NO_SIZE: u64 = u64::MAX;
    let (path, times, options) = match existing {
        KdeNameHolder::File(path) => (path, None, ALWAYS | sys::KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_OVERWRITE as c_int),
        KdeNameHolder::Folder { path, times } => (path, times, ALWAYS | sys::KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_DESTISDIRECTORY as c_int),
    };
    let parent = parent_pointer(ui, parent)?;
    // SAFETY: the parent is null or alive, on this thread. The URLs and the times are values for
    // us to delete, and are copied. The dialog is deleted by its parent or by `when_finished`.
    let dialog = unsafe {
        let from: KdeQtOwned<sys::QUrl> = KdeQtOwned::from_raw(sys::QUrl_New());
        sys::QUrl_SetScheme(from.as_ptr(), lent(incoming.scheme));
        sys::QUrl_SetPath(from.as_ptr(), lent(incoming.path));
        let to: KdeQtOwned<sys::QUrl> = KdeQtOwned::from_raw(sys::QUrl_FromLocalFile(lent(path)));
        let unknown: KdeQtOwned<sys::QDateTime> = KdeQtOwned::from_raw(sys::QDateTime_New());
        let changed: [KdeQtOwned<sys::QDateTime>; 2] = match times {
            Some(times) => times.map(|seconds| KdeQtOwned::from_raw(sys::QDateTime_FromSecsSinceEpoch3(seconds))),
            None => [(); 2].map(|()| KdeQtOwned::from_raw(sys::QDateTime_New())),
        };
        let size = incoming.size.unwrap_or(NO_SIZE);
        // RenameDialog(parent, title, src, dest, options, sizeSrc, sizeDest, ctimeSrc, ctimeDest, mtimeSrc, mtimeDest)
        let dialog = sys::KIO__RenameDialog_New7(
            parent, lent(title), from.as_ptr(), to.as_ptr(), options, size, NO_SIZE, unknown.as_ptr(), unknown.as_ptr(), changed[0].as_ptr(), changed[1].as_ptr(),
        );
        KdeQtParented::<sys::KIO__RenameDialog>::from_raw(ui, dialog)
    };
    // It shows both places as they are, in labels that it lets nobody have, and forgets the tool tips of these (`renamedialog.cpp`, KIO 6.33.0).
    for label in every_below::<sys::KSqueezedTextLabel>(ui, &dialog.upcast())? {
        // SAFETY: alive, on its thread.
        unsafe { keep_tool_tip_as_it_is(label.as_ptr_now(ui)?) };
    }
    let asked = dialog.clone();
    when_finished(ui, &dialog.upcast(), move |ui, result| {
        // SAFETY: alive, for its deletion waits for the event loop; returns a URL and that a string, for us to free.
        let name_in = |dialog: *mut sys::KIO__RenameDialog| unsafe {
            let new: KdeQtOwned<sys::QUrl> = KdeQtOwned::from_raw(sys::KIO__RenameDialog_NewDestUrl(dialog));
            KdeReturnedString::from_raw(sys::QUrl_FileName(new.as_ptr())).as_str().into_owned()
        };
        answered(ui, KdeRenameDialogResult::of(result, asked.as_ptr_now(ui).map(name_in).unwrap_or_default()));
    })?;
    Ok(dialog.upcast())
}

/// How a `KIO::SkipDialog` ended: `KIO::SkipDialog_Result`, which is the same enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSkipDialogResult {
    Retry,
    Skip,
    /// "Skip All".
    AutoSkip,
    /// Escape too, and closing it.
    Cancel,
}

impl KdeSkipDialogResult {
    /// KIO's number for it, for [`finish_with`](crate::KdeDialogMethods::finish_with).
    pub const fn number(self) -> c_int {
        (match self {
            Self::Retry => sys::KIO_RENAMEDIALOG_RESULT_RESULT_RETRY,
            Self::Skip => sys::KIO_RENAMEDIALOG_RESULT_RESULT_SKIP,
            Self::AutoSkip => sys::KIO_RENAMEDIALOG_RESULT_RESULT_AUTOSKIP,
            Self::Cancel => sys::KIO_RENAMEDIALOG_RESULT_RESULT_CANCEL,
        }) as c_int
    }

    fn of(result: c_int) -> Self {
        [Self::Retry, Self::Skip, Self::AutoSkip].into_iter().find(|known| known.number() == result).unwrap_or(Self::Cancel)
    }
}

/// `new KIO::SkipDialog(parent, SkipDialog_MultipleItems, text)`, not shown yet. It shows `text`
/// as it is. `answered` runs once.
pub fn new_skip_dialog(
    ui: KdeUiThread,
    parent: KdeDialogParent<'_>,
    text: &str,
    answered: impl FnOnce(KdeUiThread, KdeSkipDialogResult) + 'static,
) -> Result<KdeQtParented<sys::QDialog>, KdeQtObjectGone> {
    const SEVERAL: c_int = sys::KIO_SKIPDIALOG_OPTION_SKIPDIALOG_MULTIPLEITEMS as c_int;
    let parent = parent_pointer(ui, parent)?;
    // SAFETY: as for `new_rename_dialog`; the text is copied.
    let dialog = unsafe { KdeQtParented::<sys::KIO__SkipDialog>::from_raw(ui, sys::KIO__SkipDialog_New(parent, SEVERAL, lent(text))) }.upcast();
    when_finished(ui, &dialog, move |ui, result| answered(ui, KdeSkipDialogResult::of(result)))?;
    Ok(dialog)
}

/// `new KPasswordDialog(parent)` with this prompt, not shown yet. `refusal` is why the last
/// password would not do. `answered` runs once, with what was typed, or with nothing if the
/// person thought better of it.
pub fn new_password_dialog(
    ui: KdeUiThread,
    parent: KdeDialogParent<'_>,
    prompt: &str,
    refusal: Option<&str>,
    answered: impl FnOnce(KdeUiThread, Option<String>) + 'static,
) -> Result<KdeQtParented<sys::QDialog>, KdeQtObjectGone> {
    const ACCEPTED: c_int = sys::QDIALOG_DIALOGCODE_ACCEPTED as c_int;
    let parent = parent_pointer(ui, parent)?;
    // SAFETY: as for `new_rename_dialog`; both texts are copied. Its prompt is always read as
    // markup (`Qt::RichText` in kpassworddialog.ui), and what stands above the error if it looks
    // like any.
    let dialog = unsafe {
        let dialog = KdeQtParented::<sys::KPasswordDialog>::from_raw(ui, sys::KPasswordDialog_New(parent));
        sys::KPasswordDialog_SetPrompt(dialog.as_ptr_now(ui)?, lent(&escaped(prompt)));
        if let Some(refusal) = refusal {
            sys::KPasswordDialog_ShowErrorMessage(dialog.as_ptr_now(ui)?, lent(refusal));
        }
        dialog
    };
    let asked = dialog.clone();
    when_finished(ui, &dialog.upcast(), move |ui, result| {
        // SAFETY: alive, for its deletion waits for the event loop; returns a string for us to free.
        let typed = |dialog: *mut sys::KPasswordDialog| unsafe { KdeReturnedString::from_raw(sys::KPasswordDialog_Password(dialog)) }.as_str().into_owned();
        answered(ui, asked.as_ptr_now(ui).ok().filter(|_| result == ACCEPTED).map(typed));
    })?;
    Ok(dialog.upcast())
}
