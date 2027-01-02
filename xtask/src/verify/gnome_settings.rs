//! Runs of the GNOME app in which settings are changed: in the dialog by keys alone, and by somebody else while it is open; found again after a
//! restart, in the same session; not saved, because the disk does not take them; and with no schema to store them by, or that of another version
//! (0045; 0010 D6).

use std::path::{Path, PathBuf};
use std::process::Command;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::{CHOICE_DIGIT_BY_DIGIT, GROUP_FOLDERS_FIRST, ORDER_OF_NAMES};
use diogenes_plan::gnome::{GnomeActionEffect, GnomeSettingControl, GnomeSettingsPlan};
use diogenes_plan::{PlanArgument, render_message};
use diogenes_ui_model::{ChoiceId, ParamConstant, SettingId};

use super::gnome::GnomeChecks;
use super::gnome_jobs::{is_shown, words};
use super::gnome_list::rows;
use super::job_runs::{make_with_helper, wait_until, windows};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, ProgramInstead, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, quit};
use crate::stage::StagedProduct;

/// "Work" has names with numbers in them, and a folder of its own. "readme (2).txt" is behind "readme.txt" in Files, and before it in the order that
/// the app has elsewhere (0019 D18).
const FILES: &[&str] = &["nothing/", "readme (2).txt", "readme.txt", "Work/draft 2.txt", "Work/draft 10.txt"];
/// As it is until somebody sets it (0019 D17).
const FOLDERS_FIRST: &[&str] = &["nothing", "Work", "readme.txt", "readme (2).txt"];
const AMONG_THE_FILES: &[&str] = &["nothing", "readme.txt", "readme (2).txt", "Work"];

/// Every run is one session, which is what remembers. Its name is also what `--only` goes by.
const SESSION: &str = "settings";

/// What the file of GLib's that keeps settings is called in the session (`tools/headless-run`).
const KEYFILE: &str = "glib-2.0/settings/keyfile";

#[derive(Debug)]
struct SettingsRuns<'a> {
    checks: &'a GnomeChecks,
    staged: &'a StagedProduct,
    captures: &'a Path,
    settle_seconds: u32,
    archive: PathBuf,
    plan: &'a GnomeSettingsPlan,
}

pub(super) fn compare_settings(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = std::env::temp_dir().join(format!("diogenes-verify-settings-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    let runs = match (made, &checks.plan().settings) {
        (Ok(()), Some(plan)) => SettingsRuns { checks, staged, captures, settle_seconds, archive, plan },
        (Err(problem), _) => return report.compared(SESSION, "everything", Err(problem)),
        (_, None) => return report.compared(SESSION, "everything", Err("the plan has no dialog for settings".to_owned())),
    };

    let scenario = "settings-changed";
    runs.start(scenario, None, &[], report, |session, report| {
        report.compared(scenario, "the dialog", runs.as_planned(session));
        report.compared(scenario, "changing them by keys", runs.by_keys(session));
        report.compared(scenario, "somebody else changes one", runs.by_somebody_else(session));
        report.compared(scenario, "leaving the dialog", runs.leaves(session));
        // With the dialog open.
        report.compared(scenario, "quitting", session.press_keys(&["Ctrl+,", "wait:800"]).and_then(|()| quit(session, checks)));
    });
    let scenario = "settings-found-again";
    runs.start(scenario, None, OF_A_DISK_THAT_TAKES_NOTHING, report, |session, report| {
        report.compared(scenario, "what was set before the restart", runs.found_again(session));
        report.compared(scenario, "one that cannot be saved", runs.not_saved(session));
        report.compared(scenario, "quitting", quit(session, checks));
    });
    for (scenario, environment, says) in [
        ("settings-without-schema", runs.without_a_schema(&scratch.join("share")), "is not installed"),
        ("settings-of-another-version", another_version(staged, &scratch.join("schemas")), "belongs to another version of this app"),
    ] {
        match environment {
            Ok(environment) => runs.start(scenario, Some(environment), OF_A_MISSING_SCHEMA, report, |session, report| {
                report.compared(scenario, "nothing can be set", runs.nothing_is_remembered(session, says));
                report.compared(scenario, "quitting", quit(session, checks));
            }),
            Err(problem) => report.compared(scenario, "everything", Err(problem)),
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

const OF_A_DISK_THAT_TAKES_NOTHING: &[SessionNoise] = &[
    SessionNoise { holds: "GLib-GIO-WARNING **", because: "GLib says so of each write that fails" },
    SessionNoise { holds: "until you close this app. It could not be saved: ", because: "the store writes down what it tells somebody" },
    SessionNoise { holds: "and was not saved: ", because: "it is so when the app ends, and the realiser says it" },
];

const OF_A_MISSING_SCHEMA: &[SessionNoise] = &[
    SessionNoise { holds: "no settings are remembered, because the file `me.qyriad.Diogenes.gschema.xml`", because: "it is what is looked for" },
    SessionNoise { holds: "no settings are remembered, because a part of this app is missing", because: "the store writes down what it tells a person" },
];

impl SettingsRuns<'_> {
    fn start(&self, scenario: &'static str, environment: Option<(&'static str, &'static str)>, noise: &'static [SessionNoise], report: &mut VerifyReport, compare: impl FnOnce(&mut AppSession, &mut VerifyReport)) {
        println!("run: {} {}, {scenario}", self.staged.program().display(), self.archive.display());
        let request = SessionRequest {
            staged: self.staged,
            desktop: self.checks.desktop(),
            scenario: SESSION,
            arguments: vec![self.archive.clone()],
            captures: self.captures.join(scenario),
            settle_seconds: self.settle_seconds,
            worker: None,
            instead: environment.map(|environment| ProgramInstead { program: self.staged.program(), environment: Some(environment) }),
        };
        match AppSession::start(&request) {
            Ok(mut session) => {
                compare(&mut session, report);
                let noise: Vec<SessionNoise> = [self.checks.session_noise(), noise].concat();
                report.compared(scenario, "what the app printed", compare_printed(&session, &noise));
                match scenario == "settings-of-another-version" {
                    true => session.stop(),
                    // The next one is a restart.
                    false => session.stop_and_keep(),
                }
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }

    /// Every row, against what the plan says and what `is` says each setting is.
    fn differences(&self, session: &AppSession, capture: &str, is: impl Fn(SettingId) -> SettingShown, can_be_changed: bool) -> Result<Vec<String>, String> {
        let shown = windows(session, capture)?;
        let Some(dialog) = shown.iter().find_map(|window| window.find(|node| node.role == "dialog" && node.is_showing())) else {
            return Ok(vec![format!("there is no dialog ({capture}.png)")]);
        };
        let mut differences = Vec::new();
        for planned in self.plan.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()) {
            let title = words(&planned.title);
            let role = match planned.control {
                GnomeSettingControl::SwitchRow => "switch",
                GnomeSettingControl::ComboRow { .. } => "combo box",
                _ => return Err(format!("verify does not know what the row for `{}` looks like in the tree", planned.setting.0)),
            };
            let Some(row) = dialog.find(|node| node.role == role && node.name == title && node.is_showing()) else {
                differences.push(format!("there is no {role} “{title}” ({capture}.png)"));
                continue;
            };
            let found = match &planned.control {
                GnomeSettingControl::ComboRow { choices } => {
                    let labels: Vec<&str> = row.walk().filter(|node| node.role == "label" && node.is_showing()).map(|node| node.name.as_str()).collect();
                    choices.iter().find(|choice| labels.contains(&words(&choice.label).as_str())).map(|choice| SettingShown::Choice(choice.choice))
                }
                _ => Some(SettingShown::Flag(row.has_state("checked"))),
            };
            let wanted = is(planned.setting);
            if found != Some(wanted) {
                differences.push(format!("“{title}” should show {wanted:?}, and shows {found:?} ({capture}.png)"));
            }
            if row.has_state("insensitive") == can_be_changed {
                differences.push(format!("“{title}” can{} be changed ({capture}.png)", if can_be_changed { "not" } else { "" }));
            }
            // Of the group that it is alone in, for a row that has another subtitle.
            let group = self.plan.pages.iter().flat_map(|page| page.groups.iter()).find(|group| group.rows.contains(planned));
            if let Some(over) = group.and_then(|group| group.title.as_ref()).map(words)
                && dialog.find(|node| node.role == "label" && node.name == over && node.is_showing() && !row.walk().any(|inside| std::ptr::eq(inside, node))).is_none()
            {
                differences.push(format!("no title over “{title}” says “{over}” ({capture}.png)"));
            }
            let above = group.and_then(|group| group.description.as_ref());
            if let Some(above) = above.map(|above| render_message(above, ARCHIVER.messages))
                && dialog.find(|node| node.name == above && node.is_showing()).is_none()
            {
                differences.push(format!("nothing over “{title}” says “{above}” ({capture}.png)"));
            }
            if let Some(subtitle) = planned.subtitle.as_ref().map(|subtitle| render_message(subtitle, ARCHIVER.messages))
                && row.find(|node| node.name == subtitle).is_none()
            {
                differences.push(format!("“{title}” does not say “{subtitle}” ({capture}.png)"));
            }
        }
        Ok(differences)
    }

    /// The same, looked at until it is so: what is asked for holds at once, and is seen a frame later.
    fn expect_rows(&self, session: &AppSession, capture: &str, is: impl Fn(SettingId) -> SettingShown, can_be_changed: bool) -> Result<Vec<String>, String> {
        let mut differences = Vec::new();
        for _ in 0..5 {
            differences = self.differences(session, capture, &is, can_be_changed)?;
            if differences.is_empty() {
                break;
            }
        }
        Ok(differences)
    }

    fn by_default(&self, setting: SettingId) -> SettingShown {
        self.checks.plan().setting_defaults.iter().find(|default| default.setting == setting).map_or(SettingShown::Flag(false), |default| SettingShown::of(default.value))
    }

    /// Both that these runs change.
    fn as_changed(&self, setting: SettingId) -> SettingShown {
        match setting {
            _ if setting == GROUP_FOLDERS_FIRST.id() => SettingShown::Flag(false),
            _ if setting == ORDER_OF_NAMES.id() => SettingShown::Choice(CHOICE_DIGIT_BY_DIGIT),
            other => self.by_default(other),
        }
    }

    fn open_dialog(&self, session: &AppSession) -> Result<(), String> {
        let action = self.checks.plan().actions.iter().find(|action| action.effect == GnomeActionEffect::PresentPreferencesDialog).ok_or("the plan has no action for the settings")?;
        if !action.accelerators.iter().any(|key| key.0 == "<Control>comma") {
            return Err(format!("the settings are asked for by {:?}, and verify presses Ctrl+comma", action.accelerators));
        }
        session.press_keys(&["Ctrl+,", "wait:800"])
    }

    fn as_planned(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        self.open_dialog(session)?;
        let differences = self.expect_rows(session, "dialog", |setting| self.by_default(setting), true)?;
        Ok(ComparisonOutcome::of(differences, || "Ctrl+comma shows every row that the plan has, with what the plan says it is at first".to_owned()))
    }

    fn by_keys(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        // The first row has the keyboard as the dialog opens.
        session.press_keys(&["space", "wait:400"])?;
        let mut differences = Vec::new();
        expect_list(&mut differences, session, "among-the-files", AMONG_THE_FILES)?;
        session.press_keys(&["Down", "wait:200", "space", "wait:400", "Down", "wait:200", "Return", "wait:400"])?;
        differences.extend(self.expect_rows(session, "changed", |setting| self.as_changed(setting), true)?);
        Ok(ComparisonOutcome::of(differences, || format!("with Space, Down and Return; the list behind it is {} at once", quoted_list(&owned(AMONG_THE_FILES)))))
    }

    fn by_somebody_else(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        let schemas = self.staged.root.join("share/glib-2.0/schemas");
        let set = |value: &str| session.ask(&["gsettings", "--schemadir", &schemas.to_string_lossy(), "set", ARCHIVER.identity.id, GROUP_FOLDERS_FIRST.id().0, value]);
        set("true")?;
        let theirs = |setting: SettingId| if setting == GROUP_FOLDERS_FIRST.id() { SettingShown::Flag(true) } else { self.as_changed(setting) };
        let mut differences = self.expect_rows(session, "set-from-outside", theirs, true)?;
        expect_list(&mut differences, session, "set-from-outside", FOLDERS_FIRST)?;
        set("false")?;
        differences.extend(self.expect_rows(session, "set-back-from-outside", |setting| self.as_changed(setting), true)?);
        Ok(ComparisonOutcome::of(differences, || "`gsettings set` turns the switch in the open dialog, and the list behind it".to_owned()))
    }

    fn leaves(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        // Onto "Work", which is the last now, and into it: the list has the keyboard again.
        session.press_keys(&["Escape", "wait:600", "End", "wait:200", "Return", "wait:500"])?;
        let mut differences = Vec::new();
        expect_list(&mut differences, session, "in-work", &["draft 10.txt", "draft 2.txt"])?;
        session.press_keys(&["Alt+Up", "wait:500"])?;
        Ok(ComparisonOutcome::of(differences, || "Escape closes it, and the list has the keyboard; in “Work” 10 stands before 2".to_owned()))
    }

    fn found_again(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        let mut differences = Vec::new();
        expect_list(&mut differences, session, "started-again", AMONG_THE_FILES)?;
        self.open_dialog(session)?;
        differences.extend(self.expect_rows(session, "started-again", |setting| self.as_changed(setting), true)?);
        Ok(ComparisonOutcome::of(differences, || "in the next process of the same session the dialog shows what was set, and the list is in that order".to_owned()))
    }

    /// A folder stands where the file should be: that stops whoever runs this as root too. GLib takes it for a file with nothing in it, so
    /// every setting is at its default at first.
    fn not_saved(&self, session: &AppSession) -> Result<ComparisonOutcome, String> {
        let keyfile = session.settings().join(KEYFILE);
        let aside = keyfile.with_extension("aside");
        let failed = |error: std::io::Error| format!("{}: {error}", keyfile.display());
        std::fs::rename(&keyfile, &aside).and_then(|()| std::fs::create_dir(&keyfile)).map_err(failed)?;
        let mut differences = self.expect_rows(session, "lost-from-outside", |setting| self.by_default(setting), true)?;

        session.press_keys(&["space", "wait:800"])?;
        let refusals = &self.checks.plan().refusals;
        let heading = words(&refusals.settings_not_saved);
        if !wait_until(|| windows(session, "not-saved").is_ok_and(|shown| is_shown(&shown, &heading))) {
            differences.push(format!("nothing says “{heading}” (not-saved.png)"));
        }
        let because = render_message(&refusals.setting_not_written, ARCHIVER.messages);
        let shown = windows(session, "not-saved")?;
        if !shown.iter().any(|window| window.find(|node| node.role == "label" && node.name.contains("until you close this app") && node.name.contains(&because)).is_some()) {
            differences.push(format!("it does not say that it holds until the app is closed, and why: {because} (not-saved.png)"));
        }
        session.press_keys(&["Escape", "wait:600"])?;
        let not_kept = |setting: SettingId| if setting == GROUP_FOLDERS_FIRST.id() { SettingShown::Flag(false) } else { self.by_default(setting) };
        differences.extend(self.expect_rows(session, "after-not-saved", not_kept, true)?);
        expect_list(&mut differences, session, "after-not-saved", AMONG_THE_FILES)?;

        std::fs::remove_dir(&keyfile).and_then(|()| std::fs::rename(&aside, &keyfile)).map_err(failed)?;
        Ok(ComparisonOutcome::of(differences, || format!("“{heading}” over the dialog, which Escape leaves open; the switch stays as it was set")))
    }

    /// The staged product as somebody has it who installed a part of it.
    fn without_a_schema(&self, share: &Path) -> Result<(&'static str, &'static str), String> {
        let failed = |error: std::io::Error| format!("{}: {error}", share.display());
        std::fs::create_dir_all(share).map_err(failed)?;
        for entry in std::fs::read_dir(self.staged.root.join("share")).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            if entry.file_name() != "glib-2.0" {
                // By a program, since this has to compile where there are no such links.
                let linked = Command::new("ln").arg("-s").arg(entry.path()).arg(share).status().map_err(failed)?;
                if !linked.success() {
                    return Err(format!("{} was not linked into {}: `ln` ended with {linked}", entry.path().display(), share.display()));
                }
            }
        }
        let rest = std::env::var("XDG_DATA_DIRS").map(|rest| format!(":{rest}")).unwrap_or_default();
        Ok(("XDG_DATA_DIRS", format!("{}{rest}", share.display()).leak()))
    }

    fn nothing_is_remembered(&self, session: &AppSession, says: &str) -> Result<ComparisonOutcome, String> {
        self.open_dialog(session)?;
        let mut differences = self.expect_rows(session, "nothing-can-be-set", |setting| self.by_default(setting), false)?;
        expect_list(&mut differences, session, "nothing-can-be-set", FOLDERS_FIRST)?;
        let because = render_message(&self.checks.plan().refusals.no_storage.app_is_incomplete, ARCHIVER.messages);
        let banner = render_message(&self.plan.no_storage, ARCHIVER.messages).replace(&PlanArgument::Because.to_string(), &because);
        if !is_shown(&windows(session, "nothing-can-be-set")?, &banner) {
            differences.push(format!("nothing says “{banner}” (nothing-can-be-set.png)"));
        }
        if !session.printed_by_the_app()?.iter().any(|line| line.contains(says)) {
            differences.push(format!("the log does not say that the schema {says}"));
        }
        // By keys alone there is a way out of a dialog in which nothing can be used.
        session.press_keys(&["Escape", "wait:600"])?;
        if is_shown(&windows(session, "left")?, &banner) {
            differences.push("Escape does not close the dialog (left.png)".to_owned());
        }
        Ok(ComparisonOutcome::of(differences, || format!("every row is what the plan says and cannot be changed, under “{banner}”; the log says that the schema {says}")))
    }
}

/// What a row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingShown {
    Flag(bool),
    Choice(ChoiceId),
}

impl SettingShown {
    fn of(value: ParamConstant) -> Self {
        match value {
            ParamConstant::Choice(choice) => Self::Choice(choice),
            other => Self::Flag(other == ParamConstant::Flag(true)),
        }
    }
}

/// A folder with the same schema in it, which says that it is another. GLib looks there first.
fn another_version(staged: &StagedProduct, folder: &Path) -> Result<(&'static str, &'static str), String> {
    let file = format!("{}.gschema.xml", ARCHIVER.identity.id);
    let installed = staged.root.join("share/glib-2.0/schemas").join(&file);
    let text = std::fs::read_to_string(&installed).map_err(|error| format!("{}: {error}", installed.display()))?;
    let (before, after) = text.split_once("plan-digest").and_then(|(before, after)| Some((before, after.split_once("</default>")?.1))).ok_or("the schema has no digest")?;
    let older = format!("{before}plan-digest\" type=\"s\"><default>'0123456789abcdef'</default>{after}");
    std::fs::create_dir_all(folder).and_then(|()| std::fs::write(folder.join(&file), older)).map_err(|error| format!("{}: {error}", folder.display()))?;
    let compiled = Command::new("glib-compile-schemas").arg("--strict").arg(folder).output().map_err(|error| format!("glib-compile-schemas did not start: {error}"))?;
    if !compiled.status.success() {
        return Err(format!("the schema of another version was not compiled: {}", String::from_utf8_lossy(&compiled.stderr)));
    }
    Ok(("GSETTINGS_SCHEMA_DIR", folder.display().to_string().leak()))
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn expect_list(differences: &mut Vec<String>, session: &AppSession, capture: &str, wanted: &[&str]) -> Result<(), String> {
    let mut last = Vec::new();
    for _ in 0..5 {
        last = rows(&windows(session, capture)?);
        if last == wanted {
            return Ok(());
        }
    }
    differences.push(format!("the list should be {}, and is {} ({capture}.png)", quoted_list(&owned(wanted)), quoted_list(&last)));
    Ok(())
}
