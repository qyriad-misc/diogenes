//! GNOME's plan: `GAction`s, a header bar, the primary menu, the pages, banners
//! and dialogs of libadwaita.
//!
//! The realiser builds every widget in Rust from this value and from nothing
//! else (0010 D1). Class names are given as GTK and libadwaita spell them
//! (<https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/>); the
//! idioms they stand for are in `docs/research/gnome.md` §1.2.

use std::borrow::Cow;

use diogenes_ui_model::{ActionId, ChoiceId, CollectionId, ColumnId, ContentsDoubt, DocumentKindId, EmptyListCase, FactId, JobCircumstance, ObservableId, OperationId, ParamId, PartId, QuestionId, SceneId, SettingId, SettingsPageId, SortDirection};

use crate::{Because, DocumentPlacementPlan, PlanJobLineOrder, PlanJobLineWords, PlanLabel, PlanMessage, PlanPlaceholderCondition, PlannedColumnMemory, PlannedSortOffer, SettingDefaultPlan, PlanTold};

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
    /// What those places look like and say, whichever job it is.
    pub job_presentation: GnomeJobPresentationPlan,
    /// How each question is put that a running job can have (0018 item 4).
    pub job_questions: GnomeJobQuestionsPlan,
    /// What is asked if [`QuitApplication`](GnomeActionEffect::QuitApplication) is invoked
    /// while a job runs that would outlive the windows: `PromptQuestion::JobsUnfinished`.
    /// `None` where no action ends the process (0027 item 5; C15).
    pub quit_with_jobs: Option<GnomeQuitQuestionPlan>,
    /// How it is said that something was not done, to whoever has just asked for it (0030 item 4).
    pub refusals: GnomeRefusalsPlan,
    /// What each setting offered here is until the person sets it (0048 section 3; C17).
    pub setting_defaults: Cow<'static, [SettingDefaultPlan]>,
    /// The dialog for settings. `None` where no action that is offered presents them
    /// ([`PresentPreferencesDialog`](GnomeActionEffect::PresentPreferencesDialog)).
    pub settings: Option<GnomeSettingsPlan>,
    /// How a row says that other programs may see something else in its place, whichever list it is in.
    pub row_in_doubt: GnomeRowInDoubtPlan,
    /// How a row says what is hidden in its name, whichever list it is in.
    pub spelled_name: GnomeSpelledNamePlan,
    /// By what the two orders of names compare that a person can choose between.
    pub name_order: GnomeNameOrderPlan,
    /// What scripts call things (0002 D10.4, C9).
    ///
    /// No realiser reads it yet (roadmap M4.E), and the log says so.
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
    /// Closes every window, and is what Quit does (0027 item 5): dispatches
    /// `Intent::CloseEverythingRequested`, and closes the windows that have no document. Not
    /// `g_application_quit`, which ignores the application's hold: the process ends by itself, when no job is left that outlives the windows.
    CloseEveryWindow,
    /// Ends the process: dispatches `Intent::QuitRequested`, and the store decides, which may
    /// put [`GnomePlan::quit_with_jobs`]. By no standard rule; for a caller whose Quit has to
    /// stop what is still going on.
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
    /// GIO's *detailed name*: `app.shortcuts`, or, with the [target](GnomeCatalogAction::target) that its menu item gives,
    /// `win.sort-by-size::size`.
    pub fn detailed_name(&self) -> String {
        let name = self.group.detailed_name_of(&self.name);
        match self.action.target() {
            Some(target) => format!("{name}::{target}"),
            None => name,
        }
    }
}

/// The commands a GNOME app is expected to have without anybody declaring them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeCatalogAction {
    /// Presents the [`GnomeShortcutsDialogPlan`].
    KeyboardShortcuts,
    /// Presents one more window of the scene of [`GnomeEmptyStartPlan`]. It has no document,
    /// and so shows the page for that, whatever else is open (0021 item 5; 0025).
    NewWindow,
    /// Brings the window in front forward, or a new one without a document if there is none, and
    /// opens the popover of its [`JobsButton`](GnomeHeaderControl::JobsButton). It is what a
    /// notification of running jobs leads to. In no menu: with a window there, that button is.
    ShowOperations,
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
    /// Goes to the folder that the one shown is in: `Intent::LocationRequested`. Insensitive where there is none. The way out of a
    /// folder for whoever does not use a pointer, beside the [`PathBar`](GnomePartRealisation::PathBar); in no menu, as in Files.
    GoUp,
    /// Shows something that a search found where it is: `Intent::FoundEntryShownInFolder`, which ends the search. Enabled only while a
    /// search shows its finds in one list ([`GnomeFoundRowsPlan`]) and exactly one of them is selected, or while the finds of the text that is typed are still to come (0073); otherwise its item in the row's
    /// menu is hidden, because without a search everything is where it is.
    OpenItemLocation,
    /// Sorts the list by this column: `Intent::SortRequested`, in the direction that is in force. If it is sorted by it already, nothing
    /// happens. Like the other two about a list, disabled while there is none to do it to (`StoreView::has_a_list`). A `GAction` of its own for each column, disabled while its column is not there, because an action with a target cannot
    /// hide a single one of its items. The state of each is the wire id of the column that the list is sorted by, and its
    /// [target](Self::target) its own, which makes radio items of them (0056).
    SortBy(CollectionId, ColumnId),
    /// Turns the order round: `Intent::SortRequested` with the column that is in force. The two are one `GAction`, whose state is the
    /// direction that is in force and whose target is the one of the item.
    SortDirection(CollectionId, SortDirection),
    /// Presents the dialog of [`GnomeColumnViewPlan::chooser`], in which columns are shown, hidden and moved.
    ChooseColumns(CollectionId),
}

impl GnomeCatalogAction {
    /// What a menu item gives the `GAction` when it is chosen, a text, and by which it is marked while that is the action's state.
    /// `None` for an action that takes nothing.
    pub const fn target(self) -> Option<&'static str> {
        match self {
            Self::SortBy(_, column) => Some(column.0),
            Self::SortDirection(_, SortDirection::Ascending) => Some("ascending"),
            Self::SortDirection(_, SortDirection::Descending) => Some("descending"),
            Self::KeyboardShortcuts | Self::NewWindow | Self::ShowOperations | Self::CopyEntries | Self::CloseWindow | Self::ToggleUtilityPane | Self::GoUp | Self::OpenItemLocation
            | Self::ChooseColumns(_) => None,
        }
    }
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

/// One `AdwShortcutsSection`: what is about one subject.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeShortcutsSection {
    /// Its title.
    pub title: PlanLabel,
    /// Its items, in order.
    pub items: Cow<'static, [GnomeShortcutsItem]>,
}

/// An `AdwShortcutsItem`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeShortcutsItem {
    /// What the keys do. No "…" and no access key: it is there to be read, and choosing it does nothing.
    pub title: PlanLabel,
    /// Which keys.
    pub keys: GnomeShortcutKeys,
}

/// Whose keys an item of the shortcuts dialog tells of.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeShortcutKeys {
    /// Those of this command.
    OfCommand(GnomeCommand),
    /// Those that a list has without there being a command of ours: GTK's own, and that of the context menu.
    OfTheList {
        /// The keys.
        accelerators: Cow<'static, [GnomeAccelerator]>,
        /// Why they are told.
        because: Because,
    },
}

impl GnomeShortcutsSection {
    /// The commands among its items.
    pub fn commands(&self) -> impl Iterator<Item = GnomeCommand> {
        self.items.iter().filter_map(|item| match item.keys {
            GnomeShortcutKeys::OfCommand(command) => Some(command),
            GnomeShortcutKeys::OfTheList { .. } => None,
        })
    }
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
    /// What is in it, in order.
    pub items: Cow<'static, [GnomeMenuEntry]>,
}

/// What a section of a `GMenu` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeMenuEntry {
    /// An item.
    Item(GnomeMenuItem),
    /// An item that opens a menu of its own.
    Submenu(GnomeSubmenuPlan),
}

impl GnomeMenuEntry {
    /// The item, if it is one.
    pub fn as_item(&self) -> Option<&GnomeMenuItem> {
        match self {
            Self::Item(item) => Some(item),
            Self::Submenu(_) => None,
        }
    }
}

/// A menu in a menu.
///
/// Its sections hold items only: the guidelines do not want a submenu in a submenu
/// (<https://developer.gnome.org/hig/patterns/controls/menus.html>), so the type has none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSubmenuPlan {
    /// What opens it. It is as the first item in it that stays there when it cannot be used ([`GnomeWhenDisabled::Insensitive`]): greyed
    /// out together with that, so that nobody opens a submenu in which there is nothing to do.
    pub label: PlanLabel,
    /// Its sections, separated by lines.
    pub sections: Cow<'static, [GnomeSubmenuSection]>,
    /// Why there is one.
    pub because: Because,
}

/// A section of a submenu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSubmenuSection {
    /// Its items, in order.
    pub items: Cow<'static, [GnomeMenuItem]>,
}

impl GnomeMenuPlan {
    /// Every item, those in submenus too, from top to bottom.
    pub fn every_item(&self) -> impl Iterator<Item = &GnomeMenuItem> {
        self.sections.iter().flat_map(|section| section.items.iter()).flat_map(|entry| match entry {
            GnomeMenuEntry::Item(item) => vec![item],
            GnomeMenuEntry::Submenu(submenu) => submenu.sections.iter().flat_map(|section| section.items.iter()).collect(),
        })
    }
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

impl GnomeWindowPlan {
    /// What stands in place of the rows of the window's list, by why there are none. `None`: the window has no such list, or nothing
    /// to search it with.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn page_without_rows(&self, case: EmptyListCase) -> Option<PlanTold<GnomePageWithoutRows<'_>>> {
        let of_the_list = |title: fn(&GnomeEmptyListPlan) -> &PlanTold<PlanLabel>| {
            let list = self.parts.iter().find_map(|part| if let GnomePartRealisation::ColumnView(view) = &part.realised_as { Some(&view.empty) } else { None })?;
            Some(title(list).as_ref().map(|title| GnomePageWithoutRows { icon: &list.icon, title, description: None }))
        };
        let of_the_search = |page: fn(&GnomePartRealisation) -> Option<PlanTold<&GnomeNothingFoundPlan>>| {
            let page = self.parts.iter().find_map(|part| page(&part.realised_as))?;
            Some(page.map(|page| GnomePageWithoutRows { icon: &page.icon, title: &page.title, description: Some(&page.description) }))
        };
        match case {
            EmptyListCase::DocumentIsEmpty => of_the_list(|list| &list.document_is_empty),
            EmptyListCase::FolderIsEmpty => of_the_list(|list| &list.folder_is_empty),
            EmptyListCase::NotAllWasRead => of_the_list(|list| &list.not_all_was_read),
            EmptyListCase::NothingFound => of_the_search(|part| if let GnomePartRealisation::SearchBar { nothing_found, .. } = part { Some(PlanTold::Told(nothing_found)) } else { None }),
            EmptyListCase::NothingFoundInWhatWasRead => {
                of_the_search(|part| if let GnomePartRealisation::SearchBar { nothing_found_in_what_was_read, .. } = part { Some(nothing_found_in_what_was_read.as_ref()) } else { None })
            }
        }
    }
}

/// From where Escape closes the bar of a search, which takes what was typed away, and brings the whole list back.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSearchEscapePlan {
    /// From where.
    pub from: GnomeSearchEscape,
    /// Why.
    pub because: Because,
}

/// What a search shows in the place of a folder's rows: everything in the document that was found itself, side by side, wherever it is,
/// and nothing that is only on the way to it (0061). The realiser makes the store's
/// `FoundRowsLayout::InOneList { nearest_first, first_find }` of it, which this crate does not know.
///
/// To open a folder there, to press a button of the path bar and to go up all end the search and go there.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeFoundRowsPlan {
    /// Whether what is below the folder that one is in comes before the rest.
    pub nearest_first: bool,
    /// Where a row says in which folder it is.
    pub place: GnomeFoundPlace,
    /// What stands over the two parts of the list. Shown only while it is divided, which it is not at the top of the document.
    pub headings: GnomeFoundHeadings,
    /// Why.
    pub because: Because,
    /// Whether the search selects the first thing it finds.
    pub first_find: GnomeFirstFind,
    /// Why it does or does not.
    pub first_find_because: Because,
}

/// What a search does with the first thing it finds. The realiser makes the store's `FirstFind` of it, and the store does it (0073).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeFirstFind {
    /// Nothing. A selection is only ever what somebody has selected.
    IsNotSelected,
    /// It is selected, alone, with each new text, so that keys have something to act on. Within one text that follows the first row, until
    /// somebody selects or deselects.
    IsSelectedUntilSomebodyChooses,
}

/// Where the place of something found stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeFoundPlace {
    /// A second line in the cell of the name, in the style classes `caption` and `dim-label`, cut at its start, so that the nearest
    /// folder stays. It is the whole way from the top, "docs/deep/", and for what is at the top the document's name, so that all rows
    /// are equally high. A screen reader says it with the row. Without a search the line is not there.
    UnderTheName,
}

/// Headings of the `GtkColumnView`, from its `header-factory`. A part without rows has none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeFoundHeadings {
    /// Over what is in the folder that one is in, at any depth: "{folder}" is its name.
    pub near: PlanMessage,
    /// Over what is not: "{document}" is what the open document is called.
    pub elsewhere: PlanMessage,
}

/// The two places. A dialog, a menu or a pane that is over the list closes first, and the search stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeSearchEscape {
    /// From wherever in the window the keyboard is: after Return it is in the list, among what was found.
    AnywhereInTheWindow,
    /// From the entry alone, which is what `GtkSearchBar` does unasked.
    TheEntry,
}

/// A page in place of the rows of a list, borrowed from a plan's fields. It is no part of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GnomePageWithoutRows<'a> {
    /// Its icon.
    pub icon: &'a GnomeIconName,
    /// Its title.
    pub title: &'a PlanLabel,
    /// Its description.
    pub description: Option<&'a PlanMessage>,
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
    /// This, and below it which document it is about: of a dialog over a window, in which other things may be selected.
    OverTheDocument {
        /// "Properties".
        title: PlanLabel,
        /// "{document}", the document's name.
        subtitle: PlanLabel,
    },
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
        /// The part whose search bar it follows. No realiser reads it: a window has one list, and so one search bar.
        part: PartId,
    },
    /// The `GtkMenuButton` of the window's primary menu, with `primary` set, so
    /// that F10 opens it.
    PrimaryMenuButton,
    /// The `GtkMenuButton` whose popover lists the jobs of the window's document, and, in every
    /// window, the jobs that have outlived the window they began in, as Files lists all of
    /// them everywhere.
    /// Shown only while there is a row, as in Files (`docs/research/gnome.md`
    /// §1.3).
    ///
    /// A job has a row while it runs. One whose end has something to tell
    /// ([`GnomeJobEndingWords`]) keeps it until the window closes; but not a listing that failed with nothing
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
#[expect(clippy::large_enum_variant, reason = "a window has some eight of them, and a constant cannot hold a box")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomePartRealisation {
    /// A `GtkColumnView`, which fills the window under its bars.
    ColumnView(GnomeColumnViewPlan),
    /// The names of the folders above and including the one shown, each a
    /// button, in the header bar in place of the title while a document is open.
    /// As in Files. The first is the document's name, and the last is where one is. If there is no room for all of them, the bar
    /// shows its end and can be scrolled.
    PathBar {
        /// What a screen reader calls the bar.
        name: PlanLabel,
    },
    /// A `GtkSearchBar` under the header bar, revealed by its action or by
    /// typing.
    SearchBar {
        /// The entry's placeholder text.
        placeholder: PlanLabel,
        /// Whether "readme" finds "README". The store does what it is told, and is told nothing by default: whoever makes a
        /// `FilterSpec` takes this from here (0047 item 9).
        ignoring_case: bool,
        /// What stands in place of the rows if it finds nothing.
        nothing_found: GnomeNothingFoundPlan,
        /// The same in a document that was not read to its end.
        nothing_found_in_what_was_read: PlanTold<GnomeNothingFoundPlan>,
        /// From where Escape ends the search.
        escape: GnomeSearchEscapePlan,
        /// How what is found is laid out in a list that shows one folder at a time.
        found: GnomeFoundRowsPlan,
    },
    /// A sidebar at the window's end holding rows of facts:
    /// `AdwOverlaySplitView` with `sidebar-position` `end`.
    ///
    /// Its rows are those of [`PropertyRows`](Self::PropertyRows). While it is collapsed the pane is over the content only after somebody has
    /// asked for it there, and what is remembered is not changed by that.
    UtilityPane {
        /// Its rows, in order.
        rows: Cow<'static, [GnomeFactRowPlan]>,
        /// Whether it is there when the app is started for the first time. Later a new window begins as the last one was left
        /// (0025 item 4.4).
        shown_at_first: bool,
        /// The key of the settings schema, a yes or no, in which that is remembered. It is no setting: no page shows it, and no script sees it.
        remembered_as: Cow<'static, str>,
        /// What heads the rows while several things are selected: "{count}" of them.
        /// `None`: the rows are never about what is selected, and nothing heads them (0054 section 8).
        several_selected: Option<PlanLabel>,
        /// When it stands beside the content. Otherwise the split view is
        /// collapsed and the pane slides over the content when asked for.
        beside_content_when: GnomePlanCondition,
    },
    /// An `AdwPreferencesGroup` with one `AdwActionRow` per fact, in the style
    /// class `property`, filling the window. The value can be selected. A fact without a value has no row.
    PropertyRows {
        /// Its rows, in order.
        rows: Cow<'static, [GnomeFactRowPlan]>,
    },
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

/// The row of one fact.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeFactRowPlan {
    /// The fact.
    pub fact: FactId,
    /// The row's title.
    pub title: PlanLabel,
    /// Whether a value that is longer than any tooltip (`fit_for_a_tooltip` of the store) has lost its middle. No name that a disk can hold is, in any
    /// form. One in an archive can be thirty times as long, and while GTK looks where its lines may end the window stands still: for twice as many
    /// letters four times as long, which comes to minutes.
    pub without_its_middle_if_longer_than_a_tooltip: bool,
}

/// The `GtkColumnView` of a collection.
///
/// As in Files' list view, the user can resize its columns, and it has neither
/// row nor column separators. Until the user sorts, it is in the declared
/// `default_sort`. Where its columns do not fit it scrolls sideways, and an edge beyond which there is more has libadwaita's shadow
/// (`.undershoot-start`, `.undershoot-end`; 0043). It has the keyboard focus when it comes to be shown, so that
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
    /// Where Tab goes from a row.
    pub tab: GnomeListTabPlan,
    /// The menu of a secondary click, the Menu key and Shift+F10.
    pub context_menu: Option<GnomeMenuPlan>,
    /// How entries leave by drag or clipboard, if the definition offers it.
    pub entry_transfer: Option<GnomeEntryTransferPlan>,
    /// What stands in place of the rows if there are none, and none are to come.
    pub empty: GnomeEmptyListPlan,
    /// By which columns there is a command to sort, and what becomes of the order if its column is put away.
    pub sort_offer: PlannedSortOffer,
    /// The dialog in which columns are chosen and moved. `None` for a list with one column.
    pub chooser: Option<GnomeColumnChooserPlan>,
    /// What a new window takes over from the last change of columns. `None`: nothing is kept.
    pub column_memory: Option<PlannedColumnMemory>,
}

/// Where Tab, and Shift+Tab, lead from a row of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeListTabPlan {
    /// Where.
    pub leads: GnomeListTab,
    /// Why.
    pub because: Because,
}

/// The two things that a `GtkColumnView` can be told of them: a `GtkListTabBehavior`. The arrow keys go from row to row in any case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeListTab {
    /// Out of the list, to what comes after it or before it (`GTK_LIST_TAB_ITEM`).
    OutOfTheList,
    /// To the next row, and out of the list only after the last (`GTK_LIST_TAB_ALL`, which is what GTK does unasked).
    ThroughEveryRow,
}

/// The `AdwDialog` in which a person chooses the columns of a list and their order, as Files' (0056 section 3).
///
/// It has a row with a switch for every column but the identifying one, in the order in which they stand, those that are not there
/// too, and on each row two buttons with these words as tooltip and accessible name. The first cannot go up, nor the last down. At the
/// end stands the button [`PlannedColumnMemory::reset`], if there is a memory. Every change is in force at once.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeColumnChooserPlan {
    /// Its title.
    pub title: PlanLabel,
    /// The button that moves a column one place towards the beginning.
    pub move_up: PlanLabel,
    /// The button that moves it one place towards the end.
    pub move_down: PlanLabel,
    /// Why there is one.
    pub because: Because,
}

/// What is shown where a list has nothing in it and nothing is searched for: an `AdwStatusPage` in the style class `compact`, in place of the
/// rows and of the titles of the columns.
///
/// Why there is nothing is the store's to say (`StoreView::empty_list_case`), and so is that nobody knows yet, and then the list is there.
/// What is shown for each case is [`GnomeWindowPlan::page_without_rows`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeEmptyListPlan {
    /// Its icon.
    pub icon: GnomeIconName,
    /// Its title for [`DocumentIsEmpty`](EmptyListCase::DocumentIsEmpty).
    pub document_is_empty: PlanTold<PlanLabel>,
    /// For [`FolderIsEmpty`](EmptyListCase::FolderIsEmpty).
    pub folder_is_empty: PlanTold<PlanLabel>,
    /// For [`NotAllWasRead`](EmptyListCase::NotAllWasRead).
    pub not_all_was_read: PlanTold<PlanLabel>,
    /// Why like this.
    pub because: Because,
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

/// How wide a column is until the user drags its edge (0043 section 1). No number of pixels: none is right in every font,
/// text size and locale. A double click on the edge gives this width back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeColumnWidth {
    /// What the others leave (`expand`), and never less than room for this many characters beside the icon.
    /// Where there is not that much, the list scrolls sideways.
    Expand {
        /// How many.
        least_characters: u32,
    },
    /// The widest text that the column's format ordinarily writes, in the user's font and locale, or the header if that is
    /// wider. It does not depend on the rows, so it holds still. What is wider yet ends in "…".
    WidestOfFormat,
    /// About this many characters, for values without a widest one. Longer ones end in "…".
    Characters(u32),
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
///
/// No realiser reads it yet (roadmap M5.F), and the log says so.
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

/// When what is dragged out is made, which an archive manager does by extracting it (0010 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeDragOutPolicy {
    /// Accept requests at any time, but start to make it only at
    /// `GdkDrag::drop-performed`.
    MakeAfterDrop,
    /// Start on the first request, which Files makes on hover. For a destination
    /// that will not accept a drop before it has the data. Not the default.
    MakeOnFirstRequest,
    /// Entries cannot be dragged out.
    NotOffered,
}

/// When what is copied out is made (0010 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeCopyOutPolicy {
    /// When something pastes, and not when "Copy" is chosen.
    MakeOnPaste,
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

/// What is shown where a filter finds nothing, in the folder that is open: an `AdwStatusPage` in the style class `compact`, in place
/// of the rows and of the titles of the columns. The search bar stays, and has the keyboard. It says nothing of what is in the folder without
/// the filter, which may be a lot (0003 amendment 65).
///
/// From one letter to the rows for it there is no page: only while what the rows are narrowed by is what was asked for last
/// (`StoreView::filter_requested`) does it say anything about that.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeNothingFoundPlan {
    /// Its icon.
    pub icon: GnomeIconName,
    /// Its title.
    pub title: PlanLabel,
    /// Its description: what to do.
    pub description: PlanMessage,
    /// Why like this.
    pub because: Because,
}

/// How a row says that the archive says two things about it (0024 item 3): `CollectionSnapshot::is_in_doubt`.
///
/// A sign, always at the 16 pixels that a symbolic icon is drawn for, with its colour from the style class `warning` and never the
/// colour alone: [`description`](Self::description) is its tooltip, and is among what a screen reader says of the row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeRowInDoubtPlan {
    /// The sign.
    pub icon: GnomeIconName,
    /// Where on the row it stands.
    pub place: GnomeRowMarkPlace,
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
/// The cell with the row's name has the spelled form in its tooltip, below the whole name if that is cut. The row's accessible description has
/// [`spoken`](Self::spoken) as its last sentence: after where a search has found the row, and after what is said of a row in doubt.
/// [`GnomeRowInDoubtPlan`] has a tooltip of its own, on its sign.
/// If nothing at all can be seen of the name, the parts alone are the row's accessible name, "3 spaces", and `spoken` is left out.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSpelledNamePlan {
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

/// Where a mark about a whole row stands, in the column that has the row's icon (0050).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeRowMarkPlace {
    /// Behind the last letter of the name. Where both do not fit, the middle of the name is cut and the mark stays whole.
    /// Its room comes from the name and never from the column, so no column moves when a marked row comes into view.
    AfterName,
    /// Instead of the picture of the item's type. No letter gives way, and all marks stand in one line; but a marked
    /// folder no longer looks like one. For an app whose rows are all of one type, or whose names must not be cut.
    InPlaceOfTypeIcon,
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
/// When, and which of the two it says, is the store's to say, of each document by itself:
/// `StoreView::contents_doubt`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeInDoubtPlan {
    /// The banner's title, if the document says two things about what is in it.
    pub described_in_more_than_one_way: PlanMessage,
    /// The banner's title, if it was opened though it had been called damaged.
    pub opened_though_damaged: PlanMessage,
}

impl GnomeInDoubtPlan {
    /// What it says for that reason.
    pub fn message(&self, doubt: ContentsDoubt) -> &PlanMessage {
        match doubt {
            ContentsDoubt::DescribedInMoreThanOneWay => &self.described_in_more_than_one_way,
            ContentsDoubt::OpenedThoughDamaged => &self.opened_though_damaged,
        }
    }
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
///
/// No realiser reads it yet: no action asks for more than a file so far. One that does is named in the log.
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
    /// Whether Escape chooses it: `close-response`. Exactly one, but in a question of a job whose
    /// [`GnomeJobQuestionLeft`] is `SetsAside`, which has none.
    pub is_close: bool,
}

/// What a response means to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeAlertAnswer {
    /// `PromptAnswer::Dismissed`.
    Dismiss,
    /// `PromptAnswer::Proceed`, to a consequence or to `PromptQuestion::JobsUnfinished`.
    Proceed,
    /// `PromptAnswer::Chose`, to a declared question.
    Choose(ChoiceId),
    /// An answer to a question of a running job.
    AnswerJob(GnomeJobAnswer),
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
    /// What it failed to do, if it fails: "Extract". In a heading, so without an access key.
    pub act: PlanLabel,
    /// The button that goes on although it makes too much, if its job may ask: "Extract Anyway". With its access key. It takes
    /// the place of `{go_on}` in the question of [`GnomeGoAheadPlan`].
    pub go_on: Option<PlanLabel>,
    /// Where it shows while the app has a window.
    pub with_window: Cow<'static, [GnomeJobSurface]>,
    /// Where it shows when it has none, from the turn in which the last one goes (0027 item 4).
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
    /// A `GNotification`, as [`GnomeJobNotificationPlan`] has it.
    Notification,
    /// The popover's list in a small window of its own, as [`GnomeJobsWindowPlan`] has it.
    JobsWindow {
        /// When.
        shown: GnomeJobsWindowShown,
    },
}

/// A fact of the session that the plan waits for, as [`GnomePlanCondition`] waits for a width
/// (0027 item 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeJobsWindowShown {
    /// `org.freedesktop.Notifications` has no owner on the session bus, or its
    /// `GetCapabilities` lacks `persistence`: a notification is gone before anybody looks for
    /// it. Asked again when the owner changes. If it cannot be asked, as in a sandbox, this does
    /// not hold.
    WhileNotificationsDoNotPersist,
}

/// What the places of [`GnomeJobSurface`] show of a job, whichever it is.
///
/// The arguments of its labels: `{activity}` is [`GnomeJobPlan::activity`], `{act}` [`GnomeJobPlan::act`], `{worked_on}` the name of
/// what the job works on, `{count}` a number. Without a window, only the jobs of
/// `StoreView::jobs_that_outlive_windows` are shown and only they keep the process.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobPresentationPlan {
    /// What a job is called, wherever it shows: "{activity} “{worked_on}”". Also the title of a
    /// question of the job that is put without a parent.
    pub one: PlanLabel,
    /// What several are called together.
    pub several: PlanLabel,
    /// What is said of a job while a question of its is open, set aside or not: `StoreView::is_waiting_for_an_answer`. In its row
    /// that is [`AsksSomething`](JobCircumstance::AsksSomething).
    pub waiting: PlanLabel,
    /// How it is said that one has ended.
    pub ended: GnomeJobEndingWords,
    /// A job among others in a list.
    pub row: GnomeJobRowPlan,
    /// How it is told in the app that a job has ended.
    pub toast: GnomeJobToastPlan,
    /// How it is told that one has failed, or has left something behind.
    pub not_done: GnomeJobNotDonePlan,
    /// Which things were not done as asked, and why.
    pub report: GnomeJobReportPlan,
    /// What is told of the files that an earlier run of the app left behind.
    pub leftover: GnomeLeftoverRowPlan,
    /// The notification of the jobs that run, and those of their ends.
    pub notification: GnomeJobNotificationPlan,
    /// The window for them.
    pub window: GnomeJobsWindowPlan,
    /// What the session is told meanwhile.
    pub inhibit: GnomeJobInhibitPlan,
    /// Why it is called so.
    pub because: Because,
}

impl GnomeJobPresentationPlan {
    /// The words that this plan has for a circumstance, if it has any: what [`GnomeJobRowPlan::line`] tells.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub const fn words_for(&self, told: JobCircumstance) -> Option<PlanJobLineWords<'_>> {
        // Whoever adds a circumstance says here what is said of it (0054 section 2).
        Some(match told {
            JobCircumstance::CleaningUp => PlanJobLineWords::One(&self.row.cleaning_up),
            JobCircumstance::ToldToStop => PlanJobLineWords::One(&self.row.cancelling),
            JobCircumstance::AsksSomething => PlanJobLineWords::One(&self.waiting),
            JobCircumstance::Queued => {
                let GnomeJobQueuedWords { at_once, same_device, unfinished } = &self.row.queued;
                PlanJobLineWords::ByQueueReason { at_once, same_device, unfinished }
            }
            JobCircumstance::MakesFolders => PlanJobLineWords::ByWhetherTheTotalIsKnown { known: &self.row.making_folders, unknown: &self.row.making_folders_of_an_unknown_total },
            JobCircumstance::HasAmounts => PlanJobLineWords::ByWhetherTheTotalIsKnown { known: &self.row.of_a_known_total, unknown: &self.row.of_an_unknown_total },
            JobCircumstance::Stalled | JobCircumstance::StandsStill => return None,
        })
    }
}

/// How a job has ended: a heading that says how and which job, and more about it if there is more.
///
/// How comes first. The heading is the title of a notification as well, which GNOME Shell cuts at its end: behind a long name
/// nobody would find out that the job is over (0057).
///
/// An end *has something to tell* if there is more: the job failed, left behind what it could not remove, or did not do
/// everything as it was asked (`JobAccountCounts::standing`). It is never shown as a plain success (0013 C11).
///
/// Of a job that is done there is a sentence for each `JobAccountClass` of which there was something, in the order in which they
/// are here, for one thing and for `{count}` of them (0033 section 4). Each is whole. Where several stand one after the other each has its full
/// stop, whatever [`PlanMessage::shows_final_full_stop`] says of one by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobEndingWords {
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
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobQueuedWords {
    /// `JobsAtOnce`: as many as may be are at work.
    pub at_once: PlanLabel,
    /// `JobsOnDestinationDevice`: another writes to the same disk.
    pub same_device: PlanLabel,
    /// `JobsUnfinished`: too many others stand still. It is the only one that a person can do something about, and
    /// says what.
    pub unfinished: PlanLabel,
}

/// The row of one job, in the popover and in the window alike: its name, a `GtkProgressBar`, a
/// dimmed line under that, and at the end a button that cancels it. Below the line there is
/// one with the words [`answer`](Self::answer) while a question of the job is set aside. It is there and not beside the text, so that the row has room
/// in a window of 360 pixels.
///
/// Once it has ended with something to tell, the sentence of [`GnomeJobEndingWords`] stands in place
/// of the name and the rest in the line, and there is no bar. In place of the other buttons there is one with the words
/// [`details`](Self::details), if the names are there (`StoreView::job_account`), and at the end one that puts the row away:
/// `Intent::EndedJobPutAway`. A job that failed or was cancelled has that one too (0033 section 5). An end that is only as somebody chose
/// has no row: the toast says it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobRowPlan {
    /// Which of the texts below the line has, or [`waiting`](GnomeJobPresentationPlan::waiting), of several that are true of the job
    /// ([`GnomeJobPresentationPlan::words_for`]).
    pub line: PlanJobLineOrder,
    /// Of [`Queued`](JobCircumstance::Queued). It is there although there is no progress yet, and the bar is empty.
    pub queued: GnomeJobQueuedWords,
    /// Of [`HasAmounts`](JobCircumstance::HasAmounts), when it is known how much there is to do: "{done} of {total}", both amounts
    /// of bytes as `g_format_size` writes them.
    pub of_a_known_total: PlanLabel,
    /// The same while it is not known or still grows: "{done}".
    pub of_an_unknown_total: PlanLabel,
    /// Of [`MakesFolders`](JobCircumstance::MakesFolders):
    /// "{done}" and "{total}", both numbers of folders (0036 section 1). The bar shows the same.
    pub making_folders: PlanLabel,
    /// The same if nobody knows how many it will be: "{done}". The bar is indeterminate.
    pub making_folders_of_an_unknown_total: PlanLabel,
    /// Of [`ToldToStop`](JobCircumstance::ToldToStop). The button is insensitive while that holds, whatever the line says.
    pub cancelling: PlanLabel,
    /// Of [`CleaningUp`](JobCircumstance::CleaningUp), cancelled or done: it takes back what it has made and nothing came
    /// of, for minutes if that is much (0036 section 5). There is nothing left to cancel, so while that holds the button is as above,
    /// and the bar is indeterminate: what it showed was how much had been made.
    pub cleaning_up: PlanLabel,
    /// The button's icon. It has the style class `circular`.
    pub cancel_icon: GnomeIconName,
    /// Its tooltip and accessible name.
    pub cancel: PlanLabel,
    /// The words of the button that is there while `StoreView::has_questions_set_aside`. It
    /// dispatches `Intent::JobQuestionsBroughtBack`, and each such question is put again. The popover
    /// closes with it, or it would keep the keyboard from the question.
    pub answer: PlanLabel,
    /// The words of the button that presents [`GnomeJobReportPlan`], over the row's window. The popover closes with it.
    pub details: PlanLabel,
    /// The icon of the button that puts the row of a job away that has ended. It has the style class `circular`.
    pub close_icon: GnomeIconName,
    /// Its tooltip and accessible name.
    pub close: PlanLabel,
    /// Why such a row.
    pub because: Because,
}

/// The `AdwToast` that says in the app how a job has ended, whether it was quick or slow: no window of ours shows where the files went
/// (0033 section 5).
///
/// It comes for a job of which nothing went wrong and for one whose end has something to tell but that did not fail, in the window of the job's
/// document if that is active, else in the active one. If no window of the app is, [`GnomeJobNotificationPlan`] says it. Of one that failed, or was
/// cancelled and left something behind unfinished, [`GnomeJobNotDonePlan`] tells. One that was cancelled and left nothing, finished or not, has no toast.
///
/// | `JobEndStanding` | Its title | Its button |
/// |---|---|---|
/// | `Plain` | [`completed`](Self::completed) | [`open_folder`](Self::open_folder), if `StoreJobState::destination` is known |
/// | `AsChosen` | the sentence of [`GnomeJobEndingWords`] | the same |
/// | `NeedsAttention`, and it is done | the sentences | [`GnomeJobRowPlan::details`], if the row has it. The row stays as well: a toast goes by itself |
/// | `NeedsAttention`, and it was cancelled | what it had finished | [`open_folder`](Self::open_folder), as above. The row stays as well |
///
/// Its title is no markup (`use-markup`), since it may quote an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobToastPlan {
    /// What it says if there is no more to say, with the arguments of [`GnomeJobEndingWords::completed`]. A sentence, as the guidelines want of a toast.
    pub completed: PlanLabel,
    /// The button that shows the destination in the file manager: `gtk_file_launcher_launch`. The row of a job that was cancelled and had finished
    /// something has one with these words as well, also if it left something behind besides (0070 section 4).
    pub open_folder: PlanLabel,
    /// What another toast says if a folder could not be shown, here or by [`GnomeLeftoverRowPlan::open_folder`]: `{folder}` is its
    /// last name. GTK tells whoever asked and shows nothing itself, and nobody else is there to say it. Why, in the system's words, is in the log.
    pub folder_not_shown: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// The `AdwAlertDialog` that says that a job failed, or was cancelled and left something behind (0058).
///
/// Its heading is [`GnomeJobEndingWords::failed`] or [`cancelled`](GnomeJobEndingWords::cancelled), and its body what there is to tell besides. Its button, and
/// the words for several that are told together, are of [`GnomeRefusalsPlan`]: one cause has one form.
///
/// It is over the window of the job's document, active or not, or if there is none over the active one, and waits while another dialog is there. It does not
/// give its button the focus, so that a Space or a Return meant for a search does not press it. The row stays when it closes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobNotDonePlan {
    /// As [`GnomeNameTakenPlan::unanswerable_for_ms`], and for the same reason.
    pub unanswerable_for_ms: u32,
    /// Why so.
    pub because: Because,
}

/// The report of a job that did not do everything as asked: an `AdwDialog` with an `AdwHeaderBar`, and a `GtkListView` that can only be
/// read (0033 section 5). It is made of `StoreView::job_account`.
///
/// A section for each `JobAccountClass`, in their order, headed by the class' sentence of [`GnomeJobEndingWords`]; of `KeptAsChosen` the heading alone. A
/// row is what the archive calls the thing, and under it, dimmed, why it is not there and what can be done (the failure's `what` and `remedy`) or
/// [`now_called`](Self::now_called). Ctrl+C copies the text of the row that has the focus. All of it goes through `legible_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobReportPlan {
    /// The title of its `AdwWindowTitle`.
    pub title: PlanLabel,
    /// The subtitle: `{worked_on}` is what the job worked on, since the dialog may be over another window than that archive's.
    pub subtitle: PlanLabel,
    /// Its `content-width`, in application pixels. It becomes a bottom sheet by itself in a narrow window.
    pub width: u32,
    /// Its `content-height`.
    pub height: u32,
    /// Where a thing is that has another name: `{name}` is its place, from the destination on.
    pub now_called: PlanMessage,
    /// The last line of a section of which one thing is not named.
    pub not_named_one: PlanMessage,
    /// The same of `{count}`.
    pub not_named_many: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// A row for each `StoreLeftover`: what an earlier run of the app made and could not remove (0033 section 6). It is in the popover for jobs of the
/// first window there is, never by itself opens a window, and does not keep the process. While there is one, the
/// [`JobsButton`](GnomeHeaderControl::JobsButton) is there.
///
/// It is as the row of a job that has ended, with [`heading`](Self::heading) in place of the name. In its line are the places, one to a line, and then the
/// message. Its close button has the icon and the words of [`GnomeJobRowPlan`], and dispatches `Intent::LeftoverPutAway`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeLeftoverRowPlan {
    /// What it is about.
    pub heading: PlanLabel,
    /// `WillTryAgain`.
    pub will_try_again: PlanMessage,
    /// `FolderNotThere`: the folders that they are in were not there when the app looked.
    pub folder_not_there: PlanMessage,
    /// `GivenUp`.
    pub given_up: PlanMessage,
    /// The button that shows `StoreLeftover::folder_to_show` in the file manager: the folder around the first of the places, and never that
    /// itself, which may be a file. If the store has no such folder there is no button.
    pub open_folder: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// What `g_application_send_notification` is given.
///
/// While there is no window, one notification stands for all jobs that run. Its title is
/// [`one`](GnomeJobPresentationPlan::one), or [`several`](GnomeJobPresentationPlan::several) with a
/// line for each job in the body. It is sent again when a job joins or leaves or begins or
/// ceases to wait, and not for progress. It is withdrawn when a window opens and when the last
/// job has ended.
///
/// When a job ends and no window of the app is active, one more says how: the sentence of
/// [`GnomeJobEndingWords`] is its title, and the rest its body. Each such has an id of its own, so that
/// a success does not take the place of a failure. Clicking it starts the app, which is what GIO does
/// by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobNotificationPlan {
    /// Of several jobs, the line of one that [waits](GnomeJobPresentationPlan::waiting). Its
    /// argument `{job}` is what the job is called.
    pub waiting_line: PlanLabel,
    /// The one button.
    pub button: PlanLabel,
    /// What that and a click on the notification invoke. Of the group `app.`, since the shell
    /// reaches no other.
    pub invokes: GnomeCatalogAction,
    /// Why so.
    pub because: Because,
}

/// The window for jobs without one: an `AdwWindow` with an `AdwHeaderBar` and the rows. It has
/// the height of its content and cannot be resized.
///
/// It has no close button, since what closing it would do is unclear. A close request that comes
/// all the same stops nothing and leaves it there. It goes when another window opens or the last
/// job has ended. But if the end of one of its jobs has something to tell, it stays with that row,
/// and once no job runs it has a close button: nothing else might ever have said so, and closing it
/// stops nothing any more.
///
/// Its rows are in an `AdwToastOverlay`, for the toast of a folder that could not be shown ([`GnomeJobToastPlan::folder_not_shown`]): the row of a
/// cancelled job has a button for that (0033 amendment 59).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobsWindowPlan {
    /// Its title.
    pub title: PlanLabel,
    /// Its width, in application pixels.
    pub width: u32,
    /// Why there is one at all, though the guidelines advise against it.
    pub because: Because,
}

/// `gtk_application_inhibit`: one for all jobs that outlive windows, whether or not there is a
/// window, from the first of them to the end of the last. The reason it gives is
/// [`one`](GnomeJobPresentationPlan::one) or [`several`](GnomeJobPresentationPlan::several).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobInhibitPlan {
    /// What is held up.
    pub flags: Cow<'static, [GnomeInhibitFlag]>,
    /// Why.
    pub because: Because,
}

/// `GtkApplicationInhibitFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeInhibitFlag {
    /// `GTK_APPLICATION_INHIBIT_LOGOUT`. The person can go on all the same.
    Logout,
    /// `GTK_APPLICATION_INHIBIT_SUSPEND`: the computer does not go to sleep by itself.
    Suspend,
}

/// How the questions of a running job are put: a field for each kind there is, so that none can
/// be left out (0018 item 4).
///
/// Each is an `AdwAlertDialog` in a window of the job's document while there is one. Otherwise it
/// has no parent, is shown at once and does not ask for the focus. If its window closes, it is not
/// answered but put again without one (0027 items 2, 4).
///
/// Its first response has the keyboard focus, unless there is an entry, which has it then, or the plan
/// names another: the question may come while somebody types. What Escape does is
/// [`GnomeJobQuestionLeft`]'s to say, and is the same whatever is checked (0028).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobQuestionsPlan {
    /// `JobPromptQuestion::Conflict`.
    pub name_taken: GnomeNameTakenPlan,
    /// The same question where what is there is a folder, which nothing replaces.
    pub name_taken_by_a_folder: GnomeNameTakenByAFolderPlan,
    /// `JobPromptQuestion::Password`.
    pub password: GnomeJobPasswordPlan,
    /// `JobPromptQuestion::EntryFailed`.
    pub entry_failed: GnomeEntryFailedPlan,
    /// `JobPromptQuestion::GoAhead`.
    pub go_ahead: GnomeGoAheadPlan,
    /// What becomes of a person's request to close a window while a job asks something in it. One for all
    /// four: what closing a *window* means does not vary with what is asked.
    pub window_asked_to_close: GnomeWindowAskedToClosePlan,
}

/// What a window does that a *person* tells to close while a job's question is in front in it (0049).
///
/// What a program closes goes, whatever this says: nobody is there to see that it stays.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeWindowAskedToClosePlan {
    /// What it does.
    pub does: GnomeWindowAskedToClose,
    /// Why.
    pub because: Because,
}

/// The two things that a window can do then. Neither answers the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeWindowAskedToClose {
    /// Nothing closes and nothing is answered. The dialog sounds the error bell.
    StaysWithItsQuestion,
    /// The window goes, the job goes on, and the question is put again without a parent.
    GoesWithoutItsQuestion,
}

/// What Escape does to a job's question, and with it every other way in which a *person* closes the
/// dialog without choosing. One that the program takes down says nothing to the store (0028 items
/// 1, 4). Not the closing of the window under it: `window_asked_to_close`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeJobQuestionLeft {
    /// The response that has the key: [`is_close`](GnomeAlertResponse::is_close).
    PressesItsButton,
    /// `Intent::JobQuestionSetAside`: the question stays open, and the job goes on. No response
    /// has the key: `close-response` names none.
    SetsAside,
}

/// Something already has the name of an entry.
///
/// The dialog's extra child is an `AdwPreferencesGroup` with one `AdwActionRow` for each of the two
/// files, the one that is there first; under it the expander of [`GnomeKeepBothPlan`]; and under that
/// a `GtkCheckButton`. A row's subtitle has a line for each fact that is known. The dialog has
/// `prefer-wide-layout`: with its buttons below each other, what is above them would have to scroll in
/// a window of the default height.
///
/// If the question has `refused`, the last answer was a name that cannot be. Then the body is that
/// failure's `what` and, in a paragraph of its own, its `remedy`; and the expander is open, with what
/// was typed in its entry, which has the focus in place of [`focus`](Self::focus).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeNameTakenPlan {
    /// The dialog. `{name}` in its heading is the name that is taken, below the folder that the job writes to, whose name is `{destination}` in the body.
    pub dialog: GnomeAlertDialogPlan,
    /// Above the body, whichever it is, in a paragraph of its own: the job's `{activity}` and the `{worked_on}`.
    pub about: PlanLabel,
    /// What Escape does.
    pub left: GnomeJobQuestionLeft,
    /// The response that has the keyboard focus at first: Return and Space press it.
    pub focus: GnomeJobAnswer,
    /// For so long from when it is shown the dialog takes no answer. Its responses are disabled, and
    /// it does not close either (`can-close`), which disabling them alone would leave. What is above
    /// them is insensitive as well, or a Space would check the button for all. The question may come
    /// under the hands of somebody who types. Nothing insensitive can have the focus, so it is given
    /// once that is over.
    pub unanswerable_for_ms: u32,
    /// The title of the row of the file that is there.
    pub existing: PlanLabel,
    /// That of the one that would take its place.
    pub incoming: PlanLabel,
    /// The line with the `{size}` of a file.
    pub size: PlanLabel,
    /// The line with when it was last `{modified}`.
    pub modified: PlanLabel,
    /// The way to keep both.
    pub keep_both: GnomeKeepBothPlan,
    /// The check button, off at first: with it the answer is `JobPromptScope::AllOfThisKind`.
    pub for_all: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// What has the name is a folder, `JobFileKind::Folder`. The dialog is that of [`GnomeNameTakenPlan`], with all that is above its
/// buttons and all that holds for it, but for what is here.
///
/// The folder is not replaced whatever is answered (0008 amendment 60), so there is no response that says so. In the place of
/// [`Replace`](GnomeJobAnswer::Replace) is [`KeepBoth`](GnomeJobAnswer::KeepBoth), whose words do not change. It answers by the table
/// of [`GnomeKeepBothPlan`], and as if the entry were empty while the expander is closed; while that is open it is the dialog's default.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeNameTakenByAFolderPlan {
    /// The dialog, with the arguments of the other.
    pub dialog: GnomeAlertDialogPlan,
    /// The expander's label: "Keep Both" is a button here.
    pub expander: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// How both files are kept if a name is taken: a `GtkExpander`, closed at first, with a `GtkEntry`,
/// which has the focus once a person opens it, as in Files.
///
/// While it is open, the dialog's response [`Replace`](GnomeJobAnswer::Replace) has the words
/// [`response`](Self::response), is not destructive, is the dialog's default, which the entry activates (as in
/// Files), and answers so:
///
/// | The entry | The check button | `JobPromptAnswer` |
/// |---|---|---|
/// | empty | off | `Conflict` with `KeepBoth`, for `ThisOne` |
/// | a name | off | `KeepBothAs` with that name, as it was typed |
/// | (insensitive) | on | `Conflict` with `KeepBoth`, for `AllOfThisKind` |
///
/// Whether there can be such a name is the engine's to say, and nothing here checks it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeKeepBothPlan {
    /// The expander's label.
    pub expander: PlanLabel,
    /// The entry's accessible name.
    pub name: PlanLabel,
    /// Its placeholder text: what happens if it is left empty.
    pub placeholder: PlanLabel,
    /// What the response says meanwhile.
    pub response: PlanLabel,
}

/// An entry, or the archive as a whole, is locked.
///
/// The dialog's extra child is a `GtkPasswordEntry` with `show-peek-icon` and `activates-default`.
/// The answer is `JobPromptScope::AllOfThisKind`: whether a password opens an entry is found by
/// trying it, so there is nothing to ask about its reach.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeJobPasswordPlan {
    /// The dialog, whose body names the `{locked}` entry, or else the archive. Its response
    /// [`Unlock`](GnomeJobAnswer::Unlock) is disabled while the entry is empty.
    pub dialog: GnomeAlertDialogPlan,
    /// What Escape does.
    pub left: GnomeJobQuestionLeft,
    /// The body in place of that from the second attempt on, with the same argument.
    pub body_after_a_wrong_one: PlanMessage,
    /// The entry's placeholder text and accessible name.
    pub entry: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// One entry could not be done, and the others can.
///
/// The dialog's extra child is a `GtkCheckButton`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeEntryFailedPlan {
    /// The dialog. `{item}` in its heading is the entry. It has no body of its own: that is the
    /// failure's `what` and, in a paragraph of its own, its `remedy`.
    pub dialog: GnomeAlertDialogPlan,
    /// What Escape does.
    pub left: GnomeJobQuestionLeft,
    /// The check button, off at first: with it the answer is `JobPromptScope::AllOfThisKind`. It
    /// says nothing about [`StopJob`](GnomeJobAnswer::StopJob).
    pub for_all: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// A job would make so much that somebody should agree to it first (0036 section 4). One dialog
/// with four texts, two for each doubt; nothing is above its buttons but these.
///
/// | `JobDoubt` | Its words | Arguments |
/// |---|---|---|
/// | `ManyUnlistedFolders`, all of them counted | those of [`dialog`](Self::dialog) | `{worked_on}`, `{item_count}`, `{folders}` |
/// | the same of an archive that is counted as it is read | [`so_far`](Self::so_far) | the same |
/// | `NotEnoughRoom` for its bytes | [`lacks_bytes`](Self::lacks_bytes) | `{destination}`, `{needed}`, `{free}` |
/// | `NotEnoughRoom` for its files, links and folders | [`lacks_files`](Self::lacks_files) | the same |
///
/// Where the number that a text counts by is 1 it has another body: [`body_of_one`](Self::body_of_one), and that of
/// [`GnomeGoAheadWords`]. That number is `{item_count}` where folders are asked about, and `{needed}` of files.
///
/// Which of the last two it is, and the two numbers, `JobRoomLacking::of` says. `{destination}` is the
/// name of the folder that the job writes to. What is asked about is what the job extracts, which may be a
/// part of the archive: so no text says that the archive *is* so much.
///
/// The texts are true of every operation and name none (0051). What "this" is stands above whichever is said, as a paragraph of
/// its own: [`about`](Self::about), then an empty line, in `AdwAlertDialog::body`. The answer [`GoAhead`](GnomeJobAnswer::GoAhead) is
/// called `{go_on}`, and in its place goes, whole and with its access key, [`GnomeJobPlan::go_on`] of the job's operation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeGoAheadPlan {
    /// The dialog.
    pub dialog: GnomeAlertDialogPlan,
    /// "{activity} “{worked_on}”", as the job is called in its row: a paragraph above whichever text is said, always.
    pub about: PlanLabel,
    /// In place of its body, if it is one item that would make so many.
    pub body_of_one: PlanMessage,
    /// What Escape does.
    pub left: GnomeJobQuestionLeft,
    /// If there is no end of them in sight.
    pub so_far: GnomeGoAheadWords,
    /// If the disk has too few bytes free. Both are sizes.
    pub lacks_bytes: GnomeGoAheadWords,
    /// If it can take too few more files. Both are numbers.
    pub lacks_files: GnomeGoAheadWords,
    /// Why it asks at all, and so.
    pub because: Because,
}

/// What the dialog of a [`GnomeGoAheadPlan`] says in place of its own words.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeGoAheadWords {
    /// In place of its heading.
    pub heading: PlanLabel,
    /// In place of its body.
    pub body: PlanMessage,
    /// In place of that, if the text counts by 1. `None` for sizes, which count nothing.
    pub body_of_one: Option<PlanMessage>,
}

/// What a response to a question of a job tells the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeJobAnswer {
    /// `JobConflictChoice::Skip` or `JobEntryFailedChoice::Skip`.
    Skip,
    /// `JobConflictChoice::KeepBoth`. By no standard rule: [`GnomeKeepBothPlan`] is that answer.
    KeepBoth,
    /// `JobConflictChoice::Overwrite`; but what [`GnomeKeepBothPlan`] says while its expander is open.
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

/// The question before the app ends with its jobs undone.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeQuitQuestionPlan {
    /// The dialog: `Proceed` stops the jobs and quits, `Dismiss` stays.
    pub dialog: GnomeAlertDialogPlan,
    /// Why it asks so.
    pub because: Because,
}

/// How somebody is told that what they have just asked for was not done, and why: one alert for each
/// `StoreRefusalReport` of a turn, however much is in it (0030 item 4).
///
/// It is an `AdwAlertDialog` on the window of the report's `beside`. If that is `None`, or has no window any more, it is
/// presented by itself and never on another window of ours; no window is opened for it, it asks for the focus as any
/// window does that somebody's gesture opens, and the application is held until it has closed. But an app that was told to
/// quit does not wait for it.
///
/// It tells and does not ask: its button tells the store nothing, and Return and Escape both press it. Its body is the
/// refusal's own message, or a line for each. All that comes from outside goes through `legible_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeRefusalsPlan {
    /// The heading if one thing with an `about` was refused, to an operation that has an `activity`: the words of
    /// [`GnomeJobEndingWords::failed`], since one cause should not have two names. `{act}` is that of the operation's
    /// [`GnomeJobPlan`], and `{worked_on}` the name of what it was to be done to.
    pub one: PlanLabel,
    /// If there are several, or what it was to be done to has no name to show, and all are of one operation with an
    /// `activity`: `{act}`.
    pub same_operation: PlanLabel,
    /// If all that is reported is about settings, and at least one of them is in force and could not be saved
    /// (`SettingRefusalReason::NotKept`): that something was not done would be false. It goes by the *reason*, and not by there
    /// being no operation (0047 item 3).
    pub settings_not_saved: PlanLabel,
    /// Why a setting could not be saved, which GLib does not say: a clause for a person, after "could not be saved: ".
    pub setting_not_written: PlanMessage,
    /// Why no setting can be changed at all.
    pub no_storage: GnomeNoStorageWords,
    /// Otherwise. It says no more than that something was not done.
    pub other: PlanLabel,
    /// If there are several, the line for each: the `{name}` and the `{message}`. Without a name, the message alone. Of
    /// one, the message is the text by itself.
    pub line: PlanLabel,
    /// So many lines at most, however much was refused.
    pub lines: u32,
    /// The line after them if there are more: `{count}` of them.
    pub more: PlanMessage,
    /// In place of the message of a refusal for the reason `Undeclared` or `BadArgument`, which was written for whoever
    /// wrote the call.
    pub mistake: PlanMessage,
    /// The message about something that somebody has opened or chosen and that is in no folder of this computer: a file on a server that is
    /// not mounted as one, or in the trash. The store never hears of it, since it knows things by their paths, so it is the realiser that
    /// refuses. What came with it and has a path is done.
    pub not_in_a_folder: PlanMessage,
    /// The same about a folder that was chosen for what comes out: the `{folder}`.
    pub no_such_destination: PlanMessage,
    /// The one button.
    pub close: PlanLabel,
    /// Why so, and why there.
    pub because: Because,
}

/// Why nothing can remember a setting, where that is known: what `SettingChangeable::NoStorage` has for a person. Each is a clause that follows
/// "cannot be changed: ", and has no full stop of its own at its end. What the system says of it, and which files were looked for, is in the log.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeNoStorageWords {
    /// The schema is not installed, or is that of another version.
    pub app_is_incomplete: PlanMessage,
    /// What reads and writes them did not begin, or has failed.
    pub not_begun: PlanMessage,
    /// The `{folder}` in which they are kept in a file, as inside a Flatpak, is not there or cannot be written to. No administrator is blamed for that,
    /// though GLib has one answer for both.
    pub folder_is_closed: PlanMessage,
}

/// The `AdwPreferencesDialog` (0045 section 7), presented over the window it was asked for in.
///
/// Each row dispatches a `SettingsChangeRequested` with one change as soon as somebody has changed it, by
/// `SettingChanger::SettingsPage`, and follows `StoreTurn::settings_changed`. It is bound to nothing (0045 section 5). What was stored is read
/// again when the dialog opens.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSettingsPlan {
    /// When a change is asked for.
    pub taken: GnomeSettingsTaken,
    /// Whether it has a search button: `search-enabled`.
    pub searchable: bool,
    /// Its pages, in order. With one only, libadwaita shows no switcher and the dialog has its own title.
    pub pages: Cow<'static, [GnomeSettingsPagePlan]>,
    /// The subtitle of a row whose setting an administrator has set, in place of its own; or the description of its group, if the row is alone
    /// there and has its value for a subtitle. A combo box among other rows has it in a second line of its subtitle, below its value. The row is insensitive.
    pub locked: PlanMessage,
    /// What the page's `AdwBanner` says while nothing can be stored (`SettingChangeable::NoStorage`), above rows that are all insensitive: `{because}` is
    /// the reason that the store has ([`GnomeNoStorageWords`]). No single row says it, and no administrator is blamed.
    pub no_storage: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// When a change on a page is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeSettingsTaken {
    /// With each change: the dialog has no "Apply" and no "Cancel".
    AtOnce,
}

/// An `AdwPreferencesPage`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSettingsPagePlan {
    /// Which page.
    pub page: SettingsPageId,
    /// Its title, in the switcher and in what the search finds.
    pub title: PlanLabel,
    /// Its icon there.
    pub icon: GnomeIconName,
    /// Its `AdwPreferencesGroup`s, in order.
    pub groups: Cow<'static, [GnomeSettingsGroupPlan]>,
}

/// An `AdwPreferencesGroup`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSettingsGroupPlan {
    /// Its title, if it has one. One with a [`description`](Self::description) always has, or that would be read before anything says of what it is: its
    /// own, or that of its one row.
    pub title: Option<PlanLabel>,
    /// What there is to say of its one row, where that has no place for it: `description`, above the row. An `AdwComboRow` shows what it is
    /// set to where another row has its subtitle.
    pub description: Option<PlanMessage>,
    /// Its rows, in order.
    pub rows: Cow<'static, [GnomeSettingRowPlan]>,
}

/// One setting. Its title is a mnemonic: `use-underline`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSettingRowPlan {
    /// The setting.
    pub setting: SettingId,
    /// The row it is.
    pub control: GnomeSettingControl,
    /// Its title.
    pub title: PlanLabel,
    /// Its subtitle, if there is more to say. Never of a [`ComboRow`](GnomeSettingControl::ComboRow): see [`GnomeSettingsGroupPlan::description`].
    pub subtitle: Option<PlanMessage>,
    /// Why this row.
    pub because: Because,
}

/// libadwaita's rows for something that is set, and not asked: other than in a form, what is set can be put back, so a row says what it
/// is now.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeSettingControl {
    /// `AdwSwitchRow`: yes or no.
    SwitchRow,
    /// `AdwComboRow`: one of these, in order. The one that holds is its subtitle (`use-subtitle`), as Files has it on `main` (its 51.1 has not). At the end of the row it
    /// has no room beside a long title: at 360 pixels three letters of it were left.
    ComboRow {
        /// They.
        choices: Cow<'static, [GnomeSettingChoicePlan]>,
    },
    /// `AdwSpinRow`: a number, by the bounds that the setting declares.
    SpinRow,
    /// `AdwEntryRow` with `show-apply-button`: text, which is taken when somebody says that it is done.
    EntryRow,
    /// `AdwActionRow` with the folder's name as its subtitle, and a button that opens a `GtkFileDialog` for another.
    ///
    /// No realiser reads it yet: no setting is a folder so far. One that is is named in the log.
    FolderRow {
        /// The button's tooltip and accessible name.
        choose: PlanLabel,
        /// The subtitle while no folder is chosen.
        none: PlanLabel,
    },
}

/// One of the choices of an `AdwComboRow`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeSettingChoicePlan {
    /// The choice.
    pub choice: ChoiceId,
    /// What it says.
    pub label: PlanLabel,
}

/// By what names are compared wherever a list is sorted by one (0048 section 5).
///
/// It is about *both* orders that a person can choose between, numbers by their value and digit by digit, and never about
/// one alone: the choice promises something about digits, and would else move names that have none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub struct GnomeNameOrderPlan {
    /// Whose order it is.
    pub order: GnomeNameOrder,
    /// Why that.
    pub because: Because,
}

/// Whose way with letters, marks and punctuation the orders of names have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::gnome))]
pub enum GnomeNameOrder {
    /// GLib's, by the person's locale, which is that of Files: `g_utf8_collate_key_for_filename` where numbers go by their
    /// value, and its twin that takes digits one by one, made as 0048 section 5 says. A key for each part of a path. In
    /// the locale `C` or `POSIX`: as [`Portable`](Self::Portable), and the log says so once.
    AsInFiles,
    /// The store's own pair, which is the same on every platform and in every locale: `NameCollations::portable`.
    Portable,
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
