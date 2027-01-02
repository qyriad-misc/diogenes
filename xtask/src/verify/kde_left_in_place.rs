//! Runs of the KDE app in which an extraction is cancelled when it has finished some of its files, which stay: what the page says of them, also if
//! the next extraction has begun by then, and what is said where there is no page (0070 sections 4 and 6).

use std::fs;
use std::path::Path;
use std::time::Duration;

use archiver_definition::ARCHIVER;
use diogenes_plan::{PlanArgument, render_message};

use super::job_runs::{CANCELLED_LOG, FINISHED_FIRST, LARGE, PATIENCE, files_beside_the_archive, go_on, hold_when_some_are_finished, left_over, wait_until, windows, with_session};
use super::kde::KdeChecks;
use super::kde_ends::{close_the_message, message, missing_from_the_message};
use super::kde_jobs::{close_window, events, extract, label, press_in_the_list, start_job_view_server};
use super::quit;
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::AppSession;
use crate::stage::StagedProduct;

const JOB_VIEWS: &str = "job-views.jsonl";

pub(super) fn compare_left_in_place(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let files = [FINISHED_FIRST[0], FINISHED_FIRST[1], LARGE];

    let scenario = "job-is-cancelled-part-way";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &files, |session, report| {
        report.compared(scenario, "what its page says, when another has begun before it had stopped", in_its_page(checks, session, &folder));
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-is-cancelled-without-a-window";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &files, |session, report| {
        report.compared(scenario, "no box, and a line in the log", without_a_window(checks, session, &folder));
    });
}

/// What the job has finished by now, while it is held. Never the large file.
fn says_of_what_is_there(checks: &KdeChecks, folder: &Path) -> Result<String, String> {
    let files = files_beside_the_archive(folder);
    if files.is_empty() || files.iter().any(|name| name == LARGE.0) {
        return Err(format!("the job was to be held between its small files and {}; the folder has {files:?}", LARGE.0));
    }
    let endings = &checks.plan().job_endings;
    let planned = if files.len() == 1 { &endings.in_place_one } else { &endings.in_place_many };
    Ok(render_message(planned, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &files.len().to_string()))
}

fn differences_of_the_line_in_the_log(session: &AppSession) -> Result<Vec<String>, String> {
    let times = session.printed_by_the_app()?.iter().filter(|line| line.contains(CANCELLED_LOG)).count();
    Ok(if times == 1 { Vec::new() } else { vec![format!("the log should say once that the job was cancelled and what it had finished; it does {times} times (session.log)")] })
}

/// KDE shows a job there only when it has run for half a second.
fn cancel_in_the_list(session: &AppSession) -> Result<(), String> {
    let log = session.capture(JOB_VIEWS);
    if !wait_until(|| events(&log).is_ok_and(|events| events.iter().any(|event| event.did == "requestView"))) {
        return Err(format!("the job did not come into Plasma's list ({JOB_VIEWS})"));
    }
    press_in_the_list(session, 1, "cancel")
}

/// Somebody took the wrong folder: they cancel, take away what is there, and begin again at once.
fn in_its_page(checks: &KdeChecks, session: &AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    start_job_view_server(session, &session.capture(JOB_VIEWS))?;
    extract(checks, session)?;
    let held = hold_when_some_are_finished(session, folder)?;
    let says = says_of_what_is_there(checks, folder)?;
    for name in files_beside_the_archive(folder) {
        fs::remove_file(folder.join(&name)).map_err(|error| format!("{name}: {error}"))?;
    }
    // Its host waits two seconds for a worker that was told to stop.
    cancel_in_the_list(session)?;
    extract(checks, session)?;
    go_on(session, &held)?;

    let all = [FINISHED_FIRST[0].0, FINISHED_FIRST[1].0, LARGE.0];
    let is_done = || left_over(folder).is_empty() && all.iter().all(|name| folder.join(name).exists());
    let mut differences = Vec::new();
    if !wait_until(is_done) {
        differences.push(format!("the second extraction should be done; the folder has {:?}", files_beside_the_archive(folder)));
    }
    let is_told = || windows(session, "ended").is_ok_and(|shown| message(&shown, &says).is_some());
    if !wait_until(is_told) {
        differences.push(format!("both have ended, and the page does not say “{says}” (ended.png)"));
        return Ok(ComparisonOutcome::Differs(differences));
    }
    let shown = windows(session, "ended")?;
    differences.extend(missing_from_the_message(&shown, &says, false));
    let open = label(&checks.plan().job_endings.leftover.open_folder);
    if !shown.iter().any(|window| window.find(|node| node.role == "button" && node.name == open && node.is_showing()).is_some()) {
        differences.push(format!("the message has no button “{open}” (ended.png)"));
    }
    if shown.len() != 1 {
        differences.push(format!("nothing else should be open; the windows are {} (ended.png)", quoted_list(&shown.iter().map(|window| window.name.clone()).collect::<Vec<_>>())));
    }
    differences.extend(differences_of_the_line_in_the_log(session)?);
    close_the_message(session)?;
    if message(&windows(session, "put-away")?, &says).is_some() {
        differences.push(format!("“{says}” is still there though it was closed (put-away.png)"));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{says}”, with “{open}”, when both had ended; closed, it is gone (ended.png)")))
}

/// Cancelled in Plasma's list. A box would be louder than the fact (0070 section 4), until 0053 is built.
fn without_a_window(checks: &KdeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    start_job_view_server(session, &session.capture(JOB_VIEWS))?;
    extract(checks, session)?;
    let held = hold_when_some_are_finished(session, folder)?;
    close_window(checks, session)?;
    std::thread::sleep(Duration::from_millis(500));
    cancel_in_the_list(session)?;
    go_on(session, &held)?;
    // A box would keep the app.
    let mut differences = match session.wait_for_end(PATIENCE) {
        Some(ended) if ended == "status 0" => Vec::new(),
        Some(ended) => vec![format!("the app ended with {ended}")],
        None => vec![format!("the app still runs; its windows are {}", quoted_list(&windows(session, "still-there")?.iter().map(|window| window.name.clone()).collect::<Vec<_>>()))],
    };
    says_of_what_is_there(checks, folder)?;
    differences.extend(left_over(folder));
    differences.extend(differences_of_the_line_in_the_log(session)?);
    Ok(ComparisonOutcome::of(differences, || "the app ended with no box, what was finished is there, and the log has how much".to_owned()))
}
