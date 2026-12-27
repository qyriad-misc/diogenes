//! What each setting is until the person sets it, on one platform (0048 section 3).
//!
//! One type for all four plans, where nearly everything else is four: there is no noun of a platform in it.

use std::fmt;

use diogenes_ui_model::{AppDefinition, ParamConstant, Platform, SettingDeclaration, SettingId, SettingType};

use crate::Because;

/// What a setting is until the person sets it.
///
/// A plan has one for every setting that is offered on its platform, also for one that no page shows, in the order in
/// which they are declared. Where the setting stands for a habit that the platform's own apps have, the value is that
/// habit, and `because` says where it was seen; else it is the declared default.
///
/// The program gives them to the store, and never the declaration's: the two may differ.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct SettingDefaultPlan {
    /// The setting.
    pub setting: SettingId,
    /// What it is: something that a person could set too.
    pub value: ParamConstant,
    /// Why that.
    pub because: Because,
}

/// What is wrong with the defaults of a plan: conformance property C17 (0048 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingDefaultFault {
    /// The setting is offered there, and nothing says what it is.
    Missing(SettingId),
    /// Something else says so too.
    SaidTwice(SettingId),
    /// The setting does not exist there, or not at all.
    NotOffered(SettingId),
    /// The setting cannot be that.
    DoesNotFit(SettingId, ParamConstant),
}

impl fmt::Display for SettingDefaultFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(setting) => write!(f, "the plan does not say what the setting `{}` is until somebody sets it", setting.0),
            Self::SaidTwice(setting) => write!(f, "the plan says more than once what the setting `{}` is until somebody sets it", setting.0),
            Self::NotOffered(setting) => write!(f, "the plan has a default for the setting `{}`, which is not offered there", setting.0),
            Self::DoesNotFit(setting, value) => write!(f, "the setting `{}` is {value:?} until somebody sets it, which nobody could set it to", setting.0),
        }
    }
}

/// Whether there is exactly one default for each setting that is offered on `platform`, no other, and each fits: the
/// check that the four idiom crates share, as they share the type.
pub fn setting_default_faults(defaults: &[SettingDefaultPlan], definition: &AppDefinition, platform: Platform) -> Vec<SettingDefaultFault> {
    let mut faults = Vec::new();
    for declared in definition.settings.offered_on(platform) {
        match defaults.iter().filter(|planned| planned.setting == declared.id).count() {
            0 => faults.push(SettingDefaultFault::Missing(declared.id)),
            1 => {}
            _ => faults.push(SettingDefaultFault::SaidTwice(declared.id)),
        }
    }
    for planned in defaults {
        match definition.settings.offered_on(platform).find(|declared| declared.id == planned.setting) {
            None => faults.push(SettingDefaultFault::NotOffered(planned.setting)),
            Some(declared) if !fits(declared, planned.value, platform) => faults.push(SettingDefaultFault::DoesNotFit(planned.setting, planned.value)),
            Some(_) => {}
        }
    }
    faults
}

/// The store asks the same of what it is given, of values that it has at run time (`setting/judge.rs`).
fn fits(declared: &SettingDeclaration, value: ParamConstant, platform: Platform) -> bool {
    match (declared.value, value) {
        (SettingType::Flag, ParamConstant::Flag(_)) | (SettingType::Directory, ParamConstant::NoDirectoryChosen) => true,
        (SettingType::Choice(choices), ParamConstant::Choice(chosen)) => choices.iter().any(|choice| choice.id == chosen && choice.offered_on.contains(platform)),
        (SettingType::Number { min, max }, ParamConstant::Number(number)) => (min..=max).contains(&number),
        // No storage can hold a NUL.
        (SettingType::Text, ParamConstant::Text(text)) => !text.contains('\0'),
        _ => false,
    }
}
