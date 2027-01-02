//! KDE Plasma's plan: an action collection, the menus and toolbars KXMLGUI
//! merges, and the KDE class each part and prompt becomes.
//!
//! Two things shape it. The window's menus and toolbars are not built by the
//! realiser: KXmlGui builds them from two files, its own `ui_standards.rc` and
//! ours, and from the user's edited copy of ours (0004 D1.3). And much of what a
//! KDE app offers is made by the frameworks and not by anybody's code. The plan
//! says, for every action and every placement, *who* makes it.
//!
//! The idioms are in `docs/research/kde.md` §1.

use std::borrow::Cow;

use diogenes_ui_model::{ActionId, ChoiceId, CollectionId, ColumnId, ContentsDoubt, DocumentKindId, EmptyListCase, FactId, JobCircumstance, ObservableId, OperationId, ParamId, PartId, QuestionId, SceneId, SettingId, SettingsPageId, SortDirection};

use crate::{Because, DocumentPlacementPlan, PlanJobLineOrder, PlanJobLineWords, PlanLabel, PlanMessage, PlanPlaceholderCondition, SettingDefaultPlan, PlannedColumnMemory, PlannedSortOffer, PlanTold};

/// A whole application's interface on KDE Plasma.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdePlan {
    /// Every action offered on KDE, in definition order. All of them live in the
    /// window's own `KActionCollection` (0004 D1.2).
    pub actions: Cow<'static, [KdeActionPlan]>,
    /// The actions nobody declared, which a KDE user expects all the same
    /// (0001 D4.6; 0002 D3.4). With [`actions`](Self::actions) they are the
    /// whole of the collection, and of what `org.kde.KMainWindow.actions` lists:
    /// that leaves out an action which is on no menu, toolbar or other widget, so
    /// one that is only a shortcut would be missing there.
    pub catalog_actions: Cow<'static, [KdeCatalogActionPlan]>,
    /// One per scene offered here.
    pub windows: Cow<'static, [KdeWindowPlan]>,
    /// What shows when the app is started with nothing to open.
    pub empty_start: KdeEmptyStartPlan,
    /// How input is gathered, for every action that asks (0002 D10.4, C7).
    pub gathering: Cow<'static, [KdeGatheringPlan]>,
    /// What happens before every destructive action (0002 D10.4, C8).
    pub consequences: Cow<'static, [KdeConsequencePlan]>,
    /// How each declared question is put (0002 D10.4, C12).
    pub questions: Cow<'static, [KdeQuestionPlan]>,
    /// Where each operation that runs as a job shows (0002 D10.4, C11).
    pub jobs: Cow<'static, [KdeJobPlan]>,
    /// How each question is put that a running job can have (0018 item 4).
    pub job_questions: KdeJobQuestionsPlan,
    /// What every surface says of a job, of several things that are true of it: `KJob::infoMessage`, and the job's row in
    /// place of its activity. Whichever operation it is. If there is no line, the message is empty and the row has the activity
    /// ([`KdePlan::words_for`]).
    pub job_line: PlanJobLineOrder,
    /// Of [`Queued`](JobCircumstance::Queued).
    pub queued: KdeJobQueuedWords,
    /// Of [`MakesFolders`](JobCircumstance::MakesFolders).
    pub making_folders: KdeJobMakingFoldersWords,
    /// Of [`CleaningUp`](JobCircumstance::CleaningUp): of a job that has done everything, for one that was told to stop is
    /// not shown any more ([`KdeJobPlan`]).
    pub cleaning_up: PlanLabel,
    /// What is said when a job has ended, whichever it was.
    pub job_endings: KdeJobEndingsPlan,
    /// What a box is called that says that something was not done.
    pub not_done: KdeNotDonePlan,
    /// What is asked if [`Quit`](KdeActionEffect::Quit) is invoked while a job runs that would
    /// outlive the windows: `PromptQuestion::JobsUnfinished`. `{app}` in its text is the app's
    /// name, and `{jobs}` what each of them is doing to what, with commas between:
    /// "Extracting “backup.zip”". Its primary button answers `Proceed`: stop them and quit.
    ///
    /// `None` where no action ends the process, and by the standard rules none does (0027
    /// item 5; C15).
    pub quit_with_jobs: Option<KdeMessageBoxPlan>,
    /// What a request to quit does that nobody in front of the app has made.
    pub quit_from_outside: KdeQuitFromOutsidePlan,
    /// How it is said that something was not done, to whoever has just asked for it (0030 item 4).
    pub refusals: KdeRefusalsPlan,
    /// The dialog for settings. `None` where no action that is offered presents them
    /// ([`ShowConfigDialog`](KdeActionEffect::ShowConfigDialog)).
    pub settings: Option<KdeSettingsPlan>,
    /// How a row says that other programs may see something else in its place, whichever list it is in.
    pub row_in_doubt: KdeRowInDoubtPlan,
    /// How a row says what is hidden in its name, whichever list it is in.
    pub spelled_name: KdeSpelledNamePlan,
    /// Where what is only for whoever looks into a problem goes, such as what a job noted of each entry.
    pub log: KdeLogPlan,
    /// What each setting offered here is until the person sets it (0048 section 3; C17).
    pub setting_defaults: Cow<'static, [SettingDefaultPlan]>,
    /// What scripts call things (0002 D10.4, C9).
    ///
    /// No realiser reads it yet (roadmap M4), and the log says so.
    pub automation: KdeAutomationPlan,
}

impl KdePlan {
    /// The words that this plan has for a circumstance, if it has any: what [`job_line`](Self::job_line) tells.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub const fn words_for(&self, told: JobCircumstance) -> Option<PlanJobLineWords<'_>> {
        // Whoever adds a circumstance says here what is said of it (0054 section 2).
        Some(match told {
            JobCircumstance::CleaningUp => PlanJobLineWords::One(&self.cleaning_up),
            JobCircumstance::AsksSomething => PlanJobLineWords::One(&self.job_questions.while_unanswered),
            JobCircumstance::Queued => {
                let KdeJobQueuedWords { at_once, same_device, unfinished } = &self.queued;
                PlanJobLineWords::ByQueueReason { at_once, same_device, unfinished }
            }
            JobCircumstance::MakesFolders => {
                let KdeJobMakingFoldersWords { of_a_known_total, of_an_unknown_total, bar_measures: _ } = &self.making_folders;
                PlanJobLineWords::ByWhetherTheTotalIsKnown { known: of_a_known_total, unknown: of_an_unknown_total }
            }
            JobCircumstance::ToldToStop | JobCircumstance::Stalled | JobCircumstance::StandsStill | JobCircumstance::HasAmounts => return None,
        })
    }
}

/// A run-time fact a node can wait for (0001 D4.2).
///
/// Closed. A new run-time fact is a new variant, which every realiser must then
/// match, or it is a declared observable (0001 D4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdePlanCondition {
    /// Whatever the user has changed.
    Always,
    /// While the user has the menu bar hidden. `KHamburgerMenu` watches for this
    /// itself; the plan says so because the user sees the button come and go.
    MenuBarHidden,
}

/// What a person who starts the app with no file sees: a window without a
/// document, and so with the placeholder for that.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeEmptyStartPlan {
    /// Whose window.
    pub window: SceneId,
    /// Why that one.
    pub because: Because,
}

// ---- actions ------------------------------------------------------------------

/// The name of a `QAction` in the `KActionCollection` (0004 D1.2).
///
/// `KStandardAction`'s for a standard one (`file_open`), because
/// `ui_standards.rc` places it by that name; the wire id for any other. Resolved
/// here and derived nowhere else. It is in files users keep.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeActionName(pub Cow<'static, str>);

/// One action of the app's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeActionPlan {
    /// The declared action.
    pub action: ActionId,
    /// Its name in the collection.
    pub name: KdeActionName,
    /// Who makes the `QAction`, and so who names and draws it.
    pub made_by: KdeActionMaker,
    /// What triggering it makes the toolkit do.
    pub effect: KdeActionEffect,
    /// What is said of it where it is pointed at, and to "What's This?": its tool tip and
    /// its `whatsThis`, both. `None`: whatever its maker gives it. For a standard action
    /// whose own words would be untrue here. None that `HelpMenu` makes has one.
    pub description: Option<PlanLabel>,
    /// Why it is made like this.
    pub because: Because,
}

/// Who makes a `QAction`.
#[expect(clippy::large_enum_variant, reason = "a plan has some ten of them, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeActionMaker {
    /// The realiser, with `KStandardAction::create`. Text, icon and shortcut are
    /// KDE's, translated by KDE, and the shortcut is the user's system-wide one.
    KStandardAction(KdeStandardAction),
    /// `KXmlGuiWindow`, in `createGUI`, from `KHelpMenu`. The realiser makes
    /// nothing: KDE's action opens KDE's dialog, filled from `KAboutData`.
    HelpMenu,
    /// The realiser, with `KActionCollection::addAction`.
    Custom(KdeCustomAction),
}

/// What a `QAction` that KDE does not know has.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeCustomAction {
    /// Its text. Without an access key, `KAcceleratorManager` chooses one.
    pub label: PlanLabel,
    /// Its icon.
    pub icon: Option<KdeIconName>,
    /// Its shortcuts until the user configures others: `setDefaultShortcuts`.
    pub default_shortcuts: Cow<'static, [KdeKeySequence]>,
    /// What it does while nothing is selected that it could be done to. `None`: nothing; it
    /// cannot be used then.
    pub without_a_selection: Option<KdeWithoutASelectionPlan>,
    /// What drops down from it on a toolbar. With one it is a `KToolBarPopupAction` in the
    /// popup mode `MenuButtonPopup`: a button that does the action, and an arrow beside it
    /// that opens the menu. Everywhere else, and so in the menu bar, that class is an
    /// ordinary action without a menu.
    pub tool_bar_menu: Option<KdeToolBarMenuPlan>,
}

/// What an action on the selection does while there is none: another action.
///
/// It can be used then when that one could, and invokes that one in the store. It is called the
/// same either way, and has the same keys.
///
/// It goes by the selection itself, and not by whether anything can be done to it yet: with
/// something selected in a document that is still being read, it is about the selection and
/// cannot be used. To do the other thing then would be to do it to more than was picked.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeWithoutASelectionPlan {
    /// In what nothing is selected, in the document that the window shows. Without a document
    /// nothing is.
    pub collection: CollectionId,
    /// Which action it does: one of ours.
    pub does: ActionId,
    /// Why.
    pub because: Because,
}

/// The `popupMenu()` of a `KToolBarPopupAction`. It holds the window's own `QAction`s,
/// which are greyed there while they cannot be done, as in any menu.
///
/// It belongs to the action and not to the toolbar, because no `.rc` can write it; so it
/// goes along when the user puts the action on another toolbar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeToolBarMenuPlan {
    /// Its actions, in order.
    pub actions: Cow<'static, [KdeActionName]>,
    /// Why they are there, and have no button of their own.
    pub because: Because,
}

/// `KStandardAction::StandardAction`: the commands every KDE app names, draws
/// and binds alike. Spelt as KDE spells them
/// (<https://api.kde.org/kstandardaction.html>).
///
/// Only those that something in a plan can be. The order is the header's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeStandardAction {
    /// `file_new`.
    New,
    /// `file_open`.
    Open,
    /// `file_open_recent`: a `KRecentFilesAction`, which is a menu.
    OpenRecent,
    /// `file_close`.
    Close,
    /// `file_quit`.
    Quit,
    /// `edit_cut`.
    Cut,
    /// `edit_copy`.
    Copy,
    /// `edit_paste`.
    Paste,
    /// `edit_select_all`.
    SelectAll,
    /// `edit_find`.
    Find,
    /// `options_show_menubar`.
    ShowMenubar,
    /// `options_configure`: "Configure *App*…".
    Preferences,
    /// `help_contents`.
    HelpContents,
    /// `deletefile`: for good.
    DeleteFile,
    /// `renamefile`.
    RenameFile,
    /// `movetotrash`.
    MoveToTrash,
    /// `hamburger_menu`: a `KHamburgerMenu`.
    HamburgerMenu,
}

/// What the realiser does when the store passes an action back to it as
/// `StorePlatformRequest::CarryOut`. The gesture itself only dispatches
/// `Intent::ActionInvoked` (0017 item 4).
///
/// It is here because which of these an action is follows from its standard
/// role, a hint that a realiser may not see (0001 D4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeActionEffect {
    /// Nothing: the store does it, and shows it by what changes.
    StoreOnly,
    /// Nothing, and nothing is dispatched either: the framework that made the
    /// action also handles it, or, for a catalog action that the realiser makes
    /// ([`KdeCatalogActionMaker::KStandardAction`]), its KDE class or name says all
    /// there is to do.
    FrameworkHandles,
    /// Shows the `KConfigDialog` (0004 D5.6).
    ShowConfigDialog,
    /// Shows the window of another scene.
    ShowWindow(SceneId),
    /// Closes the window it was triggered in with every document in it, just as that
    /// window's own close button does: one `Intent::CloseRequested` for them all. Other
    /// windows stay, and with the last one the app ends.
    ///
    /// If there are several, [`KdeTabsPlan::before_closing_several`] comes first, however the
    /// window is closed.
    ///
    /// It is what Quit does (0019 D15). KDE's Close does [`CloseTabElseWindow`](Self::CloseTabElseWindow).
    CloseWindow,
    /// Closes the document of the current tab, by an `Intent::CloseRequested`. In a window with
    /// one tab, or with no document, [`CloseWindow`](Self::CloseWindow). What KDE's Close does
    /// (0019 D2).
    CloseTabElseWindow,
    /// Shows an empty window more, with the page for no document.
    NewWindow,
    /// Gives the current tab a window of its own, just as it is: its rows, its selection and its
    /// place stay. Disabled in a window with fewer than two tabs.
    DetachTab,
    /// Has the tabs of every other window with documents in this one, after its own, those of the
    /// frontmost window first; the others close. Disabled while fewer than two windows have a
    /// document.
    ///
    /// A window that is asking something keeps its tabs, for they are what it asks about.
    MergeAllWindows,
    /// Shows the next tab, and after the last the first. Disabled as `DetachTab` is.
    ShowNextTab,
    /// Shows the previous tab, and before the first the last. Disabled likewise.
    ShowPreviousTab,
    /// Ends the app with every window it has: dispatches `Intent::QuitRequested`, and the
    /// store decides.
    ///
    /// None of the standard rules gives it to anything since 0019 D15. It is there for a
    /// caller whose rules say otherwise, as Gwenview's would.
    Quit,
    /// Shows the filter bar that realises this part, and focuses it. If it is there already, what is typed in it is
    /// selected, as in Ark.
    ShowFilterBar(PartId),
    /// Shows or hides the panel of its window that is a [`KdePartRealisation::InfoPanel`]. The action has a check mark
    /// while the panel is there, and is the dock's `toggleViewAction()` with the text, icon and keys that are planned, as in
    /// Dolphin. No store knows of it: whether a panel is shown is the window's (0025 item 4.4).
    ToggleInfoPanel,
    /// Selects everything in the view of this collection: `QAbstractItemView::selectAll`.
    SelectAll(CollectionId),
    /// Nothing by itself: the action is a `KRecentFilesAction`, whose menu lists the
    /// documents opened lately. Picking one opens it.
    OfferRecentDocuments,
    /// Sorts the list of the current tab by this column: `Intent::SortRequested`, in the direction that is in force. If it is sorted by it
    /// already, nothing happens. All that sort one list are an exclusive `QActionGroup`, in which the column that is sorted by is
    /// checked, whoever asked for it. Disabled without a document, as the next three are (0056).
    SortBy(CollectionId, ColumnId),
    /// Turns the order round: `Intent::SortRequested` with the column that is in force. The two are a `QActionGroup` as well. Their
    /// words are the [`sort_words`](KdeColumnPlan::sort_words) of the column that is sorted by, as in Dolphin, and those planned here
    /// while nothing is sorted.
    SortDirection(CollectionId, SortDirection),
    /// Shows the column in the current tab, or puts it away. It has a check mark while the column is there.
    ShowColumn(CollectionId, ColumnId),
    /// Has the columns of the current tab be as planned, and [what is kept of them](KdeTreeViewPlan::column_memory) go. Its words are
    /// `PlannedColumnMemory::reset`.
    ResetColumns(CollectionId),
}

/// An action of the platform's, with no declared action behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeCatalogActionPlan {
    /// Its name in the collection.
    pub name: KdeActionName,
    /// Who makes it.
    pub made_by: KdeCatalogActionMaker,
    /// What triggering it makes the toolkit do. No store knows of the action, so
    /// the realiser does this at once and is not asked to.
    pub effect: KdeActionEffect,
    /// The heading that it stands under where the user gives actions shortcuts: a `KActionCategory`. `None`: with the app's others.
    /// Two actions with the same words need one each, for nothing else there tells them apart.
    pub category: Option<PlanLabel>,
    /// Why it is there.
    pub because: Because,
}

/// Who makes an action that nobody declared.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeCatalogActionMaker {
    /// `setupGUI`, because of [`KdeSetupGuiOptions::keys`].
    SetupGuiKeys,
    /// `setupGUI`, because of [`KdeSetupGuiOptions::tool_bar`].
    SetupGuiToolBar,
    /// `setupGUI`, because of [`KdeSetupGuiOptions::status_bar`].
    SetupGuiStatusBar,
    /// `createGUI`, from `KHelpMenu`. It makes `help_report_bug` only for an app
    /// that has a bug address, and `help_donate` only for one whose address is
    /// KDE's own, which is also what `KAboutData` assumes until it is told the
    /// declared issue tracker.
    HelpMenu,
    /// `KXmlGuiWindow`'s constructor: the command bar, `open_kcommand_bar`.
    MainWindow,
    /// The realiser, with `KStandardAction::create`. Where its
    /// [`effect`](KdeCatalogActionPlan::effect) is `FrameworkHandles`, it does what
    /// its KDE class or name says: `ShowMenubar` shows and hides the menu bar; a
    /// `KHamburgerMenu` is given the menu bar and that action.
    KStandardAction(KdeStandardAction),
    /// The realiser, with `KActionCollection::addAction`: KDE's apps have it, each its own, and
    /// the frameworks do not.
    Custom(KdeCatalogCustomAction),
    /// The realiser: a `KActionMenu`, which is an action whose menu holds others, and stands in a menu by its name like any action.
    /// Not a `<Menu>` of the `.rc`, because KDE's command bar titles a group of items by the action whose menu they are in
    /// (<https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiwindow.cpp>).
    ActionMenu {
        /// Its text.
        label: PlanLabel,
        /// Its icon.
        icon: Option<KdeIconName>,
        /// What is in its menu: actions of the catalog, and lines.
        items: Cow<'static, [KdeMenuItem]>,
        /// What opens it from a toolbar, where only somebody who has put it there has it.
        button: KdeMenuButton,
    },
}

/// `QToolButton::ToolButtonPopupMode`: what a button with a menu does on a toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMenuButton {
    /// `InstantPopup`: a click opens the menu, and the button does nothing else.
    OpensOnAClick,
    /// `DelayedPopup`, as `KActionMenu` has it unless it is told otherwise: a click does what the button itself does, and the menu
    /// opens if it is held.
    OpensIfHeld,
}

/// What a `QAction` has that the realiser makes and nobody declared.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeCatalogCustomAction {
    /// Its text. Without an access key, `KAcceleratorManager` chooses one.
    pub label: PlanLabel,
    /// Its icon.
    pub icon: Option<KdeIconName>,
    /// Its first shortcuts: the ones that this has everywhere in KDE, and that the user may have
    /// changed for all apps at once.
    pub keys_of: Option<KdeStandardShortcut>,
    /// Its shortcuts beside those, until the user configures others.
    pub default_shortcuts: Cow<'static, [KdeKeySequence]>,
}

/// `KStandardShortcut::StandardShortcut`, of which KDE makes no `QAction`
/// (<https://api.kde.org/kstandardshortcut.html>).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeStandardShortcut {
    /// `TabNext`.
    TabNext,
    /// `TabPrev`.
    TabPrev,
}

/// Keys, as `QKeySequence::PortableText` writes them: `Ctrl+Shift+A`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeKeySequence(pub Cow<'static, str>);

/// An icon by its name in the icon theme, for `QIcon::fromTheme`:
/// `archive-insert`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeIconName(pub Cow<'static, str>);

// ---- windows ------------------------------------------------------------------

/// The window of one scene.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeWindowPlan {
    /// Which scene it shows.
    pub scene: SceneId,
    /// What kind of window it is.
    pub frame: KdeWindowFrame,
    /// Its width when nothing is remembered, in logical pixels.
    pub default_width: u32,
    /// Its height when nothing is remembered.
    pub default_height: u32,
    /// Every part of the scene, realised or not (0002 D5.4).
    pub parts: Cow<'static, [KdePartPlan]>,
    /// How it houses documents. `None` for a fact sheet, which is about a document and holds
    /// none.
    pub housing: Option<KdeWindowHousingPlan>,
    /// Why it is this kind of window, of this size.
    pub because: Because,
}

impl KdeWindowPlan {
    /// What stands in place of the rows of the window's list, by why there are none. `None`: the window has no such list, or nothing
    /// to search it with.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn text_without_rows(&self, case: EmptyListCase) -> Option<PlanTold<&KdeViewPlaceholderPlan>> {
        let list = || self.parts.iter().find_map(|part| if let KdePartRealisation::TreeView(view) = &part.realised_as { Some(&view.empty) } else { None });
        match case {
            EmptyListCase::DocumentIsEmpty => Some(list()?.document_is_empty.as_ref()),
            EmptyListCase::FolderIsEmpty => Some(list()?.folder_is_empty.as_ref()),
            EmptyListCase::NotAllWasRead => Some(list()?.not_all_was_read.as_ref()),
            EmptyListCase::NothingFound => self.parts.iter().find_map(|part| if let KdePartRealisation::FilterBar { nothing_found, .. } = &part.realised_as { Some(PlanTold::Told(nothing_found)) } else { None }),
            EmptyListCase::NothingFoundInWhatWasRead => {
                self.parts.iter().find_map(|part| if let KdePartRealisation::FilterBar { nothing_found_in_what_was_read, .. } = &part.realised_as { Some(nothing_found_in_what_was_read.as_ref()) } else { None })
            }
        }
    }
}

/// How a window houses documents, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeWindowHousingPlan {
    /// How.
    pub housing: KdeHousing,
    /// Why so.
    pub because: Because,
}

/// How the window of a document houses it (0021 item 2).
#[expect(clippy::large_enum_variant, reason = "a plan has one for each kind of window, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeHousing {
    /// Each document has a window of its own.
    OneDocument,
    /// Documents are tabs of a window.
    Tabs(KdeTabsPlan),
}

/// How documents share a window: as pages of a `QTabWidget` in document mode, its central widget.
///
/// Its bar is hidden while there is one tab (`tabBarAutoHide`). Tabs can be dragged into another
/// order, and each has a button that closes it. A tab says the document's name ([`names`](Self::names)), with its location
/// as tool tip. New tabs go to the end, so that several files keep their order, and the last one
/// added is shown. The window's title, toolbar, status bar and actions are about the current
/// tab's document. Each tab has its own page: the view, its adapter, its placeholder and its
/// messages.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeTabsPlan {
    /// Which of a window's documents a new one is beside.
    pub placement: DocumentPlacementPlan,
    /// The catalog action that makes a tab a window.
    ///
    /// No realiser reads it: the action itself says what it does (`KdeActionEffect::DetachTab`), and conformance that the two agree.
    pub detach: KdeActionName,
    /// The catalog action that makes the windows tabs of one.
    ///
    /// No realiser reads it, as above.
    pub merge_all: KdeActionName,
    /// The menu of a right click on a tab, in order. It is about that tab, whichever is shown;
    /// so its items are none of the window's actions, which are about the current one.
    pub tab_menu: Cow<'static, [KdeTabMenuItem]>,
    /// How a document's name stands on its tab.
    pub names: KdeTabNamesPlan,
    /// What comes before a window closes that has two tabs or more. Not at the end of the
    /// session, which it would hold up.
    pub before_closing_several: KdeBeforeClosingSeveral,
}

/// How a document's name stands on its tab. All of it is in the tab's tool tip, with where the document is, and in the window's title.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeTabNamesPlan {
    /// No more characters than this are on a tab, the "…" for the others included, however much room there is.
    pub longest: u32,
    /// Where that is cut, and where the bar cuts further if it has no room for all tabs: `setElideMode`.
    pub elides: KdeTextElide,
    /// Whether `KAcceleratorManager` gives each tab a letter of its name for a key with Alt. `false`: `KAcceleratorManager::setNoAccel`.
    pub have_access_keys: bool,
    /// Why so.
    pub because: Because,
}

/// An item of a tab's menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeTabMenuItem {
    /// What it does with the tab.
    pub does: KdeTabCommand,
    /// Its text.
    pub label: PlanLabel,
    /// Its icon.
    pub icon: Option<KdeIconName>,
}

/// What can be done to a tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeTabCommand {
    /// As [`KdeActionEffect::DetachTab`].
    Detach,
    /// As its button does.
    Close,
}

/// What precedes the closing of several tabs at once.
#[expect(clippy::large_enum_variant, reason = "a plan has one for each kind of window, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeBeforeClosingSeveral {
    /// Nothing.
    Proceed,
    /// A `KMessageDialog` of the type `QuestionTwoActionsCancel`: a `KMessageBox` that is shown
    /// with `open()`. Its third button is KDE's "Cancel".
    Ask(KdeCloseSeveralPlan),
}

/// The question before a window closes with several tabs.
///
/// If its box is checked, `KMessageBox` keeps that under
/// [`remembered_as`](Self::remembered_as), whichever of the two actions was chosen, and from then
/// on the window closes unasked, as Dolphin's does. With "Cancel" nothing is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeCloseSeveralPlan {
    /// Its title.
    pub title: PlanLabel,
    /// What it says.
    pub message: PlanMessage,
    /// Its primary button: every tab goes, and the window.
    pub close_window: KdeGuiItem,
    /// Its secondary button: the current tab goes.
    pub close_tab: KdeGuiItem,
    /// The box that has it not asked again.
    pub do_not_ask_again: PlanLabel,
    /// The name of that in the app's settings, under "Notification Messages".
    pub remembered_as: Cow<'static, str>,
    /// Why it is asked.
    pub because: Because,
}

impl KdeHousing {
    /// Where a new document goes, for [`place_document`](crate::place_document). So no plan can
    /// ask for a shared window where there is none.
    pub const fn placement(&self) -> DocumentPlacementPlan {
        match self {
            Self::OneDocument => DocumentPlacementPlan::ONE_EACH,
            Self::Tabs(tabs) => tabs.placement,
        }
    }
}

/// What kind of window a scene is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeWindowFrame {
    /// A `KXmlGuiWindow`, titled by `setCaption` with the document's name; KDE
    /// adds the app's.
    XmlGuiWindow(KdeXmlGuiPlan),
    /// A `QDialog` with a "Close" button. It is not modal: it is there to be read beside the window.
    Dialog {
        /// Its title. `{document}` in it is the name of the document that it is about.
        title: PlanLabel,
    },
}

/// What KXmlGui is told, and what comes of it.
///
/// [`menu_bar`](Self::menu_bar) and [`tool_bars`](Self::tool_bars) describe the
/// *merged* result, as far as our actions are concerned, so that a reader of the
/// plan sees where Open is even though our file never mentions it. The emitter
/// of the `.rc` writes only the entries that are
/// [`placed_by`](KdeMenuEntry::placed_by) our file (0004 "Consequences").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeXmlGuiPlan {
    /// The second argument of `setupGUI`: `herbariumui.rc`. A relative name, or
    /// the user's toolbar edits have nowhere to go (0004 D1.3).
    pub xml_file: Cow<'static, str>,
    /// The first argument of `setupGUI`.
    pub setup_gui: KdeSetupGuiOptions,
    /// Whether somebody who starts the app for the first time sees the menu bar. If
    /// not, it has to be hidden *after* `setupGUI`, which with `Save` shows it again,
    /// and only then: Dolphin notes in its own configuration that it has run.
    /// KDE's `MenuBar` entry does not say, because it is removed when the user shows
    /// the menu bar (`docs/research/kde-idiom-rules.md`, "For the realiser").
    pub menu_bar_initially_visible: bool,
    /// What the button on the toolbar opens while the menu bar is hidden.
    pub hamburger_menu: KdeHamburgerMenuPlan,
    /// The menus of the merged menu bar that have something of ours or of the
    /// catalog in them, in its order. The separators KDE's file puts between its
    /// sections are there too, where something stands on either side.
    ///
    /// No realiser reads it: KXmlGui reads the `.rc` file that is made of it.
    pub menu_bar: Cow<'static, [KdeMenuPlan]>,
    /// The toolbars our actions are in.
    ///
    /// No realiser reads it, for the same reason.
    pub tool_bars: Cow<'static, [KdeToolBarPlan]>,
    /// Why these options.
    pub because: Because,
}

/// The menu of the `KHamburgerMenu`: what is given to its `setMenu`.
///
/// "Choose a curated list of the most important actions for the hamburger menu,
/// which will appear when the menubar is hidden"
/// (<https://develop.kde.org/hig/layout_and_nav/#menus>). `KHamburgerMenu` adds the
/// Help menu, and one that holds everything that is in the menu bar and not here,
/// and leaves out what is on the toolbar already; so nothing has to be complete.
///
/// It is put at the head of each context menu as well (`insertIntoMenuBefore`), as in Ark. KDE
/// shows it there only while neither the menu bar nor the button can be seen, when it is the
/// one way to everything else.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeHamburgerMenuPlan {
    /// Its items, in order.
    pub items: Cow<'static, [KdeHamburgerMenuItem]>,
    /// Why these.
    pub because: Because,
}

/// One item of the hamburger menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeHamburgerMenuItem {
    /// An action.
    Action(KdeActionName),
    /// A line between groups.
    Separator,
    /// A whole menu of the menu bar, by its [`name`](KdeMenuPlan::name):
    /// `guiFactory()->container(name, window)`.
    MenuOfMenuBar(Cow<'static, str>),
}

/// `KXmlGuiWindow::StandardWindowOptions`, one field per flag.
///
/// For a window with menus the rule is `ToolBar | Keys | Save | Create`
/// (0018 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSetupGuiOptions {
    /// `ToolBar`: toolbars can be shown, hidden and configured.
    pub tool_bar: bool,
    /// `Keys`: "Configure Keyboard Shortcuts…".
    pub keys: bool,
    /// `StatusBar`: "Show Statusbar".
    pub status_bar: bool,
    /// `Save`: size, position and toolbars are remembered.
    pub save: bool,
    /// `Create`: build the menus and toolbars from the file. Without it
    /// `setupGUI` ignores the file name it is given, and there is no menu bar, no
    /// toolbar and no Help menu, About included. Only a `KParts::MainWindow`, such
    /// as Ark's, leaves it out, because it calls `createGUI(part)` instead
    /// (<https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiwindow.cpp#L348>).
    pub create: bool,
}

/// A `<Menu>`: of the menu bar, or free-standing as a context menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeMenuPlan {
    /// Its `name`, by which files are merged: `file`, `settings`, or our own.
    pub name: Cow<'static, str>,
    /// Its title. `None` for a menu that `ui_standards.rc` titles, and for a
    /// context menu. One of our own beside those is how a group becomes a
    /// top-level menu, as Ark's "Archive" (0002 "Consequences").
    pub title: Option<PlanLabel>,
    /// Its entries, in order.
    pub entries: Cow<'static, [KdeMenuEntry]>,
    /// Why there is such a menu.
    pub because: Because,
}

/// One entry of a menu.
///
/// No realiser reads it: KXmlGui reads the `.rc` file that is made of it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeMenuEntry {
    /// What it is.
    pub item: KdeMenuItem,
    /// Whose file puts it there.
    pub placed_by: KdeRcFile,
    /// Why it is in this menu, here.
    pub because: Because,
}

/// What a menu holds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMenuItem {
    /// `<Action name="…"/>`. While it cannot be done it stays, greyed: that is
    /// what a `QMenu` does and KDE's convention.
    Action(KdeActionName),
    /// `<Separator/>`.
    Separator,
    /// A `<Menu>` in the menu.
    Submenu(KdeMenuPlan),
}

/// Which of the merged files an entry is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeRcFile {
    /// Ours, the emitted `<component>ui.rc`.
    Ours,
    /// Ours, at a point of the menu that KXmlGui's file names, and not where an app's own
    /// entries go.
    OursAt(KdeMergePoint),
    /// KXmlGui's `ui_standards.rc`, which places standard actions by their name.
    /// Ours must not place them again (0004 "Consequences").
    Standards,
}

/// A named `<MergeLocal>` of `ui_standards.rc`: an entry with its name as `append` goes there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMergePoint {
    /// `new_merge`, in File between New and Open.
    New,
}

/// A `<ToolBar>`. The user may change it, and then keeps their version; so
/// whatever is here is in a menu too (0001 "Consequences").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeToolBarPlan {
    /// Its `name`: `mainToolBar`.
    pub name: Cow<'static, str>,
    /// Its title, in the menu that hides it. `None` for the one
    /// `ui_standards.rc` titles.
    pub title: Option<PlanLabel>,
    /// Its entries, in order.
    pub entries: Cow<'static, [KdeToolBarEntry]>,
    /// Why there is such a toolbar.
    pub because: Because,
}

/// One entry of a toolbar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeToolBarEntry {
    /// What it is.
    pub item: KdeToolBarItem,
    /// Whose file puts it there.
    pub placed_by: KdeRcFile,
    /// When it can be seen.
    pub shown_when: KdePlanCondition,
    /// Why it is on this toolbar, here.
    pub because: Because,
}

/// What a toolbar holds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeToolBarItem {
    /// `<Action name="…"/>`.
    Action {
        /// The action.
        name: KdeActionName,
        /// Whether it keeps its text where the user has text beside icons.
        priority: KdeToolBarPriority,
    },
    /// `<Separator/>`.
    Separator,
    /// `<Spacer/>`: pushes what follows to the far end.
    Spacer,
}

/// `QAction::Priority`, which the `.rc` writes in its `<ActionProperties>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeToolBarPriority {
    /// `NormalPriority`: text beside the icon, by default.
    Normal,
    /// `LowPriority`, `priority="0"`: only the icon.
    Low,
}

// ---- the parts of a scene -----------------------------------------------------

/// What became of one part of a scene (0002 D5.4: silence is not allowed).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdePartPlan {
    /// The part.
    pub part: PartId,
    /// What it is here.
    pub realised_as: KdePartRealisation,
    /// Why.
    pub because: Because,
}

/// The things a part can be on KDE. Each says where in the window it goes, so
/// that no layout is left to the realiser.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdePartRealisation {
    /// A `QTreeView`, the window's central widget.
    TreeView(KdeTreeViewPlan),
    /// The names of the folders above and including the one shown, each a
    /// button, in a row above the view. Looks like Dolphin's `KUrlNavigator` and
    /// is not one: that navigates URLs, and a folder in a document has none.
    Breadcrumb,
    /// A line above the view with a `QLineEdit` and a button that closes it, as
    /// Ark's search. Closing it, which Escape does too while the keyboard is in the line or in the view, empties it and leads back
    /// to the view. Return leads there too, and what was typed stays, as in Dolphin's.
    FilterBar {
        /// The line's placeholder text.
        placeholder: PlanLabel,
        /// What the button that closes it is called: its tool tip, for it has an icon alone.
        close: PlanLabel,
        /// The keys that do in the line what Return does.
        leads_to_the_view: Cow<'static, [KdeKeySequence]>,
        /// Whether "readme" finds "README". The store does what it is told, and is told nothing by default: whoever makes a
        /// `FilterSpec` takes this from here (0047 item 9).
        ignoring_case: bool,
        /// The folders in which something is found are opened, in a view that shows a
        /// [`Tree`](KdeCollectionExtent::Tree), if there are at most so many rows then, folders included: else what was found is in a closed folder, and is not seen. When the line is emptied, those
        /// that were opened for this close again, but for the way to the row that the keyboard is on, if that is selected: whoever has found
        /// something and closes the search wants to see where it is. `None`: they stay as they are.
        ///
        /// Of more rows the folders stay closed, until another letter leaves fewer. `QTreeView` lays every row out anew whatever has
        /// changed, 1.6 µs each on the machine it was measured on, and holds the window up meanwhile
        /// (`docs/research/kde-collections-at-scale.md`).
        opens_folders_up_to: Option<u32>,
        /// What a folder on the way to what was found stands for, and how its row says so. `None`: no folder has anything in it here.
        partly_shown: Option<KdePartlyShownPlan>,
        /// What stands in place of the rows if it finds nothing.
        ///
        /// From one letter to the rows for it the last answer stays, whatever `StoreView::filter_requested` says by then.
        nothing_found: KdeViewPlaceholderPlan,
        /// The same in a document that was not read to its end.
        nothing_found_in_what_was_read: PlanTold<KdeViewPlaceholderPlan>,
    },
    /// Rows of facts in a panel at the window's right. The rows are those of [`FormRows`](Self::FormRows); a fact without a
    /// value has none.
    ///
    /// Above them is the icon of what they are about, as the list has it: of the one thing that is selected, or of the document.
    ///
    /// The panel is a `QDockWidget`, which the user can move, as in Dolphin, and since 2023 in
    /// Ark (<https://invent.kde.org/utilities/ark/-/commit/2101682b1>).
    InfoPanel {
        /// Its title, which the dock shows.
        title: PlanLabel,
        /// Whether it is there when the app is started for the first time. After that it is as somebody left it last, which the realiser
        /// notes; where it is and how wide, `KMainWindow` keeps with the toolbars ([`KdeSetupGuiOptions::save`]).
        ///
        /// It is never there in a window without a document, and its command cannot be used there: as in Ark, whose
        /// welcome page has the window to itself.
        shown_at_first: bool,
        /// How wide it is then: about this many characters.
        characters_at_first: u32,
        /// How large the icon is, in logical pixels.
        icon_size: u32,
        /// What heads the rows while several things are selected: "{count}" of them.
        /// `None`: the rows are never about what is selected, and nothing heads them (0054 section 8).
        several_selected: Option<PlanLabel>,
        /// The icon then.
        icon_of_several: KdeIconName,
        /// How a value stands in them, but for a fact that says otherwise.
        values: KdeFactValueLines,
        /// The rows.
        facts: Cow<'static, [KdeFactPlan]>,
    },
    /// Rows of facts, a label and what it is about, filling the window, as Ark's
    /// Properties.
    FormRows {
        /// How a value stands in them, but for a fact that says otherwise.
        values: KdeFactValueLines,
        /// The rows.
        facts: Cow<'static, [KdeFactPlan]>,
    },
    /// A page in place of the central widget, in one `QStackedWidget` with it, as
    /// Ark's welcome page.
    WelcomePage(KdeWelcomePagePlan),
    /// A `KMessageWidget` above the view.
    MessageWidget(KdeMessageWidgetPlan),
    /// What is said of a document that could not be read, or not to its end.
    Unreadable(KdeUnreadablePlan),
    /// What stands over contents that other programs may show differently.
    InDoubt(KdeInDoubtPlan),
    /// The widget the binary registered for this part, under the info panel
    /// (0002 D5.5). Its `because` is [`Because::Authored`].
    HandWritten,
    /// Nothing, for the reason given.
    NotRealisedHere,
}

/// How many lines the value of a fact has, in the width that its [`KdeFactValuePlace`] gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeFactValueLines {
    /// One, which is cut in its middle if it is too long, with all of it in its tool tip: a `KSqueezedTextLabel`. For a name, where there is little
    /// room: many have no place where a line could end, and would make the place as wide as they are.
    OneLineCutInItsMiddle,
    /// Its lines break: a `QLabel` with `wordWrap`.
    AsManyAsItTakes,
    /// As many as it takes, and one may end inside a word: a `QTextEdit` to be read, as Dolphin's panel has for a name.
    /// For a text of which nothing may be missing, and which may have no place where a line could end.
    /// Nothing is put into the text for it.
    AsManyAsItTakesBrokenAnywhere {
        /// With more it scrolls.
        most_lines_in_sight: u32,
        /// Whether a text that is longer than any tool tip (`fit_for_a_tooltip` of the store) has lost its middle. No name that a disk can hold is, in any
        /// form. One in an archive can be thirty times as long, and then Qt lays out its lines for a second or more, in which the window stands still.
        without_its_middle_if_longer_than_a_tool_tip: bool,
    },
}

/// Where the value of a fact stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeFactValuePlace {
    /// In the column of the values, which is as wide as the longest label leaves it.
    BesideItsLabel,
    /// In a row of its own under that of its label. Each of the two has the whole width, and so the label makes no other value narrower.
    BelowItsLabel,
}

/// A fact: what it is, and the value, which people can select and copy. It is there while the fact has a value.
/// In how many lines the value stands is the part's to say: [`KdeFactValueLines`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeFactPlan {
    /// Which.
    pub fact: FactId,
    /// What stands in front of it. The realiser adds the colon.
    pub label: PlanLabel,
    /// How its value stands, if not as the part has it.
    pub value: Option<KdeFactValueLines>,
    /// Where that is.
    pub place: KdeFactValuePlace,
}

/// What is said in an empty view: a `QLabel` in its middle, in larger letters and dimmed, as Dolphin's. The view keeps its header. A
/// screen reader is told when it appears.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeViewPlaceholderPlan {
    /// It.
    pub text: PlanLabel,
    /// Why, and why so.
    pub because: Because,
}

/// What an empty view says while nothing is searched for: [`FilterBar`](KdePartRealisation::FilterBar) has words for the rest.
///
/// Why there is nothing is the store's to say (`StoreView::empty_list_case`), and so is that nobody knows yet. What is said in each case is
/// [`KdeWindowPlan::text_without_rows`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeViewWithoutRowsPlan {
    /// For [`DocumentIsEmpty`](EmptyListCase::DocumentIsEmpty).
    pub document_is_empty: PlanTold<KdeViewPlaceholderPlan>,
    /// For [`FolderIsEmpty`](EmptyListCase::FolderIsEmpty).
    pub folder_is_empty: PlanTold<KdeViewPlaceholderPlan>,
    /// For [`NotAllWasRead`](EmptyListCase::NotAllWasRead).
    pub not_all_was_read: PlanTold<KdeViewPlaceholderPlan>,
}

/// What a folder stands for that a search shows only because a find is in it, and how its row says that not all of it is shown (0061 section 7).
/// The two are one thing here, because of a folder that stands for more than is shown nothing else says so.
///
/// How much is shown is `CollectionSnapshot::shown_part_of`, and whoever has no answer from it says nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdePartlyShownPlan {
    /// What somebody gets who selects such a folder.
    pub stands_for: KdeFolderOnTheWay,
    /// The whole sentence: "{files}" of the files in it are shown and "{total}" are there, at any depth, both written as counts are. In the tool tip of
    /// every cell of the row, in the accessible description of the one that has the icon, and what a screen reader is told in place of the short form
    /// below.
    pub text: PlanMessage,
    /// The same where `{total}` is one. Then none is shown.
    pub text_of_one: PlanMessage,
    /// The short form, which is seen in the list. `None`: no list of the plan has such a column.
    pub in_a_cell: Option<KdeFilesNotShownCell>,
    /// Why.
    pub because: Because,
}

/// How many files a folder brings along that the search does not show.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeFilesNotShownCell {
    /// That of a size, where a folder has nothing. It is not sorted by this, and gets no wider for it.
    pub column: ColumnId,
    /// "{more_files}": those that are not shown, written as an addition with the locale's own sign, "+12,356". `{files}` and `{total}` are filled here
    /// too.
    pub text: PlanMessage,
    /// Why it is a number without a noun.
    pub because: Because,
}

/// What is acted on when somebody selects a folder that is only on the way to what a search found. The realiser makes the store's
/// `FolderOnTheWay` of it, which this crate does not know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeFolderOnTheWay {
    /// The folder and everything in it, shown or not.
    IsTheWholeFolder,
    /// What is shown in it, and nothing that the search hides.
    IsWhatIsShownOfIt,
}

/// How a row says that the archive says two things about it (0024 item 3): `CollectionSnapshot::is_in_doubt`.
///
/// An emblem over the lower right corner of the row's icon, made with `KIconUtils::addOverlays`, which also decides its size, and
/// never a colour alone: [`description`](Self::description) is the tool tip and the accessible description of the cell that has the icon.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeRowInDoubtPlan {
    /// The emblem.
    pub emblem: KdeIconName,
    /// What it means.
    pub description: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// How a row says what is hidden in its name, such as a blank at its end (0071): the store's `spelled_text`, and nothing where that has nothing.
///
/// For the eye it is that text itself, `report.pdf␣`. For the ear it is made of these words, a part after the other with ", " between them.
/// Only the column that the row is known by has any of it, and the list goes on showing the name as it is.
///
/// The cell with the row's icon has the spelled form as a line of its tool tip (`ToolTipRole`) and [`spoken`](Self::spoken) as a sentence of its
/// accessible description (`AccessibleDescriptionRole`), in both after what is said of a row in doubt ([`KdeRowInDoubtPlan`]) and before how much
/// of a folder a search shows ([`KdePartlyShownPlan`]): the first two are about the thing itself, and the last goes with the search.
/// If nothing at all can be seen of the name, the parts alone are the row's accessible name, "3 spaces", and `spoken` is left out.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSpelledNamePlan {
    /// "{parts}" are what follows, and between them what can be seen of the name.
    pub spoken: PlanLabel,
    /// One U+0020.
    pub one_space: PlanLabel,
    /// "{count}" of them in a row.
    pub several_spaces: PlanLabel,
    /// Any other character that cannot be seen, or a sign of a spelled form that the name has itself: "{number}" is as U+200B.
    pub one_character: PlanLabel,
    /// "{count}" of the character "{number}" in a row.
    pub several_characters: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// The `QTreeView` of a collection.
///
/// As Ark's: `ExtendedSelection`, alternating row colours, focus shown across all
/// columns, a header that sorts. Until the user sorts, it is in the declared
/// `default_sort`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeTreeViewPlan {
    /// What it lists.
    pub collection: CollectionId,
    /// How it shows a hierarchy.
    pub shows: KdeCollectionExtent,
    /// Whether a folder that is alone at the top is opened, once, when every row is there. In a [`Tree`](KdeCollectionExtent::Tree) only.
    /// The person can close it, and then it stays so.
    pub opens_a_lone_folder: bool,
    /// Its columns, in order.
    pub columns: Cow<'static, [KdeColumnPlan]>,
    /// What `QAbstractItemView::activated` invokes.
    pub activation: ActionId,
    /// Which gesture that is.
    pub activation_gesture: KdeActivationGesture,
    /// The menu of a right click and of the Menu key: a `<Menu>` of our `.rc`,
    /// so that the user's edits reach it too.
    pub context_menu: Option<KdeMenuPlan>,
    /// Where a text is cut that its column has no room for: `setTextElideMode`.
    pub elides: KdeTextElide,
    /// By how much it is scrolled: `setVerticalScrollMode`.
    pub scrolls_by: KdeScrollStep,
    /// What of the current row is brought into view sideways.
    pub reveals: KdeCurrentRowReveal,
    /// What the key does that leads out of an open folder.
    pub outward_arrow_on_open_folder: KdeOutwardArrowOnOpenFolder,
    /// What is said if there is nothing in it and nothing is searched for.
    pub empty: KdeViewWithoutRowsPlan,
    /// By which columns there is a command to sort, and what becomes of the order if its column is put away.
    pub sort_offer: PlannedSortOffer,
    /// What a new tab takes over from the last change of columns. `None`: nothing is kept.
    pub column_memory: Option<PlannedColumnMemory>,
}

/// `Qt::TextElideMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeTextElide {
    /// `ElideMiddle`: its beginning and its end are there, and so a file's ending.
    Middle,
    /// `ElideRight`: its beginning is.
    Right,
}

/// `QAbstractItemView::ScrollMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeScrollStep {
    /// `ScrollPerPixel`. The first row can be half in sight.
    Pixels,
    /// `ScrollPerItem`. The first row is always whole.
    Rows,
}

/// How a view shows a collection's hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeCollectionExtent {
    /// There is none: `rootIsDecorated` is off.
    Flat,
    /// All of it, with branches to expand, as in Ark.
    Tree,
    /// The entries of one folder, as in Dolphin.
    OneFolder,
}

/// A column of the view. Its value type, alignment and way of sorting are the
/// declared column's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeColumnPlan {
    /// The column.
    pub column: ColumnId,
    /// Its header.
    pub title: PlanLabel,
    /// How wide it is until the user changes it.
    pub width: KdeColumnWidth,
    /// Whether its cells begin with the row's icon.
    pub shows_icon: bool,
    /// Whether it is there until the user says otherwise. All are in the header's context menu, each with a check mark while it is
    /// there, but the one that has the [icon](Self::shows_icon): without that nothing says which row is what, and Dolphin keeps its
    /// own out of the menu, too
    /// (`slotHeaderContextMenuRequested`, <https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinview.cpp#L1391>).
    pub initially_visible: bool,
    /// What the two directions are called while the list is sorted by it. `None`: it cannot be sorted by.
    pub sort_words: Option<KdeSortWords>,
    /// Why it stands here, like this.
    pub because: Because,
}

/// The two directions in which a list can be sorted by a column, in words that say what comes first of such values, as Dolphin has them
/// (`slotSortRoleChanged`, <https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp>).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSortWords {
    /// "Smallest First".
    pub ascending: PlanLabel,
    /// "Largest First".
    pub descending: PlanLabel,
}

/// How wide a section of the `QHeaderView` is until somebody drags it, which they can do with all of them.
///
/// In what is read there, and not in pixels: then it holds for every font (0062).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeColumnWidth {
    /// As wide as the names that are there, with icon and indentation, and at least what the others leave.
    /// Where that does not fit, the list scrolls sideways. Measured when somebody changes which rows there are, and not by scrolling.
    Contents {
        /// How many rows are looked at, those in view first.
        rows_looked_at: KdeRowsLookedAt,
        /// No row in view is left with less of its name than this, once scrolling has come to rest.
        least_characters: u32,
    },
    /// The widest text that the column's format ordinarily writes, or the title if that is wider. It does not depend on the rows.
    ///
    /// Only for values of which [`has_a_widest_text`](crate::has_a_widest_text) says that there is one.
    WidestOfFormat,
    /// About this many characters, for values without a widest one. Longer ones are cut.
    Characters(u32),
}

/// How many rows are looked at to find the widest name (0067 section 3).
///
/// There is no variant for all of them: that takes half a second with 100,000 rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeRowsLookedAt {
    /// What `QHeaderView::resizeContentsPrecision` is when nobody sets it: 1000 in Qt 6.12. The realiser sets nothing.
    ToolkitsDefault,
    /// `QHeaderView::setResizeContentsPrecision(rows)`. 0: only what is in view.
    AtMost {
        /// So many.
        rows: u32,
    },
}

/// What is scrolled to sideways when the current row changes by other means than the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeCurrentRowReveal {
    /// Qt's own: the beginning of the column, if that is wider than the view.
    StartOfColumn,
    /// The icon and the name. Also before the outward arrow closes a folder.
    Name,
}

/// What the arrow that leads out of an open folder does on it: Left, and Right in a list that reads from right to left.
/// On every other row that arrow is Qt's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeOutwardArrowOnOpenFolder {
    /// It closes the folder, wherever the list is scrolled to sideways.
    ClosesIt,
    /// What Qt does. Up to 6.12 it closes the folder only while the list stands at its beginning sideways, and otherwise goes to the folder
    /// around it (QTBUG-118515).
    ToolkitsOwn,
}

/// Which gesture activates an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeActivationGesture {
    /// The one the user chose in System Settings: Qt asks the style
    /// (`SH_ItemView_ActivateItemOnSingleClick`).
    SystemSetting,
    /// A double click, whatever the setting.
    DoubleClick,
}

/// What stands in for content when there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeWelcomePagePlan {
    /// What puts it there. The first of a window's that holds is shown.
    pub shown_when: PlanPlaceholderCondition,
    /// Its icon.
    pub icon: KdeIconName,
    /// Its heading: a `KTitleWidget`.
    pub heading: PlanLabel,
    /// The text under it.
    pub explanation: Option<PlanMessage>,
    /// The action of the `QToolButton` under that, if there is a way out.
    pub button: Option<KdeActionName>,
}

/// A `KMessageWidget`: a lasting condition, said without a modal box.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeMessageWidgetPlan {
    /// The declared observable that shows it.
    pub shown_when: ObservableId,
    /// Its `MessageType`.
    pub message_type: KdeMessageType,
    /// Its text.
    pub text: PlanMessage,
    /// Whether the user can close it.
    pub closable: bool,
    /// The action it offers: `addAction`.
    pub button: Option<KdeActionName>,
}

/// A `KMessageWidget` above the view, as Ark has it, for a document that could not be read
/// (0020 item 1). When there is something to say is the store's to know
/// (`StoreView::listing`), as is whether anything was read.
///
/// Nothing was: of type `Error`, over a list that is empty. Something was: `Warning`.
/// It cannot be closed, or the list would be left to speak for itself. Under its first line
/// are the failure's own words, what happened and what one can do.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeUnreadablePlan {
    /// Its first line if nothing was read. Either first line is bold: `KMessageWidget` has no
    /// heading, and the lines below it are as long as it is.
    pub heading: PlanLabel,
    /// Its first line if something was.
    pub incomplete: PlanLabel,
    /// The action it offers if nothing was read: `addAction`.
    pub button: Option<KdeActionName>,
    /// The action it offers *instead* of that one, while the failure says that there is a way
    /// past it (`JobFailure::way_past`). So the message has one button, about this document,
    /// and the one that opens another is on the toolbar.
    pub way_past: Option<KdeActionName>,
}

/// A `KMessageWidget` above the view, over contents that other programs may show differently
/// (0024 item 3). It has no action, and is there for as long as the document is open.
///
/// When, and which of the two it says, is the store's to say, of each document by itself:
/// `StoreView::contents_doubt`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeInDoubtPlan {
    /// Its `MessageType`.
    pub message_type: KdeMessageType,
    /// Its text, if the document says two things about what is in it.
    pub described_in_more_than_one_way: PlanMessage,
    /// Its text, if it was opened though it had been called damaged.
    pub opened_though_damaged: PlanMessage,
    /// Whether the user can close it.
    pub closable: bool,
}

impl KdeInDoubtPlan {
    /// What it says for that reason.
    pub fn message(&self, doubt: ContentsDoubt) -> &PlanMessage {
        match doubt {
            ContentsDoubt::DescribedInMoreThanOneWay => &self.described_in_more_than_one_way,
            ContentsDoubt::OpenedThoughDamaged => &self.opened_though_damaged,
        }
    }
}

/// `KMessageWidget::MessageType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMessageType {
    /// `Information`.
    Information,
    /// `Warning`.
    Warning,
    /// `Error`.
    Error,
}

// ---- asking -------------------------------------------------------------------

/// How the parameters an action binds `Ask` are gathered (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeGatheringPlan {
    /// The action that asks.
    pub action: ActionId,
    /// The dialog that asks everything at once.
    pub dialog: KdeGatheringDialog,
    /// Why this dialog.
    pub because: Because,
}

/// The dialogs that gather input. KDE's file widget takes rows of ours beside
/// it, so one dialog is always enough.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeGatheringDialog {
    /// A plain `QFileDialog`, which the platform theme makes KDE's own (0004
    /// D1.5). For a file or folder and nothing else.
    FileDialog(KdeFileDialogPlan),
    /// A `QDialog` holding a `KFileWidget` beside rows of options, as Ark's
    /// Extract dialog (0004 "Consequences").
    ///
    /// No realiser reads it yet: no action asks for more than a file so far. One that does is named in the log.
    FileWidgetWithOptions {
        /// The file widget.
        file: KdeFileDialogPlan,
        /// The rows beside it.
        options: Cow<'static, [KdeFormRow]>,
    },
    /// A `KPasswordDialog`, for a secret and nothing else.
    PasswordDialog {
        /// The parameter it answers.
        param: ParamId,
        /// What it says above the line.
        prompt: PlanLabel,
    },
    /// A `QDialog` with a `QFormLayout`.
    ///
    /// No realiser reads it yet, as above.
    FormDialog {
        /// Its title.
        title: PlanLabel,
        /// Its rows.
        rows: Cow<'static, [KdeFormRow]>,
        /// Its accepting button: a verb.
        accept_label: PlanLabel,
    },
}

/// Choosing a file or folder, on this machine: its `setSupportedSchemes` is `file` alone,
/// because a job writes through the file system and reaches no `sftp:` or `smb:`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeFileDialogPlan {
    /// The parameter it answers.
    pub param: ParamId,
    /// What can be chosen.
    pub mode: KdeFileDialogMode,
    /// Which files it lists.
    pub offers: KdeFileFilter,
    /// The dialog's title.
    pub title: PlanLabel,
    /// What its accepting button says: `setLabelText(Accept, …)`. `None`: KDE's own word, which
    /// is "Open" for a folder too, or "Save".
    pub accept_label: Option<PlanLabel>,
}

/// Which files a file dialog lists: its `setMimeTypeFilters`.
///
/// Stated because the definition cannot: a parameter that takes files does not
/// say which ("Open" wants documents, "Add" wants anything). Its content types
/// are the declared kind's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeFileFilter {
    /// No filter. Always so when choosing a folder.
    Anything,
    /// The MIME types of these kinds of document, and `application/octet-stream`,
    /// which Qt shows as "All files". Every name comes from the MIME database, so
    /// the plan words none.
    Documents(Cow<'static, [DocumentKindId]>),
}

/// `QFileDialog::FileMode`, with the accept mode it implies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeFileDialogMode {
    /// `ExistingFile`.
    ExistingFile,
    /// `ExistingFiles`.
    ExistingFiles,
    /// `Directory`.
    Directory,
    /// `AnyFile`, with `AcceptSave`.
    SaveFile,
}

/// One parameter, asked in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeFormRow {
    /// The parameter.
    pub param: ParamId,
    /// Its label. The colon KDE puts after one is the realiser's `QFormLayout`
    /// convention and is not in the text.
    pub label: PlanLabel,
    /// The widget.
    pub control: KdeFormControl,
}

/// The widgets for entering a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeFormControl {
    /// `QLineEdit`: text.
    LineEdit,
    /// `KPasswordLineEdit`: a secret.
    PasswordLineEdit,
    /// `QCheckBox`: yes or no. Its label is its own text.
    CheckBox,
    /// `QComboBox`: one of a few.
    ComboBox,
    /// `QSpinBox`: a number.
    SpinBox,
}

/// What happens when a person invokes a destructive action (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeConsequencePlan {
    /// The action.
    pub action: ActionId,
    /// Whether anybody is asked.
    pub before: KdeBeforeConsequence,
    /// Why.
    pub because: Because,
}

/// What precedes a destructive action.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeBeforeConsequence {
    /// This box.
    Ask(KdeMessageBoxPlan),
    /// Nothing: the realiser answers `Proceed` and shows nothing.
    ProceedWithoutAsking,
}

/// How a declared question is put.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeQuestionPlan {
    /// The question.
    pub question: QuestionId,
    /// The box that asks it.
    pub message_box: KdeMessageBoxPlan,
    /// Why its choices are laid out like this.
    pub because: Because,
}

/// A `KMessageBox`. Unlike an alert elsewhere, its question is a sentence in
/// the body, and its title names the matter (0015 "Why").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeMessageBoxPlan {
    /// Which icon and sound it comes with.
    pub kind: KdeMessageBoxKind,
    /// The window's title.
    pub title: PlanLabel,
    /// What it says. Never empty: `KMessageBox` always has a text.
    pub text: KdeMessageBoxText,
    /// `Dangerous`: Return does not go ahead.
    pub dangerous: bool,
    /// Its buttons: at most a primary, a secondary and one that cancels, which
    /// is what `KMessageBox` has. The style orders them on screen.
    pub buttons: Cow<'static, [KdeMessageBoxButton]>,
}

/// What a message box says.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMessageBoxText {
    /// Sentences.
    Message(PlanMessage),
    /// The question's heading, for a question that declares no body.
    Heading(PlanLabel),
}

/// The families of `KMessageBox` functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMessageBoxKind {
    /// `questionTwoActions` and `questionTwoActionsCancel`.
    Question,
    /// `warningContinueCancel`, `warningTwoActions` and
    /// `warningTwoActionsCancel`.
    Warning,
}

/// A button of a message box.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeMessageBoxButton {
    /// Which of the box's buttons it is.
    pub position: KdeMessageBoxPosition,
    /// What pressing it tells the store.
    pub answer: KdeMessageBoxAnswer,
    /// Its text and icon.
    pub gui_item: KdeGuiItem,
}

/// `KMessageBox::ButtonCode`, as far as it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMessageBoxPosition {
    /// `PrimaryAction`, or `Continue` where there is only one and "Cancel".
    Primary,
    /// `SecondaryAction`.
    Secondary,
    /// `Cancel`: also Escape, and closing the box.
    Cancel,
}

/// What a button means to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeMessageBoxAnswer {
    /// `PromptAnswer::Dismissed`, or what a [`KdeJobQuestionCancel`] says.
    Dismiss,
    /// `PromptAnswer::Proceed`, to a consequence or to `PromptQuestion::JobsUnfinished`; and to a job
    /// that asks whether to go ahead, `JobPromptAnswer::GoAhead`.
    Proceed,
    /// `PromptAnswer::Chose`, to a declared question.
    Choose(ChoiceId),
}

/// A `KGuiItem`: what a button says and shows.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeGuiItem {
    /// `KStandardGuiItem::del()`.
    StandardDelete,
    /// `KStandardGuiItem::cancel()`.
    StandardCancel,
    /// One of ours.
    Custom {
        /// Its text.
        label: PlanLabel,
        /// Its icon.
        icon: Option<KdeIconName>,
    },
}

// ---- settings -------------------------------------------------------------------

/// The `KConfigDialog` (0045 sections 5 and 7), over the window it was asked for in, and one for the app: asked for again it comes to the front
/// (`KConfigDialog::showDialog`). It is not modal, as Dolphin's is not.
///
/// It is a form over a `KConfigSkeleton` in memory, and what is typed into it holds only when somebody says so. Its title, "Configure", and its buttons
/// are KDE's: "Defaults", "OK", "Apply" and "Cancel". KDE gives an access key to all that the plan has none for (`KAcceleratorManager`). What each does with the store is 0045 section 5; `SettingsForm` in the store has the rules.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSettingsPlan {
    /// When a change is asked for.
    pub taken: KdeSettingsTaken,
    /// How its pages are chosen between.
    pub face: KdePageDialogFace,
    /// Whether it has KDE's "Help" too, which opens the handbook.
    pub has_help: bool,
    /// The dialog is never narrower, in logical pixels. A longer line makes it wider.
    pub least_width: u32,
    /// Its pages, in order.
    pub pages: Cow<'static, [KdeSettingsPagePlan]>,
    /// What stands under a control whose setting an administrator has set, in place of its own explanation. The control is disabled, and its label too.
    pub locked: PlanMessage,
    /// The `KMessageWidget` at the top of each page while nothing can be stored (`SettingChangeable::NoStorage`), above controls that are all disabled. The
    /// store has the reason, which is for the log. No administrator is blamed.
    pub no_storage: PlanMessage,
    /// Its `MessageType`.
    pub no_storage_type: KdeMessageType,
    /// Why so.
    pub because: Because,
}

/// When what somebody has changed in the dialog is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeSettingsTaken {
    /// With "Apply" and "OK": all that was changed, in one `SettingsChangeRequested`.
    OnApply,
}

/// `KPageDialog::FaceType`, as far as it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdePageDialogFace {
    /// `Auto`: the page alone if there is one, a list of them with their icons if there are more.
    Auto,
    /// `List`: the list also for one.
    List,
}

/// A page: a `QFormLayout` with `formAlignment` in the middle, as Dolphin's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSettingsPagePlan {
    /// Which page.
    pub page: SettingsPageId,
    /// Its name in the list, and its header.
    pub title: PlanLabel,
    /// Its icon in the list.
    pub icon: KdeIconName,
    /// Its groups, in order, with some room between them and no line or frame.
    pub groups: Cow<'static, [KdeSettingsGroupPlan]>,
}

/// Settings that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSettingsGroupPlan {
    /// What stands in the column of labels in front of the group's first control, if that is a check box; else it has a row of its own above them. The colon after
    /// it is the realiser's, as that of every label in front of a control.
    pub title: Option<PlanLabel>,
    /// Its rows, in order.
    pub rows: Cow<'static, [KdeSettingRowPlan]>,
}

/// One setting. Its widget is named `kcfg_` and the setting's id, by which `KConfigDialogManager` finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSettingRowPlan {
    /// The setting.
    pub setting: SettingId,
    /// What it is set with.
    pub control: KdeSettingControl,
    /// What it is called: the text of a check box, or what stands in front of any other control. It is that control's accessible name as well.
    pub label: PlanLabel,
    /// What it changes, in a line under the control, if there is more to say.
    pub explanation: Option<PlanMessage>,
    /// Why this control.
    pub because: Because,
}

/// The widgets that something is set with.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeSettingControl {
    /// `QCheckBox`: yes or no.
    CheckBox,
    /// `QRadioButton`s, one under the other, in a flat `QGroupBox` without a title, which has the name: `KConfigDialogManager` then keeps the index of the one that
    /// is chosen, and whoever fills the form makes a [`ChoiceId`] of it. One of a few.
    RadioButtons {
        /// They, in order.
        choices: Cow<'static, [KdeSettingChoicePlan]>,
    },
    /// `QComboBox`: one of more than a few, with the same index.
    ///
    /// No realiser reads it yet: no setting has so many choices. One that has is named in the log.
    ComboBox {
        /// They, in order.
        choices: Cow<'static, [KdeSettingChoicePlan]>,
    },
    /// `QSpinBox`: a number, by the bounds that the setting declares.
    SpinBox,
    /// `QLineEdit`: text.
    LineEdit,
    /// `KUrlRequester` for a folder on this machine: a line to type in, and KDE's button that opens a dialog.
    ///
    /// No realiser reads it yet: no setting is a folder so far. One that is is named in the log.
    FolderRequester {
        /// The line's placeholder while no folder is chosen.
        none: PlanLabel,
    },
}

/// One of the choices of a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSettingChoicePlan {
    /// The choice.
    pub choice: ChoiceId,
    /// What it says.
    pub label: PlanLabel,
}

// ---- jobs and automation ------------------------------------------------------

/// Where the job of one operation shows (0002 D6.3; 0004 D5.4).
///
/// A job is one `KJob`, made when the store first has it and registered with every surface
/// named here. It is a view of `StoreJobState` and holds nothing of its own (0012 C8):
///
/// - Its `description` is the [`activity`](Self::activity), then `about_label` with
///   `StoreJobState::archive`, then `destination_label` with the folder it writes to, if it
///   writes. The property `destUrl` is that folder, with which Plasma offers to open it.
/// - Its capabilities are `Killable | Suspendable`. `doKill`, `doSuspend` and `doResume`
///   dispatch `Intent::JobControlRequested` and answer `true`. So a job that was told to stop,
///   wherever that was done, is shown no more from then on (0012 Deferred 3, settled by
///   `docs/research/kde.md`, "Cancel": `false` lets KDE's own window crash the app).
/// - Otherwise it ends when the job has. One whose operation serves `TheDocument` ends when that
///   document closes, without waiting for the worker: its event loop locker would keep the
///   process (0027 item 3.5).
/// - If the job outlives windows, a second `KJob`, which is shown nowhere, keeps the process
///   until a job that was told to stop has cleaned up and ended.
///
/// When the last window closes nothing is done about a job. It is registered already, and its
/// `KJob` keeps the process until it has ended. No other hold is added (0027 item 3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobPlan {
    /// The operation.
    pub operation: OperationId,
    /// What it is called while it runs: `KJob::description`'s title.
    pub activity: PlanLabel,
    /// The same act as `activity`, as a bare verb: "Extract". In a title, so without an access key.
    pub act: PlanLabel,
    /// The button that goes on although it makes too much, if its job may ask: "Extract Anyway". With its access key. It takes
    /// the place of `{go_on}` in the question of [`KdeGoAheadPlan`].
    pub go_on: Option<PlanLabel>,
    /// The label before what it works on: "Archive".
    pub about_label: PlanLabel,
    /// The label before the folder it writes to: "Destination".
    pub destination_label: PlanLabel,
    /// Where it shows while a window of its document is open.
    pub with_window: Cow<'static, [KdeJobSurface]>,
    /// Where it shows when none is, as when the file manager started it, or when that window
    /// has closed since. What is only among the others goes with the window.
    pub without_window: Cow<'static, [KdeJobSurface]>,
    /// The job's property `immediateProgressReporting`: skip the tracker's delay
    /// before it shows anything (0004 D5.4).
    pub reports_progress_immediately: bool,
    /// Why there.
    pub because: Because,
}

/// The places a KDE app shows a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeJobSurface {
    /// `KIO::getJobTracker()`: Plasma's notifications, or where no job-view server says that
    /// it is there, KDE's own progress window. KDE finds out which, for each job as it is
    /// registered. The realiser neither asks nor adds a window of its own (0027 item 3).
    ///
    /// Closing KDE's window cancels the job. That is KDE's, and stays (0027 item 4.4).
    KioJobTracker,
    /// A row at the bottom of the window, below the tabs, as Ark has beside the other: the
    /// `activity`, the archive's name, and the job's widget of a `KStatusBarJobTracker` with its
    /// "Stop" and in the mode `ProgressOnly`. It says of a job what the class does not:
    /// that it waits for an answer, in the place of the activity.
    ///
    /// It waits half a second before it shows, as KDE's trackers do, unless the job
    /// [`reports_progress_immediately`](KdeJobPlan::reports_progress_immediately). The window keeps its height for it: the list
    /// gives way.
    WindowJobTracker,
}

/// Why a job waits that has not begun: a line for each `JobQueueReason` (0034 item 6). None is empty (C12).
///
/// How many jobs there may be is not said: a person can do nothing with the number.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobQueuedWords {
    /// `JobsAtOnce`: as many as may be are at work.
    pub at_once: PlanLabel,
    /// `JobsOnDestinationDevice`: another writes to the same disk.
    pub same_device: PlanLabel,
    /// `JobsUnfinished`: too many others stand still. It is the only one that a person can do something about, and
    /// says what.
    pub unfinished: PlanLabel,
}

/// What is said of a job that makes folders and has done nothing else yet (`JobProgressSnapshot::folders_being_made`,
/// 0036 section 1).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobMakingFoldersWords {
    /// "{done}" and "{total}", both numbers of folders.
    pub of_a_known_total: PlanLabel,
    /// If nobody knows how many it will be: "{done}".
    pub of_an_unknown_total: PlanLabel,
    /// What the job's bar measures meanwhile: `KJob::setProgressUnit`. Afterwards it is `Bytes` again.
    pub bar_measures: KdeJobUnit,
}

/// `KJob::Unit`, as far as a bar measures it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeJobUnit {
    /// `Bytes`.
    Bytes,
    /// `Directories`.
    Directories,
}

/// How the questions of a running job are put: a field for each kind there is, so that none
/// can be left out (0018 item 4).
///
/// Each is shown with `open()` or `show()` and never `exec()`. Its parent is the window of the
/// job's document while there is one. Otherwise it has none, is shown at once, and has
/// `WA_ShowWithoutActivating`, since nobody may be expecting it. If its window closes it is
/// not answered, but put again without a parent (0027 items 2.3, 4.5). If the store withdraws
/// the question, it is taken down and answers nothing.
///
/// Where nothing shows Plasma's list of jobs, KDE's own window of the job comes half a second after it began, and would lie over a question that was put before
/// that and have its keys: Escape there cancels the job. So a question that is open then is brought to the front again.
///
/// What a question shows of an archive is never trusted: it goes through `legible_text`, and
/// where KDE's class reads its text as HTML, `<` and `&` are escaped.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobQuestionsPlan {
    /// `JobPromptQuestion::Conflict`.
    pub name_taken: KdeNameTakenPlan,
    /// The same question where what is there is a folder, which nothing replaces.
    pub name_taken_by_a_folder: KdeNameTakenByAFolderPlan,
    /// `JobPromptQuestion::Password`.
    pub password: KdeJobPasswordPlan,
    /// `JobPromptQuestion::EntryFailed`.
    pub entry_failed: KdeEntryFailedPlan,
    /// `JobPromptQuestion::GoAhead`.
    pub go_ahead: KdeGoAheadPlan,
    /// What every surface says of a job while a question of its is open:
    /// `KJob::infoMessage`.
    pub while_unanswered: PlanLabel,
}

/// Something already has the name of an entry: a `KIO::RenameDialog`.
///
/// Its options are `RenameDialog_Overwrite`, `RenameDialog_MultipleItems` and
/// `RenameDialog_Skip`, so it has a field for another name too. Its `dest` is `existing.path`, of which KDE
/// finds a preview, the size and the date. Its `src` is by [`source`](Self::source). In an archive it is the archive's path with the entry's
/// after it, with `sizeSrc` from `incoming`, and as Ark has it under the scheme by which KDE goes into such an archive
/// (`KProtocolManager::protocolForArchiveMimetype`: `zip:/home/…/a.zip/b.txt`), from which KDE finds the date too. Without a worker for the
/// type, or if the archive's contents are in doubt and KDE may read others, the scheme is
/// `archive`, which no worker has, so that nothing is looked for. Of any other document it is a `file:` address, the document's path with
/// the item's label after it, where there is nothing for KDE to find; and not the document's address alone, or KDE would show the document's
/// date and preview as those of the incoming file (0052 section 5). It is never
/// `incoming.path`: the dialog writes the path of `src` above everything else, and that one is
/// in the staging folder, of which nobody knows. What is lost is the incoming file's preview, and that KDE says of two files that they are identical.
///
/// No modification time is given. With one KDE says that this file is the more recent, whatever
/// the other is, and with both it offers "Overwrite older files", which is no answer a job takes.
///
/// | `result()` | `JobPromptAnswer` |
/// |---|---|
/// | `Result_Skip`, `Result_AutoSkip` | `Conflict` with `Skip`, for `ThisOne`, for `AllOfThisKind` |
/// | `Result_Overwrite`, `Result_OverwriteAll` | `Conflict` with `Overwrite`, likewise |
/// | `Result_Rename` | `KeepBothAs` with the file name of `newDestUrl()` |
/// | `Result_AutoRename`, which is "Rename" with "Apply to All" | `Conflict` with `KeepBoth`, for `AllOfThisKind` |
/// | `Result_Cancel`, which is Escape too | [`cancel`](Self::cancel) |
///
/// Whether there can be such a name is the engine's to say. If the question has `refused`, the last
/// answer was a name that cannot be, and this dialog has no place to say why. So a
/// `KMessageBox::error` comes first, titled [`refused_title`](Self::refused_title), with that failure's
/// `what` and `remedy`; and once it has been read, this dialog (0028 item 6).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeNameTakenPlan {
    /// The dialog's title.
    pub title: PlanLabel,
    /// The title of the box that says why a name was refused.
    pub refused_title: PlanLabel,
    /// Where it says that the file comes from which wants the name.
    pub source: KdeNameTakenSource,
    /// What its "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why this dialog.
    pub because: Because,
}

/// What has the name is a folder, `JobFileKind::Folder`. The dialog is that of [`KdeNameTakenPlan`], but for its title and its options, which are
/// those that KIO gives it for a file that meets a folder: `RenameDialog_MultipleItems`, `RenameDialog_Skip` and `RenameDialog_DestIsDirectory`, without
/// `RenameDialog_Overwrite`, for the folder is not replaced whatever is answered (0008 amendment 60). Without that option KDE compares nothing. It says with
/// the whole path of the folder that an "older", a "more recent" or a "similar" item exists, by the times of both, so here they are given, if both are known.
/// If not, none is, and the item is "similar".
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeNameTakenByAFolderPlan {
    /// The dialog's title.
    pub title: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// How the `src` of [`KdeNameTakenPlan`] is written, which a person reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeNameTakenSource {
    /// By the scheme by which KDE goes into such an archive, else `archive:`. Every kind of document of the app is an archive.
    InTheArchive,
    /// `file:`, under the document's own path.
    UnderTheDocument,
}

/// An entry, or the archive as a whole, is locked: a `KPasswordDialog` without flags, whose
/// "OK" is disabled while nothing is typed.
///
/// The answer is `JobPromptScope::AllOfThisKind`: which entries a password opens is found by
/// trying, so there is nothing to ask about its reach.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobPasswordPlan {
    /// `setPrompt`, which reads it as HTML, if `for_entry` names one. Its arguments are `{item}` and `{worked_on}`.
    pub prompt_for_entry: PlanMessage,
    /// The same if all of it is locked: `{worked_on}`.
    pub prompt_for_the_whole: PlanMessage,
    /// `showErrorMessage`, from the second `attempt` on.
    pub after_a_wrong_one: PlanMessage,
    /// What its "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why this dialog.
    pub because: Because,
}

/// One entry could not be done, and the others can: a `KIO::SkipDialog` with
/// `SkipDialog_MultipleItems`. Its text is the entry's name, the failure's `what`, which need not
/// say what it happened to, and its `remedy`, each in a line of its own.
///
/// | Its result | `JobPromptAnswer::EntryFailed` |
/// |---|---|
/// | `Result_Retry` | `Retry`, for `ThisOne` |
/// | `Result_Skip`, `Result_AutoSkip` | `Skip`, for `ThisOne`, for `AllOfThisKind` |
/// | `Result_Cancel`, which is Escape too | [`cancel`](Self::cancel) |
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeEntryFailedPlan {
    /// What its "Cancel" does.
    pub cancel: KdeJobQuestionCancel,
    /// Why this dialog.
    pub because: Because,
}

/// A job would make so much that somebody should agree to it first (0036 section 4): a message box, for KDE has no
/// dialog of its own for it. One with four texts, two for each doubt.
///
/// | `JobDoubt` | Its words | Arguments |
/// |---|---|---|
/// | `ManyUnlistedFolders`, all of them counted | those of [`message_box`](Self::message_box) | `{worked_on}`, `{item_count}`, `{folders}` |
/// | the same of an archive that is counted as it is read | [`so_far`](Self::so_far) | the same |
/// | `NotEnoughRoom` for its bytes | [`lacks_bytes`](Self::lacks_bytes) | `{destination}`, `{needed}`, `{free}` |
/// | `NotEnoughRoom` for its files, links and folders | [`lacks_files`](Self::lacks_files) | the same |
///
/// Which of the last two it is, and the two numbers, `JobRoomLacking::of` says. `{destination}` is the
/// name of the folder that the job writes to. What is asked about is what the job extracts, which may be a
/// part of the archive: so no text says that the archive *is* so much.
///
/// Where the number that a text counts by is 1 it has another text: [`text_of_one`](Self::text_of_one), and that of
/// [`KdeGoAheadWords`]. That number is `{item_count}` where folders are asked about, and `{needed}` of files.
///
/// The texts are true of every operation and name none (0051). What "this" is stands above whichever is said, as a paragraph of
/// its own: [`about`](Self::about), then an empty line, in the text of the message box. The answer [`Proceed`](KdeMessageBoxAnswer::Proceed) is
/// called `{go_on}`, and in its place goes, whole and with its access key, [`KdeJobPlan::go_on`] of the job's operation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeGoAheadPlan {
    /// The box. Its [`Proceed`](KdeMessageBoxAnswer::Proceed) is `JobPromptAnswer::GoAhead`, and its
    /// [`Dismiss`](KdeMessageBoxAnswer::Dismiss) is [`cancel`](Self::cancel).
    pub message_box: KdeMessageBoxPlan,
    /// "{activity} “{worked_on}”", as the job is called in its row: a paragraph above whichever text is said, always.
    pub about: PlanLabel,
    /// In place of its text, if it is one item that would make so many.
    pub text_of_one: PlanMessage,
    /// If there is no end of them in sight.
    pub so_far: KdeGoAheadWords,
    /// If the disk has too few bytes free. Both are sizes.
    pub lacks_bytes: KdeGoAheadWords,
    /// If it can take too few more files. Both are numbers.
    pub lacks_files: KdeGoAheadWords,
    /// What its "Cancel" does, and Escape with it.
    pub cancel: KdeJobQuestionCancel,
    /// Why it asks at all, and so.
    pub because: Because,
}

/// What the box of a [`KdeGoAheadPlan`] says in place of its own words.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeGoAheadWords {
    /// In place of its title.
    pub title: PlanLabel,
    /// In place of its text.
    pub text: PlanMessage,
    /// In place of that, if the text counts by 1. `None` for sizes, which count nothing.
    pub text_of_one: Option<PlanMessage>,
}

/// What the "Cancel" of a job's question does. KDE's dialogs cannot tell it from Escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub enum KdeJobQuestionCancel {
    /// `Intent::JobControlRequested` with `JobControl::Cancel`, which takes the question away.
    /// What it has moved to its place stays; of a job that makes one new folder that is nothing, for its
    /// staging is removed as a whole (0028 item 7).
    StopJob,
    /// `JobPromptAnswer::Dismissed`: the least that can be done, and the job goes on.
    Dismiss,
}

/// The title of a box that is about what one job works on, or was to. KDE adds the app's name.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeTitleOfWorkedOn {
    /// With its `{worked_on}`.
    pub named: PlanLabel,
    /// For one that has no name to show, being inside another (0006 D1.2).
    pub nameless: PlanLabel,
}

/// What a box is called that says that something was not done: a job that failed, or what was refused before it began.
/// One cause has one name (0030 section 4), so both take it from here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeNotDonePlan {
    /// "Could Not {act} {worked_on}", and "Could Not {act}", which is also for several things of one operation. `{act}` is
    /// [`KdeJobPlan::act`].
    pub title: KdeTitleOfWorkedOn,
    /// Why so.
    pub because: Because,
}

/// What is said when a job has ended (0033 sections 4 to 6). A box here is shown as a question of the job would be:
/// over the window of its document, or by itself, and never waited for.
///
/// Of a job that is done there is a sentence for each `JobAccountClass` of which there was something, in the order in which they are
/// here, for one thing and for `{count}` of them. Each is whole, and where several are said they stand one after the other.
///
/// | How it ended | Its document has a window | It has none |
/// |---|---|---|
/// | *Completed*, `JobEndStanding::Plain` | nothing but what its surfaces do | the same |
/// | *Completed*, `AsChosen` | [`message`](Self::message) | the sentence is the job's `infoMessage` before it ends, for Plasma |
/// | *Completed*, `NeedsAttention` | [`message`](Self::message), with [`report`](Self::report) behind its button | the report itself |
/// | *Cancelled*, and nothing is there of it | nothing | the same |
/// | *Cancelled*, and it had finished something | [`message`](Self::message), with one of the four sentences of it | nothing: a box would be louder than the fact. The log has it, until 0053 is built |
/// | *Cancelled*, and it left something behind unfinished | a `KMessageBox::information` with those words, and before them the sentence of what it had finished, if that is anything. The page does not say it too | the same |
/// | *Failed* | the `KJob` ends with the failure's `what` as its `errorText`, which is what Plasma shows; and a `KMessageBox::error` with `what` and `remedy`, because KDE's own window closes without a word. Not if the window shows it: a listing's failure is [`KdePartRealisation::Unreadable`]'s to say | the same |
///
/// KDE's own window of a job shows an `infoMessage` only behind its arrow. So without Plasma nobody is told of what was kept as they chose,
/// where there is no window; no surface calls that a plain success (0033 Deferred 3).
///
/// The box of a failure is titled by [`KdePlan::not_done`], that of what was left behind by [`left_behind_title`](Self::left_behind_title), and the report by its
/// own [`title`](KdeJobReportPlan::title): what came of the job, and never its activity, which is what it was called while it ran (0059). The text of a box, but for the report's, is put into [`line`](Self::line), which names the archive: the box may be over a window that shows
/// another by then, or over none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobEndingsPlan {
    /// `LeftOut`: something is not there.
    pub left_out_one: PlanMessage,
    /// The same of several.
    pub left_out_many: PlanMessage,
    /// `LeftIncomplete`: something is there that should not be.
    pub left_incomplete_one: PlanMessage,
    /// The same of several.
    pub left_incomplete_many: PlanMessage,
    /// `CalledOtherwise`: something is there under another name than in the list.
    pub called_otherwise_one: PlanMessage,
    /// The same of several.
    pub called_otherwise_many: PlanMessage,
    /// `KeptAsChosen`: what was there before stayed, as somebody wanted.
    pub kept_as_chosen_one: PlanMessage,
    /// The same of several.
    pub kept_as_chosen_many: PlanMessage,
    /// A job that was cancelled had finished one thing by then, which is whole and stays (`JobInPlace`, 0070). Never of a thing that is
    /// unfinished. True also if somebody has removed it since.
    pub in_place_one: PlanMessage,
    /// The same of `{count}`.
    pub in_place_many: PlanMessage,
    /// `may_be_more`, and some are certain: how many there are nobody can know.
    pub in_place_some: PlanMessage,
    /// `may_be_more`, and none is certain.
    pub in_place_perhaps: PlanMessage,
    /// Which `{worked_on}` it is about, and the `{message}`.
    pub line: PlanLabel,
    /// The title of the box about what a cancelled job left behind.
    pub left_behind_title: KdeTitleOfWorkedOn,
    /// How it is said in the window of the job's document.
    pub message: KdeJobEndMessagePlan,
    /// Which things were not done as asked, and why.
    pub report: KdeJobReportPlan,
    /// What is told of the files that an earlier run of the app left behind.
    pub leftover: KdeLeftoverMessagePlan,
    /// Why it is said at all, and like this.
    pub because: Because,
}

/// The `KMessageWidget` in the page of a job's document, in the header position and below any other, that says how the job ended.
///
/// A page has one. It shows the newest job that has something to tell, and closing it shows the next. Its close button is KDE's own, and puts
/// the job away: `Intent::EndedJobPutAway`. What needs attention stays until then, or until the window closes; what was as somebody chose goes also
/// when another job of the document begins (0033 section 5).
///
/// Of a job that was cancelled and had finished something it says how much, and has the button [`KdeLeftoverMessagePlan::open_folder`] with that one's
/// icon, which shows `StoreJobState::destination`. Without a destination there is no button (0070 section 4).
///
/// It comes by itself, so the row under the pointer stays under it (0047 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobEndMessagePlan {
    /// Its type, if something is missing, or is there that should not be.
    pub if_something_is_missing: KdeMessageType,
    /// If nothing is, and things have other names.
    pub if_only_names_differ: KdeMessageType,
    /// If all was as somebody chose.
    pub if_as_chosen: KdeMessageType,
    /// If it was cancelled, and what it had finished is there.
    pub if_things_were_left: KdeMessageType,
    /// Its button, which shows the [report](KdeJobReportPlan) over the window: there only if there are names (`StoreView::job_account`).
    pub details: PlanLabel,
    /// That one's icon.
    pub details_icon: KdeIconName,
    /// Why so.
    pub because: Because,
}

/// The report of a job that did not do everything as asked: a `KMessageDialog` of the information kind with `setListWidgetItems`, shown and never
/// `exec()`ed. It is made of `StoreView::job_account`.
///
/// Its list is flat, and has for each `JobAccountClass`, in their order, the class' sentence as an item, and then an item for each thing: what the archive
/// calls it, and in lines below that why it is not there and what can be done (the failure's `what` and `remedy`), or [`now_called`](Self::now_called).
/// Of `KeptAsChosen` there is the sentence alone. KDE's list wraps nothing and scrolls sideways instead, so each of these is a line of its own.
/// All of it goes through `legible_text`.
///
/// Over a window it is asked for. Without one it comes by itself, and then it is all that anybody is told: it names the archive.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeJobReportPlan {
    /// Its title, whether somebody asked for it or it came by itself.
    pub title: KdeTitleOfWorkedOn,
    /// What stands above the list: `{worked_on}`.
    pub text: PlanMessage,
    /// Where a thing is that has another name: `{name}` is its place, from the destination on.
    pub now_called: PlanMessage,
    /// The last item of a class of which one thing is not named.
    pub not_named_one: PlanMessage,
    /// The same of `{count}`.
    pub not_named_many: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// A `KMessageWidget` for each `StoreLeftover`: what an earlier run of the app made and could not remove (0033 section 6). It is at the top of the first
/// window there is, above the tabs, since it is about none of them. It never opens a window by itself, and does not keep the process.
///
/// Its first line is [`heading`](Self::heading), bold as in [`KdeUnreadablePlan`], then the places, one to a line, and the message. Its close button is
/// KDE's own, and dispatches `Intent::LeftoverPutAway`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeLeftoverMessagePlan {
    /// Its type.
    pub message_type: KdeMessageType,
    /// What it is about.
    pub heading: PlanLabel,
    /// `WillTryAgain`.
    pub will_try_again: PlanMessage,
    /// `FolderNotThere`: the folders that they are in were not there when the app looked.
    pub folder_not_there: PlanMessage,
    /// `GivenUp`.
    pub given_up: PlanMessage,
    /// The button that shows `StoreLeftover::folder_to_show` in the file manager: the folder around the first of the places, and never that
    /// itself, which may be a file. If the store has no such folder there is no button. By `KIO::OpenUrlJob`, whose own box says so if the folder has gone
    /// since: no text of ours is needed.
    pub open_folder: PlanLabel,
    /// That one's icon.
    pub open_folder_icon: KdeIconName,
    /// Why so.
    pub because: Because,
}

/// How somebody is told that what they have just asked for was not done, and why: one box for each
/// `StoreRefusalReport` of a turn, however much is in it (0030 item 4).
///
/// It is a `KMessageBox` of the error kind, over the window of the report's `beside`. If that is `None`, or has no window any
/// more, it has no parent, as Ark's, and is never put over another window of ours; no window is opened for it, it asks for
/// the focus as any window does that somebody's gesture opens, and the process stays until it has closed. But an app that was
/// told to quit does not wait for it. It is shown and never `exec()`ed. It stays over the window in which the gesture was
/// made, also if the tab goes to another meanwhile.
///
/// Its title is [`KdePlan::not_done`]'s, if all are of one operation that is a job. Otherwise it is KDE's own for an error,
/// which it gives a box without a title. One refusal is said in the box's text. Several are its
/// list, as in `KMessageBox::errorList`: all of them, for a list scrolls.
///
/// It tells and does not ask: its one button is KDE's own "OK", which tells the store nothing, and Return and Escape both
/// press it. All that comes from outside goes through `legible_text`, and is never read as HTML.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeRefusalsPlan {
    /// What is said of each: the `{name}` and the `{message}`. Of one too, since a title may be cut. What it was to
    /// be done to may have no name to show; then the message alone.
    pub line: PlanLabel,
    /// What stands above the list, if there are several.
    pub several: PlanMessage,
    /// The same, if all of them are about settings, and at least one of these is in force and could not be saved
    /// (`SettingRefusalReason::NotKept`): that it was not done would be false. One Apply can change several. It goes by the
    /// *reason*, and not by there being no operation (0047 item 3). One alone needs neither: its message says what is in force.
    pub settings_not_saved: PlanMessage,
    /// In place of the message of a refusal for the reason `Undeclared` or `BadArgument`, which was written for whoever
    /// wrote the call.
    pub mistake: PlanMessage,
    /// Why a setting could not be saved, which `KConfig` does not say.
    pub setting_not_written: KdeSettingNotWrittenPlan,
    /// Why so, and why there.
    pub because: Because,
}

/// Why a setting could not be saved: each a clause for a person, after "could not be saved: ", without a full stop.
///
/// `KConfig` says no more than that it could not write its file. So the realiser tries for itself what `QSaveFile` does, to make a file
/// beside it and to write to that, and names what the system answers. `{folder}` and `{file}` are where the settings are, as they are on the disk.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeSettingNotWrittenPlan {
    /// The disk, or what this person may use of it, is full, or the file system takes no file as large.
    pub disk_full: PlanLabel,
    /// The file system can only be read.
    pub disk_read_only: PlanLabel,
    /// The person may not write in the `{folder}`.
    pub not_allowed: PlanLabel,
    /// There is no `{folder}`, or something else has its name.
    pub no_folder: PlanLabel,
    /// Anything else that is wrong with the `{folder}`, with what the system says of it: `{error}`.
    pub folder: PlanLabel,
    /// The folder is in order, and so it is the `{file}`.
    pub file: PlanLabel,
    /// KDE wrote it, and then it was not there.
    pub gone_again: PlanLabel,
    /// The app ended before KDE was done, for which it waits `{seconds}`.
    pub not_in_time: PlanLabel,
    /// No setting of that name is offered here. That is a mistake in the app.
    pub not_known: PlanLabel,
    /// KDE did not say which file it is about.
    pub not_said: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// What the method `quit` of `/MainApplication` does, which Qt puts on the session bus in every
/// program. By itself it would close every window there is, KDE's of a running job included,
/// which cancels that, and end the process (0027 item 5).
///
/// Instead every window of the app closes, by `Intent::CloseEverythingRequested`, and
/// a job that serves the person goes on. The process ends when there is nothing left of either.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeQuitFromOutsidePlan {
    /// Whether a window with several tabs asks first ([`KdeTabsPlan::before_closing_several`]),
    /// and so stays until somebody answers.
    pub asks_before_closing_several: bool,
    /// Why.
    pub because: Because,
}

/// The app's own `QLoggingCategory`, off until somebody asks for it: with `QT_LOGGING_RULES="<category>.debug=true"`, or in KDebugSettings, which finds it by a
/// `.categories` file.
///
/// Each `StoreDiagnostic::Job` is written there as a debug message, all of them, since they are a log and nobody is told of them (0033 section 2). What
/// the app says of its own mistakes stays where it is, on `stderr`, whatever is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeLogPlan {
    /// Its name.
    pub category: Cow<'static, str>,
    /// Why so.
    pub because: Because,
}

/// The designed D-Bus interface (0004 D5.5).
///
/// Only its names. Its objects, properties and signals, and how a caller gets
/// hold of a job, wait for the ruling the roadmap wants before M4.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeAutomationPlan {
    /// The interface.
    pub interface: Cow<'static, str>,
    /// The object that serves it, beside KXmlGui's `/<component>/MainWindow_1`.
    pub object_path: Cow<'static, str>,
    /// One method per scripted operation.
    pub methods: Cow<'static, [KdeDbusMethod]>,
    /// Why it is named so.
    pub because: Because,
}

/// A method of the designed interface.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::kde))]
pub struct KdeDbusMethod {
    /// The operation it performs. Its arguments are the operation's parameters.
    pub operation: OperationId,
    /// Its member name. KDE's interfaces begin theirs with a small letter:
    /// `addSpecimens`.
    pub member: Cow<'static, str>,
}
