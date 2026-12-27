//! By what names are compared, as `GnomePlan::name_order` has it (0048 section 5).

use std::ffi::{CStr, c_char, c_int};
use std::sync::{Arc, OnceLock};

use diogenes_plan::gnome::{GnomeNameOrder, GnomePlan};
use diogenes_store::{NameCollations, TextCollation};
use gtk::glib;

/// The two orders of names that a person can choose between, for `EntryPresentation::collations`: both the plan's, or neither.
///
/// No key may be made of a name before GTK has been initialised, which is what takes the person's locale. A store that has not run a turn has
/// made none.
pub fn gnome_name_collations(plan: &GnomePlan) -> NameCollations {
    match plan.name_order.order {
        GnomeNameOrder::Portable => NameCollations::portable(),
        GnomeNameOrder::AsInFiles => as_in_files(),
    }
}

fn as_in_files() -> NameCollations {
    let portable = Arc::new(GnomeWithoutALocale::default());
    let half = |numbers| Arc::new(GnomeFilesOrder { numbers, without_a_locale: Arc::clone(&portable) });
    NameCollations { numbers_by_value: half(GnomeNumbers::ByValue), digit_by_digit: half(GnomeNumbers::DigitByDigit) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GnomeNumbers {
    ByValue,
    DigitByDigit,
}

/// GLib's order of names, by the person's locale, or its twin that takes the digits 0–9 one by one.
#[derive(Debug)]
struct GnomeFilesOrder {
    numbers: GnomeNumbers,
    without_a_locale: Arc<GnomeWithoutALocale>,
}

impl TextCollation for GnomeFilesOrder {
    fn sort_key(&self, text: &str, key: &mut Vec<u8>) {
        if let Some(portable) = self.without_a_locale.instead() {
            return match self.numbers {
                GnomeNumbers::ByValue => portable.numbers_by_value.sort_key(text, key),
                GnomeNumbers::DigitByDigit => portable.digit_by_digit.sort_key(text, key),
            };
        }
        // Each part of a path by itself, or what is in `a/` would not stay together: GLib gives a `/` hardly any weight. No key has a zero in it.
        for (at, part) in text.split('/').enumerate() {
            if at > 0 {
                key.push(0);
            }
            // GLib would stop at one, and two names that differ behind it would be the same.
            let part = part.replace('\0', "\u{FFFD}");
            match self.numbers {
                GnomeNumbers::ByValue => push_key(glib::ffi::g_utf8_collate_key_for_filename, &part, key),
                GnomeNumbers::DigitByDigit => push_digit_by_digit(&part, key),
            }
        }
    }
}

/// Split where `g_utf8_collate_key_for_filename` splits (gunicollate.c, 2.90.1): at `.` and at the digits. What is between goes through the function that
/// it uses as well. So two names without a digit have the same key in both, byte for byte.
fn push_digit_by_digit(part: &str, key: &mut Vec<u8>) {
    let mut rest = part;
    while let Some(at) = rest.find(|letter: char| letter == '.' || letter.is_ascii_digit()) {
        push_piece(&rest[..at], key);
        match rest.as_bytes()[at] {
            b'.' => key.extend_from_slice(&[1; 4]),
            digit => key.extend_from_slice(&[1, 1, 1, 2, digit]),
        }
        rest = &rest[at + 1..];
    }
    push_piece(rest, key);
}

fn push_piece(piece: &str, key: &mut Vec<u8>) {
    if !piece.is_empty() {
        push_key(glib::ffi::g_utf8_collate_key, piece, key);
    }
}

type GlibCollateKey = unsafe extern "C" fn(*const c_char, isize) -> *mut c_char;

/// `glib::CollationKey` would do, if it gave its bytes away.
fn push_key(made_by: GlibCollateKey, text: &str, key: &mut Vec<u8>) {
    // SAFETY: both functions take text in UTF-8 and its length in bytes, and give a new text that ends in a zero and is ours to free.
    unsafe {
        let made = made_by(text.as_ptr().cast(), text.len().cast_signed());
        key.extend_from_slice(CStr::from_ptr(made).to_bytes());
        glib::ffi::g_free(made.cast());
    }
}

/// Whether there is a locale to go by. Found out when the first key is made, and the same for both halves from then on.
#[derive(Debug, Default)]
struct GnomeWithoutALocale(OnceLock<Option<NameCollations>>);

impl GnomeWithoutALocale {
    /// `Some`: in the locale `C` GLib compares the bytes, and `IMG_2` would be before `docs`. It is what is left when the person's own locale is not
    /// installed, as in a sandbox that lacks their language. `C.UTF-8` is somebody's choice, and is what Files has with it.
    fn instead(&self) -> Option<&NameCollations> {
        let found = self.0.get_or_init(|| {
            let locale = collation_locale();
            matches!(&*locale, "C" | "POSIX").then(|| {
                glib::g_message!(
                    "diogenes",
                    "names are in this app's own order and not in that of Files, because the locale for sorting is “{locale}”; if that is not what LANG says, the language is not installed here"
                );
                NameCollations::portable()
            })
        });
        found.as_ref()
    }
}

fn collation_locale() -> String {
    /// `LC_COLLATE` of glibc and musl, the two there are for Linux (`locale.h`).
    const LC_COLLATE: c_int = 3;
    unsafe extern "C" {
        fn setlocale(category: c_int, locale: *const c_char) -> *const c_char;
    }
    // SAFETY: with a null pointer it changes nothing and says what is set, in a text that is there until the locale is set anew. Only GTK sets it, before
    // any of this.
    let name = unsafe { setlocale(LC_COLLATE, std::ptr::null()) };
    if name.is_null() {
        return "C".to_owned();
    }
    // SAFETY: as above.
    unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use diogenes_store::testing::assert_name_collations_are_a_pair;

    use super::*;

    /// What a process has for a locale it has for good, and shares with every other test. So each of these runs in one of its own.
    const HERE: &str = "DIOGENES_TEST_IN_LOCALE";

    /// 0048, "What was checked".
    const BY_VALUE: &[&str] = &[
        ".gitignore", "2", "7", "007", "10", "docs", "IMG_2", "IMG_0002", "IMG_0010", "~notes", "part.txt", "part2.txt", "part10.txt", "photo.jpg", "photo2.jpg", "photo10.jpg",
        "photo (2).jpg", "v1.9", "v1.10",
    ];
    const DIGIT_BY_DIGIT: &[&str] = &[
        ".gitignore", "007", "10", "2", "7", "docs", "IMG_0002", "IMG_0010", "IMG_2", "~notes", "part.txt", "part10.txt", "part2.txt", "photo.jpg", "photo10.jpg", "photo2.jpg",
        "photo (2).jpg", "v1.10", "v1.9",
    ];

    fn sorted<'a>(collation: &dyn TextCollation, names: &[&'a str]) -> Vec<&'a str> {
        let key = |name: &str| {
            let mut key = Vec::new();
            collation.sort_key(name, &mut key);
            key
        };
        let mut names = names.to_vec();
        names.sort();
        names.sort_by_key(|name| key(name));
        names
    }

    /// Runs `test` of this module again, alone and in this locale.
    fn again_in(locale: &str, test: &str) -> Result<(), String> {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("name_order::tests::{test}"), "--nocapture"])
            .env("LC_ALL", locale)
            // The one locale of a real place that the dev shell has (`nix/devshell.nix`).
            .env("LOCPATH", std::env::var_os("DIOGENES_LOCPATH").unwrap_or_default())
            .env(HERE, locale)
            .output()
            .unwrap();
        if output.status.success() { Ok(()) } else { Err(format!("{locale}: {}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))) }
    }

    /// `None`: this is the process that is to start the others.
    fn locale_taken() -> Option<String> {
        let wanted = std::env::var(HERE).ok()?;
        // As GTK does when it is initialised, which needs no display to be taken here.
        gtk::init().expect("there is a display");
        Some(wanted)
    }

    #[test]
    fn glibs_orders_are_a_pair_and_stand_as_in_files() {
        let Some(locale) = locale_taken() else {
            for locale in ["en_US.UTF-8", "C.UTF-8"] {
                again_in(locale, "glibs_orders_are_a_pair_and_stand_as_in_files").unwrap();
            }
            return;
        };
        assert_eq!(collation_locale(), locale, "the locale is not installed here, and this test would show nothing: run it in the dev shell");
        let both = as_in_files();
        assert_name_collations_are_a_pair(&both);
        // A folder is not torn apart, though the punctuation counts for little.
        for collation in [&both.numbers_by_value, &both.digit_by_digit] {
            let paths = sorted(&**collation, &["a/b-c", "a/b/c", "a b/x", "a-b/x", "ab/x", "a/z"]);
            let in_a: Vec<_> = paths.iter().enumerate().filter(|(_, path)| path.starts_with("a/")).map(|(at, _)| at).collect();
            assert_eq!(in_a, [in_a[0], in_a[0] + 1, in_a[0] + 2], "{locale}: {paths:?}");
        }
        if locale == "en_US.UTF-8" {
            assert_eq!(sorted(&*both.numbers_by_value, BY_VALUE), BY_VALUE);
            assert_eq!(sorted(&*both.digit_by_digit, DIGIT_BY_DIGIT), DIGIT_BY_DIGIT);
        }
    }

    #[test]
    fn without_a_locale_both_are_our_own() {
        if locale_taken().is_none() {
            for locale in ["C", "POSIX", "xx_XX.UTF-8"] {
                again_in(locale, "without_a_locale_both_are_our_own").unwrap();
            }
            return;
        }
        let (both, ours) = (as_in_files(), NameCollations::portable());
        assert_name_collations_are_a_pair(&both);
        for (collation, our) in [(&both.numbers_by_value, &ours.numbers_by_value), (&both.digit_by_digit, &ours.digit_by_digit)] {
            assert_eq!(sorted(&**collation, BY_VALUE), sorted(&**our, BY_VALUE));
        }
    }

    #[test]
    fn a_name_with_a_zero_in_it_is_no_end_of_a_key() {
        let mut keys = [Vec::new(), Vec::new()];
        push_digit_by_digit(&"a\0b".replace('\0', "\u{FFFD}"), &mut keys[0]);
        push_digit_by_digit(&"a\0c".replace('\0', "\u{FFFD}"), &mut keys[1]);
        assert_ne!(keys[0], keys[1]);
        assert!(!keys[0].contains(&0));
    }
}
