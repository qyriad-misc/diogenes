//! The application object, and the order things are started in.

use std::cell::Cell;
use std::ffi::{CStr, CString, OsString, c_char, c_int};
use std::fmt;
use std::os::unix::ffi::OsStringExt as _;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::item_model;
use crate::ownership::{self, KdeQtOwned, KdeQtParented};
use crate::runtime_versions::{KdeRuntimeVersions, demand_the_qt_we_were_built_against};
use crate::string::lent;
use crate::thread::KdeUiThread;

/// Who the application is, as `KAboutData` wants it.
#[derive(Debug, Clone, Copy)]
pub struct KdeApplicationIdentity<'a> {
    /// Names the config file (`<component>rc`), the `.rc` file's directory and the
    /// D-Bus paths of the windows. Lower case by convention: `ark`.
    pub component_name: &'a str,
    /// The gettext domain translations are looked up in.
    pub translation_domain: &'a str,
    /// What a person reads in the title bar and in About.
    pub display_name: &'a str,
    pub version: &'a str,
    pub short_description: &'a str,
    /// An SPDX identifier: `MIT`. KDE knows the text of some licences; of any other
    /// About shows this identifier.
    pub licence: &'a str,
    /// Whole: "© 2026 The Shell Collectors". May be empty.
    pub copyright: &'a str,
    /// Where to read more: a URL. May be empty.
    pub homepage: &'a str,
    /// Who made it, one name each.
    pub authors: &'a [&'a str],
    /// `kde.org` for Ark. Reversed, it begins the D-Bus name.
    pub organization_domain: &'a str,
    /// The `.desktop` file's name without the extension: `org.kde.ark`. The
    /// compositor finds the window's icon by it, and portals the application. The
    /// application's icon has that name in the icon theme, and its last label ends the
    /// D-Bus name.
    /// `KAboutData` would otherwise invent `org.kde.<component>`, whatever
    /// the organization is.
    pub desktop_file_name: &'a str,
    /// Where Help, Report Bug… goes: an address or a URL. `KAboutData` would
    /// otherwise send reports to KDE's tracker, and offer a donation to KDE,
    /// for a program that is not KDE's (0004, amendment 14).
    pub bug_address: &'a str,
}

/// The running application: a `QApplication` set up as a KDE application.
///
/// It is never destroyed. Widgets, icons and Qt's own statics would have to
/// go first, in an order nobody states; every handle in this crate would have
/// to be told; and the process is about to end anyway. The process leaves
/// through [`KdeApplication::quit`] and the end of [`KdeApplication::run`]
/// (0004 Deferred 4), and a [`KdeUiThread`] is good for ever.
///
/// So nothing waits for work on Qt's own thread pool, as `~QCoreApplication`
/// would: whoever puts some there ends it before `run` returns.
#[derive(Debug)]
pub struct KdeApplication {
    ui: KdeUiThread,
    /// The last label of [`KdeApplicationIdentity::desktop_file_name`].
    pub(crate) last_label_of_id: String,
    /// `argc` and `argv`, as Qt keeps rewriting them.
    arguments: KdeArguments,
}

#[derive(Debug)]
struct KdeArguments {
    count: *const c_int,
    texts: *const *mut c_char,
}

static STARTED: AtomicBool = AtomicBool::new(false);

impl KdeApplication {
    /// Starts Qt and KDE in the order Ark does (0004 D1.4): `QApplication`,
    /// the translation domain, `KAboutData`, `KCrash`. The next step is
    /// [`KdeApplication::register_on_bus`], and windows come after that.
    ///
    /// The calling thread becomes the UI thread; make it the main one.
    /// `arguments` are the process's, program name first; Qt takes out the
    /// options it knows (`-platform`, `-style`).
    pub fn new(
        identity: KdeApplicationIdentity<'_>,
        arguments: impl IntoIterator<Item = OsString>,
    ) -> Result<Self, KdeStartError> {
        demand_the_qt_we_were_built_against();
        if let Some(mismatch) = KdeRuntimeVersions::read().mismatch() {
            // Said and not refused: most such programs work, and if this one
            // does not, the reason is now in the log.
            eprintln!("Warning: {mismatch}.");
        }

        let arguments: Vec<CString> = arguments
            .into_iter()
            .enumerate()
            .map(|(position, argument)| {
                CString::new(argument.into_encoded_bytes()).map_err(|_| KdeStartError::ArgumentHoldsNul { position })
            })
            .collect::<Result<_, _>>()?;

        if STARTED.swap(true, Ordering::SeqCst) {
            return Err(KdeStartError::AlreadyStarted);
        }

        // Qt keeps a reference to `argc` and the pointer `argv`, rewrites
        // both, and reads them for as long as the application exists: ever.
        let mut argv: Vec<*mut c_char> = arguments.into_iter().map(CString::into_raw).collect();
        let argc: &'static mut c_int = Box::leak(Box::new(c_int::try_from(argv.len()).map_err(|_| KdeStartError::TooManyArguments)?));
        argv.push(std::ptr::null_mut());
        let argv: *mut *mut c_char = argv.leak().as_mut_ptr();
        let argc: *mut c_int = argc;

        // SAFETY: `argc` and `argv` are as `main` would get them, writable
        // and valid for ever. This is the only application object of the
        // process (`STARTED`).
        unsafe { sys::QApplication_New(argc, argv) };
        // SAFETY: constructed on this thread just now, and never destroyed.
        let ui = unsafe { KdeUiThread::claim() };

        // SAFETY: a static function that copies its argument.
        unsafe { sys::KLocalizedString_SetApplicationDomain(lent(identity.translation_domain)) };
        set_about_data(ui, identity);
        set_window_icon(ui, identity.desktop_file_name);
        // SAFETY: a static function; it reads the KAboutData set above.
        unsafe { sys::KCrash_Initialize() };

        let last_label_of_id = identity.desktop_file_name.rsplit('.').next().unwrap_or_default().to_owned();
        Ok(KdeApplication { ui, last_label_of_id, arguments: KdeArguments { count: argc, texts: argv } })
    }

    /// The process's arguments without the options Qt has taken for itself and with
    /// their values, program name first, byte for byte as they came.
    /// (`QCoreApplication::arguments()` has them as `QString`s, which cannot hold every
    /// file's name.)
    pub fn arguments(&self) -> Vec<OsString> {
        // SAFETY: `new` made both, to live for ever, and Qt changes them only while an
        // application object is constructed. What is left are the first `count` of the
        // NUL-terminated strings `new` put there.
        unsafe {
            let count = usize::try_from(*self.arguments.count).unwrap_or(0);
            (0..count).map(|nth| OsString::from_vec(CStr::from_ptr(*self.arguments.texts.add(nth)).to_bytes().to_vec())).collect()
        }
    }

    pub fn ui(&self) -> KdeUiThread {
        self.ui
    }

    /// Runs the event loop until [`KdeApplication::quit`] or the last window
    /// closes, and returns the process's exit status.
    ///
    /// # Panics
    ///
    /// Inside a callback, which ends the process: a loop begun there would delete what
    /// was dropped there ([`KdeQtOwned`]), and Qt is still in the middle of using that.
    pub fn run(self) -> ExitCode {
        assert!(!callback::is_running(), "KdeApplication::run was called in a callback of Qt's; the event loop is what `main` ends with");
        ownership::delete_what_was_dropped_before_the_loop(self.ui);
        callback::loop_begins();
        // SAFETY: a static function that needs the application object, which
        // exists, on its thread, which `self.ui` proves.
        let status = unsafe { sys::QApplication_Exec() };
        self.delete_what_waits();
        ExitCode::from(u8::try_from(status).unwrap_or(1))
    }

    /// `sendPostedEvents(nullptr, QEvent::DeferredDelete)`, as often as deleting leaves
    /// more to delete.
    ///
    /// `exec` does it once as it ends. That may delete the last window, and its style
    /// then deletes *later* what it kept for each widget. `~QCoreApplication` would see
    /// to that; here it would wait for the process's static destructors, after which
    /// Qt's animation timer is gone: Breeze crashed there whenever a fade was under
    /// way.
    fn delete_what_waits(&self) {
        const DEFERRED_DELETE: c_int = sys::QEVENT_TYPE_DEFERREDDELETE as c_int;
        // Each round is about what the one before has deleted: window, widgets, style.
        // More than a few would be something that posts itself for ever.
        const ROUNDS: usize = 8;
        for _ in 0..ROUNDS {
            // sendPostedEvents(QObject* receiver, int event_type)
            // SAFETY: a static function that needs the application object, on its thread.
            unsafe { sys::QCoreApplication_SendPostedEvents2(std::ptr::null_mut(), DEFERRED_DELETE) };
        }
    }

    /// `QCoreApplication::processEvents()`: handles what is waiting and
    /// returns. An application that calls this in a handler makes Qt re-enter
    /// it. Objects deleted "later" are deleted by the loop only.
    ///
    /// For tests: to look at what Qt makes of one step before the next is taken.
    ///
    /// Refused, with a panic, while a model is being changed or asked.
    pub fn process_events(_ui: KdeUiThread) {
        item_model::refuse_during_a_change();
        // SAFETY: a static function that needs the application object.
        unsafe { sys::QCoreApplication_ProcessEvents() };
    }

    /// `qApp->isSavingSession()`: the desktop is ending the session, and that is why windows are
    /// asked to close.
    pub fn is_session_ending(_ui: KdeUiThread) -> bool {
        // SAFETY: there is an application object (`ui`), and this crate makes it a QApplication,
        // which starts with its QCoreApplication and its QGuiApplication (upcasts.rs).
        unsafe { sys::QGuiApplication_IsSavingSession(sys::QCoreApplication_Instance().cast()) }
    }

    /// Ends the event loop once Qt gets back to it.
    ///
    /// `QCoreApplication::exit(0)` and not `quit()`, which on a desktop asks first, by the same
    /// event as one from outside (`on_quit_from_outside`).
    pub fn quit(_ui: KdeUiThread) {
        // SAFETY: a static function that needs the application object.
        unsafe { sys::QCoreApplication_Exit() };
    }

    /// Has `asked` run instead of ending the program when something outside asks for that: the
    /// method `quit` of `/MainApplication` on the session bus, which Qt has in every program.
    /// Qt would close every window, dialogs of KDE's among them, and end the event loop,
    /// whatever holds it.
    ///
    /// Such a request is a `QEvent::Quit` that is `spontaneous()`. The one by which Qt ends a
    /// program that has nothing left to show or to do is not, and is let through. (Verified by
    /// experiment, decision 0027.)
    pub fn on_quit_from_outside(ui: KdeUiThread, asked: impl Fn(KdeUiThread) + 'static) {
        // SAFETY: the application object exists. The filter is new, has no parent, and is never
        // deleted; it is constructed by `QObject_New`, which makes the overridable subclass.
        unsafe {
            let filter = KdeQtParented::<sys::QObject>::from_raw(ui, sys::QObject_New());
            callback::table(&QUIT_ASKED).insert(ui, &filter, OnQuitAsked(Box::new(asked))).expect("the object is never deleted");
            let filter = filter.as_ptr_now(ui).expect("the object is never deleted");
            sys::QObject_OnEventFilter(filter, filter_quit);
            sys::QObject_InstallEventFilter(sys::QCoreApplication_Instance().cast(), filter);
        }
    }

    /// `QCoreApplication::quit()`: asks as something outside would.
    ///
    /// For tests: `quit` of `/MainApplication` without a session bus.
    pub fn ask_to_quit_as_from_outside(_ui: KdeUiThread) {
        // SAFETY: a static function that needs the application object.
        unsafe { sys::QCoreApplication_Quit() };
    }

    /// Whether `QApplication::activeWindow()` is another window of this program than these. Not if another program's is, or none.
    pub fn is_another_window_active(ui: KdeUiThread, than: &[KdeQtParented<sys::QWidget>]) -> bool {
        // SAFETY: a static function that needs the application object; what it answers is only compared.
        let active = unsafe { sys::QApplication_ActiveWindow() };
        !active.is_null() && !than.iter().any(|window| window.as_ptr_now(ui) == Ok(active))
    }

    /// `QGuiApplication::mouseButtons() != Qt::NoButton`: whether somebody holds a button of the pointer down, in a window of this program, as far
    /// as Qt has been told.
    pub fn is_pointer_pressed(_ui: KdeUiThread) -> bool {
        // SAFETY: a static function that needs the application object.
        unsafe { sys::QGuiApplication_MouseButtons() != 0 }
    }

    /// `QApplication::setFont`, with letters of this many points.
    ///
    /// For tests: that somebody chooses larger ones while the program runs.
    pub fn set_font_size(_ui: KdeUiThread, points: i32) {
        // SAFETY: static functions that need the application object; the font is a value for us to delete, and is copied.
        unsafe {
            let font: KdeQtOwned<sys::QFont> = KdeQtOwned::from_raw(sys::QApplication_Font());
            sys::QFont_SetPointSize(font.as_ptr(), points);
            sys::QApplication_SetFont(font.as_ptr());
        }
    }

    /// `QApplication::setStyle(name)`. Says whether there is such a style.
    ///
    /// For tests: of what one style does with the room that it is given, on a desktop where another is set.
    pub fn set_style(_ui: KdeUiThread, name: &str) -> bool {
        // SAFETY: a static function that needs the application object, which keeps the style; the name is read during the call.
        !unsafe { sys::QApplication_SetStyle2(lent(name)) }.is_null()
    }

    /// `QGuiApplication::setLayoutDirection(Qt::RightToLeft)`, or from left to right.
    ///
    /// For tests: there is no translation yet into a language that is read so.
    pub fn set_reads_from_the_right(_ui: KdeUiThread, from_the_right: bool) {
        let direction = if from_the_right { sys::QT_LAYOUTDIRECTION_RIGHTTOLEFT } else { sys::QT_LAYOUTDIRECTION_LEFTTORIGHT };
        // SAFETY: a static function that needs the application object.
        unsafe { sys::QGuiApplication_SetLayoutDirection(direction as c_int) };
    }

    /// Keeps the event loop going without a window, until what this answers is dropped.
    pub fn hold(_ui: KdeUiThread) -> KdeApplicationHold {
        // SAFETY: the application object exists, which is what a locker without an event loop of its own is about; it is ours to delete.
        KdeApplicationHold(unsafe { KdeQtOwned::from_raw(sys::QEventLoopLocker_New()) })
    }

    /// Runs `then` once, after this long, from the event loop.
    pub fn run_after(ui: KdeUiThread, wait: Duration, then: impl FnOnce(KdeUiThread) + 'static) {
        // SAFETY: the application object exists, and owns the timer, which `timed_out` deletes.
        unsafe {
            let timer = KdeQtParented::<sys::QTimer>::from_raw(ui, sys::QTimer_New2(sys::QCoreApplication_Instance().cast()));
            callback::table(&WAITING).insert(ui, &timer, AfterWaiting(Cell::new(Some(Box::new(then))))).expect("it was made just now");
            let timer = timer.as_ptr_now(ui).expect("it was made just now");
            sys::QTimer_SetSingleShot(timer, true);
            sys::QTimer_Connect_Timeout(timer, timed_out);
            sys::QTimer_Start(timer, c_int::try_from(wait.as_millis()).unwrap_or(c_int::MAX));
        }
    }
}

/// While there is one, the last window that closes does not end the program: a `QEventLoopLocker`, as a `KJob` has one.
/// Dropping the last one ends the program if no window is open then.
#[derive(Debug)]
pub struct KdeApplicationHold(#[expect(dead_code, reason = "it is had, and not used")] KdeQtOwned<sys::QEventLoopLocker>);

struct OnQuitAsked(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnQuitAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnQuitAsked(…)")
    }
}

type Waiting = Box<dyn FnOnce(KdeUiThread)>;

struct AfterWaiting(Cell<Option<Waiting>>);

impl fmt::Debug for AfterWaiting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AfterWaiting(…)")
    }
}

thread_local! {
    static QUIT_ASKED: KdeCallbackState<OnQuitAsked> = const { KdeCallbackState::new() };
    static WAITING: KdeCallbackState<AfterWaiting> = const { KdeCallbackState::new() };
}

/// `QObject::eventFilter`, for every event of every object of the program: so the one that is
/// meant is told from the others before anything else is done.
unsafe extern "C" fn filter_quit(filter: *mut sys::QObject, _watched: *mut sys::QObject, event: *mut sys::QEvent) -> bool {
    const QUIT: c_int = sys::QEVENT_TYPE_QUIT as c_int;
    // SAFETY: Qt passes a live event.
    if unsafe { sys::QEvent_Type(event) != QUIT || !sys::QEvent_Spontaneous(event) } {
        return false;
    }
    callback::enter("the event filter for QEvent::Quit", |ui| {
        if let Some(asked) = callback::state_of::<sys::QObject, _>(&QUIT_ASKED, filter) {
            (asked.0)(ui);
        }
        true
    })
}

unsafe extern "C" fn timed_out(timer: *mut sys::QTimer) {
    callback::enter("the slot of QTimer::timeout", |ui| {
        // SAFETY: Qt passes the timer, alive; deletion waits for the event loop.
        unsafe { sys::QObject_DeleteLater(timer.cast()) };
        if let Some(then) = callback::state_of::<sys::QTimer, _>(&WAITING, timer).and_then(|waiting| waiting.0.take()) {
            then(ui);
        }
    });
}

/// `setWindowIcon(QIcon::fromTheme(name, windowIcon()))`, as Ark and Dolphin do. The About
/// dialog shows it, and X11's window managers do. On Wayland a compositor may take the one
/// that the `.desktop` file names.
fn set_window_icon(_ui: KdeUiThread, name: &str) {
    // SAFETY: two values for us to delete, alive while they are copied from.
    unsafe {
        let otherwise: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QGuiApplication_WindowIcon());
        // fromTheme(const QString& name, const QIcon& fallback)
        let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme2(lent(name), otherwise.as_ptr()));
        sys::QGuiApplication_SetWindowIcon(icon.as_ptr());
    }
}

fn set_about_data(_ui: KdeUiThread, identity: KdeApplicationIdentity<'_>) {
    const UNKNOWN: c_int = sys::KABOUTLICENSE_LICENSEKEY_UNKNOWN;
    // KAboutData(componentName, displayName, version, shortDescription, licenseType)
    // SAFETY: copies its strings and returns an object for us to delete.
    let about: KdeQtOwned<sys::KAboutData> = unsafe {
        KdeQtOwned::from_raw(sys::KAboutData_New(
            lent(identity.component_name),
            lent(identity.display_name),
            lent(identity.version),
            lent(identity.short_description),
            UNKNOWN,
        ))
    };
    let raw = about.as_ptr();
    // SAFETY: `about` is alive until the end of this function; all copy
    // what they are given. The setters return `*this`, not a new object.
    unsafe {
        sys::KAboutData_SetOrganizationDomain(raw, lent(identity.organization_domain));
        sys::KAboutData_SetDesktopFileName(raw, lent(identity.desktop_file_name));
        sys::KAboutData_SetBugAddress(raw, lent(identity.bug_address));
        sys::KAboutData_SetCopyrightStatement(raw, lent(identity.copyright));
        sys::KAboutData_SetHomepage(raw, lent(identity.homepage));
        for author in identity.authors {
            // addAuthor(const QString& name)
            sys::KAboutData_AddAuthor2(raw, lent(author));
        }

        // A value for us to delete.
        let known: KdeQtOwned<sys::KAboutLicense> = KdeQtOwned::from_raw(sys::KAboutLicense_ByKeyword(lent(identity.licence)));
        match sys::KAboutLicense_Key(known.as_ptr()) {
            UNKNOWN => sys::KAboutData_SetLicenseText(raw, lent(identity.licence)),
            key => sys::KAboutData_SetLicense(raw, key),
        };
        sys::KAboutData_SetApplicationData(raw);
    }
}

/// Why the application could not be started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KdeStartError {
    AlreadyStarted,
    ArgumentHoldsNul { position: usize },
    TooManyArguments,
}

impl fmt::Display for KdeStartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KdeStartError::AlreadyStarted => write!(f, "this process already has a KDE application object, and Qt allows one per process"),
            KdeStartError::ArgumentHoldsNul { position } => {
                write!(f, "command-line argument {position} holds a NUL character, which cannot be passed to Qt")
            }
            KdeStartError::TooManyArguments => write!(f, "there are more command-line arguments than Qt can count"),
        }
    }
}

impl std::error::Error for KdeStartError {}
