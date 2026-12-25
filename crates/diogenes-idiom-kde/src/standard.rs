//! KDE Plasma as it is: every row of [`KdeIdiomRules::STANDARD`].
//!
//! Read on 2026-12-25: the guidelines (<https://develop.kde.org/hig/>, from their
//! source, <https://invent.kde.org/documentation/develop-kde-org>), KDE Frameworks
//! 6.33.0, Ark and Dolphin 26.12.0; Ark was also run. A link into
//! `invent.kde.org` names the version. What the rules make of the archive manager,
//! and what they were tried on, is in `docs/research/kde-idiom-rules.md`.

use std::borrow::Cow;

use diogenes_plan::PlanCasing;
use diogenes_plan::kde::{
    KdeActionEffect, KdeActivationGesture, KdeCatalogActionMaker, KdeCollectionExtent, KdeColumnWidth, KdeFileDialogMode, KdeFormControl, KdeJobSurface, KdeMessageType,
    KdePanelHost, KdeSetupGuiOptions, KdeStandardAction, KdeToolBarPriority,
};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole};
use diogenes_ui_model::CellValueType;

use crate::rules::*;

const HIG_MENUS: &str = "https://develop.kde.org/hig/layout_and_nav/#menus";
const HIG_CASE: &str = "https://develop.kde.org/hig/text_and_labels/#capitalization-and-punctuation";
const HIG_PLACEHOLDERS: &str = "https://develop.kde.org/hig/text_and_labels/#placeholders";
/// "In a content consumption app, show a placeholder message to open a file".
const HIG_WELCOMING: &str = "https://develop.kde.org/hig/simple_by_default/#be-welcoming-not-demanding-or-baffling";
const HIG_INPUT: &str = "https://develop.kde.org/hig/getting_input/";
const HIG_STATUS: &str = "https://develop.kde.org/hig/status_changes/";
/// The names, words, icons and keys of the standard actions.
const STANDARD_ACTIONS: &str = "https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/gui/kstandardactions_p.h";
const STANDARD_SHORTCUTS: &str = "https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/gui/kstandardshortcut.cpp";
const UI_STANDARDS: &str = "https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/ui_standards.rc";
const MAIN_WINDOW: &str = "https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiwindow.cpp";
const HELP_MENU: &str = "https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/khelpmenu.cpp";
const MESSAGE_BOX: &str = "https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h";
const ARK_RC: &str = "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/ark_part.rc";
const ARK_PART: &str = "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp";
const ARK_VIEW: &str = "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp";
const ARK_WINDOW: &str = "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/mainwindow.cpp";
const DOLPHIN_RC: &str = "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinui.rc";
const DOLPHIN_WINDOW: &str = "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp";

impl KdeIdiomRules {
    /// KDE Plasma as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        delete_to_trash: KdeRule::new("kde.action.delete-is-move-to-trash", DOLPHIN_RC),
        // Text, icon and shortcut of its own, in the window's collection.
        named_action: KdeRule::new("kde.action.named", ARK_PART),
        icons: Cow::Borrowed(ICON_INTENTS),
        taken_shortcuts: KdeTakenShortcutsRule {
            taken: Cow::Borrowed(TAKEN),
            rule: KdeRule::new("kde.action.shortcut-is-taken", STANDARD_SHORTCUTS),
        },
        // "Set shortcuts using modifier and alphanumeric keys; never just a function
        // key, as these can be hard to access on laptops."
        no_bare_function_keys: KdeRule::new(
            "kde.action.no-bare-function-keys",
            "https://develop.kde.org/hig/layout_and_nav/#common-layouts-and-responsiveness",
        ),
        wording: KdeWordingRules {
            titles: (PlanCasing::Title, KdeRule::new("kde.wording.title-case", HIG_CASE)),
            labels: (PlanCasing::Sentence, KdeRule::new("kde.wording.sentence-case", HIG_CASE)),
            // "If it always requires additional user input before it completes". Being
            // asked whether one is sure does not count: KDE's own "Delete" has none.
            ellipsis: KdeRule::new("kde.wording.ellipsis", "https://develop.kde.org/hig/text_and_labels/#ellipses"),
            // "Manually assign accelerator keys only for text in buttons, radio
            // buttons, checkboxes, and switches (in other places, they are
            // auto-generated)." Ark writes them for some menu items all the same.
            access_keys: KdeRule::new("kde.wording.access-keys", "https://develop.kde.org/hig/text_and_labels/"),
        },

        catalog: Cow::Borrowed(CATALOG),

        standards: KdeStandardsFile {
            menus: Cow::Borrowed(STANDARD_MENUS),
            own_menus_before: "bookmarks",
            tool_bar: STANDARD_TOOL_BAR,
            placed: KdeRule::new("kde.standards.places-by-name", UI_STANDARDS),
        },
        groups: Cow::Borrowed(GROUPS),
        own_title_is_taken: KdeRule::new(
            "kde.menu.own-title-is-taken",
            "docs/decisions/0019-owner-directions-2026-12-25.md D1: KDE gives no good answer (Ark renames KDE's File menu), so KDE's File \
             and Edit stay, as on macOS and Windows, and what is done to the selection is in Edit",
        ),
        groups_apart: KdeRule::new("kde.menu.groups-apart", "https://develop.kde.org/hig/layout_and_nav/#grouping"),

        tool_bar: Cow::Borrowed(&[
            KdeProminenceRule {
                prominence: ActionProminence::InView,
                on_tool_bar: Some(KdeToolBarPriority::Normal),
                // "Determine which functionality is most important to your app and keep
                // it visible by default; don't hide it behind menus".
                rule: KdeRule::new("kde.toolbar.in-view", "https://develop.kde.org/hig/simple_by_default/"),
            },
            KdeProminenceRule {
                prominence: ActionProminence::InViewIfRoom,
                on_tool_bar: Some(KdeToolBarPriority::Low),
                // `<Action priority="0">` for what is there and has no text.
                rule: KdeRule::new("kde.toolbar.if-room-is-icon-only", DOLPHIN_RC),
            },
            KdeProminenceRule {
                prominence: ActionProminence::Reachable,
                on_tool_bar: None,
                // "The menubar shows all possible actions in the app."
                rule: KdeRule::new("kde.toolbar.rest-is-in-menus", HIG_MENUS),
            },
        ]),
        tool_bar_selection: KdeRule::new("kde.toolbar.selection-set-off", ARK_RC),
        tool_bar_hamburger: KdeRule::new("kde.toolbar.hamburger-last", ARK_RC),
        hamburger_menu: KdeHamburgerRule {
            standard_menus: Cow::Borrowed(&["settings"]),
            // "Don't put standard app and window management actions like 'Quit' and
            // 'Minimize' in a hamburger menu."
            omits: Cow::Borrowed(&[StandardActionRole::Close, StandardActionRole::Quit]),
            rule: KdeRule::new("kde.hamburger.what-matters", HIG_MENUS),
        },

        context_menu: KdeRule::new("kde.context-menu.selection-actions", ARK_RC),
        context_activation_first: KdeRule::new("kde.context-menu.activation-first", ARK_RC),
        context_by_relevance: KdeRule::new(
            "kde.context-menu.by-relevance",
            "no source found; the guidelines do not say, and it is what the definition's order is for (0002 D4.2)",
        ),

        setup_gui: KdeSetupGuiRule {
            options: KdeSetupGuiOptions { tool_bar: true, keys: true, status_bar: false, save: true, create: true },
            rule: KdeRule::new("kde.window.setup-gui", "docs/decisions/0018-plan-type-gaps.md item 2"),
        },
        menu_bar_at_first: KdeMenuBarRule {
            is_visible: false,
            // Line 229. Ark's line 212 hides it as well ("hide menubar by default in
            // code", commit 3451b145e), and before 26.12 its configuration did; that
            // the line comes to nothing is a mistake of Ark's.
            rule: KdeRule::new("kde.window.menu-bar-hidden-at-first", DOLPHIN_WINDOW),
        },
        browser_window: KdeWindowRule {
            // 47 by 31 of the 18 pixels the guidelines want window sizes to be a
            // multiple of: the nearest to the 853 by 533 that Ark opens with, and the
            // height of a menu bar more.
            width: 846,
            height: 558,
            rule: KdeRule::new(
                "kde.window.browser",
                "https://develop.kde.org/hig/layout_and_nav/#spacings-and-sizes",
            ),
        },
        fact_sheet_window: KdeWindowRule {
            // Our own, in the same multiples: a dialog grows with what is in it.
            width: 450,
            height: 450,
            rule: KdeRule::new("kde.window.fact-sheet", "https://develop.kde.org/hig/displaying_content/#page-vs-dialog-vs-overlaysheet"),
        },
        // "If the dialog was opened from a button or menu item, echo its label in the
        // dialog title."
        dialog_title: KdeRule::new("kde.window.dialog-echoes-its-command", "https://develop.kde.org/hig/text_and_labels/#window-titles"),
        empty_start: KdeRule::new("kde.start.browser-with-placeholder", HIG_WELCOMING),

        collection: KdeRule::new("kde.part.collection", ARK_VIEW),
        hierarchy: KdeHierarchyRule {
            // The guidelines want few trees, "only … where the content being shown
            // already has an inherent tree-like structure". An archive has.
            shows: KdeCollectionExtent::Tree,
            rule: KdeRule::new("kde.collection.tree", ARK_VIEW),
        },
        activation: KdeActivationRule {
            gesture: KdeActivationGesture::SystemSetting,
            rule: KdeRule::new("kde.collection.system-setting-opens", "https://doc.qt.io/qt-6/qabstractitemview.html#activated"),
        },
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        column_width: KdeRule::new(
            "kde.column.width-by-value",
            "no source found; the widths are our own, enough for such values in Breeze's font. Ark's follow the contents \
             (`ResizeToContents`), which would have to look at every row",
        ),
        location: KdeRule::new("kde.part.location-only-by-folder", "docs/decisions/0002-abstraction-vocabulary.md D5.3"),
        filter: KdeFilterRule {
            // "'Search', 'Enter file name', etc. Don't end with an ellipsis character".
            placeholder: "Search",
            rule: KdeRule::new("kde.part.filter", HIG_PLACEHOLDERS),
        },
        detail_in_browser: KdePanelRule {
            host: KdePanelHost::DockWidget,
            title: "Information",
            rule: KdeRule::new("kde.part.detail-in-browser", DOLPHIN_WINDOW),
        },
        detail_in_fact_sheet: KdeRule::new(
            "kde.part.detail-in-fact-sheet",
            "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/propertiesdialog.ui",
        ),
        placeholder: KdePlaceholderRule {
            page: KdeRule::new("kde.part.placeholder", HIG_WELCOMING),
            // "… and ideally a … button the user can click on to proceed or add
            // content to the view."
            way_out: KdeRule::new("kde.placeholder.way-out", HIG_WELCOMING),
        },
        notice: KdeNoticeRule {
            message_type: KdeMessageType::Information,
            // It is there for as long as it is true.
            closable: false,
            rule: KdeRule::new("kde.part.notice", HIG_STATUS),
        },

        gathering: Cow::Borrowed(GATHERING),
        one_dialog: KdeRule::new("kde.gather.one-dialog", "https://develop.kde.org/hig/getting_input/#interrupting-the-user-to-ask-for-input"),
        open_lists_documents: KdeRule::new("kde.gather.open-lists-documents", ARK_WINDOW),
        consequences: Cow::Borrowed(&[
            KdeConsequenceRule {
                reversal: OperationReversal::RecoverableFromTrash,
                asks: None,
                // "The default value for confirmations is true for delete and false for
                // trash."
                rule: KdeRule::new(
                    "kde.consequence.no-question-before-trash",
                    "https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/widgetsaskuseractionhandler.cpp",
                ),
            },
            KdeConsequenceRule {
                reversal: OperationReversal::Irreversible,
                asks: Some("This cannot be undone."),
                rule: KdeRule::new("kde.consequence.ask-if-irreversible", ARK_PART),
            },
        ]),
        choices: Cow::Borrowed(CHOICES),
        question: KdeRule::new("kde.question.message-box", MESSAGE_BOX),

        jobs: KdeJobRule {
            with_window: Cow::Borrowed(&[KdeJobSurface::KioJobTracker, KdeJobSurface::WindowJobTracker]),
            without_window: Cow::Borrowed(&[KdeJobSurface::KioJobTracker]),
            reports_progress_immediately: false,
            rule: KdeRule::new("kde.job.both-trackers", ARK_PART),
        },
        automation: KdeRule::new("kde.automation.dbus-names", "docs/decisions/0004-kde-frontend.md D5.5"),
    };
}

/// The place of each role's row. Exhaustive: a new role stops this from compiling
/// until it has a row, and [`rows_are_in_place`] checks that the row is there.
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

const fn place_of_prominence(prominence: ActionProminence) -> usize {
    match prominence {
        ActionProminence::InView => 0,
        ActionProminence::InViewIfRoom => 1,
        ActionProminence::Reachable => 2,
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

const fn place_of_reversal(reversal: OperationReversal) -> usize {
    match reversal {
        OperationReversal::RecoverableFromTrash => 0,
        OperationReversal::Irreversible => 1,
    }
}

/// This one is also the order in which choices take the buttons.
const fn place_of_choice(role: QuestionChoiceRole) -> usize {
    match role {
        QuestionChoiceRole::Proceed => 0,
        QuestionChoiceRole::ProceedDestructively => 1,
        QuestionChoiceRole::Alternative => 2,
        QuestionChoiceRole::Decline => 3,
        QuestionChoiceRole::Cancel => 4,
    }
}

const fn place_of_asked(asked: KdeAskedValue) -> usize {
    match asked {
        KdeAskedValue::ExistingFile => 0,
        KdeAskedValue::ExistingFiles => 1,
        KdeAskedValue::DestinationDirectory => 2,
        KdeAskedValue::NewFile => 3,
        KdeAskedValue::Entries => 4,
        KdeAskedValue::Flag => 5,
        KdeAskedValue::Choice => 6,
        KdeAskedValue::Number => 7,
        KdeAskedValue::Text => 8,
        KdeAskedValue::Secret => 9,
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
    ICON_INTENTS, intent at place_of_intent, 8 rows;
    GROUPS, about at place_of_subject, 7 rows;
    COLUMNS, standing at place_of_standing, 3 rows;
    COLUMN_WIDTHS, value at place_of_value, 7 rows;
    CHOICES, role at place_of_choice, 5 rows;
    GATHERING, asked at place_of_asked, 10 rows;
    in_a_const(&KdeIdiomRules::STANDARD.tool_bar), prominence at place_of_prominence, 3 rows;
    in_a_const(&KdeIdiomRules::STANDARD.consequences), reversal at place_of_reversal, 2 rows;
}

/// The rows of a table that is written in place.
const fn in_a_const<Row: Clone>(table: &KdeRuleTable<Row>) -> &[Row] {
    match table {
        Cow::Borrowed(rows) => rows,
        Cow::Owned(_) => panic!("a standard table is borrowed"),
    }
}

/// Words, icons and keys are KDE's and are not repeated here; a verb is, for the
/// title of a dialog, where `KStandardAction` has no say.
const ROLES: &[KdeRoleRule] = &[
    standard(StandardActionRole::New, KdeStandardAction::New, "New", "kde.action.role-new"),
    standard(StandardActionRole::Open, KdeStandardAction::Open, "Open", "kde.action.role-open"),
    standard(StandardActionRole::OpenRecent, KdeStandardAction::OpenRecent, "Open Recent", "kde.action.role-open-recent"),
    standard(StandardActionRole::Close, KdeStandardAction::Close, "Close", "kde.action.role-close"),
    standard(StandardActionRole::Quit, KdeStandardAction::Quit, "Quit", "kde.action.role-quit"),
    standard(StandardActionRole::Preferences, KdeStandardAction::Preferences, "Configure", "kde.action.role-preferences"),
    KdeRoleRule {
        role: StandardActionRole::About,
        is: KdeRoleAction::HelpMenu("help_about_app"),
        verb: "About",
        rule: KdeRule::new("kde.action.role-about", HELP_MENU),
    },
    KdeRoleRule {
        role: StandardActionRole::Help,
        is: KdeRoleAction::HelpMenu("help_contents"),
        verb: "Help",
        rule: KdeRule::new("kde.action.role-help", HELP_MENU),
    },
    standard(StandardActionRole::Cut, KdeStandardAction::Cut, "Cut", "kde.action.role-cut"),
    standard(StandardActionRole::Copy, KdeStandardAction::Copy, "Copy", "kde.action.role-copy"),
    standard(StandardActionRole::Paste, KdeStandardAction::Paste, "Paste", "kde.action.role-paste"),
    standard(StandardActionRole::SelectAll, KdeStandardAction::SelectAll, "Select All", "kde.action.role-select-all"),
    standard(StandardActionRole::Find, KdeStandardAction::Find, "Find", "kde.action.role-find"),
    // For good. What goes to the trash is `delete_to_trash`'s.
    standard(StandardActionRole::Delete, KdeStandardAction::DeleteFile, "Delete", "kde.action.role-delete"),
    standard(StandardActionRole::Rename, KdeStandardAction::RenameFile, "Rename", "kde.action.role-rename"),
    KdeRoleRule {
        role: StandardActionRole::Properties,
        is: KdeRoleAction::Ours { words: "Properties", access_key: 'p', icon: "document-properties", shortcuts: &["Alt+Return"] },
        verb: "Properties",
        rule: KdeRule::new("kde.action.role-properties", ARK_PART),
    },
];

const fn standard(role: StandardActionRole, is: KdeStandardAction, verb: &'static str, id: &'static str) -> KdeRoleRule {
    KdeRoleRule { role, is: KdeRoleAction::KStandardAction(is), verb, rule: KdeRule::new(id, STANDARD_ACTIONS) }
}

const ICON_INTENTS: &[KdeIconRule] = &[
    icon(SemanticIcon::Document, "x-office-document"),
    icon(SemanticIcon::Container, "package-x-generic"),
    icon(SemanticIcon::Folder, "folder"),
    // These two and "checkmark" are Ark's own choices (`part/part.cpp`).
    icon(SemanticIcon::Extract, "archive-extract"),
    icon(SemanticIcon::Insert, "archive-insert"),
    icon(SemanticIcon::Preview, "document-preview"),
    icon(SemanticIcon::Verify, "checkmark"),
    icon(SemanticIcon::Settings, "configure"),
];

const fn icon(intent: SemanticIcon, icon: &'static str) -> KdeIconRule {
    let rule = KdeRule::new(
        "kde.icon.by-intent",
        "no source found; the icons are Breeze's, some as Ark uses them, and which of them conveys which intent is our own choice: \
         https://invent.kde.org/frameworks/breeze-icons/-/tree/v6.33.0/icons",
    );
    KdeIconRule { intent, icon, rule }
}

/// The default keys of `KStandardShortcut`, but for the ones that only a line of
/// text or a tab bar listens to: Ark gives one of those, Ctrl+E, to Extract.
const TAKEN: &[(&str, &str)] = &[
    ("Ctrl+O", "Open"),
    ("Ctrl+N", "New"),
    ("Ctrl+W", "Close"),
    ("Ctrl+Esc", "Close"),
    ("Ctrl+S", "Save"),
    ("Ctrl+Shift+S", "SaveAs"),
    ("Ctrl+P", "Print"),
    ("Ctrl+Q", "Quit"),
    ("Ctrl+Z", "Undo"),
    ("Ctrl+Shift+Z", "Redo"),
    ("Ctrl+X", "Cut"),
    ("Shift+Del", "Cut, DeleteFile"),
    ("Ctrl+C", "Copy"),
    ("Ctrl+V", "Paste"),
    ("Ctrl+A", "SelectAll"),
    ("Ctrl+Shift+A", "Deselect"),
    ("Ctrl+F", "Find"),
    ("F3", "FindNext"),
    ("Shift+F3", "FindPrev"),
    ("Ctrl+R", "Replace"),
    ("Alt+Up", "Up"),
    ("Alt+Left", "Back"),
    ("Alt+Right", "Forward"),
    ("Alt+Shift+Left", "DocumentBack"),
    ("Alt+Shift+Right", "DocumentForward"),
    ("F5", "Reload"),
    ("Ctrl+G", "GotoLine"),
    ("Ctrl+B", "AddBookmark"),
    ("Ctrl++", "ZoomIn"),
    ("Ctrl+=", "ZoomIn"),
    ("Ctrl+-", "ZoomOut"),
    ("Ctrl+0", "ActualSize"),
    ("Ctrl+Shift+F", "FullScreen"),
    ("F11", "FullScreen"),
    ("Ctrl+M", "ShowMenubar"),
    ("F1", "Help"),
    ("Shift+F1", "WhatsThis"),
    ("Ctrl+Alt+,", "KeyBindings"),
    ("Ctrl+Shift+,", "Preferences"),
    ("F2", "RenameFile"),
    ("Del", "MoveToTrash"),
    ("Ctrl+H", "ShowHideHiddenFiles"),
    ("Alt+.", "ShowHideHiddenFiles"),
    ("Ctrl+Shift+N", "CreateFolder"),
    ("F10", "OpenMainMenu"),
    ("Shift+F10", "OpenContextMenu"),
    // Not in that table: `KXmlGuiWindow`'s constructor.
    ("Ctrl+Alt+I", "open_kcommand_bar"),
];

/// `KXmlGuiWindow` makes all but three of them whether or not we want them
/// (0018, "What was checked"). `help_donate` is no row: it is made only for apps
/// whose bugs go to KDE, and a definition has an issue tracker of its own.
const CATALOG: &[KdeCatalogRule] = &[
    KdeCatalogRule {
        name: "options_show_menubar",
        made_by: KdeCatalogActionMaker::KStandardAction(KdeStandardAction::ShowMenubar),
        effect: KdeActionEffect::FrameworkHandles,
        supplied: KdeCatalogOccasion::Always,
        rule: KdeRule::new("kde.catalog.show-menubar", ARK_WINDOW),
    },
    KdeCatalogRule {
        name: "hamburger_menu",
        made_by: KdeCatalogActionMaker::KStandardAction(KdeStandardAction::HamburgerMenu),
        effect: KdeActionEffect::FrameworkHandles,
        supplied: KdeCatalogOccasion::Always,
        // "Use KHamburgerMenu to give a medium-to-large app both a menu bar and a
        // hamburger menu."
        rule: KdeRule::new("kde.catalog.hamburger-menu", HIG_MENUS),
    },
    // `ui_standards.rc` puts it above Quit; `kstandardshortcut.cpp` gives it Ctrl+W.
    // What it closes is not alike everywhere. Dolphin's (dolphinmainwindow.cpp 1865,
    // dolphintabwidget.cpp 397-406) closes the tab, and with the last one the window.
    // Okular's (shell/shell.cpp 498, 921) closes the tab, and with the last one only
    // the document. Gwenview and Ark have none, only Quit. Dolphin's is the rule.
    KdeCatalogRule {
        name: "file_close",
        made_by: KdeCatalogActionMaker::KStandardAction(KdeStandardAction::Close),
        effect: KdeActionEffect::CloseWindow,
        supplied: KdeCatalogOccasion::Always,
        rule: KdeRule::new(
            "kde.catalog.close-tab-else-window",
            "docs/decisions/0019-owner-directions-2026-12-25.md D2; closes the tab, and with the last tab the window, as Dolphin does: \
             https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp#L397",
        ),
    },
    KdeCatalogRule {
        name: "options_configure_keybinding",
        made_by: KdeCatalogActionMaker::SetupGuiKeys,
        effect: KdeActionEffect::FrameworkHandles,
        supplied: KdeCatalogOccasion::Always,
        rule: SETUP_GUI_MAKES,
    },
    KdeCatalogRule {
        name: "options_configure_toolbars",
        made_by: KdeCatalogActionMaker::SetupGuiToolBar,
        effect: KdeActionEffect::FrameworkHandles,
        supplied: KdeCatalogOccasion::Always,
        rule: SETUP_GUI_MAKES,
    },
    KdeCatalogRule {
        name: "open_kcommand_bar",
        made_by: KdeCatalogActionMaker::MainWindow,
        effect: KdeActionEffect::FrameworkHandles,
        supplied: KdeCatalogOccasion::Always,
        rule: SETUP_GUI_MAKES,
    },
    from_the_help_menu("help_contents", KdeCatalogOccasion::Always),
    from_the_help_menu("help_whats_this", KdeCatalogOccasion::Always),
    from_the_help_menu("help_report_bug", KdeCatalogOccasion::WithAnIssueTracker),
    from_the_help_menu("switch_application_language", KdeCatalogOccasion::Always),
    from_the_help_menu("help_about_app", KdeCatalogOccasion::Always),
    from_the_help_menu("help_about_kde", KdeCatalogOccasion::Always),
];

const SETUP_GUI_MAKES: KdeRule = KdeRule::new("kde.catalog.main-window", MAIN_WINDOW);

const fn from_the_help_menu(name: &'static str, supplied: KdeCatalogOccasion) -> KdeCatalogRule {
    KdeCatalogRule { name, made_by: KdeCatalogActionMaker::HelpMenu, effect: KdeActionEffect::FrameworkHandles, supplied, rule: KdeRule::new("kde.catalog.help-menu", HELP_MENU) }
}

use KdeStandardEntry::{Action, OwnEntries, Separator};

/// `ui_standards.rc`, version 24, without its named merge points and without its
/// menus for KDE's games, which are there only for actions with a game's names.
/// `tests/ui_standards.rs` compares this with the file.
const STANDARD_MENUS: &[KdeStandardContainer] = &[
    KdeStandardContainer {
        name: "file",
        title: "File",
        entries: &[
            Action("file_new"),
            Action("file_open"),
            Action("file_open_recent"),
            Separator,
            Action("file_save"),
            Action("file_save_as"),
            Action("file_save_all"),
            Action("file_revert"),
            Action("file_revert_all"),
            Separator,
            Action("file_print"),
            Action("file_print_preview"),
            Action("file_mail"),
            Separator,
            OwnEntries,
            Separator,
            Action("file_close"),
            Action("file_close_all"),
            Separator,
            Action("file_quit"),
        ],
    },
    KdeStandardContainer {
        name: "edit",
        title: "Edit",
        entries: &[
            Action("edit_undo"),
            Action("edit_redo"),
            Separator,
            Action("edit_cut"),
            Action("edit_copy"),
            Action("edit_paste"),
            Action("edit_clear"),
            Separator,
            Action("edit_select_all"),
            Action("edit_deselect"),
            Separator,
            Action("edit_find"),
            Action("edit_find_next"),
            Action("edit_find_prev"),
            Action("edit_replace"),
            Separator,
            OwnEntries,
        ],
    },
    KdeStandardContainer {
        name: "view",
        title: "View",
        entries: &[
            Action("view_actual_size"),
            Action("view_fit_to_page"),
            Action("view_fit_to_width"),
            Action("view_fit_to_height"),
            Separator,
            Action("view_zoom_in"),
            Action("view_zoom_out"),
            Action("view_zoom"),
            Separator,
            Action("view_redisplay"),
            Separator,
            OwnEntries,
            Separator,
            Action("fullscreen"),
        ],
    },
    KdeStandardContainer {
        name: "go",
        title: "Go",
        entries: &[
            Action("go_up"),
            Action("go_back"),
            Action("go_forward"),
            Action("go_home"),
            Separator,
            Action("go_previous"),
            Action("go_next"),
            Action("go_goto_page"),
            Action("go_goto_line"),
            Action("go_goto"),
            Separator,
            Action("go_first"),
            Action("go_last"),
            Separator,
            Action("go_document_back"),
            Action("go_document_forward"),
            Separator,
            OwnEntries,
        ],
    },
    KdeStandardContainer {
        name: "bookmarks",
        title: "Bookmarks",
        entries: &[Action("bookmark_add"), Action("bookmark_edit"), Separator, OwnEntries],
    },
    KdeStandardContainer { name: "tools", title: "Tools", entries: &[Action("tools_spelling"), OwnEntries] },
    KdeStandardContainer {
        name: "settings",
        title: "Settings",
        entries: &[
            OwnEntries,
            Separator,
            Action("options_show_menubar"),
            Action("options_show_toolbar"),
            Action("options_show_statusbar"),
            Separator,
            Action("options_save_options"),
            Action("options_game_difficulty"),
            Separator,
            Action("switch_application_language"),
            Action("options_configure_keybinding"),
            Action("options_configure_toolbars"),
            Action("options_configure_notifications"),
            Action("options_configure_carddecks"),
            Action("options_configure_highscores"),
            Action("options_configure"),
        ],
    },
    KdeStandardContainer {
        name: "help",
        title: "Help",
        entries: &[
            Action("help_contents"),
            Action("help_whats_this"),
            Action("open_kcommand_bar"),
            Separator,
            OwnEntries,
            Action("help_report_bug"),
            Separator,
            Action("help_donate"),
            Separator,
            Action("help_about_app"),
            Action("help_about_kde"),
        ],
    },
];

const STANDARD_TOOL_BAR: KdeStandardContainer = KdeStandardContainer {
    name: "mainToolBar",
    title: "Main Toolbar",
    entries: &[
        Action("file_new"),
        Action("file_open"),
        Action("file_save"),
        Action("file_print"),
        Action("file_print_preview"),
        Action("file_mail"),
        Separator,
        Action("edit_undo"),
        Action("edit_redo"),
        Action("edit_cut"),
        Action("edit_copy"),
        Action("edit_paste"),
        Separator,
        Action("edit_find"),
        Action("view_zoom"),
        Separator,
        Action("go_previous"),
        Action("go_next"),
        Action("go_home"),
        Separator,
        OwnEntries,
        Action("help"),
    ],
};

/// Ark's "Archive" and "File" (which means the entry) are each a group with a
/// noun; so are Kate's "Projects" and "Sessions". What has none is where Dolphin
/// and the skeleton have it.
const GROUPS: &[KdeGroupRule] = &[
    group(ActionGroupAbout::Application, "settings", false),
    group(ActionGroupAbout::DocumentLifecycle, "file", false),
    group(ActionGroupAbout::DocumentContent, "file", true),
    group(ActionGroupAbout::Selection, "edit", true),
    group(ActionGroupAbout::Presentation, "view", false),
    group(ActionGroupAbout::Navigation, "go", false),
    group(ActionGroupAbout::Help, "help", false),
];

const fn group(about: ActionGroupAbout, menu: &'static str, own_menu_if_noun: bool) -> KdeGroupRule {
    KdeGroupRule {
        about,
        menu,
        own_menu_if_noun,
        rule: KdeRule::new("kde.menu.by-subject", UI_STANDARDS),
        own_menu: KdeRule::new("kde.menu.group-with-noun-is-top-level", ARK_RC),
    }
}

/// "Lists of items with 3 or more pieces of data per list item … Put each piece of
/// data in its own column" (displaying_content). The name first, with the icon.
const COLUMNS: &[KdeColumnRule] = &[
    KdeColumnRule {
        standing: ColumnStanding::Identifying,
        takes_the_rest: true,
        shows_icon: true,
        initially_visible: true,
        rule: KdeRule::new(
            "kde.column.identifying-takes-the-rest",
            "no source found; that the name is first and has the icon is so in Ark and Dolphin. That it takes the rest is our own \
             choice, because it is the longest and the one that says which row this is",
        ),
    },
    KdeColumnRule {
        standing: ColumnStanding::ShownByDefault,
        takes_the_rest: false,
        shows_icon: false,
        initially_visible: true,
        rule: KdeRule::new("kde.column.shown", "no source found; it is what the standing says"),
    },
    KdeColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        takes_the_rest: false,
        shows_icon: false,
        initially_visible: false,
        // "Additional Information", in the View menu and on the header.
        rule: KdeRule::new("kde.column.on-request-hidden", DOLPHIN_RC),
    },
];

const COLUMN_WIDTHS: &[KdeColumnWidthRule] = &[
    KdeColumnWidthRule { value: CellValueType::Text, width: KdeColumnWidth::Pixels(150) },
    KdeColumnWidthRule { value: CellValueType::ByteCount, width: KdeColumnWidth::Pixels(100) },
    KdeColumnWidthRule { value: CellValueType::Timestamp, width: KdeColumnWidth::Pixels(150) },
    KdeColumnWidthRule { value: CellValueType::Kind, width: KdeColumnWidth::Pixels(150) },
    KdeColumnWidthRule { value: CellValueType::Count, width: KdeColumnWidth::Pixels(100) },
    KdeColumnWidthRule { value: CellValueType::Ratio, width: KdeColumnWidth::Pixels(100) },
    KdeColumnWidthRule { value: CellValueType::Flag, width: KdeColumnWidth::Pixels(100) },
];

/// "For opening and saving files, use … FileDialog … Don't implement a custom
/// file-choosing UI."
const FILE: KdeRule = KdeRule::new("kde.gather.file-dialog", HIG_INPUT);
const FORM: KdeRule = KdeRule::new("kde.gather.form", HIG_INPUT);

const GATHERING: &[KdeGatheringRule] = &[
    KdeGatheringRule { asked: KdeAskedValue::ExistingFile, by: KdeGatheringMeans::File(KdeFileDialogMode::ExistingFile), rule: FILE },
    KdeGatheringRule { asked: KdeAskedValue::ExistingFiles, by: KdeGatheringMeans::File(KdeFileDialogMode::ExistingFiles), rule: FILE },
    KdeGatheringRule { asked: KdeAskedValue::DestinationDirectory, by: KdeGatheringMeans::File(KdeFileDialogMode::Directory), rule: FILE },
    KdeGatheringRule { asked: KdeAskedValue::NewFile, by: KdeGatheringMeans::File(KdeFileDialogMode::SaveFile), rule: FILE },
    KdeGatheringRule { asked: KdeAskedValue::Entries, by: KdeGatheringMeans::NoIdiom, rule: FORM },
    KdeGatheringRule { asked: KdeAskedValue::Flag, by: KdeGatheringMeans::Row(KdeFormControl::CheckBox), rule: FORM },
    // "For up to 10 items, or where vertical space is limited, use a ComboBox."
    KdeGatheringRule { asked: KdeAskedValue::Choice, by: KdeGatheringMeans::Row(KdeFormControl::ComboBox), rule: FORM },
    KdeGatheringRule { asked: KdeAskedValue::Number, by: KdeGatheringMeans::Row(KdeFormControl::SpinBox), rule: FORM },
    KdeGatheringRule { asked: KdeAskedValue::Text, by: KdeGatheringMeans::Row(KdeFormControl::LineEdit), rule: FORM },
    KdeGatheringRule {
        asked: KdeAskedValue::Secret,
        by: KdeGatheringMeans::Password(KdeFormControl::PasswordLineEdit),
        rule: KdeRule::new("kde.gather.password-dialog", "docs/decisions/0004-kde-frontend.md D1.5"),
    },
];

const CHOICES: &[KdeChoiceRule] = &[
    KdeChoiceRule { role: QuestionChoiceRole::Proceed, is_worded_by_kde: false, icon: None },
    KdeChoiceRule { role: QuestionChoiceRole::ProceedDestructively, is_worded_by_kde: false, icon: Some("edit-delete") },
    KdeChoiceRule { role: QuestionChoiceRole::Alternative, is_worded_by_kde: false, icon: None },
    KdeChoiceRule { role: QuestionChoiceRole::Decline, is_worded_by_kde: false, icon: None },
    KdeChoiceRule { role: QuestionChoiceRole::Cancel, is_worded_by_kde: true, icon: None },
];
