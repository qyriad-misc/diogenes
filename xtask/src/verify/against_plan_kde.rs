//! The whole of `plans/kde/plan.rs` against the running KDE app: which special cases that takes, and the two runs that go through what the plan has
//! (`against_plan` says how it is compared).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use archiver_definition::ARCHIVER;
use diogenes_plan::kde::{KdeActionEffect, KdeActionMaker, KdeCatalogActionMaker, KdeGatheringDialog, KdeKeySequence};
use diogenes_ui_model::{EmptyListCase, JobCircumstance};

use super::accessibility::{AccessibleNode, read_applications};
use super::against_plan::{
    ASKED_FOR, AgainstPlan, DesktopTables, DialogsThatCame, InPlaceOf, PlaceShown, PlannedCommandText, PlannedText, PlannedTexts, Presence, ReachedByTab, Rewording, SeenText, ShownAs, Situation, SpecialCase, SpecialCaseKind, SpecialCasesMet, Surface,
    Sweep, TabStop, Together, UnplannedWords, WordPattern, dumps_below, never_caused, rows_of_jobs, sweep_dumps,
};
use super::job_runs::make_with_helper;
use super::kde::KdeChecks;
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::{AppSession, SessionRequest};
use super::{BusObject, DesktopChecks, call, compare_printed, quit};
use crate::plan::{PlanNode, PlanValue, as_tree};
use crate::stage::{StagedProduct, repository_root};

// ---- what the plan does not say -----------------------------------------------

const fn shown(kind: &'static str, roles: &'static [&'static str], when: Presence) -> ShownAs {
    ShownAs { kind, roles, when }
}

const LABEL: &[&str] = &["label"];
const BUTTON: &[&str] = &["button"];
/// A `QToolButton`, without a menu and with one.
const TOOL_BUTTON: &[&str] = &["button", "push button menu"];
const DIALOG: &[&str] = &["dialog"];

const BY_THE_JOB: Presence = Presence::Perhaps("what KDE's window for a job says of it besides its line, and a row its activity while it has no line (KdeJobPlan, KdePlan::job_line)");
const BY_THE_END: Presence = Presence::Perhaps("an end is told by a sentence for each class of things that there was one of (KdeJobEndingsPlan)");
const BY_THE_NAME: Presence = Presence::Perhaps("a box about a job has one title for an archive with a name, and one for an archive without or for several (KdeTitleOfAnArchive)");
const BY_THE_REFUSAL: Presence = Presence::Perhaps("which text a box has follows from what was refused (KdeRefusalsPlan)");
const BY_WHAT_IS_HIDDEN: Presence = Presence::Perhaps("what is hidden in a name is said only of a name in which something is (KdeSpelledNamePlan)");
const BY_THE_DOUBT: Presence = Presence::Perhaps("which of the texts for going ahead is put follows from the job's doubt and its numbers (KdeGoAheadPlan)");
const BY_THE_LISTING: Presence = Presence::When("what is said of an archive that could not be read is there if it could not, which the store says (KdeUnreadablePlan)", |now| now.notices.contains(&"unreadable"));
const OF_THE_HAMBURGER: Presence = Presence::NotInTheTree("KHamburgerMenu fills its menu when it is shown, and Wayland shows no menu to an app that has had no click");

/// The case is data. That each has its own field is not said in a plan, but by a `match` beside it.
const BY_THE_ROWS: &str = "what stands in place of the rows goes by why there are none (KdeWindowPlan::text_without_rows; StoreView::empty_list_case)";

/// What Qt 6.11 and 6.12 and KDE Frameworks 6.33 make of each kind of thing that the plan has.
const SHOWN_AS: &[ShownAs] = &[
    // The window.
    shown(".context_menu.", &[], Presence::NotInTheTree("a menu that opens by itself is on the screen and not in Qt's tree: only one that belongs to a menu bar or a button is")),
    shown("KdeMenuPlan.title", &["menu item"], Presence::Always),
    shown("KdeMenuItem::Action", &["menu item"], Presence::Always),
    shown("KdeToolBarItem::Action.name", TOOL_BUTTON, Presence::Always),
    shown("KdeToolBarMenuPlan.actions", &["menu item"], Presence::Perhaps("the menu of a tool button is in the tree of the button, and shown when that is opened")),
    shown("KdeHamburgerMenuItem::Action", &[], OF_THE_HAMBURGER),
    shown("KdeColumnPlan.title", &["table column header"], Presence::Always),
    shown("realised_as.empty.document_is_empty", &["tree"], Presence::When(BY_THE_ROWS, |now| now.empty == Some(EmptyListCase::DocumentIsEmpty))),
    shown("realised_as.nothing_found.", &["tree"], Presence::When(BY_THE_ROWS, |now| now.empty == Some(EmptyListCase::NothingFound))),
    shown("realised_as.nothing_found_in_what_was_read.", &["tree"], Presence::When(BY_THE_ROWS, |now| now.empty == Some(EmptyListCase::NothingFoundInWhatWasRead))),
    shown("KdePartRealisation::FilterBar.placeholder", &["text"], Presence::Always),
    shown("KdePartRealisation::FilterBar.close", BUTTON, Presence::Always),
    shown("KdePartRealisation::InfoPanel.title", &["panel"], Presence::Always),
    shown("KdePartRealisation::InfoPanel.several_selected", LABEL, Presence::When("the heading of the panel is for several selected things", |now| now.selected > 1)),
    // A text in lines is called as its label is.
    shown("KdeFactPlan.label", &["label", "text"], Presence::Perhaps("a fact without a value has no row (KdeFactPlan). `facts` compares which they are")),
    shown("KdeWelcomePagePlan.heading", LABEL, Presence::Always),
    shown("KdeWelcomePagePlan.explanation", LABEL, Presence::Always),
    shown("KdeWelcomePagePlan.button", BUTTON, Presence::Always),
    shown("KdeUnreadablePlan.heading", LABEL, BY_THE_LISTING),
    shown("KdeUnreadablePlan.button", BUTTON, BY_THE_LISTING),
    shown("KdeUnreadablePlan.way_past", BUTTON, BY_THE_LISTING),
    shown("KdeUnreadablePlan.incomplete", LABEL, Presence::When("the message over an archive that was read in part is not there with the one for an archive of which nothing was (KdeUnreadablePlan)", |now| now.notices.contains(&"incomplete"))),
    shown("KdeInDoubtPlan.described_in_more_than_one_way", LABEL, Presence::Always),
    shown("KdeInDoubtPlan.opened_though_damaged", LABEL, Presence::Always),
    shown("KdeMessageWidgetPlan.text", LABEL, Presence::Always),
    shown("KdePartlyShownPlan.text", &["tree item", "table cell"], Presence::Perhaps("a folder says how many of its files are shown only if a search hides some of them (KdePartlyShownPlan)")),
    shown("KdePartlyShownPlan.text_of_one", &["tree item", "table cell"], Presence::Perhaps("that one of a folder's one file is not shown is said only if a search finds a folder in it that has none (KdePartlyShownPlan)")),
    shown("KdeFilesNotShownCell.text", &[], Presence::NotInTheTree("how many files are not shown is seen in the cell, whose name for a screen reader is the sentence (KdePartlyShownPlan::text)")),
    shown("KdeRowInDoubtPlan.description", &["tree item", "table cell"], Presence::Always),
    shown("KdeSpelledNamePlan.spoken", &["tree item", "table cell"], BY_WHAT_IS_HIDDEN),
    shown("KdeSpelledNamePlan.one_space", &["tree item", "table cell"], BY_WHAT_IS_HIDDEN),
    shown("KdeSpelledNamePlan.several_spaces", &["tree item", "table cell"], BY_WHAT_IS_HIDDEN),
    shown("KdeSpelledNamePlan.one_character", &["tree item", "table cell"], BY_WHAT_IS_HIDDEN),
    shown("KdeSpelledNamePlan.several_characters", &["tree item", "table cell"], BY_WHAT_IS_HIDDEN),
    shown("KdeTabMenuItem.label", &["menu item"], Presence::Perhaps("the menu of a tab is there once somebody has opened it")),
    shown("KdeTabsPlan.detach", &[], Presence::InOtherWords),
    shown("KdeTabsPlan.merge_all", &[], Presence::InOtherWords),
    shown("windows[properties].frame.title", DIALOG, Presence::Always),
    shown("KdeCloseSeveralPlan.title", DIALOG, Presence::Always),
    shown("KdeCloseSeveralPlan.message", LABEL, Presence::Always),
    shown("KdeCloseSeveralPlan.do_not_ask_again", &["check box"], Presence::Always),
    shown("KdeGuiItem::Custom.label", BUTTON, Presence::Always),
    // Dialogs that somebody asks for.
    shown("KdeFileDialogPlan.title", DIALOG, Presence::Always),
    shown("KdeFileDialogPlan.accept_label", BUTTON, Presence::Always),
    // With one page there is no list of them; its title is at its head.
    shown("KdeSettingsPagePlan.title", LABEL, Presence::Always),
    shown("KdeSettingRowPlan.label", &["check box", "panel"], Presence::Always),
    shown("KdeSettingRowPlan.explanation", LABEL, Presence::Always),
    shown("KdeSettingChoicePlan.label", &["radio button"], Presence::Always),
    shown("KdeSettingsPlan.locked", LABEL, Presence::When("a row says that an administrator has set it only if one has (KdeSettingsPlan::locked)", |_| false)),
    shown("KdeSettingsPlan.no_storage", LABEL, Presence::When("the message over the settings is there while nothing can be stored (KdeSettingsPlan::no_storage)", |now| now.notices.contains(&"no-storage"))),
    // What a job asks.
    shown("KdeNameTakenPlan.title", DIALOG, Presence::Perhaps("a name is refused in a box of its own, before this dialog (KdeNameTakenPlan)")),
    shown("KdeNameTakenPlan.refused_title", DIALOG, Presence::Perhaps("a name is refused in a box of its own, before this dialog (KdeNameTakenPlan)")),
    shown("KdeNameTakenByAFolderPlan.title", DIALOG, Presence::Always),
    shown("KdeJobPasswordPlan.prompt_for_entry", LABEL, Presence::Perhaps("an entry is locked, or the whole archive, or the last password was wrong (KdeJobPasswordPlan)")),
    shown("KdeJobPasswordPlan.prompt_for_archive", LABEL, Presence::Perhaps("an entry is locked, or the whole archive, or the last password was wrong (KdeJobPasswordPlan)")),
    shown("KdeJobPasswordPlan.after_a_wrong_one", LABEL, Presence::Perhaps("an entry is locked, or the whole archive, or the last password was wrong (KdeJobPasswordPlan)")),
    shown("KdeMessageBoxPlan.title", DIALOG, Presence::Always),
    shown("KdeMessageBoxText::Message", LABEL, Presence::Always),
    shown("KdeGoAheadPlan.about", LABEL, Presence::Always),
    shown("KdeGoAheadPlan.text_of_one", LABEL, BY_THE_DOUBT),
    shown("KdeGoAheadWords.title", DIALOG, BY_THE_DOUBT),
    shown("KdeGoAheadWords.text", LABEL, BY_THE_DOUBT),
    shown("KdeGoAheadWords.text_of_one", LABEL, BY_THE_DOUBT),
    // What a job says.
    shown("KdeJobPlan.activity", LABEL, BY_THE_JOB),
    // The hole in the title of a box about something that was not done.
    shown("KdeJobPlan.act", &[], Presence::InOtherWords),
    // The button that goes on with a doubt: `{go_on}` there, which `going_ahead` compares.
    shown("KdeJobPlan.go_on", &[], Presence::InOtherWords),
    shown("KdeJobPlan.about_label", LABEL, BY_THE_JOB),
    shown("KdeJobPlan.destination_label", LABEL, BY_THE_JOB),
    shown("KdeJobQuestionsPlan.while_unanswered", LABEL, Presence::InAJobsLine(JobCircumstance::AsksSomething)),
    shown("KdePlan.cleaning_up", LABEL, Presence::InAJobsLine(JobCircumstance::CleaningUp)),
    shown("KdeJobQueuedWords.at_once", LABEL, Presence::InAJobsLine(JobCircumstance::Queued)),
    shown("KdeJobQueuedWords.same_device", LABEL, Presence::InAJobsLine(JobCircumstance::Queued)),
    shown("KdeJobQueuedWords.unfinished", LABEL, Presence::InAJobsLine(JobCircumstance::Queued)),
    shown("KdeJobMakingFoldersWords.of_a_known_total", LABEL, Presence::InAJobsLine(JobCircumstance::MakesFolders)),
    shown("KdeJobMakingFoldersWords.of_an_unknown_total", LABEL, Presence::InAJobsLine(JobCircumstance::MakesFolders)),
    shown("KdeJobEndingsPlan.left_out_one", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.left_out_many", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.left_incomplete_one", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.left_incomplete_many", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.called_otherwise_one", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.called_otherwise_many", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.kept_as_chosen_one", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.kept_as_chosen_many", &["label", "list item"], BY_THE_END),
    shown("KdeJobEndingsPlan.in_place_one", LABEL, BY_THE_END),
    shown("KdeJobEndingsPlan.in_place_many", LABEL, BY_THE_END),
    shown("KdeJobEndingsPlan.in_place_some", LABEL, BY_THE_END),
    shown("KdeJobEndingsPlan.in_place_perhaps", LABEL, BY_THE_END),
    shown("KdeJobEndingsPlan.line", LABEL, BY_THE_END),
    // Of what a cancelled job left behind, of the report, and of what was not done.
    shown("KdeTitleOfAnArchive.named", DIALOG, BY_THE_NAME),
    shown("KdeTitleOfAnArchive.nameless", DIALOG, BY_THE_NAME),
    shown("KdeJobEndMessagePlan.details", BUTTON, BY_THE_END),
    shown("KdeJobReportPlan.text", LABEL, Presence::Always),
    shown("KdeJobReportPlan.now_called", &["list item"], BY_THE_END),
    shown("KdeJobReportPlan.not_named_one", &["list item"], BY_THE_END),
    shown("KdeJobReportPlan.not_named_many", &["list item"], BY_THE_END),
    shown("KdeLeftoverMessagePlan.heading", LABEL, BY_THE_END),
    shown("KdeLeftoverMessagePlan.will_try_again", LABEL, BY_THE_END),
    shown("KdeLeftoverMessagePlan.folder_not_there", LABEL, BY_THE_END),
    shown("KdeLeftoverMessagePlan.given_up", LABEL, BY_THE_END),
    shown("KdeLeftoverMessagePlan.open_folder", BUTTON, BY_THE_END),
    // What was refused.
    shown("KdeRefusalsPlan.line", &["label", "list item"], BY_THE_REFUSAL),
    shown("KdeRefusalsPlan.several", LABEL, BY_THE_REFUSAL),
    shown("KdeRefusalsPlan.settings_not_saved", LABEL, BY_THE_REFUSAL),
    shown("KdeRefusalsPlan.mistake", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.disk_full", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.disk_read_only", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.not_allowed", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.no_folder", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.folder", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.file", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.gone_again", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.not_in_time", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.not_known", LABEL, BY_THE_REFUSAL),
    shown("KdeSettingNotWrittenPlan.not_said", LABEL, BY_THE_REFUSAL),
    // The actions themselves: whatever names one has their words.
    shown("KdeActionPlan.name", &[], Presence::InOtherWords),
    shown("KdeActionPlan.description", &[], Presence::InOtherWords),
    shown("KdeCustomAction.label", &[], Presence::InOtherWords),
    shown("KdeCatalogActionPlan.name", &[], Presence::InOtherWords),
    shown("KdeCatalogCustomAction.label", &[], Presence::InOtherWords),
    shown("KdeCatalogActionMaker::ActionMenu.label", &[], Presence::InOtherWords),
    shown("PlannedColumnMemory.reset", &[], Presence::InOtherWords),
    // Of the column that is sorted by, and the headings of the dialog for shortcuts: `columns-by-keys` compares both.
    shown("KdeSortWords.ascending", &[], Presence::InOtherWords),
    shown("KdeSortWords.descending", &[], Presence::InOtherWords),
    shown("KdeCatalogActionPlan.category", &[], Presence::InOtherWords),
];

const PLACES: &[PlaceShown] = &[
    PlaceShown { at: "parts[entry-list]", because: "a view is there while there is a document to list", holds: |now| now.has_document },
    PlaceShown { at: "parts[filter]", because: "the line for a search is there once its action has shown it (KdePartRealisation::FilterBar)", holds: |now| now.searches },
    PlaceShown { at: "parts[details]", because: "the panel is there beside a document, until somebody puts it away (KdePartRealisation::InfoPanel)", holds: |now| now.has_pane },
    PlaceShown { at: "parts[in-doubt]", because: "its message is for an archive that contradicts itself, which the store says (KdeInDoubtPlan)", holds: |now| now.notices.contains(&"in-doubt") },
];

const INSTEAD: &[InPlaceOf] = &[
    InPlaceOf { kind: "KdeMessageBoxPlan.title", instead: &["KdeGoAheadWords.title"], because: "the question whether to go ahead has other words for each doubt, and for one thing (KdeGoAheadPlan)" },
    InPlaceOf { kind: "KdeMessageBoxText::Message", instead: &["KdeGoAheadWords.text", "KdeGoAheadWords.text_of_one", "KdeGoAheadPlan.text_of_one"], because: "the question whether to go ahead has other words for each doubt, and for one thing (KdeGoAheadPlan)" },
];

fn with_the_app(words: &str) -> String {
    format!("{words} — {}", ARCHIVER.identity.display_name)
}

const REWORDED: &[Rewording] = &[
    Rewording {
        case: SpecialCase { name: "titles end in the app's name", kind: SpecialCaseKind::ToolkitChangesIt, because: "KDE puts it after whatever a window is titled (KMainWindow::setCaption; QGuiApplication::applicationDisplayName)" },
        roles: &["frame", "dialog", "filler"],
        of: &[],
        change: with_the_app,
    },
    Rewording {
        case: SpecialCase { name: "a colon after what stands in front of something", kind: SpecialCaseKind::OnlyInProse, because: "the realiser adds it, says the documentation of KdeFactPlan; of a job's labels it is KDE's window that does, and of a setting's nothing says so" },
        roles: &["label", "text"],
        of: &["KdeFactPlan.label", "KdeJobPlan.about_label", "KdeJobPlan.destination_label", "KdeSettingRowPlan.label"],
        change: |words| format!("{words}:"),
    },
    Rewording {
        case: SpecialCase { name: "no ellipsis on a tool bar", kind: SpecialCaseKind::ToolkitChangesIt, because: "Qt takes it off what a tool button says (QAction::iconText)" },
        roles: TOOL_BUTTON,
        of: &[],
        change: without_dots,
    },
    Rewording {
        case: SpecialCase { name: "the directions of a sort are worded by its column", kind: SpecialCaseKind::OnlyInProse, because: "while there is a list they have the words of the column that it is sorted by (KdeColumnPlan::sort_words). `columns-by-keys` compares those of two" },
        roles: &["menu item"],
        of: &["KdeMenuItem::Action"],
        change: as_a_text_is_sorted,
    },
];

/// Every list here is sorted as an archive is at first: by its first column, a text.
fn as_a_text_is_sorted(words: &str) -> String {
    match words {
        "Ascending" => "A-Z".to_owned(),
        "Descending" => "Z-A".to_owned(),
        other => other.to_owned(),
    }
}

fn without_dots(words: &str) -> String {
    words.trim_end_matches('…').to_owned()
}

const fn case(name: &'static str, kind: SpecialCaseKind, because: &'static str, are: fn(&SeenText<'_>) -> bool) -> UnplannedWords {
    UnplannedWords { case: SpecialCase { name, kind, because }, are }
}

fn is_in_dialog(seen: &SeenText<'_>, title: &str) -> bool {
    seen.is_in_named("dialog", &with_the_app(title)) || (seen.node.role == "dialog" && seen.node.name == with_the_app(title))
}

/// A dialog of KDE's that is there as a whole, with every word in it, known by something only it has.
fn is_in_one_with(seen: &SeenText<'_>, role: &str, name: &str) -> bool {
    seen.ancestors.iter().chain([&seen.node]).filter(|around| matches!(around.role.as_str(), "dialog" | "filler")).any(|around| around.find(|node| node.role == role && node.name == name).is_some())
}

/// What is on the screen and not in the plan. The first that fits counts.
const UNPLANNED: &[UnplannedWords] = &[
    case("the app's identity", SpecialCaseKind::WordsOfTheData, "its name, and in the About dialog who made it, are the definition's, to which the plan refers (AppIdentityDeclaration)", |seen| {
        seen.node.role == "application" || seen.text == ARCHIVER.identity.display_name
    }),
    case("the document's name", SpecialCaseKind::WordsOfTheData, "a window and its tab are titled with the document, and the tab's hint is where it is (KdeWindowFrame::XmlGuiWindow, KdeHousing::Tabs)", |seen| {
        matches!(seen.node.role.as_str(), "page tab list" | "page tab") || (seen.node.role == "frame" && seen.text.ends_with(&with_the_app(".zip")))
    }),
    case("cells", SpecialCaseKind::WordsOfTheData, "what the entries of the archive are called, their sizes and times", |seen| seen.is_in("tree") && !matches!(seen.node.role.as_str(), "table column header")),
    case("values of facts", SpecialCaseKind::WordsOfTheData, "a fact's value stands beside its name, and comes from the archive", |seen| {
        seen.node.role == "label" && !seen.text.ends_with(':') && (seen.is_in_named("panel", "Information") || seen.ancestors.iter().any(|dialog| dialog.role == "dialog" && dialog.name.starts_with("Properties for ")))
    }),
    case("a file dialog", SpecialCaseKind::WordsOfTheToolkit, "KIO's, to which the app gives a title, a button and types of file", |seen| is_in_one_with(seen, "button", "Parent Folder") || is_in_one_with(seen, "button", "New Folder...")),
    case("the dialog for a taken name", SpecialCaseKind::WordsOfTheToolkit, "KIO::RenameDialog has all of its own words, and the plan names it", |seen| is_in_one_with(seen, "button", "Suggest New Name")),
    case("KDE's window for a job", SpecialCaseKind::WordsOfTheToolkit, "KWidgetJobTracker shows a job where Plasma does not, in its own words but for the job's", |seen| is_in_one_with(seen, "button", "Open Destination")),
    case("the job under the list", SpecialCaseKind::WordsOfTheToolkit, "KStatusBarJobTracker has a button of its own, and says so of a job that stands still", |seen| {
        !seen.is_in("dialog") && matches!((seen.node.role.as_str(), seen.text.trim()), ("button", "Stop") | ("label", "Stalled"))
    }),
    case("what a job works on", SpecialCaseKind::WordsOfTheData, "the archive's name stands beside what the job does", |seen| seen.node.role == "label" && seen.text.ends_with(".zip") && !seen.is_in("dialog") && !seen.is_in("panel")),
    case("what the archive calls a thing", SpecialCaseKind::WordsOfTheData, "an item of a report has it in its first line (KdeJobReportPlan)", |seen| {
        seen.node.role == "list item" && seen.is_in("dialog") && seen.node.name.split_once('⏎').is_some_and(|(thing, _)| thing == seen.text)
    }),
    case("buttons of KDE's dialogs", SpecialCaseKind::WordsOfTheToolkit, "the plan names a standard button or a class that has it, and KDE words it", |seen| {
        seen.node.role == "button" && matches!(seen.text, "OK" | "Cancel" | "Close" | "Apply" | "Defaults" | "Help" | "Reset") && seen.is_in("dialog")
    }),
    case("the group in a message box with a list", SpecialCaseKind::WordsOfTheToolkit, "KMessageDialog titles its list", |seen| seen.node.role == "filler" && seen.text == "Details" && seen.is_in("dialog")),
    case("the title of a box about an error", SpecialCaseKind::WordsOfTheToolkit, "KMessageBox has one for a box without (KdeRefusalsPlan says so)", |seen| seen.node.role == "dialog" && seen.text == with_the_app("Error")),
    case("the dialog for shortcuts", SpecialCaseKind::WordsOfTheToolkit, "KShortcutsDialog is KDE's. What it has of the commands for columns, `columns-by-keys` compares", |seen| is_in_dialog(seen, "Configure Keyboard Shortcuts")),
    case("the dialog of the settings", SpecialCaseKind::WordsOfTheToolkit, "KConfigDialog has its title, and a search among its pages", |seen| is_in_dialog(seen, "Configure") && matches!((seen.node.role.as_str(), seen.is_description), ("dialog", false) | ("text", true))),
    case("a message in a window", SpecialCaseKind::WordsOfTheToolkit, "KMessageWidget says of what type it is, and has a button that closes it", |seen| {
        (seen.node.role == "panel" && matches!(seen.text, "Note" | "Information" | "Warning" | "Error" | "Success")) || (seen.node.role == "button" && seen.node.description == "Close message")
    }),
    case("the buttons of a dock", SpecialCaseKind::WordsOfTheToolkit, "QDockWidget has two of its own", |seen| {
        seen.node.role == "button" && matches!(seen.node.description.as_str(), "Closes the dock widget" | "Undocks and re-attaches the dock widget")
    }),
    case("the buttons of a row of tabs", SpecialCaseKind::WordsOfTheToolkit, "QTabBar has them for more tabs than fit, and hides them", |seen| seen.node.role == "button" && matches!(seen.text, "Scroll Left" | "Scroll Right")),
    case("titles of KDE's menus and tool bars", SpecialCaseKind::WordsOfTheToolkit, "the plan leaves them to ui_standards.rc by naming the menu (STANDARD_MENU_TITLES in `kde`)", |seen| {
        (seen.node.role == "tool bar" && seen.text == "Main Toolbar") || (seen.node.role == "menu item" && matches!(seen.text, "File" | "Edit" | "View" | "Go" | "Bookmarks" | "Tools" | "Settings" | "Help"))
    }),
    case("“Show Toolbar”", SpecialCaseKind::WordsOfTheToolkit, "KXmlGuiWindow puts it into the menu for a window with a tool bar, in no collection, so no plan can name it", |seen| seen.node.role == "menu item" && seen.text == "Show Toolbar"),
    case("hints of KDE's own actions", SpecialCaseKind::WordsOfTheToolkit, "KStandardAction describes what it makes, and the plan names those", |seen| seen.is_description && matches!(seen.text, "Open an existing document" | "Find" | "Open Menu")),
    case("KDE's dialogs about the app and itself", SpecialCaseKind::WordsOfTheToolkit, "KAboutApplicationDialog and KAboutKdeDialog, which the plan names by their actions", |seen| {
        seen.ancestors.iter().chain([&seen.node]).any(|around| around.role == "dialog" && around.name.starts_with("About "))
    }),
];

pub(super) const TABLES: DesktopTables = DesktopTables {
    shown_as: SHOWN_AS,
    places: PLACES,
    holds,
    unplanned: UNPLANNED,
    job_line: "job_line.steps",
    job_row: &["jobs[extract].activity", "job_questions.while_unanswered", "queued", "making_folders", "cleaning_up"],
    // Of KDE's own tracker, behind the bar.
    of_the_bar: &["Stalled"],
    from_the_end: &[],
    reworded: REWORDED,
    instead: INSTEAD,
    in_no_order: &["parts"],
    together: Together {
        case: SpecialCase { name: "several texts in one label", kind: SpecialCaseKind::OnlyInProse, because: "a message has its heading, what happened and what can be done in one label, and an item of a report the thing and why: the documentation of KdeUnreadablePlan and KdeJobReportPlan says so" },
        roles: &["label", "list item"],
    },
    nameless: None,
    by_tab: &[
        ReachedByTab {
            kind: "KdeWelcomePagePlan.button",
            passed_by: None,
        },
        ReachedByTab {
            kind: "KdeColumnPlan.title",
            passed_by: Some(SpecialCase { name: "Tab passes the titles of the columns by", kind: SpecialCaseKind::ToolkitChangesIt, because: "`QHeaderView` has no focus of its own (`setFocusPolicy(Qt::NoFocus)` in qheaderview.cpp). What a click there does, and its menu, the View menu's “Sort By” and “Show Additional Information” do by keys (0056)" }),
        },
        ReachedByTab { kind: "KdeToolBarItem::Action.name", passed_by: None },
    ],
    needs_a_pointer: SpecialCase { name: "how wide a column is, and which stands before which", kind: SpecialCaseKind::NeedsAPointer, because: "an edge or a title is dragged, and no key does that in any app that was read (0056 Deferred 3)" },
    tells_keys: &["menu item"],
    one_key: Some(SpecialCase { name: "one way to invoke something", kind: SpecialCaseKind::ToolkitChangesIt, because: "Qt tells of an item's shortcut if it has one, and else of its access key, so the other of the two is not compared" }),
    has_keys_beside_it: &[],
    of_the_engine: SpecialCase { name: "what the engine says", kind: SpecialCaseKind::WordsOfTheData, because: "why something failed, and what can be done about it, is written where it fails. The plan says where it stands, and the text has to be in the sources of a crate without widgets" },
    controls: &["button", "push button menu", "toggle button", "check box", "radio button", "combo box", "menu item", "text", "link"],
};

fn holds(condition: &PlanValue, now: &Situation) -> bool {
    match condition {
        PlanValue::Word(word) if word == "Always" => true,
        // `verify` never shows it.
        PlanValue::Word(word) if word == "MenuBarHidden" => true,
        PlanValue::Word(word) if word == "NoDocument" => !now.has_document,
        PlanValue::Word(word) if word == ASKED_FOR => now.every_column,
        // An observable of the document.
        other => other.as_name().is_some_and(|name| now.notices.contains(&name)),
    }
}

// ---- the plan ------------------------------------------------------------------

fn command_named(node: &PlanNode) -> Option<String> {
    (node.type_name == "KdeActionName").then(|| node.newtype()?.as_name().map(str::to_owned))?
}

pub(super) fn planned_texts(checks: &KdeChecks) -> PlannedTexts {
    let plan = checks.plan();
    let own = plan.actions.iter().filter_map(|action| if let KdeActionMaker::Custom(custom) = &action.made_by { Some((action.name.0.to_string(), &custom.label, &custom.default_shortcuts, false)) } else { None });
    let supplied = plan.catalog_actions.iter().filter_map(|action| if let KdeCatalogActionMaker::Custom(custom) = &action.made_by { Some((action.name.0.to_string(), &custom.label, &custom.default_shortcuts, custom.keys_of.is_some())) } else { None });
    // What is KDE's to word and to bind has neither here.
    let ours: BTreeMap<String, (Option<char>, Option<String>)> = own.chain(supplied).map(|(name, label, keys, has_kde_s_first)| (name, (label.access_key, keys.first().filter(|_| !has_kde_s_first).map(|KdeKeySequence(keys)| keys.to_string())))).collect();
    let commands = checks.action_words().into_iter().filter_map(|(name, words)| {
        let (access_key, keys) = ours.get(&name).cloned().unwrap_or_default();
        Some((name, PlannedCommandText { words: WordPattern::read(&words.ok()?), access_key, keys_in_words: keys.clone(), keys }))
    });
    PlannedTexts::new(as_tree(plan), commands.collect(), command_named)
}

/// The dialogs that come by themselves, and by which of their titles each is known. They are looked for in every capture.
const DIALOGS: &[(&str, &[&str])] = &[
    ("job_questions.name_taken", &["KdeNameTakenPlan.title", "KdeNameTakenPlan.refused_title"]),
    ("job_questions.name_taken_by_a_folder", &["KdeNameTakenByAFolderPlan.title"]),
    ("job_questions.go_ahead", &["KdeMessageBoxPlan.title", "KdeGoAheadWords.title"]),
    ("windows[browser].housing.housing.before_closing_several", &["KdeCloseSeveralPlan.title"]),
];

/// Those of them that no run brings up. A run that does is told to take its line out, and one that is not here and does not come fails.
const NEVER_BROUGHT_UP: &[(&str, &str)] = &[];

/// Dialogs that KDE makes and titles by itself, and why each comes.
const KDE_S_OWN_DIALOGS: &[(&str, &str)] = &[
    ("About Diogenes", "KAboutApplicationDialog's, with the app's name in it"),
    ("Configure", "KConfigDialog's own title, for whatever is in it (KdeSettingsPlan)"),
    ("Configure Keyboard Shortcuts", "KShortcutsDialog's"),
    ("Error", "KMessageBox's own title for an error: of what was refused, if that is not all of one operation that is a job (KdeRefusalsPlan)"),
];

// ---- the runs ------------------------------------------------------------------

const FILES: &[&str] = &["nothing/", "readme.txt", "Work/draft 2.txt", "Work/draft 10.txt"];
const SCENARIOS: [&str; 2] = ["whole-plan", "whole-plan-of-an-archive"];
/// Another application, whose plan is not known here (`kde_gallery`).
const OF_ANOTHER_PLAN: &[&str] = &["gallery"];

/// The line of the `at`th job in any of the windows, for one of which the scenario has made this true.
pub(super) fn compare_job_line(checks: &KdeChecks, windows: &[AccessibleNode], at: usize, job: &'static [JobCircumstance], report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
    let (texts, met) = (planned_texts(checks), SpecialCasesMet::default());
    let rows: Vec<&AccessibleNode> = windows.iter().filter(|window| window.role == "frame").flat_map(|window| rows_of_jobs(window, TABLES.of_the_bar)).collect();
    let row = rows.get(at).ok_or_else(|| format!("there should be more than {at} rows of jobs, and there are {}", rows.len()))?;
    report.lines_told.extend(texts.told_of_a_job(TABLES.job_line, job)?);
    Ok(AgainstPlan { texts: &texts, tables: &TABLES, met: &met }.compare_job_row(row, job))
}

/// The whole window as it is now, in this situation.
pub(super) fn compare_the_window(checks: &KdeChecks, session: &AppSession, scenario: &'static str, capture: &str, now: &Situation, report: &mut VerifyReport) {
    let (texts, met) = (planned_texts(checks), SpecialCasesMet::default());
    let run = WholePlanRun { checks, session, against: &AgainstPlan { texts: &texts, tables: &TABLES, met: &met }, scenario };
    let now = Situation { has_pane: now.has_document, ..now.clone() };
    run.compare(report, capture, run.of_the_window(), the_window, &now);
}

/// Of why a view has no rows, that for which the plan has words.
fn told_without_rows(checks: &KdeChecks) -> Vec<EmptyListCase> {
    EmptyListCase::ALL.iter().copied().filter(|case| checks.plan().windows.iter().any(|window| window.text_without_rows(*case).is_some_and(|says| says.told().is_some()))).collect()
}

/// Goes through what the plan has, and then through what every run has shown since `since`.
pub(super) fn compare_whole_plan(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, since: SystemTime, report: &mut VerifyReport) {
    let (texts, met) = (planned_texts(checks), SpecialCasesMet::default());
    let against = AgainstPlan { texts: &texts, tables: &TABLES, met: &met };

    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-whole-plan-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    for (scenario, arguments) in [(SCENARIOS[0], Ok(Vec::new())), (SCENARIOS[1], made.map(|()| vec![archive.clone()]))] {
        let arguments: Vec<PathBuf> = match arguments {
            Ok(arguments) => arguments,
            Err(problem) => {
                report.compared(scenario, "everything", Err(problem));
                continue;
            }
        };
        println!("run: {} {scenario}", staged.program().display());
        let has_document = !arguments.is_empty();
        match AppSession::start(&SessionRequest { staged, desktop: checks.desktop(), scenario, arguments, captures: captures.join(scenario), settle_seconds, worker: None, instead: None }) {
            Ok(mut session) => {
                let run = WholePlanRun { checks, session: &session, against: &against, scenario };
                if has_document {
                    run.of_an_archive(report);
                    run.of_two_archives(report, &archive);
                } else {
                    run.of_nothing(report);
                }
                report.compared(scenario, "quitting", quit(&mut session, checks));
                report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
                session.stop();
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    sweep(&against, &told_without_rows(checks), captures, since, report);
    report.special_cases = met.table(&TABLES);
}

/// The second half alone, on what an earlier run has left.
pub(super) fn look_again(checks: &KdeChecks, captures: &Path, report: &mut VerifyReport) {
    let (texts, met) = (planned_texts(checks), SpecialCasesMet::default());
    sweep(&AgainstPlan { texts: &texts, tables: &TABLES, met: &met }, &told_without_rows(checks), captures, SystemTime::UNIX_EPOCH, report);
    report.special_cases = met.table(&TABLES);
}

/// Every capture: is what is there planned, and is each dialog that came the whole of the one planned?
fn sweep(against: &AgainstPlan<'_>, cases: &[EmptyListCase], captures: &Path, since: SystemTime, report: &mut VerifyReport) {
    let below = dumps_below(captures, Some(since), OF_ANOTHER_PLAN);
    let mut sweep = Sweep::new(against);
    let looked = sweep_dumps(&mut sweep, captures, &below.dumps);
    report.compared("every run", "words that nobody planned", below.judged(looked.map(|()| sweep.made_up())));
    report.compared("every run", "the dialogs that came", dialogs_that_came(against, captures, &below.dumps));
    report.never_seen = sweep.never_seen();
    report.never_caused = never_caused(against, cases, report);
}

/// Those that come by themselves are held against the plan, and any other has to be one that is known by its title: by the plan's, or as KDE's own.
fn dialogs_that_came(against: &AgainstPlan<'_>, captures: &Path, dumps: &[(PathBuf, String)]) -> Result<ComparisonOutcome, String> {
    let planned: Vec<(&'static str, Vec<PlannedText>, &[&str])> = DIALOGS.iter().map(|(at, known_by)| (*at, against.texts.under(at), *known_by)).collect();
    let titles: Vec<PlannedText> = against.texts.all().into_iter().filter(|text| against.tables.shown_as(text).is_some_and(|shown| shown.roles.contains(&"dialog"))).collect();
    let mut came = DialogsThatCame::default();
    for (path, text) in dumps {
        let capture = path.strip_prefix(captures).unwrap_or(path).with_extension("").display().to_string();
        for application in read_applications(text)? {
            for dialog in application.children.iter().filter(|window| window.role == "dialog" && window.is_showing()) {
                let is_titled = |text: &PlannedText| [text.words.to_string(), with_the_app(&text.words.to_string())].iter().any(|title| WordPattern::read(title).is(&dialog.name, &against.texts.known));
                if let Some((at, planned, _)) = planned.iter().find(|(_, texts, known_by)| texts.iter().any(|text| known_by.contains(&text.kind.as_str()) && is_titled(text))) {
                    came.hold(against, at, planned, dialog, &capture);
                } else if !titles.iter().any(is_titled) && !KDE_S_OWN_DIALOGS.iter().any(|(title, _)| [*title, &with_the_app(title)].contains(&dialog.name.as_str())) {
                    came.differs(format!("a dialog “{}” came, and neither the plan nor KDE has one of that title", dialog.name), &capture);
                }
            }
        }
    }
    came.judged(&planned.iter().map(|(at, ..)| *at).collect::<Vec<_>>(), NEVER_BROUGHT_UP)
}

#[derive(Debug, Clone, Copy)]
struct WholePlanRun<'a> {
    checks: &'a KdeChecks,
    session: &'a AppSession,
    against: &'a AgainstPlan<'a>,
    scenario: &'static str,
}

type RootOf = fn(&[AccessibleNode]) -> Option<&AccessibleNode>;

fn the_window(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    applications.iter().flat_map(|application| &application.children).find(|window| window.role == "frame")
}

fn the_menu_bar(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    the_window(applications)?.children.iter().find(|child| child.role == "menu bar")
}

fn the_dialog(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    applications.iter().flat_map(|application| &application.children).find(|window| window.role == "dialog" && window.is_showing())
}

impl WholePlanRun<'_> {
    fn window_at(&self) -> String {
        format!("windows[{}]", self.checks.window().0.scene.0)
    }

    /// The window, without what is in its menus and what it asks before it closes.
    fn of_the_window(&self) -> Vec<PlannedText> {
        let is_elsewhere = |text: &PlannedText| [".menu_bar[", ".hamburger_menu.", ".context_menu.", ".housing."].iter().any(|place| text.at.contains(place));
        self.against.texts.under(&self.window_at()).into_iter().filter(|text| !is_elsewhere(text)).collect()
    }

    fn compare(&self, report: &mut VerifyReport, capture: &str, planned: Vec<PlannedText>, root: RootOf, situation: &Situation) {
        report.lists_without_rows.extend(situation.empty.map(|case| format!("{case:?}")));
        report.compared(self.scenario, format!("the whole of it ({capture})"), self.outcome(capture, planned, root, false, situation));
    }

    /// Looked at again for as long as it differs: what a gesture asks for is seen some frames later.
    fn outcome(&self, capture: &str, planned: Vec<PlannedText>, root: RootOf, is_hidden: bool, situation: &Situation) -> Result<ComparisonOutcome, String> {
        if planned.is_empty() {
            return Err("the plan has nothing there".to_owned());
        }
        let mut outcome = ComparisonOutcome::NotChecked(String::new());
        for _ in 0..4 {
            self.session.capture_again(&format!("{capture}.png"), &format!("{capture}.txt"))?;
            let applications = read_applications(&self.session.read_capture(&format!("{capture}.txt"))?)?;
            let Some(root) = root(&applications) else {
                outcome = ComparisonOutcome::Differs(vec!["it did not come".to_owned()]);
                continue;
            };
            outcome = self.against.compare_surface(&Surface { planned: planned.clone(), root, is_hidden, situation, enabled: &self.enabled_now()? });
            if matches!(outcome, ComparisonOutcome::Pass(_)) {
                break;
            }
        }
        Ok(outcome)
    }

    /// Of each action whether it can be invoked, asked in one go: there are some thirty.
    fn enabled_now(&self) -> Result<BTreeMap<String, bool>, String> {
        let window = self.checks.main_window_on_the_bus(self.session)?;
        let names: Vec<String> = self.against.texts.commands.keys().cloned().collect();
        let script = r#"bus=$1; path=$2; shift 2; for name; do printf '%s %s\n' "$name" "$(busctl --user call "$bus" "$path" org.kde.KMainWindow actionIsEnabled s "$name")"; done"#;
        let mut command = vec!["bash", "-c", script, "enabled", &window.0, &window.1];
        command.extend(names.iter().map(String::as_str));
        Ok(self.session.ask(&command)?.lines().filter_map(|line| line.split_once(" b ")).map(|(name, enabled)| (name.to_owned(), enabled == "true")).collect())
    }

    fn keys(&self, steps: &[&str]) -> Result<(), String> {
        self.session.press_keys(steps)
    }

    /// Does something that has to have been done for what follows to say anything.
    fn done(&self, report: &mut VerifyReport, what: &'static str, done: Result<(), String>) -> bool {
        done.map_err(|problem| report.compared(self.scenario, what, Err(problem))).is_ok()
    }

    /// The menus of the bar are in the tree before anybody opens one, and while the bar is hidden.
    fn menus(&self, report: &mut VerifyReport, now: &Situation) {
        // What is in the menu of an action is with that action, and in the bar where the action is.
        let of_an_action = |text: &PlannedText| {
            let action = text.invokes.as_deref().filter(|_| text.kind == "KdeMenuItem::Action");
            action.map(|action| self.against.texts.under(&format!("catalog_actions[{action}].made_by"))).unwrap_or_default().into_iter().filter(|text| text.kind == "KdeMenuItem::Action")
        };
        let of_the_bar = self.against.texts.under(&format!("{}.frame.menu_bar", self.window_at()));
        let planned = of_the_bar.into_iter().flat_map(|text| of_an_action(&text).collect::<Vec<_>>().into_iter().rev().chain([text]).rev()).collect();
        report.compared(self.scenario, "the whole of it (menus)", self.outcome("menus", planned, the_menu_bar, true, now));
    }

    /// Every dialog that an action presents and that can be asked for now.
    fn what_is_presented(&self, report: &mut VerifyReport, now: &Situation) {
        for action in &*self.checks.plan().actions {
            let (at, is_about) = match action.effect {
                KdeActionEffect::ShowConfigDialog => ("settings".to_owned(), false),
                KdeActionEffect::ShowWindow(scene) => (format!("windows[{}]", scene.0), false),
                KdeActionEffect::FrameworkHandles => (String::new(), true),
                _ => continue,
            };
            if self.enabled_now().map(|enabled| enabled.get(&*action.name.0) == Some(&true)) != Ok(true) || !self.done(report, "asking for a dialog", self.checks.activate(self.session, &action.name)) {
                continue;
            }
            if is_about {
                // The plan has nothing of what is in it. Looked through for made-up words with every other capture.
                let shown = self.session.capture_again(&format!("{}.png", action.name.0), &format!("{}.txt", action.name.0));
                self.done(report, "looking at the About dialog", shown);
            } else {
                self.compare(report, &action.name.0, self.against.texts.under(&at), the_dialog, now);
            }
            self.done(report, "closing a dialog", self.keys(&["Escape", "wait:500"]));
        }
    }

    /// The dialogs in which something is chosen, of the actions that can be invoked now.
    fn what_is_asked(&self, report: &mut VerifyReport, now: &Situation) {
        let plan = self.checks.plan();
        for gathering in &*plan.gathering {
            let Some(action) = plan.actions.iter().find(|action| action.action == gathering.action) else { continue };
            let is_enabled = self.enabled_now().map(|enabled| enabled.get(&*action.name.0) == Some(&true));
            if is_enabled != Ok(true) || !matches!(gathering.dialog, KdeGatheringDialog::FileDialog(_)) {
                continue;
            }
            if self.done(report, "asking for a file", self.checks.activate(self.session, &action.name)) {
                self.compare(report, &format!("asks-{}", action.action.0), self.against.texts.under(&format!("gathering[{}]", action.action.0)), the_dialog, now);
                self.done(report, "closing the file dialog", self.keys(&["Escape", "wait:800"]));
            }
        }
    }

    fn of_nothing(&self, report: &mut VerifyReport) {
        let now = Situation::default();
        self.compare(report, "window", self.of_the_window(), the_window, &now);
        report.compared(self.scenario, "what Tab reaches", self.reached_by_keys(&now));
        self.menus(report, &now);
        self.what_is_presented(report, &now);
        self.what_is_asked(report, &now);
    }

    fn of_an_archive(&self, report: &mut VerifyReport) {
        let now = Situation { has_document: true, has_pane: true, ..Situation::default() };
        self.compare(report, "window", self.of_the_window(), the_window, &now);
        self.menus(report, &now);

        // A file: the folders stand before it.
        if self.done(report, "selecting a row", self.keys(&["End", "wait:300"])) {
            let now = Situation { selected: 1, ..now.clone() };
            self.compare(report, "one-selected", self.of_the_window(), the_window, &now);
            self.menus(report, &now);
            if self.done(report, "opening the list's menu", self.keys(&["Menu", "wait:500"])) {
                // For somebody to look at: the tree has nothing of it.
                self.done(report, "a picture of the list's menu", self.session.capture_again("menu-of-a-row.png", "menu-of-a-row.txt"));
                self.done(report, "closing the list's menu", self.keys(&["Escape", "wait:300"]));
            }
            self.what_is_asked(report, &now);
        }
        if self.done(report, "selecting everything", self.keys(&["Ctrl+a", "wait:300"])) {
            self.compare(report, "several-selected", self.of_the_window(), the_window, &Situation { selected: 3, ..now.clone() });
        }
        self.what_is_presented(report, &now);

        if self.done(report, "searching", self.keys(&["Ctrl+f", "wait:500", "type:read", "wait:500"])) {
            self.compare(report, "searching", self.of_the_window(), the_window, &Situation { searches: true, ..now.clone() });
        }
        if self.done(report, "searching for what is not there", self.keys(&["type:qqq", "wait:800"])) {
            self.compare(report, "nothing-found", self.of_the_window(), the_window, &Situation { searches: true, empty: Some(EmptyListCase::NothingFound), ..now.clone() });
            self.done(report, "leaving the search", self.keys(&["Escape", "wait:500"]));
        }
        if self.done(report, "putting the panel away", self.keys(&["F11", "wait:500"])) {
            self.compare(report, "without-the-panel", self.of_the_window(), the_window, &Situation { has_pane: false, ..now.clone() });
        }
        // It leaves the keyboard elsewhere than in the list.
        report.compared(self.scenario, "what Tab reaches", self.reached_by_keys(&now));
    }

    /// What comes before a window closes that has two tabs. Leaves one.
    fn of_two_archives(&self, report: &mut VerifyReport, archive: &Path) {
        let other = archive.with_file_name("other papers.zip");
        let opened = || {
            std::fs::copy(archive, &other).map_err(|error| format!("{}: {error}", other.display()))?;
            let (bus_name, path) = self.checks.opens_files(self.session)?;
            let app = BusObject { bus_name: &bus_name, path: &path, interface: "org.freedesktop.Application" };
            call(self.session, app, "Open", &["asa{sv}", "1", &format!("file://{}", other.display().to_string().replace(' ', "%20")), "0"])?;
            self.keys(&["wait:1500"])?;
            // It has a window of its own. `KdeTabsPlan::merge_all` has both in one, and Quit closes that.
            self.checks.activate(self.session, super::kde_jobs::catalog_action(self.checks, KdeActionEffect::MergeAllWindows)?)?;
            self.keys(&["wait:800"])?;
            self.checks.ask_to_quit(self.session)
        };
        if self.done(report, "closing a window with two archives in it", opened()) {
            let planned = self.against.texts.under(&format!("{}.housing.housing.before_closing_several", self.window_at()));
            self.compare(report, "closes-several", planned, the_dialog, &Situation::default());
            self.done(report, "leaving the window open, and closing one tab", self.keys(&["Escape", "wait:500", "Ctrl+w", "wait:800"]));
        }
    }

    fn reached_by_keys(&self, now: &Situation) -> Result<ComparisonOutcome, String> {
        let walk = repository_root().join("xtask/src/verify/tab-walk.py");
        let printed = self.session.ask(&["python3", &walk.to_string_lossy()])?;
        super::keep(self.session, "tab-stops.json", &printed)?;
        let stops: Vec<TabStop> = serde_json::from_str(&printed).map_err(|error| format!("tab-walk.py printed something else than it should: {error}"))?;
        Ok(self.against.compare_tab_stops(&self.of_the_window(), now, &self.enabled_now()?, &stops))
    }
}

#[cfg(test)]
mod tests {
    use super::super::accessibility::read_dump;
    use super::*;

    /// The row of a job at the bottom of the window, from a capture of `jobs-paused`, with this in the place of its activity.
    fn row(says: &str) -> AccessibleNode {
        let dump = format!(
            "# application \"diogenes\" pid=1 toolkit=Qt\napplication \"diogenes\" {{Application}}\n  frame \"backup.zip — Diogenes\" @0,0 629x500\n    filler @0,512 629x46\n      label \"{says}\" @10,512 312x46\n      label \"backup.zip\" @328,512 66x46\n      filler @400,512 229x46\n        filler @406,518 217x34\n          layered pane @406,518 133x34\n            progress bar (Increase,Decrease) {{Value}} @406,518 133x34\n            label \" Stalled \" @0,0 0x0\n          button \"Stop\" [focusable] (Press,Set Focus) @539,518 84x34\n"
        );
        let tree = read_dump(&dump).unwrap();
        rows_of_jobs(&tree, TABLES.of_the_bar)[0].clone()
    }

    fn line_of(texts: &PlannedTexts, row: &AccessibleNode, job: &'static [JobCircumstance]) -> ComparisonOutcome {
        AgainstPlan { texts, tables: &TABLES, met: &SpecialCasesMet::default() }.compare_job_row(row, job)
    }

    /// 0054 section 9, 4. The plan in the application is another one than the plan that is compared, so it is seen.
    #[test]
    fn a_step_that_is_taken_out_of_a_copy_of_the_plan_is_said() {
        for (says, job) in LINES {
            let texts = planned_texts(&KdeChecks::new());
            let row = row(says);
            assert!(matches!(line_of(&texts, &row, job), ComparisonOutcome::Pass(_)), "{says:?}: {:?}", line_of(&texts, &row, job));

            let mut fewer = planned_texts(&KdeChecks::new());
            let told_by = format!("{:?}", job[0]);
            fewer.plan.list_mut(TABLES.job_line).unwrap().retain(|step| step.as_node().unwrap().field("circumstance") != Some(&PlanValue::Word(told_by.clone())));
            assert!(matches!(line_of(&fewer, &row, job), ComparisonOutcome::Differs(_)), "without `{told_by}` in its order the plan does not tell “{says:?}”");
        }
    }

    #[test]
    fn a_dialog_that_nobody_knows_is_said_and_one_that_is_known_is_not() {
        let texts = planned_texts(&KdeChecks::new());
        let against = AgainstPlan { texts: &texts, tables: &TABLES, met: &SpecialCasesMet::default() };
        let dialogs = |title: &str| {
            let dump = format!("# application \"diogenes\" pid=1 toolkit=Qt\napplication \"diogenes\"\n  dialog \"{title}\" [showing] @0,0 10x10\n    label \"Anything\" @0,0 10x10\n");
            dialogs_that_came(&against, Path::new("/a"), &[(PathBuf::from("/a/box.txt"), dump)])
        };
        // What a job is called while it runs is no title of a box (0059).
        for title in ["A Rabbit — Diogenes", "Extracting — Diogenes", "Could Not Rabbit a.zip — Diogenes"] {
            let unknown = dialogs(title);
            assert!(matches!(&unknown, Ok(ComparisonOutcome::Differs(found)) if found[0].contains("neither the plan nor KDE")), "{title}: {unknown:?}");
        }
        // Known, but none of those that come by themselves came.
        for title in ["Could Not Extract a.zip — Diogenes", "Could Not Open — Diogenes", "Unfinished Files from a.zip — Diogenes", "Details for a.zip — Diogenes", "Error — Diogenes"] {
            let known = dialogs(title);
            assert!(known.as_ref().is_err_and(|problem| problem.contains("`job_questions.name_taken`")), "{title}: {known:?}");
        }
    }

    /// Each with what is true of its job besides, beginning with what decides the line. Without one the row has the activity.
    const LINES: &[(&str, &[JobCircumstance])] = &[
        ("Cleaning up…", &[JobCircumstance::CleaningUp, JobCircumstance::HasAmounts]),
        ("Waiting for an answer", &[JobCircumstance::AsksSomething, JobCircumstance::StandsStill]),
        ("Waiting for tasks that are paused or need attention", &[JobCircumstance::Queued, JobCircumstance::StandsStill]),
        ("Extracting", &[JobCircumstance::StandsStill, JobCircumstance::MakesFolders]),
        ("Making folders: 33,299 of 150,000", &[JobCircumstance::MakesFolders, JobCircumstance::HasAmounts]),
        // Its row goes, and has no line until then.
        ("Extracting", &[JobCircumstance::ToldToStop, JobCircumstance::AsksSomething]),
    ];

    #[test]
    fn a_paused_job_that_says_what_it_would_do_is_said() {
        let texts = planned_texts(&KdeChecks::new());
        let said = format!("{:?}", line_of(&texts, &row("Making folders: 12 of 38"), &[JobCircumstance::StandsStill, JobCircumstance::MakesFolders]));
        assert!(said.contains("“Making folders: {done} of {total}”) is there"), "{said}");
        // What is passed over is as if it were not true.
        assert!(matches!(line_of(&texts, &row("Extracting"), &[JobCircumstance::HasAmounts, JobCircumstance::Stalled]), ComparisonOutcome::Pass(_)));
    }

    /// A field that somebody adds to a plan type is not passed over, and a row for one that has gone is found.
    #[test]
    fn every_kind_of_thing_in_the_plan_has_its_row_and_every_row_its_kind() {
        let texts = planned_texts(&KdeChecks::new()).all();
        let without: Vec<&str> = texts.iter().filter(|text| TABLES.shown_as(text).is_none()).map(|text| text.kind.as_str()).collect();
        assert!(without.is_empty(), "SHOWN_AS has no row for {without:?}: say which role each has in the tree, and when it is there");
        let of_nothing: Vec<&str> = SHOWN_AS.iter().filter(|shown| !texts.iter().any(|text| shown.is_of(text))).map(|shown| shown.kind).collect();
        assert!(of_nothing.is_empty(), "nothing in the plan is a {of_nothing:?} any more");
    }
}
