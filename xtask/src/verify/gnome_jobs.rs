//! Runs of the GNOME app with a job in them, against what `plans/gnome/plan.rs` says of jobs: in a
//! window, without one, and in a session whose notifications last, do not last, or do not exist
//! (0027 items 3–5).
//!
//! The job is a real extraction, and slow because its worker is stopped (`jobs.py hold`) while the
//! app is looked at. The session has no notification server, so
//! `tools/headless/notification-server.py` stands in for one. What it was sent is compared; what GNOME
//! Shell would make of that is not known here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use archiver_definition::ARCHIVER;
use archiver_definition::ids::ArchiverOperation;
use diogenes_plan::gnome::{GnomeActionGroup, GnomeActionName, GnomeAlertAnswer, GnomeCatalogAction, GnomeHeaderControl, GnomeJobAnswer, GnomeJobPresentationPlan};
use diogenes_plan::{PlanLabel, render_label};
use serde::Deserialize;

use super::accessibility::{AccessibleNode, read_applications};
use super::gnome::GnomeChecks;
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{BusObject, DesktopChecks, call, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

/// The archive of these runs, and what is in it.
const ARCHIVE: &str = "backup.zip";
const LARGE: (&str, u64) = ("large.bin", 200);
const SMALL: (&str, u64) = ("small.bin", 1);

/// How long anything may take that a person would wait for.
const PATIENCE: Duration = Duration::from_secs(30);

/// Who shows notifications in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NotificationServer {
    Absent,
    Fleeting,
    Lasting,
}

/// How the last window goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LastWindowGoes {
    ByClosing,
    ByQuitting,
}

#[derive(Debug)]
struct JobRun<'a> {
    checks: &'a GnomeChecks,
    scenario: &'static str,
    server: NotificationServer,
    goes: LastWindowGoes,
    folder: PathBuf,
}

/// A line of the stand-in's log.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct NotificationEvent {
    did: String,
    #[serde(default)]
    id: u32,
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    actions: Vec<String>,
}

pub(super) fn compare_jobs(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = std::env::temp_dir().join(format!("diogenes-verify-jobs-{}", std::process::id()));
    let runs = [
        ("job-without-notifications", NotificationServer::Absent, LastWindowGoes::ByClosing),
        ("job-with-fleeting-notifications", NotificationServer::Fleeting, LastWindowGoes::ByQuitting),
        ("job-with-lasting-notifications", NotificationServer::Lasting, LastWindowGoes::ByClosing),
    ];
    for (scenario, server, goes) in runs {
        let run = JobRun { checks, scenario, server, goes, folder: scratch.join(scenario) };
        with_session(checks, staged, captures, settle_seconds, report, scenario, &run.folder, &[LARGE, SMALL], |session, report| run.compare(session, report));
    }
    let scenario = "listing-without-end";
    with_session(checks, staged, captures, settle_seconds, report, scenario, &scratch.join(scenario), &[], |session, report| {
        report.compared(scenario, "the last window closes", compare_listing_without_end(checks, session));
    });

    let scenario = "job-asks";
    let folder = scratch.join(scenario);
    let taken = [("one.bin", 1), ("two.bin", 1), ("three.bin", 1)];
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &taken, |session, report| {
        compare_name_taken(checks, scenario, &folder, session, report);
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let _ = fs::remove_dir_all(&scratch);
}

/// Starts the app on an archive of `files`, or on one that never answers if there are none, and lets `compare` look. What the app printed is compared
/// last.
#[expect(clippy::too_many_arguments, reason = "one call for each kind of run, and all of it is needed")]
fn with_session(
    checks: &GnomeChecks,
    staged: &StagedProduct,
    captures: &Path,
    settle_seconds: u32,
    report: &mut VerifyReport,
    scenario: &'static str,
    folder: &Path,
    files: &[(&str, u64)],
    compare: impl FnOnce(&mut AppSession, &mut VerifyReport),
) {
    let made = if files.is_empty() { make_dead_drive(folder) } else { make_archive(folder, files) };
    let archive = match made {
        Ok(archive) => archive,
        Err(problem) => return report.compared(scenario, "everything", Err(problem)),
    };
    println!("run: {} {}, with a job", staged.program().display(), archive.display());
    let request =
        SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds };
    match AppSession::start(&request) {
        Ok(mut session) => {
            compare(&mut session, report);
            report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
    // They are large, and what they were was compared.
    let _ = fs::remove_dir_all(folder);
}

fn make_archive(folder: &Path, files: &[(&str, u64)]) -> Result<PathBuf, String> {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let archive = folder.join(ARCHIVE);
    let made = Command::new("python3")
        .arg(helper())
        .arg("archive")
        .arg(&archive)
        .args(files.iter().map(|(name, megabytes)| format!("{name}:{megabytes}")))
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("python3 did not start: {error}"))?;
    if made.status.success() { Ok(archive) } else { Err(format!("the archive was not written: {}", String::from_utf8_lossy(&made.stderr).trim())) }
}

/// An archive as it is on a network drive that has gone: whoever reads it waits for ever. A pipe that
/// nobody writes to.
fn make_dead_drive(folder: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let archive = folder.join(ARCHIVE);
    let made = Command::new("mkfifo").arg(&archive).status().map_err(|error| format!("mkfifo did not start: {error}"))?;
    if made.success() { Ok(archive) } else { Err(format!("mkfifo ended with {made}")) }
}

/// A job that serves only the document keeps nothing (0027 items 1, 3): its window closes, and the app ends.
fn compare_listing_without_end(checks: &GnomeChecks, session: &mut AppSession) -> Result<ComparisonOutcome, String> {
    if let Some(ended) = session.app_has_ended() {
        return Err(format!("the app ended by itself, with {ended}"));
    }
    close_window(checks, session)?;
    // The host kills a worker that does not hear the cancel after two seconds (`JobHostConfig::kill_after`), and
    // the job is over then. An app that waited for it would end too, but not before.
    Ok(match session.wait_for_end(Duration::from_millis(1500)) {
        Some(ended) if ended == "status 0" => ComparisonOutcome::Pass("with its window, though the archive was still being read, the app ended with status 0".to_owned()),
        Some(ended) => ComparisonOutcome::Differs(vec![format!("the app ended with {ended}")]),
        None => ComparisonOutcome::Differs(vec!["the last window has closed, and a second and a half later the app still runs, for a listing that never ends".to_owned()]),
    })
}

fn close_window(checks: &GnomeChecks, session: &AppSession) -> Result<(), String> {
    let close = checks.plan().catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::CloseWindow).ok_or("the plan has no command that closes a window")?;
    checks.activate_named(session, close.group, &close.name)
}

fn helper() -> PathBuf {
    repository_root().join("xtask/src/verify/jobs.py")
}

fn ask_helper(session: &AppSession, arguments: &[&str]) -> Result<String, String> {
    session.ask(&[&["python3", &helper().to_string_lossy()], arguments].concat())
}

impl JobRun<'_> {
    fn compare(&self, session: &mut AppSession, report: &mut VerifyReport) {
        let log = session.capture("notifications.jsonl");
        if let Err(problem) = self.start_server(session, &log) {
            return report.compared(self.scenario, "everything", Err(problem));
        }
        let held = match extract_and_hold(self.checks, session, &self.folder) {
            Ok(held) => held,
            Err(problem) => return report.compared(self.scenario, "everything", Err(problem)),
        };

        report.compared(self.scenario, "the job, in its window", self.compare_popover(session, "with-window"));
        report.compared(self.scenario, "the job, after the last window", self.compare_without_window(session));
        if self.server == NotificationServer::Lasting {
            report.compared(self.scenario, "from the notification to the job", self.compare_show_details(session));
        }

        // It is stopped, so nothing but the app's own decision could have ended it.
        let still_there = session.app_has_ended();
        let let_go = ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat());
        report.compared(self.scenario, "the job's end, and the app's", let_go.map(|_| self.compare_end(session, still_there)));
        if self.server != NotificationServer::Absent {
            report.compared(self.scenario, "notifications", self.compare_notifications(&log));
        }
    }

    fn presentation(&self) -> &GnomeJobPresentationPlan {
        &self.checks.plan().job_presentation
    }

    fn start_server(&self, session: &AppSession, log: &Path) -> Result<(), String> {
        let persistence: &[&str] = match self.server {
            NotificationServer::Absent => return Ok(()),
            NotificationServer::Fleeting => &[],
            NotificationServer::Lasting => &["--persistence"],
        };
        let server = repository_root().join("tools/headless/notification-server.py");
        let (server, log_path) = (server.to_string_lossy(), log.to_string_lossy());
        session.ask_for_its_lifetime(&[&["python3", &*server], persistence, &[&*log_path]].concat())?;
        // The app has to know of it before the job is without a window.
        wait_until(|| events(log).is_ok_and(|events| events.iter().any(|event| event.did == "GetCapabilities")))
            .then_some(())
            .ok_or_else(|| format!("the app did not ask the notification server what it can do within {} seconds", PATIENCE.as_secs()))
    }

    fn compare_popover(&self, session: &AppSession, capture: &str) -> Result<ComparisonOutcome, String> {
        let window = self.checks.window();
        let button = window.header_bar.start.iter().chain(&*window.header_bar.end).find(|item| item.control == GnomeHeaderControl::JobsButton);
        let button = words(&button.ok_or("the plan has no button for jobs in the header bar")?.tooltip);
        session.press("toggle button", &button)?;
        let windows = windows(session, capture)?;
        // GTK has the popover below the button.
        let shown = windows.iter().find_map(|window| window.find(|node| node.role == "toggle button" && node.name == button).map(|_| window)).ok_or("the window has gone")?;
        Ok(self.compare_row(shown, "the popover"))
    }

    fn compare_row(&self, under: &AccessibleNode, place: &str) -> ComparisonOutcome {
        let (called, cancel) = (called(self.checks), words(&self.presentation().row.cancel));
        let is_there = |role: &str, name: &str| under.find(|node| node.role == role && node.name == name && node.is_showing()).is_some();
        let mut differences = Vec::new();
        for (role, name) in [("label", &called), ("progress bar", &called), ("button", &cancel)] {
            if !is_there(role, name) {
                differences.push(format!("{place} has no {role} “{name}”"));
            }
        }
        ComparisonOutcome::of(differences, || format!("{place} has “{called}” with a bar and “{cancel}”"))
    }

    fn compare_without_window(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        match self.goes {
            LastWindowGoes::ByClosing => close_window(self.checks, session)?,
            LastWindowGoes::ByQuitting => self.checks.ask_to_quit(session)?,
        }
        std::thread::sleep(Duration::from_secs(1));
        if let Some(ended) = session.app_has_ended() {
            return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}) with its last window, and the job was not done")]));
        }

        let windows = windows(session, "without-window")?;
        let titles: Vec<String> = windows.iter().map(|window| window.name.clone()).collect();
        let title = words(&self.presentation().window.title);
        Ok(match (self.server, &windows[..]) {
            (NotificationServer::Lasting, []) => ComparisonOutcome::Pass("no window is left, and the app stays".to_owned()),
            (NotificationServer::Absent | NotificationServer::Fleeting, [window]) if window.name == title => match self.compare_row(window, "the window") {
                ComparisonOutcome::Pass(agreed) if !has_close_button(window) => ComparisonOutcome::Pass(format!("only “{title}” is left, without a close button; {agreed}")),
                ComparisonOutcome::Pass(_) => ComparisonOutcome::Differs(vec![format!("“{title}” has a close button while a job runs")]),
                other => other,
            },
            _ => ComparisonOutcome::Differs(vec![format!("the windows are {}; with {:?} notifications the plan has {}", quoted_list(&titles), self.server, match self.server {
                NotificationServer::Lasting => "none".to_owned(),
                _ => format!("“{title}” and no other"),
            })]),
        })
    }

    /// What a click on its button does.
    fn compare_show_details(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        let server = BusObject { bus_name: "org.freedesktop.Notifications", path: "/org/freedesktop/Notifications", interface: "me.qyriad.Diogenes.Test.Notifications" };
        call(session, server, "Invoke", &["us", "1", &self.invoked()?])?;
        std::thread::sleep(Duration::from_secs(1));
        let windows = windows(session, "show-details")?;
        let [window] = &windows[..] else {
            return Ok(ComparisonOutcome::Differs(vec![format!("one window should have opened; there are {}", windows.len())]));
        };
        let compared = self.compare_row(window, "the open popover");
        self.checks.ask_to_quit(session)?;
        Ok(compared)
    }

    /// The detailed name of what the notification's button invokes.
    fn invoked(&self) -> Result<String, String> {
        let invokes = self.presentation().notification.invokes;
        let action = self.checks.plan().catalog_actions.iter().find(|action| action.action == invokes);
        action.map(|action| action.detailed_name()).ok_or_else(|| format!("the notification invokes {invokes:?}, which the plan does not have"))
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
            if size.as_ref().ok() != Some(&(megabytes * 1_000_000)) {
                differences.push(format!("{name} should be there with {megabytes} MB; it is {size:?}"));
            }
        }
        differences.extend(left_over(&self.folder));
        ComparisonOutcome::of(differences, || "both files are there, nothing unfinished is left, and only then the app ended, with status 0".to_owned())
    }

    fn compare_notifications(&self, log: &Path) -> Result<ComparisonOutcome, String> {
        let events: Vec<_> = events(log)?.into_iter().filter(|event| matches!(event.did.as_str(), "Notify" | "CloseNotification")).collect();
        let (called, planned) = (called(self.checks), &self.presentation().notification);
        let invokes = self.invoked()?;
        let running = |id| NotificationEvent {
            did: "Notify".to_owned(),
            id,
            title: called.clone(),
            body: String::new(),
            actions: vec!["default".to_owned(), String::new(), invokes.clone(), words(&planned.button)],
        };
        let closed = |id| NotificationEvent { did: "CloseNotification".to_owned(), id, title: String::new(), body: String::new(), actions: Vec::new() };
        let ended = |id| NotificationEvent { title: in_words(self.checks, &self.presentation().ended.completed), actions: Vec::new(), ..running(id) };
        let expected = match self.server {
            // A window came and went in between.
            NotificationServer::Lasting => vec![running(1), closed(1), running(2), ended(3), closed(2)],
            _ => vec![running(1), ended(2), closed(1)],
        };
        let differences = if events == expected { Vec::new() } else { vec![format!("the server was sent {events:?}; by the plan it should be {expected:?}")] };
        Ok(ComparisonOutcome::of(differences, || format!("“{called}” while there was no window, with “{}”; then how it ended", words(&planned.button))))
    }
}

/// Selects everything, has it extracted beside the archive, and stops the worker in the middle.
fn extract_and_hold(checks: &GnomeChecks, session: &AppSession, folder: &Path) -> Result<String, String> {
    extract(checks, session)?;
    ask_helper(session, &["hold", &folder.to_string_lossy()])
}

fn extract(checks: &GnomeChecks, session: &AppSession) -> Result<(), String> {
    ask_helper(session, &["select-all"])?;
    checks.activate(session, GnomeActionName { group: GnomeActionGroup::Win, id: archiver_definition::ArchiverAction::ExtractHere.id() })
}

/// A question for each of three names that are taken, each button pressed once, and what that did on
/// the disk.
fn compare_name_taken(checks: &GnomeChecks, scenario: &'static str, folder: &Path, session: &AppSession, report: &mut VerifyReport) {
    const WAS_THERE: &[u8] = b"was there";
    let names = ["one", "two", "three"];
    let file = |name: &str| folder.join(format!("{name}.bin"));
    let begun = names.iter().try_for_each(|name| fs::write(file(name), WAS_THERE)).map_err(|error| error.to_string()).and_then(|()| extract(checks, session));
    if let Err(problem) = begun {
        return report.compared(scenario, "everything", Err(problem));
    }

    let plan = &checks.plan().job_questions.name_taken;
    let mut left: Vec<&str> = names.to_vec();
    for (at, response) in plan.dialog.responses.iter().enumerate() {
        let button = words(&response.label);
        let asked = || -> Result<ComparisonOutcome, String> {
            std::thread::sleep(Duration::from_millis(700));
            let windows = windows(session, &format!("question-{}", at + 1))?;
            let heading = |name: &str| words(&plan.dialog.heading).replace("{name}", &format!("{name}.bin"));
            let shows = |text: &str| windows.iter().any(|window| window.find(|node| node.name == text && node.is_showing()).is_some());
            let Some(place) = left.iter().position(|name| shows(&heading(name))) else {
                return Ok(ComparisonOutcome::Differs(vec![format!("nothing asks “{}” or the like", heading(left[0]))]));
            };
            let name = left.remove(place);
            let planned = plan.dialog.responses.iter().map(|response| &response.label).chain([&plan.existing, &plan.incoming, &plan.for_all]).map(words);
            let mut differences: Vec<String> = planned.filter(|text| !shows(text)).map(|text| format!("the question has no “{text}”")).collect();

            session.press("button", &button)?;
            let is_new = |path: &Path| fs::metadata(path).is_ok_and(|file| file.len() == 1_000_000);
            let is_old = |path: &Path| fs::read(path).is_ok_and(|text| text == WAS_THERE);
            let (path, second) = (file(name), folder.join(format!("{name} (2).bin")));
            // Which answer it is, the plan says with the button.
            let did = match response.answer {
                GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip) => {
                    std::thread::sleep(Duration::from_millis(500));
                    is_old(&path) && !second.exists()
                }
                GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepBoth) => wait_until(|| is_old(&path) && is_new(&second)),
                GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace) => wait_until(|| is_new(&path) && !second.exists()),
                other => return Err(format!("the plan answers with {other:?}, and nobody here knows what that does on the disk")),
            };
            if !did {
                differences.push(format!("after “{button}” the folder has {:?}, and that is not what was asked for", listed(folder)));
            }
            Ok(ComparisonOutcome::of(differences, || format!("asked about {name}.bin with both files; after “{button}” the disk has what that says")))
        };
        let mut asked = asked;
        report.compared(scenario, format!("a name is taken, “{button}”"), asked());
    }

    let end = || -> Result<ComparisonOutcome, String> {
        std::thread::sleep(Duration::from_secs(1));
        let mut differences = left_over(folder);
        let windows = windows(session, "after-the-questions")?;
        if windows.iter().any(|window| window.find(|node| node.name == words(&plan.for_all) && node.is_showing()).is_some()) {
            differences.push("it is still asked, though each name has been answered".to_owned());
        }
        Ok(ComparisonOutcome::of(differences, || "nothing unfinished is left, and nothing is asked any more".to_owned()))
    };
    report.compared(scenario, "after the last answer", end());
}

/// Each window of the app that is there now, from a new capture.
fn windows(session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
    let dump = format!("{capture}.txt");
    session.capture_again(&format!("{capture}.png"), &dump)?;
    let applications = read_applications(&session.read_capture(&dump)?)?;
    Ok(applications.into_iter().flat_map(|application| application.children).filter(|child| child.role == "frame" || child.role == "dialog").collect())
}

fn has_close_button(window: &AccessibleNode) -> bool {
    window.find(|node| node.role == "button" && node.name == super::gnome::CLOSE_BUTTON.0 && node.is_showing()).is_some()
}

/// What of an extraction must not be there once it is over.
fn left_over(folder: &Path) -> Vec<String> {
    listed(folder).into_iter().filter(|name| name.starts_with(".diogenes-staging")).map(|name| format!("{name} was left behind")).collect()
}

fn listed(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

fn events(log: &Path) -> Result<Vec<NotificationEvent>, String> {
    let text = fs::read_to_string(log).map_err(|error| format!("{}: {error}", log.display()))?;
    text.lines().map(|line| serde_json::from_str(line).map_err(|error| format!("the notification server wrote something else than it should ({error}): {line}"))).collect()
}

fn wait_until(holds: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        if holds() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn words(label: &PlanLabel) -> String {
    render_label(label, ARCHIVER.phrases)
}

/// What the extraction is called.
fn called(checks: &GnomeChecks) -> String {
    in_words(checks, &checks.plan().job_presentation.one)
}

fn in_words(checks: &GnomeChecks, label: &PlanLabel) -> String {
    let planned = checks.plan().jobs.iter().find(|job| job.operation == ArchiverOperation::Extract.id()).expect("plan --check: every operation that runs as a job is planned");
    words(label).replace("{activity}", &words(&planned.activity)).replace("{archive}", ARCHIVE)
}
