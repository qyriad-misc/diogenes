//! `cargo xtask verify gnome | kde`: stages the app, starts it in a throwaway desktop
//! session, captures what it shows, and holds that against the plan (0009 D8; 0001
//! Deferred 1).
//!
//! The app is started twice: with nothing to open, and with an archive of the corpus. What
//! it shows is compared; then, where nothing is open, Open is activated over the free D-Bus
//! surface of its actions and its dialog looked at; and at last it is asked to quit.
//! On GNOME it is started six times more: to extract something, with its windows closed meanwhile or a
//! name taken, and to list what never answers. Each run leaves a screenshot, an accessibility dump, a D-Bus dump and a log under
//! `target/verify/<target>/<empty|archive|job-…>/`. What is compared is read from those files,
//! so whoever doubts a result has the same evidence.
//!
//! A comparison ends in PASS, in a list of differences, or in NOT CHECKED with the
//! reason; the last two make the command fail.
//!
//! | Module | What it knows |
//! |---|---|
//! | `session` | how to run and capture the app under `tools/headless-run` |
//! | `screenshot` | whether a picture has something where the tree has words |
//! | `accessibility`, `corpus` | how to read a dump, and what an archive is known to hold |
//! | `against_plan` | how a whole plan is compared with the tree, without knowing the plan |
//! | `against_plan_gnome`, `against_plan_kde` | what that takes beside the plan on a desktop, and the runs that go through all of it |
//! | `gnome`, `kde` | where a plan's nodes are in what that toolkit shows |
//! | `gnome_jobs` | runs with a job in them, with windows and without |
//! | `gnome_ends` | runs in which a job ends, with something to tell or without, and one whose window closes while it asks |
//! | `gnome_facts` | runs in which somebody looks at what is known of an archive |
//! | `gnome_list` | runs in which somebody finds their way in a list |
//! | `kde_columns` | runs in which the list is sorted and its columns are chosen by keys, moved and made wider with the pointer, and found again |
//! | `gnome_columns` | runs in which the list is sorted and its columns are chosen by keys alone, and found again |
//! | `gnome_settings` | runs in which settings are changed, found again, not saved, and not there |
//! | `gnome_unreachable` | runs in which somebody opens or chooses what is in no folder of this computer |
//! | `gnome_waits`, `kde_waits` | runs with more jobs than may be at work, and an archive opened beside them |
//! | `what_shows` | runs in which a job takes back what came to nothing, and somebody stops the reading of a list |
//! | `by_a_link` | runs in which an archive that is open is named by a link to it |
//! | `doubt` | runs with archives that contradict themselves, or are called damaged |
//! | `refusals` | runs in which something is refused to whoever asked for it |
//! | `report` | what a comparison comes to |

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

use archiver_definition::ARCHIVER;
use diogenes_ui_model::{ActionAvailability, ActionId, JobCircumstance, Platform};

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand, UnwrittenCommandArgs};
use crate::stage::{StageArgs, StagedProduct, build_example, repository_root, stage};

mod accessibility;
mod against_plan;
mod against_plan_gnome;
mod against_plan_kde;
mod by_a_link;
mod corpus;
mod doubt;
mod gnome;
mod gnome_columns;
mod gnome_ends;
mod gnome_facts;
mod gnome_jobs;
mod gnome_left_in_place;
mod gnome_list;
mod gnome_settings;
mod gnome_unreachable;
mod gnome_waits;
mod going_ahead;
mod job_runs;
mod kde;
mod kde_jobs;
mod kde_ends;
mod kde_columns;
mod kde_facts;
mod kde_gallery;
mod kde_left_in_place;
mod kde_list;
mod kde_selection;
mod kde_settings;
mod kde_tabs;
mod kde_waits;
mod refusals;
mod report;
mod screenshot;
mod session;
mod what_shows;

use accessibility::AccessibleNode;
use corpus::CorpusEntry;
use doubt::DoubtWords;
use refusals::{RefusalShown, RefusedThings};
use report::{ComparisonOutcome, VerifyReport};
use screenshot::{Screenshot, WindowFrameKind, compare_screenshot};
use session::{ACCESSIBILITY_DUMP, AppSession, SCREENSHOT, SessionRequest};

/// How long the app has to end once it has been asked to.
const QUITTING_DEADLINE: Duration = Duration::from_secs(10);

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

    /// Only the runs whose names begin so. The others are NOT CHECKED, and the command fails: it is for whoever works on one of them
    #[arg(long, value_name = "BEGINNING")]
    only: Option<String>,

    /// Build and run nothing: look once more through the captures of an earlier run for what nobody planned. For whoever works on the special cases
    #[arg(long)]
    look_again: bool,
}

/// One start of the app.
#[derive(Debug)]
struct Scenario {
    /// `empty` or `archive`.
    name: &'static str,
    /// The file name of what is open, as a title shows it.
    document: Option<String>,
    /// The entries it is known to hold.
    entries: Result<Vec<CorpusEntry>, String>,
}

/// What differs between the two desktops: where in what they show a plan's nodes are.
trait DesktopChecks: std::fmt::Debug {
    /// As `tools/headless-run --desktop` has it.
    fn desktop(&self) -> &'static str;

    /// What the plan says and only a screenshot shows.
    fn by_eye(&self) -> &'static [&'static str];

    /// What the plan says and neither a dump nor a screenshot of a headless session shows.
    fn out_of_reach(&self) -> &'static [&'static str];

    /// What is printed in every session of this desktop and is no complaint about the app.
    fn session_noise(&self) -> &'static [SessionNoise];

    fn compare(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport);

    /// Activates, over the bus, each action that the plan has ask for a file, and holds the
    /// dialog against the plan. It stays open.
    fn compare_file_dialogs(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport);

    /// Each action that the plan has ask for something first, by its id, and what that is if it is no file dialog.
    fn what_gathers(&self) -> Vec<(ActionId, Option<String>)>;

    /// Activates the plan's action that quits.
    fn ask_to_quit(&self, session: &AppSession) -> Result<(), String>;

    /// What the plan has said over a document that is in doubt, or in place of one that could not be
    /// opened for the same reason.
    fn words_of_doubt(&self) -> Result<DoubtWords, String>;

    /// The example that puts this desktop's app together so that it refuses things: its package, and its name.
    fn example_that_refuses(&self) -> (&'static str, &'static str);

    /// The example that puts this desktop's app together so that one job at a time writes to a disk, whatever the
    /// disk says: its package, and its name.
    fn example_where_disks_seek(&self) -> (&'static str, &'static str);

    /// Starts the app with more jobs than may be at work, and holds against the plan what is said of those
    /// that wait. `where_disks_seek` is that example.
    fn compare_waits(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, where_disks_seek: &Path, report: &mut VerifyReport);

    /// Selects everything in the list, and activates the plan's action that extracts it beside the archive.
    fn extract_selection_here(&self, session: &AppSession) -> Result<(), String>;

    /// What the plan has said of things that were not done.
    fn refusal_shown(&self, refused: &RefusedThings) -> RefusalShown;

    /// How the plan has the question whether a job should go ahead.
    fn go_ahead_shown(&self, about: going_ahead::GoAheadAbout) -> Result<going_ahead::GoAheadShown, String>;

    /// What the plan says while folders are made: before the first number, and between the two.
    fn making_folders_shown(&self) -> [String; 2];

    /// Every window, with what shows its jobs open.
    fn windows_with_jobs(&self, session: &AppSession, capture: &str) -> Result<Vec<accessibility::AccessibleNode>, String>;

    /// Holds the row of the `at`th job in these windows against the plan: `job` is what has been done to it, and the app is not asked.
    fn compare_job_line(&self, windows: &[accessibility::AccessibleNode], at: usize, job: &'static [JobCircumstance], report: &mut VerifyReport) -> Result<ComparisonOutcome, String>;

    /// The whole window against the plan, in this situation.
    fn compare_the_window(&self, session: &AppSession, scenario: &'static str, capture: &str, now: &against_plan::Situation, report: &mut VerifyReport);

    /// Presses what stops the one job that there is, in its row.
    fn stop_the_only_job(&self, session: &AppSession, capture: &str) -> Result<(), String>;

    /// Pauses the job that began last, or has it go on. `None`: there is no way to do that on this desktop.
    fn pause_the_last_job(&self, _session: &AppSession, _is_to_pause: bool) -> Option<Result<(), String>> {
        None
    }

    /// Who takes `Open` of `org.freedesktop.Application`: its name on the bus, and its path.
    fn opens_files(&self, session: &AppSession) -> Result<(String, String), String>;

    /// What is over the reason if an extraction from this archive has failed.
    fn title_of_a_failed_extraction(&self, archive: &str) -> String;

    /// Has the session show jobs as this desktop does. Without Plasma KDE has a window of its own for each, which takes
    /// the keyboard from whatever the job asks.
    fn show_jobs_as_the_desktop_does(&self, _session: &AppSession) -> Result<(), String> {
        Ok(())
    }

    /// Starts the app again, on archives with folders in them, and holds against the plan how a list is gone about in and narrowed. Nothing, for a
    /// desktop that has no such runs yet.
    fn compare_lists(&self, _staged: &StagedProduct, _captures: &Path, _settle_seconds: u32, _report: &mut VerifyReport) {}

    /// Starts the app again, for each situation that a job can be in, and holds against the plan where
    /// the job shows, what it asks and when the app ends. Nothing, for a desktop that has no such
    /// runs yet.
    fn compare_jobs(&self, _staged: &StagedProduct, _captures: &Path, _settle_seconds: u32, _report: &mut VerifyReport) {}

    /// Goes through everything that the plan has, and then through what every run has shown since `since`, which is when
    /// this command began. Last, therefore.
    fn compare_whole_plan(&self, _staged: &StagedProduct, _captures: &Path, _settle_seconds: u32, _since: SystemTime, _report: &mut VerifyReport) {}
}

/// Where every run keeps its archives, its sessions and what the app makes. Set once, before the first.
static FILES_OF_THE_RUNS: OnceLock<PathBuf> = OnceLock::new();

fn files_of_the_runs() -> PathBuf {
    FILES_OF_THE_RUNS.get().cloned().unwrap_or_else(std::env::temp_dir)
}

/// KDE's file dialog watches the folders on the way to the one that it shows, and prints a complaint about each file that comes and
/// goes there. A linker that runs anywhere on the machine makes such files in `/tmp`, and what the app prints is compared
/// (`docs/research/linux-dev-environment.md`). So the sessions are elsewhere, and what is started in them is given that for its `TMPDIR`,
/// unless whoever starts this has said where. On GNOME nothing watches, and it is the same so that both are run alike.
fn keep_away_from_linkers() -> Result<(), CommandFailure> {
    let said = std::env::temp_dir();
    // `nix develop` sets one that is in it.
    if !said.starts_with("/tmp") {
        println!("files of the runs: in {}, which is what TMPDIR says", said.display());
        return Ok(());
    }
    let folder = PathBuf::from("/var/tmp/diogenes-verify");
    std::fs::create_dir_all(&folder).map_err(|error| CommandFailure::CouldNotRun {
        doing: "making a folder for the files of the runs".to_owned(),
        problem: format!("{}: {error}", folder.display()),
        remedy: "set TMPDIR to a folder that is not `/tmp` nor in it".to_owned(),
    })?;
    println!("files of the runs: in {}, which is also the app's TMPDIR. Not in {}: KDE's file dialog complains of every file that a linker makes in /tmp", folder.display(), said.display());
    let _ = FILES_OF_THE_RUNS.set(folder);
    Ok(())
}

/// Everything that the runs start: the staged app, and the programs that stand in for it or for its worker.
#[derive(Debug)]
struct BuiltForTheRuns {
    staged: StagedProduct,
    lenient_worker: Result<PathBuf, CommandFailure>,
    refusing: Result<PathBuf, CommandFailure>,
    seeking: Result<PathBuf, CommandFailure>,
}

/// How often it is built anew because somebody was writing meanwhile.
const TRIES_TO_BUILD: u32 = 3;

/// Builds all of it before anything is started, and again if the sources of a job changed on the way.
///
/// The app and its worker come from different invocations of Cargo, and a worker refuses a host of another build, which it knows by a digest
/// of those sources (0008 §2). In a tree that several people write in at once, somebody's edit between the two made every run with a job
/// fail minutes later. What is edited once the runs have begun does not matter: nothing is built then.
fn build_for_the_runs(args: &StageArgs) -> Result<(BuiltForTheRuns, Box<dyn DesktopChecks>), CommandFailure> {
    for attempt in 1..=TRIES_TO_BUILD {
        let began = SystemTime::now();
        let staged = stage(args)?;
        let checks: Box<dyn DesktopChecks> = match staged.target.platform {
            Platform::Gnome => Box::new(gnome::GnomeChecks::new()),
            Platform::Kde => Box::new(kde::KdeChecks::new()),
            platform @ (Platform::Macos | Platform::Windows) => {
                return Err(CommandFailure::CouldNotRun {
                    doing: format!("verifying {}", staged.target.name),
                    problem: format!("nothing runs and captures a {platform:?} app yet"),
                    remedy: "that is roadmap package M8.Win-h for Windows, and M8's for macOS".to_owned(),
                });
            }
        };
        let example = |(package, example): (&str, &str)| build_example(&staged, args, package, example);
        let lenient_worker = example(("diogenes-job-host", "scripted_worker"));
        let refusing = example(checks.example_that_refuses());
        let seeking = example(checks.example_where_disks_seek());
        let Some(edited) = edited_since(began) else { return Ok((BuiltForTheRuns { staged, lenient_worker, refusing, seeking }, checks)) };
        println!("somebody changed {} while this was built, so the app and its worker may be of two builds. Attempt {attempt} of {TRIES_TO_BUILD}", edited.display());
    }
    Err(CommandFailure::CouldNotRun {
        doing: format!("building {} for its runs", args.target_name()),
        problem: format!("the sources that a job runs through changed during each of {TRIES_TO_BUILD} builds, and an app and a worker of different sources refuse each other"),
        remedy: "somebody else is writing in crates/diogenes-job*, diogenes-archive* or diogenes-backend-*: run this again when they pause".to_owned(),
    })
}

/// A source that the build id of the worker is made of (`crates/diogenes-job-host/src/shared/build_id.rs`) and that was written since.
fn edited_since(began: SystemTime) -> Option<PathBuf> {
    fn newer(directory: &Path, began: SystemTime) -> Option<PathBuf> {
        std::fs::read_dir(directory).ok()?.flatten().map(|entry| entry.path()).find_map(|path| {
            if path.is_dir() {
                return newer(&path, began);
            }
            let is_newer = path.extension().is_some_and(|extension| extension == "rs") && path.metadata().and_then(|metadata| metadata.modified()).is_ok_and(|written| written >= began);
            is_newer.then_some(path)
        })
    }
    let is_of_a_job = |name: &str| ["diogenes-job", "diogenes-archive", "diogenes-backend-"].iter().any(|beginning| name.starts_with(beginning));
    let crates = std::fs::read_dir(repository_root().join("crates")).ok()?.flatten();
    crates.filter(|entry| is_of_a_job(&entry.file_name().to_string_lossy())).find_map(|entry| newer(&entry.path().join("src"), began))
}

/// A line that is printed in `tools/headless-run` whether or not the app does all it should.
#[derive(Debug, Clone, Copy)]
struct SessionNoise {
    /// What the line has in it.
    holds: &'static str,
    /// Why it is nothing the app did wrong. For whoever wonders whether it still is so.
    #[expect(dead_code, reason = "it is there to be read here")]
    because: &'static str,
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

    if args.look_again {
        return look_again(&args);
    }
    if let Some(only) = &args.only {
        session::start_only(only);
    }
    keep_away_from_linkers()?;
    let (BuiltForTheRuns { staged, lenient_worker, refusing, seeking }, checks) = build_for_the_runs(&args.stage)?;

    let captures = args.captures.unwrap_or_else(|| repository_root().join("target/verify").join(&staged.target.name.0));
    // Absolute, for the wrapper; and empty, so that no capture of an earlier run is taken for one of this.
    let captures = std::path::absolute(&captures).unwrap_or(captures);
    let scenarios = [
        Scenario { name: "empty", document: None, entries: Ok(Vec::new()) },
        Scenario { name: "archive", document: Some(format!("{}.zip", args.fixture)), entries: corpus::expected_entries(&args.fixture) },
    ];

    let began = SystemTime::now();
    let mut report = VerifyReport::default();
    report.by_eye.extend(checks.by_eye());
    report.out_of_reach.extend(checks.out_of_reach());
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
            worker: None,
            instead: None,
        });
        match started {
            Ok(mut session) => {
                checks.compare(&session, scenario, &mut report);
                if scenario.document.is_none() {
                    checks.compare_file_dialogs(&session, scenario, &mut report);
                }
                report.compared(scenario.name, "quitting", quit(&mut session, &*checks));
                // Last, since an app that is being torn down has the most to complain of.
                report.compared(scenario.name, "what the app printed", compare_printed(&session, checks.session_noise()));
                session.stop();
            }
            // The other run may still tell something.
            Err(failure) => report.compared(scenario.name, "everything", Err(failure.to_string())),
        }
    }

    match lenient_worker {
        Ok(lenient) => doubt::compare_doubts(&*checks, &staged, &captures, args.settle_seconds, &lenient, &mut report),
        Err(failure) => report.compared("in-doubt", "everything", Err(failure.to_string())),
    }
    match &refusing {
        Ok(program) => refusals::compare_refusals(&*checks, &staged, &captures, args.settle_seconds, program, &mut report),
        Err(failure) => report.compared("refused", "everything", Err(failure.to_string())),
    }
    checks.compare_lists(&staged, &captures, args.settle_seconds, &mut report);
    checks.compare_jobs(&staged, &captures, args.settle_seconds, &mut report);
    going_ahead::compare_going_ahead(&*checks, &staged, &captures, args.settle_seconds, &mut report);
    by_a_link::compare_by_a_link(&*checks, &staged, &captures, args.settle_seconds, &refusing, &mut report);
    what_shows::compare_what_shows(&*checks, &staged, &captures, args.settle_seconds, &mut report);
    match seeking {
        Ok(program) => checks.compare_waits(&staged, &captures, args.settle_seconds, &program, &mut report),
        Err(failure) => report.compared("job-waits", "everything", Err(failure.to_string())),
    }

    checks.compare_whole_plan(&staged, &captures, args.settle_seconds, began, &mut report);
    compare_nothing_was_passed_over(&checks.what_gathers(), &mut report);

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

/// A run asks for the file dialogs that can be asked for in it, and passes over the others. Each has to have been asked for in one.
fn compare_nothing_was_passed_over(gathers: &[(ActionId, Option<String>)], report: &mut VerifyReport) {
    let was_looked_at = |action: &ActionId| report.comparisons.iter().any(|comparison| comparison.subject.ends_with(&format!("(asks-{})", action.0)));
    let passed_over: Vec<String> = gathers
        .iter()
        .filter_map(|(action, otherwise)| match otherwise {
            Some(what) => Some(format!("`{}` asks with {what}, and nothing here knows how to look at that", action.0)),
            None => (!was_looked_at(action)).then(|| format!("no run could ask for the file dialog of `{}`", action.0)),
        })
        .collect();
    let outcome = if passed_over.is_empty() { Ok(ComparisonOutcome::Pass(format!("each of the {} that the plan has was looked at in some run", gathers.len()))) } else { Err(passed_over.join("; ")) };
    report.compared("every run", "the dialogs that ask for something first", outcome);
}

fn look_again(args: &VerifyArgs) -> CommandResult {
    let asked = args.stage.target_name();
    let captures = args.captures.clone().unwrap_or_else(|| repository_root().join("target/verify").join(format!("{asked}-nix-{}", std::env::consts::ARCH)));
    let mut report = VerifyReport::default();
    match asked {
        "gnome" => against_plan_gnome::look_again(&gnome::GnomeChecks::new(), &captures, &mut report),
        "kde" => against_plan_kde::look_again(&kde::KdeChecks::new(), &captures, &mut report),
        _ => {
            return Err(CommandFailure::CouldNotRun {
                doing: format!("looking through the captures of {asked}"),
                problem: "only GNOME's and KDE's whole plans are compared".to_owned(),
                remedy: "name `gnome` or `kde`, and say with --captures where the captures are if they are elsewhere".to_owned(),
            });
        }
    }
    println!("{report}");
    if report.is_success() { Ok(()) } else { Err(CommandFailure::CheckFailed { check: "verify", findings: format!("see DIFFERS above, and {}", captures.display()) }) }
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

/// What either app prints: on a machine that is busy, a hosted runner above all, and in every session.
const NOISE_OF_EITHER: &[SessionNoise] = &[
    SessionNoise {
        holds: NOT_ALL_AS_ASKED,
        because: "the log has every end that needs attention, for nobody may ever read what a window has of it (0053 section 1). Runs that leave nothing out look at what is in the folder",
    },
    SessionNoise {
        holds: job_runs::CANCELLED_LOG,
        because: "the log has every cancelled job that had finished something, since the person may have no window that says it (0070 section 2). `job-is-cancelled-part-way` counts the lines",
    },
    gnome_ends::NOT_SHOWN,
    gnome_jobs::ARCHIVE_GONE,
    SessionNoise {
        holds: "the plan wants the D-Bus interface `",
        because: "it is a package of the roadmap, M4.E, and the app says that it does not have it yet. Whoever builds it takes this line out, so that it would be reported if it came back",
    },
    SessionNoise {
        holds: "`update` took ",
        because: "the store tells of each update over its budget, and one run of a debug build is no measurement. The scale tests are what holds the budget. One of `LONGEST_UPDATE` or more is reported all the same",
    },
    SessionNoise {
        holds: "the archive names more folders that it does not list than get a row",
        because: "`going_ahead` opens an archive on purpose that does, and this is how the store says it (0036 amendment 17)",
    },
    SessionNoise {
        holds: "no settings are remembered, because this is an example of something else",
        because: "the examples of KDE that refuse things and that take every disk for one that seeks have no storage for settings, and say so. The app itself has one",
    },
];

/// An update takes so long only if the window stands still for somebody, whatever machine this is and however busy: a budget is some milliseconds.
const LONGEST_UPDATE: Duration = Duration::from_secs(1);

/// Whether the store says of an update that it took longer than that: "`update` took 1.03s for …".
fn took_too_long(line: &str) -> bool {
    let Some((_, after)) = line.split_once("`update` took ") else { return false };
    let took = after.split(' ').next().unwrap_or_default();
    // As `Duration` prints itself. Whatever this cannot read is no excuse either.
    let seconds = [("ns", 1e-9), ("µs", 1e-6), ("ms", 1e-3), ("s", 1.0)].into_iter().find_map(|(unit, seconds)| Some(took.strip_suffix(unit)?.parse::<f64>().ok()? * seconds));
    seconds.is_none_or(|seconds| seconds >= LONGEST_UPDATE.as_secs_f64())
}

/// How the store's log says that a job ran to its end and something is otherwise than anybody chose (`StoreDiagnostic::JobNotAllAsAsked`).
const NOT_ALL_AS_ASKED: &str = "is done, and not everything is as it was asked for: ";

/// That the log has it, for somebody who never read what a window had of it, with this number left out.
fn differences_of_the_log(session: &AppSession, left_out: usize) -> Result<Vec<String>, String> {
    let wanted = format!("{NOT_ALL_AS_ASKED}{left_out} left out");
    let times = session.printed_by_the_app()?.iter().filter(|line| line.contains(&wanted)).count();
    Ok(if times == 1 { Vec::new() } else { vec![format!("the log should say once that something was left out, “{wanted}”; it does {times} times (session.log)")] })
}

/// Asks the app to quit, and waits until it has.
fn quit(session: &mut AppSession, checks: &dyn DesktopChecks) -> Result<ComparisonOutcome, String> {
    let its_last_words = format!("{} has its last words", session.capture(session::SESSION_LOG).display());
    let ended_by_itself = |ended: String| Ok(ComparisonOutcome::Differs(vec![format!("the app ended by itself while it was looked at, with {ended}; {its_last_words}")]));
    if let Some(ended) = session.app_has_ended() {
        return ended_by_itself(ended);
    }
    if let Err(problem) = checks.ask_to_quit(session) {
        // It may have gone in the meantime, which says more than that nobody answered.
        return match session.wait_for_end(Duration::from_secs(1)) {
            Some(ended) => ended_by_itself(ended),
            None => Err(problem),
        };
    }
    Ok(match session.wait_for_end(QUITTING_DEADLINE) {
        Some(ended) if ended == "status 0" => ComparisonOutcome::Pass("asked to over the bus, it ended with status 0".to_owned()),
        Some(ended) => ComparisonOutcome::Differs(vec![format!("asked to quit, the app ended with {ended}; {its_last_words}")]),
        None => ComparisonOutcome::Differs(vec![format!("asked to quit, the app still ran {} seconds later", QUITTING_DEADLINE.as_secs())]),
    })
}

/// What a worker says to a host that is not of its own build (`crates/diogenes-job/src/hosted.rs`).
const OF_ANOTHER_BUILD: &str = "diogenes-job: this is build ";

/// Toolkits say on standard error what they were asked to do and could not, and the
/// realisers what a plan has that they do not show. Nothing else in a session would tell.
fn compare_printed(session: &AppSession, noise: &[SessionNoise]) -> Result<ComparisonOutcome, String> {
    let (known, complaints): (Vec<String>, Vec<String>) = session.printed_by_the_app()?.into_iter().partition(|line| !took_too_long(line) && noise.iter().chain(NOISE_OF_EITHER).any(|noise| line.contains(noise.holds)));
    let advice = |line: &str| match line.contains(OF_ANOTHER_BUILD) {
        true => ". The app and its worker were built from different sources: somebody changed a crate that jobs run through between the two builds. Nothing is wrong with the app; run this again",
        false => "",
    };
    let differences = complaints.into_iter().map(|line| format!("it printed: {line}{}", advice(&line))).collect();
    Ok(ComparisonOutcome::of(differences, || match known.len() {
        0 => "nothing".to_owned(),
        lines => format!("nothing but {lines} lines known to be no complaint about the app (session.log)"),
    }))
}

/// Holds the picture of the window against the window in the tree.
fn compare_picture(session: &AppSession, window: &AccessibleNode, frame: WindowFrameKind) -> Result<ComparisonOutcome, String> {
    compare_screenshot(&Screenshot::read(&session.capture(SCREENSHOT))?, window, frame)
}

/// That a page for when nothing is open has gone, now that something is.
fn compare_gone(window: &AccessibleNode, title: &str) -> Result<ComparisonOutcome, String> {
    if window.find(|node| node.is_showing() && node.name == title).is_some() {
        return Ok(ComparisonOutcome::Differs(vec![format!("“{title}” is still shown while a document is open")]));
    }
    match window.everything_not_dumped()[..] {
        [] => Ok(ComparisonOutcome::Pass("gone, as a document is open".to_owned())),
        [left_out, ..] => Err(format!("it was not found, and the dump does not hold everything: {left_out}. Choose a smaller fixture")),
    }
}

/// An action as the bus tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ExportedAction {
    name: String,
    is_enabled: bool,
}

/// An action as it is planned.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PlannedAction {
    /// As the bus names it.
    name: String,
    /// In the window that was looked at. `None` where the definition leaves it to the app's
    /// state, which no plan has.
    is_enabled: Option<bool>,
}

/// Whether an action can be invoked in this run, whatever the app decides.
fn can_be_invoked_in(scenario: &Scenario, action: ActionId) -> bool {
    PlannedAction::declared(String::new(), action, scenario.document.is_some()).is_enabled == Some(true)
}

impl PlannedAction {
    /// An action of the platform's own, which nobody declared and nothing disables.
    fn of_the_catalog(name: String) -> Self {
        Self { name, is_enabled: Some(true) }
    }

    fn declared(name: String, id: ActionId, has_document: bool) -> Self {
        let declared = ARCHIVER.actions.iter().find(|action| action.id == id).expect("plan --check: a planned action is declared");
        let is_enabled = match declared.enabled {
            ActionAvailability::Always => Some(true),
            ActionAvailability::InADocument => Some(has_document),
            // Whatever a document's observable says, it says it of no window without one.
            ActionAvailability::When(_) if !has_document && ARCHIVER.waits_for_a_document(declared) => Some(false),
            ActionAvailability::When(_) => None,
        };
        Self { name, is_enabled }
    }
}

/// Neither more nor fewer actions than planned, and none disabled that should always be there.
fn compare_exported_actions(planned: &[PlannedAction], exported: &[ExportedAction], place: &str) -> ComparisonOutcome {
    let names_planned: Vec<String> = planned.iter().map(|action| action.name.clone()).collect();
    let names_exported: Vec<String> = exported.iter().map(|action| action.name.clone()).collect();
    let mut differences = report::differences_as_sets(&names_planned, &names_exported);

    let mut left_to_the_app = Vec::new();
    for action in exported {
        let as_text = |is_enabled| if is_enabled { "enabled" } else { "disabled" };
        match planned.iter().find(|planned| planned.name == action.name).map(|planned| planned.is_enabled) {
            Some(Some(wanted)) if wanted != action.is_enabled => {
                differences.push(format!("`{}` should be {} in this window whatever the app does; it is {}", action.name, as_text(wanted), as_text(action.is_enabled)));
            }
            Some(None) => left_to_the_app.push(format!("`{}` is {}, which the app decides", action.name, as_text(action.is_enabled))),
            _ => {}
        }
    }
    ComparisonOutcome::of(differences, || format!("exactly {} at {place}; {}", names_planned.join(", "), if left_to_the_app.is_empty() { "each enabled or disabled as it should be there".to_owned() } else { left_to_the_app.join(", ") }))
}

fn dumped_tree(session: &AppSession) -> Result<AccessibleNode, String> {
    accessibility::read_dump(&session.read_capture(ACCESSIBILITY_DUMP)?)
}

/// Calls a method, and gives its answer as `busctl` writes it. `arguments` begin with their
/// signature, if there are any.
fn call(session: &AppSession, object: BusObject<'_>, method: &str, arguments: &[&str]) -> Result<String, String> {
    let BusObject { bus_name, path, interface } = object;
    session.ask(&[&["busctl", "--user", "--json=short", "call", bus_name, path, interface, method], arguments].concat())
}

/// The results that such an answer holds.
fn results_in<Results: serde::de::DeserializeOwned>(answer: &str) -> Result<Results, String> {
    #[derive(Debug, serde::Deserialize)]
    struct Answer<Results> {
        data: Results,
    }
    let read: Answer<Results> = serde_json::from_str(answer).map_err(|error| format!("the answer over the bus is something else than it should be ({error}): {answer}"))?;
    Ok(read.data)
}

/// Keeps an answer with the captures.
fn keep(session: &AppSession, capture: &str, answer: &str) -> Result<(), String> {
    std::fs::write(session.capture(capture), answer).map_err(|error| format!("{capture}: {error}"))
}

/// Whose method is called.
#[derive(Debug, Clone, Copy)]
struct BusObject<'a> {
    bus_name: &'a str,
    path: &'a str,
    interface: &'a str,
}

/// A row, as far as it is compared.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ShownRow {
    name: String,
    /// The words of the size column. `None` if the list has none.
    size: Option<String>,
}

/// The rows that are shown against the entries the archive is known to hold: each entry's
/// name, and its size where `size_words` knows how the desktop writes it.
///
/// Not their order: the plan leaves that to the declared sort and its collation, which is
/// the store's and tested there. A folder is shown without the "/" that a zip ends it with.
///
/// `in_folders`: the list has folders, which are closed at first, so that it shows what is in none.
fn compare_rows(
    scenario: &Scenario,
    in_folders: bool,
    list: Result<&AccessibleNode, String>,
    rows: impl Fn(&AccessibleNode) -> Vec<ShownRow>,
    size_words: fn(u64) -> Option<String>,
) -> Result<ComparisonOutcome, String> {
    let list = list?;
    if let [left_out, ..] = list.everything_not_dumped()[..] {
        return Err(format!("the dump does not hold every row: {left_out}. Choose a smaller fixture"));
    }
    let entries = scenario.entries.clone()?;
    Ok(differences_in_rows(if in_folders { in_no_folder(entries) } else { entries }, &rows(list), size_words))
}

/// What is in no folder, and the folders that the others are in, whether or not the archive lists those.
fn in_no_folder(entries: Vec<CorpusEntry>) -> Vec<CorpusEntry> {
    let (inside, mut outside): (Vec<_>, Vec<_>) = entries.into_iter().partition(|entry| entry.name.trim_end_matches('/').contains('/'));
    for entry in inside {
        let folder = format!("{}/", entry.name.split('/').next().expect("there is a `/` in it"));
        if !outside.iter().any(|entry| entry.name == folder) {
            outside.push(CorpusEntry { name: folder, size: None });
        }
    }
    outside
}

fn differences_in_rows(mut expected: Vec<CorpusEntry>, shown: &[ShownRow], size_words: fn(u64) -> Option<String>) -> ComparisonOutcome {
    const SOURCE: &str = "tests/corpus/expected/rust-zip.txt";
    let has_name = |entry: &CorpusEntry, row: &ShownRow| entry.name.strip_suffix('/').unwrap_or(&entry.name) == row.name;
    // What should be in the size column, if that can be said.
    let words = |entry: &CorpusEntry| match entry.size {
        Some(size) => size_words(size),
        None => Some(String::new()),
    };
    let has_size = |entry: &CorpusEntry, row: &ShownRow| words(entry).is_none_or(|words| row.size.as_ref().is_none_or(|size| *size == words));

    let mut differences = Vec::new();
    let mut sizes = 0;
    for row in shown {
        // Two entries may have one name, and then the size tells which is which.
        let at = expected.iter().position(|entry| has_name(entry, row) && has_size(entry, row)).or_else(|| expected.iter().position(|entry| has_name(entry, row)));
        let Some(entry) = at.map(|at| expected.remove(at)) else {
            differences.push(format!("a row is named {:?}, and {SOURCE} has no such entry left", row.name));
            continue;
        };
        if !has_size(&entry, row) {
            let (shown, wanted) = (row.size.clone().unwrap_or_default(), words(&entry).unwrap_or_default());
            differences.push(format!("the row {:?} says “{shown}” for a size; by {SOURCE} it should say “{wanted}”", row.name));
        }
        sizes += usize::from(row.size.is_some() && words(&entry).is_some());
    }
    differences.extend(expected.iter().map(|entry| format!("the archive holds {:?}, and no row has that name", entry.name)));
    ComparisonOutcome::of(differences, || {
        let names: Vec<String> = shown.iter().map(|row| row.name.clone()).collect();
        format!("{}, and the size of {sizes} of them, as in {SOURCE} (their order and times are not compared)", report::quoted_list(&names))
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_stands_still_is_no_noise() {
        let line = |took: Duration| format!("diogenes: `update` took {took:?} for `SortRequested`, of which 1ms in the application");
        let long = [Duration::from_secs(1), Duration::from_millis(1_500), Duration::from_secs(38)];
        assert!(long.iter().all(|took| took_too_long(&line(*took))));
        let short = [Duration::ZERO, Duration::from_nanos(12), Duration::from_micros(812), Duration::from_micros(3_214), Duration::from_millis(999)];
        assert!(!short.iter().any(|took| took_too_long(&line(*took))));
        assert!(took_too_long("`update` took ages for `SortRequested`") && !took_too_long("anything else"));
    }

    #[test]
    fn a_dialog_that_no_run_asked_for_is_named() {
        let gathers = [(ActionId("open"), None), (ActionId("extract-to"), None)];
        let judged = |subjects: &[&str], gathers: &[(ActionId, Option<String>)]| {
            let mut report = VerifyReport::default();
            subjects.iter().for_each(|subject| report.compared("a run", *subject, Ok(ComparisonOutcome::Pass(String::new()))));
            compare_nothing_was_passed_over(gathers, &mut report);
            format!("{:?}", report.comparisons.pop().unwrap().outcome)
        };
        assert!(judged(&["the whole of it (asks-open)", "the whole of it (asks-extract-to)"], &gathers).starts_with("Pass"));
        let one = judged(&["the whole of it (asks-open)"], &gathers);
        assert!(one.starts_with("NotChecked") && one.contains("`extract-to`") && !one.contains("`open`"), "{one}");
        assert!(judged(&[], &[(ActionId("open"), Some("Form".to_owned()))]).contains("Form"));
    }

    fn entry(name: &str, size: Option<u64>) -> CorpusEntry {
        CorpusEntry { name: name.to_owned(), size }
    }

    fn row(name: &str, size: &str) -> ShownRow {
        ShownRow { name: name.to_owned(), size: Some(size.to_owned()) }
    }

    #[test]
    fn a_row_has_the_name_and_the_size_of_its_entry() {
        let archive = || vec![entry("folder/", None), entry("a", Some(7)), entry("a", Some(9)), entry("large", Some(123_456))];
        let compare = |rows: &[ShownRow]| differences_in_rows(archive(), rows, |bytes| (bytes < 1000).then(|| format!("{bytes} B")));

        // Two of a name in the other order, and a size that nobody here can write.
        let agreed = compare(&[row("a", "9 B"), row("a", "7 B"), row("folder", ""), row("large", "123.5 kB")]);
        assert!(matches!(&agreed, ComparisonOutcome::Pass(said) if said.contains("the size of 3 of them")), "{agreed:?}");

        let said = format!("{:?}", compare(&[row("a", "9 B"), row("a", "0 B"), row("folder", ""), row("larger", "")]));
        assert!(said.contains("says “0 B” for a size") && said.contains("should say “7 B”") && said.contains("no such entry left") && said.contains("no row has that name"), "{said}");
    }

    #[test]
    fn a_list_in_folders_shows_what_is_in_none() {
        let archive = vec![entry("listed/", None), entry("listed/a", Some(1)), entry("unlisted/b/c", Some(2)), entry("unlisted/d", Some(3)), entry("e", Some(4))];
        let names: Vec<_> = in_no_folder(archive).into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["listed/", "e", "unlisted/"]);
    }

    #[test]
    fn an_action_that_is_disabled_without_a_reason_is_said() {
        let planned = [PlannedAction::of_the_catalog("close".to_owned()), PlannedAction { name: "open-entry".to_owned(), is_enabled: None }];
        let exported = |close| [ExportedAction { name: "close".to_owned(), is_enabled: close }, ExportedAction { name: "open-entry".to_owned(), is_enabled: false }];
        let agreed = compare_exported_actions(&planned, &exported(true), "here");
        assert!(matches!(&agreed, ComparisonOutcome::Pass(said) if said.contains("`open-entry` is disabled, which the app decides")), "{agreed:?}");
        assert!(format!("{:?}", compare_exported_actions(&planned, &exported(false), "here")).contains("`close` should be enabled"));
    }
}
