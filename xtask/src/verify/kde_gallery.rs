//! A run of the KDE gallery (0004 D7): the application that is no archiver, realised by the same code. Its action list is held
//! against its plan over the bus, and its prompts, its settings and its job are gone through in a real session, with a picture of each.
//!
//! Its words are written out here, for `xtask` has the archiver's definition and not this one. What needs no window is in
//! `crates/diogenes-kde-gallery/tests/gallery.rs`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use diogenes_plan::kde::KdeActionName;

use super::accessibility::AccessibleNode;
use super::job_runs::{wait_until, windows};
use super::kde::{KdeChecks, actions_on_the_bus};
use super::kde_ends::{close_the_message, message};
use super::kde_list::{expect, rows};
use super::report::{ComparisonOutcome, VerifyReport, differences_as_sets, quoted_list};
use super::session::{AppSession, ProgramInstead, SessionRequest};
use super::{DesktopChecks, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

const PROGRAM: &str = "diogenes-kde-gallery";
const SCENARIO: &str = "gallery";

/// What was found last is first, and drawers before shells.
const AS_OPENED: &[&str] = &["Winkles", "Whelks", "Cowries", "found today 10.jpg", "found today 2.jpg"];
const DRAWERS_AMONG_SHELLS: &[&str] = &["Winkles", "found today 10.jpg", "Whelks", "found today 2.jpg", "Cowries"];

pub(super) fn compare_gallery(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let folder = super::files_of_the_runs().join(format!("diogenes-verify-gallery-{}", std::process::id()));
    let cabinet = folder.join("north shore.csv");
    let made = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&cabinet, "nobody reads this\n")).map_err(|error| format!("{}: {error}", cabinet.display()));
    let program = match made.and_then(|()| build(staged)) {
        Ok(program) => program,
        Err(problem) => return report.compared(SCENARIO, "everything", Err(problem)),
    };
    println!("run: {} {}", program.display(), cabinet.display());
    let instead = Some(ProgramInstead { program: program.clone(), environment: None });
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario: SCENARIO, arguments: vec![cabinet], captures: captures.join(SCENARIO), settle_seconds, worker: None, instead };
    match AppSession::start(&request) {
        Ok(mut session) => {
            report.compared(SCENARIO, "its actions", its_actions(&session, &program));
            report.compared(SCENARIO, "its rows, and what is said if none is found", its_rows(checks, &session));
            report.compared(SCENARIO, "its settings", its_settings(checks, &session));
            report.compared(SCENARIO, "a question of each kind", its_questions(checks, &session));
            report.compared(SCENARIO, "a job that goes through everything", its_job(checks, &session));
            report.compared(SCENARIO, "how its jobs end", its_ends(checks, &session));
            report.compared(SCENARIO, "quitting", quit(&mut session, checks));
            report.compared(SCENARIO, "what it printed", compare_printed(&session, checks.session_noise()));
            session.stop();
        }
        Err(failure) => report.compared(SCENARIO, "everything", Err(failure.to_string())),
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// Beside the staged app's build, whose C++ it shares.
fn build(staged: &StagedProduct) -> Result<PathBuf, String> {
    let target = repository_root().join("target/build").join(&staged.target.name.0);
    println!("cargo: {PROGRAM}");
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(repository_root())
        .args(["build", "--locked", "--package", PROGRAM, "--target-dir"])
        .arg(&target)
        .status()
        .map_err(|error| format!("Cargo did not start: {error}"))?;
    if !status.success() {
        return Err(format!("Cargo ended with {status}; see it alone with: cargo build -p {PROGRAM}"));
    }
    Ok(target.join("debug").join(PROGRAM))
}

fn its_actions(session: &AppSession, program: &Path) -> Result<ComparisonOutcome, String> {
    let output = Command::new(program).arg("--list-planned-actions").output().map_err(|error| format!("{} did not start: {error}", program.display()))?;
    let planned: Vec<String> = String::from_utf8_lossy(&output.stdout).lines().map(str::to_owned).collect();
    if planned.is_empty() {
        return Err(format!("{} --list-planned-actions names none", program.display()));
    }
    let exported = actions_on_the_bus(session)?;
    Ok(ComparisonOutcome::of(differences_as_sets(&planned, &exported), || format!("exactly the {} of its plan: {}", planned.len(), planned.join(", "))))
}

fn choose(checks: &KdeChecks, session: &AppSession, action: &'static str) -> Result<(), String> {
    checks.activate(session, &KdeActionName(action.into()))
}

fn says(shown: &[AccessibleNode], text: &str) -> bool {
    shown.iter().any(|window| window.find(|node| node.is_showing() && (node.name.contains(text) || node.description.contains(text))).is_some())
}

/// Waits until something shows this, and keeps a picture of that.
fn wait_for(session: &AppSession, differences: &mut Vec<String>, capture: &str, text: &str) -> bool {
    let has_come = wait_until(|| windows(session, capture).is_ok_and(|shown| says(&shown, text)));
    if !has_come {
        differences.push(format!("nothing says “{text}” ({capture}.png)"));
    } else if let Err(problem) = windows(session, capture) {
        // The picture was taken before the tree was read, and may be of a moment ago.
        differences.push(problem);
    }
    has_come
}

fn its_rows(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    expect(&mut differences, session, "cabinet", "the cabinet", AS_OPENED, rows)?;
    choose(checks, session, "edit_find")?;
    session.press_keys(&["wait:300", "type:cowrie", "wait:500"])?;
    expect(&mut differences, session, "found", "the drawer with cowries, opened,", &["Cowries", "map cowrie.jpg", "money cowrie.jpg", "tiger cowrie.jpg"], |shown| {
        let mut found = rows(shown);
        found.sort();
        found
    })?;
    session.press_keys(&["type:zz", "wait:500"])?;
    wait_for(session, &mut differences, "nothing-found", "No items matching the search");
    if !says(&windows(session, "nothing-found")?, "12") {
        differences.push("the panel says another number of shells while something is searched for than 12 (nothing-found.png)".to_owned());
    }
    session.press_keys(&["Escape", "wait:500"])?;
    expect(&mut differences, session, "all-again", "the cabinet, no longer searched,", AS_OPENED, rows)?;
    Ok(ComparisonOutcome::of(differences, || "they are sorted, searched, and there again (cabinet.png, found.png, nothing-found.png)".to_owned()))
}

fn its_settings(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    choose(checks, session, "options_configure")?;
    if wait_for(session, &mut differences, "settings", "This changes every cabinet that is open.") {
        session.press("check box", "Drawers first")?;
        session.press("button", "Apply")?;
        expect(&mut differences, session, "settings-applied", "the cabinet, without drawers first,", DRAWERS_AMONG_SHELLS, rows)?;
        session.press("button", "Defaults")?;
        session.press("button", "OK")?;
        expect(&mut differences, session, "settings-default", "the cabinet, as it was,", AS_OPENED, rows)?;
    }
    Ok(ComparisonOutcome::of(differences, || "KDE's dialog has them, and the list follows (settings.png)".to_owned()))
}

/// Every kind of dialog that an action asks with. All but the two for a file are answered.
fn its_questions(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    for (action, capture, title) in [("file_open", "asks-for-files", "Open Cabinet"), ("file_new", "asks-for-a-new-file", "New Cabinet")] {
        choose(checks, session, action)?;
        wait_for(session, &mut differences, capture, title);
        session.press_keys(&["Escape", "wait:500"])?;
    }

    choose(checks, session, "lock")?;
    if wait_for(session, &mut differences, "asks-for-a-password", "New password for this cabinet") {
        session.press_keys(&["type:seashell", "Return", "wait:500"])?;
        wait_for(session, &mut differences, "locked", "This cabinet is locked.");
    }

    choose(checks, session, "swap")?;
    if wait_for(session, &mut differences, "asks-its-own-question", "One shell leaves this cabinet for Crates of Thebes.") {
        session.press("button", "Give It Away")?;
    }

    // The keyboard is in the list, as whoever has just closed a dialog finds it.
    session.press_keys(&["wait:300", "Ctrl+a", "wait:300"])?;
    choose(checks, session, "throw-away")?;
    if wait_for(session, &mut differences, "asks-before-throwing-away", "Throw away?") {
        session.press_in("Throw Away — Shell Cabinet", "button", "Throw Away")?;
        wait_for(session, &mut differences, "thrown-away", "You have thrown shells away.");
    }

    choose(checks, session, "appraise")?;
    if wait_for(session, &mut differences, "refused", "Nobody can say what an invented shell is worth.") {
        session.press("button", "OK")?;
    }
    Ok(ComparisonOutcome::of(differences, || "for files, a new file, a password, the app's own, and before something is lost; and a refusal says why (asks-….png, refused.png)".to_owned()))
}

/// Each question of the job is answered so that it goes on. It has a second and a half between two things that it says.
fn its_job(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    choose(checks, session, "lend-out")?;
    if !wait_for(session, &mut differences, "asks-for-a-folder", "Lend Out") {
        return Ok(ComparisonOutcome::Differs(differences));
    }
    session.press_in("Lend Out — Shell Cabinet", "button", "Lend")?;
    wait_for(session, &mut differences, "job-waits", "Waiting for");
    // What presses the button that goes on: by its words, or by keys.
    type Answer<'a> = &'a dyn Fn() -> Result<(), String>;
    let questions: [(&str, &str, Answer); 5] = [
        ("job-asks-about-room", "has 17.2 MiB free", &|| session.press("button", "Lend Anyway")),
        ("job-asks-about-a-name", "File Already Exists", &|| session.press("button", "Skip")),
        ("job-asks-for-a-password", "is password protected", &|| session.press_keys(&["type:wrong", "Return"])),
        ("job-asks-once-more", "Incorrect password", &|| session.press_keys(&["type:right", "Return"])),
        ("job-asks-what-failed", "The photograph is blurred.", &|| session.press("button", "Retry")),
    ];
    for (capture, text, answer) in questions {
        if !wait_for(session, &mut differences, capture, text) {
            return Ok(ComparisonOutcome::Differs(differences));
        }
        if capture == "job-asks-about-a-name" {
            let shown = windows(session, capture)?;
            // Where the file comes from. A cabinet is no archive, and KDE is to say so to nobody (0052 section 5).
            if !says(&shown, "north shore.csv/periwinkle 2.jpg") {
                differences.push(format!("nothing says that the file comes from “north shore.csv/periwinkle 2.jpg” ({capture}.png)"));
            }
            if says(&shown, "archive") {
                differences.push(format!("the dialog speaks of an archive ({capture}.png)"));
            }
        }
        answer()?;
        std::thread::sleep(Duration::from_millis(500));
    }
    wait_for(session, &mut differences, "job-runs", "Lending");
    if !wait_until(|| windows(session, "job-done").is_ok_and(|shown| !says(&shown, "Lending"))) {
        differences.push("the job does not end (job-done.png)".to_owned());
    }
    Ok(ComparisonOutcome::of(differences, || "it waits, asks five times, runs and is gone (job-….png)".to_owned()))
}

fn its_ends(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    let as_chosen = "3 items that were there already were kept, as you chose.";
    choose(checks, session, "lend-again")?;
    if wait_for(session, &mut differences, "ends-as-chosen", as_chosen) {
        close_the_message(session)?;
        if message(&windows(session, "ends-put-away")?, as_chosen).is_some() {
            differences.push(format!("“{as_chosen}” is still there though it was closed (ends-put-away.png)"));
        }
    }

    choose(checks, session, "lend-carelessly")?;
    if wait_for(session, &mut differences, "ends-with-losses", "3 items were left out. One unfinished file could not be removed. One item has another name here.") {
        session.press("button", "Details")?;
        if wait_for(session, &mut differences, "ends-with-a-report", "Not everything in “north shore.csv” is as you asked.") {
            let shown = windows(session, "ends-with-a-report")?;
            let lines: Vec<String> = shown.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "list item").map(|item| item.name.clone()).collect();
            for (thing, became) in [("Whelks/<b>dog</b> whelk.jpg", "A hermit crab lives in it."), ("Winkles/aux.jpg", "It is now “Winkles/_aux.jpg”.")] {
                if !lines.iter().any(|line| line.starts_with(thing) && line.contains(became)) {
                    differences.push(format!("the report should say of “{thing}”: “{became}”; it has {} (ends-with-a-report.png)", quoted_list(&lines)));
                }
            }
            session.press_keys(&["Escape", "wait:500"])?;
        }
        close_the_message(session)?;
    }

    // One that says that it has failed, and one of which only the host can say anything (0052).
    for (action, capture, what, remedy) in [
        ("lend-to-nobody", "ends-as-failed", "Nobody wants to borrow a shell.", "Ask somebody who collects them."),
        ("lend-at-high-tide", "ends-as-its-worker-died", "The borrower was carried off by the tide, with the photographs.", "Lend again when the water is low."),
    ] {
        choose(checks, session, action)?;
        if wait_for(session, &mut differences, capture, what) {
            let shown = windows(session, capture)?;
            if !says(&shown, remedy) {
                differences.push(format!("nothing says “{remedy}” beside “{what}” ({capture}.png)"));
            }
            session.press("button", "OK")?;
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    Ok(ComparisonOutcome::of(differences, || "as chosen, with losses and their report, as failed, and as its worker died (ends-….png)".to_owned()))
}
