//! A folder in whatever shows folders on this desktop.

use std::cell::Cell;
use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::dialog::{KdeDialogParent, parent_pointer};
use crate::ownership::{KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;

/// `KIO::OpenUrlJob` with this folder: the file manager shows what is in it. If that cannot be done, because the folder is not there or nothing shows
/// folders, KDE says so in a box of its own over `over`, and `failed` runs once with the reason, for the log.
///
/// It looks at the folder before it starts anything, and off this thread. `QDesktopServices::openUrl` does neither: on Wayland it answers `true` whatever
/// comes of it, and without `xdg-open` it hands a folder to the first web browser that it finds (Qt 6.12.1, seen).
///
/// In a sandbox KIO leaves it to `openUrl` after all, and then nobody hears of a failure.
pub fn show_folder(ui: KdeUiThread, folder: &str, over: KdeDialogParent<'_>, failed: impl FnOnce(KdeUiThread, String) + 'static) -> Result<(), KdeQtObjectGone> {
    const TELLS_BY_ITSELF: c_int = sys::KJOBUIDELEGATE_FLAG_AUTOHANDLINGENABLED as c_int;
    let over = parent_pointer(ui, over)?;
    // SAFETY: the application object exists (`ui`). The URL is a value for us to delete, and is copied. The job is new, has no parent and deletes itself once
    // it has finished; it owns the delegate, which knows the window by a guarded pointer.
    unsafe {
        let url: KdeQtOwned<sys::QUrl> = KdeQtOwned::from_raw(sys::QUrl_FromLocalFile(lent(folder)));
        // Without a type: with one it asks nothing, and only starts the file manager.
        let opening = sys::KIO__OpenUrlJob_New(url.as_ptr());
        let job: KdeQtParented<sys::KJob> = KdeQtParented::<sys::KIO__OpenUrlJob>::from_raw(ui, opening).upcast();
        callback::table(&OPENING).insert(ui, &job, WhenNotShown(Cell::new(Some(Box::new(failed)))))?;
        let raw = job.as_ptr_now(ui)?;
        sys::KJob_Connect_Result(raw, has_finished);
        sys::KJob_SetUiDelegate(raw, sys::KIO_CreateDefaultJobUiDelegate2(TELLS_BY_ITSELF, over));
        sys::KIO__OpenUrlJob_Start(opening);
    }
    Ok(())
}

type NotShown = Box<dyn FnOnce(KdeUiThread, String)>;

struct WhenNotShown(Cell<Option<NotShown>>);

impl fmt::Debug for WhenNotShown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WhenNotShown(…)")
    }
}

thread_local! {
    static OPENING: KdeCallbackState<WhenNotShown> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn has_finished(_: *mut sys::KJob, job: *mut sys::KJob) {
    callback::enter("the slot of KJob::result", |ui| {
        // SAFETY: Qt passes the job, alive; its deletion waits for the event loop. The text is a string for us to free.
        let (error, text) = unsafe { (sys::KJob_Error(job), KdeReturnedString::from_raw(sys::KJob_ErrorString(job))) };
        if error != 0
            && let Some(failed) = callback::state_of::<sys::KJob, _>(&OPENING, job).and_then(|when| when.0.take())
        {
            failed(ui, text.as_str().into_owned());
        }
    });
}
