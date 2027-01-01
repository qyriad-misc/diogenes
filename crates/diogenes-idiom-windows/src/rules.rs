//! The shape of the rule tables. What is in them is in `standard.rs`.

use std::borrow::Cow;

use diogenes_plan::windows::{
    WindowsActionEffect, WindowsCatalogCommand, WindowsCollectionExtent, WindowsCommandBarLabels, WindowsEntryFailedPlan, WindowsGoAheadPlan, WindowsFileDialogMode, WindowsFormControl, WindowsHousing,
    WindowsInfoBarSeverity, WindowsJobEndingWords, WindowsJobNotificationPlan, WindowsJobPasswordPlan, WindowsJobReportPlan, WindowsJobRowPlan, WindowsJobSurface, WindowsKeyChord,
    WindowsLabelPosition, WindowsLeftoverRowPlan, WindowsNameTakenByAFolderPlan, WindowsNameTakenPlan, WindowsPlanCondition, WindowsProgressFramePlan, WindowsQuitQuestionPlan, WindowsRefusalsPlan, WindowsRowInDoubtPlan, WindowsSpelledNamePlan,
    WindowsSettingsTaken,
};
use diogenes_plan::{Because, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanMessage, PlannedSortOffer, PlannedWidthMemory};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{JobCircumstance, CellValueType, DocumentWindowSharing, ParamConstant};

/// What every row has: a name, what it says, and what shows that Windows does this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsRule {
    /// `windows.<surface>.<rule>`.
    pub id: IdiomRuleId,
    /// What Windows does, in one sentence for somebody who has not read the tables. It is
    /// what `cargo xtask plan --explain` answers "why is this here?" with. A row's
    /// fields decide; this says what they come to, and changes with them.
    pub states: &'static str,
    /// A URL, a section of a `docs/research` or `docs/decisions` file, or "verified
    /// by experiment: …". A row that nothing was found for begins with
    /// [`NO_SOURCE`](Self::NO_SOURCE) and says what it follows instead.
    pub cites: &'static str,
}

impl WindowsRule {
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

/// A table: borrowed in [`WindowsIdiomRules::STANDARD`], owned where a caller has
/// altered it.
pub type WindowsRuleTable<Row> = Cow<'static, [Row]>;

/// Every rule Windows's resolver applies, as data (0001 D3.1).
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
pub struct WindowsIdiomRules {
    /// The words, glyph and keys of the commands every Windows user knows.
    pub roles: WindowsRuleTable<WindowsRoleRule>,
    /// An action the app names.
    pub named_action: WindowsRule,
    /// Which glyph conveys each intent.
    pub glyphs: WindowsRuleTable<WindowsGlyphRule>,
    /// Keys that mean something else on Windows, and so are not given to an app's
    /// own action whatever its author had in mind.
    pub taken_shortcuts: WindowsTakenShortcutsRule,
    /// Alt belongs to access keys, so no shortcut intent with it is followed.
    pub no_alt_shortcuts: WindowsRule,
    /// Keys a text field has a use for, and gets while somebody types in it.
    pub text_input: WindowsChordListRule,
    /// The commands that Windows supplies.
    pub catalog: WindowsRuleTable<WindowsCatalogRule>,
    /// How labels are written.
    pub wording: WindowsWordingRules,

    /// What a prominence is worth in the command bar.
    pub command_bar: WindowsRuleTable<WindowsProminenceRule>,
    /// Where the bar has its labels.
    pub command_bar_labels: (WindowsCommandBarLabels, WindowsRule),
    /// Only what has a glyph can be a primary command.
    pub command_bar_glyphs: WindowsRule,
    /// What would be a glyph without words, and one that is there already, has its words.
    pub command_bar_twins: WindowsRule,
    /// The standard commands, last in the overflow.
    pub overflow_tail: WindowsTailRule,
    /// What the frame has a control of its own for has no button, and only keys.
    pub keys_only: WindowsRoleListRule,
    /// What acts on an item and is not prominent is in its context menu only.
    pub selection_in_flyout_only: WindowsRule,

    /// The classic menu bar: which menus, in which order, and where in each the
    /// standard items stand.
    pub classic_menus: WindowsRuleTable<WindowsClassicMenuRule>,
    /// Which classic menu holds the actions of a group, by what it is about.
    pub groups: WindowsRuleTable<WindowsGroupRule>,
    /// A group whose noun is the title of a standard menu is in that menu.
    pub menu_title_is_taken: WindowsRule,

    /// An item has a context menu with everything that can be done to it.
    pub flyout: WindowsRule,
    /// Which roles are in the icon row of a context menu.
    pub flyout_icon_row: WindowsRoleListRule,
    /// What comes last in its list, by itself.
    pub flyout_last: WindowsRoleListRule,

    /// The frame of a browser scene.
    pub browser_frame: WindowsFrameRule,
    /// The frame of a fact sheet scene.
    pub fact_sheet_frame: WindowsFrameRule,
    /// What such a frame is called that the action with the role Properties brings up. `{document}` is the document's name.
    pub properties_caption: (&'static str, WindowsRule),
    /// How the window of a document houses it, by whether documents may share one.
    pub housing: WindowsRuleTable<WindowsHousingRule>,
    /// How a frame is divided into bands.
    pub bands: WindowsRule,
    /// What the status band says.
    pub status: WindowsStatusRule,
    /// Which frame shows when there is nothing to open.
    pub empty_start: WindowsRule,

    /// A collection is a list-view in details view.
    pub collection: WindowsRule,
    /// How one that has folders shows them.
    pub hierarchy: WindowsHierarchyRule,
    /// What a folder with nothing in it says, and a document.
    pub empty_folder: (&'static str, WindowsRule),
    /// Why nothing is said if not all was read.
    pub not_all_was_read: WindowsRule,
    /// Where a column stands, by how much it matters.
    pub columns: WindowsRuleTable<WindowsColumnRule>,
    /// How wide a column is, by what it holds.
    pub column_widths: WindowsRuleTable<WindowsColumnWidthRule>,
    /// Why a column that is simply shown is as wide as it is.
    pub column_width: WindowsRule,
    /// Sorting by commands, for whoever has no pointer for the header.
    pub sorting: WindowsSortingRule,
    /// Choosing columns, likewise.
    pub column_choice: WindowsColumnChoiceRule,
    /// What is kept of the columns that somebody chose.
    pub column_memory: WindowsColumnMemoryRule,
    /// Where in a hierarchy the list is.
    pub location: WindowsRule,
    /// Narrowing the list by typing.
    pub filter: WindowsFilterRule,
    /// Facts beside a list.
    pub detail_in_browser: WindowsPaneRule,
    /// Facts by themselves.
    pub detail_in_fact_sheet: WindowsRule,
    /// What stands in for a list that is not there.
    pub placeholder: WindowsRule,
    /// The button in it.
    pub placeholder_way_out: WindowsRule,
    /// What says that a document could not be read.
    pub unreadable: WindowsRule,
    /// The button that leads past that.
    pub way_past: WindowsRule,
    /// What is said over contents that other programs may show differently.
    pub in_doubt: WindowsRule,
    /// How a row says that it is in doubt.
    pub row_in_doubt: WindowsNodeRule<WindowsRowInDoubtPlan>,
    /// How a row says what is hidden in its name.
    pub spelled_name: WindowsNodeRule<WindowsSpelledNamePlan>,
    /// A lasting condition.
    pub notice: WindowsNoticeRule,

    /// How each kind of parameter is asked for.
    pub gathering: WindowsRuleTable<WindowsGatheringRule>,
    /// The dialog of "Open" lists the app's documents, and any other lists
    /// everything.
    pub open_lists_documents: WindowsRule,
    /// Whether somebody is asked before something is destroyed.
    pub consequences: WindowsRuleTable<WindowsConsequenceRule>,
    /// What each choice of a question becomes, in the order the buttons stand.
    pub choices: WindowsRuleTable<WindowsChoiceRule>,
    /// How a question is laid out.
    pub question: WindowsRule,

    /// Where a job shows, and what it says there.
    pub jobs: WindowsJobRule,
    /// How each question of a running job is put.
    pub job_questions: WindowsJobQuestionRules,
    /// What is asked if an action ends the process while a job runs. It is in the plan only if one
    /// does. So all that has to change for an Exit that asks is
    /// [`WindowsRoleRule::effect`] in the row of the role Quit (0027 Deferred 4).
    pub quit_with_jobs: WindowsNodeRule<WindowsQuitQuestionPlan>,
    /// How it is said that something was not done.
    pub refusals: WindowsNodeRule<WindowsRefusalsPlan>,
    /// The frame for settings.
    pub settings: WindowsSettingsRule,
    /// Which control shows each type of setting.
    pub setting_rows: WindowsRuleTable<WindowsSettingRowRule>,
    /// What a setting is until somebody sets it that stands for a habit people here may have.
    pub setting_roles: WindowsRuleTable<WindowsSettingRoleRule>,
    /// What a setting is until somebody sets it, where nothing says otherwise.
    pub setting_default_as_declared: WindowsRule,
    /// What scripts call things.
    pub automation: WindowsRule,
}

/// What a standard role is on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsRoleRule {
    /// The role.
    pub role: StandardActionRole,
    /// What it is called.
    pub words: WindowsRoleWords,
    /// The letter that invokes it, unless another command of the surface has it.
    /// `None` where Microsoft's table has none.
    pub access_key: Option<char>,
    /// Its glyph in Segoe Fluent Icons. Without, it is no primary command.
    pub glyph: Option<char>,
    /// Its keys.
    pub accelerator: Option<WindowsKeyChord>,
    /// What it makes the toolkit do, where that is the same for every app. `None` where an action
    /// says it itself, or the resolver has to find what it acts on (Find, Select all).
    pub effect: Option<WindowsActionEffect>,
    /// Why.
    pub rule: WindowsRule,
}

/// Windows's words for a role, in its capitals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsRoleWords {
    /// These.
    Words(&'static str),
    /// These, followed by what the app is called.
    BeforeAppName(&'static str),
}

/// A command that Windows supplies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsCatalogRule {
    /// Which.
    pub command: WindowsCatalogCommand,
    /// When there is one.
    pub supplied: WindowsCatalogOccasion,
    /// What it is called.
    pub words: &'static str,
    /// The letter that invokes it, unless another command of the surface has it.
    pub access_key: Option<char>,
    /// Its glyph.
    pub glyph: char,
    /// Its keys, unless an action of the app's has them by its role.
    pub accelerator: Option<WindowsKeyChord>,
    /// How it is among the primary commands, behind the app's own; `None` if it heads the overflow.
    pub primary: Option<WindowsLabelPosition>,
    /// Why.
    pub rule: WindowsRule,
}

/// When Windows supplies a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsCatalogOccasion {
    /// If the app has a frame that can be without a document.
    WhereThereIsABrowser,
    /// In a frame that has a details pane.
    WhereThereIsADetailsPane,
}

/// What an icon intent is on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsGlyphRule {
    /// The intent.
    pub intent: SemanticIcon,
    /// Its character in Segoe Fluent Icons.
    pub glyph: char,
    /// Why.
    pub rule: WindowsRule,
}

/// Keys that are spoken for, besides those of the table of roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsTakenShortcutsRule {
    /// The keys, and what they mean.
    pub taken: WindowsRuleTable<WindowsTakenShortcut>,
    /// Why. The reason on an action that wanted such keys cites what has them instead.
    pub rule: WindowsRule,
}

/// Keys that are spoken for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsTakenShortcut {
    /// The keys.
    pub chord: WindowsKeyChord,
    /// What they mean.
    pub means: &'static str,
    /// Where that can be looked up, and what it is that they mean.
    pub cites: &'static str,
}

/// Some keys, and one thing about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsChordListRule {
    /// The keys, and what they mean.
    pub chords: WindowsRuleTable<(WindowsKeyChord, &'static str)>,
    /// Why.
    pub rule: WindowsRule,
}

/// How things are worded. These rows speak for every label, and none of them is a
/// node's `because`: the plan states the outcome in the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsWordingRules {
    /// Commands, headings, column titles and field labels are written like this.
    pub labels: (PlanCasing, WindowsRule),
    /// A noun that stands by itself, such as a menu's title, is written like this: its
    /// other spelling is for the middle of a sentence.
    pub nouns_alone: (PlanCasing, WindowsRule),
    /// A command that needs an answer before it does anything ends in "…".
    pub ellipsis: WindowsRule,
    /// What a job is doing ends in "…", while it does it.
    pub activity_ellipsis: WindowsRule,
    /// Everything that can be invoked has an access key, and no two on one surface the
    /// same.
    pub access_keys: WindowsRule,
}

/// What a prominence is worth in the command bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsProminenceRule {
    /// The prominence.
    pub prominence: ActionProminence,
    /// How such an action is among the primary commands; `None` if it is in the
    /// overflow.
    pub primary: Option<WindowsLabelPosition>,
    /// Why.
    pub rule: WindowsRule,
}

/// Sections of standard commands, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsTailRule {
    /// Each section's roles. One that the app does not have is left out.
    pub sections: WindowsRuleTable<&'static [StandardActionRole]>,
    /// Why.
    pub rule: WindowsRule,
}

/// Some roles, and one thing about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsRoleListRule {
    /// The roles, in order.
    pub roles: WindowsRuleTable<StandardActionRole>,
    /// Why.
    pub rule: WindowsRule,
}

/// One menu of the classic menu bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsClassicMenuRule {
    /// Which it is, to the table of groups.
    pub menu: WindowsStandardMenu,
    /// Its title.
    pub title: &'static str,
    /// The letter of its title.
    pub access_key: char,
    /// What is in it, a line between one section and the next. What the app does not
    /// have is left out, and so is a menu without items.
    pub sections: WindowsRuleTable<&'static [WindowsMenuEntry]>,
    /// Why.
    pub rule: WindowsRule,
}

/// The standard menus of a program with documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsStandardMenu {
    /// "File".
    File,
    /// "Edit".
    Edit,
    /// "View". The app's own menus follow it.
    View,
    /// "Tools".
    Tools,
    /// "Help".
    Help,
}

/// A place in a standard menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsMenuEntry {
    /// The action with this role.
    Role(StandardActionRole),
    /// The command that Windows supplies.
    Supplied(WindowsCatalogCommand),
    /// Every action of the groups this menu is home to that has no place by its
    /// role, in the definition's order.
    Groups,
    /// The submenus with which a list is sorted and its columns are chosen.
    ListColumns,
}

/// Where the actions of a group are in the classic menu bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsGroupRule {
    /// What the group is about.
    pub about: ActionGroupAbout,
    /// Whether they have a menu of their own, if the group has a noun to title it
    /// with.
    pub own_menu: bool,
    /// The menu they are in otherwise.
    pub otherwise: WindowsStandardMenu,
    /// Why.
    pub rule: WindowsRule,
}

/// A frame and its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsFrameRule {
    /// Its client width at first, in effective pixels.
    pub width: u32,
    /// Its client height at first.
    pub height: u32,
    /// Why.
    pub rule: WindowsRule,
}

/// How the window of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsHousingRule {
    /// What the definition says of the documents.
    pub sharing: DocumentWindowSharing,
    /// What their windows do.
    pub housing: WindowsHousing,
    /// Why.
    pub rule: WindowsRule,
}

/// What the status band says. `{count}` stands for the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsStatusRule {
    /// Of the items there are: of one, and of any other number.
    pub items: (&'static str, &'static str),
    /// Of the selected ones.
    pub selected: (&'static str, &'static str),
    /// Why.
    pub rule: WindowsRule,
}

/// What a column's standing makes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsColumnRule {
    /// The standing.
    pub standing: ColumnStanding,
    /// Its width, if its standing decides that and not what it holds.
    pub width: Option<u32>,
    /// Whether it has the item's icon.
    pub shows_icon: bool,
    /// Whether it is there at first.
    pub initially_visible: bool,
    /// Why.
    pub rule: WindowsRule,
}

/// How wide a column of such values is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsColumnWidthRule {
    /// The kind of value.
    pub value: CellValueType,
    /// The width in effective pixels.
    pub width: u32,
}

/// Facts beside a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsPaneRule {
    /// Whether they are there the first time.
    pub shown_at_first: bool,
    /// What heads them if several things are selected.
    pub several_selected: &'static str,
    /// When there is room for both.
    pub shown_when: WindowsPlanCondition,
    /// Why.
    pub rule: WindowsRule,
}

/// Narrowing a list by typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsFilterRule {
    /// Whether a capital counts.
    pub ignoring_case: bool,
    /// Why it does or does not. It is no node's reason: the search box has that of [`rule`](Self::rule).
    pub case: WindowsRule,
    /// What the list says if nothing is found.
    pub nothing_found: (&'static str, WindowsRule),
    /// The same if not all was read.
    pub nothing_found_in_what_was_read: (&'static str, WindowsRule),
    /// Why a search box.
    pub rule: WindowsRule,
}

/// The frame for settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsSettingsRule {
    /// When a change is taken.
    pub taken: WindowsSettingsTaken,
    /// Its size at first.
    pub width: u32,
    /// The same.
    pub height: u32,
    /// How wide its column can become.
    pub column_width: u32,
    /// What a setting says that a policy has set.
    pub locked: PlanMessage,
    /// What is said if none can be stored.
    pub no_storage: PlanMessage,
    /// The button that chooses a folder, which has an ellipsis, and what stands there without one.
    pub folder: (&'static str, &'static str),
    /// Why.
    pub rule: WindowsRule,
}

/// What a setting can be, without what is particular to one: `SettingType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsSettingKind {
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
pub struct WindowsSettingRowRule {
    /// The type.
    pub kind: WindowsSettingKind,
    /// Its control.
    pub row: WindowsSettingRow,
    /// Why.
    pub rule: WindowsRule,
}

/// The controls there are, without what they say: `WindowsSettingControl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsSettingRow {
    /// `ToggleSwitch`.
    ToggleSwitch,
    /// `ComboBox`.
    ComboBox,
    /// `NumberBox`.
    NumberBox,
    /// `TextBox`.
    TextBox,
    /// A button that opens a dialog.
    FolderButton,
}

/// What a setting is until somebody sets it that stands for a habit of the platform's (0048 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsSettingRoleRule {
    /// The habit.
    pub role: StandardSettingRole,
    /// What people here are used to. `None`: nothing was found, and `rule` says where it was looked for. The declared default holds.
    pub default: Option<ParamConstant>,
    /// Why.
    pub rule: WindowsRule,
}

/// A lasting condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsNoticeRule {
    /// How grave it is. The definition does not say.
    pub severity: WindowsInfoBarSeverity,
    /// Whether it can be closed while it lasts.
    pub closable: bool,
    /// Why.
    pub rule: WindowsRule,
}

/// The kinds of value a person can be asked for: `ParamType` without what is
/// particular to one parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsAskedValue {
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
pub struct WindowsGatheringRule {
    /// The kind of value.
    pub asked: WindowsAskedValue,
    /// How.
    pub by: WindowsGatheringMeans,
    /// Why.
    pub rule: WindowsRule,
}

/// The ways of asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsGatheringMeans {
    /// The common item dialog.
    FileDialog {
        /// Which, with which options.
        mode: WindowsFileDialogMode,
        /// Its accepting button; `None` for the operation's verb, or the word of the action's role.
        accept: Option<&'static str>,
    },
    /// A row in a prompt frame.
    Row(WindowsFormControl),
    /// Not at all: Windows has no idiom for it.
    NoIdiom,
}

/// What precedes something destructive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsConsequenceRule {
    /// Whether it can be got back, and how.
    pub reversal: OperationReversal,
    /// What the prompt says it costs; `None` if there is no prompt.
    pub asks: Option<&'static str>,
    /// Why.
    pub rule: WindowsRule,
}

/// What a choice of a question becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsChoiceRule {
    /// What it means.
    pub role: QuestionChoiceRole,
    /// Whether Enter may choose it.
    pub may_be_default: bool,
}

/// How folders are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsHierarchyRule {
    /// Like this.
    pub shows: WindowsCollectionExtent,
    /// Why.
    pub rule: WindowsRule,
}

/// Where jobs show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsJobRule {
    /// While a frame of the document is open.
    pub with_frame: WindowsRuleTable<WindowsJobSurface>,
    /// While none is.
    pub without_frame: WindowsRuleTable<WindowsJobSurface>,
    /// Why.
    pub rule: WindowsRule,
    /// What one job is called, what several are, and what is said of one that waits.
    pub words: WindowsJobWordsRule,
    /// How it is said that one has ended.
    pub ended: WindowsJobEndingWords,
    /// What the line in its row says, of several things that are true of it. The resolver puts it into [`row`](Self::row), which has none here.
    pub line: WindowsRuleTable<WindowsJobLineRule>,
    /// One of them in a list.
    pub row: WindowsNodeRule<WindowsJobRowPlan>,
    /// Which things were not done as asked.
    pub report: WindowsNodeRule<WindowsJobReportPlan>,
    /// What an earlier run left behind.
    pub leftover: WindowsNodeRule<WindowsLeftoverRowPlan>,
    /// The frame for those that have none.
    pub progress_frame: WindowsNodeRule<WindowsProgressFramePlan>,
    /// The notifications of their ends.
    pub notification: WindowsNodeRule<WindowsJobNotificationPlan>,
}

/// What the line of a job does with one thing that can be true of it. The table's order is the line's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsJobLineRule {
    /// Which.
    pub circumstance: JobCircumstance,
    /// Told, or not.
    pub answer: PlanJobLineAnswer,
    /// Why, and why there.
    pub rule: WindowsRule,
}

/// What jobs are called, with the arguments of
/// [`WindowsJobPresentationPlan`](diogenes_plan::windows::WindowsJobPresentationPlan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsJobWordsRule {
    /// One. An ellipsis follows, as [`WindowsWordingRules::activity_ellipsis`] has it.
    pub one: &'static str,
    /// Several.
    pub several: &'static str,
    /// One that waits for an answer.
    pub waiting: &'static str,
    /// Why.
    pub rule: WindowsRule,
}

/// How a running job asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsJobQuestionRules {
    /// About a name that is taken.
    pub name_taken: WindowsNodeRule<WindowsNameTakenPlan>,
    /// The same where a folder has the name.
    pub name_taken_by_a_folder: WindowsNodeRule<WindowsNameTakenByAFolderPlan>,
    /// For a password.
    pub password: WindowsNodeRule<WindowsJobPasswordPlan>,
    /// About an entry that could not be done.
    pub entry_failed: WindowsNodeRule<WindowsEntryFailedPlan>,
    /// About doing it at all.
    pub go_ahead: WindowsNodeRule<WindowsGoAheadPlan>,
}

/// A piece of the plan that nothing in a definition has a say in, as it goes there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsNodeRule<Node> {
    /// The piece. Its `because` is that of the rule.
    pub node: Node,
    /// Why.
    pub rule: WindowsRule,
}

/// A menu on the command bar, and in the classic View menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsMenuWords {
    /// What it is called.
    pub words: &'static str,
    /// The letter that it would like.
    pub access_key: char,
    /// Its glyph.
    pub glyph: Option<char>,
}

/// Sorting a list by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsSortingRule {
    /// By which columns.
    pub offer: PlannedSortOffer,
    /// The menu, among the primary commands just before what Windows supplies there.
    pub menu: WindowsMenuWords,
    /// What the two directions are called.
    pub ascending: &'static str,
    /// The other.
    pub descending: &'static str,
    /// Why.
    pub rule: WindowsRule,
}

/// Showing columns and putting them away by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsColumnChoiceRule {
    /// The menu, among the secondary commands.
    pub menu: WindowsMenuWords,
    /// Why.
    pub rule: WindowsRule,
}

/// What is kept of a person's columns (0056 section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsColumnMemoryRule {
    /// Whether how wide they are is.
    pub widths: PlannedWidthMemory,
    /// What puts all of it back.
    pub reset: &'static str,
    /// Why.
    pub rule: WindowsRule,
}

impl WindowsIdiomRules {
    /// Every row, whatever its table: what a check of the citations goes through.
    pub fn every_rule(&self) -> Vec<WindowsRule> {
        // Without `..`, so that a new field cannot be left out.
        let Self {
            roles, named_action, glyphs, taken_shortcuts, no_alt_shortcuts, text_input, catalog, wording,
            command_bar, command_bar_labels, command_bar_glyphs, command_bar_twins, overflow_tail, keys_only, selection_in_flyout_only,
            classic_menus, groups, menu_title_is_taken,
            flyout, flyout_icon_row, flyout_last,
            browser_frame, fact_sheet_frame, properties_caption, housing, bands, status, empty_start,
            collection, hierarchy, empty_folder, not_all_was_read, columns, column_widths: _, column_width, sorting, column_choice, column_memory,
            location, filter, detail_in_browser, detail_in_fact_sheet, placeholder, placeholder_way_out, unreadable, way_past, in_doubt, row_in_doubt, spelled_name, notice,
            gathering, open_lists_documents, consequences, choices: _, question, jobs, job_questions, quit_with_jobs, refusals, settings, setting_rows, setting_roles, setting_default_as_declared, automation,
        } = self;

        let mut every = vec![
            *named_action, taken_shortcuts.rule, *no_alt_shortcuts, text_input.rule,
            wording.labels.1, wording.nouns_alone.1, wording.ellipsis, wording.activity_ellipsis, wording.access_keys,
            command_bar_labels.1, *command_bar_glyphs, *command_bar_twins, overflow_tail.rule, keys_only.rule, *selection_in_flyout_only,
            *menu_title_is_taken,
            *flyout, flyout_icon_row.rule, flyout_last.rule,
            browser_frame.rule, fact_sheet_frame.rule, properties_caption.1, *bands, status.rule, *empty_start,
            *collection, hierarchy.rule, empty_folder.1, *not_all_was_read, *column_width, sorting.rule, column_choice.rule, column_memory.rule,
            *location, filter.rule, filter.case, filter.nothing_found.1, filter.nothing_found_in_what_was_read.1, detail_in_browser.rule, *detail_in_fact_sheet, *placeholder, *placeholder_way_out, *unreadable, *way_past, *in_doubt, row_in_doubt.rule, spelled_name.rule, notice.rule,
            *open_lists_documents, *question, *automation,
            jobs.rule, jobs.words.rule, jobs.row.rule, jobs.report.rule, jobs.leftover.rule, jobs.progress_frame.rule, jobs.notification.rule,
            job_questions.name_taken.rule, job_questions.name_taken_by_a_folder.rule, job_questions.password.rule, job_questions.entry_failed.rule, job_questions.go_ahead.rule, refusals.rule, settings.rule, *setting_default_as_declared, quit_with_jobs.rule,
        ];
        every.extend(jobs.line.iter().map(|row| row.rule));
        every.extend(roles.iter().map(|row| row.rule));
        every.extend(glyphs.iter().map(|row| row.rule));
        every.extend(command_bar.iter().map(|row| row.rule));
        every.extend(classic_menus.iter().map(|row| row.rule));
        every.extend(groups.iter().map(|row| row.rule));
        every.extend(housing.iter().map(|row| row.rule));
        every.extend(columns.iter().map(|row| row.rule));
        every.extend(gathering.iter().map(|row| row.rule));
        every.extend(consequences.iter().map(|row| row.rule));
        every.extend(catalog.iter().map(|row| row.rule));
        every.extend(setting_rows.iter().map(|row| row.rule));
        every.extend(setting_roles.iter().map(|row| row.rule));

        // Several rows of one table may be one rule: every glyph is.
        let mut distinct: Vec<WindowsRule> = Vec::new();
        for rule in every {
            if !distinct.contains(&rule) {
                distinct.push(rule);
            }
        }
        distinct
    }
}
