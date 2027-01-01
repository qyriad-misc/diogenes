//! Values in KDE's and the user's locale's words, and what sort of file a name is.
//!
//! These are functions over values: they hold no object that Qt could be in the
//! middle of using. So, unlike the rest of the toolkit, **a
//! [`KdeItemModelSource`](crate::KdeItemModelSource) may use them while it answers**,
//! which is what they are for.

use diogenes_kde_qt6c_sys as sys;

use std::ffi::c_int;

use crate::ownership::KdeQtOwned;
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;

/// `KFormat` and `QLocale`, as the user has set them.
#[derive(Debug)]
pub struct KdeLocaleFormat {
    format: KdeQtOwned<sys::KFormat>,
    locale: KdeQtOwned<sys::QLocale>,
}

impl KdeLocaleFormat {
    /// `KFormat()` and `QLocale()`: of the user's locale at this moment.
    pub fn new(_ui: KdeUiThread) -> Self {
        // SAFETY: new values for us to delete.
        unsafe { KdeLocaleFormat { format: KdeQtOwned::from_raw(sys::KFormat_New()), locale: KdeQtOwned::from_raw(sys::QLocale_New()) } }
    }

    /// The same of the locale of this name, as "he_IL".
    ///
    /// For tests: Qt reads the user's once.
    pub fn of_locale(_ui: KdeUiThread, name: &str) -> Self {
        // SAFETY: as for `new`; the name is read during the call.
        unsafe {
            let locale: KdeQtOwned<sys::QLocale> = KdeQtOwned::from_raw(sys::QLocale_New2(lent(name)));
            KdeLocaleFormat { format: KdeQtOwned::from_raw(sys::KFormat_New3(locale.as_ptr())), locale }
        }
    }

    /// `KFormat::formatByteSize(double)`: "4.0 MiB", in the units the user chose
    /// in `kdeglobals`. This is all `KIO::convertSize` does.
    pub fn byte_size(&self, bytes: u64) -> String {
        // SAFETY: alive; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::KFormat_FormatByteSize(self.format.as_ptr(), bytes as f64)) };
        text.as_str().into_owned()
    }

    /// `QLocale::toString(QDateTime::fromSecsSinceEpoch(seconds), ShortFormat)`: an
    /// instant, in local time. `None` for one that QDateTime cannot hold.
    pub fn short_date_time(&self, seconds: i64) -> Option<String> {
        const SHORT: c_int = sys::QLOCALE_FORMATTYPE_SHORTFORMAT as c_int;
        // SAFETY: a new value for us to delete; both are alive for the call that
        // reads them, which returns a string for us to free.
        unsafe {
            let instant: KdeQtOwned<sys::QDateTime> = KdeQtOwned::from_raw(sys::QDateTime_FromSecsSinceEpoch3(seconds));
            if !sys::QDateTime_IsValid(instant.as_ptr()) {
                return None;
            }
            // toString(const QDateTime&, FormatType)
            let text = KdeReturnedString::from_raw(sys::QLocale_ToString28(self.locale.as_ptr(), instant.as_ptr(), SHORT));
            Some(text.as_str().into_owned())
        }
    }

    /// `QDateTime(QDate(year, month, day), QTime(hour, minute)).toSecsSinceEpoch()`: when it is or was that where the user is.
    pub fn local_instant(year: i32, month: i32, day: i32, hour: i32, minute: i32) -> i64 {
        // SAFETY: new values for us to delete, each alive for the call that reads it.
        unsafe {
            let date: KdeQtOwned<sys::QDate> = KdeQtOwned::from_raw(sys::QDate_New4(year, month, day));
            let time: KdeQtOwned<sys::QTime> = KdeQtOwned::from_raw(sys::QTime_New4(hour, minute));
            let instant: KdeQtOwned<sys::QDateTime> = KdeQtOwned::from_raw(sys::QDateTime_New4(date.as_ptr(), time.as_ptr()));
            sys::QDateTime_ToSecsSinceEpoch(instant.as_ptr())
        }
    }

    /// `QLocale::toString(qulonglong)`: grouped as the locale does.
    pub fn count(&self, count: u64) -> String {
        // SAFETY: alive; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::QLocale_ToString2(self.locale.as_ptr(), count)) };
        text.as_str().into_owned()
    }

    /// `QLocale::positiveSign()`, and the count after it: "+12,356", so many more. The sign is the locale's: in some it has a mark of direction before
    /// it, which says on which side of the number it stands.
    pub fn count_added(&self, count: u64) -> String {
        // SAFETY: alive; returns a string for us to free.
        let sign = unsafe { KdeReturnedString::from_raw(sys::QLocale_PositiveSign(self.locale.as_ptr())) };
        format!("{}{}", sign.as_str(), self.count(count))
    }

    /// `QLocale::toString(number, 'f', decimals)` and `QLocale::percent()`: 99.6 with one decimal is "99.6%". The digits, the
    /// decimal mark, the groups and the sign are the locale's.
    pub fn percentage(&self, number: f64, decimals: u8) -> String {
        /// How the two stand together, in English. Whether there is a space between them belongs to the language, and Qt has nothing for
        /// it. It waits for the catalogue (0002 Deferred 3), in which a translator puts it in.
        const PERCENT_PATTERN: &str = "{number}%";
        // SAFETY: alive for both; each returns a string for us to free.
        let (number, sign) = unsafe {
            (
                KdeReturnedString::from_raw(sys::QLocale_ToString32(self.locale.as_ptr(), number, b'f' as std::ffi::c_char, c_int::from(decimals))),
                KdeReturnedString::from_raw(sys::QLocale_Percent(self.locale.as_ptr())),
            )
        };
        // The sign first: no number has one in it, and the pattern has only one.
        PERCENT_PATTERN.replace('%', &sign.as_str()).replace("{number}", &number.as_str())
    }
}

/// `QMimeDatabase`: what sort of file something is.
#[derive(Debug)]
pub struct KdeMimeDatabase(KdeQtOwned<sys::QMimeDatabase>);

/// A `QMimeType`, as far as a list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeMimeType {
    /// `application/zip`
    pub name: String,
    /// In words, in the user's language: "Zip archive".
    pub comment: String,
    /// Its icon. Not every theme has every one.
    pub icon: String,
    /// What to show instead, which themes do have: `package-x-generic`.
    pub generic_icon: String,
}

impl KdeMimeDatabase {
    pub fn new(_ui: KdeUiThread) -> Self {
        // SAFETY: a new value for us to delete.
        KdeMimeDatabase(unsafe { KdeQtOwned::from_raw(sys::QMimeDatabase_New()) })
    }

    /// `mimeTypeForFile(name, MatchExtension)`: by the name alone. No disk is asked,
    /// whether or not there is such a file. The first call of a process reads the
    /// database.
    pub fn type_of_name(&self, file_name: &str) -> KdeMimeType {
        const BY_NAME: c_int = sys::QMIMEDATABASE_MATCHMODE_MATCHEXTENSION as c_int;
        // SAFETY: alive; returns a value for us to delete.
        self.described(unsafe { KdeQtOwned::from_raw(sys::QMimeDatabase_MimeTypeForFile22(self.0.as_ptr(), lent(file_name), BY_NAME)) })
    }

    /// `mimeTypeForName(name)`. `None`: the database has none of that name.
    pub fn type_called(&self, name: &str) -> Option<KdeMimeType> {
        // SAFETY: alive; returns a value for us to delete, invalid if there is none.
        unsafe {
            let found: KdeQtOwned<sys::QMimeType> = KdeQtOwned::from_raw(sys::QMimeDatabase_MimeTypeForName(self.0.as_ptr(), lent(name)));
            sys::QMimeType_IsValid(found.as_ptr()).then(|| self.described(found))
        }
    }

    fn described(&self, found: KdeQtOwned<sys::QMimeType>) -> KdeMimeType {
        // SAFETY: `found` is alive; each returns a string for us to free.
        unsafe {
            KdeMimeType {
                name: KdeReturnedString::from_raw(sys::QMimeType_Name(found.as_ptr())).as_str().into_owned(),
                comment: KdeReturnedString::from_raw(sys::QMimeType_Comment(found.as_ptr())).as_str().into_owned(),
                icon: KdeReturnedString::from_raw(sys::QMimeType_IconName(found.as_ptr())).as_str().into_owned(),
                generic_icon: KdeReturnedString::from_raw(sys::QMimeType_GenericIconName(found.as_ptr())).as_str().into_owned(),
            }
        }
    }
}
