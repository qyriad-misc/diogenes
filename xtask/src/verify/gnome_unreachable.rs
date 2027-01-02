//! Runs of the GNOME app in which somebody opens or chooses what is in no folder of this computer: from a command line or a file manager,
//! where it has no window to say so in, and in a dialog, where the rest of what they chose goes ahead.

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ids::ArchiverOperation;
use diogenes_plan::{PlanArgument, render_message};
use diogenes_ui_model::OperationId;

use super::accessibility::AccessibleNode;
use super::gnome::GnomeChecks;
use super::gnome_list::rows;
use super::job_runs::{PATIENCE, make_with_helper, wait_until, windows};
use super::refusals::{RefusalShown, RefusedThings};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, ProgramInstead, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

const FILE: &str = "readme.txt";
/// `GFile` without GVfs knows no more of it than its name, as of a share that GVfs has not mounted as a folder.
const ELSEWHERE: &str = "http://example.org/somewhere/letters.zip";
const FOLDER_ELSEWHERE: &str = "http://example.org/somewhere/else";

const THE_ADDRESS: SessionNoise = SessionNoise { holds: "has no path on this machine", because: "the log has the address, which nobody is to be shown" };
const NO_PORTAL: &[SessionNoise] = &[
    SessionNoise { holds: "Failed to read portal settings", because: "the portal of this run is a file chooser and nothing else" },
    SessionNoise { holds: "Creating a portal monitor failed", because: "the portal of this run is a file chooser and nothing else" },
];

pub(super) fn compare_unreachable(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-unreachable-{}", std::process::id()));
    let here = scratch.join("here.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&["archive-with", &here.to_string_lossy(), FILE]));
    if let Err(problem) = made {
        return report.compared("opened-from-nowhere", "everything", Err(problem));
    }
    let run = UnreachableRuns { checks, staged, captures, settle_seconds };
    let open = |archive: &str| checks.refusal_shown(&run.refused(ArchiverOperation::Open.id(), archive, &checks.plan().refusals.not_in_a_folder));

    let scenario = "opened-from-nowhere";
    run.run(scenario, vec![ELSEWHERE.into()], false, report, |session, report| {
        report.compared(scenario, "what is said", run.compare_told(session, "told", &open("letters.zip"), &[]));
        report.compared(scenario, "reading it, and the app's end", {
            let pressed = session.press_keys(&["Escape"]);
            match (session.wait_for_end(PATIENCE), pressed) {
                (Some(ended), _) if ended == "status 0" => Ok(ComparisonOutcome::Pass("the app was there until it had been read, and then ended with status 0".to_owned())),
                (Some(ended), _) => Ok(ComparisonOutcome::Differs(vec![format!("the app ended with {ended}")])),
                (None, Err(problem)) => Err(problem),
                (None, Ok(())) => Ok(ComparisonOutcome::Differs(vec!["it was read, and the app still runs with nothing to show".to_owned()])),
            }
        });
    });

    let scenario = "opened-from-nowhere-and-here";
    run.run(scenario, vec![ELSEWHERE.into(), here.clone()], false, report, |session, report| {
        report.compared(scenario, "what is said, and what is opened", run.compare_told(session, "told", &open("letters.zip"), &[FILE]));
        // It has the keyboard only if it is over the window.
        let read = session.press_keys(&["Escape", "wait:500"]).and_then(|()| windows(session, "read"));
        report.compared(scenario, "reading it", read.map(|shown| match (rows(&shown) == [FILE], shown.iter().any(|window| window.name == open("letters.zip").name)) {
            (true, false) => ComparisonOutcome::Pass("Escape closed it, and the archive is still open".to_owned()),
            (_, true) => ComparisonOutcome::Differs(vec!["Escape does not get to it, so it is behind the window of the archive (told.png)".to_owned()]),
            (false, false) => ComparisonOutcome::Differs(vec!["the archive went with it (read.png)".to_owned()]),
        }));
        report.compared(scenario, "quitting", quit(session, checks));
    });

    // What is told by itself holds the app until it has been read, or until somebody quits.
    let scenario = "opened-from-nowhere-and-unread";
    run.run(scenario, vec![ELSEWHERE.into(), here.clone()], false, report, |session, report| {
        report.compared(scenario, "what is said, and what is opened", run.compare_told(session, "told", &open("letters.zip"), &[FILE]));
        report.compared(scenario, "quitting", quit(session, checks));
    });

    let scenario = "chosen-from-nowhere";
    run.run(scenario, Vec::new(), true, report, |session, report| {
        let portal = repository_root().join("xtask/src/verify/file-chooser.py");
        let started = session.ask_for_its_lifetime(&["python3", &portal.to_string_lossy(), "--files", ELSEWHERE, &format!("file://{}", here.display()), "--folder", FOLDER_ELSEWHERE]);
        let chosen = started.and_then(|()| {
            std::thread::sleep(Duration::from_secs(2));
            session.press_keys(&["Ctrl+o", "wait:1000"])?;
            run.compare_told(session, "a-file", &open("letters.zip"), &[FILE])
        });
        report.compared(scenario, "one of two files", chosen);
        let into = session.press_keys(&["Escape", "wait:500", "Ctrl+e", "wait:1000"]).and_then(|()| {
            let refused = run.refused(ArchiverOperation::Extract.id(), "here.zip", &checks.plan().refusals.no_such_destination);
            run.compare_told(session, "a-folder", &checks.refusal_shown(&refused), &[FILE])
        });
        report.compared(scenario, "a folder to extract into", into);
        report.compared(scenario, "quitting", quit(session, checks));
    });
    let _ = std::fs::remove_dir_all(&scratch);
}

#[derive(Debug)]
struct UnreachableRuns<'a> {
    checks: &'a GnomeChecks,
    staged: &'a StagedProduct,
    captures: &'a Path,
    settle_seconds: u32,
}

impl UnreachableRuns<'_> {
    fn refused(&self, operation: OperationId, archive: &str, why: &diogenes_plan::PlanMessage) -> RefusedThings {
        let folder = FOLDER_ELSEWHERE.rsplit('/').next().unwrap_or_default();
        let message = render_message(why, archiver_definition::ARCHIVER.messages).replace(&PlanArgument::Folder.to_string(), folder);
        RefusedThings { operation, things: vec![(Some(archive.to_owned()), message)] }
    }

    fn run(&self, scenario: &'static str, arguments: Vec<PathBuf>, asks_the_portal: bool, report: &mut VerifyReport, compare: impl FnOnce(&mut AppSession, &mut VerifyReport)) {
        println!("run: {} with {arguments:?}", self.staged.program().display());
        let request = SessionRequest {
            staged: self.staged,
            desktop: self.checks.desktop(),
            scenario,
            arguments,
            captures: self.captures.join(scenario),
            settle_seconds: self.settle_seconds,
            worker: asks_the_portal.then(|| self.staged.worker()),
            // Outside a sandbox GTK has dialogs of its own unless it is told.
            instead: asks_the_portal.then(|| ProgramInstead { program: self.staged.program(), environment: Some(("GDK_DEBUG", "portals")) }),
        };
        match AppSession::start(&request) {
            Ok(mut session) => {
                compare(&mut session, report);
                let noise = [self.checks.session_noise(), &[THE_ADDRESS], if asks_the_portal { NO_PORTAL } else { &[] }].concat();
                report.compared(scenario, "what the app printed", compare_printed(&session, &noise));
                session.stop();
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }

    /// `listed`: what the windows beside it show. None: there are none.
    fn compare_told(&self, session: &AppSession, capture: &str, refusal: &RefusalShown, listed: &[&str]) -> Result<ComparisonOutcome, String> {
        let RefusalShown { role, name, holds, button } = refusal;
        let the_alert = |shown: &[AccessibleNode]| shown.iter().flat_map(AccessibleNode::walk).find(|node| node.role == *role && node.name == *name && node.is_showing()).cloned();
        if !wait_until(|| windows(session, capture).is_ok_and(|shown| the_alert(&shown).is_some())) {
            return Ok(ComparisonOutcome::Differs(vec![format!("nothing says “{name}” ({capture}.png)")]));
        }
        let shown = windows(session, capture)?;
        let alert = the_alert(&shown).ok_or("the alert has gone by itself")?;
        let holds = holds.iter().map(|(role, name)| (*role, name)).chain([("button", button)]);
        let mut differences: Vec<String> = holds.filter(|(role, name)| alert.find(|node| node.role == *role && node.name == **name).is_none()).map(|(role, name)| format!("it has no {role} “{name}”")).collect();
        let rows = rows(&shown);
        if rows != listed {
            differences.push(format!("of what has a path, {listed:?} is to be listed, and {} is ({capture}.png)", quoted_list(&rows)));
        }
        Ok(ComparisonOutcome::of(differences, || if listed.is_empty() { format!("“{name}” and why, by itself") } else { format!("“{name}” and why, and what is here is open") }))
    }
}
