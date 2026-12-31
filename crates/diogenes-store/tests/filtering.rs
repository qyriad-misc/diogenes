//! A text that narrows a list: what it leaves, what is claimed of the change, and what becomes of the
//! selection (0002 D5; 0003 D6.3, D7.2; 0035 section 4).

mod common;

use std::time::{Duration, Instant};

use common::window::*;
use diogenes_store::testing::{ACTION_FOLDERS_FIRST, COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_SIZE, entry_record, entry_records, job_has_compared, job_has_listed};
use diogenes_store::{ActionContext, CollectionChange, EntryId, EntryPresentation, FilterSpec, Intent, SnapshotRow, SortSpec, Splice, StoreDiagnostic, StoreTuning};
use diogenes_ui_model::SortDirection;

const PATHS: &[&str] = &["readme.txt", "docs/", "docs/a.txt", "docs/sub/b.md", "docs/sub/c.txt", "src/docs.rs", "src/main.rs", "Caf\u{e9}/menu.txt"];

#[test]
fn an_entry_is_found_if_its_path_contains_the_text_and_the_way_to_it_is_shown() {
    for (text, in_folders_, side_by_side) in [
        ("", "Café[menu.txt] docs[a.txt sub[b.md c.txt]] readme.txt src[docs.rs main.rs]", "Café/menu.txt docs docs/a.txt docs/sub/b.md docs/sub/c.txt readme.txt src/docs.rs src/main.rs"),
        // Everything in a folder that is found, and of a folder on the way no more than what is found.
        ("docs", "docs[a.txt sub[b.md c.txt]] src[docs.rs]", "docs docs/a.txt docs/sub/b.md docs/sub/c.txt src/docs.rs"),
        ("b.md", "docs[sub[b.md]]", "docs/sub/b.md"),
        ("ub", "docs[sub[b.md c.txt]]", "docs/sub/b.md docs/sub/c.txt"),
        // Over folders, too: it is the path that is searched.
        ("cs/s", "docs[sub[b.md c.txt]]", "docs/sub/b.md docs/sub/c.txt"),
        ("s/", "docs[a.txt sub[b.md c.txt]]", "docs/a.txt docs/sub/b.md docs/sub/c.txt"),
        // Letters are letters: another case is another one, and an accent can be written in two ways.
        ("README", "", ""),
        ("cafe\u{301}/", "", ""),
        ("Cafe\u{301}/", "Café[menu.txt]", "Café/menu.txt"),
        ("*", "", ""),
        // Everything, but for what is not of the list: no path here begins with one.
        ("/", "Café[menu.txt] docs[a.txt sub[b.md c.txt]] src[docs.rs main.rs]", "Café/menu.txt docs/a.txt docs/sub/b.md docs/sub/c.txt src/docs.rs src/main.rs"),
        (" ", "", ""),
    ] {
        for (presentation, expected) in [(in_folders(), in_folders_), (EntryPresentation::new(FACTS), side_by_side)] {
            let mut window = Window::new(presentation, Duration::ZERO);
            window.list(records(PATHS));
            window.filter(text);
            assert_eq!(tree(&window.shown(), None), expected, "{text:?}");
            assert_eq!(window.diagnostics(), []);
        }
    }

    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(PATHS));
    let filter = FilterSpec { text: "CAFÉ/M".to_owned(), ignoring_case: true, ..FilterSpec::default() };
    window.store.dispatch(Intent::FilterEdited { document: window.document, collection: COLLECTION, filter: filter.clone() });
    window.until("the filter", |_, shown| *shown.filter() == filter);
    assert_eq!(tree(&window.shown(), None), "Café[menu.txt]", "where it is asked for, case does not count");
}

#[test]
fn a_filter_splices_a_new_order_beside_it_claims_nothing_and_one_that_changes_nothing_says_so() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(PATHS));
    let last = |window: &Window| window.transitions().last().unwrap().change.clone();
    let root = |at, removed, inserted| Splice { parent: None, at: SnapshotRow::new(at), removed, inserted };

    window.filter("docs");
    let src = window.shown().child_at(None, SnapshotRow::new(1));
    // `Café`, and `readme.txt`; `src` is kept, and loses one of two.
    let CollectionChange::Spliced(mut splices) = last(&window) else { panic!("{:?}", last(&window)) };
    splices.sort_by_key(|splice| splice.parent);
    assert_eq!(splices, [root(0, 3, 1), Splice { parent: Some(src), at: SnapshotRow::new(1), removed: 1, inserted: 0 }]);

    window.filter("ocs");
    assert_eq!(last(&window), CollectionChange::CellsChanged(vec![]), "the same rows, so nothing need be done to a list");

    // Both, before either has come.
    let sort = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending };
    window.store.dispatch(Intent::SortRequested { document: window.document, collection: COLLECTION, sort });
    let filter = window.ask_for("txt");
    window.until("both", |_, shown| *shown.filter() == filter && *shown.sort() == sort);
    // Unless the worker was quick enough to have made the first.
    assert!(matches!(last(&window), CollectionChange::Rebuilt | CollectionChange::Spliced(_)), "{:?}", last(&window));

    window.filter("");
    assert!(matches!(last(&window), CollectionChange::Spliced(_)));
}

/// What cannot be seen is not selected, so nothing is ever done to it (0003 D6.3).
#[test]
fn what_a_filter_hides_leaves_the_selection_and_no_job_is_given_it() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(PATHS));
    window.select(None, 0..4);
    window.filter("docs");
    assert_eq!(window.selected(), ["docs", "src"]);
    // `src` is there for what was found in it: `docs.rs`, and not `main.rs` beside it.
    assert_eq!(window.resolved().iter().map(|entry| entry.ordinal).collect::<Vec<_>>(), [1, 2, 3, 4, 5]);

    window.filter("b.md");
    assert_eq!(window.selected(), ["docs"]);
    assert_eq!(window.resolved().iter().map(|entry| entry.ordinal).collect::<Vec<_>>(), [1, 3], "the folder, which is listed, and what is seen in it");
    window.filter("nothing is called this");
    assert_eq!((window.selected(), window.resolved()), (vec![], vec![]));
    window.filter("");
    assert_eq!(window.selected(), [""; 0], "and does not come back with the rows: nobody has selected them");
}

/// The file was replaced, and is read once more while the list is narrowed: what was found in the last
/// one says nothing about this one, though its entries have the same places.
#[test]
fn a_filter_looks_at_every_entry_of_another_listing() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(&["a", "b", "f/a"]));
    window.filter("a");
    assert_eq!(tree(&window.shown(), None), "a f[a]");
    for (paths, expected) in [(&["b", "xa", "g/b", "h/a"][..], "h[a] xa"), (&["a/b"], "a[b]")] {
        window.read_again();
        window.send(records(paths));
        window.until("the other listing", |_, shown| tree(shown, None) == expected);
    }
}

/// Whoever types while they are in a folder stays there, also at a letter that nothing in it has.
#[test]
fn a_folder_that_a_filter_hides_is_empty_and_is_not_left() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(PATHS));
    let docs = window.shown().child_at(None, SnapshotRow::new(1));
    let sub = window.shown().child_at(Some(docs), SnapshotRow::new(1));
    let go_to = |window: &Window, parent| window.store.dispatch(Intent::LocationRequested { document: window.document, collection: COLLECTION, parent });
    let is_in = |window: &Window| window.store.with(|store| store.view().current_folder(window.document, COLLECTION));

    go_to(&window, Some(sub));
    window.filter("main");
    assert_eq!((is_in(&window), window.shown().child_count(Some(sub))), (Some(sub), 0));
    assert_eq!((window.shown().folder_of(sub), window.shown().folder_of(docs)), (Some(docs), None), "the way up is known");
    go_to(&window, Some(docs));
    assert_eq!(is_in(&window), Some(docs), "and can be gone");
    go_to(&window, Some(sub));
    window.filter("c.t");
    assert_eq!((is_in(&window), tree(&window.shown(), Some(sub))), (Some(sub), "c.txt".to_owned()));
    assert_eq!(window.diagnostics(), []);

    // A file is still no place to be, hidden or not.
    let file = window.shown().child_at(Some(sub), SnapshotRow::new(0));
    window.filter("main");
    go_to(&window, Some(file));
    assert_eq!(is_in(&window), Some(sub));
    assert!(matches!(&window.diagnostics()[..], [StoreDiagnostic::NotAFolderHere { .. }]));
}

/// Everything at once, with whatever the threads make of it: a listing in pieces, texts typed letter by
/// letter, other orders, folders first, doubts. Each change says the truth, and the end is what somebody finds who
/// looks at every path.
#[test]
fn whatever_is_asked_while_a_listing_arrives_each_change_is_true_and_the_end_is_right() {
    let mut chance = 7_u32;
    let mut one_of = move |many: u32| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 16) % many
    };
    let parts = ["a", "ab", "b", "É", "e\u{301}", "x y", "10", "9"];
    let texts = ["", "a", "ab", "b/a", "/", "é", "É", "9", "0/", "b/", "zz", " ", "ab/ab"];
    for round in 0..60 {
        let arrangement = if round % 3 == 0 { EntryPresentation::new(FACTS) } else { in_folders() };
        let is_flat = round % 3 == 0;
        let mut window = Window::new(arrangement, Duration::from_millis(u64::from(one_of(2))));
        let begun = window.shown();
        let mut paths = Vec::new();
        let mut asked = String::new();
        for step in 0..12 {
            for _ in 0..one_of(4) {
                match one_of(5) {
                    0 | 1 => asked = texts[one_of(texts.len() as u32) as usize].to_owned(),
                    2 => window.store.dispatch(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() }),
                    _ => {
                        let column = [COLUMN_NAME, COLUMN_SIZE, COLUMN_MODIFIED][one_of(3) as usize];
                        let direction = [SortDirection::Ascending, SortDirection::Descending][one_of(2) as usize];
                        window.store.dispatch(Intent::SortRequested { document: window.document, collection: COLLECTION, sort: SortSpec { column, direction } });
                    }
                }
                window.ask_for(&asked);
            }
            if step < 6 {
                let batch: Vec<_> = (0..one_of(30))
                    .map(|_| {
                        let path = (0..=one_of(4)).map(|_| parts[one_of(parts.len() as u32) as usize]).collect::<Vec<_>>().join("/") + if one_of(5) == 0 { "/" } else { "" };
                        paths.push(path.clone());
                        entry_record(paths.len() as u64 - 1, &path)
                    })
                    .collect();
                window.send(batch);
            } else if step == 6 {
                window.store.inbox().post(job_has_listed(window.job(), paths.len() as u64));
            } else {
                let some = (0..one_of(5)).map(|_| u64::from(one_of(paths.len() as u32 + 1))).collect::<Vec<_>>();
                window.store.inbox().post(job_has_compared(window.job(), 1, some));
            }
            if one_of(2) == 0 {
                std::thread::sleep(Duration::from_micros(u64::from(one_of(2_000))));
            }
            window.store.run_turn(&mut window.sink);
        }

        // As it is written in the list, in one normal form.
        let normal = |text: &str| text.replace("e\u{301}", "é");
        let found = |path: &&String| normal(path.strip_suffix('/').unwrap_or(path)).contains(&normal(&asked));
        let mut expected: Vec<_> = paths.iter().filter(found).map(|path| normal(path.strip_suffix('/').unwrap_or(path))).collect();
        expected.sort();
        let sort = window.store.with(|store| *store.view().sort_requested(window.document, COLLECTION).unwrap());
        let listed = |shown: &diogenes_store::CollectionSnapshot| {
            // The paths of what the archive has; a folder on the way that it lists is no find.
            let mut all = Vec::new();
            let mut rows: Vec<(String, EntryId)> = children(shown, None).into_iter().map(|entry| (name(shown, entry), entry)).collect();
            while let Some((path, entry)) = rows.pop() {
                rows.extend(children(shown, Some(entry)).into_iter().map(|inside| (format!("{path}/{}", name(shown, inside)), inside)));
                all.push(normal(&path));
            }
            all.retain(|path| path.contains(&normal(&asked)));
            // One row for each entry; those for folders that only a name implies are taken out by the count.
            all.sort();
            all
        };
        window.until("the end of it", |_, shown| *shown.sort() == sort && *shown.filter().text == asked && {
            let listed = listed(shown);
            expected.iter().all(|path| listed.binary_search(path).is_ok()) && (!is_flat || listed == expected)
        });
        // Nothing more is to come: the last word of the workers.
        std::thread::sleep(Duration::from_millis(3));
        window.store.run_turn(&mut window.sink);
        let shown = assert_transitions_hold(begun, &window.transitions());
        assert_eq!(shown.generation(), window.shown().generation());
        for entry in every_entry(&shown).into_iter().filter(|entry| !is_flat && children(&shown, Some(*entry)).is_empty()) {
            let mut path = name(&shown, entry);
            let mut inside = entry;
            while let Some(folder) = shown.folder_of(inside) {
                path = format!("{}/{path}", name(&shown, folder));
                inside = folder;
            }
            assert!(normal(&path).contains(&normal(&asked)), "round {round}: {path:?} was not found by {asked:?}, and nothing is in it that was");
        }
        assert_eq!(window.diagnostics().iter().filter(|said| !matches!(said, StoreDiagnostic::OwnHeaders { .. })).count(), 0, "{:?}", window.diagnostics());
    }
}

/// A word typed quickly over a hundred thousand rows that are still arriving: nobody waits for the letters
/// in between, and at the end every row is right.
#[test]
fn what_is_typed_over_is_not_finished() {
    let mut window = Window::tuned(in_folders(), StoreTuning { listing_cadence: Duration::from_millis(1), ..Default::default() });
    for begin in (0..100_000).step_by(4_000) {
        window.send(entry_records(begin..begin + 4_000));
        for typed in ["s", "so", "som", "some file 00", "some file 0099"] {
            window.ask_for(typed);
        }
        window.store.run_turn(&mut window.sink);
    }
    window.until("the last thousand", |_, shown| shown.child_count(None) == 1 && every_entry(shown).len() == 2 + 1_000);
    let asked = 5 * 25;
    let answered = window.transitions().iter().filter(|transition| !transition.to.filter().text.is_empty()).count();
    assert!(answered < asked, "{answered} of {asked}");
    assert_eq!(window.diagnostics(), []);
}

/// The window is closed while the worker is at it. Nothing comes of that, and nothing is left.
#[test]
fn a_document_that_closes_while_it_is_filtered_leaves_nothing_behind() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(entry_records(0..50_000));
    let snapshot = std::sync::Arc::downgrade(&window.shown());
    window.sink.turns.clear();
    for text in ["1", "2", "3"] {
        window.ask_for(text);
    }
    window.store.dispatch(Intent::CloseRequested { documents: vec![window.document] });
    let began = Instant::now();
    while snapshot.strong_count() > 0 {
        window.store.run_turn(&mut window.sink);
        assert!(window.transitions().is_empty());
        assert!(began.elapsed() < Duration::from_secs(60), "{} still have it", snapshot.strong_count());
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(window.diagnostics(), []);
}
