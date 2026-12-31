//! Runs of the KDE app in which somebody sets something: in KDE's dialog, from another program, and where nothing can be written
//! (0045 sections 4 and 5; 0047 item 3).

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::{CHOICE_DIGIT_BY_DIGIT, CHOICE_NUMBERS_BY_VALUE, GROUP_FOLDERS_FIRST, ORDER_OF_NAMES};
use diogenes_plan::kde::{KdeActionEffect, KdeSettingControl, KdeSettingRowPlan};
use diogenes_plan::render_message;
use diogenes_ui_model::{ChoiceId, SettingId};

use super::accessibility::AccessibleNode;
use super::job_runs::{make_with_helper, wait_until, windows};
use super::kde::{KdeChecks, label};
use super::kde_list::{expect, rows};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, compare_printed, quit};
use crate::stage::StagedProduct;

const FILES: &[&str] = &["a 2.txt", "a 10.txt", "work/draft.txt"];
/// As it is until somebody sets it (0019 D17).
const FOLDERS_FIRST: &[&str] = &["work", "a 2.txt", "a 10.txt"];
const AMONG_THE_FILES: &[&str] = &["a 2.txt", "a 10.txt", "work"];
/// Among the files, too.
const DIGIT_BY_DIGIT: &[&str] = &["a 10.txt", "a 2.txt", "work"];

pub(super) fn compare_settings(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-settings-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    if let Err(problem) = made {
        return report.compared("settings", "everything", Err(problem));
    }

    let scenario = "settings-are-remembered";
    let start = |scenario: &'static str| {
        println!("run: {} {}, with its settings", staged.program().display(), archive.display());
        let arguments = vec![archive.clone()];
        AppSession::start(&SessionRequest { staged, desktop: checks.desktop(), scenario, arguments, captures: captures.join(scenario), settle_seconds, worker: None, instead: None })
    };
    match start(scenario) {
        Ok(mut session) => {
            report.compared(scenario, "what the dialog has", what_it_has(checks, &session));
            report.compared(scenario, "what is applied holds, and is in KDE's file", applied(checks, &session));
            report.compared(scenario, "what another program sets", from_outside(&session));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
            session.stop_and_keep();
            match start(scenario) {
                Ok(mut session) => {
                    let mut differences = Vec::new();
                    let shown = expect(&mut differences, &session, "started-again", "the list, started again,", DIGIT_BY_DIGIT, rows);
                    report.compared(scenario, "what was set, after a restart", shown.map(|()| ComparisonOutcome::of(differences, || "both settings are as they were left".to_owned())));
                    report.compared(scenario, "quitting the second time", quit(&mut session, checks));
                    session.stop();
                }
                Err(failure) => report.compared(scenario, "what was set, after a restart", Err(failure.to_string())),
            }
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }

    let scenario = "settings-not-saved";
    match start(scenario) {
        Ok(mut session) => {
            report.compared(scenario, "two that one Apply has changed and nobody could save", not_saved(checks, &session));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

fn rows_of_the_plan(checks: &KdeChecks) -> Result<Vec<&KdeSettingRowPlan>, String> {
    let settings = checks.plan().settings.as_ref().ok_or("the plan has no dialog for the settings")?;
    Ok(settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()).collect())
}

/// What a control says that sets this: a check box its setting, a radio button its choice.
fn words_of(checks: &KdeChecks, setting: SettingId, choice: Option<ChoiceId>) -> Result<(&'static str, String), String> {
    let row = rows_of_the_plan(checks)?.into_iter().find(|row| row.setting == setting).ok_or_else(|| format!("the plan has no row for `{}`", setting.0))?;
    match (&row.control, choice) {
        (KdeSettingControl::CheckBox, None) => Ok(("check box", label(&row.label))),
        (KdeSettingControl::RadioButtons { choices }, Some(choice)) => {
            let planned = choices.iter().find(|planned| planned.choice == choice).ok_or_else(|| format!("the plan does not offer `{}`", choice.0))?;
            Ok(("radio button", label(&planned.label)))
        }
        (control, _) => Err(format!("this knows no {control:?}")),
    }
}

fn open(checks: &KdeChecks, session: &AppSession) -> Result<(), String> {
    let plan = checks.plan();
    let action = plan.actions.iter().find(|action| action.effect == KdeActionEffect::ShowConfigDialog).ok_or("the plan has no action that shows the settings")?;
    checks.activate(session, &action.name)
}

fn dialog(shown: &[AccessibleNode]) -> Option<&AccessibleNode> {
    shown.iter().find(|window| window.role == "dialog" && window.is_showing())
}

fn what_it_has(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    open(checks, session)?;
    if !wait_until(|| windows(session, "dialog").is_ok_and(|shown| dialog(&shown).is_some())) {
        return Ok(ComparisonOutcome::Differs(vec!["no dialog came (dialog.png)".to_owned()]));
    }
    let shown = windows(session, "dialog")?;
    let dialog = dialog(&shown).ok_or("the dialog has gone")?;
    let mut differences = Vec::new();
    let is_there = |role: &str, name: &str| dialog.find(|node| node.role == role && node.name == name && node.is_showing()).is_some();
    for row in rows_of_the_plan(checks)? {
        let words = match &row.control {
            KdeSettingControl::CheckBox => vec![("check box", label(&row.label))],
            KdeSettingControl::RadioButtons { choices } => std::iter::once(("label", format!("{}:", label(&row.label)))).chain(choices.iter().map(|choice| ("radio button", label(&choice.label)))).collect(),
            control => return Err(format!("this knows no {control:?}")),
        };
        differences.extend(words.into_iter().filter(|(role, name)| !is_there(role, name)).map(|(role, name)| format!("it has no {role} “{name}” (dialog.png)")));
        if let Some(says) = row.explanation.as_ref().map(|says| render_message(says, ARCHIVER.messages)).filter(|says| !is_there("label", says)) {
            differences.push(format!("it does not say “{says}” (dialog.png)"));
        }
    }
    // KDE's own words for its own buttons.
    let buttons = ["Defaults", "OK", "Apply", "Cancel"];
    differences.extend(buttons.iter().filter(|name| !is_there("button", name)).map(|name| format!("it has no button “{name}” (dialog.png)")));
    if is_there("button", "Help") {
        differences.push("it has a button “Help”, and there is no handbook (dialog.png)".to_owned());
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{}”, with each setting's control and KDE's buttons but “Help” (dialog.png)", dialog.name)))
}

fn applied(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = Vec::new();
    expect(&mut differences, session, "before", "the list", FOLDERS_FIRST, rows)?;
    let (role, name) = words_of(checks, GROUP_FOLDERS_FIRST.id(), None)?;
    session.press(role, &name)?;
    expect(&mut differences, session, "unchecked", "the list before “Apply”", FOLDERS_FIRST, rows)?;
    session.press("button", "Apply")?;
    expect(&mut differences, session, "applied", "the list after “Apply”", AMONG_THE_FILES, rows)?;
    let file = settings_file(session);
    let line = format!("{}=false", GROUP_FOLDERS_FIRST.id().0);
    if !wait_until(|| std::fs::read_to_string(&file).is_ok_and(|holds| holds.lines().any(|held| held == line))) {
        differences.push(format!("{} should have the line `{line}`, and holds {:?}", file.display(), std::fs::read_to_string(&file)));
    }
    session.press_keys(&["Escape", "wait:500"])?;
    if dialog(&windows(session, "closed")?).is_some() {
        differences.push("Escape does not close it (closed.png)".to_owned());
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{name}” changes nothing until “Apply”, and then the list and the file; Escape closes the dialog")))
}

fn settings_file(session: &AppSession) -> PathBuf {
    session.settings().join(format!("{}rc", ARCHIVER.component))
}

/// As `kwriteconfig6 --notify`, which System Settings and a script have, too.
///
/// That program ends without waiting until the bus has what it said, and on a machine with other work one in seven is lost
/// (docs/research/kde-idiom-rules.md). So it says it again, with another value in between that it tells nobody of: what is the same as before is no change to it.
fn from_outside(session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (key, value) = (ORDER_OF_NAMES.id().0, CHOICE_DIGIT_BY_DIGIT.0);
    let file = format!("{}rc", ARCHIVER.component);
    let write = |arguments: &[&str]| session.ask(&[&["kwriteconfig6", "--file", &*file, "--group", "General", "--key", key], arguments].concat());
    let mut differences = Vec::new();
    for _ in 0..3 {
        write(&["--notify", value])?;
        differences.clear();
        expect(&mut differences, session, "set-from-outside", "the list", DIGIT_BY_DIGIT, rows)?;
        if differences.is_empty() {
            break;
        }
        write(&[CHOICE_NUMBERS_BY_VALUE.0])?;
    }
    Ok(ComparisonOutcome::of(differences, || format!("`kwriteconfig6 --notify` sets `{key}` to `{value}`, and the list is in that order")))
}

/// A folder where the file should be: as with a disk that is full or can only be read, KDE cannot put its file there.
fn not_saved(checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let file = settings_file(session);
    let _ = std::fs::remove_file(&file); // Nothing may have been written yet.
    std::fs::create_dir_all(file.join("in the way")).map_err(|error| format!("{}: {error}", file.display()))?;
    open(checks, session)?;
    std::thread::sleep(Duration::from_secs(1));
    for (role, name) in [words_of(checks, GROUP_FOLDERS_FIRST.id(), None)?, words_of(checks, ORDER_OF_NAMES.id(), Some(CHOICE_DIGIT_BY_DIGIT))?] {
        session.press(role, &name)?;
    }
    session.press("button", "Apply")?;
    let heading = render_message(&checks.plan().refusals.settings_not_saved, ARCHIVER.messages);
    let is_told = |shown: &[AccessibleNode]| shown.iter().any(|window| window.find(|node| node.role == "label" && node.name == heading && node.is_showing()).is_some());
    let mut differences = Vec::new();
    if !wait_until(|| windows(session, "not-saved").is_ok_and(|shown| is_told(&shown))) {
        differences.push(format!("nothing says “{heading}” (not-saved.png)"));
    }
    let shown = windows(session, "not-saved")?;
    let lines: Vec<String> = shown.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "list item").map(|node| node.name.clone()).collect();
    if lines.len() != 2 || !lines.iter().all(|line| line.contains("until you close this app")) {
        differences.push(format!("two settings should be in the list, each with what holds until the end; there are {} (not-saved.png)", quoted_list(&lines)));
    }
    expect(&mut differences, session, "holds-all-the-same", "the list", DIGIT_BY_DIGIT, rows)?;
    session.press_keys(&["Return", "wait:300", "Escape", "wait:300"])?;
    Ok(ComparisonOutcome::of(differences, || format!("one box, “{heading}”, with both; and both hold (not-saved.png)")))
}
