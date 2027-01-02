//! KDE Plasma as it is: every row of [`KdeIdiomRules::STANDARD`].
//!
//! Read on 2026-12-25: the guidelines (<https://develop.kde.org/hig/>, from their
//! source, <https://invent.kde.org/documentation/develop-kde-org>), KDE Frameworks
//! 6.33.0, Ark and Dolphin 26.12.0; Ark was also run. A link into
//! `invent.kde.org` names the version. What the rules make of the archive manager,
//! and what they were tried on, is in `docs/research/kde-idiom-rules.md`.

use std::borrow::Cow;

use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, PlanCasing, PlanJobLineAnswer, PlanLabel, PlanMessage, PlanMessageText, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_plan::kde::{
    KdeActionEffect, KdeActivationGesture, KdeCatalogActionMaker, KdeCollectionExtent, KdeColumnWidth, KdeCurrentRowReveal, KdeFactValueLines, KdeFactValuePlace, KdeFileDialogMode, KdeFolderOnTheWay, KdeCatalogCustomAction, KdeFormControl, KdeGuiItem, KdeIconName, KdeKeySequence, KdeMergePoint, KdeJobEndMessagePlan, KdeJobEndingsPlan, KdeJobMakingFoldersWords, KdeJobQuestionCancel, KdeJobReportPlan, KdeJobSurface, KdeJobUnit, KdeLeftoverMessagePlan, KdeMessageType,
    KdeOutwardArrowOnOpenFolder, KdePageDialogFace, KdeRowInDoubtPlan, KdeSpelledNamePlan, KdeRowsLookedAt, KdeSettingNotWrittenPlan, KdeSettingsTaken, KdeSetupGuiOptions, KdeStandardAction, KdeStandardShortcut, KdeTabCommand, KdeTabMenuItem, KdeScrollStep, KdeTextElide, KdeToolBarPriority, KdeViewPlaceholderPlan, KdeMenuButton, KdeNotDonePlan, KdeTitleOfWorkedOn,
};
use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, ColumnStanding, OperationReversal, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::{CellValueType, DocumentWindowSharing, JobCircumstance, ParamConstant};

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
/// How Ark asks: `OverwriteQuery`, `PasswordNeededQuery`.
const ARK_QUERIES: &str = "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/queries.cpp";
/// Its Escape is its "Cancel": `cancelPressed()` is `done(Result_Cancel)`, which is also what
/// `QDialog::reject` gives. So what stops the job there is a button that says so (0028 item 9.3).
const KIO_RENAMES: &str = "https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp, as Ark has it: \
     https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/queries.cpp";
const DOLPHIN_RC: &str = "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinui.rc";
const DOLPHIN_WINDOW: &str = "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp";

/// Something KDE says of its own accord. It keeps its full stop (0015 D2.3).
const fn tells(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true }
}

const fn named(icon: &'static str) -> KdeIconName {
    KdeIconName(Cow::Borrowed(icon))
}

impl KdeIdiomRules {
    /// KDE Plasma as it is: the default.
    pub const STANDARD: Self = Self {
        roles: Cow::Borrowed(ROLES),
        delete_to_trash: KdeRule::new(
            "kde.action.delete-is-move-to-trash",
            "Delete is KDE's \"Move to Trash\" where the thing can be got back.",
            DOLPHIN_RC,
        ),
        // Text, icon and shortcut of its own, in the window's collection.
        named_action: KdeRule::new(
            "kde.action.named",
            "An action the app names itself has the app's words, the icon of its intent, and the shortcut its author wished for if that is free.",
            ARK_PART,
        ),
        icons: Cow::Borrowed(ICON_INTENTS),
        taken_shortcuts: KdeTakenShortcutsRule {
            taken: Cow::Borrowed(TAKEN),
            rule: KdeRule::new(
                "kde.action.shortcut-is-taken",
                "A shortcut that means something else in every KDE app is not given to an action of the app's own.",
                STANDARD_SHORTCUTS,
            ),
        },
        // "Set shortcuts using modifier and alphanumeric keys; never just a function
        // key, as these can be hard to access on laptops."
        no_bare_function_keys: KdeRule::new(
            "kde.action.no-bare-function-keys",
            "No action of the app's own has a function key alone for a shortcut.",
            "https://develop.kde.org/hig/layout_and_nav/#common-layouts-and-responsiveness",
        ),
        // Ark's "Extract" opens a dialog that begins with "Selected files only" if anything is selected,
        // and else says "Extract All Files". Its "Extract All" clears the selection and opens the same.
        selection_else_everything: Some(KdeRule::new(
            "kde.action.selection-else-everything",
            "Where the same can be done to everything and to what is selected, the keys do it to what is selected, if anything is; with Shift, to everything.",
            "docs/decisions/0019-owner-directions-2026-12-25.md D16, as in Ark: \
             https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L388-400, #L1127-1169",
        )),
        wording: KdeWordingRules {
            titles: (PlanCasing::Title, KdeRule::new(
                "kde.wording.title-case",
                "Commands, menus, column headers, titles and buttons Are Written Like This.",
                HIG_CASE,
            )),
            labels: (PlanCasing::Sentence, KdeRule::new(
                "kde.wording.sentence-case",
                "Labels in front of a control and texts in an empty view are written like this.",
                HIG_CASE,
            )),
            // "If it always requires additional user input before it completes". Being
            // asked whether one is sure does not count: KDE's own "Delete" has none.
            ellipsis: KdeRule::new(
                "kde.wording.ellipsis",
                "A command ends in \"…\" if it always needs an answer before it does anything; being asked whether one is sure does not count.",
                "https://develop.kde.org/hig/text_and_labels/#ellipses",
            ),
            // "Manually assign accelerator keys only for text in buttons, radio
            // buttons, checkboxes, and switches (in other places, they are
            // auto-generated)." Ark writes them for some menu items all the same.
            access_keys: KdeRule::new(
                "kde.wording.access-keys",
                "The app's author may wish for the letter that invokes something, and KDE finds the others.",
                "https://develop.kde.org/hig/text_and_labels/",
            ),
        },

        catalog: Cow::Borrowed(CATALOG),

        standards: KdeStandardsFile {
            menus: Cow::Borrowed(STANDARD_MENUS),
            own_menus_before: "bookmarks",
            tool_bar: STANDARD_TOOL_BAR,
            placed: KdeRule::new(
                "kde.standards.places-by-name",
                "KDE's own file puts every standard action where KDE users look for it, in the menus and on the toolbar.",
                UI_STANDARDS,
            ),
        },
        groups: Cow::Borrowed(GROUPS),
        own_title_is_taken: KdeRule::new(
            "kde.menu.own-title-is-taken",
            "A group whose menu would be called like one of KDE's goes into the standard menu for its subject.",
            "docs/decisions/0019-owner-directions-2026-12-25.md D1: KDE gives no good answer (Ark renames KDE's File menu), so KDE's File \
             and Edit stay, as on macOS and Windows, and what is done to the selection is in Edit",
        ),
        groups_apart: KdeRule::new(
            "kde.menu.groups-apart",
            "Several groups in one menu have a line between them.",
            "https://develop.kde.org/hig/layout_and_nav/#grouping",
        ),

        tool_bar: Cow::Borrowed(PROMINENCES),
        // Ark has one button "Extract" for all its ways to extract, and what differs in where
        // to is in the menu of its arrow (`Part::updateQuickExtractMenu`). A picture that is
        // there twice says nothing, and the second is told from the first only by its tool tip.
        tool_bar_twins: KdeRule::new(
            "kde.toolbar.one-icon-once",
            "An action that would be only an icon on the toolbar, and one that is there already, drops down from the button that has it.",
            ARK_PART,
        ),
        tool_bar_selection: KdeRule::new(
            "kde.toolbar.selection-set-off",
            "On the toolbar, what is done to the selection comes after the rest, behind a line.",
            ARK_RC,
        ),
        tool_bar_hamburger: KdeRule::new(
            "kde.toolbar.hamburger-last",
            "The hamburger button is at the far end of the toolbar.",
            ARK_RC,
        ),
        hamburger_menu: KdeHamburgerRule {
            standard_menus: Cow::Borrowed(&["settings"]),
            // "Don't put standard app and window management actions like 'Quit' and
            // 'Minimize' in a hamburger menu."
            omits: Cow::Borrowed(&[StandardActionRole::Close, StandardActionRole::Quit]),
            rule: KdeRule::new(
                "kde.hamburger.what-matters",
                "The hamburger menu holds what would be on the toolbar, the app's own menus and Settings, but neither Close nor Quit.",
                HIG_MENUS,
            ),
        },

        context_menu: KdeRule::new(
            "kde.context-menu.selection-actions",
            "What can be done to the selected items is in a context menu.",
            ARK_RC,
        ),
        context_activation_first: KdeRule::new(
            "kde.context-menu.activation-first",
            "What opens an item heads the context menu, by itself.",
            ARK_RC,
        ),
        context_by_relevance: KdeRule::new(
            "kde.context-menu.by-relevance",
            "The rest of a context menu is in the order in which the app says things matter.",
            "no source found; the guidelines do not say, and it is what the definition's order is for (0002 D4.2)",
        ),

        setup_gui: KdeSetupGuiRule {
            options: KdeSetupGuiOptions { tool_bar: true, keys: true, status_bar: false, save: true, create: true },
            rule: KdeRule::new(
                "kde.window.setup-gui",
                "KDE's main window sets up the toolbar, the shortcuts dialog and the saving of sizes, and no status bar.",
                "docs/decisions/0018-plan-type-gaps.md item 2",
            ),
        },
        menu_bar_at_first: KdeMenuBarRule {
            is_visible: false,
            // Line 229. Ark's line 212 hides it as well ("hide menubar by default in
            // code", commit 3451b145e), and before 26.12 its configuration did; that
            // the line comes to nothing is a mistake of Ark's.
            rule: KdeRule::new(
                "kde.window.menu-bar-hidden-at-first",
                "A new user sees no menu bar.",
                DOLPHIN_WINDOW,
            ),
        },
        browser_window: KdeWindowRule {
            // 47 by 31 of the 18 pixels the guidelines want window sizes to be a
            // multiple of: the nearest to the 853 by 533 that Ark opens with, and the
            // height of a menu bar more.
            width: 846,
            height: 558,
            rule: KdeRule::new(
                "kde.window.browser",
                "The main window is about as large at first as Ark's, in steps of KDE's grid.",
                "https://develop.kde.org/hig/layout_and_nav/#spacings-and-sizes",
            ),
        },
        fact_sheet_window: KdeWindowRule {
            // Our own, in the same multiples: a dialog grows with what is in it.
            width: 450,
            height: 450,
            rule: KdeRule::new(
                "kde.window.fact-sheet",
                "Facts about one thing are in a dialog.",
                "https://develop.kde.org/hig/displaying_content/#page-vs-dialog-vs-overlaysheet",
            ),
        },
        housing: Cow::Borrowed(HOUSING),
        // "If the dialog was opened from a button or menu item, echo its label in the
        // dialog title."
        dialog_title: KdeRule::new(
            "kde.window.dialog-echoes-its-command",
            "A dialog is called what the command is called that brought it up.",
            "https://develop.kde.org/hig/text_and_labels/#window-titles",
        ),
        // "Good: Properties → Properties for [file name]". Ark's says so too.
        dialog_names_its_document: KdeRule::new(
            "kde.window.properties-for-a-document",
            "The dialog of Properties says in its title what it is about: \"Properties for\" and the document's name.",
            "https://develop.kde.org/hig/text_and_labels/#window-titles; as in Ark: \
             https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/propertiesdialog.cpp",
        ),
        empty_start: KdeRule::new(
            "kde.start.browser-with-placeholder",
            "Started with nothing to open, the app shows its main window with the page for that.",
            HIG_WELCOMING,
        ),

        collection: KdeRule::new(
            "kde.part.collection",
            "A list of things with facts about them is a tree view with columns.",
            ARK_VIEW,
        ),
        hierarchy: KdeHierarchyRule {
            // The guidelines want few trees, "only … where the content being shown
            // already has an inherent tree-like structure". An archive has.
            shows: KdeCollectionExtent::Tree,
            rule: KdeRule::new(
                "kde.collection.tree",
                "A list with folders is a tree.",
                ARK_VIEW,
            ),
        },
        activation: KdeActivationRule {
            gesture: KdeActivationGesture::SystemSetting,
            rule: KdeRule::new(
                "kde.collection.system-setting-opens",
                "An item opens on a single or a double click, as the user has it in System Settings.",
                "https://doc.qt.io/qt-6/qabstractitemview.html#activated",
            ),
        },
        columns: Cow::Borrowed(COLUMNS),
        column_widths: Cow::Borrowed(COLUMN_WIDTHS),
        sorting: KdeSortingRule {
            offer: PlannedSortOffer::EverySortable,
            menu: KdeActionMenuWords { name: "sort", text: "Sort By", icon: "view-sort", category: "Sorting", button: KdeMenuButton::OpensOnAClick },
            ascending: "Ascending",
            descending: "Descending",
            rule: KdeRule::new(
                "kde.collection.sort-by-command",
                "Like a click on the header, the View menu sorts by every column, there or not, and it marks the one in force, \
                 so the order can stay when its column is put away; on a toolbar a click opens this menu.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; as in Dolphin: \
                 https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L299; \
                 docs/decisions/0063-sorted-by-a-column-that-is-put-away.md; Dolphin 26.12.0 keeps the order too (run): docs/research/kde-idiom-rules.md, \"Run on 2026-12-27\"",
            ),
        },
        sort_words: Cow::Borrowed(SORT_WORDS),
        column_choice: KdeColumnChoiceRule {
            menu: KdeActionMenuWords { name: "additional_info", text: "Show Additional Information", icon: "documentinfo", category: "Show Field", button: KdeMenuButton::OpensOnAClick },
            rule: KdeRule::new(
                "kde.collection.columns-by-command",
                "Columns are shown and put away in the View menu too, each with a check mark; on a toolbar a click opens the same menu.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 3; as in Dolphin: \
                 https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L337",
            ),
        },
        column_memory: KdeColumnMemoryRule {
            widths: PlannedWidthMemory::Kept,
            reset: "Reset Columns",
            rule: KdeRule::new(
                "kde.collection.columns-remembered",
                "A new tab has the columns that were chosen last, in their order and as wide as they were, until they are reset.",
                "docs/decisions/0056-columns-by-keys-and-remembered.md section 4; Dolphin keeps them for all folders alike by default \
                 (`GlobalViewProps`), as read on 2026-12-27: \
                 https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/dolphin_generalsettings.kcfg",
            ),
        },
        column_width: KdeRule::new(
            "kde.column.width-by-value",
            "A column is as wide as the widest text its format writes.",
            "docs/decisions/0062-kdes-name-column-in-a-deep-tree.md section 2; docs/decisions/0043-a-narrow-window-on-gnome.md section 2. Ark's follow the \
             contents (`ResizeToContents`), and nobody can drag them",
        ),
        // Dolphin asks its user, and this is what it does until they say otherwise. Ark has Qt's own, which cuts the end off.
        elides: KdeElideRule {
            elides: KdeTextElide::Middle,
            rule: KdeRule::new(
                "kde.collection.names-cut-in-the-middle",
                "A name that is too long for its column is cut in the middle, so that its end can be read.",
                "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/dolphin_contentdisplaysettings.kcfg#L41 (`ElidingMode`)",
            ),
        },
        // Ark has Qt's own, by rows. A wheel moves either as far, for Qt makes a step of a row's height.
        scrolls: KdeScrollRule {
            by: KdeScrollStep::Pixels,
            rule: KdeRule::new(
                "kde.collection.scrolls-by-pixels",
                "A list is scrolled by pixels and not by whole rows, so it follows a finger on a touchpad, and what comes over it moves no row from under the pointer.",
                "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistcontainer.cpp; docs/decisions/0047-mid-m3-gaps.md item 1",
            ),
        },
        reveals: KdeRevealRule {
            reveals: KdeCurrentRowReveal::Name,
            rule: KdeRule::new(
                "kde.collection.keys-reveal-the-name",
                "Moving by keys brings the name of the row into view.",
                "docs/decisions/0062-kdes-name-column-in-a-deep-tree.md section 5: neither Ark nor Qt does it",
            ),
        },
        // Qt's hangs on where the list is scrolled to, and that is our doing: the rule above.
        outward_arrow: KdeOutwardArrowRule {
            on_open_folder: KdeOutwardArrowOnOpenFolder::ClosesIt,
            rule: KdeRule::new(
                "kde.collection.outward-arrow-closes-an-open-folder",
                "The arrow that leads out of an open folder closes it, however far the list is scrolled sideways; we scroll it there ourselves, to show the name.",
                "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistcontroller.cpp#L274; https://doc.qt.io/qt-6/qtreeview.html \
                 (Key Bindings); QTBUG-118515; docs/decisions/0062-kdes-name-column-in-a-deep-tree.md section 5; \
                 docs/decisions/0072-left-on-an-open-folder-on-kde.md",
            ),
        },
        opens_a_lone_folder: (true, KdeRule::new(
            "kde.collection.opens-a-lone-folder",
            "If all there is at the top is one folder, it is open from the start.",
            "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp#L46 (`expandIfSingleFolder`)",
        )),
        // Ark has a message for it: "The archive is empty or Ark could not open its content." We know which.
        empty: KdeEmptyViewRule {
            is_empty: "is empty",
            noun: "Document",
            folder: KdeRule::new(
                "kde.collection.a-tree-is-in-no-folder",
                "Of a folder with nothing in it a tree says nothing, for it shows all of them and is in none.",
                "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3",
            ),
            not_all_was_read: KdeRule::new(
                "kde.collection.leaves-an-unread-rest-to-its-notice",
                "A list with nothing in it because its document was not read to its end says nothing itself, for the message over it says that.",
                "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3; Deferred 3 there is about a listing that somebody stopped, for which none speaks",
            ),
            rule: KdeRule::new(
                "kde.collection.empty-view-says-so",
                "A view with nothing in it says in its middle that the document is empty, as Dolphin's says of a folder.",
                DOLPHIN_EMPTY_VIEW,
            ),
        },
        // Dolphin draws the first emblem of a file at the lower right, 8 pixels large on an icon of less than 32. Breeze has emblems made for
        // that size, with a shape that is told apart without its colour.
        row_in_doubt: KdeNodeRule { rule: ROW_IN_DOUBT, node: KdeRowInDoubtPlan {
            emblem: named("emblem-warning"),
            description: tells("This item is described in two different ways."),
            because: ROW_IN_DOUBT.because(),
        } },
        spelled_name: KdeNodeRule { rule: SPELLED_NAME, node: KdeSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: SPELLED_NAME.because(),
        } },
        location: KdeRule::new(
            "kde.part.location-only-by-folder",
            "Where in the folders one is shows only if the list shows one folder at a time.",
            "docs/decisions/0002-abstraction-vocabulary.md D5.3",
        ),
        filter: KdeFilterRule {
            // "'Search', 'Enter file name', etc. Don't end with an ellipsis character".
            placeholder: "Search",
            // Dolphin's "Hide Filter Bar" (filterbar.cpp, v26.12.0). Ark's button has no word at all, and so says nothing to a screen reader.
            close: "Hide Search Bar",
            // Dolphin's filter bar has the view move on by a row as well, and so passes over the first thing found; its search bar does not.
            leads_to_the_view: Cow::Borrowed(&[KdeKeySequence(Cow::Borrowed("Down"))]),
            keys: KdeRule::new(
                "kde.filter.down-leads-to-the-list",
                "Down leads from the search line to the list below it, as Return does.",
                "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/search/bar.cpp#L295 (`keyReleaseEvent`)",
            ),
            ignoring_case: true,
            case: KdeRule::new(
                "kde.filter.ignores-case",
                "What is typed is found whether or not it has the same capitals.",
                "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L332; Dolphin has a button for it, which is off: \
                 https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/private/kfileitemmodelfilter.cpp#L17",
            ),
            // Ark's `expandAll` asks nobody how many. For this many rows it holds the window up for about 80 ms, and a million for a second
            // and a half with every letter (`docs/research/kde-collections-at-scale.md`). Nobody reads that many rows. That is of a list that
            // stands still: while rows still arrived, a debug build held the window up for 264 ms at 49,401 of them (0047 amendment 9).
            opens_folders_up_to: Some(50_000),
            folders: KdeRule::new(
                "kde.filter.opens-folders",
                "While something is searched for in a tree, the folders in which it is found are open.",
                "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1718 (`searchEdited`)",
            ),
            partly_shown: KdePartlyShownRule {
                stands_for: KdeFolderOnTheWay::IsTheWholeFolder,
                text: PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("{files} of {total} files") }, shows_final_full_stop: false },
                text_of_one: PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("{files} of {total} file") }, shows_final_full_stop: false },
                in_a_cell: KdeFilesNotShownRule {
                    in_the_column_of: CellValueType::ByteCount,
                    text: PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("{more_files}") }, shows_final_full_stop: false },
                    // Merkuro has the same for the events of a day that it has no room for, "+%1", and gives a screen reader the long form. That was on
                    // its main branch on 2027-01-01 and in no release; it is to be cited here once it is.
                    rule: KdeRule::new(
                        "kde.filter.folder-on-the-way-brings-more",
                        "The cell has only the number of files that come along unseen, because it has to fit where a size fits, in every language.",
                        "docs/decisions/0074-the-count-that-is-cut.md section 2; \
                         https://invent.kde.org/plasma/plasma-workspace/-/blob/v6.8.4/klipper/declarative/qml/UrlItemDelegate.qml (Klipper's \"+%1\", for the \
                         files in the clipboard of which it shows no preview)",
                    ),
                },
                rule: KdeRule::new(
                    "kde.filter.folder-on-the-way-is-whole",
                    "A folder that a search shows because something in it was found stands for the whole folder, and its row says how many of its files are shown.",
                    "docs/decisions/0019-owner-directions-2026-12-25.md D22 (\"Whole folder like Ark\"); docs/research/kde-idiom-rules.md, \"What Ark extracts of a \
                     folder that a search shows\" (Ark 26.12.0, run); https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemlistwidget.cpp#L74 \
                     (Dolphin's \"Size\" counts what is in a folder); docs/decisions/0061-what-a-search-shows-and-what-its-rows-stand-for.md section 7 (the words, which Ark has not)",
                ),
            },
            nothing_found: KdeNodeRule { rule: NOTHING_FOUND, node: KdeViewPlaceholderPlan {
                text: PlanLabel::platform("No items matching the search"),
                because: NOTHING_FOUND.because(),
            } },
            nothing_found_in_what_was_read: KdeNodeRule { rule: NOTHING_FOUND_IN_PART, node: PlanTold::Told(KdeViewPlaceholderPlan {
                text: PlanLabel::platform("No items matching the search"),
                because: NOTHING_FOUND_IN_PART.because(),
            }) },
            rule: KdeRule::new(
                "kde.part.filter",
                "A list is narrowed in a line above it.",
                HIG_PLACEHOLDERS,
            ),
        },
        detail_in_browser: KdePanelRule {
            title: "Information",
            // The apps differ, and the nearer one decides. Dolphin hides its own at first, where there is something to preview of nearly
            // every file, and the file system to look at.
            shown_at_first: true,
            at_first: KdeRule::new(
                "kde.detail.shown-at-first",
                "The panel with the facts is there from the start, as in Ark; in Dolphin it is not.",
                "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/mainwindow.cpp#L228, against \
                 https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp#L2538",
            ),
            // Ark takes what its panel asks for (`app/mainwindow.cpp` 217), which has no archive then. The number is our own: 230 pixels in
            // KDE's own font at its own size, which leaves 616 of the window's 846 to the list. A short date with its time has one line beside the
            // widest label then, and a long one, "12/31/26 12:00 PM", has two (0075 amendment 5).
            characters_at_first: 29,
            // Ark's (`InfoPanel::getPixmap`).
            icon_size: 48,
            // Dolphin's words and icon (`InformationPanelContent::showItems`). Ark's are "%1 files selected", and folders may be among them.
            several_selected: "{count} items selected",
            icon_of_several: "dialog-information",
            // Dolphin's. Ark has one line for each (`infopanel.ui`), and cuts a date and a type as well, which have places for a line to end. A name often has
            // none, and is cut as Ark's is: all of it is in the list beside the panel. Of a form that is there to say more than the name does, nothing is.
            values: KdeFactValueLines::AsManyAsItTakes,
            name: KdeFactValueLines::OneLineCutInItsMiddle,
            lines: KdeRule::new(
                "kde.detail.values-in-lines-and-a-name-in-one",
                "In the panel a name has one line and is cut in its middle, and every other value has as many lines as it takes.",
                "https://invent.kde.org/libraries/baloo-widgets/-/blob/v26.12.0/src/widgetfactory.cpp#L199 (`createValueWidget`, `setWordWrap`), which Dolphin's \
                 panel is made of; for the name https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/infopanel.ui#L37 (`KSqueezedTextLabel`)",
            ),
            other_form_of_the_name: KdeOtherFormRule {
                // Our own number. At the first width a name of 255 Latin letters, the longest that a disk can hold, with one number in it has ten or eleven.
                // And the worst name that an archive can carry took 0.7 to 1.7 seconds to lay out in the app, where half a second was the most that 0075 would have
                // the window stand still. So that one is without its middle.
                value: KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight: 12, without_its_middle_if_longer_than_a_tool_tip: true },
                place: KdeFactValuePlace::BelowItsLabel,
                rule: KdeRule::new(
                    "kde.detail.another-form-of-a-name-is-whole",
                    "Another form of a name is there to show what the name does not, so it stands below its label in as many lines as it takes, and nothing is taken from one that a disk can hold.",
                    "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/panels/information/informationpanelcontent.cpp#L75 (a name in a `QTextEdit`, over the \
                     whole width); https://develop.kde.org/hig/displaying_content/ (nothing important in a tool tip); docs/decisions/0075-a-spelled-name-that-is-cut.md",
                ),
            },
            rule: KdeRule::new(
                "kde.part.detail-in-browser",
                "Facts about the selection are in a panel at the side, called \"Information\".",
                DOLPHIN_WINDOW,
            ),
        },
        detail_in_fact_sheet: KdeFactFormRule {
            values: KdeFactValueLines::AsManyAsItTakes,
            rule: KdeRule::new(
                "kde.part.detail-in-fact-sheet",
                "Facts in a dialog of their own are rows of a name and a value.",
                "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/propertiesdialog.ui",
            ),
        },
        placeholder: KdePlaceholderRule {
            page: KdeRule::new(
                "kde.part.placeholder",
                "In place of a list that is not there stands a page with an icon, a heading and an explanation.",
                HIG_WELCOMING,
            ),
            // "… and ideally a … button the user can click on to proceed or add
            // content to the view."
            way_out: KdeRule::new(
                "kde.placeholder.way-out",
                "Such a page has a button for what to do next.",
                HIG_WELCOMING,
            ),
        },
        // Ark, `Part::slotLoadingFinished`: `displayMsgWidget(KMessageWidget::Error, …)` over a
        // view it has emptied. Ark offers nothing to do about it. That the message has a
        // button is Dolphin's, `DolphinViewContainer::showMessage`: "Open with Ark" where it
        // cannot go into an archive, "Create Folder" where there is none (0020 item 1).
        unreadable: KdeRule::new(
            "kde.part.unreadable",
            "Why a document could not be read is in a message at the top of the view, with a button for what to do next.",
            ARK_PART,
        ),
        // Three things called "Open" would be in sight: the toolbar's, and two in the message.
        // Windows gives its second one up for the same reason (0024 item 3).
        way_past: KdeRule::new(
            "kde.part.way-past",
            "Where there is a way past a refusal, it is the one button of the message, and what opens another document is left to the toolbar.",
            "docs/decisions/0024-contradictory-archives.md amendment 26",
        ),
        in_doubt: KdeNoticeRule {
            message_type: KdeMessageType::Warning,
            // It is there for as long as it is true.
            closable: false,
            rule: KdeRule::new(
                "kde.part.in-doubt",
                "That other apps may show other contents is a warning at the top of the view, and cannot be dismissed.",
                "https://api.kde.org/kmessagewidget.html",
            ),
        },
        notice: KdeNoticeRule {
            message_type: KdeMessageType::Information,
            // It is there for as long as it is true.
            closable: false,
            rule: KdeRule::new(
                "kde.part.notice",
                "A lasting condition is a message at the top of the view, and cannot be dismissed.",
                HIG_STATUS,
            ),
        },

        gathering: Cow::Borrowed(GATHERING),
        one_dialog: KdeRule::new(
            "kde.gather.one-dialog",
            "Everything an action has to ask is asked in one dialog.",
            "https://develop.kde.org/hig/getting_input/#interrupting-the-user-to-ask-for-input",
        ),
        open_lists_documents: KdeRule::new(
            "kde.gather.open-lists-documents",
            "The dialog of \"Open\" lists the documents the app opens, and any other lists every file.",
            ARK_WINDOW,
        ),
        // `okButton()->setText(i18n("Extract"))`, whatever is extracted: that is the operation's
        // verb, and the title is the action's (0042 section 5).
        destination_named_after_action: KdeRule::new(
            "kde.gather.destination-named-after-action",
            "A dialog that asks where something should go says on its button what will be done there, and not \"Open\".",
            "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/extractiondialog.cpp",
        ),
        consequences: Cow::Borrowed(CONSEQUENCES),
        choices: Cow::Borrowed(CHOICES),
        question: KdeRule::new(
            "kde.question.message-box",
            "A question is KDE's message box, with KDE's own Cancel.",
            MESSAGE_BOX,
        ),

        jobs: KdeJobRule {
            with_window: Cow::Borrowed(&[KdeJobSurface::KioJobTracker, KdeJobSurface::WindowJobTracker]),
            // KDE's own window stands in for Plasma where there is none, so this is never nowhere
            // (0027 item 3, which ran it).
            without_window: Cow::Borrowed(&[KdeJobSurface::KioJobTracker]),
            about: "Source",
            destination: "Destination",
            reports_progress_immediately: false,
            rule: KdeRule::new(
                "kde.job.both-trackers",
                "A running job shows among Plasma's notifications, and at the bottom of its window if there is one.",
                ARK_PART,
            ),
        },
        job_questions: KdeJobQuestionRules {
            name_taken: KdeNameTakenRule {
                title: "File Already Exists",
                refused_title: "Name Cannot Be Used",
                // Beside a button that skips, one that says Cancel and skips as well would be a
                // trap: whoever wants to stop would be asked about the next file.
                cancel: KdeJobQuestionCancel::StopJob,
                rule: KdeRule::new(
                    "kde.job.name-taken",
                    "If a file has the name already, KDE's own dialog compares the two and offers to rename, skip, overwrite or stop, for this one or for all.",
                    KIO_RENAMES,
                ),
            },
            name_taken_by_a_folder: (
                "Already Exists as Folder",
                KdeRule::new(
                    "kde.job.name-taken-by-a-folder",
                    "If a folder has the name of a file, KDE's own dialog says so and offers to rename, skip or stop, and not to overwrite it.",
                    "https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/copyjob.cpp: \"We can't overwrite a dir with a file\", with that title; and \
                     docs/decisions/0008-job-engine.md amendment 60: the folder stays, whatever is answered",
                ),
            ),
            password: KdeJobPasswordRule {
                for_entry: "“{item}” in “{worked_on}” is password protected. Please enter the password.",
                for_the_whole: "“{worked_on}” is password protected. Please enter the password.",
                after_a_wrong_one: "Incorrect password, please try again.",
                // The dialog has no other way to say "I do not know it", and what is not locked
                // can still be had (0008 §3).
                cancel: KdeJobQuestionCancel::Dismiss,
                rule: KdeRule::new(
                    "kde.job.password",
                    "A job asks for a password with KDE's password dialog, which says so itself if the last one was wrong.",
                    ARK_QUERIES,
                ),
            },
            entry_failed: KdeEntryFailedRule {
                cancel: KdeJobQuestionCancel::StopJob,
                rule: KdeRule::new(
                    "kde.job.entry-failed",
                    "If one file of many fails, KDE's own dialog offers to retry it, skip it, skip all such, or stop.",
                    "https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/skipdialog.cpp",
                ),
            },
            // Ark refuses and offers no way past. KDE's message boxes are where a disk's numbers are only
            // told, and `Dangerous` puts Return on "Cancel".
            go_ahead: KdeGoAheadRule {
                about: "{activity} “{worked_on}”",
                many_folders: KdeGoAheadTexts {
                    title: "Make {folders} Folders?",
                    text: "{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.",
                    of_one: Some("One item from “{worked_on}” makes {folders} folders that it does not list. Removing so many can take a long time."),
                },
                so_far: KdeGoAheadTexts {
                    title: "Make More Than {folders} Folders?",
                    text: "The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time.",
                    of_one: Some("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list. Removing so many can take a long time."),
                },
                lacks_bytes: KdeGoAheadTexts {
                    title: "Not Enough Space",
                    text: "This takes {needed}, and “{destination}” has {free} free.",
                    of_one: None,
                },
                lacks_files: KdeGoAheadTexts {
                    title: "Too Many Files for the Disk",
                    text: "This makes {needed} files and folders, and “{destination}” has room for {free} more.",
                    of_one: Some("This makes one file or folder, and “{destination}” has room for {free} more."),
                },
                proceed: "{go_on}",
                // What `KStandardGuiItem::cont` has, and true of every operation (0051 section 5).
                icon: "arrow-right",
                cancel: KdeJobQuestionCancel::StopJob,
                rule: KdeRule::new(
                    "kde.job.asks-before-too-much",
                    "Before a job makes folders in bulk that its document does not list, or more than the disk has room for, a warning says the numbers; Return and Escape both press \"Cancel\".",
                    "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4, and docs/decisions/0051-whose-words-a-job-speaks.md section 2 for the words, against Ark, which refuses \
                     (https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/jobs.cpp): a disk that compresses can hold more than it says",
                ),
            },
            while_unanswered: "Waiting for an answer",
        },
        queued: KdeJobQueuedRule {
            at_once: "Waiting for other tasks",
            same_device: "Waiting for another task on the same disk",
            unfinished: "Waiting for tasks that are paused or need attention",
        },
        job_line: Cow::Borrowed(JOB_LINE),
        cleaning_up: "Cleaning up…",
        // By default a bar measures bytes, of which there are none yet, and stands at 0% beside words that count.
        making_folders: KdeNodeRule {
            node: KdeJobMakingFoldersWords {
                of_a_known_total: PlanLabel::platform("Making folders: {done} of {total}"),
                of_an_unknown_total: PlanLabel::platform("Making folders: {done}"),
                bar_measures: KdeJobUnit::Directories,
            },
            rule: KdeRule::new(
                "kde.job.bar-counts-folders-while-making-them",
                "While a job does nothing but make folders, its bar shows how many of them there are.",
                "https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.h#L718 (`setProgressUnit`), which is there for work that is not in bytes",
            ),
        },
        job_endings: KdeJobEndingsRule {
            node: KdeJobEndingsPlan {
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
                line: PlanLabel::platform("“{worked_on}”: {message}"),
                left_behind_title: KdeTitleOfWorkedOn { named: PlanLabel::platform("Unfinished Files from {worked_on}"), nameless: PlanLabel::platform("Unfinished Files") },
                message: KdeJobEndMessagePlan {
                    if_something_is_missing: KdeMessageType::Warning,
                    if_only_names_differ: KdeMessageType::Information,
                    if_as_chosen: KdeMessageType::Information,
                    // Nothing is wrong with what is there.
                    if_things_were_left: KdeMessageType::Information,
                    // Without an ellipsis: a report asks nothing (0033 amendment 50).
                    details: PlanLabel::platform("Details"),
                    details_icon: named("documentinfo"),
                    because: END_IN_THE_WINDOW.because(),
                },
                report: KdeJobReportPlan {
                    title: KdeTitleOfWorkedOn { named: PlanLabel::platform("Details for {worked_on}"), nameless: PlanLabel::platform("Details") },
                    text: tells("Not everything in “{worked_on}” is as you asked."),
                    now_called: tells("It is now “{name}”."),
                    not_named_one: tells("One more is not named here."),
                    not_named_many: tells("{count} more are not named here."),
                    because: JOB_REPORT.because(),
                },
                leftover: KdeLeftoverMessagePlan {
                    message_type: KdeMessageType::Information,
                    heading: PlanLabel::platform("Unfinished files were left behind"),
                    will_try_again: tells("The app will try again when it next starts."),
                    folder_not_there: tells("The disk may not be connected. The app will try again when it next starts."),
                    given_up: tells("If these folders come back, remove what is in them yourself."),
                    open_folder: PlanLabel::platform("Open Folder"),
                    open_folder_icon: named("folder-open"),
                    because: LEFTOVER.because(),
                },
                because: SAYS_HOW_IT_ENDED.because(),
            },
            rule: SAYS_HOW_IT_ENDED,
            message: END_IN_THE_WINDOW,
            report: JOB_REPORT,
            leftover: LEFTOVER,
        },
        not_done: KdeNodeRule {
            node: KdeNotDonePlan {
                title: KdeTitleOfWorkedOn { named: PlanLabel::platform("Could Not {act} {worked_on}"), nameless: PlanLabel::platform("Could Not {act}") },
                because: BOX_SAYS_WHAT_CAME_OF_IT.because(),
            },
            rule: BOX_SAYS_WHAT_CAME_OF_IT,
        },
        log: KdeRule::new(
            "kde.log.a-category-of-its-own",
            "What the app notes for whoever looks into a problem is in a logging category with its id, which is off until it is asked for.",
            "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/CMakeLists.txt#L188 (`org.kde.dolphin`); \
             https://doc.qt.io/qt-6/qloggingcategory.html#configuring-categories; docs/decisions/0033-finished-with-remarks.md section 2",
        ),
        // HIG_STATUS would have an inline message for what "should get the user's attention but not interrupt their current task",
        // and says nothing of message boxes. Without a window there is no page to put one in.
        refusals: KdeRefusalsRule {
            line: "“{name}”: {message}",
            several: "These were not done:",
            settings_not_saved: "These settings could not be saved:",
            mistake: "This app was asked for something that it cannot do. That is a mistake in the app and not in what you did. Its log says more.",
            setting_not_written: KdeNodeRule { rule: SETTING_NOT_WRITTEN, node: KdeSettingNotWrittenPlan {
                disk_full: PlanLabel::platform("there is no room left on the disk"),
                disk_read_only: PlanLabel::platform("the disk can only be read"),
                not_allowed: PlanLabel::platform("you are not allowed to write in “{folder}”"),
                no_folder: PlanLabel::platform("there is no folder “{folder}”"),
                folder: PlanLabel::platform("nothing can be written in “{folder}” ({error})"),
                file: PlanLabel::platform("“{file}” cannot be changed"),
                gone_again: PlanLabel::platform("it was gone again when it was read back"),
                not_in_time: PlanLabel::platform("KDE had not written it {seconds} s after the last window closed, and perhaps another program holds the file"),
                not_known: PlanLabel::platform("the app does not know this setting"),
                not_said: PlanLabel::platform("KDE did not say why"),
                because: SETTING_NOT_WRITTEN.because(),
            } },
            rule: KdeRule::new(
                "kde.refusal.message-box",
                "What was not done is said at once, over the window it was asked for in or by itself, in one message box with KDE's \"OK\"; many things are a list in it.",
                "docs/decisions/0030-refusals-nobody-waits-for.md item 4; as Ark says it of a batch, \
                 https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/batchextract.cpp, and with a list as `errorList` has it, \
                 https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h",
            ),
        },
        settings: KdeSettingsRule {
            taken: KdeSettingsTaken::OnApply,
            face: KdePageDialogFace::Auto,
            // There is no handbook for it to open (0019 D10). Dolphin's dialog has none either.
            has_help: false,
            // Dolphin's: https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/dolphinsettingsdialog.cpp#L39
            least_width: 540,
            radio_buttons_up_to: 3,
            // "System" and not "computer", as the guidelines want (accessibility, "Assumptions").
            locked: tells("The administrator of this system has set this."),
            // It is there only where what stores them did not start. A folder that cannot be written is told of when something is
            // written, and that by itself (0045 amendment 51).
            no_storage: tells("Settings cannot be changed, because what stores them could not be started. Quit the app and open it again."),
            no_storage_type: KdeMessageType::Warning,
            no_folder: "No folder chosen",
            rule: KdeRule::new(
                "kde.settings.config-dialog",
                "Settings are a form in KDE's own dialog for them, and hold once somebody presses \"Apply\" or \"OK\"; a single page has no list of pages beside it.",
                "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/mainwindow.cpp#L438 (`showSettings`); the form is as Dolphin's: \
                 https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/viewmodes/contentdisplaytab.cpp",
            ),
        },
        setting_controls: Cow::Borrowed(SETTING_CONTROLS),
        setting_roles: Cow::Borrowed(SETTING_ROLES),
        setting_default_as_declared: KdeRule::new(
            "kde.setting.default-as-declared",
            "A setting is what the app says it is until somebody sets it, if it stands for no habit of the platform's.",
            "docs/decisions/0048-defaults-and-the-platform.md section 3",
        ),
        quit_with_jobs: KdeQuitWithJobsRule {
            title: "Still at Work",
            text: "{app} is still at work: {jobs}. What is not finished is lost if it quits now.",
            proceed: "Stop and Quit",
            icon: "application-exit",
            rule: KdeRule::new(
                "kde.question.quit-with-jobs",
                "An action that ends the whole app asks first if a job is still running, which no standard action does.",
                "docs/decisions/0027-jobs-outliving-windows.md item 5",
            ),
        },
        quit_from_outside: KdeQuitFromOutsideRule {
            asks_before_closing_several: false,
            rule: KdeRule::new(
                "kde.quit.nobody-to-ask-over-dbus",
                "A script that quits the app is not asked whether to close several tabs, and a running job goes on.",
                "docs/decisions/0027-jobs-outliving-windows.md item 5",
            ),
        },
        automation: KdeRule::new(
            "kde.automation.dbus-names",
            "Scripts reach the app over D-Bus under its id, and an operation is a method named after it.",
            "docs/decisions/0004-kde-frontend.md D5.5",
        ),
    };
}

/// `DolphinView::emptyFolderText`, and the label that shows it.
const DOLPHIN_EMPTY_VIEW: &str = "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinview.cpp#L3043";
/// `KConfig` says no more than that it could not write, and so the realiser tries what it does and names what the system answers.
const SETTING_NOT_WRITTEN: KdeRule = KdeRule::new(
    "kde.refusal.why-a-setting-was-not-saved",
    "Why a setting could not be saved is said as a clause after what could not be saved, with the folder or the file that it is about.",
    "no source found; the words are our own. What KDE does to write a setting, and so what can fail: \
     https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/core/kconfiginibackendreader_p.h (`writeToDevice`, a `QSaveFile`)",
);
/// What a job's line says, of several things that are true of it: what counts most first, and last what is not told (0054 section 2).
const JOB_LINE: &[KdeJobLineRule] = &[
    KdeJobLineRule { circumstance: JobCircumstance::ToldToStop, answer: PlanJobLineAnswer::Silent, rule: KdeRule::new(
        "kde.job.has-no-line-once-told-to-stop",
        "A job that was told to stop is shown no more, and so says nothing, whatever else is true of it.",
        "docs/decisions/0027-jobs-outliving-windows.md amendment 29",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::CleaningUp, answer: PlanJobLineAnswer::Told, rule: KdeRule::new(
        "kde.job.says-first-that-it-cleans-up",
        "A job that has done everything and takes back what came to nothing says so before anything else.",
        "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2; docs/decisions/0036-how-much-a-small-archive-may-make.md section 5",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::AsksSomething, answer: PlanJobLineAnswer::Told, rule: KdeRule::new(
        "kde.job.says-that-it-waits-for-an-answer",
        "A job with an open question says that it waits for an answer before it says why it stands, for a person can do something about it.",
        "docs/decisions/0028-answers-to-a-jobs-question.md item 3; docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::Queued, answer: PlanJobLineAnswer::Told, rule: KdeRule::new(
        "kde.job.says-why-it-has-not-begun",
        "A job that has not begun says what it waits for.",
        "docs/decisions/0034-listings-and-paused-jobs.md item 6",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::StandsStill, answer: PlanJobLineAnswer::Silent, rule: KdeRule::new(
        "kde.job.has-no-line-for-a-pause-yet",
        "A job that stands still has no line of ours, for our row does not yet say KDE's word for it, \"Stalled\", which the tracker has in another place than our bar.",
        "https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kstatusbarjobtracker.cpp#L188 (`setMode` shows the word or the bar, and our row asks for `ProgressOnly`; a click on the bar changes \
         to the word); what the row should say is docs/decisions/motions/47-what-a-stalled-job-says.md, not ruled",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::MakesFolders, answer: PlanJobLineAnswer::Told, rule: KdeRule::new(
        "kde.job.counts-folders-while-making-them",
        "While a job does nothing but make folders it says how many there are.",
        "docs/decisions/0036-how-much-a-small-archive-may-make.md section 1",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::HasAmounts, answer: PlanJobLineAnswer::PassedOver, rule: KdeRule::new(
        "kde.job.leaves-amounts-to-the-tracker",
        "How much is done is told to KJob as numbers, and KDE's trackers word it.",
        "https://github.com/KDE/kcoreaddons/blob/v6.33.0/src/lib/jobs/kjob.h (`setProcessedAmount`)",
    ) },
    KdeJobLineRule { circumstance: JobCircumstance::Stalled, answer: PlanJobLineAnswer::PassedOver, rule: KdeRule::new(
        "kde.job.has-no-line-for-a-stall-yet",
        "That a job makes no progress is not said in its row yet, for KDE's word \"Stalled\" is behind the bar until somebody clicks on it, and only KDE's own window for a job shows it.",
        "https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kstatusbarjobtracker.cpp#L188, and for the window \
         https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L442; docs/decisions/motions/47-what-a-stalled-job-says.md is about it and not ruled",
    ) },
];
/// It has two sentences, one for its filter and one for its search. Ours is called a search, as Ark's.
const NOTHING_FOUND: KdeRule = KdeRule::new(
    "kde.filter.says-if-nothing-found",
    "A search that finds nothing says so in the middle of the empty view, and not that the document is empty.",
    DOLPHIN_EMPTY_VIEW,
);
/// The words are those of any other search. That there may be more is for the notice over the list.
const NOTHING_FOUND_IN_PART: KdeRule = KdeRule::new(
    "kde.filter.says-so-though-not-all-was-read",
    "A search that finds nothing in what was read of a document says so as any other does, so that nobody waits for rows that never come.",
    "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3",
);
const ROW_IN_DOUBT: KdeRule = KdeRule::new(
    "kde.collection.emblem-if-in-doubt",
    "An item about which the document says two things has an emblem at the lower right of its icon, which says so in words as well.",
    "docs/decisions/0024-contradictory-archives.md item 3; https://develop.kde.org/hig/icons/monochrome/emblem/, and drawn as Dolphin draws them: \
     https://invent.kde.org/frameworks/kguiaddons/-/blob/v6.33.0/src/util/kiconutils.cpp#L132",
);
const SPELLED_NAME: KdeRule = KdeRule::new(
    "kde.collection.spells-out-what-is-hidden",
    "The list shows a name as it is, and if something is hidden in it, the tool tip and a screen reader spell it out.",
    "docs/decisions/0071-a-name-that-cannot-be-seen.md sections 2 and 4; that what cannot be seen is to be shown on request and by number or sign: \
     https://www.unicode.org/reports/tr55/#Invisibles",
);
/// `slotExtractionDone` and `slotTestingDone`: an error box, and an information box. That
/// it says what was left out is 0013 C11's, not Ark's.
const SAYS_HOW_IT_ENDED: KdeRule = KdeRule::new(
    "kde.job.says-how-it-ended",
    "A job that failed says so in a message box, one that did not do all as asked says what, and one that did just goes.",
    ARK_PART,
);
/// "For messages that should get the user's attention but not interrupt their current task". Its colour is not all that
/// tells a warning: `KMessageWidget` has an icon for each type.
const END_IN_THE_WINDOW: KdeRule = KdeRule::new(
    "kde.job.end-is-a-message-in-the-window",
    "What a job did not do as asked, or had finished when it was cancelled, is a message at the top of its document's page, which stays until it is closed.",
    "https://develop.kde.org/hig/status_changes/#in-app-notifications; docs/decisions/0033-finished-with-remarks.md section 5; \
     docs/decisions/0070-what-a-cancelled-job-leaves.md section 4",
);
/// "Give every window a distinctive title briefly describing its visible content." The app's name KDE adds.
const BOX_SAYS_WHAT_CAME_OF_IT: KdeRule = KdeRule::new(
    "kde.job.box-says-what-came-of-it",
    "A box about a job says in its title what came of it and to which document, and never what the job was called while it ran.",
    "docs/decisions/0059-the-title-of-kdes-report.md section 1; https://develop.kde.org/hig/text_and_labels/#window-titles",
);
const JOB_REPORT: KdeRule = KdeRule::new(
    "kde.job.report-is-a-list-in-a-message-box",
    "Which things a job did not do as asked is a list in KDE's message box, grouped by what became of them, and says of each why.",
    "docs/decisions/0033-finished-with-remarks.md section 5; https://develop.kde.org/hig/text_and_labels/#window-titles (\"echo its label\")",
);
const LEFTOVER: KdeRule = KdeRule::new(
    "kde.job.leftovers-are-a-message",
    "Files that an earlier run could not remove are told of in a message at the top of the window, and never in a box.",
    "docs/decisions/0033-finished-with-remarks.md section 6; https://develop.kde.org/hig/status_changes/#in-app-notifications",
);

const fn place_of_setting_kind(kind: KdeSettingKind) -> usize {
    match kind {
        KdeSettingKind::Flag => 0,
        KdeSettingKind::FewChoices => 1,
        KdeSettingKind::ManyChoices => 2,
        KdeSettingKind::Number => 3,
        KdeSettingKind::Directory => 4,
        KdeSettingKind::Text => 5,
    }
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

const fn place_of_setting(role: StandardSettingRole) -> usize {
    match role {
        StandardSettingRole::FoldersBeforeFiles => 0,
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
    SETTING_ROLES, role at place_of_setting, 1 rows;
    SETTING_CONTROLS, kind at place_of_setting_kind, 6 rows;
    ICON_INTENTS, intent at place_of_intent, 8 rows;
    GROUPS, about at place_of_subject, 7 rows;
    COLUMN_WIDTHS, value at place_of_value, 7 rows;
    CHOICES, role at place_of_choice, 5 rows;
    GATHERING, asked at place_of_asked, 10 rows;
    PROMINENCES, prominence at place_of_prominence, 3 rows;
    CONSEQUENCES, reversal at place_of_reversal, 2 rows;
}

// `COLUMNS` has rows for a single kind of value too, which stand before the one for any other of the same standing: that one would be taken for it.
const _: () = {
    let general = [ColumnStanding::Identifying, ColumnStanding::ShownByDefault, ColumnStanding::AvailableOnRequest];
    let (mut index, mut place) = (0, 0);
    while index < COLUMNS.len() {
        assert!(place < general.len() && place_of_standing(COLUMNS[index].standing) == place, "a row of COLUMNS is out of place");
        if COLUMNS[index].value.is_none() {
            place += 1;
        }
        index += 1;
    }
    assert!(place == general.len(), "a row is missing from COLUMNS");
};

/// Words, icons and keys are KDE's and are not repeated here; a verb is, for the
/// title of a dialog, where `KStandardAction` has no say.
const ROLES: &[KdeRoleRule] = &[
    standard(StandardActionRole::New, KdeStandardAction::New, "New", "kde.action.role-new"),
    standard(StandardActionRole::Open, KdeStandardAction::Open, "Open", "kde.action.role-open"),
    KdeRoleRule {
        effect: Some(KdeActionEffect::OfferRecentDocuments),
        ..standard(StandardActionRole::OpenRecent, KdeStandardAction::OpenRecent, "Open Recent", "kde.action.role-open-recent")
    },
    // What `kde.catalog.close-tab-else-window` does for an app that declares none.
    KdeRoleRule {
        effect: Some(KdeActionEffect::CloseTabElseWindow),
        ..standard(StandardActionRole::Close, KdeStandardAction::Close, "Close", "kde.action.role-close")
    },
    // The apps differ: Gwenview's Quit is `closeAllWindows` (app/mainwindow.cpp 389). The
    // owner chose, "for now". The question before several tabs go is not this rule's: it is
    // asked however the window is closed (0021 item 5, note 3).
    KdeRoleRule {
        role: StandardActionRole::Quit,
        is: KdeRoleAction::KStandardAction(KdeStandardAction::Quit),
        verb: "Quit",
        effect: Some(KdeActionEffect::CloseWindow),
        // KDE's tool tip is "Quit application", and it has nothing to say to "What's
        // This?". Dolphin says "This closes this window." to the second and keeps the first.
        description: Some("Close this window"),
        rule: KdeRule::new(
            "kde.action.quit-closes-the-window",
            "Quit is KDE's own action and closes the window it was invoked in, with all that is open there, as the window's close button does; \
             other windows stay.",
            "docs/decisions/0019-owner-directions-2026-12-25.md D15; it is `close()` of the window in Dolphin and in Okular: \
             https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp#L861 and \
             https://invent.kde.org/graphics/okular/-/blob/v26.12.0/shell/shell.cpp#L575",
        ),
    },
    standard(StandardActionRole::Preferences, KdeStandardAction::Preferences, "Configure", "kde.action.role-preferences"),
    KdeRoleRule {
        role: StandardActionRole::About,
        is: KdeRoleAction::HelpMenu("help_about_app"),
        verb: "About",
        effect: None,
        description: None,
        rule: KdeRule::new(
            "kde.action.role-about",
            "About is made by KDE's Help menu, which words it and shows the dialog.",
            HELP_MENU,
        ),
    },
    KdeRoleRule {
        role: StandardActionRole::Help,
        is: KdeRoleAction::HelpMenu("help_contents"),
        verb: "Help",
        effect: None,
        description: None,
        rule: KdeRule::new(
            "kde.action.role-help",
            "Help is the handbook item that KDE's Help menu makes.",
            HELP_MENU,
        ),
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
        effect: None,
        description: None,
        rule: KdeRule::new(
            "kde.action.role-properties",
            "Facts about a thing are called \"Properties\" and have Alt+Return.",
            ARK_PART,
        ),
    },
];

const IS_KDES_OWN: &str = "It is one of KDE's own standard actions, which KDE names, draws, translates and gives its keys.";

const fn standard(role: StandardActionRole, is: KdeStandardAction, verb: &'static str, id: &'static str) -> KdeRoleRule {
    KdeRoleRule { role, is: KdeRoleAction::KStandardAction(is), verb, effect: None, description: None, rule: KdeRule::new(id, IS_KDES_OWN, STANDARD_ACTIONS) }
}

const SETTING_CONTROLS: &[KdeSettingControlRule] = &[
    KdeSettingControlRule { kind: KdeSettingKind::Flag, by: KdeSettingMeans::CheckBox, rule: KdeRule::new(
        "kde.settings.check-box-until-applied",
        "A yes or no that holds only once \"Apply\" is pressed is a check box, and never a switch.",
        "https://develop.kde.org/hig/getting_input/#choosing-between-2-obvious-states-or-settings",
    ) },
    KdeSettingControlRule { kind: KdeSettingKind::FewChoices, by: KdeSettingMeans::RadioButtons, rule: CHOICES_IN_SIGHT },
    KdeSettingControlRule { kind: KdeSettingKind::ManyChoices, by: KdeSettingMeans::ComboBox, rule: CHOICES_IN_SIGHT },
    KdeSettingControlRule { kind: KdeSettingKind::Number, by: KdeSettingMeans::SpinBox, rule: KdeRule::new(
        "kde.settings.number-is-exact",
        "A number is set in a spin box, where it can be typed.",
        "https://develop.kde.org/hig/getting_input/#gross-and-fine-input",
    ) },
    KdeSettingControlRule { kind: KdeSettingKind::Directory, by: KdeSettingMeans::FolderRequester, rule: KdeRule::new(
        "kde.settings.folder-is-requested",
        "A folder is a line to type in with a button beside it that opens KDE's dialog.",
        "https://api.kde.org/kurlrequester.html; Dolphin puts the same together by hand for its home location: \
         https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/interface/folderstabssettingspage.cpp",
    ) },
    KdeSettingControlRule { kind: KdeSettingKind::Text, by: KdeSettingMeans::LineEdit, rule: KdeRule::new(
        "kde.settings.text-is-typed",
        "Text is typed in a line.",
        "https://develop.kde.org/hig/getting_input/#getting-text-input",
    ) },
];

/// "For 3 or fewer options with short text where vertical space is plentiful, use RadioButtons. For up to 10 items, or where
/// vertical space is limited, use a ComboBox." Beyond that it wants a list view, which is no row of a form; no setting has so many.
const CHOICES_IN_SIGHT: KdeRule = KdeRule::new(
    "kde.settings.few-choices-in-sight",
    "One of three or fewer is chosen with radio buttons, so that all are in sight, and one of more in a combo box.",
    "https://develop.kde.org/hig/getting_input/#choosing-between-non-obvious-states-or-settings; as Dolphin asks for its order of names: \
     https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/viewmodes/contentdisplaytab.cpp#L39",
);

const SETTING_ROLES: &[KdeSettingRoleRule] = &[KdeSettingRoleRule {
    role: StandardSettingRole::FoldersBeforeFiles,
    default: Some(ParamConstant::Flag(true)),
    // A person can turn it off in Dolphin ("Folders First", in View > Sort By), and nowhere in Ark.
    rule: KdeRule::new(
        "kde.setting.folders-before-files",
        "Folders stand before files until somebody wants it otherwise, as in Dolphin and in Ark.",
        "docs/decisions/0019-owner-directions-2026-12-25.md D17; \
         https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/settings/dolphin_directoryviewpropertysettings.kcfg#L67 (`SortFoldersFirst`, \
         which is on); Ark asks nobody: https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivesortfiltermodel.cpp#L70",
    ),
}];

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
        "Each intent an app can declare has one icon of the Breeze theme.",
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
    // The first two of each are KDE's, and Dolphin adds the third (dolphinmainwindow.cpp 2289).
    ("Ctrl+PgDown", "TabNext"),
    ("Ctrl+]", "TabNext"),
    ("Ctrl+Tab", "TabNext"),
    ("Ctrl+PgUp", "TabPrev"),
    ("Ctrl+[", "TabPrev"),
    ("Ctrl+Shift+Tab", "TabPrev"),
    ("F10", "OpenMainMenu"),
    ("Shift+F10", "OpenContextMenu"),
    // Not in that table: `KXmlGuiWindow`'s constructor.
    ("Ctrl+Alt+I", "open_kcommand_bar"),
];

/// `KXmlGuiWindow` makes those that are neither `KStandardAction`s nor ours whether or not we want them
/// (0018, "What was checked"). `help_donate` is no row: it is made only for apps
/// whose bugs go to KDE, and a definition has an issue tracker of its own.
const CATALOG: &[KdeCatalogRule] = &[
    // Dolphin's is `file_new`, "New Window"; here a document may be what is new.
    KdeCatalogRule {
        name: "new_window",
        made_by: ours("New Window", Some("window-new"), None, &[KdeKeySequence(Cow::Borrowed("Ctrl+N"))]),
        effect: KdeActionEffect::NewWindow,
        in_menu: Some(KdeCatalogPlace { menu: "file", at: Some(KdeMergePoint::New), begins_a_group: false }),
        yields_keys_to: Some(KdeStandardAction::New),
        supplied: KdeCatalogOccasion::Always,
        rule: KdeRule::new(
            "kde.catalog.new-window",
            "File begins with New Window, which has Ctrl+N where the app makes nothing new itself.",
            DOLPHIN_WINDOW,
        ),
    },
    // Dolphin's name, icon, key and menu. Its words are only "Information", under "Show Panels"; Ark, which has one panel and so no such menu,
    // says "Show Information Panel" (part/part.cpp 355). A function key alone is what the guidelines would not have, but this one
    // means just this in the app that has made it known.
    KdeCatalogRule {
        name: "show_information_panel",
        made_by: ours("Show Information Panel", Some("documentinfo"), None, &[KdeKeySequence(Cow::Borrowed("F11"))]),
        effect: KdeActionEffect::ToggleInfoPanel,
        in_menu: Some(KdeCatalogPlace { menu: "view", at: None, begins_a_group: true }),
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::WithAnInfoPanel,
        rule: KdeRule::new(
            "kde.catalog.show-information-panel",
            "The panel with the facts can be shown and hidden from the View menu and with F11, as in Dolphin.",
            "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp#L2403",
        ),
    },
    KdeCatalogRule {
        name: "detach_tab",
        made_by: ours("Detach Tab", Some("tab-detach"), None, &[]),
        effect: KdeActionEffect::DetachTab,
        in_menu: Some(KdeCatalogPlace { menu: "view", at: None, begins_a_group: true }),
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::WithTabs,
        rule: KdeRule::new(
            "kde.catalog.detach-tab",
            "A tab can be made a window, from the View menu and from the tab's own.",
            "https://invent.kde.org/utilities/konsole/-/blob/v26.12.0/desktop/konsoleui.rc#L33",
        ),
    },
    KdeCatalogRule {
        name: "merge_all_windows",
        made_by: ours("Merge All Windows", None, None, &[]),
        effect: KdeActionEffect::MergeAllWindows,
        in_menu: IN_VIEW,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::WithTabs,
        rule: KdeRule::new(
            "kde.catalog.merge-all-windows",
            "All windows can be made tabs of one.",
            "docs/decisions/0021-windows-tabs-documents.md section 5: no app of KDE's was found to have it, and it is macOS' word for the way \
             back that the owner asked for (0019 D7, D1.2)",
        ),
    },
    KdeCatalogRule {
        name: "activate_next_tab",
        made_by: ours("Go to Next Tab", None, Some(KdeStandardShortcut::TabNext), &[KdeKeySequence(Cow::Borrowed("Ctrl+Tab"))]),
        effect: KdeActionEffect::ShowNextTab,
        in_menu: IN_VIEW,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::WithTabs,
        rule: CHANGES_TABS,
    },
    KdeCatalogRule {
        name: "activate_prev_tab",
        made_by: ours("Go to Previous Tab", None, Some(KdeStandardShortcut::TabPrev), &[KdeKeySequence(Cow::Borrowed("Ctrl+Shift+Tab"))]),
        effect: KdeActionEffect::ShowPreviousTab,
        in_menu: IN_VIEW,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::WithTabs,
        rule: CHANGES_TABS,
    },
    KdeCatalogRule {
        name: "options_show_menubar",
        made_by: KdeCatalogActionMaker::KStandardAction(KdeStandardAction::ShowMenubar),
        effect: KdeActionEffect::FrameworkHandles,
        in_menu: None,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::Always,
        rule: KdeRule::new(
            "kde.catalog.show-menubar",
            "The menu bar can be shown and hidden, with Ctrl+M.",
            ARK_WINDOW,
        ),
    },
    KdeCatalogRule {
        name: "hamburger_menu",
        made_by: KdeCatalogActionMaker::KStandardAction(KdeStandardAction::HamburgerMenu),
        effect: KdeActionEffect::FrameworkHandles,
        in_menu: None,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::Always,
        // "Use KHamburgerMenu to give a medium-to-large app both a menu bar and a
        // hamburger menu."
        rule: KdeRule::new(
            "kde.catalog.hamburger-menu",
            "The toolbar has a button that stands in for the menu bar while that is hidden.",
            HIG_MENUS,
        ),
    },
    // `ui_standards.rc` puts it above Quit; `kstandardshortcut.cpp` gives it Ctrl+W.
    // What it closes is not alike everywhere. Dolphin's (dolphinmainwindow.cpp 1865,
    // dolphintabwidget.cpp 397-406) closes the tab, and with the last one the window.
    // Okular's (shell/shell.cpp 498, 921) closes the tab, and with the last one only
    // the document. Gwenview and Ark have none, only Quit. Dolphin's is the rule.
    KdeCatalogRule {
        name: "file_close",
        made_by: KdeCatalogActionMaker::KStandardAction(KdeStandardAction::Close),
        effect: KdeActionEffect::CloseTabElseWindow,
        in_menu: None,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::Always,
        rule: KdeRule::new(
            "kde.catalog.close-tab-else-window",
            "Every window has KDE's Close, which closes the current tab, and the window where there are no tabs.",
            "docs/decisions/0019-owner-directions-2026-12-25.md D2; closes the tab, and with the last tab the window, as Dolphin does: \
             https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp#L397",
        ),
    },
    KdeCatalogRule {
        name: "options_configure_keybinding",
        made_by: KdeCatalogActionMaker::SetupGuiKeys,
        effect: KdeActionEffect::FrameworkHandles,
        in_menu: None,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::Always,
        rule: SETUP_GUI_MAKES,
    },
    KdeCatalogRule {
        name: "options_configure_toolbars",
        made_by: KdeCatalogActionMaker::SetupGuiToolBar,
        effect: KdeActionEffect::FrameworkHandles,
        in_menu: None,
        yields_keys_to: None,
        supplied: KdeCatalogOccasion::Always,
        rule: SETUP_GUI_MAKES,
    },
    KdeCatalogRule {
        name: "open_kcommand_bar",
        made_by: KdeCatalogActionMaker::MainWindow,
        effect: KdeActionEffect::FrameworkHandles,
        in_menu: None,
        yields_keys_to: None,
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

/// Konsole has Detach there.
const IN_VIEW: Option<KdeCatalogPlace> = Some(KdeCatalogPlace { menu: "view", at: None, begins_a_group: false });

const fn ours(
    words: &'static str,
    icon: Option<&'static str>,
    keys_of: Option<KdeStandardShortcut>,
    default_shortcuts: &'static [KdeKeySequence],
) -> KdeCatalogActionMaker {
    let icon = match icon {
        Some(icon) => Some(KdeIconName(Cow::Borrowed(icon))),
        None => None,
    };
    KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label: PlanLabel::platform(words), icon, keys_of, default_shortcuts: Cow::Borrowed(default_shortcuts) })
}

/// Dolphin has the two in no menu. "The menubar shows all possible actions in the app", say the
/// guidelines, and only what is in one is on D-Bus.
const CHANGES_TABS: KdeRule = KdeRule::new(
    "kde.catalog.next-and-previous-tab",
    "The next and the previous tab have the keys they have in every KDE app, and Ctrl+Tab as in Dolphin, and are in the View menu.",
    DOLPHIN_WINDOW,
);

const HOUSING: &[KdeHousingRule] = &[
    KdeHousingRule {
        sharing: DocumentWindowSharing::MayShare,
        tabs: Some(TABS),
        // The owner's (0019 D7): "tabs and windows can easily be made into each other".
        rule: KdeRule::new(
            "kde.window.shared-by-tabs",
            "Documents that may share a window are tabs of one, and a tab and a window can be made into each other.",
            "docs/decisions/0019-owner-directions-2026-12-25.md D7; in detail Dolphin \
             (https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp), and Konsole for making one into the \
             other (https://invent.kde.org/utilities/konsole/-/blob/v26.12.0/src/ViewManager.cpp#L559)",
        ),
    },
    KdeHousingRule {
        sharing: DocumentWindowSharing::KeepApart,
        tabs: None,
        rule: KdeRule::new(
            "kde.window.one-document",
            "Documents that are to be kept apart have a window each.",
            "docs/decisions/0021-windows-tabs-documents.md section 2",
        ),
    },
];

/// What is ruled for tabs (0021 items 2 and 5).
const TABS: KdeTabsRule = KdeTabsRule {
    placement: DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow },
    detach: "detach_tab",
    merge_all: "merge_all_windows",
    tab_menu: Cow::Borrowed(&[
        KdeTabMenuItem { does: KdeTabCommand::Detach, label: PlanLabel::platform("Detach Tab").with_access_key('d'), icon: Some(KdeIconName(Cow::Borrowed("tab-detach"))) },
        KdeTabMenuItem { does: KdeTabCommand::Close, label: PlanLabel::platform("Close Tab").with_access_key('c'), icon: Some(KdeIconName(Cow::Borrowed("tab-close"))) },
    ]),
    // Dolphin cuts a name to 40 characters whatever room there is (`tabName`), and has the bar cut what then does not fit. A letter of the
    // name of whatever is open would be another key each time, and the menus have the same ones while the menu bar is hidden.
    names: KdeTabNamesRule {
        longest: 40,
        elides: KdeTextElide::Right,
        have_access_keys: false,
        rule: KdeRule::new(
            "kde.window.tab-names-cut-and-without-keys",
            "A tab has at most 40 characters of a name, less if there is no room, and no letter of it is a key.",
            "https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp#L31 (`setNoAccel`), #L47 (`ElideRight`), #L651 (`rsqueeze`, 40)",
        ),
    },
    // The words are Konsole's, but for the message, which is Dolphin's with "quit" put right: what
    // goes is this window (0019 D15). Dolphin's button says "Quit Dolphin".
    before_closing_several: Some(KdeClosingSeveralRule {
        title: "Confirm Close",
        message: "You have multiple tabs open in this window. Are you sure you want to close it?",
        close_window: KdeGuiItem::Custom { label: PlanLabel::platform("Close Window").with_access_key('w'), icon: Some(KdeIconName(Cow::Borrowed("window-close"))) },
        close_tab: KdeGuiItem::Custom { label: PlanLabel::platform("Close Current Tab").with_access_key('t'), icon: Some(KdeIconName(Cow::Borrowed("tab-close"))) },
        do_not_ask_again: "Do not ask again",
        remembered_as: "CloseWindowWithSeveralTabs",
        rule: KdeRule::new(
            "kde.window.asks-before-closing-tabs",
            "Before a window closes with several tabs it asks, and can be told not to ask again.",
            "https://invent.kde.org/utilities/konsole/-/blob/v26.12.0/src/MainWindow.cpp#L911",
        ),
    }),
};

const SETUP_GUI_MAKES: KdeRule = KdeRule::new(
    "kde.catalog.main-window",
    "KDE's main window supplies the command bar and the dialogs that configure shortcuts and toolbars.",
    MAIN_WINDOW,
);

const fn from_the_help_menu(name: &'static str, supplied: KdeCatalogOccasion) -> KdeCatalogRule {
    KdeCatalogRule { name, made_by: KdeCatalogActionMaker::HelpMenu, effect: KdeActionEffect::FrameworkHandles, in_menu: None, yields_keys_to: None, supplied, rule: KdeRule::new(
        "kde.catalog.help-menu",
        "KDE makes the Help menu, with a handbook, What's This, bug reports, the language and About KDE.",
        HELP_MENU,
    ) }
}

use KdeStandardEntry::{Action, OwnEntries, OwnEntriesAt, Separator};

/// `ui_standards.rc`, version 24, without the named merge points that we do not use and without its
/// menus for KDE's games, which are there only for actions with a game's names.
/// `tests/ui_standards.rs` compares this with the file.
const STANDARD_MENUS: &[KdeStandardContainer] = &[
    KdeStandardContainer {
        name: "file",
        title: "File",
        entries: &[
            Action("file_new"),
            OwnEntriesAt(KdeMergePoint::New),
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

const PROMINENCES: &[KdeProminenceRule] = &[
    KdeProminenceRule {
        prominence: ActionProminence::InView,
        on_tool_bar: Some(KdeToolBarPriority::Normal),
        // "Determine which functionality is most important to your app and keep
        // it visible by default; don't hide it behind menus".
        rule: KdeRule::new(
            "kde.toolbar.in-view",
            "The most prominent actions are on the toolbar, with their text.",
            "https://develop.kde.org/hig/simple_by_default/",
        ),
    },
    KdeProminenceRule {
        prominence: ActionProminence::InViewIfRoom,
        on_tool_bar: Some(KdeToolBarPriority::Low),
        // `<Action priority="0">` for what is there and has no text.
        rule: KdeRule::new(
            "kde.toolbar.if-room-is-icon-only",
            "What is only fairly prominent is on the toolbar without its text.",
            DOLPHIN_RC,
        ),
    },
    KdeProminenceRule {
        prominence: ActionProminence::Reachable,
        on_tool_bar: None,
        // "The menubar shows all possible actions in the app."
        rule: KdeRule::new(
            "kde.toolbar.rest-is-in-menus",
            "What is not prominent is not on the toolbar: the menu bar has everything.",
            HIG_MENUS,
        ),
    },
];

const CONSEQUENCES: &[KdeConsequenceRule] = &[
    KdeConsequenceRule {
        reversal: OperationReversal::RecoverableFromTrash,
        asks: None,
        // "The default value for confirmations is true for delete and false for
        // trash."
        rule: KdeRule::new(
            "kde.consequence.no-question-before-trash",
            "What goes to the trash goes there without a question.",
            "https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/widgetsaskuseractionhandler.cpp",
        ),
    },
    KdeConsequenceRule {
        reversal: OperationReversal::Irreversible,
        asks: Some("This cannot be undone."),
        rule: KdeRule::new(
            "kde.consequence.ask-if-irreversible",
            "Before something is destroyed for good, a message box asks.",
            ARK_PART,
        ),
    },
];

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
        rule: KdeRule::new(
            "kde.menu.by-subject",
            "An action is in KDE's standard menu for what its group is about.",
            UI_STANDARDS,
        ),
        own_menu: KdeRule::new(
            "kde.menu.group-with-noun-is-top-level",
            "A group that is about one kind of thing has a menu of its own, named after it.",
            ARK_RC,
        ),
    }
}

/// "Lists of items with 3 or more pieces of data per list item … Put each piece of
/// data in its own column" (displaying_content). The name first, with the icon.
const COLUMNS: &[KdeColumnRule] = &[
    KdeColumnRule {
        standing: ColumnStanding::Identifying,
        value: None,
        width: Some(KdeColumnWidth::Contents { rows_looked_at: KdeRowsLookedAt::ToolkitsDefault, least_characters: 16 }),
        shows_icon: true,
        initially_visible: true,
        rule: KdeRule::new(
            "kde.column.as-wide-as-the-names",
            "The column that says which item a row is comes with the icon, is as wide as the names in it, and takes the width that is left.",
            "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archiveview.cpp (`ResizeToContents`), seen running; that it takes the \
             width that is left is Dolphin's; docs/decisions/0062-kdes-name-column-in-a-deep-tree.md",
        ),
    },
    KdeColumnRule {
        standing: ColumnStanding::ShownByDefault,
        value: Some(CellValueType::Kind),
        width: None,
        shows_icon: false,
        initially_visible: false,
        rule: KdeRule::new(
            "kde.column.kind-on-request",
            "What kind of file a row is, its icon and the ending of its name say already.",
            "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp has no such column, and Dolphin came up with Name, Size and \
             Modified; docs/decisions/0062-kdes-name-column-in-a-deep-tree.md section 2",
        ),
    },
    KdeColumnRule {
        standing: ColumnStanding::ShownByDefault,
        value: None,
        width: None,
        shows_icon: false,
        initially_visible: true,
        rule: KdeRule::new(
            "kde.column.shown",
            "A column that most people need is there from the start.",
            "no source found; the app's definition says of which columns that is so, by their `standing`, and is where to change it",
        ),
    },
    KdeColumnRule {
        standing: ColumnStanding::AvailableOnRequest,
        value: None,
        width: None,
        shows_icon: false,
        initially_visible: false,
        // "Additional Information", in the View menu and on the header.
        rule: KdeRule::new(
            "kde.column.on-request-hidden",
            "A column that few people need is hidden until it is asked for.",
            DOLPHIN_RC,
        ),
    },
];

/// Dolphin's words, and for a share and a yes or no, of which it has none, our own (0056 section 3).
const SORT_WORDS: &[KdeSortWordsRule] = &[
    KdeSortWordsRule { value: CellValueType::Text, ascending: "A-Z", descending: "Z-A" },
    KdeSortWordsRule { value: CellValueType::Kind, ascending: "A-Z", descending: "Z-A" },
    KdeSortWordsRule { value: CellValueType::ByteCount, ascending: "Smallest First", descending: "Largest First" },
    KdeSortWordsRule { value: CellValueType::Count, ascending: "Smallest First", descending: "Largest First" },
    KdeSortWordsRule { value: CellValueType::Timestamp, ascending: "Oldest First", descending: "Newest First" },
    KdeSortWordsRule { value: CellValueType::Ratio, ascending: "Lowest First", descending: "Highest First" },
    KdeSortWordsRule { value: CellValueType::Flag, ascending: "Ascending", descending: "Descending" },
];

const COLUMN_WIDTHS: &[KdeColumnWidthRule] = &[
    KdeColumnWidthRule { value: CellValueType::Text, width: KdeColumnWidth::Characters(16) },
    KdeColumnWidthRule { value: CellValueType::ByteCount, width: KdeColumnWidth::WidestOfFormat },
    KdeColumnWidthRule { value: CellValueType::Timestamp, width: KdeColumnWidth::WidestOfFormat },
    KdeColumnWidthRule { value: CellValueType::Kind, width: KdeColumnWidth::Characters(16) },
    KdeColumnWidthRule { value: CellValueType::Count, width: KdeColumnWidth::Characters(9) },
    KdeColumnWidthRule { value: CellValueType::Ratio, width: KdeColumnWidth::WidestOfFormat },
    KdeColumnWidthRule { value: CellValueType::Flag, width: KdeColumnWidth::WidestOfFormat },
];

/// "For opening and saving files, use … FileDialog … Don't implement a custom
/// file-choosing UI."
const FILE: KdeRule = KdeRule::new(
    "kde.gather.file-dialog",
    "A file or folder is asked for with KDE's own file dialog.",
    HIG_INPUT,
);
const FORM: KdeRule = KdeRule::new(
    "kde.gather.form",
    "Anything else an action has to know is asked for in a dialog with a labelled row for each answer.",
    HIG_INPUT,
);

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
        rule: KdeRule::new(
            "kde.gather.password-dialog",
            "A password by itself is asked for with KDE's password dialog.",
            "docs/decisions/0004-kde-frontend.md D1.5",
        ),
    },
];

const CHOICES: &[KdeChoiceRule] = &[
    KdeChoiceRule { role: QuestionChoiceRole::Proceed, is_worded_by_kde: false, icon: None },
    KdeChoiceRule { role: QuestionChoiceRole::ProceedDestructively, is_worded_by_kde: false, icon: Some("edit-delete") },
    KdeChoiceRule { role: QuestionChoiceRole::Alternative, is_worded_by_kde: false, icon: None },
    KdeChoiceRule { role: QuestionChoiceRole::Decline, is_worded_by_kde: false, icon: None },
    KdeChoiceRule { role: QuestionChoiceRole::Cancel, is_worded_by_kde: true, icon: None },
];
