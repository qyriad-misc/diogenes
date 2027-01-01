//! Windows' plan: frames divided into bands, where each action is placed, the
//! keys, and the classic menu bar.
//!
//! The first group of types is the listing of 0005 D5, copied. The second is
//! what 0005 "Amendments", 5 adds: nodes for the parts of a scene, for asking,
//! and for jobs. The idioms are in `docs/research/windows.md` §1.2.
//!
//! **Both chromes are plan content** (0005 D5.1). Every frame says what its
//! WinUI islands hold *and* what its `HMENU` menu bar holds. Which one is drawn is
//! an option of the process and no input to any rule.

use std::borrow::Cow;

use diogenes_ui_model::{
    ActionId, ChoiceId, CollectionId, ColumnId, ContentsDoubt, DocumentKindId, EmptyListCase, JobCircumstance, ObservableId, OperationId, ParamId, PartId, QuestionId, SceneId, SettingId, SettingsPageId, SortDirection
};

use crate::{Because, DocumentPlacementPlan, PlanJobLineOrder, PlanJobLineWords, PlanLabel, PlanMessage, PlanPlaceholderCondition, SettingDefaultPlan, PlannedColumnMemory, PlannedSortOffer, PlanTold};

/// A whole application's interface on Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPlan {
    /// Every action offered on Windows, in definition order.
    pub actions: Cow<'static, [WindowsActionPlan]>,
    /// The commands that Windows' own apps have and no app declares (0001 D4.6; 0021 item 5). The realiser carries them out at once, and the store
    /// hears nothing of the command itself.
    pub catalog: Cow<'static, [WindowsCatalogCommandPlan]>,
    /// One per scene offered here.
    pub scenes: Cow<'static, [WindowsScenePlan]>,
    /// What shows when the app is started with nothing to open.
    pub empty_start: WindowsEmptyStartPlan,
    /// How input is gathered, for every action that asks (0002 D10.4, C7).
    pub gathering: Cow<'static, [WindowsGatheringPlan]>,
    /// What happens before every destructive action (0002 D10.4, C8).
    pub consequences: Cow<'static, [WindowsConsequencePlan]>,
    /// How each declared question is put (0002 D10.4, C12).
    pub questions: Cow<'static, [WindowsQuestionPlan]>,
    /// Where each operation that runs as a job shows (0002 D10.4, C11).
    pub jobs: Cow<'static, [WindowsJobPlan]>,
    /// What those places show of a job, and what is said when one has ended.
    pub job_presentation: WindowsJobPresentationPlan,
    /// How each question is put that a running job can have (0018 item 4).
    pub job_questions: WindowsJobQuestionsPlan,
    /// What is asked if [`Quit`](WindowsActionEffect::Quit) is invoked while a job runs that would
    /// outlive the frames: `PromptQuestion::JobsUnfinished`.
    ///
    /// `None` where no action ends the process, and by the standard rules none does (0027
    /// item 5; C15).
    pub quit_with_jobs: Option<WindowsQuitQuestionPlan>,
    /// How it is said that something was not done, to whoever has just asked for it (0030 item 4).
    pub refusals: WindowsRefusalsPlan,
    /// What each setting offered here is until the person sets it (0048 section 3; C17).
    pub setting_defaults: Cow<'static, [SettingDefaultPlan]>,
    /// The Settings frame. `None` where no action that is offered presents it
    /// ([`ShowSettings`](WindowsActionEffect::ShowSettings)).
    pub settings: Option<WindowsSettingsPlan>,
    /// How a row says that other programs may see something else in its place, whichever list it is in.
    pub row_in_doubt: WindowsRowInDoubtPlan,
    /// How a row says what is hidden in its name, whichever list it is in.
    pub spelled_name: WindowsSpelledNamePlan,
    /// What scripts call things (0002 D10.4, C9).
    pub automation: WindowsAutomationPlan,
}

/// A run-time fact a node can wait for (0001 D4.2).
///
/// Closed. A new run-time fact is a new variant, which every realiser must then
/// match, or it is a declared observable (0001 D4.3). Which chrome is drawn is
/// not one: that is a process option (0005 D5.1). Nor is a command bar's
/// overflow, which WinUI works out from
/// [`dynamic_overflow_order`](WindowsPlacement::CommandBarPrimary).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsPlanCondition {
    /// Whatever the frame does.
    Always,
    /// While the frame's client area is at least this wide.
    FrameAtLeast {
        /// The width in effective pixels, which are independent of the
        /// monitor's scale.
        epx: u32,
    },
}

/// What a person who starts the app with no file sees: a frame without a
/// document, and so with the placeholder for that.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsEmptyStartPlan {
    /// Whose frame.
    pub frame: SceneId,
    /// Why that one.
    pub because: Because,
}

// ---- 0005 D5's nouns ----------------------------------------------------------

/// Where one action surfaces on Windows (0005 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsPlacement {
    /// An `AppBarButton` among a `CommandBar`'s `PrimaryCommands`.
    CommandBarPrimary {
        /// Whether its label is shown.
        label: WindowsLabelPosition,
        /// `DynamicOverflowOrder`: lower goes into the overflow sooner, and
        /// equal ones go together. `None` leaves the property unset; how WinUI
        /// ranks that against a number is not documented
        /// (<https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.appbarbutton.dynamicoverfloworder>),
        /// so a rule had better number all of them or none.
        dynamic_overflow_order: Option<u16>,
    },
    /// In the "…" overflow: `SecondaryCommands`.
    CommandBarSecondary,
    /// In the icon row of a `CommandBarFlyout`.
    ContextFlyoutPrimary,
    /// In the list of a `CommandBarFlyout`.
    ContextFlyoutSecondary,
    /// In a menu that drops from a button of the command bar: [`WindowsCommandMenuPlan`].
    CommandBarMenu,
    /// Nowhere but its keys. (It is still in the classic menu bar.)
    AcceleratorOnly,
}

/// Whether a command bar button shows its label: `AppBarButton.LabelPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsLabelPosition {
    /// Where the bar puts labels; see
    /// [`WindowsCommandBandPlan::labels`].
    Default,
    /// Not at all. It is then its tooltip.
    Collapsed,
}

/// Where one action is placed, and its keys (0005 D5).
///
/// It says on which kinds of surface; the band and flyout plans of a frame say
/// which frame, and in what order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPlacedAction {
    /// The action. Its wire id is the `AutomationId` of every element it
    /// becomes (0005 D5.2).
    pub action: ActionId,
    /// Everywhere it is. Empty for what is on no WinUI surface and has no keys of
    /// its own, such as what only the [activation](WindowsCollectionBandPlan::activation)
    /// of an item does. (It is still in the classic menu bar.)
    pub placements: Cow<'static, [WindowsPlacement]>,
    /// Its key tip on a WinUI surface. The classic menu bar has its own, since a
    /// clash is a matter of one surface.
    pub access_key: Option<WindowsAccessKey>,
    /// Its keys, whatever has focus.
    pub accelerator: Option<WindowsAccelerator>,
    /// Why there, with those keys.
    pub because: Because,
}

/// The letter pressed after Alt: `UIElement.AccessKey`, or what follows the `&`
/// in an `HMENU` item. In upper case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsAccessKey(pub char);

/// An entry of the frame's one accelerator table (0005 D5, D6.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsAccelerator {
    /// The keys.
    pub chord: WindowsKeyChord,
    /// The chord also means something to a text field (Ctrl+A, Delete, F2, Enter
    /// …), so the frame's accelerator table stands aside while a text input has
    /// focus. A rule decides this; the realiser does not classify keys.
    pub yields_to_text_input: bool,
}

/// Keys pressed together: an `ACCEL`, with `FVIRTKEY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsKeyChord {
    /// `FCONTROL`.
    pub control: bool,
    /// `FSHIFT`.
    pub shift: bool,
    /// `FALT`.
    pub alt: bool,
    /// The key.
    pub key: WindowsVirtualKey,
}

/// A virtual-key code
/// (<https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>).
/// Letters and digits are their upper-case ASCII codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsVirtualKey(pub u16);

impl WindowsVirtualKey {
    /// `VK_RETURN`.
    pub const RETURN: Self = Self(0x0D);
    /// `VK_DELETE`.
    pub const DELETE: Self = Self(0x2E);
    /// `VK_F1`. `VK_F2` to `VK_F24` follow it.
    pub const F1: Self = Self(0x70);
    /// `VK_F4`.
    pub const F4: Self = Self(0x73);

    /// The key of a letter or digit, given in either case.
    pub const fn character(character: char) -> Self {
        assert!(character.is_ascii_alphanumeric(), "only letters and digits have their character's code as their virtual-key code");
        Self(character.to_ascii_uppercase() as u16)
    }
}

/// One frame: its bands in order (commands, collection with its columns,
/// status), and the complete menu bar that classic chrome shows instead of the
/// island bands (0005 D5).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsFramePlan {
    /// Its bands, top to bottom.
    pub bands: Cow<'static, [WindowsBandPlan]>,
    /// The `HMENU` menu bar. Complete: every action offered on Windows is in it
    /// (0005 D5.5). Empty for a frame that has no commands of its own.
    pub classic_menu_bar: Cow<'static, [WindowsClassicMenu]>,
    /// Why it is divided like this.
    pub because: Because,
}

// ---- actions ------------------------------------------------------------------

/// One action, with the words and glyph it has wherever it appears.
///
/// Around 0005's [`WindowsPlacedAction`], which has neither.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsActionPlan {
    /// Where it is, and its keys.
    pub placed: WindowsPlacedAction,
    /// What it is called. Its `access_key` is `None`; the placed action's and
    /// the classic menu item's are used.
    pub label: PlanLabel,
    /// Its glyph, where a control shows one.
    pub glyph: Option<WindowsGlyph>,
    /// What invoking it makes the toolkit do.
    pub effect: WindowsActionEffect,
    /// Why it is named and drawn like this.
    pub because: Because,
}

/// A character of the font Segoe Fluent Icons: `FontIcon.Glyph`
/// (<https://learn.microsoft.com/windows/apps/design/style/segoe-fluent-icons-font>).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsGlyph(pub char);

/// What the realiser does when the store passes an action back to it as
/// `StorePlatformRequest::CarryOut`. The gesture itself only dispatches
/// `Intent::ActionInvoked` (0017 item 4).
///
/// It is here because which of these an action is follows from its standard
/// role, a hint that a realiser may not see (0001 D4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsActionEffect {
    /// Nothing: the store does it, and shows it by what changes.
    StoreOnly,
    /// Shows the About frame, from the app's declared identity (0005 D6.3).
    ShowAbout,
    /// Shows the Settings frame (0005 D6.3).
    ShowSettings,
    /// Shows the frame of another scene.
    ShowFrame(SceneId),
    /// Closes the frame it was invoked in: dispatches `Intent::CloseRequested`.
    CloseFrame,
    /// Closes every frame of the app: dispatches one `Intent::CloseRequested` with all open
    /// documents, none if there is none, and closes the frames that hold no document. Nothing is
    /// asked. The process ends when no frame is left, and a job that somebody still wants has its
    /// [`ProgressFrame`](WindowsJobSurface::ProgressFrame) until it is done, which this does not
    /// close (0027 item 5).
    CloseEveryFrame,
    /// Ends the process: dispatches `Intent::QuitRequested`, and the store decides, for which the
    /// realiser may have to put [`WindowsPlan::quit_with_jobs`]. By no standard rule; for a caller
    /// whose Exit has to end it.
    Quit,
    /// Offers the documents opened lately.
    OfferRecentDocuments,
    /// Puts the cursor in the search box that realises this part.
    FocusSearchBox(PartId),
    /// Selects every item of the collection in this part, as its list does for
    /// Ctrl+A.
    SelectAll(PartId),
}

/// A command with no declared action behind it, wherever it is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsCatalogCommandPlan {
    /// Which one. Its `AutomationId` is this name in kebab case: `new-window`.
    pub command: WindowsCatalogCommand,
    /// What it is called. Its `access_key` is `None`, as an action's is.
    pub label: PlanLabel,
    /// Its glyph. `None` for one that is only in menus.
    pub glyph: Option<WindowsGlyph>,
    /// Everywhere it is, as of an action. (It is in the classic menu bar as well.)
    pub placements: Cow<'static, [WindowsPlacement]>,
    /// Its key tip on a WinUI surface.
    pub access_key: Option<WindowsAccessKey>,
    /// Its keys, whatever has focus.
    pub accelerator: Option<WindowsAccelerator>,
    /// Why there is one, there and with those keys.
    pub because: Because,
}

/// The commands that Windows supplies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsCatalogCommand {
    /// Opens a frame that holds no document, as an [empty start](WindowsEmptyStartPlan) does, whatever else is open. It is always enabled.
    NewWindow,
    /// Shows and hides the frame's [`DetailsPane`](WindowsPartRealisation::DetailsPane). On a command bar it is an `AppBarToggleButton`, and in a classic menu an
    /// item with a check mark (`MF_CHECKED`). It is disabled while the frame is too narrow for the pane
    /// ([`shown_when`](WindowsPartRealisation::DetailsPane)). It is no action of the app's and no observable, since it is like how wide the pane is (0025 item 4.4).
    ToggleDetailsPane,
    /// Sorts the list of the frame in front by this column: `Intent::SortRequested`, in the direction that is in force. If it is sorted by
    /// it already, nothing happens. Those that sort one list are radio items (`RadioMenuFlyoutItem`, `MFT_RADIOCHECK`), and the column that
    /// is sorted by is marked, whoever asked for it. It is disabled while its column is not there, and this and the next three without a
    /// document. Its `AutomationId` is `sort-by-<column>` (0056).
    SortBy(CollectionId, ColumnId),
    /// Turns the order round: `Intent::SortRequested` with the column that is in force. The two are radio items as well: `sort-ascending`
    /// and `sort-descending`.
    SortDirection(CollectionId, SortDirection),
    /// Shows the column in the frame in front, or puts it away. It has a check mark while the column is there: `show-<column>`.
    ShowColumn(CollectionId, ColumnId),
    /// Has the columns of the frame in front be as planned, and [what is kept of them](WindowsCollectionBandPlan::column_memory) go:
    /// `reset-columns`.
    ResetColumns(CollectionId),
}

// ---- frames and bands ---------------------------------------------------------

/// The frame of one scene, and what each of the scene's parts became.
///
/// Around 0005's [`WindowsFramePlan`], which does not say whose it is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsScenePlan {
    /// Which scene it shows.
    pub scene: SceneId,
    /// What its caption says.
    pub caption: WindowsCaption,
    /// Its client width when nothing is remembered, in effective pixels.
    pub default_width: u32,
    /// Its client height when nothing is remembered.
    pub default_height: u32,
    /// The frame.
    pub frame: WindowsFramePlan,
    /// Every part of the scene, realised or not (0002 D5.4).
    pub parts: Cow<'static, [WindowsPartPlan]>,
    /// How it houses documents. `None` for a fact sheet, which is about a document and holds
    /// none.
    pub housing: Option<WindowsWindowHousingPlan>,
    /// Why it is a frame of this size.
    pub because: Because,
}

impl WindowsScenePlan {
    /// What stands in place of the rows of the frame's list, by why there are none. `None`: the frame has no such list, or nothing
    /// to search it with.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn text_without_rows(&self, case: EmptyListCase) -> Option<PlanTold<&WindowsEmptyListPlan>> {
        let list = || self.frame.bands.iter().find_map(|band| if let WindowsBandPlan::Collection(band) = band { Some(&band.empty) } else { None });
        match case {
            EmptyListCase::DocumentIsEmpty => Some(list()?.document_is_empty.as_ref()),
            EmptyListCase::FolderIsEmpty => Some(list()?.folder_is_empty.as_ref()),
            EmptyListCase::NotAllWasRead => Some(list()?.not_all_was_read.as_ref()),
            EmptyListCase::NothingFound => self.parts.iter().find_map(|part| if let WindowsPartRealisation::SearchBox { nothing_found, .. } = &part.realised_as { Some(PlanTold::Told(nothing_found)) } else { None }),
            EmptyListCase::NothingFoundInWhatWasRead => {
                self.parts.iter().find_map(|part| if let WindowsPartRealisation::SearchBox { nothing_found_in_what_was_read, .. } = &part.realised_as { Some(nothing_found_in_what_was_read.as_ref()) } else { None })
            }
        }
    }
}

/// How a frame houses documents, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsWindowHousingPlan {
    /// How.
    pub housing: WindowsHousing,
    /// Why so.
    pub because: Because,
}

/// How the frame of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsHousing {
    /// Each document has a frame of its own.
    OneDocument,
}

impl WindowsHousing {
    /// Where a new document goes, for [`place_document`](crate::place_document). So no plan can
    /// ask for a shared frame where there is none.
    pub const fn placement(&self) -> DocumentPlacementPlan {
        match self {
            Self::OneDocument => DocumentPlacementPlan::ONE_EACH,
        }
    }
}

/// What a frame's caption says. The system draws it (0005 D3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsCaption {
    /// "`<document>` - `<app>`", and the app's name while no document is open.
    DocumentAndApplication,
    /// Always this. `{document}` in it is what the caption of the document's own frame begins with.
    Fixed(PlanLabel),
}

/// One horizontal rectangle of a frame's client area (0005 D3).
#[expect(clippy::large_enum_variant, reason = "a frame has some three of them, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsBandPlan {
    /// An island as high as its content: the command bar and what stands under
    /// it. Classic chrome leaves it out.
    Commands(WindowsCommandBandPlan),
    /// The list-view, which takes the height that is left.
    Collection(WindowsCollectionBandPlan),
    /// An island that takes the height that is left, for a frame without a
    /// collection. It holds the frame's parts, in order.
    WholeClient,
    /// An island at the bottom: how many items there are and are selected, and
    /// running jobs.
    Status(WindowsStatusBandPlan),
}

/// What the status band says of the frame's collection. From left to right: the
/// items, the selected ones, how large those are, and at the right end the running
/// jobs whose surface is [`StatusBand`](WindowsJobSurface::StatusBand).
///
/// What does not apply is not there: with nothing selected only the first, and
/// without a document nothing at all.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsStatusBandPlan {
    /// How many items the collection shows: "3 items".
    pub items: WindowsCountWording,
    /// How many of them are selected: "1 item selected".
    pub selected: WindowsCountWording,
    /// The column whose values, added up over the selection, follow that: a size.
    pub selected_total: Option<ColumnId>,
    /// Why it says this.
    pub because: Because,
}

/// A count in words. Each label contains the argument `{count}`, for which the
/// realiser puts the number as the user's locale groups its digits.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsCountWording {
    /// Of one.
    pub one: PlanLabel,
    /// Of any other number, none included.
    pub other: PlanLabel,
}

/// The command island: a `CommandBar`, and beside or under it the parts that say
/// they are there.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsCommandBandPlan {
    /// `DefaultLabelPosition` of the bar.
    pub labels: WindowsCommandBarLabels,
    /// `PrimaryCommands`, in order. Each is placed
    /// [`CommandBarPrimary`](WindowsPlacement::CommandBarPrimary).
    pub primary: Cow<'static, [WindowsCommandBarItem]>,
    /// `SecondaryCommands`, in order. Each is placed
    /// [`CommandBarSecondary`](WindowsPlacement::CommandBarSecondary).
    pub secondary: Cow<'static, [WindowsCommandBarItem]>,
}

/// `CommandBarDefaultLabelPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsCommandBarLabels {
    /// `Right`: beside the glyph, always, as in File Explorer.
    Right,
    /// `Bottom`: under the glyph, while the bar is open.
    Bottom,
    /// `Collapsed`: never.
    Collapsed,
}

/// One command of a command bar or flyout.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsCommandBarItem {
    /// An `AppBarButton`. One that cannot be invoked stays, disabled, on a command
    /// bar and in the icon row of a flyout. From a flyout's list it is left out.
    Action(ActionId),
    /// One that no app declares.
    Catalog(WindowsCatalogCommand),
    /// A button that opens a menu. On a command bar only.
    Menu(WindowsCommandMenuPlan),
    /// An `AppBarSeparator`.
    Separator,
}

/// An `AppBarButton` with a `MenuFlyout`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsCommandMenuPlan {
    /// What the button is called. Its `access_key` is `None`, as an action's is.
    pub label: PlanLabel,
    /// Its glyph. `None` in the overflow, where a row needs none.
    pub glyph: Option<WindowsGlyph>,
    /// Its key tip.
    pub access_key: Option<WindowsAccessKey>,
    /// `DynamicOverflowOrder`, among the primary commands, as [`WindowsPlacement::CommandBarPrimary`] has it.
    pub dynamic_overflow_order: Option<u16>,
    /// What is in the menu, in order.
    pub items: Cow<'static, [WindowsCommandMenuItem]>,
    /// Why there is one, there.
    pub because: Because,
}

/// What such a menu holds. The words and the key tip are the command's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsCommandMenuItem {
    /// A `MenuFlyoutItem`, or the kind of it that the command has a mark by.
    Catalog(WindowsCatalogCommand),
    /// A `MenuFlyoutSeparator`.
    Separator,
}

/// The list-view of a collection (0005 D4).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsCollectionBandPlan {
    /// Which part this realises.
    pub part: PartId,
    /// What it lists.
    pub collection: CollectionId,
    /// How much of it at a time.
    pub shows: WindowsCollectionExtent,
    /// Its columns, in order.
    pub columns: Cow<'static, [WindowsColumnPlan]>,
    /// What `LVN_ITEMACTIVATE` invokes: a double click, or Enter.
    pub activation: ActionId,
    /// The menu of a right click, the Menu key and Shift+F10.
    pub context_flyout: Option<WindowsContextFlyoutPlan>,
    /// What stands in the list if there is nothing in it and nothing is searched for.
    pub empty: WindowsListWithoutRowsPlan,
    /// By which columns there is a command to sort, and what becomes of the order if its column is put away.
    pub sort_offer: PlannedSortOffer,
    /// What a new frame takes over from the last change of columns, widths in effective pixels: a `REG_MULTI_SZ` of that name in
    /// `HKCU\Software\<the app's id>\Columns`, beside the key of the settings and not in it. `None`: nothing is kept.
    pub column_memory: Option<PlannedColumnMemory>,
}

/// What a list without rows says: the text that the control asks for with `LVN_GETEMPTYMARKUP`, centred (`EMF_CENTERED`). It is markup there, so `<`, `>` and
/// `&` are escaped.
///
/// Why there is nothing is the store's to say (`StoreView::empty_list_case`), and so is that rows may still come (0025 amendment 18).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsEmptyListPlan {
    /// The text.
    pub text: PlanMessage,
    /// Why this.
    pub because: Because,
}

/// What a list without rows says while nothing is searched for: [`SearchBox`](WindowsPartRealisation::SearchBox) has words for the rest. Which of
/// all of them is said is [`WindowsScenePlan::text_without_rows`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsListWithoutRowsPlan {
    /// For [`DocumentIsEmpty`](EmptyListCase::DocumentIsEmpty).
    pub document_is_empty: PlanTold<WindowsEmptyListPlan>,
    /// For [`FolderIsEmpty`](EmptyListCase::FolderIsEmpty).
    pub folder_is_empty: PlanTold<WindowsEmptyListPlan>,
    /// For [`NotAllWasRead`](EmptyListCase::NotAllWasRead).
    pub not_all_was_read: PlanTold<WindowsEmptyListPlan>,
}

/// How much of a collection a list shows at once. The control has no tree
/// (0005 D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsCollectionExtent {
    /// All of it: it has no hierarchy.
    Whole,
    /// The entries of one folder, as in File Explorer.
    OneFolder,
}

/// A column of the list-view. Its value type, alignment and way of sorting are
/// the declared column's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsColumnPlan {
    /// The column.
    pub column: ColumnId,
    /// Its header.
    pub title: PlanLabel,
    /// `LVCOLUMN.cx` until the user changes it, in effective pixels.
    pub width: u32,
    /// Whether its cells begin with the row's icon. Only the first can.
    pub shows_icon: bool,
    /// Whether it is there until the user says otherwise. One that is not is
    /// offered in the header's context menu.
    pub initially_visible: bool,
    /// Why it stands here, like this.
    pub because: Because,
}

/// A `CommandBarFlyout`, which is what a Windows 11 context menu is
/// (`docs/research/windows.md` §1.2). Classic chrome shows the same commands in
/// one `TrackPopupMenu` list, primary ones first. One that would have nothing in it
/// does not open.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsContextFlyoutPlan {
    /// Its icon row.
    pub primary: Cow<'static, [WindowsCommandBarItem]>,
    /// Its list.
    pub secondary: Cow<'static, [WindowsCommandBarItem]>,
    /// Why it is divided like this.
    pub because: Because,
}

/// A top-level menu of the classic menu bar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsClassicMenu {
    /// Its title. Its `access_key` is what follows the `&`.
    pub title: PlanLabel,
    /// Its items, in order.
    pub items: Cow<'static, [WindowsClassicMenuItem]>,
    /// Why there is such a menu.
    pub because: Because,
}

/// An item of a classic menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsClassicMenuItem {
    /// `MF_STRING`. Its text and keys are the action's. Greyed while it cannot
    /// be chosen.
    Action {
        /// The action.
        action: ActionId,
        /// Its letter within this menu.
        access_key: Option<WindowsAccessKey>,
    },
    /// The same of a command that no app declares.
    Catalog {
        /// The command.
        command: WindowsCatalogCommand,
        /// Its letter within this menu.
        access_key: Option<WindowsAccessKey>,
    },
    /// `MF_POPUP`: a menu in the menu.
    Submenu {
        /// Its title. Its `access_key` is `None`.
        title: PlanLabel,
        /// Its letter within this menu.
        access_key: Option<WindowsAccessKey>,
        /// Its items, in order.
        items: Cow<'static, [WindowsClassicMenuItem]>,
    },
    /// `MF_SEPARATOR`.
    Separator,
}

// ---- the parts of a scene -----------------------------------------------------

/// What became of one part of a scene (0002 D5.4: silence is not allowed).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPartPlan {
    /// The part.
    pub part: PartId,
    /// What it is here.
    pub realised_as: WindowsPartRealisation,
    /// Why.
    pub because: Because,
}

/// The things a part can be on Windows. Each says where in the frame it goes, so
/// that no layout is left to the realiser.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsPartRealisation {
    /// The frame's [`Collection`](WindowsBandPlan::Collection) band, which says
    /// the rest.
    CollectionBand,
    /// A `BreadcrumbBar` in the command band, under the command bar.
    BreadcrumbBar,
    /// An `AutoSuggestBox` in the command band, at the end of the breadcrumb's
    /// line, as in File Explorer.
    SearchBox {
        /// Its `PlaceholderText`.
        placeholder: PlanLabel,
        /// Whether "readme" finds "README". The store does what it is told, and is told nothing by default: whoever makes a
        /// `FilterSpec` takes this from here (0047 item 9).
        ignoring_case: bool,
        /// What stands in the list if it finds nothing in the folder that is open. The box keeps the keyboard. It says nothing of what is there without the
        /// filter, which may be a lot (0003 amendment 65).
        nothing_found: WindowsEmptyListPlan,
        /// The same in a document that was not read to its end.
        nothing_found_in_what_was_read: PlanTold<WindowsEmptyListPlan>,
    },
    /// Rows of facts in an island at the right of the collection band, as File
    /// Explorer's details pane. A fact without a value has no row.
    ///
    /// [`ToggleDetailsPane`](WindowsCatalogCommand::ToggleDetailsPane) shows and hides it, and whether it is there is remembered with the size of the frame. The realiser
    /// tells the store when it comes into view and when it goes (`Intent::FactsWatched`).
    DetailsPane {
        /// Whether it is there when the app is started for the first time. Later a new frame begins as the last one was left
        /// (0025 item 4.4).
        shown_at_first: bool,
        /// What heads the rows while several things are selected: "{count}" of them.
        /// `None`: the rows are never about what is selected, and nothing heads them (0054 section 8).
        several_selected: Option<PlanLabel>,
        /// When there is room for it.
        shown_when: WindowsPlanCondition,
    },
    /// Rows of facts, a label and a value in a `Grid`, in the
    /// [`WholeClient`](WindowsBandPlan::WholeClient) band.
    FactRows,
    /// A glyph, a heading, a text and a button, centred in an island that covers
    /// the collection band.
    Placeholder(WindowsPlaceholderPlan),
    /// An `InfoBar` at the bottom of the command band.
    ///
    /// Of this and those that the next two may put there, each is one of its own, in the order of the plan's parts.
    InfoBar(WindowsInfoBarPlan),
    /// What a document that could not be read shows: an `InfoBar` there, over the empty list or over what was read (0020 item 1).
    Unreadable(WindowsUnreadablePlan),
    /// What stands over contents that other programs may show differently: an `InfoBar` there, of the severity `Warning`, neither closable nor with a button.
    InDoubt(WindowsInDoubtPlan),
    /// The surface the binary registered for this part, at the bottom of the
    /// details pane (0002 D5.5). Its `because` is [`Because::Authored`].
    HandWritten,
    /// Nothing, for the reason given.
    NotRealisedHere,
}

/// What stands in for content when there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPlaceholderPlan {
    /// What puts it there. The first of a window's that holds is shown.
    pub shown_when: PlanPlaceholderCondition,
    /// Its glyph.
    pub glyph: WindowsGlyph,
    /// Its heading.
    pub heading: PlanLabel,
    /// The text under it.
    pub explanation: Option<PlanMessage>,
    /// What its button invokes, and whose label it has.
    pub button: Option<WindowsPlaceholderButton>,
}

/// The button of a placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPlaceholderButton {
    /// What it invokes.
    pub action: ActionId,
    /// Whether it has the `AccentButtonStyle`.
    pub accent: bool,
    /// Why it looks like that.
    pub because: Because,
}

/// How a row says that the archive says two things about it (0024 item 3): `CollectionSnapshot::is_in_doubt`.
///
/// The control's own overlay on the row's icon (`ImageList_SetOverlayImage`, `INDEXTOOVERLAYMASK`), at the lower left, where a shortcut has its arrow. The list keeps its data in
/// the app, so the overlay is asked for too (`LVM_SETCALLBACKMASK` with `LVIS_OVERLAYMASK`). The image is made of this glyph, for each scale of the monitor and for a light and a dark app, and
/// its colour is never all there is: [`description`](Self::description) is the row's tooltip (`LVN_GETINFOTIP`), and is told to UI Automation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsRowInDoubtPlan {
    /// What the overlay shows.
    pub glyph: WindowsGlyph,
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
/// The row's tooltip (`LVN_GETINFOTIP`, item 0) has the spelled form, and UI Automation is told [`spoken`](Self::spoken), in both after what is said
/// of a row in doubt ([`WindowsRowInDoubtPlan`]).
/// If nothing at all can be seen of the name, the parts alone are the row's accessible name, "3 spaces", and `spoken` is left out.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsSpelledNamePlan {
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

/// How it is said that a document could not be read (0020 item 1; 0024 item 3).
///
/// When, is the store's to say, of each document by itself: `StoreView::listing` is `Failed`.
///
/// - **If nothing was read,** the bar has the severity `Error` and is not closable, over a list that is empty and says nothing itself. Its `Title` is [`heading`](Self::heading), its `Message` the
///   failure's `what` and `remedy`. Its `ActionButton` is [`way_past`](Self::way_past) while the failure says that there is one (`JobFailure::way_past`), and else [`button`](Self::button):
///   "Open…" is on the command bar right above, and two buttons that both say "Open" would be about different archives.
/// - **If some was,** it has the severity `Warning`, the title [`incomplete`](Self::incomplete), and no button. The reason is in the job's row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsUnreadablePlan {
    /// The title.
    pub heading: PlanLabel,
    /// What the button invokes, which leads out, and whose label it has.
    pub button: Option<ActionId>,
    /// What it invokes in place of that where there is a way past.
    pub way_past: Option<ActionId>,
    /// The title where some of the contents are there.
    pub incomplete: PlanLabel,
}

/// What is said over contents that other programs may show differently (0024 item 3).
///
/// When, and which of the two it says, is the store's to say, of each document by itself:
/// `StoreView::contents_doubt`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsInDoubtPlan {
    /// If the document says two things about what is in it.
    pub described_in_more_than_one_way: PlanMessage,
    /// If it was opened though it had been called damaged.
    pub opened_though_damaged: PlanMessage,
}

impl WindowsInDoubtPlan {
    /// What it says for that reason.
    pub fn message(&self, doubt: ContentsDoubt) -> &PlanMessage {
        match doubt {
            ContentsDoubt::DescribedInMoreThanOneWay => &self.described_in_more_than_one_way,
            ContentsDoubt::OpenedThoughDamaged => &self.opened_though_damaged,
        }
    }
}

/// An `InfoBar`: a lasting condition.
///
/// It can come after the rows. If the pointer is over the list then, the row under it stays under it: the list is scrolled by as much as it loses at its top
/// (0047 item 1). That holds for every bar that comes there by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsInfoBarPlan {
    /// The declared observable that opens it.
    pub shown_when: ObservableId,
    /// Its `Severity`.
    pub severity: WindowsInfoBarSeverity,
    /// Its `Message`.
    pub message: PlanMessage,
    /// `IsClosable`.
    pub closable: bool,
    /// What its `ActionButton` invokes, and whose label it has.
    pub button: Option<ActionId>,
}

/// `InfoBarSeverity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsInfoBarSeverity {
    /// `Informational`.
    Informational,
    /// `Warning`.
    Warning,
    /// `Error`.
    Error,
}

// ---- asking -------------------------------------------------------------------

/// How the parameters an action binds `Ask` are gathered (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsGatheringPlan {
    /// The action that asks.
    pub action: ActionId,
    /// What is shown, one after the other. Leaving any of them without an answer
    /// dismisses the whole prompt.
    pub steps: Cow<'static, [WindowsGatheringStep]>,
    /// Why like this.
    pub because: Because,
}

/// One thing shown while gathering.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsGatheringStep {
    /// The common item dialog (0005 D6.5).
    FileDialog(WindowsFileDialogPlan),
    /// A prompt frame with rows (0005 D6.2).
    Form(WindowsFormPlan),
}

/// An `IFileOpenDialog` or `IFileSaveDialog`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsFileDialogPlan {
    /// The parameter it answers.
    pub param: ParamId,
    /// Which dialog, with which options.
    pub mode: WindowsFileDialogMode,
    /// Which files it lists.
    pub offers: WindowsFileTypes,
    /// `SetTitle`.
    pub title: PlanLabel,
    /// `SetOkButtonLabel`: a verb.
    pub accept_label: PlanLabel,
    /// What becomes of a folder the store proposes.
    pub initial_folder: WindowsInitialFolder,
}

/// Which files a dialog lists: `SetFileTypes`.
///
/// Stated because the definition cannot: a parameter that takes files does not
/// say which ("Open" wants documents, "Add" wants anything). Its content types
/// are the declared kind's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsFileTypes {
    /// Any file. `SetFileTypes` is not called, and the dialog has no list of
    /// types. Always so when picking a folder.
    Anything,
    /// Two entries: these kinds of document together, chosen at first, and every
    /// file (`*.*`).
    Documents {
        /// The kinds. The entry's pattern is their declared extensions.
        kinds: Cow<'static, [DocumentKindId]>,
        /// `pszName` of the first entry: "Archives".
        label: PlanLabel,
        /// `pszName` of the second: "All files".
        all_files_label: PlanLabel,
    },
}

/// Which common item dialog, and its `FILEOPENDIALOGOPTIONS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsFileDialogMode {
    /// `IFileOpenDialog`.
    Open,
    /// `IFileOpenDialog` with `FOS_ALLOWMULTISELECT`.
    OpenMultiple,
    /// `IFileOpenDialog` with `FOS_PICKFOLDERS`, and `FOS_FORCEFILESYSTEM`, since a job writes
    /// through the file system. The dialog can make a new folder by itself.
    PickFolder,
    /// `IFileSaveDialog`.
    Save,
}

/// How a proposed folder is applied (0005 A12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsInitialFolder {
    /// `SetDefaultFolder`: only until the user has been somewhere with this
    /// dialog. What Microsoft advises.
    Suggested,
    /// `SetFolder`: always, whatever the user did last. For when the proposal
    /// belongs to this very document.
    Imposed,
}

/// The content of a prompt frame that gathers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsFormPlan {
    /// Its heading.
    pub heading: PlanLabel,
    /// Its rows, in order.
    pub rows: Cow<'static, [WindowsFormRow]>,
    /// The button that goes ahead: a verb, accented, and what Enter presses.
    pub accept_label: PlanLabel,
    /// The button that does nothing, and what Escape presses.
    pub cancel_label: PlanLabel,
}

/// One parameter, asked in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsFormRow {
    /// The parameter.
    pub param: ParamId,
    /// Its header.
    pub label: PlanLabel,
    /// The control.
    pub control: WindowsFormControl,
}

/// WinUI's controls for entering a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsFormControl {
    /// `TextBox`: text.
    TextBox,
    /// `PasswordBox`: a secret.
    PasswordBox,
    /// `CheckBox`: yes or no.
    CheckBox,
    /// `ComboBox`: one of a few.
    ComboBox,
    /// `NumberBox`: a number.
    NumberBox,
}

/// What happens when a person invokes a destructive action (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsConsequencePlan {
    /// The action.
    pub action: ActionId,
    /// Whether anybody is asked.
    pub before: WindowsBeforeConsequence,
    /// Why.
    pub because: Because,
}

/// What precedes a destructive action.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsBeforeConsequence {
    /// This prompt.
    Ask(WindowsPromptPlan),
    /// Nothing: the realiser answers `Proceed` and shows nothing.
    ProceedWithoutAsking,
}

/// How a declared question is put.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsQuestionPlan {
    /// The question.
    pub question: QuestionId,
    /// The prompt that asks it.
    pub prompt: WindowsPromptPlan,
    /// Why its choices are laid out like this.
    pub because: Because,
}

/// The content of a prompt frame that asks: a frame owned by the document's, one
/// island, stock controls. Neither a `ContentDialog` nor a `TaskDialog`
/// (0005 D6.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPromptPlan {
    /// Its heading.
    pub heading: PlanLabel,
    /// Its text.
    pub body: Option<PlanMessage>,
    /// Its buttons, left to right, at the bottom right.
    pub buttons: Cow<'static, [WindowsPromptButton]>,
}

/// A button of a prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsPromptButton {
    /// What pressing it tells the store.
    pub answer: WindowsPromptAnswer,
    /// Its label.
    pub label: PlanLabel,
    /// Whether it is accented and Enter presses it. At most one, and never a
    /// destructive one (0001 D3.6).
    pub is_default: bool,
    /// Whether Escape, and closing the frame, press it. Exactly one, but in a question of a job
    /// whose [`WindowsJobQuestionLeft`] is `SetsAside`, which has none.
    pub is_cancel: bool,
}

/// What a button means to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsPromptAnswer {
    /// `PromptAnswer::Dismissed`.
    Dismiss,
    /// `PromptAnswer::Proceed`, to a consequence or to `PromptQuestion::JobsUnfinished`.
    Proceed,
    /// `PromptAnswer::Chose`, to a declared question.
    Choose(ChoiceId),
    /// An answer to a question of a running job.
    AnswerJob(WindowsJobAnswer),
}

// ---- jobs and automation ------------------------------------------------------

/// Where the job of one operation shows (0002 D6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobPlan {
    /// The operation.
    pub operation: OperationId,
    /// What it is called while it runs: "Extracting…".
    pub activity: PlanLabel,
    /// The button that goes on although it makes too much, if its job may ask: "Extract anyway". With its access key. It takes
    /// the place of `{go_on}` in the question of [`WindowsGoAheadPlan`].
    pub go_on: Option<PlanLabel>,
    /// Where it shows while a frame of its document is open.
    pub with_frame: Cow<'static, [WindowsJobSurface]>,
    /// Where it shows when none is, as when Explorer started it, or from the turn in which that
    /// frame has closed. Other frames of the app do not count: none of them is about it.
    pub without_frame: Cow<'static, [WindowsJobSurface]>,
    /// Why there.
    pub because: Because,
}

/// The places a Windows app shows a job (0005 D6.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsJobSurface {
    /// `ITaskbarList3` on the taskbar button of the document's frame.
    TaskbarProgress,
    /// The [row](WindowsJobRowPlan) of the job, at the right end of the
    /// [`Status`](WindowsBandPlan::Status) band.
    StatusBand,
    /// A small frame of its own, as Explorer's for copying and as
    /// [`WindowsProgressFramePlan`] has it.
    ProgressFrame,
    /// An `AppNotification` when it has ended, as [`WindowsJobNotificationPlan`] has it. None
    /// while it runs: the progress frame says that.
    AppNotification,
}

/// What the places of [`WindowsJobSurface`] show of a job, whichever it is.
///
/// The arguments of its labels: `{activity}` is [`WindowsJobPlan::activity`] without its ellipsis,
/// `{archive}` the name of what the job works on, `{count}` a number.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobPresentationPlan {
    /// What a job is called, wherever it shows: "{activity} “{archive}”…". Also the caption of a
    /// question of the job that is put without an owner, and the reason that
    /// `ShutdownBlockReasonCreate` gives for a job that outlives the frames, on the frame it shows
    /// in (0027 item 6).
    pub one: PlanLabel,
    /// What several are called together, where there is one line for them all.
    pub several: PlanLabel,
    /// What is said of a job while a question of its is open, set aside or not: `StoreView::is_waiting_for_an_answer`. In its row
    /// that is [`AsksSomething`](JobCircumstance::AsksSomething).
    pub waiting: PlanLabel,
    /// How it is said that one has ended.
    pub ended: WindowsJobEndingWords,
    /// A job among others in a list, or by itself in a status band.
    pub row: WindowsJobRowPlan,
    /// Which things were not done as asked, and why.
    pub report: WindowsJobReportPlan,
    /// What is told of the files that an earlier run of the app left behind.
    pub leftover: WindowsLeftoverRowPlan,
    /// The frame for the jobs that have none.
    pub progress_frame: WindowsProgressFramePlan,
    /// The notifications of their ends.
    pub notification: WindowsJobNotificationPlan,
    /// Why it is called so.
    pub because: Because,
}

impl WindowsJobPresentationPlan {
    /// The words that this plan has for a circumstance, if it has any: what [`WindowsJobRowPlan::line`] tells.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub const fn words_for(&self, told: JobCircumstance) -> Option<PlanJobLineWords<'_>> {
        // Whoever adds a circumstance says here what is said of it (0054 section 2).
        Some(match told {
            JobCircumstance::CleaningUp => PlanJobLineWords::One(&self.row.cleaning_up),
            JobCircumstance::ToldToStop => PlanJobLineWords::One(&self.row.cancelling),
            JobCircumstance::AsksSomething => PlanJobLineWords::One(&self.waiting),
            JobCircumstance::Queued => {
                let WindowsJobQueuedWords { at_once, same_device, unfinished } = &self.row.queued;
                PlanJobLineWords::ByQueueReason { at_once, same_device, unfinished }
            }
            JobCircumstance::MakesFolders => PlanJobLineWords::ByWhetherTheTotalIsKnown { known: &self.row.making_folders, unknown: &self.row.making_folders_of_an_unknown_total },
            JobCircumstance::HasAmounts => PlanJobLineWords::ByWhetherTheTotalIsKnown { known: &self.row.of_a_known_total, unknown: &self.row.of_an_unknown_total },
            JobCircumstance::Stalled | JobCircumstance::StandsStill => return None,
        })
    }
}

/// How a job has ended: a line that says which job, and more about it if there is more.
///
/// An end *has something to tell* if there is more: the job failed, left behind what it could not remove, or did not do
/// everything as it was asked (`JobAccountCounts::standing`). It is never shown as a plain success (0013 C11).
///
/// Of a job that is done there is a sentence for each `JobAccountClass` of which there was something, in the order in which they
/// are here, for one thing and for `{count}` of them (0033 section 4). Each is whole, so that they can stand one after the other. The realiser
/// matches on the class without a wildcard.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobEndingWords {
    /// It is done.
    pub completed: PlanLabel,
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
    /// It was cancelled. The more is what it had finished, by one of the four sentences above, and after that what it left behind unfinished.
    pub cancelled: PlanLabel,
    /// It failed. The more is the failure's `what` and, in a paragraph of its own, its `remedy`.
    pub failed: PlanLabel,
}

/// Why a job waits that has not begun: a line for each `JobQueueReason` (0034 item 6). None is empty (C12).
///
/// How many jobs there may be is not said: a person can do nothing with the number.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobQueuedWords {
    /// `JobsAtOnce`: as many as may be are at work.
    pub at_once: PlanLabel,
    /// `JobsOnDestinationDevice`: another writes to the same drive.
    pub same_device: PlanLabel,
    /// `JobsUnfinished`: too many others stand still. It is the only one that a person can do something about, and
    /// says what.
    pub unfinished: PlanLabel,
}

/// The row of one job: its name, under it a `ProgressBar` and a line in the secondary text
/// colour, and at the right a button that cancels it, beside the bar. To the left of that one there is
/// a button with the words [`answer`](Self::answer) while a question of the job is set aside.
///
/// Once it has ended with something to tell, the line of [`WindowsJobEndingWords`] stands in place of
/// the name and the rest in the line, and there is no bar. In place of the other buttons there is one with the words
/// [`details`](Self::details), if the names are there (`StoreView::job_account`), and at the right one that puts the row away:
/// `Intent::EndedJobPutAway`. A job that failed or was cancelled has that one too (0033 section 5). One that was cancelled and had finished something
/// has before it a button with the words [`WindowsLeftoverRowPlan::show_in_folder`], which shows `StoreJobState::destination`; without a destination it
/// has none (0070 section 4).
///
/// | `JobEndStanding` | The row | Goes |
/// |---|---|---|
/// | `Plain` | none. A [notification](WindowsJobNotificationPlan), if the job had no frame | by itself |
/// | `AsChosen` | the sentence, and no "Details" | by its button, with its frame, or when another job of the document begins |
/// | `NeedsAttention` | the sentences | by its button or with its frame, and never because of another job |
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobRowPlan {
    /// Which of the texts below the line has, or [`waiting`](WindowsJobPresentationPlan::waiting), of several that are true of the job
    /// ([`WindowsJobPresentationPlan::words_for`]).
    pub line: PlanJobLineOrder,
    /// Of [`Queued`](JobCircumstance::Queued). It is there although there is no progress yet, and the bar is empty.
    pub queued: WindowsJobQueuedWords,
    /// Of [`HasAmounts`](JobCircumstance::HasAmounts), when it is known how much there is to do: "{done} of {total}", both amounts
    /// of bytes as `StrFormatByteSizeEx` writes them.
    pub of_a_known_total: PlanLabel,
    /// The same while it is not known or still grows: "{done}". The bar is then indeterminate.
    pub of_an_unknown_total: PlanLabel,
    /// Of [`MakesFolders`](JobCircumstance::MakesFolders):
    /// "{done}" and "{total}", both numbers of folders (0036 section 1). The bar shows the same.
    pub making_folders: PlanLabel,
    /// The same if nobody knows how many it will be: "{done}". The bar is indeterminate.
    pub making_folders_of_an_unknown_total: PlanLabel,
    /// Of [`ToldToStop`](JobCircumstance::ToldToStop). The button is disabled while that holds, whatever the line says.
    pub cancelling: PlanLabel,
    /// Of [`CleaningUp`](JobCircumstance::CleaningUp), cancelled or done: it takes back what it has made and nothing came
    /// of, for minutes if that is much (0036 section 5). There is nothing left to cancel, so while that holds the button is as above,
    /// and the bar is indeterminate: what it showed was how much had been made.
    pub cleaning_up: PlanLabel,
    /// The button's glyph.
    pub cancel_glyph: WindowsGlyph,
    /// Its tooltip and UI Automation name.
    pub cancel: PlanLabel,
    /// The words of the button that is there while `StoreView::has_questions_set_aside`. It
    /// dispatches `Intent::JobQuestionsBroughtBack`, and each such question is put again.
    pub answer: PlanLabel,
    /// The words of the button that brings up [`WindowsJobReportPlan`].
    pub details: PlanLabel,
    /// The glyph of the button that puts the row of a job away that has ended.
    pub close_glyph: WindowsGlyph,
    /// Its tooltip and UI Automation name.
    pub close: PlanLabel,
    /// Why such a row.
    pub because: Because,
}

/// The report of a job that did not do everything as asked: a prompt frame with a `ListView` that can only be read, owned by the frame that has the job's
/// row, which may be the [`ProgressFrame`](WindowsJobSurface::ProgressFrame) (0033 section 5). It is made of `StoreView::job_account`, and never comes by itself. It can be resized, and
/// the list takes what there is.
///
/// Above the list stands [`heading`](Self::heading), and under it at the right the button [`close`](Self::close), which Enter, Escape and the caption's Close all press. The list has a
/// group for each `JobAccountClass`, in their order, headed by the class' sentence of [`WindowsJobEndingWords`]; of `KeptAsChosen` the heading alone. An
/// item is what the archive calls the thing, and under it, in the secondary text colour, why it is not there and what can be done (the failure's `what` and `remedy`)
/// or [`now_called`](Self::now_called). Ctrl+C copies the text of the selected items. All of it goes through `legible_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobReportPlan {
    /// What stands above the list: `{archive}` is what the job worked on, since the frame may have rows of several jobs.
    pub heading: PlanLabel,
    /// Its client width at first, in effective pixels.
    pub width: u32,
    /// Its client height.
    pub height: u32,
    /// Where a thing is that has another name: `{name}` is its place, from the destination on.
    pub now_called: PlanMessage,
    /// The last line of a group of which one thing is not named.
    pub not_named_one: PlanMessage,
    /// The same of `{count}`.
    pub not_named_many: PlanMessage,
    /// The one button.
    pub close: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// A row for each `StoreLeftover`: what an earlier run of the app made and could not remove (0033 section 6). It is in the status band of the first
/// frame there is, or in the [`ProgressFrame`](WindowsJobSurface::ProgressFrame) if that is open. It never opens a frame, is never a prompt or a notification, and does not
/// keep the process.
///
/// It is as the row of a job that has ended, with [`heading`](Self::heading) in place of the name. In its line are the places, one to a line, and then the
/// message. Its close button has the glyph and the words of [`WindowsJobRowPlan`], and dispatches `Intent::LeftoverPutAway`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsLeftoverRowPlan {
    /// What it is about.
    pub heading: PlanLabel,
    /// `WillTryAgain`.
    pub will_try_again: PlanMessage,
    /// `FolderNotThere`: the folders that they are in were not there when the app looked.
    pub folder_not_there: PlanMessage,
    /// `GivenUp`.
    pub given_up: PlanMessage,
    /// The button that shows the first of the places in its folder in File Explorer: `SHOpenFolderAndSelectItems`. If there is no
    /// `StoreLeftover::folder_to_show`, there is no button.
    pub show_in_folder: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// The frame for jobs without one: one island with the rows, one frame for all of them, as high as
/// its content and not resizable. It has no owner, a taskbar button with
/// [progress](WindowsJobSurface::TaskbarProgress), and a caption with Minimise and Close.
///
/// It is shown in the turn in which there is something for it to show, with `SW_SHOWNOACTIVATE`. Being a
/// frame, it is what keeps the process (0027 item 3). Its Close cancels every job in it, as if the
/// button of each row had been pressed, and it goes when they have ended (0027 item 4.4). By itself it
/// goes when the last of its jobs has ended or has a frame again. But if the end of one has something
/// to tell, it stays with that row and a button at the bottom right that closes it, and its taskbar
/// button is red (`TBPF_ERROR`) if one failed. Closing it stops nothing any more then.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsProgressFramePlan {
    /// Its caption while it is known how much there is to do: `{percent}` of all its jobs
    /// together. Otherwise it is [`one`](WindowsJobPresentationPlan::one) or
    /// [`several`](WindowsJobPresentationPlan::several), and the ended job's line once none runs.
    pub caption_of_a_known_total: PlanLabel,
    /// Its client width, in effective pixels.
    pub width: u32,
    /// The button that is there once no job runs. Enter and Escape press it.
    pub close: PlanLabel,
    /// Why there is one, and why it closes so.
    pub because: Because,
}

/// What `AppNotificationManager` is given when a job without a frame has ended, has *nothing* more to
/// tell, was not cancelled, and no frame of the app is in front: the line of
/// [`WindowsJobEndingWords`]. An end with more to tell is in the progress frame, which then stays, and
/// is not said twice. Clicking the notification starts the app.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobNotificationPlan {
    /// Why then, and only then.
    pub because: Because,
}

/// How the questions of a running job are put: a field for each kind there is, so that none can
/// be left out (0018 item 4).
///
/// Each is a prompt frame, owned by a frame of the job's document while there is one, which is
/// disabled meanwhile. Otherwise it has no owner, is shown at once, and with `SW_SHOWNOACTIVATE`:
/// nobody may be expecting it. If its owner closes, it is not answered but put again without one (0027
/// items 2, 4). If the store withdraws the question, it is taken down and answers nothing. What Escape
/// does is [`WindowsJobQuestionLeft`]'s to say, and is the same whatever is checked (0028).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobQuestionsPlan {
    /// `JobPromptQuestion::Conflict`.
    pub name_taken: WindowsNameTakenPlan,
    /// The same question where what is there is a folder, which nothing replaces.
    pub name_taken_by_a_folder: WindowsNameTakenByAFolderPlan,
    /// `JobPromptQuestion::Password`.
    pub password: WindowsJobPasswordPlan,
    /// `JobPromptQuestion::EntryFailed`.
    pub entry_failed: WindowsEntryFailedPlan,
    /// `JobPromptQuestion::GoAhead`.
    pub go_ahead: WindowsGoAheadPlan,
}

/// What Escape does to a job's question, and closing the prompt frame with it. One that the program
/// takes down says nothing to the store (0028 items 1, 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsJobQuestionLeft {
    /// The button that has the key: [`is_cancel`](WindowsPromptButton::is_cancel).
    PressesItsButton,
    /// `Intent::JobQuestionSetAside`: the question stays open, and the job goes on. No button has
    /// the key.
    SetsAside,
}

/// Something already has the name of an entry.
///
/// If the question has `refused`, which only an override that offers a name can bring about, its
/// `what` and `remedy` are the text.
///
/// Between the prompt's text and its buttons are two columns, one for each of the two files, the one that
/// is there first, and under them a `CheckBox`. A column has a line for each fact that is known, and of two
/// that differ the later time and the greater size are bold, as Explorer has them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsNameTakenPlan {
    /// The prompt. `{name}` in its heading is the name that is taken, and `{destination}` in its text that of the folder that the job writes to.
    pub prompt: WindowsPromptPlan,
    /// Above the text, in a paragraph of its own: the job's `{activity}` and the `{archive}`.
    pub about: PlanLabel,
    /// What Escape does.
    pub left: WindowsJobQuestionLeft,
    /// The heading of the file that is there.
    pub existing: PlanLabel,
    /// That of the one that would take its place.
    pub incoming: PlanLabel,
    /// The line with the `{size}` of a file.
    pub size: PlanLabel,
    /// The line with when it was last `{modified}`.
    pub modified: PlanLabel,
    /// The checkbox, off at first: with it the answer is `JobPromptScope::AllOfThisKind`,
    /// whichever button is pressed.
    pub for_all: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// What has the name is a folder, `JobFileKind::Folder`. The prompt is that of [`WindowsNameTakenPlan`], with all that is beside its text and
/// all that holds for it, but for what is here. The folder is not replaced whatever is answered (0008 amendment 60), so no button says so.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsNameTakenByAFolderPlan {
    /// The prompt, with the arguments of the other.
    pub prompt: WindowsPromptPlan,
    /// Why like this.
    pub because: Because,
}

/// An entry, or the archive as a whole, is locked.
///
/// Between the prompt's text and its buttons is a `PasswordBox`, which has the focus.
/// The answer is `JobPromptScope::AllOfThisKind`: whether a password opens an entry is found by
/// trying it, so there is nothing to ask about its reach.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsJobPasswordPlan {
    /// The prompt, whose heading names the `{locked}` entry, or else the archive. Its button
    /// [`Unlock`](WindowsJobAnswer::Unlock) is disabled while the box is empty.
    pub prompt: WindowsPromptPlan,
    /// What Escape does.
    pub left: WindowsJobQuestionLeft,
    /// The text from the second attempt on; before that there is none.
    pub after_a_wrong_one: PlanMessage,
    /// The box's `Header`.
    pub field: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// One entry could not be done, and the others can.
///
/// Between the prompt's text and its buttons is a `CheckBox`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsEntryFailedPlan {
    /// The prompt. `{entry}` in its heading is the entry. It has no text of its own: that is the
    /// failure's `what` and, in a paragraph of its own, its `remedy`.
    pub prompt: WindowsPromptPlan,
    /// What Escape does.
    pub left: WindowsJobQuestionLeft,
    /// The checkbox, off at first: with it the answer is `JobPromptScope::AllOfThisKind`. It
    /// says nothing about [`StopJob`](WindowsJobAnswer::StopJob).
    pub for_all: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// A job would make so much that somebody should agree to it first (0036 section 4). One prompt
/// with four texts, two for each doubt; nothing is above its buttons but these.
///
/// | `JobDoubt` | Its words | Arguments |
/// |---|---|---|
/// | `ManyUnlistedFolders`, all of them counted | those of [`prompt`](Self::prompt) | `{archive}`, `{entries}`, `{folders}` |
/// | the same of an archive that is counted as it is read | [`so_far`](Self::so_far) | the same |
/// | `NotEnoughRoom` for its bytes | [`lacks_bytes`](Self::lacks_bytes) | `{destination}`, `{needed}`, `{free}` |
/// | `NotEnoughRoom` for its files, links and folders | [`lacks_files`](Self::lacks_files) | the same |
///
/// Where the number that a text counts by is 1 it has another body: [`body_of_one`](Self::body_of_one), and that of
/// [`WindowsGoAheadWords`]. That number is `{entries}` where folders are asked about, and `{needed}` of files.
///
/// Which of the last two it is, and the two numbers, `JobRoomLacking::of` says. `{destination}` is the
/// name of the folder that the job writes to. What is asked about is what the job extracts, which may be a
/// part of the archive: so no text says that the archive *is* so much.
///
/// The texts are true of every operation and name none (0051). What "this" is stands above whichever is said, as a paragraph of
/// its own: [`about`](Self::about), then an empty line, in the prompt frame's body. The answer [`GoAhead`](WindowsJobAnswer::GoAhead) is
/// called `{go_on}`, and in its place goes, whole and with its access key, [`WindowsJobPlan::go_on`] of the job's operation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsGoAheadPlan {
    /// The prompt.
    pub prompt: WindowsPromptPlan,
    /// "{activity} “{archive}”", as the job is called in its row: a paragraph above whichever text is said, always. The first is shown without its ellipsis.
    pub about: PlanLabel,
    /// In place of its body, if it is one item that would make so many.
    pub body_of_one: PlanMessage,
    /// What Escape does.
    pub left: WindowsJobQuestionLeft,
    /// If there is no end of them in sight.
    pub so_far: WindowsGoAheadWords,
    /// If the disk has too few bytes free. Both are sizes.
    pub lacks_bytes: WindowsGoAheadWords,
    /// If it can take too few more files. Both are numbers.
    pub lacks_files: WindowsGoAheadWords,
    /// Why it asks at all, and so.
    pub because: Because,
}

/// What the prompt of a [`WindowsGoAheadPlan`] says in place of its own words.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsGoAheadWords {
    /// In place of its heading.
    pub heading: PlanLabel,
    /// In place of its body.
    pub body: PlanMessage,
    /// In place of that, if the text counts by 1. `None` for sizes, which count nothing.
    pub body_of_one: Option<PlanMessage>,
}

/// What a button of a job's question tells the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsJobAnswer {
    /// `JobConflictChoice::Skip` or `JobEntryFailedChoice::Skip`.
    Skip,
    /// `JobConflictChoice::KeepBoth`.
    KeepBoth,
    /// `JobConflictChoice::Overwrite`.
    Replace,
    /// `JobPromptAnswer::Dismissed`, to a password: no more are asked for in this job.
    KeepLocked,
    /// `JobPromptAnswer::Password`.
    Unlock,
    /// `JobEntryFailedChoice::Retry`.
    TryAgain,
    /// `JobPromptAnswer::GoAhead`.
    GoAhead,
    /// `Intent::JobControlRequested` with `JobControl::Cancel`, which takes the question away.
    StopJob,
}

/// The question before the process ends with its jobs undone.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsQuitQuestionPlan {
    /// The prompt: `Proceed` stops the jobs and exits, `Dismiss` stays. In its heading `{app}` is
    /// what the app is called.
    pub prompt: WindowsPromptPlan,
    /// If it is one job: "{activity} “{archive}”", a paragraph above the body, with an empty line between them (0051
    /// section 4). `{activity}` is the job's [`activity`](WindowsJobPlan::activity) without its ellipsis, and `{archive}`
    /// the name of what the job works on.
    pub about: PlanLabel,
    /// The heading in place of that if there are several: `{app}` and `{count}`, without [`about`](Self::about).
    pub of_several: PlanLabel,
    /// Why it asks so.
    pub because: Because,
}

/// How somebody is told that what they have just asked for was not done, and why: one prompt frame for each
/// `StoreRefusalReport` of a turn, however much is in it (0030 item 4). Never an `AppNotification`.
///
/// It is owned by the frame of the report's `beside`, which is disabled meanwhile. If that is `None`, or has no frame any
/// more, it has no owner, and is never put on another frame of ours; it is activated as any frame is that somebody's gesture
/// opens. Being a frame, it keeps the process until it has closed. But an app that was told to exit does not wait for it.
///
/// It tells and does not ask: its button tells the store nothing, is accented, and Enter, Escape and the caption's Close all
/// press it. Its text is the refusal's own message, or a line for each. All that comes from outside goes through
/// `legible_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsRefusalsPlan {
    /// The heading if one thing with an `about` was refused, to an operation that has an `activity`: the words of
    /// [`WindowsJobEndingWords::failed`], since one cause should not have two names. `{activity}` is that of the operation's
    /// [`WindowsJobPlan`] without its ellipsis, and `{archive}` the name of what it was to be done to.
    pub one: PlanLabel,
    /// If there are several, or what it was to be done to has no name to show, and all are of one operation with an
    /// `activity`: `{activity}`, without its ellipsis too.
    pub same_operation: PlanLabel,
    /// If all that is reported is about settings, and at least one of them is in force and could not be saved
    /// (`SettingRefusalReason::NotKept`): that something was not done would be false. It goes by the *reason*, and not by there
    /// being no operation (0047 item 3).
    pub settings_not_saved: PlanLabel,
    /// Otherwise. It says no more than that something was not done.
    pub other: PlanLabel,
    /// If there are several, the line for each: the `{archive}` and the `{message}`. Without a name, the message alone. Of
    /// one, the message is the text by itself.
    pub line: PlanLabel,
    /// So many lines at most, however much was refused.
    pub lines: u32,
    /// The line after them if there are more: `{count}` of them.
    pub more: PlanMessage,
    /// In place of the message of a refusal for the reason `Undeclared`, `BadSubject` or `BadArgument`, which was written for whoever
    /// wrote the call.
    pub mistake: PlanMessage,
    /// The one button.
    pub close: PlanLabel,
    /// Why so, and why there.
    pub because: Because,
}

// ---- settings -----------------------------------------------------------------

/// The Settings frame (0005 D6.3; 0045 section 7): a frame with one island over the whole of its client area, one for the app, which belongs to no document. It holds a `ScrollViewer`
/// with one column, not wider than [`column_width`](Self::column_width) and in the middle of what is wider.
///
/// Each control dispatches a `SettingsChangeRequested` with one change as soon as somebody has changed it, by
/// `SettingChanger::SettingsPage`, and follows `StoreTurn::settings_changed`; to set a control to what is in force is no change of a person's. It is bound to nothing
/// (0045 section 5). What was stored is read again when the frame opens.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsSettingsPlan {
    /// When a change is asked for.
    pub taken: WindowsSettingsTaken,
    /// Its caption.
    pub caption: PlanLabel,
    /// Its client width when nothing is remembered, in effective pixels.
    pub default_width: u32,
    /// Its client height when nothing is remembered.
    pub default_height: u32,
    /// How wide the column can become.
    pub column_width: u32,
    /// Its pages, one under the other: there is no navigation.
    pub pages: Cow<'static, [WindowsSettingsPagePlan]>,
    /// The `Description` of a row whose setting a policy has set, in place of its own. The row's control is disabled.
    pub locked: PlanMessage,
    /// The `Message` of an `InfoBar` (`Warning`, not closable) above the rows while nothing can be stored (`SettingChangeable::NoStorage`). Their controls are all disabled then. The
    /// store has the reason, which is for the log. No single row says it, and no organisation is blamed.
    pub no_storage: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// When a change is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsSettingsTaken {
    /// With each change: the frame has no "Apply", no "OK" and no "Cancel".
    AtOnce,
}

/// The settings of one page of the definition.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsSettingsPagePlan {
    /// Which page.
    pub page: SettingsPageId,
    /// Its title, in the text style `Subtitle`. `None` where it is the only one, and the caption says enough.
    pub title: Option<PlanLabel>,
    /// Its groups, in order.
    pub groups: Cow<'static, [WindowsSettingsGroupPlan]>,
}

/// Settings that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsSettingsGroupPlan {
    /// Its title, if it has one: a section header in the text style `BodyStrong`.
    pub title: Option<PlanLabel>,
    /// Its rows, in order.
    pub rows: Cow<'static, [WindowsSettingRowPlan]>,
}

/// One setting: a card, with its header and description at the left and its control at the right. `SettingsCard` is a control of the Windows Community Toolkit and is in C#, so the realiser
/// makes it of a `Border` and a `Grid` with WinUI's own card brushes (`docs/research/windows.md` §1.2, "Settings page").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsSettingRowPlan {
    /// The setting. Its wire id is the control's `AutomationId`.
    pub setting: SettingId,
    /// The control.
    pub control: WindowsSettingControl,
    /// The header, which is also the control's UI Automation name. Its `access_key` is the control's `AccessKey`.
    pub header: PlanLabel,
    /// The description, if there is more to say.
    pub description: Option<PlanMessage>,
    /// Why this control.
    pub because: Because,
}

/// WinUI's controls for something that is set, and not asked: what is set can be put back, so a control says what it
/// is now.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub enum WindowsSettingControl {
    /// `ToggleSwitch`: yes or no.
    ToggleSwitch,
    /// `ComboBox`: one of these, in order.
    ComboBox {
        /// They.
        choices: Cow<'static, [WindowsSettingChoicePlan]>,
    },
    /// `NumberBox` with its spin buttons: a number, by the bounds that the setting declares.
    NumberBox,
    /// `TextBox`: text, which is taken when somebody presses Enter or leaves the box.
    TextBox,
    /// A `Button` that opens the common item dialog for another folder. The folder's path stands under the header.
    FolderButton {
        /// The button's words.
        choose: PlanLabel,
        /// What stands there while no folder is chosen.
        none: PlanLabel,
    },
}

/// One of the choices of a `ComboBox`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsSettingChoicePlan {
    /// The choice.
    pub choice: ChoiceId,
    /// What it says.
    pub label: PlanLabel,
}

/// The COM automation server's names (0005 D9).
///
/// Verbs only. Its objects and their properties wait, with the D-Bus
/// interfaces', for the ruling the roadmap wants before M4.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsAutomationPlan {
    /// What a script passes to `CreateObject`: `Herbarium.Application`.
    pub prog_id: Cow<'static, str>,
    /// One method per scripted operation.
    pub methods: Cow<'static, [WindowsDispatchMethod]>,
    /// Why it is named so.
    pub because: Because,
}

/// A method of the `IDispatch` object.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::windows))]
pub struct WindowsDispatchMethod {
    /// The operation it performs. Its arguments are the operation's parameters.
    pub operation: OperationId,
    /// Its name: `AddSpecimens`.
    pub name: Cow<'static, str>,
    /// Its DISPID. Compiled into early-bound callers, so it must not change once
    /// released.
    pub dispid: i32,
}
