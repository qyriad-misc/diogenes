//! What the runs with a job have in common on both desktops: an archive, a session with the app on
//! it, a job that is held in the middle, and what is there afterwards.
//!
//! The job is a real extraction, and slow because its worker is stopped (`jobs.py hold`) while the
//! app is looked at.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::accessibility::{AccessibleNode, put_back_what_was_passed_over, read_applications, take_what_was_passed_over};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::{AppSession, ProgramInstead, SessionRequest};
use super::{BusObject, DesktopChecks, call, compare_printed};
use crate::stage::{StagedProduct, repository_root};

/// The archive of these runs, and what is in it.
pub(super) const ARCHIVE: &str = "backup.zip";
pub(super) const LARGE: (&str, u64) = ("large.bin", 200);
pub(super) const SMALL: (&str, u64) = ("small.bin", 1);

/// With [`LARGE`] after them an extraction is held when these are in their places and that is not.
pub(super) const FINISHED_FIRST: [(&str, u64); 2] = [("one.bin", 1), ("two.bin", 1)];
/// How the store's log says what a cancelled job had finished (`StoreDiagnostic::CancelledJobLeftInPlace`).
pub(super) const CANCELLED_LOG: &str = " was cancelled. Of what it had finished, ";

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
    with_session_of(None, checks, staged, captures, settle_seconds, report, scenario, folder, files, compare);
}

/// The same with a program in place of the staged one, whose worker it still uses.
#[expect(clippy::too_many_arguments, reason = "as above")]
pub(super) fn with_session_of(
    instead: Option<&Path>,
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
    with_session_on(made, instead, checks, staged, captures, settle_seconds, report, scenario, folder, compare);
}

/// The same on an archive that was made otherwise, in `folder`, which is removed at the end.
#[expect(clippy::too_many_arguments, reason = "as above")]
pub(super) fn with_session_on(
    made: Result<PathBuf, String>,
    instead: Option<&Path>,
    checks: &dyn DesktopChecks,
    staged: &StagedProduct,
    captures: &Path,
    settle_seconds: u32,
    report: &mut VerifyReport,
    scenario: &'static str,
    folder: &Path,
    compare: impl FnOnce(&mut AppSession, &mut VerifyReport),
) {
    let archive = match made {
        Ok(archive) => archive,
        Err(problem) => return report.compared(scenario, "everything", Err(problem)),
    };
    println!("run: {} {}, with a job", instead.map_or_else(|| staged.program(), Path::to_owned).display(), archive.display());
    let request =
        SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds,
            worker: instead.map(|_| staged.worker()), instead: instead.map(|program| ProgramInstead { program: program.to_owned(), environment: None }) };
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
    write_archive(&archive, files)?;
    Ok(archive)
}

fn write_archive(archive: &Path, files: &[(&str, u64)]) -> Result<(), String> {
    let archive = archive.to_string_lossy();
    let files: Vec<String> = files.iter().map(|(name, megabytes)| format!("{name}:{megabytes}")).collect();
    make_with_helper(&[&["archive", &*archive], &files.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat())
}

/// Has the helper write an archive.
pub(super) fn make_with_helper(arguments: &[&str]) -> Result<(), String> {
    let made = Command::new("python3").arg(helper()).args(arguments).stdin(Stdio::null()).output().map_err(|error| format!("python3 did not start: {error}"))?;
    if made.status.success() { Ok(()) } else { Err(format!("the archive was not written: {}", String::from_utf8_lossy(&made.stderr).trim())) }
}

/// What is in the archive that is opened beside jobs, so that its window is known by its rows.
const BESIDE: (&str, u64) = ("beside.bin", 1);

/// Has the app open another archive while jobs stand in front of each other. It has to list it at once
/// (0034 item 1): whatever holds those jobs does not end while this waits. `app` is who takes `Open` of
/// `org.freedesktop.Application`.
pub(super) fn compare_opens_beside(session: &AppSession, app: BusObject<'_>, folder: &Path, jobs: &str) -> Result<ComparisonOutcome, String> {
    let other = folder.join("beside.zip");
    write_archive(&other, &[BESIDE])?;
    call(session, app, "Open", &["asa{sv}", "1", &format!("file://{}", other.display()), "0"])?;
    let since = Instant::now();
    std::thread::sleep(Duration::from_secs(1));
    while since.elapsed() < PATIENCE {
        if windows(session, "beside")?.iter().any(|window| window.find(|node| node.name.starts_with(BESIDE.0) && node.is_showing()).is_some()) {
            return Ok(ComparisonOutcome::Pass(format!("an archive that is opened beside {jobs} shows what is in it")));
        }
    }
    Ok(ComparisonOutcome::Differs(vec![format!("an archive was opened beside {jobs}, and {} seconds later it shows nothing", PATIENCE.as_secs())]))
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

/// Waits until both of [`FINISHED_FIRST`] are in their places, and stops the worker. What it answers is for [`go_on`].
pub(super) fn hold_when_some_are_finished(session: &AppSession, folder: &Path) -> Result<String, String> {
    // Besides the archive and the job's own folder.
    ask_helper(session, &["hold-with", &folder.to_string_lossy(), &(FINISHED_FIRST.len() + 1).to_string()])
}

pub(super) fn go_on(session: &AppSession, held: &str) -> Result<(), String> {
    ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat()).map(drop)
}

/// What an extraction has put beside [`ARCHIVE`], where nothing else was.
pub(super) fn files_beside_the_archive(folder: &Path) -> Vec<String> {
    listed(folder).into_iter().filter(|name| name != ARCHIVE && !name.starts_with(".diogenes-staging")).collect()
}

/// Each window of the app that is there now, from a new capture.
pub(super) fn windows(session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
    let dump = format!("{capture}.txt");
    session.capture_again(&format!("{capture}.png"), &dump)?;
    windows_in(session, &dump)
}

/// The same for a comparison of the rows of a list that is longer than what a dump has otherwise.
pub(super) fn windows_with_all_rows(session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
    let dump = format!("{capture}.txt");
    session.capture_again(&format!("{capture}.png"), &dump)?;
    session.dump_with_all_rows(&dump)?;
    windows_in(session, &dump)
}

fn windows_in(session: &AppSession, dump: &str) -> Result<Vec<AccessibleNode>, String> {
    let applications = read_applications(&session.read_capture(dump)?)?;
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

/// How often a look that held is made again because its dump lacked something. A tree is torn for the moment in which a window comes or
/// goes, which is a few looks; one that stays torn is told as such and not waited for to the end of patience.
const LOOKS_AGAIN_AT_SOMETHING_TORN: u32 = 5;

/// Looks again and again until this holds, or patience ends.
///
/// Only the last look counts for what a dump left out (`take_what_was_passed_over`). A look that did not find is made again, so what its dump lacked
/// decided nothing: a tree read while a window comes or goes has places whose accessible went meanwhile, and such a look once made a comparison
/// "not checked" although the look that answered had a whole dump.
///
/// A look that *held* after it had come to the end of something torn is made again as well, a few times: it may have held only because of
/// what was missing, which is the ordinary case of waiting for something to be gone, since a tree is torn exactly while things go. If it is
/// still torn after those looks, the wait holds and says what was left out.
///
/// What was noted before the waiting began is kept, and goes first.
pub(super) fn wait_until(holds: impl Fn() -> bool) -> bool {
    let noted_before = take_what_was_passed_over();
    let deadline = Instant::now() + PATIENCE;
    let mut looks_again_at_something_torn = LOOKS_AGAIN_AT_SOMETHING_TORN;
    let has_held = loop {
        let has_held = holds();
        let left_out_by_this_look = take_what_was_passed_over();
        let is_out_of_time = Instant::now() >= deadline;
        let rests_on_something_torn = has_held && left_out_by_this_look.is_some();
        if rests_on_something_torn && looks_again_at_something_torn > 0 && !is_out_of_time {
            looks_again_at_something_torn -= 1;
        } else if has_held || is_out_of_time {
            put_back_what_was_passed_over(left_out_by_this_look);
            break has_held;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    put_back_what_was_passed_over(noted_before);
    has_held
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::accessibility::read_dump;
    use super::*;

    const LEFT_OUT: &str = "<error reading child 1: the accessible has gone>";

    fn looks_for(dump: &str, name: &str) -> bool {
        read_dump(dump).unwrap().find(|node| node.name == name).is_some()
    }

    #[test]
    fn a_wait_tells_only_what_its_last_look_left_out() {
        let torn = format!("application \"a\"\n  tree\n    table cell \"one\"\n    {LEFT_OUT}\n");
        let whole = "application \"a\"\n  tree\n    table cell \"one\"\n    table cell \"two\"\n";

        // The first look reads a tree out of which something went, and does not find; the second has all of it.
        let looks = Cell::new(0);
        assert!(wait_until(|| {
            looks.set(looks.get() + 1);
            looks_for(if looks.get() == 1 { &torn } else { whole }, "two")
        }));
        assert_eq!((looks.get(), take_what_was_passed_over()), (2, None), "the look that answered saw everything");

        // The look that answers is the one whose dump lacks something, and it stays so however often one looks: that is told.
        let looks = Cell::new(0);
        assert!(wait_until(|| {
            looks.set(looks.get() + 1);
            !looks_for(&torn, "two")
        }));
        assert_eq!((looks.get(), take_what_was_passed_over().as_deref()), (1 + LOOKS_AGAIN_AT_SOMETHING_TORN, Some(LEFT_OUT)));

        // Something is gone, by a tree that was torn while it went and is whole at the next look: the whole one answers.
        let looks = Cell::new(0);
        assert!(wait_until(|| {
            looks.set(looks.get() + 1);
            !looks_for(if looks.get() == 1 { &torn } else { "application \"a\"\n  tree\n    table cell \"one\"\n" }, "two")
        }));
        assert_eq!((looks.get(), take_what_was_passed_over()), (2, None), "the look that answered saw everything");

        // It is not gone after all: the torn look had only not seen it. Then the wait goes on, and ends when it is gone.
        let looks = Cell::new(0);
        assert!(wait_until(|| {
            looks.set(looks.get() + 1);
            let dump = match looks.get() {
                1 => &torn,
                2 => whole,
                _ => "application \"a\"\n  tree\n    table cell \"one\"\n",
            };
            !looks_for(dump, "two")
        }));
        assert_eq!((looks.get(), take_what_was_passed_over()), (3, None), "a torn look that held decided nothing");

        // What a search had left out before the waiting began is not the wait's to forget.
        assert!(!looks_for(&torn, "two"));
        assert!(wait_until(|| looks_for(whole, "two")));
        assert_eq!(take_what_was_passed_over().as_deref(), Some(LEFT_OUT));
    }
}
