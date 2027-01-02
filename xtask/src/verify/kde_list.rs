//! Runs of the KDE app in which somebody finds their way in a list: opening folders by keys, narrowing it with a capital, choosing
//! columns with the pointer; and a notice that comes under their pointer (0047 items 1, 7, 9).

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ARCHIVER;
use diogenes_plan::kde::{KdeActionEffect, KdeActionMaker, KdePartRealisation, KdePlan, KdeStandardAction, KdeTreeViewPlan};
use diogenes_plan::{PlanArgument, render_message};
use diogenes_ui_model::EmptyListCase;

use super::accessibility::AccessibleNode;
use super::against_plan::Situation;
use super::job_runs::{PATIENCE, ask_helper, make_with_helper, wait_until, windows, windows_with_all_rows, with_session_on};
use super::kde::{KdeChecks, label};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::screenshot::Screenshot;
use super::session::{AppSession, SCREENSHOT, SessionRequest};
use super::{BusObject, DesktopChecks, SessionNoise, call, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

/// `Work/` is a folder that no entry stands for, and "nothing/" one with nothing in it.
const FILES: &[&str] = &["nothing/", "readme.txt", "Work/draft 2.txt", "Work/draft 10.txt", "Work/Letters/reply.txt"];
/// Folders stand first until somebody sets it (0019 D17).
const AT_FIRST: &[&str] = &["nothing", "Work", "readme.txt"];
/// `KStandardAction::Find`, unless the person has others.
const KEYS_OF_FIND: &str = "Ctrl+f";

pub(super) fn compare_lists(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-lists-{}", std::process::id()));
    let made = |scenario: &str, files: &[&str]| -> Result<PathBuf, String> {
        let folder = scratch.join(scenario);
        std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join("papers.zip");
        make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], files].concat())?;
        Ok(archive)
    };

    let scenario = "list-in-folders";
    with_session_on(made(scenario, FILES), None, checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), |session, report| {
        report.compared(scenario, "a search by keys alone", searched(checks, session));
        report.compared(scenario, "folders by keys", folders(session));
        report.compared(scenario, "columns by the menu of the header", columns(checks, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let scenario = "list-of-nothing";
    with_session_on(made(scenario, &[]), None, checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), |session, report| {
        report.compared(scenario, "what an archive with nothing in it says", planned_list(checks).and_then(|list| Ok(says(session, "empty", &label(&list.empty.document_is_empty.told().ok_or("the plan has no words for an empty archive")?.text)))));
        let now = Situation { has_document: true, empty: Some(EmptyListCase::DocumentIsEmpty), ..Situation::default() };
        checks.compare_the_window(session, scenario, "whole", &now, report);
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let scenario = "list-forty-levels";
    let notes: Vec<String> = (0..LEVELS).map(way_to_the_note_of).collect();
    with_session_on(made(scenario, &notes.iter().map(String::as_str).collect::<Vec<_>>()), None, checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), |session, report| {
        report.compared(scenario, "out of a deep folder by keys", out_of_the_depth(session));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    compare_late_notice(checks, staged, &captures.join("notice-comes-late"), settle_seconds, &scratch, report);
    let _ = std::fs::remove_dir_all(&scratch);
}

pub(super) fn planned_list(checks: &KdeChecks) -> Result<&KdeTreeViewPlan, String> {
    let parts = checks.plan().windows.iter().flat_map(|window| window.parts.iter());
    parts.filter_map(|part| if let KdePartRealisation::TreeView(view) = &part.realised_as { Some(view) } else { None }).next().ok_or_else(|| "the plan has no list".to_owned())
}

pub(super) fn list_of(shown: &[AccessibleNode]) -> Option<&AccessibleNode> {
    shown.iter().find_map(|window| window.find(|node| matches!(node.role.as_str(), "tree" | "tree table") && node.is_showing()))
}

fn headers(shown: &[AccessibleNode]) -> Vec<String> {
    list_of(shown).into_iter().flat_map(|list| &list.children).filter(|child| child.role == "table column header").map(|header| header.name.clone()).collect()
}

/// The first cell of each row that is not in a closed folder. Qt has no accessible for a row: its cells follow one another.
pub(super) fn rows(shown: &[AccessibleNode]) -> Vec<String> {
    let columns = headers(shown).len().max(1);
    let cells = list_of(shown).into_iter().flat_map(|list| &list.children).filter(|child| child.role != "table column header");
    cells.step_by(columns).map(|cell| cell.name.clone()).collect()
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

/// Qt tells the accessibility tree of a view's rows alone, so what lies over them is the view's description.
fn says(session: &AppSession, capture: &str, text: &str) -> ComparisonOutcome {
    if wait_until(|| windows(session, capture).is_ok_and(|shown| list_of(&shown).is_some_and(|list| list.description == text) && rows(&shown).is_empty())) {
        return ComparisonOutcome::Pass(format!("it says “{text}” ({capture}.png)"));
    }
    ComparisonOutcome::Differs(vec![format!("the view does not say “{text}” ({capture}.png)")])
}

fn has_the_keyboard(shown: &[AccessibleNode], role: &str) -> bool {
    shown.iter().any(|window| window.find(|node| node.role == role && node.is_showing() && node.has_state("focused")).is_some())
}

fn searched(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let plan = checks.plan();
    let finds = plan.actions.iter().any(|action| matches!((&action.made_by, action.effect), (KdeActionMaker::KStandardAction(KdeStandardAction::Find), KdeActionEffect::ShowFilterBar(_))));
    if !finds {
        return Err("the plan has no Find of KDE's that shows the filter bar".to_owned());
    }
    let parts = plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| &part.realised_as);
    let bar = parts.filter_map(|part| if let KdePartRealisation::FilterBar { close, nothing_found, .. } = part { Some((label(close), label(&nothing_found.text))) } else { None }).next();
    let (close, nothing_found) = bar.ok_or("the plan has no filter bar")?;

    let mut differences = Vec::new();
    expect(&mut differences, session, "at-first", "the list", AT_FIRST, rows)?;
    session.press_keys(&[KEYS_OF_FIND, "wait:300", "Shift+D", "Shift+R", "Shift+A", "wait:500"])?;
    expect(&mut differences, session, "found", "what “DRA” finds", &["Work", "draft 2.txt", "draft 10.txt"], rows)?;
    let shown = windows(session, "found")?;
    if !has_the_keyboard(&shown, "text") || shown.iter().all(|window| window.find(|node| node.role == "button" && node.name == close && node.is_showing()).is_none()) {
        differences.push(format!("the line has not the keyboard, or beside it is no button “{close}” (found.png)"));
    }
    // Of a folder on the way, which stands for all that is in it, how much of that is shown. The cell under the sizes shows a number, "+1", which is
    // not in the tree: whoever hears it is told the sentence.
    let of_work = of_the_plan_s_folder(plan, &["2", "3"])?;
    let cells = list_of(&shown).into_iter().flat_map(|list| &list.children).filter(|cell| cell.role != "table column header");
    let of_the_row: Vec<&AccessibleNode> = cells.skip_while(|cell| cell.name != "Work").take(headers(&shown).len()).collect();
    if of_the_row.iter().filter(|cell| cell.name == of_work).count() != 1 || of_the_row.iter().filter(|cell| cell.description == of_work).count() != 1 || of_the_row.first().is_none_or(|cell| cell.description != of_work) {
        differences.push(format!("the row of “Work” should say “{of_work}” in one cell, and the cell with its name have it for a description: {:?} (found.txt)", of_the_row.iter().map(|cell| (&cell.name, &cell.description)).collect::<Vec<_>>()));
    }
    session.press_keys(&["z", "z", "wait:500"])?;
    if let ComparisonOutcome::Differs(said) = says(session, "nothing-found", &nothing_found) {
        differences.extend(said);
    }
    // The first page of a window is there before its list and the toolbar.
    for (key, capture) in [("Tab", "tab-from-the-line"), ("Down", "down-from-the-line")] {
        session.press_keys(&[KEYS_OF_FIND, "wait:300", key, "wait:300"])?;
        if !has_the_keyboard(&windows(session, capture)?, "tree") {
            differences.push(format!("{key} does not lead from the line to the list ({capture}.png)"));
        }
    }
    session.press_keys(&["Escape", "wait:500"])?;
    expect(&mut differences, session, "after-escape", "the list after Escape", AT_FIRST, rows)?;
    if !has_the_keyboard(&windows(session, "after-escape")?, "tree") {
        differences.push("after Escape the list has not the keyboard (after-escape.png)".to_owned());
    }
    // From the line into the list with Return, which keeps what was typed; one chosen there is still in sight when the search is over.
    session.press_keys(&[KEYS_OF_FIND, "wait:300", "r", "e", "p", "l", "y", "wait:500", "Return", "wait:200", "Down", "Down", "Down", "wait:200", "Escape", "wait:500"])?;
    expect(&mut differences, session, "where-it-is", "the list around what was found and chosen", &["nothing", "Work", "Letters", "reply.txt", "draft 2.txt", "draft 10.txt", "readme.txt"], rows)?;
    Ok(ComparisonOutcome::of(differences, || {
        format!("“DRA” opens “Work” and finds two files in it, of which its row says “{of_work}”, “DRAzz” says “{nothing_found}”, Tab and Down lead from the line to the list, Escape gives the list back; what was found and chosen stays in sight")
    }))
}

/// What the row of a folder says of which a search shows so many files of so many.
fn of_the_plan_s_folder(plan: &KdePlan, [files, total]: &[&str; 2]) -> Result<String, String> {
    let parts = plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| &part.realised_as);
    let text = parts.filter_map(|part| if let KdePartRealisation::FilterBar { partly_shown: Some(says), .. } = part { Some(render_message(&says.text, ARCHIVER.messages)) } else { None }).next();
    Ok(text.ok_or("the plan does not say how a folder tells how much of it is shown")?.replace(&PlanArgument::Files.to_string(), files).replace(&PlanArgument::Total.to_string(), total))
}

/// `Left` closes a folder, and leads out to the one that something is in, as in any `QTreeView`.
fn folders(session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    session.press_keys(&["Left", "Left", "wait:100", "Left", "Left", "wait:400"])?;
    // The last is the one that Qt by itself has an old name for (`docs/research/kde.md`, "What a tree tells").
    expect(&mut differences, session, "closed", "the list with its folders closed", AT_FIRST, rows)?;
    session.press_keys(&["Down", "wait:400"])?;
    expect(&mut differences, session, "closed-and-next", "what is chosen behind the closed “Work”", &["readme.txt"], |shown| {
        let names = shown.iter().filter_map(|window| window.find(|node| node.role == "label" && node.is_showing() && node.name == "readme.txt"));
        names.map(|label| label.name.clone()).collect()
    })?;
    session.press_keys(&["Up", "Right", "wait:400"])?;
    expect(&mut differences, session, "opened", "the list with “Work” open", &["nothing", "Work", "Letters", "draft 2.txt", "draft 10.txt", "readme.txt"], rows)?;
    Ok(ComparisonOutcome::of(differences, || "Left closes “Letters” and then “Work”, and Right opens it".to_owned()))
}

// ---- forty levels (0072) --------------------------------------------------------------

/// So many that the list has to go sideways for the names of the deeper ones.
const LEVELS: usize = 40;

fn level(depth: usize) -> String {
    format!("level-{depth:02}")
}

fn note(depth: usize) -> String {
    format!("note-{depth:02}.txt")
}

/// Each level has a file behind the folder of the next, so that there are rows below whichever closes.
fn way_to_the_note_of(depth: usize) -> String {
    (0..=depth).map(level).chain([note(depth)]).collect::<Vec<_>>().join("/")
}

/// The rows, if everything is open but the folder at this depth.
fn rows_down_to(closed: usize) -> Vec<String> {
    (0..=closed).map(level).chain((0..closed).rev().map(note)).collect()
}

/// The one row that is chosen, if its name begins within the list.
fn chosen_in_view(shown: &[AccessibleNode]) -> Option<&str> {
    let list = list_of(shown)?;
    let mut chosen = list.children.iter().filter(|cell| cell.role == "table cell" && cell.has_state("selected") && !cell.name.is_empty());
    let (cell, place, all) = chosen.next().and_then(|cell| Some((cell, cell.extents?, list.extents?)))?;
    let is_in_view = cell.is_showing() && (all.x..all.x + all.width).contains(&place.x);
    (is_in_view && chosen.next().is_none()).then_some(&*cell.name)
}

/// `Left` closes the folder that the keyboard is on, however far the list has gone sideways to its name, and then leads out of it.
fn out_of_the_depth(session: &AppSession) -> Result<ComparisonOutcome, String> {
    let innermost = LEVELS - 1;
    let all_open = (0..LEVELS).map(level).chain((0..LEVELS).rev().map(note)).collect::<Vec<_>>();
    // The first is open from the start, for it is the only one. Each of the others is gone to, and opened.
    let down: Vec<&str> = ["Home"].into_iter().chain(["Right"; 2].repeat(innermost)).chain(["wait:600"]).collect();
    let steps: [(&str, &[&str], usize, Vec<String>); 4] = [
        ("all-levels-open", &down, innermost, all_open),
        ("innermost-closed", &["Left", "wait:600"], innermost, rows_down_to(innermost)),
        ("led-out", &["Left", "wait:600"], innermost - 1, rows_down_to(innermost)),
        ("the-one-around-closed", &["Left", "wait:600"], innermost - 1, rows_down_to(innermost - 1)),
    ];
    let mut differences = Vec::new();
    for (capture, keys, keyboard, wanted) in steps {
        session.press_keys(keys)?;
        let keyboard = level(keyboard);
        let mut shown = Vec::new();
        for _ in 0..5 {
            shown = windows_with_all_rows(session, capture)?;
            if rows(&shown) == wanted && chosen_in_view(&shown) == Some(&keyboard) {
                break;
            }
        }
        if rows(&shown) != wanted {
            differences.push(format!("the list should be {}, and is {} ({capture}.txt)", quoted_list(&wanted), quoted_list(&rows(&shown))));
        }
        if chosen_in_view(&shown) != Some(&keyboard) {
            differences.push(format!("“{keyboard}” should be chosen, with its name in view, and it is {:?} ({capture}.png)", chosen_in_view(&shown)));
        }
    }
    Ok(ComparisonOutcome::of(differences, || format!("at the bottom of {LEVELS} levels Left closes the folder that it is on, the next leads out, and the next closes that one; the rows that are told of are those that are there")))
}

// ---- columns --------------------------------------------------------------------------

fn columns(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let list = planned_list(checks)?;
    let title = |there: &dyn Fn(bool) -> bool| list.columns.iter().filter(|column| there(column.initially_visible)).map(|column| label(&column.title)).collect::<Vec<_>>();
    let (at_first, asked_for) = (title(&|there| there), title(&|there| !there));
    let wanted = asked_for.first().ok_or("the plan has no column that is there only if asked for")?;
    let mut differences = Vec::new();
    let as_words = |titles: &[String]| titles.to_vec();
    let expect_headers = |differences: &mut Vec<String>, capture: &str, wanted: &[String]| expect(differences, session, capture, "the header", &wanted.iter().map(String::as_str).collect::<Vec<_>>(), headers);
    expect_headers(&mut differences, "columns-at-first", &as_words(&at_first))?;

    // Opened by the pointer, which has to stay while the menu does, and gone about in by keys: that one is the first after those that are
    // there, but for the one with the icon, which is not offered.
    let down = vec!["Down"; at_first.len()];
    let choose = |down: &[&str]| -> Result<(), String> {
        let (x, y) = on_the_header(session)?;
        let pointer = repository_root().join("tools/headless/pointer.py");
        session.ask_for_its_lifetime(&["python3", &pointer.to_string_lossy(), &format!("right-click:{x},{y}"), "wait:6000"])?;
        std::thread::sleep(Duration::from_secs(2));
        session.capture_again("columns-menu.png", "columns-menu.txt")?;
        session.press_keys(&[down, &["wait:200", "Return", "wait:500"]].concat())?;
        std::thread::sleep(Duration::from_secs(4));
        Ok(())
    };
    choose(&down)?;
    expect_headers(&mut differences, "column-asked-for", &[&at_first[..], std::slice::from_ref(wanted)].concat())?;
    choose(&down)?;
    expect_headers(&mut differences, "column-put-away", &at_first)?;
    Ok(ComparisonOutcome::of(differences, || format!("“{wanted}” comes and goes by the menu of the header, and only what is there is told of (columns-menu.png)")))
}

/// Where what is in the window begins on the output of 1280 × 800: KWin puts it in the middle, and the picture that is taken of it as it
/// starts has KWin's title bar.
pub(super) fn place_of_the_window(session: &AppSession, shown: &[AccessibleNode]) -> Result<(i32, i32), String> {
    let (width, height) = Screenshot::read(&session.capture(SCREENSHOT))?.size();
    let content = shown.first().and_then(|window| window.extents).ok_or("the window does not say how large it is")?;
    Ok(((1280 - width) / 2, (800 - height) / 2 + height - content.height))
}

fn on_the_header(session: &AppSession) -> Result<(i32, i32), String> {
    let shown = windows(session, "before-the-menu")?;
    let (left, top) = place_of_the_window(session, &shown)?;
    let list = list_of(&shown).ok_or("there is no list")?;
    let header = list.children.iter().find(|child| child.role == "table column header").and_then(|header| header.extents).zip(list.extents).ok_or("the list has no header")?;
    Ok((left + header.1.x + 40, top + header.1.y + header.0.height / 2))
}

// ---- a notice under a pointer --------------------------------------------------------

/// Where the pointer rests: on a row in the middle of the window.
const POINTER: (i32, i32) = (640, 420);
/// So many that the comparison of their headers takes longer than it takes to look.
const ENTRIES: &str = "200000";

const ROWS_THAT_MOVED: SessionNoise = SessionNoise { holds: "Could not find accessible on path", because: "the dump asks for a cell that Qt has just made anew, since rows arrive meanwhile" };
const THE_DOUBT: SessionNoise = SessionNoise { holds: "compared entries' own headers with the archive's index", because: "which entries differ is for the log, in full" };

/// As in `gnome_list`: the app starts with nothing open, so that the pointer is there first. Then the archive is opened, whose worker
/// goes on in small steps until there are rows, and stands still while they are looked at.
fn compare_late_notice(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let scenario = "notice-comes-late";
    let archive = scratch.join("late.zip");
    let made = std::fs::create_dir_all(scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&["archive-in-doubt", &archive.to_string_lossy(), ENTRIES]));
    if let Err(problem) = made {
        return report.compared(scenario, "everything", Err(problem));
    }
    println!("run: {} (with nothing to open, and then {})", staged.program().display(), archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: Vec::new(), captures: captures.to_owned(), settle_seconds, worker: None, instead: None };
    match AppSession::start(&request) {
        Ok(mut session) => {
            report.compared(scenario, "the row under the pointer", comes_under_the_pointer(checks, &session, &archive));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[THE_DOUBT, ROWS_THAT_MOVED]].concat()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
}

fn is_said(shown: &[AccessibleNode], text: &str) -> bool {
    shown.iter().any(|window| window.find(|node| node.name == text && node.is_showing()).is_some())
}

fn comes_under_the_pointer(checks: &KdeChecks, session: &AppSession, archive: &Path) -> Result<ComparisonOutcome, String> {
    // Else KDE's own window of the listing comes between the pointer and the list.
    checks.show_jobs_as_the_desktop_does(session)?;
    let (x, y) = POINTER;
    let pointer = repository_root().join("tools/headless/pointer.py");
    let rests = format!("wait:{}", 2 * PATIENCE.as_millis());
    session.ask_for_its_lifetime(&["python3", &pointer.to_string_lossy(), &format!("move:{x},{y}"), &rests])?;
    std::thread::sleep(Duration::from_secs(2));

    let object = format!("/{}", ARCHIVER.identity.id.replace('.', "/"));
    let bus_name = checks.window_on_the_bus(session)?;
    let app = BusObject { bus_name: &bus_name, path: &object, interface: "org.freedesktop.Application" };
    call(session, app, "Open", &["asa{sv}", "1", &format!("file://{}", archive.display()), "0"])?;
    let worker = ask_helper(session, &["hold-now"])?;
    let worker = worker.trim();
    let notice = checks.words_of_doubt()?.described_in_more_than_one_way;
    let mut there_are_rows = false;
    for _ in 0..60 {
        let shown = windows(session, "before")?;
        if is_said(&shown, &notice) {
            ask_helper(session, &["go", worker])?;
            return Err("the notice came with the first rows, so nothing can be said of what it does to them: make the archive larger".to_owned());
        }
        there_are_rows = !rows(&shown).is_empty();
        if there_are_rows {
            break;
        }
        ask_helper(session, &["step", "100", worker])?;
    }
    // Not by the pictures: with the first thing that moves under it, the row lights up.
    let row = |capture: &str| -> Result<(String, i32), String> {
        let shown = windows(session, capture)?;
        let (_, top) = place_of_the_window(session, &shown)?;
        let y = y - top;
        let cells = list_of(&shown).into_iter().flat_map(|list| &list.children).filter(|child| child.role != "table column header").step_by(headers(&shown).len().max(1));
        let under = cells.filter_map(|cell| Some((cell, cell.extents?))).find(|(_, place)| (place.y..place.y + place.height).contains(&y));
        under.map(|(cell, place)| (cell.name.clone(), place.y)).ok_or_else(|| format!("no row is at {y} of the window ({capture}.txt)"))
    };
    let before = if there_are_rows { row("before") } else { Err("no rows came".to_owned()) };
    ask_helper(session, &["go", worker])?;
    if !wait_until(|| windows(session, "after").is_ok_and(|shown| is_said(&shown, &notice))) {
        return Ok(ComparisonOutcome::Differs(vec![format!("“{notice}” never came")]));
    }
    let (before, after) = (before?, row("after")?);
    let mut differences = Vec::new();
    if before != after {
        differences.push(format!("the notice came, and where “{}” was, at {}, is “{}”, at {} (before.png, after.png)", before.0, before.1, after.0, after.1));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{}” came over a list on which the pointer rested, and the row under it is still there", beginning_of(&notice))))
}

/// Enough to know it by.
fn beginning_of(message: &str) -> &str {
    message.split_once(". ").map_or(message, |(first, _)| first)
}
