//! What a person can set (0045).

use diogenes_ui_hints::StandardSettingRole;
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
                // By which column a list is sorted is each archive's own and no setting. The platforms have a habit for
                // this and differ in it, and it starts as each has it, which the owner has agreed to (0019 D17): on for KDE,
                // GNOME and Windows, off for macOS. The declared default, off, would hold where a platform has no habit.
                SettingDeclaration { label: PHRASE_GROUP_FOLDERS_FIRST, role: Some(StandardSettingRole::FoldersBeforeFiles), ..SettingDeclaration::new(GROUP_FOLDERS_FIRST.id()) },
                // By an example, which says more than "natural" does. No platform has a habit of its own in this: which
                // of its orders is meant by either is in its plan, where it has one (0048 section 5).
                SettingDeclaration {
                    label: PHRASE_ORDER_OF_NAMES,
                    value: SettingType::Choice(&[
                        ChoiceDeclaration { label: PHRASE_NUMBERS_BY_VALUE, ..ChoiceDeclaration::new(CHOICE_NUMBERS_BY_VALUE) },
                        ChoiceDeclaration { label: PHRASE_DIGIT_BY_DIGIT, ..ChoiceDeclaration::new(CHOICE_DIGIT_BY_DIGIT) },
                    ]),
                    default: ParamConstant::Choice(CHOICE_NUMBERS_BY_VALUE),
                    ..SettingDeclaration::new(ORDER_OF_NAMES.id())
                },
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
