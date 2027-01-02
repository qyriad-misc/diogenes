//! Runs of the GNOME app in which somebody finds their way in a list: into a folder and out of it, by keys alone and through the path;
//! narrowing it, by typing a capital; and a notice that comes under their pointer (0043 section 5; 0047 items 1, 7, 9).

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ARCHIVER;
use diogenes_plan::gnome::{GnomeActionEffect, GnomeCatalogAction, GnomeFirstFind, GnomeFoundRowsPlan, GnomeHeaderControl, GnomeMenuEntry, GnomePartRealisation, GnomeColumnViewPlan, GnomeNothingFoundPlan};
use diogenes_plan::{PlanArgument, render_message};
use diogenes_ui_model::EmptyListCase;

use super::accessibility::AccessibleNode;
use super::against_plan::Situation;
use super::gnome::GnomeChecks;
use super::gnome_jobs::{is_shown, words};
use super::job_runs::{PATIENCE, ask_helper, make_with_helper, wait_until, windows, with_session_on};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::screenshot::Screenshot;
use super::session::{AppSession, SessionRequest};
use super::{BusObject, DesktopChecks, SessionNoise, call, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

/// `Work/` is a folder that no entry stands for, and "nothing/" one with nothing in it.
const FILES: &[&str] = &["nothing/", "readme.txt", "Work/draft 2.txt", "Work/draft 10.txt", "Work/Letters/reply.txt"];
/// Folders stand first until somebody sets it (0019 D17).
const AT_FIRST: &[&str] = &["nothing", "Work", "readme.txt"];
const IN_WORK: &[&str] = &["Letters", "draft 2.txt", "draft 10.txt"];

pub(super) fn compare_lists(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = std::env::temp_dir().join(format!("diogenes-verify-lists-{}", std::process::id()));
    let made = |scenario: &str, files: &[&str]| -> Result<PathBuf, String> {
        let folder = scratch.join(scenario);
        std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join("papers.zip");
        make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], files].concat())?;
        Ok(archive)
    };

    let scenario = "list-in-folders";
    with_session_on(made(scenario, FILES), None, checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), |session, report| {
        report.compared(scenario, "into folders and out of them by keys", in_and_out(checks, session));
        report.compared(scenario, "out of a folder through the path", through_the_path(session));
        report.compared(scenario, "typing a capital narrows the list", narrowed(checks, session));
        report.compared(scenario, "a header sorts what is left", sorted(checks, session));
        report.compared(scenario, "a search shows the whole archive, what is near first", from_everywhere(checks, session));
        report.compared(scenario, "out of a search to where something is", to_a_find(checks, session));
        report.compared(scenario, "the first find is selected", the_first_find(checks, session));
        report.compared(scenario, "a column is put away", a_column_goes(checks, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let scenario = "list-of-nothing";
    with_session_on(made(scenario, &[]), None, checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), |session, report| {
        report.compared(scenario, "the page of an archive with nothing in it", an_empty_archive(checks, session));
        let now = Situation { has_document: true, empty: Some(EmptyListCase::DocumentIsEmpty), ..Situation::default() };
        checks.compare_the_window(session, scenario, "whole", &now, report);
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "list-that-cannot-be";
    let no_archive = scratch.join(scenario).join("notes.zip");
    let made = std::fs::create_dir_all(scratch.join(scenario)).and_then(|()| std::fs::write(&no_archive, "This is no archive.\n")).map_err(|error| format!("{}: {error}", no_archive.display()));
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![no_archive], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
    match made.and_then(|()| AppSession::start(&request).map_err(|failure| failure.to_string())) {
        Ok(mut session) => {
            report.compared(scenario, "what is about a list", nothing_to_search_or_sort(checks, &session));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[NO_ARCHIVE]].concat()));
            session.stop();
        }
        Err(problem) => report.compared(scenario, "everything", Err(problem)),
    }

    super::gnome_unreachable::compare_unreachable(checks, staged, captures, settle_seconds, report);
    super::gnome_facts::compare_facts(checks, staged, captures, settle_seconds, report);
    super::gnome_columns::compare_columns(checks, staged, captures, settle_seconds, report);
    super::gnome_settings::compare_settings(checks, staged, captures, settle_seconds, report);
    compare_late_notice(checks, staged, &captures.join("notice-comes-late"), settle_seconds, &scratch, report);
    let _ = std::fs::remove_dir_all(&scratch);
}

pub(super) fn planned_list(checks: &GnomeChecks) -> Result<&GnomeColumnViewPlan, String> {
    let parts = checks.window().parts.iter();
    parts.filter_map(|part| if let GnomePartRealisation::ColumnView(view) = &part.realised_as { Some(view) } else { None }).next().ok_or_else(|| "the plan has no list".to_owned())
}

fn planned_page(checks: &GnomeChecks) -> Result<&GnomeNothingFoundPlan, String> {
    let parts = checks.window().parts.iter();
    parts.filter_map(|part| if let GnomePartRealisation::SearchBar { nothing_found, .. } = &part.realised_as { Some(nothing_found) } else { None }).next().ok_or_else(|| "the plan has no search bar".to_owned())
}

/// The rows of the list that is shown, in their order.
pub(super) fn rows(shown: &[AccessibleNode]) -> Vec<String> {
    let table = shown.iter().find_map(|window| window.find(|node| node.role == "tree table" && node.is_showing()));
    let list = table.and_then(|table| table.children.iter().find(|child| child.role == "list"));
    list.into_iter().flat_map(|list| &list.children).filter(|row| row.role == "table row").map(|row| row.name.clone()).collect()
}

fn selected_rows(shown: &[AccessibleNode]) -> Vec<String> {
    shown.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "table row" && node.is_showing() && node.has_state("selected")).map(|node| node.name.clone()).collect()
}

/// The rows as a screen reader has them: "draft 2.txt: Work/".
fn described_rows(shown: &[AccessibleNode]) -> Vec<String> {
    let table = shown.iter().find_map(|window| window.find(|node| node.role == "tree table" && node.is_showing()));
    let list = table.and_then(|table| table.children.iter().find(|child| child.role == "list"));
    list.into_iter().flat_map(|list| &list.children).filter(|row| row.role == "table row").map(|row| format!("{}: {}", row.name, row.description)).collect()
}

/// What stands over the parts of the list.
fn headings(shown: &[AccessibleNode]) -> Vec<String> {
    let table = shown.iter().find_map(|window| window.find(|node| node.role == "tree table" && node.is_showing()));
    let list = table.and_then(|table| table.children.iter().find(|child| child.role == "list"));
    list.into_iter().flat_map(|list| &list.children).filter(|row| row.role == "row header" && row.is_showing()).map(|row| row.name.clone()).collect()
}

/// The titles of its columns.
pub(super) fn titles(shown: &[AccessibleNode]) -> Vec<String> {
    let table = shown.iter().find_map(|window| window.find(|node| node.role == "tree table" && node.is_showing()));
    let header = table.and_then(|table| table.children.iter().find(|row| row.role == "table row"));
    header.into_iter().flat_map(|header| &header.children).map(|cell| cell.name.clone()).collect()
}

/// What GTK makes of a widget with the role `navigation`.
pub(super) const PATH: &str = "filler";

/// The buttons of the path.
fn path(shown: &[AccessibleNode], bar: &str) -> Vec<String> {
    let path = shown.iter().find_map(|window| window.find(|node| node.role == PATH && node.name == bar && node.is_showing()));
    path.into_iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "button").map(|node| node.name.clone()).collect()
}

fn location(checks: &GnomeChecks) -> Result<String, String> {
    let parts = checks.window().parts.iter();
    parts.filter_map(|part| if let GnomePartRealisation::PathBar { name } = &part.realised_as { Some(words(name)) } else { None }).next().ok_or_else(|| "the plan has no path".to_owned())
}

/// What is shown is looked for until it is there: the rows come a turn after the gesture.
pub(super) fn expect(differences: &mut Vec<String>, session: &AppSession, capture: &str, what: &str, wanted: &[&str], found: impl Fn(&[AccessibleNode]) -> Vec<String>) -> Result<(), String> {
    let mut last = Vec::new();
    for _ in 0..5 {
        last = found(&windows(session, capture)?);
        if last == wanted {
            return Ok(());
        }
    }
    let wanted: Vec<String> = wanted.iter().map(|name| (*name).to_owned()).collect();
    differences.push(format!("{what} should be {}, and is {} ({capture}.png)", quoted_list(&wanted), quoted_list(&last)));
    Ok(())
}

fn in_and_out(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (list, bar) = (planned_list(checks)?, location(checks)?);
    let mut differences = Vec::new();
    expect(&mut differences, session, "at-first", "the list", AT_FIRST, rows)?;

    session.press_keys(&["Home", "Down", "wait:200", "Return"])?;
    expect(&mut differences, session, "in-a-folder", "the list in “Work”", IN_WORK, rows)?;
    expect(&mut differences, session, "in-a-folder", "the path", &["papers.zip", "Work"], |shown| path(shown, &bar))?;

    // Nothing leads into the empty one but a key, and out of it neither.
    session.press_keys(&["Alt+Up", "wait:500", "Home", "wait:200", "Return"])?;
    let empty = words(list.empty.folder_is_empty.told().ok_or("the plan has no page for an empty folder")?);
    if !wait_until(|| windows(session, "empty-folder").is_ok_and(|shown| is_shown(&shown, &empty) && rows(&shown).is_empty())) {
        differences.push(format!("a folder with nothing in it does not say “{empty}” (empty-folder.png)"));
    }
    session.press_keys(&["Alt+Up", "wait:500", "Return"])?;
    if !wait_until(|| windows(session, "empty-again").is_ok_and(|shown| is_shown(&shown, &empty))) {
        differences.push("out of the empty folder the keyboard is not on it, so Return does not lead back (empty-again.png)".to_owned());
    }
    session.press_keys(&["Alt+Up", "wait:500"])?;
    Ok(ComparisonOutcome::of(differences, || format!("Return leads into “Work” and into a folder that says “{empty}”, Alt+Up out of each and onto it")))
}

fn through_the_path(session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    session.press_keys(&["Home", "Down", "wait:200", "Return", "wait:500", "Home", "wait:200", "Return", "wait:500"])?;
    expect(&mut differences, session, "two-folders-down", "the list", &["reply.txt"], rows)?;
    session.press("button", "papers.zip")?;
    expect(&mut differences, session, "back-at-the-top", "the list", AT_FIRST, rows)?;
    // The button that was pressed is another one now, and the keyboard is where one came from.
    session.press_keys(&["Return", "wait:500"])?;
    expect(&mut differences, session, "by-return-again", "the list", IN_WORK, rows)?;
    session.press_keys(&["Alt+Up", "wait:500"])?;
    Ok(ComparisonOutcome::of(differences, || "two folders down, the first button leads to the top, and the keyboard is on the folder one was in".to_owned()))
}

fn narrowed(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    let page = planned_page(checks)?;
    let says = [words(&page.title), render_message(&page.description, ARCHIVER.messages)];
    // In the list and not in the entry: typing opens it. All of it is typed before the entry has been drawn, which it is here for the first time.
    // "d" alone would find something.
    session.press_keys(&["at-once:draftz", "wait:500"])?;
    if !wait_until(|| windows(session, "typed-at-once").is_ok_and(|shown| says.iter().all(|says| is_shown(&shown, says)))) {
        differences.push("of “draftz”, typed at once, not every letter is in the entry (typed-at-once.png)".to_owned());
    }
    session.press_keys(&["Escape", "wait:500"])?;
    // Wherever it is: "Work" does not stand for what is in it (0061 section 2).
    session.press_keys(&["Shift+D", "Shift+R", "Shift+A", "wait:500"])?;
    expect(&mut differences, session, "typed", "what “DRA” finds", &["draft 2.txt", "draft 10.txt"], rows)?;
    expect(&mut differences, session, "typed", "the headings at the top of the archive", &[], headings)?;
    session.press_keys(&["Escape", "wait:500", "Home", "Down", "wait:200", "Return", "wait:500", "Shift+D", "Shift+R", "Shift+A", "wait:500"])?;
    expect(&mut differences, session, "found-in-a-folder", "what it finds in “Work”", &["draft 2.txt", "draft 10.txt"], rows)?;

    session.press_keys(&["Ctrl+f", "wait:300", "End", "z", "z", "wait:500"])?;
    if !wait_until(|| windows(session, "nothing-found").is_ok_and(|shown| says.iter().all(|says| is_shown(&shown, says)))) {
        differences.push(format!("where nothing is found it does not say {} (nothing-found.png)", quoted_list(&says)));
    }
    // What is typed still goes into the entry.
    session.press_keys(&["wait:300", "Escape", "wait:500"])?;
    expect(&mut differences, session, "after-escape", "the list after Escape", IN_WORK, rows)?;
    // And with the keyboard among what was found, where Down has put it.
    session.press_keys(&["Shift+D", "Shift+R", "Shift+A", "wait:500", "Down", "wait:200"])?;
    expect(&mut differences, session, "found-and-in-the-list", "what “DRA” finds there", &["draft 2.txt", "draft 10.txt"], rows)?;
    session.press_keys(&["Escape", "wait:500"])?;
    expect(&mut differences, session, "after-escape-in-the-list", "the list after Escape in it", IN_WORK, rows)?;
    session.press_keys(&["Shift+D", "Shift+R", "Shift+A", "wait:500"])?;
    expect(&mut differences, session, "typed-again", "what “DRA” finds there", &["draft 2.txt", "draft 10.txt"], rows)?;
    Ok(ComparisonOutcome::of(differences, || "“DRA” finds “draft 2.txt” and “draft 10.txt” wherever one is, “DRAzz” has a page that says it finds nothing, and Escape gives the list back, from the entry and from the list".to_owned()))
}

/// While the filter of [`narrowed`] is on.
fn sorted(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let list = planned_list(checks)?;
    let name = words(&list.columns.iter().find(|column| column.shows_icon).ok_or("the plan has no column with the icon")?.title);
    let shown = windows(session, "before-the-sort")?;
    let header = shown.iter().find_map(|window| window.find(|node| node.role == "label" && node.name == name && node.is_showing())).and_then(|node| node.extents).ok_or("the list has no header")?;
    click(session, header.x + 5, header.y + header.height / 2)?;
    let mut differences = Vec::new();
    expect(&mut differences, session, "sorted", "what is left", &["draft 10.txt", "draft 2.txt"], rows)?;
    click(session, header.x + 5, header.y + header.height / 2)?;
    expect(&mut differences, session, "sorted-again", "what is left after another click", &["draft 2.txt", "draft 10.txt"], rows)?;
    session.press_keys(&["Escape"])?;
    Ok(ComparisonOutcome::of(differences, || format!("a click on “{name}” turns them round, and another one back")))
}

fn planned_finds(checks: &GnomeChecks) -> Result<&GnomeFoundRowsPlan, String> {
    let parts = checks.window().parts.iter();
    parts.filter_map(|part| if let GnomePartRealisation::SearchBar { found, .. } = &part.realised_as { Some(found) } else { None }).next().ok_or_else(|| "the plan has no search bar".to_owned())
}

/// The name of what goes from something found to where it is. That a row's menu has it, `against_plan_gnome` compares.
fn find_action(checks: &GnomeChecks) -> Result<String, String> {
    let planned = checks.plan().catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::OpenItemLocation).ok_or("the plan has no way from a find to where it is")?;
    Ok(planned.name.to_string())
}

/// In "Work", without a search.
fn from_everywhere(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    let found = planned_finds(checks)?;
    let worded = |message: &diogenes_plan::PlanMessage| render_message(message, ARCHIVER.messages).replace(&PlanArgument::Folder.to_string(), "Work").replace(&PlanArgument::Document.to_string(), "papers.zip");
    let (near, elsewhere) = (worded(&found.headings.near), worded(&found.headings.elsewhere));
    let location = find_action(checks)?;

    session.press_keys(&["r", "wait:700"])?;
    // A folder is found by its own name. What is at the top says so with the archive's name.
    let wanted = ["draft 2.txt: Work/", "draft 10.txt: Work/", "Letters: Work/", "reply.txt: Work/Letters/", "readme.txt: papers.zip", "Work: papers.zip"];
    expect(&mut differences, session, "from-everywhere", "what “r” finds in “Work”", &wanted, described_rows)?;
    expect(&mut differences, session, "from-everywhere", "the headings", &[&near, &elsewhere], headings)?;
    session.press_keys(&["e", "wait:700"])?;
    expect(&mut differences, session, "with-another-letter", "what “re” finds there", &["reply.txt: Work/Letters/", "readme.txt: papers.zip"], described_rows)?;
    session.press_keys(&["a", "wait:700"])?;
    expect(&mut differences, session, "only-elsewhere", "the headings of “rea”", &[&elsewhere], headings)?;

    // Of several nobody can say where they are.
    session.press_keys(&["Escape", "wait:500", "r", "wait:700", "Down", "wait:200", "Ctrl+a", "wait:300"])?;
    if checks.can_be_used(session)?.get(&location) != Some(&false) {
        differences.push(format!("with everything selected `win.{location}` can be used"));
    }
    session.press_keys(&["Home", "wait:300"])?;
    if checks.can_be_used(session)?.get(&location) != Some(&true) {
        differences.push(format!("with one row selected `win.{location}` cannot be used"));
    }
    session.press_keys(&["Escape", "wait:500"])?;
    expect(&mut differences, session, "in-one-folder-again", "the list after Escape", IN_WORK, rows)?;
    Ok(ComparisonOutcome::of(differences, || format!("“r” finds four in “Work” and below it, “{near}”, and then two, “{elsewhere}”, and each says where it is")))
}

/// In "Work" again. Whoever goes somewhere has ended the search, and its bar is closed.
fn to_a_find(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let bar = location(checks)?;
    let action = find_action(checks)?;
    let mut differences = Vec::new();
    let is_searching = |shown: &[AccessibleNode]| shown.iter().any(|window| window.find(|node| matches!(node.role.as_str(), "entry" | "text") && node.is_showing()).is_some());
    let mut arrives = |capture: &str, how: &str, list: &[&str], way: &[&str]| -> Result<(), String> {
        expect(&mut differences, session, capture, &format!("the list {how}"), list, rows)?;
        expect(&mut differences, session, capture, &format!("the path {how}"), way, |shown| path(shown, &bar))?;
        if is_searching(&windows(session, capture)?) {
            differences.push(format!("{how} the search is still open ({capture}.png)"));
        }
        Ok(())
    };
    session.press_keys(&["type:reply", "wait:700", "Ctrl+Alt+O", "wait:700"])?;
    arrives("where-it-is", "after the way to “reply.txt”", &["reply.txt"], &["papers.zip", "Work", "Letters"])?;
    session.press_keys(&["type:work", "wait:700", "Return", "wait:700"])?;
    arrives("into-a-find", "after Return on “Work”", IN_WORK, &["papers.zip", "Work"])?;
    session.press_keys(&["type:read", "wait:700"])?;
    // The last button is of the folder that one is in, and what is shown is not that folder.
    session.press("button", "Work")?;
    arrives("here-again", "after the last button of the path", IN_WORK, &["papers.zip", "Work"])?;
    session.press_keys(&["type:read", "wait:700", "Alt+Up", "wait:700"])?;
    arrives("up-from-a-search", "after Alt+Up", AT_FIRST, &["papers.zip"])?;
    if checks.can_be_used(session)?.get(&action) != Some(&false) {
        differences.push(format!("without a search `win.{action}` can be used"));
    }
    Ok(ComparisonOutcome::of(differences, || "a file leads to its folder, a folder that was found into itself, and the path and Alt+Up out of the search, whose bar is closed each time".to_owned()))
}

/// At the top, without a search. What is found first is selected while the keyboard is in the entry (0073).
fn the_first_find(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    if planned_finds(checks)?.first_find != GnomeFirstFind::IsSelectedUntilSomebodyChooses {
        return Err("the plan selects nothing, and this compares what comes of it if it does".to_owned());
    }
    let bar = location(checks)?;
    let mut differences = Vec::new();
    session.press_keys(&["type:draft", "wait:700"])?;
    expect(&mut differences, session, "first-find", "what is selected after “draft”", &["draft 2.txt"], selected_rows)?;
    // The keyboard goes there, and then on from there.
    session.press_keys(&["Down", "wait:300"])?;
    expect(&mut differences, session, "down-to-the-first", "what is selected after Down", &["draft 2.txt"], selected_rows)?;
    session.press_keys(&["Shift+Down", "wait:300"])?;
    expect(&mut differences, session, "on-from-the-first", "what is selected after Down and Shift+Down", &["draft 2.txt", "draft 10.txt"], selected_rows)?;
    session.press_keys(&["Escape", "wait:500"])?;

    // “o” finds the folder “nothing” first. Return is there before what “ork” finds, and is meant for that.
    session.press_keys(&["Alt+Up", "wait:500", "type:o", "wait:700"])?;
    expect(&mut differences, session, "before-the-rest-is-typed", "what is selected after “o”", &["nothing"], selected_rows)?;
    session.press_keys(&["Ctrl+a", "at-once:work+Return", "wait:900"])?;
    expect(&mut differences, session, "return-before-the-finds", "the list after “work” and Return at once", IN_WORK, rows)?;
    expect(&mut differences, session, "return-before-the-finds", "the path after them", &["papers.zip", "Work"], |shown| path(shown, &bar))?;

    session.press_keys(&["Alt+Up", "wait:500", "type:o", "wait:700", "Ctrl+a", "at-once:reply+Ctrl+Alt+O", "wait:900"])?;
    expect(&mut differences, session, "way-before-the-finds", "the path after “reply” and the way to it at once", &["papers.zip", "Work", "Letters"], |shown| path(shown, &bar))?;
    session.press_keys(&["Alt+Up", "wait:300", "Alt+Up", "wait:500"])?;
    Ok(ComparisonOutcome::of(differences, || "“draft” selects the first of two, Down and Shift+Down go on from it, and Return and Ctrl+Alt+O typed with the text act on what that text finds".to_owned()))
}

/// By the action that the header's menu has for it, as a person's click there comes to.
fn a_column_goes(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let list = planned_list(checks)?;
    let planned: Vec<_> = list.columns.iter().filter(|column| column.initially_visible).collect();
    let goes = planned.last().filter(|column| !column.shows_icon).ok_or("the plan shows no column but the name")?;
    let stay: Vec<String> = planned.iter().filter(|column| column.column != goes.column).map(|column| words(&column.title)).collect();
    let mut differences = Vec::new();
    act_on(session, "tree table", &format!("columns.{}", goes.column.0))?;
    expect(&mut differences, session, "a-column-less", "the columns", &stay.iter().map(String::as_str).collect::<Vec<_>>(), titles)?;
    act_on(session, "tree table", &format!("columns.{}", goes.column.0))?;
    let all: Vec<String> = planned.iter().map(|column| words(&column.title)).collect();
    expect(&mut differences, session, "all-columns", "the columns", &all.iter().map(String::as_str).collect::<Vec<_>>(), titles)?;
    Ok(ComparisonOutcome::of(differences, || format!("“{}”, which is there from the start, goes and comes back", words(&goes.title))))
}

fn an_empty_archive(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let title = words(planned_list(checks)?.empty.document_is_empty.told().ok_or("the plan has no page for an empty archive")?);
    let differences = if wait_until(|| windows(session, "empty").is_ok_and(|shown| is_shown(&shown, &title))) { Vec::new() } else { vec![format!("it does not say “{title}” (empty.png)")] };
    Ok(ComparisonOutcome::of(differences, || format!("it says “{title}”")))
}

const NO_ARCHIVE: SessionNoise = SessionNoise { holds: "says it is not a format it reads", because: "the log has why each archive was refused" };

/// Where there is a page in place of the list nothing can be searched, sorted or put away, and nobody is offered that.
fn nothing_to_search_or_sort(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    let is_about_a_list = |action: GnomeCatalogAction| matches!(action, GnomeCatalogAction::SortBy(..) | GnomeCatalogAction::SortDirection(..) | GnomeCatalogAction::ChooseColumns(_));
    let plan = checks.plan();
    let searches = plan.actions.iter().filter(|action| matches!(action.effect, GnomeActionEffect::RevealSearch(_))).map(|action| action.name.id.0);
    let of_the_list = plan.catalog_actions.iter().filter(|action| is_about_a_list(action.action)).map(|action| &*action.name);
    let can_be_used = checks.can_be_used(session)?;
    let names: Vec<&str> = searches.chain(of_the_list).collect();
    differences.extend(names.iter().filter(|name| can_be_used.get(**name) != Some(&false)).map(|name| format!("`win.{name}` can be used")));

    let button = checks.window().header_bar.end.iter().find(|item| matches!(item.control, GnomeHeaderControl::SearchToggle { .. })).map(|item| words(&item.tooltip)).ok_or("the plan has no button for the search")?;
    session.press_keys(&["Ctrl+f", "wait:500"])?;
    let shown = windows(session, "searching")?;
    if shown.iter().any(|window| window.find(|node| node.is_showing() && (node.name == button || node.role == "entry" || node.role == "text")).is_some()) {
        differences.push(format!("“{button}” or an entry for it is there (searching.png)"));
    }
    // By its letter, as `against_plan_gnome` opens it elsewhere.
    let submenus = checks.window().primary_menu.iter().flat_map(|menu| menu.sections.iter()).flat_map(|section| section.items.iter());
    let sorting = submenus.filter_map(|entry| if let GnomeMenuEntry::Submenu(submenu) = entry { Some(submenu) } else { None }).next().ok_or("the plan has no submenu")?;
    session.press_keys(&["F10", "wait:500", &super::gnome_jobs::key_of(&sorting.label)?, "wait:500"])?;
    if windows(session, "submenu")?.iter().any(|window| window.find(|node| node.role == "radio menu item" && node.is_showing()).is_some()) {
        differences.push(format!("“{}” opens, and nothing in it can be used (submenu.png)", words(&sorting.label)));
    }
    session.press_keys(&["Escape", "wait:300"])?;
    Ok(ComparisonOutcome::of(differences, || format!("none of {} commands about a list can be used, no key and no button opens a search, and “{}” does not open", names.len(), words(&sorting.label))))
}

// ---- a notice under a pointer --------------------------------------------------------

/// Where the pointer rests: on a row in the middle, however the window of the plan's size stands on the output of 1280 × 800.
const POINTER: (i32, i32) = (640, 420);
/// So many that the comparison of their headers takes longer than it takes to look.
const ENTRIES: &str = "200000";

const THE_DOUBT: SessionNoise = SessionNoise { holds: "compared entries' own headers with the archive's index", because: "which entries differ is for the log, in full" };

/// The app starts with nothing open, so that the pointer is there first. Then the archive is opened, whose worker goes on in small steps
/// until there are rows, and stands still while they are looked at. That it describes one file in two ways is found last.
fn compare_late_notice(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let scenario = "notice-comes-late";
    let archive = scratch.join("late.zip");
    if let Err(problem) = make_with_helper(&["archive-in-doubt", &archive.to_string_lossy(), ENTRIES]) {
        return report.compared(scenario, "everything", Err(problem));
    }
    println!("run: {} (with nothing to open, and then {})", staged.program().display(), archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: Vec::new(), captures: captures.to_owned(), settle_seconds, worker: None, instead: None };
    match AppSession::start(&request) {
        Ok(mut session) => {
            report.compared(scenario, "the row under the pointer", comes_under_the_pointer(checks, &session, &archive));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[THE_DOUBT]].concat()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
}

fn comes_under_the_pointer(checks: &GnomeChecks, session: &AppSession, archive: &Path) -> Result<ComparisonOutcome, String> {
    let (x, y) = POINTER;
    let pointer = repository_root().join("tools/headless/pointer.py");
    let rests = format!("wait:{}", 2 * PATIENCE.as_millis());
    session.ask_for_its_lifetime(&["python3", &pointer.to_string_lossy(), &format!("move:{x},{y}"), &rests])?;
    std::thread::sleep(Duration::from_secs(2));

    let object = format!("/{}", ARCHIVER.identity.id.replace('.', "/"));
    let app = BusObject { bus_name: ARCHIVER.identity.id, path: &object, interface: "org.freedesktop.Application" };
    call(session, app, "Open", &["asa{sv}", "1", &format!("file://{}", archive.display()), "0"])?;
    let worker = ask_helper(session, &["hold-now"])?;
    let worker = worker.trim();
    let notice = checks.words_of_doubt()?.described_in_more_than_one_way;
    let mut there_are_rows = false;
    for _ in 0..60 {
        let shown = windows(session, "before")?;
        if is_shown(&shown, &notice) {
            ask_helper(session, &["go", worker])?;
            return Err("the notice came with the first rows, so nothing can be said of what it does to them: make the archive larger".to_owned());
        }
        there_are_rows = !rows(&shown).is_empty();
        if there_are_rows {
            break;
        }
        ask_helper(session, &["step", "100", worker])?;
    }
    ask_helper(session, &["go", worker])?;
    if !there_are_rows {
        return Err("no rows came".to_owned());
    }
    if !wait_until(|| windows(session, "after").is_ok_and(|shown| is_shown(&shown, &notice))) {
        return Ok(ComparisonOutcome::Differs(vec![format!("“{notice}” never came")]));
    }
    // Pictures, since GTK tells the accessibility tree of each row where it would be if nothing were scrolled.
    let (before, after) = (Screenshot::read(&session.capture("before.png"))?, Screenshot::read(&session.capture("after.png"))?);
    let is_the_same = before.is_the_same_across(&after, y - 10, y + 10).ok_or("the pictures are not of one size")?;
    let mut differences = Vec::new();
    if !is_the_same {
        differences.push(format!("the notice came, and there is another row under the pointer, at {y} of before.png and after.png"));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{notice}” came over a list on which the pointer rested, and the row under it is still there")))
}

fn click(session: &AppSession, x: i32, y: i32) -> Result<(), String> {
    let pointer = repository_root().join("tools/headless/pointer.py");
    let (left, top) = window_on_screen(session)?;
    session.ask(&["python3", &pointer.to_string_lossy(), &format!("click:{},{}", left + x, top + y), "wait:500"]).map(drop)
}

/// Where the app's window is on the output: what the accessibility tree says is of the window.
fn window_on_screen(session: &AppSession) -> Result<(i32, i32), String> {
    let tree = session.ask(&["swaymsg", "-t", "get_tree"])?;
    let tree: serde_json::Value = serde_json::from_str(&tree).map_err(|error| format!("swaymsg: {error}"))?;
    fn focused(node: &serde_json::Value) -> Option<&serde_json::Value> {
        if node["focused"] == true && node["pid"].is_number() {
            return Some(node);
        }
        ["nodes", "floating_nodes"].iter().filter_map(|children| node[children].as_array()).flatten().find_map(focused)
    }
    let place = focused(&tree).map(|window| &window["rect"]).ok_or("sway has no window with the focus")?;
    let at = |edge: &str| place[edge].as_i64().and_then(|at| i32::try_from(at).ok()).ok_or("sway does not say where the window is");
    Ok((at("x")?, at("y")?))
}

/// Does the action of that name on the first thing of that role.
fn act_on(session: &AppSession, role: &str, action: &str) -> Result<(), String> {
    ask_helper(session, &["act", role, action]).map(drop)
}
