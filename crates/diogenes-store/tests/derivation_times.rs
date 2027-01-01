//! How long somebody waits for another order, a filter, folders first. It measures, and asserts nothing: a
//! machine's times are no test. `cargo test --release -p diogenes-store --test derivation_times -- --ignored
//! --nocapture`; `docs/research/store-collections-at-scale.md` has what it said.

mod common;

use std::time::{Duration, Instant};

use common::window::*;
use diogenes_archive_model::EntryRecord;
use diogenes_store::testing::{ACTION_FOLDERS_FIRST, COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_SIZE, entry_record, job_has_compared, job_has_listed};
use diogenes_store::{ActionContext, CollectionChange, CollectionSnapshot, EntryId, EntryPresentation, Intent, SnapshotRow, SortSpec, StoreDiagnostic, StoreTuning};
use diogenes_ui_model::SortDirection;

/// Asks for something, and says how one sees that it is there.
type Asked<'a> = &'a mut dyn FnMut(&mut Window) -> Box<dyn Fn(&CollectionSnapshot) -> bool>;

/// Megabytes, now and at the most. Nothing where the system does not say.
fn memory() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let of = |what: &str| status.lines().find_map(|line| line.strip_prefix(what)?.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) / 1024;
    (of("VmRSS:"), of("VmHWM:"))
}

fn slowest_update(window: &Window) -> Option<(Duration, &'static str)> {
    window.store.with(|store| {
        let took = store.diagnostics().filter_map(|said| if let StoreDiagnostic::UpdateOverBudget { took, input, .. } = said { Some((*took, *input)) } else { None });
        took.max()
    })
}

#[derive(Debug, Clone, Copy)]
enum Names {
    InOrder,
    Shuffled,
    /// Everything before the last letters is the same.
    AllButAlike,
    WithAccents,
}

fn record(names: Names, n: u64, of: u64) -> EntryRecord {
    // Coprime to any number of entries here.
    let shuffled = n * 7_919 % of;
    entry_record(n, &match names {
        Names::InOrder => format!("a project/folder {:04}/some file {n:07}.txt", n / 1000),
        Names::Shuffled => format!("a project/folder {:04}/some file {shuffled:07}.txt", shuffled % 1000),
        Names::AllButAlike => format!("a project/{}{}", "the same name over and over again ".repeat(3), char::from_u32(0x1_0000 + shuffled as u32).unwrap_or('?')),
        Names::WithAccents => format!("un projet/dossier été {:04}/élève n° {shuffled:07} à côté.txt", shuffled % 1000),
    })
}

#[test]
#[ignore = "measures, and asserts nothing"]
fn how_long_somebody_waits() {
    for entries in [100_000_u64, 1_000_000] {
        for (names, folders) in [(Names::InOrder, false), (Names::Shuffled, false), (Names::Shuffled, true), (Names::AllButAlike, false), (Names::WithAccents, true)] {
            let presentation = if folders { in_folders() } else { EntryPresentation::new(FACTS) };
            let tuning = StoreTuning { update_budget: Duration::ZERO, diagnostics_kept: usize::MAX, ..Default::default() };
            let mut window = Window::tuned(presentation, tuning);
            println!("\n{entries} entries, {names:?}, {}", if folders { "in folders" } else { "side by side" });

            let before = memory().0;
            let began = Instant::now();
            let mut first = None;
            for begin in (0..entries).step_by(4096) {
                // Made as it is sent, as a host has it: a million records at once would be most of a gigabyte.
                window.send((begin..entries.min(begin + 4096)).map(|n| record(names, n, entries)).collect());
                window.store.run_turn(&mut window.sink);
                first = first.or_else(|| (window.shown().child_count(None) > 0).then(|| began.elapsed()));
            }
            window.store.inbox().post(job_has_listed(window.job(), entries));
            window.until("every row", |_, shown| every_row(shown) >= entries);
            let rows = every_row(&window.shown());
            println!("  listed: first rows {first:?}, all {:?}; {rows} rows, {} MB more", began.elapsed(), memory().0.saturating_sub(before));

            let sort = |window: &Window, column, direction| {
                let sort = SortSpec { column, direction };
                window.store.dispatch(Intent::SortRequested { document: window.document, collection: COLLECTION, sort });
                sort
            };
            let mut time = |what: &str, ask: Asked<'_>| {
                window.sink.turns.clear();
                let began = Instant::now();
                let holds = ask(&mut window);
                window.until(what, |_, shown| holds(shown));
                let took = began.elapsed();
                let change = window.transitions().last().map(|last| match &last.change {
                    CollectionChange::Spliced(splices) => format!("{} splices", splices.len()),
                    CollectionChange::CellsChanged(spans) => format!("{} spans", spans.len()),
                    other => format!("{other:?}"),
                });
                println!("  {what:<42} {:>7.1} ms   {} rows, {}", took.as_secs_f64() * 1e3, every_row(&window.shown()), change.unwrap_or_default());
            };
            let filters = [("a filter that finds one", "000777"), ("one that finds a hundredth", "77"), ("one that finds everything", "e"), ("one that finds nothing", "qqq"), ("and all again", "")];
            for (what, text) in filters {
                time(what, &mut |window| {
                    let filter = window.ask_for(text);
                    Box::new(move |shown| *shown.filter() == filter)
                });
            }
            for (what, column, direction) in [
                ("by name, turned around", COLUMN_NAME, SortDirection::Descending),
                ("by size", COLUMN_SIZE, SortDirection::Ascending),
                ("by time", COLUMN_MODIFIED, SortDirection::Descending),
                ("by name again", COLUMN_NAME, SortDirection::Ascending),
            ] {
                time(what, &mut |window| {
                    let sort = sort(window, column, direction);
                    Box::new(move |shown| *shown.sort() == sort)
                });
            }
            for (what, first) in [("folders first", true), ("and not", false)] {
                time(what, &mut |window| {
                    window.store.dispatch(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() });
                    Box::new(move |shown| shown.arrangement().folders_first == first)
                });
            }
            time("a filter, straight after another order", &mut |window| {
                sort(window, COLUMN_SIZE, SortDirection::Descending);
                std::thread::sleep(Duration::from_millis(5));
                let filter = window.ask_for("77");
                Box::new(move |shown| *shown.filter() == filter)
            });
            time("4096 rows in doubt", &mut |window| {
                let before = window.shown().generation();
                window.store.inbox().post(job_has_compared(window.job(), 4096, 0..4096));
                Box::new(move |shown| shown.generation() > before)
            });
            println!("  slowest `update`: {:?}; memory now and at most: {:?} MB", slowest_update(&window), memory());
        }
    }
}

/// Letter by letter in a tree, which is also counted: how much of each folder is shown. The middle one of many, for the worker is not alone.
#[test]
#[ignore = "measures, and asserts nothing"]
fn how_long_each_letter_of_a_search_in_folders_takes() {
    const ENTRIES: u64 = 100_000;
    const ROUNDS: usize = 21;
    /// The path of each entry.
    type Paths = fn(u64) -> String;
    let shapes: [(&str, Paths); 2] = [
        ("a thousand folders in one", |n| format!("a project/folder {:04}/some file {n:07}.txt", n % 1000)),
        ("ten deep", |n| format!("{}some file {n:07}.txt", (0..10).map(|depth| format!("level {depth} {}/", (n % 1000) >> (9 - depth))).collect::<String>())),
    ];
    for (shape, name) in shapes {
        let mut window = Window::tuned(in_folders(), StoreTuning::default());
        for begin in (0..ENTRIES).step_by(4096) {
            window.send((begin..ENTRIES.min(begin + 4096)).map(|n| entry_record(n, &name(n))).collect());
            window.store.run_turn(&mut window.sink);
        }
        window.store.inbox().post(job_has_listed(window.job(), ENTRIES));
        let document = window.document;
        window.until("the listing", |store, _| store.has_every_row(document));
        println!("\n{ENTRIES} entries, {shape}");
        let letters = ["7", "77", "777", "0777", "s", "so", "some"];
        let mut took = letters.map(|_| Vec::with_capacity(ROUNDS));
        for _ in 0..ROUNDS {
            for (letters, took) in letters.iter().zip(&mut took) {
                let began = Instant::now();
                let filter = window.ask_for(letters);
                while *window.shown().filter() != filter {
                    // Without the millisecond that a test sleeps, which is as long as what is measured here.
                    window.store.run_turn(&mut window.sink);
                    std::hint::spin_loop();
                }
                took.push(began.elapsed());
            }
            window.filter("");
        }
        for (letters, mut took) in letters.iter().zip(took) {
            took.sort();
            println!("  {letters:<6} {:>6.1} ms in the middle, {:>6.1} at best", took[ROUNDS / 2].as_secs_f64() * 1e3, took[0].as_secs_f64() * 1e3);
        }
    }
}

/// How many rows there are, by the parents' counts alone.
fn every_row(shown: &CollectionSnapshot) -> u64 {
    fn below(shown: &CollectionSnapshot, parent: Option<EntryId>, depth: u32) -> u64 {
        let rows = shown.child_count(parent);
        // Here a folder of files alone begins with a file, and only what is two folders down is one.
        let is_of_folders = (0..rows.min(1)).any(|row| shown.is_expandable(shown.child_at(parent, SnapshotRow::new(row))));
        let inside = if is_of_folders && depth < 5 { (0..rows).map(|row| below(shown, Some(shown.child_at(parent, SnapshotRow::new(row))), depth + 1)).sum() } else { 0 };
        u64::from(rows) + inside
    }
    below(shown, None, 0)
}
