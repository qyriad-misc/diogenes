//! A listing's records, through the derivation threads, to the rows of a window
//! (0003 D5–D7).

mod common;

use std::time::{Duration, Instant};

use common::window::*;
use diogenes_archive_model::{ArchiveReported, EntryChecksum, EntryKind, EntryRecord, EntryRef, EntryTimestamp, EntryTimestampPrecision, EntryTimestampZone};
use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_store::job::{JobTimestamp, JobUnlistedFolderLimit};
use diogenes_store::testing::{ACTION_FOLDERS_FIRST, COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, entry_record, entry_records, job_has_listed};
use diogenes_store::{
    ActionContext, ArchiveWallClock, CellValue, CollectionChange, CollectionSnapshot, EntryFact, EntryPresentation, Intent, Message, NameCollations, PublishedListing, SnapshotRow, SortSpec, StoreDiagnostic,
    StoreTuning, StoreView, TextCollation,
};
use diogenes_ui_model::SortDirection;

// ---- folders --------------------------------------------------------------------------

#[test]
fn entries_are_put_in_the_folders_their_names_say() {
    for (paths, expected) in [
        (&["b.txt", "a/x", "a/c/y", "a/c/z"][..], "a[c[y z] x] b.txt"),
        // Listed before its contents, after them, and twice.
        (&["a/", "a/x"], "a[x]"),
        (&["a/x", "a/b/y", "a/", "a/b/"], "a[b[y] x]"),
        (&["a/", "a/", "a/x"], "a[x] a[]"),
        (&["a/x", "a/", "a/"], "a[x] a[]"),
        // The same name twice is two entries, and a file is not the folder beside it.
        (&["x", "x"], "x x"),
        (&["a", "a/x"], "a a[x]"),
        // Parts that say nothing are left out; `..` is a name.
        (&["/etc//passwd", "./etc/group", "etc/./hosts/."], "etc[group hosts passwd]"),
        (&["../x", "a/../y"], "..[x] a[..[y]]"),
        (&["./", "/", "./a"], "/[] ./[] a"),
        (&["a/./", "a/x"], "a[x]"),
        // Not a separator anywhere but on Windows, and 0007 D6 says '/'.
        (&["a\\b"], "a\\b"),
        (&[], ""),
        (&[""], ""),
    ] {
        let mut window = Window::new(in_folders(), Duration::ZERO);
        window.send(records(paths));
        if !paths.is_empty() {
            window.until("the rows", |_, shown| shown.child_count(None) > 0);
        }
        assert_eq!(tree(&window.shown(), None), expected, "{paths:?}");
        assert_eq!(window.diagnostics(), []);
    }
}

#[test]
fn side_by_side_every_entry_is_a_row_under_its_whole_path_and_nothing_else_is() {
    let mut window = Window::new(EntryPresentation::new(FACTS), Duration::ZERO);
    window.list(records(&["b/", "b/y", "a/c/x", "a.txt"]));
    let shown = window.shown();
    assert_eq!(tree(&shown, None), "a/c/x a.txt b b/y");
    assert!(every_entry(&shown).iter().all(|entry| !shown.is_expandable(*entry)));
}

/// A path can have as many parts as letters, and a listing as many paths.
#[test]
fn a_path_of_ten_thousand_folders_is_ten_thousand_folders() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.send(vec![entry_record(0, &"a/".repeat(10_000)), entry_record(1, &format!("{}b", "a/".repeat(10_000)))]);
    window.until("the rows", |_, shown| shown.child_count(None) > 0);
    assert_eq!(every_entry(&window.shown()).len(), 10_001);
    window.select(None, 0..1);
    assert_eq!(window.resolved().len(), 2, "the folder, which is listed, and the file; the others are only implied");
}

/// The archives of 0036: names of 1900 folders each, no two of which have one in common.
fn below_1900_folders(entries: std::ops::Range<u64>) -> Vec<EntryRecord> {
    let inner = "d/".repeat(1_899);
    entries.map(|n| entry_record(n, &format!("{n:05}/{inner}f"))).collect()
}

/// 0036, test 7.
#[test]
fn twenty_thousand_names_of_1900_folders_each_have_no_row_for_every_folder_and_none_is_lost() {
    const ENTRIES: u64 = 20_000;
    let mut window = Window::new(in_folders(), Duration::from_millis(250));
    for begin in (0..ENTRIES).step_by(1_000) {
        window.send(below_1900_folders(begin..begin + 1_000));
    }
    window.store.inbox().post(job_has_listed(window.job(), ENTRIES));
    // The first five have all of their folders, and the sixth some.
    window.until("the listing", |_, shown| shown.child_count(None) as u64 == ENTRIES);

    let shown = window.shown();
    let mut paths = Vec::new();
    let mut folders = 0;
    let mut rows: Vec<_> = children(&shown, None).into_iter().map(|entry| (name(&shown, entry), entry)).collect();
    while let Some((path, entry)) = rows.pop() {
        if shown.is_expandable(entry) {
            folders += 1;
            rows.extend(children(&shown, Some(entry)).into_iter().map(|inside| (format!("{path}/{}", name(&shown, inside)), inside)));
        } else {
            paths.push(path);
        }
    }
    paths.sort();
    assert_eq!(folders, 10_000);
    assert!(paths == below_1900_folders(0..ENTRIES).into_iter().map(|record| record.metadata.path.decoded).collect::<Vec<_>>());
    let said = StoreDiagnostic::UnlistedFoldersWithoutRows { document: window.document, collection: COLLECTION, folders: 10_000, entries: 6 };
    assert_eq!(window.diagnostics(), [said], "once, and nobody is asked or told");
    assert_eq!(window.store.with(|store| store.view().prompts().count()), 0);

    // Everything in a folder is what can be read of it: all that is listed, and in the archive's order.
    window.select(None, 0..ENTRIES as u32);
    assert!(window.resolved().iter().map(|entry| entry.ordinal).eq(0..ENTRIES));
}

/// Whoever knows better: a script that wants every folder, and one that wants none.
#[test]
fn the_limit_on_rows_for_unlisted_folders_is_the_callers_to_set() {
    let paths = records(&["a/b/x", "c/y"]);
    for (limit, expected) in [
        (JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: 0 }, "a/b/x c/y"),
        (JobUnlistedFolderLimit::AtMost { always: 1, for_each_entry: 0 }, "a[b/x] c/y"),
        (JobUnlistedFolderLimit::Unlimited, "a[b[x]] c[y]"),
    ] {
        let mut window = Window::tuned(in_folders(), StoreTuning { listing_cadence: Duration::ZERO, unlisted_folder_rows: limit, ..Default::default() });
        // In pieces: it is said once.
        for record in &paths {
            window.list(vec![record.clone()]);
        }
        assert_eq!(tree(&window.shown(), None), expected);
        let said = window.diagnostics().iter().filter(|said| matches!(said, StoreDiagnostic::UnlistedFoldersWithoutRows { .. })).count();
        assert_eq!((said, window.diagnostics().len()), (usize::from(limit != JobUnlistedFolderLimit::Unlimited), said), "{limit:?}");
    }
    // Side by side there are no such rows, and nothing to limit.
    let none = StoreTuning { unlisted_folder_rows: JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: 0 }, ..Default::default() };
    let mut window = Window::tuned(EntryPresentation::new(FACTS), none);
    window.list(paths);
    assert_eq!((tree(&window.shown(), None), window.diagnostics()), ("a/b/x c/y".to_owned(), vec![]));
}

/// 0047 item 5. Past the limit what came before its folder keeps its row beside it; and whoever selects the folder
/// gets it all the same.
#[test]
fn past_the_limit_a_folder_that_is_listed_late_stands_for_what_came_before_it() {
    let none = StoreTuning { listing_cadence: Duration::ZERO, unlisted_folder_rows: JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: 0 }, ..Default::default() };
    for (paths, selected, filter, expected) in [
        (&["a/x", "a/", "a/y"][..], "a", "", &[0, 1, 2][..]),
        // The folder came after one below it that has a row of its own.
        (&["a/b/c/", "a/b/c/x", "a/", "z"], "a", "", &[0, 1, 2]),
        // One in the middle, which itself is under the rest of its name.
        (&["a/b/x", "a/b/c/y", "a/b/", "a/z"], "a/b", "", &[0, 1, 2]),
        // Parts that say nothing do not lead elsewhere, and a name that only begins the same does.
        (&["./a//x", "ab/x", "./a/"], "a", "", &[0, 2]),
        // A file of that name is not in it. Nor is the archive's own root the folder of everything: it holds nothing.
        (&["a", "a/x", "a/"], "a", "", &[0, 1, 2]),
        (&["./", "a/x"], "./", "", &[0]),
        // What a filter hides stays behind.
        (&["a/x", "a/", "a/y"], "a", "y", &[1, 2]),
    ] {
        let mut window = Window::tuned(in_folders(), none.clone());
        window.list(records(paths));
        window.filter(filter);
        let shown = window.shown();
        let at = (0..shown.child_count(None)).filter(|row| name(&shown, shown.child_at(None, SnapshotRow::new(*row))) == selected);
        at.for_each(|row| window.select(None, row..row + 1));
        assert_eq!(window.resolved().iter().map(|entry| entry.ordinal).collect::<Vec<_>>(), expected, "{paths:?}");
    }
}

/// What the limit is worth: rows, time and `update`s with it and without, for the zip of 0036 and for
/// its test 7. Not a test, and takes gigabytes: `cargo test --release -p diogenes-store --test derivation
/// -- --ignored --nocapture what_the_limit`. `docs/research/store-collections-at-scale.md` has what it said.
#[test]
#[ignore = "measures, and asserts nothing"]
fn what_the_limit_on_rows_for_unlisted_folders_is_worth() {
    // A million, no two neighbours in one folder.
    let ordinary = |entries: std::ops::Range<u64>| entries.map(|n| entry_record(n, &format!("project/part {}/{n}", n * 7 % 1_000))).collect();
    let (limited, unlimited) = (JobUnlistedFolderLimit::default(), JobUnlistedFolderLimit::Unlimited);
    for (what, entries, limit, records) in [
        ("0036's zip", 200, limited, &below_1900_folders as &dyn Fn(_) -> Vec<EntryRecord>),
        ("0036's zip", 200, unlimited, &below_1900_folders),
        ("test 7", 20_000, limited, &below_1900_folders),
        ("a tenth of test 7", 2_000, unlimited, &below_1900_folders),
        ("honest", 1_000_000, limited, &ordinary),
        ("honest", 1_000_000, unlimited, &ordinary),
    ] {
        let tuning = StoreTuning { unlisted_folder_rows: limit, update_budget: Duration::ZERO, diagnostics_kept: usize::MAX, ..Default::default() };
        let mut window = Window::tuned(in_folders(), tuning);
        let batches: Vec<_> = (0..entries).step_by(1_000).map(|begin| records(begin..entries.min(begin + 1_000))).collect();
        let began = Instant::now();
        batches.into_iter().for_each(|batch| window.send(batch));
        // Either each is below a folder at the top of its own, or all are two folders down in one.
        let in_parts = |shown: &CollectionSnapshot, top| children(shown, Some(top)).iter().map(|part| u64::from(shown.child_count(Some(*part)))).sum::<u64>();
        window.until("the listing", |_, shown| match shown.child_count(None) {
            1 => in_parts(shown, shown.child_at(None, SnapshotRow::new(0))) == entries,
            top => u64::from(top) == entries,
        });
        let took = began.elapsed();
        let slowest = window.store.with(|store| {
            let took = store.diagnostics().filter_map(|said| if let StoreDiagnostic::UpdateOverBudget { took, input, .. } = said { Some((*took, *input)) } else { None });
            took.max()
        });
        println!("{what}, {entries} entries, {limit:?}: {} rows in {took:?}; the slowest `update`: {slowest:?}", every_entry(&window.shown()).len());
    }
}

// ---- values ---------------------------------------------------------------------------

#[test]
fn a_cell_is_what_the_archive_says_or_absent() {
    #[derive(Debug)]
    struct AnHourAhead;
    impl ArchiveWallClock for AnHourAhead {
        fn instant_of(&self, seconds: i64) -> i64 {
            seconds - 3600
        }
    }
    let mut unknown = entry_record(1, "unknown");
    unknown.metadata.size = ArchiveReported::NotReportedByBackend;
    unknown.check.size = ArchiveReported::NotReportedByBackend;
    unknown.metadata.modified = ArchiveReported::NotStored;
    let mut local = entry_record(2, "local");
    local.metadata.modified = ArchiveReported::Reported(EntryTimestamp {
        seconds: 10_000,
        nanos: 5,
        precision: EntryTimestampPrecision::TwoSeconds,
        zone: EntryTimestampZone::LocalUnspecified,
    });
    let known = entry_record(3, "known");
    let (ArchiveReported::Reported(size), ArchiveReported::Reported(packed)) = (known.metadata.size, known.metadata.packed_size) else { panic!() };

    let presentation = EntryPresentation { wall_clock: std::sync::Arc::new(AnHourAhead), ..in_folders() };
    let mut window = Window::new(presentation, Duration::ZERO);
    window.list(vec![entry_record(0, "folder/"), unknown, local, known]);
    let shown = window.shown();
    let cell = |of: &str, column| {
        let entry = every_entry(&shown).into_iter().find(|entry| name(&shown, *entry) == of).unwrap();
        shown.cell(entry, column)
    };
    assert_eq!(cell("known", COLUMN_SIZE), CellValue::ByteCount(size));
    assert_eq!(cell("known", COLUMN_RATIO), CellValue::Ratio { part: packed, whole: size });
    assert_eq!(cell("folder", COLUMN_SIZE), CellValue::Absent, "0 bytes is no news about a folder");
    assert_eq!(cell("unknown", COLUMN_SIZE), CellValue::Absent);
    assert_eq!(cell("unknown", COLUMN_MODIFIED), CellValue::Absent);
    assert_eq!(cell("local", COLUMN_MODIFIED), CellValue::Timestamp(JobTimestamp { seconds: 6_400, nanos: 5 }));
}

#[test]
#[should_panic(expected = "nothing says what the column `modified` of `entries` shows")]
fn a_column_nobody_fills_is_noticed_at_once() {
    Window::new(EntryPresentation::new(FACTS.into_iter().filter(|(column, _)| *column != COLUMN_MODIFIED)), Duration::ZERO);
}

#[test]
#[should_panic(expected = "is declared ByteCount and is to show Modified")]
fn a_column_filled_with_something_else_is_noticed_at_once() {
    let wrong = |(column, fact)| (column, if column == COLUMN_SIZE { EntryFact::Modified } else { fact });
    Window::new(EntryPresentation::new(FACTS.into_iter().map(wrong)), Duration::ZERO);
}

// ---- folders first (0045 section 6) -------------------------------------------------------

#[test]
fn folders_come_first_whichever_way_it_is_sorted_and_the_rows_that_were_shown_are_only_moved() {
    let flip = Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() };
    let folders_first = |_: StoreView<'_>, shown: &CollectionSnapshot| shown.arrangement().folders_first;
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["a.txt", "b/z", "b/c/", "c.txt", "d/"]));
    assert_eq!(tree(&window.shown(), None), "a.txt b[c[] z] c.txt d[]");
    window.select(None, 0..2);
    let before = window.selected();

    window.store.dispatch(flip.clone());
    window.until("the folders first", folders_first);
    assert_eq!(tree(&window.shown(), None), "b[c[] z] d[] a.txt c.txt", "in every folder");
    assert_eq!((window.transitions().last().unwrap().change.clone(), window.selected()), (CollectionChange::Permuted, before));

    window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!(tree(&window.shown(), None), "d[] b[c[] z] c.txt a.txt", "at the top of a list that is turned around, too");
    window.sort(COLUMN_SIZE, SortDirection::Descending);
    assert_eq!(tree(&window.shown(), None).split(' ').next(), Some("b[c[]"), "of which nothing is known, and which would else be last");

    window.store.dispatch(flip);
    window.until("the folders where their names are", |view, shown| !folders_first(view, shown));
    window.sort(COLUMN_NAME, SortDirection::Ascending);
    assert_eq!(tree(&window.shown(), None), "a.txt b[c[] z] c.txt d[]");
}

/// What arrives while it changes, and what is read into a document that opens afterwards.
/// 0048 section 7: every row there has its whole path, and folders first would tear each from what is in it. So to ask
/// for it moves nothing and costs no sort.
#[test]
fn side_by_side_no_folder_comes_first() {
    let flip = || Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() };
    let mut window = Window::new(EntryPresentation::new(FACTS), Duration::ZERO);
    window.list(records(&["a.txt", "b/", "b/c/", "b/z", "c.txt"]));
    for first in [true, false, true] {
        window.store.dispatch(flip());
        window.until("the answer", |_, shown| shown.arrangement().folders_first == first);
        assert_eq!(tree(&window.shown(), None), "a.txt b b/c b/z c.txt", "{first}");
        assert_eq!(window.transitions().last().unwrap().change, CollectionChange::CellsChanged(vec![]));
    }
    // What comes later, another column and another direction.
    window.list(vec![entry_record(5, "b/d/"), entry_record(6, "a/")]);
    assert_eq!(tree(&window.shown(), None), "a a.txt b b/c b/d b/z c.txt");
    window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!(tree(&window.shown(), None), "c.txt b/z b/d b/c b a.txt a");
}

#[test]
fn a_listing_goes_on_with_its_folders_first() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.store.dispatch(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() });
    window.list(records(&["m.txt", "n/"]));
    // Not the transitions so far: the switch had the empty list made anew, and whether that and the first
    // rows arrive in one turn, and are then one claim, is for the threads to say (0003 D5.3).
    let first = window.transitions().len();
    window.list(vec![entry_record(2, "a.txt"), entry_record(3, "z/"), entry_record(4, "o/p")]);
    assert_eq!(tree(&window.shown(), None), "n[] o[p] z[] a.txt m.txt");
    for transition in &window.transitions()[first..] {
        assert!(matches!(transition.change, CollectionChange::Spliced(_)), "{:?}", transition.change);
    }
}

// ---- transitions -----------------------------------------------------------------------

/// Entries in no order, folders listed before, after and not at all, in batches of
/// all sizes, sorted anew in between: every transition says the truth, they follow
/// one another, and the end is the same as of one batch.
#[test]
fn a_listing_in_pieces_ends_as_it_would_in_one() {
    ends_as_it_would_in_one(JobUnlistedFolderLimit::default());
}

/// The same where most folders get no row of their own unless they are listed, and what is in them
/// has come before that.
#[test]
fn a_listing_in_pieces_ends_as_it_would_in_one_past_the_limit_on_folders() {
    ends_as_it_would_in_one(JobUnlistedFolderLimit::AtMost { always: 5, for_each_entry: 0 });
}

fn ends_as_it_would_in_one(unlisted_folder_rows: JobUnlistedFolderLimit) {
    let tuning = StoreTuning { listing_cadence: Duration::ZERO, unlisted_folder_rows, ..Default::default() };
    let mut paths = Vec::new();
    for n in 0..3_000_u32 {
        let scattered = n.wrapping_mul(2_654_435_761) >> 12;
        paths.push(match scattered % 7 {
            0 => format!("top {scattered}"),
            1 => format!("f{}/", scattered % 40),
            2 => format!("f{}/g{}/", scattered % 40, scattered % 5),
            _ => format!("f{}/g{}/{scattered}", scattered % 40, scattered % 5),
        });
    }
    let all: Vec<_> = paths.iter().enumerate().map(|(ordinal, path)| entry_record(ordinal as u64, path)).collect();

    let mut in_one = Window::tuned(in_folders(), tuning.clone());
    in_one.list(all.clone());

    let mut in_pieces = Window::tuned(in_folders(), tuning);
    let mut shown = in_pieces.shown();
    let mut rest = &all[..];
    let sorts = [(COLUMN_SIZE, SortDirection::Descending), (COLUMN_NAME, SortDirection::Descending), (COLUMN_NAME, SortDirection::Ascending)];
    for size in [1, 2, 3, 10, 100, 500, 1_000].into_iter().cycle() {
        let (batch, after) = rest.split_at(size.min(rest.len()));
        rest = after;
        in_pieces.send(batch.to_vec());
        in_pieces.store.run_turn(&mut in_pieces.sink);
        if size == 10 || size == 500 {
            for (column, direction) in sorts {
                in_pieces.sort(column, direction);
            }
        }
        if rest.is_empty() {
            break;
        }
    }
    // Values too, and not only rows: the last folder may have been implied until the
    // last batch lists it.
    let values = |shown: &CollectionSnapshot| {
        every_entry(shown).iter().map(|entry| format!("{:?} {:?}", shown.cell(*entry, COLUMN_SIZE), shown.cell(*entry, COLUMN_MODIFIED))).collect::<Vec<_>>()
    };
    let everything = values(&in_one.shown());
    in_pieces.until("all of it", |_, shown| values(shown) == everything);

    let transitions = in_pieces.transitions();
    shown = assert_transitions_hold(shown, &transitions);
    assert!(transitions.iter().any(|transition| transition.change == CollectionChange::Permuted));
    assert_eq!(tree(&shown, None), tree(&in_one.shown(), None));
    assert_eq!(in_pieces.diagnostics().len(), usize::from(unlisted_folder_rows != Default::default()), "{:?}", in_pieces.diagnostics());
}

#[test]
fn rows_wait_for_the_cadence_and_a_new_order_does_not() {
    let mut window = Window::new(in_folders(), Duration::from_secs(3600));
    window.list(records(&["b", "a"]));
    assert_eq!(tree(&window.shown(), None), "a b", "the first are shown at once");

    window.send(vec![entry_record(2, "c")]);
    for _ in 0..50 {
        window.store.run_turn(&mut window.sink);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(tree(&window.shown(), None), "a b");

    // What is there is put in order, and what is waiting goes on waiting: a sort is
    // a permutation (0003 D7.2).
    window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!(tree(&window.shown(), None), "b a");
    assert_eq!(window.transitions().last().unwrap().change, CollectionChange::Permuted);
}

#[test]
fn what_waits_for_the_cadence_comes_without_being_asked_for() {
    let mut window = Window::new(in_folders(), Duration::from_millis(20));
    window.list(records(&["b", "a"]));
    window.send(vec![entry_record(2, "c")]);
    window.until("the third", |_, shown| tree(shown, None) == "a b c");
    // Also what a sort left out.
    window.send(vec![entry_record(3, "d")]);
    window.sort(COLUMN_NAME, SortDirection::Descending);
    window.until("the fourth", |_, shown| tree(shown, None) == "d c b a");
}

/// One for each choice.
fn both(collation: impl TextCollation + 'static) -> NameCollations {
    let collation = std::sync::Arc::new(collation);
    NameCollations { numbers_by_value: collation.clone(), digit_by_digit: collation }
}

// ---- order ------------------------------------------------------------------------------

#[test]
fn names_are_in_natural_order_and_equals_by_name_and_the_unknown_last() {
    let mut batch = records(&["10", "9", "B", "a", "C", "é", "b"]);
    for (record, size) in batch.iter_mut().zip([5, 7, 5, 9, 1, 5, 0]) {
        let size = if size == 0 { ArchiveReported::NotStored } else { ArchiveReported::Reported(size) };
        (record.metadata.size, record.check.size) = (size, size);
    }
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(batch);
    assert_eq!(tree(&window.shown(), None), "9 10 a B b C é");
    window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!(tree(&window.shown(), None), "é C b B a 10 9");
    window.sort(COLUMN_SIZE, SortDirection::Ascending);
    assert_eq!(tree(&window.shown(), None), "C 10 B é 9 a b");
    window.sort(COLUMN_SIZE, SortDirection::Descending);
    assert_eq!(tree(&window.shown(), None), "a 9 10 B é C b");
}

/// An archive says of a time and of a size whatever fits in the field.
#[test]
fn numbers_are_in_order_as_far_as_they_go_in_either_direction() {
    let times = [(i64::MIN, 0), (-1, 0), (-1, 999_999_999), (0, 0), (0, 1), (1, 0), (i64::MAX, 999_999_999)];
    let sizes = [0, 1, 255, 256, u64::from(u32::MAX) + 1, u64::MAX - 1, u64::MAX];
    // Listed in another order than any of the two.
    let mut batch: Vec<_> = [3, 0, 5, 6, 1, 4, 2].into_iter().enumerate().map(|(ordinal, nth)| {
        let mut record = entry_record(ordinal as u64, &format!("{nth}"));
        let (seconds, nanos) = times[nth];
        record.metadata.modified = ArchiveReported::Reported(EntryTimestamp { seconds, nanos, precision: EntryTimestampPrecision::Nanos, zone: EntryTimestampZone::Utc });
        (record.metadata.size, record.check.size) = (ArchiveReported::Reported(sizes[nth]), ArchiveReported::Reported(sizes[nth]));
        record
    }).collect();
    let mut unknown = entry_record(7, "unknown");
    (unknown.metadata.size, unknown.check.size, unknown.metadata.modified) = (ArchiveReported::NotStored, ArchiveReported::NotStored, ArchiveReported::NotStored);
    batch.push(unknown);
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(batch);
    for column in [COLUMN_MODIFIED, COLUMN_SIZE] {
        window.sort(column, SortDirection::Ascending);
        assert_eq!(tree(&window.shown(), None), "0 1 2 3 4 5 6 unknown", "{column:?}");
        window.sort(column, SortDirection::Descending);
        assert_eq!(tree(&window.shown(), None), "6 5 4 3 2 1 0 unknown", "{column:?}");
    }
}

#[test]
fn a_platforms_own_order_replaces_ours() {
    #[derive(Debug)]
    struct ByLastLetter;
    impl TextCollation for ByLastLetter {
        fn sort_key(&self, text: &str, key: &mut Vec<u8>) {
            key.extend(text.bytes().last());
        }
    }
    let mut window = Window::new(EntryPresentation { collations: both(ByLastLetter), ..in_folders() }, Duration::ZERO);
    window.list(records(&["ab", "ca", "ba"]));
    assert_eq!(tree(&window.shown(), None), "ba ca ab");
}

#[test]
fn selection_and_open_folders_go_with_their_entries_through_a_sort() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["f/1", "f/2", "f/3", "x", "y", "z"]));
    let folder = window.shown().child_at(None, SnapshotRow::new(0));
    window.store.dispatch(Intent::ExpansionChanged { document: window.document, collection: COLLECTION, entry: folder, expanded: true });
    window.select(None, 1..3);
    window.select(Some(folder), 0..1);
    for (column, direction) in [(COLUMN_NAME, SortDirection::Descending), (COLUMN_SIZE, SortDirection::Ascending)] {
        window.sort(column, direction);
        assert_eq!(window.selected(), ["1", "x", "y"]);
        assert!(window.store.with(|store| store.view().is_expanded(window.document, COLLECTION, folder)));
        assert_eq!(name(&window.shown(), folder), "f");
    }
}

// ---- an edit while a derivation is under way (0003 D6.4) ----------------------------------

#[test]
fn a_selection_edited_meanwhile_is_the_one_that_is_kept() {
    // Above and below `sync_projection_limit`.
    for rows in [10, 6_000] {
        let mut window = Window::new(in_folders(), Duration::ZERO);
        window.send(entry_records(0..9_000).into_iter().map(|record| entry_record(record.ordinal, &format!("{:05}", record.ordinal))).collect());
        window.until("the listing", |_, shown| shown.child_count(None) == 9_000);
        window.select(None, 0..1);

        // The order is asked for, and the user goes on before any turn is taken.
        let sort = SortSpec { column: COLUMN_NAME, direction: SortDirection::Descending };
        let before = window.shown().generation();
        window.store.dispatch(Intent::SortRequested { document: window.document, collection: COLLECTION, sort });
        window.select(None, 0..rows);
        assert_eq!(window.shown().generation(), before);
        window.until("the order", |_, shown| *shown.sort() == sort);
        assert_eq!(window.selected(), (0..rows).map(|n| format!("{n:05}")).collect::<Vec<_>>());
        assert_eq!(window.transitions().last().unwrap().change, CollectionChange::Permuted);
        assert_eq!(window.diagnostics(), []);
    }
}

// ---- entries, for jobs (0007 D5) ----------------------------------------------------------

#[test]
fn a_selection_is_resolved_to_what_the_archive_was_listed_with() {
    let mut odd = records(&["f/b", "f/", "f/a", "g/c", "d", "f/e"]);
    odd[0].check.checksum = ArchiveReported::Reported(EntryChecksum::Other { algorithm: "BLAKE2sp".into(), value: vec![1, 2, 3] });
    odd[1].check.checksum = ArchiveReported::NotReportedByBackend;
    odd[2].check.size = ArchiveReported::NotStored;
    odd[3].check.entry_offset = ArchiveReported::NotStored;
    odd[4].check.size = ArchiveReported::NotReportedByBackend;
    odd[5].check.entry_offset = ArchiveReported::NotReportedByBackend;
    let refs = |ordinals: &[usize]| -> Vec<_> {
        ordinals.iter().map(|n| EntryRef { ordinal: *n as u64, check: odd[*n].check.clone() }).collect()
    };

    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(odd.clone());
    assert_eq!(tree(&window.shown(), None), "d f[a b e] g[c]");
    window.select(None, 1..2);
    assert_eq!(window.resolved(), refs(&[0, 1, 2, 5]), "a folder stands for what is in it");
    let folder = window.shown().child_at(None, SnapshotRow::new(1));
    window.select(Some(folder), 0..1);
    assert_eq!(window.resolved(), refs(&[0, 1, 2, 5]), "and each comes once");
    window.select(None, 0..3);
    assert_eq!(window.resolved(), refs(&[0, 1, 2, 3, 4, 5]), "`g` is no entry of the archive");

    let mut side_by_side = Window::new(EntryPresentation::new(FACTS), Duration::ZERO);
    side_by_side.list(odd.clone());
    assert_eq!(tree(&side_by_side.shown(), None), "d f f/a f/b f/e g/c");
    side_by_side.select(None, 1..2);
    assert_eq!(side_by_side.resolved(), refs(&[1]), "a row is an entry and no more");
}

// ---- failures, and the end ---------------------------------------------------------------

/// It was read in part, and then again when nothing was in it any more.
#[test]
fn an_archive_that_is_empty_by_now_shows_nothing_of_what_was_in_it() {
    let ended = |job, outcome| Message::JobEnded { job, end: JobEnd::Reported(outcome), archive: None };
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["f/a", "b"]));
    window.select(None, 0..2);
    let stopped = JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] };
    window.store.inbox().post(ended(window.job(), stopped));

    let document = window.document;
    window.read_again();
    let again = window.job();
    window.store.inbox().post(job_has_listed(again, 0));
    window.until("nothing", |view, shown| {
        shown.child_count(None) == 0 && view.selection_summary(document, COLLECTION) == Default::default()
    });
    assert_eq!(window.transitions().last().map(|transition| transition.change.clone()), Some(CollectionChange::Rebuilt));
    assert_eq!(window.diagnostics(), []);
}

#[test]
fn a_worker_that_panics_is_heard_of() {
    #[derive(Debug)]
    struct Broken;
    impl TextCollation for Broken {
        fn sort_key(&self, text: &str, _key: &mut Vec<u8>) {
            panic!("(expected by this test) no key for {text:?}")
        }
    }
    let mut window = Window::new(EntryPresentation { collations: both(Broken), ..in_folders() }, Duration::ZERO);
    window.send(records(&["a", "b"]));
    let began = Instant::now();
    while window.diagnostics().is_empty() && began.elapsed() < Duration::from_secs(60) {
        window.store.run_turn(&mut window.sink);
    }
    let [StoreDiagnostic::DerivationFailed { because, .. }] = &window.diagnostics()[..] else { panic!("{:?}", window.diagnostics()) };
    assert!(because.contains("panicked"), "{because}");

    // Whoever reads what is published does not wait for ever, while it is read, when it has been, and when it is read again
    // by a thread that is not there (0047, on 0025 no. 18).
    assert_eq!(window.published_listing(), Some(PublishedListing::NotToItsEnd));
    window.store.inbox().post(job_has_listed(window.job(), 2));
    window.store.run_turn(&mut window.sink);
    assert_eq!(window.published_listing(), Some(PublishedListing::NotToItsEnd));
    window.read_again();
    for part in [&["a", "b"][..], &["c"]] {
        window.send(records(part));
    }
    window.store.inbox().post(job_has_listed(window.job(), 3));
    for _ in 0..3 {
        window.store.run_turn(&mut window.sink);
    }
    assert_eq!(window.published_listing(), Some(PublishedListing::NotToItsEnd));
    assert_eq!(window.diagnostics().len(), 2, "once for each listing: {:?}", window.diagnostics());
}

/// No thread was to be had for a moment, say. What has come does not make it whole; that all has come does, and so
/// does another listing.
#[test]
fn a_listing_whose_rows_failed_says_so_until_the_archive_is_listed_anew() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["a", "b"]));
    assert_eq!(window.published_listing(), Some(PublishedListing::Underway));
    let failed = Message::DerivationFailed { document: window.document, collection: COLLECTION, because: "a test says so".to_owned() };
    window.store.inbox().post(failed);
    window.store.inbox().post(job_has_listed(window.job(), 3));
    window.store.run_turn(&mut window.sink);
    assert_eq!(window.published_listing(), Some(PublishedListing::NotToItsEnd));

    let file = |window: &Window| window.store.inbox().publication(window.document).unwrap().archive_file.clone();
    assert!(file(&window).is_some());
    window.read_again();
    assert_eq!(window.published_listing(), Some(PublishedListing::Underway));
    assert_eq!(file(&window), None, "nobody has looked at the file again yet");
    window.list(records(&["a", "b", "c"]));
    let failed = Message::DerivationFailed { document: window.document, collection: COLLECTION, because: "a test says so".to_owned() };
    window.store.inbox().post(failed);
    window.store.inbox().post(job_has_listed(window.job(), 3));
    window.store.run_turn(&mut window.sink);
    assert_eq!(window.published_listing(), Some(PublishedListing::Complete), "nothing is missing");
}

/// The workers hold the table and the last snapshot. When the document closes,
/// nobody does.
#[test]
fn a_closed_document_leaves_nothing_behind() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["a", "b"]));
    let snapshot = std::sync::Arc::downgrade(&window.shown());
    window.sink.turns.clear();
    window.store.dispatch(Intent::CloseRequested { documents: vec![window.document] });
    window.store.run_turn(&mut window.sink);
    let began = Instant::now();
    while snapshot.strong_count() > 0 {
        assert!(began.elapsed() < Duration::from_secs(60), "{} still have it", snapshot.strong_count());
        std::thread::sleep(Duration::from_millis(1));
    }
}

// ---- the corpus ---------------------------------------------------------------------------

/// `xtask layout --check` keeps this crate's tests from naming a job host or a
/// backend, so the corpus comes in as what `rust-zip` is on record as making of it:
/// `tests/corpus/expected/rust-zip.txt`, which that backend's own tests hold it to.
#[test]
fn every_zip_of_the_corpus_ends_in_rows_that_match_its_expected_listing() {
    let expected = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/corpus/expected/rust-zip.txt")).unwrap();
    let mut archives: Vec<(&str, Vec<ExpectedEntry>)> = Vec::new();
    for line in expected.lines() {
        if line.starts_with("zip/") {
            archives.push((line, Vec::new()));
        } else if let Some((ordinal, rest)) = line.strip_prefix("  ").and_then(|line| line.split_once(" \"")).filter(|(n, _)| n.parse::<u64>().is_ok()) {
            let (path, _) = unescaped(rest);
            archives.last_mut().unwrap().1.push(ExpectedEntry { ordinal: ordinal.parse().unwrap(), path, ..Default::default() });
        } else if let Some(entry) = archives.last_mut().and_then(|(_, entries)| entries.last_mut()) {
            entry.read(line);
        }
    }
    assert!(archives.len() > 30, "{} archives", archives.len());

    let mut seen = 0;
    for (archive, entries) in archives.iter().filter(|(_, entries)| !entries.is_empty()) {
        let mut window = Window::new(EntryPresentation::new(FACTS), Duration::ZERO);
        window.send(entries.iter().map(ExpectedEntry::record).collect());
        window.until("its rows", |_, shown| shown.child_count(None) as usize == entries.len());
        window.select(None, 0..entries.len() as u32);
        let resolved = window.resolved();
        assert_eq!(resolved, entries.iter().map(|entry| EntryRef { ordinal: entry.ordinal, check: entry.record().check }).collect::<Vec<_>>(), "{archive}");

        let shown = window.shown();
        let mut rows: Vec<_> = every_entry(&shown)
            .into_iter()
            .map(|entry| (name(&shown, entry), format!("{:?} {:?}", shown.cell(entry, COLUMN_SIZE), shown.cell(entry, COLUMN_MODIFIED))))
            .collect();
        let mut expected: Vec<_> = entries.iter().map(ExpectedEntry::row).collect();
        rows.sort();
        expected.sort();
        assert_eq!(rows, expected, "{archive}");
        assert_eq!(window.diagnostics(), [], "{archive}");
        seen += entries.len();
    }
    assert!(seen > 90, "{seen} entries");
}

#[derive(Debug, Default)]
struct ExpectedEntry {
    ordinal: u64,
    path: String,
    kind: String,
    size: u64,
    modified: Option<(i64, u32)>,
}

impl ExpectedEntry {
    fn read(&mut self, line: &str) {
        let line = line.trim_start();
        if let Some(modified) = line.strip_prefix("modified ") {
            let time = modified.split([' ', ';']).next().unwrap();
            self.modified = time.split_once('.').map(|(seconds, nanos)| (seconds.parse().unwrap(), nanos.parse().unwrap()));
        } else if let Some((kind, rest)) = line.split_once("; size ") {
            self.kind = kind.split([' ', '(']).next().unwrap().to_owned();
            self.size = rest.split(' ').next().unwrap().parse().unwrap();
        }
    }

    fn record(&self) -> EntryRecord {
        let mut record = entry_record(self.ordinal, &self.path);
        let kind = |kind| ArchiveReported::Reported(kind);
        record.metadata.kind = match &*self.kind {
            "File" => kind(EntryKind::File),
            "Directory" => kind(EntryKind::Directory),
            "Symlink" => kind(EntryKind::Symlink { target: record.metadata.path.clone() }),
            "Special" => kind(EntryKind::Special(diogenes_archive_model::EntrySpecialKind::Fifo)),
            "?" => ArchiveReported::NotReportedByBackend,
            other => panic!("{other}"),
        };
        (record.metadata.size, record.check.size) = (ArchiveReported::Reported(self.size), ArchiveReported::Reported(self.size));
        record.metadata.modified = self.modified.map_or(ArchiveReported::NotStored, |(seconds, nanos)| {
            let (precision, zone) = (EntryTimestampPrecision::Nanos, EntryTimestampZone::Utc);
            ArchiveReported::Reported(EntryTimestamp { seconds, nanos, precision, zone })
        });
        record
    }

    fn row(&self) -> (String, String) {
        let size = if self.kind == "Directory" { CellValue::Absent } else { CellValue::ByteCount(self.size) };
        let modified = self.modified.map_or(CellValue::Absent, |(seconds, nanos)| CellValue::Timestamp(JobTimestamp { seconds, nanos }));
        let name = Some(shown_name(&self.path)).filter(|name| !name.is_empty()).unwrap_or(self.path.clone());
        (name, format!("{size:?} {modified:?}"))
    }
}

/// A string as `{:?}` writes it, up to its closing quote, and what follows.
fn unescaped(quoted: &str) -> (String, &str) {
    let mut text = String::new();
    let mut rest = quoted.chars();
    loop {
        match rest.next().expect("a closing quote") {
            '"' => return (text, rest.as_str()),
            '\\' => text.push(match rest.next().unwrap() {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                'u' => {
                    let digits: String = rest.by_ref().skip(1).take_while(|c| *c != '}').collect();
                    char::from_u32(u32::from_str_radix(&digits, 16).unwrap()).unwrap()
                }
                itself => itself,
            }),
            plain => text.push(plain),
        }
    }
}
