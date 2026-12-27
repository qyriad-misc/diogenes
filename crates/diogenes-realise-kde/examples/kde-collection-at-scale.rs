//! What a million of the store's rows cost in the window, against the budgets of 0004
//! D5.2, and what a selection of very many ranges costs (0017 Deferred 3).
//!
//! ```sh
//! cargo run --release -p diogenes-realise-kde --example kde-collection-at-scale [rows] [--sessions n]
//! ```
//!
//! Snapshots are synthetic, and made before any clock is started. Fails when a budget
//! is missed. With `--sessions n` it measures nothing: it opens a window, sorts,
//! selects and closes, n times, for valgrind and AddressSanitizer to watch.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("kde-collection-at-scale measures a KDE window and runs on Linux only.");
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::{Cell, RefCell};
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeApplication, KdeRowId, KdeTreeViewMethods, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods};
    use diogenes_plan::kde::KdeCollectionExtent;
    use diogenes_realise_kde::collection::KdeCollectionAdapter;
    use diogenes_store::testing::{CountingWaker, SyntheticCollection, SyntheticStep};
    use diogenes_store::{Intent, RowRanges, SelectionEdit, SnapshotRow, Splice};

    use crate::common::{DECLARATION, Stage, identity};

    /// 0004 D5.2.
    const SHOWN_WITHIN: Duration = Duration::from_millis(250);
    const SCROLLED_WITHIN: Duration = Duration::from_millis(16);

    pub fn run() -> ExitCode {
        let mut rows = 1_000_000;
        let mut sessions = None;
        let mut arguments = std::env::args().skip(1);
        while let Some(argument) = arguments.next() {
            let number = |text: &str| text.parse().unwrap_or_else(|_| panic!("`{text}` is not a number"));
            match argument.as_str() {
                "--sessions" => sessions = Some(number(&arguments.next().expect("--sessions takes a number"))),
                text => rows = number(text),
            }
        }

        let application = KdeApplication::new(identity("kde-collection-at-scale"), std::env::args_os().take(1)).expect("the application starts");
        let ui = application.ui();
        match sessions {
            Some(sessions) => {
                in_the_event_loop(ui, rows, sessions);
                application.run()
            }
            None => {
                let is_within_budget = measure(ui, rows);
                // The event loop is what deletes the windows. As the process ends, what they are made of has gone before them.
                in_the_event_loop(ui, rows, 0);
                application.run();
                if is_within_budget { ExitCode::SUCCESS } else { ExitCode::FAILURE }
            }
        }
    }

    fn timed(what: &str, action: impl FnOnce()) -> Duration {
        let begun = Instant::now();
        action();
        let took = begun.elapsed();
        println!("{what}: {took:.1?}");
        took
    }

    fn row(position: u32) -> SnapshotRow {
        SnapshotRow::new(position)
    }

    fn measure(ui: KdeUiThread, count: u32) -> bool {
        // What only the first window of a process pays for: plugins, fonts, icons.
        let first = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Flat);
        first.show(SyntheticCollection::new(DECLARATION).entries(100).snapshot());
        first.settle();
        first.window.close(ui).expect("it is open");

        let synthetic = SyntheticCollection::new(DECLARATION).entries(count).snapshot();
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Flat);
        stage.settle();
        let (view, model) = (stage.adapter.view(), stage.adapter.model());

        // `process_events` returns when everything that waited is done: laid out and painted.
        let shown = timed(&format!("{count} rows shown and painted (budget {SHOWN_WITHIN:?})"), || {
            stage.show(synthetic);
            stage.settle();
        });

        let mut scrolls: Vec<Duration> = (1..=200_u64)
            .map(|step| {
                let position = u32::try_from(step * 7919 * 13 % u64::from(count)).expect("less than count");
                let begun = Instant::now();
                view.scroll_to_row(ui, model, KdeCollectionAdapter::row_of(stage.snapshot().child_at(None, row(position)))).expect("the window is open");
                stage.settle();
                begun.elapsed()
            })
            .collect();
        let first_ones = scrolls[..3].to_vec();
        // Which one, because something that comes at a time and not at a place moves with the pace.
        let slowest_at = (0..scrolls.len()).max_by_key(|&nth| scrolls[nth]).expect("200 of them");
        let before_it: Duration = scrolls[..slowest_at].iter().sum();
        scrolls.sort();
        let (median, slowest) = (scrolls[scrolls.len() / 2], scrolls[scrolls.len() - 1]);
        println!("scrolled far and repainted, 200 times: median {median:.1?}, slowest {slowest:.1?} (budget {SCROLLED_WITHIN:?})");

        println!("  the first three: {first_ones:.1?}, the slowest five: {:.1?}", &scrolls[scrolls.len() - 5..]);
        println!("  the slowest was number {}, {before_it:.0?} after the first began", slowest_at + 1);

        let step = |what: &str, step: SyntheticStep| {
            stage.post(&step);
            timed(what, || {
                stage.turn();
                stage.settle();
            });
        };
        step("sorted, nothing selected", SyntheticStep::Reverse);
        step("4096 rows put in at the end", SyntheticStep::Splice(Splice { parent: None, at: row(count), removed: 0, inserted: 4096 }));
        step("4096 rows put in at the front", SyntheticStep::Splice(Splice { parent: None, at: row(0), removed: 0, inserted: 4096 }));

        timed("everything selected, and the store told", || view.select_all(ui).expect("the window is open"));
        stage.settle();
        step("sorted, everything selected", SyntheticStep::Reverse);

        let half = [diogenes_kde_toolkit::KdeSelectedRows { parent: KdeRowId::ROOT, top: 0, bottom: count as usize / 2 }];
        view.select_only_rows(ui, model, &half).expect("the window is open");
        stage.settle();
        step("sorted, half of it selected in one range", SyntheticStep::Reverse);

        // As a sort leaves half a million selected rows (0003 "What was checked").
        let many = 272_000.min(count / 3);
        let ranges = || RowRanges::from_ranges((0..many).map(|nth| row(nth * 3)..row(nth * 3 + 2)));
        println!("the next with {many} ranges, two rows each, selected:");
        let generation = stage.snapshot().generation();
        let edit = |ranges| SelectionEdit::ReplaceAll([(None, ranges)].into());
        let intent = |ranges| Intent::SelectionEdited { document: stage.document, collection: DECLARATION.id, generation, edit: edit(ranges) };
        let replacement = intent(ranges());
        timed("  the store's part: the selection replaced", || stage.store.dispatch(replacement));

        let in_qt: Vec<_> = (0..many).map(|nth| diogenes_kde_toolkit::KdeSelectedRows { parent: KdeRowId::ROOT, top: nth as usize * 3, bottom: nth as usize * 3 + 1 }).collect();
        timed("  Qt's part, the store told: the selection replaced", || view.select_only_rows(ui, model, &in_qt).expect("the window is open"));
        timed("  painted", || stage.settle());
        timed("  one more row selected with Ctrl, and the store told", || {
            let one = KdeCollectionAdapter::row_of(stage.snapshot().child_at(None, row(count - 1)));
            view.select_row(ui, model, one, true).expect("the window is open");
        });
        timed("  painted", || stage.settle());
        step("  sorted and painted", SyntheticStep::Reverse);
        timed("  scrolled far and repainted", || {
            view.scroll_to_row(ui, model, KdeCollectionAdapter::row_of(stage.snapshot().child_at(None, row(count / 2)))).expect("the window is open");
            stage.settle();
        });
        timed("  one row selected instead of all those, and painted", || {
            view.select_row(ui, model, KdeCollectionAdapter::row_of(stage.snapshot().child_at(None, row(1))), false).expect("the window is open");
            stage.settle();
        });

        for each_folder in [50, 5_000] {
            all_folders_open(ui, count, each_folder);
        }
        closed_search(ui);
        shown <= SHOWN_WITHIN && slowest <= SCROLLED_WITHIN
    }

    /// What a search does with a tree: `opens_folders` of `KdePartRealisation::FilterBar`. A letter that everything has in its path
    /// leaves every row, and opens every folder.
    fn all_folders_open(ui: KdeUiThread, count: u32, each_folder: u32) {
        let synthetic = SyntheticCollection::new(DECLARATION).entries(count).folder_every(each_folder).snapshot();
        println!("the next with {count} rows in {} folders:", count / each_folder);
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Tree);
        stage.show(synthetic);
        stage.settle();
        let view = stage.adapter.view();
        timed("  all folders opened", || view.expand_all(ui).expect("the window is open"));
        timed("  painted", || stage.settle());
        timed("  opened once more, as after another letter", || view.expand_all(ui).expect("the window is open"));
        timed("  painted", || stage.settle());
        let step = |what: &str, step: SyntheticStep| {
            stage.post(&step);
            timed(what, || {
                stage.turn();
                stage.settle();
            });
        };
        step("  4096 rows put in at the front, and painted", SyntheticStep::Splice(Splice { parent: None, at: row(0), removed: 0, inserted: 4096 }));
        step("  sorted and painted", SyntheticStep::Reverse);
        timed("  all closed, and painted", || {
            view.collapse_all(ui).expect("the window is open");
            stage.settle();
        });
        stage.window.close(ui).expect("it is open");
    }

    /// What closing a search does: every folder is open, and then rows come back in each. As in an archive of 100,000 files in 100 folders of which
    /// 40,000 were found, and in one of a million in 1000 of which 10,000 were.
    fn closed_search(ui: KdeUiThread) {
        for (folders, found, not_found) in [(100, 400, 600), (1_000, 10, 990)] {
            println!("the next with {found} files found in each of {folders} folders, all open:");
            let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Tree);
            stage.show(SyntheticCollection::new(DECLARATION).entries(folders * (found + 1)).folder_every(found + 1).snapshot());
            let view = stage.adapter.view();
            view.expand_all(ui).expect("the window is open");
            stage.settle();
            let everywhere = (0..folders).map(|folder| Splice { parent: Some(stage.snapshot().child_at(None, row(folder))), at: row(found / 2), removed: 0, inserted: not_found });
            stage.post(&SyntheticStep::SpliceEach(everywhere.collect()));
            timed("  the others put in, and painted", || {
                stage.turn();
                stage.settle();
            });
            stage.window.close(ui).expect("it is open");
        }
    }

    /// Opens, sorts, selects and closes, in the event loop, which is what deletes
    /// windows.
    fn in_the_event_loop(ui: KdeUiThread, rows: u32, sessions: u32) {
        let waker: Rc<Cell<Option<KdeUiThreadWaker>>> = Rc::default();
        let (open, done): (RefCell<Option<Stage>>, _) = (RefCell::new(None), Cell::new(0));
        waker.set(Some(KdeUiThreadWaker::new(ui, {
            let waker = Rc::clone(&waker);
            move |ui| {
                // Taken out, so that nothing is borrowed while Qt runs.
                let stage = open.take();
                match stage {
                    Some(stage) => {
                        stage.settle();
                        stage.window.close(ui).expect("it is open");
                        done.set(done.get() + 1);
                    }
                    None if done.get() < sessions => {
                        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Flat);
                        stage.show(SyntheticCollection::new(DECLARATION).entries(rows).snapshot());
                        stage.settle();
                        let (view, model) = (stage.adapter.view(), stage.adapter.model());
                        for position in (0..rows).step_by(7) {
                            view.select_row(ui, model, KdeCollectionAdapter::row_of(stage.snapshot().child_at(None, row(position))), true).expect("it is open");
                        }
                        stage.step(&SyntheticStep::Reverse);
                        stage.settle();
                        stage.step(&SyntheticStep::Splice(Splice { parent: None, at: row(1), removed: rows / 2, inserted: 9 }));
                        view.select_all(ui).expect("it is open");
                        stage.step(&SyntheticStep::Reverse);
                        open.replace(Some(stage));
                    }
                    None => {
                        println!("{sessions} windows opened and closed");
                        return KdeApplication::quit(ui);
                    }
                }
                waker.get().expect("set below").wake();
            }
        })));
        waker.get().expect("set above").wake();
    }
}
