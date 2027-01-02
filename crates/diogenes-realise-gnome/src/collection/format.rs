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
//! - **A ratio** is a percentage that never reads as 0 % or 100 % unless it is exactly
//!   that: "33%", "0.5%", "<0.1%". What it reads as is `ShareReading`'s to say (0055);
//!   here it is only written.
//! - **A count** is grouped as the locale does. **A flag** is "Yes" or nothing to see. No first-party list with one was found.
//! - **Nothing known** is an empty cell.
//!
//! The words "Yes" and "Special File" are English until there is a design
//! for translation (0012 Deferred 2).

use diogenes_store::job::JobTimestamp;
use diogenes_store::{CellKind, CellValue, ShareReading, legible_text};
use diogenes_ui_model::CellValueType;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::wording::fill;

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
            CellValue::Ratio { part, whole } => ShareReading::of(part, whole).map(share).unwrap_or_default(),
            CellValue::Flag(false) | CellValue::Absent => String::new(),
            CellValue::Flag(true) => "Yes".to_owned(),
        }
    }

    /// Texts one of which is as wide as any that this format ordinarily writes for such a value, in every font and locale:
    /// all of them are written by [`text`](Self::text). `None`: there is no widest one (0043 section 3).
    pub(super) fn widest_samples(&self, value: CellValueType) -> Option<Vec<String>> {
        let values: Vec<CellValue<'static>> = match value {
            // GLib rounds each to "1000.0 kB" and so on. And the largest there is.
            CellValueType::ByteCount => {
                let below_the_next_unit = (1..=6).map(|unit| CellValue::ByteCount(1000_u64.pow(unit) - 1));
                below_the_next_unit.chain([CellValue::ByteCount(u64::MAX)]).collect()
            }
            // Seven days, because many locales write the weekday; the last of a month, because they have two digits; and both
            // halves of the day.
            CellValueType::Timestamp => {
                let days = (1..=12).flat_map(|month| (22..=28).map(move |day| (month, day)));
                let instants = days.flat_map(|(month, day)| [10, 22].map(|hour| glib::DateTime::from_local(2026, month, day, hour, 58, 0.0)));
                instants.filter_map(Result::ok).map(|instant| CellValue::Timestamp(JobTimestamp { seconds: instant.to_unix(), nanos: 0 })).collect()
            }
            // An archive may claim any ratio. One above this ends in "…".
            CellValueType::Ratio => {
                let shares = [(999, 100), (9999, 10_000), (1004, 1000)];
                shares.into_iter().map(|(part, whole)| CellValue::Ratio { part, whole }).collect()
            }
            CellValueType::Flag => vec![CellValue::Flag(true)],
            CellValueType::Text | CellValueType::Kind | CellValueType::Count => return None,
        };
        Some(values.into_iter().map(|value| self.text(value)).collect())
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

/// How a percentage is written, in English. Whether there is a space before the sign, and which sign it is, belongs to the language,
/// and GLib has nothing for it. It waits for the catalogue (0002 Deferred 3), in which a translator changes it.
const PERCENT_PATTERN: &str = "{number}%";

/// The number in the locale's digits, with its decimal mark and its groups, and with exactly the decimals that it is to have.
fn share(reading: ShareReading) -> String {
    let (sign, percent) = reading.sign_and_percent();
    let (number, decimals) = percent.number_and_decimals();
    // SAFETY: the format takes an `int` and a `double`; the result is a new NUL-terminated string that `from_glib_full` frees.
    let number: glib::GString = unsafe {
        glib::translate::from_glib_full(glib::ffi::g_strdup_printf(c"%'.*f".as_ptr(), std::ffi::c_int::from(decimals), number))
    };
    format!("{sign}{}", fill(PERCENT_PATTERN, &[("number", &number)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMAT: GnomeCellFormat = GnomeCellFormat { clock: GnomeClockFormat::TwentyFourHours };

    const ALONE: &str = "DIOGENES_TEST_ALONE";

    /// In the C locale, which a process is in until somebody calls `setlocale`. GTK does when it is initialised, for every test that shares the
    /// process, so this one runs in one of its own.
    #[test]
    fn values_read_as_files_and_file_roller_write_them() {
        if std::env::var_os(ALONE).is_none() {
            let this = "collection::format::tests::values_read_as_files_and_file_roller_write_them";
            let output = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", this, "--nocapture"]).env(ALONE, "1").output().unwrap();
            let said = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success() && said.contains("1 passed"), "{said}{}", String::from_utf8_lossy(&output.stderr));
            return;
        }
        let texts = [
            (CellValue::Text("a b"), "a b"),
            (CellValue::Text("nul\0hidden.exe"), "nul\u{FFFD}hidden.exe"),
            (CellValue::ByteCount(4_200_000), "4.2\u{a0}MB"),
            (CellValue::Kind(CellKind::Special), "Special File"),
            (CellValue::Count(1234), "1234"),
            (CellValue::Ratio { part: 1, whole: 3 }, "33%"),
            (CellValue::Ratio { part: 2, whole: 3 }, "67%"),
            (CellValue::Ratio { part: u64::MAX, whole: 1 }, "1844674407370955161600%"),
            (CellValue::Ratio { part: 0, whole: 3 }, "0%"),
            (CellValue::Ratio { part: 3, whole: 3 }, "100%"),
            (CellValue::Ratio { part: 13, whole: 2880 }, "0.5%"),
            (CellValue::Ratio { part: 4, whole: 10_000 }, "<0.1%"),
            (CellValue::Ratio { part: 9996, whole: 10_000 }, ">99.9%"),
            (CellValue::Ratio { part: 1_000_012, whole: 1_000_000 }, ">100%"),
            (CellValue::Ratio { part: 1004, whole: 1000 }, "100.4%"),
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

    /// 0043 section 3. That a plan never asks for one that is not there is held in `diogenes-idiom-gnome`.
    #[test]
    fn a_format_has_a_widest_text_where_there_is_one() {
        let longest = |value| FORMAT.widest_samples(value).map(|samples| samples.into_iter().max_by_key(|sample| sample.chars().count()).unwrap());
        for value in [CellValueType::Text, CellValueType::Kind, CellValueType::Count] {
            assert_eq!(FORMAT.widest_samples(value), None, "{value:?}");
        }
        assert_eq!(FORMAT.widest_samples(CellValueType::Ratio).unwrap(), ["999%", ">99.9%", "100.4%"]);
        assert_eq!(longest(CellValueType::Flag).as_deref(), Some("Yes"));
        // Wider than "999.9 MB", which one would think of first.
        let sizes = FORMAT.widest_samples(CellValueType::ByteCount).unwrap();
        for size in ["999 bytes", "1000.0\u{a0}kB", "1000.0\u{a0}MB", "1000.0\u{a0}GB", "1000.0\u{a0}TB", "1000.0\u{a0}PB", "18.4\u{a0}EB"] {
            assert!(sizes.iter().any(|sample| sample == size), "{size} is not in {sizes:?}");
        }
        // Every one is there, in both formats, and none was refused by a clock that is changed on such a day.
        let twelve = GnomeCellFormat { clock: GnomeClockFormat::TwelveHours };
        for format in [FORMAT, twelve] {
            let times = format.widest_samples(CellValueType::Timestamp).unwrap();
            assert_eq!(times.len(), 12 * 7 * 2);
            assert!(times.iter().all(|time| time.contains(":58")), "{times:?}");
        }
    }
}
