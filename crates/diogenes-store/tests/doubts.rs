//! Rows of which the archive says two things: they are marked where they are, some time after they were
//! shown (0024 item 3; 0037 item 4.7).

mod common;

use std::time::Duration;

use common::window::*;
use diogenes_store::testing::{COLUMN_SIZE, entry_records, job_has_compared, job_has_listed};
use diogenes_store::{CollectionChange, EntryId, SnapshotRow, StoreDiagnostic, StoreTuning};
use diogenes_ui_model::SortDirection;

fn in_doubt(window: &Window) -> Vec<String> {
    let shown = window.shown();
    every_entry(&shown).into_iter().filter(|entry| shown.is_in_doubt(*entry)).map(|entry| name(&shown, entry)).collect()
}

fn mark(window: &mut Window, ordinals: &[u64]) {
    let before = window.shown().generation();
    window.store.inbox().post(job_has_compared(window.job(), 9, ordinals.iter().copied()));
    window.until("the marks", |_, shown| shown.generation() > before);
}

#[test]
fn a_row_in_doubt_is_marked_where_it_is_and_stays_marked() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["f/b", "f/", "f/a", "z", "y", "x"]));
    window.store.inbox().post(job_has_listed(window.job(), 6));
    window.select(None, 1..3);
    let (before, selected) = (window.shown(), window.selected());
    assert_eq!((tree(&before, None), in_doubt(&window)), ("f[a b] x y z".to_owned(), vec![]));

    // The folder is an entry too, though something had to stand in for it at first.
    mark(&mut window, &[1, 2, 3]);
    assert_eq!(in_doubt(&window), ["f", "z", "a"]);
    let last = window.transitions().last().unwrap().clone();
    let CollectionChange::CellsChanged(spans) = &last.change else { panic!("rows have moved: {:?}", last.change) };
    assert_eq!(spans.len(), 2, "one for each folder in which there is one");
    assert_claim_holds(&before, &last);
    assert_eq!(window.selected(), selected);

    // Another remark on one that is marked, and on one that is not there, is no news.
    let generation = window.shown().generation();
    window.store.inbox().post(job_has_compared(window.job(), 9, [2, 77, u64::MAX]));
    mark(&mut window, &[5]);
    assert_eq!(in_doubt(&window), ["f", "x", "z", "a"]);
    assert_eq!(window.transitions().last().unwrap().from, generation);

    window.sort(COLUMN_SIZE, SortDirection::Descending);
    window.filter("a");
    assert_eq!(in_doubt(&window), ["f", "a"], "whatever is done to the list");
}

/// A listing of a file that was replaced says nothing about the entries of the last one, nor the other
/// way round.
#[test]
fn a_remark_marks_no_entry_of_another_listing() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["a", "b"]));
    assert!(!window.shown().is_in_doubt(EntryId::new(77)));
    window.store.inbox().post(job_has_listed(window.job(), 2));
    mark(&mut window, &[0]);
    let first = window.shown().child_at(None, SnapshotRow::new(0));
    assert!(window.shown().is_in_doubt(first));

    window.read_again();
    window.list(records(&["c", "d"]));
    assert_eq!(in_doubt(&window), [""; 0]);
    assert!(!window.shown().is_in_doubt(first), "it is in no list any more");
    window.store.inbox().post(job_has_listed(window.job(), 2));
    mark(&mut window, &[1]);
    assert_eq!(in_doubt(&window), ["d"]);
}

/// An archive in which nothing agrees, as large as they come in a test: marked in the cadence, whatever
/// the number of messages, and nothing is sorted again for it.
#[test]
fn an_archive_of_nothing_but_doubts_is_marked_in_few_steps() {
    const ENTRIES: u64 = 200_000;
    let mut window = Window::tuned(in_folders(), StoreTuning { listing_cadence: Duration::from_millis(50), ..Default::default() });
    for begin in (0..ENTRIES).step_by(4_000) {
        window.send(entry_records(begin..begin + 4_000));
    }
    window.store.inbox().post(job_has_listed(window.job(), ENTRIES));
    window.until("the listing", |_, shown| every_entry(shown).len() as u64 == ENTRIES + 1 + ENTRIES / 1_000);
    let listed = window.transitions().len();
    for begin in (0..ENTRIES).step_by(4_000) {
        window.store.inbox().post(job_has_compared(window.job(), begin, begin..begin + 4_000));
        window.store.run_turn(&mut window.sink);
    }
    window.until("the last mark", |_, shown| {
        let last = |parent| Some(shown.child_at(parent, SnapshotRow::new(shown.child_count(parent) - 1)));
        shown.is_in_doubt(last(last(last(None))).unwrap())
    });
    let transitions = &window.transitions()[listed..];
    assert!(transitions.len() < 20, "{} steps", transitions.len());
    assert!(transitions.iter().all(|step| matches!(&step.change, CollectionChange::CellsChanged(spans) if spans.len() <= 200)));
    let shown = window.shown();
    let of_the_archive = |entry: &EntryId| !shown.is_expandable(*entry);
    assert!(every_entry(&shown).iter().filter(|entry| of_the_archive(entry)).all(|entry| shown.is_in_doubt(*entry)));
    assert!(every_entry(&shown).iter().filter(|entry| !of_the_archive(entry)).all(|entry| !shown.is_in_doubt(*entry)), "nobody has listed them");
    assert!(window.diagnostics().iter().all(|said| matches!(said, StoreDiagnostic::OwnHeaders { .. })), "{:?}", window.diagnostics());
}
