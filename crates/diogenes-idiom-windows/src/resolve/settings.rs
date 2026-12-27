//! The frame for what a person can set.

use diogenes_plan::PlanLabel;
use diogenes_plan::windows::{
    WindowsSettingChoicePlan, WindowsSettingControl, WindowsSettingRowPlan, WindowsSettingsGroupPlan, WindowsSettingsPagePlan, WindowsSettingsPlan,
};
use diogenes_ui_model::{ActionEffect, DeclaredRef, Presentable, SettingDeclaration, SettingType, SettingsPageDeclaration};

use super::{WindowsResolver, is_offered};
use crate::rules::{WindowsSettingKind, WindowsSettingRow, WindowsSettingRowRule};
use crate::wording;

impl WindowsResolver<'_> {
    /// None if nothing leads to it: a frame that nobody can open is no part of the app.
    pub(super) fn settings(&mut self) -> Option<WindowsSettingsPlan> {
        let presenter = self.offered_actions().find(|action| action.effect == ActionEffect::Presents(Presentable::Settings))?;
        // As the command is called, whatever that is.
        let caption = match presenter.naming {
            diogenes_ui_model::ActionNaming::Standard(role) => self.rules.roles.iter().find(|row| row.role == role).map(|row| self.role_words(row.words)),
            diogenes_ui_model::ActionNaming::Named { phrase, .. } => Some(self.label(phrase)),
        };

        let offered: Vec<&SettingsPageDeclaration> = self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on)).collect();
        let mut pages: Vec<_> = offered.into_iter().filter_map(|page| self.settings_page(page)).collect();
        if let [only] = &mut pages[..] {
            only.title = None;
        }
        // One surface: each control has a letter of its own.
        let mut headers: Vec<&mut PlanLabel> =
            pages.iter_mut().flat_map(|page| page.groups.to_mut().iter_mut()).flat_map(|group| group.rows.to_mut().iter_mut()).map(|row| &mut row.header).collect();
        let wishes: Vec<_> = headers.iter().map(|header| header.access_key).collect();
        wording::give_access_keys(&mut headers, &wishes, self.definition.phrases);

        let rules = &self.rules.settings;
        Some(WindowsSettingsPlan {
            taken: rules.taken,
            caption: caption.unwrap_or_else(|| wording::words("")),
            default_width: rules.width,
            default_height: rules.height,
            column_width: rules.column_width,
            pages: pages.into(),
            locked: rules.locked.clone(),
            no_storage: rules.no_storage.clone(),
            because: rules.rule.because(),
        })
    }

    /// `None` if there is nothing on it here.
    fn settings_page(&mut self, page: &SettingsPageDeclaration) -> Option<WindowsSettingsPagePlan> {
        let mut groups = Vec::new();
        for group in page.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let rows: Vec<_> = group.settings.iter().filter(|setting| is_offered(setting.offered_on)).filter_map(|setting| self.setting_row(setting)).collect();
            if !rows.is_empty() {
                groups.push(WindowsSettingsGroupPlan { title: group.title.map(|title| self.noun(title)), rows: rows.into() });
            }
        }
        (!groups.is_empty()).then(|| WindowsSettingsPagePlan { page: page.id, title: Some(self.noun(page.title)), groups: groups.into() })
    }

    fn setting_row(&mut self, setting: &SettingDeclaration) -> Option<WindowsSettingRowPlan> {
        let subject = DeclaredRef::Setting(setting.id);
        let kind = match setting.value {
            SettingType::Flag => WindowsSettingKind::Flag,
            SettingType::Choice(_) => WindowsSettingKind::Choice,
            SettingType::Number { .. } => WindowsSettingKind::Number,
            SettingType::Directory => WindowsSettingKind::Directory,
            SettingType::Text => WindowsSettingKind::Text,
        };
        let Some(WindowsSettingRowRule { row, rule, .. }) = self.rules.setting_rows.iter().find(|row| row.kind == kind).copied() else {
            self.unanswered(subject, "the table of controls for settings has none for its type: restore the row");
            return None;
        };
        let control = match row {
            WindowsSettingRow::ToggleSwitch => WindowsSettingControl::ToggleSwitch,
            WindowsSettingRow::ComboBox => {
                let choices = match setting.value {
                    SettingType::Choice(choices) => choices,
                    _ => &[],
                };
                let offered = choices.iter().filter(|choice| is_offered(choice.offered_on));
                let choices: Vec<_> = offered.map(|choice| WindowsSettingChoicePlan { choice: choice.id, label: self.label(choice.label) }).collect();
                WindowsSettingControl::ComboBox { choices: choices.into() }
            }
            WindowsSettingRow::NumberBox => WindowsSettingControl::NumberBox,
            WindowsSettingRow::TextBox => WindowsSettingControl::TextBox,
            WindowsSettingRow::FolderButton => {
                let (choose, none) = self.rules.settings.folder;
                WindowsSettingControl::FolderButton { choose: wording::words(choose).with_ellipsis(), none: wording::words(none) }
            }
        };
        self.record(subject, &rule);
        // For now the letter that its author had in mind.
        let access_key = self.phrase_access_key(setting.label);
        Some(WindowsSettingRowPlan {
            setting: setting.id,
            control,
            header: PlanLabel { access_key, ..self.label(setting.label) },
            description: setting.explanation.map(wording::told),
            because: rule.because(),
        })
    }
}
