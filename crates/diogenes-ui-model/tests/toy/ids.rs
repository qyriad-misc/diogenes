//! The ids of the toy definition, and its closed enums.
//!
//! In a file of its own, and naming no hint, so that a crate which may not
//! depend on `diogenes-ui-hints` (`diogenes-plan`, a realiser) can include it
//! by path and write plans about the same things.

use diogenes_ui_model::{
    ActionGroupId, ActionId, ChoiceId, CollectionId, ColumnId, DocumentKindId, FactId, FactSheetId, Observable, ObservableId, OperationId,
    ParamId, PartId, PhraseKey, QuestionId, SceneId, Setting, SettingId, SettingsPageId, closed_keys,
};

closed_keys! {
    /// Every way the herbarium offers something to a person.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum HerbariumAction: ActionId {
        Open           = "open",
        OpenRecent     = "open-recent",
        Close          = "close",
        Quit           = "quit",
        About          = "about",
        Preferences    = "preferences",
        AddSpecimens   = "add-specimens",
        /// Exports what is selected, asking where.
        ExportTo       = "export-to",
        /// Exports what is selected beside the herbarium, asking nothing.
        ExportHere     = "export-here",
        ViewSpecimen   = "view-specimen",
        Discard        = "discard",
        Unlock         = "unlock",
        Properties     = "properties",
        Find           = "find",
        ShowDetails    = "show-details",
    }
}

closed_keys! {
    /// Everything that can be done to a herbarium.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum HerbariumOperation: OperationId {
        Open         = "open",
        AddSpecimens = "add-specimens",
        Export       = "export",
        View         = "view",
        Discard      = "discard",
        Unlock       = "unlock",
    }
}

closed_keys! {
    /// Every question only the herbarium would think to ask.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum HerbariumQuestion: QuestionId {
        UnknownSpecies = "unknown-species",
    }
}

closed_keys! {
    /// Every choice of a question, a parameter or a setting.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum HerbariumChoice: ChoiceId {
        KeepAsUnknown   = "keep-as-unknown",
        DropSpecimens   = "drop-specimens",
        CancelAdding    = "cancel-adding",
        Scans           = "scans",
        LabelsOnly      = "labels-only",
    }
}

pub const HERBARIUM: DocumentKindId = DocumentKindId("herbarium");
pub const SPECIMENS: CollectionId = CollectionId("specimens");

pub const COLUMN_NAME: ColumnId = ColumnId("name");
pub const COLUMN_SCAN_SIZE: ColumnId = ColumnId("scan-size");
pub const COLUMN_COLLECTED: ColumnId = ColumnId("collected");
pub const COLUMN_KIND: ColumnId = ColumnId("kind");

pub const HERBARIUM_FACTS: FactSheetId = FactSheetId("herbarium-facts");
pub const FACT_CURATOR: FactId = FactId("curator");
pub const FACT_TOTAL_SIZE: FactId = FactId("total-size");

pub const PARAM_FILE: ParamId = ParamId("file");
pub const PARAM_SOURCES: ParamId = ParamId("sources");
pub const PARAM_SPECIMENS: ParamId = ParamId("specimens");
pub const PARAM_DESTINATION: ParamId = ParamId("destination");
pub const PARAM_CONTENT: ParamId = ParamId("content");
pub const PARAM_RESOLUTION: ParamId = ParamId("resolution");
pub const PARAM_WITH_NOTES: ParamId = ParamId("with-notes");
pub const PARAM_PASSWORD: ParamId = ParamId("password");
pub const PARAM_LABEL: ParamId = ParamId("label");

pub const GROUP_APPLICATION: ActionGroupId = ActionGroupId("application");
pub const GROUP_LIFECYCLE: ActionGroupId = ActionGroupId("lifecycle");
pub const GROUP_HERBARIUM: ActionGroupId = ActionGroupId("herbarium");
pub const GROUP_SPECIMEN: ActionGroupId = ActionGroupId("specimen");
pub const GROUP_PRESENTATION: ActionGroupId = ActionGroupId("presentation");

pub const SCENE_BROWSER: SceneId = SceneId("browser");
pub const SCENE_PROPERTIES: SceneId = SceneId("properties");

pub const PART_SPECIMENS: PartId = PartId("specimen-list");
pub const PART_LOCATION: PartId = PartId("location");
pub const PART_FILTER: PartId = PartId("filter");
pub const PART_DETAILS: PartId = PartId("details");
pub const PART_NOTHING_OPEN: PartId = PartId("nothing-open");
pub const PART_UNREADABLE: PartId = PartId("unreadable");
pub const PART_LOCKED: PartId = PartId("locked");
pub const PART_PRESSED_FLOWER: PartId = PartId("pressed-flower");
pub const PART_PROPERTIES: PartId = PartId("properties-facts");

pub const PAGE_EXPORT: SettingsPageId = SettingsPageId("export");
pub const SETTING_RESOLUTION: Setting<i64> = Setting::new(SettingId("export-resolution"));
pub const SETTING_WITH_NOTES: Setting<bool> = Setting::new(SettingId("export-with-notes"));
pub const SETTING_CONTENT: SettingId = SettingId("export-content");
pub const SETTING_FOLDER: SettingId = SettingId("export-folder");
pub const SETTING_TRUSTED_SOURCES: SettingId = SettingId("trusted-sources");
pub const SETTING_CAPTION: SettingId = SettingId("export-caption");

pub const NOTHING_OPEN: Observable<bool> = Observable::new(ObservableId("nothing-open"));
pub const DOCUMENT_OPEN: Observable<bool> = Observable::new(ObservableId("document-open"));
pub const ANYTHING_SELECTED: Observable<bool> = Observable::new(ObservableId("anything-selected"));
pub const LOCKED: Observable<bool> = Observable::new(ObservableId("locked"));
pub const DETAILS_SHOWN: Observable<bool> = Observable::new(ObservableId("details-shown"));
/// Not a handle: a cell-typed value has no Rust type in the vocabulary.
pub const LAST_CHANGED: ObservableId = ObservableId("last-changed");

pub const PHRASE_HERBARIUM: PhraseKey = PhraseKey("herbarium");
pub const PHRASE_HERBARIA: PhraseKey = PhraseKey("herbaria");
pub const PHRASE_SPECIMEN: PhraseKey = PhraseKey("specimen");
pub const PHRASE_SPECIMENS: PhraseKey = PhraseKey("specimens");
