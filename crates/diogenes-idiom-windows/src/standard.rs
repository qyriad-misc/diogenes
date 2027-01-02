//! Windows as it is: every row of [`WindowsIdiomRules::STANDARD`].
//!
//! Microsoft Learn was read on 2026-12-25. Two sets of pages are cited, and they are
//! not equals. The current design guidance (`/windows/apps/`) says what the controls
//! are for. The older "Windows User Experience Guidelines"
//! (`/windows/win32/uxguide/`) say how things are worded and which keys they have;
//! each of its pages begins with the note that it "was created for Windows 7 and has
//! not been updated", though "much of the guidance still applies in principle". It is
//! cited where the current guidance is silent. What was read, and what neither says, is
//! in `docs/research/windows-idiom-rules.md`. **Nobody has seen any of this on
//! Windows.**

use std::borrow::Cow;

use diogenes_plan::windows::{
    WindowsActionEffect, WindowsCatalogCommand, WindowsCollectionExtent, WindowsCommandBarLabels, WindowsEntryFailedPlan, WindowsGoAheadPlan, WindowsGoAheadWords, WindowsFileDialogMode, WindowsFormControl, WindowsGlyph,
    WindowsHousing, WindowsInfoBarSeverity, WindowsJobAnswer, WindowsJobEndingWords, WindowsJobNotificationPlan, WindowsJobPasswordPlan, WindowsJobQuestionLeft, WindowsJobQueuedWords, WindowsJobReportPlan, WindowsJobRowPlan,
    WindowsJobSurface, WindowsKeyChord, WindowsLabelPosition, WindowsLeftoverRowPlan, WindowsNameTakenByAFolderPlan, WindowsNameTakenPlan, WindowsPlanCondition, WindowsProgressFramePlan, WindowsPromptAnswer,
    WindowsPromptButton, WindowsPromptPlan, WindowsQuitQuestionPlan, WindowsRefusalsPlan, WindowsRowInDoubtPlan, WindowsSpelledNamePlan, WindowsSettingsTaken, WindowsVirtualKey,
};
use diogenes_plan::{PlanCasing, PlanJobLineAnswer, PlanJobLineOrder, PlanLabel, PlanMessage, PlanMessageText, PlannedSortOffer, PlannedWidthMemory};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{CellValueType, DocumentWindowSharing, JobCircumstance, ParamConstant};

use crate::rules::*;

const COMMAND_BAR: &str = "https://learn.microsoft.com/windows/apps/develop/ui/controls/command-bar";
const FLYOUT: &str = "https://learn.microsoft.com/windows/apps/develop/ui/controls/command-bar-flyout";
const DIALOGS: &str = "https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs";
const ACCESS_KEYS: &str = "https://learn.microsoft.com/windows/apps/develop/input/access-keys";
const ACCELERATORS: &str = "https://learn.microsoft.com/windows/apps/develop/input/keyboard-accelerators";
const SETTINGS: &str = "https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings";
const COMMANDING: &str = "https://learn.microsoft.com/windows/apps/design/basics/commanding-basics";
const MENUS: &str = "https://learn.microsoft.com/windows/win32/uxguide/cmd-menus";
const STANDARD_MENUS: &str = "https://learn.microsoft.com/windows/win32/uxguide/cmd-menus#standard-menus";
const KEYBOARD: &str = "https://learn.microsoft.com/windows/win32/uxguide/inter-keyboard";
const LIST_VIEWS: &str = "https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views";
const COMMON_DIALOGS: &str = "https://learn.microsoft.com/windows/win32/uxguide/win-common-dlg";
const SYSTEM_KEYS: &str = "https://support.microsoft.com/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec";
const PROGRESS_DIALOGS: &str = "https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box#progress-dialogs";
const PROMPTS: &str = "docs/decisions/0005-windows-frontend.md D6.2";

/// A limitation, and it says so (0021 Deferred 1).
const ONE_DOCUMENT_FOR_NOW: WindowsRule = WindowsRule::new(
    "windows.window.one-document-for-now",
    "Every document has a window of its own for now, because tabs, in which File Explorer browses archives, are not shown to work in our kind of \
     window.",
    "docs/decisions/0021-windows-tabs-documents.md Deferred 1: a limitation of ours and not Windows' way, until a spike shows a TabView in the \
     frame of 0005",
);

impl WindowsIdiomRules {
    /// Windows as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        named_action: WindowsRule::new(
            "windows.action.named",
            "An action the app names itself has the app's words, the glyph of its intent, and the shortcut its author wished for if that is free.",
            COMMAND_BAR,
        ),
        glyphs: Cow::Borrowed(GLYPHS),
        taken_shortcuts: WindowsTakenShortcutsRule {
            taken: Cow::Borrowed(TAKEN),
            // "Don't assign different meanings to well-known shortcut keys." Nor is another
            // found for it: access keys "are the way to provide keyboard access to all
            // commands", and every command has one here.
            rule: WindowsRule::new(
                "windows.action.shortcut-is-taken",
                "A shortcut that means something else in every Windows app is not given to an action of the app's own, which is left with its access key.",
                KEYBOARD,
            ),
        },
        // "Don't use Alt+alphanumeric key combinations for shortcut keys. Such shortcut
        // keys may conflict with access keys." Nor Ctrl+Alt, which is AltGr.
        no_alt_shortcuts: WindowsRule::new(
            "windows.action.no-alt-shortcuts",
            "No shortcut that an app names uses Alt, because Alt with a letter is for access keys, and with Ctrl it is AltGr; Windows' own do, such as Alt+Enter and Alt+Shift+P.",
            KEYBOARD,
        ),
        text_input: WindowsChordListRule {
            chords: Cow::Borrowed(TEXT_INPUT),
            // "When a TextBox has focus, the Control+C accelerator only copies the
            // currently selected text (app-defined accelerators are ignored)."
            rule: WindowsRule::new(
                "windows.action.text-fields-come-first",
                "While somebody types, a key that means something in a text field does that and not what the app has it for.",
                ACCELERATORS,
            ),
        },
        catalog: Cow::Borrowed(CATALOG),
        wording: WindowsWordingRules {
            // "Use sentence-style capitalization."
            labels: (PlanCasing::Sentence, WindowsRule::new(
                "windows.wording.sentence-style",
                "Commands, headings and labels are written like this.",
                MENUS,
            )),
            // "Capitalize the start of every string of text in your app: the start of
            // every sentence, label, and title."
            nouns_alone: (
                PlanCasing::Title,
                WindowsRule::new(
                    "windows.wording.nouns-begin-with-a-capital",
                    "A noun by itself, such as a menu's title, begins with a capital.",
                    "https://learn.microsoft.com/windows/apps/design/style/writing-style",
                ),
            ),
            // "Indicate a command that needs additional information (including a
            // confirmation) by adding an ellipsis at the end of the label."
            ellipsis: WindowsRule::new(
                "windows.wording.ellipsis-if-it-asks",
                "A command ends in \"…\" if it needs an answer or a confirmation before it does anything.",
                MENUS,
            ),
            // "Indicate what the operation is doing with a label that starts with a verb
            // (gerund form) and ends with an ellipsis."
            activity_ellipsis: WindowsRule::new(
                "windows.wording.activity-ends-in-an-ellipsis",
                "What a job is doing ends in \"…\" while it does it.",
                "https://learn.microsoft.com/windows/win32/uxguide/ctrl-status-bars",
            ),
            access_keys: WindowsRule::new(
                "windows.wording.access-keys",
                "Everything that can be invoked has a letter, and no two on one surface the same.",
                ACCESS_KEYS,
            ),
        },

        // "You should add commands in order of their importance so that the most
        // important commands are always visible."
        command_bar: Cow::Borrowed(COMMAND_BAR_PROMINENCE),
        // "On larger windows, consider moving labels to the right of app bar button
        // icons to improve legibility."
        command_bar_labels: (WindowsCommandBarLabels::Right, WindowsRule::new(
            "windows.command-bar.labels-right",
            "The command bar has its words to the right of the glyphs, where they can always be read.",
            COMMAND_BAR,
        )),
        // "The app bar button controls are characterized by an icon and text label."
        command_bar_glyphs: WindowsRule::new(
            "windows.command-bar.needs-a-glyph",
            "What has no glyph is in the overflow and not in the bar itself.",
            COMMAND_BAR,
        ),
        // A picture that is there twice says nothing, and "consider moving labels to the right
        // of app bar button icons to improve legibility" is what the words are for. File
        // Explorer writes "Extract all" beside its glyph, as remembered.
        command_bar_twins: WindowsRule::new(
            "windows.command-bar.one-glyph-once-without-words",
            "An action that would be only a glyph in the command bar, and one that is there already, has its words beside it too.",
            COMMAND_BAR,
        ),
        // "Place the settings entry point as one of the last items in the 'More'
        // overflow menu." That is all the page says for this rule. It wants About to be
        // a section at the bottom of the settings page, which an app without settings
        // does not have, and is silent about Exit, which is the last item of a File menu.
        overflow_tail: WindowsTailRule {
            sections: Cow::Borrowed(&[
                &[StandardActionRole::Preferences, StandardActionRole::Help, StandardActionRole::About],
                &[StandardActionRole::Quit],
            ]),
            rule: WindowsRule::new(
                "windows.command-bar.standard-commands-last",
                "Settings, Help, About and Exit end the overflow, in that order.",
                "no source found; the guidance puts Settings there, wants About inside the settings page, and has no place for Exit or Help. \
                 That they follow Settings is our own choice: \
                 https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings",
            ),
        },
        // The caption has a Close button, and the search box is there to be clicked.
        keys_only: WindowsRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Close, StandardActionRole::Find]),
            rule: WindowsRule::new(
                "windows.command-bar.no-button-for-what-has-a-control",
                "Close and Find have keys and no button: the window has a Close button, and the search box is there to be clicked.",
                "https://learn.microsoft.com/windows/win32/uxguide/win-window-mgt",
            ),
        },
        selection_in_flyout_only: WindowsRule::new(
            "windows.command-bar.leaves-item-commands-to-the-flyout",
            "What is done to an item and is not prominent is only in the item's context menu.",
            "https://learn.microsoft.com/windows/apps/develop/ui/controls/collection-commanding",
        ),

        classic_menus: Cow::Borrowed(CLASSIC_MENUS),
        groups: Cow::Borrowed(GROUPS),
        // Two menus of one title would be worse than one with both things in it; and
        // "avoid menu categories with only one or two menu items".
        menu_title_is_taken: WindowsRule::new(
            "windows.classic-menu.own-title-is-taken",
            "A group whose classic menu would be called like a standard one joins that menu.",
            MENUS,
        ),

        // "In general, you should make all commands for an item available in the item's
        // context menu." Opening is one, and "display the default command … [as] the
        // first menu item" (`cmd-menus`).
        flyout: WindowsRule::new(
            "windows.flyout.everything-that-can-be-done",
            "All that can be done to an item is in its context menu, opening it first and what destroys it last.",
            "https://learn.microsoft.com/windows/apps/develop/ui/controls/collection-commanding",
        ),
        // "Common commands (such as Copy, Cut, Paste, Delete, Share …) … shown as a
        // single, horizontal row."
        flyout_icon_row: WindowsRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Cut, StandardActionRole::Copy, StandardActionRole::Paste, StandardActionRole::Rename, StandardActionRole::Delete]),
            rule: WindowsRule::new(
                "windows.flyout.common-commands-in-the-icon-row",
                "Cut, Copy, Paste, Rename and Delete are a row of glyphs at the top of a context menu.",
                FLYOUT,
            ),
        },
        flyout_last: WindowsRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Properties]),
            rule: WindowsRule::new(
                "windows.flyout.properties-last",
                "Properties ends a context menu.",
                MENUS,
            ),
        },

        // "Optimize resizable window layouts for an effective resolution of 1024x768
        // pixels": it fits in that, taskbar included.
        browser_frame: WindowsFrameRule {
            width: 960,
            height: 600,
            rule: WindowsRule::new(
                "windows.frame.browser",
                "The main window at first fits on the smallest screen it has to be good on.",
                "https://learn.microsoft.com/windows/win32/uxguide/win-window-mgt",
            ),
        },
        fact_sheet_frame: WindowsFrameRule {
            width: 400,
            height: 480,
            rule: WindowsRule::new(
                "windows.frame.fact-sheet",
                "Facts about one thing are in a small window without commands.",
                "docs/decisions/0005-windows-frontend.md D6.3. The size is our own choice",
            ),
        },
        // "For a single object, use '[object name] Properties.'"; "don't use hyphens". The page wants title-style capitals there.
        properties_caption: ("{document} Properties", WindowsRule::new(
            "windows.frame.properties-say-of-what",
            "The window that Properties brings up is called after the document it is about.",
            "https://learn.microsoft.com/windows/win32/uxguide/win-property-win (\"Property sheet titles\")",
        )),
        housing: Cow::Borrowed(&[
            WindowsHousingRule { sharing: DocumentWindowSharing::MayShare, housing: WindowsHousing::OneDocument, rule: ONE_DOCUMENT_FOR_NOW },
            WindowsHousingRule { sharing: DocumentWindowSharing::KeepApart, housing: WindowsHousing::OneDocument, rule: ONE_DOCUMENT_FOR_NOW },
        ]),
        bands: WindowsRule::new(
            "windows.frame.bands",
            "A main window is a stack of three: commands, the list, and a status line.",
            "docs/decisions/0005-windows-frontend.md D5",
        ),
        // The shell's own string for this: "3 items, 1 item selected"; and
        // `System.StatusBarSelectedItemCount` is "the count of selected items in the view
        // and the estimated total size".
        status: WindowsStatusRule {
            items: ("{count} item", "{count} items"),
            selected: ("{count} item selected", "{count} items selected"),
            rule: WindowsRule::new(
                "windows.status.items-and-selected",
                "The status line counts the items and the selected ones, and adds up the size of the selection.",
                "https://learn.microsoft.com/windows/win32/properties/props-system-statusbarselecteditemcount: \"The count of selected items in the view and the estimated total size\"; \
                 how File Explorer words the count of all is not written down there",
            ),
        },
        empty_start: WindowsRule::new(
            "windows.start.browser-with-placeholder",
            "Started with nothing to open, the app shows its main window with the page for that.",
            "no source found; Microsoft's pages say nothing of it. An app without a frame has no taskbar button and so is not there, \
             and Photos, Paint and Notepad all start with a frame, as remembered and not looked at",
        ),

        collection: WindowsRule::new(
            "windows.collection.details-view",
            "A list of things with facts about them is the details view of a standard list.",
            "docs/decisions/0005-windows-frontend.md D4",
        ),
        hierarchy: WindowsHierarchyRule {
            shows: WindowsCollectionExtent::OneFolder,
            rule: WindowsRule::new(
                "windows.collection.one-folder-at-a-time",
                "A list with folders shows what is in one folder, and goes into others.",
                "docs/decisions/0005-windows-frontend.md D4",
            ),
        },
        // File Explorer's own words, by those who ask why they see them. The control has a place for them.
        empty_folder: ("This folder is empty.", WindowsRule::new(
            "windows.collection.says-that-a-folder-is-empty",
            "A folder with nothing in it says so in the middle of the list.",
            "https://learn.microsoft.com/windows/win32/controls/lvn-getemptymarkup for the place; the words are File Explorer's, by an account: \
             https://learn.microsoft.com/answers/questions/5923541/this-folder-is-empty",
        )),
        not_all_was_read: WindowsRule::new(
            "windows.collection.leaves-an-unread-rest-to-its-notice",
            "A list with nothing in it because its document was not read to its end says nothing itself, for the info bar over it says that.",
            "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3; Deferred 3 there is about a listing that somebody stopped, for which none speaks",
        ),
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        sorting: WindowsSortingRule {
            offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
            menu: WindowsMenuWords { words: "Sort", access_key: 'S', glyph: Some('\u{E8CB}') }, // Sort
            ascending: "Ascending",
            descending: "Descending",
            rule: WindowsRule::new(
                "windows.collection.sort-by-command",
                "What a click on a column's header does, a menu on the command bar does too, for the columns that are there and the one that the list is sorted by, \
                 whose order stays when it is put away.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; \"provide another keyboard-accessible way to sort, such as a \
                 menu\": https://learn.microsoft.com/windows/apps/develop/ui/controls/table-view#accessibility-and-keyboard-support; \
                 what File Explorer does when the sorted column is put away has not been seen: docs/decisions/0063-sorted-by-a-column-that-is-put-away.md",
            ),
        },
        column_choice: WindowsColumnChoiceRule {
            menu: WindowsMenuWords { words: "Columns", access_key: 'C', glyph: None },
            rule: WindowsRule::new(
                "windows.collection.columns-by-command",
                "Columns are shown and put away in a menu of the command bar's overflow too, each with a check mark.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; \"allow users to add and remove columns\": \
                 https://learn.microsoft.com/windows/win32/uxguide/ctrl-list-views",
            ),
        },
        column_memory: WindowsColumnMemoryRule {
            widths: PlannedWidthMemory::Kept,
            reset: "Reset columns",
            rule: WindowsRule::new(
                "windows.collection.columns-remembered",
                "A new window has the columns that were chosen last, in their order and as wide as they were, until they are reset.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 4",
            ),
        },
        // "Choose default column widths appropriate for the longest data."
        column_width: WindowsRule::new(
            "windows.column.width-by-value",
            "A column is as wide as the longest usual value of its kind.",
            LIST_VIEWS,
        ),
        location: WindowsRule::new(
            "windows.part.location",
            "Where in the folders one is shows as a path, if there are folders to go into.",
            "https://learn.microsoft.com/windows/apps/develop/ui/controls/breadcrumbbar",
        ),
        filter: WindowsFilterRule {
            ignoring_case: true,
            // Accents do not count there either, which our filter has no word for: 0047 item 9 is about case alone.
            case: WindowsRule::new(
                "windows.filter.ignores-case",
                "What is typed is found whether or not it has the same capitals.",
                "https://learn.microsoft.com/windows/win32/search/-search-3x-advancedquerysyntax (\"AQS is not case sensitive\", of what is typed into File \
                 Explorer's search box), as read on 2026-12-27",
            ),
            nothing_found: ("No items match your search.", WindowsRule::new(
                "windows.filter.list-says-if-nothing-found",
                "A search that finds nothing says so in the middle of the list, and not that the folder is empty.",
                "https://learn.microsoft.com/windows/win32/controls/lvn-getemptymarkup for the place; the words are File Explorer's, as remembered and by \
                 accounts, such as https://windowsreport.com/no-items-match-your-search-windows-10/",
            )),
            // The same words. That there may be more is for the info bar over the list.
            nothing_found_in_what_was_read: ("No items match your search.", WindowsRule::new(
                "windows.filter.says-so-though-not-all-was-read",
                "A search that finds nothing in what was read of a document says so as any other does, so that nobody waits for rows that never come.",
                "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3",
            )),
            rule: WindowsRule::new(
                "windows.part.filter",
                "A list is narrowed with a search box.",
                "https://learn.microsoft.com/windows/apps/develop/ui/controls/auto-suggest-box",
            ),
        },
        detail_in_browser: WindowsPaneRule {
            // One account has File Explorer's hidden until somebody asks for it: https://www.elevenforum.com/t/show-or-hide-details-pane-in-file-explorer-in-windows-11.1774/.
            shown_at_first: false,
            // The words of the status band, as Explorer has them there too.
            several_selected: "{count} items selected",
            shown_when: WindowsPlanCondition::FrameAtLeast { epx: 800 },
            rule: WindowsRule::new(
                "windows.part.detail-in-browser",
                "Facts about the selection are in a pane beside the list, if the window is wide enough.",
                "no source found; follows File Explorer's details pane, as remembered. The width is our own choice",
            ),
        },
        detail_in_fact_sheet: WindowsRule::new(
            "windows.part.detail-in-fact-sheet",
            "Facts in a window of their own are rows of a name and a value.",
            "docs/decisions/0005-windows-frontend.md D6.3",
        ),
        // "Avoid presenting empty list views … initialize the list with instructions."
        placeholder: WindowsRule::new(
            "windows.part.placeholder",
            "In place of an empty list stand a glyph, a heading and an explanation.",
            LIST_VIEWS,
        ),
        placeholder_way_out: WindowsRule::new(
            "windows.placeholder.way-out-accented",
            "The button on such a page has the accent colour.",
            "no source found; the accent is what a dialog's default button has (dialogs, \"DefaultButton\"), and this is the only thing to do on the page",
        ),
        // "InfoBar … for displaying app-wide status messages to users that are highly visible yet non-intrusive". A `ContentDialog` is for what must be read before
        // going on, and here one can go on (0020 "Why").
        unreadable: WindowsRule::new(
            "windows.part.unreadable",
            "A document that cannot be read is told of in an info bar over the empty list, with a button that leads out.",
            "docs/decisions/0020-realiser-gaps-gnome.md item 1; https://learn.microsoft.com/windows/apps/develop/ui/controls/infobar",
        ),
        way_past: WindowsRule::new(
            "windows.part.way-past-takes-the-button",
            "What someone who knows better can do about it takes the place of that button, since opening another is on the command bar.",
            "docs/decisions/0024-contradictory-archives.md item 3",
        ),
        in_doubt: WindowsRule::new(
            "windows.part.in-doubt",
            "That other apps may show something else is a warning in an info bar for as long as the document is open.",
            "docs/decisions/0024-contradictory-archives.md item 3",
        ),
        row_in_doubt: WindowsNodeRule { rule: ROW_IN_DOUBT, node: WindowsRowInDoubtPlan {
            glyph: WindowsGlyph('\u{E7BA}'), // Warning
            description: tells("This item is described in two different ways."),
            because: ROW_IN_DOUBT.because(),
        } },
        spelled_name: WindowsNodeRule { rule: SPELLED_NAME, node: WindowsSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: SPELLED_NAME.because(),
        } },
        // "If the notification is required to be in view until the status is resolved …
        // set the IsClosable property to false."
        notice: WindowsNoticeRule {
            severity: WindowsInfoBarSeverity::Informational,
            closable: false,
            rule: WindowsRule::new(
                "windows.part.notice",
                "A lasting condition is an info bar, and stays for as long as it is true.",
                "https://learn.microsoft.com/windows/apps/develop/ui/controls/infobar",
            ),
        },

        gathering: Cow::Borrowed(GATHERING),
        open_lists_documents: WindowsRule::new(
            "windows.gather.open-lists-documents",
            "The dialog of \"Open\" lists the documents the app opens, and any other lists every file.",
            COMMON_DIALOGS,
        ),
        consequences: Cow::Borrowed(CONSEQUENCES),
        choices: Cow::Borrowed(CHOICES),
        // "The 'do it' action button(s) should appear as the leftmost buttons. The safe,
        // nondestructive action should appear as the rightmost button."
        question: WindowsRule::new(
            "windows.question.button-roles",
            "In a question, what does it is on the left and what is safe is on the right.",
            DIALOGS,
        ),

        jobs: WindowsJobRule {
            with_frame: Cow::Borrowed(&[WindowsJobSurface::StatusBand, WindowsJobSurface::TaskbarProgress]),
            without_frame: Cow::Borrowed(&[WindowsJobSurface::ProgressFrame, WindowsJobSurface::AppNotification]),
            rule: WindowsRule::new(
                "windows.job.status-else-progress-frame",
                "A running job shows in the status line and on the taskbar button, or in a small window if its document has none.",
                "docs/decisions/0005-windows-frontend.md D6.6",
            ),
            // "For progress dialogs, use a gerund phrase briefly explaining the operation in
            // progress, ending with an ellipsis."
            words: WindowsJobWordsRule {
                one: "{activity} “{worked_on}”",
                several: "{count} operations in progress",
                waiting: "Waiting for an answer",
                rule: WindowsRule::new(
                    "windows.job.says-what-and-of-what",
                    "A job is called by what it does and what it does it to, wherever it shows.",
                    PROGRESS_DIALOGS,
                ),
            },
            ended: WindowsJobEndingWords {
                completed: PlanLabel::platform("{activity} “{worked_on}” has finished"),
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
                cancelled: PlanLabel::platform("{activity} “{worked_on}” was cancelled"),
                failed: PlanLabel::platform("{activity} “{worked_on}” has failed"),
            },
            line: Cow::Borrowed(JOB_LINE),
            row: WindowsNodeRule { rule: JOB_ROW, node: WindowsJobRowPlan {
                line: PlanJobLineOrder::NO_STEPS,
                queued: WindowsJobQueuedWords {
                    at_once: PlanLabel::platform("Waiting for other tasks"),
                    same_device: PlanLabel::platform("Waiting for another task on the same drive"),
                    unfinished: PlanLabel::platform("Waiting for tasks that are paused or need attention"),
                },
                of_a_known_total: PlanLabel::platform("{done} of {total}"),
                of_an_unknown_total: PlanLabel::platform("{done}"),
                making_folders: PlanLabel::platform("Making folders: {done} of {total}"),
                making_folders_of_an_unknown_total: PlanLabel::platform("Making folders: {done}"),
                cancelling: PlanLabel::platform("Cancelling…"),
                cleaning_up: PlanLabel::platform("Cleaning up…"),
                cancel_glyph: WindowsGlyph('\u{E711}'), // Cancel
                cancel: PlanLabel::platform("Cancel"),
                answer: PlanLabel::platform("Answer").with_ellipsis(),
                // "This doesn't mean you should use an ellipsis whenever an action displays another window": it asks for nothing (`cmd-menus`).
                details: PlanLabel::platform("Details"),
                close_glyph: WindowsGlyph('\u{E8BB}'), // ChromeClose
                close: PlanLabel::platform("Close"),
                because: JOB_ROW.because(),
            } },
            report: WindowsNodeRule { rule: JOB_REPORT, node: WindowsJobReportPlan {
                heading: PlanLabel::platform("Not everything in “{worked_on}” is as you asked"),
                // A little wider than the progress frame, which may own it.
                width: 520,
                height: 420,
                now_called: tells("It is now “{name}”."),
                not_named_one: tells("One more is not named here."),
                not_named_many: tells("{count} more are not named here."),
                close: PlanLabel::platform("Close"),
                because: JOB_REPORT.because(),
            } },
            leftover: WindowsNodeRule { rule: LEFTOVER, node: WindowsLeftoverRowPlan {
                heading: PlanLabel::platform("Unfinished files left behind"),
                will_try_again: tells("The app will try again when it next starts."),
                folder_not_there: tells("The disk may not be connected. The app will try again when it next starts."),
                given_up: tells("If these folders come back, remove what is in them yourself."),
                // The words of Edge's list of downloads, as remembered.
                show_in_folder: PlanLabel::platform("Show in folder"),
                because: LEFTOVER.because(),
            } },
            progress_frame: WindowsNodeRule { rule: PROGRESS_FRAME, node: WindowsProgressFramePlan {
                caption_of_a_known_total: PlanLabel::platform("{percent}% complete"),
                width: 440,
                close: PlanLabel::platform("Close"),
                because: PROGRESS_FRAME.because(),
            } },
            notification: WindowsNodeRule { rule: JOB_NOTIFICATION, node: WindowsJobNotificationPlan { because: JOB_NOTIFICATION.because() } },
        },
        job_questions: WindowsJobQuestionRules {
            name_taken: WindowsNodeRule { rule: NAME_TAKEN, node: WindowsNameTakenPlan {
                prompt: WindowsPromptPlan {
                    heading: PlanLabel::platform("Replace “{name}”?"),
                    body: Some(tells("Something with this name is already in “{destination}”. Replacing it deletes what is there now.")),
                    buttons: Cow::Borrowed(&[
                        answers_job(WindowsJobAnswer::Replace, "Replace", 'R', PressedBy::Nothing),
                        answers_job(WindowsJobAnswer::KeepBoth, "Keep both", 'K', PressedBy::Nothing),
                        answers_job(WindowsJobAnswer::Skip, "Skip", 'S', PressedBy::Enter),
                    ]),
                },
                about: PlanLabel::platform("{activity} “{worked_on}”"),
                left: WindowsJobQuestionLeft::SetsAside,
                existing: PlanLabel::platform("Already there"),
                incoming: PlanLabel::platform("New"),
                size: PlanLabel::platform("Size: {size}"),
                modified: PlanLabel::platform("Date modified: {modified}"),
                for_all: PlanLabel::platform("Do this for every name that is taken").with_access_key('D'),
                because: NAME_TAKEN.because(),
            } },
            name_taken_by_a_folder: WindowsNodeRule { rule: NAME_TAKEN_BY_A_FOLDER, node: WindowsNameTakenByAFolderPlan {
                prompt: WindowsPromptPlan {
                    heading: PlanLabel::platform("“{name}” is a folder"),
                    body: Some(tells("A folder with this name is already in “{destination}”. It stays as it is.")),
                    buttons: Cow::Borrowed(&[
                        answers_job(WindowsJobAnswer::KeepBoth, "Keep both", 'K', PressedBy::Nothing),
                        answers_job(WindowsJobAnswer::Skip, "Skip", 'S', PressedBy::Enter),
                    ]),
                },
                because: NAME_TAKEN_BY_A_FOLDER.because(),
            } },
            password: WindowsNodeRule { rule: PASSWORD, node: WindowsJobPasswordPlan {
                prompt: WindowsPromptPlan {
                    heading: PlanLabel::platform("Enter the password for “{locked}”"),
                    body: None,
                    buttons: Cow::Borrowed(&[
                        answers_job(WindowsJobAnswer::Unlock, "Unlock", 'U', PressedBy::Enter),
                        // Not "Cancel": the job goes on with what is not locked.
                        answers_job(WindowsJobAnswer::KeepLocked, "Keep locked", 'K', PressedBy::Escape),
                    ]),
                },
                left: WindowsJobQuestionLeft::PressesItsButton,
                after_a_wrong_one: tells("The last password didn't open it. Try another one."),
                field: PlanLabel::platform("Password").with_access_key('P'),
                because: PASSWORD.because(),
            } },
            entry_failed: WindowsNodeRule { rule: ENTRY_FAILED, node: WindowsEntryFailedPlan {
                prompt: WindowsPromptPlan {
                    heading: PlanLabel::platform("There is a problem with “{item}”"),
                    body: None,
                    buttons: Cow::Borrowed(&[
                        answers_job(WindowsJobAnswer::TryAgain, "Try again", 'T', PressedBy::Nothing),
                        answers_job(WindowsJobAnswer::StopJob, "Stop", 'O', PressedBy::Nothing),
                        answers_job(WindowsJobAnswer::Skip, "Skip", 'S', PressedBy::Enter),
                    ]),
                },
                left: WindowsJobQuestionLeft::SetsAside,
                for_all: PlanLabel::platform("Do this for every later problem").with_access_key('D'),
                because: ENTRY_FAILED.because(),
            } },
            go_ahead: WindowsNodeRule { rule: GO_AHEAD, node: WindowsGoAheadPlan {
                prompt: WindowsPromptPlan {
                    heading: PlanLabel::platform("Make {folders} folders?"),
                    body: Some(tells("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    buttons: Cow::Borrowed(&[
                        WindowsPromptButton {
                            answer: WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::GoAhead),
                            label: PlanLabel::platform("{go_on}"),
                            is_default: false,
                            is_cancel: false,
                        },
                        // Enter too: the question comes a moment after a gesture.
                        WindowsPromptButton {
                            answer: WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::StopJob),
                            label: PlanLabel::platform("Cancel"),
                            is_default: true,
                            is_cancel: true,
                        },
                    ]),
                },
                about: PlanLabel::platform("{activity} “{worked_on}”"),
                body_of_one: tells("One item from “{worked_on}” makes {folders} folders that it does not list. Removing so many can take a long time."),
                left: WindowsJobQuestionLeft::PressesItsButton,
                so_far: WindowsGoAheadWords {
                    heading: PlanLabel::platform("Make more than {folders} folders?"),
                    body: tells("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."),
                    body_of_one: Some(tells("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list. Removing so many can take a long time.")),
                },
                lacks_bytes: WindowsGoAheadWords {
                    heading: PlanLabel::platform("Not enough space"),
                    body: tells("This takes {needed}, and “{destination}” has {free} free."),
                    body_of_one: None,
                },
                lacks_files: WindowsGoAheadWords {
                    heading: PlanLabel::platform("Too many files for the disk"),
                    body: tells("This makes {needed} files and folders, and “{destination}” has room for {free} more."),
                    body_of_one: Some(tells("This makes one file or folder, and “{destination}” has room for {free} more.")),
                },
                because: GO_AHEAD.because(),
            } },
        },
        quit_with_jobs: WindowsNodeRule { rule: QUIT_WITH_JOBS, node: WindowsQuitQuestionPlan {
            prompt: WindowsPromptPlan {
                heading: PlanLabel::platform("{app} still has an operation in progress"),
                body: Some(tells("What isn't finished is lost if it exits now.")),
                buttons: Cow::Borrowed(&[
                    WindowsPromptButton {
                        answer: WindowsPromptAnswer::Proceed,
                        label: PlanLabel::platform("Stop and exit").with_access_key('S'),
                        is_default: false,
                        is_cancel: false,
                    },
                    WindowsPromptButton { answer: WindowsPromptAnswer::Dismiss, label: PlanLabel::platform("Cancel"), is_default: true, is_cancel: true },
                ]),
            },
            about: PlanLabel::platform("{activity} “{worked_on}”"),
            of_several: PlanLabel::platform("{app} still has {count} operations in progress"),
            because: QUIT_WITH_JOBS.because(),
        } },
        refusals: WindowsNodeRule { rule: REFUSAL, node: WindowsRefusalsPlan {
            one: PlanLabel::platform("{activity} “{worked_on}” has failed"),
            same_operation: PlanLabel::platform("{activity} has failed"),
            settings_not_saved: PlanLabel::platform("Settings not saved"),
            other: PlanLabel::platform("This was not done"),
            line: PlanLabel::platform("“{name}”: {message}"),
            lines: 3,
            more: tells("And {count} more."),
            mistake: tells("This app was asked for something that it cannot do. That is a mistake in the app and not in what you did. Its log says more."),
            close: PlanLabel::platform("Close"),
            because: REFUSAL.because(),
        } },
        settings: WindowsSettingsRule {
            taken: WindowsSettingsTaken::AtOnce,
            // Our own numbers: three rows and their descriptions, and as wide as a card needs.
            width: 720,
            height: 480,
            column_width: 1000,
            // Windows Settings has "Some of these settings are managed by your organization" over a page, by the accounts of those who meet it
            // (https://learn.microsoft.com/answers/a/8038093). Here it is about one row: "add a descriptive message if one of the controls is disabled".
            locked: tells("This setting is managed by your organization."),
            no_storage: tells("Settings can't be changed now, because they can't be saved."),
            folder: ("Choose folder", "None"),
            rule: WindowsRule::new(
                "windows.settings.page-of-cards",
                "Settings are rows in one column of a window of their own, and each holds as soon as it is changed.",
                SETTINGS,
            ),
        },
        setting_rows: Cow::Borrowed(SETTING_ROWS),
        setting_roles: Cow::Borrowed(SETTING_ROLES),
        setting_default_as_declared: WindowsRule::new(
            "windows.setting.default-as-declared",
            "A setting is what the app says it is until somebody sets it, if it stands for no habit of the platform's.",
            "docs/decisions/0048-defaults-and-the-platform.md section 3",
        ),
        automation: WindowsRule::new(
            "windows.automation.dispids-in-order",
            "Scripts reach the app as \"<Name>.Application\", where an operation is a method, numbered in the app's order.",
            "docs/decisions/0005-windows-frontend.md D9",
        ),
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

/// This one is also the order of the buttons, from the left.
const fn place_of_choice(role: QuestionChoiceRole) -> usize {
    match role {
        QuestionChoiceRole::Proceed => 0,
        QuestionChoiceRole::Alternative => 1,
        QuestionChoiceRole::ProceedDestructively => 2,
        QuestionChoiceRole::Decline => 3,
        QuestionChoiceRole::Cancel => 4,
    }
}

const fn place_of_asked(asked: WindowsAskedValue) -> usize {
    match asked {
        WindowsAskedValue::ExistingFile => 0,
        WindowsAskedValue::ExistingFiles => 1,
        WindowsAskedValue::DestinationDirectory => 2,
        WindowsAskedValue::NewFile => 3,
        WindowsAskedValue::Entries => 4,
        WindowsAskedValue::Flag => 5,
        WindowsAskedValue::Choice => 6,
        WindowsAskedValue::Number => 7,
        WindowsAskedValue::Text => 8,
        WindowsAskedValue::Secret => 9,
    }
}

const fn place_of_setting(role: StandardSettingRole) -> usize {
    match role {
        StandardSettingRole::FoldersBeforeFiles => 0,
    }
}

const fn place_of_setting_kind(kind: WindowsSettingKind) -> usize {
    match kind {
        WindowsSettingKind::Flag => 0,
        WindowsSettingKind::Choice => 1,
        WindowsSettingKind::Number => 2,
        WindowsSettingKind::Directory => 3,
        WindowsSettingKind::Text => 4,
    }
}

const fn place_of_command(command: WindowsCatalogCommand) -> usize {
    match command {
        WindowsCatalogCommand::NewWindow => 0,
        WindowsCatalogCommand::ToggleDetailsPane => 1,
        // Made of the columns that are declared, by the rules for them.
        WindowsCatalogCommand::SortBy(..) | WindowsCatalogCommand::SortDirection(..) | WindowsCatalogCommand::ShowColumn(..) | WindowsCatalogCommand::ResetColumns(_) => usize::MAX,
    }
}

/// In the order of the menu bar.
const fn place_of_menu(menu: WindowsStandardMenu) -> usize {
    match menu {
        WindowsStandardMenu::File => 0,
        WindowsStandardMenu::Edit => 1,
        WindowsStandardMenu::View => 2,
        WindowsStandardMenu::Tools => 3,
        WindowsStandardMenu::Help => 4,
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
    GLYPHS, intent at place_of_intent, 8 rows;
    CLASSIC_MENUS, menu at place_of_menu, 5 rows;
    GROUPS, about at place_of_subject, 7 rows;
    COLUMNS, standing at place_of_standing, 3 rows;
    COLUMN_WIDTHS, value at place_of_value, 7 rows;
    CHOICES, role at place_of_choice, 5 rows;
    GATHERING, asked at place_of_asked, 10 rows;
    COMMAND_BAR_PROMINENCE, prominence at place_of_prominence, 3 rows;
    CONSEQUENCES, reversal at place_of_reversal, 2 rows;
    CATALOG, command at place_of_command, 2 rows;
    SETTING_ROLES, role at place_of_setting, 1 rows;
    SETTING_ROWS, kind at place_of_setting_kind, 5 rows;
}

// ---- keys -----------------------------------------------------------------------------

const fn plain(key: WindowsVirtualKey) -> WindowsKeyChord {
    WindowsKeyChord { control: false, shift: false, alt: false, key }
}

const fn control(letter: char) -> WindowsKeyChord {
    WindowsKeyChord { control: true, ..plain(WindowsVirtualKey::character(letter)) }
}

const fn control_shift(letter: char) -> WindowsKeyChord {
    WindowsKeyChord { shift: true, ..control(letter) }
}

const fn function(number: u16) -> WindowsVirtualKey {
    WindowsVirtualKey(WindowsVirtualKey::F1.0 + number - 1)
}

/// `VK_INSERT`.
const INSERT: WindowsVirtualKey = WindowsVirtualKey(0x2D);

macro_rules! taken {
    ($chord:expr, $means:literal, by accelerators) => {
        taken!($chord, $means, "https://learn.microsoft.com/windows/apps/develop/input/keyboard-accelerators")
    };
    ($chord:expr, $means:literal, by menus) => {
        taken!($chord, $means, "https://learn.microsoft.com/windows/win32/uxguide/cmd-menus#standard-menus")
    };
    ($chord:expr, $means:literal, by the system) => {
        taken!($chord, $means, "https://support.microsoft.com/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec")
    };
    ($chord:expr, $means:literal, $page:literal) => {
        WindowsTakenShortcut { chord: $chord, means: $means, cites: concat!($page, " (these are \"", $means, "\")") }
    };
}

/// The standard shortcuts that no role stands for: the tables of
/// `keyboard-accelerators` and of the standard menus in `cmd-menus`, and the ones the
/// system takes for its own (`dcc61a57`, the list of all of them). Each row cites the page
/// that has it, as read on 2026-12-26.
const TAKEN: &[WindowsTakenShortcut] = &[
    taken!(control('b'), "Bold", by accelerators),
    taken!(control('d'), "Delete", by accelerators),
    // To `keyboard-accelerators` they are "Begin editing mode". File Explorer's are what
    // somebody with a list of files in front of them has in their fingers.
    taken!(control('e'), "Select the search box", by the system),
    taken!(control('g'), "Go to", by menus),
    taken!(control('h'), "Replace", by accelerators),
    taken!(control('i'), "Italic", by accelerators),
    // The browsers', as remembered: none of the three pages has it.
    taken!(control('l'), "Address bar", "no source found; a browser's, from memory"),
    taken!(control('p'), "Print", by accelerators),
    taken!(control('r'), "Refresh", by accelerators),
    taken!(control('s'), "Save", by accelerators),
    taken!(control('t'), "New tab", by the system),
    taken!(control('u'), "Underline", by accelerators),
    taken!(control('y'), "Redo", by accelerators),
    taken!(control('z'), "Undo", by accelerators),
    taken!(control('0'), "Zoom to default", by accelerators),
    taken!(control_shift('n'), "New folder", by the system),
    taken!(control_shift('v'), "Paste as plain text", by the system),
    taken!(plain(function(3)), "Find next", by menus),
    taken!(plain(WindowsVirtualKey::F4), "Address bar list", by the system),
    taken!(plain(function(5)), "Refresh", by accelerators),
    taken!(plain(function(6)), "Next pane", by accelerators),
    taken!(plain(function(10)), "Menu bar", by the system),
    taken!(plain(function(11)), "Full screen", by menus),
    taken!(WindowsKeyChord { shift: true, ..plain(function(6)) }, "Previous pane", by accelerators),
    taken!(WindowsKeyChord { shift: true, ..plain(function(10)) }, "Context menu", by the system),
    taken!(WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey::DELETE) }, "Delete permanently", by accelerators),
    taken!(WindowsKeyChord { control: true, ..plain(WindowsVirtualKey::F4) }, "Close document", by the system),
];

/// What a text box does something with (`dcc61a57`, "Text editing shortcuts"). Keys
/// that type a character or move the cursor are not here: no accelerator may have
/// those but with Ctrl.
const TEXT_INPUT: &[(WindowsKeyChord, &str)] = &[
    (control('a'), "Select all"),
    (control('b'), "Bold"),
    (control('c'), "Copy"),
    (control('i'), "Italic"),
    (control('u'), "Underline"),
    (control('v'), "Paste"),
    (control('x'), "Cut"),
    (control('y'), "Redo"),
    (control('z'), "Undo"),
    (control_shift('v'), "Paste as plain text"),
    (WindowsKeyChord { control: true, ..plain(INSERT) }, "Copy"),
    (WindowsKeyChord { shift: true, ..plain(INSERT) }, "Paste"),
    (WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey::DELETE) }, "Cut"),
    (plain(WindowsVirtualKey::DELETE), "Delete to the right"),
    (WindowsKeyChord { control: true, ..plain(WindowsVirtualKey::DELETE) }, "Delete a word to the right"),
    // The name of an item is edited in a text field that F2 opened.
    (plain(function(2)), "Rename"),
    (plain(WindowsVirtualKey::RETURN), "Accept"),
    (plain(WindowsVirtualKey(0x20)), "A space"),
    (plain(WindowsVirtualKey(0x25)), "Left"),
    (plain(WindowsVirtualKey(0x26)), "Up"),
    (plain(WindowsVirtualKey(0x27)), "Right"),
    (plain(WindowsVirtualKey(0x28)), "Down"),
    (WindowsKeyChord { control: true, ..plain(WindowsVirtualKey(0x25)) }, "A word to the left"),
    (WindowsKeyChord { control: true, ..plain(WindowsVirtualKey(0x26)) }, "A paragraph up"),
    (WindowsKeyChord { control: true, ..plain(WindowsVirtualKey(0x27)) }, "A word to the right"),
    (WindowsKeyChord { control: true, ..plain(WindowsVirtualKey(0x28)) }, "A paragraph down"),
    (WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey(0x25)) }, "Select to the left"),
    (WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey(0x26)) }, "Select upwards"),
    (WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey(0x27)) }, "Select to the right"),
    (WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey(0x28)) }, "Select downwards"),
];

// ---- actions --------------------------------------------------------------------------

/// Words: the standard menus of `cmd-menus`. Access keys: "Standard access key
/// assignments" in `inter-keyboard`; one that is not in that table has none here and is
/// given one by the general rule. Keys: `keyboard-accelerators` and the system's list.
/// Glyphs: the one of that name in the list of Segoe Fluent Icons.
const ROLES: &[WindowsRoleRule] = &[
    role(StandardActionRole::New, "New", Some('N'), Some('\u{E710}'), Some(control('n')), WindowsRule::new(
        "windows.action.role-new",
        "New is called \"New\" and has Ctrl+N.",
        STANDARD_MENUS,
    )),
    role(StandardActionRole::Open, "Open", Some('O'), Some('\u{E8E5}'), Some(control('o')), WindowsRule::new(
        "windows.action.role-open",
        "Open is called \"Open\" and has Ctrl+O.",
        STANDARD_MENUS,
    )),
    WindowsRoleRule {
        effect: Some(WindowsActionEffect::OfferRecentDocuments),
        ..role(
            StandardActionRole::OpenRecent,
            "Open recent",
            None,
            Some('\u{E81C}'),
            None,
            WindowsRule::new(
                "windows.action.role-open-recent",
                "The list of recent documents is called \"Open recent\".",
                "no source found; the standard File menu lists the files themselves and has no word for the list",
            ),
        )
    },
    WindowsRoleRule {
        effect: Some(WindowsActionEffect::CloseFrame),
        ..role(StandardActionRole::Close, "Close", Some('C'), None, Some(control('w')), WindowsRule::new(
            "windows.action.role-close",
            "Close is called \"Close\" and has Ctrl+W.",
            SYSTEM_KEYS,
        ))
    },
    // "Exit Alt+F4 (shortcut usually not given)": those keys are the system's, for the
    // frame in front.
    //
    // Whether it should ask while a job runs is open with the owner (0027 Deferred 4). The
    // effect `Quit` here is all it takes: the question is written (`quit_with_jobs`), and
    // comes with it.
    WindowsRoleRule {
        effect: Some(WindowsActionEffect::CloseEveryFrame),
        ..role(StandardActionRole::Quit, "Exit", Some('X'), None, None, WindowsRule::new(
            "windows.action.exit-closes-every-frame",
            "Quit is called \"Exit\" and closes every window, and work that is still going on is finished and not cut off.",
            "docs/decisions/0027-jobs-outliving-windows.md item 5; its word is from https://learn.microsoft.com/windows/win32/uxguide/cmd-menus#standard-menus",
        ))
    },
    // The guidelines of 2009 say "Options"; today's say "Settings", without an ellipsis.
    role(StandardActionRole::Preferences, "Settings", None, Some('\u{E713}'), None, WindowsRule::new(
        "windows.action.role-settings",
        "Settings are called \"Settings\", without an ellipsis and without keys.",
        SETTINGS,
    )),
    WindowsRoleRule {
        words: WindowsRoleWords::BeforeAppName("About"),
        ..role(StandardActionRole::About, "", Some('A'), None, None, WindowsRule::new(
            "windows.action.role-about",
            "About is called \"About\" and the app's name.",
            STANDARD_MENUS,
        ))
    },
    role(
        StandardActionRole::Help,
        "Help",
        Some('H'),
        Some('\u{E897}'),
        Some(plain(WindowsVirtualKey::F1)),
        WindowsRule::new(
            "windows.action.role-help",
            "Help is called \"Help\" and has F1.",
            STANDARD_MENUS,
        ),
    ),
    role(StandardActionRole::Cut, "Cut", Some('T'), Some('\u{E8C6}'), Some(control('x')), WindowsRule::new(
        "windows.action.role-cut",
        "Cut has Windows' word, letter and glyph, and Ctrl+X.",
        STANDARD_MENUS,
    )),
    role(StandardActionRole::Copy, "Copy", Some('C'), Some('\u{E8C8}'), Some(control('c')), WindowsRule::new(
        "windows.action.role-copy",
        "Copy has Windows' word, letter and glyph, and Ctrl+C.",
        STANDARD_MENUS,
    )),
    role(StandardActionRole::Paste, "Paste", Some('P'), Some('\u{E77F}'), Some(control('v')), WindowsRule::new(
        "windows.action.role-paste",
        "Paste has Windows' word, letter and glyph, and Ctrl+V.",
        STANDARD_MENUS,
    )),
    role(
        StandardActionRole::SelectAll,
        "Select all",
        Some('A'),
        Some('\u{E8B3}'),
        Some(control('a')),
        WindowsRule::new(
            "windows.action.role-select-all",
            "Select all has Windows' words and Ctrl+A.",
            STANDARD_MENUS,
        ),
    ),
    role(StandardActionRole::Find, "Find", Some('F'), Some('\u{E721}'), Some(control('f')), WindowsRule::new(
        "windows.action.role-find",
        "Find is called \"Find\" and has Ctrl+F.",
        STANDARD_MENUS,
    )),
    role(
        StandardActionRole::Delete,
        "Delete",
        Some('D'),
        Some('\u{E74D}'),
        Some(plain(WindowsVirtualKey::DELETE)),
        WindowsRule::new(
            "windows.action.role-delete",
            "Delete is called \"Delete\" and has the Delete key.",
            STANDARD_MENUS,
        ),
    ),
    role(StandardActionRole::Rename, "Rename", None, Some('\u{E8AC}'), Some(plain(function(2))), WindowsRule::new(
        "windows.action.role-rename",
        "Rename is called \"Rename\" and has F2.",
        ACCELERATORS,
    )),
    role(
        StandardActionRole::Properties,
        "Properties",
        Some('R'),
        Some('\u{E946}'),
        Some(WindowsKeyChord { alt: true, ..plain(WindowsVirtualKey::RETURN) }),
        WindowsRule::new(
            "windows.action.role-properties",
            "Facts about a thing are called \"Properties\" and have Alt+Enter.",
            MENUS,
        ),
    ),
];

const fn role(
    role: StandardActionRole,
    words: &'static str,
    access_key: Option<char>,
    glyph: Option<char>,
    accelerator: Option<WindowsKeyChord>,
    rule: WindowsRule,
) -> WindowsRoleRule {
    WindowsRoleRule { role, words: WindowsRoleWords::Words(words), access_key, glyph, accelerator, effect: None, rule }
}

/// Keys: the system's list. Of what New Window looks like in File Explorer nothing was found but its key; Windows Terminal and Notepad have it in a menu, as remembered.
const CATALOG: &[WindowsCatalogRule] = &[
    WindowsCatalogRule {
        command: WindowsCatalogCommand::NewWindow,
        supplied: WindowsCatalogOccasion::WhereThereIsABrowser,
        words: "New window",
        access_key: Some('W'),
        glyph: '\u{E78B}', // NewWindow
        accelerator: Some(control('n')),
        primary: None,
        rule: WindowsRule::new(
            "windows.catalog.new-window",
            "A new window can be opened with Ctrl+N, as in File Explorer, unless the app itself makes something new with those keys.",
            SYSTEM_KEYS,
        ),
    },
    // "Alt+Shift+P: Show or hide the details pane." Its place at the end of the bar and its word are by accounts of it, as a search engine quoted them:
    // https://windowsreport.com/show-details-pane-file-explorer-windows-11/.
    WindowsCatalogRule {
        command: WindowsCatalogCommand::ToggleDetailsPane,
        supplied: WindowsCatalogOccasion::WhereThereIsADetailsPane,
        words: "Details",
        access_key: Some('D'),
        glyph: '\u{E90D}', // DockRight
        accelerator: Some(WindowsKeyChord { alt: true, shift: true, ..plain(WindowsVirtualKey::character('P')) }),
        primary: Some(WindowsLabelPosition::Default),
        rule: WindowsRule::new(
            "windows.catalog.shows-the-details-pane",
            "Where there is a details pane, a button at the end of the command bar and Alt+Shift+P show and hide it, as in File Explorer.",
            SYSTEM_KEYS,
        ),
    },
];

const GLYPHS: &[WindowsGlyphRule] = &[
    glyph(SemanticIcon::Document, '\u{E8A5}'),  // Document
    glyph(SemanticIcon::Container, '\u{E7B8}'), // Package
    glyph(SemanticIcon::Folder, '\u{E8B7}'),    // Folder
    glyph(SemanticIcon::Extract, '\u{EDE1}'),   // Export
    glyph(SemanticIcon::Insert, '\u{E710}'),    // Add
    glyph(SemanticIcon::Preview, '\u{E890}'),   // View
    glyph(SemanticIcon::Verify, '\u{E73E}'),    // CheckMark
    glyph(SemanticIcon::Settings, '\u{E713}'),  // Settings
];

const fn glyph(intent: SemanticIcon, glyph: char) -> WindowsGlyphRule {
    let rule = WindowsRule::new(
        "windows.glyph.by-intent",
        "Each intent an app can declare has one glyph of Segoe Fluent Icons.",
        "no source found; the glyphs are in Microsoft's list, which does not say what they are for, and which of them conveys which intent is our own \
         choice: https://learn.microsoft.com/windows/apps/design/style/segoe-fluent-icons-font",
    );
    WindowsGlyphRule { intent, glyph, rule }
}

// ---- the command bar ---------------------------------------------------------------------

const COMMAND_BAR_PROMINENCE: &[WindowsProminenceRule] = &[
    WindowsProminenceRule {
        prominence: ActionProminence::InView,
        primary: Some(WindowsLabelPosition::Default),
        rule: WindowsRule::new(
            "windows.command-bar.in-view-is-primary",
            "The most prominent actions are in the command bar, the most important first and the last to leave when it gets narrow.",
            COMMAND_BAR,
        ),
    },
    WindowsProminenceRule {
        prominence: ActionProminence::InViewIfRoom,
        primary: Some(WindowsLabelPosition::Collapsed),
        rule: WindowsRule::new(
            "windows.command-bar.if-room-without-label",
            "What is only fairly prominent is in the command bar as a glyph without words.",
            COMMAND_BAR,
        ),
    },
    WindowsProminenceRule {
        prominence: ActionProminence::Reachable,
        primary: None,
        rule: WindowsRule::new(
            "windows.command-bar.reachable-in-overflow",
            "What is not prominent is behind the \"…\" of the command bar.",
            COMMAND_BAR,
        ),
    },
];

// ---- the classic menu bar ---------------------------------------------------------------

/// "For programs that create or view documents, use the standard menu categories such as
/// File, Edit, View, Tools, and Help." The order of the items is that of "Standard menu
/// bars" on the same page.
const CLASSIC_MENUS: &[WindowsClassicMenuRule] = &[
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::File,
        title: "File",
        access_key: 'F',
        sections: Cow::Borrowed(&[
            &[
                WindowsMenuEntry::Role(StandardActionRole::New),
                WindowsMenuEntry::Supplied(WindowsCatalogCommand::NewWindow),
                WindowsMenuEntry::Role(StandardActionRole::Open),
                WindowsMenuEntry::Role(StandardActionRole::OpenRecent),
                WindowsMenuEntry::Role(StandardActionRole::Close),
            ],
            &[WindowsMenuEntry::Groups],
            &[WindowsMenuEntry::Role(StandardActionRole::Properties)],
            &[WindowsMenuEntry::Role(StandardActionRole::Quit)],
        ]),
        rule: WindowsRule::new(
            "windows.classic-menu.file",
            "The classic File menu makes, opens and closes documents, and ends with Exit.",
            STANDARD_MENUS,
        ),
    },
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::Edit,
        title: "Edit",
        access_key: 'E',
        sections: Cow::Borrowed(&[
            &[
                WindowsMenuEntry::Role(StandardActionRole::Cut),
                WindowsMenuEntry::Role(StandardActionRole::Copy),
                WindowsMenuEntry::Role(StandardActionRole::Paste),
            ],
            &[WindowsMenuEntry::Role(StandardActionRole::SelectAll)],
            &[WindowsMenuEntry::Role(StandardActionRole::Delete), WindowsMenuEntry::Role(StandardActionRole::Rename)],
            &[WindowsMenuEntry::Groups],
            &[WindowsMenuEntry::Role(StandardActionRole::Find)],
        ]),
        rule: WindowsRule::new(
            "windows.classic-menu.edit",
            "The classic Edit menu has the clipboard, the selection and Find, in Windows' order.",
            STANDARD_MENUS,
        ),
    },
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::View,
        title: "View",
        access_key: 'V',
        sections: Cow::Borrowed(&[&[WindowsMenuEntry::Groups], &[WindowsMenuEntry::ListColumns], &[WindowsMenuEntry::Supplied(WindowsCatalogCommand::ToggleDetailsPane)]]),
        rule: WindowsRule::new(
            "windows.classic-menu.view",
            "The classic View menu has what changes how things look.",
            STANDARD_MENUS,
        ),
    },
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::Tools,
        title: "Tools",
        access_key: 'T',
        sections: Cow::Borrowed(&[&[WindowsMenuEntry::Groups], &[WindowsMenuEntry::Role(StandardActionRole::Preferences)]]),
        rule: WindowsRule::new(
            "windows.classic-menu.tools",
            "The classic Tools menu has what concerns the whole app, and the settings.",
            STANDARD_MENUS,
        ),
    },
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::Help,
        title: "Help",
        access_key: 'H',
        sections: Cow::Borrowed(&[
            &[WindowsMenuEntry::Role(StandardActionRole::Help)],
            &[WindowsMenuEntry::Groups],
            &[WindowsMenuEntry::Role(StandardActionRole::About)],
        ]),
        rule: WindowsRule::new(
            "windows.classic-menu.help",
            "The classic Help menu ends with About.",
            STANDARD_MENUS,
        ),
    },
];

/// "Prefer task-oriented menu categories over generic categories."
const GROUPS: &[WindowsGroupRule] = &[
    group(ActionGroupAbout::Application, false, WindowsStandardMenu::Tools, WindowsRule::new(
        "windows.group.application",
        "What concerns the whole app is in the classic Tools menu.",
        STANDARD_MENUS,
    )),
    group(ActionGroupAbout::DocumentLifecycle, false, WindowsStandardMenu::File, WindowsRule::new(
        "windows.group.lifecycle",
        "What opens, saves and closes documents is in the classic File menu.",
        STANDARD_MENUS,
    )),
    group(ActionGroupAbout::DocumentContent, true, WindowsStandardMenu::Edit, WindowsRule::new(
        "windows.group.content",
        "What is done to a document's content has a classic menu of its own, named after the document, or is in Edit.",
        MENUS,
    )),
    group(ActionGroupAbout::Selection, true, WindowsStandardMenu::Edit, WindowsRule::new(
        "windows.group.selection",
        "What is done to the selection has a classic menu of its own, named after the items, or is in Edit.",
        MENUS,
    )),
    group(ActionGroupAbout::Presentation, false, WindowsStandardMenu::View, WindowsRule::new(
        "windows.group.presentation",
        "What changes how things look is in the classic View menu.",
        STANDARD_MENUS,
    )),
    group(ActionGroupAbout::Navigation, true, WindowsStandardMenu::View, WindowsRule::new(
        "windows.group.navigation",
        "What goes from place to place has a classic menu of its own if it has a name, or is in View.",
        MENUS,
    )),
    group(ActionGroupAbout::Help, false, WindowsStandardMenu::Help, WindowsRule::new(
        "windows.group.help",
        "What helps is in the classic Help menu.",
        STANDARD_MENUS,
    )),
];

const fn group(about: ActionGroupAbout, own_menu: bool, otherwise: WindowsStandardMenu, rule: WindowsRule) -> WindowsGroupRule {
    WindowsGroupRule { about, own_menu, otherwise, rule }
}

// ---- lists -----------------------------------------------------------------------------

const COLUMNS: &[WindowsColumnRule] = &[
    // "The leftmost column contains both the item's optional icon and label."
    WindowsColumnRule {
        standing: ColumnStanding::Identifying,
        width: Some(340),
        shows_icon: true,
        initially_visible: true,
        rule: WindowsRule::new(
            "windows.column.identifying-has-the-icon",
            "The first column says which item a row is, and has the icon.",
            LIST_VIEWS,
        ),
    },
    WindowsColumnRule {
        standing: ColumnStanding::ShownByDefault,
        width: None,
        shows_icon: false,
        initially_visible: true,
        rule: WindowsRule::new(
            "windows.column.shown",
            "A column that most people need is there from the start.",
            LIST_VIEWS,
        ),
    },
    // "Display the most useful columns by default and allow users to add or remove
    // columns as needed."
    WindowsColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        width: None,
        shows_icon: false,
        initially_visible: false,
        rule: WindowsRule::new(
            "windows.column.on-request-in-the-header-menu",
            "A column that few people need is hidden, and the menu of the column headers shows it.",
            LIST_VIEWS,
        ),
    },
];

/// Estimated for 9 pt Segoe UI, and to be looked at.
const COLUMN_WIDTHS: &[WindowsColumnWidthRule] = &[
    WindowsColumnWidthRule { value: CellValueType::Text, width: 160 },
    WindowsColumnWidthRule { value: CellValueType::ByteCount, width: 100 },
    WindowsColumnWidthRule { value: CellValueType::Timestamp, width: 150 },
    WindowsColumnWidthRule { value: CellValueType::Kind, width: 140 },
    WindowsColumnWidthRule { value: CellValueType::Count, width: 80 },
    WindowsColumnWidthRule { value: CellValueType::Ratio, width: 80 },
    WindowsColumnWidthRule { value: CellValueType::Flag, width: 80 },
];

// ---- asking ----------------------------------------------------------------------------

const FILE_DIALOG: WindowsRule = WindowsRule::new(
    "windows.gather.file-dialog",
    "A file or folder is asked for with Windows' own file dialog.",
    COMMON_DIALOGS,
);
/// "Use specific commit button labels that make sense on their own"; "start commit button
/// labels with a verb". The folder mode, `FOS_PICKFOLDERS`, is what `win-common-dlg` wants of new
/// programs. File Explorer asks for the folder in a wizard of its own, which no API offers
/// (`docs/research/windows.md` §7.1).
const DESTINATION: WindowsRule = WindowsRule::new(
    "windows.gather.destination-named-after-action",
    "A folder is asked for with the file dialog in its folder mode, and its button says what is then done there.",
    "https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box",
);
const FORM: WindowsRule = WindowsRule::new(
    "windows.gather.form",
    "Anything else an action has to know is asked for in a dialog with a labelled row for each answer.",
    PROMPTS,
);

const GATHERING: &[WindowsGatheringRule] = &[
    file(WindowsAskedValue::ExistingFile, WindowsFileDialogMode::Open, None),
    file(WindowsAskedValue::ExistingFiles, WindowsFileDialogMode::OpenMultiple, None),
    WindowsGatheringRule {
        asked: WindowsAskedValue::DestinationDirectory,
        by: WindowsGatheringMeans::FileDialog { mode: WindowsFileDialogMode::PickFolder, accept: None },
        rule: DESTINATION,
    },
    file(WindowsAskedValue::NewFile, WindowsFileDialogMode::Save, Some("Save")),
    WindowsGatheringRule { asked: WindowsAskedValue::Entries, by: WindowsGatheringMeans::NoIdiom, rule: FORM },
    row(WindowsAskedValue::Flag, WindowsFormControl::CheckBox),
    row(WindowsAskedValue::Choice, WindowsFormControl::ComboBox),
    row(WindowsAskedValue::Number, WindowsFormControl::NumberBox),
    row(WindowsAskedValue::Text, WindowsFormControl::TextBox),
    row(WindowsAskedValue::Secret, WindowsFormControl::PasswordBox),
];

const fn file(asked: WindowsAskedValue, mode: WindowsFileDialogMode, accept: Option<&'static str>) -> WindowsGatheringRule {
    WindowsGatheringRule { asked, by: WindowsGatheringMeans::FileDialog { mode, accept }, rule: FILE_DIALOG }
}

const fn row(asked: WindowsAskedValue, control: WindowsFormControl) -> WindowsGatheringRule {
    WindowsGatheringRule { asked, by: WindowsGatheringMeans::Row(control), rule: FORM }
}

const CONSEQUENCES: &[WindowsConsequenceRule] = &[
    // "For actions that can't be undone and have major consequences, we recommend
    // using a confirmation dialog."
    WindowsConsequenceRule {
        reversal: OperationReversal::Irreversible,
        asks: Some("You can't undo this."),
        rule: WindowsRule::new(
            "windows.consequence.ask-if-irreversible",
            "Before something is destroyed for good, a dialog asks.",
            COMMANDING,
        ),
    },
    // "Deleting a file in Microsoft Windows usually doesn't require a confirmation
    // because deleted files can be recovered from the Recycle Bin."
    WindowsConsequenceRule {
        reversal: OperationReversal::RecoverableFromTrash,
        asks: None,
        rule: WindowsRule::new(
            "windows.consequence.the-recycle-bin-is-enough",
            "What can be got back from the Recycle Bin is done without asking.",
            "https://learn.microsoft.com/windows/win32/uxguide/mess-confirm",
        ),
    },
];

const CHOICES: &[WindowsChoiceRule] = &[
    WindowsChoiceRule { role: QuestionChoiceRole::Proceed, may_be_default: true },
    WindowsChoiceRule { role: QuestionChoiceRole::Alternative, may_be_default: false },
    WindowsChoiceRule { role: QuestionChoiceRole::ProceedDestructively, may_be_default: false },
    WindowsChoiceRule { role: QuestionChoiceRole::Decline, may_be_default: false },
    WindowsChoiceRule { role: QuestionChoiceRole::Cancel, may_be_default: false },
];

// ---- jobs ------------------------------------------------------------------------------

/// "Along with a command to cancel or stop the operation."
/// What a job's line says, of several things that are true of it: what counts most first, and last what is not told (0054 section 2).
const JOB_LINE: &[WindowsJobLineRule] = &[
    WindowsJobLineRule { circumstance: JobCircumstance::CleaningUp, answer: PlanJobLineAnswer::Told, rule: WindowsRule::new(
        "windows.job.says-first-that-it-cleans-up",
        "A job that takes back what it made says so before anything else, for there is nothing left to cancel or to answer.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 5; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::ToldToStop, answer: PlanJobLineAnswer::Told, rule: WindowsRule::new(
        "windows.job.says-that-it-was-told-to-stop",
        "A job that was told to stop says so whatever else is true of it, for that is what somebody has just asked for.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::AsksSomething, answer: PlanJobLineAnswer::Told, rule: WindowsRule::new(
        "windows.job.says-that-it-waits-for-an-answer",
        "A job with an open question says that it waits for an answer before it says why it stands or how far it is, for a person can do something about it.",
        "docs/decisions/0028-answers-to-a-jobs-question.md item 3; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::Queued, answer: PlanJobLineAnswer::Told, rule: WindowsRule::new(
        "windows.job.says-why-it-has-not-begun",
        "A job that has not begun says what it waits for.",
        "docs/decisions/0034-listings-and-paused-jobs.md item 6",
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::MakesFolders, answer: PlanJobLineAnswer::Told, rule: WindowsRule::new(
        "windows.job.counts-folders-while-making-them",
        "While a job does nothing but make folders it says how many there are, and not that it has done no bytes.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 1",
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::HasAmounts, answer: PlanJobLineAnswer::Told, rule: WindowsRule::new(
        "windows.job.says-how-much-is-done",
        "A job at work of which nothing else is to be said says how much is done, and of how much if that is known.",
        PROGRESS_DIALOGS,
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::StandsStill, answer: PlanJobLineAnswer::PassedOver, rule: WindowsRule::new(
        "windows.job.keeps-its-amounts-while-paused",
        "A paused job is not said to be paused: how far it has come stays in its line.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2, by which nothing changes until somebody asks for more",
    ) },
    WindowsJobLineRule { circumstance: JobCircumstance::Stalled, answer: PlanJobLineAnswer::PassedOver, rule: WindowsRule::new(
        "windows.job.does-not-say-that-it-is-stalled",
        "A job that makes no progress is not said to make none until it is settled what it would say, and how far it has come stays in its line.",
        "docs/decisions/motions/47-what-a-stalled-job-says.md is about it and not ruled",
    ) },
];
const JOB_ROW: WindowsRule = WindowsRule::new(
    "windows.job.row",
    "A running job has a row with its name, a bar, how much is done and a button that cancels it, and one that has ended says how until it is closed.",
    PROGRESS_DIALOGS,
);
const JOB_REPORT: WindowsRule = WindowsRule::new(
    "windows.job.report-in-a-dialog",
    "Which things a job did not do as asked is a list in a dialog over the window with its row, grouped by what became of them, and says of each why.",
    "docs/decisions/0033-finished-with-remarks.md section 5",
);
const LEFTOVER: WindowsRule = WindowsRule::new(
    "windows.job.leftovers-among-the-jobs",
    "Files that an earlier run could not remove are told of in a row among the jobs, and never in a dialog.",
    "docs/decisions/0033-finished-with-remarks.md section 6",
);
/// "An overlay is an image that is drawn transparently over another image."
const ROW_IN_DOUBT: WindowsRule = WindowsRule::new(
    "windows.collection.overlay-if-in-doubt",
    "An item about which the document says two things has an overlay on its icon, as a shortcut has its arrow, and says so in words as well.",
    "docs/decisions/0024-contradictory-archives.md item 3; https://learn.microsoft.com/windows/win32/controls/image-lists#image-overlays",
);
const SPELLED_NAME: WindowsRule = WindowsRule::new(
    "windows.collection.spells-out-what-is-hidden",
    "The list shows a name as it is, and if something is hidden in it, the tooltip and a screen reader spell it out.",
    "docs/decisions/0071-a-name-that-cannot-be-seen.md sections 2 and 4; that what cannot be seen is to be shown on request and by number or sign: \
     https://www.unicode.org/reports/tr55/#Invisibles",
);
/// "Implement modeless progress dialogs so that they continue to run even if the owner window
/// is closed"; "the Close button on the title bar should have the same effect as the Cancel or
/// Close button"; "display the feedback in the progress dialog, and change the Cancel button to
/// Close". That there is one for all jobs is Explorer's, since Windows 8: "all pending copy jobs
/// in this single dialog"
/// (<https://learn.microsoft.com/archive/blogs/b8/improving-our-file-management-basics-copy-move-rename-and-delete>).
const PROGRESS_FRAME: WindowsRule = WindowsRule::new(
    "windows.job.progress-frame-closes-as-cancel",
    "Jobs whose document has no window have a small one together, and closing it cancels them.",
    PROGRESS_DIALOGS,
);
/// "Don't use a notification for completion feedback. Use either a progress dialog or an action
/// success notification, but not both."
const JOB_NOTIFICATION: WindowsRule = WindowsRule::new(
    "windows.job.notification-when-its-frame-goes",
    "When a job without a window is done and its progress window goes, a notification says so, and says nothing that the window still says.",
    PROGRESS_DIALOGS,
);
/// Of a risky action the default response is "don't proceed (or the safe choice)".
/// What it shows, and what is bold in it, is from Explorer's dialog
/// (<https://learn.microsoft.com/archive/blogs/b8/designing-the-windows-8-file-name-collision-experience>).
const NAME_TAKEN: WindowsRule = WindowsRule::new(
    "windows.job.asks-before-replacing",
    "Before a file is replaced, a dialog shows both and offers to replace it, to keep both, or to skip it, which Enter does; Escape leaves it for later.",
    "https://learn.microsoft.com/windows/win32/uxguide/mess-confirm; that Escape answers nothing is \
     docs/decisions/0028-answers-to-a-jobs-question.md items 1 and 4, since what Explorer does was not found",
);
const NAME_TAKEN_BY_A_FOLDER: WindowsRule = WindowsRule::new(
    "windows.job.never-replaces-a-folder",
    "If a folder has the name of a file, the dialog says so and offers to keep both or to skip the file, which Enter does, and not to replace the folder.",
    "docs/decisions/0008-job-engine.md amendment 60: the folder stays, whatever is answered. Windows' own copying of files refuses it: \
     \"If destination is a directory, an error occurs\", https://learn.microsoft.com/office/vba/language/reference/user-interface-help/copyfile-method. \
     What Explorer offers there was not found",
);
const PASSWORD: WindowsRule = WindowsRule::new(
    "windows.job.asks-for-password",
    "A password is asked for in a dialog with one field; Enter unlocks, and Escape goes on without it.",
    PROMPTS,
);
/// "If users just need to cancel the dialog but not the task, use a button with a specific,
/// negative response …, and don't have a Cancel button": "Skip". The same page would call "Stop",
/// which ends the whole job, "Cancel". But Escape would then have to press it, and stopping can cost
/// all that the job has done. So Escape presses nothing, and the question is left for later (0028).
const ENTRY_FAILED: WindowsRule = WindowsRule::new(
    "windows.job.asks-after-a-failure",
    "When one file fails, a dialog says why and offers to try again, to stop, or to skip it, which Enter does; Escape leaves it for later.",
    "https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box; that Escape answers nothing is \
     docs/decisions/0028-answers-to-a-jobs-question.md items 1 and 4",
);
const GO_AHEAD: WindowsRule = WindowsRule::new(
    "windows.job.asks-before-too-much",
    "Before a job makes folders in bulk that its document does not list, or more than the disk has room for, a dialog says the numbers; Enter and Escape both cancel it.",
    "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4, and docs/decisions/0051-whose-words-a-job-speaks.md section 2 for the words; \"Every dialog should contain a safe, nondestructive action button\", \
     https://learn.microsoft.com/windows/apps/design/controls/dialogs-and-flyouts/dialogs",
);
const QUIT_WITH_JOBS: WindowsRule = WindowsRule::new(
    "windows.question.quit-with-jobs",
    "An action that ends the whole app asks first if a job is still running, which no standard action does.",
    "docs/decisions/0027-jobs-outliving-windows.md item 5",
);

/// "Provide a Close button. Don't use OK for error messages, because this wording implies that problems are OK";
/// "notifications are for asynchronous information only", and an error dialog is for what a person has just done
/// (`mess-notif`). The same guide would rather say "can't" than "failed": the words are those of a failed job, since one
/// cause should not have two names. Three lines are our own choice.
const REFUSAL: WindowsRule = WindowsRule::new(
    "windows.refusal.prompt-frame",
    "What was not done is said at once, over the frame it was asked for in or by itself, in one prompt with \"Close\"; of many things three are named.",
    "docs/decisions/0030-refusals-nobody-waits-for.md item 4; https://learn.microsoft.com/windows/win32/uxguide/mess-error (\"Commit buttons\")",
);

// ---- settings --------------------------------------------------------------------------

/// The page wants radio buttons "for settings that let users choose one item from a set of up to 5", and a `ComboBox` as "an action control" of a
/// `SettingsCard`. Radio buttons do not fit on a card without an expander that is opened first. Notepad has a drop-down for two choices ("Open in a new tab",
/// "Open in a new window"), by an account: <https://www.ninjaone.com/blog/how-to-open-notepad-in-separate-windows-or-tabs/>.
const SETTING_ROWS: &[WindowsSettingRowRule] = &[
    setting_row(WindowsSettingKind::Flag, WindowsSettingRow::ToggleSwitch),
    setting_row(WindowsSettingKind::Choice, WindowsSettingRow::ComboBox),
    setting_row(WindowsSettingKind::Number, WindowsSettingRow::NumberBox),
    setting_row(WindowsSettingKind::Directory, WindowsSettingRow::FolderButton),
    setting_row(WindowsSettingKind::Text, WindowsSettingRow::TextBox),
];

const fn setting_row(kind: WindowsSettingKind, row: WindowsSettingRow) -> WindowsSettingRowRule {
    WindowsSettingRowRule { kind, row, rule: WindowsRule::new(
        "windows.settings.control-by-type",
        "A yes or no is a switch, one of a few is chosen from a drop-down list, and a number, a text or a folder has WinUI's control for it.",
        SETTINGS,
    ) }
}

/// No page of Microsoft's documentation has it, nor a setting for it. The nearest is what a developer of the shell wrote on Microsoft's own site, in 2005
/// ("Explorer tries to keep all folders together") and in 2008: folders before files, as an "implementation detail, subject to change at any time". That it is so
/// on Windows 11 is by users. By the first of them the folders come *last* where a list is sorted the other way round, which ours never do.
const SETTING_ROLES: &[WindowsSettingRoleRule] = &[WindowsSettingRoleRule {
    role: StandardSettingRole::FoldersBeforeFiles,
    default: Some(ParamConstant::Flag(true)),
    rule: WindowsRule::new(
        "windows.setting.folders-before-files",
        "Folders stand before files, whichever column sorts.",
        "docs/decisions/0019-owner-directions-2026-12-25.md D17; https://windhawk.net/mods/mix-files-and-folders-sorting (\"hardcoded shell behavior\"): Microsoft documents no default and no setting for it. That it is so is by \
         users' accounts, this one and https://techcommunity.microsoft.com/discussions/windows11/sorting-folders-and-files-but-not-separating-folders-from-files/4232853, \
         and by a shell developer's of 2008, https://devblogs.microsoft.com/oldnewthing/20080804-00/?p=21383",
    ),
}];

const fn tells(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true }
}

/// Which keys press a button besides its own letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PressedBy {
    Enter,
    Escape,
    Nothing,
}

const fn answers_job(answer: WindowsJobAnswer, label: &'static str, access_key: char, pressed_by: PressedBy) -> WindowsPromptButton {
    WindowsPromptButton {
        answer: WindowsPromptAnswer::AnswerJob(answer),
        label: PlanLabel::platform(label).with_access_key(access_key),
        is_default: matches!(pressed_by, PressedBy::Enter),
        is_cancel: matches!(pressed_by, PressedBy::Escape),
    }
}
