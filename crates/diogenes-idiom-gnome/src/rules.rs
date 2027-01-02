//! The shape of the rule tables. What is in them is in `standard.rs`.

use std::borrow::Cow;

use diogenes_plan::gnome::{
    GnomeActionEffect, GnomeActionGroup, GnomeActivationGesture, GnomeCatalogAction, GnomeCollectionExtent, GnomeColumnWidth, GnomeCopyOutPolicy, GnomeDragOutPolicy,
    GnomeEntryFailedPlan, GnomeFoundRowsPlan, GnomeGoAheadPlan, GnomeFileDialogMode, GnomeFormControl, GnomeHousing, GnomeJobEndingWords, GnomeJobInhibitPlan, GnomeJobNotDonePlan, GnomeJobNotificationPlan, GnomeJobPasswordPlan, GnomeJobRowPlan,
    GnomeJobReportPlan, GnomeJobSurface, GnomeJobToastPlan, GnomeJobsWindowPlan, GnomeLeftoverRowPlan, GnomeListTab, GnomeNameOrder, GnomeNameTakenByAFolderPlan, GnomeNameTakenPlan, GnomeNothingFoundPlan, GnomePlanCondition, GnomeQuitQuestionPlan, GnomeRefusalsPlan, GnomeResponseAppearance, GnomeRowInDoubtPlan, GnomeSpelledNamePlan, GnomeSearchEscapePlan, GnomeSelectionIdiom, GnomeSettingsTaken, GnomeWhenDisabled, GnomeWindowAskedToClosePlan,
};
use diogenes_plan::{Because, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanMessage, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{JobCircumstance, CellValueType, DocumentWindowSharing, ParamConstant};

/// What every row has: a name, what it says, and what shows that GNOME does this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeRule {
    /// `gnome.<surface>.<rule>`.
    pub id: IdiomRuleId,
    /// What GNOME does, in one sentence for somebody who has not read the tables. It is
    /// what `cargo xtask plan --explain` answers "why is this here?" with. A row's
    /// fields decide; this says what they come to, and changes with them.
    pub states: &'static str,
    /// A URL, a section of a `docs/research` or `docs/decisions` file, or "verified
    /// by experiment: …". A row that nothing was found for begins with
    /// [`NO_SOURCE`](Self::NO_SOURCE) and says what it follows instead.
    pub cites: &'static str,
}

impl GnomeRule {
    /// How the citation of a row begins for which no guideline was found.
    pub const NO_SOURCE: &'static str = "no source found; ";

    /// A row's name, statement and citation.
    pub const fn new(id: &'static str, states: &'static str, cites: &'static str) -> Self {
        Self { id: IdiomRuleId(id), states, cites }
    }

    /// Whether something shows it, or it is only what somebody else does or our
    /// own choice.
    pub fn is_sourced(&self) -> bool {
        !self.cites.starts_with(Self::NO_SOURCE)
    }

    /// The reason on a node that this row decided.
    pub const fn because(&self) -> Because {
        Because::Rule { rule: self.id, cites: self.cites }
    }
}

/// A table: borrowed in [`GnomeIdiomRules::STANDARD`], owned where a caller has
/// altered it.
pub type GnomeRuleTable<Row> = Cow<'static, [Row]>;

/// Every rule GNOME's resolver applies, as data (0001 D3.1).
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
pub struct GnomeIdiomRules {
    /// The words, picture and keys of the commands every GNOME user knows.
    pub roles: GnomeRuleTable<GnomeRoleRule>,
    /// An action the app names.
    pub named_action: GnomeRule,
    /// Which icon conveys each intent.
    pub icons: GnomeRuleTable<GnomeIconRule>,
    /// Which `GAction` group an action is in, by where it is relevant.
    pub contexts: GnomeRuleTable<GnomeContextRule>,
    /// Keys that mean something else on GNOME, and so are not given to an app's
    /// own action whatever its author had in mind.
    pub taken_shortcuts: GnomeTakenShortcutsRule,
    /// Alt belongs to access keys, so no shortcut intent with it is followed.
    pub no_alt_shortcuts: GnomeRule,
    /// How labels and messages are written.
    pub wording: GnomeWordingRules,

    /// The commands the platform supplies.
    pub catalog: GnomeRuleTable<GnomeCatalogRule>,

    /// What a prominence is worth in a header bar.
    pub header: GnomeRuleTable<GnomeProminenceRule>,
    /// Only what has an icon can be in a header bar, and one people do not know is
    /// shown with its words.
    pub header_icons: GnomeRule,
    /// A button that toggles the search bar is at the end of the header bar.
    pub header_search: GnomeRule,
    /// What the header bar of an application window is titled.
    pub header_title: GnomeRule,
    /// The button of the primary menu.
    pub primary_menu_button: GnomeControlRule,

    /// There is one primary menu, in place of a menu bar.
    pub primary_menu: GnomeRule,
    /// A new window comes first, with what the app opens.
    pub menu_new_window_first: GnomeRule,
    /// The app's own items: a section for each group.
    pub menu_by_group: GnomeRule,
    /// Which section titles a group gets, by what it is about.
    pub groups: GnomeRuleTable<GnomeGroupRule>,
    /// Roles that are not menu items at all.
    pub menu_omits: GnomeRoleListRule,
    /// The standard items, last in the menu and in this order.
    pub menu_tail: GnomeMenuTailRule,
    /// What acts on the selection is in the context menu and not in the primary
    /// one.
    pub menu_leaves_out_selection: GnomeRule,
    /// What a menu does with an item that cannot be used.
    pub menu_when_disabled: GnomeWhenDisabledRule,

    /// A list has a context menu, if there is anything to do with what is selected.
    pub context_menu: GnomeRule,
    /// Opening comes first, by itself.
    pub context_activation_first: GnomeRule,
    /// The rest is in the definition's order.
    pub context_by_relevance: GnomeRule,
    /// What destroys something comes last, by itself.
    pub context_destructive_last: GnomeRule,

    /// The "Keyboard Shortcuts" dialog.
    pub shortcuts_dialog: GnomeRule,
    /// What it tells of the keys that a list has by itself.
    pub list_keys: GnomeRuleTable<GnomeListKeyRule>,

    /// The window of a browser scene.
    pub browser_window: GnomeWindowRule,
    /// The window of a fact sheet scene: a dialog.
    pub fact_sheet_window: GnomeWindowRule,
    /// What stands under its title: `{document}`, the document's name.
    pub fact_sheet_subtitle: &'static str,
    /// How the window of a document houses it, by whether documents may share one.
    pub housing: GnomeRuleTable<GnomeHousingRule>,
    /// The header bar of a dialog has its title and nothing of ours.
    pub dialog_header: GnomeRule,
    /// Which window shows when there is nothing to open.
    pub empty_start: GnomeRule,

    /// A collection is a `GtkColumnView`.
    pub collection: GnomeRule,
    /// How one that has folders shows them.
    pub hierarchy: GnomeHierarchyRule,
    /// Which gesture opens an item.
    pub activation: GnomeActivationRule,
    /// How several items are selected.
    pub selection: GnomeSelectionRule,
    /// Where Tab leads from an item of a list.
    pub list_tab: GnomeListTabRule,
    /// Where a column stands, by how much it matters.
    pub columns: GnomeRuleTable<GnomeColumnRule>,
    /// How wide a column is that does not take what is left, by what it holds.
    pub column_widths: GnomeRuleTable<GnomeColumnWidthRule>,
    /// Where the width of a column comes from that does not take what is left.
    pub column_width: GnomeRule,
    /// Sorting by commands, for whoever has no pointer for the column titles.
    pub sorting: GnomeSortingRule,
    /// Choosing columns, likewise.
    pub column_chooser: GnomeColumnChooserRule,
    /// What is kept of the columns that somebody chose.
    pub column_memory: GnomeColumnMemoryRule,
    /// How items are taken out by drag and by clipboard.
    pub entry_transfer: GnomeTransferRule,
    /// Where in a hierarchy the list is.
    pub location: GnomeRule,
    /// What is there if a document or a folder has nothing in it.
    pub empty_list: GnomeEmptyListRule,
    /// Narrowing the list by typing.
    pub filter: GnomeFilterRule,
    /// Facts beside a list.
    pub detail_in_browser: GnomeUtilityPaneRule,
    /// Facts by themselves.
    pub detail_in_fact_sheet: GnomeRule,
    /// The values of facts, in either place.
    pub fact_values: GnomeFactValuesRule,
    /// What stands in for a list that is not there.
    pub placeholder: GnomeRule,
    /// The button in it.
    pub placeholder_way_out: GnomeRule,
    /// A document that could not be read.
    pub unreadable: GnomeUnreadableRule,
    /// The button that opens it all the same.
    pub way_past: GnomeRule,
    /// Contents that other programs may show differently.
    pub in_doubt: GnomeRule,
    /// A lasting condition.
    pub notice: GnomeRule,

    /// How each kind of parameter is asked for.
    pub gathering: GnomeRuleTable<GnomeGatheringRule>,
    /// A file dialog for "Open" lists the app's documents, and any other lists
    /// everything.
    pub open_lists_documents: GnomeRule,
    /// Whether somebody is asked before something is destroyed.
    pub consequences: GnomeRuleTable<GnomeConsequenceRule>,
    /// What each choice of a question becomes, in the order the buttons stand.
    pub choices: GnomeRuleTable<GnomeChoiceRule>,
    /// How a question is laid out.
    pub question: GnomeRule,

    /// Where a job shows, and what it says there.
    pub jobs: GnomeJobRule,
    /// How each question of a running job is put.
    pub job_questions: GnomeJobQuestionRules,
    /// What is asked where Quit ends the process; `None` where it does not (0027 item 5).
    pub quit_with_jobs: Option<GnomeNodeRule<GnomeQuitQuestionPlan>>,
    /// How it is said that something was not done.
    pub refusals: GnomeNodeRule<GnomeRefusalsPlan>,
    /// How settings are shown.
    pub settings: GnomeSettingsRule,
    /// Which row shows each type of setting.
    pub setting_rows: GnomeRuleTable<GnomeSettingRowRule>,
    /// How a row says that it is in doubt.
    pub row_in_doubt: GnomeNodeRule<GnomeRowInDoubtPlan>,
    /// How a row says what is hidden in its name.
    pub spelled_name: GnomeNodeRule<GnomeSpelledNamePlan>,
    /// What a setting is until somebody sets it that stands for a habit people here may have.
    pub setting_roles: GnomeRuleTable<GnomeSettingRoleRule>,
    /// What a setting is until somebody sets it, where nothing says otherwise.
    pub setting_default_as_declared: GnomeRule,
    /// By what names are compared.
    pub name_order: GnomeNameOrderRule,
    /// What scripts call things.
    pub automation: GnomeRule,
}

/// What a standard role is on GNOME.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeRoleRule {
    /// The role.
    pub role: StandardActionRole,
    /// What it is called.
    pub words: GnomeRoleWords,
    /// The letter that invokes it in a menu, unless another item has it.
    pub access_key: char,
    /// Its icon, if people know one by itself. Without, it is in no header bar.
    pub icon: Option<&'static str>,
    /// Its keys, the usual one first.
    pub accelerators: &'static [&'static str],
    /// What it makes the toolkit do, where that is the same for every app. `None` where an action
    /// says it itself, or the resolver has to find what it acts on (Search, Select All).
    pub effect: Option<GnomeActionEffect>,
    /// Why.
    pub rule: GnomeRule,
}

/// GNOME's words for a role, in its capitals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeRoleWords {
    /// These.
    Words(&'static str),
    /// These, followed by what the app is called.
    BeforeAppName(&'static str),
}

/// What an icon intent is on GNOME.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeIconRule {
    /// The intent.
    pub intent: SemanticIcon,
    /// The icon's name in the theme.
    pub icon: &'static str,
    /// Whether people know it without a label.
    pub known_by_itself: bool,
    /// Why.
    pub rule: GnomeRule,
}

/// Where in the definition an action is relevant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeRelevanceContext {
    /// In `AppDefinition::app_actions`.
    App,
    /// Only somewhere in a scene.
    Scene,
}

/// What follows from where an action is relevant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeContextRule {
    /// Where.
    pub relevant: GnomeRelevanceContext,
    /// The group its `GAction` is in.
    pub group: GnomeActionGroup,
    /// What its header bar button does while it is disabled.
    pub in_header_when_disabled: GnomeWhenDisabled,
    /// Why.
    pub rule: GnomeRule,
}

/// Keys that are spoken for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeTakenShortcutsRule {
    /// The keys, as [`GnomeAccelerator`](diogenes_plan::gnome::GnomeAccelerator)
    /// writes them, and what they mean on GNOME.
    pub taken: GnomeRuleTable<(&'static str, &'static str)>,
    /// Why.
    pub rule: GnomeRule,
}

/// How things are worded. These rows speak for every label and message, and none
/// of them is a node's `because`: the plan states the outcome in the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeWordingRules {
    /// Commands, headings, column titles and tooltips are written like this.
    pub headings: (PlanCasing, GnomeRule),
    /// A command that needs an answer before it does anything ends in "…".
    pub ellipsis: GnomeRule,
    /// Every menu item and button has an access key, and no two in one menu the
    /// same.
    pub access_keys: GnomeRule,
    /// A text of one sentence has no full stop.
    pub no_final_stop: GnomeRule,
}

/// A command the platform supplies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeCatalogRule {
    /// Which.
    pub action: GnomeCatalogAction,
    /// When there is one.
    pub supplied: GnomeCatalogOccasion,
    /// The group its `GAction` is in.
    pub group: GnomeActionGroup,
    /// Its name there.
    pub name: &'static str,
    /// What it is called.
    pub words: &'static str,
    /// The letter that invokes it in a menu.
    pub access_key: char,
    /// Its keys, unless an action offered has the role that they are for.
    pub accelerators: &'static [&'static str],
    /// That role.
    pub keys_are_for: Option<StandardActionRole>,
    /// What it is about, which says where in the shortcuts dialog it is.
    pub about: ActionGroupAbout,
    /// Why.
    pub rule: GnomeRule,
}

/// When the platform supplies a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeCatalogOccasion {
    /// Always.
    Always,
    /// If no action offered has this role.
    UnlessDeclared(StandardActionRole),
    /// If items of a collection can be dragged out.
    WhereItemsCanBeTakenOut,
    /// If a browser shows facts beside its collection.
    WhereAUtilityPane,
    /// If a browser shows one folder at a time, and where that is.
    WhereThereAreFolders,
    /// The same if it can be searched: what is found may then be in another one.
    WhereFoldersAreSearched,
    /// If there is a browser, whose window can be empty.
    WhereAWindowCanBeEmpty,
    /// If the job of some operation serves the person, and so may outlive the windows.
    WhereAJobOutlivesWindows,
}

/// Keys that a list has of itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeListKeyRule {
    /// Which lists have them.
    pub had: GnomeListKeyOccasion,
    /// What they do. `None`: what a double click does, in the words of that action.
    pub words: Option<&'static str>,
    /// The keys.
    pub accelerators: &'static [&'static str],
    /// Why they are told.
    pub rule: GnomeRule,
}

/// Which lists have a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeListKeyOccasion {
    /// Every one.
    Always,
    /// One in which several items can be selected, unless the app has an action for it.
    WhereAllCanBeSelected,
    /// One with a context menu.
    WhereAContextMenu,
}

/// What a prominence is worth in a header bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeProminenceRule {
    /// The prominence.
    pub prominence: ActionProminence,
    /// When such an action is in the header bar; `None` if it never is.
    pub in_header_when: Option<GnomePlanCondition>,
    /// Why.
    pub rule: GnomeRule,
}

/// A control the window has whatever the app is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeControlRule {
    /// Its icon.
    pub icon: &'static str,
    /// Its tooltip.
    pub tooltip: &'static str,
    /// Why.
    pub rule: GnomeRule,
}

/// What says that a document could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeUnreadableRule {
    /// The picture on its page.
    pub icon: &'static str,
    /// Why there is a page, and not a dialog.
    pub rule: GnomeRule,
}

/// What the shortcuts of a group are listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeGroupRule {
    /// What the group is about.
    pub about: ActionGroupAbout,
    /// The title of its section.
    pub shortcuts_title: &'static str,
    /// Whether the group's own noun, if it has one, is a better title.
    pub noun_is_better: bool,
    /// Why.
    pub rule: GnomeRule,
}

/// Some roles, and one thing about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeRoleListRule {
    /// The roles.
    pub roles: GnomeRuleTable<StandardActionRole>,
    /// Why.
    pub rule: GnomeRule,
}

/// The standard items at the end of the primary menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeMenuTailRule {
    /// In order. One that the app does not have is left out.
    pub items: GnomeRuleTable<GnomeTailItem>,
    /// Why.
    pub rule: GnomeRule,
}

/// One standard item of the primary menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeTailItem {
    /// The action with this role.
    Role(StandardActionRole),
    /// The platform's own.
    Catalog(GnomeCatalogAction),
}

/// What a surface does with what cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeWhenDisabledRule {
    /// This.
    pub does: GnomeWhenDisabled,
    /// Why.
    pub rule: GnomeRule,
}

/// A window and its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeWindowRule {
    /// Its width at first.
    pub width: u32,
    /// Its height at first.
    pub height: u32,
    /// Why.
    pub rule: GnomeRule,
}

/// How the window of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeHousingRule {
    /// What the definition says of the documents.
    pub sharing: DocumentWindowSharing,
    /// What their windows do.
    pub housing: GnomeHousing,
    /// Why.
    pub rule: GnomeRule,
}

/// What people on GNOME are used to, of something that they can set in more than one app (0048 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeSettingRoleRule {
    /// The habit.
    pub role: StandardSettingRole,
    /// What it is before anybody sets it. `None`: nothing was found that people here are used to, and the rule says where
    /// it was looked for. What the app declares holds then.
    pub default: Option<ParamConstant>,
    /// Why.
    pub rule: GnomeRule,
}

/// Whose order of names there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeNameOrderRule {
    /// Whose.
    pub order: GnomeNameOrder,
    /// Why.
    pub rule: GnomeRule,
}

/// The gesture that opens an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeActivationRule {
    /// The gesture.
    pub gesture: GnomeActivationGesture,
    /// Why.
    pub rule: GnomeRule,
}

/// How several items are selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeSelectionRule {
    /// The idiom.
    pub idiom: GnomeSelectionIdiom,
    /// Why.
    pub rule: GnomeRule,
}

/// Where Tab leads from a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeListTabRule {
    /// Where.
    pub leads: GnomeListTab,
    /// Why.
    pub rule: GnomeRule,
}

/// What a column's standing makes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeColumnRule {
    /// The standing.
    pub standing: ColumnStanding,
    /// The one kind of value that it is about; `None` for any. The first row that fits both is used.
    pub value: Option<CellValueType>,
    /// Whether it takes the width the others leave.
    pub expands: bool,
    /// How many characters it has room for beside the icon even where the others leave less. Read where it `expands`.
    pub least_characters: u32,
    /// Whether it has the item's icon.
    pub shows_icon: bool,
    /// Whether it is there at first.
    pub initially_visible: bool,
    /// Why.
    pub rule: GnomeRule,
}

/// How wide a column of such values is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeColumnWidthRule {
    /// The kind of value.
    pub value: CellValueType,
    /// The width.
    pub width: GnomeColumnWidth,
}

/// How items leave for another app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeTransferRule {
    /// By drag.
    pub drag: GnomeDragOutPolicy,
    /// By clipboard.
    pub copy: GnomeCopyOutPolicy,
    /// Why.
    pub rule: GnomeRule,
}

/// Facts beside a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeUtilityPaneRule {
    /// Whether they are there the first time.
    pub shown_at_first: bool,
    /// By what name it is remembered whether they were there the last time.
    pub remembered_as: &'static str,
    /// What heads them if several things are selected.
    pub several_selected: &'static str,
    /// When there is room for both.
    pub beside_content_when: GnomePlanCondition,
    /// Why.
    pub rule: GnomeRule,
}

/// The values of facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeFactValuesRule {
    /// Whether one that is longer than any tooltip has lost its middle.
    pub without_their_middle_if_longer_than_a_tooltip: bool,
    /// Why.
    pub rule: GnomeRule,
}

/// A list with nothing in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeEmptyListRule {
    /// The page's icon.
    pub icon: &'static str,
    /// What is said of a folder. Of a document the same, with its noun in the place of this one's.
    pub folder: &'static str,
    /// What follows the noun.
    pub is_empty: &'static str,
    /// Why nothing is said if not all was read.
    pub not_all_was_read: GnomeRule,
    /// Why.
    pub rule: GnomeRule,
}

/// Narrowing a list by typing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeFilterRule {
    /// Whether a capital counts.
    pub ignoring_case: bool,
    /// Why it does or does not. It is no node's reason: the search bar has that of [`rule`](Self::rule).
    pub case: GnomeRule,
    /// What is there if nothing is found.
    pub nothing_found: GnomeNodeRule<GnomeNothingFoundPlan>,
    /// The same if not all was read.
    pub nothing_found_in_what_was_read: GnomeNodeRule<PlanTold<GnomeNothingFoundPlan>>,
    /// From where Escape ends it.
    pub escape: GnomeNodeRule<GnomeSearchEscapePlan>,
    /// What it covers and how what it finds is laid out.
    pub found: GnomeNodeRule<GnomeFoundRowsPlan>,
    /// Why it does with the first find what [`found`](Self::found) says.
    pub first_find: GnomeRule,
    /// Why a search bar.
    pub rule: GnomeRule,
}

/// The dialog for settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeSettingsRule {
    /// When a change is taken.
    pub taken: GnomeSettingsTaken,
    /// Whether it can be searched, by how many settings it has: from this many on.
    pub searchable_from: usize,
    /// What a setting says that an administrator has set.
    pub locked: PlanMessage,
    /// What is said if none can be stored.
    pub no_storage: PlanMessage,
    /// How titles and choices are written.
    pub casing: PlanCasing,
    /// The button that chooses a folder, and what stands there without one.
    pub folder: (&'static str, &'static str),
    /// Why.
    pub rule: GnomeRule,
}

/// What a setting can be, without what is particular to one: `SettingType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeSettingKind {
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

/// Which row shows one type of setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeSettingRowRule {
    /// The type.
    pub kind: GnomeSettingKind,
    /// Its row.
    pub row: GnomeSettingRow,
    /// Why.
    pub rule: GnomeRule,
}

/// The rows there are, without what they say: `GnomeSettingControl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeSettingRow {
    /// `AdwSwitchRow`.
    Switch,
    /// `AdwComboRow`.
    Combo,
    /// `AdwSpinRow`.
    Spin,
    /// `AdwEntryRow`.
    Entry,
    /// `AdwActionRow` with a button.
    Folder,
}

/// The kinds of value a person can be asked for: `ParamType` without what is
/// particular to one parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeAskedValue {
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
pub struct GnomeGatheringRule {
    /// The kind of value.
    pub asked: GnomeAskedValue,
    /// How.
    pub by: GnomeGatheringMeans,
    /// Why.
    pub rule: GnomeRule,
}

/// The ways of asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeGatheringMeans {
    /// A `GtkFileDialog` of its own.
    FileDialog {
        /// Which call.
        mode: GnomeFileDialogMode,
        /// Its accepting button; `None` for the operation's verb, or the word of the action's role.
        accept: Option<&'static str>,
    },
    /// A row in a dialog of rows.
    Row {
        /// Which row.
        control: GnomeFormControl,
        /// How its label is written.
        casing: PlanCasing,
    },
    /// Not at all: GNOME has no idiom for it.
    NoIdiom,
}

/// What precedes something destructive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeConsequenceRule {
    /// Whether it can be got back, and how.
    pub reversal: OperationReversal,
    /// What the dialog says it costs; `None` if there is no dialog.
    pub asks: Option<&'static str>,
    /// Why.
    pub rule: GnomeRule,
}

/// What a choice of a question becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeChoiceRule {
    /// What it means.
    pub role: QuestionChoiceRole,
    /// How it looks.
    pub appearance: GnomeResponseAppearance,
    /// Whether Return may choose it.
    pub may_be_default: bool,
}

/// How folders are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeHierarchyRule {
    /// Like this.
    pub shows: GnomeCollectionExtent,
    /// Why.
    pub rule: GnomeRule,
}

/// Where jobs show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeJobRule {
    /// While a window of the document is open.
    pub with_window: GnomeRuleTable<GnomeJobSurface>,
    /// While none is.
    pub without_window: GnomeRuleTable<GnomeJobSurface>,
    /// The header bar's button for them.
    pub button: GnomeControlRule,
    /// What one job is called, what several are, and what is said of one that waits.
    pub words: GnomeJobWordsRule,
    /// How it is said that one has ended.
    pub ended: GnomeJobEndingWords,
    /// What the line in its row says, of several things that are true of it. The resolver puts it into [`row`](Self::row), which has none here.
    pub line: GnomeRuleTable<GnomeJobLineRule>,
    /// One of them in a list.
    pub row: GnomeNodeRule<GnomeJobRowPlan>,
    /// What is said in the app of one that has ended.
    pub toast: GnomeNodeRule<GnomeJobToastPlan>,
    /// What is said of one that failed, or left something behind.
    pub not_done: GnomeNodeRule<GnomeJobNotDonePlan>,
    /// Which things were not done as asked.
    pub report: GnomeNodeRule<GnomeJobReportPlan>,
    /// What an earlier run left behind.
    pub leftover: GnomeNodeRule<GnomeLeftoverRowPlan>,
    /// The notifications.
    pub notification: GnomeNodeRule<GnomeJobNotificationPlan>,
    /// The window where a notification does not last.
    pub window: GnomeNodeRule<GnomeJobsWindowPlan>,
    /// What the session is kept from meanwhile.
    pub inhibit: GnomeNodeRule<GnomeJobInhibitPlan>,
}

/// What the line of a job does with one thing that can be true of it. The table's order is the line's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeJobLineRule {
    /// Which.
    pub circumstance: JobCircumstance,
    /// Told, or not.
    pub answer: PlanJobLineAnswer,
    /// Why, and why there.
    pub rule: GnomeRule,
}

/// What jobs are called, with the arguments of
/// [`GnomeJobPresentationPlan`](diogenes_plan::gnome::GnomeJobPresentationPlan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeJobWordsRule {
    /// One.
    pub one: &'static str,
    /// Several.
    pub several: &'static str,
    /// One that waits for an answer.
    pub waiting: &'static str,
    /// Why.
    pub rule: GnomeRule,
}

/// How a running job asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeJobQuestionRules {
    /// About a name that is taken.
    pub name_taken: GnomeNodeRule<GnomeNameTakenPlan>,
    /// The same where a folder has the name.
    pub name_taken_by_a_folder: GnomeNodeRule<GnomeNameTakenByAFolderPlan>,
    /// For a password.
    pub password: GnomeNodeRule<GnomeJobPasswordPlan>,
    /// About an entry that could not be done.
    pub entry_failed: GnomeNodeRule<GnomeEntryFailedPlan>,
    /// About doing it at all.
    pub go_ahead: GnomeNodeRule<GnomeGoAheadPlan>,
    /// What a person's request to close the window comes to meanwhile.
    pub window_asked_to_close: GnomeNodeRule<GnomeWindowAskedToClosePlan>,
}

/// A piece of the plan that nothing in a definition has a say in, as it goes there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeNodeRule<Node> {
    /// The piece. Its `because` is that of the rule.
    pub node: Node,
    /// Why.
    pub rule: GnomeRule,
}

/// Sorting a list by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeSortingRule {
    /// By which columns.
    pub offer: PlannedSortOffer,
    /// What the submenu is called, and the letter that it would like.
    pub words: (&'static str, char),
    /// What the two directions are called.
    pub ascending: &'static str,
    /// The other.
    pub descending: &'static str,
    /// What becomes of an item whose column is not there.
    pub when_not_there: GnomeWhenDisabled,
    /// Why.
    pub rule: GnomeRule,
}

/// The dialog in which columns are chosen (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeColumnChooserRule {
    /// What it is called, and the letter that its command would like.
    pub words: (&'static str, char),
    /// The button that moves a column up.
    pub move_up: &'static str,
    /// The button that moves it down.
    pub move_down: &'static str,
    /// Why.
    pub rule: GnomeRule,
}

/// What is kept of a person's columns (0056 section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomeColumnMemoryRule {
    /// Whether how wide they are is.
    pub widths: PlannedWidthMemory,
    /// The button that puts all of it back.
    pub reset: &'static str,
    /// Why.
    pub rule: GnomeRule,
}

impl GnomeIdiomRules {
    /// Every row, whatever its table: what a check of the citations goes through.
    pub fn every_rule(&self) -> Vec<GnomeRule> {
        // Without `..`, so that a new field cannot be left out.
        let Self {
            roles, named_action, icons, contexts, taken_shortcuts, no_alt_shortcuts, wording, catalog,
            header, header_icons, header_search, header_title, primary_menu_button,
            primary_menu, menu_new_window_first, menu_by_group, groups, menu_omits, menu_tail, menu_leaves_out_selection, menu_when_disabled,
            context_menu, context_activation_first, context_by_relevance, context_destructive_last, shortcuts_dialog, list_keys,
            browser_window, fact_sheet_window, fact_sheet_subtitle: _, housing, dialog_header, empty_start,
            collection, hierarchy, activation, selection, list_tab, columns, column_widths: _, column_width, sorting, column_chooser, column_memory, entry_transfer,
            location, empty_list, filter, detail_in_browser, detail_in_fact_sheet, fact_values, placeholder, placeholder_way_out, unreadable, way_past, in_doubt, notice,
            gathering, open_lists_documents, consequences, choices: _, question, jobs, job_questions, quit_with_jobs, refusals, settings, setting_rows, row_in_doubt, spelled_name, setting_roles, setting_default_as_declared, name_order, automation,
        } = self;

        let mut every = vec![
            *named_action, taken_shortcuts.rule, *no_alt_shortcuts,
            wording.headings.1, wording.ellipsis, wording.access_keys, wording.no_final_stop,
            *header_icons, *header_search, *header_title, primary_menu_button.rule,
            *primary_menu, *menu_new_window_first, *menu_by_group, menu_omits.rule, menu_tail.rule, *menu_leaves_out_selection, menu_when_disabled.rule,
            *context_menu, *context_activation_first, *context_by_relevance, *context_destructive_last, *shortcuts_dialog,
            browser_window.rule, fact_sheet_window.rule, *dialog_header, *empty_start,
            *collection, hierarchy.rule, activation.rule, selection.rule, list_tab.rule, *column_width, sorting.rule, column_chooser.rule, column_memory.rule, entry_transfer.rule,
            *location, empty_list.rule, empty_list.not_all_was_read, filter.rule, filter.case, filter.nothing_found.rule, filter.nothing_found_in_what_was_read.rule, filter.escape.rule, filter.found.rule, filter.first_find, settings.rule, row_in_doubt.rule, spelled_name.rule, detail_in_browser.rule, *detail_in_fact_sheet, fact_values.rule, *placeholder, *placeholder_way_out, unreadable.rule, *way_past, *in_doubt, *notice,
            *open_lists_documents, *question, jobs.button.rule, *automation,
            jobs.words.rule, jobs.row.rule, jobs.toast.rule, jobs.report.rule, jobs.leftover.rule, jobs.notification.rule, jobs.window.rule, jobs.inhibit.rule,
            job_questions.name_taken.rule, job_questions.name_taken_by_a_folder.rule, job_questions.password.rule, job_questions.entry_failed.rule, job_questions.go_ahead.rule, job_questions.window_asked_to_close.rule, refusals.rule, *setting_default_as_declared, name_order.rule,
        ];
        every.extend(list_keys.iter().map(|row| row.rule));
        every.extend(jobs.line.iter().map(|row| row.rule));
        every.extend(quit_with_jobs.iter().map(|asks| asks.rule));
        every.extend(roles.iter().map(|row| row.rule));
        every.extend(icons.iter().map(|row| row.rule));
        every.extend(contexts.iter().map(|row| row.rule));
        every.extend(catalog.iter().map(|row| row.rule));
        every.extend(header.iter().map(|row| row.rule));
        every.extend(groups.iter().map(|row| row.rule));
        every.extend(housing.iter().map(|row| row.rule));
        every.extend(columns.iter().map(|row| row.rule));
        every.extend(gathering.iter().map(|row| row.rule));
        every.extend(consequences.iter().map(|row| row.rule));
        every.extend(setting_roles.iter().map(|row| row.rule));
        every.extend(setting_rows.iter().map(|row| row.rule));

        // Several rows of one table may be one rule: every icon is.
        let mut distinct: Vec<GnomeRule> = Vec::new();
        for rule in every {
            if !distinct.contains(&rule) {
                distinct.push(rule);
            }
        }
        distinct
    }
}
