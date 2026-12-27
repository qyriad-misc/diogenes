//! The dialog for what a person can set.

use std::borrow::Cow;

use diogenes_plan::PlanLabel;
use diogenes_plan::kde::{KdeIconName, KdeSettingChoicePlan, KdeSettingControl, KdeSettingRowPlan, KdeSettingsGroupPlan, KdeSettingsPagePlan, KdeSettingsPlan};
use diogenes_ui_model::{ActionEffect, ChoiceDeclaration, DeclaredRef, PhraseKey, Presentable, SettingDeclaration, SettingType, SettingsPageDeclaration};

use super::{KdeResolver, is_offered};
use crate::rules::{KdeSettingControlRule, KdeSettingKind, KdeSettingMeans};
use crate::wording;

impl KdeResolver<'_> {
    /// None if nothing leads to it: a dialog that nobody can open is no part of the app.
    pub(super) fn settings(&mut self) -> Option<KdeSettingsPlan> {
        let is_presented = self.offered_actions().any(|action| action.effect == ActionEffect::Presents(Presentable::Settings));
        if !is_presented {
            return None;
        }
        let mut pages = Vec::new();
        for page in self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on)) {
            pages.extend(self.settings_page(page));
        }
        let rules = &self.rules.settings;
        Some(KdeSettingsPlan {
            taken: rules.taken,
            face: rules.face,
            has_help: rules.has_help,
            least_width: rules.least_width,
            pages: pages.into(),
            locked: rules.locked.clone(),
            no_storage: rules.no_storage.clone(),
            no_storage_type: rules.no_storage_type,
            because: rules.rule.because(),
        })
    }

    /// `None` if there is nothing on it here.
    fn settings_page(&mut self, page: &SettingsPageDeclaration) -> Option<KdeSettingsPagePlan> {
        let mut groups = Vec::new();
        for group in page.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let rows: Vec<_> = group.settings.iter().filter(|setting| is_offered(setting.offered_on)).filter_map(|setting| self.setting_row(setting)).collect();
            if !rows.is_empty() {
                groups.push(KdeSettingsGroupPlan { title: group.title.map(|title| PlanLabel { access_key: None, ..self.setting_words(title) }), rows: rows.into() });
            }
        }
        if groups.is_empty() {
            return None;
        }
        // A page is no subject that an override or a diagnostic can name, so a missing icon is told of its first setting.
        let first = page.groups.iter().flat_map(|group| group.settings).next();
        let icon = first.and_then(|first| self.icon(DeclaredRef::Setting(first.id), page.icon)).unwrap_or_default();
        Some(KdeSettingsPagePlan { page: page.id, title: self.plain_title(page.title), icon: KdeIconName(Cow::Borrowed(icon)), groups: groups.into() })
    }

    /// "Used as a label for a radio button, checkbox, combobox item, or placed in front of a control": like a sentence, all of them.
    fn setting_words(&self, phrase: PhraseKey) -> PlanLabel {
        PlanLabel { access_key: self.title(phrase).access_key, ..PlanLabel::phrase(phrase, self.rules.wording.labels.0) }
    }

    fn setting_row(&mut self, setting: &SettingDeclaration) -> Option<KdeSettingRowPlan> {
        let subject = DeclaredRef::Setting(setting.id);
        let offered = |choices: &'static [ChoiceDeclaration]| choices.iter().filter(|choice| is_offered(choice.offered_on));
        let kind = match setting.value {
            SettingType::Flag => KdeSettingKind::Flag,
            SettingType::Choice(choices) if offered(choices).count() <= self.rules.settings.radio_buttons_up_to => KdeSettingKind::FewChoices,
            SettingType::Choice(_) => KdeSettingKind::ManyChoices,
            SettingType::Number { .. } => KdeSettingKind::Number,
            SettingType::Directory => KdeSettingKind::Directory,
            SettingType::Text => KdeSettingKind::Text,
        };
        let Some(KdeSettingControlRule { by, rule, .. }) = self.rules.setting_controls.iter().find(|row| row.kind == kind).copied() else {
            self.unanswered(subject, "the table of controls for settings has none for its type: restore the row");
            return None;
        };
        let choices = || -> Cow<'static, [KdeSettingChoicePlan]> {
            let SettingType::Choice(choices) = setting.value else { return Cow::Borrowed(&[]) };
            offered(choices).map(|choice| KdeSettingChoicePlan { choice: choice.id, label: self.setting_words(choice.label) }).collect::<Vec<_>>().into()
        };
        let control = match by {
            KdeSettingMeans::CheckBox => KdeSettingControl::CheckBox,
            KdeSettingMeans::RadioButtons => KdeSettingControl::RadioButtons { choices: choices() },
            KdeSettingMeans::ComboBox => KdeSettingControl::ComboBox { choices: choices() },
            KdeSettingMeans::SpinBox => KdeSettingControl::SpinBox,
            KdeSettingMeans::LineEdit => KdeSettingControl::LineEdit,
            KdeSettingMeans::FolderRequester => KdeSettingControl::FolderRequester { none: wording::words(self.rules.settings.no_folder) },
        };
        self.record(subject, &rule);
        Some(KdeSettingRowPlan {
            setting: setting.id,
            control,
            label: self.setting_words(setting.label),
            explanation: setting.explanation.map(wording::told),
            because: rule.because(),
        })
    }
}
