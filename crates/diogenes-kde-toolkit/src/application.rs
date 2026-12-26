//! The application object, and the order things are started in.

use std::ffi::{CStr, CString, OsString, c_char, c_int};
use std::fmt;
use std::os::unix::ffi::OsStringExt as _;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
use crate::item_model;
use crate::ownership::{self, KdeQtOwned};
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
    /// returns. For tests; an application that calls this in a handler makes
    /// Qt re-enter it. Objects deleted "later" are deleted by the loop only.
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
    pub fn quit(_ui: KdeUiThread) {
        // SAFETY: a static function that needs the application object.
        unsafe { sys::QCoreApplication_Quit() };
    }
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
