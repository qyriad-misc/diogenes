//! What each setting is until somebody sets it: told to the store, and read in no plan by it (0048 section 4).

use std::collections::BTreeMap;
use std::fmt;

use diogenes_ui_model::{AppDefinition, ParamConstant, Platform, SettingId};

use super::judge::why_not;
use super::value::SettingValue;

/// What each setting that is offered on a platform is until the person sets it.
///
/// A default may be the platform's own (0048), and then the platform's plan has it, with the reason. A program that has a
/// plan makes this of it, with [`new`](Self::new), and gives it to
/// [`StoreState::with_setting_defaults`](crate::StoreState::with_setting_defaults).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingDefaults(BTreeMap<SettingId, SettingValue>);

/// Why something is not the defaults of a definition on a platform. A mistake of whoever made the values: a plan that is
/// older than the definition, say. `Display` says it to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingDefaultsProblem {
    /// This setting is offered there and has none.
    Missing(SettingId),
    /// This one does not exist there, or not at all.
    NotOffered(SettingId),
    /// This one cannot be what it is given.
    DoesNotFit(SettingId),
}

impl fmt::Display for SettingDefaultsProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(setting) => write!(f, "nothing says what the setting `{}` is until somebody sets it; give one default for each setting that is offered here", setting.0),
            Self::NotOffered(setting) => write!(f, "there is a default for the setting `{}`, which the definition does not offer here; leave it out", setting.0),
            Self::DoesNotFit(setting) => write!(f, "the default for the setting `{}` is a value that the definition does not let it have; give one that it can be set to", setting.0),
        }
    }
}

impl std::error::Error for SettingDefaultsProblem {}

impl SettingDefaults {
    /// These, checked against the definition. Of two for one setting the later holds.
    ///
    /// # Errors
    ///
    /// The first thing that is wrong, if something is: there is exactly one for each setting of
    /// [`SettingsDeclaration::offered_on`](diogenes_ui_model::SettingsDeclaration::offered_on), and each is something that
    /// a person could set too.
    pub fn new(definition: &AppDefinition, platform: Platform, values: impl IntoIterator<Item = (SettingId, ParamConstant)>) -> Result<Self, SettingDefaultsProblem> {
        let mut defaults = BTreeMap::new();
        for (setting, constant) in values {
            let declared = definition.settings.offered_on(platform).find(|declared| declared.id == setting).ok_or(SettingDefaultsProblem::NotOffered(setting))?;
            let value = SettingValue::from_constant(constant).filter(|value| why_not(declared, platform, value).is_none());
            defaults.insert(setting, value.ok_or(SettingDefaultsProblem::DoesNotFit(setting))?);
        }
        match definition.settings.offered_on(platform).find(|declared| !defaults.contains_key(&declared.id)) {
            Some(declared) => Err(SettingDefaultsProblem::Missing(declared.id)),
            None => Ok(Self(defaults)),
        }
    }

    /// Those that the definition declares: for a test, or a program that has no plan.
    pub fn as_declared(definition: &AppDefinition, platform: Platform) -> Self {
        Self(definition.settings.offered_on(platform).map(|declared| (declared.id, SettingValue::of_constant(declared.default))).collect())
    }

    /// What this one is until somebody sets it. `None`: it is not offered on the platform these are for.
    pub fn get(&self, setting: SettingId) -> Option<&SettingValue> {
        self.0.get(&setting)
    }
}
