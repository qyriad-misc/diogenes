//! Runs of the KDE app in which a job does not do everything as asked: what its window says, what its report has, and what is said if
//! there is no window any more (0033 sections 4 and 5).

use std::path::Path;
use std::time::Duration;

use archiver_definition::ARCHIVER;
use diogenes_plan::render_message;

use super::accessibility::AccessibleNode;
use super::job_runs::{ask_helper, make_with_helper, wait_until, windows, with_session_on};
use super::kde::KdeChecks;
use super::kde_jobs::{close_window, extract, start_job_view_server};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::AppSession;
use super::quit;
use crate::stage::StagedProduct;

/// The first is whole, and large enough for there to be something to look at; the others are damaged.
const FILES: &[&str] = &["whole.bin:300", "torn.bin:1", "a <b>torn<b> one.bin:1"];
const TORN: [&str; 2] = ["torn.bin", "a <b>torn<b> one.bin"];

pub(super) fn compare_ends(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let made = |scenario: &str| {
        let folder = scratch.join(scenario);
        std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join("torn.zip");
        make_with_helper(&[&["archive-damaged", &*archive.to_string_lossy()], FILES].concat())?;
        Ok(archive)
    };
    let scenario = "job-ends-with-less";
    with_session_on(made(scenario), None, checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), |session, report| {
        report.compared(scenario, "what the window says", in_its_window(checks, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let scenario = "job-ends-with-less-and-no-window";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        report.compared(scenario, "what is said without a window", without_a_window(checks, session, &folder));
    });
}

fn left_out(checks: &KdeChecks) -> String {
    render_message(&checks.plan().job_endings.left_out_many, ARCHIVER.messages).replace("{count}", &TORN.len().to_string())
}

/// The message with this text, in a page.
pub(super) fn message<'a>(shown: &'a [AccessibleNode], text: &str) -> Option<&'a AccessibleNode> {
    shown.iter().find_map(|window| window.find(|node| node.role == "label" && node.name == text && node.is_showing()))
}

/// What Qt calls the button that closes a `KMessageWidget`; that of the panel is "Close" too.
const CLOSES_A_MESSAGE: &str = "Close message";

pub(super) fn close_the_message(session: &AppSession) -> Result<(), String> {
    let shown = windows(session, "message")?;
    let frame = shown.iter().find(|window| window.role == "frame").ok_or("there is no window")?;
    // The one that shows: each kind of message has one, and those that are hidden are in the tree too.
    let is_showing = |node: &AccessibleNode| node.role == "button" && node.description == CLOSES_A_MESSAGE && node.is_showing();
    if frame.find(is_showing).is_none() {
        return Err("no message has a button that closes it (message.png)".to_owned());
    }
    ask_helper(session, &["press-showing", "button", CLOSES_A_MESSAGE])?;
    std::thread::sleep(Duration::from_secs(1));
    Ok(())
}

pub(super) fn missing_from_the_message(shown: &[AccessibleNode], text: &str, has_details: bool) -> Vec<String> {
    let mut missing = Vec::new();
    if message(shown, text).is_none() {
        missing.push(format!("the window does not say “{text}”"));
    }
    let details = shown.iter().any(|window| window.find(|node| node.role == "button" && node.name == "Details" && node.is_showing()).is_some());
    if details != has_details {
        missing.push(format!("there should be {} button “Details”", if has_details { "a" } else { "no" }));
    }
    missing
}

fn report_of(shown: &[AccessibleNode], text: &str) -> Option<Vec<String>> {
    let dialog = shown.iter().find(|window| window.role != "frame" && window.find(|node| node.role == "label" && node.name == text).is_some())?;
    Some(dialog.walk().filter(|node| node.role == "list item").map(|item| item.name.clone()).collect())
}

/// Each class' sentence, and below that each thing, whatever its name is like.
fn differences_of_the_report(checks: &KdeChecks, shown: &[AccessibleNode], capture: &str) -> Vec<String> {
    let text = render_message(&checks.plan().job_endings.report.text, ARCHIVER.messages).replace("{archive}", "torn.zip");
    let Some(lines) = report_of(shown, &text) else { return vec![format!("nothing says “{text}” ({capture}.png)")] };
    let mut differences = Vec::new();
    if lines.first() != Some(&left_out(checks)) || lines.len() != 1 + TORN.len() {
        differences.push(format!("the report should have “{}” and {} things below; it has {} ({capture}.png)", left_out(checks), TORN.len(), quoted_list(&lines)));
    }
    differences.extend(TORN.iter().filter(|name| !lines.iter().any(|line| line.starts_with(**name) && line.contains("damaged"))).map(|name| format!("the report does not say why “{name}” is not there ({capture}.png)")));
    differences
}

fn in_its_window(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    extract(checks, session)?;
    let said = left_out(checks);
    if !wait_until(|| windows(session, "ended").is_ok_and(|shown| message(&shown, &said).is_some())) {
        return Ok(ComparisonOutcome::Differs(vec![format!("the window does not say “{said}” (ended.png)")]));
    }
    let shown = windows(session, "ended")?;
    let mut differences = missing_from_the_message(&shown, &said, true);
    if shown.iter().any(|window| window.role != "frame" && window.role != "filler") {
        differences.push(format!("nothing else should be open; the windows are {} (ended.png)", quoted_list(&shown.iter().map(|window| window.name.clone()).collect::<Vec<_>>())));
    }
    session.press("button", "Details")?;
    std::thread::sleep(Duration::from_secs(1));
    differences.extend(differences_of_the_report(checks, &windows(session, "report")?, "report"));
    session.press_keys(&["Escape", "wait:500"])?;
    close_the_message(session)?;
    if message(&windows(session, "put-away")?, &said).is_some() {
        differences.push(format!("“{said}” is still there though it was closed (put-away.png)"));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{said}”, with a report that names both and says why; closed, it is gone (ended.png, report.png)")))
}

fn without_a_window(checks: &KdeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    start_job_view_server(session, &session.capture("job-views.jsonl"))?;
    extract(checks, session)?;
    let held = ask_helper(session, &["hold", &folder.to_string_lossy()])?;
    close_window(checks, session)?;
    std::thread::sleep(Duration::from_millis(500));
    ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;
    let mut differences = Vec::new();
    let says_it = || windows(session, "by-itself").is_ok_and(|shown| differences_of_the_report(checks, &shown, "by-itself").is_empty());
    if !wait_until(says_it) {
        differences.extend(differences_of_the_report(checks, &windows(session, "by-itself")?, "by-itself"));
    }
    if let Some(ended) = session.app_has_ended() {
        return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}) before anybody had read that")]));
    }
    session.press("button", "OK")?;
    match session.wait_for_end(Duration::from_secs(10)) {
        Some(ended) if ended == "status 0" => {}
        Some(ended) => differences.push(format!("the app ended with {ended}")),
        None => differences.push("the report has been read and nothing is left, and the app still runs".to_owned()),
    }
    Ok(ComparisonOutcome::of(differences, || "the report comes by itself and names the archive; the app ends when it has been read (by-itself.png)".to_owned()))
}
