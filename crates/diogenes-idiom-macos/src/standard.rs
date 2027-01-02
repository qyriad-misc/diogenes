//! macOS as it is: every row of [`MacosIdiomRules::STANDARD`].
//!
//! Apple's Human Interface Guidelines and the AppKit reference were read on
//! 2026-12-25, as developer.apple.com serves them (the pages cited here had changes
//! dated up to June 2026). What was read, and what the guidelines are silent about,
//! is in `docs/research/macos-idiom-rules.md`. **Nobody has seen any of this on a
//! Mac**, but for what cites `docs/research/macos-spikes.md`.

use std::borrow::Cow;

use diogenes_plan::macos::{
    MacosAlertAnswer, MacosAlertButton, MacosAlertKey, MacosAlertPlan, MacosCatalogItem, MacosClassLookup, MacosDocumentTypeRole, MacosEntryFailedPlan, MacosFolderOnTheWay, MacosGoAheadPlan, MacosGoAheadWords, MacosFormControl,
    MacosHousing, MacosJobAnswer, MacosJobEndingWords, MacosJobNotificationPlan, MacosJobPasswordPlan, MacosJobQuestionLeft, MacosJobQueuedWords, MacosJobReportPlan, MacosJobRowPlan, MacosJobSurface, MacosKeyEquivalent, MacosLeftoverRowPlan,
    MacosMenuItemMaker, MacosMenuRole, MacosNameTakenByAFolderPlan, MacosNameTakenPlan, MacosNothingFoundPlan, MacosPresentation, MacosProgressWindowPlan, MacosQuitQuestionPlan, MacosOwnWindowArrival, MacosOwnWindowPlan, MacosRefusalsPlan, MacosRowInDoubtPlan, MacosSpelledNamePlan, MacosSettingsTaken, MacosSymbolName, MacosToolbarStyle,
    MacosVisibilityPriority, MacosWindowTabbing,
};
use diogenes_plan::{PlanCasing, PlanJobLineAnswer, PlanJobLineOrder, PlanLabel, PlanMessage, PlanMessageText, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{CellValueType, DocumentWindowSharing, JobCircumstance, ParamConstant};

use crate::rules::*;

const MENU_BAR: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar";
const APP_MENU: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#App-menu";
const FILE_MENU: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#File-menu";
const EDIT_MENU: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#Edit-menu";
const VIEW_MENU: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#View-menu";
const OWN_MENUS: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#App-specific-menus";
const WINDOW_MENU: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#Window-menu";
const HELP_MENU: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#Help-menu";
const MENUS: &str = "https://developer.apple.com/design/human-interface-guidelines/menus";
const CONTEXT_MENUS: &str = "https://developer.apple.com/design/human-interface-guidelines/context-menus";
const TOOLBARS: &str = "https://developer.apple.com/design/human-interface-guidelines/toolbars";
const KEYBOARDS: &str = "https://developer.apple.com/design/human-interface-guidelines/keyboards#Standard-keyboard-shortcuts";
const ALERTS: &str = "https://developer.apple.com/design/human-interface-guidelines/alerts";
const LISTS: &str = "https://developer.apple.com/design/human-interface-guidelines/lists-and-tables";
const FINDER_KEYS: &str = "https://support.apple.com/en-us/102650";
const CHECKLIST: &str = "docs/research/macos.md §1.3";
const SPIKES: &str = "docs/research/macos-spikes.md \"Facts to build on\"";
const SCRIPTING: &str = "docs/decisions/0006-macos-frontend.md D5";

const TABBING: MacosRule = MacosRule::new(
    "macos.window.tabbing-is-the-users",
    "Every document has a window of its own, and whether AppKit joins windows into tabs is the user's setting, unless the documents are to be \
     kept apart.",
    "https://developer.apple.com/documentation/appkit/nswindow/tabbingmode-swift.property",
);

impl MacosIdiomRules {
    /// macOS as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        named_action: MacosRule::new(
            "macos.action.named",
            "An action the app names itself has the app's words, the symbol of its intent, and the shortcut its author wished for if that is free.",
            MENUS,
        ),
        symbols: Cow::Borrowed(SYMBOLS),
        taken_shortcuts: MacosTakenShortcutsRule {
            taken: Cow::Borrowed(TAKEN),
            // "In general, don't repurpose standard keyboard shortcuts for custom
            // actions." Nor is another made of it: "Avoid creating a new shortcut by adding a
            // modifier to an existing shortcut for an unrelated command." Whoever misses one
            // adds it in System Settings, by the command's title
            // (<https://support.apple.com/guide/mac-help/create-keyboard-shortcuts-for-apps-mchlp2271/mac>).
            rule: MacosRule::new(
                "macos.action.shortcut-is-taken",
                "A shortcut that means something else in every Mac app is not given to an action of the app's own, which then has none.",
                KEYBOARDS,
            ),
        },
        wording: MacosWordingRules {
            // "Use title-style capitalization", of menus; the same of buttons
            // (`buttons`) and of column headings (`lists-and-tables`).
            titles: (PlanCasing::Title, MacosRule::new(
                "macos.wording.title-style",
                "Commands, headings and buttons Are Written Like This.",
                MENUS,
            )),
            // "If the title is a complete sentence, use sentence-style
            // capitalization and appropriate ending punctuation."
            questions: (PlanCasing::Sentence, MacosRule::new(
                "macos.wording.alert-title-is-a-sentence",
                "A question in an alert is written like a sentence.",
                ALERTS,
            )),
            // "Append an ellipsis to a menu item's label when the action requires
            // more information before it can complete."
            ellipsis: MacosRule::new(
                "macos.wording.ellipsis-if-it-asks",
                "A command ends in \"…\" if it needs an answer or a confirmation before it does anything.",
                MENUS,
            ),
            no_access_keys: MacosRule::new(
                "macos.wording.no-access-keys",
                "Nothing has an underlined letter, because the Mac has no access keys.",
                "docs/research/abstract-ui-prior-art.md §5.3, \"Mnemonics / access keys\"",
            ),
        },

        menus: Cow::Borrowed(MENU_RULES),
        catalog: Cow::Borrowed(CATALOG),
        groups: Cow::Borrowed(GROUPS),
        // File > Open "can open the selected item", as in Finder; and two menus of
        // one title would be worse than one with both things in it.
        menu_title_is_taken: MacosRule::new(
            "macos.menu.own-title-is-taken",
            "A group whose menu would be called like a standard one joins that menu.",
            FILE_MENU,
        ),
        // "Support the default system-defined menus and their ordering."
        menu_bar: MacosRule::new(
            "macos.menu.standard-menus-in-order",
            "The menu bar has Apple's standard menus in Apple's order, with the app's own before Window.",
            MENU_BAR,
        ),
        // "To help people visually distinguish such groups, use a separator."
        menu_separators: MacosRule::new(
            "macos.menu.separate-groups",
            "Groups of menu items have a line between them.",
            MENUS,
        ),

        toolbar: Cow::Borrowed(TOOLBAR),
        // It "manages the controls and views that apply to the main window's content
        // area". Opening another document does not.
        toolbar_is_about_content: MacosRule::new(
            "macos.toolbar.about-the-window",
            "What concerns the whole app, such as opening another document, is not in a window's toolbar.",
            "https://developer.apple.com/documentation/appkit/nstoolbar",
        ),
        // "Prefer simple, recognizable symbols for items instead of text."
        toolbar_symbols: MacosRule::new(
            "macos.toolbar.needs-a-symbol",
            "Only what has a symbol is in the toolbar.",
            TOOLBARS,
        ),
        // "Don't make people guess or experiment to figure out what a toolbar item does."
        // The toolbar shows symbols without words (AppKit's default, from memory). A pull-down
        // button would hold them, but "if you need to list only one or two items, consider using
        // alternative components" (`pull-down-buttons`). In the customisation sheet each has its
        // label.
        toolbar_twins: MacosRule::new(
            "macos.toolbar.one-symbol-once",
            "What has the same symbol as something that matters more is not in the toolbar until the user puts it there.",
            TOOLBARS,
        ),
        // "Put a search field at the trailing side of the toolbar for many common
        // uses."
        toolbar_search: MacosRule::new(
            "macos.toolbar.search-at-trailing-edge",
            "The search field is at the trailing end of the toolbar.",
            "https://developer.apple.com/design/human-interface-guidelines/search-fields",
        ),
        // "The trailing edge contains important items that need to remain available, buttons that open nearby
        // inspectors, an optional search field". That it is the last, above what it opens, is our own choice.
        toolbar_inspector: MacosRule::new(
            "macos.toolbar.shows-the-inspector",
            "Where a window has an inspector, AppKit's own button for it ends the toolbar.",
            "https://developer.apple.com/design/human-interface-guidelines/toolbars; the button: \
             https://developer.apple.com/documentation/appkit/nstoolbaritem/identifier/toggleinspector",
        ),
        toolbar_shape: MacosToolbarRule {
            style: MacosToolbarStyle::Unified,
            user_can_customize: true,
            rule: MacosRule::new(
                "macos.toolbar.unified-and-the-users",
                "The toolbar is one with the title bar, and the user can change what is in it.",
                CHECKLIST,
            ),
        },

        context_menu: MacosRule::new(
            "macos.context.menu",
            "What can be done to the selected items is in a context menu.",
            CONTEXT_MENUS,
        ),
        // "Place the most frequently used menu items where people are likely to
        // encounter them first."
        context_activation_first: MacosRule::new(
            "macos.context.opening-first",
            "What a double click does heads the context menu, by itself.",
            CONTEXT_MENUS,
        ),
        context_by_relevance: MacosRule::new(
            "macos.context.by-relevance",
            "The rest of a context menu is in the order in which the app says things matter.",
            CONTEXT_MENUS,
        ),
        context_destructive_last: MacosRule::new(
            "macos.context.destroying-last",
            "What destroys something comes last in a context menu, by itself.",
            "no source found; the guidelines ask for it on iOS only, and Finder has Move to Trash in the middle. Our own choice, for all four platforms",
        ),

        browser_window: MacosWindowRule {
            width: 860,
            height: 540,
            rule: MacosRule::new(
                "macos.window.document",
                "A main window is a document's window, with its title, its icon and its changes looked after by AppKit.",
                "docs/decisions/0006-macos-frontend.md D2.1. The size is our own choice",
            ),
        },
        fact_sheet_window: MacosWindowRule {
            width: 320,
            height: 420,
            rule: MacosRule::new(
                "macos.window.fact-sheet",
                "Facts about one thing are in a small window of their own.",
                "no source found; follows Finder's Get Info, a small window about something and not a dialog on it. The size is our own choice",
            ),
        },
        // Finder's is "letters.zip Info", as remembered. "Get Info" is what one does, and several of these windows can be open at once.
        info_window_title: ("{document} Info", MacosRule::new(
            "macos.window.info-says-of-what",
            "The window that Get Info brings up is called after the document it is about.",
            "no source found; Apple calls such a window an Info window, \"which always maintains the same contents, even when the selected item \
             changes\" (https://developer.apple.com/design/human-interface-guidelines/panels), and does not say how it is titled",
        )),
        housing: Cow::Borrowed(&[
            MacosHousingRule {
                sharing: DocumentWindowSharing::MayShare,
                housing: MacosHousing::OneDocument { tabbing: MacosWindowTabbing::Automatic },
                rule: TABBING,
            },
            MacosHousingRule {
                sharing: DocumentWindowSharing::KeepApart,
                housing: MacosHousing::OneDocument { tabbing: MacosWindowTabbing::Disallowed },
                rule: TABBING,
            },
        ]),
        // "DocumentGroup apps now show an Open panel on launch, even when iCloud
        // isn't in use. (66446310)". AppKit does the same for an app with documents in
        // iCloud, "when an application is first launched or re-activated and no windows
        // are visible or being restored" (release notes of 10.8).
        start_with_open_panel: MacosRule::new(
            "macos.start.open-panel",
            "Started with nothing to open, an app that opens documents shows the open panel and no window.",
            "https://developer.apple.com/library/archive/samplecode/AVGreenScreenPlayer/Listings/AVGreenScreenPlayer_GSApplicationDelegate_m.html, Apple's sample of a viewer, which makes \
             no untitled document and opens the panel; for SwiftUI's documents the release notes of macOS 11.3 say the same",
        ),
        start_without_open: MacosRule::new(
            "macos.start.window-if-nothing-can-be-opened",
            "Started with nothing to open, an app that opens no documents shows its window.",
            "no source found; AppKit would make an untitled document, which the app may decline. That its window is what shows instead is our own \
             choice: https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldhandlereopen(_:hasvisiblewindows:)",
        ),

        // "Use an outline view instead of a table view to present hierarchical data."
        collection: MacosRule::new(
            "macos.collection.table-or-outline",
            "A list of things with facts about them is a table, and one with folders an outline.",
            LISTS,
        ),
        empty: MacosEmptyTableRule {
            says_nothing: MacosRule::new(
                "macos.collection.says-nothing-if-empty",
                "A list with nothing in it stays empty and says nothing, as Finder's does.",
                "docs/research/macos-idiom-rules.md (\"To be looked at on a real machine\", 7: Finder, as remembered)",
            ),
            not_all_was_read: MacosRule::new(
                "macos.collection.leaves-an-unread-rest-to-its-notice",
                "A list with nothing in it because its document was not read to its end says nothing itself, for the line over it says that.",
                "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3; Deferred 3 there is about a listing that somebody stopped, for which none speaks",
            ),
        },
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        sorting: MacosSortingRule {
            offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
            menu: "Sort By",
            ascending: "Ascending",
            descending: "Descending",
            rule: MacosRule::new(
                "macos.collection.sort-by-command",
                "What a click on a column's heading does, the View menu does too, for the columns that are there and the one that the list is sorted by, \
                 whose order stays when it is put away.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; Finder's \"Sort By\": \
                 https://support.apple.com/guide/mac-help/sort-and-arrange-items-in-the-finder-on-mac-mchlp1745/mac; \
                 what Finder does when the sorted column is put away has not been seen: docs/decisions/0063-sorted-by-a-column-that-is-put-away.md",
            ),
        },
        column_choice: MacosColumnChoiceRule {
            menu: "Columns",
            rule: MacosRule::new(
                "macos.collection.columns-by-command",
                "Columns are shown and put away in the View menu too, each with a check mark.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3",
            ),
        },
        column_memory: MacosColumnMemoryRule {
            widths: PlannedWidthMemory::Kept,
            reset: "Reset Columns",
            rule: MacosRule::new(
                "macos.collection.columns-remembered",
                "A new window has the columns that were chosen last, in their order and as wide as they were, until they are reset.",
                "https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns; \
                 docs/decisions/0056-columns-by-keys-and-remembered.md section 4",
            ),
        },
        column_width: MacosRule::new(
            "macos.column.width-by-value",
            "A column is as wide as the kind of value in it usually needs.",
            "no source found; widths that hold the longest usual value at 13 pt were estimated and have to be looked at in a window",
        ),
        location: MacosRule::new(
            "macos.part.location-is-in-the-outline",
            "Where in the folders one is needs no display: the outline shows it.",
            LISTS,
        ),
        filter: MacosFilterRule {
            ignoring_case: true,
            // Accents do not count there either, which our filter has no word for: 0047 item 9 is about case alone.
            case: MacosRule::new(
                "macos.filter.ignores-case",
                "What is typed is found whether or not it has the same capitals.",
                "https://developer.apple.com/documentation/swift/stringprotocol/localizedstandardcontains(_:) (\"similar to how searches are done generally in \
                 the system. The search is locale-aware, case and diacritic insensitive\"), as read on 2026-12-27",
            ),
            partly_shown: MacosPartlyShownRule {
                stands_for: MacosFolderOnTheWay::IsWhatIsShownOfIt,
                in_the_column_of: CellValueType::ByteCount,
                text: PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("{files} of {total} files") }, shows_final_full_stop: false },
                rule: MacosRule::new(
                    "macos.filter.folder-on-the-way-is-what-is-shown",
                    "A folder that a search shows because something in it was found stands for what is shown of it, and its row says how many of its files that is.",
                    "docs/decisions/0061-what-a-search-shows-and-what-its-rows-stand-for.md section 7 and amendments 1 and 7 (nobody has looked at Finder, and \
                     whether such a folder is whole here is open until M8)",
                ),
            },
            nothing_found: MacosNodeRule { rule: NOTHING_FOUND, node: MacosNothingFoundPlan {
                symbol: MacosSymbolName(Cow::Borrowed("magnifyingglass")),
                heading: PlanLabel::platform("No Results"),
                explanation: tells("Check the spelling or try a new search."),
                because: NOTHING_FOUND.because(),
            } },
            nothing_found_in_what_was_read: MacosNodeRule { rule: NOTHING_FOUND_IN_PART, node: PlanTold::Told(MacosNothingFoundPlan {
                symbol: MacosSymbolName(Cow::Borrowed("magnifyingglass")),
                heading: PlanLabel::platform("No Results"),
                explanation: tells("Check the spelling or try a new search."),
                because: NOTHING_FOUND_IN_PART.because(),
            }) },
            rule: MacosRule::new(
                "macos.part.filter",
                "A list is narrowed with the search field of the toolbar.",
                "https://developer.apple.com/documentation/appkit/nssearchtoolbaritem",
            ),
        },
        // "If you have more information to display, consider using an inspector", of
        // facts about a window's contents.
        detail_in_browser: MacosInspectorRule {
            // The guidelines say nothing of it. What the window is for is the list, and there is a button and a key for the facts.
            shown_at_first: false,
            // Finder's preview pane says "3 items" there, as remembered.
            several_selected: "{count} Items",
            rule: MacosRule::new(
                "macos.part.detail-in-an-inspector",
                "Facts about the selection are in an inspector at the trailing side of the window.",
                "https://developer.apple.com/design/human-interface-guidelines/windows#macOS",
            ),
        },
        detail_in_fact_sheet: MacosRule::new(
            "macos.part.detail-in-fact-sheet",
            "Facts in a window of their own are a column of names and one of values.",
            "no source found; follows Finder's Get Info, which has a column of labels and one of values",
        ),
        // SwiftUI has a view for this, AppKit none: a label with a symbol, a
        // description, a call to action.
        placeholder: MacosRule::new(
            "macos.part.placeholder",
            "In place of a list that is not there stand a symbol, a heading and an explanation.",
            "https://developer.apple.com/documentation/swiftui/contentunavailableview",
        ),
        placeholder_without_window: MacosRule::new(
            "macos.part.no-window-without-a-document",
            "A page that says no document is open is never seen, because without a document there is no window.",
            "https://developer.apple.com/library/archive/samplecode/AVGreenScreenPlayer/Listings/AVGreenScreenPlayer_GSApplicationDelegate_m.html, Apple's sample of a viewer, which makes \
             no untitled document and opens the panel; for SwiftUI's documents the release notes of macOS 11.3 say the same",
        ),
        // An open that fails hands its error to AppKit, which shows an alert. Ours is known only once the window is there.
        unreadable: MacosUnreadableRule {
            close: "OK",
            sheet_prevents_termination: false,
            rule: MacosRule::new(
                "macos.part.unreadable",
                "A document that cannot be read is told of in an alert, and closing that closes its window; what was read of one stays, under a line that says so.",
                "docs/decisions/0020-realiser-gaps-gnome.md item 1; https://developer.apple.com/design/human-interface-guidelines/alerts",
            ),
        },
        way_past: MacosRule::new(
            "macos.part.way-past-is-the-second-button",
            "What someone who knows better can do about it is the second button of that alert, and no key presses it.",
            "docs/decisions/0024-contradictory-archives.md item 3",
        ),
        in_doubt: MacosRule::new(
            "macos.part.in-doubt",
            "That other apps may show something else is a line under the title bar for as long as the document is open.",
            "docs/decisions/0024-contradictory-archives.md item 3",
        ),
        row_in_doubt: MacosNodeRule { rule: ROW_IN_DOUBT, node: MacosRowInDoubtPlan {
            symbol: MacosSymbolName(Cow::Borrowed("exclamationmark.triangle.fill")),
            description: tells("This item is described in two different ways."),
            because: ROW_IN_DOUBT.because(),
        } },
        spelled_name: MacosNodeRule { rule: SPELLED_NAME, node: MacosSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: SPELLED_NAME.because(),
        } },
        notice: MacosRule::new(
            "macos.part.notice",
            "A lasting condition is a line under the title bar.",
            "no source found; the guidelines have no such thing. AppKit has a place for a line of one's own under the title bar, and that a lasting \
             condition goes there is our own choice: https://developer.apple.com/documentation/appkit/nstitlebaraccessoryviewcontroller",
        ),

        gathering: Cow::Borrowed(GATHERING),
        open_lists_documents: MacosRule::new(
            "macos.gather.open-lists-documents",
            "The panel of \"Open\" lets one choose only the documents the app opens, and any other every file.",
            "https://developer.apple.com/documentation/appkit/nsdocumentcontroller/runmodalopenpanel(_:fortypes:): it \"limits selection to specific file types\"; and of any other panel \
             https://developer.apple.com/documentation/appkit/nssavepanel/allowedcontenttypes: \"an empty array that indicates that you can use any file type\"",
        ),
        consequences: Cow::Borrowed(CONSEQUENCES),
        choices: Cow::Borrowed(CHOICES),
        // "Always place the default button on the trailing side of a row"; "Cancel
        // buttons are typically on the leading side".
        question: MacosRule::new(
            "macos.question.button-roles",
            "In an alert, the way forward is at the trailing end and Cancel at the leading one, and what destroys is marked.",
            ALERTS,
        ),

        jobs: MacosJobRule {
            with_window: Cow::Borrowed(&[MacosJobSurface::WindowProgressBar, MacosJobSurface::DockTileProgress]),
            without_window: Cow::Borrowed(&[MacosJobSurface::ProgressWindow, MacosJobSurface::UserNotification]),
            rule: MacosRule::new(
                "macos.job.window-else-progress-window",
                "A running job shows under the title bar and in the Dock, or in a small window if its document has none.",
                CHECKLIST,
            ),
            words: MacosJobWordsRule {
                one: "{activity} “{worked_on}”",
                waiting: "Waiting for an answer",
                rule: MacosRule::new(
                    "macos.job.says-what-and-of-what",
                    "A job is called by what it does and what it does it to, wherever it shows.",
                    "docs/decisions/0027-jobs-outliving-windows.md item 4",
                ),
            },
            // Of a notification: "Use title-style capitalization and no ending punctuation"
            // for its title, and complete sentences in its body (`notifications`).
            ended: MacosJobEndingWords {
                completed: PlanLabel::platform("{activity} “{worked_on}” Has Finished"),
                left_out_one: tells("One item was left out."),
                left_out_many: tells("{count} items were left out."),
                left_incomplete_one: tells("One unfinished file could not be removed."),
                left_incomplete_many: tells("{count} unfinished files could not be removed."),
                called_otherwise_one: tells("One item has another name here."),
                called_otherwise_many: tells("{count} items have another name here."),
                kept_as_chosen_one: tells("One item that was there already was kept, as you chose."),
                kept_as_chosen_many: tells("{count} items that were there already were kept, as you chose."),
                in_place_one: tells("One item was finished before this stopped, and was not removed."),
                in_place_many: tells("{count} items were finished before this stopped, and were not removed."),
                in_place_some: tells("Some items were finished before this stopped, and were not removed."),
                in_place_perhaps: tells("Some items may have been finished before this stopped."),
                cancelled: PlanLabel::platform("{activity} “{worked_on}” Was Cancelled"),
                failed: PlanLabel::platform("{activity} “{worked_on}” Has Failed"),
            },
            line: Cow::Borrowed(JOB_LINE),
            row: MacosNodeRule { rule: JOB_ROW, node: MacosJobRowPlan {
                line: PlanJobLineOrder::NO_STEPS,
                queued: MacosJobQueuedWords {
                    at_once: PlanLabel::platform("Waiting for other tasks"),
                    same_device: PlanLabel::platform("Waiting for another task on the same disk"),
                    unfinished: PlanLabel::platform("Waiting for tasks that are paused or need attention"),
                },
                of_a_known_total: PlanLabel::platform("{done} of {total}"),
                of_an_unknown_total: PlanLabel::platform("{done}"),
                making_folders: PlanLabel::platform("Making folders: {done} of {total}"),
                making_folders_of_an_unknown_total: PlanLabel::platform("Making folders: {done}"),
                cancelling: PlanLabel::platform("Cancelling…"),
                cleaning_up: PlanLabel::platform("Cleaning up…"),
                cancel_symbol: MacosSymbolName(Cow::Borrowed("xmark.circle.fill")),
                cancel: PlanLabel::platform("Cancel"),
                answer: PlanLabel::platform("Answer").with_ellipsis(),
                // "Append a trailing ellipsis to the title when a push button opens another window, view, or app" (`buttons`; 0033 amendment 48).
                // That of a menu item is another rule.
                details: PlanLabel::platform("Details").with_ellipsis(),
                close_symbol: MacosSymbolName(Cow::Borrowed("xmark")),
                close: PlanLabel::platform("Close"),
                because: JOB_ROW.because(),
            } },
            report: MacosNodeRule { rule: JOB_REPORT, node: MacosJobReportPlan {
                heading: PlanLabel::platform("Not everything in “{worked_on}” is as you asked."),
                // It fits on the smallest window of ours that can have the row, which is wider than high.
                width: 480,
                height: 360,
                now_called: tells("It is now “{name}”."),
                not_named_one: tells("One more is not named here."),
                not_named_many: tells("{count} more are not named here."),
                close: PlanLabel::platform("Close"),
                because: JOB_REPORT.because(),
            } },
            leftover: MacosNodeRule { rule: LEFTOVER, node: MacosLeftoverRowPlan {
                heading: PlanLabel::platform("Unfinished Files Left Behind"),
                will_try_again: tells("The app will try again when it next starts."),
                folder_not_there: tells("The disk may not be connected. The app will try again when it next starts."),
                given_up: tells("If these folders come back, remove what is in them yourself."),
                // The words of Safari's list of downloads and of Finder's own searches, as remembered.
                show_in_finder: PlanLabel::platform("Show in Finder"),
                because: LEFTOVER.because(),
            } },
            progress_window: MacosNodeRule { rule: PROGRESS_WINDOW, node: MacosProgressWindowPlan {
                title: PlanLabel::platform("Activity"),
                width: 400,
                because: PROGRESS_WINDOW.because(),
            } },
            notification: MacosNodeRule { rule: JOB_NOTIFICATION, node: MacosJobNotificationPlan { because: JOB_NOTIFICATION.because() } },
        },
        job_questions: MacosJobQuestionRules {
            name_taken: MacosNodeRule { rule: NAME_TAKEN, node: MacosNameTakenPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: PlanLabel::platform("Something named “{name}” is already in “{destination}”. Do you want to replace it?"),
                    informative_text: Some(tells("Replacing it deletes what is there now.")),
                    buttons: Cow::Borrowed(&[
                        // Nobody chose to replace anything when they chose to extract.
                        MacosAlertButton {
                            answer: MacosAlertAnswer::AnswerJob(MacosJobAnswer::Replace),
                            label: PlanLabel::platform("Replace"),
                            is_destructive: true,
                            key: MacosAlertKey::None,
                        },
                        answers_job(MacosJobAnswer::KeepBoth, "Keep Both", MacosAlertKey::None),
                        answers_job(MacosJobAnswer::Skip, "Skip", MacosAlertKey::None),
                    ]),
                    presented: MacosPresentation::Sheet,
                },
                about: PlanLabel::platform("{activity} “{worked_on}”"),
                left: MacosJobQuestionLeft::SetsAside,
                existing: PlanLabel::platform("Already There"),
                incoming: PlanLabel::platform("New"),
                size: PlanLabel::platform("Size: {size}"),
                modified: PlanLabel::platform("Modified: {modified}"),
                for_all: PlanLabel::platform("Apply to All"),
                because: NAME_TAKEN.because(),
            } },
            name_taken_by_a_folder: MacosNodeRule { rule: NAME_TAKEN_BY_A_FOLDER, node: MacosNameTakenByAFolderPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: PlanLabel::platform("A folder named “{name}” is already in “{destination}”."),
                    informative_text: Some(tells("It stays as it is.")),
                    buttons: Cow::Borrowed(&[
                        answers_job(MacosJobAnswer::KeepBoth, "Keep Both", MacosAlertKey::None),
                        answers_job(MacosJobAnswer::Skip, "Skip", MacosAlertKey::None),
                    ]),
                    presented: MacosPresentation::Sheet,
                },
                because: NAME_TAKEN_BY_A_FOLDER.because(),
            } },
            password: MacosNodeRule { rule: PASSWORD, node: MacosJobPasswordPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: PlanLabel::platform("Enter the password for “{locked}”."),
                    informative_text: None,
                    buttons: Cow::Borrowed(&[
                        answers_job(MacosJobAnswer::Unlock, "Unlock", MacosAlertKey::Return),
                        // Not "Cancel": the job goes on with what is not locked.
                        answers_job(MacosJobAnswer::KeepLocked, "Keep Locked", MacosAlertKey::Escape),
                    ]),
                    presented: MacosPresentation::Sheet,
                },
                left: MacosJobQuestionLeft::PressesItsButton,
                after_a_wrong_one: tells("The last password did not open it. Try another one."),
                field: PlanLabel::platform("Password"),
                because: PASSWORD.because(),
            } },
            entry_failed: MacosNodeRule { rule: ENTRY_FAILED, node: MacosEntryFailedPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: PlanLabel::platform("There is a problem with “{item}”."),
                    informative_text: None,
                    buttons: Cow::Borrowed(&[
                        answers_job(MacosJobAnswer::TryAgain, "Try Again", MacosAlertKey::None),
                        answers_job(MacosJobAnswer::Skip, "Skip", MacosAlertKey::None),
                        answers_job(MacosJobAnswer::StopJob, "Stop", MacosAlertKey::None),
                    ]),
                    presented: MacosPresentation::Sheet,
                },
                left: MacosJobQuestionLeft::SetsAside,
                for_all: PlanLabel::platform("Apply to All Later Problems"),
                because: ENTRY_FAILED.because(),
            } },
            go_ahead: MacosNodeRule { rule: GO_AHEAD, node: MacosGoAheadPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: PlanLabel::platform("Make {folders} folders?"),
                    informative_text: Some(tells("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    buttons: Cow::Borrowed(&[
                        // No default, so that it is read (0036 section 4).
                        answers_job(MacosJobAnswer::GoAhead, "{go_on}", MacosAlertKey::None),
                        answers_job(MacosJobAnswer::StopJob, "Cancel", MacosAlertKey::Escape),
                    ]),
                    presented: MacosPresentation::Sheet,
                },
                about: PlanLabel::platform("{activity} “{worked_on}”"),
                informative_text_of_one: tells("One item from “{worked_on}” makes {folders} folders that it does not list. Removing so many can take a long time."),
                left: MacosJobQuestionLeft::PressesItsButton,
                so_far: MacosGoAheadWords {
                    message_text: PlanLabel::platform("Make more than {folders} folders?"),
                    informative_text: tells("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."),
                    informative_text_of_one: Some(tells("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list. Removing so many can take a long time.")),
                },
                lacks_bytes: MacosGoAheadWords {
                    message_text: PlanLabel::platform("Not enough space"),
                    informative_text: tells("This takes {needed}, and “{destination}” has {free} free."),
                    informative_text_of_one: None,
                },
                lacks_files: MacosGoAheadWords {
                    message_text: PlanLabel::platform("Too many files for the disk"),
                    informative_text: tells("This makes {needed} files and folders, and “{destination}” has room for {free} more."),
                    informative_text_of_one: Some(tells("This makes one file or folder, and “{destination}” has room for {free} more.")),
                },
                because: GO_AHEAD.because(),
            } },
            // Nobody has just asked for it: the job did.
            without_window: MacosNodeRule { rule: QUESTION_WITHOUT_WINDOW, node: MacosOwnWindowPlan {
                width: 400,
                arrives: MacosOwnWindowArrival::InFrontWithoutTheKeyboard,
                succession_ms: 1000,
                because: QUESTION_WITHOUT_WINDOW.because(),
            } },
        },
        quit_with_jobs: MacosNodeRule { rule: QUIT_WITH_JOBS, node: MacosQuitQuestionPlan {
            alert: MacosAlertPlan {
                critical: false,
                message_text: PlanLabel::platform("{app} still has an operation in progress."),
                // "Avoid explaining alert buttons." What is lost is not on them.
                informative_text: Some(tells("What is not finished is lost if it quits now.")),
                buttons: Cow::Borrowed(&[
                    MacosAlertButton {
                        answer: MacosAlertAnswer::Proceed,
                        label: PlanLabel::platform("Stop and Quit"),
                        is_destructive: true,
                        key: MacosAlertKey::None,
                    },
                    MacosAlertButton { answer: MacosAlertAnswer::Dismiss, label: PlanLabel::platform("Cancel"), is_destructive: false, key: MacosAlertKey::Escape },
                ]),
                presented: MacosPresentation::ApplicationModal,
            },
            about: PlanLabel::platform("{activity} “{worked_on}”"),
            of_several: PlanLabel::platform("{app} still has {count} operations in progress."),
            because: QUIT_WITH_JOBS.because(),
        } },
        refusals: MacosNodeRule { rule: REFUSAL, node: MacosRefusalsPlan {
            one: PlanLabel::platform("{activity} “{worked_on}” Has Failed"),
            same_operation: PlanLabel::platform("{activity} Has Failed"),
            settings_not_saved: PlanLabel::platform("Settings Not Saved"),
            other: PlanLabel::platform("This Was Not Done"),
            line: PlanLabel::platform("“{name}”: {message}"),
            lines: 3,
            more: tells("And {count} more."),
            mistake: tells("This app was asked for something that it cannot do. That is a mistake in the app and not in what you did. Its log says more."),
            close: PlanLabel::platform("OK"),
            sheet_prevents_termination: false,
            // As wide as the progress window. Somebody has just asked for something, and nothing follows it.
            without_window: MacosOwnWindowPlan { width: 400, arrives: MacosOwnWindowArrival::WithTheKeyboard, succession_ms: 0, because: REFUSAL_WITHOUT_WINDOW.because() },
            because: REFUSAL.because(),
        } },
        settings: MacosSettingsRule {
            taken: MacosSettingsTaken::AtOnce,
            title_of_one_pane: MacosWords::AfterAppName("Settings"),
            // Our own number, as wide as a label and a choice beside it need.
            width: 520,
            // "If you need to present more than about five options, consider using a component like a pop-up button instead" (`toggles`).
            radio_buttons_up_to: 5,
            // Said to be what System Settings writes, by a person who asked what it means: https://discussions.apple.com/thread/255172535. The
            // thread could not be read again, and nobody has looked on a Mac (0045 amendment 52).
            locked: tells("This setting has been configured by a profile."),
            no_storage: tells("Settings can’t be changed now, because they can’t be saved."),
            // Finder's are written so in Apple's guide: "Keep folders on top", "In windows when sorting by name" (`mchlp1745`).
            casing: PlanCasing::Sentence,
            folder: ("Choose", "None"),
            rule: MacosRule::new(
                "macos.settings.window-of-panes",
                "Settings are in a window of their own, with a pane for each kind that a toolbar leads to, and each holds as soon as it is changed.",
                "https://developer.apple.com/design/human-interface-guidelines/settings#macOS; that it holds at once is docs/decisions/0045-how-settings-live.md section 5",
            ),
        },
        setting_rows: Cow::Borrowed(SETTING_ROWS),
        setting_roles: Cow::Borrowed(SETTING_ROLES),
        setting_default_as_declared: MacosRule::new(
            "macos.setting.default-as-declared",
            "A setting is what the app says it is until somebody sets it, if it stands for no habit of the platform's.",
            "docs/decisions/0048-defaults-and-the-platform.md section 3",
        ),
        refusal_without_window: REFUSAL_WITHOUT_WINDOW,

        scripting_suite: MacosRule::new(
            "macos.scripting.one-suite",
            "All that is the app's own in its scripting dictionary is one suite, named after the app.",
            SCRIPTING,
        ),
        scripting_command: MacosRule::new(
            "macos.scripting.command-per-operation",
            "An operation that can be scripted is a command named after it.",
            SCRIPTING,
        ),
        // The commands of the Standard Suite, and `get` and `set`.
        scripting_standard_verbs: MacosWordListRule {
            words: Cow::Borrowed(&["close", "copy", "count", "delete", "duplicate", "exists", "get", "make", "move", "open", "print", "quit", "save", "set"]),
            rule: MacosRule::new(
                "macos.scripting.standard-verb-names-its-object",
                "A command that would be called like one of AppleScript's own says what it works on: \"open document\".",
                "https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_script_cmds/SAppsScriptCmds.html",
            ),
        },
        scripting_class: MacosRule::new(
            "macos.scripting.class-per-subject",
            "Scripts see a class for each thing the app says it has.",
            SCRIPTING,
        ),
        app_intents: MacosRule::new(
            "macos.intents.marked-operations",
            "Shortcuts offers the operations the app marked for it.",
            "docs/decisions/0006-macos-frontend.md D6",
        ),
        // `Editor` needs a fact about backends that no definition states. `Viewer`
        // claims less than may be true, and nothing that is not.
        document_types: MacosDocumentTypeRule {
            role: MacosDocumentTypeRole::Viewer,
            document_class: "DiogenesMacosDocument",
            rule: MacosRule::new(
                "macos.document-type.viewer-until-known",
                "The Finder is told that the app shows such documents, and not that it changes them, until that is known.",
                "docs/decisions/0006-macos-frontend.md \"Amendments\", 9",
            ),
        },
        runtime_classes: Cow::Borrowed(RUNTIME_CLASSES),
    };
}

// ---- a row for everything ------------------------------------------------------------

// A table keyed by an enum has a row for every member, in the order below. The
// `match`es are exhaustive, so that a new member does not compile until it has a
// place, and a place without a row does not compile either.

const fn place_of_role(role: StandardActionRole) -> usize {
    match role {
        StandardActionRole::New => 0,
        StandardActionRole::Open => 1,
        StandardActionRole::OpenRecent => 2,
        StandardActionRole::Close => 3,
        StandardActionRole::Quit => 4,
        StandardActionRole::Preferences => 5,
        StandardActionRole::About => 6,
        StandardActionRole::Help => 7,
        StandardActionRole::Cut => 8,
        StandardActionRole::Copy => 9,
        StandardActionRole::Paste => 10,
        StandardActionRole::SelectAll => 11,
        StandardActionRole::Find => 12,
        StandardActionRole::Delete => 13,
        StandardActionRole::Rename => 14,
        StandardActionRole::Properties => 15,
    }
}

const fn place_of_intent(intent: SemanticIcon) -> usize {
    match intent {
        SemanticIcon::Document => 0,
        SemanticIcon::Container => 1,
        SemanticIcon::Folder => 2,
        SemanticIcon::Extract => 3,
        SemanticIcon::Insert => 4,
        SemanticIcon::Preview => 5,
        SemanticIcon::Verify => 6,
        SemanticIcon::Settings => 7,
    }
}

const fn place_of_subject(about: ActionGroupAbout) -> usize {
    match about {
        ActionGroupAbout::Application => 0,
        ActionGroupAbout::DocumentLifecycle => 1,
        ActionGroupAbout::DocumentContent => 2,
        ActionGroupAbout::Selection => 3,
        ActionGroupAbout::Presentation => 4,
        ActionGroupAbout::Navigation => 5,
        ActionGroupAbout::Help => 6,
    }
}

const fn place_of_standing(standing: ColumnStanding) -> usize {
    match standing {
        ColumnStanding::Identifying => 0,
        ColumnStanding::ShownByDefault => 1,
        ColumnStanding::AvailableOnRequest => 2,
    }
}

const fn place_of_value(value: CellValueType) -> usize {
    match value {
        CellValueType::Text => 0,
        CellValueType::ByteCount => 1,
        CellValueType::Timestamp => 2,
        CellValueType::Kind => 3,
        CellValueType::Count => 4,
        CellValueType::Ratio => 5,
        CellValueType::Flag => 6,
    }
}

const fn place_of_prominence(prominence: ActionProminence) -> usize {
    match prominence {
        ActionProminence::InView => 0,
        ActionProminence::InViewIfRoom => 1,
        ActionProminence::Reachable => 2,
    }
}

const fn place_of_reversal(reversal: OperationReversal) -> usize {
    match reversal {
        OperationReversal::Irreversible => 0,
        OperationReversal::RecoverableFromTrash => 1,
    }
}

/// This one is also the order in which the buttons are added, the first of which
/// AppKit puts at the trailing end, and Cancel at the leading one.
const fn place_of_choice(role: QuestionChoiceRole) -> usize {
    match role {
        QuestionChoiceRole::Proceed => 0,
        QuestionChoiceRole::Alternative => 1,
        QuestionChoiceRole::Decline => 2,
        QuestionChoiceRole::ProceedDestructively => 3,
        QuestionChoiceRole::Cancel => 4,
    }
}

const fn place_of_asked(asked: MacosAskedValue) -> usize {
    match asked {
        MacosAskedValue::ExistingFile => 0,
        MacosAskedValue::ExistingFiles => 1,
        MacosAskedValue::DestinationDirectory => 2,
        MacosAskedValue::NewFile => 3,
        MacosAskedValue::Entries => 4,
        MacosAskedValue::Flag => 5,
        MacosAskedValue::Choice => 6,
        MacosAskedValue::Number => 7,
        MacosAskedValue::Text => 8,
        MacosAskedValue::Secret => 9,
    }
}

const fn place_of_setting(role: StandardSettingRole) -> usize {
    match role {
        StandardSettingRole::FoldersBeforeFiles => 0,
    }
}

const fn place_of_setting_kind(kind: MacosSettingKind) -> usize {
    match kind {
        MacosSettingKind::Flag => 0,
        MacosSettingKind::Choice => 1,
        MacosSettingKind::Number => 2,
        MacosSettingKind::Directory => 3,
        MacosSettingKind::Text => 4,
    }
}

/// In the order of the menu bar.
const fn place_of_menu(menu: MacosStandardMenu) -> usize {
    match menu {
        MacosStandardMenu::Application => 0,
        MacosStandardMenu::File => 1,
        MacosStandardMenu::Edit => 2,
        MacosStandardMenu::View => 3,
        MacosStandardMenu::Window => 4,
        MacosStandardMenu::Help => 5,
    }
}

macro_rules! rows_are_in_place {
    ($($table:expr, $key:ident at $place:ident, $count:literal rows;)+) => {
        const _: () = {
            $({
                let table = $table;
                assert!(table.len() == $count, concat!("a row is missing from ", stringify!($table), ", or one too many is in it"));
                let mut index = 0;
                while index < $count {
                    assert!($place(table[index].$key) == index, concat!("a row of ", stringify!($table), " is out of place"));
                    index += 1;
                }
            })+
        };
    };
}

rows_are_in_place! {
    ROLES, role at place_of_role, 16 rows;
    SYMBOLS, intent at place_of_intent, 8 rows;
    MENU_RULES, menu at place_of_menu, 6 rows;
    GROUPS, about at place_of_subject, 7 rows;
    COLUMNS, standing at place_of_standing, 3 rows;
    COLUMN_WIDTHS, value at place_of_value, 7 rows;
    CHOICES, role at place_of_choice, 5 rows;
    GATHERING, asked at place_of_asked, 10 rows;
    TOOLBAR, prominence at place_of_prominence, 3 rows;
    CONSEQUENCES, reversal at place_of_reversal, 2 rows;
    SETTING_ROLES, role at place_of_setting, 1 rows;
    SETTING_ROWS, kind at place_of_setting_kind, 5 rows;
}

// ---- keys -----------------------------------------------------------------------------

const fn command(key: char) -> MacosKeyEquivalent {
    MacosKeyEquivalent { key, command: true, shift: false, option: false, control: false }
}

const fn shift_command(key: char) -> MacosKeyEquivalent {
    MacosKeyEquivalent { shift: true, ..command(key) }
}

const fn option_command(key: char) -> MacosKeyEquivalent {
    MacosKeyEquivalent { option: true, ..command(key) }
}

macro_rules! taken {
    ($key:expr, $means:literal) => {
        MacosTakenShortcut {
            key: $key,
            means: $means,
            cites: concat!("https://developer.apple.com/design/human-interface-guidelines/keyboards#Standard-keyboard-shortcuts (these are \"", $means, "\")"),
        }
    };
}

/// The standard shortcuts of the guidelines that no role and no catalog item
/// stands for, as far as a definition could ask for them (it has no word for
/// Control, nor for most punctuation).
const TAKEN: &[MacosTakenShortcut] = &[
    taken!(command('-'), "Smaller"),
    taken!(shift_command('='), "Bigger"),
    taken!(command('.'), "Cancel"),
    taken!(shift_command('3'), "Capture the screen to a file"),
    taken!(shift_command('4'), "Capture a selection to a file"),
    taken!(shift_command('a'), "Deselect All"),
    taken!(command('b'), "Bold"),
    taken!(shift_command('c'), "Show Colors"),
    taken!(option_command('c'), "Copy Style"),
    taken!(option_command('d'), "Show or hide the Dock"),
    taken!(command('e'), "Use Selection for Find"),
    taken!(option_command('f'), "Jump to the search field"),
    taken!(command('g'), "Find Next"),
    taken!(shift_command('g'), "Find Previous"),
    taken!(command('j'), "Jump to Selection"),
    taken!(option_command('m'), "Minimize All"),
    taken!(command('p'), "Print"),
    taken!(shift_command('p'), "Page Setup"),
    taken!(shift_command('q'), "Log Out"),
    taken!(command('s'), "Save"),
    taken!(shift_command('s'), "Duplicate"),
    taken!(command('t'), "Show Fonts"),
    taken!(command('u'), "Underline"),
    taken!(shift_command('v'), "Paste as"),
    taken!(option_command('v'), "Paste Style"),
    taken!(shift_command('w'), "Close File"),
    taken!(option_command('w'), "Close All"),
];

// ---- actions --------------------------------------------------------------------------

/// Words: the tables of `the-menu-bar`. Keys: the table of `keyboards`. Symbols:
/// "Standard icons" in `icons`, of which only Get Info's is not there.
const ROLES: &[MacosRoleRule] = &[
    role(StandardActionRole::New, "New", Some("plus"), Some(command('n')), MacosRule::new(
        "macos.action.role-new",
        "New is called \"New\" and has ⌘N.",
        FILE_MENU,
    )),
    role(StandardActionRole::Open, "Open", Some("folder"), Some(command('o')), MacosRule::new(
        "macos.action.role-open",
        "Open is called \"Open\" and has ⌘O.",
        FILE_MENU,
    )),
    role(StandardActionRole::OpenRecent, "Open Recent", None, None, MacosRule::new(
        "macos.action.role-open-recent",
        "The list of recent documents is called \"Open Recent\".",
        FILE_MENU,
    )),
    role(StandardActionRole::Close, "Close", None, Some(command('w')), MacosRule::new(
        "macos.action.role-close",
        "Close is called \"Close\" and has ⌘W.",
        FILE_MENU,
    )),
    MacosRoleRule {
        words: MacosWords::BeforeAppName("Quit"),
        ..role(StandardActionRole::Quit, "", None, Some(command('q')), MacosRule::new(
            "macos.action.role-quit",
            "Quit is called \"Quit\" and the app's name, and has ⌘Q.",
            APP_MENU,
        ))
    },
    // The one command with an ellipsis that asks nothing: that is what Apple's table
    // calls it.
    MacosRoleRule {
        always_ellipsis: true,
        ..role(StandardActionRole::Preferences, "Settings", Some("gearshape"), Some(command(',')), MacosRule::new(
            "macos.action.role-settings",
            "Settings are called \"Settings…\" and have ⌘comma.",
            APP_MENU,
        ))
    },
    MacosRoleRule {
        words: MacosWords::BeforeAppName("About"),
        ..role(StandardActionRole::About, "", None, None, MacosRule::new(
            "macos.action.role-about",
            "About is called \"About\" and the app's name.",
            APP_MENU,
        ))
    },
    MacosRoleRule {
        words: MacosWords::AfterAppName("Help"),
        ..role(StandardActionRole::Help, "", None, Some(command('?')), MacosRule::new(
            "macos.action.role-help",
            "Help is called by the app's name and \"Help\", and has ⌘?.",
            HELP_MENU,
        ))
    },
    role(StandardActionRole::Cut, "Cut", Some("scissors"), Some(command('x')), MacosRule::new(
        "macos.action.role-cut",
        "Cut has Apple's word and symbol, and ⌘X.",
        EDIT_MENU,
    )),
    role(StandardActionRole::Copy, "Copy", Some("document.on.document"), Some(command('c')), MacosRule::new(
        "macos.action.role-copy",
        "Copy has Apple's word and symbol, and ⌘C.",
        EDIT_MENU,
    )),
    role(StandardActionRole::Paste, "Paste", Some("document.on.clipboard"), Some(command('v')), MacosRule::new(
        "macos.action.role-paste",
        "Paste has Apple's word and symbol, and ⌘V.",
        EDIT_MENU,
    )),
    role(StandardActionRole::SelectAll, "Select All", None, Some(command('a')), MacosRule::new(
        "macos.action.role-select-all",
        "Select All has Apple's words and ⌘A.",
        EDIT_MENU,
    )),
    role(StandardActionRole::Find, "Find", Some("magnifyingglass"), Some(command('f')), MacosRule::new(
        "macos.action.role-find",
        "Find is called \"Find\" and has ⌘F.",
        EDIT_MENU,
    )),
    // The key is Finder's, "Move the selected item to the Trash". Delete alone would
    // be taken from whoever is typing.
    role(StandardActionRole::Delete, "Delete", Some("trash"), Some(command('\u{8}')), MacosRule::new(
        "macos.action.role-delete",
        "Delete is called \"Delete\" and has ⌘⌫, as moving to the Trash has in the Finder.",
        FINDER_KEYS,
    )),
    // Finder's key is Return, which is no key equivalent for a menu.
    role(StandardActionRole::Rename, "Rename", Some("pencil"), None, MacosRule::new(
        "macos.action.role-rename",
        "Rename is called \"Rename\" and has no shortcut.",
        FILE_MENU,
    )),
    role(StandardActionRole::Properties, "Get Info", Some("info.circle"), Some(command('i')), MacosRule::new(
        "macos.action.role-get-info",
        "Facts about a thing are called \"Get Info\" and have ⌘I, as in the Finder.",
        FINDER_KEYS,
    )),
];

const fn role(
    role: StandardActionRole,
    words: &'static str,
    symbol: Option<&'static str>,
    key: Option<MacosKeyEquivalent>,
    rule: MacosRule,
) -> MacosRoleRule {
    MacosRoleRule { role, words: MacosWords::Words(words), always_ellipsis: false, symbol, key, rule }
}

const SYMBOLS: &[MacosSymbolRule] = &[
    symbol(SemanticIcon::Document, "document"),
    symbol(SemanticIcon::Container, "archivebox"),
    symbol(SemanticIcon::Folder, "folder"),
    // Not `square.and.arrow.up`, which is Share on every Apple platform.
    symbol(SemanticIcon::Extract, "tray.and.arrow.up"),
    symbol(SemanticIcon::Insert, "plus"),
    symbol(SemanticIcon::Preview, "eye"),
    symbol(SemanticIcon::Verify, "checkmark.seal"),
    symbol(SemanticIcon::Settings, "gearshape"),
];

const fn symbol(intent: SemanticIcon, symbol: &'static str) -> MacosSymbolRule {
    let rule = MacosRule::new(
        "macos.symbol.by-intent",
        "Each intent an app can declare has one of Apple's symbols.",
        "no source found; Apple's table of standard icons has Add, Archive and Folder, and the others are our own choice, written from memory \
         and not looked up in the SF Symbols app: https://developer.apple.com/design/human-interface-guidelines/icons#Standard-icons",
    );
    MacosSymbolRule { intent, symbol, rule }
}

// ---- the toolbar ------------------------------------------------------------------------

const TOOLBAR: &[MacosProminenceRule] = &[
    MacosProminenceRule {
        prominence: ActionProminence::InView,
        in_default_set: true,
        visibility: MacosVisibilityPriority::High,
        rule: MacosRule::new(
            "macos.toolbar.in-view",
            "The most prominent actions are in the toolbar, and stay the longest.",
            TOOLBARS,
        ),
    },
    MacosProminenceRule {
        prominence: ActionProminence::InViewIfRoom,
        in_default_set: true,
        visibility: MacosVisibilityPriority::Standard,
        rule: MacosRule::new(
            "macos.toolbar.if-room",
            "What is only fairly prominent is in the toolbar, and leaves it before the rest when the window gets narrow.",
            TOOLBARS,
        ),
    },
    // "Consider letting people customize the toolbar to include their most
    // common items."
    MacosProminenceRule {
        prominence: ActionProminence::Reachable,
        in_default_set: false,
        visibility: MacosVisibilityPriority::Low,
        rule: MacosRule::new(
            "macos.toolbar.reachable-by-customising",
            "What is not prominent is not in the toolbar until the user puts it there.",
            TOOLBARS,
        ),
    },
];

// ---- the menu bar -----------------------------------------------------------------------

/// The order of the items is that of the tables on the page.
const MENU_RULES: &[MacosMenuRule] = &[
    MacosMenuRule {
        menu: MacosStandardMenu::Application,
        role: MacosMenuRole::Application,
        title: MacosWords::AppName,
        sections: Cow::Borrowed(&[
            &[MacosMenuEntry::RoleElse(StandardActionRole::About, MacosCatalogItem::AboutApplication)],
            &[MacosMenuEntry::Role(StandardActionRole::Preferences), MacosMenuEntry::Groups],
            &[MacosMenuEntry::Supplied(MacosCatalogItem::Services)],
            &[
                MacosMenuEntry::Supplied(MacosCatalogItem::HideApplication),
                MacosMenuEntry::Supplied(MacosCatalogItem::HideOthers),
                MacosMenuEntry::Supplied(MacosCatalogItem::ShowAll),
            ],
            &[MacosMenuEntry::RoleElse(StandardActionRole::Quit, MacosCatalogItem::QuitApplication)],
        ]),
        rule: MacosRule::new(
            "macos.menu.app",
            "The first menu is the app's: About, settings, Services, hiding, and Quit.",
            APP_MENU,
        ),
    },
    MacosMenuRule {
        menu: MacosStandardMenu::File,
        role: MacosMenuRole::Ordinary,
        title: MacosWords::Words("File"),
        sections: Cow::Borrowed(&[
            &[
                MacosMenuEntry::Role(StandardActionRole::New),
                MacosMenuEntry::Role(StandardActionRole::Open),
                MacosMenuEntry::RoleElse(StandardActionRole::OpenRecent, MacosCatalogItem::OpenRecent),
            ],
            &[
                MacosMenuEntry::RoleElse(StandardActionRole::Close, MacosCatalogItem::CloseWindow),
                MacosMenuEntry::Supplied(MacosCatalogItem::RenameDocument),
                MacosMenuEntry::Supplied(MacosCatalogItem::MoveDocument),
            ],
            &[MacosMenuEntry::Groups],
            &[MacosMenuEntry::Role(StandardActionRole::Properties)],
        ]),
        rule: MacosRule::new(
            "macos.menu.file",
            "The File menu makes, opens, closes and renames documents, in Apple's order.",
            FILE_MENU,
        ),
    },
    MacosMenuRule {
        menu: MacosStandardMenu::Edit,
        role: MacosMenuRole::Ordinary,
        title: MacosWords::Words("Edit"),
        sections: Cow::Borrowed(&[
            &[MacosMenuEntry::Supplied(MacosCatalogItem::Undo), MacosMenuEntry::Supplied(MacosCatalogItem::Redo)],
            &[
                MacosMenuEntry::RoleElse(StandardActionRole::Cut, MacosCatalogItem::Cut),
                MacosMenuEntry::RoleElse(StandardActionRole::Copy, MacosCatalogItem::Copy),
                MacosMenuEntry::RoleElse(StandardActionRole::Paste, MacosCatalogItem::Paste),
                MacosMenuEntry::RoleElse(StandardActionRole::Delete, MacosCatalogItem::Delete),
                MacosMenuEntry::RoleElse(StandardActionRole::SelectAll, MacosCatalogItem::SelectAll),
            ],
            &[MacosMenuEntry::Groups],
            &[MacosMenuEntry::Role(StandardActionRole::Find)],
            &[MacosMenuEntry::Supplied(MacosCatalogItem::StartDictation), MacosMenuEntry::Supplied(MacosCatalogItem::EmojiAndSymbols)],
        ]),
        // "Because many editing commands apply to any editable content, the Edit menu
        // is useful even in apps that aren't document-based."
        rule: MacosRule::new(
            "macos.menu.edit",
            "Every app has an Edit menu, because text can be edited in any.",
            EDIT_MENU,
        ),
    },
    MacosMenuRule {
        menu: MacosStandardMenu::View,
        role: MacosMenuRole::Ordinary,
        title: MacosWords::Words("View"),
        sections: Cow::Borrowed(&[
            &[MacosMenuEntry::Groups],
            &[MacosMenuEntry::Supplied(MacosCatalogItem::ToggleInspector)],
            &[MacosMenuEntry::ListColumns],
            &[MacosMenuEntry::Supplied(MacosCatalogItem::ToggleToolbar), MacosMenuEntry::Supplied(MacosCatalogItem::CustomizeToolbar)],
            &[MacosMenuEntry::Supplied(MacosCatalogItem::ToggleFullScreen)],
        ]),
        // "If your app … does support full-screen mode, provide a View menu that
        // includes only the Enter/Exit Full Screen menu item."
        rule: MacosRule::new(
            "macos.menu.view",
            "Every app has a View menu, if only to fill the screen.",
            VIEW_MENU,
        ),
    },
    MacosMenuRule {
        menu: MacosStandardMenu::Window,
        role: MacosMenuRole::Windows,
        title: MacosWords::Words("Window"),
        sections: Cow::Borrowed(&[
            &[MacosMenuEntry::Supplied(MacosCatalogItem::Minimize), MacosMenuEntry::Supplied(MacosCatalogItem::Zoom)],
            &[MacosMenuEntry::Groups],
            &[MacosMenuEntry::Supplied(MacosCatalogItem::BringAllToFront)],
        ]),
        rule: MacosRule::new(
            "macos.menu.window",
            "Every app has a Window menu, to put windows away and bring them back.",
            WINDOW_MENU,
        ),
    },
    MacosMenuRule {
        menu: MacosStandardMenu::Help,
        role: MacosMenuRole::Help,
        title: MacosWords::Words("Help"),
        sections: Cow::Borrowed(&[
            &[MacosMenuEntry::RoleElse(StandardActionRole::Help, MacosCatalogItem::ShowHelp)],
            &[MacosMenuEntry::Groups],
        ]),
        rule: MacosRule::new(
            "macos.menu.help",
            "Every app has a Help menu, at the end.",
            HELP_MENU,
        ),
    },
];

/// Keys: the table of `keyboards`.
const CATALOG: &[MacosCatalogRule] = &[
    MacosCatalogRule {
        words: MacosWords::BeforeAppName("About"),
        ..supplied(MacosCatalogItem::AboutApplication, "", None, MacosRule::new(
            "macos.catalog.about",
            "Every app has an About item, whether or not it declared one.",
            APP_MENU,
        ))
    },
    supplied(MacosCatalogItem::Services, "Services", None, MacosRule::new(
        "macos.catalog.services",
        "The app menu has the system's Services.",
        APP_MENU,
    )),
    MacosCatalogRule {
        words: MacosWords::BeforeAppName("Hide"),
        ..supplied(MacosCatalogItem::HideApplication, "", Some(command('h')), MacosRule::new(
            "macos.catalog.hide",
            "The app can be hidden with ⌘H.",
            APP_MENU,
        ))
    },
    supplied(MacosCatalogItem::HideOthers, "Hide Others", Some(option_command('h')), MacosRule::new(
        "macos.catalog.hide-others",
        "All other apps can be hidden with ⌥⌘H.",
        APP_MENU,
    )),
    supplied(MacosCatalogItem::ShowAll, "Show All", None, MacosRule::new(
        "macos.catalog.show-all",
        "Hidden apps can all be shown again from the app menu.",
        APP_MENU,
    )),
    MacosCatalogRule {
        words: MacosWords::BeforeAppName("Quit"),
        ..supplied(MacosCatalogItem::QuitApplication, "", Some(command('q')), MacosRule::new(
            "macos.catalog.quit",
            "Every app can be quit with ⌘Q, whether or not it declared that.",
            APP_MENU,
        ))
    },
    MacosCatalogRule {
        supplied: MacosCatalogOccasion::WhereThereIsOpen,
        made_by: MacosMenuItemMaker::AppKit,
        // "Do not supply an Open Recent item … AppKit adds its own anyway and there
        // are two."
        ..supplied(MacosCatalogItem::OpenRecent, "Open Recent", None, MacosRule::new(
            "macos.catalog.open-recent-is-appkits",
            "Where there is Open, AppKit itself adds the menu of recent documents, and nobody else may.",
            SPIKES,
        ))
    },
    supplied(MacosCatalogItem::CloseWindow, "Close", Some(command('w')), MacosRule::new(
        "macos.catalog.close",
        "Every window closes on ⌘W, whether or not the app declared it.",
        FILE_MENU,
    )),
    MacosCatalogRule {
        supplied: MacosCatalogOccasion::WhereThereIsADocumentWindow,
        ellipsis: true,
        ..supplied(
            MacosCatalogItem::RenameDocument,
            "Rename",
            None,
            MacosRule::new(
                "macos.catalog.rename-document",
                "A document's file can be renamed from the File menu.",
                "docs/decisions/0006-macos-frontend.md D2.3",
            ),
        )
    },
    MacosCatalogRule {
        supplied: MacosCatalogOccasion::NotYet,
        ellipsis: true,
        ..supplied(
            MacosCatalogItem::MoveDocument,
            "Move To",
            None,
            MacosRule::new(
                "macos.catalog.no-move-document-yet",
                "There is no \"Move To…\", which is wanted and does not work yet.",
                "docs/decisions/0006-macos-frontend.md \"Spike results\", 8",
            ),
        )
    },
    supplied(MacosCatalogItem::Undo, "Undo", Some(command('z')), MacosRule::new(
        "macos.catalog.undo",
        "The Edit menu always has Undo, for text if for nothing else.",
        EDIT_MENU,
    )),
    supplied(MacosCatalogItem::Redo, "Redo", Some(shift_command('z')), MacosRule::new(
        "macos.catalog.redo",
        "The Edit menu always has Redo, for text if for nothing else.",
        EDIT_MENU,
    )),
    supplied(MacosCatalogItem::Cut, "Cut", Some(command('x')), MacosRule::new(
        "macos.catalog.cut",
        "The Edit menu always has Cut, for text if for nothing else.",
        EDIT_MENU,
    )),
    supplied(MacosCatalogItem::Copy, "Copy", Some(command('c')), MacosRule::new(
        "macos.catalog.copy",
        "The Edit menu always has Copy, for text if for nothing else.",
        EDIT_MENU,
    )),
    supplied(MacosCatalogItem::Paste, "Paste", Some(command('v')), MacosRule::new(
        "macos.catalog.paste",
        "The Edit menu always has Paste, for text if for nothing else.",
        EDIT_MENU,
    )),
    supplied(MacosCatalogItem::Delete, "Delete", None, MacosRule::new(
        "macos.catalog.delete",
        "The Edit menu always has Delete, for text if for nothing else.",
        EDIT_MENU,
    )),
    supplied(MacosCatalogItem::SelectAll, "Select All", Some(command('a')), MacosRule::new(
        "macos.catalog.select-all",
        "The Edit menu always has Select All.",
        EDIT_MENU,
    )),
    // "The system automatically adds the … menu item at the bottom of the Edit menu."
    MacosCatalogRule {
        made_by: MacosMenuItemMaker::AppKit,
        ..supplied(MacosCatalogItem::StartDictation, "Start Dictation", None, MacosRule::new(
            "macos.catalog.start-dictation",
            "AppKit adds Start Dictation to the Edit menu.",
            EDIT_MENU,
        ))
    },
    MacosCatalogRule {
        made_by: MacosMenuItemMaker::AppKit,
        ..supplied(MacosCatalogItem::EmojiAndSymbols, "Emoji & Symbols", None, MacosRule::new(
            "macos.catalog.emoji-and-symbols",
            "AppKit adds Emoji & Symbols to the Edit menu.",
            EDIT_MENU,
        ))
    },
    // "Show Inspector" and ⌥⌘I are in Apple's table of shortcuts. The table of the View menu has the sidebar's item, whose place this takes.
    MacosCatalogRule {
        supplied: MacosCatalogOccasion::WhereThereIsAnInspector,
        ..supplied(MacosCatalogItem::ToggleInspector, "Show Inspector", Some(option_command('i')), MacosRule::new(
            "macos.catalog.show-inspector",
            "Where there is an inspector, the View menu can show and hide it, with ⌥⌘I.",
            KEYBOARDS,
        ))
    },
    MacosCatalogRule {
        supplied: MacosCatalogOccasion::WhereThereIsAToolbar,
        ..supplied(MacosCatalogItem::ToggleToolbar, "Show Toolbar", Some(option_command('t')), MacosRule::new(
            "macos.catalog.show-toolbar",
            "Where there is a toolbar, the View menu can hide it.",
            VIEW_MENU,
        ))
    },
    MacosCatalogRule {
        supplied: MacosCatalogOccasion::WhereThereIsAToolbar,
        ellipsis: true,
        ..supplied(
            MacosCatalogItem::CustomizeToolbar,
            "Customize Toolbar",
            None,
            MacosRule::new(
                "macos.catalog.customize-toolbar",
                "Where there is a toolbar, the View menu can customise it.",
                "no source found; the item is in Apple's table, which writes it without an ellipsis although it writes \"Settings…\" and \"Rename…\" \
                 with one. That Finder's has one is remembered and not looked at: \
                 https://developer.apple.com/design/human-interface-guidelines/the-menu-bar#View-menu",
            ),
        )
    },
    supplied(
        MacosCatalogItem::ToggleFullScreen,
        "Enter Full Screen",
        Some(MacosKeyEquivalent { control: true, ..command('f') }),
        MacosRule::new(
            "macos.catalog.full-screen",
            "The View menu can make the window fill the screen, with ⌃⌘F.",
            VIEW_MENU,
        ),
    ),
    supplied(MacosCatalogItem::Minimize, "Minimize", Some(command('m')), MacosRule::new(
        "macos.catalog.minimize",
        "A window can be put into the Dock with ⌘M.",
        WINDOW_MENU,
    )),
    supplied(MacosCatalogItem::Zoom, "Zoom", None, MacosRule::new(
        "macos.catalog.zoom",
        "The Window menu can zoom the window.",
        WINDOW_MENU,
    )),
    supplied(MacosCatalogItem::BringAllToFront, "Bring All to Front", None, MacosRule::new(
        "macos.catalog.bring-all-to-front",
        "The Window menu can bring all of the app's windows to the front.",
        WINDOW_MENU,
    )),
    MacosCatalogRule {
        words: MacosWords::AfterAppName("Help"),
        ..supplied(MacosCatalogItem::ShowHelp, "", Some(command('?')), MacosRule::new(
            "macos.catalog.help",
            "Every app has a Help item, whether or not it declared one.",
            HELP_MENU,
        ))
    },
];

const fn supplied(item: MacosCatalogItem, words: &'static str, key: Option<MacosKeyEquivalent>, rule: MacosRule) -> MacosCatalogRule {
    MacosCatalogRule {
        item,
        supplied: MacosCatalogOccasion::Always,
        made_by: MacosMenuItemMaker::Realiser,
        words: MacosWords::Words(words),
        ellipsis: false,
        key,
        rule,
    }
}

/// "Mail lists the Mailbox, Message, and Format menus in an order that mirrors the
/// relationships of these items."
const GROUPS: &[MacosGroupRule] = &[
    group(ActionGroupAbout::Application, false, MacosStandardMenu::Application, MacosRule::new(
        "macos.group.application",
        "What concerns the whole app is in the app menu.",
        APP_MENU,
    )),
    group(ActionGroupAbout::DocumentLifecycle, false, MacosStandardMenu::File, MacosRule::new(
        "macos.group.lifecycle",
        "What opens, saves and closes documents is in the File menu.",
        FILE_MENU,
    )),
    group(ActionGroupAbout::DocumentContent, true, MacosStandardMenu::Edit, MacosRule::new(
        "macos.group.content",
        "What is done to a document's content has a menu of its own, named after the document, or is in Edit.",
        OWN_MENUS,
    )),
    group(ActionGroupAbout::Selection, true, MacosStandardMenu::Edit, MacosRule::new(
        "macos.group.selection",
        "What is done to the selection has a menu of its own, named after the items, or is in Edit.",
        OWN_MENUS,
    )),
    group(ActionGroupAbout::Presentation, false, MacosStandardMenu::View, MacosRule::new(
        "macos.group.presentation",
        "What changes how things look is in the View menu.",
        VIEW_MENU,
    )),
    group(ActionGroupAbout::Navigation, true, MacosStandardMenu::View, MacosRule::new(
        "macos.group.navigation",
        "What goes from place to place has a menu of its own if it has a name, or is in View.",
        OWN_MENUS,
    )),
    group(ActionGroupAbout::Help, false, MacosStandardMenu::Help, MacosRule::new(
        "macos.group.help",
        "What helps is in the Help menu.",
        HELP_MENU,
    )),
];

const fn group(about: ActionGroupAbout, own_menu: bool, otherwise: MacosStandardMenu, rule: MacosRule) -> MacosGroupRule {
    MacosGroupRule { about, own_menu, otherwise, rule }
}

// ---- lists -----------------------------------------------------------------------------

const COLUMNS: &[MacosColumnRule] = &[
    MacosColumnRule {
        standing: ColumnStanding::Identifying,
        takes_extra_width_from: Some(320),
        shows_icon: true,
        initially_visible: true,
        rule: MacosRule::new(
            "macos.column.identifying-first",
            "The column that says which item a row is comes with the icon and takes the width that is left.",
            "no source found; follows Finder's list view, whose Name has the icon and is the wide one",
        ),
    },
    MacosColumnRule {
        standing: ColumnStanding::ShownByDefault,
        takes_extra_width_from: None,
        shows_icon: false,
        initially_visible: true,
        rule: MacosRule::new(
            "macos.column.shown",
            "A column that most people need is there from the start.",
            "no source found; the app's definition says of which columns that is so, by their `standing`, and is where to change it",
        ),
    },
    MacosColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        takes_extra_width_from: None,
        shows_icon: false,
        initially_visible: false,
        rule: MacosRule::new(
            "macos.column.on-request-in-the-header-menu",
            "A column that few people need is hidden, and the menu of the column headers shows it.",
            CHECKLIST,
        ),
    },
];

const COLUMN_WIDTHS: &[MacosColumnWidthRule] = &[
    MacosColumnWidthRule { value: CellValueType::Text, width: 150 },
    MacosColumnWidthRule { value: CellValueType::ByteCount, width: 90 },
    MacosColumnWidthRule { value: CellValueType::Timestamp, width: 180 },
    MacosColumnWidthRule { value: CellValueType::Kind, width: 130 },
    MacosColumnWidthRule { value: CellValueType::Count, width: 70 },
    MacosColumnWidthRule { value: CellValueType::Ratio, width: 70 },
    MacosColumnWidthRule { value: CellValueType::Flag, width: 70 },
];

// ---- asking ----------------------------------------------------------------------------

/// "Use short words or phrases, such as 'Open,' 'Save,' 'Set,' or 'Choose'": of the
/// button.
const PANEL: MacosRule = MacosRule::new(
    "macos.gather.panel",
    "A file or folder is asked for with Apple's own open and save panels.",
    "https://developer.apple.com/documentation/appkit/nssavepanel/prompt",
);
/// "In a macOS open panel, you can customize the title of the Open button to reflect the
/// task".
const DESTINATION: MacosRule = MacosRule::new(
    "macos.gather.destination-named-after-action",
    "The button of the panel for a folder says what is then done there, and not only that it is chosen.",
    "https://developer.apple.com/design/human-interface-guidelines/file-management",
);
const FORM: MacosRule = MacosRule::new(
    "macos.gather.form",
    "What an action has to know besides a file is asked for in rows, below the files if there are any.",
    CHECKLIST,
);

const GATHERING: &[MacosGatheringRule] = &[
    open_panel(MacosAskedValue::ExistingFile, false),
    open_panel(MacosAskedValue::ExistingFiles, true),
    MacosGatheringRule {
        asked: MacosAskedValue::DestinationDirectory,
        by: MacosGatheringMeans::OpenPanel { chooses_folder: true, allows_multiple: false, prompt: None },
        rule: DESTINATION,
    },
    MacosGatheringRule { asked: MacosAskedValue::NewFile, by: MacosGatheringMeans::SavePanel { prompt: "Save" }, rule: PANEL },
    MacosGatheringRule { asked: MacosAskedValue::Entries, by: MacosGatheringMeans::NoIdiom, rule: FORM },
    row(MacosAskedValue::Flag, MacosFormControl::Checkbox),
    row(MacosAskedValue::Choice, MacosFormControl::PopUpButton),
    row(MacosAskedValue::Number, MacosFormControl::Stepper),
    row(MacosAskedValue::Text, MacosFormControl::TextField),
    row(MacosAskedValue::Secret, MacosFormControl::SecureTextField),
];

const fn open_panel(asked: MacosAskedValue, allows_multiple: bool) -> MacosGatheringRule {
    MacosGatheringRule { asked, by: MacosGatheringMeans::OpenPanel { chooses_folder: false, allows_multiple, prompt: Some("Choose") }, rule: PANEL }
}

const fn row(asked: MacosAskedValue, control: MacosFormControl) -> MacosGatheringRule {
    MacosGatheringRule { asked, by: MacosGatheringMeans::Row(control), rule: FORM }
}

const CONSEQUENCES: &[MacosConsequenceRule] = &[
    // "When people take an uncommon destructive action that they can't undo,
    // it's important to display an alert."
    MacosConsequenceRule {
        reversal: OperationReversal::Irreversible,
        asks: Some("You can’t undo this action."),
        rule: MacosRule::new(
            "macos.consequence.ask-if-irreversible",
            "Before something is destroyed for good, an alert asks.",
            ALERTS,
        ),
    },
    // "Avoid displaying alerts for common, undoable actions, even when they're
    // destructive."
    MacosConsequenceRule {
        reversal: OperationReversal::RecoverableFromTrash,
        asks: None,
        rule: MacosRule::new(
            "macos.consequence.the-trash-is-enough",
            "What can be got back from the Trash is done without asking.",
            ALERTS,
        ),
    },
];

/// "Use the destructive style to identify a button that performs a destructive action
/// people didn't deliberately choose", which one among several choices is.
const CHOICES: &[MacosChoiceRule] = &[
    MacosChoiceRule { role: QuestionChoiceRole::Proceed, is_destructive: false, may_be_default: true },
    MacosChoiceRule { role: QuestionChoiceRole::Alternative, is_destructive: false, may_be_default: false },
    MacosChoiceRule { role: QuestionChoiceRole::Decline, is_destructive: false, may_be_default: false },
    MacosChoiceRule { role: QuestionChoiceRole::ProceedDestructively, is_destructive: true, may_be_default: false },
    MacosChoiceRule { role: QuestionChoiceRole::Cancel, is_destructive: false, may_be_default: false },
];

// ---- jobs ------------------------------------------------------------------------------

/// "When it's feasible, let people halt processing … include a Cancel button."
/// "Up to three buttons", and "always use 'Cancel' to title a button that cancels the alert's action":
/// neither of the two alerts has one, so Escape presses none.
const LEFT_BY_ESCAPE: &str = "https://developer.apple.com/design/human-interface-guidelines/alerts; that Escape answers nothing is \
     docs/decisions/0028-answers-to-a-jobs-question.md items 1 and 4, since what Finder does was not found";
/// What a job's line says, of several things that are true of it: what counts most first, and last what is not told (0054 section 2).
const JOB_LINE: &[MacosJobLineRule] = &[
    MacosJobLineRule { circumstance: JobCircumstance::CleaningUp, answer: PlanJobLineAnswer::Told, rule: MacosRule::new(
        "macos.job.says-first-that-it-cleans-up",
        "A job that takes back what it made says so before anything else, for there is nothing left to cancel or to answer.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 5; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::ToldToStop, answer: PlanJobLineAnswer::Told, rule: MacosRule::new(
        "macos.job.says-that-it-was-told-to-stop",
        "A job that was told to stop says so whatever else is true of it, for that is what somebody has just asked for.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::AsksSomething, answer: PlanJobLineAnswer::Told, rule: MacosRule::new(
        "macos.job.says-that-it-waits-for-an-answer",
        "A job with an open question says that it waits for an answer before it says why it stands or how far it is, for a person can do something about it.",
        "docs/decisions/0028-answers-to-a-jobs-question.md item 3; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::Queued, answer: PlanJobLineAnswer::Told, rule: MacosRule::new(
        "macos.job.says-why-it-has-not-begun",
        "A job that has not begun says what it waits for.",
        "docs/decisions/0034-listings-and-paused-jobs.md item 6",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::MakesFolders, answer: PlanJobLineAnswer::Told, rule: MacosRule::new(
        "macos.job.counts-folders-while-making-them",
        "While a job does nothing but make folders it says how many there are, and not that it has done no bytes.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 1",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::HasAmounts, answer: PlanJobLineAnswer::Told, rule: MacosRule::new(
        "macos.job.says-how-much-is-done",
        "A job at work of which nothing else is to be said says how much is done, and of how much if that is known.",
        "https://developer.apple.com/design/human-interface-guidelines/progress-indicators",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::StandsStill, answer: PlanJobLineAnswer::PassedOver, rule: MacosRule::new(
        "macos.job.keeps-its-amounts-while-paused",
        "A paused job is not said to be paused: how far it has come stays in its line.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2, by which nothing changes until somebody asks for more",
    ) },
    MacosJobLineRule { circumstance: JobCircumstance::Stalled, answer: PlanJobLineAnswer::PassedOver, rule: MacosRule::new(
        "macos.job.does-not-say-that-it-is-stalled",
        "A job that makes no progress is not said to make none until it is settled what it would say, and how far it has come stays in its line.",
        "docs/decisions/motions/47-what-a-stalled-job-says.md is about it and not ruled",
    ) },
];
const JOB_ROW: MacosRule = MacosRule::new(
    "macos.job.row",
    "A running job has a row with its name, a bar, how much is done and a round button that cancels it, and one that has ended says how until it is closed.",
    "https://developer.apple.com/design/human-interface-guidelines/progress-indicators; what brings a question back is \
     docs/decisions/0028-answers-to-a-jobs-question.md item 3, and what closes it docs/decisions/0033-finished-with-remarks.md section 5",
);
/// "Present a sheet in a reasonable default size … it's a good idea to support resizing"; "the Cancel (or Close) button dismisses a sheet
/// without saving any changes". "Consider letting people select and copy" what is useful (`labels`).
const JOB_REPORT: MacosRule = MacosRule::new(
    "macos.job.report-in-a-sheet",
    "Which things a job did not do as asked is a list in a sheet on the window with its row, grouped by what became of them, and says of each why.",
    "docs/decisions/0033-finished-with-remarks.md section 5; https://developer.apple.com/design/human-interface-guidelines/sheets#macOS",
);
const LEFTOVER: MacosRule = MacosRule::new(
    "macos.job.leftovers-among-the-jobs",
    "Files that an earlier run could not remove are told of in a row among the jobs, and never in an alert.",
    "docs/decisions/0033-finished-with-remarks.md section 6",
);
/// Apple's view for it is SwiftUI's, and only an article has its words: "No results for “Zz”", "Check the spelling or try a new search"
/// (<https://useyourloaf.com/blog/content-unavailable-views/>). What was typed is in the field, so the heading does not repeat it.
const NOTHING_FOUND: MacosRule = MacosRule::new(
    "macos.filter.page-if-nothing-found",
    "A search that finds nothing has a page in place of the list that says so, and not that there is nothing.",
    "https://developer.apple.com/documentation/swiftui/contentunavailableview/search; its words are from an account of it, \
     https://useyourloaf.com/blog/content-unavailable-views/",
);
/// The words are those of any other search. That there may be more is for the notice over the list.
const NOTHING_FOUND_IN_PART: MacosRule = MacosRule::new(
    "macos.filter.says-so-though-not-all-was-read",
    "A search that finds nothing in what was read of a document says so as any other does, so that nobody waits for rows that never come.",
    "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3",
);
/// "Avoid relying solely on color to … communicate essential information" (`color`).
const ROW_IN_DOUBT: MacosRule = MacosRule::new(
    "macos.collection.emblem-if-in-doubt",
    "An item about which the document says two things has an emblem on its icon that says so in words as well.",
    "docs/decisions/0024-contradictory-archives.md item 3; https://developer.apple.com/design/human-interface-guidelines/color",
);
const SPELLED_NAME: MacosRule = MacosRule::new(
    "macos.collection.spells-out-what-is-hidden",
    "The list shows a name as it is, and if something is hidden in it, the tool tip and a screen reader spell it out.",
    "docs/decisions/0071-a-name-that-cannot-be-seen.md sections 2 and 4; that what cannot be seen is to be shown on request and by number or sign: \
     https://www.unicode.org/reports/tr55/#Invisibles",
);
const PROGRESS_WINDOW: MacosRule = MacosRule::new(
    "macos.job.window-without-close-button",
    "Jobs whose document has no window have a small one together, which cannot be closed while one runs.",
    "docs/decisions/0027-jobs-outliving-windows.md items 3 and 4. Its title and width are our own choice",
);
/// "Your app's notifications don't appear when your app is in the front."
const JOB_NOTIFICATION: MacosRule = MacosRule::new(
    "macos.job.notification-when-it-ends",
    "When a job without a window ends and the app is not in front, a notification says how it ended.",
    "https://developer.apple.com/design/human-interface-guidelines/notifications",
);
/// Finder's own has "Keep Both", "Stop" and "Replace", or "Skip" in place of the first, and
/// "Apply to All" (`docs/research/macos.md` §9.3). An alert has three buttons at most, and of
/// many files one is more often skipped than the whole given up.
const NAME_TAKEN: MacosRule = MacosRule::new(
    "macos.job.asks-before-replacing",
    "Before a file is replaced, an alert shows both and offers to skip it, to keep both, or to replace it; Escape leaves the question for later.",
    LEFT_BY_ESCAPE,
);
const NAME_TAKEN_BY_A_FOLDER: MacosRule = MacosRule::new(
    "macos.job.never-replaces-a-folder",
    "If a folder has the name of a file, the alert says so and offers to skip the file or to keep both, and not to replace the folder.",
    "docs/decisions/0008-job-engine.md amendment 60: the folder stays, whatever is answered; what Finder offers there was not found",
);
/// "You might need to present a secure text field to receive a password."
const PASSWORD: MacosRule = MacosRule::new(
    "macos.job.asks-for-password",
    "A password is asked for in an alert with one field; Return unlocks, and Escape goes on without it.",
    ALERTS,
);
const ENTRY_FAILED: MacosRule = MacosRule::new(
    "macos.job.asks-after-a-failure",
    "When one file fails, an alert says why and offers to try again, to skip it, or to stop; Escape leaves the question for later.",
    LEFT_BY_ESCAPE,
);
/// No button is the default for the reason that is given at `QUIT_WITH_JOBS`.
const GO_AHEAD: MacosRule = MacosRule::new(
    "macos.job.asks-before-too-much",
    "Before a job makes folders in bulk that its document does not list, or more than the disk has room for, an alert says the numbers; Escape cancels it, and no button is the default.",
    "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4, and docs/decisions/0051-whose-words-a-job-speaks.md section 2 for the words; https://developer.apple.com/design/human-interface-guidelines/alerts",
);
/// "If there's a destructive action, include a Cancel button"; "if you want to encourage
/// people to read an alert …, avoid making any button the default button."
const QUIT_WITH_JOBS: MacosRule = MacosRule::new(
    "macos.quit.asks-while-a-job-runs",
    "Quitting ends the app, and so it asks first if a job is running that somebody still wants, and no button is the default.",
    "docs/decisions/0027-jobs-outliving-windows.md item 5; https://developer.apple.com/design/human-interface-guidelines/alerts",
);

/// "Use an alert — not a notification — to display an error message" (`notifications`). "In informational alerts only, you can
/// use 'OK' for acceptance"; a title that is no sentence has title-style capitals and no full stop (`alerts`). Three lines are our
/// own choice.
const REFUSAL: MacosRule = MacosRule::new(
    "macos.refusal.alert",
    "What was not done is said at once, on the window it was asked for in or by itself, in one alert with \"OK\"; of many things three are named.",
    "docs/decisions/0030-refusals-nobody-waits-for.md item 4; https://developer.apple.com/design/human-interface-guidelines/alerts and /notifications",
);
/// `NSAlert` offers a sheet or an app-modal dialog, and the second would stop an extraction's question from being answered.
const REFUSAL_WITHOUT_WINDOW: MacosRule = MacosRule::new(
    "macos.refusal.is-a-window",
    "What was not done, asked for from outside the app's windows, is said in a window of its own, which has the keyboard and blocks nothing.",
    "docs/decisions/0039-a-question-without-a-window-on-macos.md items 1 and 6",
);

const QUESTION_WITHOUT_WINDOW: MacosRule = MacosRule::new(
    "macos.job.question-is-a-window",
    "What a job asks whose document has no window is asked in a window of its own, which comes to the front without the keyboard and blocks nothing.",
    "docs/decisions/0039-a-question-without-a-window-on-macos.md items 1, 3 and 6",
);

// ---- settings --------------------------------------------------------------------------

/// "To present a single setting that can be on or off, prefer a checkbox"; "prefer a set of radio buttons to present mutually exclusive
/// options"; a switch is for "settings that you want to emphasize".
const SETTING_ROWS: &[MacosSettingRowRule] = &[
    setting_row(MacosSettingKind::Flag, MacosSettingRow::Checkbox),
    setting_row(MacosSettingKind::Choice, MacosSettingRow::OneOfSeveral),
    setting_row(MacosSettingKind::Number, MacosSettingRow::Stepper),
    setting_row(MacosSettingKind::Directory, MacosSettingRow::Folder),
    setting_row(MacosSettingKind::Text, MacosSettingRow::TextField),
];

const fn setting_row(kind: MacosSettingKind, row: MacosSettingRow) -> MacosSettingRowRule {
    MacosSettingRowRule { kind, row, rule: MacosRule::new(
        "macos.settings.control-by-type",
        "A yes or no is a checkbox, one of up to five is chosen by radio buttons and one of more from a menu, and a number, a text or a folder has AppKit's control for it.",
        "https://developer.apple.com/design/human-interface-guidelines/toggles#macOS",
    ) }
}

/// Nobody of Apple's says what the default is. That it is off is by two accounts: the second of those cited read the key `_FXSortFoldersFirst` on
/// Big Sur to Sonoma. Apple's page is that of macOS 27, as read on 2026-12-27.
///
/// The owner would like it to start as Finder's own preference has it (`_FXSortFoldersFirst` of `com.apple.finder`), "if that can be done" (0019 D17). Whether an app
/// in the sandbox may read that, and whether it means the same as ours, has to be found out on a Mac before M8's settings are built. Until then, and if it cannot be read, it starts off.
const SETTING_ROLES: &[MacosSettingRoleRule] = &[MacosSettingRoleRule {
    role: StandardSettingRole::FoldersBeforeFiles,
    default: Some(ParamConstant::Flag(false)),
    rule: MacosRule::new(
        "macos.setting.folders-before-files",
        "Folders stand among the files, unless somebody has asked to keep them on top.",
        "docs/decisions/0019-owner-directions-2026-12-25.md D17; https://support.apple.com/guide/mac-help/mchlp1745/mac has the option (\"Keep folders on top\", since macOS 10.12), and Apple does not say what the \
         default is; that it is off is by users' accounts: https://osxdaily.com/2018/02/26/keep-folders-on-top-sorting-name-mac-finder/ and \
         https://macos-defaults.com/finder/_fxsortfoldersfirst.html",
    ),
}];

const fn tells(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true }
}

const fn answers_job(answer: MacosJobAnswer, label: &'static str, key: MacosAlertKey) -> MacosAlertButton {
    MacosAlertButton { answer: MacosAlertAnswer::AnswerJob(answer), label: PlanLabel::platform(label), is_destructive: false, key }
}

// ---- the bundle ------------------------------------------------------------------------

/// The names 0006 D4 pins ("Class names and registration").
const RUNTIME_CLASSES: &[MacosRuntimeClassRule] = &[
    class("DiogenesMacosDocument", MacosClassLookup::InfoPlist, MacosRuntimeClassUse::DocumentWindows),
    class("DiogenesMacosDocumentController", MacosClassLookup::Nobody, MacosRuntimeClassUse::DocumentWindows),
    class("DiogenesMacosDocumentWindowController", MacosClassLookup::Nobody, MacosRuntimeClassUse::DocumentWindows),
    class("DiogenesMacosScriptDocument", MacosClassLookup::ScriptingDefinition, MacosRuntimeClassUse::ScriptedDocuments),
    class("DiogenesMacosScriptEntry", MacosClassLookup::ScriptingDefinition, MacosRuntimeClassUse::ScriptedItems),
    class("DiogenesMacosScriptCommand", MacosClassLookup::ScriptingDefinition, MacosRuntimeClassUse::ScriptCommands),
];

const fn class(name: &'static str, looked_up_by: MacosClassLookup, needed_for: MacosRuntimeClassUse) -> MacosRuntimeClassRule {
    MacosRuntimeClassRule { name, looked_up_by, needed_for }
}
