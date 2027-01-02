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
use std::time::Duration;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::ArchiverOperation;
use diogenes_plan::gnome::{GnomeActionGroup, GnomeActionName, GnomeAlertAnswer, GnomeCatalogAction, GnomeGatheringStep, GnomeHeaderControl, GnomeJobAnswer, GnomeJobPresentationPlan, GnomeNameTakenPlan};
use diogenes_plan::{PlanArgument, PlanLabel, render_label, render_message};
use diogenes_ui_model::JobCircumstance;
use serde::Deserialize;

use super::accessibility::{AccessibleNode, read_applications};
use super::against_plan_gnome::compare_job_line;
use super::gnome::GnomeChecks;
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::job_runs::{ARCHIVE, LARGE, PATIENCE, SMALL, ask_helper, left_over, listed, wait_until, windows, with_session};
use super::session::AppSession;
use super::{BusObject, DesktopChecks, SessionNoise, call, quit};
use crate::stage::{StagedProduct, repository_root};

/// Who shows notifications in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NotificationServer {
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
    let taken = TAKEN_NAMES.map(|name| format!("{name}.bin"));
    let taken: Vec<(&str, u64)> = taken.iter().map(|name| (name.as_str(), 1)).collect();
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &taken, |session, report| {
        compare_name_taken(checks, scenario, &folder, session, report);
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-asks-about-a-folder";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &taken[..1], |session, report| {
        report.compared(scenario, "a folder has the name", compare_name_taken_by_a_folder(checks, &folder, taken[0].0, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-question-left";
    let folder = scratch.join(scenario);
    let several = several();
    let files: Vec<(&str, u64)> = [LARGE].into_iter().chain(several.iter().map(|(name, megabytes)| (name.as_str(), *megabytes))).collect();
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &files, |session, report| {
        compare_question_left(checks, scenario, &folder, session, report);
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-by-keyboard";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &taken[..1], |session, report| {
        report.compared(scenario, "extracting twice with keys alone", compare_by_keyboard(checks, &folder, taken[0].0, session));
        report.compared(scenario, "the arrow keys in the list's menu", compare_arrows_in_the_menu(checks, session));
        report.compared(scenario, "a question while another window is in front", compare_whose_window_asks(checks, taken[0].0, session));
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-fails";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &[SMALL], |session, report| {
        let failed = FailedRun { checks, folder: &folder, session };
        report.compared(scenario, "why, while somebody types", failed.while_typing());
        report.compared(scenario, "why, in a narrow window", failed.in_a_narrow_window());
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "job-fails-behind-another-window";
    let folder = scratch.join(scenario);
    with_session(checks, staged, captures, settle_seconds, report, scenario, &folder, &[SMALL], |session, report| {
        let log = session.capture("notifications.jsonl");
        let run = JobRun { checks, scenario, server: NotificationServer::Lasting, goes: LastWindowGoes::ByQuitting, folder: folder.clone() };
        let failed = FailedRun { checks, folder: &folder, session };
        report.compared(scenario, "over its own window, and in a notification until it is read", run.start_server(session, &log).and_then(|()| failed.behind_another_window(&log)));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    super::gnome_left_in_place::compare_left_in_place(checks, staged, captures, settle_seconds, &scratch, report);
    super::gnome_ends::compare_ends(checks, staged, captures, settle_seconds, &scratch, report);
    let _ = fs::remove_dir_all(&scratch);
}

/// The reason in the words of the system, with which no person is bothered.
pub(super) const ARCHIVE_GONE: SessionNoise = SessionNoise { holds: "/backup.zip”: No such file or directory", because: "`job-fails` extracts from an archive that it has deleted, and the store writes down why that failed" };

/// Jobs that fail at once, for their archive is no longer there (0058).
#[derive(Debug)]
struct FailedRun<'a> {
    checks: &'a GnomeChecks,
    folder: &'a Path,
    session: &'a AppSession,
}

/// What an alert says of a job that has failed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FailureTold {
    window: String,
    /// The reason, and what can be done.
    more: String,
}

impl FailedRun<'_> {
    fn heading(&self) -> String {
        in_words(self.checks, &self.checks.plan().job_presentation.ended.failed)
    }

    /// Who presses nothing finds it over a window.
    fn alert_in(&self, shown: &[AccessibleNode]) -> Option<FailureTold> {
        let heading = self.heading();
        let is_alert = |node: &AccessibleNode| matches!(node.role.as_str(), "dialog" | "alert") && node.name == heading && node.is_showing();
        shown.iter().find_map(|window| {
            let alert = window.find(is_alert)?;
            let close = words(&self.checks.plan().refusals.close);
            let more = alert.walk().find(|node| node.role == "label" && node.is_showing() && node.name != heading && node.name != close && !node.name.is_empty())?;
            Some(FailureTold { window: window.name.clone(), more: more.name.clone() })
        })
    }

    fn told(&self, capture: &str) -> Result<FailureTold, String> {
        let is_there = wait_until(|| windows(self.session, capture).is_ok_and(|shown| self.alert_in(&shown).is_some()));
        let told = if is_there { self.alert_in(&windows(self.session, capture)?) } else { None };
        told.ok_or_else(|| format!("nothing says “{}” and why, without a press ({capture}.png)", self.heading()))
    }

    fn is_gone(&self, capture: &str) -> bool {
        wait_until(|| windows(self.session, capture).is_ok_and(|shown| self.alert_in(&shown).is_none()))
    }

    fn wait_until_it_takes_an_answer(&self) {
        std::thread::sleep(Duration::from_millis(u64::from(self.checks.plan().job_presentation.not_done.unanswerable_for_ms) + 500));
    }

    fn while_typing(&self) -> Result<ComparisonOutcome, String> {
        self.session.press_keys(&["Ctrl+f", "wait:500", "type:sma", "wait:500"])?;
        fs::remove_file(self.folder.join(ARCHIVE)).map_err(|error| error.to_string())?;
        extract(self.checks, self.session)?;
        let FailureTold { more, .. } = self.told("failed")?;
        self.wait_until_it_takes_an_answer();

        let mut differences = Vec::new();
        self.session.press_keys(&["l", "wait:200", "Space", "wait:200", "Return", "wait:500"])?;
        if self.alert_in(&windows(self.session, "typed-into-it")?).is_none() {
            differences.push("a letter, Space and Return were meant for the search, and one of them has closed it (typed-into-it.png)".to_owned());
        }
        self.session.press_keys(&["Escape", "wait:500"])?;
        if !self.is_gone("after-escape") {
            differences.push("Escape does not close it (after-escape.png)".to_owned());
        }
        self.session.press_keys(&["type:ll", "wait:300"])?;
        let typed = ask_helper(self.session, &["text-of", "entry"])?;
        if typed.trim() != "small" {
            differences.push(format!("“sma” was in the search and “ll” was typed after Escape; now there is {typed:?}"));
        }
        let row = show_jobs(self.checks, self.session, "row-of-a-failure")?;
        differences.extend([&self.heading(), &more].into_iter().filter(|text| !is_shown(&row, text)).map(|text| format!("the row does not say “{text}” any more (row-of-a-failure.png)")));
        self.session.press_keys(&["Escape", "wait:300"])?;
        Ok(ComparisonOutcome::of(differences, || format!("“{}”, “{more}”: letters, Space and Return leave it, Escape closes it, the search goes on, and the row stays (failed.png)", self.heading())))
    }

    /// As narrow as a phone is.
    fn in_a_narrow_window(&self) -> Result<ComparisonOutcome, String> {
        self.session.ask(&["swaymsg", &format!("[title=\"^{ARCHIVE}$\"] resize set width 360 px")])?;
        std::thread::sleep(Duration::from_secs(1));
        extract(self.checks, self.session)?;
        self.told("failed-360")?;
        self.wait_until_it_takes_an_answer();
        let shown = windows(self.session, "failed-360")?;
        let heading = self.heading();
        let window = shown.iter().find(|window| window.name == ARCHIVE).ok_or("the window has gone")?;
        let mut differences = Vec::new();
        let width = window.extents.map_or(0, |extents| extents.width);
        if width != 360 {
            differences.push(format!("the window is {width} pixels wide, and was to be 360"));
        }
        let alert = window.find(|node| node.name == heading && matches!(node.role.as_str(), "dialog" | "alert")).ok_or("the alert has gone")?;
        let close = words(&self.checks.plan().refusals.close);
        for node in alert.walk().filter(|node| node.is_showing() && (node.role == "label" || node.name == close)) {
            let is_inside = node.extents.zip(window.extents).is_some_and(|(node, window)| node.x >= window.x && node.x + node.width <= window.x + window.width);
            if !is_inside {
                differences.push(format!("“{}” is not all within the window (failed-360.png)", node.name));
            }
        }
        self.session.press_keys(&["Escape", "wait:500"])?;
        if !self.is_gone("after-escape-360") {
            differences.push("Escape does not close it (after-escape-360.png)".to_owned());
        }
        Ok(ComparisonOutcome::of(differences, || "all of it is within 360 pixels, and Escape closes it (failed-360.png)".to_owned()))
    }

    fn behind_another_window(&self, log: &Path) -> Result<ComparisonOutcome, String> {
        // Without a keyboard no window is active, and then each end is notified of, whichever window is in front.
        let keyboard = repository_root().join("tools/headless/keyboard.py");
        self.session.ask_for_its_lifetime(&["python3", &keyboard.to_string_lossy(), "wait:3600000"])?;
        ask_helper(self.session, &["select-all"])?;
        fs::remove_file(self.folder.join(ARCHIVE)).map_err(|error| error.to_string())?;
        let new_window = self.checks.plan().catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::NewWindow).ok_or("the plan has no command that opens a window")?;
        self.checks.activate_named(self.session, new_window.group, &new_window.name)?;
        std::thread::sleep(Duration::from_secs(1));
        self.checks.activate(self.session, GnomeActionName { group: GnomeActionGroup::Win, id: archiver_definition::ArchiverAction::ExtractHere.id() })?;

        let FailureTold { window, more } = self.told("failed-behind")?;
        let mut differences = Vec::new();
        if window != ARCHIVE {
            differences.push(format!("it is told in “{window}”, which is not the window of {ARCHIVE} (failed-behind.png)"));
        }
        let sent = || events(log).map(|events| events.into_iter().filter(|event| matches!(event.did.as_str(), "Notify" | "CloseNotification")).collect::<Vec<_>>());
        let _ = wait_until(|| sent().is_ok_and(|sent| !sent.is_empty()));
        // As a dump writes a break.
        let id = match &sent()?[..] {
            [only] if only.did == "Notify" && only.title == self.heading() && only.body.replace('\n', "⏎") == more => only.id,
            other => {
                differences.push(format!("while another window is in front one notification should say “{}” and “{more}”; the server was sent {other:?}", self.heading()));
                return Ok(ComparisonOutcome::Differs(differences));
            }
        };

        self.session.ask(&["swaymsg", &format!("[title=\"^{ARCHIVE}$\"] focus")])?;
        std::thread::sleep(Duration::from_secs(1));
        let _ = windows(self.session, "come-back-to")?;
        if sent()?.len() != 1 {
            differences.push("the notification has gone before anybody read the alert".to_owned());
        }
        self.session.press_keys(&["Escape", "wait:500"])?;
        if !wait_until(|| sent().is_ok_and(|sent| sent.last().is_some_and(|last| last.did == "CloseNotification" && last.id == id))) {
            differences.push(format!("the alert was read, and its notification is still there: {:?}", sent()?));
        }
        Ok(ComparisonOutcome::of(differences, || format!("“{}” over the window of {ARCHIVE} while another is in front, and in a notification, which goes when the alert is closed (come-back-to.png)", self.heading())))
    }
}

/// Selects everything and extracts it from the list's menu; and once more, which needs the list to have the
/// keyboard again after the menu.
fn compare_by_keyboard(checks: &GnomeChecks, folder: &Path, file: &str, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let extract_here = checks.plan().actions.iter().find(|action| action.name.id == archiver_definition::ArchiverAction::ExtractHere.id()).ok_or("the plan does not have Extract Here")?;
    let key = extract_here.label.access_key.ok_or("the plan gives Extract Here no access key")?.to_string();
    let through_the_menu = ["Menu", "wait:500", &key, "wait:500"];
    session.press_keys(&["Ctrl+a", "wait:200"])?;
    session.press_keys(&through_the_menu)?;
    if !wait_until(|| folder.join(file).exists()) {
        return Ok(ComparisonOutcome::Differs(vec![format!("the menu's “{}” put no {file} beside the archive", words(&extract_here.label))]));
    }
    session.press_keys(&through_the_menu)?;
    std::thread::sleep(Duration::from_secs(2));
    let heading = words(&checks.plan().job_questions.name_taken.dialog.heading).replace(&PlanArgument::Name.to_string(), file);
    let differences = if is_shown(&windows(session, "again")?, &heading) { Vec::new() } else { vec![format!("the second time nothing asks “{heading}”: after the menu the list did not have the keyboard")] };
    session.press_keys(&["Escape"])?;
    Ok(ComparisonOutcome::of(differences, || format!("{file} was extracted from the menu, and then asked about")))
}

/// Down in the list's menu goes to the next item that can be chosen, and not to the next row behind the menu.
fn compare_arrows_in_the_menu(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let extract_to = archiver_definition::ArchiverAction::ExtractTo.id();
    let gathering = checks.plan().gathering.iter().find(|gathering| gathering.action == extract_to).ok_or("the plan asks nothing for Extract To")?;
    let Some(GnomeGatheringStep::FileDialog(dialog)) = gathering.steps.first() else { return Err("the plan has no folder dialog for Extract To".to_owned()) };
    // The menu has the keyboard at its first item that is enabled, "Extract Here", and this is the next.
    session.press_keys(&["wait:500", "Menu", "wait:500", "Down", "wait:200", "Return"])?;
    std::thread::sleep(Duration::from_secs(3));
    let title = words(&dialog.title);
    // The desktop portal shows it, in a process of its own.
    session.capture_everything("arrows.png", "arrows.txt")?;
    let applications = read_applications(&session.read_capture("arrows.txt")?)?;
    let asks = applications.iter().flat_map(|application| &application.children).any(|window| window.role == "file chooser" && window.name == title);
    let differences = if asks { Vec::new() } else { vec![format!("Down and Return in the menu should ask where to “{title}”, and there is no such dialog (arrows.png)")] };
    session.press_keys(&["Escape", "wait:500"])?;
    Ok(ComparisonOutcome::of(differences, || format!("Down and Return ask where to “{title}”")))
}

/// A question belongs over the window of its archive, and over no other that happens to be in front (0027 item 4.5).
fn compare_whose_window_asks(checks: &GnomeChecks, file: &str, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let new_window = checks.plan().catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::NewWindow).ok_or("the plan has no command that opens a window")?;
    std::thread::sleep(Duration::from_secs(1));
    checks.activate_named(session, new_window.group, &new_window.name)?;
    std::thread::sleep(Duration::from_secs(1));
    checks.activate(session, GnomeActionName { group: GnomeActionGroup::Win, id: archiver_definition::ArchiverAction::ExtractHere.id() })?;
    std::thread::sleep(Duration::from_secs(2));

    let heading = words(&checks.plan().job_questions.name_taken.dialog.heading).replace(&PlanArgument::Name.to_string(), file);
    let windows = windows(session, "beside-another-window")?;
    let asking: Vec<String> = windows.iter().filter(|window| is_shown(std::slice::from_ref(window), &heading)).map(|window| window.name.clone()).collect();
    let differences = match (&asking[..], windows.len()) {
        ([only], 2) if only == ARCHIVE => Vec::new(),
        _ => vec![format!("“{heading}” should be asked in {ARCHIVE} alone, of two windows; there are {}, and it is asked in {}", windows.len(), quoted_list(&asking))],
    };
    // Left open it would keep the app, as it should.
    let stops = checks.plan().job_questions.name_taken.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::StopJob)).ok_or("the plan has no button that stops the job")?;
    session.press("button", &words(&stops.label))?;
    // GTK shows a button go down before it says that it was clicked.
    std::thread::sleep(Duration::from_secs(1));
    Ok(ComparisonOutcome::of(differences, || format!("asked in {ARCHIVE}, and the empty window in front was left alone")))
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

pub(super) fn close_window(checks: &GnomeChecks, session: &AppSession) -> Result<(), String> {
    let close = checks.plan().catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::CloseWindow).ok_or("the plan has no command that closes a window")?;
    checks.activate_named(session, close.group, &close.name)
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
        start_notification_server(self.server, session, log)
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

pub(super) fn start_notification_server(server: NotificationServer, session: &AppSession, log: &Path) -> Result<(), String> {
    let persistence: &[&str] = match server {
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

/// The title and the body of each notification that the server was sent.
pub(super) fn notified(log: &Path) -> Result<Vec<(String, String)>, String> {
    Ok(events(log)?.into_iter().filter(|event| event.did == "Notify").map(|event| (event.title, event.body)).collect())
}

/// Selects everything, has it extracted beside the archive, and stops the worker in the middle.
pub(super) fn extract_and_hold(checks: &GnomeChecks, session: &AppSession, folder: &Path) -> Result<String, String> {
    extract(checks, session)?;
    ask_helper(session, &["hold", &folder.to_string_lossy()])
}

pub(super) fn extract(checks: &GnomeChecks, session: &AppSession) -> Result<(), String> {
    ask_helper(session, &["select-all"])?;
    checks.activate(session, GnomeActionName { group: GnomeActionGroup::Win, id: archiver_definition::ArchiverAction::ExtractHere.id() })
}

/// What is done with one of the names that are taken, and what the disk has to say of it then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NameTakenStep {
    /// And Escape in the very moment in which the next question comes, which must do nothing.
    SkipAndEscapeTooSoon,
    Replace,
    KeepBoth,
    /// Under a name that there cannot be, and then under one that there can.
    KeepBothAs,
    /// Which presses "Cancel".
    Escape,
}

/// A question for each of some names that are taken, each answered in another way, and what that did on
/// the disk.
#[derive(Debug)]
struct NameTakenRun<'a> {
    checks: &'a GnomeChecks,
    folder: &'a Path,
    session: &'a AppSession,
    /// The names that have not been asked about.
    left: Vec<&'static str>,
}

const TAKEN_NAMES: [&str; 6] = ["one", "two", "three", "four", "five", "six"];
const WAS_THERE: &[u8] = b"was there";

fn compare_name_taken(checks: &GnomeChecks, scenario: &'static str, folder: &Path, session: &AppSession, report: &mut VerifyReport) {
    let begun = TAKEN_NAMES.iter().try_for_each(|name| fs::write(folder.join(format!("{name}.bin")), WAS_THERE)).map_err(|error| error.to_string()).and_then(|()| extract(checks, session));
    if let Err(problem) = begun {
        return report.compared(scenario, "everything", Err(problem));
    }
    let mut run = NameTakenRun { checks, folder, session, left: TAKEN_NAMES.to_vec() };
    let steps = [
        (NameTakenStep::SkipAndEscapeTooSoon, "“Skip”, and Escape at once"),
        (NameTakenStep::Replace, "“Replace”"),
        (NameTakenStep::KeepBoth, "“Keep Both” without a name"),
        (NameTakenStep::KeepBothAs, "“Keep Both” with one"),
        (NameTakenStep::Escape, "Escape"),
    ];
    for (at, (step, called)) in steps.into_iter().enumerate() {
        let outcome = run.compare_step(step, &format!("question-{}", at + 1));
        report.compared(scenario, format!("a name is taken, {called}"), outcome);
    }
    report.compared(scenario, "after the last answer", run.compare_end());
}

/// What is in the folder that has the name stays, nothing says that it would go, and the file is there beside it.
fn compare_name_taken_by_a_folder(checks: &GnomeChecks, folder: &Path, file: &str, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (theirs, asks) = (folder.join(file).join("theirs"), &checks.plan().job_questions);
    fs::create_dir(folder.join(file)).and_then(|()| fs::write(&theirs, WAS_THERE)).map_err(|error| error.to_string())?;
    extract(checks, session)?;
    std::thread::sleep(Duration::from_millis(u64::from(asks.name_taken.unanswerable_for_ms) + 1000));
    let shown = windows(session, "question")?;
    let where_it_is = folder.file_name().map(|name| name.to_string_lossy()).unwrap_or_default();
    let body = asks.name_taken_by_a_folder.dialog.body.as_ref().map(|body| render_message(body, ARCHIVER.messages)).unwrap_or_default().replace(&PlanArgument::Destination.to_string(), &where_it_is);
    let heading = words(&asks.name_taken_by_a_folder.dialog.heading).replace(&PlanArgument::Name.to_string(), file);
    let says = |text: &str| shown.iter().flat_map(AccessibleNode::walk).any(|node| node.name.contains(text));
    let mut differences: Vec<String> = [&heading, &body, ARCHIVE].into_iter().filter(|text| !says(text)).map(|text| format!("the question does not say “{text}” (question.png)")).collect();
    let replace = asks.name_taken.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace)).ok_or("the plan has no button that replaces")?;
    if says(&words(&replace.label)) {
        differences.push(format!("it says “{}” of a folder, which is never done (question.png)", words(&replace.label)));
    }
    let keeps = asks.name_taken_by_a_folder.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepBoth)).ok_or("the plan has no button that keeps both")?;
    session.press("button", &words(&keeps.label))?;
    let numbered = folder.join(file.replace(".bin", " (2).bin"));
    if !wait_until(|| fs::metadata(&numbered).is_ok_and(|file| file.len() == 1_000_000)) || !fs::read(&theirs).is_ok_and(|text| text == WAS_THERE) {
        differences.push(format!("both were to be kept; the folder has {:?}", listed(folder)));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{heading}” offers not to replace it, says where it is, and keeps both")))
}

impl NameTakenRun<'_> {
    fn plan(&self) -> &GnomeNameTakenPlan {
        &self.checks.plan().job_questions.name_taken
    }

    fn heading(&self, name: &str) -> String {
        words(&self.plan().dialog.heading).replace(&PlanArgument::Name.to_string(), &format!("{name}.bin"))
    }

    fn is_new(&self, file: &str) -> bool {
        fs::metadata(self.folder.join(file)).is_ok_and(|file| file.len() == 1_000_000)
    }

    fn is_old(&self, name: &str) -> bool {
        fs::read(self.folder.join(format!("{name}.bin"))).is_ok_and(|text| text == WAS_THERE)
    }

    /// What asks now, once it takes an answer.
    fn asked(&self, capture: &str) -> Result<Vec<AccessibleNode>, String> {
        std::thread::sleep(Duration::from_millis(u64::from(self.plan().unanswerable_for_ms) + 500));
        windows(self.session, capture)
    }

    fn compare_step(&mut self, step: NameTakenStep, capture: &str) -> Result<ComparisonOutcome, String> {
        let shown = self.asked(capture)?;
        let shows = |text: &str| is_shown(&shown, text);
        let Some(place) = self.left.iter().position(|name| shows(&self.heading(name))) else {
            return Ok(ComparisonOutcome::Differs(vec![format!("nothing asks “{}” or the like", self.heading(self.left[0]))]));
        };
        let name = self.left.remove(place);
        let plan = self.plan();
        let planned = plan.dialog.responses.iter().map(|response| &response.label).chain([&plan.existing, &plan.incoming, &plan.keep_both.expander, &plan.for_all]).map(words);
        let mut differences: Vec<String> = planned.filter(|text| !shows(text)).map(|text| format!("the question has no “{text}”")).collect();
        differences.extend(self.compare_done(step, name, capture)?);
        Ok(ComparisonOutcome::of(differences, || format!("asked about {name}.bin with both files; then the disk has what that says")))
    }

    fn compare_done(&self, step: NameTakenStep, name: &str, capture: &str) -> Result<Option<String>, String> {
        let button = |answer| {
            let response = self.plan().dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(answer));
            response.map(|response| &response.label).ok_or_else(|| format!("the plan has no button that answers {answer:?}"))
        };
        let (keep_both, numbered) = (&self.plan().keep_both, format!("{name} (2).bin"));
        let done = match step {
            NameTakenStep::SkipAndEscapeTooSoon => {
                let heading = words(&self.plan().dialog.heading);
                let (before, after) = heading.split_once(&PlanArgument::Name.to_string()).ok_or("the plan's heading does not say which name is taken")?;
                let said = ask_helper(self.session, &["press-and-escape", "button", &words(button(GnomeJobAnswer::Skip)?), before, after])?;
                let (waited, next) = said.trim().split_once(' ').ok_or_else(|| format!("the helper says {said:?}"))?;
                if waited.parse::<u32>().map_err(|error| error.to_string())? >= self.plan().unanswerable_for_ms {
                    return Err(format!("Escape could only be pressed {waited} ms after the answer before, and by then it may count: this machine is too slow for this comparison"));
                }
                let still = self.asked(&format!("{capture}-escape-too-soon"))?;
                if !is_shown(&still, &format!("{before}{next}{after}")) {
                    return Ok(Some(format!("Escape was pressed {waited} ms after the answer before, and the question about {next} is gone")));
                }
                self.is_old(name) && !self.folder.join(&numbered).exists() && self.left.iter().all(|name| self.is_old(name))
            }
            NameTakenStep::Replace => {
                self.session.press("button", &words(button(GnomeJobAnswer::Replace)?))?;
                wait_until(|| self.is_new(&format!("{name}.bin")) && !self.folder.join(&numbered).exists())
            }
            NameTakenStep::KeepBoth => {
                self.session.press_keys(&[&key_of(&keep_both.expander)?, "wait:300"])?;
                if !is_shown(&windows(self.session, &format!("{capture}-expanded"))?, &words(&keep_both.name)) {
                    return Ok(Some("the way to keep both was opened, and there is nowhere to type a name".to_owned()));
                }
                self.session.press_keys(&[&key_of(&keep_both.response)?])?;
                wait_until(|| self.is_old(name) && self.is_new(&numbered))
            }
            NameTakenStep::KeepBothAs => {
                const TYPED: &str = "typed.txt";
                let answers = key_of(&keep_both.response)?;
                self.session.press_keys(&[&key_of(&keep_both.expander)?, "wait:300", "type:a/b", "wait:300"])?;
                windows(self.session, &format!("{capture}-typed"))?;
                self.session.press_keys(&[&answers])?;
                let again = self.asked(&format!("{capture}-refused"))?;
                // Up to the name of the folder.
                let usual = self.plan().dialog.body.as_ref().map(|body| render_message(body, ARCHIVER.messages)).unwrap_or_default();
                let usual = usual.split('{').next().unwrap_or_default();
                let says_it = again.iter().flat_map(AccessibleNode::walk).any(|node| node.name.contains(usual));
                if !is_shown(&again, &self.heading(name)) || !is_shown(&again, &words(&keep_both.name)) || says_it {
                    return Ok(Some(format!("there can be no file “a/b”, and {name}.bin should be asked about again with the reason for that and a place to type another")));
                }
                // What was typed has the focus. It is not in the dump.
                // Return keeps both while there is a name to type, as in Files (0028 item 5).
                self.session.press_keys(&["Ctrl+a", &format!("type:{TYPED}"), "wait:200", "Return"])?;
                wait_until(|| self.is_old(name) && self.is_new(TYPED))
            }
            NameTakenStep::Escape => {
                self.session.press_keys(&["Escape"])?;
                std::thread::sleep(Duration::from_secs(1));
                self.is_old(name) && self.left.iter().all(|name| self.is_old(name))
            }
        };
        Ok((!done).then(|| format!("then the folder has {:?}, and that is not what was asked for", listed(self.folder))))
    }

    fn compare_end(&self) -> Result<ComparisonOutcome, String> {
        std::thread::sleep(Duration::from_secs(1));
        let mut differences = left_over(self.folder);
        if is_shown(&windows(self.session, "after-the-questions")?, &words(&self.plan().for_all)) {
            differences.push("it is still asked, though the job was stopped".to_owned());
        }
        Ok(ComparisonOutcome::of(differences, || "nothing unfinished is left, and nothing is asked any more".to_owned()))
    }
}

/// How many files there are besides the first, so that some are still to be opened when the worker is held. With 150 a hosted runner had now and then
/// opened every one by then, and nothing was left to fail.
const SEVERAL: usize = 600;

/// Files that cannot be opened, for the worker may open no more: Escape on the question about the first
/// leaves it, the job's row brings it back, and once the trouble is over it is tried again (0028 items 1, 3).
fn compare_question_left(checks: &GnomeChecks, scenario: &'static str, folder: &Path, session: &AppSession, report: &mut VerifyReport) {
    let plan = &checks.plan().job_questions.entry_failed;
    let heading = words(&plan.dialog.heading);
    let (before, _) = heading.split_once(&PlanArgument::Item.to_string()).expect("the heading says which entry it is");
    let asks = |windows: &[AccessibleNode]| windows.iter().find_map(|window| Some(window.find(|node| node.role == "label" && node.name.starts_with(before) && node.is_showing())?.name.clone()));
    let row = &checks.plan().job_presentation.row;
    let (answer, waiting) = (words(&row.answer), words(&checks.plan().job_presentation.waiting));
    let show_jobs = || show_jobs(checks, session, "left");

    let begun = extract_and_hold(checks, session, folder).and_then(|held| {
        let held: Vec<String> = held.split_whitespace().map(ToOwned::to_owned).collect();
        let tell = |what| ask_helper(session, &[&[what], &held.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat());
        tell("starve")?;
        tell("go")?;
        Ok(held)
    });
    let held = match begun {
        Ok(held) => held,
        Err(problem) => return report.compared(scenario, "everything", Err(problem)),
    };

    let left = |report: &mut VerifyReport| -> Result<ComparisonOutcome, String> {
        std::thread::sleep(Duration::from_secs(2));
        let Some(asked) = asks(&windows(session, "failed")?) else { return Ok(ComparisonOutcome::Differs(vec!["no file could be opened, and nothing is asked".to_owned()])) };
        session.press_keys(&["Escape"])?;
        std::thread::sleep(Duration::from_millis(700));
        let shown = show_jobs()?;
        let mut differences = Vec::new();
        if let Some(still) = asks(&shown) {
            differences.push(format!("after Escape “{still}” is asked"));
        }
        if let ComparisonOutcome::Differs(line) = compare_job_line(checks, &shown, 0, &[JobCircumstance::AsksSomething, JobCircumstance::HasAmounts], report)? {
            differences.extend(line);
        }
        differences.extend([&answer, &waiting].into_iter().filter(|text| !is_shown(&shown, text)).map(|text| format!("the job's row has no “{text}”")));
        session.press("button", &answer)?;
        std::thread::sleep(Duration::from_millis(700));
        let back = asks(&windows(session, "brought-back")?);
        if back.as_ref() != Some(&asked) {
            differences.push(format!("“{answer}” should bring “{asked}” back; what is asked is {back:?}"));
        }
        Ok(ComparisonOutcome::of(differences, || format!("“{asked}” went and stayed away; the row says “{waiting}”, and “{answer}” brought it back")))
    };
    let outcome = left(report);
    report.compared(scenario, "a file cannot be opened, Escape and back", outcome);

    let tried_again = || -> Result<ComparisonOutcome, String> {
        ask_helper(session, &[&["feed"], &held.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat())?;
        let again = plan.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::TryAgain)).ok_or("the plan has no button that tries again")?;
        session.press_keys(&[&key_of(&plan.for_all)?, "wait:200", &key_of(&again.label)?])?;
        let are_there = || several().iter().chain([&(LARGE.0.to_owned(), LARGE.1)]).all(|(name, megabytes)| fs::metadata(folder.join(name)).is_ok_and(|file| file.len() == megabytes * 1_000_000));
        let mut differences = if wait_until(are_there) { Vec::new() } else { vec![format!("not every file is there: {:?}", listed(folder))] };
        std::thread::sleep(Duration::from_secs(1));
        differences.extend(left_over(folder));
        Ok(ComparisonOutcome::of(differences, || format!("all {} files are there", SEVERAL + 1)))
    };
    report.compared(scenario, "then the trouble is over, and each is tried again", tried_again());
}

fn several() -> Vec<(String, u64)> {
    (0..SEVERAL).map(|nth| (format!("small-{nth}.bin"), 1)).collect()
}

pub(super) fn is_shown(windows: &[AccessibleNode], text: &str) -> bool {
    windows.iter().any(|window| window.find(|node| node.name == text && node.is_showing()).is_some())
}

fn has_close_button(window: &AccessibleNode) -> bool {
    window.find(|node| node.role == "button" && node.name == super::gnome::CLOSE_BUTTON.0 && node.is_showing()).is_some()
}

fn events(log: &Path) -> Result<Vec<NotificationEvent>, String> {
    let text = fs::read_to_string(log).map_err(|error| format!("{}: {error}", log.display()))?;
    text.lines().map(|line| serde_json::from_str(line).map_err(|error| format!("the notification server wrote something else than it should ({error}): {line}"))).collect()
}

/// The key that the plan gives a control of a dialog, for `keyboard.py`.
pub(super) fn key_of(label: &PlanLabel) -> Result<String, String> {
    label.access_key.map(|key| format!("Alt+{key}")).ok_or_else(|| format!("the plan gives “{}” no access key", words(label)))
}

pub(super) fn words(label: &PlanLabel) -> String {
    render_label(label, ARCHIVER.phrases)
}

/// Opens the popover with the jobs, and gives every window.
pub(super) fn show_jobs(checks: &GnomeChecks, session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
    session.press("toggle button", &checks.jobs_button()?)?;
    windows(session, capture)
}

/// What the extraction is called.
fn called(checks: &GnomeChecks) -> String {
    in_words(checks, &checks.plan().job_presentation.one)
}

pub(super) fn in_words(checks: &GnomeChecks, label: &PlanLabel) -> String {
    in_words_of(checks, label, ARCHIVE)
}

/// The same of an extraction from another archive.
pub(super) fn in_words_of(checks: &GnomeChecks, label: &PlanLabel, archive: &str) -> String {
    let planned = checks.plan().jobs.iter().find(|job| job.operation == ArchiverOperation::Extract.id()).expect("plan --check: every operation that runs as a job is planned");
    words(label).replace(&PlanArgument::Activity.to_string(), &words(&planned.activity)).replace(&PlanArgument::Act.to_string(), &words(&planned.act)).replace(&PlanArgument::WorkedOn.to_string(), archive)
}
