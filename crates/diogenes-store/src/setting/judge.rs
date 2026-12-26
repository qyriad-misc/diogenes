//! Whether a value is one that a setting can have (0045 section 3, item 5). The same code for every
//! platform, for what is stored and for what is asked for. Nothing is clamped or guessed: what does
//! not fit is said not to.

use std::path::{Path, PathBuf};

use diogenes_ui_model::{ChoiceDeclaration, ChoiceId, Platform, SettingDeclaration, SettingType};

use super::value::{SettingValue, StoredSetting, in_short, takes};

/// What a storage found, in the type that it was found in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawSetting {
    /// A yes-or-no.
    Flag(bool),
    /// A whole number. For a `Flag`, 0 and 1 are no and yes, as the registry has them.
    Number(i64),
    /// Text: all that a storage has that knows no types.
    Text(String),
    /// Something that no setting of ours is, in words: "a list of 3 numbers".
    Other(String),
}

/// What a stored value is worth as a value of this setting.
///
/// Of text, a `Flag` is `true`, `yes`, `on` or `1`, or their opposites, in any case: KConfig reads
/// those four, and files that people have written have them. What is none of these is not taken for a
/// yes, as KConfig would.
pub fn judge_stored_setting(declared: &SettingDeclaration, platform: Platform, raw: RawSetting) -> StoredSetting {
    let value = match (declared.value, &raw) {
        (SettingType::Flag, RawSetting::Flag(flag)) => Some(SettingValue::Flag(*flag)),
        (SettingType::Flag, RawSetting::Number(number @ (0 | 1))) => Some(SettingValue::Flag(*number == 1)),
        (SettingType::Flag, RawSetting::Text(text)) => flag_in(text).map(SettingValue::Flag),
        (SettingType::Number { .. }, RawSetting::Number(number)) => Some(SettingValue::Number(*number)),
        (SettingType::Number { .. }, RawSetting::Text(text)) => text.trim().parse().ok().map(SettingValue::Number),
        (SettingType::Choice(choices), RawSetting::Text(text)) => {
            choices.iter().find(|choice| choice.id.0 == text).map(|choice| SettingValue::Choice(choice.id))
        }
        (SettingType::Directory, RawSetting::Text(text)) => {
            Some(SettingValue::Directory(if text.is_empty() { None } else { Some(PathBuf::from(text)) }))
        }
        (SettingType::Text, RawSetting::Text(text)) => Some(SettingValue::Text(text.clone())),
        _ => None,
    };
    match value {
        Some(value) if why_not(declared, platform, &value).is_none() => StoredSetting::Value(value),
        _ => StoredSetting::DoesNotFit { stored: in_words(raw) },
    }
}

fn flag_in(text: &str) -> Option<bool> {
    let is_one_of = |words: [&str; 4]| words.iter().any(|word| text.trim().eq_ignore_ascii_case(word));
    if is_one_of(["true", "yes", "on", "1"]) {
        Some(true)
    } else if is_one_of(["false", "no", "off", "0"]) {
        Some(false)
    } else {
        None
    }
}

fn in_words(raw: RawSetting) -> String {
    match raw {
        RawSetting::Flag(flag) => flag.to_string(),
        RawSetting::Number(number) => number.to_string(),
        RawSetting::Text(text) => in_short(&text),
        RawSetting::Other(what) => in_short(&what),
    }
}

/// Why this setting cannot be that, as the end of a sentence. `None`: it can.
pub(super) fn why_not(declared: &SettingDeclaration, platform: Platform, value: &SettingValue) -> Option<String> {
    let fits = match (declared.value, value) {
        (SettingType::Flag, SettingValue::Flag(_)) => true,
        (SettingType::Choice(choices), SettingValue::Choice(choice)) => is_offered(choices, *choice, platform),
        (SettingType::Number { min, max }, SettingValue::Number(number)) => (min..=max).contains(number),
        (SettingType::Directory, SettingValue::Directory(None)) => true,
        (SettingType::Directory, SettingValue::Directory(Some(folder))) => return why_not_folder(folder),
        // Three of the four storages end a text there, and one of their bindings ends the process.
        (SettingType::Text, SettingValue::Text(text)) if text.contains('\0') => return Some("it has a character in it that cannot be stored".to_owned()),
        (SettingType::Text, SettingValue::Text(_)) => true,
        _ => false,
    };
    (!fits).then(|| format!("it takes {}", takes(declared.value)))
}

fn is_offered(choices: &[ChoiceDeclaration], wanted: ChoiceId, platform: Platform) -> bool {
    choices.iter().any(|choice| choice.id == wanted && choice.offered_on.contains(platform))
}

fn why_not_folder(folder: &Path) -> Option<String> {
    match folder.to_str() {
        None => Some("the name of that folder is not Unicode text, and settings are stored as text".to_owned()),
        Some(text) if text.contains('\0') => Some("it has a character in it that cannot be stored".to_owned()),
        // It would be another folder with every place the app is started from.
        Some(_) if !folder.is_absolute() => Some("it does not say from where it is meant; give the whole path".to_owned()),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use diogenes_ui_model::{PlatformSet, SettingId};

    use super::*;

    const HERE: Platform = Platform::Kde;
    const CHOICES: &[ChoiceDeclaration] = &[
        ChoiceDeclaration::new(ChoiceId("browse")),
        ChoiceDeclaration { offered_on: PlatformSet::of(&[Platform::Gnome]), ..ChoiceDeclaration::new(ChoiceId("elsewhere")) },
    ];

    fn declared(value: SettingType) -> SettingDeclaration {
        SettingDeclaration { value, ..SettingDeclaration::new(SettingId("some")) }
    }

    fn whole_path() -> PathBuf {
        PathBuf::from(if cfg!(windows) { r"C:\some where\ü" } else { "/some where/ü" })
    }

    fn judged(value: SettingType, raw: RawSetting) -> Option<SettingValue> {
        match judge_stored_setting(&declared(value), HERE, raw) {
            StoredSetting::Value(value) => Some(value),
            StoredSetting::DoesNotFit { .. } => None,
            StoredSetting::Nothing => panic!("there was something"),
        }
    }

    fn text(text: &str) -> RawSetting {
        RawSetting::Text(text.to_owned())
    }

    #[test]
    fn what_is_written_as_text_is_read_back_as_it_was() {
        let bounds = SettingType::Number { min: i64::MIN, max: i64::MAX };
        for (declared, value) in [
            (SettingType::Flag, SettingValue::Flag(true)),
            (SettingType::Flag, SettingValue::Flag(false)),
            (SettingType::Choice(CHOICES), SettingValue::Choice(ChoiceId("browse"))),
            (bounds, SettingValue::Number(i64::MIN)),
            (bounds, SettingValue::Number(i64::MAX)),
            (SettingType::Directory, SettingValue::Directory(None)),
            (SettingType::Directory, SettingValue::Directory(Some(whole_path()))),
            (SettingType::Text, SettingValue::Text(String::new())),
            (SettingType::Text, SettingValue::Text(" true\n".to_owned())),
        ] {
            assert_eq!(judged(declared, text(&value.as_text().unwrap())), Some(value));
        }
    }

    #[test]
    fn a_yes_or_no_is_one_of_some_words_and_nothing_else_is_a_yes() {
        for (word, flag) in [("true", true), ("Yes", true), ("ON", true), ("1", true), ("false", false), ("no", false), ("Off", false), ("0", false)] {
            assert_eq!(judged(SettingType::Flag, text(word)), Some(SettingValue::Flag(flag)), "{word}");
        }
        for word in ["", "maybe", "2", "truee", "nein"] {
            assert_eq!(judged(SettingType::Flag, text(word)), None, "{word}");
        }
        assert_eq!(judged(SettingType::Flag, RawSetting::Number(1)), Some(SettingValue::Flag(true)));
        assert_eq!(judged(SettingType::Flag, RawSetting::Number(2)), None);
    }

    /// The nearest value that would do is a value that nobody has chosen.
    #[test]
    fn nothing_is_bent_until_it_fits() {
        let number = SettingType::Number { min: 1, max: 9 };
        for raw in [RawSetting::Number(0), RawSetting::Number(10), text("99"), text("9.5"), text("99999999999999999999"), text("nine"), RawSetting::Flag(true)] {
            assert_eq!(judged(number, raw.clone()), None, "{raw:?}");
        }
        assert_eq!((judged(number, text(" 9 ")), judged(number, RawSetting::Number(1))), (Some(SettingValue::Number(9)), Some(SettingValue::Number(1))));
        for raw in [text("Browse"), text("gone"), text("elsewhere"), text("")] {
            assert_eq!(judged(SettingType::Choice(CHOICES), raw.clone()), None, "{raw:?}");
        }
        for raw in [text("Downloads"), text("nul\0"), RawSetting::Other("a list".to_owned())] {
            assert_eq!(judged(SettingType::Directory, raw.clone()), None, "{raw:?}");
        }
        assert_eq!(judged(SettingType::Text, text("a\0b")), None);
        let stored = judge_stored_setting(&declared(number), HERE, text(&"9".repeat(1000)));
        assert!(matches!(stored, StoredSetting::DoesNotFit { stored } if stored.chars().count() == 201), "the log is not given all of it");
    }

    /// Three of the four storages hold text only (0045 section 3, item 6).
    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_written_as_text_says_so() {
        use std::os::unix::ffi::OsStrExt as _;

        let folder = SettingValue::Directory(Some(Path::new(std::ffi::OsStr::from_bytes(b"/caf\xe9")).to_owned()));
        assert_eq!(folder.as_text(), None);
        let because = why_not(&declared(SettingType::Directory), HERE, &folder).unwrap();
        assert!(because.contains("not Unicode"), "{because}");
    }
}
