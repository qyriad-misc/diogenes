//! Runs of the GNOME app in which somebody without a pointer sorts the list and chooses its columns, closes the app, and finds in the next
//! run what is kept of that, and nothing else; and puts it back (0056).

use std::path::Path;

use diogenes_plan::PlanLabel;
use diogenes_plan::gnome::{GnomeCatalogAction, GnomeColumnChooserPlan, GnomeColumnViewPlan, GnomeCommand, GnomeMenuEntry};
use diogenes_ui_model::{ColumnId, SortDirection};

use super::accessibility::AccessibleNode;
use super::gnome::GnomeChecks;
use super::gnome_jobs::words;
use super::gnome_list::{expect, planned_list, rows, titles};
use super::job_runs::make_with_helper;
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, compare_printed, quit};
use crate::stage::StagedProduct;

/// The larger, the later: so by size they stand otherwise than by name.
const FILES: &[&str] = &["zebra.txt", "apple.txt", "mango.txt"];
const BY_NAME: &[&str] = &["apple.txt", "mango.txt", "zebra.txt"];

/// All three runs are in one session, whose settings stay.
const SESSION: &str = "columns-by-keys";

pub(super) fn compare_columns(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = std::env::temp_dir().join(format!("diogenes-verify-columns-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    if let Err(problem) = made {
        return report.compared(SESSION, "everything", Err(problem));
    }
    let last = "columns-as-planned-again";
    let runs: [(&'static str, &[(&'static str, Step)]); 3] = [
        (SESSION, &[("sorting by keys", sorted_by_keys), ("columns by keys", chosen_by_keys), ("the order turned round", turned_round)]),
        ("columns-found-again", &[("what is kept", found_again), ("putting it back by keys", put_back)]),
        (last, &[("nothing is kept of it", as_planned)]),
    ];
    for (scenario, steps) in runs {
        println!("run: {} {}, {scenario}", staged.program().display(), archive.display());
        let request = SessionRequest { staged, desktop: checks.desktop(), scenario: SESSION, arguments: vec![archive.clone()], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
        match AppSession::start(&request) {
            Ok(mut session) => {
                for (what, step) in steps {
                    report.compared(scenario, *what, ColumnRun::of(checks).and_then(|run| step(&run, &session)));
                }
                report.compared(scenario, "quitting", quit(&mut session, checks));
                report.compared(scenario, "what the app printed", compare_printed(&session, checks.session_noise()));
                if scenario == last { session.stop() } else { session.stop_and_keep() }
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

type Step = fn(&ColumnRun<'_>, &AppSession) -> Result<ComparisonOutcome, String>;

/// What the plan has for it.
#[derive(Debug)]
struct ColumnRun<'a> {
    checks: &'a GnomeChecks,
    list: &'a GnomeColumnViewPlan,
    chooser: &'a GnomeColumnChooserPlan,
}

impl<'a> ColumnRun<'a> {
    fn of(checks: &'a GnomeChecks) -> Result<Self, String> {
        let list = planned_list(checks)?;
        Ok(Self { checks, list, chooser: list.chooser.as_ref().ok_or("the plan has no dialog for the columns of the list")? })
    }

    fn command(&self, action: GnomeCatalogAction) -> Result<&'a PlanLabel, String> {
        let command = self.checks.plan().catalog_actions.iter().find(|command| command.action == action);
        command.map(|command| &command.label).ok_or_else(|| format!("the plan has no command {action:?}"))
    }

    /// F10, the letter of "Sort", and that of the item: what a person reads under the words.
    fn sort(&self, session: &AppSession, action: GnomeCatalogAction) -> Result<(), String> {
        let menu = self.checks.window().primary_menu.as_ref().ok_or("the plan has no primary menu")?;
        let entries = menu.sections.iter().flat_map(|section| section.items.iter());
        let submenu = entries.filter_map(|entry| if let GnomeMenuEntry::Submenu(submenu) = entry { Some(submenu) } else { None }).find(|submenu| {
            submenu.sections.iter().flat_map(|section| section.items.iter()).any(|item| item.command == GnomeCommand::Catalog(action))
        });
        let submenu = submenu.ok_or_else(|| format!("no submenu of the plan has {action:?}"))?;
        session.press_keys(&["F10", "wait:500", &letter(&submenu.label)?, "wait:500", &letter(self.command(action)?)?, "wait:500"])
    }

    fn in_the_dialog(&self, session: &AppSession, then: &[&str]) -> Result<(), String> {
        let choose = self.command(GnomeCatalogAction::ChooseColumns(self.list.collection))?;
        session.press_keys(&[&["F10", "wait:500", &letter(choose)?, "wait:900"], then].concat())
    }

    fn title(&self, column: ColumnId) -> String {
        self.list.columns.iter().find(|planned| planned.column == column).map(|planned| words(&planned.title)).unwrap_or_default()
    }

    /// The titles of those that are there at first.
    fn at_first(&self) -> Vec<String> {
        self.list.columns.iter().filter(|column| column.initially_visible).map(|column| words(&column.title)).collect()
    }

    /// All but the one that nobody can put away.
    fn on_offer(&self) -> Vec<ColumnId> {
        self.list.columns.iter().filter(|column| !column.shows_icon).map(|column| column.column).collect()
    }

    fn expect(&self, session: &AppSession, capture: &str, columns: &[String], list: &[&str]) -> Result<Vec<String>, String> {
        let mut differences = Vec::new();
        let columns: Vec<&str> = columns.iter().map(String::as_str).collect();
        expect(&mut differences, session, capture, "the columns", &columns, titles)?;
        expect(&mut differences, session, capture, "the list", list, rows)?;
        Ok(differences)
    }

    /// The rows of the dialog: the name and whether it is there, of each column in its order. What moves the first up and the last down cannot
    /// be used, and everything else can.
    fn dialog_rows(&self, shown: &[AccessibleNode]) -> Vec<String> {
        let dialog = shown.iter().find_map(|window| window.find(|node| node.role == "dialog" && node.name == words(&self.chooser.title) && node.is_showing()));
        let mut rows: Vec<&AccessibleNode> = dialog.into_iter().flat_map(AccessibleNode::walk).filter(|node| node.role == "list item").collect();
        rows.sort_by_key(|row| row.extents.map(|extents| extents.y));
        let is = |row: &AccessibleNode, role: &str, name: &str, state: &str| row.find(|node| node.role == role && node.name == name).is_some_and(|node| node.has_state(state));
        let last = rows.len().saturating_sub(1);
        rows.iter()
            .enumerate()
            .map(|(at, row)| {
                let moves = [(&self.chooser.move_up, at == 0), (&self.chooser.move_down, at == last)];
                let has_moves = moves.into_iter().all(|(label, is_at_the_end)| {
                    let name = words(label);
                    row.find(|node| node.role == "button" && node.name == name).is_some() && is(row, "button", &name, "insensitive") == is_at_the_end
                });
                format!("{}{}{}", if is(row, "switch", &row.name, "checked") { "" } else { "-" }, row.name, if has_moves { "" } else { " (with other buttons than planned)" })
            })
            .collect()
    }
}

/// The access key.
fn letter(label: &PlanLabel) -> Result<String, String> {
    label.access_key.map(String::from).ok_or_else(|| format!("“{}” has no access key", words(label)))
}

fn sorted_by_keys(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (list, columns) = (run.list.collection, run.at_first());
    let by = *run.on_offer().first().ok_or("the list has one column")?;
    let mut differences = run.expect(session, "at-first", &columns, BY_NAME)?;
    run.sort(session, GnomeCatalogAction::SortBy(list, by))?;
    differences.extend(run.expect(session, "by-size", &columns, FILES)?);
    // By the one it is sorted by already: a click there would turn it round.
    run.sort(session, GnomeCatalogAction::SortBy(list, by))?;
    differences.extend(run.expect(session, "by-size-again", &columns, FILES)?);
    run.sort(session, GnomeCatalogAction::SortDirection(list, SortDirection::Descending))?;
    let turned: Vec<&str> = FILES.iter().rev().copied().collect();
    differences.extend(run.expect(session, "by-size-descending", &columns, &turned)?);
    // The direction stays.
    let identifying = run.list.columns.iter().find(|column| column.shows_icon).ok_or("the plan has no column with the icon")?.column;
    run.sort(session, GnomeCatalogAction::SortBy(list, identifying))?;
    let turned: Vec<&str> = BY_NAME.iter().rev().copied().collect();
    differences.extend(run.expect(session, "by-name-descending", &columns, &turned)?);
    run.sort(session, GnomeCatalogAction::SortBy(list, by))?;
    run.sort(session, GnomeCatalogAction::SortDirection(list, SortDirection::Ascending))?;
    differences.extend(run.expect(session, "by-size-ascending", &columns, FILES)?);
    Ok(ComparisonOutcome::of(differences, || format!("F10 and two letters sort by “{}” and turn the order round, and by the same column again nothing happens", run.title(by))))
}

/// The first column goes one place down and away, and the first of those that are not there at first is asked for.
fn left(run: &ColumnRun<'_>) -> Result<(Vec<String>, Vec<String>), String> {
    let [first, second, third, rest @ ..] = &run.on_offer()[..] else { return Err("the plan has fewer columns than this needs".to_owned()) };
    let title = |column: &ColumnId| run.title(*column);
    let in_the_dialog = [title(second), format!("-{}", title(first)), title(third)].into_iter().chain(rest.iter().map(|column| format!("-{}", title(column)))).collect();
    let identifying = run.at_first().into_iter().next().unwrap_or_default();
    Ok((vec![identifying, title(second), title(third)], in_the_dialog))
}

fn chosen_by_keys(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (columns, in_the_dialog) = left(run)?;
    let mut differences = Vec::new();
    run.in_the_dialog(session, &[])?;
    let at_first: Vec<String> = run.list.columns.iter().filter(|column| !column.shows_icon).map(|column| format!("{}{}", if column.initially_visible { "" } else { "-" }, words(&column.title))).collect();
    expect(&mut differences, session, "visible-columns", "the dialog", &at_first.iter().map(String::as_str).collect::<Vec<_>>(), |shown| run.dialog_rows(shown))?;
    // The keyboard is on the first row. "Move Down"; and whoever has moved a row is on it still, so its switch comes next, and those of the
    // row below it.
    session.press_keys(&["Tab", "wait:200", "Return", "wait:400", "Tab", "wait:200", "Space", "wait:400"])?;
    session.press_keys(&["Tab", "wait:200", "Tab", "wait:200", "Tab", "wait:200", "Tab", "wait:200", "Space", "wait:400"])?;
    expect(&mut differences, session, "columns-chosen", "the dialog", &in_the_dialog.iter().map(String::as_str).collect::<Vec<_>>(), |shown| run.dialog_rows(shown))?;
    session.press_keys(&["Escape", "wait:600"])?;
    // It was sorted by the one that has gone.
    differences.extend(run.expect(session, "columns-left", &columns, BY_NAME)?);
    Ok(ComparisonOutcome::of(differences, || format!("in the dialog a column is moved, put away and asked for with Tab, Return and Space, and the list has {}, by name", quoted_list(&columns))))
}

fn turned_round(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    run.sort(session, GnomeCatalogAction::SortDirection(run.list.collection, SortDirection::Descending))?;
    let turned: Vec<&str> = BY_NAME.iter().rev().copied().collect();
    let differences = run.expect(session, "left-descending", &left(run)?.0, &turned)?;
    Ok(ComparisonOutcome::of(differences, || "it is left with the last name first".to_owned()))
}

fn found_again(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (columns, in_the_dialog) = left(run)?;
    let mut differences = run.expect(session, "found-again", &columns, BY_NAME)?;
    run.in_the_dialog(session, &[])?;
    expect(&mut differences, session, "found-in-the-dialog", "the dialog", &in_the_dialog.iter().map(String::as_str).collect::<Vec<_>>(), |shown| run.dialog_rows(shown))?;
    session.press_keys(&["Escape", "wait:600"])?;
    Ok(ComparisonOutcome::of(differences, || format!("the next window has {} in that order, and is sorted as an archive is at first", quoted_list(&columns))))
}

fn put_back(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    // The button is the last before the keyboard comes round to the first row.
    run.in_the_dialog(session, &["Shift+Tab", "wait:200", "Return", "wait:500", "Escape", "wait:600"])?;
    let differences = run.expect(session, "put-back", &run.at_first(), BY_NAME)?;
    let button = run.list.column_memory.as_ref().map(|memory| words(&memory.reset)).unwrap_or_default();
    Ok(ComparisonOutcome::of(differences, || format!("“{button}” gives the list the plan's columns")))
}

fn as_planned(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = run.expect(session, "as-planned", &run.at_first(), BY_NAME)?;
    let key = run.list.column_memory.as_ref().map(|memory| memory.remembered_as.to_string()).ok_or("the plan remembers no columns")?;
    // Its settings are in a file there, as inside a Flatpak.
    let file = session.settings().join("glib-2.0/settings/keyfile");
    if let Ok(stored) = std::fs::read_to_string(&file)
        && stored.contains(&key)
    {
        differences.push(format!("{} still has `{key}`, so a later version's columns would never reach somebody who has put them back", file.display()));
    }
    Ok(ComparisonOutcome::of(differences, || format!("the next window is as the plan has it, and `{key}` has gone")))
}
