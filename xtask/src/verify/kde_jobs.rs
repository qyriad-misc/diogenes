//! Runs of the KDE app with a job in them, against what `plans/kde/plan.rs` says of jobs: where
//! one shows with Plasma's list of jobs and without, what it asks, and how long the process lives
//! for it (0012 Deferred 3; 0027 items 3–5).
//!
//! The session has no Plasma, so `tools/headless/job-view-server.py` stands in for its list of
//! jobs. What that was sent is compared; what Plasma would make of it is not known here.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::ArchiverOperation;
use diogenes_plan::kde::{KdeActionEffect, KdeActionName, KdeGatheringDialog, KdeJobPlan, KdeJobQuestionCancel};
use diogenes_plan::{PlanArgument, PlanLabel, render_label, render_message};
use diogenes_ui_model::JobCircumstance;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::accessibility::{AccessibleNode, read_applications};
use super::job_runs::{ARCHIVE, LARGE, PATIENCE, SMALL, ask_helper, left_over, listed, wait_until, windows, with_session};
use super::against_plan_kde::compare_job_line;
use super::kde::{KdeChecks, compare_file_dialog};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SESSION_LOG};
use super::{BusObject, call, quit};
use crate::stage::{StagedProduct, repository_root};

/// What of KDE's own words is looked for, as KDE Frameworks 6.33 and KIO have them in English. No
/// plan has them, and the running app cannot be asked (`KDE_ACTION_WORDS` says why).
mod kde_says {
    pub const STOP_IN_THE_WINDOW: &str = "Stop";
    pub const CANCEL: &str = "Cancel";
    pub const PAUSE: &str = "Pause";
    pub const SKIP: &str = "Skip";
    pub const OVERWRITE: &str = "Overwrite";
    pub const RENAME: &str = "Rename";
    pub const APPLY_TO_ALL: &str = "Apply to All";
    pub const APPLY_TO_ALL_KEY: &str = "Alt+y";
    pub const OK: &str = "OK";
}

/// `KJob::Killable | KJob::Suspendable`.
const CAPABILITIES: u32 = 3;
/// `KJob::KilledJobError`, at which Plasma takes a job off its list without a word.
const KILLED: u32 = 1;

/// Who shows jobs in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobViewServer {
    /// KDE does it itself, in a window.
    Absent,
    /// A stand-in for Plasma's.
    Present,
}

/// How the last window goes, with a job running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LastWindowGoes {
    ByClosing,
    /// By a script, from a window with two tabs, whom nobody is to ask about them.
    ByQuitOverTheBus,
}

/// What becomes of the job then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobGoes {
    ToItsEnd,
    /// Somebody presses Cancel where it is shown.
    Cancelled,
}

#[derive(Debug)]
struct JobRun<'a> {
    checks: &'a KdeChecks,
    scenario: &'static str,
    server: JobViewServer,
    window: LastWindowGoes,
    job: JobGoes,
    folder: PathBuf,
}

/// A line of the stand-in's log.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(super) struct JobViewEvent {
    pub(super) did: String,
    /// Counts from 1, in the order in which the views were asked for.
    #[serde(default)]
    pub(super) job: u32,
    #[serde(default)]
    app: String,
    #[serde(default)]
    capabilities: u32,
    #[serde(default)]
    pub(super) hints: Map<String, Value>,
    #[serde(default)]
    pub(super) properties: Map<String, Value>,
    #[serde(default)]
    pub(super) error: u32,
    #[serde(default)]
    message: String,
}

pub(super) fn compare_jobs(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    use {JobGoes::*, JobViewServer::*, LastWindowGoes::*};
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-jobs-{}", std::process::id()));
    let runs = [
        ("job-in-kde-s-window", Absent, ByQuitOverTheBus, ToItsEnd),
        ("job-cancelled-in-kde-s-window", Absent, ByClosing, Cancelled),
        ("job-in-plasma-s-list", Present, ByQuitOverTheBus, ToItsEnd),
        ("job-cancelled-in-plasma-s-list", Present, ByClosing, Cancelled),
    ];
    for (scenario, server, window, job) in runs {
        let run = JobRun { checks, scenario, server, window, job, folder: scratch.join(scenario) };
        with_session(checks, staged, captures, settle_seconds, report, scenario, &run.folder, &[LARGE, SMALL], |session, report| run.compare(session, report));
    }
    let scenario = "listing-without-end";
    with_session(checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), &[], |session, report| {
        report.compared(scenario, "the last window closes", compare_listing_without_end(checks, session));
    });

    let scenario = "job-stopped-by-keyboard";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &[LARGE, SMALL], |session, report| {
        report.compared(scenario, "Stop in the window, by its key alone", compare_stop_by_keyboard(checks, &folder, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let taken = [("one.bin", 1), ("two.bin", 1), ("three.bin", 1), ("four.bin", 1)];
    let each = [KdePress { apply_to_all: false, button: kde_says::SKIP }, KdePress { apply_to_all: false, button: kde_says::OVERWRITE }, KdePress { apply_to_all: false, button: kde_says::CANCEL }];
    let for_all = [KdePress { apply_to_all: true, button: kde_says::OVERWRITE }];
    let some_for_all = [KdePress { apply_to_all: false, button: kde_says::OVERWRITE }, KdePress { apply_to_all: true, button: kde_says::SKIP }];
    let renamed = [KdePress { apply_to_all: false, button: kde_says::RENAME }, KdePress { apply_to_all: true, button: kde_says::RENAME }];
    for (scenario, presses) in [("job-asks", &each[..]), ("job-asks-once", &for_all[..]), ("job-leaves-out", &some_for_all[..]), ("job-asks-for-names", &renamed[..])] {
        let folder = scratch.join(scenario);
        with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &taken, |session, report| {
            compare_name_taken(checks, scenario, &folder, session, presses, report);
            if scenario == "job-asks-once" {
                report.compared(scenario, "the dialog that asks where to extract to", compare_folder_dialog(checks, session));
            }
            report.compared(scenario, "quitting", quit(session, checks));
        });
    }
    let scenario = "job-asks-about-a-folder";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &taken[..1], |session, report| {
        report.compared(scenario, "a folder has the name", compare_name_taken_by_a_folder(checks, &folder, taken[0].0, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    super::kde_left_in_place::compare_left_in_place(checks, staged, captures, settle_seconds, &scratch, report);
    super::kde_ends::compare_ends(checks, staged, captures, settle_seconds, &scratch, report);
    let _ = fs::remove_dir_all(&scratch);
}

/// A job that serves only the document keeps nothing (0027 item 3.5): its window closes, and the app ends.
fn compare_listing_without_end(checks: &KdeChecks, session: &mut AppSession) -> Result<ComparisonOutcome, String> {
    if let Some(ended) = session.app_has_ended() {
        return Err(format!("the app ended by itself, with {ended}"));
    }
    close_window(checks, session)?;
    // The host kills a worker that does not hear the cancel after two seconds, and the job is over
    // then. An app that waited for it would end too, but not before.
    Ok(match session.wait_for_end(Duration::from_millis(1500)) {
        Some(ended) if ended == "status 0" => ComparisonOutcome::Pass("with its window, though the archive was still being read, the app ended with status 0".to_owned()),
        Some(ended) => ComparisonOutcome::Differs(vec![format!("the app ended with {ended}")]),
        None => ComparisonOutcome::Differs(vec!["the last window has closed, and a second and a half later the app still runs, for a listing that never ends".to_owned()]),
    })
}

/// The button that stops a job goes when it is pressed, and has the keyboard then. The list has to have it after that, or no key
/// would do anything.
fn compare_stop_by_keyboard(checks: &KdeChecks, folder: &Path, session: &AppSession) -> Result<ComparisonOutcome, String> {
    // Without Plasma, KDE's window for the job would have the keyboard.
    start_job_view_server(session, &session.capture("job-views.jsonl"))?;
    extract(checks, session)?;
    let held = ask_helper(session, &["hold", &folder.to_string_lossy()])?;
    std::thread::sleep(Duration::from_secs(1));

    let has_keyboard = |windows: &[AccessibleNode], role: &str, name: &str| {
        windows.iter().any(|window| window.find(|node| node.role == role && (name.is_empty() || node.name == name) && node.is_showing() && node.has_state("focused")).is_some())
    };
    let mut is_reached = false;
    for _ in 0..12 {
        session.press_keys(&["Tab", "wait:100"])?;
        is_reached = has_keyboard(&windows(session, "on-the-way")?, "button", kde_says::STOP_IN_THE_WINDOW);
        if is_reached {
            break;
        }
    }
    let mut differences = Vec::new();
    if is_reached {
        session.press_keys(&["Space"])?;
        std::thread::sleep(Duration::from_secs(1));
        let after = windows(session, "stopped")?;
        if after.iter().any(|window| window.find(|node| node.role == "button" && node.name == kde_says::STOP_IN_THE_WINDOW && node.is_showing()).is_some()) {
            differences.push("the job's row is still there".to_owned());
        }
        if !has_keyboard(&after, "tree", "") {
            differences.push("the job's row has gone, and the list does not have the keyboard".to_owned());
        }
    } else {
        differences.push(format!("Tab does not come to “{}”", kde_says::STOP_IN_THE_WINDOW));
    }
    ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;
    Ok(ComparisonOutcome::of(differences, || format!("Tab came to “{}”, Space pressed it, and the list has the keyboard again", kde_says::STOP_IN_THE_WINDOW)))
}

pub(super) fn close_window(checks: &KdeChecks, session: &AppSession) -> Result<(), String> {
    checks.activate(session, catalog_action(checks, KdeActionEffect::CloseTabElseWindow)?)
}

pub(super) fn catalog_action(checks: &KdeChecks, effect: KdeActionEffect) -> Result<&KdeActionName, String> {
    checks.plan().catalog_actions.iter().find(|action| action.effect == effect).map(|action| &action.name).ok_or_else(|| format!("the plan has no command with the effect {effect:?}"))
}

pub(super) fn extract(checks: &KdeChecks, session: &AppSession) -> Result<(), String> {
    ask_helper(session, &["select-all"])?;
    let id = archiver_definition::ArchiverAction::ExtractHere.id();
    let planned = checks.plan().actions.iter().find(|action| action.action == id).ok_or("the plan has no action that extracts here")?;
    checks.activate(session, &planned.name)
}

/// What KIO writes if it asked who shows jobs and got no answer (`kuiserverv2jobtracker.cpp` of KJobWidgets and `KIO::JobTracker`, 6.33.0). Then it shows the job
/// in a window of its own, whoever has the names by the time that is looked at.
const KIO_FOUND_NO_LIST: &str = "Failed to check which JobView API is supported";

/// Looked at only if something differs, and in what was printed since something stands in for Plasma's list: before that the line is true, and KIO asks again
/// when the names come. After it, it is the reason of the rest. On the floor, Qt 6.11, that comes about now and then, and nobody knows why.
fn kio_found_the_list(printed: &[String]) -> ComparisonOutcome {
    let said: Vec<_> = printed.iter().filter(|line| line.contains(KIO_FOUND_NO_LIST)).collect();
    let differences = said.iter().map(|line| format!("the stand-in for Plasma had its names, and KIO says: {line}")).collect();
    ComparisonOutcome::of(differences, || "it has not said otherwise since the stand-in had its names; the log that is kept has the rest".to_owned())
}

/// The next run clears this run's captures away. What a run printed that differed once in many has to be there when somebody looks.
fn keep_what_it_printed(scenario: &str, session: &AppSession) {
    let log = session.capture(SESSION_LOG);
    let Some(kept) = log.parent().and_then(Path::parent).map(|captures| captures.join("kept")) else { return };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let to = kept.join(format!("{scenario}-{now}.log"));
    match fs::create_dir_all(&kept).and_then(|()| fs::copy(&log, &to)) {
        Ok(_) => println!("kept: what the app printed in {scenario}, in {}", to.display()),
        Err(error) => eprintln!("{} was not kept as {}: {error}", log.display(), to.display()),
    }
}

impl JobRun<'_> {
    fn compare(&self, session: &mut AppSession, report: &mut VerifyReport) {
        let log = session.capture("job-views.jsonl");
        let started = self.start_server(session, &log);
        // The archive was listed before there was anybody to ask, and KIO has said so if it was slow to list.
        let said_before = session.printed_by_the_app().map_or(0, |printed| printed.len());
        let held = started.and_then(|()| self.open_another_tab(session)).and_then(|()| {
            extract(self.checks, session)?;
            ask_helper(session, &["hold", &self.folder.to_string_lossy()])
        });
        let held = match held {
            Ok(held) => held,
            Err(problem) => return report.compared(self.scenario, "everything", Err(problem)),
        };
        // KDE's trackers wait half a second, and so does the window's row.
        std::thread::sleep(Duration::from_secs(1));

        report.compared(self.scenario, "the job, with its window", self.compare_with_window(session));
        report.compared(self.scenario, "the job, after the last window", self.compare_without_window(session));
        if self.job == JobGoes::Cancelled {
            report.compared(self.scenario, "cancelling", self.cancel(session));
        }

        // It is stopped, so nothing but the app's own decision could have ended it.
        let still_there = session.app_has_ended();
        let let_go = ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat());
        report.compared(self.scenario, "the job's end, and the app's", let_go.map(|_| self.compare_end(session, still_there)));
        if self.server == JobViewServer::Present {
            report.compared(self.scenario, "what Plasma would have been told", self.compare_views(&log));
            if report.has_differed(self.scenario) {
                report.compared(self.scenario, "whether KIO found the list of jobs", session.printed_by_the_app().map(|printed| kio_found_the_list(printed.get(said_before..).unwrap_or_default())));
                keep_what_it_printed(self.scenario, session);
            }
        }
    }

    fn planned(&self) -> &KdeJobPlan {
        let extract = ArchiverOperation::Extract.id();
        self.checks.plan().jobs.iter().find(|job| job.operation == extract).expect("plan --check: every operation that runs as a job is planned")
    }

    fn start_server(&self, session: &AppSession, log: &Path) -> Result<(), String> {
        match self.server {
            JobViewServer::Absent => Ok(()),
            JobViewServer::Present => start_job_view_server(session, log),
        }
    }

    /// For the question that a script must not run into.
    fn open_another_tab(&self, session: &AppSession) -> Result<(), String> {
        if self.window != LastWindowGoes::ByQuitOverTheBus {
            return Ok(());
        }
        let other = self.folder.join("other.zip");
        fs::copy(self.folder.join(ARCHIVE), &other).map_err(|error| format!("{}: {error}", other.display()))?;
        let window = self.checks.window_on_the_bus(session)?;
        let path = path_of_the_app();
        let app = BusObject { bus_name: &window, path: &path, interface: "org.freedesktop.Application" };
        call(session, app, "Open", &["asa{sv}", "1", &format!("file://{}", other.display()), "0"])?;
        std::thread::sleep(Duration::from_secs(1));
        self.checks.activate(session, catalog_action(self.checks, KdeActionEffect::MergeAllWindows)?)
    }

    fn compare_with_window(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        let windows = windows(session, "with-window")?;
        let main = windows.iter().find(|window| window.role == "frame").ok_or("the window has gone")?;
        let row = [("label", label(&self.planned().activity)), ("label", ARCHIVE.to_owned()), ("progress bar", String::new()), ("button", kde_says::STOP_IN_THE_WINDOW.to_owned())];
        let mut differences = missing(main, &row, "the window has below its tabs");
        differences.extend(self.kde_s_window(&windows));
        Ok(ComparisonOutcome::of(differences, || format!("its row, and {}", self.where_kde_shows_it())))
    }

    fn where_kde_shows_it(&self) -> &'static str {
        match self.server {
            JobViewServer::Absent => "KDE's own window beside it",
            JobViewServer::Present => "no window of KDE's, as Plasma has it",
        }
    }

    /// What is wrong with KDE's own window of the job, that it is there or not included.
    fn kde_s_window(&self, windows: &[AccessibleNode]) -> Vec<String> {
        let KdeJobPlan { activity, about_label, destination_label, .. } = self.planned();
        let of_the_job = windows.iter().find(|window| window.role == "filler" && window.name.starts_with(&label(activity)));
        match (self.server, of_the_job) {
            (JobViewServer::Absent, Some(window)) => {
                let shown = [
                    ("label", format!("{}:", label(about_label))),
                    ("label", format!("{}:", label(destination_label))),
                    ("progress bar", String::new()),
                    ("button", kde_says::PAUSE.to_owned()),
                    ("button", kde_says::CANCEL.to_owned()),
                ];
                missing(window, &shown, "KDE's window of the job has")
            }
            (JobViewServer::Present, None) => Vec::new(),
            (JobViewServer::Absent, None) => vec![format!("without a job-view server KDE shows a job in a window of its own; the windows are {}", names(windows))],
            (JobViewServer::Present, Some(_)) => vec!["KDE shows the job in a window of its own, though a job-view server is there".to_owned()],
        }
    }

    fn compare_without_window(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        match self.window {
            LastWindowGoes::ByClosing => close_window(self.checks, session)?,
            LastWindowGoes::ByQuitOverTheBus => {
                let bus_name = self.checks.window_on_the_bus(session)?;
                call(session, BusObject { bus_name: &bus_name, path: "/MainApplication", interface: "org.qtproject.Qt.QCoreApplication" }, "quit", &[])?;
            }
        }
        std::thread::sleep(Duration::from_secs(1));
        if let Some(ended) = session.app_has_ended() {
            return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}) with its last window, and the job was not done")]));
        }
        let windows = windows(session, "without-window")?;
        let mut differences = self.kde_s_window(&windows);
        let others: Vec<_> = windows.iter().filter(|window| window.role != "filler").map(|window| window.name.clone()).collect();
        if !others.is_empty() {
            differences.push(format!("no window of the app should be left, and nobody be asked; there are {}", quoted_list(&others)));
        }
        Ok(ComparisonOutcome::of(differences, || format!("no window of the app is left, the app stays, and there is {}", self.where_kde_shows_it())))
    }

    fn cancel(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        match self.server {
            JobViewServer::Absent => session.press("button", kde_says::CANCEL)?,
            JobViewServer::Present => press_in_the_list(session, 1, "cancel")?,
        }
        std::thread::sleep(Duration::from_millis(700));
        let windows = windows(session, "cancelled")?;
        let differences = if windows.is_empty() { Vec::new() } else { vec![format!("a cancelled job is still shown: {}", names(&windows))] };
        Ok(ComparisonOutcome::of(differences, || "at once nothing shows it any more, though it has not stopped yet".to_owned()))
    }

    fn compare_end(&self, session: &mut AppSession, had_ended: Option<String>) -> ComparisonOutcome {
        if let Some(ended) = had_ended {
            return ComparisonOutcome::Differs(vec![format!("the app ended ({ended}) before its job")]);
        }
        let mut differences = match session.wait_for_end(PATIENCE) {
            Some(ended) if ended == "status 0" => Vec::new(),
            Some(ended) => vec![format!("the app ended with {ended}")],
            None => vec![format!("the app still runs {} seconds after its job was let go on", PATIENCE.as_secs())],
        };
        for (name, megabytes) in [LARGE, SMALL] {
            let size = fs::metadata(self.folder.join(name)).map(|file| file.len());
            // The small one may have been done before the job was held.
            let is_as_wanted = match self.job {
                JobGoes::ToItsEnd => size.as_ref().ok() == Some(&(megabytes * 1_000_000)),
                JobGoes::Cancelled => name == SMALL.0 || size.is_err(),
            };
            if !is_as_wanted {
                differences.push(format!("after a job that {:?} {name} is {size:?}", self.job));
            }
        }
        differences.extend(left_over(&self.folder));
        let files = match self.job {
            JobGoes::ToItsEnd => "both files are there",
            JobGoes::Cancelled => "what was half done is gone",
        };
        ComparisonOutcome::of(differences, || format!("{files}, nothing unfinished is left, and only then the app ended, with status 0"))
    }

    fn compare_views(&self, log: &Path) -> Result<ComparisonOutcome, String> {
        let events = events(log)?;
        let Some(requested) = events.iter().find(|event| event.did == "requestView") else {
            return Ok(ComparisonOutcome::Differs(vec!["the job was never shown to it".to_owned()]));
        };
        let KdeJobPlan { activity, about_label, destination_label, .. } = self.planned();
        let folder = self.folder.to_string_lossy();
        let planned = [
            ("title", label(activity)),
            ("descriptionLabel1", label(about_label)),
            ("descriptionValue1", self.folder.join(ARCHIVE).to_string_lossy().into_owned()),
            ("descriptionLabel2", label(destination_label)),
            ("descriptionValue2", folder.to_string()),
            ("destUrl", format!("file://{folder}")),
        ];
        let mut differences: Vec<String> = planned
            .into_iter()
            .filter(|(key, value)| requested.hints.get(*key).and_then(Value::as_str) != Some(value))
            .map(|(key, value)| format!("its `{key}` should be “{value}”; it is {:?}", requested.hints.get(key)))
            .collect();
        if (requested.app.as_str(), requested.capabilities) != (ARCHIVER.identity.id, CAPABILITIES) {
            differences.push(format!("it should be a job of {} with the capabilities {CAPABILITIES}; it is one of {:?} with {}", ARCHIVER.identity.id, requested.app, requested.capabilities));
        }
        // One that was held and then cancelled may have been stopped before it had counted.
        let is_told_how_much = events.iter().any(|event| event.properties.contains_key("totalBytes") || event.hints.contains_key("totalBytes"));
        if self.job == JobGoes::ToItsEnd && !is_told_how_much {
            differences.push("it was never told how much there is to do".to_owned());
        }
        let ends: Vec<_> = events.iter().filter(|event| event.did == "terminate").map(|event| (event.error, event.message.as_str())).collect();
        let expected = match self.job {
            JobGoes::ToItsEnd => (0, ""),
            JobGoes::Cancelled => (KILLED, ""),
        };
        if ends != [expected] {
            differences.push(format!("it should end once, with {expected:?}; it was told {ends:?}"));
        }
        Ok(ComparisonOutcome::of(differences, || format!("“{}”, the archive and the folder, and that it ended with {}", label(activity), expected.0)))
    }
}

/// Presses `cancel`, `suspend` or `resume` of a job where Plasma would show it.
pub(super) fn press_in_the_list(session: &AppSession, job: u32, button: &str) -> Result<(), String> {
    let list = BusObject { bus_name: "org.kde.JobViewServer", path: "/JobViewServer", interface: "me.qyriad.Diogenes.Test.JobViews" };
    call(session, list, "Press", &["us", &job.to_string(), button]).map(drop)
}

pub(super) fn path_of_the_app() -> String {
    format!("/{}", ARCHIVER.identity.id.replace('.', "/"))
}

pub(super) fn start_job_view_server(session: &AppSession, log: &Path) -> Result<(), String> {
    let server = repository_root().join("tools/headless/job-view-server.py");
    session.ask_for_its_lifetime(&["python3", &server.to_string_lossy(), &log.to_string_lossy()])?;
    wait_until(|| events(log).is_ok_and(|events| events.iter().any(|event| event.did == "owns-names")))
        .then_some(())
        .ok_or_else(|| format!("the stand-in for Plasma did not get its names within {} seconds", PATIENCE.as_secs()))
}

/// Of the action that takes everything, whose dialog needs a document. It stays open.
fn compare_folder_dialog(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let id = archiver_definition::ArchiverAction::ExtractAll.id();
    let action = checks.plan().actions.iter().find(|action| action.action == id).ok_or("the plan has no action that extracts everything")?;
    let gathering = checks.plan().gathering.iter().find(|gathering| gathering.action == id).ok_or("the plan does not say how that asks for a folder")?;
    let KdeGatheringDialog::FileDialog(planned) = &gathering.dialog else { return Err(format!("the plan asks for a folder otherwise than by a file dialog: {:?}", gathering.dialog)) };
    checks.activate(session, &action.name)?;
    std::thread::sleep(Duration::from_secs(1));
    session.capture_again("folder-dialog.png", "folder-dialog.txt")?;
    Ok(compare_file_dialog(&read_applications(&session.read_capture("folder-dialog.txt")?)?, planned))
}

/// A button of the rename dialog, and whether it is for all.
#[derive(Debug, Clone, Copy)]
struct KdePress {
    apply_to_all: bool,
    button: &'static str,
}

/// Names that are taken, each button pressed as asked, and what that did on the disk.
fn compare_name_taken(checks: &KdeChecks, scenario: &'static str, folder: &Path, session: &AppSession, presses: &[KdePress], report: &mut VerifyReport) {
    const WAS_THERE: &[u8] = b"was there";
    let names = ["one.bin", "two.bin", "three.bin", "four.bin"];
    let begun = names.iter().try_for_each(|name| fs::write(folder.join(name), WAS_THERE)).map_err(|error| error.to_string()).and_then(|()| extract(checks, session));
    if let Err(problem) = begun {
        return report.compared(scenario, "everything", Err(problem));
    }
    let plan = &checks.plan().job_questions.name_taken;
    let title = format!("{} — {}", label(&plan.title), ARCHIVER.identity.display_name);
    let is_new = |name: &str| fs::metadata(folder.join(name)).is_ok_and(|file| file.len() == 1_000_000);
    let is_old = |name: &str| fs::read(folder.join(name)).is_ok_and(|text| text == WAS_THERE);

    let mut left = names.to_vec();
    for (at, KdePress { apply_to_all, button }) in presses.iter().enumerate() {
        let mut ask = || -> Result<ComparisonOutcome, String> {
            std::thread::sleep(Duration::from_millis(1200));
            let windows = windows(session, &format!("question-{}", at + 1))?;
            let Some(dialog) = windows.iter().find(|window| window.role == "dialog" && window.name == title) else {
                return Ok(ComparisonOutcome::Differs(vec![format!("nothing asks “{title}”; the windows are {}", self::names(&windows))]));
            };
            let texts: Vec<&str> = dialog.walk().flat_map(|node| [node.name.as_str(), node.description.as_str()]).collect();
            let place = left.iter().position(|name| texts.iter().any(|text| *text == folder.join(name).to_string_lossy()));
            let Some(place) = place else {
                return Ok(ComparisonOutcome::Differs(vec![format!("the question names none of {left:?} in {}: {texts:?}", folder.display())]));
            };
            let name = left.remove(place);
            let mut differences = missing(dialog, &[("button", kde_says::SKIP.to_owned()), ("button", kde_says::OVERWRITE.to_owned()), ("button", kde_says::RENAME.to_owned()), ("button", kde_says::CANCEL.to_owned()), ("check box", kde_says::APPLY_TO_ALL.to_owned())], "the question has");
            let source = format!("archive:{}/{name}", folder.join(ARCHIVE).display());
            if !texts.contains(&source.as_str()) || texts.iter().any(|text| text.contains(".diogenes-staging")) {
                differences.push(format!("its source should be “{source}”, and never what is staged; it says {texts:?}"));
            }
            if at == 0
                && let ComparisonOutcome::Differs(line) = compare_job_line(checks, &windows, 0, &[JobCircumstance::AsksSomething, JobCircumstance::HasAmounts], report)?
            {
                differences.extend(line);
            }

            match *button {
                // By its access key: KIO enables "Rename" when the box is clicked, and what a press through
                // the accessibility bus does to it is no click for Qt.
                kde_says::RENAME if *apply_to_all => session.press_keys(&[kde_says::APPLY_TO_ALL_KEY, "wait:300"])?,
                _ if *apply_to_all => session.press_in(&title, "check box", kde_says::APPLY_TO_ALL)?,
                _ => {}
            }
            if *button == kde_says::RENAME && !apply_to_all {
                differences.extend(compare_refused_name(checks, session, &title)?);
                session.press_keys(&["Ctrl+a", &format!("type:{TYPED_NAME}"), "wait:300"])?;
                self::windows(session, &format!("question-{}-typed", at + 1))?;
            }
            session.press_in(&title, "button", button)?;
            let touched: Vec<&str> = if *apply_to_all { std::iter::once(name).chain(left.drain(..)).collect() } else { vec![name] };
            let is_done = match *button {
                kde_says::OVERWRITE => wait_until(|| touched.iter().all(|name| is_new(name))),
                kde_says::RENAME if *apply_to_all => wait_until(|| touched.iter().all(|name| is_old(name) && is_new(&name.replace(".bin", " (2).bin")))),
                kde_says::RENAME => wait_until(|| is_old(name) && is_new(TYPED_NAME)),
                kde_says::SKIP => {
                    std::thread::sleep(Duration::from_millis(500));
                    touched.iter().all(|name| is_old(name))
                }
                _ => {
                    std::thread::sleep(Duration::from_millis(1000));
                    let stays = plan.cancel == KdeJobQuestionCancel::StopJob && touched.iter().chain(&left).all(|name| is_old(name));
                    left.clear();
                    stays && left_over(folder).is_empty()
                }
            };
            if !is_done {
                differences.push(format!("after “{button}” the folder has {:?}, and that is not what was asked for", listed(folder)));
            }
            Ok(ComparisonOutcome::of(differences, || format!("asked about {name}, by its place in the archive; after “{button}” the disk has what that says")))
        };
        let subject = format!("a name is taken, “{button}”{}", if *apply_to_all { " to all" } else { "" });
        let outcome = ask();
        report.compared(scenario, subject, outcome);
    }
    report.compared(scenario, "after the last answer", compare_after_the_questions(checks, session, folder, &names, presses));
}

/// KDE's own dialog as KIO has it for a file that meets a folder. What is in the folder stays, and the file gets another name.
fn compare_name_taken_by_a_folder(checks: &KdeChecks, folder: &Path, file: &str, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let theirs = folder.join(file).join("theirs");
    fs::create_dir(folder.join(file)).and_then(|()| fs::write(&theirs, "was there")).map_err(|error| error.to_string())?;
    extract(checks, session)?;
    std::thread::sleep(Duration::from_millis(1500));
    let title = format!("{} — {}", label(&checks.plan().job_questions.name_taken_by_a_folder.title), ARCHIVER.identity.display_name);
    let windows = windows(session, "question")?;
    let Some(dialog) = windows.iter().find(|window| window.role == "dialog" && window.name == title) else {
        return Ok(ComparisonOutcome::Differs(vec![format!("nothing asks “{title}”; the windows are {}", names(&windows))]));
    };
    let mut differences = missing(dialog, &[("button", kde_says::SKIP.to_owned()), ("button", kde_says::RENAME.to_owned()), ("button", kde_says::CANCEL.to_owned())], "the question has");
    if dialog.walk().any(|node| node.name == kde_says::OVERWRITE) {
        differences.push(format!("it has “{}” for a folder, which is never done (question.png)", kde_says::OVERWRITE));
    }
    let path = folder.join(file).display().to_string();
    if !dialog.walk().any(|node| node.name.contains(&path) || node.description.contains(&path)) {
        differences.push(format!("it does not say which folder {path} is (question.png)"));
    }
    session.press_keys(&["Ctrl+a", &format!("type:{TYPED_NAME}"), "wait:300"])?;
    session.press_in(&title, "button", kde_says::RENAME)?;
    if !wait_until(|| fs::metadata(folder.join(TYPED_NAME)).is_ok_and(|file| file.len() == 1_000_000)) || !fs::read(&theirs).is_ok_and(|text| text == b"was there") {
        differences.push(format!("both were to be kept; the folder has {:?}", listed(folder)));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{title}” offers not to overwrite it, and the file is there under the name that was typed")))
}

const TYPED_NAME: &str = "typed.txt";

/// Types a name that there cannot be: a box says why, and then the question titled `title` is there again.
fn compare_refused_name(checks: &KdeChecks, session: &AppSession, title: &str) -> Result<Option<String>, String> {
    session.press_keys(&["Ctrl+a", "type:..", "wait:300"])?;
    session.press_in(title, "button", kde_says::RENAME)?;
    std::thread::sleep(Duration::from_millis(1200));
    let box_title = format!("{} — {}", label(&checks.plan().job_questions.name_taken.refused_title), ARCHIVER.identity.display_name);
    let shown = windows(session, "name-refused")?;
    let is_there = |windows: &[AccessibleNode], title: &str| windows.iter().any(|window| window.name == title);
    if !is_there(&shown, &box_title) || is_there(&shown, title) {
        return Ok(Some(format!("there can be no file “..”, and only “{box_title}” should be there; the windows are {}", names(&shown))));
    }
    session.press_in(&box_title, "button", kde_says::OK)?;
    std::thread::sleep(Duration::from_millis(1200));
    let again = windows(session, "after-name-refused")?;
    Ok((!is_there(&again, title)).then(|| format!("once that was read, “{title}” should be there again; the windows are {}", names(&again))))
}

fn compare_after_the_questions(checks: &KdeChecks, session: &AppSession, folder: &Path, names: &[&str], presses: &[KdePress]) -> Result<ComparisonOutcome, String> {
    std::thread::sleep(Duration::from_secs(1));
    let mut differences = left_over(folder);
    let skipped = match presses.last() {
        // Then the job did not run to its end, and that is no news to whoever pressed it.
        Some(KdePress { button: kde_says::CANCEL | kde_says::RENAME, .. }) => 0,
        _ => names.iter().filter(|name| fs::metadata(folder.join(name)).is_ok_and(|file| file.len() < 1_000_000)).count(),
    };
    let windows = windows(session, "after-the-questions")?;
    let dialogs: Vec<&AccessibleNode> = windows.iter().filter(|window| window.role != "frame").collect();
    let endings = &checks.plan().job_endings;
    // They were there already, and stayed as somebody chose.
    let kept = render_message(if skipped == 1 { &endings.kept_as_chosen_one } else { &endings.kept_as_chosen_many }, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &skipped.to_string());
    if !dialogs.is_empty() {
        differences.push(format!("nothing should be open but the window; the windows are {}", self::names(&windows)));
    }
    if skipped > 0 {
        differences.extend(super::kde_ends::missing_from_the_message(&windows, &kept, false));
        super::kde_ends::close_the_message(session)?;
        let after = self::windows(session, "after-the-message")?;
        if super::kde_ends::message(&after, &kept).is_some() {
            differences.push(format!("“{kept}” is still there though it was closed (after-the-message.png)"));
        }
    }
    Ok(ComparisonOutcome::of(differences, || match skipped {
        0 => "nothing unfinished is left, and nothing is asked or said any more".to_owned(),
        _ => format!("nothing unfinished is left; the window says “{kept}” until that is closed"),
    }))
}

/// What of these is not showing in `under`. An empty name is any.
fn missing(under: &AccessibleNode, planned: &[(&str, String)], place: &str) -> Vec<String> {
    let is_there = |role: &str, name: &str| under.find(|node| node.role == role && (name.is_empty() || node.name == name) && node.is_showing()).is_some();
    planned.iter().filter(|(role, name)| !is_there(role, name)).map(|(role, name)| format!("{place} no {role} “{name}”")).collect()
}

fn names(windows: &[AccessibleNode]) -> String {
    quoted_list(&windows.iter().map(|window| window.name.clone()).collect::<Vec<_>>())
}

pub(super) fn events(log: &Path) -> Result<Vec<JobViewEvent>, String> {
    let text = fs::read_to_string(log).map_err(|error| format!("{}: {error}", log.display()))?;
    text.lines().map(|line| serde_json::from_str(line).map_err(|error| format!("the job-view server wrote something else than it should ({error}): {line}"))).collect()
}

pub(super) fn label(label: &PlanLabel) -> String {
    render_label(label, ARCHIVER.phrases)
}
