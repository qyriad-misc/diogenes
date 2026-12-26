//! What a settings dialog that is a form knows (0045 section 5): what it was filled with, and so what
//! somebody has edited. No toolkit is in here, and no widget is read by it.

use diogenes_ui_model::SettingId;

use super::value::{SettingChange, SettingTarget, SettingValue};
use crate::StoreView;

/// One row, as it was last filled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingFormRow {
    /// Which setting.
    pub setting: SettingId,
    /// What its control was given.
    pub value: SettingValue,
    /// What the button "Defaults" makes of it. Of a setting that cannot be changed, what is in force:
    /// that button would else move a control that is greyed, and the Apply after it would be refused
    /// as a whole.
    pub default: SettingValue,
    /// Whether the control can be used.
    pub can_be_changed: bool,
}

/// The rows of a dialog with an Apply button, each as it was last filled.
///
/// Make one each time the dialog opens, after
/// [`StoreHandle::read_settings_again`](crate::StoreHandle::read_settings_again). When a turn says
/// that settings have changed, or an Apply has gone through, make another, *unless* there are open
/// edits: those stay, and win for the rows that were edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsForm {
    rows: Vec<SettingFormRow>,
}

impl SettingsForm {
    /// Every setting that exists here, as it is now, in the order declared.
    pub fn filled_from(view: StoreView<'_>) -> Self {
        let rows = view.setting_states().map(|state| {
            let can_be_changed = state.can_be_changed();
            SettingFormRow {
                setting: state.declared().id,
                value: state.in_force().clone(),
                default: if can_be_changed { state.without_the_persons_own() } else { state.in_force().clone() },
                can_be_changed,
            }
        });
        Self { rows: rows.collect() }
    }

    /// The rows, in the order declared.
    pub fn rows(&self) -> &[SettingFormRow] {
        &self.rows
    }

    /// What Apply asks for, given what the controls show: the rows that differ from what **the form
    /// was last filled with**, and not from the store. A row that somebody has changed outside
    /// meanwhile is not ours to put back. A row that was changed to its default becomes
    /// [`SettingTarget::Default`], so that it follows the default from then on.
    pub fn changes(&self, shown: impl IntoIterator<Item = (SettingId, SettingValue)>) -> Vec<SettingChange> {
        let changed = shown.into_iter().filter_map(|(setting, value)| {
            let row = self.rows.iter().find(|row| row.setting == setting).filter(|row| row.value != value)?;
            let to = if row.default == value { SettingTarget::Default } else { SettingTarget::Value(value) };
            Some(SettingChange { setting, to })
        });
        changed.collect()
    }
}
