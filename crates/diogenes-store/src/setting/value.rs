//! What a setting can be, and what is said of one.

use std::fmt;
use std::path::PathBuf;

use diogenes_ui_model::{ChoiceId, ParamConstant, SettingId, SettingType};

mod sealed {
    pub trait Sealed {}
    impl Sealed for bool {}
    impl Sealed for i64 {}
    impl Sealed for diogenes_ui_model::ChoiceId {}
    impl Sealed for String {}
    impl Sealed for Option<std::path::PathBuf> {}
    impl Sealed for super::SettingValue {}
}

/// The value of one setting, one variant for each [`SettingType`] (0045 section 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingValue {
    /// For `Flag`.
    Flag(bool),
    /// For `Choice`.
    Choice(ChoiceId),
    /// For `Number`.
    Number(i64),
    /// For `Directory`. `None`: none has been chosen.
    Directory(Option<PathBuf>),
    /// For `Text`.
    Text(String),
}

impl SettingValue {
    /// What a declaration says a setting is until somebody sets it.
    ///
    /// # Panics
    ///
    /// For `Everything`, which no definition that is well-formed gives a setting.
    pub(crate) fn of_constant(constant: ParamConstant) -> Self {
        Self::from_constant(constant).unwrap_or_else(|| panic!("a setting is `Everything` by default, which is a value for items: `AppDefinition::problems` says which"))
    }

    /// `None`: no setting can be that.
    pub(super) fn from_constant(constant: ParamConstant) -> Option<Self> {
        Some(match constant {
            ParamConstant::Flag(flag) => Self::Flag(flag),
            ParamConstant::Choice(choice) => Self::Choice(choice),
            ParamConstant::Number(number) => Self::Number(number),
            ParamConstant::Text(text) => Self::Text(text.to_owned()),
            ParamConstant::NoDirectoryChosen => Self::Directory(None),
            ParamConstant::Everything => return None,
        })
    }

    /// As a storage that holds text writes it: `true`, `false`, a choice's wire id, a number in
    /// decimal digits, a folder's path, which is empty if there is none, and text as it is.
    /// [`judge_stored_setting`](super::judge_stored_setting) reads each of these back as it was.
    ///
    /// `None`: a folder whose name is not Unicode. The store refuses to set one, so no
    /// [`SettingsWrite`](super::SettingsWrite) has it.
    pub fn as_text(&self) -> Option<String> {
        Some(match self {
            Self::Flag(flag) => flag.to_string(),
            Self::Choice(choice) => choice.0.to_owned(),
            Self::Number(number) => number.to_string(),
            Self::Directory(None) => String::new(),
            Self::Directory(Some(folder)) => folder.to_str()?.to_owned(),
            Self::Text(text) => text.clone(),
        })
    }
}

/// For a log. A long text is cut short.
impl fmt::Display for SettingValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Flag(flag) => write!(f, "{flag}"),
            Self::Choice(choice) => write!(f, "`{}`", choice.0),
            Self::Number(number) => write!(f, "{number}"),
            Self::Directory(None) => f.write_str("no folder"),
            Self::Directory(Some(folder)) => write!(f, "“{}”", in_short(&folder.to_string_lossy())),
            Self::Text(text) => write!(f, "“{}”", in_short(text)),
        }
    }
}

/// Its beginning. What is stored can be of any length, and what is said of it is made in `update`
/// and kept in the log.
pub(super) fn in_short(text: &str) -> String {
    const LONGEST: usize = 200;
    match text.char_indices().nth(LONGEST) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// A type that a [`Setting`](diogenes_ui_model::Setting) handle can lead to:
/// `bool`, `i64`, [`ChoiceId`], `String`, `Option<PathBuf>`, and [`SettingValue`] for a setting of
/// any declared type. No ruling fixes this trait.
pub trait SettingHandleValue: sealed::Sealed + Sized {
    /// `None`: that is a value of another type, so the handle does not match its declaration.
    fn from_setting(value: &SettingValue) -> Option<Self>;
}

macro_rules! handle_values {
    ($( $type:ty: $pattern:pat => $value:expr; )+) => {
        $( impl SettingHandleValue for $type {
            fn from_setting(value: &SettingValue) -> Option<Self> {
                match value {
                    $pattern => Some($value),
                    _ => None,
                }
            }
        } )+
    };
}

handle_values! {
    bool: SettingValue::Flag(flag) => *flag;
    i64: SettingValue::Number(number) => *number;
    ChoiceId: SettingValue::Choice(choice) => *choice;
    String: SettingValue::Text(text) => text.clone();
    Option<PathBuf>: SettingValue::Directory(folder) => folder.clone();
}

impl SettingHandleValue for SettingValue {
    fn from_setting(value: &SettingValue) -> Option<Self> {
        Some(value.clone())
    }
}

/// What a setting is to become (0045 section 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingTarget {
    /// This, whatever it would be without.
    Value(SettingValue),
    /// What it would be if the person had never set it: what they stored is removed.
    Default,
}

impl fmt::Display for SettingTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Value(value) => value.fmt(f),
            Self::Default => f.write_str("its default"),
        }
    }
}

/// One setting, and what it is to become.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingChange {
    /// Which.
    pub setting: SettingId,
    /// To what.
    pub to: SettingTarget,
}

/// Who asks for settings to be changed (0045 section 1). An action that flips one is asked for by
/// [`Intent::ActionInvoked`](crate::Intent::ActionInvoked).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingChanger {
    /// A person, on a page of settings. What goes wrong is told to them.
    SettingsPage,
    /// A program. It is told if it waits for the answer, and nobody else is.
    Script,
}

impl SettingChanger {
    /// Whether a person has just done this, and would wonder if nothing came of it (0030 item 3).
    pub const fn is_a_gesture(self) -> bool {
        match self {
            Self::SettingsPage => true,
            Self::Script => false,
        }
    }
}

/// What the storage holds of one setting, judged against its declaration by shared code
/// ([`judge_stored_setting`](super::judge_stored_setting)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedSetting {
    /// The person's own value.
    pub stored: StoredSetting,
    /// What would be read without it: an administrator's value, forced or as a default.
    /// `Nothing`: its default holds ([`SettingDefaults`](super::SettingDefaults)).
    pub beneath: StoredSetting,
    /// Whether the person can change it.
    pub changeable: SettingChangeable,
}

impl ObservedSetting {
    /// Nobody has ever set it, and the person can.
    pub const NEVER_SET: Self = Self { stored: StoredSetting::Nothing, beneath: StoredSetting::Nothing, changeable: SettingChangeable::Yes };
}

/// One value in a storage, or that there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredSetting {
    /// There is none.
    Nothing,
    /// This.
    Value(SettingValue),
    /// Something that the setting cannot be: what lies beneath it is used, it goes into the log
    /// once, and it stays as it is until somebody changes that setting.
    DoesNotFit {
        /// As it is stored, as text.
        stored: String,
    },
}

/// Whether a person can change a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingChangeable {
    /// They can.
    Yes,
    /// An administrator has decided it.
    LockedByAdministrator,
    /// There is nothing to remember it in, so it stays at its default (0010 D6.1). Not a lock:
    /// that would blame an administrator for a broken installation.
    NoStorage {
        /// Why, as a clause without its full stop, for a person: it follows "cannot be changed: ".
        because: String,
    },
}

/// Why a setting was not changed, or not for good (0045 section 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingRefusalReason {
    /// The id names no setting that exists here.
    Undeclared,
    /// It cannot be that. It was not bent until it could.
    DoesNotFit,
    /// An administrator has decided it.
    LockedByAdministrator,
    /// Nothing here can remember it.
    NoStorage,
    /// **It was changed**, holds until the app closes, and could not be saved. After
    /// [`AnswerLost`](crate::OperationRefusalReason::AnswerLost) the second exception to "nothing
    /// was done".
    NotKept,
}

/// What a setting takes, for whoever wrote something else. A choice by its wire ids, which is what
/// a script and a file have to say.
pub(super) fn takes(value: SettingType) -> String {
    match value {
        SettingType::Flag => "`true` or `false`".to_owned(),
        SettingType::Choice(choices) => {
            let ids: Vec<_> = choices.iter().map(|choice| format!("`{}`", choice.id.0)).collect();
            format!("one of {}", ids.join(", "))
        }
        SettingType::Number { min, max } => format!("a whole number from {min} to {max}"),
        SettingType::Directory => "the whole path of a folder, or nothing".to_owned(),
        SettingType::Text => "text".to_owned(),
    }
}
