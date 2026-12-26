//! What the runs with a job have in common on both desktops: an archive, a session with the app on
//! it, a job that is held in the middle, and what is there afterwards.
//!
//! The job is a real extraction, and slow because its worker is stopped (`jobs.py hold`) while the
//! app is looked at.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::accessibility::{AccessibleNode, read_applications};
use super::report::VerifyReport;
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, compare_printed};
use crate::stage::{StagedProduct, repository_root};

/// The archive of these runs, and what is in it.
pub(super) const ARCHIVE: &str = "backup.zip";
pub(super) const LARGE: (&str, u64) = ("large.bin", 200);
pub(super) const SMALL: (&str, u64) = ("small.bin", 1);

/// How long anything may take that a person would wait for.
pub(super) const PATIENCE: Duration = Duration::from_secs(30);

/// What a window is in the accessibility tree. Of Qt's, only a main window and a dialog are called
/// so; any other widget that is one, as KDE's of a running job, is a "filler".
const WINDOW_ROLES: &[&str] = &["frame", "dialog", "filler"];

/// Starts the app on an archive of `files`, or on one that never answers if there are none, and lets `compare` look. What the app printed is compared
/// last.
#[expect(clippy::too_many_arguments, reason = "one call for each kind of run, and all of it is needed")]
pub(super) fn with_session(
    checks: &dyn DesktopChecks,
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
        SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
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

pub(super) fn make_archive(folder: &Path, files: &[(&str, u64)]) -> Result<PathBuf, String> {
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
pub(super) fn make_dead_drive(folder: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let archive = folder.join(ARCHIVE);
    let made = Command::new("mkfifo").arg(&archive).status().map_err(|error| format!("mkfifo did not start: {error}"))?;
    if made.success() { Ok(archive) } else { Err(format!("mkfifo ended with {made}")) }
}

pub(super) fn helper() -> PathBuf {
    repository_root().join("xtask/src/verify/jobs.py")
}

pub(super) fn ask_helper(session: &AppSession, arguments: &[&str]) -> Result<String, String> {
    session.ask(&[&["python3", &helper().to_string_lossy()], arguments].concat())
}

/// Each window of the app that is there now, from a new capture.
pub(super) fn windows(session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
    let dump = format!("{capture}.txt");
    session.capture_again(&format!("{capture}.png"), &dump)?;
    let applications = read_applications(&session.read_capture(&dump)?)?;
    Ok(applications.into_iter().flat_map(|application| application.children).filter(|child| WINDOW_ROLES.contains(&child.role.as_str())).collect())
}

/// What of an extraction must not be there once it is over.
pub(super) fn left_over(folder: &Path) -> Vec<String> {
    listed(folder).into_iter().filter(|name| name.starts_with(".diogenes-staging")).map(|name| format!("{name} was left behind")).collect()
}

pub(super) fn listed(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

pub(super) fn wait_until(holds: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        if holds() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}
