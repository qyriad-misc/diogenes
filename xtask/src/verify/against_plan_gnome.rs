//! The whole of `plans/gnome/plan.rs` against the running GNOME app: which special cases that takes, and the two runs that go through what the plan has
//! (`against_plan` says how it is compared).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use archiver_definition::ARCHIVER;
use diogenes_plan::gnome::{GnomeActionEffect, GnomeActionGroup, GnomeCatalogAction, GnomeGatheringStep, GnomeHeaderControl, GnomeMenuEntry, GnomePartRealisation, GnomePlan, GnomeShortcutKeys};
use diogenes_ui_model::{EmptyListCase, JobCircumstance};

use super::accessibility::{AccessibleNode, read_applications};
use super::against_plan::{
    ASKED_FOR, AgainstPlan, DesktopTables, DialogsThatCame, InPlaceOf, Nameless, PlaceShown, PlannedCommandText, PlannedText, PlannedTexts, Presence, ReachedByTab, SeenText, ShownAs, Situation, SpecialCase, SpecialCaseKind, SpecialCasesMet, Surface, Sweep, TabStop, Together,
    UnplannedWords, WordPattern, dumps_below, never_caused, rows_of_jobs, sweep_dumps,
};
use super::gnome::{CLOSE_BUTTON, GnomeChecks, accelerator_as_gtk_says_it, label};
use super::job_runs::{ask_helper, make_with_helper};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::{AppSession, SessionRequest};
use super::{BusObject, DesktopChecks, SessionNoise, call, compare_printed, quit, results_in};
use crate::plan::{PlanNode, PlanValue, as_tree, command_with_its_column};
use crate::stage::{StagedProduct, repository_root};

// ---- what the plan does not say -----------------------------------------------

const fn shown(kind: &'static str, roles: &'static [&'static str], when: Presence) -> ShownAs {
    ShownAs { kind, roles, when }
}

const LABEL: &[&str] = &["label"];
const BUTTON: &[&str] = &["button"];

const BY_THE_JOB: Presence = Presence::Perhaps("which buttons a job's row has, and that it is called what it is, goes by whether it has ended and whether a question is set aside (GnomeJobRowPlan)");
const BY_THE_END: Presence = Presence::Perhaps("an end is told by a sentence for each class of things that there was one of (GnomeJobEndingWords)");
const BY_THE_REFUSAL: Presence = Presence::Perhaps("which heading and which lines an alert has follows from what was refused (GnomeRefusalsPlan)");
const BY_WHAT_IS_HIDDEN: Presence = Presence::Perhaps("what is hidden in a name is said only of a name in which something is (GnomeSpelledNamePlan)");
const BY_THE_DOUBT: Presence = Presence::Perhaps("which of the texts for going ahead is put follows from the job's doubt and its numbers (GnomeGoAheadPlan)");

/// The case is data. That each has its own field is not said in a plan, but by a `match` beside it.
const BY_THE_ROWS: &str = "what stands in place of the rows goes by why there are none (GnomeWindowPlan::page_without_rows; StoreView::empty_list_case)";
const DIVIDED: &str = "a heading stands over each part of what a search found that has rows, and over none at the top of a document (GnomeFoundRowsPlan)";

/// What GTK 4.24 and libadwaita 1.10 make of each kind of thing that the plan has.
const SHOWN_AS: &[ShownAs] = &[
    // The window.
    shown("[JobsButton]", &["toggle button"], Presence::When("the button for jobs is there only while there is a row (GnomeHeaderControl::JobsButton)", |now| now.has_jobs)),
    shown("GnomeHeaderItem.tooltip", &["button", "toggle button"], Presence::Always),
    shown("GnomeHeaderControl::ActionButton", &[], Presence::InOtherWords),
    shown("GnomeHeaderControl::SearchToggle.action", &[], Presence::InOtherWords),
    shown("GnomeWindowTitle::OverTheDocument.title", LABEL, Presence::Always),
    shown("GnomeWindowTitle::OverTheDocument.subtitle", LABEL, Presence::Always),
    shown("GnomeMenuItem.command", &["menu item", "check menu item", "radio menu item"], Presence::Always),
    shown("GnomeSubmenuPlan.label", &["menu item"], Presence::Always),
    shown("GnomeColumnChooserPlan.title", LABEL, Presence::Always),
    shown("GnomeColumnChooserPlan.move_up", BUTTON, Presence::Always),
    shown("GnomeColumnChooserPlan.move_down", BUTTON, Presence::Always),
    shown("PlannedColumnMemory.reset", BUTTON, Presence::Always),
    shown("GnomePartRealisation::PathBar.name", &["filler"], Presence::Always),
    shown("GnomePartRealisation::SearchBar.placeholder", &["entry", "text"], Presence::Always),
    shown("GnomeFoundHeadings.near", LABEL, Presence::When(DIVIDED, |now| now.found.contains(&"near"))),
    shown("GnomeFoundHeadings.elsewhere", LABEL, Presence::When(DIVIDED, |now| now.found.contains(&"elsewhere"))),
    shown("GnomeNothingFoundPlan.title", LABEL, Presence::Always),
    shown("GnomeNothingFoundPlan.description", LABEL, Presence::Always),
    shown("GnomePartRealisation::UtilityPane.several_selected", LABEL, Presence::When("the heading of the pane is for several selected things", |now| now.selected > 1)),
    shown("GnomeFactRowPlan.title", &["list item"], Presence::Perhaps("a fact without a value has no row (GnomePartRealisation::PropertyRows). `facts` compares which they are")),
    shown("GnomeColumnPlan.title", &["filler"], Presence::Always),
    shown("GnomeEmptyListPlan.document_is_empty", LABEL, Presence::When(BY_THE_ROWS, |now| now.empty == Some(EmptyListCase::DocumentIsEmpty))),
    shown("GnomeEmptyListPlan.folder_is_empty", LABEL, Presence::When(BY_THE_ROWS, |now| now.empty == Some(EmptyListCase::FolderIsEmpty))),
    shown("GnomeStatusPagePlan.title", LABEL, Presence::Always),
    shown("GnomeStatusPagePlan.description", LABEL, Presence::Always),
    shown("GnomeStatusPageButton.action", BUTTON, Presence::Always),
    shown("GnomeUnreadablePlan.title", LABEL, Presence::Always),
    shown("GnomeUnreadablePlan.incomplete", LABEL, Presence::When("the banner over an archive that was read in part is not there with the page for one of which nothing was (GnomeUnreadablePlan)", |now| now.notices.contains(&"incomplete"))),
    shown("GnomeInDoubtPlan.described_in_more_than_one_way", LABEL, Presence::Always),
    shown("GnomeInDoubtPlan.opened_though_damaged", LABEL, Presence::Always),
    shown("GnomeBannerPlan.message", LABEL, Presence::Always),
    shown("GnomeRowInDoubtPlan.description", &["image", "icon"], Presence::Always),
    shown("GnomeSpelledNamePlan.spoken", &["table row"], BY_WHAT_IS_HIDDEN),
    shown("GnomeSpelledNamePlan.one_space", &["table row"], BY_WHAT_IS_HIDDEN),
    shown("GnomeSpelledNamePlan.several_spaces", &["table row"], BY_WHAT_IS_HIDDEN),
    shown("GnomeSpelledNamePlan.one_character", &["table row"], BY_WHAT_IS_HIDDEN),
    shown("GnomeSpelledNamePlan.several_characters", &["table row"], BY_WHAT_IS_HIDDEN),
    // Dialogs that somebody asks for.
    shown("GnomeShortcutsSection.title", LABEL, Presence::Always),
    shown("GnomeShortcutsItem.title", LABEL, Presence::Always),
    // Beside it, which `has_keys_beside_it` compares.
    shown("GnomeShortcutKeys::OfCommand", &[], Presence::InOtherWords),
    shown("GnomeShortcutsItem.keys", &[], Presence::InOtherWords),
    shown("GnomeFileDialogPlan.title", &["file chooser"], Presence::Always),
    shown("GnomeFileDialogPlan.accept_label", BUTTON, Presence::Always),
    shown("GnomeFileFilter::Documents.label", &["combo box"], Presence::Always),
    shown("GnomeFileFilter::Documents.all_files_label", &["menu item"], Presence::Perhaps("the second filter is in a list that is closed")),
    shown("GnomeSettingsPagePlan.title", &["panel"], Presence::Always),
    shown("GnomeSettingRowPlan.title", &["switch", "combo box"], Presence::Always),
    shown("GnomeSettingsGroupPlan.title", LABEL, Presence::Always),
    shown("GnomeSettingsGroupPlan.description", LABEL, Presence::Always),
    shown("GnomeSettingChoicePlan.label", LABEL, Presence::Perhaps("a row shows the choice that holds, and the others in a list that is closed. `settings` compares which one it is")),
    shown("GnomeSettingsPlan.locked", LABEL, Presence::When("a row says that an administrator has set it only if one has (GnomeSettingsPlan::locked)", |_| false)),
    shown("GnomeSettingsPlan.no_storage", LABEL, Presence::Perhaps("the banner over the settings is there while nothing can be stored (GnomeSettingsPlan::no_storage)")),
    // What a job asks.
    shown("GnomeAlertDialogPlan.heading", LABEL, Presence::Always),
    shown("job_questions.name_taken.dialog.body", LABEL, Presence::Perhaps("after a name that cannot be, the body is what the engine says of it (GnomeNameTakenPlan)")),
    shown("job_questions.name_taken_by_a_folder.dialog.body", LABEL, Presence::Perhaps("after a name that cannot be, the body is what the engine says of it (GnomeNameTakenPlan)")),
    shown("GnomeAlertDialogPlan.body", LABEL, Presence::Always),
    shown("GnomeAlertResponse.label", BUTTON, Presence::Always),
    shown("GnomeNameTakenPlan.about", LABEL, Presence::Always),
    shown("GnomeNameTakenByAFolderPlan.expander", LABEL, Presence::Always),
    shown("GnomeNameTakenPlan.existing", &["list item"], Presence::Always),
    shown("GnomeNameTakenPlan.incoming", &["list item"], Presence::Always),
    shown("GnomeNameTakenPlan.size", LABEL, Presence::Always),
    shown("GnomeNameTakenPlan.modified", LABEL, Presence::Always),
    shown("GnomeNameTakenPlan.for_all", &["check box"], Presence::Always),
    shown("GnomeKeepBothPlan.expander", LABEL, Presence::Always),
    shown("GnomeKeepBothPlan.name", &["text", "entry"], Presence::Perhaps("the field for a new name is in an expander that is closed at first (GnomeKeepBothPlan)")),
    shown("GnomeKeepBothPlan.placeholder", LABEL, Presence::NotInTheTree("GTK tells of an entry's placeholder only if the entry has no name")),
    shown("GnomeKeepBothPlan.response", BUTTON, Presence::Perhaps("while the expander is open, the response that replaces has these words (GnomeKeepBothPlan)")),
    shown("GnomeJobPasswordPlan.body_after_a_wrong_one", LABEL, Presence::Perhaps("a password was tried")),
    shown("GnomeJobPasswordPlan.entry", &["text", "entry", "password text"], Presence::Always),
    shown("GnomeEntryFailedPlan.for_all", &["check box"], Presence::Always),
    shown("GnomeGoAheadPlan.about", LABEL, Presence::Always),
    shown("GnomeGoAheadPlan.body_of_one", LABEL, BY_THE_DOUBT),
    shown("GnomeGoAheadWords.heading", LABEL, BY_THE_DOUBT),
    shown("GnomeGoAheadWords.body", LABEL, BY_THE_DOUBT),
    shown("GnomeGoAheadWords.body_of_one", LABEL, BY_THE_DOUBT),
    // What a job says.
    shown("GnomeJobPresentationPlan.one", LABEL, BY_THE_JOB),
    shown("GnomeJobPresentationPlan.several", LABEL, Presence::InOtherWords),
    shown("GnomeJobPresentationPlan.waiting", LABEL, Presence::InAJobsLine(JobCircumstance::AsksSomething)),
    shown("GnomeJobPlan.activity", &[], Presence::InOtherWords),
    shown("GnomeJobPlan.act", &[], Presence::InOtherWords),
    // The button that goes on with a doubt: `{go_on}` there, which `going_ahead` compares.
    shown("GnomeJobPlan.go_on", &[], Presence::InOtherWords),
    shown("GnomeJobQueuedWords.at_once", LABEL, Presence::InAJobsLine(JobCircumstance::Queued)),
    shown("GnomeJobQueuedWords.same_device", LABEL, Presence::InAJobsLine(JobCircumstance::Queued)),
    shown("GnomeJobQueuedWords.unfinished", LABEL, Presence::InAJobsLine(JobCircumstance::Queued)),
    shown("GnomeJobRowPlan.of_a_known_total", LABEL, Presence::InAJobsLine(JobCircumstance::HasAmounts)),
    shown("GnomeJobRowPlan.of_an_unknown_total", LABEL, Presence::InAJobsLine(JobCircumstance::HasAmounts)),
    shown("GnomeJobRowPlan.making_folders", LABEL, Presence::InAJobsLine(JobCircumstance::MakesFolders)),
    shown("GnomeJobRowPlan.making_folders_of_an_unknown_total", LABEL, Presence::InAJobsLine(JobCircumstance::MakesFolders)),
    shown("GnomeJobRowPlan.cancelling", LABEL, Presence::InAJobsLine(JobCircumstance::ToldToStop)),
    shown("GnomeJobRowPlan.cleaning_up", LABEL, Presence::InAJobsLine(JobCircumstance::CleaningUp)),
    shown("GnomeJobRowPlan.cancel", BUTTON, BY_THE_JOB),
    shown("GnomeJobRowPlan.answer", BUTTON, BY_THE_JOB),
    shown("GnomeJobRowPlan.details", BUTTON, BY_THE_JOB),
    shown("GnomeJobRowPlan.close", BUTTON, BY_THE_JOB),
    shown("GnomeJobEndingWords.completed", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.left_out_one", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.left_out_many", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.left_incomplete_one", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.left_incomplete_many", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.called_otherwise_one", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.called_otherwise_many", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.kept_as_chosen_one", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.kept_as_chosen_many", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.in_place_one", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.in_place_many", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.in_place_some", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.in_place_perhaps", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.cancelled", LABEL, BY_THE_END),
    shown("GnomeJobEndingWords.failed", LABEL, BY_THE_END),
    shown("GnomeJobToastPlan.completed", LABEL, BY_THE_END),
    shown("GnomeJobToastPlan.open_folder", BUTTON, BY_THE_END),
    shown("GnomeJobToastPlan.folder_not_shown", LABEL, Presence::Perhaps("a folder could not be shown, which GTK says after somebody has asked for it (GnomeJobToastPlan)")),
    shown("GnomeJobReportPlan.title", LABEL, Presence::Always),
    shown("GnomeJobReportPlan.subtitle", LABEL, Presence::Always),
    shown("GnomeJobReportPlan.now_called", LABEL, BY_THE_END),
    shown("GnomeJobReportPlan.not_named_one", LABEL, BY_THE_END),
    shown("GnomeJobReportPlan.not_named_many", LABEL, BY_THE_END),
    shown("GnomeLeftoverRowPlan.heading", LABEL, BY_THE_END),
    shown("GnomeLeftoverRowPlan.will_try_again", LABEL, BY_THE_END),
    shown("GnomeLeftoverRowPlan.folder_not_there", LABEL, BY_THE_END),
    shown("GnomeLeftoverRowPlan.given_up", LABEL, BY_THE_END),
    shown("GnomeLeftoverRowPlan.open_folder", BUTTON, BY_THE_END),
    // Shown by the shell. `gnome_jobs` compares what it is sent.
    shown("GnomeJobNotificationPlan.waiting_line", &[], Presence::InOtherWords),
    shown("GnomeJobNotificationPlan.button", &[], Presence::InOtherWords),
    shown("GnomeJobsWindowPlan.title", LABEL, Presence::Always),
    // What was refused.
    shown("GnomeRefusalsPlan.one", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.same_operation", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.settings_not_saved", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.setting_not_written", LABEL, BY_THE_REFUSAL),
    shown("GnomeNoStorageWords.app_is_incomplete", LABEL, Presence::Perhaps("it is in the banner over the settings while nothing can be stored, by the reason (GnomeNoStorageWords)")),
    shown("GnomeNoStorageWords.not_begun", LABEL, Presence::Perhaps("it is in the banner over the settings while nothing can be stored, by the reason (GnomeNoStorageWords)")),
    shown("GnomeNoStorageWords.folder_is_closed", LABEL, Presence::Perhaps("it is in the banner over the settings while nothing can be stored, by the reason (GnomeNoStorageWords)")),
    shown("GnomeRefusalsPlan.other", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.line", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.more", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.mistake", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.not_in_a_folder", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.no_such_destination", LABEL, BY_THE_REFUSAL),
    shown("GnomeRefusalsPlan.close", BUTTON, Presence::Always),
    // The actions themselves: whatever names one has their words.
    shown("GnomeActionPlan.name", &[], Presence::InOtherWords),
    shown("GnomeActionPlan.label", &[], Presence::InOtherWords),
    shown("GnomeCatalogActionPlan.label", &[], Presence::InOtherWords),
];

const PLACES: &[PlaceShown] = &[
    PlaceShown { at: "parts[entry-list]", because: "a list is there while there is a document to list", holds: |now| now.has_document },
    PlaceShown { at: "realised_as.columns[", because: "a page in place of the rows is in place of the titles of the columns too (GnomeNothingFoundPlan, GnomeEmptyListPlan), and there is none if not all was read", holds: |now| matches!(now.empty, None | Some(EmptyListCase::NotAllWasRead)) },
    PlaceShown { at: "].sections[", because: "what is in a submenu is there once that has been opened, in place of the menu it is in (GnomeSubmenuPlan)", holds: |now| now.has_submenu },
    PlaceShown { at: "realised_as.chooser", because: "the dialog for the columns is there when somebody has asked for it (GnomeColumnChooserPlan)", holds: |now| now.chooses_columns },
    PlaceShown { at: "realised_as.column_memory", because: "the dialog for the columns is there when somebody has asked for it (GnomeColumnChooserPlan)", holds: |now| now.chooses_columns },
    PlaceShown { at: "parts[location]", because: "the path stands in place of the title while a document is open (GnomePartRealisation::PathBar)", holds: |now| now.has_document },
    PlaceShown { at: "parts[filter]", because: "the search bar is there once its action or typing has revealed it (GnomePartRealisation::SearchBar)", holds: |now| now.searches },
    PlaceShown { at: "realised_as.nothing_found.", because: BY_THE_ROWS, holds: |now| now.empty == Some(EmptyListCase::NothingFound) },
    PlaceShown { at: "realised_as.nothing_found_in_what_was_read.", because: BY_THE_ROWS, holds: |now| now.empty == Some(EmptyListCase::NothingFoundInWhatWasRead) },
    PlaceShown { at: "parts[details]", because: "the pane is there once somebody has asked for it, and only its toggle's state has that", holds: |now| now.has_pane },
    PlaceShown { at: "parts[unreadable]", because: "its page is for an archive that could not be read, which the store says (GnomeUnreadablePlan)", holds: |now| now.notices.contains(&"unreadable") },
    PlaceShown { at: "parts[in-doubt]", because: "its banner is for an archive that contradicts itself, which the store says (GnomeInDoubtPlan)", holds: |now| now.notices.contains(&"in-doubt") },
];

const INSTEAD: &[InPlaceOf] = &[
    InPlaceOf { kind: "GnomeAlertResponse.label", instead: &["GnomeKeepBothPlan.response"], because: "while the expander is open, the response that replaces has the words of GnomeKeepBothPlan" },
    InPlaceOf { kind: "GnomeAlertDialogPlan.heading", instead: &["GnomeGoAheadWords.heading"], because: "the question whether to go ahead has other words for each doubt (GnomeGoAheadPlan)" },
    InPlaceOf { kind: "GnomeAlertDialogPlan.body", instead: &["GnomeGoAheadWords.body", "GnomeGoAheadWords.body_of_one", "GnomeGoAheadPlan.body_of_one", "GnomeJobPasswordPlan.body_after_a_wrong_one"], because: "a question has another body for each doubt, for one thing, and after a wrong answer" },
];

const fn case(name: &'static str, kind: SpecialCaseKind, because: &'static str, are: fn(&SeenText<'_>) -> bool) -> UnplannedWords {
    UnplannedWords { case: SpecialCase { name, kind, because }, are }
}

fn has_heading(seen: &SeenText<'_>, says: impl Fn(&AccessibleNode) -> bool) -> bool {
    seen.ancestors.iter().any(|ancestor| matches!(ancestor.role.as_str(), "alert" | "dialog" | "grouping") && says(ancestor))
}

/// What is on the screen and not in the plan. The first that fits counts.
const UNPLANNED: &[UnplannedWords] = &[
    case("the app's identity", SpecialCaseKind::WordsOfTheData, "its name, and in the About dialog who made it, are the definition's, to which the plan refers (AppIdentityDeclaration)", |seen| {
        let identity = ARCHIVER.identity;
        seen.node.role == "application" || seen.text == identity.display_name || (has_heading(seen, |dialog| dialog.name == ABOUT) && [identity.version, identity.summary, identity.licence, identity.copyright, identity.website, identity.issue_tracker].contains(&seen.text)) || identity.credits.contains(&seen.text)
    }),
    case("the document's name", SpecialCaseKind::WordsOfTheData, "a window and the first button of its path are titled with the document, and a job's report and the properties have the archive under their title (GnomeWindowTitle::DocumentElseApplication, GnomePartRealisation::PathBar, GnomeJobReportPlan::subtitle)", |seen| {
        (seen.node.role == "frame" && seen.text.ends_with(".zip")) || seen.is_in_named("filler", "Location") || (seen.text.ends_with(".zip") && (seen.is_in_named("dialog", "Details") || seen.is_in_named("dialog", "Properties")))
    }),
    case("cells", SpecialCaseKind::WordsOfTheData, "what the entries of the archive are called, their sizes and times", |seen| (seen.node.role == "table cell" || seen.is_in("table cell")) && seen.is_in("tree table")),
    case("where a find is", SpecialCaseKind::WordsOfTheData, "a row of a search is described by the second line under its name, the folders that it is in or the archive (GnomeFoundPlace::UnderTheName)", |seen| {
        seen.is_description && seen.node.role == "table row" && seen.node.walk().any(|inside| inside.role == "label" && inside.name == seen.text)
    }),
    case("values of facts", SpecialCaseKind::WordsOfTheData, "a fact's value stands under its title, and comes from the archive", |seen| seen.node.role == "label" && seen.ancestors.iter().any(|row| row.role == "list item" && !row.name.is_empty())),
    case("a folder on the disk", SpecialCaseKind::WordsOfTheData, "a leftover is told with the places it is in (GnomeLeftoverRowPlan)", |seen| seen.node.role == "label" && seen.text.starts_with('/')),
    case("rows and cells are named by what is in them", SpecialCaseKind::ToolkitChangesIt, "GTK computes the name of a container from its content, one after the other", |seen| {
        let has_words_itself = |node: &&AccessibleNode| !node.name.is_empty() && node.children.iter().all(|child| child.walk().all(|below| below.name.is_empty()));
        let inside: Vec<&str> = seen.node.walk().skip(1).filter(has_words_itself).map(|node| node.name.as_str()).collect();
        // One alone is what a button says, and is looked at like any other.
        !seen.is_description && matches!(seen.node.role.as_str(), "table row" | "button") && inside.len() > 1 && inside.join(" ") == seen.text
    }),
    case("the button for jobs is described by its rows", SpecialCaseKind::ToolkitChangesIt, "GTK describes a button by the popover it opens, whose rows have one text on the label and on the bar", |seen| {
        let half = seen.text.len() / 2;
        seen.is_description && matches!(seen.node.role.as_str(), "button" | "toggle button") && seen.text.get(half..=half) == Some(" ") && seen.text.get(..half) == seen.text.get(half + 1..)
    }),
    case("keys", SpecialCaseKind::WordsOfTheToolkit, "the dialog of shortcuts has the plan's keys in GTK's words, whole and one by one. That they are the plan's is compared", |seen| seen.node.role == "label" && seen.is_in_named("dialog", "Keyboard Shortcuts") && seen.is_in("list item")),
    case("the search in the dialog of shortcuts", SpecialCaseKind::WordsOfTheToolkit, "libadwaita brings it", |seen| seen.text == "Search shortcuts" && seen.is_in_named("dialog", "Keyboard Shortcuts")),
    case("the rows of the dialog for columns", SpecialCaseKind::OnlyInProse, "there is a row for each column but the first, with a switch called as the column and the same two buttons on each (GnomeColumnChooserPlan). `columns-by-keys` compares which they are", |seen| {
        matches!(seen.node.role.as_str(), "switch" | "button") && seen.is_in_named("dialog", "Visible Columns") && seen.is_in("list item")
    }),
    case("the About dialog", SpecialCaseKind::WordsOfTheToolkit, "libadwaita words the ways to its pages", |seen| matches!(seen.text, "About" | "Report an Issue" | "Credits" | "Legal" | "Details") && (seen.node.role == "dialog" || seen.is_in_named("dialog", ABOUT))),
    case("the desktop portal's file dialog", SpecialCaseKind::WordsOfTheToolkit, "it is another process, to which the app gives a title, a button and filters", |seen| seen.is_in("file chooser")),
    case("a toast's close button", SpecialCaseKind::WordsOfTheToolkit, "libadwaita words it", |seen| seen.node.role == "button" && seen.text == "Dismiss" && seen.ancestors.iter().any(|toast| toast.role == "alert" && toast.name.is_empty())),
    case("the window's own close button", SpecialCaseKind::WordsOfTheToolkit, "libadwaita words it, and gives it its description", |seen| seen.node.role == "button" && (seen.node.name.as_str(), seen.node.description.as_str()) == CLOSE_BUTTON),
];

/// The accessible name of `AdwAboutDialog`.
const ABOUT: &str = "About";

pub(super) const TABLES: DesktopTables = DesktopTables {
    shown_as: SHOWN_AS,
    places: PLACES,
    holds,
    unplanned: UNPLANNED,
    job_line: "job_presentation.row.line.steps",
    job_row: &["job_presentation.one", "job_presentation.waiting", "job_presentation.row"],
    of_the_bar: &[],
    from_the_end: &["end"],
    reworded: &[],
    instead: INSTEAD,
    in_no_order: &["parts"],
    together: Together {
        case: SpecialCase { name: "several texts in one label", kind: SpecialCaseKind::OnlyInProse, because: "a row of a taken name has a line for each fact, an end a sentence for each class, and a doubt which job it is above what it says: the documentation of GnomeNameTakenPlan and GnomeJobEndingWords says so" },
        roles: LABEL,
    },
    nameless: Some(Nameless {
        case: SpecialCase { name: "items of menus have no name", kind: SpecialCaseKind::ToolkitChangesIt, because: "GTK gives them none, so each is known by its access key (docs/research/plan-against-accessibility.md, 1)" },
        roles: &["menu item", "check menu item", "radio menu item"],
    }),
    by_tab: &[
        ReachedByTab { kind: "GnomeHeaderItem.tooltip", passed_by: None },
        ReachedByTab { kind: "GnomeStatusPageButton.action", passed_by: None },
        ReachedByTab {
            kind: "GnomeColumnPlan.title",
passed_by: Some(SpecialCase { name: "Tab passes the titles of the columns by", kind: SpecialCaseKind::ToolkitChangesIt, because: "`GtkColumnView` lets its header have no focus (gtkcolumnview.c). What a click there does, the menu \"Sort\" and the dialog \"Visible Columns\" do by keys (0056)" }),
        },
    ],
    of_the_engine: SpecialCase { name: "what the engine says", kind: SpecialCaseKind::WordsOfTheData, because: "why something failed, and what can be done about it, is written where it fails. The plan says where it stands, and the text has to be in the sources of a crate without widgets" },
    tells_keys: &["menu item", "check menu item", "radio menu item"],
    needs_a_pointer: SpecialCase { name: "how wide a column is", kind: SpecialCaseKind::NeedsAPointer, because: "its edge is dragged, and no key does that in any app that was read (0056 Deferred 3)" },
    one_key: None,
    has_keys_beside_it: &["GnomeShortcutsItem.title"],
    controls: &["button", "toggle button", "check box", "switch", "combo box", "menu item", "check menu item", "radio menu item", "entry", "text", "password text", "link"],
};

fn holds(condition: &PlanValue, now: &Situation) -> bool {
    let width = |node: &PlanNode| match node.field("sp") {
        Some(PlanValue::Literal(sp)) => sp.parse::<u32>().ok(),
        _ => None,
    };
    match condition {
        PlanValue::Word(word) if word == "Always" => true,
        PlanValue::Word(word) if word == "NoDocument" => !now.has_document,
        PlanValue::Word(word) if word == ASKED_FOR => now.every_column,
        PlanValue::Node(node) if node.variant.as_deref() == Some("WindowAtLeast") => width(node).is_some_and(|sp| now.width >= sp),
        PlanValue::Node(node) if node.variant.as_deref() == Some("WindowNarrowerThan") => width(node).is_some_and(|sp| now.width < sp),
        // An observable of the document.
        other => other.as_name().is_some_and(|name| now.notices.contains(&name)),
    }
}

// ---- the plan ------------------------------------------------------------------

fn command_named(node: &PlanNode) -> Option<String> {
    match (node.type_name.as_str(), node.variant.as_deref()) {
        ("GnomeActionName", _) => {
            let PlanValue::Word(group) = node.field("group")? else { return None };
            Some(format!("{}.{}", group.to_lowercase(), node.field("id")?.as_name()?))
        }
        ("GnomeCommand", Some("Action")) => command_named(node.fields.first()?.1.as_node()?),
        ("GnomeCommand", Some("Catalog")) => match &node.fields.first()?.1 {
            PlanValue::Word(action) => Some(action.clone()),
            PlanValue::Node(about_a_list) => command_with_its_column(about_a_list),
            _ => None,
        },
        // No command, but keys that are compared as one's are.
        ("GnomeShortcutKeys", Some("OfTheList")) => {
            let PlanValue::List(keys) = node.field("accelerators")? else { return None };
            Some(keys_of_a_list(keys.first()?.as_name()?))
        }
        _ => None,
    }
}

/// What a list does by keys of its own, as if that were a command: by the first of them.
fn keys_of_a_list(keys: &str) -> String {
    format!("by {keys} in a list")
}

/// A command of the platform's by the name that [`command_named`] reads out of the plan.
fn name_of_catalog(action: GnomeCatalogAction) -> String {
    match action {
        GnomeCatalogAction::SortBy(_, column) => format!("SortBy {}", column.0),
        GnomeCatalogAction::SortDirection(_, direction) => format!("SortDirection {direction:?}"),
        GnomeCatalogAction::ChooseColumns(_) => "ChooseColumns".to_owned(),
        other => format!("{other:?}"),
    }
}

pub(super) fn planned_texts(plan: &GnomePlan) -> PlannedTexts {
    let text = |words, keys: Option<_>| PlannedCommandText {
        words: WordPattern::read(&label(words)),
        access_key: words.access_key,
        keys: keys.and_then(accelerator_as_gtk_says_it),
        // `gtk_accelerator_get_label`, in English.
        keys_in_words: keys.and_then(accelerator_as_gtk_says_it).map(|keys| keys.replace("Control+", "Ctrl+").replace("Enter", "Return")),
    };
    let own = plan.actions.iter().map(|action| (action.name.detailed(), text(&action.label, action.accelerators.first())));
    let catalog = plan.catalog_actions.iter().map(|action| (name_of_catalog(action.action), text(&action.label, action.accelerators.first())));
    let of_a_list = plan.shortcuts_dialog.sections.iter().flat_map(|section| section.items.iter()).filter_map(|item| match &item.keys {
        GnomeShortcutKeys::OfTheList { accelerators, .. } => accelerators.first().map(|keys| (keys_of_a_list(&keys.0), text(&item.title, Some(keys)))),
        GnomeShortcutKeys::OfCommand(_) => None,
    });
    PlannedTexts::new(as_tree(plan), own.chain(catalog).chain(of_a_list).collect(), command_named)
}

/// The dialogs that come by themselves, and by which of their texts each is known. They are looked for in every capture.
const DIALOGS: &[(&[&str], &[&str])] = &[
    (&["job_questions.name_taken"], &["GnomeAlertDialogPlan.heading"]),
    // What is not of a folder is above its buttons as well: the documentation of `GnomeNameTakenByAFolderPlan` says so.
    (
        &[
            "job_questions.name_taken_by_a_folder",
            "job_questions.name_taken.about",
            "job_questions.name_taken.existing",
            "job_questions.name_taken.incoming",
            "job_questions.name_taken.size",
            "job_questions.name_taken.modified",
            "job_questions.name_taken.keep_both.name",
            "job_questions.name_taken.for_all",
        ],
        &["GnomeAlertDialogPlan.heading"],
    ),
    (&["job_questions.password"], &["GnomeAlertDialogPlan.heading"]),
    (&["job_questions.entry_failed"], &["GnomeAlertDialogPlan.heading"]),
    (&["job_questions.go_ahead"], &["GnomeAlertDialogPlan.heading", "GnomeGoAheadWords.heading"]),
    (&["refusals"], &["GnomeRefusalsPlan.one", "GnomeRefusalsPlan.same_operation", "GnomeRefusalsPlan.settings_not_saved", "GnomeRefusalsPlan.other"]),
    (&["job_presentation.toast", "job_presentation.ended", "job_presentation.row.details"], &["GnomeJobToastPlan.completed", "GnomeJobToastPlan.folder_not_shown", "GnomeJobEndingWords.left_out_one", "GnomeJobEndingWords.left_out_many", "GnomeJobEndingWords.left_incomplete_one", "GnomeJobEndingWords.left_incomplete_many", "GnomeJobEndingWords.called_otherwise_one", "GnomeJobEndingWords.called_otherwise_many", "GnomeJobEndingWords.kept_as_chosen_one", "GnomeJobEndingWords.kept_as_chosen_many", "GnomeJobEndingWords.in_place_one", "GnomeJobEndingWords.in_place_many", "GnomeJobEndingWords.in_place_some", "GnomeJobEndingWords.in_place_perhaps"]),
];

/// Those of them that no run brings up. A run that does is told to take its line out, and one that is not here and does not come fails.
const NEVER_BROUGHT_UP: &[(&str, &str)] = &[("job_questions.password", "no run opens an archive whose files want a password before the reader of zip files can decrypt them (roadmap M6)")];

// ---- the runs ------------------------------------------------------------------

const FILES: &[&str] = &["nothing/", "readme.txt", "Work/draft 2.txt", "Work/draft 10.txt"];
/// Opening the list's menu, and then a page in place of the list and the list again, is done by no other run.
const OF_A_MENU_THAT_WAS_READ: &[SessionNoise] = &[SessionNoise {
    holds: "gtk_at_context_set_accessible_role: assertion '!self->realized' failed",
    because: "GTK 4.24.1 says it of its own `GtkPopoverMenu` when a widget that has one gets back into a window, if somebody has read that menu through the accessibility bus before (docs/research/plan-against-accessibility.md)",
}];
const SCENARIOS: [&str; 2] = ["whole-plan", "whole-plan-of-an-archive"];

/// The line of the `at`th job in any of the windows, for one of which the scenario has made this true.
pub(super) fn compare_job_line(checks: &GnomeChecks, windows: &[AccessibleNode], at: usize, job: &'static [JobCircumstance], report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
    let (texts, met) = (planned_texts(checks.plan()), SpecialCasesMet::default());
    let rows: Vec<&AccessibleNode> = windows.iter().flat_map(|window| rows_of_jobs(window, TABLES.of_the_bar)).collect();
    let row = rows.get(at).ok_or_else(|| format!("there should be more than {at} rows of jobs, and there are {}", rows.len()))?;
    report.lines_told.extend(texts.told_of_a_job(TABLES.job_line, job)?);
    Ok(AgainstPlan { texts: &texts, tables: &TABLES, met: &met }.compare_job_row(row, job))
}

/// The whole window as it is now, in this situation.
pub(super) fn compare_the_window(checks: &GnomeChecks, session: &AppSession, scenario: &'static str, capture: &str, now: &Situation, report: &mut VerifyReport) {
    let (texts, met) = (planned_texts(checks.plan()), SpecialCasesMet::default());
    let run = WholePlanRun { checks, session, against: &AgainstPlan { texts: &texts, tables: &TABLES, met: &met }, scenario };
    let now = Situation { width: checks.window().default_width, ..now.clone() };
    run.compare(report, capture, run.of_the_window(), the_window, &now);
}

/// Of why a list has no rows, that for which the plan has a page.
fn told_without_rows(plan: &GnomePlan) -> Vec<EmptyListCase> {
    EmptyListCase::ALL.iter().copied().filter(|case| plan.windows.iter().any(|window| window.page_without_rows(*case).is_some_and(|page| page.told().is_some()))).collect()
}

/// Goes through what the plan has, and then through what every run has shown since `since`.
pub(super) fn compare_whole_plan(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, since: SystemTime, report: &mut VerifyReport) {
    let (texts, met) = (planned_texts(checks.plan()), SpecialCasesMet::default());
    let against = AgainstPlan { texts: &texts, tables: &TABLES, met: &met };

    let scratch = std::env::temp_dir().join(format!("diogenes-verify-whole-plan-{}", std::process::id()));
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
                if has_document { run.of_an_archive(report) } else { run.of_nothing(report) }
                report.compared(scenario, "quitting", quit(&mut session, checks));
                report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), OF_A_MENU_THAT_WAS_READ].concat()));
                session.stop();
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    sweep(&against, &told_without_rows(checks.plan()), captures, since, report);
    report.special_cases = met.table(&TABLES);
}

/// The second half alone, on what an earlier run has left.
pub(super) fn look_again(checks: &GnomeChecks, captures: &Path, report: &mut VerifyReport) {
    let (texts, met) = (planned_texts(checks.plan()), SpecialCasesMet::default());
    sweep(&AgainstPlan { texts: &texts, tables: &TABLES, met: &met }, &told_without_rows(checks.plan()), captures, SystemTime::UNIX_EPOCH, report);
    report.special_cases = met.table(&TABLES);
}

/// Every capture: is what is there planned, and is each dialog that came the whole of the one planned?
fn sweep(against: &AgainstPlan<'_>, cases: &[EmptyListCase], captures: &Path, since: SystemTime, report: &mut VerifyReport) {
    let below = dumps_below(captures, Some(since), &[]);
    let mut sweep = Sweep::new(against);
    let looked = sweep_dumps(&mut sweep, captures, &below.dumps);
    report.compared("every run", "words that nobody planned", below.judged(looked.map(|()| sweep.made_up())));
    report.compared("every run", "the dialogs that came", dialogs_that_came(against, captures, &below.dumps));
    report.never_seen = sweep.never_seen();
    report.never_caused = never_caused(against, cases, report);
}

fn dialogs_that_came(against: &AgainstPlan<'_>, captures: &Path, dumps: &[(PathBuf, String)]) -> Result<ComparisonOutcome, String> {
    let planned: Vec<(&'static str, Vec<PlannedText>, &[&str])> = DIALOGS.iter().map(|(places, known_by)| (places[0], places.iter().flat_map(|at| against.texts.under(at)).collect(), *known_by)).collect();
    let mut came = DialogsThatCame::default();
    for (path, text) in dumps {
        let capture = path.strip_prefix(captures).unwrap_or(path).with_extension("").display().to_string();
        for application in read_applications(text)?.iter().filter(|application| !application.name.starts_with("xdg-desktop-portal")) {
            for dialog in application.walk().filter(|node| node.role == "alert" && node.is_showing()) {
                let is_known_by = |text: &PlannedText| dialog.walk().any(|node| node.role == "label" && text.words.is_among(&node.name, &against.texts.known));
                match planned.iter().find(|(_, texts, known_by)| texts.iter().any(|text| known_by.contains(&text.kind.as_str()) && is_known_by(text))) {
                    // A dialog that asks something may take no answer at first.
                    Some((at, planned, _)) => came.hold(against, at, planned, dialog, &capture),
                    None => came.differs(format!("an alert “{}” came, and no dialog of the plan has its heading", dialog.name), &capture),
                }
            }
        }
    }
    came.judged(&planned.iter().map(|(at, ..)| *at).collect::<Vec<_>>(), NEVER_BROUGHT_UP)
}

#[derive(Debug, Clone, Copy)]
struct WholePlanRun<'a> {
    checks: &'a GnomeChecks,
    session: &'a AppSession,
    against: &'a AgainstPlan<'a>,
    scenario: &'static str,
}

type RootOf = fn(&[AccessibleNode]) -> Option<&AccessibleNode>;

fn the_window(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    applications.iter().flat_map(|application| &application.children).find(|window| window.role == "frame")
}

fn the_menu(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    applications.iter().find_map(|application| application.find(|node| node.role == "menu" && node.is_showing()))
}

fn the_dialog(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    applications.iter().find_map(|application| application.find(|node| node.role == "dialog" && node.is_showing()))
}

fn the_file_chooser(applications: &[AccessibleNode]) -> Option<&AccessibleNode> {
    applications.iter().find_map(|application| application.find(|node| node.role == "file chooser" && node.is_showing()))
}

impl WholePlanRun<'_> {
    fn window_at(&self) -> String {
        format!("windows[{}]", self.checks.window().scene.0)
    }

    fn now(&self, has_document: bool) -> Situation {
        Situation { has_document, width: self.checks.window().default_width, ..Situation::default() }
    }

    /// The window without its menus, which are surfaces of their own.
    fn of_the_window(&self) -> Vec<PlannedText> {
        self.against.texts.under(&self.window_at()).into_iter().filter(|text| !text.at.contains("_menu.")).collect()
    }

    fn compare(&self, report: &mut VerifyReport, capture: &str, planned: Vec<PlannedText>, root: RootOf, situation: &Situation) {
        let subject = format!("the whole of it ({capture})");
        report.lists_without_rows.extend(situation.empty.map(|case| format!("{case:?}")));
        report.compared(self.scenario, subject, self.outcome(capture, planned, root, situation));
    }

    /// Looked at again for as long as it differs: what a gesture asks for is seen some frames later.
    fn outcome(&self, capture: &str, planned: Vec<PlannedText>, root: RootOf, situation: &Situation) -> Result<ComparisonOutcome, String> {
        if planned.is_empty() {
            return Err("the plan has nothing there".to_owned());
        }
        let mut outcome = ComparisonOutcome::NotChecked(String::new());
        for _ in 0..4 {
            self.session.capture_everything(&format!("{capture}.png"), &format!("{capture}.txt"))?;
            let applications = read_applications(&self.session.read_capture(&format!("{capture}.txt"))?)?;
            let Some(root) = root(&applications) else {
                outcome = ComparisonOutcome::Differs(vec!["it did not come".to_owned()]);
                continue;
            };
            outcome = self.against.compare_surface(&Surface { planned: planned.clone(), root, is_hidden: false, situation, enabled: &self.enabled_now()? });
            if matches!(outcome, ComparisonOutcome::Pass(_)) {
                break;
            }
        }
        Ok(outcome)
    }

    /// Of each action whether it can be invoked, by the name in the plan's own words: `app.open`, `NewWindow`.
    fn enabled_now(&self) -> Result<BTreeMap<String, bool>, String> {
        let mut enabled = BTreeMap::new();
        for group in [GnomeActionGroup::App, GnomeActionGroup::Win] {
            let object = BusObject { bus_name: ARCHIVER.identity.id, path: &self.checks.path_of(group), interface: "org.gtk.Actions" };
            let (described,): (BTreeMap<String, (bool, serde_json::Value, serde_json::Value)>,) = results_in(&call(self.session, object, "DescribeAll", &[])?)?;
            let prefix = format!("{group:?}").to_lowercase();
            enabled.extend(described.into_iter().map(|(name, (is_enabled, ..))| (format!("{prefix}.{name}"), is_enabled)));
        }
        for action in &*self.checks.plan().catalog_actions {
            let exported_as = format!("{}.{}", format!("{:?}", action.group).to_lowercase(), action.name);
            if let Some(is_enabled) = enabled.get(&exported_as).copied() {
                enabled.insert(name_of_catalog(action.action), is_enabled);
            }
        }
        Ok(enabled)
    }

    fn keys(&self, steps: &[&str]) -> Result<(), String> {
        self.session.press_keys(steps)
    }

    /// Does something that has to have been done for what follows to say anything.
    fn done(&self, report: &mut VerifyReport, what: &'static str, done: Result<(), String>) -> bool {
        done.map_err(|problem| report.compared(self.scenario, what, Err(problem))).is_ok()
    }

    fn primary_menu(&self, report: &mut VerifyReport, now: &Situation) {
        let bar = &self.checks.window().header_bar;
        let button = bar.start.iter().chain(&*bar.end).find(|item| item.control == GnomeHeaderControl::PrimaryMenuButton).map(|item| label(&item.tooltip)).unwrap_or_default();
        if self.done(report, "opening the primary menu", self.session.press("toggle button", &button)) {
            self.compare(report, "primary-menu", self.against.texts.under(&format!("{}.primary_menu", self.window_at())), the_menu, now);
            self.done(report, "closing the primary menu", self.keys(&["Escape", "wait:300"]));
        }
        // One in which nothing can be used does not open (GnomeSubmenuPlan::label), and each is about a list. `list-that-cannot-be` presses it.
        if !now.has_document {
            return;
        }
        // The keyboard is on the first item, and a submenu is opened by its letter.
        let submenus = self.checks.window().primary_menu.iter().flat_map(|menu| menu.sections.iter()).flat_map(|section| section.items.iter());
        for submenu in submenus.filter_map(|entry| if let GnomeMenuEntry::Submenu(submenu) = entry { Some(submenu) } else { None }) {
            let Some(letter) = submenu.label.access_key else { continue };
            if self.done(report, "opening a submenu", self.keys(&["F10", "wait:500", &letter.to_string(), "wait:500"])) {
                let within: Vec<PlannedText> = self.against.texts.under(&format!("{}.primary_menu", self.window_at())).into_iter()
                    // GTK has what opened it at its top, as the way back.
                    .filter(|text| text.at.contains("].sections[") || text.kind == "GnomeSubmenuPlan.label")
                    .collect();
                self.compare(report, &format!("submenu-{}", label(&submenu.label).to_lowercase()), within, the_menu, &Situation { has_submenu: true, ..now.clone() });
                self.done(report, "closing a submenu", self.keys(&["Escape", "wait:300", "Escape", "wait:300"]));
            }
        }
    }

    /// Everything that an action or a command of the platform's presents, and that can be asked for now.
    fn what_is_presented(&self, report: &mut VerifyReport, now: &Situation, group: GnomeActionGroup) {
        let plan = self.checks.plan();
        let own = plan.actions.iter().filter(|action| action.name.group == group).filter_map(|action| {
            let at = match action.effect {
                GnomeActionEffect::PresentPreferencesDialog => "settings".to_owned(),
                GnomeActionEffect::PresentWindow(scene) => format!("windows[{}]", scene.0),
                _ => return None,
            };
            Some((action.name.id.0, at))
        });
        let shortcuts = plan.catalog_actions.iter().filter(|action| action.group == group && action.action == GnomeCatalogAction::KeyboardShortcuts).map(|action| (&*action.name, "shortcuts_dialog".to_owned()));
        for (name, at) in own.chain(shortcuts).collect::<Vec<_>>() {
            if self.done(report, "asking for a dialog", self.checks.activate_named(self.session, group, name)) {
                self.compare(report, name, self.against.texts.under(&at), the_dialog, now);
                self.done(report, "closing a dialog", self.keys(&["Escape", "wait:500"]));
            }
        }
        // The plan has nothing of what is in it, but the definition has: looked through for made-up words with every other capture.
        for about in plan.actions.iter().filter(|action| action.name.group == group && action.effect == GnomeActionEffect::PresentAboutDialog) {
            let shown = self.checks.activate(self.session, about.name).and_then(|()| self.session.capture_again("about.png", "about.txt"));
            self.done(report, "asking for the About dialog", shown);
            self.done(report, "closing the About dialog", self.keys(&["Escape", "wait:500"]));
        }
    }

    /// The dialogs in which something is chosen, of the actions that can be invoked now.
    fn what_is_asked(&self, report: &mut VerifyReport, now: &Situation) {
        let plan = self.checks.plan();
        for gathering in &*plan.gathering {
            let Some(action) = plan.actions.iter().find(|action| action.name.id == gathering.action) else { continue };
            let is_enabled = self.enabled_now().map(|enabled| enabled.get(&action.name.detailed()) == Some(&true));
            if is_enabled != Ok(true) || !matches!(gathering.steps.first(), Some(GnomeGatheringStep::FileDialog(_))) {
                continue;
            }
            if self.done(report, "asking for a file", self.checks.activate(self.session, action.name)) {
                let capture = format!("asks-{}", action.name.id.0);
                // Of its steps, of which it has one: each is called by what is in it, and not by a number.
                self.compare(report, &capture, self.against.texts.under(&format!("gathering[{}].steps", action.name.id.0)), the_file_chooser, now);
                self.done(report, "closing the file dialog", self.keys(&["Escape", "wait:800"]));
            }
        }
    }

    fn of_nothing(&self, report: &mut VerifyReport) {
        let now = self.now(false);
        self.compare(report, "window", self.of_the_window(), the_window, &now);
        report.compared(self.scenario, "what Tab reaches", self.reached_by_keys(&now));
        self.primary_menu(report, &now);
        self.what_is_presented(report, &now, GnomeActionGroup::App);
        self.what_is_asked(report, &now);
    }

    fn of_an_archive(&self, report: &mut VerifyReport) {
        let now = self.now(true);
        self.compare(report, "window", self.of_the_window(), the_window, &now);

        let context_menu = |report: &mut VerifyReport, capture: &str, now: &Situation| {
            if self.done(report, "opening the list's menu", self.keys(&["Menu", "wait:500"])) {
                let planned = self.against.texts.all().into_iter().filter(|text| text.at.contains(".context_menu.")).collect();
                self.compare(report, capture, planned, the_menu, now);
                self.done(report, "closing the list's menu", self.keys(&["Escape", "wait:300"]));
            }
        };
        // A file: the folders stand before it.
        if self.done(report, "selecting a row", self.keys(&["End", "wait:300"])) {
            let now = Situation { selected: 1, ..now.clone() };
            context_menu(report, "menu-of-a-row", &now);
            self.what_is_asked(report, &now);
        }

        if self.done(report, "asking for the pane", self.checks.activate_named(self.session, GnomeActionGroup::Win, &self.catalog(GnomeCatalogAction::ToggleUtilityPane))) {
            self.compare(report, "pane-of-a-row", self.of_the_window(), the_window, &Situation { selected: 1, has_pane: true, ..now.clone() });
            if self.done(report, "selecting everything", self.keys(&["Ctrl+a", "wait:300"])) {
                self.compare(report, "pane-of-several", self.of_the_window(), the_window, &Situation { selected: 3, has_pane: true, ..now.clone() });
            }
            self.done(report, "putting the pane away", self.checks.activate_named(self.session, GnomeActionGroup::Win, &self.catalog(GnomeCatalogAction::ToggleUtilityPane)));
        }

        // Into the first folder, which has nothing in it, and out again.
        if self.done(report, "going into an empty folder", self.keys(&["Home", "wait:200", "Return", "wait:500"])) {
            self.compare(report, "empty-folder", self.of_the_window(), the_window, &Situation { empty: Some(EmptyListCase::FolderIsEmpty), ..now.clone() });
            self.done(report, "leaving it", self.keys(&["Alt+Up", "wait:500"]));
        }

        self.every_column(report, &now);

        if self.done(report, "searching", self.keys(&["Ctrl+f", "wait:500", "type:read", "wait:500"])) {
            self.compare(report, "searching", self.of_the_window(), the_window, &Situation { searches: true, ..now.clone() });
        }
        if self.done(report, "searching for what is not there", self.keys(&["type:qqq", "wait:800"])) {
            self.compare(report, "nothing-found", self.of_the_window(), the_window, &Situation { searches: true, empty: Some(EmptyListCase::NothingFound), ..now.clone() });
            self.done(report, "leaving the search", self.keys(&["Escape", "wait:300", "Escape", "wait:300"]));
        }
        // In a folder, the second, what is found there comes first, and its menu has the way to where it is.
        let found = Situation { searches: true, found: &["near", "elsewhere"], ..now.clone() };
        if self.done(report, "searching in a folder", self.keys(&["Home", "wait:200", "Down", "wait:200", "Return", "wait:500", "type:t", "wait:800"])) {
            self.compare(report, "found-in-parts", self.of_the_window(), the_window, &found);
            if self.done(report, "going to what was found first", self.keys(&["Down", "wait:300"])) {
                context_menu(report, "menu-of-a-find", &Situation { selected: 1, ..found.clone() });
            }
            self.done(report, "leaving the search and the folder", self.keys(&["Escape", "wait:500", "Alt+Up", "wait:500"]));
        }
        if self.done(report, "asking for the dialog for columns", self.checks.activate_named(self.session, GnomeActionGroup::Win, &self.catalog_of(|action| matches!(action, GnomeCatalogAction::ChooseColumns(_))))) {
            let within: Vec<PlannedText> = self.of_the_window().into_iter().filter(|text| text.at.contains("realised_as.chooser") || text.at.contains("realised_as.column_memory")).collect();
            self.compare(report, "visible-columns", within, the_dialog, &Situation { chooses_columns: true, ..now.clone() });
            self.done(report, "closing the dialog for columns", self.keys(&["Escape", "wait:500"]));
        }
        // These leave the keyboard elsewhere than in the list.
        self.primary_menu(report, &now);
        self.what_is_presented(report, &now, GnomeActionGroup::Win);
        report.compared(self.scenario, "what Tab reaches", self.reached_by_keys(&now));
    }

    fn catalog(&self, wanted: GnomeCatalogAction) -> String {
        self.catalog_of(|action| action == wanted)
    }

    fn catalog_of(&self, is_wanted: impl Fn(GnomeCatalogAction) -> bool) -> String {
        self.checks.plan().catalog_actions.iter().find(|action| is_wanted(action.action)).map(|action| action.name.to_string()).unwrap_or_default()
    }

    fn reached_by_keys(&self, now: &Situation) -> Result<ComparisonOutcome, String> {
        let walk = repository_root().join("xtask/src/verify/tab-walk.py");
        let printed = self.session.ask(&["python3", &walk.to_string_lossy()])?;
        super::keep(self.session, "tab-stops.json", &printed)?;
        let stops: Vec<TabStop> = serde_json::from_str(&printed).map_err(|error| format!("tab-walk.py printed something else than it should: {error}"))?;
        Ok(self.against.compare_tab_stops(&self.of_the_window(), now, &self.enabled_now()?, &stops))
    }

    /// Those that are not there at first are asked for by the action that the header's menu has for each.
    fn every_column(&self, report: &mut VerifyReport, now: &Situation) {
        let views = self.checks.window().parts.iter().filter_map(|part| if let GnomePartRealisation::ColumnView(view) = &part.realised_as { Some(view) } else { None });
        let asked_for: Vec<String> = views.flat_map(|view| &*view.columns).filter(|column| !column.initially_visible).map(|column| format!("columns.{}", column.column.0)).collect();
        let turn = || asked_for.iter().try_for_each(|action| ask_helper(self.session, &["act", "tree table", action]).map(drop));
        if self.done(report, "asking for every column", turn()) {
            self.compare(report, "every-column", self.of_the_window(), the_window, &Situation { every_column: true, ..now.clone() });
            self.done(report, "putting them away", turn());
        }
    }
}

#[cfg(test)]
mod tests {
    use diogenes_plan::PlanLabel;

    use super::super::accessibility::read_dump;
    use super::*;

    // The captures that the tests of `gnome` have, too.
    const EMPTY: &str = include_str!("seen/gnome-empty.txt");
    const ARCHIVE: &str = include_str!("seen/gnome-archive.txt");

    fn plan() -> GnomePlan {
        GnomeChecks::new().plan().clone()
    }

    /// The window in the dump against its piece of `plan`, and every word in it against all of that.
    fn compared(plan: &GnomePlan, dump: &str, has_document: bool, disabled: &[&str]) -> [ComparisonOutcome; 2] {
        let (texts, met) = (planned_texts(plan), SpecialCasesMet::default());
        let against = AgainstPlan { texts: &texts, tables: &TABLES, met: &met };
        let tree = read_dump(dump).unwrap();
        let planned = texts.under("windows[browser]").into_iter().filter(|text| !text.at.contains("_menu.")).collect();
        let enabled = plan.actions.iter().map(|action| action.name.detailed()).map(|name| (name.clone(), !disabled.contains(&name.as_str()))).collect();
        let situation = Situation { has_document, width: 890, ..Situation::default() };
        let surface = against.compare_surface(&Surface { planned, root: &tree.children[0], is_hidden: false, situation: &situation, enabled: &enabled });
        let mut sweep = Sweep::new(&against);
        sweep.look_at("a dump", &[tree]);
        [surface, sweep.made_up()]
    }

    fn said(outcomes: &[ComparisonOutcome; 2]) -> String {
        format!("{outcomes:?}")
    }

    const WITHOUT_A_DOCUMENT: &[&str] = &["win.extract-all", "win.find"];

    #[test]
    fn the_real_windows_are_what_the_plan_has() {
        for outcomes in [compared(&plan(), EMPTY, false, WITHOUT_A_DOCUMENT), compared(&plan(), ARCHIVE, true, &[])] {
            assert!(outcomes.iter().all(|outcome| matches!(outcome, ComparisonOutcome::Pass(_))), "{outcomes:?}");
        }
    }

    #[test]
    fn other_words_in_the_plan_are_said() {
        let mut plan = plan();
        plan.windows.to_mut()[0].header_bar.start.to_mut()[0].tooltip = PlanLabel::platform("Unlock");
        let said = said(&compared(&plan, ARCHIVE, true, &[]));
        assert!(said.contains("start[app.open].tooltip`: a button or toggle button “Unlock”; the tree has nothing that says so"), "{said}");
        assert!(said.contains("there is a button “Open”, which this piece of the plan does not have"), "{said}");
    }

    #[test]
    fn a_node_without_a_control_and_a_control_without_a_node_are_said() {
        let without = ARCHIVE.replace("toggle button \"Search\"", "panel");
        let said_without = said(&compared(&plan(), &without, true, &[]));
        assert!(said_without.contains("header_bar.end[win.find].tooltip`: a button or toggle button “Search”"), "{said_without}");

        let mut fewer = plan();
        fewer.windows.to_mut()[0].header_bar.start.to_mut().remove(1);
        assert!(said(&compared(&fewer, ARCHIVE, true, &[])).contains("there is a button “Extract All”, which this piece of the plan does not have"));
    }

    #[test]
    fn words_that_a_realiser_made_up_are_said_wherever_they_are() {
        let label = EMPTY.replace("label \"Open an archive to see what is in it\"", "label \"Drop something here\"");
        assert!(said(&compared(&plan(), &label, false, WITHOUT_A_DOCUMENT)).contains("a label says “Drop something here”, which neither the plan nor a special case has"));
        let hint = ARCHIVE.replace("button \"Open\" [", "button \"Open\" desc='Find an archive' [");
        assert!(said(&compared(&plan(), &hint, true, &[])).contains("a button says “Find an archive”"));
    }

    #[test]
    fn a_control_that_is_enabled_otherwise_than_its_action_is_said() {
        let insensitive = ARCHIVE.replace("button \"Open\" [focusable]", "button \"Open\" [focusable,insensitive]");
        assert!(said(&compared(&plan(), &insensitive, true, &[])).contains("`app.open` can be invoked at this moment, and its button"));
        assert!(said(&compared(&plan(), ARCHIVE, true, &["app.open"])).contains("`app.open` cannot be invoked at this moment, and its button"));
        // This one is to go, and has not.
        assert!(said(&compared(&plan(), ARCHIVE, true, &["win.extract-all"])).contains("should not be at this moment"));
    }

    #[test]
    fn two_that_have_changed_places_are_said() {
        let mut plan = plan();
        plan.windows.to_mut()[0].header_bar.start.to_mut().reverse();
        assert!(said(&compared(&plan, ARCHIVE, true, &[])).contains("the other way round"));
    }

    /// The question about a folder of the name, as GTK puts it in the tree.
    const ASKS: &str = r#"# application "me.qyriad.Diogenes" pid=1 toolkit=GTK
application "me.qyriad.Diogenes"
  frame "a.zip"
    alert "“one.bin” Is a Folder" [showing]
      label "“one.bin” Is a Folder" @0,0 10x10
      label "Extracting “a.zip”⏎⏎A folder with this name is already in “work”. It stays as it is." @0,0 10x10
      button "Cancel" [focusable] @0,0 10x10
      button "Skip" [focusable] @0,0 10x10
      button "Keep Both" [focusable] @0,0 10x10
      label "Choose a Name" @0,0 10x10
      list item "Already There" [focusable] @0,0 10x10
        label "Last modified: today" @0,0 10x10
      list item "New" [focusable] @0,0 10x10
        label "Size: 1.0 MB⏎Last modified: today" @0,0 10x10
      check box "Apply to everything whose name is taken" [focusable] @0,0 10x10
"#;

    fn dialogs_in(dumps: &[&str]) -> Result<ComparisonOutcome, String> {
        let texts = planned_texts(&plan());
        let against = AgainstPlan { texts: &texts, tables: &TABLES, met: &SpecialCasesMet::default() };
        let dumps: Vec<_> = dumps.iter().map(|dump| (PathBuf::from("/a/question.txt"), (*dump).to_owned())).collect();
        dialogs_that_came(&against, Path::new("/a"), &dumps)
    }

    #[test]
    fn dialogs_that_did_not_come_are_not_agreed_with() {
        let none = dialogs_in(&[EMPTY]).unwrap_err();
        assert!(none.contains("`job_questions.name_taken`") && none.contains("those that came are as planned: none"), "{none}");
        assert!(!none.contains("password"), "of that it is known: {none}");
        // One is not all.
        let one = dialogs_in(&[ASKS]);
        assert!(one.as_ref().is_err_and(|one| one.contains("`refusals`") && one.contains("`job_questions.name_taken_by_a_folder` 1 times")), "{one:?}");
        let other = dialogs_in(&[&ASKS.replace("Is a Folder", "Is a Rabbit")]);
        assert!(matches!(&other, Ok(ComparisonOutcome::Differs(found)) if found[0].contains("no dialog of the plan has its heading")), "{other:?}");
    }

    #[test]
    fn a_dialog_that_comes_after_all_is_taken_off_the_list() {
        let mut came = DialogsThatCame::default();
        came.came.insert("a", 1);
        let judged = came.judged(&["a"], &[("a", "it cannot")]);
        assert!(matches!(&judged, Ok(ComparisonOutcome::Differs(found)) if found[0].contains("take it out")), "{judged:?}");
        assert!(matches!(DialogsThatCame::default().judged(&["a"], &[("a", "it cannot")]), Ok(ComparisonOutcome::Pass(said)) if said.contains("because it cannot")));
    }

    /// All of these may be absent, each for its own reason. If all of them are, nobody has compared anything.
    #[test]
    fn a_surface_of_which_nothing_was_found_does_not_agree() {
        let texts = planned_texts(&plan());
        let met = SpecialCasesMet::default();
        let against = AgainstPlan { texts: &texts, tables: &TABLES, met: &met };
        let planned: Vec<PlannedText> = texts.all().into_iter().filter(|text| TABLES.shown_as(text).is_some_and(|shown| matches!(shown.when, Presence::Perhaps(_)))).collect();
        assert!(planned.len() > 10);
        let tree = read_dump("application \"a\"\n  frame \"a\"\n    panel \"\"\n").unwrap();
        let (situation, enabled) = (Situation::default(), BTreeMap::new());
        let outcome = against.compare_surface(&Surface { planned, root: &tree.children[0], is_hidden: false, situation: &situation, enabled: &enabled });
        assert!(matches!(outcome, ComparisonOutcome::NotChecked(_)), "{outcome:?}");
    }

    /// The row of a job in the popover, from a capture of `job-makes-many-folders`, with this line.
    fn row(line: Option<&str>) -> AccessibleNode {
        let mut dump = vec![
            "# application \"diogenes\" pid=1 toolkit=GTK 4.24.1".to_owned(),
            "application \"diogenes\" {Application}".to_owned(),
            "  frame \"backup.zip\" @0,0 890x550".to_owned(),
            "    panel @615,83 284x56".to_owned(),
            "      panel @615,83 238x56".to_owned(),
            "        label \"Extracting “backup.zip”\" {Hypertext,Text} @615,83 238x18".to_owned(),
            "        progress bar \"Extracting “backup.zip”\" {Value} @615,107 238x8".to_owned(),
        ];
        dump.extend(line.map(|line| format!("        label \"{line}\" {{Hypertext,Text}} @615,121 238x18")));
        dump.push("      button \"Cancel\" desc='Extracting “backup.zip”' [focused,focusable] (click) @865,94 34x34".to_owned());
        let tree = read_dump(&dump.join("\n")).unwrap();
        rows_of_jobs(&tree, TABLES.of_the_bar)[0].clone()
    }

    fn line_of(texts: &PlannedTexts, row: &AccessibleNode, job: &'static [JobCircumstance]) -> ComparisonOutcome {
        AgainstPlan { texts, tables: &TABLES, met: &SpecialCasesMet::default() }.compare_job_row(row, job)
    }

    /// 0054 section 9, 4. The plan in the application is another one than the plan that is compared, so it is seen.
    #[test]
    fn a_step_that_is_taken_out_of_a_copy_of_the_plan_is_said() {
        for (says, job) in LINES {
            let texts = planned_texts(&plan());
            let row = row(Some(says));
            assert!(matches!(line_of(&texts, &row, job), ComparisonOutcome::Pass(_)), "{says:?}: {:?}", line_of(&texts, &row, job));

            let mut fewer = planned_texts(&plan());
            let told_by = format!("{:?}", job[0]);
            fewer.plan.list_mut(TABLES.job_line).unwrap().retain(|step| step.as_node().unwrap().field("circumstance") != Some(&PlanValue::Word(told_by.clone())));
            assert!(matches!(line_of(&fewer, &row, job), ComparisonOutcome::Differs(_)), "without `{told_by}` in its order the plan does not tell “{says:?}”");
        }
    }

    /// Each with what is true of its job besides, beginning with what the line tells.
    const LINES: &[(&str, &[JobCircumstance])] = &[
        ("Cleaning up…", &[JobCircumstance::CleaningUp, JobCircumstance::ToldToStop, JobCircumstance::HasAmounts]),
        ("Cancelling…", &[JobCircumstance::ToldToStop, JobCircumstance::HasAmounts]),
        ("Waiting for an answer", &[JobCircumstance::AsksSomething, JobCircumstance::StandsStill, JobCircumstance::HasAmounts]),
        ("Waiting for another task on the same disk", &[JobCircumstance::Queued]),
        ("Making folders: 29783 of 150000", &[JobCircumstance::MakesFolders, JobCircumstance::HasAmounts]),
        ("17.8 MB of 201.0 MB", &[JobCircumstance::HasAmounts, JobCircumstance::Stalled]),
    ];

    #[test]
    fn a_line_that_the_plan_tells_otherwise_or_not_at_all_is_said() {
        let texts = planned_texts(&plan());
        let differences = |line: Option<&str>, job| match line_of(&texts, &row(line), job) {
            ComparisonOutcome::Differs(differences) => differences.join("; "),
            other => panic!("{line:?} of {job:?}: {other:?}"),
        };
        // What stands there is another line of the plan's, which comes later.
        let another = differences(Some("17.8 MB of 201.0 MB"), &[JobCircumstance::HasAmounts, JobCircumstance::AsksSomething]);
        assert!(another.contains("tells `AsksSomething`: “Waiting for an answer”; the row has nothing that says so") && another.contains("of_an_unknown_total` (“{done}”) is there"), "{another}");
        // None is there, and one is told.
        assert!(differences(None, &[JobCircumstance::HasAmounts]).contains("tells `HasAmounts`: “{done} of {total}” or “{done}”; the row has nothing"));
        // One is there, and none is told.
        assert!(differences(Some("Cancelling…"), &[JobCircumstance::Stalled]).contains("“Cancelling…”) is there"));
    }

    /// A field that somebody adds to a plan type is not passed over, and a row for one that has gone is found.
    #[test]
    fn every_kind_of_thing_in_the_plan_has_its_row_and_every_row_its_kind() {
        let texts = planned_texts(&plan()).all();
        let without: Vec<&str> = texts.iter().filter(|text| TABLES.shown_as(text).is_none()).map(|text| text.kind.as_str()).collect();
        assert!(without.is_empty(), "SHOWN_AS has no row for {without:?}: say which role each has in the tree, and when it is there");
        let of_nothing: Vec<&str> = SHOWN_AS.iter().filter(|shown| !texts.iter().any(|text| shown.is_of(text))).map(|shown| shown.kind).collect();
        assert!(of_nothing.is_empty(), "nothing in the plan is a {of_nothing:?} any more");
    }
}
