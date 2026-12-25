//! `cargo xtask verify gnome | kde`: stages the app, starts it in a throwaway desktop
//! session, captures what it shows, and holds that against the plan (0009 D8; 0001
//! Deferred 1).
//!
//! The app is started twice: with nothing to open, and with an archive of the corpus.
//! Each run leaves a screenshot, an accessibility dump, a D-Bus dump and a log under
//! `target/verify/<target>/<empty|archive>/`. What is compared is read from those files,
//! so whoever doubts a result has the same evidence.
//!
//! A comparison ends in PASS, in a list of differences, or in NOT CHECKED with the
//! reason; the last two make the command fail.
//!
//! | Module | What it knows |
//! |---|---|
//! | `session` | how to run and capture the app under `tools/headless-run` |
//! | `accessibility`, `corpus` | how to read a dump, and what an archive is known to hold |
//! | `gnome` | where a plan's nodes are in what that toolkit shows |
//! | `report` | what a comparison comes to |

use std::path::{Path, PathBuf};

use diogenes_ui_model::Platform;

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};
use crate::stage::{StageArgs, repository_root, stage};

mod accessibility;
mod corpus;
mod gnome;
mod report;
mod session;

use accessibility::AccessibleNode;
use report::{ComparisonOutcome, VerifyReport};
use session::{ACCESSIBILITY_DUMP, AppSession, SessionRequest};

#[derive(Debug, clap::Args)]
pub struct VerifyArgs {
    #[command(flatten)]
    stage: StageArgs,

    /// The archive to open in the second run: a file of tests/corpus/zip/ without its ending
    #[arg(long, default_value = "plain")]
    fixture: String,

    /// Where to leave the captures (default: target/verify/<target>)
    #[arg(long, value_name = "DIR")]
    captures: Option<PathBuf>,

    /// How long a window is left alone before it is captured
    #[arg(long, value_name = "SECONDS", default_value_t = 2)]
    settle_seconds: u32,
}

/// One start of the app.
#[derive(Debug)]
struct Scenario {
    /// `empty` or `archive`.
    name: &'static str,
    /// The file name of what is open, as a title shows it.
    document: Option<String>,
    /// The entries it is known to hold.
    entries: Result<Vec<String>, String>,
}

/// What differs between the two desktops: where in what they show a plan's nodes are.
trait DesktopChecks {
    /// As `tools/headless-run --desktop` has it.
    fn desktop(&self) -> &'static str;

    /// What the plan says and only a screenshot shows.
    fn by_eye(&self) -> &'static [&'static str];

    fn compare(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport);
}

pub fn run(args: VerifyArgs) -> CommandResult {
    let fixture = repository_root().join("tests/corpus/zip").join(format!("{}.zip", args.fixture));
    if !fixture.is_file() {
        return Err(CommandFailure::CouldNotRun {
            doing: format!("verifying {}", args.stage.target_name()),
            problem: format!("there is no archive {}", fixture.display()),
            remedy: "name a file of tests/corpus/zip/ without its ending, such as `--fixture plain`".to_owned(),
        });
    }

    let staged = stage(&args.stage)?;
    let checks: Box<dyn DesktopChecks> = match staged.target.platform {
        Platform::Gnome => Box::new(gnome::GnomeChecks::new()),
        Platform::Kde => {
            return Err(CommandFailure::CouldNotRun {
                doing: format!("verifying {}", staged.target.name),
                problem: "it was staged, and holding KDE's window against its plan is not written yet".to_owned(),
                remedy: "that follows in roadmap package M1.P; until then: tools/headless-run --desktop kde".to_owned(),
            });
        }
        platform @ (Platform::Macos | Platform::Windows) => {
            return Err(CommandFailure::CouldNotRun {
                doing: format!("verifying {}", staged.target.name),
                problem: format!("nothing runs and captures a {platform:?} app yet"),
                remedy: "that is roadmap package M8.Win-h for Windows, and M8's for macOS".to_owned(),
            });
        }
    };

    let captures = args.captures.unwrap_or_else(|| repository_root().join("target/verify").join(&staged.target.name.0));
    // Absolute, for the wrapper; and empty, so that no capture of an earlier run is taken for one of this.
    let captures = std::path::absolute(&captures).unwrap_or(captures);
    let scenarios = [
        Scenario { name: "empty", document: None, entries: Ok(Vec::new()) },
        Scenario { name: "archive", document: Some(format!("{}.zip", args.fixture)), entries: corpus::expected_entry_names(&args.fixture) },
    ];

    let mut report = VerifyReport::default();
    report.by_eye.extend(checks.by_eye());
    for scenario in &scenarios {
        let directory = captures.join(scenario.name);
        forget_captures_of(&directory)?;
        println!("run: {} {}", staged.program().display(), scenario.document.as_deref().unwrap_or("(with nothing to open)"));
        let started = AppSession::start(&SessionRequest {
            staged: &staged,
            desktop: checks.desktop(),
            scenario: scenario.name,
            arguments: scenario.document.iter().map(|_| fixture.clone()).collect(),
            captures: directory,
            settle_seconds: args.settle_seconds,
        });
        match started {
            Ok(session) => {
                checks.compare(&session, scenario, &mut report);
                if let Some(ended) = session.app_has_ended() {
                    let said = format!("it ended by itself while it was looked at, with {ended}; {} has its last words", session.capture(session::SESSION_LOG).display());
                    report.compared(scenario.name, "the app", Ok(ComparisonOutcome::Differs(vec![said])));
                }
                session.stop();
            }
            // The other run may still tell something.
            Err(failure) => report.compared(scenario.name, "everything", Err(failure.to_string())),
        }
    }

    let said = report.to_string();
    println!("\n{said}\nCaptures: {}", captures.display());
    if let Err(error) = std::fs::write(captures.join("report.txt"), &said) {
        eprintln!("report.txt was not written there: {error}");
    }
    if report.is_success() {
        return Ok(());
    }
    Err(CommandFailure::CheckFailed {
        check: "verify",
        findings: format!(
            "The app does not show what its plan says, or that could not be found out: see DIFFERS and NOT CHECKED above.\n\
             What is planned: plans/{0}/outline.txt; why: cargo xtask plan --explain {0} <wire-id>. What was seen: {1}",
            checks.desktop(),
            captures.display()
        ),
    })
}

/// Deletes what an earlier run left in one scenario's directory, if it is one of ours.
fn forget_captures_of(directory: &Path) -> CommandResult {
    if !directory.exists() || !directory.join(session::SESSION_LOG).exists() {
        return Ok(());
    }
    std::fs::remove_dir_all(directory).map_err(|error| CommandFailure::CouldNotRun {
        doing: "clearing away the captures of an earlier run".to_owned(),
        problem: format!("{}: {error}", directory.display()),
        remedy: "delete that directory".to_owned(),
    })
}

fn dumped_tree(session: &AppSession) -> Result<AccessibleNode, String> {
    accessibility::read_dump(&session.read_capture(ACCESSIBILITY_DUMP)?)
}

/// Calls a method without arguments that gives one list of strings, and keeps the answer
/// as a capture.
fn bus_strings(session: &AppSession, capture: &str, bus_name: &str, path: &str, interface: &str, method: &str) -> Result<Vec<String>, String> {
    #[derive(Debug, serde::Deserialize)]
    struct Reply {
        data: (Vec<String>,),
    }
    let reply = session.ask(&["busctl", "--user", "--json=short", "call", bus_name, path, interface, method])?;
    std::fs::write(session.capture(capture), &reply).map_err(|error| format!("{capture}: {error}"))?;
    let reply: Reply = serde_json::from_str(&reply).map_err(|error| format!("{interface}.{method} answered something else than a list of names ({error}): {reply}"))?;
    Ok(reply.data.0)
}

/// The rows that are shown against the entries the archive is known to hold.
///
/// Not their order: the plan leaves that to the declared sort and its collation, which is
/// the store's and tested there. A folder is shown without the "/" that a zip ends it with.
fn compare_row_names(
    scenario: &Scenario,
    list: Result<&AccessibleNode, String>,
    names: impl Fn(&AccessibleNode) -> Vec<String>,
) -> Result<ComparisonOutcome, String> {
    let list = list?;
    let mut expected: Vec<String> = scenario.entries.clone()?.into_iter().map(|name| name.strip_suffix('/').map_or(name.clone(), str::to_owned)).collect();
    if let [left_out, ..] = list.everything_not_dumped()[..] {
        return Err(format!("the dump does not hold every row: {left_out}. Choose a smaller fixture"));
    }

    let shown = names(list);
    let mut differences = Vec::new();
    for name in &shown {
        match expected.iter().position(|entry| entry == name) {
            Some(at) => drop(expected.remove(at)),
            None => differences.push(format!("a row is named {name:?}, and tests/corpus/expected/rust-zip.txt has no such entry left")),
        }
    }
    differences.extend(expected.iter().map(|name| format!("the archive holds {name:?}, and no row has that name")));
    Ok(ComparisonOutcome::of(differences, || format!("{}, as in tests/corpus/expected/rust-zip.txt (their order is not compared)", report::quoted_list(&shown))))
}

/// `verify-windows` is how 0005 spelled the tier-2 driver of `verify
/// windows-*`; the old spelling stays as an alias (0009 D8).
pub const UNWRITTEN_VERIFY_WINDOWS: UnwrittenCommand = UnwrittenCommand {
    spelling: "verify-windows",
    will: "launch the Windows build, dump its UI Automation tree and compare it with WINDOWS_PLAN; \
           it is the old spelling of `verify windows-*`'s tier-2 driver",
    ruled_by: "0005 D9–D10, A3; 0009 D8",
    roadmap_package: "M8.Win-h",
    module: "xtask/src/verify/windows/",
};

pub fn run_verify_windows(_typed: UnwrittenCommandArgs) -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN_VERIFY_WINDOWS))
}
