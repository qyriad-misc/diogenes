//! Runs that bring about what a plan has a text for and what comes about only if somebody does something at the right moment: a job that has done
//! everything and takes back what came to nothing, and a list whose reading somebody stopped (0054).
//!
//! Which of several true things a job's line tells is an order in the plan, and why a list has no rows a case of the store's. Here it is written down what
//! was *done*, and that is what the plan is asked about: the app never is.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use diogenes_ui_model::{EmptyListCase, JobCircumstance};

use super::accessibility::AccessibleNode;
use super::against_plan::Situation;
use super::going_ahead::GoAheadAbout;
use super::job_runs::{ARCHIVE, ask_helper, listed, make_dead_drive, make_with_helper, wait_until, windows, with_session_on};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::{AppSession, SessionRequest};
use super::{BusObject, DesktopChecks, call, compare_printed, quit};
use crate::stage::StagedProduct;

/// Entries of the archive that comes to nothing, and how deep each lies. In `/dev/shm`, 150,000 folders are taken back in some seconds.
const ENTRIES: u32 = 500;
const DEEP: u32 = 300;
/// So many that their listing can be stopped in the middle.
const ROWS: &str = "200000";

pub(super) fn compare_what_shows(checks: &dyn DesktopChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = |scenario: &str| PathBuf::from("/dev/shm").join(format!("diogenes-verify-{}-{scenario}", std::process::id()));
    let made = |scenario: &str, arguments: &[&str]| {
        let folder = scratch(scenario);
        fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join(ARCHIVE);
        make_with_helper(&[&[arguments[0]], &[&*archive.to_string_lossy()], &arguments[1..]].concat())?;
        Ok(archive)
    };

    let scenario = "job-cleans-up";
    let archive = made(scenario, &["archive-of-folders-for-nothing", &ENTRIES.to_string(), &DEEP.to_string()]);
    with_session_on(archive, None, checks, staged, captures, settle_seconds, report, scenario, &scratch(scenario), |session, report| {
        let outcome = cleans_up(checks, session, &scratch(scenario), report);
        report.compared(scenario, "a job that is done and takes its folders back", outcome);
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "listing-is-stopped";
    match made(scenario, &["archive-in-doubt", ROWS]) {
        Ok(archive) => stopped(checks, staged, &captures.join(scenario), settle_seconds, scenario, &archive, report),
        Err(problem) => report.compared(scenario, "everything", Err(problem)),
    }
    let _ = fs::remove_dir_all(scratch(scenario));

    let scenario = "listing-is-stopped-at-once";
    with_session_on(make_dead_drive(&scratch(scenario)), None, checks, staged, captures, settle_seconds, report, scenario, &scratch(scenario), |session, report| {
        if let Err(problem) = checks.show_jobs_as_the_desktop_does(session).and_then(|()| checks.stop_the_only_job(session, "opening")) {
            return report.compared(scenario, "everything", Err(problem));
        }
        // Its worker hears nothing, and is killed.
        std::thread::sleep(Duration::from_secs(4));
        checks.compare_the_window(session, scenario, "stopped", &Situation { has_document: true, empty: Some(EmptyListCase::NotAllWasRead), ..Situation::default() }, report);
        report.compared(scenario, "quitting", quit(session, checks));
    });
}

/// The app starts with nothing, so that somebody is there before the reading is over.
fn stopped(checks: &dyn DesktopChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scenario: &'static str, archive: &Path, report: &mut VerifyReport) {
    println!("run: {} (with nothing to open, and then {})", staged.program().display(), archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: Vec::new(), captures: captures.to_owned(), settle_seconds, worker: None, instead: None };
    let mut session = match AppSession::start(&request) {
        Ok(session) => session,
        Err(failure) => return report.compared(scenario, "everything", Err(failure.to_string())),
    };
    match stop_after_some_rows(checks, &session, archive) {
        Ok(()) => {
            // With its rows, and nothing over them: the notice there is for what could not be read (0054 Deferred 3).
            checks.compare_the_window(&session, scenario, "stopped", &Situation { has_document: true, ..Situation::default() }, report);
            match session.press_keys(&["Ctrl+f", "wait:500", "type:qqq", "wait:1500"]) {
                Ok(()) => checks.compare_the_window(&session, scenario, "nothing-found", &Situation { has_document: true, searches: true, empty: Some(EmptyListCase::NothingFoundInWhatWasRead), ..Situation::default() }, report),
                Err(problem) => report.compared(scenario, "searching for what is not there", Err(problem)),
            }
        }
        Err(problem) => report.compared(scenario, "everything", Err(problem)),
    }
    report.compared(scenario, "quitting", quit(&mut session, checks));
    report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
    session.stop();
}

/// Its files are all damaged, so that nothing comes of any folder that it makes, and at the end it takes them back.
fn cleans_up(checks: &dyn DesktopChecks, session: &AppSession, folder: &Path, report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
    checks.show_jobs_as_the_desktop_does(session)?;
    checks.extract_selection_here(session)?;
    std::thread::sleep(Duration::from_millis(1500));
    session.press("button", &checks.go_ahead_shown(GoAheadAbout::ManyFolders)?.proceed)?;
    // Once the last has been made, the first go: `d/` below each is gone before the folder itself. The worker is stopped there, to look.
    let held = ask_helper(session, &["hold-when-fewer", &folder.to_string_lossy(), &ENTRIES.to_string()])?;
    std::thread::sleep(Duration::from_millis(500));
    let looked = checks.windows_with_jobs(session, "cleaning-up").and_then(|shown| checks.compare_job_line(&shown, 0, &[JobCircumstance::CleaningUp, JobCircumstance::HasAmounts], report));
    ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;
    let is_done = || listed(folder) == [ARCHIVE];
    if !wait_until(is_done) {
        return Ok(ComparisonOutcome::Differs(vec![format!("nothing should be left of what it made, and the folder has {} things", listed(folder).len())]));
    }
    // What its end has to tell is looked at elsewhere (`job-ends-with-less`).
    std::thread::sleep(Duration::from_secs(1));
    looked
}

/// Opens it a little at a time until there are rows, and then stops the reading as a person does.
fn stop_after_some_rows(checks: &dyn DesktopChecks, session: &AppSession, archive: &Path) -> Result<(), String> {
    checks.show_jobs_as_the_desktop_does(session)?;
    let (bus_name, path) = checks.opens_files(session)?;
    let app = BusObject { bus_name: &bus_name, path: &path, interface: "org.freedesktop.Application" };
    call(session, app, "Open", &["asa{sv}", "1", &format!("file://{}", archive.display()), "0"])?;
    let worker = ask_helper(session, &["hold-now"])?;
    let worker = worker.trim();
    let has_rows = |windows: &[AccessibleNode]| windows.iter().any(|window| window.find(|node| node.name.starts_with("file 0") && node.is_showing()).is_some());
    let mut steps = 0;
    while !has_rows(&windows(session, "opening")?) {
        steps += 1;
        if steps > 60 {
            return Err("no rows came".to_owned());
        }
        ask_helper(session, &["step", "100", worker])?;
    }
    checks.stop_the_only_job(session, "stopping")?;
    std::thread::sleep(Duration::from_millis(300));
    ask_helper(session, &["go", worker])?;
    // It hears that it is to stop, and does.
    std::thread::sleep(Duration::from_secs(2));
    Ok(())
}
