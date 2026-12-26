//! What a person can set (0045). No plan shows a page of it yet: roadmap packages M3.D to M3.F.

use diogenes_ui_model::{
    ChoiceDeclaration, ParamConstant, PlatformSet, SettingDeclaration, SettingType, SettingsDeclaration, SettingsGroupDeclaration, SettingsPageDeclaration,
};

use crate::ids::*;

pub(crate) const SETTINGS: SettingsDeclaration = SettingsDeclaration {
    pages: &[SettingsPageDeclaration {
        title: PHRASE_GENERAL,
        groups: &[SettingsGroupDeclaration {
            title: None,
            settings: &[
                // Off, which is the order that the owner has confirmed (0019 D12). By which column a list
                // is sorted is each archive's own and no setting.
                SettingDeclaration { label: PHRASE_GROUP_FOLDERS_FIRST, ..SettingDeclaration::new(GROUP_FOLDERS_FIRST.id()) },
                // The choices are those that the app can do. Asking, and finding the best place to
                // extract to, are added by whoever writes them (roadmap package M5.B).
                SettingDeclaration {
                    label: PHRASE_WHEN_A_FILE_MANAGER_OPENS,
                    explanation: Some(MESSAGE_WHEN_A_FILE_MANAGER_OPENS),
                    value: SettingType::Choice(&[
                        ChoiceDeclaration { label: PHRASE_SHOW_ITS_FILES, ..ChoiceDeclaration::new(CHOICE_SHOW) },
                        ChoiceDeclaration { label: PHRASE_EXTRACT_IT_HERE, ..ChoiceDeclaration::new(CHOICE_EXTRACT_HERE) },
                    ]),
                    default: ParamConstant::Choice(CHOICE_SHOW),
                    ..SettingDeclaration::new(WHEN_A_FILE_MANAGER_OPENS.id())
                },
            ],
            offered_on: PlatformSet::ALL,
        }],
        ..SettingsPageDeclaration::new(SETTINGS_PAGE_GENERAL)
    }],
    without_page: &[],
};
