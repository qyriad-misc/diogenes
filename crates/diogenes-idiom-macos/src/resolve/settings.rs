//! The window for what a person can set.

use std::borrow::Cow;

use diogenes_plan::PlanLabel;
use diogenes_plan::macos::{
    MacosSettingChoicePlan, MacosSettingControl, MacosSettingRowPlan, MacosSettingsGroupPlan, MacosSettingsPanePlan, MacosSettingsPlan, MacosSymbolName,
};
use diogenes_ui_model::{ActionEffect, DeclaredRef, PhraseKey, Presentable, SettingDeclaration, SettingType, SettingsPageDeclaration};

use super::{MacosResolver, is_offered};
use crate::rules::{MacosSettingKind, MacosSettingRow, MacosSettingRowRule};
use crate::wording;

impl MacosResolver<'_> {
    /// None if nothing leads to it: a window that nobody can open is no part of the app.
    pub(super) fn settings(&mut self) -> Option<MacosSettingsPlan> {
        let is_presented = self.offered_actions().any(|action| action.effect == ActionEffect::Presents(Presentable::Settings));
        if !is_presented {
            return None;
        }
        let mut panes = Vec::new();
        for page in self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on)) {
            panes.extend(self.settings_pane(page));
        }
        let rules = &self.rules.settings;
        Some(MacosSettingsPlan {
            taken: rules.taken,
            title_of_one_pane: self.words(rules.title_of_one_pane),
            width: rules.width,
            panes: panes.into(),
            locked: rules.locked.clone(),
            no_storage: rules.no_storage.clone(),
            because: rules.rule.because(),
        })
    }

    /// `None` if there is nothing on it here.
    fn settings_pane(&mut self, page: &SettingsPageDeclaration) -> Option<MacosSettingsPanePlan> {
        let mut groups = Vec::new();
        for group in page.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let rows: Vec<_> = group.settings.iter().filter(|setting| is_offered(setting.offered_on)).filter_map(|setting| self.setting_row(setting)).collect();
            if !rows.is_empty() {
                groups.push(MacosSettingsGroupPlan { title: group.title.map(|title| self.setting_words(title)), rows: rows.into() });
            }
        }
        if groups.is_empty() {
            return None;
        }
        let symbol = self.symbol_of_page(page);
        Some(MacosSettingsPanePlan { page: page.id, title: self.title(page.title), symbol, groups: groups.into() })
    }

    /// A page is no subject that an override or a diagnostic can name, so a missing symbol is told of its first setting.
    fn symbol_of_page(&mut self, page: &SettingsPageDeclaration) -> MacosSymbolName {
        let first = page.groups.iter().flat_map(|group| group.settings).next();
        let symbol = first.and_then(|first| self.symbol(DeclaredRef::Setting(first.id), page.icon));
        MacosSymbolName(Cow::Borrowed(symbol.unwrap_or_default()))
    }

    fn setting_words(&self, phrase: PhraseKey) -> PlanLabel {
        wording::phrase(phrase, self.rules.settings.casing)
    }

    fn setting_row(&mut self, setting: &SettingDeclaration) -> Option<MacosSettingRowPlan> {
        let subject = DeclaredRef::Setting(setting.id);
        let kind = match setting.value {
            SettingType::Flag => MacosSettingKind::Flag,
            SettingType::Choice(_) => MacosSettingKind::Choice,
            SettingType::Number { .. } => MacosSettingKind::Number,
            SettingType::Directory => MacosSettingKind::Directory,
            SettingType::Text => MacosSettingKind::Text,
        };
        let Some(MacosSettingRowRule { row, rule, .. }) = self.rules.setting_rows.iter().find(|row| row.kind == kind).copied() else {
            self.unanswered(subject, "the table of controls for settings has none for its type: restore the row");
            return None;
        };
        let control = match row {
            MacosSettingRow::Checkbox => MacosSettingControl::Checkbox,
            MacosSettingRow::OneOfSeveral => {
                let choices = match setting.value {
                    SettingType::Choice(choices) => choices,
                    _ => &[],
                };
                let offered = choices.iter().filter(|choice| is_offered(choice.offered_on));
                let choices: Vec<_> = offered.map(|choice| MacosSettingChoicePlan { choice: choice.id, label: self.setting_words(choice.label) }).collect();
                if choices.len() <= self.rules.settings.radio_buttons_up_to {
                    MacosSettingControl::RadioButtons { choices: choices.into() }
                } else {
                    MacosSettingControl::PopUpButton { choices: choices.into() }
                }
            }
            MacosSettingRow::Stepper => MacosSettingControl::Stepper,
            MacosSettingRow::TextField => MacosSettingControl::TextField,
            MacosSettingRow::Folder => {
                let (choose, none) = self.rules.settings.folder;
                MacosSettingControl::Folder { choose: wording::words(choose).with_ellipsis(), none: wording::words(none) }
            }
        };
        self.record(subject, &rule);
        Some(MacosSettingRowPlan {
            setting: setting.id,
            control,
            label: self.setting_words(setting.label),
            explanation: setting.explanation.map(wording::told),
            because: rule.because(),
        })
    }
}
