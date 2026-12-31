//! Runs of the KDE app in which somebody without a pointer sorts the list and chooses its columns, and somebody with one moves a column
//! and makes one narrower; who closes the app, and finds in the next run what is kept of that, and nothing else; and puts it back (0056).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;

use diogenes_plan::kde::{KdeActionEffect, KdeCatalogActionMaker, KdeTreeViewPlan};
use diogenes_ui_model::{ColumnId, SortDirection};

use super::accessibility::AccessibleNode;
use super::job_runs::{make_with_helper, windows, windows_with_all_rows};
use super::kde::{KdeChecks, label};
use super::kde_list::{expect, place_of_the_window, planned_list, rows};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, compare_printed, quit};
use crate::stage::{StagedProduct, repository_root};

/// The larger, the later: so by size they stand otherwise than by name.
const FILES: &[&str] = &["zebra.txt", "apple.txt", "mango.txt"];
const BY_NAME: &[&str] = &["apple.txt", "mango.txt", "zebra.txt"];

/// All three runs are in one session, whose settings stay.
const SESSION: &str = "columns-by-keys";
/// `KStandardAction::ShowMenubar`: a new user has the menus behind a button, and this brings them out.
const KEYS_OF_THE_MENU_BAR: &str = "Ctrl+m";
/// `KStandardAction::KeyBindings`, unless the person has others.
const KEYS_OF_THE_DIALOG_FOR_SHORTCUTS: &str = "Ctrl+Alt+,";
/// So many pixels an edge is dragged to the left.
const NARROWER: i32 = 40;

pub(super) fn compare_columns(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-columns-{}", std::process::id()));
    let archive = scratch.join("papers.zip");
    let made = std::fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display())).and_then(|()| make_with_helper(&[&["archive-with", &*archive.to_string_lossy()], FILES].concat()));
    if let Err(problem) = made {
        return report.compared(SESSION, "everything", Err(problem));
    }
    let run = match ColumnRun::of(checks) {
        Ok(run) => run,
        Err(problem) => return report.compared(SESSION, "everything", Err(problem)),
    };
    let last = "columns-as-planned-again";
    let runs: [(&'static str, &[(&'static str, Step)]); 3] = [
        (SESSION, &[("sorting by keys", sorted_by_keys), ("a column that was moved comes back to its place", moved), ("a column made narrower", made_narrower), ("columns by keys", chosen_by_keys), ("the dialog for shortcuts", told_apart_in_the_dialog)]),
        ("columns-found-again", &[("what is kept", found_again), ("putting it back by keys", put_back)]),
        (last, &[("nothing is kept of it", as_planned)]),
    ];
    for (scenario, steps) in runs {
        println!("run: {} {}, {scenario}", staged.program().display(), archive.display());
        let request = SessionRequest { staged, desktop: checks.desktop(), scenario: SESSION, arguments: vec![archive.clone()], captures: captures.join(scenario), settle_seconds, worker: None, instead: None };
        match AppSession::start(&request) {
            Ok(mut session) => {
                for (what, step) in steps {
                    report.compared(scenario, *what, step(&run, &session));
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

/// What the plan has for it: the two columns that are there at first and can be put away, and the first that is not there.
#[derive(Debug)]
struct ColumnRun<'a> {
    checks: &'a KdeChecks,
    list: &'a KdeTreeViewPlan,
    first: ColumnId,
    second: ColumnId,
    asked_for: ColumnId,
    /// How wide the second was before anybody touched it, and was left.
    widths: Cell<(i32, i32)>,
}

impl<'a> ColumnRun<'a> {
    fn of(checks: &'a KdeChecks) -> Result<Self, String> {
        let list = planned_list(checks)?;
        let on_offer = |there: bool| list.columns.iter().filter(move |column| !column.shows_icon && column.initially_visible == there).map(|column| column.column).collect::<Vec<_>>();
        match (&on_offer(true)[..], &on_offer(false)[..]) {
            (&[first, second], &[asked_for, ..]) => Ok(Self { checks, list, first, second, asked_for, widths: Cell::default() }),
            _ => Err("the plan has other columns than this run is made for: two that are there at first beside the one with the icon, and one that is not".to_owned()),
        }
    }

    fn title(&self, column: ColumnId) -> String {
        self.list.columns.iter().find(|planned| planned.column == column).map(|planned| label(&planned.title)).unwrap_or_default()
    }

    fn identifying(&self) -> Result<ColumnId, String> {
        self.list.columns.iter().find(|column| column.shows_icon).map(|column| column.column).ok_or_else(|| "the plan has no column with the icon".to_owned())
    }

    fn titles(&self, columns: &[ColumnId]) -> Result<Vec<String>, String> {
        Ok([self.identifying()?].iter().chain(columns).map(|column| self.title(*column)).collect())
    }

    /// The words of the action, and of the one whose menu it is in.
    fn words_of(&self, effect: KdeActionEffect) -> Result<(String, String), String> {
        use diogenes_plan::kde::KdeMenuItem;
        let supplied = &self.checks.plan().catalog_actions;
        let action = supplied.iter().find(|action| action.effect == effect).ok_or_else(|| format!("the plan has no command {effect:?}"))?;
        let KdeCatalogActionMaker::Custom(custom) = &action.made_by else { return Err(format!("`{}` is not worded in the plan", action.name.0)) };
        let menu = supplied.iter().find_map(|other| match &other.made_by {
            KdeCatalogActionMaker::ActionMenu { label: words, items, .. } if items.contains(&KdeMenuItem::Action(action.name.clone())) => Some(label(words)),
            _ => None,
        });
        Ok((menu.ok_or_else(|| format!("no menu of the plan has `{}`", action.name.0))?, label(&custom.label)))
    }

    /// By the letters that are underlined, as the app says them: that they are the plan's is compared elsewhere (`whole-plan`).
    fn choose(&self, session: &AppSession, effect: KdeActionEffect) -> Result<(), String> {
        let (menu, item) = self.words_of(effect)?;
        let shown = with_its_menu_bar(session)?;
        let (view, opens) = view_with(&shown, &menu)?;
        let item = opens.find(|node| node.role == "menu item" && node.name == item).ok_or_else(|| format!("“{menu}” has no “{item}”"))?;
        session.press_keys(&[&format!("Alt+{}", letter(view)?), "wait:500", &letter(opens)?, "wait:500", &letter(item)?, "wait:600"])
    }

    /// They are the last two of their menu. KDE gives them their letters when that is shown, for the words change.
    fn turn(&self, session: &AppSession, direction: SortDirection) -> Result<(), String> {
        let (menu, _) = self.words_of(KdeActionEffect::SortDirection(self.list.collection, direction))?;
        let shown = with_its_menu_bar(session)?;
        let (view, opens) = view_with(&shown, &menu)?;
        let up: &[&str] = match direction {
            SortDirection::Ascending => &["Up", "Up"],
            SortDirection::Descending => &["Up"],
        };
        session.press_keys(&[&[&*format!("Alt+{}", letter(view)?), "wait:500", &letter(opens)?, "wait:500"], up, &["wait:200", "Return", "wait:600"]].concat())
    }

    /// What is marked in the menu for sorting: the column, and the direction by its words.
    fn marked(&self, shown: &[AccessibleNode]) -> Vec<String> {
        let Ok((menu, _)) = self.words_of(KdeActionEffect::SortBy(self.list.collection, self.first)) else { return Vec::new() };
        let Ok((_, opens)) = view_with(shown, &menu) else { return Vec::new() };
        opens.walk().filter(|node| node.role == "menu item" && node.has_state("checked")).map(|node| node.name.clone()).collect()
    }

    fn expect_sorted(&self, differences: &mut Vec<String>, session: &AppSession, capture: &str, column: ColumnId, direction: SortDirection, list: &[&str]) -> Result<(), String> {
        let words = self.list.columns.iter().find(|planned| planned.column == column).and_then(|planned| planned.sort_words.as_ref()).ok_or("the plan has no words for the order of a column")?;
        let words = match direction {
            SortDirection::Ascending => &words.ascending,
            SortDirection::Descending => &words.descending,
        };
        expect(differences, session, capture, "the list", list, rows)?;
        expect(differences, session, capture, "what is marked", &[&self.title(column), &label(words)], |shown| self.marked(shown))
    }

    fn expect_columns(&self, differences: &mut Vec<String>, session: &AppSession, capture: &str, columns: &[ColumnId]) -> Result<Vec<AccessibleNode>, String> {
        let titles = self.titles(columns)?;
        expect(differences, session, capture, "the header", &titles.iter().map(String::as_str).collect::<Vec<_>>(), |shown| headers_as_they_stand(shown).into_iter().map(|header| header.name.clone()).collect())?;
        windows(session, capture)
    }

    fn width_of(&self, shown: &[AccessibleNode], column: ColumnId) -> i32 {
        let title = self.title(column);
        headers_as_they_stand(shown).into_iter().find(|header| header.name == title).and_then(|header| header.extents).map_or(0, |extents| extents.width)
    }
}

/// In the order in which they are seen. Qt has them in the tree in the order of the model, whatever was moved.
fn headers_as_they_stand(shown: &[AccessibleNode]) -> Vec<&AccessibleNode> {
    let list = super::kde_list::list_of(shown);
    let mut headers: Vec<&AccessibleNode> = list.into_iter().flat_map(|list| &list.children).filter(|child| child.role == "table column header").collect();
    headers.sort_by_key(|header| header.extents.map(|extents| extents.x));
    headers
}

/// It stays as it is left, from run to run.
fn with_its_menu_bar(session: &AppSession) -> Result<Vec<AccessibleNode>, String> {
    let is_there = |shown: &[AccessibleNode]| shown.iter().any(|window| window.find(|node| node.role == "menu bar" && node.is_showing()).is_some());
    let shown = windows(session, "menus")?;
    if is_there(&shown) {
        return Ok(shown);
    }
    session.press_keys(&[KEYS_OF_THE_MENU_BAR, "wait:600"])?;
    windows(session, "menus")
}

/// The menu of the bar that has a menu of this name in it, and that one.
fn view_with<'a>(shown: &'a [AccessibleNode], menu: &str) -> Result<(&'a AccessibleNode, &'a AccessibleNode), String> {
    let bar = shown.iter().find_map(|window| window.find(|node| node.role == "menu bar")).ok_or("there is no menu bar")?;
    let is_it = |node: &AccessibleNode| node.role == "menu item" && node.name == menu;
    bar.children.iter().find_map(|child| Some((child, child.find(is_it)?))).ok_or_else(|| format!("no menu of the bar has “{menu}”"))
}

/// What a person sees underlined.
fn letter(item: &AccessibleNode) -> Result<String, String> {
    item.keys.as_deref().and_then(|keys| keys.strip_prefix("Alt+")).map(str::to_lowercase).ok_or_else(|| format!("“{}” has no access key", item.name))
}

/// From one place to another of the window, by its title or its edge.
fn drag(session: &AppSession, shown: &[AccessibleNode], (from, to): (i32, i32), y: i32) -> Result<(), String> {
    let (left, top) = place_of_the_window(session, shown)?;
    let at = |x: i32| format!("{},{}", left + x, top + y);
    let pointer = repository_root().join("tools/headless/pointer.py");
    let half = from.midpoint(to);
    let steps = [format!("move:{}", at(from)), format!("press:{}", at(from)), "wait:200".to_owned(), format!("move:{}", at(half)), "wait:100".to_owned(), format!("move:{}", at(to)), "wait:300".to_owned(), format!("release:{}", at(to)), "wait:900".to_owned()];
    session.ask(&[&["python3", &*pointer.to_string_lossy()], &steps.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat()).map(drop)
}

fn sorted_by_keys(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let (list, by, identifying) = (run.list.collection, run.first, run.identifying()?);
    let turned = |files: &[&'static str]| files.iter().rev().copied().collect::<Vec<_>>();
    let mut differences = Vec::new();
    with_its_menu_bar(session)?;
    run.expect_sorted(&mut differences, session, "at-first", identifying, SortDirection::Ascending, BY_NAME)?;
    run.choose(session, KdeActionEffect::SortBy(list, by))?;
    run.expect_sorted(&mut differences, session, "by-size", by, SortDirection::Ascending, FILES)?;
    // By the one it is sorted by already: a click there would turn it round.
    run.choose(session, KdeActionEffect::SortBy(list, by))?;
    run.expect_sorted(&mut differences, session, "by-size-again", by, SortDirection::Ascending, FILES)?;
    run.turn(session, SortDirection::Descending)?;
    run.expect_sorted(&mut differences, session, "by-size-descending", by, SortDirection::Descending, &turned(FILES))?;
    // The direction stays.
    run.choose(session, KdeActionEffect::SortBy(list, identifying))?;
    run.expect_sorted(&mut differences, session, "by-name-descending", identifying, SortDirection::Descending, &turned(BY_NAME))?;
    run.turn(session, SortDirection::Ascending)?;
    run.expect_sorted(&mut differences, session, "by-name-ascending", identifying, SortDirection::Ascending, BY_NAME)?;
    Ok(ComparisonOutcome::of(differences, || format!("the letters of the View menu sort by “{}”, the last two items turn the order round, in the words of each column, and by the same column again nothing happens", run.title(by))))
}

/// The first is dragged past the second, put away, and brought back.
fn moved(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let ColumnRun { first, second, .. } = *run;
    let mut differences = Vec::new();
    let shown = run.expect_columns(&mut differences, session, "columns-at-first", &[first, second])?;
    let extents = |column: ColumnId| headers_as_they_stand(&shown).into_iter().find(|header| header.name == run.title(column)).and_then(|header| header.extents).ok_or("a title has no place");
    let (from, over) = (extents(first)?, extents(second)?);
    drag(session, &shown, (from.x + from.width / 2, over.x + over.width - 10), from.y + from.height / 2)?;
    run.expect_columns(&mut differences, session, "column-moved", &[second, first])?;
    let toggle = KdeActionEffect::ShowColumn(run.list.collection, first);
    run.choose(session, toggle)?;
    run.expect_columns(&mut differences, session, "column-put-away", &[second])?;
    run.choose(session, toggle)?;
    run.expect_columns(&mut differences, session, "column-back", &[second, first])?;
    Ok(ComparisonOutcome::of(differences, || format!("“{}” is dragged behind “{}”, put away and asked for by keys, and stands there again", run.title(first), run.title(second))))
}

fn made_narrower(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let shown = windows(session, "before-the-drag")?;
    let title = run.title(run.second);
    let edge = headers_as_they_stand(&shown).into_iter().find(|header| header.name == title).and_then(|header| header.extents).ok_or("the column has no title")?;
    drag(session, &shown, (edge.x + edge.width - 1, edge.x + edge.width - 1 - NARROWER), edge.y + edge.height / 2)?;
    let left = run.width_of(&windows(session, "column-narrower")?, run.second);
    run.widths.set((edge.width, left));
    if (left - (edge.width - NARROWER)).abs() > 2 {
        return Ok(ComparisonOutcome::Differs(vec![format!("“{title}” was {} wide, its edge was dragged {NARROWER} to the left, and it is {left} wide (column-narrower.png)", edge.width)]));
    }
    Ok(ComparisonOutcome::Pass(format!("“{title}” was {} wide, and is {left}", edge.width)))
}

/// Left without the first, with one more, and sorted by the one that has gone: KDE goes on sorting by that (0056 section 2).
fn chosen_by_keys(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let list = run.list.collection;
    let mut differences = Vec::new();
    run.choose(session, KdeActionEffect::SortBy(list, run.first))?;
    run.turn(session, SortDirection::Descending)?;
    run.choose(session, KdeActionEffect::ShowColumn(list, run.first))?;
    run.choose(session, KdeActionEffect::ShowColumn(list, run.asked_for))?;
    let left = [run.second, run.asked_for];
    run.expect_columns(&mut differences, session, "columns-left", &left)?;
    let turned: Vec<&str> = FILES.iter().rev().copied().collect();
    run.expect_sorted(&mut differences, session, "columns-left", run.first, SortDirection::Descending, &turned)?;
    let titles = run.titles(&left)?;
    Ok(ComparisonOutcome::of(differences, || format!("the list is left with {}, and by “{}”, which is not there", quoted_list(&titles), run.title(run.first))))
}

/// Two actions for each column, called the same: one sorts by it and one shows it. KDE's dialog says which by its headings alone.
fn told_apart_in_the_dialog(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let plan = run.checks.plan();
    // In the title of no other, so that there are few.
    let looked_for = run.title(run.second).to_lowercase();
    // As KDE has them: by their words, and the headings too.
    let mut planned: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for action in &*plan.catalog_actions {
        if let (Some(category), KdeCatalogActionMaker::Custom(custom)) = (&action.category, &action.made_by)
            && label(&custom.label).to_lowercase().contains(&looked_for)
        {
            planned.entry(label(category)).or_default().push(label(&custom.label));
        }
    }
    if planned.len() < 2 {
        return Err(format!("“{looked_for}” is under fewer than two headings of the plan"));
    }
    let planned: Vec<String> = planned.into_iter().flat_map(|(heading, mut actions)| { actions.sort(); std::iter::once(heading).chain(actions) }).collect();

    if !plan.catalog_actions.iter().any(|action| action.made_by == KdeCatalogActionMaker::SetupGuiKeys) {
        return Err("the plan has no dialog for shortcuts".to_owned());
    }
    // Not over the bus: KDE answers that only when the dialog has closed.
    session.press_keys(&[KEYS_OF_THE_DIALOG_FOR_SHORTCUTS, "wait:1500", &format!("type:{looked_for}"), "wait:900"])?;
    let read = |shown: &[AccessibleNode]| {
        let tree = shown.iter().filter(|window| window.role == "dialog").find_map(|window| window.find(|node| node.role == "tree"));
        let columns = tree.map_or(1, |tree| tree.children.iter().filter(|child| child.role == "table column header").count().max(1));
        let cells = tree.into_iter().flat_map(|tree| &tree.children).filter(|child| child.role != "table column header");
        // The first row is the app.
        cells.step_by(columns).skip(1).map(|cell| cell.name.clone()).collect::<Vec<_>>()
    };
    let mut differences = Vec::new();
    let mut found = Vec::new();
    for _ in 0..5 {
        // A row here has seven cells.
        found = read(&windows_with_all_rows(session, "shortcuts")?);
        if found == planned {
            break;
        }
    }
    if found != planned {
        differences.push(format!("what the dialog for shortcuts finds should be {}, and is {} (shortcuts.png)", quoted_list(&planned), quoted_list(&found)));
    }
    session.press_keys(&["Escape", "wait:600"])?;
    Ok(ComparisonOutcome::of(differences, || format!("for “{looked_for}” it has {}", quoted_list(&planned))))
}

fn found_again(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let left = [run.second, run.asked_for];
    let mut differences = Vec::new();
    let shown = run.expect_columns(&mut differences, session, "found-again", &left)?;
    run.expect_sorted(&mut differences, session, "found-again", run.identifying()?, SortDirection::Ascending, BY_NAME)?;
    let (width, (_, was)) = (run.width_of(&shown, run.second), run.widths.get());
    if width != was {
        differences.push(format!("“{}” was left {was} wide, and is {width} (found-again.png)", run.title(run.second)));
    }
    // It has its place, though it was not there when the app ended: behind the other, and behind the one that was asked for, which was not there yet when
    // it was dragged and stays behind the column that it is behind in the plan.
    run.choose(session, KdeActionEffect::ShowColumn(run.list.collection, run.first))?;
    run.expect_columns(&mut differences, session, "back-in-the-next-run", &[run.second, run.asked_for, run.first])?;
    let titles = run.titles(&left)?;
    Ok(ComparisonOutcome::of(differences, || format!("the next window has {} in that order, “{}” {was} wide, and is sorted as an archive is at first; “{}” comes back to its place", quoted_list(&titles), run.title(run.second), run.title(run.first))))
}

fn put_back(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let reset = KdeActionEffect::ResetColumns(run.list.collection);
    run.choose(session, reset)?;
    let differences = as_at_first(run, session, "put-back")?;
    let words = run.words_of(reset)?.1;
    Ok(ComparisonOutcome::of(differences, || format!("“{words}” gives the list the plan's columns, as wide as they were at first")))
}

fn as_at_first(run: &ColumnRun<'_>, session: &AppSession, capture: &str) -> Result<Vec<String>, String> {
    let mut differences = Vec::new();
    let shown = run.expect_columns(&mut differences, session, capture, &[run.first, run.second])?;
    let (width, (was, _)) = (run.width_of(&shown, run.second), run.widths.get());
    if width != was {
        differences.push(format!("“{}” was {was} wide at first, and is {width} ({capture}.png)", run.title(run.second)));
    }
    Ok(differences)
}

fn as_planned(run: &ColumnRun<'_>, session: &AppSession) -> Result<ComparisonOutcome, String> {
    let mut differences = as_at_first(run, session, "as-planned")?;
    let key = run.list.column_memory.as_ref().map(|memory| memory.remembered_as.to_string()).ok_or("the plan remembers no columns")?;
    let folder = session.settings();
    let files = std::fs::read_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for file in files.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.is_file()) {
        if std::fs::read_to_string(&file).is_ok_and(|settings| settings.contains(&key)) {
            differences.push(format!("{} still has `{key}`, so a later version's columns would never reach somebody who has put them back", file.display()));
        }
    }
    Ok(ComparisonOutcome::of(differences, || format!("the next window is as the plan has it, and `{key}` has gone")))
}
