//! Runs in which an archive that is open is named by a link to it (0066 sections 5 and 6; 0068): there is one document and
//! one window, and what is done by the link is called by the link's name.
//!
//! The pictures of the failure are those that 0068 Deferred 2 asks for.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::accessibility::AccessibleNode;
use super::job_runs::{SMALL, listed, make_archive, wait_until, windows, with_session_on};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, ProgramInstead, SessionRequest};
use super::{BusObject, DesktopChecks, SessionNoise, call, compare_printed, quit};
use crate::failure::CommandFailure;
use crate::stage::StagedProduct;

/// The link, which is in a folder of its own.
const LINK: &str = "latest.zip";
/// Another archive, and what is in it.
const OTHER: (&str, &str) = ("other.zip", "other.bin");

const WHY_IN_THE_LOG: SessionNoise = SessionNoise { holds: "/downloads/.diogenes-staging-", because: "the store writes down why the job failed, in the words of the system" };

/// How long the store waits for a place at most (0066 section 2), and a window to come.
const LONGER_THAN_A_PLACE_TAKES: Duration = Duration::from_secs(3);

/// `share/backup.zip`, and `downloads/latest.zip`, which leads there.
#[derive(Debug)]
struct Scene {
    archive: PathBuf,
    share: PathBuf,
    downloads: PathBuf,
}

impl Scene {
    fn new(folder: &Path) -> Result<Self, String> {
        let (share, downloads) = (folder.join("share"), folder.join("downloads"));
        let archive = make_archive(&share, &[SMALL])?;
        fs::create_dir_all(&downloads).map_err(|error| format!("{}: {error}", downloads.display()))?;
        run("ln", &["-s", &archive.to_string_lossy(), &downloads.join(LINK).to_string_lossy()])?;
        Ok(Self { archive, share, downloads })
    }
}

/// By a program, since this has to compile where there are no links and no such permissions.
fn run(program: &str, arguments: &[&str]) -> Result<(), String> {
    let output = std::process::Command::new(program).args(arguments).output().map_err(|error| format!("{program} did not start: {error}"))?;
    if output.status.success() { Ok(()) } else { Err(format!("{program} {} ended with {}: {}", arguments.join(" "), output.status, String::from_utf8_lossy(&output.stderr).trim())) }
}

/// A folder in which nobody can make anything while this lives. Root is above permissions, and not above the mark that it can give.
#[derive(Debug)]
struct Unwritable<'a>(&'a Path);

impl<'a> Unwritable<'a> {
    fn new(folder: &'a Path) -> Result<Self, String> {
        let (path, probe) = (folder.to_string_lossy(), folder.join("probe"));
        run("chmod", &["a-w", &path])?;
        let unwritable = Self(folder);
        if fs::write(&probe, b"").is_ok() {
            fs::remove_file(&probe).map_err(|error| format!("{}: {error}", probe.display()))?;
            run("chattr", &["+i", &path])?;
        }
        match fs::write(&probe, b"") {
            Err(_) => Ok(unwritable),
            Ok(()) => Err(format!("{path} cannot be made unwritable for whoever runs this")),
        }
    }
}

impl Drop for Unwritable<'_> {
    fn drop(&mut self) {
        let path = self.0.to_string_lossy();
        // Refused where it was never marked.
        let _ = run("chattr", &["-i", &path]);
        if let Err(problem) = run("chmod", &["u+w", &path]) {
            eprintln!("{path} stays as it is: {problem}");
        }
    }
}

/// `extracting` is the example that puts the same app together and has a file manager's verb extract the link, which no file manager can yet.
pub(super) fn compare_by_a_link(checks: &dyn DesktopChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, extracting: &Result<PathBuf, CommandFailure>, report: &mut VerifyReport) {
    let scratch = |scenario: &str| super::files_of_the_runs().join(format!("diogenes-verify-{}-{scenario}", std::process::id()));

    let scenario = "by-a-link-is-one-window";
    let folder = scratch(scenario);
    match Scene::new(&folder) {
        Ok(scene) => with_session_on(Ok(scene.archive.clone()), None, checks, staged, captures, settle_seconds, report, scenario, &folder, |session, report| {
            report.compared(scenario, "one window for both", one_window(checks, session, &scene));
            // A window with two tabs would ask first, which other runs look at.
            let quitting = session.press_keys(&["Ctrl+w", "wait:600"]).and_then(|()| quit(session, checks));
            report.compared(scenario, "quitting", quitting);
        }),
        Err(problem) => report.compared(scenario, "everything", Err(problem)),
    }

    let scenario = "by-a-link-fails";
    let folder = scratch(scenario);
    let outcome = Scene::new(&folder).and_then(|scene| {
        let program = extracting.as_ref().map_err(ToString::to_string)?;
        let _unwritable = Unwritable::new(&scene.downloads)?;
        println!("run: {} {}, which extracts it by a link", program.display(), scene.archive.display());
        let instead = Some(ProgramInstead { program: program.clone(), environment: Some(("DIOGENES_REFUSES", "ALinkToItIsExtracted")) });
        let arguments = vec![scene.archive.clone()];
        let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments, captures: captures.join(scenario), settle_seconds, worker: Some(staged.worker()), instead };
        let mut session = AppSession::start(&request).map_err(|failure| failure.to_string())?;
        report.compared(scenario, "what is said of it, over a window with another name", says_the_link_s_name(checks, &session, &scene));
        report.compared(scenario, "quitting", session.press_keys(&["Escape", "wait:600"]).and_then(|()| quit(&mut session, checks)));
        report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[WHY_IN_THE_LOG]].concat()));
        session.stop();
        Ok(())
    });
    if let Err(problem) = outcome {
        report.compared(scenario, "everything", Err(problem));
    }
    let _ = fs::remove_dir_all(&folder);
}

/// As a file manager hands it over.
fn open(checks: &dyn DesktopChecks, session: &AppSession, file: &Path) -> Result<(), String> {
    let (bus_name, path) = checks.opens_files(session)?;
    let app = BusObject { bus_name: &bus_name, path: &path, interface: "org.freedesktop.Application" };
    call(session, app, "Open", &["asa{sv}", "1", &format!("file://{}", file.display()), "0"]).map(drop)
}

/// Every document that is shown: a window, or a tab of one with several.
fn documents(shown: &[AccessibleNode]) -> Vec<String> {
    let frames = shown.iter().filter(|window| window.role == "frame");
    let in_a_frame = |frame: &AccessibleNode| {
        let tabs: Vec<String> = frame.walk().filter(|node| node.role == "page tab" && node.name.contains(".zip")).map(|tab| tab.name.clone()).collect();
        if tabs.is_empty() { vec![frame.name.clone()] } else { tabs }
    };
    frames.flat_map(in_a_frame).collect()
}

fn one_window(checks: &dyn DesktopChecks, session: &AppSession, scene: &Scene) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    let mut expect_one = |what: &str, capture: &str| -> Result<(), String> {
        std::thread::sleep(LONGER_THAN_A_PLACE_TAKES);
        let shown = documents(&windows(session, capture)?);
        if shown.len() != 1 || !shown[0].starts_with("backup.zip") {
            differences.push(format!("{what}, “backup.zip” should be all that is shown, and there is {} ({capture}.png)", quoted_list(&shown)));
        }
        Ok(())
    };
    open(checks, session, &scene.downloads.join(LINK))?;
    expect_one("after the link was opened", "the-link")?;
    // Twice within a moment, as by two double clicks, and each by another path.
    open(checks, session, &scene.share.join("../downloads").join(LINK))?;
    open(checks, session, &scene.archive)?;
    expect_one("after both were opened at once", "both-at-once")?;

    // An archive that is another one is shown, so what was asked for before has arrived too.
    let other = scene.share.join(OTHER.0);
    super::job_runs::make_with_helper(&["archive", &other.to_string_lossy(), &format!("{}:1", OTHER.1)])?;
    open(checks, session, &other)?;
    if !wait_until(|| windows(session, "another").is_ok_and(|shown| documents(&shown).len() == 2)) {
        differences.push(format!("{} was opened, and is not shown beside the other (another.png)", OTHER.0));
    }
    Ok(ComparisonOutcome::of(differences, || format!("{LINK} and backup.zip, one after the other and both at once, are one document (the-link.png, both-at-once.png); {} is another", OTHER.0)))
}

fn says_the_link_s_name(checks: &dyn DesktopChecks, session: &AppSession, scene: &Scene) -> Result<ComparisonOutcome, String> {
    checks.show_jobs_as_the_desktop_does(session)?;
    let title = checks.title_of_a_failed_extraction(LINK);
    let says_it = |node: &AccessibleNode| node.name == title && ["dialog", "alert"].contains(&node.role.as_str()) && node.is_showing();
    let mut differences = Vec::new();
    if !wait_until(|| windows(session, "by-a-link-failed").is_ok_and(|shown| shown.iter().any(|window| window.find(says_it).is_some()))) {
        differences.push(format!("nothing says “{title}” (by-a-link-failed.png)"));
    }
    let shown = documents(&windows(session, "by-a-link-failed")?);
    if shown.len() != 1 || !shown[0].starts_with("backup.zip") {
        differences.push(format!("the window of “backup.zip” should be all that is there, and there is {} (by-a-link-failed.png)", quoted_list(&shown)));
    }
    for (folder, holds) in [(&scene.downloads, LINK), (&scene.share, "backup.zip")] {
        let there = listed(folder);
        if there != [holds] {
            differences.push(format!("{} should have {holds} and nothing else, and has {}", folder.display(), quoted_list(&there)));
        }
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{title}”, over the window of “backup.zip” (by-a-link-failed.png)")))
}
