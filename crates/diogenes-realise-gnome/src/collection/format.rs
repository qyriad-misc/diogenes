//! How a typed value reads on GNOME (0003 D5.5). For visible cells only.
//!
//! Files (Nautilus 51.1) and File Roller (44.8) are followed, being the platform's
//! file manager and its archive manager:
//!
//! - **A size** is `g_format_size`, in powers of ten: "4.2 MB". Both do it
//!   (`nautilus-file.c`, `fr-window.c`).
//! - **A time** is the date as the locale writes it and the time to the minute, by
//!   the desktop's 12- or 24-hour setting. That is Files' "detailed" format
//!   (`nautilus-date-utilities.c`, skeletons `yMd, Hm` and `yMd, hm`), from GLib's
//!   formatter, since only ICU has the skeletons. Files' *default* is relative
//!   ("3 days ago") and is not used: what an archive says is a fixed fact, two
//!   entries of one month must be told apart, and such a cell would go stale while
//!   shown. File Roller too writes the date out.
//! - **A kind** is the description of its content type, which is translated and
//!   which File Roller shows.
//! - **A count** is grouped as the locale does. **A ratio** is a whole percentage. **A
//!   flag** is "Yes" or nothing to see. No first-party list with one was found.
//! - **Nothing known** is an empty cell.
//!
//! The words "Yes" and "Special File" are English until there is a design
//! for translation (0012 Deferred 2).

use diogenes_store::job::JobTimestamp;
use diogenes_store::{CellKind, CellValue, legible_text};
use gtk::prelude::*;
use gtk::{gio, glib};

/// Whether the time is written "14:30" or "02:30 PM".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeClockFormat {
    /// "14:30". The setting's default.
    TwentyFourHours,
    /// "02:30 PM".
    TwelveHours,
}

const INTERFACE_SCHEMA: &str = "org.gnome.desktop.interface";
pub(super) const CLOCK_FORMAT_KEY: &str = "clock-format";

/// The desktop's settings, if their schema is installed. `gio::Settings::new` ends
/// the process where it is not (0010 D6.1).
///
/// In a Flatpak these are the sandbox's own and not the desktop's, whose are to be had
/// from the settings portal. Not done here.
pub(super) fn desktop_interface_settings() -> Option<gio::Settings> {
    let schema = gio::SettingsSchemaSource::default()?.lookup(INTERFACE_SCHEMA, true)?;
    schema.has_key(CLOCK_FORMAT_KEY).then(|| gio::Settings::new(INTERFACE_SCHEMA))
}

/// Whether the desktop's database of content types is there: the shared-mime-info package, a part of
/// the GNOME runtime and of every distribution's GTK. Without it no name says anything.
pub(super) fn knows_content_types() -> bool {
    !gio::content_type_is_unknown(&gio::content_type_guess(Some("a.txt"), None::<&[u8]>).0)
}

impl GnomeClockFormat {
    pub(super) fn of(settings: Option<&gio::Settings>) -> Self {
        match settings.map(|settings| settings.string(CLOCK_FORMAT_KEY)) {
            Some(format) if format == "12h" => Self::TwelveHours,
            _ => Self::TwentyFourHours,
        }
    }
}

/// How values are written. The module says why like this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeCellFormat {
    /// How a time is written.
    pub clock: GnomeClockFormat,
}

impl GnomeCellFormat {
    /// As the desktop is set now. For what is shown once; a list follows the setting.
    pub(crate) fn of_the_desktop() -> Self {
        Self { clock: GnomeClockFormat::of(desktop_interface_settings().as_ref()) }
    }

    /// The text of one cell.
    pub fn text(&self, value: CellValue<'_>) -> String {
        match value {
            CellValue::Text(text) => legible_text(text).into_owned(),
            CellValue::ByteCount(bytes) => glib::format_size(bytes).into(),
            CellValue::Timestamp(instant) => self.timestamp(instant),
            CellValue::Kind(kind) => match content_type(kind) {
                Some(content_type) => gio::content_type_get_description(&content_type).into(),
                None => "Special File".to_owned(),
            },
            CellValue::Count(count) => grouped(count),
            CellValue::Ratio { whole: 0, .. } | CellValue::Flag(false) | CellValue::Absent => String::new(),
            // Rounded to the nearest; in u128 because an archive may say anything.
            CellValue::Ratio { part, whole } => {
                let (part, whole) = (u128::from(part), u128::from(whole));
                format!("{}%", (part * 100 + whole / 2) / whole)
            }
            CellValue::Flag(true) => "Yes".to_owned(),
        }
    }

    fn timestamp(&self, instant: JobTimestamp) -> String {
        let pattern = match self.clock {
            GnomeClockFormat::TwentyFourHours => "%x %H:%M",
            GnomeClockFormat::TwelveHours => "%x %I:%M %p",
        };
        glib::DateTime::from_unix_local(instant.seconds)
            .and_then(|local| local.format(pattern))
            .map(Into::into)
            // GLib knows the years 1 to 9999. Say what the archive said, as `date` takes it.
            .unwrap_or_else(|_| format!("@{}", instant.seconds))
    }
}

/// `None`: a device, a pipe or a socket, and which is not known.
fn content_type(kind: CellKind<'_>) -> Option<glib::GString> {
    match kind {
        CellKind::Directory => Some("inode/directory".into()),
        CellKind::Symlink => Some("inode/symlink".into()),
        // By name alone. There is no such file. The extension is the one shown, and a NUL would
        // end the process here too.
        CellKind::File { name } => Some(gio::content_type_guess(Some(&*legible_text(name)), None::<&[u8]>).0),
        CellKind::Special => None,
    }
}

/// The picture of its content type in the icon theme, in colour, as both apps have it.
pub(super) fn icon(kind: CellKind<'_>) -> gio::Icon {
    gio::content_type_get_icon(content_type(kind).as_deref().unwrap_or("application/octet-stream"))
}

/// With the locale's thousands separators, which only C's `printf` family puts in.
fn grouped(count: u64) -> String {
    // SAFETY: the format takes exactly one `unsigned long long`, which a `u64` is on
    // Linux; the result is a new NUL-terminated string that `from_glib_full` frees.
    let text: glib::GString = unsafe {
        glib::translate::from_glib_full(glib::ffi::g_strdup_printf(c"%'llu".as_ptr(), std::ffi::c_ulonglong::from(count)))
    };
    text.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMAT: GnomeCellFormat = GnomeCellFormat { clock: GnomeClockFormat::TwentyFourHours };

    /// In the C locale, which a test binary is in: nothing has called `setlocale`.
    #[test]
    fn values_read_as_files_and_file_roller_write_them() {
        let texts = [
            (CellValue::Text("a b"), "a b"),
            (CellValue::Text("nul\0hidden.exe"), "nul\u{FFFD}hidden.exe"),
            (CellValue::ByteCount(4_200_000), "4.2\u{a0}MB"),
            (CellValue::Kind(CellKind::Special), "Special File"),
            (CellValue::Count(1234), "1234"),
            (CellValue::Ratio { part: 1, whole: 3 }, "33%"),
            (CellValue::Ratio { part: 2, whole: 3 }, "67%"),
            (CellValue::Ratio { part: u64::MAX, whole: 1 }, "1844674407370955161500%"),
            (CellValue::Ratio { part: 5, whole: 0 }, ""),
            (CellValue::Flag(true), "Yes"),
            (CellValue::Flag(false), ""),
            (CellValue::Absent, ""),
        ];
        for (value, expected) in texts {
            assert_eq!(FORMAT.text(value), expected, "{value:?}");
        }
    }

    /// The archive has a say in every one of these, and GLib takes C strings.
    #[test]
    fn a_name_with_a_nul_has_a_type_and_an_icon() {
        for name in ["nul\0hidden.txt", "\0", ""] {
            let kind = CellKind::File { name };
            assert!(!FORMAT.text(CellValue::Kind(kind)).is_empty(), "{name:?}");
            let _ = icon(kind);
        }
        // Whatever this machine's database makes of a `.txt`, and if it has none, nothing.
        let type_of = |name| content_type(CellKind::File { name });
        assert_eq!(type_of("nul\0hidden.txt"), type_of("nul-hidden.txt"));
    }

    #[test]
    fn a_time_follows_the_clock_setting_and_one_beyond_glib_is_still_shown() {
        let afternoon = |hours: i64| CellValue::Timestamp(JobTimestamp { seconds: hours * 3600, nanos: 0 });
        let twelve = GnomeCellFormat { clock: GnomeClockFormat::TwelveHours };
        for hours in 0..24 {
            assert!(!FORMAT.text(afternoon(hours)).ends_with('M'));
            assert!(twelve.text(afternoon(hours)).ends_with('M'));
        }
        let beyond = CellValue::Timestamp(JobTimestamp { seconds: i64::MAX, nanos: 0 });
        assert_eq!(FORMAT.text(beyond), format!("@{}", i64::MAX));
    }
}
