//! `KJob`, a job as every part of KDE that shows one knows it, and where KDE shows it
//! (0004 D5.4). The work is done elsewhere: this is a view of it.

use std::ffi::{c_int, c_ulong};
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::KdeUpcastsTo;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, escaped, lent, never_taken_for_markup};
use crate::thread::KdeUiThread;

/// What a person may do to a job, wherever KDE shows it. Each says whether it was done:
/// `KJob::doKill`, `doSuspend` and `doResume`.
pub struct KdeJobHandlers {
    /// `true`: the `KJob` ends in this moment, with `KilledJobError`, and is shown no more.
    /// `false`: it goes on as if nothing had been asked. KDE's own progress window closes
    /// either way, and if it is closed from its title bar it leaves the job a pointer to
    /// itself; so with `false` the next word about the job may end the process
    /// (docs/research/kde.md, "Cancel").
    pub kill: Box<dyn Fn(KdeUiThread) -> bool>,
    pub suspend: Box<dyn Fn(KdeUiThread) -> bool>,
    pub resume: Box<dyn Fn(KdeUiThread) -> bool>,
}

impl fmt::Debug for KdeJobHandlers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KdeJobHandlers").finish_non_exhaustive()
    }
}

/// So much, of so much, where that is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeJobAmount {
    pub done: u64,
    pub total: Option<u64>,
}

/// How far a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeJobProgress {
    pub bytes: KdeJobAmount,
    pub items: KdeJobAmount,
    /// The folders, if there is nothing else to measure yet: then the bar is about them.
    pub folders: Option<KdeJobAmount>,
    pub bytes_per_second: Option<u64>,
}

/// `new KJob()` that can be killed and suspended. It is Qt's from the start: it deletes itself
/// once it has finished.
///
/// **It keeps the process** until then, without a window too: a `KJob` has a
/// `QEventLoopLocker`.
pub fn new_job(ui: KdeUiThread, handlers: KdeJobHandlers) -> KdeQtParented<sys::KJob> {
    const CAPABILITIES: c_int = (sys::KJOB_CAPABILITY_KILLABLE | sys::KJOB_CAPABILITY_SUSPENDABLE) as c_int;
    // SAFETY: the application object exists (`ui`). The object is new, deletes itself, and is of
    // the overridable subclass that the registrations need; the slots capture nothing.
    unsafe {
        let job = KdeQtParented::from_raw(ui, sys::KJob_New());
        let raw = job.as_ptr_now(ui).expect("it was made just now");
        callback::table(&HANDLERS).insert(ui, &job, handlers).expect("it was made just now");
        sys::KJob_SetCapabilities(raw, CAPABILITIES);
        // Of which KDE makes how long it will still take.
        sys::KJob_StartElapsedTimer(raw);
        sys::KJob_OnDoKill(raw, do_kill);
        sys::KJob_OnDoSuspend(raw, do_suspend);
        sys::KJob_OnDoResume(raw, do_resume);
        job
    }
}

/// `KJob`'s methods. What one says is heard by whoever shows it already.
pub trait KdeJobMethods: KdeQtHandle<Class = sys::KJob> {
    /// `KIO::getJobTracker()->registerJob(this)`: Plasma's notifications show it, or KDE's own
    /// window where no job-view server says that it is there. Both wait half a second.
    fn show_where_kde_does(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread. The tracker is KIO's and lives as long as the process.
        unsafe { sys::KJobTrackerInterface_RegisterJob(sys::KIO_GetJobTracker(), self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// The property `destUrl`, which `KUiServerV2JobTracker` reads as the job is registered:
    /// the folder that Plasma offers to open.
    fn set_destination(&self, ui: KdeUiThread, folder: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its QObject (upcasts.rs). The URL and the
        // variant are values for us to delete, and are copied.
        unsafe {
            let url: KdeQtOwned<sys::QUrl> = KdeQtOwned::from_raw(sys::QUrl_FromLocalFile(lent(folder)));
            // QVariant(const QUrl& val)
            let value: KdeQtOwned<sys::QVariant> = KdeQtOwned::from_raw(sys::QVariant_New26(url.as_ptr()));
            sys::QObject_SetProperty(self.raw(ui)?.as_ptr().cast(), c"destUrl".as_ptr(), value.as_ptr());
        }
        Ok(())
    }

    /// The property `immediateProgressReporting`: Plasma's view does not wait.
    fn report_immediately(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_destination`.
        unsafe {
            // QVariant(bool b)
            let value: KdeQtOwned<sys::QVariant> = KdeQtOwned::from_raw(sys::QVariant_New8(true));
            sys::QObject_SetProperty(self.raw(ui)?.as_ptr().cast(), c"immediateProgressReporting".as_ptr(), value.as_ptr());
        }
        Ok(())
    }

    /// The signal `description` (S5): what it is called, and two lines of a label and a value.
    ///
    /// KDE's own window of a job has the values in labels that guess whether a text is markup (`KWidgetJobTracker`, KJobWidgets 6.33.0), and
    /// Plasma shows them as they are (`JobDetails.qml`, Plasma 6.8.4). Whoever shows them is not known here.
    fn describe(&self, ui: KdeUiThread, title: &str, first: (&str, &str), second: Option<(&str, &str)>) -> Result<(), KdeQtObjectGone> {
        let (label, value) = second.unwrap_or_default();
        // SAFETY: alive, on its thread; the texts are copied.
        unsafe { sys::dio_kde_job_describe(self.raw(ui)?.as_ptr(), lent(title), lent(first.0), lent(&never_taken_for_markup(first.1)), lent(label), lent(&never_taken_for_markup(value))) };
        Ok(())
    }

    /// The signal `infoMessage`: what there is to say of it now. Empty: nothing any more.
    ///
    /// Give it no name from outside: Plasma reads it as markup, always (`Body.qml`), and KDE's own window only if it looks so.
    fn say(&self, ui: KdeUiThread, message: &str) -> Result<(), KdeQtObjectGone> {
        let job = self.raw(ui)?.as_ptr();
        // SAFETY: as above.
        unsafe { sys::KJob_InfoMessage(job, job, lent(message)) };
        Ok(())
    }

    /// `setTotalAmount`, `setProcessedAmount`, of which KDE makes the percentage, and
    /// `emitSpeed`. Of a total that is not known nothing is said, and KDE shows that the job is
    /// busy.
    fn set_progress(&self, ui: KdeUiThread, KdeJobProgress { bytes, items, folders, bytes_per_second }: KdeJobProgress) -> Result<(), KdeQtObjectGone> {
        const BYTES: c_int = sys::KJOB_UNIT_BYTES as c_int;
        const ITEMS: c_int = sys::KJOB_UNIT_ITEMS as c_int;
        const FOLDERS: c_int = sys::KJOB_UNIT_DIRECTORIES as c_int;
        // A thousand empty files are nothing by their bytes.
        let measure = if folders.is_some() { FOLDERS } else if bytes.total.is_some_and(|total| total > 0) { BYTES } else { ITEMS };
        // The one that is measured last: KDE works the percentage out as that one's amount changes, and not as the unit does.
        let mut amounts = [(BYTES, Some(bytes)), (ITEMS, Some(items)), (FOLDERS, folders)];
        amounts.sort_by_key(|(unit, _)| *unit == measure);
        // SAFETY: alive, on its thread; asked anew because each runs what other code connected.
        unsafe {
            sys::KJob_SetProgressUnit(self.raw(ui)?.as_ptr(), measure);
            for (unit, amount) in amounts.into_iter().filter_map(|(unit, amount)| Some((unit, amount?))) {
                if let Some(total) = amount.total {
                    sys::KJob_SetTotalAmount(self.raw(ui)?.as_ptr(), unit, total);
                }
                sys::KJob_SetProcessedAmount(self.raw(ui)?.as_ptr(), unit, amount.done);
            }
            if let Some(speed) = bytes_per_second {
                sys::KJob_EmitSpeed(self.raw(ui)?.as_ptr(), c_ulong::try_from(speed).unwrap_or(c_ulong::MAX));
            }
        }
        Ok(())
    }

    /// `percent()`: what KDE has made of that.
    ///
    /// For tests: that the amounts reported arrive as the unit and the sum they were meant as.
    fn percent(&self, ui: KdeUiThread) -> Result<u64, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::KJob_Percent(self.raw(ui)?.as_ptr()) })
    }

    /// `isSuspended()`
    fn is_suspended(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::KJob_IsSuspended(self.raw(ui)?.as_ptr()) })
    }

    /// `suspend()` or `resume()`, as from a button: the handler is asked.
    fn set_suspended(&self, ui: KdeUiThread, suspended: bool) -> Result<(), KdeQtObjectGone> {
        let job = self.raw(ui)?.as_ptr();
        // SAFETY: as above.
        unsafe { if suspended { sys::KJob_Suspend(job) } else { sys::KJob_Resume(job) } };
        Ok(())
    }

    /// `kill()`, as from a button: the handler is asked. Whether it has ended.
    fn kill(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as above.
        Ok(unsafe { sys::KJob_Kill(self.raw(ui)?.as_ptr()) })
    }

    /// `errorText()`: why it failed, as [`finish`](Self::finish) was told, in the markup that KDE and Plasma pass on.
    ///
    /// For tests: that a file's name in it is none.
    fn error_text(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::KJob_ErrorText(self.raw(ui)?.as_ptr())) };
        Ok(text.as_str().into_owned())
    }

    /// `emitResult()`: it is done, or it failed, and this is why. It is shown no more, and
    /// deletes itself once the event loop is reached.
    ///
    /// Plasma reads the reason as markup, always (`Body.qml`, Plasma 6.8.4), and could load a picture that a file's name asks for. Nobody else
    /// shows it.
    fn finish(&self, ui: KdeUiThread, failure: Option<&str>) -> Result<(), KdeQtObjectGone> {
        // `KJob::UserDefinedError`, which is no enum's that the generator projects.
        const FAILED: c_int = 100;
        let job = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and of the subclass that these protected functions need.
        unsafe {
            if let Some(failure) = failure {
                sys::KJob_SetError(job, FAILED);
                sys::KJob_SetErrorText(job, lent(&escaped(failure)));
            }
            sys::KJob_EmitResult(job);
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KJob>> KdeJobMethods for H {}

/// `new KStatusBarJobTracker(window, true)`: shows jobs in a window, each with a bar and
/// "Stop". The window owns it.
///
/// Make it after the widget that the jobs' rows go into: Qt deletes a window's children in the
/// order they came in, and a row says goodbye to its tracker.
pub fn new_window_job_tracker<W>(ui: KdeUiThread, window: &W) -> Result<KdeQtParented<sys::KStatusBarJobTracker>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    // SAFETY: alive, on its thread, and a QWidget at this address; it owns the tracker.
    Ok(unsafe { KdeQtParented::from_raw(ui, sys::KStatusBarJobTracker_New3(window.raw(ui)?.as_ptr().cast(), true)) })
}

/// A job's row: what it does and what it is about, as they are, and then the widget that
/// `tracker` makes for it. It is hidden, and that widget goes when the job has finished.
pub fn new_job_row(
    ui: KdeUiThread,
    tracker: &KdeQtParented<sys::KStatusBarJobTracker>,
    job: &KdeQtParented<sys::KJob>,
    activity: &str,
    about: &str,
) -> Result<(KdeQtOwned<sys::QWidget>, KdeQtParented<sys::QLabel>), KdeQtObjectGone> {
    const BAR: c_int = sys::KSTATUSBARJOBTRACKER_STATUSBARMODE_PROGRESSONLY as c_int;
    const PLAIN_TEXT: c_int = sys::QT_TEXTFORMAT_PLAINTEXT as c_int;
    let (tracker, job) = (tracker.as_ptr_now(ui)?, job.as_ptr_now(ui)?);
    // SAFETY: both alive, on their thread. The row and the labels are new; the layout and what
    // is in it become the row's. The tracker makes the job's widget as it is registered, and
    // forgets it when that is deleted, with its row or by the tracker.
    unsafe {
        let row: KdeQtOwned<sys::QWidget> = KdeQtOwned::from_raw_object(ui, sys::QWidget_New2());
        sys::QWidget_SetVisible(row.as_ptr(), false);
        let layout: *mut sys::QBoxLayout = sys::QHBoxLayout_New(row.as_ptr()).cast();
        // Above and below, the tracker's widget has margins of its own.
        let [mut left, mut above, mut right, mut below]: [c_int; 4] = [0; 4];
        sys::QLayout_GetContentsMargins(layout.cast(), &raw mut left, &raw mut above, &raw mut right, &raw mut below);
        sys::QLayout_SetContentsMargins(layout.cast(), left, 0, 0, 0);
        let label = |text: &str| {
            let label: KdeQtOwned<sys::QLabel> = KdeQtOwned::from_raw_object(ui, sys::QLabel_New2());
            sys::QLabel_SetTextFormat(label.as_ptr(), PLAIN_TEXT);
            sys::QLabel_SetText(label.as_ptr(), lent(text));
            label.adopted(ui, |label| sys::QBoxLayout_AddWidget(layout, label.cast()))
        };
        let activity = label(activity);
        label(about);
        sys::KStatusBarJobTracker_RegisterJob(tracker, job);
        sys::KStatusBarJobTracker_SetStatusBarMode(tracker, BAR);
        sys::KStatusBarJobTracker_Percent(tracker, job, sys::KJob_Percent(job));
        // addWidget(QWidget*, int stretch)
        sys::QBoxLayout_AddWidget2(layout, sys::KStatusBarJobTracker_Widget(tracker, job), 1);
        Ok((row, activity))
    }
}

thread_local! {
    static HANDLERS: KdeCallbackState<KdeJobHandlers> = const { KdeCallbackState::new() };
}

/// A job whose handlers have gone is one that is being deleted; it may do as it likes.
fn ask(running: &'static str, job: *mut sys::KJob, which: impl FnOnce(&KdeJobHandlers) -> &dyn Fn(KdeUiThread) -> bool) -> bool {
    callback::enter(running, |ui| callback::state_of::<sys::KJob, _>(&HANDLERS, job).is_none_or(|handlers| which(&handlers)(ui)))
}

unsafe extern "C" fn do_kill(job: *mut sys::KJob) -> bool {
    ask("KJob::doKill", job, |handlers| &handlers.kill)
}

unsafe extern "C" fn do_suspend(job: *mut sys::KJob) -> bool {
    ask("KJob::doSuspend", job, |handlers| &handlers.suspend)
}

unsafe extern "C" fn do_resume(job: *mut sys::KJob) -> bool {
    ask("KJob::doResume", job, |handlers| &handlers.resume)
}
