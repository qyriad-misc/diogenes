//! Runs of the GNOME app in which a job ends: what its window says, what its row and its report have, what is said if there is no window any more, and
//! what becomes of a job whose window closes, or is told to, while it asks something (0027 item 2.3; 0033 sections 4 to 6; 0049).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use archiver_definition::ARCHIVER;
use diogenes_plan::gnome::{GnomeAlertAnswer, GnomeJobAnswer, GnomeJobPresentationPlan, GnomePartRealisation};
use diogenes_plan::{PlanArgument, PlanLabel, PlanMessage, PlanMessageText, render_message};

use super::accessibility::AccessibleNode;
use super::gnome::GnomeChecks;
use super::gnome_jobs::{close_window, extract, extract_and_hold, in_words_of, is_shown, key_of, show_jobs, words};
use super::job_runs::{ask_helper, left_over, listed, make_with_helper, wait_until, windows, with_session_on};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, differences_of_the_log, quit};
use crate::stage::{StagedProduct, repository_root};

/// The first is whole, and large enough for there to be something to look at; the others are damaged.
const FILES: &[&str] = &["whole.bin:300", "torn.bin:1", "a <b>torn<b> one.bin:1"];
const WHOLE: &str = "whole.bin";
const TORN: [&str; 2] = ["torn.bin", "a <b>torn<b> one.bin"];
const ARCHIVE: &str = "torn.zip";
/// Packed by a method that nobody here knows.
const UNREADABLE: &str = "sound.wav";

#[derive(Debug, Clone, Copy)]
pub(super) struct Ends<'a> {
    pub(super) checks: &'a GnomeChecks,
    pub(super) session: &'a AppSession,
    pub(super) folder: &'a Path,
}

pub(super) fn compare_ends(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let made = |scenario: &str, files: &[&str], kind: &str| {
        let folder = scratch.join(scenario);
        fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join(ARCHIVE);
        make_with_helper(&[&[kind, &*archive.to_string_lossy()], files].concat())?;
        Ok(archive)
    };

    let scenario = "job-ends-with-less";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario, FILES, "archive-damaged"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        let ends = Ends { checks, session, folder: &folder };
        report.compared(scenario, "what its window says", ends.in_a_toast());
        report.compared(scenario, "its row, its report and the way out, with keys alone", ends.in_the_row());
        report.compared(scenario, "an end of two classes, by a choice", ends.with_two_classes());
        report.compared(scenario, "quitting with the report open", ends.open_the_report().and_then(|()| quit(session, checks)));
    });

    let scenario = "job-ends-as-chosen";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario, &["whole.bin:1"], "archive"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        let ends = Ends { checks, session, folder: &folder };
        report.compared(scenario, "a plain success", ends.plainly());
        report.compared(scenario, "what was there was kept", ends.as_chosen());
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-ends-and-its-folder-goes";
    let folder = scratch.join(scenario).join(GONE);
    with_session_on(made(&format!("{scenario}/{GONE}"), &["whole.bin:1"], "archive"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        let ends = Ends { checks, session, folder: &folder };
        report.compared(scenario, "“Open Folder” for a folder that is gone", ends.folder_is_gone());
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-leaves-out-what-it-cannot-read";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario, &["readable.txt", UNREADABLE], "archive-packed-otherwise"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        let ends = Ends { checks, session, folder: &folder };
        report.compared(scenario, "the notice over the list", ends.notice());
        report.compared(scenario, "extracting it all the same, with keys alone", ends.one_by_keys());
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-ends-with-less-and-no-window";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario, FILES, "archive-damaged"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        report.compared(scenario, "what is said without a window", without_a_window(checks, session, &folder));
    });

    let scenario = "job-asks-and-its-window-closes";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario, &["whole.bin:1"], "archive"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        report.compared(scenario, "the question, and the job", its_question_outlives_the_window(checks, session, &folder));
    });

    let scenario = "job-asks-and-its-window-stays";
    let folder = scratch.join(scenario);
    with_session_on(made(scenario, &["whole.bin:1"], "archive"), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
        report.compared(scenario, "the window, told to close by the compositor", its_question_keeps_its_window(checks, session, &folder));
    });

    compare_leftover(checks, staged, captures, settle_seconds, report);
}

impl Ends<'_> {
    fn presentation(&self) -> &GnomeJobPresentationPlan {
        &self.checks.plan().job_presentation
    }

    /// Two things are left out.
    fn left_out(&self) -> String {
        left_out(self.checks)
    }

    fn details(&self) -> String {
        words(&self.presentation().row.details)
    }

    /// A window is active only while there is a keyboard, and only an active one says anything.
    pub(super) fn have_a_keyboard(&self) -> Result<(), String> {
        let keyboard = repository_root().join("tools/headless/keyboard.py");
        self.session.ask_for_its_lifetime(&["python3", &keyboard.to_string_lossy(), "wait:3600000"])?;
        std::thread::sleep(Duration::from_secs(1));
        Ok(())
    }

    /// Waits for a toast that says this, and gives what is missing of it.
    pub(super) fn missing_from_the_toast(&self, says: &str, button: &str, capture: &str) -> Result<Vec<String>, String> {
        let toast = |windows: &[AccessibleNode]| windows.iter().any(|window| window.smallest_holding(&|node| node.name == says && node.is_showing(), &|node| node.role == "button" && node.name == button && node.is_showing()).is_some());
        // It is there for five seconds.
        if wait_until(|| windows(self.session, capture).is_ok_and(|shown| toast(&shown))) { Ok(Vec::new()) } else { Ok(vec![format!("no toast says “{says}” with “{button}” ({capture}.png)")]) }
    }

    pub(super) fn wait_for_the_toast_to_go(&self, says: &str) -> Result<Vec<String>, String> {
        if wait_until(|| windows(self.session, "toast-gone").is_ok_and(|shown| !is_shown(&shown, says))) { Ok(Vec::new()) } else { Ok(vec![format!("the toast “{says}” does not go (toast-gone.png)")]) }
    }

    fn in_a_toast(&self) -> Result<ComparisonOutcome, String> {
        self.have_a_keyboard()?;
        extract(self.checks, self.session)?;
        let (says, details) = (self.left_out(), self.details());
        let mut differences = self.missing_from_the_toast(&says, &details, "toast")?;
        differences.extend(self.wait_for_the_toast_to_go(&says)?);
        Ok(ComparisonOutcome::of(differences, || format!("a toast with “{says}” and “{details}”, which goes by itself (toast.png)")))
    }

    fn differences_of_the_row(&self, shown: &[AccessibleNode], says: &str, capture: &str) -> Vec<String> {
        let (row, sentence) = (&self.presentation().row, in_words_of(self.checks, &self.presentation().ended.completed, ARCHIVE));
        self.differences_of_an_ended_row(shown, &sentence, says, [&row.details, &row.close], capture)
    }

    /// `sentence` is how it ended, and `says` what there is to tell besides.
    pub(super) fn differences_of_an_ended_row(&self, shown: &[AccessibleNode], sentence: &str, says: &str, buttons: [&PlanLabel; 2], capture: &str) -> Vec<String> {
        let row = &self.presentation().row;
        let mut differences: Vec<String> = [sentence, says].into_iter().filter(|text| !is_shown(shown, text)).map(|text| format!("the row does not say “{text}” ({capture}.png)")).collect();
        let button = |name: &str| shown.iter().any(|window| window.find(|node| node.role == "button" && node.name == name && node.description == sentence && node.is_showing()).is_some());
        differences.extend(buttons.map(words).into_iter().filter(|name| !button(name)).map(|name| format!("the row has no button “{name}” ({capture}.png)")));
        if button(&words(&row.cancel)) || shown.iter().any(|window| window.find(|node| node.role == "progress bar" && node.is_showing()).is_some()) {
            differences.push(format!("the job has ended, and its row still has a bar or can be cancelled ({capture}.png)"));
        }
        differences
    }

    /// `role`: "table row" in the list, or "toggle button" for that of the jobs, from which the popover was opened.
    fn has_the_keyboard(&self, role: &str, capture: &str) -> Result<Vec<String>, String> {
        let shown = windows(self.session, capture)?;
        let has_it = shown.iter().any(|window| window.find(|node| node.role == role && node.has_state("focused")).is_some());
        Ok(if has_it { Vec::new() } else { vec![format!("no {role} has the keyboard ({capture}.png)")] })
    }

    /// The popover gives the keyboard to its first button, which is "Details", and the next is "Close".
    fn in_the_row(&self) -> Result<ComparisonOutcome, String> {
        let says = self.left_out();
        let mut differences = self.differences_of_the_row(&show_jobs(self.checks, self.session, "row")?, &says, "row");
        self.session.press_keys(&["Return", "wait:700"])?;
        differences.extend(differences_of_the_report(self.checks, &windows(self.session, "report")?, "report"));
        // The second of the two, which is copied, and pasted where a text can be read again.
        self.session.press_keys(&["Down", "Down", "wait:200", "Ctrl+c", "wait:300"])?;
        differences.extend(self.has_the_keyboard("list item", "report-by-keys")?);
        self.session.press_keys(&["Escape", "wait:700"])?;
        differences.extend(self.has_the_keyboard("toggle button", "after-the-report")?);
        show_jobs(self.checks, self.session, "row-again")?;
        self.session.press_keys(&["Tab", "Return", "wait:700"])?;
        differences.extend(self.is_pasted()?);
        let after = windows(self.session, "put-away")?;
        let jobs = self.checks.jobs_button()?;
        if after.iter().any(|window| window.find(|node| node.role == "toggle button" && node.name == jobs && node.is_showing()).is_some()) {
            differences.push(format!("the only row was closed, and “{jobs}” is still there (put-away.png)"));
        }
        differences.extend(self.has_the_keyboard("table row", "put-away")?);
        Ok(ComparisonOutcome::of(differences, || format!("“{says}”, and a report that names both and says why; closed, the row is gone, and the list has the keyboard (row.png, report.png)")))
    }

    /// What Ctrl+C took out of the report, in the entry of the search. Then that is closed.
    fn is_pasted(&self) -> Result<Vec<String>, String> {
        self.session.press_keys(&["Ctrl+f", "wait:500", "Ctrl+v", "wait:500"])?;
        windows(self.session, "pasted")?;
        let pasted = ask_helper(self.session, &["text-of", "entry"])?;
        self.session.press_keys(&["Escape", "wait:500"])?;
        let is_a_row = TORN.iter().any(|name| pasted.starts_with(name)) && pasted.contains("damaged");
        Ok(if is_a_row { Vec::new() } else { vec![format!("Ctrl+C in the report should copy the row that has the keyboard, with its reason; what is pasted is {pasted:?} (pasted.png)")] })
    }

    fn skip(&self) -> Result<(), String> {
        let plan = &self.checks.plan().job_questions.name_taken;
        let skip = plan.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip)).ok_or("the plan has no button that skips")?;
        let heading = words(&plan.dialog.heading).replace(&PlanArgument::Name.to_string(), WHOLE);
        if !wait_until(|| windows(self.session, "asks").is_ok_and(|shown| is_shown(&shown, &heading))) {
            return Err(format!("nothing asks “{heading}” (asks.png)"));
        }
        std::thread::sleep(Duration::from_millis(u64::from(plan.unanswerable_for_ms) + 300));
        self.session.press("button", &words(&skip.label))
    }

    /// Extracted again, the whole file is there already.
    fn with_two_classes(&self) -> Result<ComparisonOutcome, String> {
        extract(self.checks, self.session)?;
        self.skip()?;
        let ended = &self.presentation().ended;
        let says = format!("{} {}", in_full(&ended.left_out_many).replace(&PlanArgument::Count.to_string(), "2"), in_full(&ended.kept_as_chosen_one));
        let mut differences = self.missing_from_the_toast(&says, &self.details(), "two-classes-toast")?;
        differences.extend(self.wait_for_the_toast_to_go(&says)?);
        differences.extend(self.differences_of_the_row(&show_jobs(self.checks, self.session, "two-classes-row")?, &says, "two-classes-row"));
        self.session.press_keys(&["Escape", "wait:300"])?;
        Ok(ComparisonOutcome::of(differences, || format!("“{says}”, in the toast and in the row (two-classes-toast.png)")))
    }

    fn open_the_report(&self) -> Result<(), String> {
        show_jobs(self.checks, self.session, "before-quitting")?;
        self.session.press_keys(&["Return", "wait:700"])?;
        let differences = differences_of_the_report(self.checks, &windows(self.session, "quits-with-the-report")?, "quits-with-the-report");
        // It has one section more than that has.
        if differences.iter().any(|difference| difference.starts_with("no report")) { Err(differences.join("; ")) } else { Ok(()) }
    }

    pub(super) fn no_row(&self, capture: &str) -> Result<Vec<String>, String> {
        let jobs = self.checks.jobs_button()?;
        let shown = windows(self.session, capture)?;
        let is_there = shown.iter().any(|window| window.find(|node| node.role == "toggle button" && node.name == jobs && node.is_showing()).is_some());
        Ok(if is_there { vec![format!("nothing needs attention, and “{jobs}” is there ({capture}.png)")] } else { Vec::new() })
    }

    fn plainly(&self) -> Result<ComparisonOutcome, String> {
        self.have_a_keyboard()?;
        extract(self.checks, self.session)?;
        let toast = &self.presentation().toast;
        let (says, open) = (in_words_of(self.checks, &toast.completed, ARCHIVE), words(&toast.open_folder));
        let mut differences = self.missing_from_the_toast(&says, &open, "plain")?;
        differences.extend(self.no_row("plain-row")?);
        differences.extend(self.wait_for_the_toast_to_go(&says)?);
        Ok(ComparisonOutcome::of(differences, || format!("a toast with “{says}” and “{open}”, and no row (plain.png)")))
    }

    /// The folder is deleted between the end of the job and the press of the button.
    fn folder_is_gone(&self) -> Result<ComparisonOutcome, String> {
        self.have_a_keyboard()?;
        extract(self.checks, self.session)?;
        let toast = &self.presentation().toast;
        let (done, open) = (in_words_of(self.checks, &toast.completed, ARCHIVE), words(&toast.open_folder));
        let missing = self.missing_from_the_toast(&done, &open, "done")?;
        if !missing.is_empty() {
            return Ok(ComparisonOutcome::Differs(missing));
        }
        fs::remove_dir_all(self.folder).map_err(|error| error.to_string())?;
        self.session.press("button", &open)?;
        let says = render_message(&toast.folder_not_shown, ARCHIVER.messages).replace(&PlanArgument::Folder.to_string(), GONE);
        let is_told = wait_until(|| windows(self.session, "not-shown").is_ok_and(|shown| is_shown(&shown, &says)));
        let is_logged = self.session.printed_by_the_app()?.iter().any(|line| line.contains(NOT_SHOWN.holds) && line.contains(GONE));
        let differences = [(is_told, format!("nothing says “{says}” (not-shown.png)")), (is_logged, "the log does not say why (session.log)".to_owned())];
        Ok(ComparisonOutcome::of(differences.into_iter().filter(|(is_so, _)| !is_so).map(|(_, says)| says).collect(), || format!("“{says}”, in a toast of the window where it was pressed (not-shown.png)")))
    }

    fn notice(&self) -> Result<ComparisonOutcome, String> {
        let parts = self.checks.window().parts.iter();
        let banner = parts.filter_map(|part| if let GnomePartRealisation::Banner(banner) = &part.realised_as { Some(banner) } else { None }).next().ok_or("the plan has no notice")?;
        let notice = render_message(&banner.message, ARCHIVER.messages);
        let shown = windows(self.session, "notice")?;
        let mut differences = Vec::new();
        if !is_shown(&shown, &notice) {
            differences.push(format!("the window does not say “{notice}” (notice.png)"));
        }
        if !is_shown(&shown, UNREADABLE) {
            differences.push(format!("{UNREADABLE} is not in the list (notice.png)"));
        }
        Ok(ComparisonOutcome::of(differences, || format!("“{notice}”, over the list with that file in it (notice.png)")))
    }

    /// One thing is left out, and is told as one.
    fn one_by_keys(&self) -> Result<ComparisonOutcome, String> {
        self.have_a_keyboard()?;
        let extract_here = self.checks.plan().actions.iter().find(|action| action.name.id == archiver_definition::ArchiverAction::ExtractHere.id()).ok_or("the plan does not have Extract Here")?;
        let key = extract_here.label.access_key.ok_or("the plan gives Extract Here no access key")?.to_string();
        self.session.press_keys(&["Ctrl+a", "wait:200", "Menu", "wait:500", &key])?;
        let says = render_message(&self.presentation().ended.left_out_one, ARCHIVER.messages);
        let mut differences = self.missing_from_the_toast(&says, &self.details(), "one")?;
        differences.extend(self.wait_for_the_toast_to_go(&says)?);
        if listed(self.folder).iter().filter(|name| *name != ARCHIVE).ne(["readable.txt"]) {
            differences.push(format!("readable.txt alone should be beside the archive; there are {}", quoted_list(&listed(self.folder))));
        }
        Ok(ComparisonOutcome::of(differences, || format!("a toast with “{says}”, and the other file is there (one.png)")))
    }

    fn as_chosen(&self) -> Result<ComparisonOutcome, String> {
        extract(self.checks, self.session)?;
        self.skip()?;
        let says = render_message(&self.presentation().ended.kept_as_chosen_one, ARCHIVER.messages);
        let mut differences = self.missing_from_the_toast(&says, &words(&self.presentation().toast.open_folder), "as-chosen")?;
        differences.extend(self.no_row("as-chosen-row")?);
        differences.extend(left_over(self.folder));
        Ok(ComparisonOutcome::of(differences, || format!("a toast with “{says}”, and no row (as-chosen.png)")))
    }
}

fn left_out(checks: &GnomeChecks) -> String {
    render_message(&checks.plan().job_presentation.ended.left_out_many, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &TORN.len().to_string())
}

/// With its full stop, as where another sentence follows.
fn in_full(message: &PlanMessage) -> String {
    let PlanMessage { text, .. } = message.clone();
    let text: PlanMessageText = text;
    render_message(&PlanMessage { text, shows_final_full_stop: true }, ARCHIVER.messages)
}

/// Each class' sentence, and below that each thing, whatever its name is like.
fn differences_of_the_report(checks: &GnomeChecks, shown: &[AccessibleNode], capture: &str) -> Vec<String> {
    let plan = &checks.plan().job_presentation.report;
    let (title, archive) = (words(&plan.title), words(&plan.subtitle).replace(&PlanArgument::WorkedOn.to_string(), ARCHIVE));
    let dialog = shown.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "dialog" || node.role == "frame").filter(|node| node.name == title).last();
    let Some(dialog) = dialog else { return vec![format!("no report “{title}” is open ({capture}.png)")] };
    let mut differences = Vec::new();
    if dialog.find(|node| node.name == archive && node.is_showing()).is_none() {
        differences.push(format!("the report does not say that it is about {archive} ({capture}.png)"));
    }
    let lines: Vec<String> = dialog.walk().filter(|node| node.role == "list item").map(|item| item.name.clone()).collect();
    if lines.first() != Some(&left_out(checks)) || lines.len() != 1 + TORN.len() {
        differences.push(format!("the report should have “{}” and {} things below; it has {} ({capture}.png)", left_out(checks), TORN.len(), quoted_list(&lines)));
    }
    let says_why = |name: &str| dialog.find(|node| node.role == "list item" && node.name == name && node.find(|below| below.name.contains("damaged")).is_some()).is_some();
    differences.extend(TORN.iter().filter(|name| !says_why(name)).map(|name| format!("the report does not say why “{name}” is not there ({capture}.png)")));
    differences
}

/// The session has no notification server, so the small window for jobs has the row, and keeps the app until that was read.
fn without_a_window(checks: &GnomeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    let held = extract_and_hold(checks, session, folder)?;
    close_window(checks, session)?;
    std::thread::sleep(Duration::from_millis(500));
    ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;

    let row = &checks.plan().job_presentation.row;
    let says = left_out(checks);
    let mut differences;
    {
        let ends = Ends { checks, session, folder };
        if !wait_until(|| windows(session, "by-itself").is_ok_and(|shown| is_shown(&shown, &says))) {
            return Ok(ComparisonOutcome::Differs(vec![format!("nothing says “{says}” (by-itself.png)")]));
        }
        differences = differences_of_the_log(session, TORN.len())?;
        differences.extend(ends.differences_of_the_row(&windows(session, "by-itself")?, &says, "by-itself"));
        session.press("button", &words(&row.details))?;
        std::thread::sleep(Duration::from_secs(1));
        differences.extend(differences_of_the_report(checks, &windows(session, "report-by-itself")?, "report-by-itself"));
        // Told to quit, the report goes, and the row that nobody has read stays (0053 section 8).
        checks.ask_to_quit(session)?;
        std::thread::sleep(Duration::from_secs(1));
        if let Some(ended) = session.app_has_ended() {
            return Ok(ComparisonOutcome::Differs(vec![format!("told to quit, the app ended ({ended}) with an end that nobody had put away")]));
        }
        let told = windows(session, "told-to-quit")?;
        differences.extend(ends.differences_of_the_row(&told, &says, "told-to-quit"));
        if differences_of_the_report(checks, &told, "told-to-quit").iter().all(|difference| !difference.starts_with("no report")) {
            differences.push("told to quit, the report is still open (told-to-quit.png)".to_owned());
        }
        session.press("button", &words(&row.details))?;
        std::thread::sleep(Duration::from_secs(1));
        differences.extend(differences_of_the_report(checks, &windows(session, "report-again")?, "report-again"));
        session.press_keys(&["Escape", "wait:500"])?;
        let sentence = in_words_of(checks, &checks.plan().job_presentation.ended.completed, ARCHIVE);
        if let Some(ended) = session.app_has_ended() {
            return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}) with the report, and the row was still there")]));
        }
        ask_helper(session, &["press-showing", "button", &sentence, &words(&row.close)])?;
    }
    match session.wait_for_end(Duration::from_secs(10)) {
        Some(ended) if ended == "status 0" => {}
        Some(ended) => differences.push(format!("the app ended with {ended}")),
        None => differences.push("the row was closed and nothing is left, and the app still runs".to_owned()),
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{says}” in the window for jobs, with its report over it; told to quit, the report goes and the row stays; the app ends when that is closed (by-itself.png, report-by-itself.png, told-to-quit.png)")))
}

const WAS_THERE: &str = "was there";

/// Has a job ask about a name that is taken, waits until that takes an answer, so that closing it could be one, and gives its heading.
fn ask_about_a_taken_name(checks: &GnomeChecks, session: &AppSession, folder: &Path) -> Result<String, String> {
    fs::write(folder.join(WHOLE), WAS_THERE).map_err(|error| error.to_string())?;
    extract(checks, session)?;
    let plan = &checks.plan().job_questions.name_taken;
    let heading = words(&plan.dialog.heading).replace(&PlanArgument::Name.to_string(), WHOLE);
    if !wait_until(|| windows(session, "asks").is_ok_and(|shown| is_shown(&shown, &heading))) {
        return Err(format!("nothing asks “{heading}” (asks.png)"));
    }
    std::thread::sleep(Duration::from_millis(u64::from(plan.unanswerable_for_ms) + 500));
    Ok(heading)
}

/// As Alt+F4 and the overview do on GNOME: a request from the compositor, which only a person makes.
fn close_by_the_compositor(session: &AppSession, title: &str) -> Result<(), String> {
    session.ask(&["swaymsg", &format!("[title=\"^{title}$\"] kill")])?;
    std::thread::sleep(Duration::from_millis(700));
    Ok(())
}

/// A person who tells the window to close has closed nothing and answered nothing, and what they had typed is there (0049 section 1).
fn its_question_keeps_its_window(checks: &GnomeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    const TYPED: &str = "typed.bin";
    let heading = ask_about_a_taken_name(checks, session, folder)?;
    let plan = &checks.plan().job_questions.name_taken;
    session.press_keys(&[&key_of(&plan.keep_both.expander)?, "wait:300", &format!("type:{TYPED}"), "wait:300"])?;
    let mut differences = Vec::new();
    for capture in ["told-to-close", "told-again"] {
        close_by_the_compositor(session, ARCHIVE)?;
        if let Some(ended) = session.app_has_ended() {
            return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended})")]));
        }
        let shown = windows(session, capture)?;
        if !shown.iter().any(|window| window.name == ARCHIVE && window.find(|node| node.name == heading && node.is_showing()).is_some()) {
            differences.push(format!("the window of {ARCHIVE} does not ask “{heading}” any more ({capture}.png)"));
            return Ok(ComparisonOutcome::Differs(differences));
        }
        let typed = ask_helper(session, &["text-of", "text"])?;
        if typed.trim() != TYPED {
            differences.push(format!("“{TYPED}” was typed, and now there is {typed:?} ({capture}.png)"));
        }
    }

    let skip = plan.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip)).ok_or("the plan has no button that skips")?;
    session.press("button", &words(&skip.label))?;
    std::thread::sleep(Duration::from_secs(1));
    if fs::read_to_string(folder.join(WHOLE)).ok().as_deref() != Some(WAS_THERE) || folder.join(TYPED).exists() {
        differences.push(format!("{WHOLE} was to be skipped; the folder has {:?}", listed(folder)));
    }
    close_by_the_compositor(session, ARCHIVE)?;
    match session.wait_for_end(Duration::from_secs(20)) {
        Some(ended) if ended == "status 0" => {}
        Some(ended) => differences.push(format!("the app ended with {ended}")),
        None => differences.push("the question was answered, and the window did not close then".to_owned()),
    }
    differences.extend(left_over(folder));
    Ok(ComparisonOutcome::of(differences, || "told twice, the window and its question stayed, with the name that was typed; answered, it closed at the first request (told-again.png)".to_owned()))
}

/// A program's close is no answer either: the job goes on, and its question is there without the window (0027 item 2.3; 0049 section 4).
fn its_question_outlives_the_window(checks: &GnomeChecks, session: &mut AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
    let heading = ask_about_a_taken_name(checks, session, folder)?;
    let (plan, file) = (&checks.plan().job_questions.name_taken, folder.join(WHOLE));
    close_window(checks, session)?;
    std::thread::sleep(Duration::from_millis(u64::from(plan.unanswerable_for_ms) + 1000));
    if let Some(ended) = session.app_has_ended() {
        return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}): the question went with the window, and the job with that")]));
    }
    let shown = windows(session, "without-its-window")?;
    let mut differences = Vec::new();
    if shown.iter().any(|window| window.name == ARCHIVE) {
        differences.push(format!("the window of {ARCHIVE} is still there (without-its-window.png)"));
    }
    if !is_shown(&shown, &heading) {
        differences.push(format!("nothing asks “{heading}” any more (without-its-window.png)"));
        return Ok(ComparisonOutcome::Differs(differences));
    }
    let replace = plan.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace)).ok_or("the plan has no button that replaces")?;
    session.press("button", &words(&replace.label))?;
    match session.wait_for_end(Duration::from_secs(20)) {
        Some(ended) if ended == "status 0" => {}
        Some(ended) => differences.push(format!("the app ended with {ended}")),
        None => differences.push("the job was let go on, and the app still runs".to_owned()),
    }
    if fs::metadata(&file).map(|file| file.len()).ok() != Some(1_000_000) {
        differences.push(format!("the file was to be replaced; the folder has {:?}", listed(folder)));
    }
    differences.extend(left_over(folder));
    Ok(ComparisonOutcome::of(differences, || "the window went, the question stayed, and with its answer the job was done and the app ended (without-its-window.png)".to_owned()))
}

/// The folder in which an archive was extracted and that is not there any more.
const GONE: &str = "a folder <b>that is gone";
/// With the reason that GTK gives, which no toast has.
pub(super) const NOT_SHOWN: SessionNoise = SessionNoise { holds: "could not be shown: ", because: "`job-ends-and-its-folder-goes` asks for a folder that it has deleted, and the log says why it could not be shown (0033 amendment 57)" };

const LEFTOVER: &str = "leftover-of-an-earlier-run";
const LOGGED: [SessionNoise; 2] = [
    SessionNoise { holds: "may have left unfinished files have been missing for a long time", because: "the log has every finding of the sweep, also the one that the window tells (0033 section 6)" },
    SessionNoise { holds: "the folder it is in is not there; is its disk connected?", because: "as above, of the job whose disk went yesterday" },
];

/// The journals of two jobs are written between two runs of one session. The disk of one has not been there for half a year, and that of the other
/// is away since yesterday.
fn compare_leftover(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let request = |captures: PathBuf| SessionRequest { staged, desktop: checks.desktop(), scenario: LEFTOVER, arguments: Vec::new(), captures, settle_seconds, worker: None, instead: None };
    let state = match AppSession::start(&request(captures.join(LEFTOVER).join("before"))) {
        Ok(session) => {
            let state = session.state();
            session.stop_and_keep();
            state
        }
        Err(failure) => return report.compared(LEFTOVER, "everything", Err(failure.to_string())),
    };
    let missing = [1, 2].map(|job| format!("/nowhere/a disk in a drawer/.diogenes-staging-{job:032x}"));
    let written = || -> std::io::Result<()> {
        let journals = state.join("diogenes/jobs");
        fs::create_dir_all(&journals)?;
        for (job, days) in [(1, 180), (2, 1)] {
            let journal = journals.join(format!("{job:032x}.journal"));
            fs::write(&journal, format!(r#"{{"job":"{job:032x}","places":[{{"os":{{"Unix":{:?}}}}}]}}"#, missing[job - 1].as_bytes()))?;
            File::options().write(true).open(&journal)?.set_modified(SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60))?;
        }
        Ok(())
    };
    if let Err(error) = written() {
        return report.compared(LEFTOVER, "everything", Err(format!("no journal could be written: {error}")));
    }
    match AppSession::start(&request(captures.join(LEFTOVER))) {
        Ok(mut session) => {
            report.compared(LEFTOVER, "what the first window says of it", tells_of_the_leftovers(checks, &session, &missing));
            report.compared(LEFTOVER, "quitting", quit(&mut session, checks));
            report.compared(LEFTOVER, "what the app printed", compare_printed(&session, &[checks.session_noise(), &LOGGED].concat()));
            session.stop();
        }
        Err(failure) => report.compared(LEFTOVER, "everything", Err(failure.to_string())),
    }
}

fn tells_of_the_leftovers(checks: &GnomeChecks, session: &AppSession, [given_up, away]: &[String; 2]) -> Result<ComparisonOutcome, String> {
    let plan = &checks.plan().job_presentation.leftover;
    let (heading, close, open) = (words(&plan.heading), words(&checks.plan().job_presentation.row.close), words(&plan.open_folder));
    // As the dump writes a break.
    let text = |place: &str, becomes| format!("{place}⏎{}", render_message(becomes, ARCHIVER.messages));
    let texts = [text(given_up, &plan.given_up), text(away, &plan.folder_not_there)];
    let shown = show_jobs(checks, session, "leftover")?;
    let mut differences: Vec<String> = [&heading, &texts[0], &texts[1]].into_iter().filter(|text| !is_shown(&shown, text)).map(|text| format!("no row says “{text}” (leftover.png)")).collect();
    // Of neither is there a folder to show.
    if is_shown(&shown, &open) {
        differences.push(format!("the folders are not there, and “{open}” is offered (leftover.png)"));
    }
    for left in [1, 0] {
        ask_helper(session, &["press-showing", "button", &heading, &close])?;
        std::thread::sleep(Duration::from_millis(700));
        let shown = windows(session, &format!("leftover-closed-{left}-left"))?;
        let still_there = texts.iter().filter(|text| is_shown(&shown, text)).count();
        if still_there != left {
            differences.push(format!("one row was closed and {left} should be left; there are {still_there} (leftover-closed-{left}-left.png)"));
        }
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{heading}” twice, each with the place and what becomes of it, and neither offers a folder that is not there; closed, they are gone (leftover.png)")))
}
