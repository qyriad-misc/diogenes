//! The dialog for what a person can set.

use std::borrow::Cow;

use diogenes_plan::{PlanLabel, PlanMessage};
use diogenes_plan::gnome::{
    GnomeIconName, GnomeSettingChoicePlan, GnomeSettingControl, GnomeSettingRowPlan, GnomeSettingsGroupPlan, GnomeSettingsPagePlan, GnomeSettingsPlan,
};
use diogenes_ui_model::{ActionEffect, DeclaredRef, PhraseKey, Presentable, SettingDeclaration, SettingType, SettingsPageDeclaration};

use super::{GnomeResolver, is_offered};
use crate::rules::{GnomeSettingKind, GnomeSettingRow, GnomeSettingRowRule};
use crate::wording;

impl GnomeResolver<'_> {
    /// None if nothing leads to it: a dialog that nobody can open is no part of the app.
    pub(super) fn settings(&mut self) -> Option<GnomeSettingsPlan> {
        let is_presented = self.offered_actions().any(|action| action.effect == ActionEffect::Presents(Presentable::Settings));
        if !is_presented {
            return None;
        }
        let mut pages = Vec::new();
        for page in self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on)) {
            pages.extend(self.settings_page(page));
        }
        let rules = &self.rules.settings;
        let count: usize = pages.iter().flat_map(|page| page.groups.iter()).map(|group| group.rows.len()).sum();
        Some(GnomeSettingsPlan {
            taken: rules.taken,
            searchable: count >= rules.searchable_from,
            pages: pages.into(),
            locked: rules.locked.clone(),
            no_storage: rules.no_storage.clone(),
            because: rules.rule.because(),
        })
    }

    /// `None` if there is nothing on it here.
    fn settings_page(&mut self, page: &SettingsPageDeclaration) -> Option<GnomeSettingsPagePlan> {
        let mut groups = Vec::new();
        for group in page.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let mut title = group.title.map(|title| self.setting_words(title));
            let mut together = Vec::new();
            for setting in group.settings.iter().filter(|setting| is_offered(setting.offered_on)) {
                let Some(mut row) = self.setting_row(setting) else { continue };
                // It has no line for that, so what there is to say stands over it, and it is alone there.
                let above = if matches!(row.control, GnomeSettingControl::ComboRow { .. }) { row.subtitle.take() } else { None };
                if above.is_some() {
                    groups.extend(group_of(&mut title, None, std::mem::take(&mut together)));
                    // Under a title, or one reads the exception before one knows of what.
                    let mut its_title = title.take().or_else(|| Some(PlanLabel { access_key: None, ..row.title.clone() }));
                    groups.extend(group_of(&mut its_title, above, vec![row]));
                } else {
                    together.push(row);
                }
            }
            groups.extend(group_of(&mut title, None, together));
        }
        // Every row that a mnemonic leads to on one page has its own.
        let mut titles: Vec<&mut PlanLabel> = groups.iter_mut().flat_map(|group| group.rows.to_mut().iter_mut()).map(|row| &mut row.title).collect();
        wording::give_access_keys(&mut titles, self.definition.phrases);

        let icon = self.icon_of_page(page);
        (!groups.is_empty()).then(|| GnomeSettingsPagePlan { page: page.id, title: self.setting_words(page.title), icon, groups: groups.into() })
    }

    /// A page is no subject that an override or a diagnostic can name, so a missing icon is told of its first setting.
    fn icon_of_page(&mut self, page: &SettingsPageDeclaration) -> GnomeIconName {
        let first = page.groups.iter().flat_map(|group| group.settings).next();
        let icon = first.and_then(|first| self.icon(DeclaredRef::Setting(first.id), page.icon));
        GnomeIconName(Cow::Borrowed(icon.map_or("", |row| row.icon)))
    }

    fn setting_words(&self, phrase: PhraseKey) -> PlanLabel {
        PlanLabel::phrase(phrase, self.rules.settings.casing)
    }

    fn setting_row(&mut self, setting: &SettingDeclaration) -> Option<GnomeSettingRowPlan> {
        let subject = DeclaredRef::Setting(setting.id);
        let kind = match setting.value {
            SettingType::Flag => GnomeSettingKind::Flag,
            SettingType::Choice(_) => GnomeSettingKind::Choice,
            SettingType::Number { .. } => GnomeSettingKind::Number,
            SettingType::Directory => GnomeSettingKind::Directory,
            SettingType::Text => GnomeSettingKind::Text,
        };
        let Some(GnomeSettingRowRule { row, rule, .. }) = self.rules.setting_rows.iter().find(|row| row.kind == kind).copied() else {
            self.unanswered(subject, "the table of rows for settings has none for its type: restore the row");
            return None;
        };
        let control = match row {
            GnomeSettingRow::Switch => GnomeSettingControl::SwitchRow,
            GnomeSettingRow::Combo => {
                let choices = match setting.value {
                    SettingType::Choice(choices) => choices,
                    _ => &[],
                };
                let offered = choices.iter().filter(|choice| is_offered(choice.offered_on));
                let choices: Vec<_> = offered.map(|choice| GnomeSettingChoicePlan { choice: choice.id, label: self.setting_words(choice.label) }).collect();
                GnomeSettingControl::ComboRow { choices: choices.into() }
            }
            GnomeSettingRow::Spin => GnomeSettingControl::SpinRow,
            GnomeSettingRow::Entry => GnomeSettingControl::EntryRow,
            GnomeSettingRow::Folder => {
                let (choose, none) = self.rules.settings.folder;
                GnomeSettingControl::FolderRow { choose: wording::words(choose), none: wording::words(none) }
            }
        };
        self.record(subject, &rule);
        let access_key = self.heading(setting.label).access_key;
        Some(GnomeSettingRowPlan {
            setting: setting.id,
            control,
            title: PlanLabel { access_key, ..self.setting_words(setting.label) },
            subtitle: setting.explanation.map(|message| wording::told(message, self.definition.messages)),
            because: rule.because(),
        })
    }
}

/// `None` without rows. The title of a group of the definition is over the first of the groups that it has become.
fn group_of(title: &mut Option<PlanLabel>, description: Option<PlanMessage>, rows: Vec<GnomeSettingRowPlan>) -> Option<GnomeSettingsGroupPlan> {
    (!rows.is_empty()).then(|| GnomeSettingsGroupPlan { title: title.take(), description, rows: rows.into() })
}
