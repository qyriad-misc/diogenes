//! The shape of the rule tables. What is in them is in `standard.rs`.

use std::borrow::Cow;

use diogenes_plan::kde::{
    KdeActionEffect, KdeActivationGesture, KdeCatalogActionMaker, KdeCollectionExtent, KdeColumnWidth, KdeCurrentRowReveal, KdeFactValueLines, KdeFactValuePlace, KdeFileDialogMode, KdeFolderOnTheWay, KdeFormControl, KdeGuiItem, KdeJobEndingsPlan, KdeJobMakingFoldersWords, KdeJobQuestionCancel, KdeJobSurface, KdeMessageType,
    KdeMergePoint, KdeOutwardArrowOnOpenFolder, KdePageDialogFace, KdeRowInDoubtPlan, KdeSpelledNamePlan, KdeSettingNotWrittenPlan, KdeSettingsTaken, KdeSetupGuiOptions, KdeStandardAction, KdeTabMenuItem, KdeScrollStep, KdeTextElide, KdeToolBarPriority, KdeViewPlaceholderPlan, KdeMenuButton, KdeKeySequence, KdeNotDonePlan,
};
use diogenes_plan::{Because, DocumentPlacementPlan, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanMessage, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{JobCircumstance, CellValueType, DocumentWindowSharing, ParamConstant};

/// What every row has: a name, what it says, and what shows that KDE does this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeRule {
    /// `kde.<surface>.<rule>`.
    pub id: IdiomRuleId,
    /// What KDE does, in one sentence for somebody who has not read the tables. It is
    /// what `cargo xtask plan --explain` answers "why is this here?" with. A row's
    /// fields decide; this says what they come to, and changes with them.
    pub states: &'static str,
    /// A URL, a section of a `docs/research` or `docs/decisions` file, or "verified
    /// by experiment: …". A row that nothing was found for begins with
    /// [`NO_SOURCE`](Self::NO_SOURCE) and says what it follows instead.
    pub cites: &'static str,
}

impl KdeRule {
    /// How the citation of a row begins for which no source was found.
    pub const NO_SOURCE: &'static str = "no source found; ";

    /// A row's name, statement and citation.
    pub const fn new(id: &'static str, states: &'static str, cites: &'static str) -> Self {
        Self { id: IdiomRuleId(id), states, cites }
    }

    /// Whether something shows it, or it is our own choice.
    ///
    /// What Ark or Dolphin does is a source here, and not a makeshift: the owner
    /// named those two as what "KDE" means, and the guidelines are written for
    /// Kirigami and silent about most of this.
    pub fn is_sourced(&self) -> bool {
        !self.cites.starts_with(Self::NO_SOURCE)
    }

    /// The reason on a node that this row decided.
    pub const fn because(&self) -> Because {
        Because::Rule { rule: self.id, cites: self.cites }
    }
}

/// A table: borrowed in [`KdeIdiomRules::STANDARD`], owned where a caller has
/// altered it.
pub type KdeRuleTable<Row> = Cow<'static, [Row]>;

/// Every rule KDE Plasma's resolver applies, as data (0001 D3.1).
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
pub struct KdeIdiomRules {
    /// Which of KDE's own actions each role is.
    pub roles: KdeRuleTable<KdeRoleRule>,
    /// What removes something is another action where it can be got back.
    pub delete_to_trash: KdeRule,
    /// An action the app names.
    pub named_action: KdeRule,
    /// Which icon conveys each intent.
    pub icons: KdeRuleTable<KdeIconRule>,
    /// Keys that mean something else in every KDE app, and so are not given to an
    /// app's own action whatever its author had in mind.
    pub taken_shortcuts: KdeTakenShortcutsRule,
    /// A function key alone is not a shortcut to give away.
    pub no_bare_function_keys: KdeRule,
    /// Two actions do the same, one to everything and one to what is selected, and an author gave
    /// the first some keys. Then the second has these, and does the first while nothing is
    /// selected; the first has them with Shift, if those are free. `None`: the keys are the
    /// first one's, whatever is selected.
    pub selection_else_everything: Option<KdeRule>,
    /// How labels are written.
    pub wording: KdeWordingRules,

    /// The commands KDE supplies, and the ones it could and does not.
    pub catalog: KdeRuleTable<KdeCatalogRule>,

    /// What KXmlGui's own file places, and where.
    pub standards: KdeStandardsFile,
    /// Which menu a group is in, by what it is about.
    pub groups: KdeRuleTable<KdeGroupRule>,
    /// A group's own menu may not have the title of a standard one. It is then
    /// where a group without a noun is.
    pub own_title_is_taken: KdeRule,
    /// Several groups in one menu are kept apart by a line.
    pub groups_apart: KdeRule,

    /// What a prominence is worth on the main toolbar.
    pub tool_bar: KdeRuleTable<KdeProminenceRule>,
    /// An action that would be there as an icon alone, and whose icon another has: it
    /// drops down from that one, or has its text if there is none to drop from.
    pub tool_bar_twins: KdeRule,
    /// What is done to the selection comes after the rest, set off.
    pub tool_bar_selection: KdeRule,
    /// The hamburger button is the last thing on the toolbar, at the far end.
    pub tool_bar_hamburger: KdeRule,
    /// What the hamburger button opens.
    pub hamburger_menu: KdeHamburgerRule,

    /// A list has a context menu, if there is anything to do with what is selected.
    pub context_menu: KdeRule,
    /// Opening comes first, by itself.
    pub context_activation_first: KdeRule,
    /// The rest is in the definition's order.
    pub context_by_relevance: KdeRule,

    /// What `setupGUI` is told.
    pub setup_gui: KdeSetupGuiRule,
    /// Whether the menu bar is there before the user has said.
    pub menu_bar_at_first: KdeMenuBarRule,
    /// The window of a browser scene.
    pub browser_window: KdeWindowRule,
    /// The window of a fact sheet scene: a dialog.
    pub fact_sheet_window: KdeWindowRule,
    /// How the window of a document houses it, by whether documents may share one.
    pub housing: KdeRuleTable<KdeHousingRule>,
    /// What that dialog is called.
    pub dialog_title: KdeRule,
    /// That it says which document it is about, where it is called "Properties".
    pub dialog_names_its_document: KdeRule,
    /// Which window shows when there is nothing to open.
    pub empty_start: KdeRule,

    /// A collection is a `QTreeView`.
    pub collection: KdeRule,
    /// How one that has folders shows them.
    pub hierarchy: KdeHierarchyRule,
    /// Which gesture opens an item.
    pub activation: KdeActivationRule,
    /// What becomes of a column, by how much it matters and what it holds.
    pub columns: KdeRuleTable<KdeColumnRule>,
    /// How wide a column is, by what it holds, unless its standing has said so.
    pub column_widths: KdeRuleTable<KdeColumnWidthRule>,
    /// Where those widths are from.
    pub column_width: KdeRule,
    /// Sorting by commands, for whoever has no pointer for the header.
    pub sorting: KdeSortingRule,
    /// What the two directions are called, by what a column holds.
    pub sort_words: KdeRuleTable<KdeSortWordsRule>,
    /// Choosing columns, likewise.
    pub column_choice: KdeColumnChoiceRule,
    /// What is kept of the columns that somebody chose.
    pub column_memory: KdeColumnMemoryRule,
    /// Where a text is cut that has no room.
    pub elides: KdeElideRule,
    /// By how much a list is scrolled.
    pub scrolls: KdeScrollRule,
    /// What of the current row is brought into view sideways.
    pub reveals: KdeRevealRule,
    /// What the key does that leads out of an open folder.
    pub outward_arrow: KdeOutwardArrowRule,
    /// Whether a folder that is alone at the top of a tree is opened, and why.
    pub opens_a_lone_folder: (bool, KdeRule),
    /// A document with nothing in it.
    pub empty: KdeEmptyViewRule,
    /// How a row says that it is in doubt.
    pub row_in_doubt: KdeNodeRule<KdeRowInDoubtPlan>,
    /// How a row says what is hidden in its name.
    pub spelled_name: KdeNodeRule<KdeSpelledNamePlan>,
    /// Where in a hierarchy the view is.
    pub location: KdeRule,
    /// Narrowing the list by typing.
    pub filter: KdeFilterRule,
    /// Facts beside a list.
    pub detail_in_browser: KdePanelRule,
    /// Facts by themselves.
    pub detail_in_fact_sheet: KdeFactFormRule,
    /// What stands in for a list that is not there.
    pub placeholder: KdePlaceholderRule,
    /// A document that could not be read.
    pub unreadable: KdeRule,
    /// The button that opens it all the same.
    pub way_past: KdeRule,
    /// Contents that other programs may show differently.
    pub in_doubt: KdeNoticeRule,
    /// A lasting condition.
    pub notice: KdeNoticeRule,

    /// How each kind of parameter is asked for.
    pub gathering: KdeRuleTable<KdeGatheringRule>,
    /// Everything an action asks is asked at once.
    pub one_dialog: KdeRule,
    /// A file dialog for "Open" lists the app's documents, and any other lists
    /// everything.
    pub open_lists_documents: KdeRule,
    /// A folder dialog says on its button what will be done there.
    pub destination_named_after_action: KdeRule,
    /// Whether somebody is asked before something is destroyed.
    pub consequences: KdeRuleTable<KdeConsequenceRule>,
    /// The order in which the choices of a question take its buttons.
    pub choices: KdeRuleTable<KdeChoiceRule>,
    /// How a question is laid out.
    pub question: KdeRule,

    /// Where a job shows.
    pub jobs: KdeJobRule,
    /// How a job's own questions are put.
    pub job_questions: KdeJobQuestionRules,
    /// What a job says, of several things that are true of it.
    pub job_line: KdeRuleTable<KdeJobLineRule>,
    /// What one says that takes back what came to nothing.
    pub cleaning_up: &'static str,
    /// What one says that has to wait before it begins.
    pub queued: KdeJobQueuedRule,
    /// What one says that makes its folders.
    pub making_folders: KdeNodeRule<KdeJobMakingFoldersWords>,
    /// What is said when one has ended. The rules of its message, its report and of what was left behind are those of the
    /// nodes in it.
    pub job_endings: KdeJobEndingsRule,
    /// What a box is called that says that something was not done.
    pub not_done: KdeNodeRule<KdeNotDonePlan>,
    /// Where its notes go.
    pub log: KdeRule,
    /// How it is said that something was not done.
    pub refusals: KdeRefusalsRule,
    /// How settings are shown.
    pub settings: KdeSettingsRule,
    /// What sets each type of setting.
    pub setting_controls: KdeRuleTable<KdeSettingControlRule>,
    /// What a setting is until somebody sets it that stands for a habit people here may have.
    pub setting_roles: KdeRuleTable<KdeSettingRoleRule>,
    /// What a setting is until somebody sets it, where nothing says otherwise.
    pub setting_default_as_declared: KdeRule,
    /// What is asked before the app ends with jobs undone, if some action ends it.
    pub quit_with_jobs: KdeQuitWithJobsRule,
    /// What is asked of whoever quits the app over D-Bus.
    pub quit_from_outside: KdeQuitFromOutsideRule,
    /// What scripts call things.
    pub automation: KdeRule,
}

/// What a standard role is on KDE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeRoleRule {
    /// The role.
    pub role: StandardActionRole,
    /// Who makes it, and so who names, draws and binds it.
    pub is: KdeRoleAction,
    /// The role's verb by itself, for the title of a dialog it opens and for the
    /// question asked before it.
    pub verb: &'static str,
    /// What it does where the definition leaves that to the role. `None`: the role has no
    /// effect of its own, or the resolver has to find what it acts on (Find, Select All).
    pub effect: Option<KdeActionEffect>,
    /// What is said of it instead of KDE's own words, where those would be untrue.
    pub description: Option<&'static str>,
    /// Why.
    pub rule: KdeRule,
}

/// Who makes the action of a standard role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeRoleAction {
    /// `KStandardAction::create`.
    KStandardAction(KdeStandardAction),
    /// `KHelpMenu`, under this name.
    HelpMenu(&'static str),
    /// KDE has no such action. It is one of ours, with what KDE's apps give it.
    Ours {
        /// What it is called.
        words: &'static str,
        /// The letter that invokes it.
        access_key: char,
        /// Its icon.
        icon: &'static str,
        /// Its shortcuts.
        shortcuts: &'static [&'static str],
    },
}

/// The name `KStandardAction` gives an action (`KStandardAction::name`). It is a
/// fact and not a choice, so it is no row; `ui_standards.rc` places by it.
pub const fn standard_action_name(action: KdeStandardAction) -> &'static str {
    match action {
        KdeStandardAction::New => "file_new",
        KdeStandardAction::Open => "file_open",
        KdeStandardAction::OpenRecent => "file_open_recent",
        KdeStandardAction::Close => "file_close",
        KdeStandardAction::Quit => "file_quit",
        KdeStandardAction::Cut => "edit_cut",
        KdeStandardAction::Copy => "edit_copy",
        KdeStandardAction::Paste => "edit_paste",
        KdeStandardAction::SelectAll => "edit_select_all",
        KdeStandardAction::Find => "edit_find",
        KdeStandardAction::ShowMenubar => "options_show_menubar",
        KdeStandardAction::Preferences => "options_configure",
        KdeStandardAction::HelpContents => "help_contents",
        KdeStandardAction::DeleteFile => "deletefile",
        KdeStandardAction::RenameFile => "renamefile",
        KdeStandardAction::MoveToTrash => "movetotrash",
        KdeStandardAction::HamburgerMenu => "hamburger_menu",
    }
}

/// What an icon intent is on KDE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeIconRule {
    /// The intent.
    pub intent: SemanticIcon,
    /// The icon's name in the theme.
    pub icon: &'static str,
    /// Why.
    pub rule: KdeRule,
}

/// Keys that are spoken for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeTakenShortcutsRule {
    /// The keys, as [`KdeKeySequence`](diogenes_plan::kde::KdeKeySequence) writes
    /// them, and what `KStandardShortcut` calls what they do.
    pub taken: KdeRuleTable<(&'static str, &'static str)>,
    /// Why.
    pub rule: KdeRule,
}

/// How things are worded. These rows speak for every label, and none of them is a
/// node's `because`: the plan states the outcome in the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeWordingRules {
    /// Commands, menus, column headers, titles and buttons are written like this.
    pub titles: (PlanCasing, KdeRule),
    /// What stands in front of a control, and what stands in an empty view, is
    /// written like this.
    pub labels: (PlanCasing, KdeRule),
    /// A command that always needs an answer before it is done ends in "…".
    pub ellipsis: KdeRule,
    /// An author's access key is passed on, and the toolkit finds the others.
    pub access_keys: KdeRule,
}

/// A command that KDE has and nobody declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeCatalogRule {
    /// Its name in the collection.
    pub name: &'static str,
    /// Who makes it.
    pub made_by: KdeCatalogActionMaker,
    /// What it does, where its maker does not already see to that.
    pub effect: KdeActionEffect,
    /// Where our file puts it. `None`: KDE's own puts it somewhere, or it is in no menu.
    pub in_menu: Option<KdeCatalogPlace>,
    /// KDE's own action that has its default shortcuts instead, where there is one.
    pub yields_keys_to: Option<KdeStandardAction>,
    /// When there is one, unless a declared action has that name.
    pub supplied: KdeCatalogOccasion,
    /// Why.
    pub rule: KdeRule,
}

/// A place in KDE's menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeCatalogPlace {
    /// The standard menu, by its `name`.
    pub menu: &'static str,
    /// Where in it. `None`: after the app's own entries.
    pub at: Option<KdeMergePoint>,
    /// Whether it is about something else than what stands before it there, and so has a line above it.
    pub begins_a_group: bool,
}

/// When there is a command that nobody declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeCatalogOccasion {
    /// In every window with menus.
    Always,
    /// If the app says where its bugs are reported.
    WithAnIssueTracker,
    /// If documents can be tabs of a window.
    WithTabs,
    /// If facts are shown beside a list.
    WithAnInfoPanel,
    /// Never: only if it is declared. No standard row says so; it is for a caller who
    /// wants less than KDE supplies, such as an app that, like Ark, has no Close.
    OnlyIfDeclared,
}

/// `ui_standards.rc`, as far as it is about the containers our actions go in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeStandardsFile {
    /// Its menus, in the order of the menu bar.
    pub menus: KdeRuleTable<KdeStandardContainer>,
    /// The menu in front of which it lets an app put menus of its own: the unnamed
    /// `<MergeLocal/>` of its `<MenuBar>`.
    pub own_menus_before: &'static str,
    /// Its `mainToolBar`.
    pub tool_bar: KdeStandardContainer,
    /// That a standard action is where this file puts it.
    pub placed: KdeRule,
}

/// A `<Menu>` or `<ToolBar>` of `ui_standards.rc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeStandardContainer {
    /// Its `name`.
    pub name: &'static str,
    /// Its title, without the marker of the access key.
    pub title: &'static str,
    /// What is in it. Named `<MergeLocal>`s that we do not use are left out.
    pub entries: &'static [KdeStandardEntry],
}

/// What a container of `ui_standards.rc` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeStandardEntry {
    /// `<Action name="…"/>`: there if the window's collection has one of that name.
    Action(&'static str),
    /// `<Separator/>`: there if something is on both sides of it.
    Separator,
    /// The unnamed `<MergeLocal/>`: where the app's own entries go.
    OwnEntries,
    /// A named one, for what of ours belongs there.
    OwnEntriesAt(KdeMergePoint),
}

/// Which menu a group is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeGroupRule {
    /// What the group is about.
    pub about: ActionGroupAbout,
    /// The standard menu for that, by its `name`.
    pub menu: &'static str,
    /// Whether it has a menu of its own instead, titled with its noun, if it has a
    /// noun.
    pub own_menu_if_noun: bool,
    /// Why it is in the standard menu.
    pub rule: KdeRule,
    /// Why it has its own.
    pub own_menu: KdeRule,
}

/// What a prominence is worth on the main toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeProminenceRule {
    /// The prominence.
    pub prominence: ActionProminence,
    /// Its priority there; `None` if it is not there on our account.
    pub on_tool_bar: Option<KdeToolBarPriority>,
    /// Why.
    pub rule: KdeRule,
}

/// What is in the hamburger menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeHamburgerRule {
    /// After what matters and the app's own menus: these menus of the menu bar, if
    /// they are there.
    pub standard_menus: KdeRuleTable<&'static str>,
    /// What does not belong there however much it matters.
    pub omits: KdeRuleTable<StandardActionRole>,
    /// Why.
    pub rule: KdeRule,
}

/// What `setupGUI` is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeSetupGuiRule {
    /// Its first argument.
    pub options: KdeSetupGuiOptions,
    /// Why.
    pub rule: KdeRule,
}

/// Whether the menu bar is there at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeMenuBarRule {
    /// Whether it is.
    pub is_visible: bool,
    /// Why.
    pub rule: KdeRule,
}

/// A window and its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeWindowRule {
    /// Its width at first.
    pub width: u32,
    /// Its height at first.
    pub height: u32,
    /// Why.
    pub rule: KdeRule,
}

/// How the window of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeHousingRule {
    /// What the definition says of the documents.
    pub sharing: DocumentWindowSharing,
    /// How they share a window. `None`: each has one of its own.
    pub tabs: Option<KdeTabsRule>,
    /// Why.
    pub rule: KdeRule,
}

/// Documents that are tabs of a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeTabsRule {
    /// Where a new document goes.
    pub placement: DocumentPlacementPlan,
    /// The command of the [catalog](KdeIdiomRules::catalog) that makes a tab a window.
    pub detach: &'static str,
    /// The one that makes windows tabs.
    pub merge_all: &'static str,
    /// The menu of a tab.
    pub tab_menu: Cow<'static, [KdeTabMenuItem]>,
    /// How names stand on them.
    pub names: KdeTabNamesRule,
    /// What is asked before several go at once, if anything is.
    pub before_closing_several: Option<KdeClosingSeveralRule>,
}

/// What is on a tab of a document's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeTabNamesRule {
    /// At most so many characters.
    pub longest: u32,
    /// Where it is cut.
    pub elides: KdeTextElide,
    /// Whether KDE makes an access key of it.
    pub have_access_keys: bool,
    /// Why.
    pub rule: KdeRule,
}

/// The question before a window closes with several tabs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeClosingSeveralRule {
    /// Its title.
    pub title: &'static str,
    /// What it says.
    pub message: &'static str,
    /// The button that closes them all.
    pub close_window: KdeGuiItem,
    /// The button that closes the current one.
    pub close_tab: KdeGuiItem,
    /// The box that has it not asked again.
    pub do_not_ask_again: &'static str,
    /// What KDE keeps that as.
    pub remembered_as: &'static str,
    /// Why.
    pub rule: KdeRule,
}

/// How folders are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeHierarchyRule {
    /// Like this.
    pub shows: KdeCollectionExtent,
    /// Why.
    pub rule: KdeRule,
}

/// The gesture that opens an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeActivationRule {
    /// The gesture.
    pub gesture: KdeActivationGesture,
    /// Why.
    pub rule: KdeRule,
}

/// What a column's standing, and what it holds, make of it. The first row that fits both is the one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeColumnRule {
    /// The standing.
    pub standing: ColumnStanding,
    /// What it holds. `None`: anything.
    pub value: Option<CellValueType>,
    /// How wide it is. `None`: as wide as the kind of value in it asks for ([`KdeColumnWidthRule`]).
    pub width: Option<KdeColumnWidth>,
    /// Whether it has the item's icon.
    pub shows_icon: bool,
    /// Whether it is there at first.
    pub initially_visible: bool,
    /// Why.
    pub rule: KdeRule,
}

/// How wide a column of such values is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeColumnWidthRule {
    /// The kind of value.
    pub value: CellValueType,
    /// The width.
    pub width: KdeColumnWidth,
}

/// Where a text is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeElideRule {
    /// There.
    pub elides: KdeTextElide,
    /// Why.
    pub rule: KdeRule,
}

/// By how much a list is scrolled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeScrollRule {
    /// By this.
    pub by: KdeScrollStep,
    /// Why.
    pub rule: KdeRule,
}

/// What a list scrolls to sideways, as somebody goes through it with keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeRevealRule {
    /// This.
    pub reveals: KdeCurrentRowReveal,
    /// Why.
    pub rule: KdeRule,
}

/// What the arrow does that leads out of an open folder: Left, and Right in a list that reads from right to left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeOutwardArrowRule {
    /// On that folder, this.
    pub on_open_folder: KdeOutwardArrowOnOpenFolder,
    /// Why.
    pub rule: KdeRule,
}

/// What an empty view says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeEmptyViewRule {
    /// What follows the noun of the document.
    pub is_empty: &'static str,
    /// The noun, if the document has none.
    pub noun: &'static str,
    /// Why nothing is said of a folder.
    pub folder: KdeRule,
    /// Why nothing is said if not all was read.
    pub not_all_was_read: KdeRule,
    /// Why.
    pub rule: KdeRule,
}

/// The line one types in to narrow a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeFilterRule {
    /// Its placeholder text.
    pub placeholder: &'static str,
    /// What the button is called that closes it.
    pub close: &'static str,
    /// The keys that lead from it to the list, beside Return.
    pub leads_to_the_view: Cow<'static, [KdeKeySequence]>,
    /// Why these. It is no node's reason: the line has that of [`rule`](Self::rule).
    pub keys: KdeRule,
    /// Whether a capital counts.
    pub ignoring_case: bool,
    /// Why it does or does not. It is no node's reason: the line has that of [`rule`](Self::rule).
    pub case: KdeRule,
    /// Up to how many rows the folders with something in them that was found are opened. `None`: never.
    pub opens_folders_up_to: Option<u32>,
    /// Why, or why not. No node's reason either.
    pub folders: KdeRule,
    /// What a folder on the way to it stands for, in a tree.
    pub partly_shown: KdePartlyShownRule,
    /// What is there if nothing is found.
    pub nothing_found: KdeNodeRule<KdeViewPlaceholderPlan>,
    /// The same if not all was read.
    pub nothing_found_in_what_was_read: KdeNodeRule<PlanTold<KdeViewPlaceholderPlan>>,
    /// Why.
    pub rule: KdeRule,
}

/// What a folder stands for that is only on the way to what was found, and how its row says how much of it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdePartlyShownRule {
    /// What somebody gets who selects it.
    pub stands_for: KdeFolderOnTheWay,
    /// The words.
    pub text: PlanMessage,
    /// The same of a folder with one file, of which then none is shown.
    pub text_of_one: PlanMessage,
    /// What is seen of it in the list.
    pub in_a_cell: KdeFilesNotShownRule,
    /// Why.
    pub rule: KdeRule,
}

/// How a cell says how many files come along that are not shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeFilesNotShownRule {
    /// It is the cell of the first column with such a value that is offered.
    pub in_the_column_of: CellValueType,
    /// What is in it.
    pub text: PlanMessage,
    /// Why.
    pub rule: KdeRule,
}

/// Facts beside a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdePanelRule {
    /// The panel's title.
    pub title: &'static str,
    /// Whether it is there the first time.
    pub shown_at_first: bool,
    /// Why, or why not. It is no node's reason: the panel has that of [`rule`](Self::rule).
    pub at_first: KdeRule,
    /// How wide it is then, in characters.
    pub characters_at_first: u32,
    /// How large the icon above the facts is.
    pub icon_size: u32,
    /// What heads them if several things are selected.
    pub several_selected: &'static str,
    /// And the icon then.
    pub icon_of_several: &'static str,
    /// How the value of one stands in it.
    pub values: KdeFactValueLines,
    /// And of the name: the fact that is called as the column is that says which row is what.
    pub name: KdeFactValueLines,
    /// Why these. No node's reason either.
    pub lines: KdeRule,
    /// How a fact stands that is another form of the name.
    pub other_form_of_the_name: KdeOtherFormRule,
    /// Why.
    pub rule: KdeRule,
}

/// A fact beside a list that says the name again, in another form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeOtherFormRule {
    /// How its value stands.
    pub value: KdeFactValueLines,
    /// And where.
    pub place: KdeFactValuePlace,
    /// Why. No node's reason either.
    pub rule: KdeRule,
}

/// Facts by themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeFactFormRule {
    /// How the value of one stands there.
    pub values: KdeFactValueLines,
    /// Why.
    pub rule: KdeRule,
}

/// The dialog for settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeSettingsRule {
    /// When a change is taken.
    pub taken: KdeSettingsTaken,
    /// How its pages are chosen between.
    pub face: KdePageDialogFace,
    /// Whether it has a button for the handbook.
    pub has_help: bool,
    /// How wide it is at least.
    pub least_width: u32,
    /// The most choices that are all in sight.
    pub radio_buttons_up_to: usize,
    /// What a setting says that an administrator has set.
    pub locked: PlanMessage,
    /// What is said if none can be stored.
    pub no_storage: PlanMessage,
    /// How serious that looks.
    pub no_storage_type: KdeMessageType,
    /// What stands in place of a folder where none is chosen.
    pub no_folder: &'static str,
    /// Why.
    pub rule: KdeRule,
}

/// What a setting can be, without what is particular to one: `SettingType`, with choices told apart by how many there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSettingKind {
    /// Yes or no.
    Flag,
    /// One of so few that all can be in sight.
    FewChoices,
    /// One of more.
    ManyChoices,
    /// A number.
    Number,
    /// A folder.
    Directory,
    /// Some text.
    Text,
}

/// What sets one type of setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeSettingControlRule {
    /// The type.
    pub kind: KdeSettingKind,
    /// What sets it.
    pub by: KdeSettingMeans,
    /// Why.
    pub rule: KdeRule,
}

/// The controls there are, without what they say: `KdeSettingControl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSettingMeans {
    /// `QCheckBox`.
    CheckBox,
    /// `QRadioButton`s.
    RadioButtons,
    /// `QComboBox`.
    ComboBox,
    /// `QSpinBox`.
    SpinBox,
    /// `QLineEdit`.
    LineEdit,
    /// `KUrlRequester`.
    FolderRequester,
}

/// What stands in for content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdePlaceholderRule {
    /// That there is a page, and what is on it.
    pub page: KdeRule,
    /// The button on it.
    pub way_out: KdeRule,
}

/// A lasting condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeNoticeRule {
    /// How serious it looks.
    pub message_type: KdeMessageType,
    /// Whether it can be closed while the condition lasts.
    pub closable: bool,
    /// Why.
    pub rule: KdeRule,
}

/// The kinds of value a person can be asked for: `ParamType` without what is
/// particular to one parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeAskedValue {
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
pub struct KdeGatheringRule {
    /// The kind of value.
    pub asked: KdeAskedValue,
    /// How.
    pub by: KdeGatheringMeans,
    /// Why.
    pub rule: KdeRule,
}

/// The ways of asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeGatheringMeans {
    /// KDE's file dialog, or its file widget where there is more to ask.
    File(KdeFileDialogMode),
    /// A `KPasswordDialog`, or this row where there is more to ask.
    Password(KdeFormControl),
    /// A row in a form.
    Row(KdeFormControl),
    /// Not at all: KDE has no idiom for it.
    NoIdiom,
}

/// What precedes something destructive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeConsequenceRule {
    /// Whether it can be got back, and how.
    pub reversal: OperationReversal,
    /// What the message box says it costs, after its question; `None` if there is
    /// no message box.
    pub asks: Option<&'static str>,
    /// Why.
    pub rule: KdeRule,
}

/// What a choice of a question becomes. The table's order is that in which the
/// choices that go on take the primary and then the secondary button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeChoiceRule {
    /// What it means.
    pub role: QuestionChoiceRole,
    /// Whether KDE words it, with `KStandardGuiItem::cancel()`.
    pub is_worded_by_kde: bool,
    /// Its icon otherwise.
    pub icon: Option<&'static str>,
}

/// Where jobs show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeJobRule {
    /// While a window of the document is open.
    pub with_window: KdeRuleTable<KdeJobSurface>,
    /// While none is.
    pub without_window: KdeRuleTable<KdeJobSurface>,
    /// What is written before the thing it works on, if the definition has no one noun for it.
    pub about: &'static str,
    /// What is written before the folder it writes to.
    pub destination: &'static str,
    /// Whether the tracker shows it at once.
    pub reports_progress_immediately: bool,
    /// Why.
    pub rule: KdeRule,
}

/// How the questions of a running job are put.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeJobQuestionRules {
    /// A name is taken.
    pub name_taken: KdeNameTakenRule,
    /// The dialog's title where a folder has the name, and why it offers less.
    pub name_taken_by_a_folder: (&'static str, KdeRule),
    /// Something is locked.
    pub password: KdeJobPasswordRule,
    /// An entry could not be done.
    pub entry_failed: KdeEntryFailedRule,
    /// So much would be made that somebody should agree first.
    pub go_ahead: KdeGoAheadRule,
    /// What the job says of itself meanwhile.
    pub while_unanswered: &'static str,
}

/// What the line of a job does with one thing that can be true of it. The table's order is the line's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeJobLineRule {
    /// Which.
    pub circumstance: JobCircumstance,
    /// Told, or not.
    pub answer: PlanJobLineAnswer,
    /// Why, and why there.
    pub rule: KdeRule,
}

/// Why a job waits that has not begun. The words are the same on every platform (0034 item 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeJobQueuedRule {
    /// For others that are at work.
    pub at_once: &'static str,
    /// For another that writes to its disk.
    pub same_device: &'static str,
    /// For others that stand still.
    pub unfinished: &'static str,
}

/// A name is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeNameTakenRule {
    /// The dialog's title.
    pub title: &'static str,
    /// That of the box before it, if the last name would not do.
    pub refused_title: &'static str,
    /// What "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why.
    pub rule: KdeRule,
}

/// A password is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeJobPasswordRule {
    /// What the dialog says if an entry is locked: `{item}`, `{worked_on}`.
    pub for_entry: &'static str,
    /// The same if all of it is locked: `{worked_on}`.
    pub for_the_whole: &'static str,
    /// What it says once a password was wrong.
    pub after_a_wrong_one: &'static str,
    /// What "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why.
    pub rule: KdeRule,
}

/// An entry could not be done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeEntryFailedRule {
    /// What "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why.
    pub rule: KdeRule,
}

/// So much would be made that somebody should agree first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeGoAheadRule {
    /// What stands above each of the texts: `{activity}`, `{worked_on}`.
    pub about: &'static str,
    /// What is said about folders that are all counted: `{worked_on}`, `{item_count}`, `{folders}`.
    pub many_folders: KdeGoAheadTexts,
    /// About folders that are counted as they come.
    pub so_far: KdeGoAheadTexts,
    /// About too few bytes: `{destination}`, `{needed}`, `{free}`.
    pub lacks_bytes: KdeGoAheadTexts,
    /// About too few files.
    pub lacks_files: KdeGoAheadTexts,
    /// The button that goes ahead: `{go_on}`, for which the operation has the words.
    pub proceed: &'static str,
    /// Its icon.
    pub icon: &'static str,
    /// What "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why.
    pub rule: KdeRule,
}

/// What the question whether to go ahead says for one reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeGoAheadTexts {
    /// Its title.
    pub title: &'static str,
    /// Its text.
    pub text: &'static str,
    /// Its text where the number that it counts by is 1; `None` if it counts nothing.
    pub of_one: Option<&'static str>,
}

/// What is said of a job's end: the node, and a rule for each piece of it that has a reason of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeJobEndingsRule {
    /// The piece.
    pub node: KdeJobEndingsPlan,
    /// Why it is told at all, and in a box where there is no window.
    pub rule: KdeRule,
    /// Why there is a message in the window.
    pub message: KdeRule,
    /// Why there is a report.
    pub report: KdeRule,
    /// Why somebody is told of what an earlier run left behind.
    pub leftover: KdeRule,
}

/// A piece of the plan that nothing in a definition has a say in, as it goes there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeNodeRule<Node> {
    /// The piece. Its `because`, if it has one, is that of the rule.
    pub node: Node,
    /// Why.
    pub rule: KdeRule,
}

/// The message box about what was not done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeRefusalsRule {
    /// What it says of each: `{name}`, `{message}`.
    pub line: &'static str,
    /// What stands above several.
    pub several: &'static str,
    /// The same of settings that are in force and could not be saved.
    pub settings_not_saved: &'static str,
    /// In place of a message that was written for a programmer.
    pub mistake: &'static str,
    /// Why a setting could not be saved.
    pub setting_not_written: KdeNodeRule<KdeSettingNotWrittenPlan>,
    /// Why.
    pub rule: KdeRule,
}

/// What people on KDE Plasma are used to, of something that they can set in more than one app (0048 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeSettingRoleRule {
    /// The habit.
    pub role: StandardSettingRole,
    /// What it is before anybody sets it. `None`: nothing was found that people here are used to, and the rule says where
    /// it was looked for. What the app declares holds then.
    pub default: Option<ParamConstant>,
    /// Why.
    pub rule: KdeRule,
}

/// The message box before the app ends with jobs undone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeQuitWithJobsRule {
    /// Its title.
    pub title: &'static str,
    /// Its text: `{app}`, `{jobs}`.
    pub text: &'static str,
    /// The button that stops them and quits.
    pub proceed: &'static str,
    /// Its icon.
    pub icon: &'static str,
    /// Why.
    pub rule: KdeRule,
}

/// What a request to quit does that comes over D-Bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeQuitFromOutsideRule {
    /// Whether a window with several tabs asks first.
    pub asks_before_closing_several: bool,
    /// Why.
    pub rule: KdeRule,
}

/// A `KActionMenu` of the View menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeActionMenuWords {
    /// Its name in the collection.
    pub name: &'static str,
    /// Its text.
    pub text: &'static str,
    /// Its icon.
    pub icon: &'static str,
    /// Under what its actions stand in the shortcuts dialog.
    pub category: &'static str,
    /// What opens it on a toolbar.
    pub button: KdeMenuButton,
}

/// Sorting a list by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeSortingRule {
    /// By which columns.
    pub offer: PlannedSortOffer,
    /// The menu.
    pub menu: KdeActionMenuWords,
    /// What the two directions are called while nothing is sorted.
    pub ascending: &'static str,
    /// The other.
    pub descending: &'static str,
    /// Why.
    pub rule: KdeRule,
}

/// What the directions are called for a column of such values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeSortWordsRule {
    /// The kind of value.
    pub value: CellValueType,
    /// The smallest, earliest or alphabetically first at the top.
    pub ascending: &'static str,
    /// The other end.
    pub descending: &'static str,
}

/// Showing columns and putting them away by commands (0056 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeColumnChoiceRule {
    /// The menu.
    pub menu: KdeActionMenuWords,
    /// Why.
    pub rule: KdeRule,
}

/// What is kept of a person's columns (0056 section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeColumnMemoryRule {
    /// Whether how wide they are is.
    pub widths: PlannedWidthMemory,
    /// What puts all of it back.
    pub reset: &'static str,
    /// Why.
    pub rule: KdeRule,
}

impl KdeIdiomRules {
    /// Every row, whatever its table: what a check of the citations goes through.
    pub fn every_rule(&self) -> Vec<KdeRule> {
        // Without `..`, so that a new field cannot be left out.
        let Self {
            roles, delete_to_trash, named_action, icons, taken_shortcuts, no_bare_function_keys, selection_else_everything, wording, catalog,
            standards, groups, own_title_is_taken, groups_apart,
            tool_bar, tool_bar_twins, tool_bar_selection, tool_bar_hamburger, hamburger_menu,
            context_menu, context_activation_first, context_by_relevance,
            setup_gui, menu_bar_at_first, browser_window, fact_sheet_window, housing, dialog_title, dialog_names_its_document, empty_start,
            collection, hierarchy, activation, columns, column_widths: _, column_width, sorting, sort_words: _, column_choice, column_memory, elides, scrolls, reveals, outward_arrow, opens_a_lone_folder, empty, row_in_doubt, spelled_name,
            location, filter, detail_in_browser, detail_in_fact_sheet, placeholder, unreadable, way_past, in_doubt, notice,
            gathering, one_dialog, open_lists_documents, destination_named_after_action, consequences, choices: _, question, jobs, job_questions, job_line, cleaning_up: _, queued: _, making_folders, job_endings, not_done, log, refusals, settings, setting_controls, setting_roles, setting_default_as_declared, quit_with_jobs, quit_from_outside, automation,
        } = self;

        let mut every = vec![
            *delete_to_trash, *named_action, taken_shortcuts.rule, *no_bare_function_keys,
            wording.titles.1, wording.labels.1, wording.ellipsis, wording.access_keys,
            standards.placed, *own_title_is_taken, *groups_apart,
            *tool_bar_twins, *tool_bar_selection, *tool_bar_hamburger, hamburger_menu.rule,
            *context_menu, *context_activation_first, *context_by_relevance,
            setup_gui.rule, menu_bar_at_first.rule, browser_window.rule, fact_sheet_window.rule, *dialog_title, *dialog_names_its_document, *empty_start,
            *collection, hierarchy.rule, activation.rule, *column_width, sorting.rule, column_choice.rule, column_memory.rule, elides.rule, scrolls.rule, reveals.rule, outward_arrow.rule, opens_a_lone_folder.1, empty.rule, empty.folder, empty.not_all_was_read, row_in_doubt.rule, spelled_name.rule,
            *location, filter.rule, filter.keys, filter.case, filter.folders, filter.partly_shown.rule, filter.partly_shown.in_a_cell.rule, filter.nothing_found.rule, filter.nothing_found_in_what_was_read.rule, detail_in_browser.rule, detail_in_browser.at_first, detail_in_browser.lines, detail_in_browser.other_form_of_the_name.rule, detail_in_fact_sheet.rule, placeholder.page, placeholder.way_out, *unreadable, *way_past, in_doubt.rule, notice.rule,
            *one_dialog, *open_lists_documents, *question, jobs.rule, job_questions.name_taken.rule, job_questions.name_taken_by_a_folder.1, job_questions.password.rule, job_questions.entry_failed.rule, job_questions.go_ahead.rule,
            making_folders.rule, job_endings.rule, job_endings.message, job_endings.report, job_endings.leftover, not_done.rule, *log, refusals.rule, refusals.setting_not_written.rule, settings.rule, *setting_default_as_declared, quit_with_jobs.rule, quit_from_outside.rule, *destination_named_after_action, *automation,
        ];
        every.extend(job_line.iter().map(|row| row.rule));
        every.extend(selection_else_everything.iter().copied());
        every.extend(roles.iter().map(|row| row.rule));
        every.extend(icons.iter().map(|row| row.rule));
        every.extend(catalog.iter().map(|row| row.rule));
        every.extend(groups.iter().flat_map(|row| [row.rule, row.own_menu]));
        every.extend(tool_bar.iter().map(|row| row.rule));
        every.extend(housing.iter().map(|row| row.rule));
        every.extend(housing.iter().filter_map(|row| row.tabs.as_ref()).map(|tabs| tabs.names.rule));
        every.extend(housing.iter().filter_map(|row| row.tabs.as_ref()?.before_closing_several.as_ref()).map(|asks| asks.rule));
        every.extend(columns.iter().map(|row| row.rule));
        every.extend(gathering.iter().map(|row| row.rule));
        every.extend(consequences.iter().map(|row| row.rule));
        every.extend(setting_roles.iter().map(|row| row.rule));
        every.extend(setting_controls.iter().map(|row| row.rule));

        // Several rows of one table may be one rule: every icon is.
        let mut distinct: Vec<KdeRule> = Vec::new();
        for rule in every {
            if !distinct.contains(&rule) {
                distinct.push(rule);
            }
        }
        distinct
    }
}
