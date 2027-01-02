//! Runs of either app in which a job asks whether to go ahead (0036 section 4): with folders that the
//! archive does not list, and with more than its disk has room for. Each way out of the question, and
//! what is on the disk after it; the question when the last window has gone; and what a row says while
//! folders are made.
//!
//! The first archive makes 150,000 folders, so that there is time to look, in `/dev/shm`, where that takes
//! seconds. The second says of its entries that they are of eight terabytes, which no disk that this
//! runs on has. What a disk with too few files left has said of it needs one that is made for it, and was
//! looked at by hand (`docs/milestones/m3/`).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use diogenes_ui_model::JobCircumstance;
use diogenes_plan::PlanArgument;

use super::accessibility::AccessibleNode;
use super::job_runs::{ARCHIVE, ask_helper, listed, wait_until, windows, with_session_on};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::AppSession;
use super::{DesktopChecks, quit};
use crate::stage::StagedProduct;

/// Entries of the archive with many folders, and how deep each lies.
const ENTRIES: u32 = 500;
const DEEP: u32 = 300;

/// What of the plan's question is looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GoAheadAbout {
    ManyFolders,
    TooFewBytes,
}

/// How the plan has the question, for a job on [`ARCHIVE`].
#[derive(Debug, Clone)]
pub(super) struct GoAheadShown {
    /// Of the node that has the heading: its role and name.
    pub(super) heading: (&'static str, String),
    /// Which job asks and, a paragraph below it, the body up to its first number and what is after each.
    pub(super) says: Vec<String>,
    pub(super) cancel: String,
    pub(super) proceed: String,
}

/// A heading of the plan's with the number that this run has. Whether its digits are in groups is the locale's
/// affair, and is not looked at.
pub(super) fn filled(heading: &str) -> String {
    heading.replace(&PlanArgument::Folders.to_string(), "150000")
}

fn without_groups(text: &str) -> String {
    text.replace([',', '\u{202f}', '\u{a0}'], "")
}

/// What of a text has to be there word for word: each part between its arguments, and those that are known.
pub(super) fn around_numbers(text: &str) -> Vec<String> {
    let text = text.replace(&PlanArgument::WorkedOn.to_string(), ARCHIVE).replace(&PlanArgument::ItemCount.to_string(), &ENTRIES.to_string()).replace(&PlanArgument::Folders.to_string(), "150000");
    // The next argument, or the end.
    text.split('{').enumerate().map(|(at, part)| if at == 0 { part } else { part.split_once('}').map_or(part, |(_, rest)| rest) }).map(str::to_owned).filter(|part| !part.is_empty()).collect()
}

/// The same of a text with what stands above it, `about`: which job it is (0051 section 2).
pub(super) fn with_the_job_above(about: &str, activity: &str, text: &str) -> Vec<String> {
    // The dump writes a line break so.
    around_numbers(&format!("{}⏎⏎{text}", about.replace(&PlanArgument::Activity.to_string(), activity)))
}

/// Of a line with "{done}" and "{total}".
pub(super) fn before_and_between(line: &str) -> [String; 2] {
    let (before, rest) = line.split_once(&PlanArgument::Done.to_string()).unwrap_or((line, ""));
    [before, rest.split(&PlanArgument::Total.to_string()).next().unwrap_or_default()].map(str::to_owned)
}

/// What a person does about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WayOut {
    Escape,
    Cancel,
    ExtractAnyway,
}

pub(super) fn compare_going_ahead(checks: &dyn DesktopChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = |scenario: &str| PathBuf::from("/dev/shm").join(format!("diogenes-verify-{}-{scenario}", std::process::id()));
    let made = |scenario: &str, arguments: &[&str]| {
        let folder = scratch(scenario);
        fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let archive = folder.join(ARCHIVE);
        super::job_runs::make_with_helper(&[&[arguments[0]], &[&*archive.to_string_lossy()], &arguments[1..]].concat())?;
        Ok(archive)
    };

    let scenario = "job-makes-many-folders";
    let archive = made(scenario, &["archive-of-folders", &ENTRIES.to_string(), &DEEP.to_string()]);
    with_session_on(archive, None, checks, staged, captures, settle_seconds, report, scenario, &scratch(scenario), |session, report| {
        let run = GoingAhead { checks, folder: scratch(scenario), about: GoAheadAbout::ManyFolders };
        if let Err(problem) = checks.show_jobs_as_the_desktop_does(session) {
            return report.compared(scenario, "everything", Err(problem));
        }
        for way_out in [WayOut::Escape, WayOut::Cancel, WayOut::ExtractAnyway] {
            let outcome = run.compare(session, way_out, report);
            report.compared(scenario, format!("asked whether to make so many folders, {way_out:?}"), outcome);
        }
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-has-no-room";
    let archive = made(scenario, &["archive-that-claims", "2000"]);
    with_session_on(archive, None, checks, staged, captures, settle_seconds, report, scenario, &scratch(scenario), |session, report| {
        let run = GoingAhead { checks, folder: scratch(scenario), about: GoAheadAbout::TooFewBytes };
        if let Err(problem) = checks.show_jobs_as_the_desktop_does(session) {
            return report.compared(scenario, "everything", Err(problem));
        }
        let outcome = run.compare(session, WayOut::Escape, report);
        report.compared(scenario, "asked whether to extract without room", outcome);
        report.compared(scenario, "the same, and then quitting", run.compare_without_window(session));
    });
}

#[derive(Debug)]
struct GoingAhead<'a> {
    checks: &'a dyn DesktopChecks,
    folder: PathBuf,
    about: GoAheadAbout,
}

impl GoingAhead<'_> {
    fn ask(&self, session: &AppSession, capture: &str) -> Result<Vec<String>, String> {
        self.checks.extract_selection_here(session)?;
        std::thread::sleep(Duration::from_millis(1500));
        self.compare_question(&windows(session, capture)?)
    }

    /// What it should show and does not.
    fn compare_question(&self, windows: &[AccessibleNode]) -> Result<Vec<String>, String> {
        let GoAheadShown { heading: (role, heading), says, cancel, proceed } = self.checks.go_ahead_shown(self.about)?;
        let find = |holds: &dyn Fn(&AccessibleNode) -> bool| windows.iter().any(|window| window.find(|node| node.is_showing() && holds(node)).is_some());
        let mut differences = Vec::new();
        if !find(&|node| node.role == role && without_groups(&node.name) == heading) {
            differences.push(format!("nothing asks “{heading}”"));
        }
        if !find(&|node| says.iter().all(|part| without_groups(&node.name).contains(&without_groups(part)))) {
            differences.push(format!("no text has all of {says:?}"));
        }
        for button in [cancel, proceed] {
            if !find(&|node| node.role == "button" && node.name == button) {
                differences.push(format!("there is no button “{button}”"));
            }
        }
        Ok(differences)
    }

    /// The window that asks. What shows the job may have a button "Cancel" too.
    fn question_among<'w>(&self, windows: &'w [AccessibleNode]) -> Result<Option<&'w AccessibleNode>, String> {
        let (role, heading) = self.checks.go_ahead_shown(self.about)?.heading;
        Ok(windows.iter().find(|window| window.find(|node| node.role == role && without_groups(&node.name) == heading).is_some()))
    }

    fn is_untouched(&self) -> Vec<String> {
        let there = listed(&self.folder);
        if there == [ARCHIVE] { Vec::new() } else { vec![format!("nothing should be made, and the folder has {} things, {:?} among them", there.len(), there.first())] }
    }

    fn compare(&self, session: &AppSession, way_out: WayOut, report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
        let capture = format!("asked-{way_out:?}").to_lowercase();
        let mut differences = self.ask(session, &capture)?;
        differences.extend(self.is_untouched());
        let shown = self.checks.go_ahead_shown(self.about)?;
        match way_out {
            WayOut::Escape => session.press_keys(&["Escape"])?,
            WayOut::Cancel => {
                let asking = windows(session, &capture)?;
                let Some(question) = self.question_among(&asking)? else { return Ok(ComparisonOutcome::Differs(differences)) };
                session.press_in(&question.name, "button", &shown.cancel)?;
            }
            WayOut::ExtractAnyway => {
                session.press("button", &shown.proceed)?;
                return self.compare_folders_being_made(session, differences, report);
            }
        }
        std::thread::sleep(Duration::from_secs(1));
        if self.compare_question(&windows(session, &format!("{capture}-after"))?)?.is_empty() {
            differences.push("it is still asked".to_owned());
        }
        differences.extend(self.is_untouched());
        Ok(ComparisonOutcome::of(differences, || format!("“{}”, with nothing made; and nothing is made after it", shown.heading.1)))
    }

    /// The worker is stopped in the middle, to see what the row says of it.
    fn compare_folders_being_made(&self, session: &AppSession, mut differences: Vec<String>, report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
        let held = ask_helper(session, &["hold-with", &self.folder.to_string_lossy(), &(ENTRIES / 4).to_string()])?;
        std::thread::sleep(Duration::from_millis(500));
        let [before, after] = self.checks.making_folders_shown();
        let shown = self.checks.windows_with_jobs(session, "making-folders")?;
        let row = shown.iter().find_map(|window| window.find(|node| node.is_showing() && node.name.starts_with(&before) && without_groups(&node.name).ends_with(&format!("{after}150000")))).map(|node| node.name.clone());
        // There are bytes to do too, of which none is done.
        if let ComparisonOutcome::Differs(line) = self.checks.compare_job_line(&shown, 0, &[JobCircumstance::MakesFolders], report)? {
            differences.extend(line);
        }
        if row.is_none() {
            differences.push(format!("no row says “{before}…{after}150000”"));
        }
        if let Some(paused) = self.checks.pause_the_last_job(session, true) {
            paused?;
            std::thread::sleep(Duration::from_millis(500));
            let shown = self.checks.windows_with_jobs(session, "paused-with-folders")?;
            if let ComparisonOutcome::Differs(line) = self.checks.compare_job_line(&shown, 0, &[JobCircumstance::StandsStill, JobCircumstance::MakesFolders], report)? {
                differences.extend(line);
            }
            self.checks.pause_the_last_job(session, false).transpose()?;
        }
        ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;
        let deepest = |number: u32| self.folder.join(format!("{number:03}")).join("d/".repeat(DEEP as usize - 1)).join("f");
        if !wait_until(|| (0..ENTRIES).all(|number| deepest(number).is_file()) && !listed(&self.folder).iter().any(|name| name.starts_with(".diogenes-staging"))) {
            differences.push(format!("not every file is where it should be: the folder has {} things", listed(&self.folder).len()));
        }
        Ok(ComparisonOutcome::of(differences, || format!("“{}” while it made them, and all {ENTRIES} files are there", row.unwrap_or_default())))
    }

    /// Quitting closes the window, and the question stands by itself. On GNOME `gnome_ends` closes a window with another of a job's questions in it.
    fn compare_without_window(&self, session: &mut AppSession) -> Result<ComparisonOutcome, String> {
        let mut differences = self.ask(session, "asked-again")?;
        self.checks.ask_to_quit(session)?;
        std::thread::sleep(Duration::from_millis(1500));
        let shown = windows(session, "without-window")?;
        differences.extend(self.compare_question(&shown)?);
        let Some(question) = self.question_among(&shown)? else { return Ok(ComparisonOutcome::Differs(differences)) };
        if question.role == "frame" && question.name == ARCHIVE {
            differences.push(format!("the window of {ARCHIVE} is there still"));
        }
        session.press_in(&question.name, "button", &self.checks.go_ahead_shown(self.about)?.cancel)?;
        match session.wait_for_end(Duration::from_secs(10)) {
            Some(ended) if ended == "status 0" => {}
            Some(ended) => differences.push(format!("the app ended with {ended}")),
            None => differences.push("the job was stopped, and the app still runs".to_owned()),
        }
        differences.extend(self.is_untouched());
        Ok(ComparisonOutcome::of(differences, || "it stands by itself; “Cancel” stops the job, and the app ends with status 0 and has made nothing".to_owned()))
    }
}
