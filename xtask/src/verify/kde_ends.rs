//! Runs of the KDE app in which a job does not do everything as asked: what its window says, what its report has, and what is said if
//! there is no window any more (0033 sections 4 and 5).

use std::path::Path;
use std::time::Duration;

use archiver_definition::ARCHIVER;
use diogenes_plan::{PlanArgument, render_message};

use super::accessibility::AccessibleNode;
use super::job_runs::{ARCHIVE, PATIENCE, SMALL, ask_helper, left_over, make_archive, make_with_helper, wait_until, windows, with_session, with_session_on};
use super::kde::{KdeChecks, title_about_worked_on, title_of_what_was_not_done};
use super::kde_jobs::{close_window, events, extract, label, start_job_view_server};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, differences_of_the_log, quit};
use crate::stage::StagedProduct;

/// The first is whole, and large enough for there to be something to look at; the others are damaged.
const FILES: &[&str] = &["whole.bin:300", "torn.bin:1", "a <b>torn<b> one.bin:1"];
const TORN: [&str; 2] = ["torn.bin", "a <b>torn<b> one.bin"];

pub(super) fn compare_ends(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    report.compared("installed", "the name of the log", name_of_the_log(checks, staged));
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
    let scenario = "job-ends-as-chosen-and-no-window";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, KEPT, |session, report| {
        report.compared(scenario, "what Plasma is told of what was kept", kept_without_a_window(checks, session, &folder));
    });
    let scenario = "job-among-names-like-markup";
    let folder = scratch.join(scenario);
    let made = || {
        let folder = folder.join(MARKUP_FOLDER);
        std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join(MARKUP_ARCHIVE);
        make_with_helper(&["archive", &*archive.to_string_lossy(), &format!("{MARKUP_ENTRY}:1")])?;
        Ok(archive)
    };
    let archive = folder.join(MARKUP_FOLDER).join(MARKUP_ARCHIVE);
    with_session_on(made(), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        report.compared(scenario, "names in every place where Qt or KDE reads markup", names_are_no_markup(checks, session, &archive));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let scenario = "job-loses-its-worker";
    let folder = scratch.join(scenario);
    let started = make_archive(&folder, &[("large.bin", 200), SMALL]).and_then(|archive| {
        println!("run: {} {}, with a job that is killed", staged.program().display(), archive.display());
        let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
        AppSession::start(&request).map_err(|failure| failure.to_string())
    });
    match started {
        Ok(mut session) => {
            report.compared(scenario, "what is said then", worker_is_killed(checks, &session, &folder));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            // The one thing that it should print, for whoever maintains it.
            let is_that = SessionNoise { holds: "It was using “rust-zip”.", because: "a worker has died, and the log says of which backend" };
            report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[is_that]].concat()));
            session.stop();
        }
        Err(problem) => report.compared(scenario, "everything", Err(problem)),
    }
}

/// Everything here is called as Qt would write in its markup, or as a title would have the mark of a document with changes.
fn names_are_no_markup(checks: &KdeChecks, session: &AppSession, archive: &Path) -> Result<ComparisonOutcome, String> {
    let folder = archive.parent().ok_or("the archive is in a folder")?;
    std::fs::write(folder.join(MARKUP_ENTRY), b"was there").map_err(|error| format!("{MARKUP_ENTRY}: {error}"))?;
    extract(checks, session)?;
    // KDE's own window of the job comes later, and then the question is in front again.
    std::thread::sleep(Duration::from_millis(2500));
    let shown = windows(session, "names")?;
    let mut differences = Vec::new();
    let mut must = |is_so: bool, what: &str| if !is_so { differences.push(format!("{what} (names.txt)")) };

    let frame = shown.iter().find(|window| window.role == "frame").ok_or("there is no window")?;
    must(frame.name == format!("{MARKUP_ARCHIVE} — {}", ARCHIVER.identity.display_name), &format!("the window should be called “{MARKUP_ARCHIVE}”, and is “{}”", frame.name));
    must(names_it(frame, MARKUP_ARCHIVE), "the job's row does not name the archive as it is called");

    let title = format!("{} — {}", label(&checks.plan().job_questions.name_taken.title), ARCHIVER.identity.display_name);
    let question = shown.iter().find(|window| window.name == title).ok_or_else(|| format!("nothing asks “{title}” (names.png)"))?;
    let taken = folder.join(MARKUP_ENTRY).to_string_lossy().into_owned();
    must(names_it(question, &taken), &format!("the question does not name “{taken}” as it is called"));
    must(question.find(|node| node.description.contains(MARKUP_ENTRY)).is_none(), "a tool tip of the question would be read as markup");

    let of_kde = shown.iter().find(|window| window.role == "filler").ok_or("KDE has no window of its own for the job (names.png)")?;
    must(names_it(of_kde, &archive.to_string_lossy()), &format!("KDE's own window of the job does not name “{}” as it is called", archive.display()));
    must(names_it(of_kde, &folder.to_string_lossy()), &format!("nor “{}”", folder.display()));

    session.press_in(&title, "button", "Skip")?;
    std::thread::sleep(Duration::from_secs(1));
    Ok(ComparisonOutcome::of(differences, || format!("“{MARKUP_ARCHIVE}” and “{MARKUP_ENTRY}” are called so in the title, the row, the question and KDE's window (names.png)")))
}

/// Whether a label there reads like this, all of it or cut in its middle. One that takes it for markup has other words in the tree.
fn names_it(window: &AccessibleNode, text: &str) -> bool {
    let reads_like_it = |node: &AccessibleNode| {
        // What keeps KDE's labels from guessing wrongly shows nothing.
        let read = node.name.replace('\u{2060}', "");
        read == text || read.split_once('…').is_some_and(|(begins, ends)| text.starts_with(begins) && ends.len() > 5 && text.ends_with(ends))
    };
    window.find(|node| node.role == "label" && node.is_showing() && reads_like_it(node)).is_some()
}

/// Qt knows both tags, and shows neither where it reads markup.
const MARKUP_FOLDER: &str = "a <i>shore &amp; more";
const MARKUP_ARCHIVE: &str = "a <h1>torn[*] &lt;.zip";
const MARKUP_ENTRY: &str = "a <img src=x>one.bin";

/// By which KDebugSettings knows that there is a log, and offers to turn it on (`KdeLogPlan`; 0033 section 2).
fn name_of_the_log(checks: &KdeChecks, staged: &StagedProduct) -> Result<ComparisonOutcome, String> {
    let file = staged.root.join("share/qlogging-categories6").join(format!("{}.categories", ARCHIVER.component));
    let category = &checks.plan().log.category;
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let is_there = text.lines().any(|line| line.split_whitespace().next() == Some(category));
    let differences = if is_there { Vec::new() } else { vec![format!("{} should be there and name `{category}`", file.display())] };
    Ok(ComparisonOutcome::of(differences, || format!("KDebugSettings finds `{category}`")))
}

/// Files that are there already.
const KEPT: &[(&str, u64)] = &[("one.bin", 1), ("two.bin", 1)];

fn left_out(checks: &KdeChecks) -> String {
    render_message(&checks.plan().job_endings.left_out_many, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &TORN.len().to_string())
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

/// Its title and the items of its list.
fn report_of<'a>(shown: &'a [AccessibleNode], text: &str) -> Option<(&'a str, Vec<String>)> {
    let dialog = shown.iter().find(|window| window.role != "frame" && window.find(|node| node.role == "label" && node.name == text).is_some())?;
    Some((&dialog.name, dialog.walk().filter(|node| node.role == "list item").map(|item| item.name.clone()).collect()))
}

/// Each class' sentence, and below that each thing, whatever its name is like.
fn differences_of_the_report(checks: &KdeChecks, shown: &[AccessibleNode], capture: &str) -> Vec<String> {
    let text = render_message(&checks.plan().job_endings.report.text, ARCHIVER.messages).replace(&PlanArgument::WorkedOn.to_string(), "torn.zip");
    let Some((title, lines)) = report_of(shown, &text) else { return vec![format!("nothing says “{text}” ({capture}.png)")] };
    let mut differences = Vec::new();
    let planned = title_about_worked_on(&checks.plan().job_endings.report.title, Some("torn.zip"));
    if title != planned {
        differences.push(format!("the report should be titled “{planned}”, and is “{title}” ({capture}.png)"));
    }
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
    differences.extend(differences_of_the_log(session, TORN.len())?);
    session.press("button", "OK")?;
    match session.wait_for_end(Duration::from_secs(10)) {
        Some(ended) if ended == "status 0" => {}
        Some(ended) => differences.push(format!("the app ended with {ended}")),
        None => differences.push("the report has been read and nothing is left, and the app still runs".to_owned()),
    }
    Ok(ComparisonOutcome::of(differences, || "the report comes by itself and names the archive; the app ends when it has been read (by-itself.png)".to_owned()))
}

/// Nobody would hear of it otherwise: there is no page, and that something was kept as somebody chose is worth no box.
fn kept_without_a_window(checks: &KdeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    let log = session.capture("job-views.jsonl");
    start_job_view_server(session, &log)?;
    for (name, _) in KEPT {
        std::fs::write(folder.join(name), b"was there").map_err(|error| format!("{name}: {error}"))?;
    }
    extract(checks, session)?;
    std::thread::sleep(Duration::from_secs(1));
    close_window(checks, session)?;
    let title = format!("{} — {}", label(&checks.plan().job_questions.name_taken.title), ARCHIVER.identity.display_name);
    for nth in 0..KEPT.len() {
        std::thread::sleep(Duration::from_millis(1200));
        let shown = windows(session, &format!("question-{}", nth + 1))?;
        if !shown.iter().any(|window| window.name == title) || shown.iter().any(|window| window.role == "frame") {
            return Ok(ComparisonOutcome::Differs(vec![format!("only “{title}” should be there; the windows are {} (question-{}.png)", quoted_list(&shown.iter().map(|window| window.name.clone()).collect::<Vec<_>>()), nth + 1)]));
        }
        session.press_in(&title, "button", "Skip")?;
    }
    let mut differences = match session.wait_for_end(PATIENCE) {
        Some(ended) if ended == "status 0" => Vec::new(),
        Some(ended) => vec![format!("the app ended with {ended}")],
        None => vec!["both have been answered, and the app still runs".to_owned()],
    };
    let kept = render_message(&checks.plan().job_endings.kept_as_chosen_many, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &KEPT.len().to_string());
    // What Plasma shows of a job that has finished is what it was told last.
    let told = events(&log)?;
    let before_its_end = told.iter().take_while(|event| event.did != "terminate");
    let last = before_its_end.flat_map(|event| [event.hints.get("infoMessage"), event.properties.get("infoMessage")]).flatten().last();
    if last.and_then(|said| said.as_str()) != Some(&kept) {
        differences.push(format!("the last it is told before the end should be “{kept}”, and is {last:?} (job-views.jsonl)"));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{kept}”, and then that the job has ended; the app ends with it")))
}

/// Killed, as by a system that runs out of memory: the app goes on, and says of which archive it was and what can be done.
fn worker_is_killed(checks: &KdeChecks, session: &AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    start_job_view_server(session, &session.capture("job-views.jsonl"))?;
    extract(checks, session)?;
    let held = ask_helper(session, &["hold", &folder.to_string_lossy()])?;
    std::thread::sleep(Duration::from_secs(1));
    session.ask(&[&["kill", "-KILL"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;
    let says_it = |node: &AccessibleNode| node.role == "label" && node.name.starts_with(&format!("“{ARCHIVE}”: The part of the app that does this stopped unexpectedly")) && node.name.contains("⏎Try again.");
    let is_said = |shown: &[AccessibleNode]| shown.iter().any(|window| window.role == "dialog" && window.find(says_it).is_some());
    if !wait_until(|| windows(session, "worker-gone").is_ok_and(|shown| is_said(&shown))) {
        return Ok(ComparisonOutcome::Differs(vec!["no box says that the job stopped, of which archive, and what can be done (worker-gone.png)".to_owned()]));
    }
    let shown = windows(session, "worker-gone")?;
    let mut differences = Vec::new();
    let id = archiver_definition::ArchiverOperation::Extract.id();
    let title = title_of_what_was_not_done(checks.plan(), id, Some(ARCHIVE));
    if !shown.iter().any(|window| window.name == title && window.find(says_it).is_some()) {
        differences.push(format!("the box should be titled “{title}”; the windows are {} (worker-gone.png)", quoted_list(&shown.iter().map(|window| window.name.clone()).collect::<Vec<_>>())));
    }
    // KDE takes its bar away whatever we do; the words beside that are ours.
    let activity = checks.plan().jobs.iter().find(|job| job.operation == id).map(|job| label(&job.activity)).ok_or("the plan does not say where an extraction shows")?;
    if shown.iter().any(|window| window.role == "frame" && window.find(|node| node.is_showing() && (node.role == "progress bar" || node.name == activity)).is_some()) {
        differences.push("the job's row is still there (worker-gone.png)".to_owned());
    }
    session.press("button", "OK")?;
    std::thread::sleep(Duration::from_millis(500));
    if is_said(&windows(session, "worker-gone-and-read")?) {
        differences.push("“OK” does not close it (worker-gone-and-read.png)".to_owned());
    }
    differences.extend(left_over(folder));
    Ok(ComparisonOutcome::of(differences, || "a box names the archive and says what can be done, the row has gone, and nothing unfinished is left (worker-gone.png)".to_owned()))
}
