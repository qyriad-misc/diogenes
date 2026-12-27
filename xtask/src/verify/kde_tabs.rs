//! A run of the KDE app with two tabs: of a file that is no archive, and of an archive whose name is longer than the window is wide, with an entry of
//! which there is much to say.

use std::path::Path;

use archiver_definition::ids::{FACT_COMMENT, FACT_CONTENTS, FACT_MODIFIED, SCENE_PROPERTIES};
use diogenes_plan::kde::{KdeActionEffect, KdeActionName, KdeFactPlan, KdeHousing, KdePartRealisation, KdeTabNamesPlan};
use diogenes_ui_model::FactId;
use serde::Deserialize;

use super::accessibility::AccessibleNode;
use super::job_runs::{make_with_helper, wait_until, windows};
use super::kde::{KdeChecks, label};
use super::kde_facts::{panel, planned_panel};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, keep, quit};
use crate::stage::{StagedProduct, repository_root};

const NO_ARCHIVE: &str = "letter.zip";
const NO_ARCHIVE_IT_IS: SessionNoise = SessionNoise {
    holds: "failed: rust-zip: says it is not a format it reads",
    because: "the first file of this run is a letter, and the app writes down why it was not opened",
};
/// `KStandardShortcut::TabPrev`, unless the person has others.
const TO_THE_TAB_BEFORE: &str = "Ctrl+PgUp";
/// What of a window's width a value may leave free at its right: margins, a frame and a scroll bar.
const BESIDE_A_VALUE: i32 = 60;

pub(super) fn compare_tabs(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scenario = "two-tabs";
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-tabs-{}", std::process::id()));
    let (no_archive, long) = (scratch.join(NO_ARCHIVE), scratch.join(format!("{}.zip", "long-".repeat(40))));
    let comment = "It was found on the shore, and is told here from beginning to end. ".repeat(40);
    let made = std::fs::create_dir_all(&scratch)
        .and_then(|()| std::fs::write(&no_archive, "Dear reader,\n"))
        .map_err(|error| format!("{}: {error}", scratch.display()))
        .and_then(|()| make_with_helper(&["archive-with-a-comment", &long.to_string_lossy(), "notes.txt", &comment]));
    if let Err(problem) = made {
        return report.compared(scenario, "everything", Err(problem));
    }
    println!("run: {} with {} and an archive with a long name", staged.program().display(), no_archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![no_archive, long.clone()], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
    match AppSession::start(&request) {
        Ok(mut session) => {
            let long = long.file_name().unwrap_or_default().to_string_lossy();
            report.compared(scenario, "names on tabs", names_on_tabs(checks, &session, &long));
            report.compared(scenario, "the panel as a stop of the Tab key", a_stop_if_it_scrolls(checks, &session));
            report.compared(scenario, "changing to a file that is no archive", to_the_button(checks, &session));
            report.compared(scenario, "Properties of a file that is no archive", all_of_a_sentence(checks, &session));
            report.compared(scenario, "quitting", quit_with_one_tab(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[NO_ARCHIVE_IT_IS]].concat()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

fn planned_names(checks: &KdeChecks) -> Result<&KdeTabNamesPlan, String> {
    let housing = checks.window().0.housing.as_ref().map(|planned| &planned.housing);
    if let Some(KdeHousing::Tabs(tabs)) = housing { Ok(&tabs.names) } else { Err("the plan has no tabs".to_owned()) }
}

/// Every node of this role that can be seen, in all the windows.
fn every<'a>(shown: &'a [AccessibleNode], role: &'a str) -> impl Iterator<Item = &'a AccessibleNode> {
    shown.iter().flat_map(|window| window.walk()).filter(move |node| node.role == role && node.is_showing())
}

fn names_on_tabs(checks: &KdeChecks, session: &AppSession, long: &str) -> Result<ComparisonOutcome, String> {
    let plan = planned_names(checks)?;
    let shown = windows(session, "tabs")?;
    let tabs: Vec<&AccessibleNode> = every(&shown, "page tab").collect();
    let names: Vec<String> = tabs.iter().map(|tab| tab.name.clone()).collect();
    let [_, last] = tabs[..] else { return Ok(ComparisonOutcome::Differs(vec![format!("two files are open, and the tabs are {} (tabs.png)", quoted_list(&names))])) };
    let mut differences = Vec::new();
    let begins = last.name.trim_end_matches('…');
    if last.name.chars().count() != plan.longest as usize || !last.name.ends_with('…') || !long.starts_with(begins) {
        differences.push(format!("of “{long}” its tab should have {} characters, the last of them “…”; it has “{}” (tabs.png)", plan.longest, last.name));
    }
    if !last.description.ends_with(long) {
        differences.push(format!("its hint should have all of the name; it is “{}” (tabs.txt)", last.description));
    }
    let width = shown.first().and_then(|window| window.extents).map_or(0, |window| window.width);
    let end = last.extents.map_or(i32::MAX, |tab| tab.x + tab.width);
    if end > width {
        differences.push(format!("the last tab ends at {end}, and the window is {width} wide (tabs.png)"));
    }
    if let Some(with_a_key) = tabs.iter().find(|tab| tab.keys.is_some() != plan.have_access_keys) {
        differences.push(format!("the plan says of keys for tabs: {}; “{}” has {:?} (tabs.txt)", plan.have_access_keys, with_a_key.name, with_a_key.keys));
    }
    Ok(ComparisonOutcome::of(differences, || format!("{}, and all of the second's name in its hint (tabs.png)", quoted_list(&names))))
}

/// A stop of `tab-walk.py`.
#[derive(Debug, Deserialize)]
struct StopWithoutAName {
    role: String,
}

/// Without anything to scroll nobody would know what the keyboard does there. The panel is about the archive at first, and then about the entry with the long
/// comment.
fn a_stop_if_it_scrolls(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (title, facts, _) = planned_panel(checks)?;
    let walk = repository_root().join("xtask/src/verify/tab-walk.py");
    let stops_in_it = |capture: &str| -> Result<usize, String> {
        let printed = session.ask(&["python3", &walk.to_string_lossy()])?;
        keep(session, capture, &printed)?;
        let stops: Vec<StopWithoutAName> = serde_json::from_str(&printed).map_err(|error| format!("tab-walk.py printed something else than it should: {error}"))?;
        Ok(stops.iter().filter(|stop| stop.role == "filler").count())
    };
    let mut differences = Vec::new();
    let without = stops_in_it("stops-of-the-archive.json")?;
    if without != 0 {
        differences.push(format!("nothing in the panel can be scrolled, and Tab stops there {without} times (stops-of-the-archive.json)"));
    }
    // To the list, wherever the walk has ended.
    session.press_keys(&["Ctrl+f", "wait:300", "Escape", "wait:300", "Home", "Ctrl+a", "wait:800"])?;
    let shown = windows(session, "panel-of-an-entry")?;
    let place = panel(&shown, &title).ok_or("the panel is not there (panel-of-an-entry.png)")?;
    let line = value_beside(place, facts, FACT_MODIFIED).and_then(|value| value.extents).ok_or("the panel does not say when it was changed (panel-of-an-entry.png)")?;
    let comment = value_beside(place, facts, FACT_COMMENT).and_then(|value| value.extents).ok_or("the panel does not have the comment (panel-of-an-entry.png)")?;
    if comment.height < 10 * line.height {
        differences.push(format!("the comment is {} high beside a date of {}, so its lines do not break (panel-of-an-entry.png)", comment.height, line.height));
    }
    let with = stops_in_it("stops-of-the-entry.json")?;
    if with != 1 {
        differences.push(format!("there is more in the panel than fits, and Tab stops there {with} times (stops-of-the-entry.json)"));
    }
    session.capture_again("panel-scrolls.png", "panel-scrolls.txt")?;
    Ok(ComparisonOutcome::of(differences, || "Tab passes the panel by while all of it is in sight, and stops there once if the arrow keys have something to scroll (panel-of-an-entry.png)".to_owned()))
}

/// What stands beside the label of this fact.
fn value_beside<'a>(place: &'a AccessibleNode, facts: &[KdeFactPlan], fact: FactId) -> Option<&'a AccessibleNode> {
    let label = facts.iter().find(|planned| planned.fact == fact).map(|planned| format!("{}:", label(&planned.label)))?;
    let read: Vec<&AccessibleNode> = place.walk().filter(|node| node.role == "label" && node.is_showing()).collect();
    let at = read.iter().position(|node| node.name == label)?;
    read.get(at + 1).copied()
}

fn to_the_button(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let planned = checks.window().0.parts.iter().find_map(|part| if let KdePartRealisation::Unreadable(planned) = &part.realised_as { planned.button.as_ref() } else { None });
    let button: &KdeActionName = planned.ok_or("the plan has no button for an archive that cannot be read")?;
    let words = checks.action_words().remove(&*button.0).ok_or_else(|| format!("the plan has no action `{}`", button.0))??;
    let words = words.trim_end_matches('…');
    // From the list, wherever the walk before this has ended: on the tabs the arrow keys go through them, and the keyboard stays.
    session.press_keys(&["Ctrl+f", "wait:300", "Escape", "wait:300", TO_THE_TAB_BEFORE, "wait:600"])?;
    let shown = windows(session, "no-archive")?;
    let has: Vec<String> = shown.iter().flat_map(|window| window.walk()).filter(|node| node.is_showing() && node.has_state("focused")).map(|node| format!("{} “{}”", node.role, node.name)).collect();
    if has.iter().any(|it| *it == format!("button “{words}”")) {
        return Ok(ComparisonOutcome::Pass(format!("{TO_THE_TAB_BEFORE} leads to the tab, and the keyboard is on “{words}” (no-archive.png)")));
    }
    Ok(ComparisonOutcome::Differs(vec![format!("the keyboard should be on the button “{words}”, and is on {has:?} (no-archive.png)")]))
}

/// Of a file that could not be read Properties says that in a sentence. It has the width that its label leaves, and so the height that it needs.
fn all_of_a_sentence(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let plan = checks.plan();
    let action = plan.actions.iter().find(|action| action.effect == KdeActionEffect::ShowWindow(SCENE_PROPERTIES)).ok_or("the plan has no action that opens Properties")?;
    let mut parts = plan.windows.iter().filter(|window| window.scene == SCENE_PROPERTIES).flat_map(|window| window.parts.iter());
    let facts = parts.find_map(|part| if let KdePartRealisation::FormRows { facts, .. } = &part.realised_as { Some(&**facts) } else { None }).ok_or("the plan's Properties have no rows")?;
    checks.activate(session, &action.name)?;
    let is_open = |shown: &[AccessibleNode]| shown.iter().any(|window| window.role == "dialog" && window.is_showing());
    if !wait_until(|| windows(session, "properties").is_ok_and(|shown| is_open(&shown))) {
        return Ok(ComparisonOutcome::Differs(vec!["Properties do not open (properties.png)".to_owned()]));
    }
    let shown = windows(session, "properties")?;
    let dialog = shown.iter().find(|window| window.role == "dialog" && window.is_showing()).ok_or("Properties have gone again")?;
    let value = value_beside(dialog, facts, FACT_CONTENTS).ok_or("Properties do not say that nothing is known of what is in it (properties.png)")?;
    let (window, place) = dialog.extents.zip(value.extents).ok_or("the tree does not say where it is")?;
    session.press_in(&dialog.name, "button", "Close")?;
    let left_free = window.width - (place.x + place.width);
    if left_free > BESIDE_A_VALUE {
        return Ok(ComparisonOutcome::Differs(vec![format!("“{}” is {} wide in a window of {}, with {left_free} left free beside it, so that its lines are cut (properties.png)", value.name, place.width, window.width)]));
    }
    Ok(ComparisonOutcome::Pass(format!("“{}” has all the width there is (properties.png)", value.name)))
}

/// A window with two tabs would ask first, which other runs look at.
fn quit_with_one_tab(session: &mut AppSession, checks: &KdeChecks) -> Result<ComparisonOutcome, String> {
    session.press_keys(&["Ctrl+w", "wait:600"])?;
    quit(session, checks)
}
