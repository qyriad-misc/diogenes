//! A run of the KDE app in which somebody reads what is known of an archive: in the panel beside the list, and in Properties
//! (0025 items 4.4 and 5; 0033 "Facts").

use std::path::Path;

use archiver_definition::ids::{FACT_ARCHIVE_SIZE, FACT_FILES, FACT_FORMAT, FACT_KIND, FACT_NAME, FACT_SIZE, SCENE_PROPERTIES};
use diogenes_plan::kde::{KdeActionEffect, KdeActionName, KdeFactPlan, KdePartRealisation};
use diogenes_ui_model::FactId;

use super::accessibility::AccessibleNode;
use super::job_runs::{make_with_helper, wait_until, windows};
use super::kde::{KdeChecks, label};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, compare_printed, quit};
use crate::stage::StagedProduct;

/// The last has a name that is longer than the panel is wide, without a place to end a line, and Qt would take it for markup.
const FILES: &[&str] = &["readme.txt", "Work/draft.txt", LONG];
const LONG: &str = "z_name_<b>that<b>_has_no_place_to_end_a_line_and_is_longer_than_the_panel.tar.gz";
/// What the helper writes in them, together.
const ALL_OF_THEM: &str = "30 B";

pub(super) fn compare_facts(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scenario = "facts";
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-facts-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    if let Err(problem) = made {
        return report.compared(scenario, "everything", Err(problem));
    }
    let start = || {
        println!("run: {} {}, with its facts", staged.program().display(), archive.display());
        let arguments = vec![archive.clone()];
        AppSession::start(&SessionRequest { staged, desktop: checks.desktop(), scenario, arguments, captures: captures.join(scenario), settle_seconds, worker: None, instead: None })
    };
    match start() {
        Ok(mut session) => {
            report.compared(scenario, "the panel beside the list", beside_the_list(checks, &session));
            report.compared(scenario, "Properties", properties(checks, &session));
            report.compared(scenario, "the panel put away", put_away(checks, &session));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
            session.stop_and_keep();
            match start() {
                Ok(mut session) => {
                    report.compared(scenario, "the panel after a restart", after_a_restart(checks, &session));
                    report.compared(scenario, "quitting the second time", quit(&mut session, checks));
                    session.stop();
                }
                Err(failure) => report.compared(scenario, "the panel after a restart", Err(failure.to_string())),
            }
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

/// The panel's title and its rows, as planned.
pub(super) fn planned_panel(checks: &KdeChecks) -> Result<(String, &[KdeFactPlan], String), String> {
    let mut parts = checks.plan().windows.iter().flat_map(|window| window.parts.iter());
    parts
        .find_map(|part| match &part.realised_as {
            KdePartRealisation::InfoPanel { title, facts, several_selected: Some(several_selected), .. } => Some((label(title), &**facts, label(several_selected))),
            _ => None,
        })
        .ok_or_else(|| "the plan has no panel with facts".to_owned())
}

fn toggle(checks: &KdeChecks) -> Result<&KdeActionName, String> {
    let actions = &checks.plan().catalog_actions;
    actions.iter().find(|action| action.effect == KdeActionEffect::ToggleInfoPanel).map(|action| &action.name).ok_or_else(|| "the plan has no action that shows the panel".to_owned())
}

pub(super) fn panel<'a>(shown: &'a [AccessibleNode], title: &str) -> Option<&'a AccessibleNode> {
    shown.iter().find_map(|window| window.find(|node| node.role == "panel" && node.name == title && node.is_showing()))
}

/// What is read beside this fact's label, if that is there.
fn value_of(place: &AccessibleNode, facts: &[KdeFactPlan], fact: FactId) -> Option<String> {
    let label = facts.iter().find(|planned| planned.fact == fact).map(|planned| format!("{}:", label(&planned.label)))?;
    let read: Vec<&AccessibleNode> = place.walk().filter(|node| node.role == "label" && node.is_showing()).collect();
    let at = read.iter().position(|node| node.name == label)?;
    read.get(at + 1).map(|value| value.name.clone())
}

/// Until each of these reads like this, and `None` is not there. Facts are worked out beside the window, and come when they come.
fn expect(differences: &mut Vec<String>, session: &AppSession, capture: &str, find: impl Fn(&[AccessibleNode]) -> Option<&AccessibleNode>, facts: &[KdeFactPlan], wanted: &[(FactId, Option<&str>)]) -> Result<(), String> {
    let mut wrong = Vec::new();
    for _ in 0..5 {
        let shown = windows(session, capture)?;
        let Some(place) = find(&shown) else {
            wrong = vec![format!("what has the facts is not in view ({capture}.png)")];
            continue;
        };
        let differs = |(fact, wanted): &(FactId, Option<&str>)| {
            let read = value_of(place, facts, *fact);
            (read.as_deref() != *wanted).then(|| format!("`{}` should read {wanted:?}, and reads {read:?} ({capture}.png)", fact.0))
        };
        wrong = wanted.iter().filter_map(differs).collect();
        if wrong.is_empty() {
            return Ok(());
        }
    }
    differences.extend(wrong);
    Ok(())
}

fn beside_the_list(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (title, facts, several) = planned_panel(checks)?;
    let mut differences = Vec::new();
    if !wait_until(|| windows(session, "panel").is_ok_and(|shown| panel(&shown, &title).is_some())) {
        return Ok(ComparisonOutcome::Differs(vec![format!("no panel “{title}” is there when the app is started for the first time (panel.png)")]));
    }
    expect(&mut differences, session, "panel", |shown| panel(shown, &title), facts, &[(FACT_NAME, Some("papers.zip")), (FACT_FORMAT, Some("ZIP")), (FACT_FILES, Some("3")), (FACT_SIZE, Some(ALL_OF_THEM)), (FACT_KIND, None)])?;
    // "readme.txt", behind the folder.
    session.press_keys(&["Home", "Down", "wait:400"])?;
    expect(&mut differences, session, "panel-of-one", |shown| panel(shown, &title), facts, &[(FACT_NAME, Some("readme.txt")), (FACT_KIND, Some("Plain text document")), (FACT_SIZE, Some("5 B")), (FACT_FORMAT, None), (FACT_FILES, None)])?;
    differences.extend(long_name(session, &title, facts)?);
    session.press_keys(&["Ctrl+a", "wait:400"])?;
    expect(&mut differences, session, "panel-of-several", |shown| panel(shown, &title), facts, &[(FACT_NAME, None), (FACT_FILES, Some("3")), (FACT_SIZE, Some(ALL_OF_THEM))])?;
    let heading = several.replace("{count}", "3");
    if panel(&windows(session, "panel-of-several")?, &title).is_none_or(|place| place.find(|node| node.role == "label" && node.name == heading && node.is_showing()).is_none()) {
        differences.push(format!("with all of them selected it does not say “{heading}” (panel-of-several.png)"));
    }
    Ok(ComparisonOutcome::of(differences, || "it is about the archive, then about the file that is selected, and then about all, with their sizes added up; a long name is cut in one line (panel*.png)".to_owned()))
}

/// One line, that is no wider than the panel and has all of it in its tool tip. A screen reader has all of it in any case.
fn long_name(session: &AppSession, title: &str, facts: &[KdeFactPlan]) -> Result<Vec<String>, String> {
    let mut differences = Vec::new();
    session.press_keys(&["End", "wait:400"])?;
    expect(&mut differences, session, "panel-long-name", |shown| panel(shown, title), facts, &[(FACT_NAME, Some(LONG))])?;
    let shown = windows(session, "panel-long-name")?;
    let Some((place, name)) = panel(&shown, title).and_then(|place| Some((place, place.find(|node| node.role == "label" && node.name == LONG)?))) else { return Ok(differences) };
    let width = |node: &AccessibleNode| node.extents.map_or(0, |extents| extents.width);
    if width(name) == 0 || width(name) >= width(place) {
        differences.push(format!("the long name is {} wide in a panel of {} (panel-long-name.png)", width(name), width(place)));
    }
    // Qt describes a widget by its tool tip, and KDE's label has one while it is cut.
    if !name.description.contains("&lt;b&gt;that") {
        differences.push(format!("its tool tip should have all of it, and not as markup; it is “{}” (panel-long-name.txt)", name.description));
    }
    Ok(differences)
}

fn dialog(shown: &[AccessibleNode]) -> Option<&AccessibleNode> {
    shown.iter().find(|window| window.role == "dialog" && window.is_showing())
}

fn properties(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let plan = checks.plan();
    let action = plan.actions.iter().find(|action| action.effect == KdeActionEffect::ShowWindow(SCENE_PROPERTIES)).ok_or("the plan has no action that opens Properties")?;
    let mut parts = plan.windows.iter().filter(|window| window.scene == SCENE_PROPERTIES).flat_map(|window| window.parts.iter());
    let facts = parts.find_map(|part| if let KdePartRealisation::FormRows { facts, .. } = &part.realised_as { Some(&**facts) } else { None }).ok_or("the plan's Properties have no rows")?;
    let mut differences = Vec::new();
    // Twice, and it is one window all the same.
    checks.activate(session, &action.name)?;
    checks.activate(session, &action.name)?;
    expect(&mut differences, session, "properties", dialog, facts, &[(FACT_FORMAT, Some("ZIP")), (FACT_FILES, Some("3")), (FACT_SIZE, Some(ALL_OF_THEM))])?;
    let shown = windows(session, "properties")?;
    match dialog(&shown) {
        None => return Ok(ComparisonOutcome::Differs(differences)),
        Some(open) => {
            if !open.name.starts_with("Properties for papers.zip") {
                differences.push(format!("it is called “{}” (properties.png)", open.name));
            }
            if value_of(open, facts, FACT_ARCHIVE_SIZE).is_none() {
                differences.push("it does not say how large the archive is (properties.png)".to_owned());
            }
        }
    }
    if shown.iter().filter(|window| window.role == "dialog" && window.is_showing()).count() != 1 {
        differences.push("asked for twice, there are two of it (properties.png)".to_owned());
    }
    let title = dialog(&shown).map(|open| open.name.clone()).unwrap_or_default();
    session.press_in(&title, "button", "Close")?;
    if !wait_until(|| windows(session, "properties-closed").is_ok_and(|shown| dialog(&shown).is_none())) {
        differences.push("“Close” does not close it (properties-closed.png)".to_owned());
    }
    Ok(ComparisonOutcome::of(differences, || "“Properties for papers.zip”, once, with the archive's facts; “Close” closes it (properties.png)".to_owned()))
}

fn put_away(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let title = planned_panel(checks)?.0;
    toggle(checks)?;
    session.press_keys(&["F11", "wait:500"])?;
    if !wait_until(|| windows(session, "panel-put-away").is_ok_and(|shown| panel(&shown, &title).is_none())) {
        return Ok(ComparisonOutcome::Differs(vec!["it is still there after F11 (panel-put-away.png)".to_owned()]));
    }
    Ok(ComparisonOutcome::Pass("F11 takes it away".to_owned()))
}

/// How the last window was left is how the next one begins.
fn after_a_restart(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (title, facts, _) = planned_panel(checks)?;
    let mut differences = Vec::new();
    if panel(&windows(session, "panel-after-a-restart")?, &title).is_some() {
        differences.push("it had been put away, and is there again (panel-after-a-restart.png)".to_owned());
    }
    checks.activate(session, toggle(checks)?)?;
    expect(&mut differences, session, "panel-back", |shown| panel(shown, &title), facts, &[(FACT_NAME, Some("papers.zip")), (FACT_FILES, Some("3"))])?;
    Ok(ComparisonOutcome::of(differences, || "it stays away, and the action brings it back with its facts (panel-back.png)".to_owned()))
}
