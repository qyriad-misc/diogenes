//! GNOME's plan: `GAction`s, a header bar, the primary menu, the pages, banners
//! and dialogs of libadwaita.
//!
//! The realiser builds every widget in Rust from this value and from nothing
//! else (0010 D1). Class names are given as GTK and libadwaita spell them
//! (<https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/>); the
//! idioms they stand for are in `docs/research/gnome.md` §1.2.

use std::borrow::Cow;

use diogenes_ui_model::{ActionId, ChoiceId, CollectionId, ColumnId, DocumentKindId, ObservableId, OperationId, ParamId, PartId, QuestionId, SceneId};

use crate::{Because, DocumentPlacementPlan, PlanLabel, PlanMessage, PlanPlaceholderCondition};

/// A whole application's interface on GNOME.
///
/// There is no menu bar here and no field for one: GNOME apps have a header bar
/// and one primary menu (`docs/research/gnome.md` §1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomePlan {
    /// Every action offered on GNOME, in definition order. With
    /// [`catalog_actions`](Self::catalog_actions) they are exactly what the
    /// realiser exports and `org.gtk.Actions` lists (0010 D2).
    pub actions: Cow<'static, [GnomeActionPlan]>,
    /// The commands the platform supplies and the app never declared
    /// (0001 D4.6; 0010 D5.9).
    pub catalog_actions: Cow<'static, [GnomeCatalogActionPlan]>,
    /// One per scene offered here.
    pub windows: Cow<'static, [GnomeWindowPlan]>,
    /// What shows when the app is started with nothing to open.
    pub empty_start: GnomeEmptyStartPlan,
    /// The "Keyboard Shortcuts" dialog.
    pub shortcuts_dialog: GnomeShortcutsDialogPlan,
    /// How input is gathered, for every action that asks (0002 D10.4, C7).
    pub gathering: Cow<'static, [GnomeGatheringPlan]>,
    /// What happens before every destructive action (0002 D10.4, C8).
    pub consequences: Cow<'static, [GnomeConsequencePlan]>,
    /// How each declared question is put (0002 D10.4, C12).
    pub questions: Cow<'static, [GnomeQuestionPlan]>,
    /// Where each operation that runs as a job shows (0002 D10.4, C11).
    pub jobs: Cow<'static, [GnomeJobPlan]>,
    /// What scripts call things (0002 D10.4, C9).
    pub automation: GnomeAutomationPlan,
}

/// A run-time fact a node can wait for: a condition of an `AdwBreakpoint`
/// (0001 D4.2; 0010 D1.3).
///
/// Closed. A new run-time fact is a new variant, which every realiser must then
/// match, or it is a declared observable (0001 D4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomePlanCondition {
    /// Whatever the window does.
    Always,
    /// While the window is narrower than this: `max-width: <n>sp`, in GTK's
    /// scale-independent pixels, which grow with the user's text size.
    WindowNarrowerThan {
        /// The width.
        sp: u32,
    },
    /// While it is at least this wide: `min-width: <n>sp`.
    WindowAtLeast {
        /// The width.
        sp: u32,
    },
}

/// What a person who starts the app from the shell, with no file, sees: a window
/// without a document, and so with the placeholder for that.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeEmptyStartPlan {
    /// Whose window.
    pub window: SceneId,
    /// Why that one.
    pub because: Because,
}

// ---- actions ------------------------------------------------------------------

/// The group a `GAction` is exported in, which is also what it acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeActionGroup {
    /// `app.`: the same whichever window is in front.
    App,
    /// `win.`: about the window it is in.
    Win,
}

impl GnomeActionGroup {
    /// GIO's *detailed name* of the action called `name` in this group.
    fn detailed_name_of(self, name: &str) -> String {
        match self {
            Self::App => format!("app.{name}"),
            Self::Win => format!("win.{name}"),
        }
    }
}

/// The name of a `GAction`: its group, and the wire id (0010 D2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeActionName {
    /// Which group it is in.
    pub group: GnomeActionGroup,
    /// The action, and its name within the group. Kebab-case, which `GAction`
    /// allows.
    pub id: ActionId,
}

impl GnomeActionName {
    /// GIO's *detailed name*, by which menus and widgets refer to it:
    /// `win.extract`.
    pub fn detailed(self) -> String {
        self.group.detailed_name_of(self.id.0)
    }
}

/// One `GSimpleAction`, with the words, picture and keys it has wherever it
/// appears.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeActionPlan {
    /// Its name on the bus and in every menu.
    pub name: GnomeActionName,
    /// Its name for a person, in a menu, a tooltip and the shortcuts dialog.
    pub label: PlanLabel,
    /// Its icon, where a control shows one. GNOME's menus show none.
    pub icon: Option<GnomeIconName>,
    /// Its keys: `gtk_application_set_accels_for_action`. The first is the one
    /// shown.
    pub accelerators: Cow<'static, [GnomeAccelerator]>,
    /// What activating it makes the toolkit do.
    pub effect: GnomeActionEffect,
    /// Why it is named, drawn and bound like this.
    pub because: Because,
}

/// What the realiser does when the store passes an action back to it as
/// `StorePlatformRequest::CarryOut`. The gesture itself only dispatches
/// `Intent::ActionInvoked` (0017 item 4).
///
/// It is here because which of these an action is follows from its standard
/// role, a hint that a realiser may not see (0001 D4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeActionEffect {
    /// Nothing: the store does it, and shows it by what changes.
    StoreOnly,
    /// Presents an `AdwAboutDialog` filled from the app's declared identity
    /// (0002 D6.1).
    PresentAboutDialog,
    /// Presents the `AdwPreferencesDialog`.
    PresentPreferencesDialog,
    /// Presents the window of another scene.
    PresentWindow(SceneId),
    /// Closes the window it was activated in: dispatches `Intent::CloseRequested`.
    CloseWindow,
    /// Quits: dispatches `Intent::QuitRequested`, and the store decides.
    QuitApplication,
    /// Offers the documents opened lately, from `GtkRecentManager`.
    OfferRecentDocuments,
    /// Reveals the search bar that realises this part, and focuses it.
    RevealSearch(PartId),
    /// Selects everything in the list that realises this part.
    SelectAll(PartId),
}

/// A command of the platform's, with no declared action behind it (0002 D3.4).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeCatalogActionPlan {
    /// Which one.
    pub action: GnomeCatalogAction,
    /// The group its `GAction` is exported in.
    pub group: GnomeActionGroup,
    /// Its name within the group: `shortcuts`, which is what libadwaita calls its
    /// own. Not an [`ActionId`], since nobody declared it; no declared action of
    /// the same group may have this name.
    pub name: Cow<'static, str>,
    /// What it is called.
    pub label: PlanLabel,
    /// Its keys.
    pub accelerators: Cow<'static, [GnomeAccelerator]>,
    /// Why it is there.
    pub because: Because,
}

impl GnomeCatalogActionPlan {
    /// GIO's *detailed name*: `app.shortcuts`.
    pub fn detailed_name(&self) -> String {
        self.group.detailed_name_of(&self.name)
    }
}

/// The commands a GNOME app is expected to have without anybody declaring them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeCatalogAction {
    /// Presents the [`GnomeShortcutsDialogPlan`].
    KeyboardShortcuts,
    /// Puts the selected entries on the clipboard, by the policy of
    /// [`GnomeEntryTransferPlan::copy`]. Derived from a collection's `drag_out`,
    /// until the clipboard has a ruling of its own (0010 D5.9).
    CopyEntries,
    /// Closes the window: dispatches `Intent::CloseRequested`. There where the app
    /// declares no action with that role, because every GNOME window closes on
    /// Ctrl+W (<https://developer.gnome.org/hig/patterns/containers/windows.html>).
    CloseWindow,
    /// Shows and hides the window's [`UtilityPane`](GnomePartRealisation::UtilityPane),
    /// and is a `GAction` with that boolean as its state. The platform's, because
    /// nothing in a definition connects a toggle with a detail part (0015
    /// Deferred 3).
    ToggleUtilityPane,
}

/// Keys, as `gtk_accelerator_parse` reads them: `<Control>o`, `F1`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeAccelerator(pub Cow<'static, str>);

/// An icon by its name in the icon theme: `document-open-symbolic`. Icons in an
/// interface are symbolic (`docs/research/gnome.md` §1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeIconName(pub Cow<'static, str>);

/// What a surface does with an item whose action is disabled. The definition
/// cannot say "hidden"; each surface has its convention (0002 D3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeWhenDisabled {
    /// It stays, insensitive. GTK does this by itself.
    Insensitive,
    /// It goes. In a `GMenu`, the attribute `hidden-when` with the value
    /// `action-disabled`.
    Hidden,
}

/// The `AdwShortcutsDialog`, built from the plan (0010 D1.3).
///
/// It is where a person finds the keys of actions GNOME keeps out of menus:
/// the guidelines want no "Close" and no "Quit" in the primary menu
/// (<https://developer.gnome.org/hig/patterns/controls/menus.html>).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeShortcutsDialogPlan {
    /// Its `AdwShortcutsSection`s, in order.
    pub sections: Cow<'static, [GnomeShortcutsSection]>,
    /// Why these, in this order.
    pub because: Because,
}

/// One `AdwShortcutsSection`: actions about one subject.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeShortcutsSection {
    /// Its title.
    pub title: PlanLabel,
    /// Its items. Words and keys are those of the action.
    pub items: Cow<'static, [GnomeCommand]>,
}

/// A command that a menu or a list of shortcuts names: one of the app's, or one
/// of the platform's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeCommand {
    /// A declared action.
    Action(GnomeActionName),
    /// A platform-supplied one.
    Catalog(GnomeCatalogAction),
}

// ---- menus --------------------------------------------------------------------

/// A `GMenu` (0010 D2.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeMenuPlan {
    /// Its sections, separated by lines.
    pub sections: Cow<'static, [GnomeMenuSection]>,
    /// Why the menu exists.
    pub because: Because,
}

/// A section of a `GMenu`: items that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeMenuSection {
    /// A heading, seldom wanted.
    pub label: Option<PlanLabel>,
    /// Its items, in order.
    pub items: Cow<'static, [GnomeMenuItem]>,
}

/// One item of a `GMenu`. Its words are those of its command.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeMenuItem {
    /// What it invokes.
    pub command: GnomeCommand,
    /// What becomes of it while that is impossible.
    pub when_disabled: GnomeWhenDisabled,
    /// Why it is in this menu, here.
    pub because: Because,
}

// ---- windows ------------------------------------------------------------------

/// The window of one scene.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeWindowPlan {
    /// Which scene it shows.
    pub scene: SceneId,
    /// What kind of window it is.
    pub shape: GnomeWindowShape,
    /// Its width when nothing is remembered, in application pixels.
    pub default_width: u32,
    /// Its height when nothing is remembered.
    pub default_height: u32,
    /// Its header bar: the top bar of the window's `AdwToolbarView`.
    pub header_bar: GnomeHeaderBarPlan,
    /// The primary menu, behind the header bar's
    /// [`PrimaryMenuButton`](GnomeHeaderControl::PrimaryMenuButton). A dialog
    /// has none.
    pub primary_menu: Option<GnomeMenuPlan>,
    /// Every part of the scene, realised or not (0002 D5.4).
    pub parts: Cow<'static, [GnomePartPlan]>,
    /// How it houses documents. `None` for a fact sheet, which is about a document and holds
    /// none.
    pub housing: Option<GnomeWindowHousingPlan>,
    /// Why it is this kind of window, of this size.
    pub because: Because,
}

/// How a window houses documents, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeWindowHousingPlan {
    /// How.
    pub housing: GnomeHousing,
    /// Why so.
    pub because: Because,
}

/// How the window of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeHousing {
    /// Each document has a window of its own.
    OneDocument,
}

impl GnomeHousing {
    /// Where a new document goes, for [`place_document`](crate::place_document). So no plan can
    /// ask for a shared window where there is none.
    pub const fn placement(&self) -> DocumentPlacementPlan {
        match self {
            Self::OneDocument => DocumentPlacementPlan::ONE_EACH,
        }
    }
}

/// What kind of window a scene is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeWindowShape {
    /// An `AdwApplicationWindow`, independent of any other.
    ApplicationWindow,
    /// An `AdwDialog`, presented inside the window that asked for it. Becomes a
    /// bottom sheet by itself when that is narrow.
    Dialog,
}

/// An `AdwHeaderBar`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeHeaderBarPlan {
    /// What its `AdwWindowTitle` says.
    pub title: GnomeWindowTitle,
    /// Packed at the start (left, in a left-to-right language), outermost first.
    pub start: Cow<'static, [GnomeHeaderItem]>,
    /// Packed at the end, outermost first, as `adw_header_bar_pack_end` packs.
    pub end: Cow<'static, [GnomeHeaderItem]>,
    /// Why it is titled and divided like this.
    pub because: Because,
}

/// What a window is titled.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeWindowTitle {
    /// The document's name; the app's while no document is open. No subtitle.
    DocumentElseApplication,
    /// Always this.
    Fixed(PlanLabel),
}

/// One control in a header bar, with its words as its tooltip ("Image buttons have
/// a tooltip", `docs/research/gnome.md` §1.1).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeHeaderItem {
    /// What it is.
    pub control: GnomeHeaderControl,
    /// Its icon.
    pub icon: GnomeIconName,
    /// Whether the icon speaks for itself.
    pub face: GnomeHeaderFace,
    /// Its tooltip and accessible name.
    pub tooltip: PlanLabel,
    /// When it is in the header bar at all. What leaves it for want of room is
    /// still in a menu (0001 D3.6).
    pub shown_when: GnomePlanCondition,
    /// What becomes of it while its action is impossible.
    pub when_disabled: GnomeWhenDisabled,
    /// Why it is in the header bar, here.
    pub because: Because,
}

/// What a control in a header bar shows. Never a label alone: a header bar button
/// with one is not flat like its neighbours
/// (<https://developer.gnome.org/hig/patterns/containers/header-bars.html>).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeHeaderFace {
    /// The icon: people know it.
    Icon,
    /// The icon and the words of the tooltip, in an `AdwButtonContent`: they would
    /// not know this icon by itself.
    IconAndLabel,
}

/// The kinds of control a header bar holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeHeaderControl {
    /// A `GtkButton` that activates an action.
    ActionButton(GnomeActionName),
    /// A `GtkToggleButton` that activates the action and stays pressed while the
    /// search bar of this part is revealed.
    SearchToggle {
        /// The action.
        action: GnomeActionName,
        /// The part whose search bar it follows.
        part: PartId,
    },
    /// The `GtkMenuButton` of the window's primary menu, with `primary` set, so
    /// that F10 opens it.
    PrimaryMenuButton,
    /// The `GtkMenuButton` whose popover lists the jobs of the window's document.
    /// Shown only while there is a row, as in Files (`docs/research/gnome.md`
    /// §1.3).
    ///
    /// A job has a row while it runs. One that failed keeps it, with the failure's
    /// words, until the window closes; but not a listing that failed with nothing
    /// read, for which the document's own page speaks (0020 item 5), nor one after which
    /// the document was read again: what it says is no longer so.
    JobsButton,
}

// ---- the parts of a scene -----------------------------------------------------

/// What became of one part of a scene (0002 D5.4: silence is not allowed).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomePartPlan {
    /// The part.
    pub part: PartId,
    /// What it is here.
    pub realised_as: GnomePartRealisation,
    /// Why.
    pub because: Because,
}

/// The things a part can be on GNOME. Each says where in the window it goes, so
/// that no layout is left to the realiser.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomePartRealisation {
    /// A `GtkColumnView`, which fills the window under its bars.
    ColumnView(GnomeColumnViewPlan),
    /// The names of the folders above and including the one shown, each a
    /// button, in the header bar in place of the title while a document is open.
    /// As in Files.
    PathBar,
    /// A `GtkSearchBar` under the header bar, revealed by its action or by
    /// typing.
    SearchBar {
        /// The entry's placeholder text.
        placeholder: PlanLabel,
    },
    /// A sidebar at the window's end holding rows of facts:
    /// `AdwOverlaySplitView` with `sidebar-position` `end`.
    UtilityPane {
        /// When it stands beside the content. Otherwise the split view is
        /// collapsed and the pane slides over the content when asked for.
        beside_content_when: GnomePlanCondition,
    },
    /// An `AdwPreferencesGroup` with one `AdwActionRow` per fact, in the style
    /// class `property`, filling the window.
    PropertyRows,
    /// An `AdwStatusPage`, in place of the content.
    StatusPage(GnomeStatusPagePlan),
    /// What a document that could not be read shows: an `AdwStatusPage` in place
    /// of its contents, or an `AdwBanner` above those there are (0020 item 1).
    Unreadable(GnomeUnreadablePlan),
    /// What stands over contents that other programs may show differently.
    InDoubt(GnomeInDoubtPlan),
    /// An `AdwBanner`, under the header bar.
    Banner(GnomeBannerPlan),
    /// The widget the binary registered for this part, at the end of the
    /// content (0002 D5.5). Its `because` is [`Because::Authored`].
    HandWritten,
    /// Nothing, for the reason given.
    NotRealisedHere,
}

/// The `GtkColumnView` of a collection.
///
/// As in Files' list view, the user can resize its columns, and it has neither
/// row nor column separators. Until the user sorts, it is in the declared
/// `default_sort`. It has the keyboard focus when it comes to be shown, so that
/// the arrow keys work at once; so has the button of a page that is shown in its
/// place (0020 item 5).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeColumnViewPlan {
    /// What it lists.
    pub collection: CollectionId,
    /// How much of it at a time.
    pub shows: GnomeCollectionExtent,
    /// Its columns, in order.
    pub columns: Cow<'static, [GnomeColumnPlan]>,
    /// What opening a row invokes.
    pub activation: ActionId,
    /// Which gesture opens a row.
    pub activation_gesture: GnomeActivationGesture,
    /// How several rows are chosen and acted on.
    pub selection: GnomeSelectionIdiom,
    /// The menu of a secondary click, the Menu key and Shift+F10.
    pub context_menu: Option<GnomeMenuPlan>,
    /// How entries leave by drag or clipboard, if the definition offers it.
    pub entry_transfer: Option<GnomeEntryTransferPlan>,
}

/// How much of a collection a list shows at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeCollectionExtent {
    /// All of it: it has no hierarchy.
    Whole,
    /// The entries of one folder (0010 D4.2).
    OneFolder,
}

/// A `GtkColumnViewColumn`. Its value type, alignment and way of sorting are the
/// declared column's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeColumnPlan {
    /// The column.
    pub column: ColumnId,
    /// Its header.
    pub title: PlanLabel,
    /// How wide it is until the user changes it.
    pub width: GnomeColumnWidth,
    /// Whether its cells begin with the row's icon.
    pub shows_icon: bool,
    /// Whether it is there until the user says otherwise. One that is not is
    /// offered in the header's menu.
    pub initially_visible: bool,
    /// Why it stands here, like this.
    pub because: Because,
}

/// The width of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeColumnWidth {
    /// What the others leave: `expand`.
    Expand,
    /// This many application pixels: `fixed-width`.
    Fixed(u32),
}

/// Which gesture activates a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeActivationGesture {
    /// A double click, or Return. What Files does by default
    /// (`docs/research/gnome.md` §1.2).
    DoubleClick,
    /// One click: `single-click-activate`.
    SingleClick,
}

/// How the user acts on several items at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeSelectionIdiom {
    /// Clicks with Control and Shift extend the selection, and a context menu
    /// acts on it. The rule's default (0002 "Consequences").
    Extended,
    /// A mode with check buttons and an action bar, for an app where managing
    /// many items is the main work. By override only: whether it is, is a
    /// judgement about the app and not a count of actions (0002 "Facts
    /// corrected").
    SelectionMode,
}

/// How entries are taken out of a document without "Extract To…": by drag and
/// by the clipboard (0010 D5).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeEntryTransferPlan {
    /// The operation that does it.
    pub performs: OperationId,
    /// Its parameter for where the entries go: a directory of ours, from which
    /// the other app copies.
    pub destination: ParamId,
    /// Its parameter for which entries.
    pub entries: ParamId,
    /// What a drag does.
    pub drag: GnomeDragOutPolicy,
    /// What "Copy" does.
    pub copy: GnomeCopyOutPolicy,
    /// Why.
    pub because: Because,
}

/// When a drag starts to extract (0010 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeDragOutPolicy {
    /// Accept requests at any time, but start extracting only at
    /// `GdkDrag::drop-performed`.
    ExtractAfterDrop,
    /// Start on the first request, which Files makes on hover. For a destination
    /// that will not accept a drop before it has the data. Not the default.
    ExtractOnFirstRequest,
    /// Entries cannot be dragged out.
    NotOffered,
}

/// When a copy starts to extract (0010 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeCopyOutPolicy {
    /// When something pastes, and not when "Copy" is chosen.
    ExtractOnPaste,
    /// There is no "Copy".
    NotOffered,
}

/// An `AdwStatusPage`: what stands in for content when there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeStatusPagePlan {
    /// What puts it there. The first of a window's that holds is shown.
    pub shown_when: PlanPlaceholderCondition,
    /// Its icon.
    pub icon: GnomeIconName,
    /// Its title.
    pub title: PlanLabel,
    /// Its description.
    pub description: Option<PlanMessage>,
    /// The button that leads out, if any.
    pub button: Option<GnomeStatusPageButton>,
}

/// How a document that could not be read is shown (0020 item 1).
///
/// When, is the store's to say, of each document by itself: `StoreView::listing`
/// is `Failed`. If nothing was read, there is an `AdwStatusPage` in place of the
/// content, whose description is the failure's `what` and, in a paragraph of its
/// own, its `remedy`. If something was, the content stays, and over it, under the
/// header bar, there is an `AdwBanner`; the failure's words are then in its job's
/// row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeUnreadablePlan {
    /// The page's icon.
    pub icon: GnomeIconName,
    /// The page's title.
    pub title: PlanLabel,
    /// The page's button, which leads out, if any.
    pub button: Option<GnomeStatusPageButton>,
    /// A second button, under that one. It is there only while the failure says that there
    /// is a way past it (`JobFailure::way_past`), and is not merely insensitive otherwise.
    pub way_past: Option<GnomeStatusPageButton>,
    /// The banner's title. It has no button.
    pub incomplete: PlanLabel,
}

/// What is said over contents that other programs may show differently: an `AdwBanner`
/// without a button, under the header bar (0024 item 3).
///
/// When, is the store's to say, of each document by itself: `StoreView::is_in_doubt`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeInDoubtPlan {
    /// The banner's title.
    pub message: PlanMessage,
}

/// The button of a status page: centred under the text, in the style class
/// `pill`, as Files has it. The one place where a suggested action is planned
/// outside a dialog (0002 "Consequences").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeStatusPageButton {
    /// What it invokes, and whose label it has.
    pub action: GnomeActionName,
    /// Whether it has the style class `suggested-action`.
    pub suggested: bool,
    /// Why it looks like that.
    pub because: Because,
}

/// An `AdwBanner`: a lasting condition. Never an event
/// (`docs/research/gnome.md` §1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeBannerPlan {
    /// The declared observable that reveals it.
    pub shown_when: ObservableId,
    /// What it says: `title`, as libadwaita calls it.
    pub message: PlanMessage,
    /// What its one button invokes, and whose label it has.
    pub button: Option<GnomeActionName>,
}

// ---- asking -------------------------------------------------------------------

/// How the parameters an action binds `Ask` are gathered (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeGatheringPlan {
    /// The action that asks.
    pub action: ActionId,
    /// What is shown, one after the other. Leaving any of them without an answer
    /// dismisses the whole prompt.
    pub steps: Cow<'static, [GnomeGatheringStep]>,
    /// Why like this.
    pub because: Because,
}

/// One thing shown while gathering.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeGatheringStep {
    /// The platform's file chooser. It takes no rows of ours, so whatever else
    /// is asked is a step of its own.
    FileDialog(GnomeFileDialogPlan),
    /// A dialog of rows.
    Form(GnomeFormDialogPlan),
}

/// A `GtkFileDialog`, which goes through the portal when sandboxed (0010 D7.3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeFileDialogPlan {
    /// The parameter it answers.
    pub param: ParamId,
    /// What it lets the user choose.
    pub mode: GnomeFileDialogMode,
    /// Which files it lists.
    pub offers: GnomeFileFilter,
    /// Its title.
    pub title: PlanLabel,
    /// Its accepting button: a verb.
    pub accept_label: PlanLabel,
}

/// Which files a file dialog lists: its `GtkFileFilter`s.
///
/// Stated because the definition cannot: a parameter that takes files does not
/// say which ("Open" wants documents, "Add" wants anything). Its content types
/// are the declared kind's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeFileFilter {
    /// No filter. Always so when choosing a folder.
    Anything,
    /// Two filters: these kinds of document together, chosen at first, and every
    /// file.
    Documents {
        /// The kinds.
        kinds: Cow<'static, [DocumentKindId]>,
        /// What the first filter is called: "Archives". GTK shows a filter by its
        /// name and has none to offer.
        label: PlanLabel,
        /// What the second is called: "All Files".
        all_files_label: PlanLabel,
    },
}

/// Which call opens the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeFileDialogMode {
    /// `gtk_file_dialog_open`.
    Open,
    /// `gtk_file_dialog_open_multiple`.
    OpenMultiple,
    /// `gtk_file_dialog_save`.
    Save,
    /// `gtk_file_dialog_select_folder`.
    SelectFolder,
}

/// An `AdwAlertDialog` whose extra child is an `AdwPreferencesGroup` of rows.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeFormDialogPlan {
    /// Its heading.
    pub heading: PlanLabel,
    /// Its rows, in order.
    pub rows: Cow<'static, [GnomeFormRow]>,
    /// The button that does nothing.
    pub cancel_label: PlanLabel,
    /// The button that goes ahead: a verb. Suggested, and what Return presses.
    pub accept_label: PlanLabel,
}

/// One parameter, asked in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeFormRow {
    /// The parameter.
    pub param: ParamId,
    /// Its title.
    pub label: PlanLabel,
    /// The row it is.
    pub control: GnomeFormControl,
}

/// libadwaita's rows for entering a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeFormControl {
    /// `AdwEntryRow`: text.
    EntryRow,
    /// `AdwPasswordEntryRow`: a secret.
    PasswordEntryRow,
    /// `AdwSwitchRow`: yes or no.
    SwitchRow,
    /// `AdwComboRow`: one of a few.
    ComboRow,
    /// `AdwSpinRow`: a number.
    SpinRow,
}

/// What happens when a person invokes a destructive action (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeConsequencePlan {
    /// The action.
    pub action: ActionId,
    /// Whether anybody is asked.
    pub before: GnomeBeforeConsequence,
    /// Why. GNOME confirms only what cannot be undone.
    pub because: Because,
}

/// What precedes a destructive action.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeBeforeConsequence {
    /// This dialog.
    Ask(GnomeAlertDialogPlan),
    /// Nothing: the realiser answers `Proceed` and shows nothing.
    ProceedWithoutAsking,
}

/// How a declared question is put.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeQuestionPlan {
    /// The question.
    pub question: QuestionId,
    /// The dialog that asks it.
    pub dialog: GnomeAlertDialogPlan,
    /// Why its choices are laid out like this.
    pub because: Because,
}

/// An `AdwAlertDialog`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeAlertDialogPlan {
    /// Its heading.
    pub heading: PlanLabel,
    /// Its body.
    pub body: Option<PlanMessage>,
    /// Its responses, in the order they are added: cancelling first, going ahead
    /// last.
    pub responses: Cow<'static, [GnomeAlertResponse]>,
}

/// One response of an alert dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeAlertResponse {
    /// What choosing it tells the store.
    pub answer: GnomeAlertAnswer,
    /// Its label.
    pub label: PlanLabel,
    /// Its `AdwResponseAppearance`.
    pub appearance: GnomeResponseAppearance,
    /// Whether Return chooses it: `default-response`. At most one, and never a
    /// destructive one (0001 D3.6).
    pub is_default: bool,
    /// Whether Escape chooses it: `close-response`. Exactly one.
    pub is_close: bool,
}

/// What a response means to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeAlertAnswer {
    /// `PromptAnswer::Dismissed`.
    Dismiss,
    /// `PromptAnswer::Proceed`, to a consequence.
    Proceed,
    /// `PromptAnswer::Chose`, to a declared question.
    Choose(ChoiceId),
}

/// `AdwResponseAppearance`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeResponseAppearance {
    /// `ADW_RESPONSE_DEFAULT`: plain.
    Default,
    /// `ADW_RESPONSE_SUGGESTED`: what most people want.
    Suggested,
    /// `ADW_RESPONSE_DESTRUCTIVE`: it costs something.
    Destructive,
}

// ---- jobs and automation ------------------------------------------------------

/// Where the job of one operation shows (0002 D6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobPlan {
    /// The operation.
    pub operation: OperationId,
    /// What it is called while it runs: "Extracting".
    pub activity: PlanLabel,
    /// Where it shows while a window of its document is open.
    pub with_window: Cow<'static, [GnomeJobSurface]>,
    /// Where it shows when none is, as when the file manager started it.
    pub without_window: Cow<'static, [GnomeJobSurface]>,
    /// Why there.
    pub because: Because,
}

/// The places a GNOME app shows a job. There is no dock progress in GNOME Shell
/// and progress *windows* are discouraged (`docs/research/gnome.md` §1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeJobSurface {
    /// A row in the popover of the header bar's
    /// [`JobsButton`](GnomeHeaderControl::JobsButton).
    JobsPopover,
    /// A thin `GtkProgressBar` along the bottom of the header bar.
    HeaderBarProgress,
    /// A `GNotification`, which brings a window up when it is clicked.
    Notification,
}

/// The designed D-Bus interface (0010 D3).
///
/// Only its names. Its objects, properties and signals, and how a caller gets
/// hold of a job, wait for the ruling the roadmap wants before M4.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeAutomationPlan {
    /// The interface: `org.example.Herbarium1`. The number rises when the
    /// interface breaks its callers.
    pub interface: Cow<'static, str>,
    /// The object that serves it.
    pub object_path: Cow<'static, str>,
    /// One method per scripted operation.
    pub methods: Cow<'static, [GnomeDbusMethod]>,
    /// Why it is named so.
    pub because: Because,
}

/// A method of the designed interface.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeDbusMethod {
    /// The operation it performs. Its arguments are the operation's parameters.
    pub operation: OperationId,
    /// Its member name: `AddSpecimens`.
    pub member: Cow<'static, str>,
}
