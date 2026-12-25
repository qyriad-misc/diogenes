//! The rules that make the raw Qt/KF6 ABI usable from Rust: who owns an
//! object, how strings and lists cross, where callback state lives, and
//! proof of being on the GUI thread (0004 D3).
//!
//! It is app-independent and plan-independent: it depends on
//! `diogenes-kde-qt6c-sys` and on nothing else of ours, which
//! `cargo xtask layout --check` enforces.
//!
//! What a reader needs to know before changing anything here:
//!
//! - **Thread.** Every call takes a [`KdeUiThread`], which exists only on the
//!   thread that made the application object.
//! - **Ownership.** [`KdeQtOwned`] is deleted by Rust, [`KdeQtParented`] by
//!   Qt. An object changes from the first to the second by being given to a
//!   function that adopts it, which consumes the first.
//! - **A Qt-owned object can be gone.** So calls on one return
//!   [`KdeQtObjectGone`] instead of touching freed memory.
//! - **Casts** go through [`KdeUpcastsTo`] and its table, `upcasts.rs`.
//! - **Callbacks** run in `callback::enter`, which stops a panic from
//!   unwinding into C++, and never hold a `RefCell` borrow while they or
//!   anything else call into Qt, because Qt calls back.

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod application;
mod bus;
mod callback;
mod class;
mod lifetime;
mod ownership;
mod runtime_versions;
mod string;
mod thread;
mod upcasts;
mod widget;
mod window;

pub use application::{KdeApplication, KdeApplicationIdentity, KdeStartError};
pub use bus::{KdeActivation, KdeBusError, KdeBusHandlers, KdeBusName, KdeInstancePolicy};
pub use callback::KdeCallbackTable;
pub use class::{KdeQtClass, KdeQtDeletable, KdeUpcastsTo};
pub use ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
pub use runtime_versions::{KdeRuntimeVersions, KdeVersionMismatch};
pub use string::KdeReturnedString;
pub use thread::KdeUiThread;
pub use widget::KdeWidgetMethods;
pub use window::{KdeStandardWindowOptions, KdeXmlGuiWindowMethods, new_xml_gui_window};

/// The C++ classes handles are parameterised by, and the enum constants
/// calls take, under upstream's names. The functions of the raw ABI are not
/// here: a missing one is wrapped in this crate, once (0004 D3.5).
pub mod qt {
    pub use diogenes_kde_qt6c_sys::{
        KABOUTLICENSE_LICENSEKEY_APACHE_V2, KABOUTLICENSE_LICENSEKEY_GPL_V2, KABOUTLICENSE_LICENSEKEY_GPL_V3,
        KABOUTLICENSE_LICENSEKEY_MIT, KABOUTLICENSE_LICENSEKEY_MPL_V2, KABOUTLICENSE_LICENSEKEY_UNKNOWN,
        KAboutLicense__LicenseKey, KDBusService, KMainWindow, KXmlGuiWindow, QApplication, QCoreApplication,
        QMainWindow, QObject, QWidget,
    };
}
