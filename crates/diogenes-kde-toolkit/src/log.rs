//! `QLoggingCategory`: a log that is off until somebody asks for it, with `QT_LOGGING_RULES` or in KDebugSettings.

use std::ffi::CString;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::ownership::KdeQtOwned;
use crate::string::lent;
use crate::thread::KdeUiThread;

/// A category that writes debug messages, and only if they are asked for by its name.
pub struct KdeLogCategory {
    /// Never deleted: Qt has it in a list for as long as the process runs.
    category: *const sys::QLoggingCategory,
}

impl fmt::Debug for KdeLogCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KdeLogCategory(…)")
    }
}

impl KdeLogCategory {
    /// `new QLoggingCategory(name, QtInfoMsg)`: without a rule for it, it writes no debug messages.
    ///
    /// # Panics
    ///
    /// If `name` has a NUL in it.
    pub fn new(_ui: KdeUiThread, name: &str) -> Self {
        let name = CString::new(name).expect("the name of a category holds no NUL");
        // Qt keeps the pointer.
        let name = Box::leak(name.into_boxed_c_str());
        // SAFETY: the name lives as long as the process, and so does the category.
        Self { category: unsafe { sys::dio_kde_log_category_new(name.as_ptr()) } }
    }

    /// `qCDebug(category).noquote() << message`. The message is only made if somebody reads it.
    pub fn debug(&self, message: impl FnOnce() -> String) {
        // SAFETY: the category is never deleted. The logger and the `QDebug` are ours to delete; that writes the message, which has been
        // copied. Where in which file it was is not known, which Qt takes as null.
        unsafe {
            if !sys::QLoggingCategory_IsDebugEnabled(self.category) {
                return;
            }
            let logger: KdeQtOwned<sys::QMessageLogger> = KdeQtOwned::from_raw(sys::QMessageLogger_New());
            let line: KdeQtOwned<sys::QDebug> = KdeQtOwned::from_raw(sys::QMessageLogger_Debug2(logger.as_ptr(), self.category));
            sys::QDebug_OperatorShiftLeft19(sys::QDebug_Noquote(line.as_ptr()), lent(&message()));
        }
    }
}
