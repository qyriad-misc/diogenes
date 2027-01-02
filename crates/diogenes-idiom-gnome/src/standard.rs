//! GNOME as it is: every row of [`GnomeIdiomRules::STANDARD`].
//!
//! The guidelines were read on 2026-12-25 in their source, last changed on
//! 2026-06-20 (<https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig>,
//! commit `97028eac`), and the first-party apps on their main branches the same
//! day. What was read, and what the guidelines are silent about, is in
//! `docs/research/gnome-idiom-rules.md`.

use std::borrow::Cow;

use diogenes_plan::gnome::{
    GnomeActionEffect, GnomeActionGroup, GnomeActivationGesture, GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeAlertResponse, GnomeCatalogAction, GnomeCollectionExtent,
    GnomeColumnWidth, GnomeListTab, GnomeCopyOutPolicy, GnomeDragOutPolicy, GnomeEntryFailedPlan, GnomeGoAheadPlan, GnomeGoAheadWords, GnomeFileDialogMode, GnomeFormControl, GnomeHousing, GnomeIconName, GnomeInhibitFlag,
    GnomeFirstFind, GnomeFoundHeadings, GnomeFoundPlace, GnomeFoundRowsPlan, GnomeJobAnswer, GnomeJobEndingWords, GnomeJobInhibitPlan, GnomeJobNotDonePlan, GnomeJobNotificationPlan, GnomeJobPasswordPlan, GnomeJobQuestionLeft, GnomeJobQueuedWords, GnomeJobReportPlan, GnomeJobRowPlan, GnomeJobSurface, GnomeJobToastPlan, GnomeJobsWindowPlan, GnomeJobsWindowShown, GnomeKeepBothPlan, GnomeLeftoverRowPlan,
    GnomeNameOrder, GnomeNameTakenByAFolderPlan, GnomeNameTakenPlan, GnomeNoStorageWords, GnomeNothingFoundPlan, GnomePlanCondition, GnomeRefusalsPlan, GnomeResponseAppearance, GnomeRowInDoubtPlan, GnomeSpelledNamePlan, GnomeRowMarkPlace, GnomeSearchEscape, GnomeSearchEscapePlan, GnomeSelectionIdiom, GnomeSettingsTaken, GnomeWhenDisabled, GnomeWindowAskedToClose, GnomeWindowAskedToClosePlan,
};
use diogenes_plan::{PlanCasing, PlanJobLineAnswer, PlanJobLineOrder, PlanLabel, PlanMessage, PlanMessageText, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{CellValueType, DocumentWindowSharing, JobCircumstance, ParamConstant};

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

/// File Roller, Loupe and Papers. Files and Text Editor have tabs, and the guidelines allow them
/// for documents; the app that does this one's job has none.
const ONE_DOCUMENT: GnomeRule = GnomeRule::new(
    "gnome.window.one-document",
    "Every document has a window of its own, as in File Roller, Image Viewer and Document Viewer.",
    "docs/decisions/0021-windows-tabs-documents.md section 2; https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-application.c \
     (\"Open each archive in a window\")",
);

impl GnomeIdiomRules {
    /// GNOME as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        named_action: GnomeRule::new(
            "gnome.action.named",
            "An action the app names itself has the app's words, the icon of its intent, and the shortcut its author wished for if that is free.",
            MENUS,
        ),
        icons: Cow::Borrowed(ICON_INTENTS),
        contexts: Cow::Borrowed(&[
            GnomeContextRule {
                relevant: GnomeRelevanceContext::App,
                group: GnomeActionGroup::App,
                in_header_when_disabled: GnomeWhenDisabled::Insensitive,
                rule: GnomeRule::new(
                    "gnome.action.app-group",
                    "What concerns the whole app is an action of the application, and stays in the header bar, greyed out, while it cannot be used.",
                    ACTIONS,
                ),
            },
            GnomeContextRule {
                relevant: GnomeRelevanceContext::Scene,
                group: GnomeActionGroup::Win,
                // "The content of header bars can, and should, update along with
                // view or mode changes": what one does to a document leaves the
                // header bar with it.
                in_header_when_disabled: GnomeWhenDisabled::Hidden,
                rule: GnomeRule::new(
                    "gnome.action.win-group",
                    "What concerns one window is an action of that window, and leaves the header bar while it cannot be used.",
                    ACTIONS,
                ),
            },
        ]),
        taken_shortcuts: GnomeTakenShortcutsRule {
            taken: Cow::Borrowed(TAKEN),
            rule: GnomeRule::new(
                "gnome.action.shortcut-is-taken",
                "A shortcut that means something else in every GNOME app is not given to an action of the app's own.",
                SHORTCUTS,
            ),
        },
        no_alt_shortcuts: GnomeRule::new(
            "gnome.action.no-alt-shortcuts",
            "No shortcut that an app names uses Alt, because Alt with a letter is for access keys; the desktop's own do, such as Alt+Return, and Ctrl+Alt+O of Files.",
            KEYBOARD,
        ),
        wording: GnomeWordingRules {
            headings: (PlanCasing::Title, GnomeRule::new(
                "gnome.wording.header-capitals",
                "Commands, headings and button labels Are Written Like This.",
                WRITING,
            )),
            ellipsis: GnomeRule::new(
                "gnome.wording.ellipsis",
                "A command ends in \"…\" if it needs an answer or a confirmation before it does anything.",
                WRITING,
            ),
            access_keys: GnomeRule::new(
                "gnome.wording.access-keys",
                "Every item of a menu has a letter that invokes it, and no two in one menu the same.",
                KEYBOARD,
            ),
            no_final_stop: GnomeRule::new(
                "gnome.wording.no-final-stop",
                "A text of one sentence has no full stop.",
                WRITING,
            ),
        },

        catalog: Cow::Borrowed(CATALOG),

        header: Cow::Borrowed(HEADER),
        header_icons: GnomeRule::new(
            "gnome.header.recognised-icons",
            "A header bar button shows an icon alone only if people know it, and an action without an icon has no button.",
            ICONS,
        ),
        header_search: GnomeRule::new(
            "gnome.header.search-at-end",
            "The search button stands beside the main menu.",
            "no source found; the guidelines put a search button in the header bar and do not say where. File Roller has it beside the \
             main menu, as read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c",
        ),
        header_title: GnomeRule::new(
            "gnome.header.document-title",
            "A window is titled after its document, and after the app while it has none.",
            "no source found; the guidelines want a heading and do not say which. File Roller's is the archive's name, and its own while \
             none is open, as read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c",
        ),
        primary_menu_button: GnomeControlRule {
            icon: "open-menu-symbolic",
            tooltip: "Main Menu",
            rule: GnomeRule::new(
                "gnome.header.primary-menu-at-end",
                "The button of the main menu is the last thing in the header bar.",
                MENUS,
            ),
        },

        primary_menu: GnomeRule::new(
            "gnome.menu.primary",
            "Every main window has a main menu, for the whole app and the window.",
            MENUS,
        ),
        menu_new_window_first: GnomeRule::new(
            "gnome.menu.new-window-first",
            "A new window is the first thing in the main menu, together with opening.",
            "no source found; the guidelines have no such item. Follows Image Viewer, as read on 2026-12-26: \
             https://gitlab.gnome.org/GNOME/loupe/-/blob/main/src/widgets/image_window.ui",
        ),
        menu_by_group: GnomeRule::new(
            "gnome.menu.by-group",
            "The main menu has a section for each of the app's groups, in the app's order.",
            "https://developer.gnome.org/hig/patterns/controls/menus.html. It wants a group of one at the top or the bottom, and check boxes apart from commands: \
             the side pane is a check box that no other group could take, and stands among the groups where the app's order has it",
        ),
        groups: Cow::Borrowed(GROUPS),
        menu_omits: GnomeRoleListRule {
            roles: Cow::Borrowed(&[StandardActionRole::Close, StandardActionRole::Quit]),
            rule: GnomeRule::new(
                "gnome.menu.no-close-or-quit",
                "Close and Quit are not in the main menu: the window has a button for the one, and both have a shortcut.",
                MENUS,
            ),
        },
        menu_tail: GnomeMenuTailRule {
            items: Cow::Borrowed(&[
                GnomeTailItem::Role(StandardActionRole::Preferences),
                GnomeTailItem::Catalog(GnomeCatalogAction::KeyboardShortcuts),
                GnomeTailItem::Role(StandardActionRole::Help),
                GnomeTailItem::Role(StandardActionRole::About),
            ]),
            rule: GnomeRule::new(
                "gnome.menu.standard-tail",
                "Preferences, Keyboard Shortcuts, Help and About end the main menu, in that order.",
                MENUS,
            ),
        },
        menu_leaves_out_selection: GnomeRule::new(
            "gnome.menu.selection-in-context-menu",
            "What is done to the selection is not in the main menu but in the context menu.",
            SELECTION,
        ),
        menu_when_disabled: GnomeWhenDisabledRule {
            does: GnomeWhenDisabled::Insensitive,
            rule: GnomeRule::new(
                "gnome.menu.insensitive-when-disabled",
                "A menu item that cannot be used is greyed out and not hidden.",
                "no source found; the guidelines do not say. It is what GTK does unasked, and File Roller leaves all items but one so, as \
                 read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/ui/menus.ui",
            ),
        },

        context_menu: GnomeRule::new(
            "gnome.context-menu.selection-actions",
            "What can be done to the selected items is in a context menu.",
            SELECTION,
        ),
        context_activation_first: GnomeRule::new(
            "gnome.context-menu.activation-first",
            "What a double click does heads the context menu, by itself.",
            "no source found; follows File Roller, whose \"Open\" heads both its context menus, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/ui/menus.ui",
        ),
        context_by_relevance: GnomeRule::new(
            "gnome.context-menu.by-relevance",
            "The rest of a context menu is in the order in which the app says things matter.",
            MENUS,
        ),
        context_destructive_last: GnomeRule::new(
            "gnome.context-menu.destructive-last",
            "What destroys something comes last in a context menu, by itself.",
            "no source found; follows File Roller, whose \"Delete\" ends both its context menus, though not in a section of its own, as \
             read on 2026-12-25: https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/ui/menus.ui",
        ),

        shortcuts_dialog: GnomeRule::new(
            "gnome.shortcuts.by-group",
            "The shortcuts dialog lists everything that has a key, by what it is about, without the \"…\" of a menu.",
            "https://developer.gnome.org/hig/reference/keyboard.html; without \"…\" as in Files, whose dialog has \"Open\" and \"Select Items Matching\", as read \
             on 2026-12-27: https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/shortcuts-dialog.blp",
        ),
        list_keys: Cow::Borrowed(&[
            GnomeListKeyRule { had: GnomeListKeyOccasion::Always, words: None, accelerators: &["Return"], rule: KEYS_OF_A_LIST },
            GnomeListKeyRule { had: GnomeListKeyOccasion::WhereAllCanBeSelected, words: Some("Select All"), accelerators: &["<Control>a"], rule: KEYS_OF_A_LIST },
            GnomeListKeyRule { had: GnomeListKeyOccasion::WhereAContextMenu, words: Some("Open Context Menu"), accelerators: &["<Shift>F10"], rule: KEYS_OF_A_LIST },
        ]),

        browser_window: GnomeWindowRule {
            width: 890,
            height: 550,
            rule: GnomeRule::new(
                "gnome.window.browser",
                "The main window is as large at first as that of Files.",
                "no source found; the guidelines name no size. It is that of Files (`initial-size`), as read on 2026-12-25: \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.gnome.nautilus.gschema.xml",
            ),
        },
        fact_sheet_window: GnomeWindowRule {
            // The width of Files' properties window. The height is our own.
            width: 480,
            height: 480,
            rule: GnomeRule::new(
                "gnome.window.fact-sheet",
                "Facts about one thing are in a dialog on the window it belongs to.",
                WINDOWS,
            ),
        },
        // As the report of a job has it. Over a list in which something is selected "Properties" alone could be of that.
        fact_sheet_subtitle: "{document}",
        housing: Cow::Borrowed(&[
            GnomeHousingRule { sharing: DocumentWindowSharing::MayShare, housing: GnomeHousing::OneDocument, rule: ONE_DOCUMENT },
            GnomeHousingRule { sharing: DocumentWindowSharing::KeepApart, housing: GnomeHousing::OneDocument, rule: ONE_DOCUMENT },
        ]),
        dialog_header: GnomeRule::new(
            "gnome.header.dialog-title",
            "A dialog is called what the command is called that brought it up.",
            DIALOGS,
        ),
        empty_start: GnomeRule::new(
            "gnome.start.browser-with-placeholder",
            "Started with nothing to open, the app shows its main window with the page for that.",
            PLACEHOLDERS,
        ),

        collection: GnomeRule::new(
            "gnome.part.collection",
            "A list of things with facts about them is a column view.",
            LISTS,
        ),
        hierarchy: GnomeHierarchyRule {
            shows: GnomeCollectionExtent::OneFolder,
            rule: GnomeRule::new(
                "gnome.collection.one-folder-at-a-time",
                "A list with folders shows what is in one folder, and goes into others.",
                "docs/decisions/0010-gnome-frontend.md D4.2",
            ),
        },
        activation: GnomeActivationRule {
            gesture: GnomeActivationGesture::DoubleClick,
            // The guidelines say to avoid double clicks
            // (guidelines/pointer-touch.html). The file manager does not.
            rule: GnomeRule::new(
                "gnome.collection.double-click-opens",
                "An item opens on a double click.",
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
                "One click selects one item, and Ctrl and Shift select more.",
                "no source found; the guidelines describe selection mode only. Follows Files, whose lists have a `GtkMultiSelection`, as read on \
                 2026-12-25: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-view-model.c",
            ),
        },
        list_tab: GnomeListTabRule {
            leads: GnomeListTab::OutOfTheList,
            rule: GnomeRule::new(
                "gnome.collection.tab-leaves-the-list",
                "Tab leads out of a list and not to its next row, for which there are the arrow keys.",
                "no source found; the guidelines want everything to be within reach of the keyboard and do not say what Tab does in a list. Follows \
                 Files, whose list, grid and sidebar all have `GTK_LIST_TAB_ITEM`, as read on 2026-12-27: \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-list-view.c (`gtk_column_view_set_tab_behavior`)",
            ),
        },
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        column_width: GnomeRule::new(
            "gnome.column.width-by-value",
            "A column is as wide as the widest text its format writes.",
            "docs/decisions/0043-a-narrow-window-on-gnome.md sections 1 and 2",
        ),
        sorting: GnomeSortingRule {
            offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
            words: ("Sort", 's'),
            ascending: "Ascending",
            descending: "Descending",
            when_not_there: GnomeWhenDisabled::Hidden,
            rule: GnomeRule::new(
                "gnome.collection.sort-by-command",
                "What a click on a column's title does, a menu does too, for the columns that are there and the one that the list is sorted by, \
                 whose order stays when it is put away.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; every action has to be possible with the keyboard: \
                 https://developer.gnome.org/hig/guidelines/keyboard.html; docs/decisions/0063-sorted-by-a-column-that-is-put-away.md; Files 51.1 keeps the order too, \
                 and lists every order, with none marked where its list is turned round (run): docs/research/gnome.md section 22",
            ),
        },
        column_chooser: GnomeColumnChooserRule {
            words: ("Visible Columns", 'v'),
            move_up: "Move Up",
            move_down: "Move Down",
            rule: GnomeRule::new(
                "gnome.collection.column-chooser",
                "Which columns a list has, and in what order, is chosen in a dialog.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; as in Files, as read on 2026-12-27: \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-column-chooser.blp",
            ),
        },
        column_memory: GnomeColumnMemoryRule {
            widths: PlannedWidthMemory::EndsWithTheWindow,
            reset: "Reset Columns",
            rule: GnomeRule::new(
                "gnome.collection.columns-remembered",
                "A new window has the columns that were chosen last, in their order but not in their widths, until they are reset.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 4; Files keeps the same two for all folders, as read on \
                 2026-12-27 (`default-visible-columns`, `default-column-order`): \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/data/org.gnome.nautilus.gschema.xml",
            ),
        },
        entry_transfer: GnomeTransferRule {
            drag: GnomeDragOutPolicy::MakeAfterDrop,
            copy: GnomeCopyOutPolicy::MakeOnPaste,
            rule: GnomeRule::new(
                "gnome.transfer.after-drop",
                "Items dragged or copied out are made once they are dropped or pasted, and not before.",
                "docs/decisions/0010-gnome-frontend.md D5",
            ),
        },
        location: GnomeRule::new(
            "gnome.part.location",
            "Where in the folders one is shows as a path, if there are folders to go into.",
            "docs/decisions/0010-gnome-frontend.md D4.2",
        ),
        empty_list: GnomeEmptyListRule {
            icon: "folder-symbolic",
            folder: "Folder",
            is_empty: "is Empty",
            not_all_was_read: GnomeRule::new(
                "gnome.collection.leaves-an-unread-rest-to-its-notice",
                "A list with nothing in it because its document was not read to its end says nothing itself, for the banner over it says that.",
                "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3; Deferred 3 there is about a listing that somebody stopped, for which none speaks",
            ),
            rule: GnomeRule::new(
                "gnome.collection.page-if-empty",
                "A folder with nothing in it has a page in place of the list that says so, and so has a document.",
                "https://developer.gnome.org/hig/patterns/feedback/placeholders.html; the words, their capitals and the picture are Files': \
                 https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-files-view.c (\"Folder is Empty\"), as read on 2026-12-27",
            ),
        },
        filter: GnomeFilterRule {
            ignoring_case: true,
            case: GnomeRule::new(
                "gnome.filter.ignores-case",
                "What is typed is found whether or not it has the same capitals.",
                "https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-query.c (`prepare_string_for_compare` makes both small), as read on 2026-12-27",
            ),
            nothing_found: GnomeNodeRule { rule: NOTHING_FOUND, node: GnomeNothingFoundPlan {
                icon: GnomeIconName(Cow::Borrowed("edit-find-symbolic")),
                title: PlanLabel::platform("No Results Found"),
                description: one_sentence("Try a different search."),
                because: NOTHING_FOUND.because(),
            } },
            nothing_found_in_what_was_read: GnomeNodeRule { rule: NOTHING_FOUND_IN_PART, node: PlanTold::Told(GnomeNothingFoundPlan {
                icon: GnomeIconName(Cow::Borrowed("edit-find-symbolic")),
                title: PlanLabel::platform("No Results Found"),
                description: one_sentence("Try a different search."),
                because: NOTHING_FOUND_IN_PART.because(),
            }) },
            escape: GnomeNodeRule { rule: ESCAPE_ENDS_THE_SEARCH, node: GnomeSearchEscapePlan { from: GnomeSearchEscape::AnywhereInTheWindow, because: ESCAPE_ENDS_THE_SEARCH.because() } },
            found: GnomeNodeRule { rule: FOUND_ANYWHERE, node: GnomeFoundRowsPlan {
                nearest_first: true,
                place: GnomeFoundPlace::UnderTheName,
                headings: GnomeFoundHeadings { near: one_sentence("In “{folder}”"), elsewhere: one_sentence("Elsewhere in “{document}”") },
                because: FOUND_ANYWHERE.because(),
                first_find: GnomeFirstFind::IsSelectedUntilSomebodyChooses,
                first_find_because: FIRST_FIND_SELECTED.because(),
            } },
            first_find: FIRST_FIND_SELECTED,
            rule: GnomeRule::new(
                "gnome.part.filter",
                "A list is narrowed in a search bar that slides out from under the header bar.",
                "https://developer.gnome.org/hig/patterns/nav/search.html, for the bar; what it covers is gnome.filter.whole-archive-nearest-first",
            ),
        },
        detail_in_browser: GnomeUtilityPaneRule {
            // The guidelines name no width; Files collapses its own side view at
            // 682sp (`nautilus-window.blp`).
            beside_content_when: GnomePlanCondition::WindowAtLeast { sp: 682 },
            // What the window is for is the list, and there is a command and a key for the pane.
            shown_at_first: false,
            // The guidelines do not say that it is remembered, and Files forgets it. That it is, is 0025 item 4.4's.
            remembered_as: "side-pane-shown",
            // Files' words for its selection (`nautilus-files-view.c`). Not the collection's noun: folders may be among them.
            several_selected: "{count} Items Selected",
            rule: GnomeRule::new(
                "gnome.part.detail-in-browser",
                "Facts about the selection are in a pane beside the list, and over it in a narrow window; at first it is hidden.",
                "https://developer.gnome.org/hig/patterns/containers/utility-panes.html, which lets one be \"permanent or transient\" and says \
                 no more: that it is hidden at first is our own choice",
            ),
        },
        detail_in_fact_sheet: GnomeRule::new(
            "gnome.part.detail-in-fact-sheet",
            "Facts in a dialog of their own are rows of a name and a value.",
            "https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/style-classes.html#property-rows",
        ),
        fact_values: GnomeFactValuesRule {
            // Our own. Files shows all of a name, and a disk has none that is longer than 255 bytes.
            without_their_middle_if_longer_than_a_tooltip: true,
            rule: GnomeRule::new(
                "gnome.detail.values-longer-than-a-tooltip-lose-their-middle",
                "A value is there in as many lines as it takes, and one longer than any name that a disk can hold has lost its middle.",
                "docs/research/names-that-cannot-be-seen.md (section 6: what GTK does with a name of 65,000 letters)",
            ),
        },
        placeholder: GnomeRule::new(
            "gnome.part.placeholder",
            "In place of a list that is not there stands a page with a picture, a heading and a line of explanation.",
            PLACEHOLDERS,
        ),
        placeholder_way_out: GnomeRule::new(
            "gnome.placeholder.way-out-suggested",
            "The button on such a page is drawn as the thing to do next.",
            PLACEHOLDERS,
        ),
        unreadable: GnomeUnreadableRule {
            // Document Viewer's. Image Viewer has a broken image, being about images.
            icon: "dialog-error-symbolic",
            rule: GnomeRule::new(
                "gnome.part.unreadable",
                "A document that could not be read has a page in its place that says so and why, and not a dialog.",
                "https://developer.gnome.org/hig/patterns/feedback/dialogs.html (error dialogs are to be avoided where possible); as in \
                 Document Viewer (`error_page`), \
                 https://gitlab.gnome.org/GNOME/papers/-/raw/main/shell/resources/pps-window.blp, as read on 2026-12-25",
            ),
        },
        way_past: GnomeRule::new(
            "gnome.placeholder.way-past-plain",
            "The way past a refusal is a plain button under the one that leads out: a view has only one button that stands out.",
            "https://developer.gnome.org/hig/patterns/controls/buttons.html",
        ),
        in_doubt: GnomeRule::new(
            "gnome.part.in-doubt",
            "That other apps may show other contents is true for as long as they are shown, and so is a banner, without a button.",
            BANNERS,
        ),
        notice: GnomeRule::new(
            "gnome.part.notice",
            "A lasting condition is a banner along the top of the view.",
            BANNERS,
        ),

        gathering: Cow::Borrowed(GATHERING),
        open_lists_documents: GnomeRule::new(
            "gnome.gather.open-lists-documents",
            "The dialog of \"Open\" lists the documents the app opens, and any other lists every file.",
            "no source found; that \"Open\" wants documents and other actions want any file is inferred from the role, because a \
             parameter cannot say it (docs/research/plan-vocabulary.md)",
        ),
        consequences: Cow::Borrowed(CONSEQUENCES),
        choices: Cow::Borrowed(CHOICES),
        question: GnomeRule::new(
            "gnome.question.button-roles",
            "In a question, Cancel comes first, what destroys is red, and the way forward is highlighted.",
            "https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.AlertDialog.html",
        ),

        jobs: GnomeJobRule {
            with_window: Cow::Borrowed(&[GnomeJobSurface::JobsPopover]),
            without_window: Cow::Borrowed(&[
                GnomeJobSurface::Notification,
                GnomeJobSurface::JobsWindow { shown: GnomeJobsWindowShown::WhileNotificationsDoNotPersist },
            ]),
            button: GnomeControlRule {
                // Files draws a pie in place of an icon. This is the nearest in
                // the theme for "work is going on".
                icon: "content-loading-symbolic",
                tooltip: "Show Operations",
                rule: GnomeRule::new(
                    "gnome.job.popover-else-notification-else-window",
                    "A running job shows in a popover of the header bar; without a window in a notification, or in a small window if notifications do not last.",
                    "docs/decisions/0027-jobs-outliving-windows.md item 3; docs/research/gnome.md §1.3",
                ),
            },
            words: GnomeJobWordsRule {
                one: "{activity} “{worked_on}”",
                several: "{count} Operations in Progress",
                waiting: "Waiting for an answer",
                rule: GnomeRule::new(
                    "gnome.job.says-what-and-of-what",
                    "A job is called by what it does and what it does it to, wherever it shows, and once it has ended its heading says first how, without an auxiliary verb.",
                    "docs/decisions/0027-jobs-outliving-windows.md item 4; docs/decisions/0057-gnome-headings-and-their-verbs.md; \
                     https://developer.gnome.org/hig/guidelines/writing-style.html (\"Heading Style\")",
                ),
            },
            ended: GnomeJobEndingWords {
                completed: PlanLabel::platform("Finished {activity} “{worked_on}”"),
                left_out_one: one_sentence("One item was left out."),
                left_out_many: one_sentence("{count} items were left out."),
                left_incomplete_one: one_sentence("One unfinished file could not be removed."),
                left_incomplete_many: one_sentence("{count} unfinished files could not be removed."),
                called_otherwise_one: one_sentence("One item has another name here."),
                called_otherwise_many: one_sentence("{count} items have another name here."),
                kept_as_chosen_one: one_sentence("One item that was there already was kept, as you chose."),
                kept_as_chosen_many: one_sentence("{count} items that were there already were kept, as you chose."),
                in_place_one: one_sentence("One item was finished before this stopped, and was not removed."),
                in_place_many: one_sentence("{count} items were finished before this stopped, and were not removed."),
                in_place_some: one_sentence("Some items were finished before this stopped, and were not removed."),
                in_place_perhaps: one_sentence("Some items may have been finished before this stopped."),
                cancelled: PlanLabel::platform("Cancelled {activity} “{worked_on}”"),
                failed: PlanLabel::platform("Failed to {act} “{worked_on}”"),
            },
            line: Cow::Borrowed(JOB_LINE),
            row: GnomeNodeRule { rule: JOB_ROW, node: GnomeJobRowPlan {
                line: PlanJobLineOrder::NO_STEPS,
                queued: GnomeJobQueuedWords {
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
                // Files brings a cross of its own. This is the theme's.
                cancel_icon: GnomeIconName(Cow::Borrowed("process-stop-symbolic")),
                cancel: PlanLabel::platform("Cancel"),
                answer: PlanLabel::platform("Answer").with_ellipsis(),
                details: PlanLabel::platform("Details"),
                close_icon: GnomeIconName(Cow::Borrowed("window-close-symbolic")),
                close: PlanLabel::platform("Close"),
                because: JOB_ROW.because(),
            } },
            toast: GnomeNodeRule { rule: JOB_TOAST, node: GnomeJobToastPlan {
                completed: PlanLabel::platform("{activity} “{worked_on}” has finished"),
                open_folder: PlanLabel::platform("Open Folder"),
                folder_not_shown: one_sentence("Could not open “{folder}”. It may have been moved, or its disk disconnected."),
                because: JOB_TOAST.because(),
            } },
            not_done: GnomeNodeRule { rule: JOB_NOT_DONE, node: GnomeJobNotDonePlan { unanswerable_for_ms: 1000, because: JOB_NOT_DONE.because() } },
            report: GnomeNodeRule { rule: JOB_REPORT, node: GnomeJobReportPlan {
                title: PlanLabel::platform("Details"),
                subtitle: PlanLabel::platform("{worked_on}"),
                // As wide as the dialog of a fact sheet, and as high.
                width: 480,
                height: 480,
                now_called: one_sentence("It is now “{name}”."),
                not_named_one: one_sentence("One more is not named here."),
                not_named_many: one_sentence("{count} more are not named here."),
                because: JOB_REPORT.because(),
            } },
            leftover: GnomeNodeRule { rule: LEFTOVER, node: GnomeLeftoverRowPlan {
                heading: PlanLabel::platform("Unfinished Files Left Behind"),
                will_try_again: one_sentence("The app will try again when it next starts."),
                folder_not_there: sentences("The disk may not be connected. The app will try again when it next starts."),
                given_up: one_sentence("If these folders come back, remove what is in them yourself."),
                open_folder: PlanLabel::platform("Open Folder"),
                because: LEFTOVER.because(),
            } },
            notification: GnomeNodeRule { rule: JOB_NOTIFICATION, node: GnomeJobNotificationPlan {
                waiting_line: PlanLabel::platform("{job}: waiting for an answer"),
                button: PlanLabel::platform("Show Details"),
                invokes: GnomeCatalogAction::ShowOperations,
                because: JOB_NOTIFICATION.because(),
            } },
            window: GnomeNodeRule { rule: JOBS_WINDOW, node: GnomeJobsWindowPlan {
                title: PlanLabel::platform("Operations"),
                // The narrowest screen that an app has to fit. The window cannot be made smaller, and what is over the edge cannot
                // be reached. The same rows fit into as much in the popover.
                width: 360,
                because: JOBS_WINDOW.because(),
            } },
            inhibit: GnomeNodeRule { rule: JOB_INHIBIT, node: GnomeJobInhibitPlan {
                flags: Cow::Borrowed(&[GnomeInhibitFlag::Logout, GnomeInhibitFlag::Suspend]),
                because: JOB_INHIBIT.because(),
            } },
        },
        job_questions: GnomeJobQuestionRules {
            name_taken: GnomeNodeRule { rule: NAME_TAKEN, node: GnomeNameTakenPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: PlanLabel::platform("Replace “{name}”?"),
                    body: Some(sentences("Something with this name is already in “{destination}”. Replacing it deletes what is there now.")),
                    responses: Cow::Borrowed(&[
                        // It stops the job, and is called what Escape is said to press.
                        has_escape(answers_job(GnomeJobAnswer::StopJob, "Cancel", 'c', GnomeResponseAppearance::Default)),
                        answers_job(GnomeJobAnswer::Skip, "Skip", 's', GnomeResponseAppearance::Default),
                        answers_job(GnomeJobAnswer::Replace, "Replace", 'r', GnomeResponseAppearance::Destructive),
                    ]),
                },
                about: PlanLabel::platform("{activity} “{worked_on}”"),
                left: GnomeJobQuestionLeft::PressesItsButton,
                // Not the first, or Return and Space would stop the job.
                focus: GnomeJobAnswer::Skip,
                // Files' is two seconds, in a job that has run for more than two. A question of
                // ours always comes while something else goes on.
                unanswerable_for_ms: 1000,
                existing: PlanLabel::platform("Already There"),
                incoming: PlanLabel::platform("New"),
                size: PlanLabel::platform("Size: {size}"),
                modified: PlanLabel::platform("Last modified: {modified}"),
                keep_both: GnomeKeepBothPlan {
                    expander: PlanLabel::platform("Keep Both").with_access_key('k'),
                    name: PlanLabel::platform("New name"),
                    placeholder: PlanLabel::platform("Chosen automatically"),
                    response: PlanLabel::platform("Keep Both").with_access_key('b'),
                },
                for_all: PlanLabel::platform("Apply to everything whose name is taken").with_access_key('a'),
                because: NAME_TAKEN.because(),
            } },
            name_taken_by_a_folder: GnomeNodeRule { rule: NAME_TAKEN_BY_A_FOLDER, node: GnomeNameTakenByAFolderPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: PlanLabel::platform("“{name}” Is a Folder"),
                    body: Some(sentences("A folder with this name is already in “{destination}”. It stays as it is.")),
                    responses: Cow::Borrowed(&[
                        has_escape(answers_job(GnomeJobAnswer::StopJob, "Cancel", 'c', GnomeResponseAppearance::Default)),
                        answers_job(GnomeJobAnswer::Skip, "Skip", 's', GnomeResponseAppearance::Default),
                        answers_job(GnomeJobAnswer::KeepBoth, "Keep Both", 'k', GnomeResponseAppearance::Default),
                    ]),
                },
                expander: PlanLabel::platform("Choose a Name").with_access_key('n'),
                because: NAME_TAKEN_BY_A_FOLDER.because(),
            } },
            password: GnomeNodeRule { rule: PASSWORD, node: GnomeJobPasswordPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: PlanLabel::platform("Password Required"),
                    body: Some(one_sentence("“{locked}” is password-protected.")),
                    responses: Cow::Borrowed(&[
                        // Not "Cancel": the job goes on with what is not locked.
                        has_escape(answers_job(GnomeJobAnswer::KeepLocked, "Keep Locked", 'k', GnomeResponseAppearance::Default)),
                        GnomeAlertResponse {
                            answer: GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Unlock),
                            label: PlanLabel::platform("Unlock").with_access_key('u'),
                            appearance: GnomeResponseAppearance::Suggested,
                            is_default: true,
                            is_close: false,
                        },
                    ]),
                },
                left: GnomeJobQuestionLeft::PressesItsButton,
                body_after_a_wrong_one: sentences("That password does not open “{locked}”. Try another one."),
                entry: PlanLabel::platform("Password"),
                because: PASSWORD.because(),
            } },
            entry_failed: GnomeNodeRule { rule: ENTRY_FAILED, node: GnomeEntryFailedPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: PlanLabel::platform("Problem With “{item}”"),
                    body: None,
                    responses: Cow::Borrowed(&[
                        // Not "Cancel", which Escape would have to press: this may cost what is done.
                        answers_job(GnomeJobAnswer::StopJob, "Stop", 's', GnomeResponseAppearance::Default),
                        answers_job(GnomeJobAnswer::Skip, "Skip", 'k', GnomeResponseAppearance::Default),
                        answers_job(GnomeJobAnswer::TryAgain, "Try Again", 't', GnomeResponseAppearance::Default),
                    ]),
                },
                left: GnomeJobQuestionLeft::SetsAside,
                for_all: PlanLabel::platform("Apply to every later problem").with_access_key('a'),
                because: ENTRY_FAILED.because(),
            } },
            go_ahead: GnomeNodeRule { rule: GO_AHEAD, node: GnomeGoAheadPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: PlanLabel::platform("Make {folders} Folders?"),
                    body: Some(sentences("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    responses: Cow::Borrowed(&[
                        // The focus is on it, as on the first of any: the question comes a moment after a gesture.
                        has_escape(answers_job(GnomeJobAnswer::StopJob, "Cancel", 'c', GnomeResponseAppearance::Default)),
                        GnomeAlertResponse {
                            answer: GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead),
                            label: PlanLabel::platform("{go_on}"),
                            appearance: GnomeResponseAppearance::Default,
                            is_default: false,
                            is_close: false,
                        },
                    ]),
                },
                about: PlanLabel::platform("{activity} “{worked_on}”"),
                body_of_one: sentences("One item from “{worked_on}” makes {folders} folders that it does not list. Removing so many can take a long time."),
                left: GnomeJobQuestionLeft::PressesItsButton,
                so_far: GnomeGoAheadWords {
                    heading: PlanLabel::platform("Make More Than {folders} Folders?"),
                    body: sentences("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."),
                    body_of_one: Some(sentences("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list. Removing so many can take a long time.")),
                },
                lacks_bytes: GnomeGoAheadWords {
                    heading: PlanLabel::platform("Not Enough Space"),
                    body: one_sentence("This takes {needed}, and “{destination}” has {free} free."),
                    body_of_one: None,
                },
                lacks_files: GnomeGoAheadWords {
                    heading: PlanLabel::platform("Too Many Files for the Disk"),
                    body: one_sentence("This makes {needed} files and folders, and “{destination}” has room for {free} more."),
                    body_of_one: Some(one_sentence("This makes one file or folder, and “{destination}” has room for {free} more.")),
                },
                because: GO_AHEAD.because(),
            } },
            window_asked_to_close: GnomeNodeRule { rule: QUESTION_KEEPS_ITS_WINDOW, node: GnomeWindowAskedToClosePlan {
                does: GnomeWindowAskedToClose::StaysWithItsQuestion,
                because: QUESTION_KEEPS_ITS_WINDOW.because(),
            } },
        },
        // Quit ends nothing (`gnome.action.quit-closes-every-window`).
        quit_with_jobs: None,
        refusals: GnomeNodeRule { rule: REFUSAL, node: GnomeRefusalsPlan {
            one: PlanLabel::platform("Failed to {act} “{worked_on}”"),
            same_operation: PlanLabel::platform("Failed to {act}"),
            settings_not_saved: PlanLabel::platform("Settings Not Saved"),
            // All that is known is that it is not there. The commonest reason is one that somebody can do something about.
            setting_not_written: one_sentence("the system did not store it. The disk may be full, or your settings folder may be read-only."),
            no_storage: GnomeNoStorageWords {
                app_is_incomplete: one_sentence("a part of this app is missing or out of date. Install the app again."),
                not_begun: one_sentence("the part of this app that stores them did not start. Quit the app and open it again."),
                // The name last: a banner has three lines, and cuts off the end of a long one.
                folder_is_closed: one_sentence("the folder that they are kept in is not there, or cannot be written to: “{folder}”."),
            },
            other: PlanLabel::platform("Action Not Performed"),
            line: PlanLabel::platform("“{name}”: {message}"),
            lines: 3,
            more: sentences("And {count} more."),
            mistake: sentences("This app was asked for something that it cannot do. That is a mistake in the app and not in what you did. Its log says more."),
            not_in_a_folder: sentences("This app can only open what is in a folder on this computer. Copy it to one first."),
            no_such_destination: sentences("“{folder}” is not a folder on this computer, and this app can only put files into one that is. Choose another folder."),
            close: PlanLabel::platform("Close"),
            because: REFUSAL.because(),
        } },
        settings: GnomeSettingsRule {
            taken: GnomeSettingsTaken::AtOnce,
            // Three can be read at a glance, and a search button over them would be the most prominent thing there. Our own
            // number: it is about what fits in the dialog without scrolling.
            searchable_from: 10,
            locked: one_sentence("The administrator of this computer has set this."),
            no_storage: sentences("Settings cannot be changed: {because}."),
            // The guidelines want sentence capitals for a combo box. Files writes both alike, in one list, where a mixture
            // would look like a mistake.
            casing: PlanCasing::Title,
            folder: ("Choose Folder", "None"),
            rule: GnomeRule::new(
                "gnome.settings.preferences-dialog",
                "Settings are rows in a dialog of pages and groups, and each holds as soon as it is changed.",
                "https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.PreferencesDialog.html; that a change holds at once and how a \
                 row is written, as in Files on `main`: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-preferences-dialog.blp, as read on 2026-12-27",
            ),
        },
        setting_rows: Cow::Borrowed(SETTING_ROWS),
        row_in_doubt: GnomeNodeRule { rule: ROW_IN_DOUBT, node: GnomeRowInDoubtPlan {
            icon: GnomeIconName(Cow::Borrowed("dialog-warning-symbolic")),
            place: GnomeRowMarkPlace::AfterName,
            description: one_sentence("This item is described in two different ways."),
            because: ROW_IN_DOUBT.because(),
        } },
        spelled_name: GnomeNodeRule { rule: SPELLED_NAME, node: GnomeSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: SPELLED_NAME.because(),
        } },
        setting_roles: Cow::Borrowed(SETTING_ROLES),
        setting_default_as_declared: GnomeRule::new(
            "gnome.setting.default-as-declared",
            "A setting is what the app says it is until somebody sets it, if it stands for no habit of the platform's.",
            "docs/decisions/0048-defaults-and-the-platform.md section 3",
        ),
        name_order: GnomeNameOrderRule { order: GnomeNameOrder::AsInFiles, rule: GnomeRule::new(
            "gnome.collection.order-of-names",
            "Names stand in the order that Files has, whichever way their digits are read.",
            "docs/decisions/0019-owner-directions-2026-12-25.md D18; Files and File Roller both make their keys with `g_utf8_collate_key_for_filename`: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file.c and \
             https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-file-data.c, as read on 2026-12-26",
        ) },
        automation: GnomeRule::new(
            "gnome.automation.dbus-names",
            "Scripts reach the app under its id with a version number, and an operation is a method named after it.",
            "https://dbus.freedesktop.org/doc/dbus-api-design.html",
        ),
    };
}

const FILES_JOBS: &str = "https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-progress-persistence-handler.c";

/// What a job's line says, of several things that are true of it: what counts most first, and last what is not told (0054 section 2).
const JOB_LINE: &[GnomeJobLineRule] = &[
    GnomeJobLineRule { circumstance: JobCircumstance::CleaningUp, answer: PlanJobLineAnswer::Told, rule: GnomeRule::new(
        "gnome.job.says-first-that-it-cleans-up",
        "A job that takes back what it made says so before anything else, for there is nothing left to cancel or to answer.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 5; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::ToldToStop, answer: PlanJobLineAnswer::Told, rule: GnomeRule::new(
        "gnome.job.says-that-it-was-told-to-stop",
        "A job that was told to stop says so whatever else is true of it, for that is what somebody has just asked for.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::AsksSomething, answer: PlanJobLineAnswer::Told, rule: GnomeRule::new(
        "gnome.job.says-that-it-waits-for-an-answer",
        "A job with an open question says that it waits for an answer before it says why it stands or how far it is, for a person can do something about it.",
        "docs/decisions/0028-answers-to-a-jobs-question.md item 3; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::Queued, answer: PlanJobLineAnswer::Told, rule: GnomeRule::new(
        "gnome.job.says-why-it-has-not-begun",
        "A job that has not begun says what it waits for.",
        "docs/decisions/0034-listings-and-paused-jobs.md item 6",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::MakesFolders, answer: PlanJobLineAnswer::Told, rule: GnomeRule::new(
        "gnome.job.counts-folders-while-making-them",
        "While a job does nothing but make folders it says how many there are, and not that it has done no bytes.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 1",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::HasAmounts, answer: PlanJobLineAnswer::Told, rule: GnomeRule::new(
        "gnome.job.says-how-much-is-done",
        "A job at work of which nothing else is to be said says how much is done, and of how much if that is known.",
        "https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-progress-info-widget.blp",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::StandsStill, answer: PlanJobLineAnswer::PassedOver, rule: GnomeRule::new(
        "gnome.job.keeps-its-amounts-while-paused",
        "A paused job is not said to be paused: how far it has come stays in its line.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2, by which nothing changes until somebody asks for more",
    ) },
    GnomeJobLineRule { circumstance: JobCircumstance::Stalled, answer: PlanJobLineAnswer::PassedOver, rule: GnomeRule::new(
        "gnome.job.does-not-say-that-it-is-stalled",
        "A job that makes no progress is not said to make none until it is settled what it would say, and how far it has come stays in its line.",
        "docs/decisions/motions/47-what-a-stalled-job-says.md is about it and not ruled",
    ) },
];
const JOB_ROW: GnomeRule = GnomeRule::new(
    "gnome.job.row",
    "A running job has a row with its name, a bar, how much is done and a round button that cancels it, and one that has ended says how until it is closed.",
    "https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-progress-info-widget.blp; what brings a question back is \
     docs/decisions/0028-answers-to-a-jobs-question.md item 3, and what closes it docs/decisions/0033-finished-with-remarks.md section 5",
);
/// That it is a sentence: "Toast titles should use the informal heading style".
const JOB_TOAST: GnomeRule = GnomeRule::new(
    "gnome.job.toast-when-it-ends",
    "When a job ends while the app is in use, a toast says how, with a button that shows the folder or what was not done as asked.",
    "https://developer.gnome.org/hig/patterns/feedback/toasts.html; as in Files, whose button is \"Open Folder\" \
     (https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-window.c, `nautilus_window_show_operation_notification`), as read on 2026-12-27; \
     docs/decisions/0033-finished-with-remarks.md section 5; docs/decisions/0070-what-a-cancelled-job-leaves.md section 4",
);
const JOB_NOT_DONE: GnomeRule = GnomeRule::new(
    "gnome.job.not-done-is-an-alert",
    "A job that failed, or left something behind when it was cancelled, is told in an alert over its document's window, and its row stays.",
    "docs/decisions/0058-a-failed-job-in-the-window-in-front.md; docs/decisions/0028-answers-to-a-jobs-question.md section 5, for the second in which it takes no answer. \
     A departure from https://developer.gnome.org/hig/patterns/feedback/dialogs.html, by which such dialogs \"should be avoided where possible\" and never pop up \"unexpectedly\": \
     nothing of what was asked for was done, and the reason and the remedy do not fit in a toast. Whoever is typing loses the letters until Escape. Files, Disks and Pika Backup do the same: \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c, \
     https://gitlab.gnome.org/GNOME/gnome-disk-utility/-/blob/main/src/disks/gdu-create-disk-image-dialog.c and \
     https://gitlab.gnome.org/World/pika-backup, as read on 2026-12-27",
);
const JOB_REPORT: GnomeRule = GnomeRule::new(
    "gnome.job.report-in-a-dialog",
    "Which things a job did not do as asked is a list in a dialog, grouped by what became of them, and says of each why.",
    "docs/decisions/0033-finished-with-remarks.md section 5; https://developer.gnome.org/hig/patterns/feedback/dialogs.html",
);
const LEFTOVER: GnomeRule = GnomeRule::new(
    "gnome.job.leftovers-among-the-jobs",
    "Files that an earlier run could not remove are told of in a row among the jobs, and never in a dialog.",
    "docs/decisions/0033-finished-with-remarks.md section 6",
);
/// "Search results views" are among the places for a page with a symbolic icon.
const KEYS_OF_A_LIST: GnomeRule = GnomeRule::new(
    "gnome.shortcuts.keys-of-a-list",
    "What a list does by keys that belong to no command is in the shortcuts dialog too: opening, selecting everything, and the context menu.",
    "no source found; the guidelines do not say. Follows Files, whose dialog has these three with these words and keys, as read on 2026-12-27: \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/shortcuts-dialog.blp",
);

const ESCAPE_ENDS_THE_SEARCH: GnomeRule = GnomeRule::new(
    "gnome.filter.escape-ends-it",
    "Escape ends a search from wherever in the window the keyboard is, and not from its entry alone.",
    "no source found; the guidelines do not say. Follows Files (`nautilus_window_slot_handle_event`) and File Roller, as read on 2026-12-27: \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-window-slot.c and https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c",
);

const NOTHING_FOUND: GnomeRule = GnomeRule::new(
    "gnome.filter.page-if-nothing-found",
    "A search that finds nothing has a page in place of the list that says so, and not that the folder is empty.",
    "https://developer.gnome.org/hig/patterns/feedback/placeholders.html; the heading is that of Files: \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-files-view.c (`nautilus_files_view_update_status_overlay`), as read on 2026-12-27",
);
/// The words are those of any other search. That there may be more is for the notice over the list.
const NOTHING_FOUND_IN_PART: GnomeRule = GnomeRule::new(
    "gnome.filter.says-so-though-not-all-was-read",
    "A search that finds nothing in what was read of a document says so as any other does, so that nobody waits for rows that never come.",
    "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3",
);
const FOUND_ANYWHERE: GnomeRule = GnomeRule::new(
    "gnome.filter.whole-archive-nearest-first",
    "A search finds things in the whole document, wherever one is in it, and what is below the folder one is in comes first.",
    "https://developer.gnome.org/hig/patterns/nav/search.html (a search is global, and the most relevant comes first); \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/resources/ui/nautilus-name-cell.blp (where the place stands, and that it is cut at its start); \
     docs/decisions/0061-what-a-search-shows-and-what-its-rows-stand-for.md section 6 (the two headings, which no app of GNOME's has)",
);
const FIRST_FIND_SELECTED: GnomeRule = GnomeRule::new(
    "gnome.filter.first-find-selected",
    "The first thing a search finds is selected with each new text, so that keys act on it at once, until somebody selects or deselects.",
    "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c (lines 4386 and 3780: in a search the first row is selected, unless somebody has selected); \
     https://mail.gnome.org/archives/commits-list/2022-September/msg05824.html (nautilus 0e704e21 says why: \"in order to allow keyboard shortcuts to take effect on it\"); \
     docs/decisions/0073-the-first-find-on-gnome.md section 1 (when it is selected anew)",
);
const ROW_IN_DOUBT: GnomeRule = GnomeRule::new(
    "gnome.collection.mark-if-in-doubt",
    "An item about which the document says two things has a warning sign after its name, which says so in words as well.",
    "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/resources/ui/nautilus-name-cell.blp (the place, as in Files); \
     https://developer.gnome.org/hig/guidelines/ui-icons.html (the size); \
     docs/decisions/0050-gnome-mark-on-a-doubtful-row.md (that there is a mark, and why it is not dimmed)",
);
const SPELLED_NAME: GnomeRule = GnomeRule::new(
    "gnome.collection.spells-out-what-is-hidden",
    "The list shows a name as it is, and if something is hidden in it, the tooltip and a screen reader spell it out.",
    "docs/decisions/0071-a-name-that-cannot-be-seen.md sections 2 and 4; that what cannot be seen is to be shown on request and by number or sign: \
     https://www.unicode.org/reports/tr55/#Invisibles",
);
const JOB_NOTIFICATION: GnomeRule = GnomeRule::new(
    "gnome.job.notification",
    "One notification stands for all jobs while there is no window, and leads to them; when a job ends unseen, another says how.",
    FILES_JOBS,
);
const JOBS_WINDOW: GnomeRule = GnomeRule::new(
    "gnome.job.window-without-close-button",
    "Where notifications do not last, jobs without a window have a small one that cannot be closed, instead of running unseen.",
    "docs/decisions/0027-jobs-outliving-windows.md items 3 and 4, against the guidelines' advice \
     (https://developer.gnome.org/hig/patterns/feedback/progress-bars.html), whose reason is that it is unclear what closing would do",
);
const JOB_INHIBIT: GnomeRule = GnomeRule::new(
    "gnome.job.holds-up-logout",
    "While a job runs that somebody wants done, logging out asks first and the computer does not go to sleep by itself.",
    "docs/decisions/0027-jobs-outliving-windows.md item 6",
);
const NAME_TAKEN: GnomeRule = GnomeRule::new(
    "gnome.job.asks-before-replacing",
    "Before a file is replaced, a dialog shows both and offers to stop, which Escape does, to skip it, to keep both, or to replace it, which is red.",
    "docs/decisions/0028-answers-to-a-jobs-question.md item 5: the shape is Files', \
     https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-file-conflict-dialog.blp, whose expander is called \"Rename\" \
     and is disabled under \"apply to all\"; ours is not, because it can keep both without being given a name. That replacing is red is libadwaita's own \
     \"Replace File?\", https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.AlertDialog.html",
);
const NAME_TAKEN_BY_A_FOLDER: GnomeRule = GnomeRule::new(
    "gnome.job.never-replaces-a-folder",
    "If a folder has the name of a file, the dialog says so and offers to stop, to skip the file or to keep both, and not to replace the folder.",
    "docs/decisions/0008-job-engine.md amendment 60: the folder stays, whatever is answered. Files copies no file over a folder either \
     (\"Any sane backend will fail with G_IO_ERROR_IS_DIRECTORY\", https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c), and where \
     a link meets one its dialog has \"Replace\" disabled, \"to avoid the deletion of the destination folder’s contents\" \
     (https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-operations-ui-manager.c). A button that is never enabled is left out here",
);
const PASSWORD: GnomeRule = GnomeRule::new(
    "gnome.job.asks-for-password",
    "A password is asked for in an alert dialog with one entry; Return unlocks, and Escape goes on without it.",
    "https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-operations-ui-manager-request-passphrase.blp",
);
const ENTRY_FAILED: GnomeRule = GnomeRule::new(
    "gnome.job.asks-after-a-failure",
    "When one file fails, a dialog says why and offers to stop, to skip it, or to try again; Escape leaves the question for later.",
    "docs/decisions/0028-answers-to-a-jobs-question.md item 1, against Files, where Escape stops \
     (https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-file-operations.c): its finished files stay, and ours may not",
);
const GO_AHEAD: GnomeRule = GnomeRule::new(
    "gnome.job.asks-before-too-much",
    "Before a job makes folders in bulk that its document does not list, or more than the disk has room for, a dialog says the numbers; Escape and Return do not go ahead.",
    "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4, and docs/decisions/0051-whose-words-a-job-speaks.md section 2 for the words, against Files, which says \"Not Enough Free Space to Extract\" and gives up \
     (https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c): a disk that compresses can hold more than it says",
);
const QUESTION_KEEPS_ITS_WINDOW: GnomeRule = GnomeRule::new(
    "gnome.job.question-keeps-its-window",
    "While a job asks something in a window, a person's request to close that window closes nothing and answers nothing, and the error bell sounds.",
    "docs/decisions/0049-gnome-window-closed-under-a-question.md section 1; as Files, whose window does nothing then while a taken name is asked about \
     (docs/research/gnome.md section 18), and by the contract of a dialog that may not be closed \
     (https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1.10/property.Dialog.can-close.html). For a file that failed, Files stops the copy, and we depart \
     from it: closing a window does not say that the job is to stop (docs/decisions/0019-owner-directions-2026-12-25.md D1.1, docs/decisions/0028-answers-to-a-jobs-question.md)",
);

/// "Error dialogs … often include just a single button to close the dialog"; "a single button can have both escape and
/// return bound to the same button"; dialogs "should always have a parent window", from which one without a window departs,
/// as a job's question does. Files' own says "OK" and is put on whatever window is in front (`show_dialog`, read
/// 2026-12-26). Three lines are our own choice: so much is read at a glance, and the log has them all.
const REFUSAL: GnomeRule = GnomeRule::new(
    "gnome.refusal.alert",
    "What was not done is said at once, over the window it was asked for in or by itself, in one dialog with one button; of many things three are named.",
    "docs/decisions/0030-refusals-nobody-waits-for.md item 4; docs/decisions/0057-gnome-headings-and-their-verbs.md; https://developer.gnome.org/hig/patterns/feedback/dialogs.html (\"Error Dialogs\"), against the parent that it wants for every dialog",
);

/// A message that the guidelines leave without its full stop.
const fn one_sentence(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: false }
}

const fn sentences(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true }
}

const fn answers_job(answer: GnomeJobAnswer, label: &'static str, access_key: char, appearance: GnomeResponseAppearance) -> GnomeAlertResponse {
    GnomeAlertResponse {
        answer: GnomeAlertAnswer::AnswerJob(answer),
        label: PlanLabel::platform(label).with_access_key(access_key),
        appearance,
        is_default: false,
        is_close: false,
    }
}

/// That response, chosen by Escape too.
const fn has_escape(mut response: GnomeAlertResponse) -> GnomeAlertResponse {
    response.is_close = true;
    response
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

/// The row for *any* value of a standing. The one before it is for one kind alone.
const fn place_of_standing(standing: ColumnStanding) -> usize {
    match standing {
        ColumnStanding::Identifying => 0,
        ColumnStanding::ShownByDefault => 2,
        ColumnStanding::AvailableOnRequest => 3,
    }
}

const _: () = {
    let general = [ColumnStanding::Identifying, ColumnStanding::ShownByDefault, ColumnStanding::AvailableOnRequest];
    let mut index = 0;
    while index < general.len() {
        let row = &COLUMNS[place_of_standing(general[index])];
        assert!(row.value.is_none() && place_of_standing(row.standing) == place_of_standing(general[index]), "a row of COLUMNS is out of place");
        index += 1;
    }
    assert!(COLUMNS.len() == 4, "a row is missing from COLUMNS, or one too many is in it");
};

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

const fn place_of_setting(role: StandardSettingRole) -> usize {
    match role {
        StandardSettingRole::FoldersBeforeFiles => 0,
    }
}

const fn place_of_setting_kind(kind: GnomeSettingKind) -> usize {
    match kind {
        GnomeSettingKind::Flag => 0,
        GnomeSettingKind::Choice => 1,
        GnomeSettingKind::Number => 2,
        GnomeSettingKind::Directory => 3,
        GnomeSettingKind::Text => 4,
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
    COLUMN_WIDTHS, value at place_of_value, 7 rows;
    CHOICES, role at place_of_choice, 5 rows;
    GATHERING, asked at place_of_asked, 10 rows;
    HEADER, prominence at place_of_prominence, 3 rows;
    CONSEQUENCES, reversal at place_of_reversal, 2 rows;
    SETTING_ROLES, role at place_of_setting, 1 rows;
    SETTING_ROWS, kind at place_of_setting_kind, 5 rows;
}

const HEADER: &[GnomeProminenceRule] = &[
    GnomeProminenceRule {
        prominence: ActionProminence::InView,
        in_header_when: Some(GnomePlanCondition::Always),
        rule: GnomeRule::new(
            "gnome.header.primary-at-start",
            "The most prominent actions are buttons at the start of the header bar.",
            HEADER_BARS,
        ),
    },
    GnomeProminenceRule {
        prominence: ActionProminence::InViewIfRoom,
        in_header_when: Some(GnomePlanCondition::WindowAtLeast { sp: 550 }),
        rule: GnomeRule::new(
            "gnome.header.if-room",
            "What is only fairly prominent is in the header bar while the window is wide enough.",
            "no source found; the guidelines want few controls and name no width. 550sp is where libadwaita's own example \
             takes controls out of a header bar, as read on 2026-12-25: \
             https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/adaptive-layouts.html",
        ),
    },
    GnomeProminenceRule {
        prominence: ActionProminence::Reachable,
        in_header_when: None,
        rule: GnomeRule::new(
            "gnome.header.few-controls",
            "What is not prominent is left out of the header bar, which should hold few controls.",
            HEADER_BARS,
        ),
    },
];

const SETTING_ROWS: &[GnomeSettingRowRule] = &[
    setting_row(GnomeSettingKind::Flag, GnomeSettingRow::Switch),
    // Files has a pair of toggles for two short choices as well, and a combo row for three.
    setting_row(GnomeSettingKind::Choice, GnomeSettingRow::Combo),
    setting_row(GnomeSettingKind::Number, GnomeSettingRow::Spin),
    setting_row(GnomeSettingKind::Directory, GnomeSettingRow::Folder),
    setting_row(GnomeSettingKind::Text, GnomeSettingRow::Entry),
];

const fn setting_row(kind: GnomeSettingKind, row: GnomeSettingRow) -> GnomeSettingRowRule {
    GnomeSettingRowRule { kind, row, rule: GnomeRule::new(
        "gnome.settings.row-by-type",
        "A yes or no is a switch, one of a few is chosen from a list, and a number, a text or a folder has libadwaita's row for it.",
        "https://developer.gnome.org/hig/patterns/containers/boxed-lists.html (\"Predefined List Rows\")",
    ) }
}

const SETTING_ROLES: &[GnomeSettingRoleRule] = &[GnomeSettingRoleRule {
    role: StandardSettingRole::FoldersBeforeFiles,
    default: Some(ParamConstant::Flag(true)),
    // A person can turn it off in Files ("Sort Folders Before Files"), and nowhere in File Roller.
    rule: GnomeRule::new(
        "gnome.setting.folders-before-files",
        "Folders stand before files until somebody wants it otherwise, as in Files and in File Roller.",
        "docs/decisions/0019-owner-directions-2026-12-25.md D17; \
         https://gitlab.gnome.org/GNOME/gtk/-/blob/4.22.0/gtk/org.gtk.gtk4.Settings.FileChooser.gschema.xml (`sort-directories-first`, \
         which is on, and which Files reads); File Roller asks nobody: \
         https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c, as read on 2026-12-27",
    ),
}];

const CONSEQUENCES: &[GnomeConsequenceRule] = &[
    GnomeConsequenceRule {
        reversal: OperationReversal::RecoverableFromTrash,
        asks: None,
        rule: GnomeRule::new(
            "gnome.consequence.no-question-if-recoverable",
            "What can be got back from the trash is done without asking.",
            "no source found; the guidelines want a question or an offer to undo, and prefer the offer, for which neither a \
             definition nor a plan has a word yet (0002 Deferred 5). What is in the trash can at least be put back",
        ),
    },
    GnomeConsequenceRule {
        reversal: OperationReversal::Irreversible,
        asks: Some("This cannot be undone."),
        rule: GnomeRule::new(
            "gnome.consequence.ask-if-irreversible",
            "Before something is destroyed for good, a dialog asks.",
            DIALOGS,
        ),
    },
];

/// Shortcuts: `reference/keyboard.html`. Words of the standard items:
/// `patterns/controls/menus.html`. The others are the words of that same table of
/// shortcuts, but for "Search" (`patterns/feedback/tooltips.html`), which is what
/// GNOME calls narrowing a list; "find" there means going from match to match
/// (`patterns/nav/search.html`). Icons are only those a header bar button of a
/// first-party app shows without a label, but for Open's: no first-party app was found
/// that does. Text Editor's button says "Open", and has no icon.
const ROLES: &[GnomeRoleRule] = &[
    role(StandardActionRole::New, "New", 'n', Some("document-new-symbolic"), &["<Control>n"], GnomeRule::new(
        "gnome.action.role-new",
        "New is called \"New\" and has Ctrl+N.",
        SHORTCUTS,
    )),
    role(StandardActionRole::Open, "Open", 'o', Some("document-open-symbolic"), &["<Control>o"], GnomeRule::new(
        "gnome.action.role-open",
        "Open is called \"Open\", has a folder as its icon, and has Ctrl+O.",
        SHORTCUTS,
    )),
    GnomeRoleRule {
        effect: Some(GnomeActionEffect::OfferRecentDocuments),
        ..role(
            StandardActionRole::OpenRecent,
            "Open Recent",
            'r',
            None,
            &[],
            GnomeRule::new(
                "gnome.action.role-open-recent",
                "The list of recent documents is called \"Open Recent\".",
                "no source found; the guidelines have no such item, and the words are our own",
            ),
        )
    },
    GnomeRoleRule {
        effect: Some(GnomeActionEffect::CloseWindow),
        ..role(StandardActionRole::Close, "Close Window", 'c', None, &["<Control>w"], GnomeRule::new(
            "gnome.action.role-close",
            "Close is called \"Close Window\" and has Ctrl+W.",
            SHORTCUTS,
        ))
    },
    GnomeRoleRule {
        effect: Some(GnomeActionEffect::CloseEveryWindow),
        ..role(StandardActionRole::Quit, "Quit", 'q', None, &["<Control>q"], GnomeRule::new(
            "gnome.action.quit-closes-every-window",
            "Quit has Ctrl+Q and closes every window, and work that is still going on is finished and not cut off.",
            "https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-application.c (`action_quit`); docs/decisions/0027-jobs-outliving-windows.md item 5",
        ))
    },
    role(StandardActionRole::Preferences, "Preferences", 'p', None, &["<Control>comma"], GnomeRule::new(
        "gnome.action.role-preferences",
        "Settings are called \"Preferences\" and have Ctrl+comma.",
        SHORTCUTS,
    )),
    GnomeRoleRule {
        role: StandardActionRole::About,
        words: GnomeRoleWords::BeforeAppName("About"),
        access_key: 'a',
        icon: None,
        accelerators: &[],
        effect: None,
        rule: GnomeRule::new(
            "gnome.action.role-about",
            "About is called \"About\" and the app's name.",
            MENUS,
        ),
    },
    role(StandardActionRole::Help, "Help", 'h', None, &["F1"], GnomeRule::new(
        "gnome.action.role-help",
        "Help is called \"Help\" and has F1.",
        SHORTCUTS,
    )),
    role(StandardActionRole::Cut, "Cut", 't', None, &["<Control>x"], GnomeRule::new(
        "gnome.action.role-cut",
        "Cut has GNOME's word and Ctrl+X.",
        SHORTCUTS,
    )),
    role(StandardActionRole::Copy, "Copy", 'c', None, &["<Control>c"], GnomeRule::new(
        "gnome.action.role-copy",
        "Copy has GNOME's word and Ctrl+C.",
        SHORTCUTS,
    )),
    role(StandardActionRole::Paste, "Paste", 'p', None, &["<Control>v"], GnomeRule::new(
        "gnome.action.role-paste",
        "Paste has GNOME's word and Ctrl+V.",
        SHORTCUTS,
    )),
    role(StandardActionRole::SelectAll, "Select All", 'a', None, &["<Control>a"], GnomeRule::new(
        "gnome.action.role-select-all",
        "Select All has GNOME's words and Ctrl+A.",
        SHORTCUTS,
    )),
    role(StandardActionRole::Find, "Search", 's', Some("edit-find-symbolic"), &["<Control>f"], GnomeRule::new(
        "gnome.action.role-find",
        "Finding in a list is called \"Search\", has a magnifier, and has Ctrl+F.",
        SEARCH,
    )),
    role(
        StandardActionRole::Delete,
        "Delete",
        'd',
        None,
        &["Delete"],
        GnomeRule::new(
            "gnome.action.role-delete",
            "Delete is called \"Delete\" and has the Delete key.",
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
        GnomeRule::new(
            "gnome.action.role-rename",
            "Rename is called \"Rename\" and has F2.",
            "no source found; the guidelines have no key for it. Files uses F2, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/shortcuts-dialog.blp",
        ),
    ),
    role(StandardActionRole::Properties, "Properties", 'r', None, &["<Alt>Return"], GnomeRule::new(
        "gnome.action.role-properties",
        "Facts about a thing are called \"Properties\" and have Alt+Return.",
        SHORTCUTS,
    )),
];

const fn role(
    role: StandardActionRole,
    words: &'static str,
    access_key: char,
    icon: Option<&'static str>,
    accelerators: &'static [&'static str],
    rule: GnomeRule,
) -> GnomeRoleRule {
    GnomeRoleRule { role, words: GnomeRoleWords::Words(words), access_key, icon, accelerators, effect: None, rule }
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
        "Each intent an app can declare has one icon of the standard theme.",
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
    GnomeGroupRule { about, shortcuts_title, noun_is_better, rule: GnomeRule::new(
        "gnome.shortcuts.section-title",
        "A section of the shortcuts dialog is named as a menu of a menu bar would be, but \"General\" in place of \"File\".",
        SHORTCUTS,
    ) }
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
        keys_are_for: None,
        about: ActionGroupAbout::Application,
        rule: GnomeRule::new(
            "gnome.catalog.keyboard-shortcuts",
            "Every app has a dialog that lists its shortcuts, on Ctrl+?.",
            MENUS,
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::NewWindow,
        supplied: GnomeCatalogOccasion::WhereAWindowCanBeEmpty,
        group: GnomeActionGroup::App,
        name: "new-window",
        words: "New Window",
        access_key: 'n',
        accelerators: &["<Control>n"],
        keys_are_for: Some(StandardActionRole::New),
        about: ActionGroupAbout::DocumentLifecycle,
        rule: GnomeRule::new(
            "gnome.catalog.new-window",
            "There can always be one more window, on Ctrl+N unless the app makes something new with that.",
            "docs/decisions/0021-windows-tabs-documents.md item 5; https://gitlab.gnome.org/GNOME/loupe/-/blob/main/src/application.rs",
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::ShowOperations,
        supplied: GnomeCatalogOccasion::WhereAJobOutlivesWindows,
        group: GnomeActionGroup::App,
        name: "show-operations",
        words: "Show Operations",
        access_key: 'o',
        accelerators: &[],
        keys_are_for: None,
        about: ActionGroupAbout::Application,
        rule: GnomeRule::new(
            "gnome.catalog.show-operations",
            "The notification of running jobs leads to the list of them, in a window that is opened if there is none.",
            FILES_JOBS,
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::CloseWindow,
        supplied: GnomeCatalogOccasion::UnlessDeclared(StandardActionRole::Close),
        group: GnomeActionGroup::Win,
        name: "close",
        words: "Close Window",
        access_key: 'c',
        accelerators: &["<Control>w"],
        keys_are_for: None,
        about: ActionGroupAbout::Application,
        rule: GnomeRule::new(
            "gnome.catalog.every-window-closes",
            "Every window closes on Ctrl+W, whether or not the app declared it.",
            WINDOWS,
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::CopyEntries,
        supplied: GnomeCatalogOccasion::WhereItemsCanBeTakenOut,
        group: GnomeActionGroup::Win,
        name: "copy",
        words: "Copy",
        access_key: 'c',
        accelerators: &["<Control>c"],
        keys_are_for: None,
        about: ActionGroupAbout::Selection,
        rule: GnomeRule::new(
            "gnome.catalog.copy-where-dragging-out",
            "Where items can be dragged out they can also be copied, for people who do not drag.",
            "docs/decisions/0010-gnome-frontend.md D5.9",
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::ToggleUtilityPane,
        supplied: GnomeCatalogOccasion::WhereAUtilityPane,
        group: GnomeActionGroup::Win,
        name: "side-pane",
        words: "Side Pane",
        access_key: 's',
        accelerators: &["F9"],
        keys_are_for: None,
        about: ActionGroupAbout::Presentation,
        rule: GnomeRule::new(
            "gnome.catalog.side-pane",
            "A pane beside the content can be shown and hidden, with F9.",
            UTILITY_PANES,
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::GoUp,
        supplied: GnomeCatalogOccasion::WhereThereAreFolders,
        group: GnomeActionGroup::Win,
        name: "go-up",
        words: "Go Up",
        access_key: 'u',
        accelerators: &["<Alt>Up"],
        keys_are_for: None,
        about: ActionGroupAbout::Presentation,
        rule: GnomeRule::new(
            "gnome.catalog.go-up",
            "Where folders can be gone into, Alt+Up leads out of one, as in Files.",
            "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-window-slot.c (\"slot.up\", \"<alt>Up\"), as read on 2026-12-27",
        ),
    },
    GnomeCatalogRule {
        action: GnomeCatalogAction::OpenItemLocation,
        supplied: GnomeCatalogOccasion::WhereFoldersAreSearched,
        group: GnomeActionGroup::Win,
        name: "open-item-location",
        words: "Open Item Location",
        access_key: 'l',
        accelerators: &["<Control><Alt>o"],
        keys_are_for: None,
        about: ActionGroupAbout::Selection,
        rule: GnomeRule::new(
            "gnome.catalog.open-item-location",
            "What a search found can be shown in its folder, with Ctrl+Alt+O, and has a menu item for it that is not there otherwise.",
            "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c (\"view.open-item-location\", Ctrl+Alt+O) and \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/resources/menu/nautilus-files-view-context-menus.ui (after what opens; `hidden-when`), as read on 2026-12-31",
        ),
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
        value: None,
        expands: true,
        // Eight of a beginning, the "…", and an ending as long as ".tar.gz". Our own number (0043 section 2).
        least_characters: 16,
        shows_icon: true,
        initially_visible: true,
        rule: GnomeRule::new(
            "gnome.column.identifying-expands",
            "The column that says which item a row is comes with the icon and takes the width that is left.",
            "no source found; follows Files, whose name cell has the icon and expands, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-name-cell.blp",
        ),
    },
    // In front of the general one for its standing, or it would never be found.
    GnomeColumnRule {
        standing: ColumnStanding::ShownByDefault,
        value: Some(CellValueType::Kind),
        expands: false,
        least_characters: 0,
        shows_icon: false,
        initially_visible: false,
        rule: GnomeRule::new(
            "gnome.column.kind-said-by-icon",
            "What kind of file a row is, its icon and the ending of its name say already, so a column for that is hidden until it is asked for.",
            "docs/decisions/0043-a-narrow-window-on-gnome.md section 2; Files' `default-visible-columns` is name, size and date, as read on 2026-12-27: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.gnome.nautilus.gschema.xml",
        ),
    },
    GnomeColumnRule {
        standing: ColumnStanding::ShownByDefault,
        value: None,
        expands: false,
        least_characters: 0,
        shows_icon: false,
        initially_visible: true,
        rule: GnomeRule::new(
            "gnome.column.shown",
            "A column that most people need is there from the start.",
            "no source found; the app's definition says of which columns that is so, by their `standing`, and is where to change it",
        ),
    },
    GnomeColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        value: None,
        expands: false,
        least_characters: 0,
        shows_icon: false,
        initially_visible: false,
        rule: GnomeRule::new(
            "gnome.column.on-request-hidden",
            "A column that few people need is hidden until it is asked for.",
            "no source found; follows Files, which has a dialog to choose columns with, as read on 2026-12-25: \
             https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-column-chooser.blp",
        ),
    },
];

/// 9 and 16 are our own numbers (0043 section 2).
const COLUMN_WIDTHS: &[GnomeColumnWidthRule] = &[
    GnomeColumnWidthRule { value: CellValueType::Text, width: GnomeColumnWidth::Characters(16) },
    GnomeColumnWidthRule { value: CellValueType::ByteCount, width: GnomeColumnWidth::WidestOfFormat },
    GnomeColumnWidthRule { value: CellValueType::Timestamp, width: GnomeColumnWidth::WidestOfFormat },
    GnomeColumnWidthRule { value: CellValueType::Kind, width: GnomeColumnWidth::Characters(16) },
    GnomeColumnWidthRule { value: CellValueType::Count, width: GnomeColumnWidth::Characters(9) },
    GnomeColumnWidthRule { value: CellValueType::Ratio, width: GnomeColumnWidth::WidestOfFormat },
    GnomeColumnWidthRule { value: CellValueType::Flag, width: GnomeColumnWidth::WidestOfFormat },
];

const FILE_DIALOG: GnomeRule = GnomeRule::new(
    "gnome.gather.file-dialog",
    "A file or folder is asked for with GNOME's own file dialog.",
    "https://docs.gtk.org/gtk4/class.FileDialog.html",
);
const FORM: GnomeRule = GnomeRule::new(
    "gnome.gather.form",
    "Anything else an action has to know is asked for in a dialog with a row for each answer.",
    DIALOGS,
);

/// "Label the affirmative button with a specific imperative verb"
/// (`patterns/feedback/dialogs.html`). Field labels are in sentence capitals and a
/// switch's are not (`guidelines/writing-style.html`).
const GATHERING: &[GnomeGatheringRule] = &[
    file(GnomeAskedValue::ExistingFile, GnomeFileDialogMode::Open, None),
    file(GnomeAskedValue::ExistingFiles, GnomeFileDialogMode::OpenMultiple, None),
    GnomeGatheringRule {
        asked: GnomeAskedValue::DestinationDirectory,
        by: GnomeGatheringMeans::FileDialog { mode: GnomeFileDialogMode::SelectFolder, accept: None },
        // Files says "Select" on its own, and File Roller "Extract".
        rule: GnomeRule::new(
            "gnome.gather.destination-named-after-action",
            "The button of the dialog for a folder says what is then done there, and not only that it is chosen.",
            DIALOGS,
        ),
    },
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
