//! Runs of the GNOME app in which somebody looks at what is known of an archive, and of what is in it: the window of properties, and the pane beside the
//! list, which is there again after a restart (0025 items 4.4 and 5); a row that is in doubt (0050); and names in which something is hidden (0071).

use std::path::Path;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::{FACT_ARCHIVE_SIZE, FACT_CONTRADICTIONS, FACT_ENCRYPTION, FACT_FILES, FACT_FOLDERS, FACT_FORMAT, FACT_KIND, FACT_METHODS, FACT_MODIFIED, FACT_NAME, FACT_NAME_SPELLED, FACT_PACKED_SIZE, FACT_RATIO, FACT_SIZE};
use diogenes_plan::gnome::{GnomeActionGroup, GnomeCatalogAction, GnomeFactRowPlan, GnomePartRealisation, GnomeWindowTitle};
use diogenes_plan::{PlanArgument, render_message};
use diogenes_ui_model::FactId;

use super::accessibility::AccessibleNode;
use super::gnome::GnomeChecks;
use super::gnome_jobs::{is_shown, words};
use super::job_runs::{make_with_helper, wait_until, windows};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{BusObject, DesktopChecks, SessionNoise, call, compare_printed, quit, results_in};
use crate::stage::StagedProduct;

/// Each file is as long as its own name.
const FILES: &[&str] = &["nothing/", "readme.txt", "Work/draft 2.txt", "Work/draft 10.txt"];

const SESSION: &str = "facts";

/// A value that is known here. `None`: that there is one is all that is.
type Fact = (FactId, Option<&'static str>);

/// Of the archive, but for its date and its own size.
const OF_ALL: &[Fact] = &[(FACT_FILES, Some("3")), (FACT_FOLDERS, Some("2")), (FACT_SIZE, Some("45 bytes")), (FACT_PACKED_SIZE, Some("45 bytes")), (FACT_RATIO, Some("100%"))];

#[derive(Debug, Clone, Copy)]
struct Shown<'a> {
    checks: &'a GnomeChecks,
    session: &'a AppSession,
}

pub(super) fn compare_facts(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = std::env::temp_dir().join(format!("diogenes-verify-facts-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    if let Err(problem) = made {
        return report.compared(SESSION, "everything", Err(problem));
    }
    let mut start = |scenario: &'static str, compare: &dyn Fn(&mut AppSession, &mut VerifyReport)| {
        println!("run: {} {}, {scenario}", staged.program().display(), archive.display());
        let request = SessionRequest { staged, desktop: checks.desktop(), scenario: SESSION, arguments: vec![archive.clone()], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
        match AppSession::start(&request) {
            Ok(mut session) => {
                compare(&mut session, report);
                report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
                match scenario == "facts" {
                    true => session.stop_and_keep(),
                    false => session.stop(),
                }
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    };

    start("facts", &|session, report| {
        let shown = Shown { checks, session };
        report.compared("facts", "properties", shown.properties());
        report.compared("facts", "the pane, of the archive and of what is selected", shown.pane());
        report.compared("facts", "quitting", quit(session, checks));
    });
    start("facts-found-again", &|session, report| {
        let shown = Shown { checks, session };
        report.compared("facts-found-again", "the pane after a restart", shown.found_again());
        // Its window closes, and the dialog with it.
        report.compared("facts-found-again", "closing the archive under its properties", shown.closes_under_its_properties());
        let ended = session.wait_for_end(super::QUITTING_DEADLINE);
        report.compared("facts-found-again", "ending", Ok(match ended.as_deref() {
            Some("status 0") => ComparisonOutcome::Pass("with its last window the app ends, with status 0".to_owned()),
            other => ComparisonOutcome::Differs(vec![format!("its last window has closed, and the app ended with {other:?}")]),
        }));
    });
    compare_a_row_in_doubt(checks, staged, captures, settle_seconds, &scratch, report);
    compare_what_is_hidden(checks, staged, captures, settle_seconds, &scratch, report);
    let _ = std::fs::remove_dir_all(&scratch);
}

/// The list shows them as they are, and begins with the first: nothing is before a space in the order of names.
const HIDES_SOMETHING: &[&str] = &["   ", "report.pdf ", "zebra.txt"];

fn compare_what_is_hidden(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let scenario = "names-spelled-out";
    let archive = scratch.join("hidden.zip");
    if let Err(problem) = make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], HIDES_SOMETHING].concat()) {
        return report.compared(scenario, "everything", Err(problem));
    }
    println!("run: {} {}", staged.program().display(), archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
    match AppSession::start(&request) {
        Ok(mut session) => {
            let shown = Shown { checks, session: &session };
            report.compared(scenario, "what a screen reader is told of each row", shown.is_told_what_is_hidden());
            report.compared(scenario, "the pane", shown.pane_spells_it_out());
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
}

const THE_DOUBT: SessionNoise = SessionNoise { holds: "compared entries' own headers with the archive's index", because: "which entries differ is for the log, in full" };

/// Of its three files the last has another name in its own header.
fn compare_a_row_in_doubt(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, scratch: &Path, report: &mut VerifyReport) {
    let scenario = "row-in-doubt";
    let archive = scratch.join("doubtful.zip");
    if let Err(problem) = make_with_helper(&["archive-in-doubt", &archive.to_string_lossy(), "3"]) {
        return report.compared(scenario, "everything", Err(problem));
    }
    println!("run: {} {}", staged.program().display(), archive.display());
    let request = SessionRequest { staged, desktop: checks.desktop(), scenario, arguments: vec![archive], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
    match AppSession::start(&request) {
        Ok(mut session) => {
            report.compared(scenario, "the sign after its name", has_its_sign(checks, &session));
            report.compared(scenario, "quitting", quit(&mut session, checks));
            report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[THE_DOUBT]].concat()));
            session.stop();
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
}

/// As a screen reader has it: the name first, and then the sentence, of that row alone; and where it is.
fn has_its_sign(checks: &GnomeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
    const DOUBTFUL: &str = "file 0000002.txt";
    let says = render_message(&checks.plan().row_in_doubt.description, ARCHIVER.messages);
    let rows = |shown: &[AccessibleNode]| shown.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "table row" && node.name.starts_with("file ")).cloned().collect::<Vec<_>>();
    if !wait_until(|| windows(session, "doubt").is_ok_and(|shown| rows(&shown).iter().any(|row| row.description == says))) {
        return Ok(ComparisonOutcome::Differs(vec![format!("no row is described as “{says}” (doubt.png)")]));
    }
    let mut differences = Vec::new();
    for row in rows(&windows(session, "doubt")?) {
        let is_doubtful = row.name == DOUBTFUL;
        if (row.description == says) != is_doubtful {
            differences.push(format!("{} is described as “{}” (doubt.png)", row.name, row.description));
        }
        let parts: Vec<&AccessibleNode> = row.walk().filter(|node| node.is_showing() && ((node.role == "label" && node.name == row.name) || (node.name == says && node.children.is_empty()))).collect();
        match *parts {
            [name] if !is_doubtful && name.role == "label" => {}
            [name, sign] if is_doubtful && name.role == "label" => match (name.extents, sign.extents) {
                (Some(name), Some(sign)) if (sign.x - name.x - name.width, sign.width) == (6, 16) => {}
                (name, sign) => differences.push(format!("the sign should stand 6 pixels after the name and be 16 wide; the name is at {name:?} and the sign at {sign:?} (doubt.png)")),
            },
            _ => differences.push(format!("{} should have its name{}; it has {} (doubt.png)", row.name, if is_doubtful { " and then the sentence" } else { " alone" }, quoted_list(&parts.iter().map(|node| node.name.clone()).collect::<Vec<_>>()))),
        }
    }
    Ok(ComparisonOutcome::of(differences, || format!("{DOUBTFUL}, and after it, 16 pixels wide, the sign that says “{says}”; no other row has one (doubt.png)")))
}

impl Shown<'_> {
    fn rows(&self, is_the_pane: bool) -> Result<&[GnomeFactRowPlan], String> {
        let parts = self.checks.plan().windows.iter().flat_map(|window| window.parts.iter());
        let rows = parts.filter_map(|part| match &part.realised_as {
            GnomePartRealisation::UtilityPane { rows, .. } if is_the_pane => Some(&**rows),
            GnomePartRealisation::PropertyRows { rows } if !is_the_pane => Some(&**rows),
            _ => None,
        });
        rows.into_iter().next().ok_or_else(|| "the plan shows no facts".to_owned())
    }

    /// The rows of names and values below `node`, which are to be these and no others, in the order of the plan.
    fn differences(rows: &[GnomeFactRowPlan], within: Option<&AccessibleNode>, wanted: &[Fact]) -> Vec<String> {
        let titles: Vec<String> = rows.iter().map(|row| words(&row.title)).collect();
        let found: Vec<(String, String)> = within
            .into_iter()
            .flat_map(AccessibleNode::walk)
            .filter(|node| node.role == "list item" && node.is_showing() && titles.contains(&node.name))
            .map(|row| (row.name.clone(), row.walk().filter(|node| node.role == "label" && node.name != row.name).map(|node| node.name.clone()).collect::<Vec<_>>().join(" ")))
            .collect();
        let wanted: Vec<(String, Option<&str>)> = rows.iter().zip(&titles).filter_map(|(row, title)| Some((title.clone(), wanted.iter().find(|(fact, _)| *fact == row.fact)?.1))).collect();
        let agree = found.len() == wanted.len() && found.iter().zip(&wanted).all(|((name, value), (title, known))| name == title && known.map_or(!value.is_empty(), |known| value.replace('\u{a0}', " ") == known));
        if agree { Vec::new() } else { vec![format!("the facts should be {wanted:?}, and are {found:?}")] }
    }

    /// Which archive the plan has the dialog name.
    fn under_the_title(&self) -> Option<String> {
        self.checks.plan().windows.iter().find_map(|window| match &window.header_bar.title {
            GnomeWindowTitle::OverTheDocument { subtitle, .. } => Some(words(subtitle).replace(&PlanArgument::Document.to_string(), "papers.zip")),
            GnomeWindowTitle::DocumentElseApplication | GnomeWindowTitle::Fixed(_) => None,
        })
    }

    /// The dialog lies over the pane, whose rows are not to be taken for its own.
    fn expect(&self, capture: &str, is_the_pane: bool, wanted: &[Fact], heading: Option<&str>) -> Result<Vec<String>, String> {
        let rows = self.rows(is_the_pane)?;
        let mut differences = Vec::new();
        for _ in 0..5 {
            let shown = windows(self.session, capture)?;
            let dialog = shown.iter().find_map(|window| window.find(|node| node.role == "dialog" && node.is_showing()));
            let within = if is_the_pane { shown.first() } else { dialog };
            differences = Self::differences(rows, within, wanted);
            // Not anywhere on the screen: the window below is titled with it as well.
            if let Some(archive) = self.under_the_title().filter(|_| !is_the_pane)
                && within.is_none_or(|dialog| dialog.find(|node| node.role == "label" && node.name == archive && node.is_showing()).is_none())
            {
                differences.push(format!("the dialog should say that it is about “{archive}”"));
            }
            if let Some(heading) = heading.filter(|heading| !is_shown(&shown, heading)) {
                differences.push(format!("nothing says “{heading}”"));
            }
            if differences.is_empty() {
                break;
            }
        }
        Ok(differences.into_iter().map(|difference| format!("{difference} ({capture}.png)")).collect())
    }

    /// A row without a name to see has its blanks for a name, and one with a blank at its end is described.
    fn is_told_what_is_hidden(&self) -> Result<ComparisonOutcome, String> {
        let plan = &self.checks.plan().spelled_name;
        let blanks = words(&plan.several_spaces).replace(&PlanArgument::Count.to_string(), "3");
        let report_pdf = words(&plan.spoken).replace(&PlanArgument::Parts.to_string(), &format!("report.pdf, {}", words(&plan.one_space)));
        let wanted = [(blanks.as_str(), ""), ("report.pdf ", report_pdf.as_str()), ("zebra.txt", "")].map(|(name, description)| (name.to_owned(), description.to_owned()));
        let told = |shown: &[AccessibleNode]| {
            let rows = shown.iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "table row" && node.is_showing() && !node.name.is_empty());
            // The first has the headings.
            rows.skip(1).map(|row| (row.name.clone(), row.description.clone())).collect::<Vec<_>>()
        };
        wait_until(|| windows(self.session, "hidden").is_ok_and(|shown| told(&shown) == wanted));
        let told = told(&windows(self.session, "hidden")?);
        let differences = if told == wanted { Vec::new() } else { vec![format!("the rows should be told as {wanted:?}, and are told as {told:?} (hidden.txt)")] };
        Ok(ComparisonOutcome::of(differences, || format!("three blanks are called “{blanks}”, and “report.pdf ” is described as “{report_pdf}” (hidden.txt)")))
    }

    fn pane_spells_it_out(&self) -> Result<ComparisonOutcome, String> {
        self.session.press_keys(&["F9", "wait:600", "Home", "wait:400"])?;
        let of_a_file = |spelled: Option<&'static str>| {
            let rest = [(FACT_KIND, None), (FACT_SIZE, None), (FACT_PACKED_SIZE, None), (FACT_RATIO, None), (FACT_MODIFIED, None)];
            [(FACT_NAME, None)].into_iter().chain(spelled.map(|spelled| (FACT_NAME_SPELLED, Some(spelled)))).chain(rest).collect::<Vec<_>>()
        };
        let mut differences = self.expect("pane-of-blanks", true, &of_a_file(Some("␣␣␣")), None)?;
        self.session.press_keys(&["Down", "wait:400"])?;
        differences.extend(self.expect("pane-of-a-blank-at-the-end", true, &of_a_file(Some("report.pdf␣")), None)?);
        self.session.press_keys(&["Down", "wait:400"])?;
        differences.extend(self.expect("pane-of-nothing-hidden", true, &of_a_file(None), None)?);
        Ok(ComparisonOutcome::of(differences, || "“␣␣␣” and “report.pdf␣” have a row of their own there, and a name in which nothing is hidden has none (pane-of-*.png)".to_owned()))
    }

    fn properties(&self) -> Result<ComparisonOutcome, String> {
        self.session.press_keys(&["Alt+Return", "wait:800"])?;
        let wanted = [&[(FACT_FORMAT, Some("ZIP")), (FACT_ARCHIVE_SIZE, None), (FACT_MODIFIED, None), (FACT_METHODS, Some("Stored")), (FACT_ENCRYPTION, Some("None")), (FACT_CONTRADICTIONS, None)], OF_ALL].concat();
        let mut differences = self.expect("properties", false, &wanted, None)?;
        self.session.press_keys(&["Escape", "wait:600"])?;
        if windows(self.session, "properties-left")?.iter().any(|window| window.find(|node| node.role == "dialog" && node.is_showing()).is_some()) {
            differences.push("Escape does not close them (properties-left.png)".to_owned());
        }
        Ok(ComparisonOutcome::of(differences, || "Alt+Return shows what is known of the archive, its own size and date among it, and Escape closes them".to_owned()))
    }

    fn pane(&self) -> Result<ComparisonOutcome, String> {
        let mut differences = Vec::new();
        if self.is_ticked()? {
            differences.push("the command for the pane has its tick before there is one".to_owned());
        }
        self.session.press_keys(&["F9", "wait:600"])?;
        let of_the_archive = [&[(FACT_NAME, Some("papers.zip")), (FACT_FORMAT, Some("ZIP")), (FACT_ARCHIVE_SIZE, None), (FACT_MODIFIED, None)], OF_ALL].concat();
        differences.extend(self.expect("pane-of-the-archive", true, &of_the_archive, None)?);
        if !self.is_ticked()? {
            differences.push("the command for the pane has no tick while it is there".to_owned());
        }

        // "readme.txt", behind the folders.
        self.session.press_keys(&["End", "wait:400"])?;
        let of_a_file = [(FACT_NAME, Some("readme.txt")), (FACT_KIND, None), (FACT_SIZE, Some("10 bytes")), (FACT_PACKED_SIZE, Some("10 bytes")), (FACT_RATIO, Some("100%")), (FACT_MODIFIED, None)];
        differences.extend(self.expect("pane-of-a-file", true, &of_a_file, None)?);

        self.session.press_keys(&["Ctrl+a", "wait:400"])?;
        let parts = self.checks.window().parts.iter();
        let several = parts.filter_map(|part| if let GnomePartRealisation::UtilityPane { several_selected: Some(several_selected), .. } = &part.realised_as { Some(words(several_selected)) } else { None }).next().unwrap_or_default();
        let heading = several.replace(&PlanArgument::Count.to_string(), "3");
        differences.extend(self.expect("pane-of-all", true, OF_ALL, Some(&heading))?);

        // The keyboard has stayed in the list. Nothing is selected in the folder.
        self.session.press_keys(&["Home", "Down", "wait:200", "Return", "wait:600"])?;
        differences.extend(self.expect("pane-in-a-folder", true, &of_the_archive, None)?);
        self.session.press_keys(&["Alt+Up", "wait:400"])?;
        Ok(ComparisonOutcome::of(differences, || format!("F9 shows it, with its tick: the archive, then the file that is selected, then “{heading}” and what they come to; and Return still leads into a folder")))
    }

    fn found_again(&self) -> Result<ComparisonOutcome, String> {
        let of_the_archive = [&[(FACT_NAME, Some("papers.zip")), (FACT_FORMAT, Some("ZIP")), (FACT_ARCHIVE_SIZE, None), (FACT_MODIFIED, None)], OF_ALL].concat();
        let mut differences = self.expect("pane-again", true, &of_the_archive, None)?;
        self.session.press_keys(&["F9", "wait:600"])?;
        differences.extend(self.expect("pane-gone", true, &[], None)?);
        Ok(ComparisonOutcome::of(differences, || "a new process of the same session begins with it, and F9 takes it away".to_owned()))
    }

    fn closes_under_its_properties(&self) -> Result<ComparisonOutcome, String> {
        self.session.press_keys(&["Alt+Return", "wait:600"])?;
        let is_there = |capture: &str| windows(self.session, capture).is_ok_and(|shown| shown.iter().any(|window| window.find(|node| node.role == "dialog" && node.is_showing()).is_some()));
        if !wait_until(|| is_there("properties-again")) {
            return Ok(ComparisonOutcome::Differs(vec!["Alt+Return shows no properties (properties-again.png)".to_owned()]));
        }
        let close = self.catalog(GnomeCatalogAction::CloseWindow)?;
        // Twice, if the first is taken for the dialog.
        self.checks.activate_named(self.session, GnomeActionGroup::Win, close)?;
        std::thread::sleep(std::time::Duration::from_millis(800));
        if self.session.app_has_ended().is_none() {
            let _ = self.checks.activate_named(self.session, GnomeActionGroup::Win, close);
        }
        Ok(ComparisonOutcome::Pass("the window goes, and the properties with it".to_owned()))
    }

    fn catalog(&self, wanted: GnomeCatalogAction) -> Result<&str, String> {
        self.checks.plan().catalog_actions.iter().find(|action| action.action == wanted).map(|action| &*action.name).ok_or_else(|| format!("the plan has no command {wanted:?}"))
    }

    /// As every menu reads it.
    fn is_ticked(&self) -> Result<bool, String> {
        let name = self.catalog(GnomeCatalogAction::ToggleUtilityPane)?;
        let path = format!("{}/window/1", self.checks.plan().automation.object_path);
        let answer = call(self.session, BusObject { bus_name: ARCHIVER.identity.id, path: &path, interface: "org.gtk.Actions" }, "Describe", &["s", name])?;
        let (described,): ((bool, String, Vec<serde_json::Value>),) = results_in(&answer)?;
        match &described.2[..] {
            [state] => Ok(state.get("data").and_then(serde_json::Value::as_bool) == Some(true)),
            other => Err(format!("the action `{name}` has the state {}", quoted_list(&other.iter().map(ToString::to_string).collect::<Vec<_>>()))),
        }
    }
}
