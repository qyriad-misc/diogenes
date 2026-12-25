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

use diogenes_plan::PlanCasing;
use diogenes_plan::windows::{
    WindowsCollectionExtent, WindowsCommandBarLabels, WindowsFileDialogMode, WindowsFormControl, WindowsInfoBarSeverity, WindowsJobSurface, WindowsKeyChord, WindowsLabelPosition,
    WindowsPlanCondition, WindowsVirtualKey,
};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole};
use diogenes_ui_model::CellValueType;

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
const PROMPTS: &str = "docs/decisions/0005-windows-frontend.md D6.2";

impl WindowsIdiomRules {
    /// Windows as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        named_action: WindowsRule::new("windows.action.named", COMMAND_BAR),
        glyphs: Cow::Borrowed(GLYPHS),
        taken_shortcuts: WindowsChordListRule {
            chords: Cow::Borrowed(TAKEN),
            // "Don't assign different meanings to well-known shortcut keys."
            rule: WindowsRule::new("windows.action.shortcut-is-taken", KEYBOARD),
        },
        // "Don't use Alt+alphanumeric key combinations for shortcut keys. Such shortcut
        // keys may conflict with access keys." Nor Ctrl+Alt, which is AltGr.
        no_alt_shortcuts: WindowsRule::new("windows.action.no-alt-shortcuts", KEYBOARD),
        text_input: WindowsChordListRule {
            chords: Cow::Borrowed(TEXT_INPUT),
            // "When a TextBox has focus, the Control+C accelerator only copies the
            // currently selected text (app-defined accelerators are ignored)."
            rule: WindowsRule::new("windows.action.text-fields-come-first", ACCELERATORS),
        },
        wording: WindowsWordingRules {
            // "Use sentence-style capitalization."
            labels: (PlanCasing::Sentence, WindowsRule::new("windows.wording.sentence-style", MENUS)),
            // "Capitalize the start of every string of text in your app: the start of
            // every sentence, label, and title."
            nouns_alone: (
                PlanCasing::Title,
                WindowsRule::new("windows.wording.nouns-begin-with-a-capital", "https://learn.microsoft.com/windows/apps/design/style/writing-style"),
            ),
            // "Indicate a command that needs additional information (including a
            // confirmation) by adding an ellipsis at the end of the label."
            ellipsis: WindowsRule::new("windows.wording.ellipsis-if-it-asks", MENUS),
            // "Indicate what the operation is doing with a label that starts with a verb
            // (gerund form) and ends with an ellipsis."
            activity_ellipsis: WindowsRule::new(
                "windows.wording.activity-ends-in-an-ellipsis",
                "https://learn.microsoft.com/windows/win32/uxguide/ctrl-status-bars",
            ),
            access_keys: WindowsRule::new("windows.wording.access-keys", ACCESS_KEYS),
        },

        // "You should add commands in order of their importance so that the most
        // important commands are always visible."
        command_bar: Cow::Borrowed(&[
            WindowsProminenceRule {
                prominence: ActionProminence::InView,
                primary: Some(WindowsLabelPosition::Default),
                rule: WindowsRule::new("windows.command-bar.in-view-is-primary", COMMAND_BAR),
            },
            WindowsProminenceRule {
                prominence: ActionProminence::InViewIfRoom,
                primary: Some(WindowsLabelPosition::Collapsed),
                rule: WindowsRule::new("windows.command-bar.if-room-without-label", COMMAND_BAR),
            },
            WindowsProminenceRule {
                prominence: ActionProminence::Reachable,
                primary: None,
                rule: WindowsRule::new("windows.command-bar.reachable-in-overflow", COMMAND_BAR),
            },
        ]),
        // "On larger windows, consider moving labels to the right of app bar button
        // icons to improve legibility."
        command_bar_labels: (WindowsCommandBarLabels::Right, WindowsRule::new("windows.command-bar.labels-right", COMMAND_BAR)),
        // "The app bar button controls are characterized by an icon and text label."
        command_bar_glyphs: WindowsRule::new("windows.command-bar.needs-a-glyph", COMMAND_BAR),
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
                "no source found; the guidance puts Settings there, wants About inside the settings page, and has no place for Exit or Help. \
                 That they follow Settings is our own choice: \
                 https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings",
            ),
        },
        // The caption has a Close button, and the search box is there to be clicked.
        keys_only: WindowsRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Close, StandardActionRole::Find]),
            rule: WindowsRule::new("windows.command-bar.no-button-for-what-has-a-control", "https://learn.microsoft.com/windows/win32/uxguide/win-window-mgt"),
        },
        selection_in_flyout_only: WindowsRule::new(
            "windows.command-bar.leaves-item-commands-to-the-flyout",
            "https://learn.microsoft.com/windows/apps/develop/ui/controls/collection-commanding",
        ),

        classic_menus: Cow::Borrowed(CLASSIC_MENUS),
        groups: Cow::Borrowed(GROUPS),
        // Two menus of one title would be worse than one with both things in it; and
        // "avoid menu categories with only one or two menu items".
        menu_title_is_taken: WindowsRule::new("windows.classic-menu.own-title-is-taken", MENUS),

        // "In general, you should make all commands for an item available in the item's
        // context menu." Opening is one, and "display the default command … [as] the
        // first menu item" (`cmd-menus`).
        flyout: WindowsRule::new(
            "windows.flyout.everything-that-can-be-done",
            "https://learn.microsoft.com/windows/apps/develop/ui/controls/collection-commanding",
        ),
        // "Common commands (such as Copy, Cut, Paste, Delete, Share …) … shown as a
        // single, horizontal row."
        flyout_icon_row: WindowsRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Cut, StandardActionRole::Copy, StandardActionRole::Paste, StandardActionRole::Rename, StandardActionRole::Delete]),
            rule: WindowsRule::new("windows.flyout.common-commands-in-the-icon-row", FLYOUT),
        },
        flyout_last: WindowsRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Properties]),
            rule: WindowsRule::new("windows.flyout.properties-last", MENUS),
        },

        // "Optimize resizable window layouts for an effective resolution of 1024x768
        // pixels": it fits in that, taskbar included.
        browser_frame: WindowsFrameRule {
            width: 960,
            height: 600,
            rule: WindowsRule::new("windows.frame.browser", "https://learn.microsoft.com/windows/win32/uxguide/win-window-mgt"),
        },
        fact_sheet_frame: WindowsFrameRule {
            width: 400,
            height: 480,
            rule: WindowsRule::new("windows.frame.fact-sheet", "docs/decisions/0005-windows-frontend.md D6.3. The size is our own choice"),
        },
        bands: WindowsRule::new("windows.frame.bands", "docs/decisions/0005-windows-frontend.md D5"),
        // The shell's own string for this: "3 items, 1 item selected"; and
        // `System.StatusBarSelectedItemCount` is "the count of selected items in the view
        // and the estimated total size".
        status: WindowsStatusRule {
            items: ("{count} item", "{count} items"),
            selected: ("{count} item selected", "{count} items selected"),
            rule: WindowsRule::new(
                "windows.status.items-and-selected",
                "https://learn.microsoft.com/windows/win32/winauto/uiauto-howto-query-a-virtualized-item-in-itemsview#obtaining-a-count-of-all-items",
            ),
        },
        empty_start: WindowsRule::new(
            "windows.start.browser-with-placeholder",
            "no source found; Microsoft's pages say nothing of it. An app without a frame has no taskbar button and so is not there, \
             and Photos, Paint and Notepad all start with a frame, as remembered and not looked at",
        ),

        collection: WindowsRule::new("windows.collection.details-view", "docs/decisions/0005-windows-frontend.md D4"),
        hierarchy: WindowsHierarchyRule {
            shows: WindowsCollectionExtent::OneFolder,
            rule: WindowsRule::new("windows.collection.one-folder-at-a-time", "docs/decisions/0005-windows-frontend.md D4"),
        },
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        // "Choose default column widths appropriate for the longest data."
        column_width: WindowsRule::new("windows.column.width-by-value", LIST_VIEWS),
        location: WindowsRule::new("windows.part.location", "https://learn.microsoft.com/windows/apps/develop/ui/controls/breadcrumbbar"),
        filter: WindowsRule::new("windows.part.filter", "https://learn.microsoft.com/windows/apps/develop/ui/controls/auto-suggest-box"),
        detail_in_browser: WindowsPaneRule {
            shown_when: WindowsPlanCondition::FrameAtLeast { epx: 800 },
            rule: WindowsRule::new(
                "windows.part.detail-in-browser",
                "no source found; follows File Explorer's details pane, as remembered. The width is our own choice",
            ),
        },
        detail_in_fact_sheet: WindowsRule::new("windows.part.detail-in-fact-sheet", "docs/decisions/0005-windows-frontend.md D6.3"),
        // "Avoid presenting empty list views … initialize the list with instructions."
        placeholder: WindowsRule::new("windows.part.placeholder", LIST_VIEWS),
        placeholder_way_out: WindowsRule::new(
            "windows.placeholder.way-out-accented",
            "no source found; the accent is what a dialog's default button has (dialogs, \"DefaultButton\"), and this is the only thing to do on the page",
        ),
        // "If the notification is required to be in view until the status is resolved …
        // set the IsClosable property to false."
        notice: WindowsNoticeRule {
            severity: WindowsInfoBarSeverity::Informational,
            closable: false,
            rule: WindowsRule::new("windows.part.notice", "https://learn.microsoft.com/windows/apps/develop/ui/controls/infobar"),
        },

        gathering: Cow::Borrowed(GATHERING),
        open_lists_documents: WindowsRule::new("windows.gather.open-lists-documents", COMMON_DIALOGS),
        consequences: Cow::Borrowed(&[
            // "For actions that can't be undone and have major consequences, we recommend
            // using a confirmation dialog."
            WindowsConsequenceRule {
                reversal: OperationReversal::Irreversible,
                asks: Some("You can't undo this."),
                rule: WindowsRule::new("windows.consequence.ask-if-irreversible", COMMANDING),
            },
            // "Deleting a file in Microsoft Windows usually doesn't require a confirmation
            // because deleted files can be recovered from the Recycle Bin."
            WindowsConsequenceRule {
                reversal: OperationReversal::RecoverableFromTrash,
                asks: None,
                rule: WindowsRule::new(
                    "windows.consequence.the-recycle-bin-is-enough",
                    "https://learn.microsoft.com/windows/win32/uxguide/mess-confirm",
                ),
            },
        ]),
        choices: Cow::Borrowed(CHOICES),
        // "The 'do it' action button(s) should appear as the leftmost buttons. The safe,
        // nondestructive action should appear as the rightmost button."
        question: WindowsRule::new("windows.question.button-roles", DIALOGS),

        jobs: WindowsJobRule {
            with_frame: Cow::Borrowed(&[WindowsJobSurface::StatusBand, WindowsJobSurface::TaskbarProgress]),
            without_frame: Cow::Borrowed(&[WindowsJobSurface::ProgressFrame, WindowsJobSurface::AppNotification]),
            rule: WindowsRule::new("windows.job.status-else-progress-frame", "docs/decisions/0005-windows-frontend.md D6.6"),
        },
        automation: WindowsRule::new("windows.automation.dispids-in-order", "docs/decisions/0005-windows-frontend.md D9"),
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
    in_a_const(&WindowsIdiomRules::STANDARD.command_bar), prominence at place_of_prominence, 3 rows;
    in_a_const(&WindowsIdiomRules::STANDARD.consequences), reversal at place_of_reversal, 2 rows;
}

/// The rows of a table that is written in place.
const fn in_a_const<Row: Clone>(table: &WindowsRuleTable<Row>) -> &[Row] {
    match table {
        Cow::Borrowed(rows) => rows,
        Cow::Owned(_) => panic!("a standard table is borrowed"),
    }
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

/// The standard shortcuts that no role stands for: the tables of
/// `keyboard-accelerators` and of the standard menus in `cmd-menus`, and the ones the
/// system takes for its own (`dcc61a57`, the list of all of them).
const TAKEN: &[(WindowsKeyChord, &str)] = &[
    (control('b'), "Bold"),
    (control('d'), "Delete"),
    (control('e'), "Search"),
    (control('g'), "Go to"),
    (control('h'), "Replace"),
    (control('i'), "Italic"),
    (control('l'), "Address bar"),
    (control('p'), "Print"),
    (control('r'), "Refresh"),
    (control('s'), "Save"),
    (control('t'), "New tab"),
    (control('u'), "Underline"),
    (control('y'), "Redo"),
    (control('z'), "Undo"),
    (control('0'), "Zoom to default"),
    (control_shift('n'), "New folder"),
    (control_shift('v'), "Paste as plain text"),
    (plain(function(3)), "Find next"),
    (plain(WindowsVirtualKey::F4), "Address bar list"),
    (plain(function(5)), "Refresh"),
    (plain(function(6)), "Next pane"),
    (plain(function(10)), "Menu bar"),
    (plain(function(11)), "Full screen"),
    (WindowsKeyChord { shift: true, ..plain(function(6)) }, "Previous pane"),
    (WindowsKeyChord { shift: true, ..plain(function(10)) }, "Context menu"),
    (WindowsKeyChord { shift: true, ..plain(WindowsVirtualKey::DELETE) }, "Delete permanently"),
    (WindowsKeyChord { control: true, ..plain(WindowsVirtualKey::F4) }, "Close document"),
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
    role(StandardActionRole::New, "New", Some('N'), Some('\u{E710}'), Some(control('n')), WindowsRule::new("windows.action.role-new", STANDARD_MENUS)),
    role(StandardActionRole::Open, "Open", Some('O'), Some('\u{E8E5}'), Some(control('o')), WindowsRule::new("windows.action.role-open", STANDARD_MENUS)),
    role(
        StandardActionRole::OpenRecent,
        "Open recent",
        None,
        Some('\u{E81C}'),
        None,
        WindowsRule::new("windows.action.role-open-recent", "no source found; the standard File menu lists the files themselves and has no word for the list"),
    ),
    role(StandardActionRole::Close, "Close", Some('C'), None, Some(control('w')), WindowsRule::new("windows.action.role-close", SYSTEM_KEYS)),
    // "Exit Alt+F4 (shortcut usually not given)": those keys are the system's, for the
    // frame in front.
    role(StandardActionRole::Quit, "Exit", Some('X'), None, None, WindowsRule::new("windows.action.role-exit", STANDARD_MENUS)),
    // The guidelines of 2009 say "Options"; today's say "Settings", without an ellipsis.
    role(StandardActionRole::Preferences, "Settings", None, Some('\u{E713}'), None, WindowsRule::new("windows.action.role-settings", SETTINGS)),
    WindowsRoleRule {
        words: WindowsRoleWords::BeforeAppName("About"),
        ..role(StandardActionRole::About, "", Some('A'), None, None, WindowsRule::new("windows.action.role-about", STANDARD_MENUS))
    },
    role(
        StandardActionRole::Help,
        "Help",
        Some('H'),
        Some('\u{E897}'),
        Some(plain(WindowsVirtualKey::F1)),
        WindowsRule::new("windows.action.role-help", STANDARD_MENUS),
    ),
    role(StandardActionRole::Cut, "Cut", Some('T'), Some('\u{E8C6}'), Some(control('x')), WindowsRule::new("windows.action.role-cut", STANDARD_MENUS)),
    role(StandardActionRole::Copy, "Copy", Some('C'), Some('\u{E8C8}'), Some(control('c')), WindowsRule::new("windows.action.role-copy", STANDARD_MENUS)),
    role(StandardActionRole::Paste, "Paste", Some('P'), Some('\u{E77F}'), Some(control('v')), WindowsRule::new("windows.action.role-paste", STANDARD_MENUS)),
    role(
        StandardActionRole::SelectAll,
        "Select all",
        Some('A'),
        Some('\u{E8B3}'),
        Some(control('a')),
        WindowsRule::new("windows.action.role-select-all", STANDARD_MENUS),
    ),
    role(StandardActionRole::Find, "Find", Some('F'), Some('\u{E721}'), Some(control('f')), WindowsRule::new("windows.action.role-find", STANDARD_MENUS)),
    role(
        StandardActionRole::Delete,
        "Delete",
        Some('D'),
        Some('\u{E74D}'),
        Some(plain(WindowsVirtualKey::DELETE)),
        WindowsRule::new("windows.action.role-delete", STANDARD_MENUS),
    ),
    role(StandardActionRole::Rename, "Rename", None, Some('\u{E8AC}'), Some(plain(function(2))), WindowsRule::new("windows.action.role-rename", ACCELERATORS)),
    role(
        StandardActionRole::Properties,
        "Properties",
        Some('R'),
        Some('\u{E946}'),
        Some(WindowsKeyChord { alt: true, ..plain(WindowsVirtualKey::RETURN) }),
        WindowsRule::new("windows.action.role-properties", MENUS),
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
    WindowsRoleRule { role, words: WindowsRoleWords::Words(words), access_key, glyph, accelerator, rule }
}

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
        "no source found; the glyphs are in Microsoft's list, which does not say what they are for, and which of them conveys which intent is our own \
         choice: https://learn.microsoft.com/windows/apps/design/style/segoe-fluent-icons-font",
    );
    WindowsGlyphRule { intent, glyph, rule }
}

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
                WindowsMenuEntry::Role(StandardActionRole::Open),
                WindowsMenuEntry::Role(StandardActionRole::OpenRecent),
                WindowsMenuEntry::Role(StandardActionRole::Close),
            ],
            &[WindowsMenuEntry::Groups],
            &[WindowsMenuEntry::Role(StandardActionRole::Properties)],
            &[WindowsMenuEntry::Role(StandardActionRole::Quit)],
        ]),
        rule: WindowsRule::new("windows.classic-menu.file", STANDARD_MENUS),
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
        rule: WindowsRule::new("windows.classic-menu.edit", STANDARD_MENUS),
    },
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::View,
        title: "View",
        access_key: 'V',
        sections: Cow::Borrowed(&[&[WindowsMenuEntry::Groups]]),
        rule: WindowsRule::new("windows.classic-menu.view", STANDARD_MENUS),
    },
    WindowsClassicMenuRule {
        menu: WindowsStandardMenu::Tools,
        title: "Tools",
        access_key: 'T',
        sections: Cow::Borrowed(&[&[WindowsMenuEntry::Groups], &[WindowsMenuEntry::Role(StandardActionRole::Preferences)]]),
        rule: WindowsRule::new("windows.classic-menu.tools", STANDARD_MENUS),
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
        rule: WindowsRule::new("windows.classic-menu.help", STANDARD_MENUS),
    },
];

/// "Prefer task-oriented menu categories over generic categories."
const GROUPS: &[WindowsGroupRule] = &[
    group(ActionGroupAbout::Application, false, WindowsStandardMenu::Tools, WindowsRule::new("windows.group.application", STANDARD_MENUS)),
    group(ActionGroupAbout::DocumentLifecycle, false, WindowsStandardMenu::File, WindowsRule::new("windows.group.lifecycle", STANDARD_MENUS)),
    group(ActionGroupAbout::DocumentContent, true, WindowsStandardMenu::Edit, WindowsRule::new("windows.group.content", MENUS)),
    group(ActionGroupAbout::Selection, true, WindowsStandardMenu::Edit, WindowsRule::new("windows.group.selection", MENUS)),
    group(ActionGroupAbout::Presentation, false, WindowsStandardMenu::View, WindowsRule::new("windows.group.presentation", STANDARD_MENUS)),
    group(ActionGroupAbout::Navigation, true, WindowsStandardMenu::View, WindowsRule::new("windows.group.navigation", MENUS)),
    group(ActionGroupAbout::Help, false, WindowsStandardMenu::Help, WindowsRule::new("windows.group.help", STANDARD_MENUS)),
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
        rule: WindowsRule::new("windows.column.identifying-has-the-icon", LIST_VIEWS),
    },
    WindowsColumnRule {
        standing: ColumnStanding::ShownByDefault,
        width: None,
        shows_icon: false,
        initially_visible: true,
        rule: WindowsRule::new("windows.column.shown", LIST_VIEWS),
    },
    // "Display the most useful columns by default and allow users to add or remove
    // columns as needed."
    WindowsColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        width: None,
        shows_icon: false,
        initially_visible: false,
        rule: WindowsRule::new("windows.column.on-request-in-the-header-menu", LIST_VIEWS),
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

const FILE_DIALOG: WindowsRule = WindowsRule::new("windows.gather.file-dialog", COMMON_DIALOGS);
const FORM: WindowsRule = WindowsRule::new("windows.gather.form", PROMPTS);

const GATHERING: &[WindowsGatheringRule] = &[
    file(WindowsAskedValue::ExistingFile, WindowsFileDialogMode::Open, None),
    file(WindowsAskedValue::ExistingFiles, WindowsFileDialogMode::OpenMultiple, None),
    file(WindowsAskedValue::DestinationDirectory, WindowsFileDialogMode::PickFolder, Some("Select folder")),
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

const CHOICES: &[WindowsChoiceRule] = &[
    WindowsChoiceRule { role: QuestionChoiceRole::Proceed, may_be_default: true },
    WindowsChoiceRule { role: QuestionChoiceRole::Alternative, may_be_default: false },
    WindowsChoiceRule { role: QuestionChoiceRole::ProceedDestructively, may_be_default: false },
    WindowsChoiceRule { role: QuestionChoiceRole::Decline, may_be_default: false },
    WindowsChoiceRule { role: QuestionChoiceRole::Cancel, may_be_default: false },
];
