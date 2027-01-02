//! macOS's plan: a complete menu bar, an `NSToolbar` the user can rearrange,
//! windows and their sheets, and the scripting dictionary.
//!
//! No agent can run macOS where this is reviewed, so the value says everything
//! the realiser needs, down to which menu is registered as the Window menu. The
//! idioms are in `docs/research/macos.md` §1.3; what the frontend is made of is
//! ruled by 0006. Nouns are AppKit's (<https://developer.apple.com/documentation/appkit>).

use std::borrow::Cow;

use diogenes_ui_model::{
    ActionId, AppleEventCode, AutomationPropertySource, AutomationSubject, ChoiceId, CollectionId, ColumnId, ContentsDoubt, DocumentKindId, EmptyListCase, FourCharCode,
    JobCircumstance, ObservableId, OperationId, ParamId, PartId, QuestionId, SceneId, SettingId, SettingsPageId, SortDirection
};

use crate::{Because, DocumentPlacementPlan, PlanJobLineOrder, PlanJobLineWords, PlanLabel, PlanMessage, PlanPlaceholderCondition, SettingDefaultPlan, PlannedColumnMemory, PlannedSortOffer, PlanTold};

/// A whole application's interface on macOS.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosPlan {
    /// Every action offered on macOS, in definition order.
    pub actions: Cow<'static, [MacosActionPlan]>,
    /// `NSApplication.mainMenu`: every command there is, the app's and the
    /// platform's.
    pub menu_bar: MacosMenuBarPlan,
    /// One per scene offered here.
    pub windows: Cow<'static, [MacosWindowPlan]>,
    /// What shows when the app is started, or its Dock icon clicked, with nothing
    /// to open and no window there.
    pub empty_start: MacosEmptyStartPlan,
    /// How input is gathered, for every action that asks (0002 D10.4, C7).
    pub gathering: Cow<'static, [MacosGatheringPlan]>,
    /// What happens before every destructive action (0002 D10.4, C8).
    pub consequences: Cow<'static, [MacosConsequencePlan]>,
    /// How each declared question is put (0002 D10.4, C12).
    pub questions: Cow<'static, [MacosQuestionPlan]>,
    /// Where each operation that runs as a job shows (0002 D10.4, C11).
    pub jobs: Cow<'static, [MacosJobPlan]>,
    /// What those places show of a job, and what is said when one has ended.
    pub job_presentation: MacosJobPresentationPlan,
    /// How each question is put that a running job can have (0018 item 4).
    pub job_questions: MacosJobQuestionsPlan,
    /// What is asked before [`Terminate`](MacosActionEffect::Terminate), or any other request to
    /// quit, ends the app with work undone. Always there: on macOS Quit has to end the app, and
    /// AppKit asks for it without our menu too (0027 item 5).
    pub quit_with_jobs: MacosQuitQuestionPlan,
    /// How it is said that something was not done, to whoever has just asked for it (0030 item 4).
    pub refusals: MacosRefusalsPlan,
    /// What each setting offered here is until the person sets it (0048 section 3; C17).
    pub setting_defaults: Cow<'static, [SettingDefaultPlan]>,
    /// The Settings window. `None` where no action that is offered presents it
    /// ([`ShowSettingsWindow`](MacosActionEffect::ShowSettingsWindow)).
    pub settings: Option<MacosSettingsPlan>,
    /// How a row says that other programs may see something else in its place, whichever list it is in.
    pub row_in_doubt: MacosRowInDoubtPlan,
    /// How a row says what is hidden in its name, whichever list it is in.
    pub spelled_name: MacosSpelledNamePlan,
    /// What scripts, Shortcuts and Siri call things (0002 D10.4, C9).
    pub automation: MacosAutomationPlan,
    /// `CFBundleDocumentTypes`: one per content type (0006 D4).
    pub document_types: Cow<'static, [MacosDocumentTypePlan]>,
    /// The Objective-C classes that must be registered before AppKit looks them
    /// up by name (0006 D4).
    pub runtime_classes: Cow<'static, [MacosRuntimeClassPlan]>,
}

/// A run-time fact a node can wait for (0001 D4.2).
///
/// Closed, and today it has one member: AppKit answers for itself what the other
/// platforms' plans must condition (a toolbar overflows by
/// [priority](MacosVisibilityPriority), a split view collapses its inspector).
/// A new run-time fact is a new variant, which every realiser must then match,
/// or it is a declared observable (0001 D4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosPlanCondition {
    /// Whatever the window does.
    Always,
}

/// What a person who starts the app with no file sees.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosEmptyStartPlan {
    /// What shows.
    pub shows: MacosEmptyStart,
    /// Why that.
    pub because: Because,
}

/// What an app that has no document to show can show. 0018 leaves the choice to
/// the rules, which cite what shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosEmptyStart {
    /// The menu bar and no window. A `Placeholder` for "nothing is open" is then
    /// never seen, and its part should be `NotRealisedHere`.
    MenuBarOnly,
    /// The panel with which this action asks for a file: the realiser invokes the
    /// action, as if it had been chosen in the menu. Dismissing the panel leaves
    /// the menu bar and no window, so here too a placeholder for "nothing is open"
    /// is never seen.
    OpenPanel(ActionId),
    /// The window of this scene without a document, and so with the placeholder
    /// for that.
    Window(SceneId),
}

// ---- actions ------------------------------------------------------------------

/// One action of the app's, with the words, symbol and keys it has wherever it
/// appears.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosActionPlan {
    /// The declared action.
    pub action: ActionId,
    /// Its title in a menu.
    pub label: PlanLabel,
    /// Its symbol, where a control shows one.
    pub symbol: Option<MacosSymbolName>,
    /// Its key equivalent.
    pub key_equivalent: Option<MacosKeyEquivalent>,
    /// The `action` its menu item has.
    pub selector: MacosActionSelector,
    /// What choosing it makes the toolkit do.
    pub effect: MacosActionEffect,
    /// Why it is named, drawn and bound like this.
    pub because: Because,
}

/// `NSMenuItem.action`. Whichever it is, the store is asked first (0017 item 4).
///
/// It matters because AppKit reads the menus: it adds Open Recent beside an item
/// that sends `openDocument:` and beside no other
/// (`docs/research/macos-spikes.md`, "Facts to build on").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosActionSelector {
    /// The realiser's own, the same for every such action.
    Dispatch,
    /// `openDocument:`, which our `NSDocumentController` subclass overrides to
    /// dispatch the action.
    OpenDocument,
}

/// What the realiser does when the store passes an action back to it as
/// `StorePlatformRequest::CarryOut`. The gesture itself only dispatches
/// `Intent::ActionInvoked` (0017 item 4).
///
/// It is here because which of these an action is follows from its standard
/// role, a hint that a realiser may not see (0001 D4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosActionEffect {
    /// Nothing: the store does it, and shows it by what changes.
    StoreOnly,
    /// `orderFrontStandardAboutPanelWithOptions:`, from the app's declared
    /// identity (0002 D6.1).
    OrderFrontAboutPanel,
    /// Shows the Settings window.
    ShowSettingsWindow,
    /// Shows the window of another scene.
    ShowWindow(SceneId),
    /// `performClose:` on the key window, which asks the store (0006 D4, row 6).
    PerformClose,
    /// `terminate:`, which asks the store (0006 D4, row 7): `applicationShouldTerminate:`
    /// dispatches `Intent::QuitRequested`, returns `NSTerminateLater`, and answers with
    /// `StorePlatformRequest::QuitDecided`. The question the store may raise meanwhile is
    /// [`MacosPlan::quit_with_jobs`].
    Terminate,
    /// Holds the documents opened lately, which `NSDocumentController` keeps.
    /// AppKit's list, not ours (0006 D4, row 3).
    OpenRecentMenu,
    /// Puts the cursor in the search field that realises this part.
    FocusSearchField(PartId),
    /// `selectAll:` to the first responder, which a table answers for its rows.
    SelectAll,
    /// `showHelp:`, which opens the help book `Info.plist` names.
    ShowHelp,
}

/// An SF Symbol, by name: `square.and.arrow.up`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSymbolName(pub Cow<'static, str>);

/// `NSMenuItem.keyEquivalent` with its modifier mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosKeyEquivalent {
    /// The key, by the character it types, in lower case: Shift is a modifier
    /// here and never a capital. Return is `'\r'` and Delete `'\u{8}'`, as
    /// AppKit has them.
    pub key: char,
    /// ⌘.
    pub command: bool,
    /// ⇧.
    pub shift: bool,
    /// ⌥.
    pub option: bool,
    /// ⌃.
    pub control: bool,
}

// ---- the menu bar -------------------------------------------------------------

/// The menu bar. Complete: "Make every toolbar item available as a command in
/// the menu bar"
/// (<https://developer.apple.com/design/human-interface-guidelines/toolbars>).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosMenuBarPlan {
    /// Its menus, from the app's own to Help.
    pub menus: Cow<'static, [MacosMenuPlan]>,
    /// Why these, in this order.
    pub because: Because,
}

/// One menu of the menu bar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosMenuPlan {
    /// Which menu it is to AppKit, which adds items of its own to some.
    pub role: MacosMenuRole,
    /// Its title.
    pub title: PlanLabel,
    /// Its items, in order.
    pub items: Cow<'static, [MacosMenuItemPlan]>,
    /// Why there is such a menu.
    pub because: Because,
}

/// What a menu is registered as with `NSApplication`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosMenuRole {
    /// The first menu, which AppKit titles with the app's name.
    Application,
    /// `windowsMenu`: AppKit lists the open windows in it.
    Windows,
    /// `helpMenu`: AppKit puts its search field in it.
    Help,
    /// Nothing special. File, Edit, View and the app's own menus.
    Ordinary,
}

/// One item of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosMenuItemPlan {
    /// What it is. An item that cannot be chosen stays, disabled: menus on macOS
    /// always show the same items (`docs/research/macos.md` §1.3).
    pub item: MacosMenuItem,
    /// Who puts it there.
    pub made_by: MacosMenuItemMaker,
    /// Why it is in this menu, here.
    pub because: Because,
}

/// Who makes a menu item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosMenuItemMaker {
    /// The realiser, from this node.
    Realiser,
    /// AppKit, unasked. The realiser makes nothing for it, or there are two. The
    /// node says what a person will find there, and roughly where: AppKit chooses
    /// the exact place.
    AppKit,
}

/// What a menu holds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosMenuItem {
    /// One of the app's actions. Title, symbol and key are the action's.
    Action(ActionId),
    /// One the platform supplies and AppKit carries out (0001 D4.6; 0006 A6).
    Catalog(MacosCatalogItemPlan),
    /// `NSMenuItem.separator`.
    Separator,
    /// A menu in the menu.
    Submenu(MacosMenuPlan),
}

/// A menu item with no declared action behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosCatalogItemPlan {
    /// Which one.
    pub item: MacosCatalogItem,
    /// Its title.
    pub label: PlanLabel,
    /// Its key equivalent.
    pub key_equivalent: Option<MacosKeyEquivalent>,
}

/// The menu items every Mac app has, and what AppKit is sent when one is chosen.
/// All go to the first responder, which also decides whether they are enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosCatalogItem {
    /// `orderFrontStandardAboutPanel:`, where the app declares no About.
    AboutApplication,
    /// `NSApplication.servicesMenu`. AppKit fills it.
    Services,
    /// `hide:`.
    HideApplication,
    /// `hideOtherApplications:`.
    HideOthers,
    /// `unhideAllApplications:`.
    ShowAll,
    /// `terminate:`, where the app declares no Quit.
    QuitApplication,
    /// The documents opened lately, in a submenu that `NSDocumentController`
    /// makes and fills. Always [`MacosMenuItemMaker::AppKit`]'s (0006 "Spike
    /// results", 1).
    OpenRecent,
    /// `performClose:`, where the app declares no Close.
    CloseWindow,
    /// `renameDocument:`: the document's *file* (0006 D2.3).
    RenameDocument,
    /// `moveDocument:` (0006 D2.3). In no menu until somebody decides how a move
    /// to another volume keeps off the main thread (0006 "Spike results", 8).
    MoveDocument,
    /// `undo:`: in a text field.
    Undo,
    /// `redo:`.
    Redo,
    /// `cut:`: in a text field, where the app declares no Cut.
    Cut,
    /// `copy:`.
    Copy,
    /// `paste:`.
    Paste,
    /// `delete:`: in a text field, where the app declares no Delete.
    Delete,
    /// `selectAll:`.
    SelectAll,
    /// Start Dictation, which AppKit adds to the Edit menu.
    StartDictation,
    /// Emoji & Symbols, which AppKit adds to the Edit menu.
    EmojiAndSymbols,
    /// `toggleInspector:`, which shows and hides the [`Inspector`](MacosPartRealisation::Inspector) of the window in front
    /// (`NSSplitViewController`, since macOS 14). The realiser writes "Show Inspector" or "Hide Inspector" when the menu is validated:
    /// the plan has the first. It is no action of the app's and no observable, since it is like how wide the pane is (0025 item 4.4).
    ToggleInspector,
    /// `toggleToolbarShown:`.
    ToggleToolbar,
    /// `runToolbarCustomizationPalette:`.
    CustomizeToolbar,
    /// `toggleFullScreen:`.
    ToggleFullScreen,
    /// `performMiniaturize:`.
    Minimize,
    /// `performZoom:`.
    Zoom,
    /// `arrangeInFront:`.
    BringAllToFront,
    /// `showHelp:`.
    ShowHelp,
    /// Sorts the list of the window in front by this column: `Intent::SortRequested`, in the direction that is in force. If it is sorted
    /// by it already, nothing happens. No selector of AppKit's: the realiser has one for each of these four, and its window controller
    /// answers. The item is marked (`NSMenuItem.state`) while the list is sorted by it, whoever asked for that; it is disabled while its
    /// column is not there, and all of them without a document (0056).
    SortBy(CollectionId, ColumnId),
    /// Turns the order round: `Intent::SortRequested` with the column that is in force. The one that holds is marked.
    SortDirection(CollectionId, SortDirection),
    /// Shows the column in the window in front, or puts it away: `NSTableColumn.isHidden`. It is marked while the column is there.
    ShowColumn(CollectionId, ColumnId),
    /// Has the columns of the window in front be as planned, and [what is kept of them](MacosTablePlan::column_memory) go.
    ResetColumns(CollectionId),
}

// ---- windows and their toolbars -----------------------------------------------

/// The window of one scene.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosWindowPlan {
    /// Which scene it shows.
    pub scene: SceneId,
    /// What kind of window it is.
    pub kind: MacosWindowKind,
    /// Its width when nothing is remembered, in points.
    pub default_width: u32,
    /// Its height when nothing is remembered.
    pub default_height: u32,
    /// Its toolbar.
    pub toolbar: Option<MacosToolbarPlan>,
    /// Every part of the scene, realised or not (0002 D5.4).
    pub parts: Cow<'static, [MacosPartPlan]>,
    /// How it houses documents. `None` for a fact sheet, which is about a document and holds
    /// none.
    pub housing: Option<MacosWindowHousingPlan>,
    /// Why it is this kind of window, of this size.
    pub because: Because,
}

impl MacosWindowPlan {
    /// What stands in place of the rows of the window's list, by why there are none. `None`: the window has no such list, or nothing
    /// to search it with.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn page_without_rows(&self, case: EmptyListCase) -> Option<PlanTold<MacosPageWithoutRows<'_>>> {
        let of_the_table = |heading: fn(&MacosTableWithoutRowsPlan) -> &PlanTold<PlanLabel>| {
            let table = self.parts.iter().find_map(|part| if let MacosPartRealisation::Table(table) = &part.realised_as { Some(&table.empty) } else { None })?;
            Some(heading(table).as_ref().map(|heading| MacosPageWithoutRows { symbol: None, heading, explanation: None }))
        };
        let of_the_search = |page: fn(&MacosPartRealisation) -> Option<PlanTold<&MacosNothingFoundPlan>>| {
            let page = self.parts.iter().find_map(|part| page(&part.realised_as))?;
            Some(page.map(|page| MacosPageWithoutRows { symbol: Some(&page.symbol), heading: &page.heading, explanation: Some(&page.explanation) }))
        };
        match case {
            EmptyListCase::DocumentIsEmpty => of_the_table(|table| &table.document_is_empty),
            EmptyListCase::FolderIsEmpty => of_the_table(|table| &table.folder_is_empty),
            EmptyListCase::NotAllWasRead => of_the_table(|table| &table.not_all_was_read),
            EmptyListCase::NothingFound => of_the_search(|part| if let MacosPartRealisation::ToolbarSearchField { nothing_found, .. } = part { Some(PlanTold::Told(nothing_found)) } else { None }),
            EmptyListCase::NothingFoundInWhatWasRead => {
                of_the_search(|part| if let MacosPartRealisation::ToolbarSearchField { nothing_found_in_what_was_read, .. } = part { Some(nothing_found_in_what_was_read.as_ref()) } else { None })
            }
        }
    }
}

/// What stands in place of the rows of a table, borrowed from a plan's fields. It is no part of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacosPageWithoutRows<'a> {
    /// Its symbol, if it has one.
    pub symbol: Option<&'a MacosSymbolName>,
    /// Its heading.
    pub heading: &'a PlanLabel,
    /// The text under it.
    pub explanation: Option<&'a PlanMessage>,
}

/// How a window houses documents, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosWindowHousingPlan {
    /// How.
    pub housing: MacosHousing,
    /// Why so.
    pub because: Because,
}

/// How the window of a document houses it (0021 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosHousing {
    /// Each document has an `NSWindow` of its own. AppKit may show several as tabs of one: a
    /// tab there *is* a window.
    OneDocument {
        /// Whether it may.
        tabbing: MacosWindowTabbing,
    },
}

/// `NSWindow.tabbingMode`, as far as a plan sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosWindowTabbing {
    /// `.automatic`: as the user prefers, in System Settings.
    Automatic,
    /// `.disallowed`: never.
    Disallowed,
}

impl MacosHousing {
    /// Where a new document goes, for [`place_document`](crate::place_document). So no plan can
    /// ask for a shared window where there is none.
    ///
    /// Not asked on macOS, where AppKit makes the window of a document (0006 D4) and shows it
    /// as a window or as a tab.
    pub const fn placement(&self) -> DocumentPlacementPlan {
        match self {
            Self::OneDocument { .. } => DocumentPlacementPlan::ONE_EACH,
        }
    }
}

/// What kind of window a scene is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosWindowKind {
    /// The window of a document, titled and given its proxy icon by its
    /// `NSDocument`, where it has one (0006 D2.1).
    Document,
    /// An ordinary window about the front document, with this title. It stays about that document, whichever is in front later.
    Auxiliary {
        /// Its title. `{document}` in it is what the document's own window is called.
        title: PlanLabel,
    },
}

/// An `NSToolbar`. The realiser answers its delegate from this and decides
/// nothing (0001 D4.2). Its `displayMode` is left alone: AppKit's default, or what
/// the user chose.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosToolbarPlan {
    /// `NSToolbar.identifier`, under which AppKit remembers what the user did to
    /// it. Must not change between releases.
    pub identifier: Cow<'static, str>,
    /// `toolbarDefaultItemIdentifiers:`, in order.
    pub default_items: Cow<'static, [MacosToolbarItemIdentifier]>,
    /// `toolbarAllowedItemIdentifiers:` beyond AppKit's own, which are its spaces and what
    /// [`default_items`](Self::default_items) has of its others: every item there can be.
    pub allowed_items: Cow<'static, [MacosToolbarItemPlan]>,
    /// `allowsUserCustomization` and `autosavesConfiguration`.
    pub user_can_customize: bool,
    /// `NSWindow.toolbarStyle`.
    pub style: MacosToolbarStyle,
    /// Why it holds these.
    pub because: Because,
}

/// `NSToolbarItem.Identifier`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosToolbarItemIdentifier {
    /// One of ours: a wire id, stable because AppKit saves it (0006 A7).
    Own(Cow<'static, str>),
    /// `NSToolbarSpaceItemIdentifier`: separates two groups.
    Space,
    /// `NSToolbarFlexibleSpaceItemIdentifier`: pushes what follows to the end.
    FlexibleSpace,
    /// `NSToolbarToggleInspectorItemIdentifier`, which AppKit draws, names and connects, since macOS 14.
    ToggleInspector,
}

/// One item the toolbar may hold.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosToolbarItemPlan {
    /// How [`default_items`](MacosToolbarPlan::default_items) and the user's
    /// saved arrangement refer to it.
    pub identifier: MacosToolbarItemIdentifier,
    /// What it is.
    pub control: MacosToolbarControl,
    /// `label`, and `paletteLabel` in the customisation sheet. Shorter than the
    /// menu's title where that helps, and never with an ellipsis.
    pub label: PlanLabel,
    /// Its symbol.
    pub symbol: Option<MacosSymbolName>,
    /// Which items leave first when the window is too narrow.
    pub visibility_priority: MacosVisibilityPriority,
    /// When it is there at all.
    pub shown_when: MacosPlanCondition,
    /// Why it is on the toolbar, and this important.
    pub because: Because,
}

/// What a toolbar item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosToolbarControl {
    /// A bordered `NSToolbarItem` that sends this action.
    Button(ActionId),
    /// An `NSSearchToolbarItem`, realising this part.
    SearchField(PartId),
}

/// `NSToolbarItem.VisibilityPriority`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosVisibilityPriority {
    /// `low`: first into the overflow menu.
    Low,
    /// `standard`.
    Standard,
    /// `high`: last.
    High,
}

/// `NSWindow.ToolbarStyle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosToolbarStyle {
    /// `unified`: beside the title.
    Unified,
    /// `unifiedCompact`: beside the title, and lower.
    UnifiedCompact,
    /// `expanded`: under the title.
    Expanded,
}

// ---- the parts of a scene -----------------------------------------------------

/// What became of one part of a scene (0002 D5.4: silence is not allowed).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosPartPlan {
    /// The part.
    pub part: PartId,
    /// What it is here.
    pub realised_as: MacosPartRealisation,
    /// Why.
    pub because: Because,
}

/// The things a part can be on macOS. Each says where in the window it goes, so
/// that no layout is left to the realiser.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosPartRealisation {
    /// An `NSTableView` or `NSOutlineView`, filling the window.
    Table(MacosTablePlan),
    /// The toolbar's [`SearchField`](MacosToolbarControl::SearchField) for this
    /// part. It searches as somebody types. Its placeholder is AppKit's own.
    ToolbarSearchField {
        /// Whether "readme" finds "README". The store does what it is told, and is told nothing by default: whoever makes a
        /// `FilterSpec` takes this from here (0047 item 9).
        ignoring_case: bool,
        /// What a folder on the way to what was found stands for, and how its row says so. `None`: no folder has anything in it here.
        partly_shown: Option<MacosPartlyShownPlan>,
        /// What stands in place of the rows if it finds nothing.
        nothing_found: MacosNothingFoundPlan,
        /// The same in a document that was not read to its end.
        nothing_found_in_what_was_read: PlanTold<MacosNothingFoundPlan>,
    },
    /// An `NSPathControl` along the bottom of the content, as Finder's path bar.
    PathBar,
    /// Rows of facts in an inspector: an
    /// `NSSplitViewItem(inspectorWithViewController:)` at the trailing edge. A fact without a value has no row.
    ///
    /// [`ToggleInspector`](MacosCatalogItem::ToggleInspector) shows and hides it, and the split view's `autosaveName`, which is the wire id of the
    /// part, remembers which. The realiser tells the store when it comes into view and when it goes (`Intent::FactsWatched`).
    Inspector {
        /// Whether it is there when the app is started for the first time. Later a new window begins as the last one was left
        /// (0025 item 4.4).
        shown_at_first: bool,
        /// What heads the rows while several things are selected: "{count}" of them.
        /// `None`: the rows are never about what is selected, and nothing heads them (0054 section 8).
        several_selected: Option<PlanLabel>,
    },
    /// Rows of facts in an `NSGridView`, filling the window.
    FactGrid,
    /// A symbol, a heading, a text and a button, centred in place of the content.
    /// AppKit has no control for it.
    Placeholder(MacosPlaceholderPlan),
    /// A line under the toolbar: an `NSTitlebarAccessoryViewController` with
    /// `layoutAttribute` `bottom`.
    ///
    /// Of this and the lines that the next two may put there, each is one of its own, in the order of the plan's parts.
    Notice(MacosNoticePlan),
    /// What a document that could not be read shows: an alert, or a line above what there is (0020 item 1).
    Unreadable(MacosUnreadablePlan),
    /// What stands over contents that other programs may show differently: a line as a
    /// [`Notice`](Self::Notice) is, without a button.
    InDoubt(MacosInDoubtPlan),
    /// The view the binary registered for this part, at the bottom of the
    /// inspector (0002 D5.5). Its `because` is [`Because::Authored`].
    HandWritten,
    /// Nothing, for the reason given.
    NotRealisedHere,
}

/// The view-based table of a collection.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosTablePlan {
    /// What it lists.
    pub collection: CollectionId,
    /// How it shows a hierarchy, which is also which class it is.
    pub shows: MacosCollectionExtent,
    /// By which columns there is a command to sort, and what becomes of the order if its column is put away. The menu of the header is AppKit's own, by
    /// `tableView(_:userCanChangeVisibilityOf:)`, which refuses the column that has the icon.
    pub sort_offer: PlannedSortOffer,
    /// What a new window takes over from the last change of columns. `None`: nothing is kept.
    ///
    /// AppKit keeps it, under `autosaveName`, with `autosaveTableColumns` on. It keeps the sort descriptors as well
    /// (<https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns>), which nobody wants here: after the
    /// realiser has turned that on it sets `sortDescriptors` from the store, and takes no `sortDescriptorsDidChange` that comes while
    /// it does so for a person's. If these cannot be told apart, it writes [`KeptColumns`](crate::KeptColumns) itself under the same
    /// name (0056 section 4).
    pub column_memory: Option<PlannedColumnMemory>,
    /// Its columns, in order.
    pub columns: Cow<'static, [MacosColumnPlan]>,
    /// What stands in place of the rows if there are none and nothing is searched for.
    pub empty: MacosTableWithoutRowsPlan,
    /// What `doubleAction` invokes, and ⌘↓. Not ⌘O as well, as in Finder: that
    /// belongs to the app's Open… .
    pub activation: ActionId,
    /// The menu of a secondary click. An item that cannot be chosen is left out:
    /// a context menu, unlike the menu bar, holds what applies.
    pub context_menu: Cow<'static, [MacosMenuItemPlan]>,
}

/// What a table without rows says while nothing is searched for: [`ToolbarSearchField`](MacosPartRealisation::ToolbarSearchField) has a page for the
/// rest. Each is a heading by itself, in place of the rows.
///
/// Why there is nothing is the store's to say (`StoreView::empty_list_case`), and so is that nobody knows yet. What is shown in each case is
/// [`MacosWindowPlan::page_without_rows`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosTableWithoutRowsPlan {
    /// For [`DocumentIsEmpty`](EmptyListCase::DocumentIsEmpty).
    pub document_is_empty: PlanTold<PlanLabel>,
    /// For [`FolderIsEmpty`](EmptyListCase::FolderIsEmpty).
    pub folder_is_empty: PlanTold<PlanLabel>,
    /// For [`NotAllWasRead`](EmptyListCase::NotAllWasRead).
    pub not_all_was_read: PlanTold<PlanLabel>,
}

/// How a table shows a collection's hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosCollectionExtent {
    /// There is none: `NSTableView`.
    Flat,
    /// All of it, with disclosure triangles, as Finder's list view:
    /// `NSOutlineView`.
    Outline,
}

/// An `NSTableColumn`. Its value type, alignment and way of sorting are the
/// declared column's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosColumnPlan {
    /// The column, and its `identifier`.
    pub column: ColumnId,
    /// Its header.
    pub title: PlanLabel,
    /// Its width in points until the user changes it.
    pub width: u32,
    /// Whether it also takes what the others leave when the window is resized.
    pub takes_extra_width: bool,
    /// Whether its cells begin with the row's icon.
    pub shows_icon: bool,
    /// Whether it is there until the user says otherwise. One that is not is
    /// offered in the header's menu.
    pub initially_visible: bool,
    /// Why it stands here, like this.
    pub because: Because,
}

/// What stands in for content when there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosPlaceholderPlan {
    /// What puts it there. The first of a window's that holds is shown.
    pub shown_when: PlanPlaceholderCondition,
    /// Its symbol.
    pub symbol: MacosSymbolName,
    /// Its heading.
    pub heading: PlanLabel,
    /// The text under it.
    pub explanation: Option<PlanMessage>,
    /// What its button invokes, and whose title it has.
    pub button: Option<ActionId>,
}

/// What a folder stands for that a search shows only because a find is in it, and how its row says that not all of it is shown (0061 section 7).
/// The two are one thing here, because of a folder that stands for more than is shown nothing else says so.
///
/// How much is shown is `CollectionSnapshot::shown_part_of`, and whoever has no answer from it says nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosPartlyShownPlan {
    /// What somebody gets who selects such a folder.
    pub stands_for: MacosFolderOnTheWay,
    /// The column in whose cell the words stand, where a folder has nothing: that of a size. It is not sorted by them, and gets no wider for them.
    /// `None`: there is none, and the words are only where they are in any case: the `toolTip` and the accessibility description of
    /// the row.
    pub column: Option<ColumnId>,
    /// "{files}" of the files in it are shown and "{total}" are there, at any depth, both written as counts are.
    pub text: PlanMessage,
    /// Why.
    pub because: Because,
}

/// What is acted on when somebody selects a folder that is only on the way to what a search found. The realiser makes the store's
/// `FolderOnTheWay` of it, which this crate does not know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosFolderOnTheWay {
    /// The folder and everything in it, shown or not.
    IsTheWholeFolder,
    /// What is shown in it, and nothing that the search hides.
    IsWhatIsShownOfIt,
}

/// What is shown where the search field finds nothing in the whole of the document: as a [placeholder](MacosPlaceholderPlan) is, in
/// place of the rows. The field keeps the keyboard. It says nothing of what is there without the filter, which may be a lot (0003 amendment 65).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosNothingFoundPlan {
    /// Its symbol.
    pub symbol: MacosSymbolName,
    /// Its heading.
    pub heading: PlanLabel,
    /// The text under it: what to do.
    pub explanation: PlanMessage,
    /// Why like this.
    pub because: Because,
}

/// How a row says that the archive says two things about it (0024 item 3): `CollectionSnapshot::is_in_doubt`.
///
/// An emblem over the lower leading corner of the row's icon, half as high as that and in `systemYellow`, where Finder has the arrow of an alias. Never the
/// colour alone: [`description`](Self::description) is the tool tip of the cell, and is part of its accessibility label.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosRowInDoubtPlan {
    /// The symbol.
    pub symbol: MacosSymbolName,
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
/// The cell with the row's name has the spelled form in its `toolTip`, and [`spoken`](Self::spoken) in its accessibility label, in both after what is
/// said of a row in doubt ([`MacosRowInDoubtPlan`]) and before how much of a folder a search shows ([`MacosPartlyShownPlan`]).
/// If nothing at all can be seen of the name, the parts alone are the row's accessible name, "3 spaces", and `spoken` is left out.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSpelledNamePlan {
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
/// When, is the store's to say, of each document by itself: `StoreView::listing` is `Failed`. AppKit has made the document's window by then.
///
/// - **If nothing was read,** an `NSAlert` of the style `warning` is a sheet on that window. Its message text is [`heading`](Self::heading), its informative text the
///   failure's `what` and, in a paragraph of its own, its `remedy`. Its first button is [`close`](Self::close), which Return and Escape press: it dispatches
///   `Intent::CloseRequested` for the document, and the window goes with the sheet. While the failure says that there is a way past it (`JobFailure::way_past`),
///   there is a second button for [`way_past`](Self::way_past), with that action's title and no key. It leaves the window where it is.
/// - **If some was,** a line above the rows says [`incomplete`](Self::incomplete), without a button. The reason is in the job's row.
///
/// What the app declares as the way out, which opens another document, is no button here: closing is out, and "Open…" is in the File menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosUnreadablePlan {
    /// The alert's message text.
    pub heading: PlanLabel,
    /// The title of the button that closes the document.
    pub close: PlanLabel,
    /// What the second button invokes.
    pub way_past: Option<ActionId>,
    /// `preventsApplicationTerminationWhenModal` of the sheet's window, as [`MacosRefusalsPlan`] has it (0039 item 5).
    pub sheet_prevents_termination: bool,
    /// What the line says.
    pub incomplete: PlanLabel,
}

/// What is said over contents that other programs may show differently (0024 item 3).
///
/// When, and which of the two it says, is the store's to say, of each document by itself:
/// `StoreView::contents_doubt`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosInDoubtPlan {
    /// If the document says two things about what is in it.
    pub described_in_more_than_one_way: PlanMessage,
    /// If it was opened though it had been called damaged.
    pub opened_though_damaged: PlanMessage,
}

impl MacosInDoubtPlan {
    /// What it says for that reason.
    pub fn message(&self, doubt: ContentsDoubt) -> &PlanMessage {
        match doubt {
            ContentsDoubt::DescribedInMoreThanOneWay => &self.described_in_more_than_one_way,
            ContentsDoubt::OpenedThoughDamaged => &self.opened_though_damaged,
        }
    }
}

/// A lasting condition the user should know about.
///
/// It can come after the rows. If the pointer is over the table then, the row under it stays under it: the table is scrolled by as much as it
/// loses at its top (0047 item 1). That holds for every line that comes there by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosNoticePlan {
    /// The declared observable that shows it.
    pub shown_when: ObservableId,
    /// What it says.
    pub message: PlanMessage,
    /// What its button invokes, and whose title it has.
    pub button: Option<ActionId>,
}

// ---- asking -------------------------------------------------------------------

/// How the parameters an action binds `Ask` are gathered (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosGatheringPlan {
    /// The action that asks.
    pub action: ActionId,
    /// The panel or sheet that asks everything at once.
    pub panel: MacosGatheringPanel,
    /// How it relates to the window.
    pub presented: MacosPresentation,
    /// Why like this.
    pub because: Because,
}

/// What gathers input. Apple's panels take a view of ours below the files, so
/// one is always enough.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosGatheringPanel {
    /// An `NSOpenPanel`: for files that exist, or for a folder.
    OpenPanel {
        /// The parameter it answers.
        param: ParamId,
        /// `canChooseDirectories`, and not `canChooseFiles`. Then `canCreateDirectories` is
        /// set too, since what is asked for is a place to put something, and `directoryURL`
        /// is the folder the store proposes.
        chooses_folder: bool,
        /// `allowsMultipleSelection`.
        allows_multiple: bool,
        /// Which files can be chosen.
        allows: MacosAllowedContent,
        /// `message`: the text at the top. For a folder that an action of the app's own asks
        /// for, what that action is called: a sheet shows no title, and the prompt does not say
        /// which files. Nobody has seen it (0042 Deferred 3).
        message: Option<PlanLabel>,
        /// `prompt`: the button's title. A verb.
        prompt: PlanLabel,
        /// The rows of its `accessoryView`.
        accessory_rows: Cow<'static, [MacosFormRow]>,
    },
    /// An `NSSavePanel`: for a file to be.
    SavePanel {
        /// The parameter it answers.
        param: ParamId,
        /// What kind of file it will be, which decides its extension.
        allows: MacosAllowedContent,
        /// `prompt`: the button's title. A verb.
        prompt: PlanLabel,
        /// The rows of its `accessoryView`.
        accessory_rows: Cow<'static, [MacosFormRow]>,
    },
    /// A form of ours.
    Form {
        /// Its heading.
        heading: PlanLabel,
        /// Its rows.
        rows: Cow<'static, [MacosFormRow]>,
        /// The button that goes ahead: a verb, and what Return presses.
        accept_label: PlanLabel,
        /// The button that does nothing, and what Escape presses.
        cancel_label: PlanLabel,
    },
}

/// Which files a panel lets the user choose: `allowedContentTypes`.
///
/// Stated because the definition cannot: a parameter that takes files does not
/// say which ("Open" wants documents, "Add" wants anything). Its content types
/// are the declared kind's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosAllowedContent {
    /// Any file. Always so when choosing a folder.
    Anything,
    /// These kinds of document. Others are shown and dimmed.
    Documents(Cow<'static, [DocumentKindId]>),
}

/// How a panel, form or alert relates to the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosPresentation {
    /// A sheet on the window it is about.
    Sheet,
    /// On its own: about no window, or about the app.
    ApplicationModal,
}

/// One parameter, asked in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosFormRow {
    /// The parameter.
    pub param: ParamId,
    /// Its label. The colon macOS puts after one is not in the text.
    pub label: PlanLabel,
    /// The control.
    pub control: MacosFormControl,
}

/// The controls for entering a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosFormControl {
    /// `NSTextField`: text.
    TextField,
    /// `NSSecureTextField`: a secret.
    SecureTextField,
    /// `NSButton` of type `switch`: yes or no.
    Checkbox,
    /// `NSPopUpButton`: one of a few.
    PopUpButton,
    /// `NSTextField` with an `NSStepper`: a number.
    Stepper,
}

/// What happens when a person invokes a destructive action (0002 D7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosConsequencePlan {
    /// The action.
    pub action: ActionId,
    /// Whether anybody is asked.
    pub before: MacosBeforeConsequence,
    /// Why.
    pub because: Because,
}

/// What precedes a destructive action.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosBeforeConsequence {
    /// This alert.
    Ask(MacosAlertPlan),
    /// Nothing: the realiser answers `Proceed` and shows nothing.
    ProceedWithoutAsking,
}

/// How a declared question is put.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosQuestionPlan {
    /// The question.
    pub question: QuestionId,
    /// The alert that asks it.
    pub alert: MacosAlertPlan,
    /// Why its choices are laid out like this.
    pub because: Because,
}

/// An `NSAlert`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosAlertPlan {
    /// `alertStyle` `critical` instead of `warning`. For losing data without
    /// meaning to; seldom.
    pub critical: bool,
    /// `messageText`.
    pub message_text: PlanLabel,
    /// `informativeText`.
    pub informative_text: Option<PlanMessage>,
    /// Its buttons, in the order they are added. AppKit puts the first at the
    /// trailing end.
    pub buttons: Cow<'static, [MacosAlertButton]>,
    /// How it relates to the window.
    pub presented: MacosPresentation,
}

/// A button of an alert.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosAlertButton {
    /// What pressing it tells the store.
    pub answer: MacosAlertAnswer,
    /// Its title.
    pub label: PlanLabel,
    /// `hasDestructiveAction`. For what people did not deliberately choose
    /// (<https://developer.apple.com/design/human-interface-guidelines/alerts>).
    pub is_destructive: bool,
    /// The key that presses it. Set by the plan and not left to AppKit, which
    /// gives Return to the first button whatever it does.
    pub key: MacosAlertKey,
}

/// The key of an alert's button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosAlertKey {
    /// Return: the default button. Never a destructive one (0001 D3.6).
    Return,
    /// Escape.
    Escape,
    /// None, which has to be said to AppKit: `NSAlert` gives its first button Return by itself, whatever it does, and
    /// one that is titled "Cancel" Escape. So `keyEquivalent` is set to nothing.
    None,
}

/// What a button means to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosAlertAnswer {
    /// `PromptAnswer::Dismissed`.
    Dismiss,
    /// `PromptAnswer::Proceed`, to a consequence or to `PromptQuestion::JobsUnfinished`.
    Proceed,
    /// `PromptAnswer::Chose`, to a declared question.
    Choose(ChoiceId),
    /// An answer to a question of a running job.
    AnswerJob(MacosJobAnswer),
}

// ---- jobs ---------------------------------------------------------------------

/// Where the job of one operation shows (0002 D6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobPlan {
    /// The operation.
    pub operation: OperationId,
    /// What it is called while it runs: "Extracting".
    pub activity: PlanLabel,
    /// The button that goes on although it makes too much, if its job may ask: "Extract Anyway". It takes
    /// the place of `{go_on}` in the question of [`MacosGoAheadPlan`].
    pub go_on: Option<PlanLabel>,
    /// Where it shows while a window of its document is open.
    pub with_window: Cow<'static, [MacosJobSurface]>,
    /// Where it shows when none is, as when Finder started it, or from the turn in which that
    /// window has closed. Other windows of the app do not count: none of them is about it.
    pub without_window: Cow<'static, [MacosJobSurface]>,
    /// Why there.
    pub because: Because,
}

/// The places a Mac app shows a job (`docs/research/macos.md` §1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosJobSurface {
    /// The [row](MacosJobRowPlan) of the job, in a line under the toolbar.
    WindowProgressBar,
    /// A small window of its own that lists the jobs, as Finder's for copying and as
    /// [`MacosProgressWindowPlan`] has it.
    ProgressWindow,
    /// A published `NSProgress` on the file, which Finder draws on its icon.
    FinderFileProgress,
    /// A bar drawn on the Dock tile.
    DockTileProgress,
    /// A user notification when it ends and the app is not in front, as
    /// [`MacosJobNotificationPlan`] has it.
    UserNotification,
}

/// What the places of [`MacosJobSurface`] show of a job, whichever it is.
///
/// The arguments of its labels: `{activity}` is [`MacosJobPlan::activity`], `{worked_on}` the name of
/// what the job works on, `{count}` a number.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobPresentationPlan {
    /// What a job is called, wherever it shows: "{activity} “{worked_on}”". Also the title of a
    /// question of the job that is put without a parent.
    pub one: PlanLabel,
    /// What is said of a job while a question of its is open, set aside or not: `StoreView::is_waiting_for_an_answer`. In its row
    /// that is [`AsksSomething`](JobCircumstance::AsksSomething).
    pub waiting: PlanLabel,
    /// How it is said that one has ended.
    pub ended: MacosJobEndingWords,
    /// A job among others in a list, or by itself under a toolbar.
    pub row: MacosJobRowPlan,
    /// Which things were not done as asked, and why.
    pub report: MacosJobReportPlan,
    /// What is told of the files that an earlier run of the app left behind.
    pub leftover: MacosLeftoverRowPlan,
    /// The window for the jobs that have none.
    pub progress_window: MacosProgressWindowPlan,
    /// The notifications of their ends.
    pub notification: MacosJobNotificationPlan,
    /// Why it is called so.
    pub because: Because,
}

impl MacosJobPresentationPlan {
    /// The words that this plan has for a circumstance, if it has any: what [`MacosJobRowPlan::line`] tells.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub const fn words_for(&self, told: JobCircumstance) -> Option<PlanJobLineWords<'_>> {
        // Whoever adds a circumstance says here what is said of it (0054 section 2).
        Some(match told {
            JobCircumstance::CleaningUp => PlanJobLineWords::One(&self.row.cleaning_up),
            JobCircumstance::ToldToStop => PlanJobLineWords::One(&self.row.cancelling),
            JobCircumstance::AsksSomething => PlanJobLineWords::One(&self.waiting),
            JobCircumstance::Queued => {
                let MacosJobQueuedWords { at_once, same_device, unfinished } = &self.row.queued;
                PlanJobLineWords::ByQueueReason { at_once, same_device, unfinished }
            }
            JobCircumstance::MakesFolders => PlanJobLineWords::ByWhetherTheTotalIsKnown { known: &self.row.making_folders, unknown: &self.row.making_folders_of_an_unknown_total },
            JobCircumstance::HasAmounts => PlanJobLineWords::ByWhetherTheTotalIsKnown { known: &self.row.of_a_known_total, unknown: &self.row.of_an_unknown_total },
            JobCircumstance::Stalled | JobCircumstance::StandsStill => return None,
        })
    }
}

/// How a job has ended: a title that says which job, and more about it if there is more.
///
/// An end *has something to tell* if there is more: the job failed, left behind what it could not remove, or did not do
/// everything as it was asked (`JobAccountCounts::standing`). It is never shown as a plain success (0013 C11).
///
/// Of a job that is done there is a sentence for each `JobAccountClass` of which there was something, in the order in which they
/// are here, for one thing and for `{count}` of them (0033 section 4). Each is whole, so that they can stand one after the other. The realiser
/// matches on the class without a wildcard.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobEndingWords {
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
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobQueuedWords {
    /// `JobsAtOnce`: as many as may be are at work.
    pub at_once: PlanLabel,
    /// `JobsOnDestinationDevice`: another writes to the same disk.
    pub same_device: PlanLabel,
    /// `JobsUnfinished`: too many others stand still. It is the only one that a person can do something about, and
    /// says what.
    pub unfinished: PlanLabel,
}

/// The row of one job: its name, a bar `NSProgressIndicator`, a small line in the secondary label
/// colour under that, and at the trailing end a borderless button that cancels it. Before that one
/// there is a push button with the title [`answer`](Self::answer) while a question of the job is set
/// aside.
///
/// Once it has ended with something to tell, the title of [`MacosJobEndingWords`] stands in place of
/// the name and the rest in the line, and there is no bar. In place of the other buttons there is a push button with the title
/// [`details`](Self::details), if the names are there (`StoreView::job_account`), and at the end a borderless one that puts the row away:
/// `Intent::EndedJobPutAway`. A job that failed or was cancelled has that one too (0033 section 5). One that was cancelled and had finished something
/// has before it a push button with the title [`MacosLeftoverRowPlan::show_in_finder`], which shows `StoreJobState::destination`; without a destination it
/// has none (0070 section 4).
///
/// | `JobEndStanding` | The row | Goes |
/// |---|---|---|
/// | `Plain` | none. A notification, if the app is not in front | by itself |
/// | `AsChosen` | the sentence, and no "Details" | by its button, with its window, or when another job of the document begins |
/// | `NeedsAttention` | the sentences | by its button or with its window, and never because of another job |
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobRowPlan {
    /// Which of the texts below the line has, or [`waiting`](MacosJobPresentationPlan::waiting), of several that are true of the job
    /// ([`MacosJobPresentationPlan::words_for`]).
    pub line: PlanJobLineOrder,
    /// Of [`Queued`](JobCircumstance::Queued). It is there although there is no progress yet, and the bar is empty.
    pub queued: MacosJobQueuedWords,
    /// Of [`HasAmounts`](JobCircumstance::HasAmounts), when it is known how much there is to do: "{done} of {total}", both amounts
    /// of bytes as `NSByteCountFormatter` writes them.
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
    /// The button's symbol.
    pub cancel_symbol: MacosSymbolName,
    /// Its tool tip and accessibility label.
    pub cancel: PlanLabel,
    /// The title of the button that is there while `StoreView::has_questions_set_aside`. It
    /// dispatches `Intent::JobQuestionsBroughtBack`, and each such question is put again.
    pub answer: PlanLabel,
    /// The title of the button that brings up [`MacosJobReportPlan`].
    pub details: PlanLabel,
    /// The symbol of the button that puts the row of a job away that has ended.
    pub close_symbol: MacosSymbolName,
    /// Its tool tip and accessibility label.
    pub close: PlanLabel,
    /// Why such a row.
    pub because: Because,
}

/// The report of a job that did not do everything as asked: a sheet with an `NSTableView` that can only be read, on the window that has the job's
/// row, which may be the [`ProgressWindow`](MacosJobSurface::ProgressWindow) (0033 section 5). It is made of `StoreView::job_account`, and
/// never comes by itself.
///
/// Above the table stands [`heading`](Self::heading), and under it at the trailing end the button [`close`](Self::close), which Return and Escape both press. The table has a
/// section for each `JobAccountClass`, in their order, whose group row is the class' sentence of [`MacosJobEndingWords`]; of `KeptAsChosen` that row
/// alone. A row is what the archive calls the thing, and under it, in the secondary label colour, why it is not there and what can be done (the failure's
/// `what` and `remedy`) or [`now_called`](Self::now_called). ⌘C copies the text of the selected rows. All of it goes through `legible_text`. The sheet can be resized, and
/// does not hold up a Quit (`preventsApplicationTerminationWhenModal` is `false`; 0039 item 5).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobReportPlan {
    /// What stands above the list: `{worked_on}` is what the job worked on, since a sheet has no title and the window may have rows of several jobs.
    pub heading: PlanLabel,
    /// The width of its content at first, in points.
    pub width: u32,
    /// Its height.
    pub height: u32,
    /// Where a thing is that has another name: `{name}` is its place, from the destination on.
    pub now_called: PlanMessage,
    /// The last line of a section of which one thing is not named.
    pub not_named_one: PlanMessage,
    /// The same of `{count}`.
    pub not_named_many: PlanMessage,
    /// The one button.
    pub close: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// A row for each `StoreLeftover`: what an earlier run of the app made and could not remove (0033 section 6). It is under the toolbar of the first
/// document's window there is, or in the [`ProgressWindow`](MacosJobSurface::ProgressWindow) if that is open. It never opens a window, is never an alert, and
/// does not keep the app.
///
/// It is as the row of a job that has ended, with [`heading`](Self::heading) in place of the name. In its line are the places, one to a line, and then the
/// message. Its close button has the symbol and the words of [`MacosJobRowPlan`], and dispatches `Intent::LeftoverPutAway`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosLeftoverRowPlan {
    /// What it is about.
    pub heading: PlanLabel,
    /// `WillTryAgain`.
    pub will_try_again: PlanMessage,
    /// `FolderNotThere`: the folders that they are in were not there when the app looked.
    pub folder_not_there: PlanMessage,
    /// `GivenUp`.
    pub given_up: PlanMessage,
    /// The button that shows the first of the places in its folder in Finder: `activateFileViewerSelectingURLs:`. If there is no
    /// `StoreLeftover::folder_to_show`, there is no button.
    pub show_in_finder: PlanLabel,
    /// Why so.
    pub because: Because,
}

/// The window for jobs without one: an `NSWindow` with the rows and no toolbar, as high as its
/// content and not resizable. One for all of them.
///
/// It is put in front in the turn in which there is something for it to show, and does not become
/// key or activate the app. It has no close button (`styleMask` without `closable`), since what
/// closing it would do is unclear; a close request that comes all the same stops nothing and leaves it
/// there (0027 item 4.4). It goes when the last of its jobs has ended or has a window again. But if
/// the end of one has something to tell, it stays with that row, and once no job runs it is
/// `closable`: closing it stops nothing any more.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosProgressWindowPlan {
    /// Its title.
    pub title: PlanLabel,
    /// Its width, in points.
    pub width: u32,
    /// Why there is one.
    pub because: Because,
}

/// What `UNUserNotificationCenter` is given when a job has ended and the app is not active: the
/// title of [`MacosJobEndingWords`] and the rest as its body.
///
/// Each has an identifier of its own, so that a success does not take the place of a failure. There is
/// none while a job runs, which its window says. Clicking one activates the app, which macOS does by
/// itself. Permission is asked for when there is first one to send, and if it is refused nothing is
/// lost: an end with something to tell is in the window too.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobNotificationPlan {
    /// Why then, and only then.
    pub because: Because,
}

/// How the questions of a running job are put: a field for each kind there is, so that none can
/// be left out (0018 item 4).
///
/// Each is an `NSAlert`, as a sheet on a window of the job's document while there is one. Otherwise it
/// is a window of its own, as [`without_window`](Self::without_window) has it. If its window closes, it is
/// not answered but put again without one (0027 items 2, 4). If the store withdraws the question, it
/// is taken down and answers nothing. What Escape does is [`MacosJobQuestionLeft`]'s to say, and is
/// the same whatever is checked (0028).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobQuestionsPlan {
    /// `JobPromptQuestion::Conflict`.
    pub name_taken: MacosNameTakenPlan,
    /// The same question where what is there is a folder, which nothing replaces.
    pub name_taken_by_a_folder: MacosNameTakenByAFolderPlan,
    /// `JobPromptQuestion::Password`.
    pub password: MacosJobPasswordPlan,
    /// `JobPromptQuestion::EntryFailed`.
    pub entry_failed: MacosEntryFailedPlan,
    /// `JobPromptQuestion::GoAhead`.
    pub go_ahead: MacosGoAheadPlan,
    /// How each of them is put when no window has the job's document. Then the alert's
    /// [`presented`](MacosAlertPlan::presented) does not apply; its texts, buttons, keys and accessory view do. Its title is
    /// [`MacosJobPresentationPlan::one`], for the alerts do not name the archive. It is `closable` exactly if Escape sets the question aside, and closing
    /// it does the same. The rest of its form is in 0039 items 1 to 4.
    pub without_window: MacosOwnWindowPlan,
}

/// What Escape does to a job's question, and ⌘. with it. An alert that the program takes down says
/// nothing to the store (0028 items 1, 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosJobQuestionLeft {
    /// The button that has the key: [`MacosAlertKey::Escape`].
    PressesItsButton,
    /// `Intent::JobQuestionSetAside`: the question stays open, and the job goes on. No button has
    /// the key, so the realiser catches it and ends the sheet itself. That is unproved (0028
    /// Deferred 1). **If it cannot be done well, Escape does nothing here. It never presses
    /// "Skip".**
    SetsAside,
}

/// Something already has the name of an entry.
///
/// If the question has `refused`, which only an override that offers a name can bring about, its
/// `what` and `remedy` are the informative text.
///
/// The alert's accessory view is an `NSGridView` with a column for each of the two files, the one that is
/// there first, and under it a checkbox. A column has a line for each fact that is known.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosNameTakenPlan {
    /// The alert. `{name}` in its message text is the name that is taken, and `{destination}` that of the folder that the job writes to.
    pub alert: MacosAlertPlan,
    /// Above the informative text, in a paragraph of its own: the job's `{activity}` and the `{worked_on}`.
    pub about: PlanLabel,
    /// What Escape does.
    pub left: MacosJobQuestionLeft,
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

/// What has the name is a folder, `JobFileKind::Folder`. The alert is that of [`MacosNameTakenPlan`], with all that is beside its text and
/// all that holds for it, but for what is here. The folder is not replaced whatever is answered (0008 amendment 60), so no button says so.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosNameTakenByAFolderPlan {
    /// The alert, with the arguments of the other.
    pub alert: MacosAlertPlan,
    /// Why like this.
    pub because: Because,
}

/// An entry, or the archive as a whole, is locked.
///
/// The alert's accessory view is an `NSSecureTextField`, which is its window's initial first responder.
/// The answer is `JobPromptScope::AllOfThisKind`: whether a password opens an entry is found by
/// trying it, so there is nothing to ask about its reach.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosJobPasswordPlan {
    /// The alert, whose message text names the `{locked}` entry, or else the archive. Its button
    /// [`Unlock`](MacosJobAnswer::Unlock) is disabled while the field is empty.
    pub alert: MacosAlertPlan,
    /// What Escape does.
    pub left: MacosJobQuestionLeft,
    /// The informative text from the second attempt on; before that there is none.
    pub after_a_wrong_one: PlanMessage,
    /// The field's placeholder and accessibility label.
    pub field: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// One entry could not be done, and the others can.
///
/// The alert's accessory view is a checkbox.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosEntryFailedPlan {
    /// The alert. `{item}` in its message text is the entry. It has no informative text of its
    /// own: that is the failure's `what` and, in a paragraph of its own, its `remedy`.
    pub alert: MacosAlertPlan,
    /// What Escape does.
    pub left: MacosJobQuestionLeft,
    /// The checkbox, off at first: with it the answer is `JobPromptScope::AllOfThisKind`. It
    /// says nothing about [`StopJob`](MacosJobAnswer::StopJob).
    pub for_all: PlanLabel,
    /// Why like this.
    pub because: Because,
}

/// A job would make so much that somebody should agree to it first (0036 section 4). One alert
/// with four texts, two for each doubt; nothing is above its buttons but these.
///
/// | `JobDoubt` | Its words | Arguments |
/// |---|---|---|
/// | `ManyUnlistedFolders`, all of them counted | those of [`alert`](Self::alert) | `{worked_on}`, `{item_count}`, `{folders}` |
/// | the same of an archive that is counted as it is read | [`so_far`](Self::so_far) | the same |
/// | `NotEnoughRoom` for its bytes | [`lacks_bytes`](Self::lacks_bytes) | `{destination}`, `{needed}`, `{free}` |
/// | `NotEnoughRoom` for its files, links and folders | [`lacks_files`](Self::lacks_files) | the same |
///
/// Where the number that a text counts by is 1 it has another informative text: [`informative_text_of_one`](Self::informative_text_of_one), and that of
/// [`MacosGoAheadWords`]. That number is `{item_count}` where folders are asked about, and `{needed}` of files.
///
/// Which of the last two it is, and the two numbers, `JobRoomLacking::of` says. `{destination}` is the
/// name of the folder that the job writes to. What is asked about is what the job extracts, which may be a
/// part of the archive: so no text says that the archive *is* so much.
///
/// The texts are true of every operation and name none (0051). What "this" is stands above whichever is said, as a paragraph of
/// its own: [`about`](Self::about), then an empty line, in `informativeText`. The answer [`GoAhead`](MacosJobAnswer::GoAhead) is
/// called `{go_on}`, and in its place goes, whole, [`MacosJobPlan::go_on`] of the job's operation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosGoAheadPlan {
    /// The alert.
    pub alert: MacosAlertPlan,
    /// "{activity} “{worked_on}”", as the job is called in its row: a paragraph above whichever text is said, always.
    pub about: PlanLabel,
    /// In place of its informative text, if it is one item that would make so many.
    pub informative_text_of_one: PlanMessage,
    /// What Escape does.
    pub left: MacosJobQuestionLeft,
    /// If there is no end of them in sight.
    pub so_far: MacosGoAheadWords,
    /// If the disk has too few bytes free. Both are sizes.
    pub lacks_bytes: MacosGoAheadWords,
    /// If it can take too few more files. Both are numbers.
    pub lacks_files: MacosGoAheadWords,
    /// Why it asks at all, and so.
    pub because: Because,
}

/// What the alert of a [`MacosGoAheadPlan`] says in place of its own words.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosGoAheadWords {
    /// In place of its message text.
    pub message_text: PlanLabel,
    /// In place of its informative text.
    pub informative_text: PlanMessage,
    /// In place of that, if the text counts by 1. `None` for sizes, which count nothing.
    pub informative_text_of_one: Option<PlanMessage>,
}

/// What a button of a job's question tells the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosJobAnswer {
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

/// `PromptQuestion::JobsUnfinished`, which `Intent::QuitRequested` raises while a job runs that
/// would outlive the windows: the question before the app ends with work undone.
///
/// Only somebody who is there is asked. A quit that nobody attends is refused by the store, in its own
/// words, and nothing of this is shown (0027 item 5.6). If the jobs end while it is open, the store
/// withdraws it and the app quits. AppKit runs the loop in the modal-panel mode meanwhile, and the
/// store's waker has to run in that mode too.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosQuitQuestionPlan {
    /// The alert: `Proceed` stops the jobs and quits, `Dismiss` stays. In its message text
    /// `{app}` is what the app is called.
    pub alert: MacosAlertPlan,
    /// If it is one job: "{activity} “{worked_on}”", a paragraph above the informative text, with an empty line between them
    /// (0051 section 4). `{activity}` is the job's [`activity`](MacosJobPlan::activity) as it is, and `{worked_on}` the
    /// name of what the job works on.
    pub about: PlanLabel,
    /// The message text in place of that if there are several: `{app}` and `{count}`, without [`about`](Self::about).
    pub of_several: PlanLabel,
    /// Why it asks so.
    pub because: Because,
}

/// How somebody is told that what they have just asked for was not done, and why: one alert for each
/// `StoreRefusalReport` of a turn, however much is in it (0030 item 4).
///
/// It is an `NSAlert` of the style `warning`, as a sheet on the window of the report's `beside`. If that is `None`, or has
/// no window any more, it is a window of its own, as [`without_window`](Self::without_window) has it, and never a sheet on
/// another window of ours. Neither blocks, and each report has its own. An app that was told to quit does not wait for it.
///
/// It tells and does not ask: its button tells the store nothing, and Return and Escape both press it. A button has one key
/// equivalent, so the realiser has to see to the second. The heading is the message text, and the refusal's own message, or a
/// line for each, the informative text. All that comes from outside goes through `legible_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosRefusalsPlan {
    /// The heading if one thing with an `about` was refused, to an operation that has an `activity`: the words of
    /// [`MacosJobEndingWords::failed`], since one cause should not have two names. `{activity}` is that of the operation's
    /// [`MacosJobPlan`], and `{worked_on}` the name of what it was to be done to.
    pub one: PlanLabel,
    /// If there are several, or what it was to be done to has no name to show, and all are of one operation with an
    /// `activity`: `{activity}`.
    pub same_operation: PlanLabel,
    /// If all that is reported is about settings, and at least one of them is in force and could not be saved
    /// (`SettingRefusalReason::NotKept`): that something was not done would be false. It goes by the *reason*, and not by there
    /// being no operation (0047 item 3).
    pub settings_not_saved: PlanLabel,
    /// Otherwise. It says no more than that something was not done.
    pub other: PlanLabel,
    /// If there are several, the line for each: the `{name}` and the `{message}`. Without a name, the message alone. Of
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
    /// `preventsApplicationTerminationWhenModal` of the sheet's window. AppKit has it `true`, and then ends a Quit without
    /// asking the application's delegate, while the sheet is up (0039 item 5).
    pub sheet_prevents_termination: bool,
    /// Its form when there is no window for a sheet: with the same heading, text and button. Its title is the app's name,
    /// since the heading names the job. It has a close button, which does the same as its one button.
    pub without_window: MacosOwnWindowPlan,
    /// Why so, and why there.
    pub because: Because,
}

/// A window of ours with AppKit's own controls, for what has no window to be a sheet on (0039). It blocks nothing: it is
/// titled, runs no modal loop and has no parent.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosOwnWindowPlan {
    /// Of its content, in points.
    pub width: u32,
    /// Whether it has the keyboard at first.
    pub arrives: MacosOwnWindowArrival,
    /// Within this time after an answer, the next question of the same job takes the place of the answered one, and is key if
    /// that was. 0 for what is followed by nothing.
    pub succession_ms: u32,
    /// Why a window, and why so.
    pub because: Because,
}

/// How such a window comes to the front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosOwnWindowArrival {
    /// `orderFrontRegardless`, and the Dock icon asks once. Not key by itself.
    InFrontWithoutTheKeyboard,
    /// `makeKeyAndOrderFront`, and the app is asked to activate: it answers a gesture just made.
    WithTheKeyboard,
}

// ---- settings -----------------------------------------------------------------

/// The Settings window (0045 section 7): an `NSWindow` with an `NSToolbar` of panes. It is one for the app, belongs to no document and is not
/// restored at login. ⌘W closes it.
///
/// - `toolbarStyle` is `preference`, and the toolbar cannot be customised, hidden or without a selected item. Each pane is a button with its symbol and title.
///   **With one pane only there is no toolbar.**
/// - The title is the pane's, or [`title_of_one_pane`](Self::title_of_one_pane) where there is one.
/// - It is as high as the pane, and not resizable. Its minimise and zoom buttons are dimmed (`isEnabled`): `styleMask` has neither.
/// - It opens on the pane that was last looked at, by the pane's id in `NSUserDefaults`, and in the middle of the screen the first time.
///
/// Each control dispatches a `SettingsChangeRequested` with one change as soon as somebody has changed it, by
/// `SettingChanger::SettingsPage`, and follows `StoreTurn::settings_changed`. It is bound to nothing: no Cocoa bindings (0045 section 5). What was
/// stored is read again when the window opens.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSettingsPlan {
    /// When a change is asked for.
    pub taken: MacosSettingsTaken,
    /// The window's title where there is one pane.
    pub title_of_one_pane: PlanLabel,
    /// The width of its content, in points, whichever pane it shows.
    pub width: u32,
    /// Its panes, in order.
    pub panes: Cow<'static, [MacosSettingsPanePlan]>,
    /// The line under a control whose setting an administrator has set (`objectIsForced(forKey:)`), in place of its explanation. The control is disabled.
    pub locked: PlanMessage,
    /// The line at the top of a pane while nothing can be stored (`SettingChangeable::NoStorage`), above controls that are all disabled. The
    /// store has the reason, which is for the log. No single control says it, and no administrator is blamed.
    pub no_storage: PlanMessage,
    /// Why so.
    pub because: Because,
}

/// When a change on a pane is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosSettingsTaken {
    /// With each change: the window has no "Apply" and no "Cancel".
    AtOnce,
}

/// One pane.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSettingsPanePlan {
    /// Which page it shows. Its wire id is the toolbar item's identifier.
    pub page: SettingsPageId,
    /// The title of its button, and the window's while it shows.
    pub title: PlanLabel,
    /// The symbol of its button.
    pub symbol: MacosSymbolName,
    /// Its groups, in order, with more space between them than within one and no line or box.
    pub groups: Cow<'static, [MacosSettingsGroupPlan]>,
}

/// Settings that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSettingsGroupPlan {
    /// Its title, if it has one: a line in the emphasised system font above its rows.
    pub title: Option<PlanLabel>,
    /// Its rows, in order.
    pub rows: Cow<'static, [MacosSettingRowPlan]>,
}

/// One setting: a row of an `NSGridView` with two columns. In the first, aligned to its trailing edge, is the label with a colon, and in the second the control. A
/// checkbox has its label as its title, and its first column is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSettingRowPlan {
    /// The setting.
    pub setting: SettingId,
    /// The control.
    pub control: MacosSettingControl,
    /// Its label. The colon macOS puts after one is not in the text.
    pub label: PlanLabel,
    /// A line in the small system font and the secondary label colour under the control, if there is more to say.
    pub explanation: Option<PlanMessage>,
    /// Why this control.
    pub because: Because,
}

/// AppKit's controls for something that is set, and not asked: what is set can be put back, so a control says what it
/// is now.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosSettingControl {
    /// `NSButton` of type `switch`, a checkbox: yes or no.
    Checkbox,
    /// `NSButton`s of type `radio`, one under the other: one of these, in order.
    RadioButtons {
        /// They.
        choices: Cow<'static, [MacosSettingChoicePlan]>,
    },
    /// `NSPopUpButton`: the same, where they are many.
    PopUpButton {
        /// They.
        choices: Cow<'static, [MacosSettingChoicePlan]>,
    },
    /// `NSTextField` with an `NSStepper`: a number, by the bounds that the setting declares. What is typed is taken when somebody presses Return or
    /// leaves the field.
    Stepper,
    /// `NSTextField`: text, which is taken when somebody presses Return or leaves the field.
    TextField,
    /// The folder's icon and name, and beside them a push button that opens an `NSOpenPanel` for another as a sheet.
    Folder {
        /// The button's title.
        choose: PlanLabel,
        /// What stands there while no folder is chosen.
        none: PlanLabel,
    },
}

/// One of the choices of a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosSettingChoicePlan {
    /// The choice.
    pub choice: ChoiceId,
    /// What it says.
    pub label: PlanLabel,
}

// ---- automation and the bundle ------------------------------------------------

/// What scripts, Shortcuts and Siri call things.
///
/// Names and codes are *stated* in the definition and carried here, never
/// invented by a rule (0001 D3.2). What is decided here is macOS's shape for
/// them: suites, classes, access, Swift type names.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosAutomationPlan {
    /// The scripting dictionary: what the sdef is written from.
    pub dictionary: MacosScriptingDictionary,
    /// What the generated App Intents declarations are written from. What is
    /// reviewed is this and not the Swift, which is never checked in (0001 D6.1).
    pub app_intents: Cow<'static, [MacosAppIntentPlan]>,
}

/// The app's suite of an `.sdef` (0006 D5). The Standard Suite is in every sdef
/// and is the emitter's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosScriptingDictionary {
    /// The suite's name: "Herbarium Suite".
    pub suite_name: Cow<'static, str>,
    /// The suite's code.
    pub suite_code: FourCharCode,
    /// Its commands: one per scripted operation.
    pub commands: Cow<'static, [MacosScriptCommandPlan]>,
    /// Its classes.
    pub classes: Cow<'static, [MacosScriptClassPlan]>,
    /// Why the suite is like this.
    pub because: Because,
}

/// An sdef `<command>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosScriptCommandPlan {
    /// The operation it performs. Its parameters are the operation's.
    pub operation: OperationId,
    /// Its name in a script: "add specimens".
    pub name: Cow<'static, str>,
    /// Its eight-character code.
    pub code: AppleEventCode,
    /// Why it is named so.
    pub because: Because,
}

/// An sdef `<class>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosScriptClassPlan {
    /// What it stands for.
    pub represents: AutomationSubject,
    /// Its name in a script.
    pub name: Cow<'static, str>,
    /// Its code.
    pub code: FourCharCode,
    /// The Objective-C class that answers for it, one of
    /// [`MacosPlan::runtime_classes`]. `None` for the application, which AppKit's
    /// own class answers for with the app delegate's help (0006 D5.2).
    pub cocoa_class: Option<Cow<'static, str>>,
    /// Its properties.
    pub properties: Cow<'static, [MacosScriptPropertyPlan]>,
    /// What it contains.
    pub elements: Cow<'static, [AutomationSubject]>,
    /// Why it is shaped so.
    pub because: Because,
}

/// An sdef `<property>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosScriptPropertyPlan {
    /// Its name in a script.
    pub name: Cow<'static, str>,
    /// Its code.
    pub code: FourCharCode,
    /// What it reads. Its type is that thing's.
    pub reads: AutomationPropertySource,
    /// `access="rw"` instead of `"r"`: only what reads a setting (0015 D3.3).
    pub writable: bool,
}

/// One generated `AppIntent` (0006 D6): one per operation marked for Shortcuts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosAppIntentPlan {
    /// The operation it performs. Its wire id is the string the Swift passes.
    pub operation: OperationId,
    /// The Swift struct's name. Shortcuts keeps it in people's shortcuts, so it
    /// must not change.
    pub type_name: Cow<'static, str>,
    /// `title`: what Shortcuts calls it.
    pub title: PlanLabel,
    /// Why it is offered, and named so.
    pub because: Because,
}

/// An entry of `CFBundleDocumentTypes` (0006 D4).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosDocumentTypePlan {
    /// The kind of document.
    pub kind: DocumentKindId,
    /// `LSItemContentTypes`: the content type, as the definition declares it.
    pub uniform_type_identifier: Cow<'static, str>,
    /// `CFBundleTypeRole`.
    pub role: MacosDocumentTypeRole,
    /// `NSDocumentClass`, one of [`MacosPlan::runtime_classes`].
    pub document_class: Cow<'static, str>,
    /// Why this role.
    pub because: Because,
}

/// `CFBundleTypeRole`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosDocumentTypeRole {
    /// The app can change such a file.
    Editor,
    /// It can only read one.
    Viewer,
}

/// An Objective-C class that something outside our code finds by name (0006 D4,
/// "Class names and registration").
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub struct MacosRuntimeClassPlan {
    /// Its name in the Objective-C runtime: `DiogenesMacosDocument`.
    pub name: Cow<'static, str>,
    /// Who looks it up, for the message when it is missing.
    pub looked_up_by: MacosClassLookup,
}

/// Who finds a class by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan::macos))]
pub enum MacosClassLookup {
    /// `Info.plist`.
    InfoPlist,
    /// The `.sdef`.
    ScriptingDefinition,
    /// Nobody by name; it is pinned because it shows in saved state and crash
    /// reports.
    Nobody,
}
