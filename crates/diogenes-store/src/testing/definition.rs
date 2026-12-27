//! A definition to test with that belongs to no app.

use std::path::PathBuf;

use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, AutomationDeclaration, CellValueType, ChoiceDeclaration, ChoiceId,
    CollectionDeclaration, CollectionId, ColumnDeclaration, ColumnId, ColumnSort, DocumentKindId, Observable, ObservableDeclaration, ObservableId,
    ObservableScope, ObservableSource, OperationDeclaration, OperationId, OperationJobDoubts, OperationJobServes, OperationRuns, OperationTarget, ParamBinding, ParamBindingEntry, ParamConstant, ParamDeclaration, ParamDefault, ParamId, ParamType,
    MessageKey, PhraseKey, Presentable, QuestionChoiceDeclaration, QuestionDeclaration, QuestionId, Setting, SettingDeclaration, SettingId,
    SettingType, SettingsDeclaration, SettingsGroupDeclaration, SettingsPageDeclaration, SettingsPageId, PlatformSet, SortDirection,
};

use crate::StoredCellValue;

/// Opens a document. Runs as a job.
pub const OPERATION_OPEN: OperationId = OperationId("open");
/// Extracts entries, of something that is open or of files. Runs as a job.
pub const OPERATION_EXTRACT: OperationId = OperationId("extract");
/// Is over at once, and requires a name.
pub const OPERATION_RENAME: OperationId = OperationId("rename");
/// Of `open`: required files.
pub const PARAM_FILE: ParamId = ParamId("file");
/// Of `extract`: entries, computed if not given.
pub const PARAM_ENTRIES: ParamId = ParamId("entries");
/// Of `extract`: a folder, computed if not given.
pub const PARAM_DESTINATION: ParamId = ParamId("destination");
/// Of `extract`: a yes-or-no that defaults to no.
pub const PARAM_OVERWRITE: ParamId = ParamId("overwrite");
/// Of `extract`: a secret, which may be absent.
pub const PARAM_PASSWORD: ParamId = ParamId("password");
/// Of `rename`: required text.
pub const PARAM_NAME: ParamId = ParamId("name");
/// Flips [`DETAILS_SHOWN`].
pub const ACTION_SHOW_DETAILS: ActionId = ActionId("show-details");
/// Presents the About facts.
pub const ACTION_ABOUT: ActionId = ActionId("about");
/// Performs [`OPERATION_OPEN`] on a file it asks for.
pub const ACTION_OPEN: ActionId = ActionId("open");
/// Performs [`OPERATION_EXTRACT`] on what is selected. Asks for the password and
/// the destination, binds the entries to the selection, always overwrites.
pub const ACTION_EXTRACT_SELECTED: ActionId = ActionId("extract-selected");
/// Performs [`OPERATION_RENAME`] with a fixed name, and asks for nothing.
pub const ACTION_RESET_NAME: ActionId = ActionId("reset-name");
/// Toggled by the user; at first true.
pub const DETAILS_SHOWN: Observable<bool> = Observable::new(ObservableId("details-shown"));
/// Derived by the application, about itself.
pub const PROTECTED: Observable<bool> = Observable::new(ObservableId("protected"));
/// Derived by the application, about itself, and text.
pub const SUMMARY: Observable<StoredCellValue> = Observable::new(ObservableId("summary"));
/// Performs [`OPERATION_FILE_AWAY`], and asks for nothing.
pub const ACTION_FILE_AWAY: ActionId = ActionId("file-away");
/// Flips [`SETTING_FOLDERS_FIRST`].
pub const ACTION_FOLDERS_FIRST: ActionId = ActionId("folders-first");
/// Is over at once. All of its parameters are taken from settings.
pub const OPERATION_FILE_AWAY: OperationId = OperationId("file-away");
/// Of `file-away`: a folder, from [`SETTING_FOLDER`].
pub const PARAM_FOLDER: ParamId = ParamId("folder");
/// Of `file-away`: a number, from [`SETTING_COPIES`].
pub const PARAM_COPIES: ParamId = ParamId("copies");
/// A yes-or-no; at first no.
pub const SETTING_FOLDERS_FIRST: Setting<bool> = Setting::new(SettingId("folders-first"));
/// A number from 1 to 9; at first 1.
pub const SETTING_COPIES: Setting<i64> = Setting::new(SettingId("copies"));
/// `show`, the default, or `extract`.
pub const SETTING_OPENS_AS: Setting<ChoiceId> = Setting::new(SettingId("opens-as"));
/// A folder; at first none.
pub const SETTING_FOLDER: Setting<Option<PathBuf>> = Setting::new(SettingId("folder"));
/// Text, on no page; at first `none`.
pub const SETTING_NOTE: Setting<String> = Setting::new(SettingId("note"));
/// Offers `keep` and `drop`; dismissed, it is `keep`.
pub const QUESTION_KEEP: QuestionId = QuestionId("keep");
/// What everything that opens is. Nothing declares it, for want of a noun.
const DOCUMENT: DocumentKindId = DocumentKindId("document");
/// The one collection.
pub const COLLECTION: CollectionId = CollectionId("entries");
/// Text; the column sorted by.
pub const COLUMN_NAME: ColumnId = ColumnId("name");
/// A byte count, and what a summary adds up.
pub const COLUMN_SIZE: ColumnId = ColumnId("size");
/// A timestamp.
pub const COLUMN_MODIFIED: ColumnId = ColumnId("modified");
/// A ratio.
pub const COLUMN_RATIO: ColumnId = ColumnId("ratio");

/// A small archive manager's worth of declarations.
///
/// **Not well-formed**: it has no phrases, because naming an action takes a
/// value from `diogenes-ui-hints`, on which this crate may not depend. The store
/// reads none of what is missing. No plan can be resolved from it; a realiser
/// that needs a plan uses its own definition.
///
/// For the same reason every operation here is destructive, which is what one is
/// that does not say: every action that performs one raises `Consequence`.
pub static SYNTHETIC_APP: AppDefinition = AppDefinition {
    component: "synthetic",
    identity: AppIdentityDeclaration::new("org.example.Synthetic"),
    phrases: &[],
    messages: &[],
    observables: &[
        ObservableDeclaration::new(PROTECTED.id(), ObservableScope::OfTheApp),
        ObservableDeclaration {
            source: ObservableSource::ToggledByUser { initially: true },
            ..ObservableDeclaration::new(DETAILS_SHOWN.id(), ObservableScope::OfTheApp)
        },
        ObservableDeclaration { value: CellValueType::Text, ..ObservableDeclaration::new(SUMMARY.id(), ObservableScope::OfTheApp) },
    ],
    documents: &[],
    collections: &[CollectionDeclaration {
        columns: &[
            ColumnDeclaration::new(COLUMN_NAME),
            ColumnDeclaration {
                value: CellValueType::ByteCount,
                sort: ColumnSort::ByValue,
                summable: true,
                ..ColumnDeclaration::new(COLUMN_SIZE)
            },
            ColumnDeclaration { value: CellValueType::Timestamp, sort: ColumnSort::ByValue, ..ColumnDeclaration::new(COLUMN_MODIFIED) },
            ColumnDeclaration { value: CellValueType::Ratio, sort: ColumnSort::ByValue, ..ColumnDeclaration::new(COLUMN_RATIO) },
            ColumnDeclaration { value: CellValueType::Kind, sort: ColumnSort::NotSortable, ..ColumnDeclaration::new(ColumnId("kind")) },
        ],
        default_sort: (COLUMN_NAME, SortDirection::Ascending),
        ..CollectionDeclaration::new(COLLECTION)
    }],
    fact_sheets: &[],
    operations: &[
        OperationDeclaration {
            params: &[ParamDeclaration { value: ParamType::ExistingFiles { many: false }, ..ParamDeclaration::new(PARAM_FILE) }],
            runs: OperationRuns::AsJob { activity: PhraseKey("opening"), act: PhraseKey("open"), serves: OperationJobServes::TheDocument, doubts: OperationJobDoubts::Never },
            ..OperationDeclaration::new(OPERATION_OPEN)
        },
        OperationDeclaration {
            target: OperationTarget::DocumentOrFiles(DOCUMENT),
            params: &[
                ParamDeclaration {
                    value: ParamType::Entries { of: COLLECTION },
                    default: ParamDefault::Computed { described: MessageKey("extracts-what-was-extracted-last") },
                    ..ParamDeclaration::new(PARAM_ENTRIES)
                },
                ParamDeclaration {
                    value: ParamType::DestinationDirectory,
                    default: ParamDefault::Computed { described: MessageKey("extracts-to-the-last-folder") },
                    ..ParamDeclaration::new(PARAM_DESTINATION)
                },
                ParamDeclaration {
                    value: ParamType::Flag,
                    default: ParamDefault::Fixed(ParamConstant::Flag(false)),
                    ..ParamDeclaration::new(PARAM_OVERWRITE)
                },
                ParamDeclaration {
                    value: ParamType::Secret,
                    default: ParamDefault::Absent { means: MessageKey("encrypted-files-are-left-out") },
                    ..ParamDeclaration::new(PARAM_PASSWORD)
                },
            ],
            runs: OperationRuns::AsJob {
                activity: PhraseKey("extracting"),
                act: PhraseKey("extract"),
                serves: OperationJobServes::ThePerson,
                doubts: OperationJobDoubts::MayAsk { go_on: PhraseKey("extract-anyway") },
            },
            ..OperationDeclaration::new(OPERATION_EXTRACT)
        },
        OperationDeclaration { params: &[ParamDeclaration::new(PARAM_NAME)], ..OperationDeclaration::new(OPERATION_RENAME) },
        OperationDeclaration {
            params: &[
                ParamDeclaration { value: ParamType::DestinationDirectory, default: ParamDefault::FromSetting(SETTING_FOLDER.id()), ..ParamDeclaration::new(PARAM_FOLDER) },
                ParamDeclaration { value: ParamType::Number { min: 1, max: 9 }, default: ParamDefault::FromSetting(SETTING_COPIES.id()), ..ParamDeclaration::new(PARAM_COPIES) },
            ],
            ..OperationDeclaration::new(OPERATION_FILE_AWAY)
        },
    ],
    groups: &[],
    actions: &[
        ActionDeclaration { effect: ActionEffect::Toggles(DETAILS_SHOWN), ..ActionDeclaration::new(ACTION_SHOW_DETAILS) },
        ActionDeclaration { effect: ActionEffect::Presents(Presentable::About), ..ActionDeclaration::new(ACTION_ABOUT) },
        ActionDeclaration {
            effect: ActionEffect::Performs {
                operation: OPERATION_OPEN,
                bindings: &[ParamBindingEntry { param: PARAM_FILE, binding: ParamBinding::Ask }],
            },
            ..ActionDeclaration::new(ACTION_OPEN)
        },
        ActionDeclaration {
            effect: ActionEffect::Performs {
                operation: OPERATION_EXTRACT,
                // Not in the order of the parameters, which nothing asks for.
                bindings: &[
                    ParamBindingEntry { param: PARAM_PASSWORD, binding: ParamBinding::Ask },
                    ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask },
                    ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::CurrentSelection },
                    ParamBindingEntry { param: PARAM_OVERWRITE, binding: ParamBinding::Fixed(ParamConstant::Flag(true)) },
                ],
            },
            ..ActionDeclaration::new(ACTION_EXTRACT_SELECTED)
        },
        ActionDeclaration {
            effect: ActionEffect::Performs {
                operation: OPERATION_RENAME,
                bindings: &[ParamBindingEntry { param: PARAM_NAME, binding: ParamBinding::Fixed(ParamConstant::Text("untitled")) }],
            },
            ..ActionDeclaration::new(ACTION_RESET_NAME)
        },
        ActionDeclaration {
            effect: ActionEffect::Performs { operation: OPERATION_FILE_AWAY, bindings: &[] },
            ..ActionDeclaration::new(ACTION_FILE_AWAY)
        },
        ActionDeclaration { effect: ActionEffect::TogglesSetting(SETTING_FOLDERS_FIRST), ..ActionDeclaration::new(ACTION_FOLDERS_FIRST) },
    ],
    app_actions: &[],
    scenes: &[],
    questions: &[QuestionDeclaration {
        choices: &[QuestionChoiceDeclaration::new(ChoiceId("keep")), QuestionChoiceDeclaration::new(ChoiceId("drop"))],
        if_dismissed: ChoiceId("keep"),
        ..QuestionDeclaration::new(QUESTION_KEEP)
    }],
    settings: SettingsDeclaration {
        pages: &[SettingsPageDeclaration {
            groups: &[SettingsGroupDeclaration {
                title: None,
                settings: &[
                    SettingDeclaration::new(SETTING_FOLDERS_FIRST.id()),
                    SettingDeclaration {
                        value: SettingType::Number { min: 1, max: 9 },
                        default: ParamConstant::Number(1),
                        ..SettingDeclaration::new(SETTING_COPIES.id())
                    },
                    SettingDeclaration {
                        value: SettingType::Choice(&[ChoiceDeclaration::new(ChoiceId("show")), ChoiceDeclaration::new(ChoiceId("extract"))]),
                        default: ParamConstant::Choice(ChoiceId("show")),
                        ..SettingDeclaration::new(SETTING_OPENS_AS.id())
                    },
                    SettingDeclaration {
                        value: SettingType::Directory,
                        default: ParamConstant::NoDirectoryChosen,
                        ..SettingDeclaration::new(SETTING_FOLDER.id())
                    },
                ],
                offered_on: PlatformSet::ALL,
            }],
            ..SettingsPageDeclaration::new(SettingsPageId("general"))
        }],
        without_page: &[SettingDeclaration { value: SettingType::Text, default: ParamConstant::Text("none"), ..SettingDeclaration::new(SETTING_NOTE.id()) }],
    },
    automation: AutomationDeclaration { classes: &[] },
};
