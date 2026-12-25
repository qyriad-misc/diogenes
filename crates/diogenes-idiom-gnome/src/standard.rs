//! GNOME as it is: every row of [`GnomeIdiomRules::STANDARD`].
//!
//! The guidelines were read on 2026-12-25 in their source, last changed on
//! 2026-06-20 (<https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig>,
//! commit `97028eac`), and the first-party apps on their main branches the same
//! day. What was read, and what the guidelines are silent about, is in
//! `docs/research/gnome-idiom-rules.md`.

use std::borrow::Cow;

use diogenes_plan::PlanCasing;
use diogenes_plan::gnome::{
    GnomeActionGroup, GnomeActivationGesture, GnomeCatalogAction, GnomeCollectionExtent, GnomeColumnWidth, GnomeCopyOutPolicy, GnomeDragOutPolicy, GnomeFileDialogMode,
    GnomeFormControl, GnomeJobSurface, GnomePlanCondition, GnomeResponseAppearance, GnomeSelectionIdiom, GnomeWhenDisabled,
};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole};
use diogenes_ui_model::CellValueType;

use crate::rules::*;

const MENUS: &str = "https://developer.gnome.org/hig/patterns/controls/menus.html";
const HEADER_BARS: &str = "https://developer.gnome.org/hig/patterns/containers/header-bars.html";
const SHORTCUTS: &str = "https://developer.gnome.org/hig/reference/keyboard.html";
const KEYBOARD: &str = "https://developer.gnome.org/hig/guidelines/keyboard.html";
const DIALOGS: &str = "https://developer.gnome.org/hig/patterns/feedback/dialogs.html";
const PLACEHOLDERS: &str = "https://developer.gnome.org/hig/patterns/feedback/placeholders.html";
const BANNERS: &str = "https://developer.gnome.org/hig/patterns/feedback/banners.html";
const WRITING: &str = "https://developer.gnome.org/hig/guidelines/writing-style.html";
const WINDOWS: &str = "https://developer.gnome.org/hig/patterns/containers/windows.html";
const UTILITY_PANES: &str = "https://developer.gnome.org/hig/patterns/containers/utility-panes.html";
const SEARCH: &str = "https://developer.gnome.org/hig/patterns/nav/search.html";
const SELECTION: &str = "https://developer.gnome.org/hig/patterns/containers/selection-mode.html";
const LISTS: &str = "https://developer.gnome.org/hig/patterns/containers/list-column-views.html";
const ICONS: &str = "https://developer.gnome.org/hig/guidelines/ui-icons.html";
const ACTIONS: &str = "https://developer.gnome.org/documentation/tutorials/actions.html";

impl GnomeIdiomRules {
    /// GNOME as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        named_action: GnomeRule::new("gnome.action.named", MENUS),
        icons: Cow::Borrowed(ICON_INTENTS),
        contexts: Cow::Borrowed(&[
            GnomeContextRule {
                relevant: GnomeRelevanceContext::App,
                group: GnomeActionGroup::App,
                in_header_when_disabled: GnomeWhenDisabled::Insensitive,
                rule: GnomeRule::new("gnome.action.app-group", ACTIONS),
            },
            GnomeContextRule {
                relevant: GnomeRelevanceContext::Scene,
                group: GnomeActionGroup::Win,
                // "The content of header bars can, and should, update along with
                // view or mode changes": what one does to a document leaves the
                // header bar with it.
                in_header_when_disabled: GnomeWhenDisabled::Hidden,
                rule: GnomeRule::new("gnome.action.win-group", ACTIONS),
            },
        ]),
        taken_shortcuts: GnomeTakenShortcutsRule {
            taken: Cow::Borrowed(TAKEN),
            rule: GnomeRule::new("gnome.action.shortcut-is-taken", SHORTCUTS),
        },
        no_alt_shortcuts: GnomeRule::new("gnome.action.no-alt-shortcuts", KEYBOARD),
        wording: GnomeWordingRules {
            headings: (PlanCasing::Title, GnomeRule::new("gnome.wording.header-capitals", WRITING)),
            ellipsis: GnomeRule::new("gnome.wording.ellipsis", WRITING),
            access_keys: GnomeRule::new("gnome.wording.access-keys", KEYBOARD),
            no_final_stop: GnomeRule::new("gnome.wording.no-final-stop", WRITING),
        },

        catalog: Cow::Borrowed(CATALOG),

        header: Cow::Borrowed(&[
            GnomeProminenceRule {
                prominence: ActionProminence::InView,
                in_header_when: Some(GnomePlanCondition::Always),
                rule: GnomeRule::new("gnome.header.primary-at-start", HEADER_BARS),
            },
            GnomeProminenceRule {
                prominence: ActionProminence::InViewIfRoom,
                in_header_when: Some(GnomePlanCondition::WindowAtLeast { sp: 550 }),
                rule: GnomeRule::new(
                    "gnome.header.if-room",
                    "no source found; the guidelines want few controls and name no width. 550sp is where libadwaita's own example \
                     takes controls out of a header bar, as read on 2026-12-25: \
                     https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/adaptive-layouts.html",
                ),
            },
            GnomeProminenceRule {
                prominence: ActionProminence::Reachable,
                in_header_when: None,
                rule: GnomeRule::new("gnome.header.few-controls", HEADER_BARS),
            },
        ]),
        header_icons: GnomeRule::new("gnome.header.recognised-icons", ICONS),
        header_search: GnomeRule::new(
            "gnome.header.search-at-end",
            "no source found; the guidelines put a search button in the header bar and do not say where. File Roller has it beside the \
             main menu, as read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c",
        ),
        header_title: GnomeRule::new(
            "gnome.header.document-title",
            "no source found; the guidelines want a heading and do not say which. File Roller's is the archive's name, and its own while \
             none is open, as read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c",
        ),
        primary_menu_button: GnomeControlRule {
            icon: "open-menu-symbolic",
            tooltip: "Main Menu",
            rule: GnomeRule::new("gnome.header.primary-menu-at-end", MENUS),
        },

        primary_menu: GnomeRule::new("gnome.menu.primary", MENUS),
        menu_by_group: GnomeRule::new("gnome.menu.by-group", MENUS),
        groups: Cow::Borrowed(GROUPS),
        menu_omits: GnomeRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Close, StandardActionRole::Quit]),
            rule: GnomeRule::new("gnome.menu.no-close-or-quit", MENUS),
        },
        menu_tail: GnomeMenuTailRule {
            items: Cow::Borrowed(&[
                GnomeTailItem::Role(StandardActionRole::Preferences),
                GnomeTailItem::Catalog(GnomeCatalogAction::KeyboardShortcuts),
                GnomeTailItem::Role(StandardActionRole::Help),
                GnomeTailItem::Role(StandardActionRole::About),
            ]),
            rule: GnomeRule::new("gnome.menu.standard-tail", MENUS),
        },
        menu_leaves_out_selection: GnomeRule::new("gnome.menu.selection-in-context-menu", SELECTION),
        menu_when_disabled: GnomeWhenDisabledRule {
            does: GnomeWhenDisabled::Insensitive,
            rule: GnomeRule::new(
                "gnome.menu.insensitive-when-disabled",
                "no source found; the guidelines do not say. It is what GTK does unasked, and File Roller leaves all items but one so, as \
                 read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/ui/menus.ui",
            ),
        },

        context_menu: GnomeRule::new("gnome.context-menu.selection-actions", SELECTION),
        context_activation_first: GnomeRule::new(
            "gnome.context-menu.activation-first",
            "no source found; follows File Roller, whose \"Open\" heads both its context menus, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/ui/menus.ui",
        ),
        context_by_relevance: GnomeRule::new("gnome.context-menu.by-relevance", MENUS),
        context_destructive_last: GnomeRule::new(
            "gnome.context-menu.destructive-last",
            "no source found; follows File Roller, whose \"Delete\" ends both its context menus, though not in a section of its own, as \
             read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/ui/menus.ui",
        ),

        shortcuts_dialog: GnomeRule::new("gnome.shortcuts.by-group", SHORTCUTS),

        browser_window: GnomeWindowRule {
            width: 890,
            height: 550,
            rule: GnomeRule::new(
                "gnome.window.browser",
                "no source found; the guidelines name no size. It is that of Files (`initial-size`), as read on 2026-12-25: \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.gnome.nautilus.gschema.xml",
            ),
        },
        fact_sheet_window: GnomeWindowRule {
            // The width of Files' properties window. The height is our own.
            width: 480,
            height: 480,
            rule: GnomeRule::new("gnome.window.fact-sheet", WINDOWS),
        },
        dialog_header: GnomeRule::new("gnome.header.dialog-title", DIALOGS),
        empty_start: GnomeRule::new("gnome.start.browser-with-placeholder", PLACEHOLDERS),

        collection: GnomeRule::new("gnome.part.collection", LISTS),
        hierarchy: GnomeHierarchyRule {
            shows: GnomeCollectionExtent::OneFolder,
            rule: GnomeRule::new("gnome.collection.one-folder-at-a-time", "docs/decisions/0010-gnome-frontend.md D4.2"),
        },
        activation: GnomeActivationRule {
            gesture: GnomeActivationGesture::DoubleClick,
            // The guidelines say to avoid double clicks
            // (guidelines/pointer-touch.html). The file manager does not.
            rule: GnomeRule::new(
                "gnome.collection.double-click-opens",
                "no source found; follows Files (`click-policy`), as read on 2026-12-25: \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.gnome.nautilus.gschema.xml",
            ),
        },
        selection: GnomeSelectionRule {
            idiom: GnomeSelectionIdiom::Extended,
            // The guidelines' selection mode, with a check box on each item, is for
            // "intensive content management" (`patterns/containers/selection-mode.html`),
            // and they do not say how a list without it selects.
            rule: GnomeRule::new(
                "gnome.collection.extended-selection",
                "no source found; the guidelines describe selection mode only. Follows Files, whose lists have a `GtkMultiSelection`, as read on \
                 2026-12-25: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-view-model.c",
            ),
        },
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        column_width: GnomeRule::new(
            "gnome.column.width-by-value",
            "no source found; follows File Roller (`SIZE_COLUMN_WIDTH`, `TIME_COLUMN_WIDTH`, `OTHER_COLUMN_WIDTH`), as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c",
        ),
        entry_transfer: GnomeTransferRule {
            drag: GnomeDragOutPolicy::ExtractAfterDrop,
            copy: GnomeCopyOutPolicy::ExtractOnPaste,
            rule: GnomeRule::new("gnome.transfer.after-drop", "docs/decisions/0010-gnome-frontend.md D5"),
        },
        location: GnomeRule::new("gnome.part.location", "docs/decisions/0010-gnome-frontend.md D4.2"),
        filter: GnomeRule::new("gnome.part.filter", SEARCH),
        detail_in_browser: GnomeUtilityPaneRule {
            // The guidelines name no width; Files collapses its own side view at
            // 682sp (`nautilus-window.blp`).
            beside_content_when: GnomePlanCondition::WindowAtLeast { sp: 682 },
            rule: GnomeRule::new("gnome.part.detail-in-browser", UTILITY_PANES),
        },
        detail_in_fact_sheet: GnomeRule::new(
            "gnome.part.detail-in-fact-sheet",
            "https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/style-classes.html#property-rows",
        ),
        placeholder: GnomeRule::new("gnome.part.placeholder", PLACEHOLDERS),
        placeholder_way_out: GnomeRule::new("gnome.placeholder.way-out-suggested", PLACEHOLDERS),
        notice: GnomeRule::new("gnome.part.notice", BANNERS),

        gathering: Cow::Borrowed(GATHERING),
        open_lists_documents: GnomeRule::new(
            "gnome.gather.open-lists-documents",
            "no source found; that \"Open\" wants documents and other actions want any file is inferred from the role, because a \
             parameter cannot say it (docs/research/plan-vocabulary.md)",
        ),
        consequences: Cow::Borrowed(&[
            GnomeConsequenceRule {
                reversal: OperationReversal::RecoverableFromTrash,
                asks: None,
                rule: GnomeRule::new(
                    "gnome.consequence.no-question-if-recoverable",
                    "no source found; the guidelines want a question or an offer to undo, and prefer the offer, for which neither a \
                     definition nor a plan has a word yet (0002 Deferred 5). What is in the trash can at least be put back",
                ),
            },
            GnomeConsequenceRule {
                reversal: OperationReversal::Irreversible,
                asks: Some("This cannot be undone."),
                rule: GnomeRule::new("gnome.consequence.ask-if-irreversible", DIALOGS),
            },
        ]),
        choices: Cow::Borrowed(CHOICES),
        question: GnomeRule::new(
            "gnome.question.button-roles",
            "https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.AlertDialog.html",
        ),

        jobs: GnomeJobRule {
            with_window: Cow::Borrowed(&[GnomeJobSurface::JobsPopover]),
            without_window: Cow::Borrowed(&[GnomeJobSurface::Notification]),
            button: GnomeControlRule {
                // Files draws a pie in place of an icon. This is the nearest in
                // the theme for "work is going on".
                icon: "content-loading-symbolic",
                tooltip: "Show Operations",
                rule: GnomeRule::new("gnome.job.popover-else-notification", "docs/research/gnome.md §1.3"),
            },
        },
        automation: GnomeRule::new("gnome.automation.dbus-names", "https://dbus.freedesktop.org/doc/dbus-api-design.html"),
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

/// This one is also the order of the buttons: "the cancel button appears first,
/// before the affirmative button" (`patterns/feedback/dialogs.html`).
const fn place_of_choice(role: QuestionChoiceRole) -> usize {
    match role {
        QuestionChoiceRole::Cancel => 0,
        QuestionChoiceRole::Decline => 1,
        QuestionChoiceRole::Alternative => 2,
        QuestionChoiceRole::ProceedDestructively => 3,
        QuestionChoiceRole::Proceed => 4,
    }
}

const fn place_of_asked(asked: GnomeAskedValue) -> usize {
    match asked {
        GnomeAskedValue::ExistingFile => 0,
        GnomeAskedValue::ExistingFiles => 1,
        GnomeAskedValue::DestinationDirectory => 2,
        GnomeAskedValue::NewFile => 3,
        GnomeAskedValue::Entries => 4,
        GnomeAskedValue::Flag => 5,
        GnomeAskedValue::Choice => 6,
        GnomeAskedValue::Number => 7,
        GnomeAskedValue::Text => 8,
        GnomeAskedValue::Secret => 9,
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
    in_a_const(&GnomeIdiomRules::STANDARD.header), prominence at place_of_prominence, 3 rows;
    in_a_const(&GnomeIdiomRules::STANDARD.consequences), reversal at place_of_reversal, 2 rows;
}

/// The rows of a table that is written in place.
const fn in_a_const<Row: Clone>(table: &GnomeRuleTable<Row>) -> &[Row] {
    match table {
        Cow::Borrowed(rows) => rows,
        Cow::Owned(_) => panic!("a standard table is borrowed"),
    }
}

/// Shortcuts: `reference/keyboard.html`. Words of the standard items:
/// `patterns/controls/menus.html`. The others are the words of that same table of
/// shortcuts, but for "Search" (`patterns/feedback/tooltips.html`), which is what
/// GNOME calls narrowing a list; "find" there means going from match to match
/// (`patterns/nav/search.html`). Icons are only those a header bar button of a
/// first-party app shows without a label, but for Open's: no first-party app was found
/// that does. Text Editor's button says "Open", and has no icon.
const ROLES: &[GnomeRoleRule] = &[
    role(StandardActionRole::New, "New", 'n', Some("document-new-symbolic"), &["<Control>n"], GnomeRule::new("gnome.action.role-new", SHORTCUTS)),
    role(StandardActionRole::Open, "Open", 'o', Some("document-open-symbolic"), &["<Control>o"], GnomeRule::new("gnome.action.role-open", SHORTCUTS)),
    role(
        StandardActionRole::OpenRecent,
        "Open Recent",
        'r',
        None,
        &[],
        GnomeRule::new("gnome.action.role-open-recent", "no source found; the guidelines have no such item, and the words are our own"),
    ),
    role(StandardActionRole::Close, "Close Window", 'c', None, &["<Control>w"], GnomeRule::new("gnome.action.role-close", SHORTCUTS)),
    role(StandardActionRole::Quit, "Quit", 'q', None, &["<Control>q"], GnomeRule::new("gnome.action.role-quit", SHORTCUTS)),
    role(StandardActionRole::Preferences, "Preferences", 'p', None, &["<Control>comma"], GnomeRule::new("gnome.action.role-preferences", SHORTCUTS)),
    GnomeRoleRule {
        role: StandardActionRole::About,
        words: GnomeRoleWords::BeforeAppName("About"),
        access_key: 'a',
        icon: None,
        accelerators: &[],
        rule: GnomeRule::new("gnome.action.role-about", MENUS),
    },
    role(StandardActionRole::Help, "Help", 'h', None, &["F1"], GnomeRule::new("gnome.action.role-help", SHORTCUTS)),
    role(StandardActionRole::Cut, "Cut", 't', None, &["<Control>x"], GnomeRule::new("gnome.action.role-cut", SHORTCUTS)),
    role(StandardActionRole::Copy, "Copy", 'c', None, &["<Control>c"], GnomeRule::new("gnome.action.role-copy", SHORTCUTS)),
    role(StandardActionRole::Paste, "Paste", 'p', None, &["<Control>v"], GnomeRule::new("gnome.action.role-paste", SHORTCUTS)),
    role(StandardActionRole::SelectAll, "Select All", 'a', None, &["<Control>a"], GnomeRule::new("gnome.action.role-select-all", SHORTCUTS)),
    role(StandardActionRole::Find, "Search", 's', Some("edit-find-symbolic"), &["<Control>f"], GnomeRule::new("gnome.action.role-find", SEARCH)),
    role(
        StandardActionRole::Delete,
        "Delete",
        'd',
        None,
        &["Delete"],
        GnomeRule::new(
            "gnome.action.role-delete",
            "no source found; the guidelines have no key for it. Files and Image Viewer use Delete, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/loupe/-/blob/main/data/resources/shortcuts-dialog.ui",
        ),
    ),
    role(
        StandardActionRole::Rename,
        "Rename",
        'r',
        None,
        &["F2"],
        GnomeRule::new("gnome.action.role-rename", "no source found; the guidelines have no key for it. Files uses F2, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/shortcuts-dialog.blp"),
    ),
    role(StandardActionRole::Properties, "Properties", 'r', None, &["<Alt>Return"], GnomeRule::new("gnome.action.role-properties", SHORTCUTS)),
];

const fn role(
    role: StandardActionRole,
    words: &'static str,
    access_key: char,
    icon: Option<&'static str>,
    accelerators: &'static [&'static str],
    rule: GnomeRule,
) -> GnomeRoleRule {
    GnomeRoleRule { role, words: GnomeRoleWords::Words(words), access_key, icon, accelerators, rule }
}

/// All of them are names in adwaita-icon-theme's `symbolic` folder.
const ICON_INTENTS: &[GnomeIconRule] = &[
    icon(SemanticIcon::Document, "x-office-document-symbolic", false),
    icon(SemanticIcon::Container, "package-x-generic-symbolic", false),
    icon(SemanticIcon::Folder, "folder-symbolic", false),
    // The theme has nothing for taking things out of an archive. File Roller brings
    // an `archive-extract-symbolic` of its own, and shows it with a label.
    icon(SemanticIcon::Extract, "folder-download-symbolic", false),
    // "The 'remove' icon … will not be recognized without a corresponding 'add'
    // icon": which says that "add" is (`guidelines/ui-icons.html`).
    icon(SemanticIcon::Insert, "list-add-symbolic", true),
    icon(SemanticIcon::Preview, "view-reveal-symbolic", false),
    icon(SemanticIcon::Verify, "object-select-symbolic", false),
    icon(SemanticIcon::Settings, "preferences-system-symbolic", false),
];

const fn icon(intent: SemanticIcon, icon: &'static str, known_by_itself: bool) -> GnomeIconRule {
    let rule = GnomeRule::new(
        "gnome.icon.by-intent",
        "no source found; the icons are Adwaita's, and which of them conveys which intent is our own choice: \
         https://gitlab.gnome.org/GNOME/adwaita-icon-theme/-/tree/main/Adwaita/symbolic",
    );
    GnomeIconRule { intent, icon, known_by_itself, rule }
}

/// "Section titles and categorization should follow menu bar conventions with the
/// exception that more general shortcuts should go in 'General' instead of
/// 'File'" (`reference/keyboard.html`, "Sections").
const GROUPS: &[GnomeGroupRule] = &[
    group(ActionGroupAbout::Application, "General", false),
    group(ActionGroupAbout::DocumentLifecycle, "General", false),
    // A menu bar has a menu of the app's own for what the app is about.
    group(ActionGroupAbout::DocumentContent, "Document", true),
    group(ActionGroupAbout::Selection, "Edit", true),
    group(ActionGroupAbout::Presentation, "View", false),
    group(ActionGroupAbout::Navigation, "Go", false),
    group(ActionGroupAbout::Help, "General", false),
];

const fn group(about: ActionGroupAbout, shortcuts_title: &'static str, noun_is_better: bool) -> GnomeGroupRule {
    GnomeGroupRule { about, shortcuts_title, noun_is_better, rule: GnomeRule::new("gnome.shortcuts.section-title", SHORTCUTS) }
}

const CATALOG: &[GnomeCatalogRule] = &[
    GnomeCatalogRule {
        action: GnomeCatalogAction::KeyboardShortcuts,
        supplied: GnomeCatalogOccasion::Always,
        group: GnomeActionGroup::App,
        name: "shortcuts",
        words: "Keyboard Shortcuts",
        access_key: 'k',
        accelerators: &["<Control>question"],
        about: ActionGroupAbout::Application,
        rule: GnomeRule::new("gnome.catalog.keyboard-shortcuts", MENUS),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::CloseWindow,
        supplied: GnomeCatalogOccasion::UnlessDeclared(StandardActionRole::Close),
        group: GnomeActionGroup::Win,
        name: "close",
        words: "Close Window",
        access_key: 'c',
        accelerators: &["<Control>w"],
        about: ActionGroupAbout::Application,
        rule: GnomeRule::new("gnome.catalog.every-window-closes", WINDOWS),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::CopyEntries,
        supplied: GnomeCatalogOccasion::WhereItemsCanBeTakenOut,
        group: GnomeActionGroup::Win,
        name: "copy",
        words: "Copy",
        access_key: 'c',
        accelerators: &["<Control>c"],
        about: ActionGroupAbout::Selection,
        rule: GnomeRule::new("gnome.catalog.copy-where-dragging-out", "docs/decisions/0010-gnome-frontend.md D5.9"),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::ToggleUtilityPane,
        supplied: GnomeCatalogOccasion::WhereAUtilityPane,
        group: GnomeActionGroup::Win,
        name: "side-pane",
        words: "Side Pane",
        access_key: 's',
        accelerators: &["F9"],
        about: ActionGroupAbout::Presentation,
        rule: GnomeRule::new("gnome.catalog.side-pane", UTILITY_PANES),
    },
];

/// The guidelines' standard shortcuts that no role of the vocabulary stands for,
/// and the ones they reserve for the system. Those of roles and catalog actions are
/// taken as well, and are not repeated here.
const TAKEN: &[(&str, &str)] = &[
    ("F9", "Side Pane"),
    ("F10", "Menu"),
    ("<Control>s", "Save"),
    ("<Shift><Control>s", "Save As"),
    ("<Control>p", "Print"),
    ("<Shift><Control>p", "Print Preview"),
    ("<Control>m", "Send"),
    ("<Control>z", "Undo"),
    ("<Shift><Control>z", "Redo"),
    ("<Shift><Control>v", "Paste Special"),
    ("<Control>u", "Duplicate"),
    ("<Shift><Control>a", "Deselect All"),
    ("<Control>g", "Find Next"),
    ("<Shift><Control>g", "Find Previous"),
    ("<Control>h", "Replace"),
    ("<Control>plus", "Zoom In"),
    ("<Control>minus", "Zoom Out"),
    ("<Control>0", "Normal Size"),
    ("<Control>r", "Reload"),
    ("<Control>b", "Bold"),
    ("<Control>i", "Italic"),
    ("<Control>d", "Add Bookmark"),
    ("<Control>l", "Enter Location"),
];

/// "The columns" of `docs/research/gnome.md` §1.4 are Files': the name first,
/// with the icon, taking the room there is.
const COLUMNS: &[GnomeColumnRule] = &[
    GnomeColumnRule {
        standing: ColumnStanding::Identifying,
        expands: true,
        shows_icon: true,
        initially_visible: true,
        rule: GnomeRule::new(
            "gnome.column.identifying-expands",
            "no source found; follows Files, whose name cell has the icon and expands, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-name-cell.blp",
        ),
    },
    GnomeColumnRule {
        standing: ColumnStanding::ShownByDefault,
        expands: false,
        shows_icon: false,
        initially_visible: true,
        rule: GnomeRule::new("gnome.column.shown", "no source found; it is what the standing says"),
    },
    GnomeColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        expands: false,
        shows_icon: false,
        initially_visible: false,
        rule: GnomeRule::new(
            "gnome.column.on-request-hidden",
            "no source found; follows Files, which has a dialog to choose columns with, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-column-chooser.blp",
        ),
    },
];

const COLUMN_WIDTHS: &[GnomeColumnWidthRule] = &[
    GnomeColumnWidthRule { value: CellValueType::Text, width: GnomeColumnWidth::Fixed(150) },
    GnomeColumnWidthRule { value: CellValueType::ByteCount, width: GnomeColumnWidth::Fixed(150) },
    GnomeColumnWidthRule { value: CellValueType::Timestamp, width: GnomeColumnWidth::Fixed(250) },
    GnomeColumnWidthRule { value: CellValueType::Kind, width: GnomeColumnWidth::Fixed(150) },
    GnomeColumnWidthRule { value: CellValueType::Count, width: GnomeColumnWidth::Fixed(150) },
    GnomeColumnWidthRule { value: CellValueType::Ratio, width: GnomeColumnWidth::Fixed(150) },
    GnomeColumnWidthRule { value: CellValueType::Flag, width: GnomeColumnWidth::Fixed(150) },
];

const FILE_DIALOG: GnomeRule = GnomeRule::new("gnome.gather.file-dialog", "https://docs.gtk.org/gtk4/class.FileDialog.html");
const FORM: GnomeRule = GnomeRule::new("gnome.gather.form", DIALOGS);

/// "Label the affirmative button with a specific imperative verb"
/// (`patterns/feedback/dialogs.html`). Field labels are in sentence capitals and a
/// switch's are not (`guidelines/writing-style.html`).
const GATHERING: &[GnomeGatheringRule] = &[
    file(GnomeAskedValue::ExistingFile, GnomeFileDialogMode::Open, None),
    file(GnomeAskedValue::ExistingFiles, GnomeFileDialogMode::OpenMultiple, None),
    file(GnomeAskedValue::DestinationDirectory, GnomeFileDialogMode::SelectFolder, Some("Select")),
    file(GnomeAskedValue::NewFile, GnomeFileDialogMode::Save, Some("Save")),
    GnomeGatheringRule { asked: GnomeAskedValue::Entries, by: GnomeGatheringMeans::NoIdiom, rule: FORM },
    row(GnomeAskedValue::Flag, GnomeFormControl::SwitchRow, PlanCasing::Title),
    row(GnomeAskedValue::Choice, GnomeFormControl::ComboRow, PlanCasing::Sentence),
    row(GnomeAskedValue::Number, GnomeFormControl::SpinRow, PlanCasing::Sentence),
    row(GnomeAskedValue::Text, GnomeFormControl::EntryRow, PlanCasing::Sentence),
    row(GnomeAskedValue::Secret, GnomeFormControl::PasswordEntryRow, PlanCasing::Sentence),
];

const fn file(asked: GnomeAskedValue, mode: GnomeFileDialogMode, accept: Option<&'static str>) -> GnomeGatheringRule {
    GnomeGatheringRule { asked, by: GnomeGatheringMeans::FileDialog { mode, accept }, rule: FILE_DIALOG }
}

const fn row(asked: GnomeAskedValue, control: GnomeFormControl, casing: PlanCasing) -> GnomeGatheringRule {
    GnomeGatheringRule { asked, by: GnomeGatheringMeans::Row { control, casing }, rule: FORM }
}

/// libadwaita's own example has a destructive and a suggested response side by
/// side. The guidelines allow one of the two in a view
/// (`patterns/controls/buttons.html`); the toolkit's documentation is newer and
/// about this very dialog.
const CHOICES: &[GnomeChoiceRule] = &[
    GnomeChoiceRule { role: QuestionChoiceRole::Cancel, appearance: GnomeResponseAppearance::Default, may_be_default: false },
    GnomeChoiceRule { role: QuestionChoiceRole::Decline, appearance: GnomeResponseAppearance::Default, may_be_default: false },
    GnomeChoiceRule { role: QuestionChoiceRole::Alternative, appearance: GnomeResponseAppearance::Default, may_be_default: false },
    GnomeChoiceRule {
        role: QuestionChoiceRole::ProceedDestructively,
        appearance: GnomeResponseAppearance::Destructive,
        may_be_default: false,
    },
    GnomeChoiceRule { role: QuestionChoiceRole::Proceed, appearance: GnomeResponseAppearance::Suggested, may_be_default: true },
];
