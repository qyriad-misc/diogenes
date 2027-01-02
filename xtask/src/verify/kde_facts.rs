//! A run of the KDE app in which somebody reads what is known of an archive: in the panel beside the list, and in Properties
//! (0025 items 4.4 and 5; 0033 "Facts").

use std::path::Path;

use archiver_definition::ids::{FACT_ARCHIVE_SIZE, FACT_FILES, FACT_FORMAT, FACT_KIND, FACT_NAME, FACT_NAME_SPELLED, FACT_SIZE, SCENE_PROPERTIES};
use diogenes_plan::kde::{KdeActionEffect, KdeActionName, KdeFactPlan, KdePartRealisation};
use diogenes_plan::PlanArgument;
use diogenes_ui_model::FactId;

use super::accessibility::AccessibleNode;
use super::job_runs::{ask_helper, make_with_helper, wait_until, windows};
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

/// The list shows them as they are, and begins with the first: nothing is before a space in the order of names. The last is longer than the panel once it is
/// spelled out, and has hardly a place where a line could end.
const HIDES_SOMETHING: &[&str] = &["   ", "report.pdf ", "zebra.txt", "zz\u{200b}y\u{200b}x\u{200b}w\u{200b}v\u{200b}u\u{200b}t\u{200b}s\u{200b}r"];
const LONG_ONCE_SPELLED: &str = "zz⟨U+200B⟩y⟨U+200B⟩x⟨U+200B⟩w⟨U+200B⟩v⟨U+200B⟩u⟨U+200B⟩t⟨U+200B⟩s⟨U+200B⟩r";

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
    compare_what_is_hidden(checks, staged, captures, settle_seconds, &scratch, report);
    let _ = std::fs::remove_dir_all(&scratch);
}

fn compare_what_is_hidden(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let scenario = "names-spelled-out";
    let archive = scratch.join("hidden.zip");
    if let Err(problem) = make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], HIDES_SOMETHING].concat()) {
        return report.compared(scenario, "everything", Err(problem));
    }
    println!("run: {} {}", staged.program().display(), archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
    match AppSession::start(&request) {
        Ok(mut session) => {
            report.compared(scenario, "what a screen reader is told of each row", is_told_what_is_hidden(checks, &session));
            report.compared(scenario, "the panel", panel_spells_it_out(checks, &session));
            report.compared(scenario, "the spelled form as a stop of the Tab key", a_stop_where_it_is_spelled(checks, &session));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
}

/// A row without a name to see has its blanks for a name, and one with a blank at its end is described.
fn is_told_what_is_hidden(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let plan = &checks.plan().spelled_name;
    let blanks = label(&plan.several_spaces).replace(&PlanArgument::Count.to_string(), "3");
    let report_pdf = label(&plan.spoken).replace(&PlanArgument::Parts.to_string(), &format!("report.pdf, {}", label(&plan.one_space)));
    let wanted = [(blanks.as_str(), ""), ("report.pdf ", report_pdf.as_str()), ("zebra.txt", "")];
    let missing = || {
        let shown = windows(session, "hidden")?;
        let is_there = |(name, description): &(&str, &str)| shown.iter().any(|window| window.find(|node| ["tree item", "table cell"].contains(&node.role.as_str()) && node.name == *name && node.description == *description).is_some());
        Ok::<_, String>(wanted.iter().filter(|cell| !is_there(cell)).map(|(name, description)| format!("no cell is called “{name}” and described as “{description}” (hidden.txt)")).collect::<Vec<_>>())
    };
    wait_until(|| missing().is_ok_and(|missing| missing.is_empty()));
    Ok(ComparisonOutcome::of(missing()?, || format!("three blanks are called “{blanks}”, and “report.pdf ” is described as “{report_pdf}” (hidden.txt)")))
}

/// The field with the spelled form, if the panel has one. It is called as its label.
fn spelled_form<'a>(shown: &'a [AccessibleNode], title: &str, facts: &[KdeFactPlan]) -> Option<&'a AccessibleNode> {
    let called = facts.iter().find(|planned| planned.fact == FACT_NAME_SPELLED).map(|planned| format!("{}:", label(&planned.label)))?;
    panel(shown, title)?.find(|node| node.role == "text" && node.name == called && node.is_showing())
}

/// A rough half of a line in the font of a session, by which one is told from two.
const HALF_A_LINE: i32 = 9;

fn panel_spells_it_out(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (title, facts, _) = planned_panel(checks)?;
    let mut differences = Vec::new();
    let mut heights = Vec::new();
    // The first row has the keyboard to begin with, and is not selected by it: "Home" alone would change nothing. Each of these keys gets to the list, so the
    // keyboard has stayed there, whether the row of the panel has come or gone.
    for (keys, capture, spelled) in [("Down", "panel-before", Some("report.pdf␣")), ("Home", "panel-of-blanks", Some("␣␣␣")), ("Down", "panel-of-a-blank-at-the-end", Some("report.pdf␣")), ("Down", "panel-of-nothing-hidden", None), ("End", "panel-long-once-spelled", Some(LONG_ONCE_SPELLED))] {
        session.press_keys(&[keys, "wait:400"])?;
        let read = || -> Result<Option<String>, String> {
            let is_there = spelled_form(&windows(session, capture)?, &title, facts).is_some();
            is_there.then(|| ask_helper(session, &["text-of", "text"]).map(|text| text.trim_end_matches('\n').to_owned())).transpose()
        };
        wait_until(|| read().is_ok_and(|read| read.as_deref() == spelled));
        let read = read()?;
        if read.as_deref() != spelled {
            differences.push(format!("the name spelled out should read {spelled:?}, and reads {read:?} ({capture}.png)"));
        }
        let shown = windows(session, capture)?;
        let Some((place, form)) = panel(&shown, &title).zip(spelled_form(&shown, &title, facts)) else { continue };
        let Some((place, extents)) = place.extents.zip(form.extents) else { return Err(format!("the tree does not say where the panel is and what is in it ({capture}.txt)")) };
        heights.push(extents.height);
        if extents.width < place.width * 4 / 5 || extents.width > place.width || !form.description.is_empty() {
            differences.push(format!("it is {} wide in a panel of {}, and its tool tip is “{}” ({capture}.png)", extents.width, place.width, form.description));
        }
    }
    if let (Some(longest), Some(other)) = (heights.pop(), heights.iter().max())
        && longest < other + HALF_A_LINE
    {
        differences.push(format!("the long one is {longest} high, and has no more lines than one that fits into one, {other} high (panel-long-once-spelled.png)"));
    }
    Ok(ComparisonOutcome::of(differences, || "“␣␣␣” and “report.pdf␣” have a field of their own there, as wide as the panel, a name in which nothing is hidden has none, and a long one is whole in several lines (panel-*.png)".to_owned()))
}

/// The list leads to it backwards, and it leads on to the list: a Tab is no character in it.
fn a_stop_where_it_is_spelled(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (title, facts, _) = planned_panel(checks)?;
    let mut differences = Vec::new();
    for (key, capture, wanted) in [("Shift+Tab", "panel-with-the-keyboard", true), ("Tab", "panel-without-the-keyboard", false)] {
        session.press_keys(&[key, "wait:400"])?;
        let has_it = || Ok::<_, String>(spelled_form(&windows(session, capture)?, &title, facts).is_some_and(|form| form.has_state("focused")));
        wait_until(|| has_it().is_ok_and(|has_it| has_it == wanted));
        if has_it()? != wanted {
            differences.push(format!("after {key} the keyboard should {}be in the spelled form ({capture}.png)", if wanted { "" } else { "not " }));
        }
    }
    Ok(ComparisonOutcome::of(differences, || "Shift+Tab leads to it from the list, and Tab goes on from it (panel-with-the-keyboard.png)".to_owned()))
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
    let heading = several.replace(&PlanArgument::Count.to_string(), "3");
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
