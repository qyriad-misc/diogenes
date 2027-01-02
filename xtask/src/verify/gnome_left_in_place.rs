//! Runs of the GNOME app in which an extraction is cancelled when it has finished some of its files, which stay: what a window says of them, what a
//! notification does, and what the small window for jobs has where there is neither (0070 section 4).
//!
//! How many there are is counted in the folder, so what is compared is what is said against what is there.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use archiver_definition::ARCHIVER;
use diogenes_plan::{PlanArgument, render_message};

use super::gnome::GnomeChecks;
use super::gnome_ends::Ends;
use super::gnome_jobs::{NotificationServer, close_window, extract, in_words, notified, show_jobs, start_notification_server, words};
use super::job_runs::{ARCHIVE, CANCELLED_LOG, FINISHED_FIRST, LARGE, ask_helper, files_beside_the_archive, go_on, hold_when_some_are_finished, left_over, wait_until, windows, with_session};
use super::quit;
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::AppSession;
use crate::stage::StagedProduct;

/// The folder that is renamed while its job's row offers it.
const MOVED: &str = "a folder <b>that has moved";

pub(super) fn compare_left_in_place(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let files = [FINISHED_FIRST[0], FINISHED_FIRST[1], LARGE];

    let scenario = "job-is-cancelled-part-way";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &files, |session, report| {
        let run = LeftInPlace { checks, session, folder: &folder };
        report.compared(scenario, "what its window says", run.in_a_toast_and_its_row());
        report.compared(scenario, "the same in a narrow window", run.in_a_narrow_window());
        report.compared(scenario, "its toast when the row is closed", run.toast_goes_with_the_row());
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-is-cancelled-and-no-window-is-in-front";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &files, |session, report| {
        let run = LeftInPlace { checks, session, folder: &folder };
        report.compared(scenario, "the notification", run.in_a_notification());
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-is-cancelled-without-a-window";
    let folder = scratch.join(scenario).join(MOVED);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &files, |session, report| {
        report.compared(scenario, "the window for jobs, and a folder that has moved", without_a_window(checks, session, &folder));
    });
}

/// "2 items were finished …", and what there is of it on the disk.
#[derive(Debug)]
struct Finished {
    says: String,
    /// What is not as it should be in the folder.
    differences: Vec<String>,
}

/// The job has ended, so what is in the folder now stays there.
fn finished(checks: &GnomeChecks, folder: &Path) -> Finished {
    let files = files_beside_the_archive(folder);
    let ended = &checks.plan().job_presentation.ended;
    let message = if files.len() == 1 { &ended.in_place_one } else { &ended.in_place_many };
    let mut differences = left_over(folder);
    if files.is_empty() || files.iter().any(|name| name == LARGE.0) {
        differences.push(format!("the job was to be cancelled between its small files and {}; the folder has {files:?}", LARGE.0));
    }
    Finished { says: render_message(message, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &files.len().to_string()), differences }
}

#[derive(Debug)]
struct LeftInPlace<'a> {
    checks: &'a GnomeChecks,
    session: &'a AppSession,
    folder: &'a Path,
}

impl LeftInPlace<'_> {
    fn ends(&self) -> Ends<'_> {
        Ends { checks: self.checks, session: self.session, folder: self.folder }
    }

    fn open_folder(&self) -> String {
        words(&self.checks.plan().job_presentation.toast.open_folder)
    }

    /// From its row, in the middle of it. The list has the keyboard afterwards.
    fn cancel_part_way(&self, capture: &str) -> Result<(), String> {
        extract(self.checks, self.session)?;
        let held = hold_when_some_are_finished(self.session, self.folder)?;
        show_jobs(self.checks, self.session, capture)?;
        self.session.press("button", &words(&self.checks.plan().job_presentation.row.cancel))?;
        go_on(self.session, &held)?;
        self.session.press_keys(&["Escape", "wait:200"])
    }

    /// It is over when its row can be closed.
    fn wait_for_the_end(&self, capture: &str) -> Result<Finished, String> {
        let is_over = || left_over(self.folder).is_empty() && !files_beside_the_archive(self.folder).is_empty();
        if wait_until(is_over) { Ok(finished(self.checks, self.folder)) } else { Err(format!("the cancelled job does not end ({capture}.png)")) }
    }

    fn differences_of_the_row(&self, says: &str, capture: &str) -> Result<Vec<String>, String> {
        let shown = show_jobs(self.checks, self.session, capture)?;
        let presentation = &self.checks.plan().job_presentation;
        Ok(self.ends().differences_of_an_ended_row(&shown, &in_words(self.checks, &presentation.ended.cancelled), says, [&presentation.toast.open_folder, &presentation.row.close], capture))
    }

    fn in_a_toast_and_its_row(&self) -> Result<ComparisonOutcome, String> {
        self.ends().have_a_keyboard()?;
        self.cancel_part_way("held")?;
        let Finished { says, mut differences } = self.wait_for_the_end("toast")?;
        differences.extend(self.ends().missing_from_the_toast(&says, &self.open_folder(), "toast")?);
        differences.extend(self.ends().wait_for_the_toast_to_go(&says)?);
        differences.extend(self.differences_of_the_row(&says, "row")?);
        let logged = self.session.printed_by_the_app()?.iter().filter(|line| line.contains(CANCELLED_LOG)).count();
        if logged != 1 {
            differences.push(format!("the log should say once that the job was cancelled and what it had finished; it does {logged} times (session.log)"));
        }
        // Closed, it is gone.
        self.session.press("button", &words(&self.checks.plan().job_presentation.row.close))?;
        std::thread::sleep(Duration::from_millis(700));
        differences.extend(self.ends().no_row("row-closed")?);
        Ok(ComparisonOutcome::of(differences, || format!("“{says}”, as many as there are, in a toast and in a row that stays until it is closed, each with “{}” (toast.png, row.png)", self.open_folder())))
    }

    /// As narrow as a phone is.
    fn in_a_narrow_window(&self) -> Result<ComparisonOutcome, String> {
        self.take_away_what_is_there()?;
        self.session.ask(&["swaymsg", &format!("[title=\"^{ARCHIVE}$\"] resize set width 360 px")])?;
        std::thread::sleep(Duration::from_secs(1));
        self.cancel_part_way("held-360")?;
        let Finished { says, mut differences } = self.wait_for_the_end("toast-360")?;
        differences.extend(self.ends().missing_from_the_toast(&says, &self.open_folder(), "toast-360")?);
        differences.extend(self.differences_of_the_row(&says, "row-360")?);
        self.session.press("button", &words(&self.checks.plan().job_presentation.row.close))?;
        differences.extend(self.ends().wait_for_the_toast_to_go(&says)?);
        Ok(ComparisonOutcome::of(differences, || "the same at 360 pixels (toast-360.png, row-360.png)".to_owned()))
    }

    /// The toasts before this one have shown that there is one. Nothing is looked at between its coming and the close: it goes by itself after
    /// five seconds.
    fn toast_goes_with_the_row(&self) -> Result<ComparisonOutcome, String> {
        self.take_away_what_is_there()?;
        self.cancel_part_way("held-again")?;
        let Finished { says, mut differences } = self.wait_for_the_end("toast-taken-back")?;
        let since = Instant::now();
        self.session.press("toggle button", &self.checks.jobs_button()?)?;
        std::thread::sleep(Duration::from_millis(300));
        self.session.press("button", &words(&self.checks.plan().job_presentation.row.close))?;
        let shown = windows(self.session, "toast-taken-back")?;
        let took = since.elapsed();
        if super::gnome_jobs::is_shown(&shown, &says) {
            differences.push("the row was closed, and its toast still says the same (toast-taken-back.png)".to_owned());
        } else if took > Duration::from_secs(4) {
            return Ok(ComparisonOutcome::NotChecked(format!("it took {:.1} s to close the row and to look, and after five seconds a toast goes by itself", took.as_secs_f64())));
        }
        Ok(ComparisonOutcome::of(differences, || format!("the row was closed, and {:.1} s after the end its toast was gone too (toast-taken-back.png)", took.as_secs_f64())))
    }

    fn take_away_what_is_there(&self) -> Result<(), String> {
        for name in files_beside_the_archive(self.folder) {
            fs::remove_file(self.folder.join(&name)).map_err(|error| format!("{name}: {error}"))?;
        }
        Ok(())
    }

    /// No window of the session is active without a keyboard, but one over which a popover was opened is, and stays so when that is closed
    /// (`docs/research/gnome.md`). A keyboard that comes and goes ends that: its key closes the popover.
    fn in_a_notification(&self) -> Result<ComparisonOutcome, String> {
        let log = self.session.capture("notifications.jsonl");
        start_notification_server(NotificationServer::Lasting, self.session, &log)?;
        extract(self.checks, self.session)?;
        let held = hold_when_some_are_finished(self.session, self.folder)?;
        show_jobs(self.checks, self.session, "held")?;
        self.session.press("button", &words(&self.checks.plan().job_presentation.row.cancel))?;
        self.session.press_keys(&["Escape", "wait:200"])?;
        std::thread::sleep(Duration::from_millis(500));
        go_on(self.session, &held)?;
        let Finished { says, mut differences } = self.wait_for_the_end("held")?;
        let _ = wait_until(|| notified(&log).is_ok_and(|sent| !sent.is_empty()));
        let (title, sent) = (in_words(self.checks, &self.checks.plan().job_presentation.ended.cancelled), notified(&log)?);
        if sent != [(title.clone(), says.clone())] {
            differences.push(format!("one notification should say “{title}” and “{says}”; the server was sent {sent:?}"));
        }
        differences.extend(self.differences_of_the_row(&says, "notified")?);
        Ok(ComparisonOutcome::of(differences, || format!("“{title}”, “{says}”, and the row is there (notified.png)")))
    }
}

/// The small window for jobs has the row, and its "Open Folder" says there what cannot be shown.
fn without_a_window(checks: &GnomeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    extract(checks, session)?;
    let held = hold_when_some_are_finished(session, folder)?;
    close_window(checks, session)?;
    std::thread::sleep(Duration::from_secs(1));
    let (presentation, moved) = (&checks.plan().job_presentation, folder.with_file_name("moved"));
    session.press("button", &words(&presentation.row.cancel))?;
    go_on(session, &held)?;
    let mut differences;
    let says;
    {
        let run = LeftInPlace { checks, session, folder };
        let finished = run.wait_for_the_end("by-itself")?;
        (says, differences) = (finished.says, finished.differences);
        let sentence = in_words(checks, &presentation.ended.cancelled);
        let row_is_there = |capture| windows(session, capture).map(|shown| run.ends().differences_of_an_ended_row(&shown, &sentence, &says, [&presentation.toast.open_folder, &presentation.row.close], capture));
        if !wait_until(|| row_is_there("by-itself").is_ok_and(|differences| differences.is_empty())) {
            differences.extend(row_is_there("by-itself")?);
            return Ok(ComparisonOutcome::Differs(differences));
        }
        fs::rename(folder, &moved).map_err(|error| error.to_string())?;
        session.press("button", &run.open_folder())?;
        let not_shown = render_message(&presentation.toast.folder_not_shown, ARCHIVER.messages).replace(&PlanArgument::Folder.to_string(), MOVED);
        if !wait_until(|| windows(session, "not-shown").is_ok_and(|shown| super::gnome_jobs::is_shown(&shown, &not_shown))) {
            differences.push(format!("nothing says “{not_shown}” in the window for jobs (not-shown.png)"));
        }
        fs::rename(&moved, folder).map_err(|error| error.to_string())?;
        ask_helper(session, &["press-showing", "button", &sentence, &words(&presentation.row.close)])?;
    }
    match session.wait_for_end(Duration::from_secs(10)) {
        Some(ended) if ended == "status 0" => {}
        Some(ended) => differences.push(format!("the app ended with {ended}")),
        None => differences.push("the row was closed and nothing is left, and the app still runs".to_owned()),
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{says}” in the window for jobs, which says of a folder that has moved that it could not be opened; closed, the app ends (by-itself.png, not-shown.png)")))
}
