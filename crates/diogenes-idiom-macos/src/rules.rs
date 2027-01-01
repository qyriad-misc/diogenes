//! The shape of the rule tables. What is in them is in `standard.rs`.

use std::borrow::Cow;

use diogenes_plan::macos::{
    MacosCatalogItem, MacosClassLookup, MacosDocumentTypeRole, MacosEntryFailedPlan, MacosFolderOnTheWay, MacosGoAheadPlan, MacosFormControl, MacosHousing, MacosJobEndingWords, MacosJobNotificationPlan,
    MacosJobPasswordPlan, MacosJobReportPlan, MacosJobRowPlan, MacosJobSurface, MacosKeyEquivalent, MacosLeftoverRowPlan, MacosMenuItemMaker, MacosMenuRole, MacosNameTakenByAFolderPlan, MacosNameTakenPlan, MacosNothingFoundPlan,
    MacosOwnWindowPlan, MacosProgressWindowPlan, MacosQuitQuestionPlan, MacosRefusalsPlan, MacosRowInDoubtPlan, MacosSpelledNamePlan, MacosSettingsTaken, MacosToolbarStyle, MacosVisibilityPriority,
};
use diogenes_plan::{Because, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanMessage, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{JobCircumstance, AutomationSubject, CellValueType, DocumentWindowSharing, ParamConstant};

/// What every row has: a name, what it says, and what shows that macOS does this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosRule {
    /// `macos.<surface>.<rule>`.
    pub id: IdiomRuleId,
    /// What macOS does, in one sentence for somebody who has not read the tables. It is
    /// what `cargo xtask plan --explain` answers "why is this here?" with. A row's
    /// fields decide; this says what they come to, and changes with them.
    pub states: &'static str,
    /// A URL, a section of a `docs/research` or `docs/decisions` file, or "verified
    /// by experiment: …". A row that nothing was found for begins with
    /// [`NO_SOURCE`](Self::NO_SOURCE) and says what it follows instead.
    pub cites: &'static str,
}

impl MacosRule {
    /// How the citation of a row begins for which no guideline was found.
    pub const NO_SOURCE: &'static str = "no source found; ";

    /// A row's name, statement and citation.
    pub const fn new(id: &'static str, states: &'static str, cites: &'static str) -> Self {
        Self { id: IdiomRuleId(id), states, cites }
    }

    /// Whether something shows it, or it is only our own choice.
    pub fn is_sourced(&self) -> bool {
        !self.cites.starts_with(Self::NO_SOURCE)
    }

    /// The reason on a node that this row decided.
    pub const fn because(&self) -> Because {
        Because::Rule { rule: self.id, cites: self.cites }
    }
}

/// A table: borrowed in [`MacosIdiomRules::STANDARD`], owned where a caller has
/// altered it.
pub type MacosRuleTable<Row> = Cow<'static, [Row]>;

/// Every rule macOS's resolver applies, as data (0001 D3.1).
///
/// Tables keyed by a hint (role, prominence, what a group is about, reversal, …),
/// and single rows where there is nothing to key by. No solver, and no heuristic
/// on a label. A parameter of the resolver and not a constant inside it, so that a
/// caller who knows better can take [`STANDARD`](Self::STANDARD), change a field
/// and pass that.
///
/// A table that has lost a row is not completed by the resolver: it reports
/// [`Unanswered`](diogenes_plan::IdiomDiagnostic::Unanswered).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MacosIdiomRules {
    /// The words, symbol and keys of the commands every Mac user knows.
    pub roles: MacosRuleTable<MacosRoleRule>,
    /// An action the app names.
    pub named_action: MacosRule,
    /// Which symbol conveys each intent.
    pub symbols: MacosRuleTable<MacosSymbolRule>,
    /// Keys that mean something else on macOS, and so are not given to an app's own
    /// action whatever its author had in mind.
    pub taken_shortcuts: MacosTakenShortcutsRule,
    /// How labels are written.
    pub wording: MacosWordingRules,

    /// The menu bar: which menus, in which order, and where in each the standard
    /// items stand.
    pub menus: MacosRuleTable<MacosMenuRule>,
    /// The items the platform supplies.
    pub catalog: MacosRuleTable<MacosCatalogRule>,
    /// Which menu holds the actions of a group, by what it is about.
    pub groups: MacosRuleTable<MacosGroupRule>,
    /// A group whose noun is the title of a standard menu is in that menu.
    pub menu_title_is_taken: MacosRule,
    /// Why there is a menu bar like this at all.
    pub menu_bar: MacosRule,
    /// A line between what does not belong together.
    pub menu_separators: MacosRule,

    /// What a prominence is worth in a toolbar.
    pub toolbar: MacosRuleTable<MacosProminenceRule>,
    /// Only what is about the window's content can be in its toolbar.
    pub toolbar_is_about_content: MacosRule,
    /// Only what has a symbol can be in a toolbar.
    pub toolbar_symbols: MacosRule,
    /// What has the symbol of something that is there already is not there from the start.
    pub toolbar_twins: MacosRule,
    /// The search field is at the trailing end.
    pub toolbar_search: MacosRule,
    /// What shows the inspector stands behind that, above the inspector.
    pub toolbar_inspector: MacosRule,
    /// The toolbar itself.
    pub toolbar_shape: MacosToolbarRule,

    /// A list has a context menu, if there is anything to do with what is selected.
    pub context_menu: MacosRule,
    /// Opening comes first, by itself.
    pub context_activation_first: MacosRule,
    /// The rest is in the definition's order.
    pub context_by_relevance: MacosRule,
    /// What destroys something comes last, by itself.
    pub context_destructive_last: MacosRule,

    /// The window of a browser scene: a document's.
    pub browser_window: MacosWindowRule,
    /// The window of a fact sheet scene.
    pub fact_sheet_window: MacosWindowRule,
    /// What such a window is called that the action with the role Properties brings up. `{document}` is the document's name.
    pub info_window_title: (&'static str, MacosRule),
    /// How the window of a document houses it, by whether documents may share one.
    pub housing: MacosRuleTable<MacosHousingRule>,
    /// With nothing to open, the app asks for a file.
    pub start_with_open_panel: MacosRule,
    /// An app that has no Open can only show its window.
    pub start_without_open: MacosRule,

    /// A collection is a table, or an outline if it has a hierarchy.
    pub collection: MacosRule,
    /// What it says if there is nothing in it.
    pub empty: MacosEmptyTableRule,
    /// Where a column stands, by how much it matters.
    pub columns: MacosRuleTable<MacosColumnRule>,
    /// How wide a column is that does not take what is left, by what it holds.
    pub column_widths: MacosRuleTable<MacosColumnWidthRule>,
    /// Why a column that is simply shown is as wide as it is.
    pub column_width: MacosRule,
    /// Sorting by commands, for whoever has no pointer for the header.
    pub sorting: MacosSortingRule,
    /// Choosing columns, likewise.
    pub column_choice: MacosColumnChoiceRule,
    /// What is kept of the columns that somebody chose.
    pub column_memory: MacosColumnMemoryRule,
    /// Where in a hierarchy the list is.
    pub location: MacosRule,
    /// Narrowing the list by typing.
    pub filter: MacosFilterRule,
    /// Facts beside a list.
    pub detail_in_browser: MacosInspectorRule,
    /// Facts by themselves.
    pub detail_in_fact_sheet: MacosRule,
    /// What stands in for a list that is not there.
    pub placeholder: MacosRule,
    /// What would stand in for a document that is not open, in a window that is
    /// only there if one is.
    pub placeholder_without_window: MacosRule,
    /// What says that a document could not be read.
    pub unreadable: MacosUnreadableRule,
    /// The button that leads past that.
    pub way_past: MacosRule,
    /// What is said over contents that other programs may show differently.
    pub in_doubt: MacosRule,
    /// How a row says that it is in doubt.
    pub row_in_doubt: MacosNodeRule<MacosRowInDoubtPlan>,
    /// How a row says what is hidden in its name.
    pub spelled_name: MacosNodeRule<MacosSpelledNamePlan>,
    /// A lasting condition.
    pub notice: MacosRule,

    /// How each kind of parameter is asked for.
    pub gathering: MacosRuleTable<MacosGatheringRule>,
    /// The panel of "Open" lets the user choose the app's documents, and any other
    /// lets them choose everything.
    pub open_lists_documents: MacosRule,
    /// Whether somebody is asked before something is destroyed.
    pub consequences: MacosRuleTable<MacosConsequenceRule>,
    /// What each choice of a question becomes, in the order the buttons are added.
    pub choices: MacosRuleTable<MacosChoiceRule>,
    /// How a question is laid out.
    pub question: MacosRule,

    /// Where a job shows, and what it says there.
    pub jobs: MacosJobRule,
    /// How each question of a running job is put.
    pub job_questions: MacosJobQuestionRules,
    /// What is asked before the app ends with jobs undone.
    pub quit_with_jobs: MacosNodeRule<MacosQuitQuestionPlan>,
    /// How it is said that something was not done.
    pub refusals: MacosNodeRule<MacosRefusalsPlan>,
    /// The window for settings.
    pub settings: MacosSettingsRule,
    /// Which control shows each type of setting.
    pub setting_rows: MacosRuleTable<MacosSettingRowRule>,
    /// What a setting is until somebody sets it that stands for a habit people here may have.
    pub setting_roles: MacosRuleTable<MacosSettingRoleRule>,
    /// What a setting is until somebody sets it, where nothing says otherwise.
    pub setting_default_as_declared: MacosRule,
    /// What form that has where there is no window for a sheet.
    pub refusal_without_window: MacosRule,

    /// The app's suite of the scripting dictionary.
    pub scripting_suite: MacosRule,
    /// A verb for each scripted operation.
    pub scripting_command: MacosRule,
    /// A verb the Standard Suite has already says what it is done to.
    pub scripting_standard_verbs: MacosWordListRule,
    /// A class for each thing scripts can see.
    pub scripting_class: MacosRule,
    /// An App Intent for each operation marked for Shortcuts.
    pub app_intents: MacosRule,
    /// What the app claims to be able to do with its documents.
    pub document_types: MacosDocumentTypeRule,
    /// The classes AppKit looks up by name.
    pub runtime_classes: MacosRuleTable<MacosRuntimeClassRule>,
}

/// What a standard role is on macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosRoleRule {
    /// The role.
    pub role: StandardActionRole,
    /// What it is called.
    pub words: MacosWords,
    /// Whether an ellipsis follows whatever it asks.
    pub always_ellipsis: bool,
    /// Its symbol. Without, it is in no toolbar.
    pub symbol: Option<&'static str>,
    /// Its key equivalent.
    pub key: Option<MacosKeyEquivalent>,
    /// Why.
    pub rule: MacosRule,
}

/// macOS's words, in its capitals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosWords {
    /// These.
    Words(&'static str),
    /// These, followed by what the app is called: "About Herbarium".
    BeforeAppName(&'static str),
    /// These, after what the app is called: "Herbarium Help".
    AfterAppName(&'static str),
    /// What the app is called.
    AppName,
}

/// What an icon intent is on macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosSymbolRule {
    /// The intent.
    pub intent: SemanticIcon,
    /// The name of an SF Symbol.
    pub symbol: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// Keys that are spoken for, besides those of the tables of roles and of the
/// catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosTakenShortcutsRule {
    /// The keys, and what they mean.
    pub taken: MacosRuleTable<MacosTakenShortcut>,
    /// Why. The reason on an action that wanted such keys cites what has them instead.
    pub rule: MacosRule,
}

/// Keys that are spoken for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosTakenShortcut {
    /// The keys.
    pub key: MacosKeyEquivalent,
    /// What they mean.
    pub means: &'static str,
    /// Where that can be looked up, and what it is that they mean.
    pub cites: &'static str,
}

/// How things are worded. These rows speak for every label, and none of them is a
/// node's `because`: the plan states the outcome in the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosWordingRules {
    /// Commands, buttons, column titles and headings are written like this.
    pub titles: (PlanCasing, MacosRule),
    /// The heading of a question, which is a sentence, is written like this.
    pub questions: (PlanCasing, MacosRule),
    /// A command that needs an answer before it does anything ends in "…".
    pub ellipsis: MacosRule,
    /// Nothing has a letter to press: the platform has no mnemonics.
    pub no_access_keys: MacosRule,
}

/// One menu of the menu bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosMenuRule {
    /// Which it is, to the table of groups.
    pub menu: MacosStandardMenu,
    /// What AppKit is told it is.
    pub role: MacosMenuRole,
    /// Its title.
    pub title: MacosWords,
    /// What is in it, a line between one section and the next. What is not there is
    /// left out, and so is a section without items.
    pub sections: MacosRuleTable<&'static [MacosMenuEntry]>,
    /// Why.
    pub rule: MacosRule,
}

/// The menus every Mac app has, and the place between them for its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosStandardMenu {
    /// Titled with the app's name.
    Application,
    /// "File".
    File,
    /// "Edit".
    Edit,
    /// "View". The app's own menus follow it.
    View,
    /// "Window".
    Window,
    /// "Help".
    Help,
}

/// A place in a standard menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosMenuEntry {
    /// The action with this role.
    Role(StandardActionRole),
    /// The action with this role, or else the platform's own item.
    RoleElse(StandardActionRole, MacosCatalogItem),
    /// The platform's own item.
    Supplied(MacosCatalogItem),
    /// Every action of the groups this menu is home to that has no place by its
    /// role, in the definition's order.
    Groups,
    /// The submenus with which a list is sorted and its columns are chosen.
    ListColumns,
}

/// Sorting a list by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosSortingRule {
    /// By which columns.
    pub offer: PlannedSortOffer,
    /// What the submenu is called.
    pub menu: &'static str,
    /// What the two directions are called.
    pub ascending: &'static str,
    /// The other.
    pub descending: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// Showing columns and putting them away by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosColumnChoiceRule {
    /// What the submenu is called.
    pub menu: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// What is kept of a person's columns (0056 section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosColumnMemoryRule {
    /// Whether how wide they are is.
    pub widths: PlannedWidthMemory,
    /// What puts all of it back.
    pub reset: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// An item the platform supplies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosCatalogRule {
    /// Which.
    pub item: MacosCatalogItem,
    /// When there is one.
    pub supplied: MacosCatalogOccasion,
    /// Who makes it.
    pub made_by: MacosMenuItemMaker,
    /// What it is called.
    pub words: MacosWords,
    /// Whether an ellipsis follows.
    pub ellipsis: bool,
    /// Its key equivalent.
    pub key: Option<MacosKeyEquivalent>,
    /// Why.
    pub rule: MacosRule,
}

/// When the platform supplies an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosCatalogOccasion {
    /// Always.
    Always,
    /// If the app has an Open, beside which AppKit puts it.
    WhereThereIsOpen,
    /// If the app has a window that is a document's.
    WhereThereIsADocumentWindow,
    /// If some window has a toolbar.
    WhereThereIsAToolbar,
    /// If some window has an inspector.
    WhereThereIsAnInspector,
    /// Never: the row says what stands in the way.
    NotYet,
}

/// Where the actions of a group are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosGroupRule {
    /// What the group is about.
    pub about: ActionGroupAbout,
    /// Whether they have a menu of their own, if the group has a noun to title it
    /// with.
    pub own_menu: bool,
    /// The menu they are in otherwise.
    pub otherwise: MacosStandardMenu,
    /// Why.
    pub rule: MacosRule,
}

/// What a prominence is worth in a toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosProminenceRule {
    /// The prominence.
    pub prominence: ActionProminence,
    /// Whether such an action is there until the user takes it off. Otherwise it is
    /// in the customisation sheet only.
    pub in_default_set: bool,
    /// How long it stays when the window gets narrow.
    pub visibility: MacosVisibilityPriority,
    /// Why.
    pub rule: MacosRule,
}

/// A toolbar's own properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosToolbarRule {
    /// Where it is.
    pub style: MacosToolbarStyle,
    /// Whether the user can change it.
    pub user_can_customize: bool,
    /// Why.
    pub rule: MacosRule,
}

/// A window and its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosWindowRule {
    /// Its width at first.
    pub width: u32,
    /// Its height at first.
    pub height: u32,
    /// Why.
    pub rule: MacosRule,
}

/// How the window of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosHousingRule {
    /// What the definition says of the documents.
    pub sharing: DocumentWindowSharing,
    /// What their windows do.
    pub housing: MacosHousing,
    /// Why.
    pub rule: MacosRule,
}

/// What a column's standing makes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosColumnRule {
    /// The standing.
    pub standing: ColumnStanding,
    /// Its width at first, if it also takes what the others leave.
    pub takes_extra_width_from: Option<u32>,
    /// Whether it has the item's icon.
    pub shows_icon: bool,
    /// Whether it is there at first.
    pub initially_visible: bool,
    /// Why.
    pub rule: MacosRule,
}

/// How wide a column of such values is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosColumnWidthRule {
    /// The kind of value.
    pub value: CellValueType,
    /// The width in points.
    pub width: u32,
}

/// A table with nothing in it, which says nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosEmptyTableRule {
    /// Why not, of a document and of a folder.
    pub says_nothing: MacosRule,
    /// Why not if not all was read.
    pub not_all_was_read: MacosRule,
}

/// Narrowing a list by typing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosFilterRule {
    /// Whether a capital counts.
    pub ignoring_case: bool,
    /// Why it does or does not. It is no node's reason: the search field has that of [`rule`](Self::rule).
    pub case: MacosRule,
    /// What a folder on the way to what was found stands for.
    pub partly_shown: MacosPartlyShownRule,
    /// What is there if nothing is found.
    pub nothing_found: MacosNodeRule<MacosNothingFoundPlan>,
    /// The same if not all was read.
    pub nothing_found_in_what_was_read: MacosNodeRule<PlanTold<MacosNothingFoundPlan>>,
    /// Why a search field in the toolbar.
    pub rule: MacosRule,
}

/// What a folder stands for that is only on the way to what was found, and how its row says how much of it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosPartlyShownRule {
    /// What somebody gets who selects it.
    pub stands_for: MacosFolderOnTheWay,
    /// The words stand in the first column with such a value that is offered.
    pub in_the_column_of: CellValueType,
    /// The words.
    pub text: PlanMessage,
    /// Why.
    pub rule: MacosRule,
}

/// Facts beside a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosInspectorRule {
    /// Whether they are there the first time.
    pub shown_at_first: bool,
    /// What heads them if several things are selected.
    pub several_selected: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// A document that could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosUnreadableRule {
    /// The button of the alert, which closes the document.
    pub close: &'static str,
    /// Whether the alert holds up a Quit.
    pub sheet_prevents_termination: bool,
    /// Why.
    pub rule: MacosRule,
}

/// The window for settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosSettingsRule {
    /// When a change is taken.
    pub taken: MacosSettingsTaken,
    /// Its title where it has one pane.
    pub title_of_one_pane: MacosWords,
    /// How wide it is.
    pub width: u32,
    /// Of so many choices each has a button, and of more there is a menu.
    pub radio_buttons_up_to: usize,
    /// What a setting says that an administrator has set.
    pub locked: PlanMessage,
    /// What is said if none can be stored.
    pub no_storage: PlanMessage,
    /// How labels, titles of groups and choices are written. That of a pane is a title.
    pub casing: PlanCasing,
    /// The button that chooses a folder, which has an ellipsis, and what stands there without one.
    pub folder: (&'static str, &'static str),
    /// Why.
    pub rule: MacosRule,
}

/// What a setting can be, without what is particular to one: `SettingType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosSettingKind {
    /// Yes or no.
    Flag,
    /// One of a few.
    Choice,
    /// A number.
    Number,
    /// A folder.
    Directory,
    /// Some text.
    Text,
}

/// Which control shows one type of setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosSettingRowRule {
    /// The type.
    pub kind: MacosSettingKind,
    /// Its control.
    pub row: MacosSettingRow,
    /// Why.
    pub rule: MacosRule,
}

/// The controls there are, without what they say: `MacosSettingControl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosSettingRow {
    /// A checkbox.
    Checkbox,
    /// Radio buttons, or a pop-up button if they would be too many ([`MacosSettingsRule::radio_buttons_up_to`]).
    OneOfSeveral,
    /// A field with a stepper.
    Stepper,
    /// A text field.
    TextField,
    /// A folder and a button.
    Folder,
}

/// What a setting is until somebody sets it that stands for a habit of the platform's (0048 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosSettingRoleRule {
    /// The habit.
    pub role: StandardSettingRole,
    /// What people here are used to. `None`: nothing was found, and `rule` says where it was looked for. The declared default holds.
    pub default: Option<ParamConstant>,
    /// Why.
    pub rule: MacosRule,
}

/// The kinds of value a person can be asked for: `ParamType` without what is
/// particular to one parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosAskedValue {
    /// A file there is.
    ExistingFile,
    /// Files there are.
    ExistingFiles,
    /// A folder to put something in.
    DestinationDirectory,
    /// A file there will be.
    NewFile,
    /// Items of a collection.
    Entries,
    /// Yes or no.
    Flag,
    /// One of a few.
    Choice,
    /// A number.
    Number,
    /// Some text.
    Text,
    /// A password.
    Secret,
}

/// How one kind of value is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosGatheringRule {
    /// The kind of value.
    pub asked: MacosAskedValue,
    /// How.
    pub by: MacosGatheringMeans,
    /// Why.
    pub rule: MacosRule,
}

/// The ways of asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosGatheringMeans {
    /// An `NSOpenPanel`.
    OpenPanel {
        /// For a folder.
        chooses_folder: bool,
        /// For several.
        allows_multiple: bool,
        /// Its button, for an action the app names; `None` for the operation's verb. One
        /// with a standard role has the role's word there.
        prompt: Option<&'static str>,
    },
    /// An `NSSavePanel`.
    SavePanel {
        /// Its button.
        prompt: &'static str,
    },
    /// A row: in the panel's accessory view if there is a panel, else in a form.
    Row(MacosFormControl),
    /// Not at all: macOS has no idiom for it.
    NoIdiom,
}

/// What precedes something destructive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosConsequenceRule {
    /// Whether it can be got back, and how.
    pub reversal: OperationReversal,
    /// What the alert says it costs; `None` if there is no alert.
    pub asks: Option<&'static str>,
    /// Why.
    pub rule: MacosRule,
}

/// What a choice of a question becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosChoiceRule {
    /// What it means.
    pub role: QuestionChoiceRole,
    /// `hasDestructiveAction`.
    pub is_destructive: bool,
    /// Whether Return may choose it.
    pub may_be_default: bool,
}

/// Where jobs show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosJobRule {
    /// While a window of the document is open.
    pub with_window: MacosRuleTable<MacosJobSurface>,
    /// While none is.
    pub without_window: MacosRuleTable<MacosJobSurface>,
    /// Why.
    pub rule: MacosRule,
    /// What one is called, and what is said of one that waits.
    pub words: MacosJobWordsRule,
    /// How it is said that one has ended.
    pub ended: MacosJobEndingWords,
    /// What the line in its row says, of several things that are true of it. The resolver puts it into [`row`](Self::row), which has none here.
    pub line: MacosRuleTable<MacosJobLineRule>,
    /// One of them in a list.
    pub row: MacosNodeRule<MacosJobRowPlan>,
    /// Which things were not done as asked.
    pub report: MacosNodeRule<MacosJobReportPlan>,
    /// What an earlier run left behind.
    pub leftover: MacosNodeRule<MacosLeftoverRowPlan>,
    /// The window for those that have none.
    pub progress_window: MacosNodeRule<MacosProgressWindowPlan>,
    /// The notifications of their ends.
    pub notification: MacosNodeRule<MacosJobNotificationPlan>,
}

/// What the line of a job does with one thing that can be true of it. The table's order is the line's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosJobLineRule {
    /// Which.
    pub circumstance: JobCircumstance,
    /// Told, or not.
    pub answer: PlanJobLineAnswer,
    /// Why, and why there.
    pub rule: MacosRule,
}

/// What a job is called, with the arguments of
/// [`MacosJobPresentationPlan`](diogenes_plan::macos::MacosJobPresentationPlan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosJobWordsRule {
    /// One.
    pub one: &'static str,
    /// One that waits for an answer.
    pub waiting: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// How a running job asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosJobQuestionRules {
    /// About a name that is taken.
    pub name_taken: MacosNodeRule<MacosNameTakenPlan>,
    /// The same where a folder has the name.
    pub name_taken_by_a_folder: MacosNodeRule<MacosNameTakenByAFolderPlan>,
    /// For a password.
    pub password: MacosNodeRule<MacosJobPasswordPlan>,
    /// About an entry that could not be done.
    pub entry_failed: MacosNodeRule<MacosEntryFailedPlan>,
    /// About doing it at all.
    pub go_ahead: MacosNodeRule<MacosGoAheadPlan>,
    /// What form each has where there is no window for a sheet.
    pub without_window: MacosNodeRule<MacosOwnWindowPlan>,
}

/// A piece of the plan that nothing in a definition has a say in, as it goes there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosNodeRule<Node> {
    /// The piece. Its `because` is that of the rule.
    pub node: Node,
    /// Why.
    pub rule: MacosRule,
}

/// Some words, and one thing about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosWordListRule {
    /// The words.
    pub words: MacosRuleTable<&'static str>,
    /// Why.
    pub rule: MacosRule,
}

/// An entry of `CFBundleDocumentTypes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosDocumentTypeRule {
    /// What the app says it is to such a file.
    pub role: MacosDocumentTypeRole,
    /// Its `NSDocumentClass`.
    pub document_class: &'static str,
    /// Why.
    pub rule: MacosRule,
}

/// An Objective-C class of the realiser's with a name that is looked up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosRuntimeClassRule {
    /// Its name in the Objective-C runtime.
    pub name: &'static str,
    /// Who looks it up.
    pub looked_up_by: MacosClassLookup,
    /// What it is needed for.
    pub needed_for: MacosRuntimeClassUse,
}

/// What a runtime class is needed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosRuntimeClassUse {
    /// The windows of documents.
    DocumentWindows,
    /// What scripts see: the class of a document.
    ScriptedDocuments,
    /// What scripts see: the class of an item of a collection.
    ScriptedItems,
    /// The verbs of the dictionary.
    ScriptCommands,
}

impl MacosRuntimeClassUse {
    /// The class that answers for a subject, if it is one of ours: AppKit's own
    /// answers for the application (0006 D5.2).
    pub(crate) const fn answering_for(subject: AutomationSubject) -> Option<Self> {
        match subject {
            AutomationSubject::Application => None,
            AutomationSubject::Document(_) => Some(Self::ScriptedDocuments),
            AutomationSubject::Item(_) => Some(Self::ScriptedItems),
        }
    }
}

impl MacosIdiomRules {
    /// Every row, whatever its table: what a check of the citations goes through.
    pub fn every_rule(&self) -> Vec<MacosRule> {
        // Without `..`, so that a new field cannot be left out.
        let Self {
            roles, named_action, symbols, taken_shortcuts, wording,
            menus, catalog, groups, menu_title_is_taken, menu_bar, menu_separators,
            toolbar, toolbar_is_about_content, toolbar_symbols, toolbar_twins, toolbar_search, toolbar_inspector, toolbar_shape,
            context_menu, context_activation_first, context_by_relevance, context_destructive_last,
            browser_window, fact_sheet_window, info_window_title, housing, start_with_open_panel, start_without_open,
            collection, empty, columns, column_widths: _, column_width, sorting, column_choice, column_memory,
            location, filter, detail_in_browser, detail_in_fact_sheet, placeholder, placeholder_without_window, unreadable, way_past, in_doubt, row_in_doubt, spelled_name, notice,
            gathering, open_lists_documents, consequences, choices: _, question, jobs, job_questions, quit_with_jobs, refusals, settings, setting_rows, setting_roles, setting_default_as_declared, refusal_without_window,
            scripting_suite, scripting_command, scripting_standard_verbs, scripting_class, app_intents, document_types, runtime_classes: _,
        } = self;

        let mut every = vec![
            *named_action, taken_shortcuts.rule,
            wording.titles.1, wording.questions.1, wording.ellipsis, wording.no_access_keys,
            *menu_title_is_taken, *menu_bar, *menu_separators,
            *toolbar_is_about_content, *toolbar_symbols, *toolbar_twins, *toolbar_search, *toolbar_inspector, toolbar_shape.rule,
            *context_menu, *context_activation_first, *context_by_relevance, *context_destructive_last,
            browser_window.rule, fact_sheet_window.rule, info_window_title.1, *start_with_open_panel, *start_without_open,
            *collection, empty.says_nothing, empty.not_all_was_read, *column_width, sorting.rule, column_choice.rule, column_memory.rule,
            *location, filter.rule, filter.case, filter.partly_shown.rule, filter.nothing_found.rule, filter.nothing_found_in_what_was_read.rule, detail_in_browser.rule, *detail_in_fact_sheet, *placeholder, *placeholder_without_window, unreadable.rule, *way_past, *in_doubt, row_in_doubt.rule, spelled_name.rule, *notice,
            *open_lists_documents, *question,
            jobs.rule, jobs.words.rule, jobs.row.rule, jobs.report.rule, jobs.leftover.rule, jobs.progress_window.rule, jobs.notification.rule,
            job_questions.name_taken.rule, job_questions.name_taken_by_a_folder.rule, job_questions.password.rule, job_questions.entry_failed.rule, job_questions.go_ahead.rule, job_questions.without_window.rule, refusals.rule, settings.rule, *setting_default_as_declared, *refusal_without_window, quit_with_jobs.rule,
            *scripting_suite, *scripting_command, scripting_standard_verbs.rule, *scripting_class, *app_intents, document_types.rule,
        ];
        every.extend(jobs.line.iter().map(|row| row.rule));
        every.extend(roles.iter().map(|row| row.rule));
        every.extend(symbols.iter().map(|row| row.rule));
        every.extend(menus.iter().map(|row| row.rule));
        every.extend(catalog.iter().map(|row| row.rule));
        every.extend(groups.iter().map(|row| row.rule));
        every.extend(toolbar.iter().map(|row| row.rule));
        every.extend(housing.iter().map(|row| row.rule));
        every.extend(columns.iter().map(|row| row.rule));
        every.extend(gathering.iter().map(|row| row.rule));
        every.extend(consequences.iter().map(|row| row.rule));
        every.extend(setting_rows.iter().map(|row| row.rule));
        every.extend(setting_roles.iter().map(|row| row.rule));

        // Several rows of one table may be one rule: every symbol is.
        let mut distinct: Vec<MacosRule> = Vec::new();
        for rule in every {
            if !distinct.contains(&rule) {
                distinct.push(rule);
            }
        }
        distinct
    }
}
