//! Runs of either app in which something is refused to whoever has just asked for it (0030 item 4): what they are
//! told, over the window of the gesture or by itself; how it goes; and that nothing else comes of it.
//!
//! The shipped app refuses no gesture that can be made in it today, so these run an example that puts the same app
//! together and changes one thing that it is given (`apps/archiver/gnome/examples/refusing_gnome/arranged.rs`). The
//! operations, their answers, the plan and the realiser are the shipped ones.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ids::ArchiverOperation;
use diogenes_ui_model::OperationId;

use super::accessibility::AccessibleNode;
use super::job_runs::{PATIENCE, listed, windows};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, ProgramInstead, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

/// What was refused, for the plan's words about it.
#[derive(Debug)]
pub(super) struct RefusedThings {
    pub operation: OperationId,
    /// The file name of each, if it has one, and what the app says of it.
    pub things: Vec<(Option<String>, String)>,
}

/// What the plan makes of that.
#[derive(Debug)]
pub(super) struct RefusalShown {
    /// The accessible that it is, and that one's name.
    pub role: &'static str,
    pub name: String,
    /// What is in it: a role and a name each.
    pub holds: Vec<(&'static str, String)>,
    pub button: String,
}

/// How it is brought about: what the example calls it.
const EVERY_FILE: &str = "EveryFileFromOutside";
const NO_FOLDER: &str = "NoFolderBesideIt";
const DROPPED: &str = "AnArchiveInsideOneIsDropped";
const FOR_NOBODY: &str = "AnArchiveInsideOneForNobody";

/// The log has every refusal, whoever else hears of it.
const REFUSED: &str = "` was refused: ";
const THE_LOG_OF_REFUSALS: SessionNoise = SessionNoise { holds: REFUSED, because: "the log has every refusal (0030 item 2.1)" };

#[derive(Debug)]
struct RefusalRuns<'a> {
    checks: &'a dyn DesktopChecks,
    staged: &'a StagedProduct,
    captures: &'a Path,
    settle_seconds: u32,
    program: &'a Path,
    scratch: PathBuf,
}

pub(super) fn compare_refusals(checks: &dyn DesktopChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, program: &Path, report: &mut VerifyReport) {
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-refusals-{}", std::process::id()));
    let runs = RefusalRuns { checks, staged, captures, settle_seconds, program, scratch };

    runs.run("refused-over-its-window", NO_FOLDER, 1, report, |session, folder, report| {
        // Twice, for the two ways to be rid of it.
        for (capture, way) in [("over-its-window", Leaving::Escape), ("over-its-window-again", Leaving::ItsButton)] {
            let told = checks.extract_selection_here(session).and_then(|()| {
                std::thread::sleep(Duration::from_secs(1));
                let message = refusals_in_the_log(session)?.pop().ok_or("the app did not refuse to extract beside the archive")?;
                let things = RefusedThings { operation: ArchiverOperation::Extract.id(), things: vec![(Some(name(1)), message)] };
                runs.compare_told(session, capture, &things, Place::OverItsWindow)
            });
            report.compared("refused-over-its-window", format!("what is said ({capture})"), told);
            report.compared("refused-over-its-window", format!("reading it ({way:?})"), runs.compare_read(session, way, folder));
        }
        report.compared("refused-over-its-window", "quitting", quit(session, checks));
    });

    runs.run("refused-from-a-drop", DROPPED, 1, report, |session, folder, report| {
        let told = refusals_in_the_log(session).and_then(|messages| {
            // Of one inside another archive there is only a temporary file, which nobody is to be shown.
            let things = RefusedThings { operation: ArchiverOperation::Open.id(), things: messages.into_iter().map(|message| (None, message)).collect() };
            runs.compare_told(session, "from-a-drop", &things, Place::OverItsWindow)
        });
        report.compared("refused-from-a-drop", "what is said", told);
        report.compared("refused-from-a-drop", "reading it", runs.compare_read(session, Leaving::Return, folder));
        report.compared("refused-from-a-drop", "quitting", quit(session, checks));
    });

    for (scenario, count, way) in [("refused-by-itself", 1, Leaving::ItsButton), ("refused-forty-at-once", 40, Leaving::Escape)] {
        runs.run(scenario, EVERY_FILE, count, report, |session, folder, report| {
            let told = refusals_in_the_log(session).and_then(|messages| {
                let things = messages.into_iter().enumerate().map(|(at, message)| (Some(name(at + 1)), message)).collect();
                runs.compare_told(session, scenario, &RefusedThings { operation: ArchiverOperation::Extract.id(), things }, Place::ByItself)
            });
            report.compared(scenario, "what is said", told);
            // Longer than anything but that alert could have kept it.
            std::thread::sleep(Duration::from_secs(1));
            let still_there = session.app_has_ended();
            // The session ends with the app, and what presses the key may be cut off by that: it has pressed it then.
            let pressed = way.leave(session, &runs.button());
            let ended = match (still_there, session.wait_for_end(PATIENCE), pressed) {
                (Some(ended), ..) => Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}) before anybody had read it")])),
                (None, Some(ended), _) if ended == "status 0" => Ok(ComparisonOutcome::of(changes_in(folder, count), || format!("{way:?} closed it, and only then the app ended, with status 0"))),
                (None, Some(ended), _) => Ok(ComparisonOutcome::Differs(vec![format!("the app ended with {ended}")])),
                (None, None, Err(problem)) => Err(problem),
                (None, None, Ok(())) => Ok(ComparisonOutcome::Differs(vec![format!("{} seconds after {way:?} the app still runs, with nothing to show", PATIENCE.as_secs())])),
            };
            report.compared(scenario, "reading it, and the app's end", ended);
        });
    }

    runs.run("refused-to-nobody", FOR_NOBODY, 1, report, |session, _, report| {
        let shown = refusals_in_the_log(session).and_then(|messages| {
            let windows = windows(session, "to-nobody")?;
            let mut differences = Vec::new();
            if messages.len() != 2 {
                differences.push(format!("a script and a restored window were to be refused something, and the log has {} refusals", messages.len()));
            }
            if windows.len() != 1 || !messages.iter().all(|message| windows[0].find(|node| node.name.contains(message.as_str())).is_none()) {
                differences.push(format!("nobody is there to be told, and there is more than the window: {}", names(&windows)));
            }
            Ok(ComparisonOutcome::of(differences, || "what a script and a restored window are refused is in the log, and nowhere else".to_owned()))
        });
        report.compared("refused-to-nobody", "what is shown", shown);
        report.compared("refused-to-nobody", "quitting", quit(session, checks));
    });
    let _ = fs::remove_dir_all(&runs.scratch);
}

/// Where the alert is to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    OverItsWindow,
    /// With no window of the app's.
    ByItself,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leaving {
    Escape,
    Return,
    ItsButton,
}

impl Leaving {
    fn leave(self, session: &AppSession, button: &str) -> Result<(), String> {
        match self {
            Self::Escape => session.press_keys(&["Escape"]),
            Self::Return => session.press_keys(&["Return"]),
            Self::ItsButton => session.press("button", button),
        }
    }
}

impl RefusalRuns<'_> {
    /// Starts the example on so many archives, and lets `compare` look.
    fn run(&self, scenario: &'static str, arranged: &'static str, count: usize, report: &mut VerifyReport, compare: impl FnOnce(&mut AppSession, &Path, &mut VerifyReport)) {
        let folder = self.scratch.join(scenario);
        let archives = match copies_of_an_archive(&folder, count) {
            Ok(archives) => archives,
            Err(problem) => return report.compared(scenario, "everything", Err(problem)),
        };
        println!("run: {} with {arranged}, and {count} archives", self.program.display());
        let request = SessionRequest {
            staged: self.staged,
            desktop: self.checks.desktop(),
            scenario,
            arguments: archives,
            captures: self.captures.join(scenario),
            settle_seconds: self.settle_seconds,
            worker: Some(self.staged.worker()),
            instead: Some(ProgramInstead { program: self.program.to_owned(), environment: Some(("DIOGENES_REFUSES", arranged)) }),
        };
        match AppSession::start(&request) {
            Ok(mut session) => {
                compare(&mut session, &folder, report);
                let noise = [self.checks.session_noise(), &[THE_LOG_OF_REFUSALS]].concat();
                report.compared(scenario, "what the app printed", compare_printed(&session, &noise));
                session.stop();
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }

    fn button(&self) -> String {
        self.checks.refusal_shown(&things_of_no_matter()).button
    }

    fn compare_told(&self, session: &AppSession, capture: &str, refused: &RefusedThings, place: Place) -> Result<ComparisonOutcome, String> {
        let RefusalShown { role, name, holds, button } = self.checks.refusal_shown(refused);
        let windows = windows(session, capture)?;
        let alerts: Vec<&AccessibleNode> = windows.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == role && node.name == name && node.is_showing()).collect();
        let [alert] = alerts[..] else {
            return Ok(ComparisonOutcome::Differs(vec![format!("there is to be one {role} “{name}”, and there are {}; the windows are {}", alerts.len(), names(&windows))]));
        };

        let is_there = |role: &str, name: &str| alert.find(|node| node.role == role && node.name == name).is_some();
        let holds = holds.into_iter().chain([("button", button)]);
        let mut differences: Vec<String> = holds.filter(|(role, name)| !is_there(role, name)).map(|(role, name)| format!("it has no {role} “{name}”")).collect();
        let buttons: Vec<String> = alert.walk().filter(|node| node.role == "button" && node.is_showing()).map(|node| node.name.clone()).collect();
        if buttons.len() != 1 {
            differences.push(format!("it is to be read and has nothing to choose, and its buttons are {}", quoted_list(&buttons)));
        }
        // One over a window is in that one's tree on GNOME, and a window beside it on KDE.
        let has_window = windows.iter().any(|window| window.role == "frame" && window.name != name);
        if has_window != (place == Place::OverItsWindow) {
            differences.push(format!("it is to be {place:?}; the windows are {}", names(&windows)));
        }
        Ok(ComparisonOutcome::of(differences, || format!("“{name}” and why, for {} at once, with one button, {place:?}", refused.things.len())))
    }

    /// That it goes, and that nothing else does or comes.
    fn compare_read(&self, session: &AppSession, way: Leaving, folder: &Path) -> Result<ComparisonOutcome, String> {
        let before = refusals_in_the_log(session)?.len();
        way.leave(session, &self.button())?;
        std::thread::sleep(Duration::from_secs(1));
        if let Some(ended) = session.app_has_ended() {
            return Ok(ComparisonOutcome::Differs(vec![format!("the app ended ({ended}), and its window was open")]));
        }
        let windows = windows(session, &format!("after-{way:?}").to_lowercase())?;
        let mut differences = changes_in(folder, 1);
        let role = self.checks.refusal_shown(&things_of_no_matter()).role;
        if windows.len() != 1 || windows[0].find(|node| node.role == role && node.is_showing()).is_some() {
            differences.push(format!("only the archive's window is to be left; there are {}", names(&windows)));
        }
        if refusals_in_the_log(session)?.len() != before {
            differences.push("reading it asked for the same once more".to_owned());
        }
        Ok(ComparisonOutcome::of(differences, || "it is gone, the window is there as before, and nothing was written".to_owned()))
    }
}

/// For what of an alert does not depend on what it is about.
fn things_of_no_matter() -> RefusedThings {
    RefusedThings { operation: ArchiverOperation::Open.id(), things: vec![(None, String::new())] }
}

fn name(number: usize) -> String {
    format!("photos-{number:02}.zip")
}

fn copies_of_an_archive(folder: &Path, count: usize) -> Result<Vec<PathBuf>, String> {
    let archive = repository_root().join("tests/corpus/zip/plain.zip");
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    (1..=count)
        .map(|number| {
            let copy = folder.join(name(number));
            fs::copy(&archive, &copy).map(|_| copy.clone()).map_err(|error| format!("{}: {error}", copy.display()))
        })
        .collect()
}

/// What is in the folder besides its archives, or is missing.
fn changes_in(folder: &Path, archives: usize) -> Vec<String> {
    let expected: Vec<String> = (1..=archives).map(name).collect();
    let there = listed(folder);
    if there == expected { Vec::new() } else { vec![format!("nothing was to be done, and {} now holds {}", folder.display(), quoted_list(&there))] }
}

/// The app's own words for each, in the order in which they were refused.
fn refusals_in_the_log(session: &AppSession) -> Result<Vec<String>, String> {
    Ok(session.printed_by_the_app()?.iter().filter_map(|line| line.split_once(REFUSED)).map(|(_, message)| message.to_owned()).collect())
}

fn names(windows: &[AccessibleNode]) -> String {
    quoted_list(&windows.iter().map(|window| window.name.clone()).collect::<Vec<_>>())
}
