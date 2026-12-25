//! The application's name on the session bus, through `KDBusService` (S1).

use std::ffi::{c_int, c_void};
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::application::KdeApplication;
use crate::callback;
use crate::ownership::KdeQtParented;
use crate::string::{KdeReturnedString, lent, read};
use crate::thread::KdeUiThread;

/// Whether a second start of the program is a second process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeInstancePolicy {
    /// One process. A second start hands its arguments to the first, as an
    /// activation, and **ends its own process** inside `register_on_bus`
    /// with the status the first replies.
    Unique,
    /// Each start is a process, with its process id in its bus name.
    Multiple,
}

/// The program was started again, or a D-Bus client activated it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeActivation {
    /// As the other process received them, program name first. When a client
    /// called `Activate`, this process's own program name and nothing else.
    pub arguments: Vec<String>,
    /// What relative paths among them are relative to.
    pub working_directory: String,
}

/// What to do when the session asks something of the application.
pub struct KdeBusHandlers {
    pub activated: Box<dyn Fn(KdeUiThread, KdeActivation)>,
    /// Open these URLs (percent-encoded): what a file manager sends.
    pub open_requested: Box<dyn Fn(KdeUiThread, Vec<String>)>,
}

impl fmt::Debug for KdeBusHandlers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KdeBusHandlers").finish_non_exhaustive()
    }
}

/// The name the application has on the session bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeBusName(pub String);

/// The application could not take its name on the session bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeBusError {
    /// `KDBusService::errorMessage`.
    pub reason: String,
}

impl fmt::Display for KdeBusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the application has no name on the session bus, so nothing can find or automate it: {}", self.reason)
    }
}

impl std::error::Error for KdeBusError {}

impl KdeApplication {
    /// Takes the application's bus name: the reversed organization domain and the last
    /// label of [`desktop_file_name`](crate::KdeApplicationIdentity::desktop_file_name).
    /// The last step before the first window (0004 D1.4), because a window exports its
    /// D-Bus objects as it is made.
    ///
    /// The two have to be one name: "The name of the desktop file must match the name of
    /// the D-Bus service" that D-Bus activation starts
    /// (<https://specifications.freedesktop.org/desktop-entry-spec/latest/dbus.html>).
    ///
    /// A failure is returned and not fatal; `KDBusService` on its own would
    /// end the process. The handlers live as long as the process.
    pub fn register_on_bus(&self, policy: KdeInstancePolicy, handlers: KdeBusHandlers) -> Result<KdeBusName, KdeBusError> {
        let ui = self.ui();
        let policy = match policy {
            KdeInstancePolicy::Unique => sys::DIO_KDE_DBUS_SERVICE_UNIQUE,
            KdeInstancePolicy::Multiple => sys::DIO_KDE_DBUS_SERVICE_MULTIPLE,
        };
        let options = c_int::try_from(policy | sys::DIO_KDE_DBUS_SERVICE_NO_EXIT_ON_FAILURE).expect("KDBusService's options are small");

        // `KDBusService` ends its name with `QCoreApplication::applicationName` and cannot
        // be told another (kdbusservice.cpp, `generateServiceName`). `KAboutData` makes
        // that the component name, which is `ark` for `org.kde.ark` and may be spelled
        // unlike the last label elsewhere. So it is the label for as long as that takes.
        // SAFETY: the application object exists and is never destroyed. It
        // becomes the service's parent, so the service is never deleted either.
        // The name is a string for us to free, and set names are copied.
        let service = unsafe {
            let component = KdeReturnedString::from_raw(sys::QCoreApplication_ApplicationName());
            sys::QCoreApplication_SetApplicationName(lent(&self.last_label_of_id));
            let service = sys::dio_kde_dbus_service_new(options, sys::QCoreApplication_Instance().cast());
            sys::QCoreApplication_SetApplicationName(lent(&component.as_str()));
            service
        };
        // SAFETY: just constructed, on this thread, with a parent. The handle
        // is made for its check of the class and then not needed.
        unsafe { KdeQtParented::<sys::KDBusService>::from_raw(ui, service) };

        // Never freed: the service holds this pointer until the process ends.
        let user: *mut c_void = Box::into_raw(Box::new(handlers)).cast();
        // SAFETY: `service` is alive for ever, and so is what `user` points
        // to, which is what both slots take it for.
        unsafe {
            sys::dio_kde_dbus_service_connect_activate_requested(service, user, Some(activate_requested));
            sys::dio_kde_dbus_service_connect_open_requested(service, user, Some(open_requested));
        }

        // SAFETY: `service` is alive; each function returns a string for us to free.
        unsafe {
            if sys::dio_kde_dbus_service_is_registered(service) {
                let name = KdeReturnedString::from_raw(sys::dio_kde_dbus_service_service_name(service));
                Ok(KdeBusName(name.as_str().into_owned()))
            } else {
                let reason = KdeReturnedString::from_raw(sys::dio_kde_dbus_service_error_message(service));
                Err(KdeBusError { reason: reason.as_str().into_owned() })
            }
        }
    }
}

/// # Safety
///
/// `texts` points to `count` strings that are valid during the call, or
/// `count` is 0.
unsafe fn read_all(texts: *const sys::libqt_string, count: usize) -> Vec<String> {
    // SAFETY: the caller's promise, for the array and for each string in it.
    (0..count).map(|index| unsafe { read(*texts.add(index)) }.into_owned()).collect()
}

unsafe extern "C" fn activate_requested(
    user: *mut c_void,
    arguments: *const sys::libqt_string,
    argument_count: usize,
    working_directory: sys::libqt_string,
) {
    callback::enter("the slot of KDBusService::activateRequested", |ui| {
        // SAFETY: `user` is the leaked `KdeBusHandlers` it was registered
        // with; the strings are the supplement's, lent for this call.
        let (handlers, activation) = unsafe {
            let activation = KdeActivation {
                arguments: read_all(arguments, argument_count),
                working_directory: read(working_directory).into_owned(),
            };
            (&*user.cast::<KdeBusHandlers>(), activation)
        };
        (handlers.activated)(ui, activation);
    });
}

unsafe extern "C" fn open_requested(user: *mut c_void, urls: *const sys::libqt_string, url_count: usize) {
    callback::enter("the slot of KDBusService::openRequested", |ui| {
        // SAFETY: as in `activate_requested`.
        let (handlers, urls) = unsafe { (&*user.cast::<KdeBusHandlers>(), read_all(urls, url_count)) };
        (handlers.open_requested)(ui, urls);
    });
}
