//! A definition to test with that belongs to no app.

use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, AutomationDeclaration, CellValueType, ChoiceId,
    CollectionDeclaration, CollectionId, ColumnDeclaration, ColumnId, ColumnSort, Observable, ObservableDeclaration, ObservableId,
    ObservableScope, ObservableSource, OperationDeclaration, OperationId, OperationJobServes, OperationRuns, ParamBinding, ParamBindingEntry, ParamConstant, ParamDeclaration, ParamDefault, ParamId, ParamType,
    PhraseKey, Presentable, QuestionChoiceDeclaration, QuestionDeclaration, QuestionId, SettingsDeclaration, SortDirection,
};

use crate::StoredCellValue;

/// Opens a document. Runs as a job.
pub const OPERATION_OPEN: OperationId = OperationId("open");
/// Extracts entries. Runs as a job.
pub const OPERATION_EXTRACT: OperationId = OperationId("extract");
/// Is over at once, and requires a name.
pub const OPERATION_RENAME: OperationId = OperationId("rename");
/// Of `open`: required files.
pub const PARAM_FILE: ParamId = ParamId("file");
/// Of `extract`: entries, computed if not given.
pub const PARAM_ENTRIES: ParamId = ParamId("entries");
/// Of `extract`: a required folder.
pub const PARAM_DESTINATION: ParamId = ParamId("destination");
/// Of `extract`: a yes-or-no that defaults to no.
pub const PARAM_OVERWRITE: ParamId = ParamId("overwrite");
/// Of `extract`: a secret, computed if not given.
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
/// Offers `keep` and `drop`; dismissed, it is `keep`.
pub const QUESTION_KEEP: QuestionId = QuestionId("keep");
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
            runs: OperationRuns::AsJob { activity: PhraseKey("opening"), serves: OperationJobServes::TheDocument },
            ..OperationDeclaration::new(OPERATION_OPEN)
        },
        OperationDeclaration {
            params: &[
                ParamDeclaration {
                    value: ParamType::Entries { of: COLLECTION },
                    default: ParamDefault::Computed,
                    ..ParamDeclaration::new(PARAM_ENTRIES)
                },
                ParamDeclaration { value: ParamType::DestinationDirectory, ..ParamDeclaration::new(PARAM_DESTINATION) },
                ParamDeclaration {
                    value: ParamType::Flag,
                    default: ParamDefault::Fixed(ParamConstant::Flag(false)),
                    ..ParamDeclaration::new(PARAM_OVERWRITE)
                },
                ParamDeclaration { value: ParamType::Secret, default: ParamDefault::Computed, ..ParamDeclaration::new(PARAM_PASSWORD) },
            ],
            runs: OperationRuns::AsJob { activity: PhraseKey("extracting"), serves: OperationJobServes::ThePerson },
            ..OperationDeclaration::new(OPERATION_EXTRACT)
        },
        OperationDeclaration { params: &[ParamDeclaration::new(PARAM_NAME)], ..OperationDeclaration::new(OPERATION_RENAME) },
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
    ],
    app_actions: &[],
    scenes: &[],
    questions: &[QuestionDeclaration {
        choices: &[QuestionChoiceDeclaration::new(ChoiceId("keep")), QuestionChoiceDeclaration::new(ChoiceId("drop"))],
        if_dismissed: ChoiceId("keep"),
        ..QuestionDeclaration::new(QUESTION_KEEP)
    }],
    settings: SettingsDeclaration { pages: &[], without_page: &[] },
    automation: AutomationDeclaration { classes: &[] },
};
