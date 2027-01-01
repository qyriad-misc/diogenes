//! A folder that a search in folders shows because a find is in it: what it stands for, and how much of it is shown (0061 section 7 and
//! its amendments 1 to 7; 0003 no. 76).

mod common;

use std::time::Duration;

use common::window::*;
use diogenes_job_proto::JobEvent;
use diogenes_store::job::JobUnlistedFolderLimit;
use diogenes_store::testing::{COLLECTION, COLUMN_SIZE, entry_record};
use diogenes_store::{CollectionChange, CollectionSnapshot, EntryId, EntryPresentation, FilterSpec, FirstFind, FolderOnTheWay, FoundRowsLayout, Intent, Message, ShownPart, SnapshotRow, StoreTuning};
use diogenes_ui_model::SortDirection;

const WHOLE: FoundRowsLayout = FoundRowsLayout::InTheirFolders { a_folder_on_the_way: FolderOnTheWay::IsTheWholeFolder };
const AS_SHOWN: FoundRowsLayout = FoundRowsLayout::InTheirFolders { a_folder_on_the_way: FolderOnTheWay::IsWhatIsShownOfIt };

/// The archive that Ark was asked about (`docs/research/kde-idiom-rules.md`, "What Ark extracts of a folder that a search shows").
const ARKS: &[&str] = &["docs/a.txt", "docs/deep/b.txt", "other/c.txt"];

fn ask_for(window: &Window, text: &str, found_rows: FoundRowsLayout) -> FilterSpec {
    let filter = FilterSpec { text: text.to_owned(), found_rows, ..FilterSpec::default() };
    window.store.dispatch(Intent::FilterEdited { document: window.document, collection: COLLECTION, filter: filter.clone() });
    filter
}

fn search(window: &mut Window, text: &str, found_rows: FoundRowsLayout) {
    let filter = ask_for(window, text, found_rows);
    window.until("the finds", |_, shown| *shown.filter() == filter);
}

fn listed(paths: &[&str]) -> Window {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(paths));
    window
}

fn find(shown: &CollectionSnapshot, path: &str) -> EntryId {
    path.split('/').fold(None, |parent, part| children(shown, parent).into_iter().find(|entry| name(shown, *entry) == part)).unwrap_or_else(|| panic!("{path} has no row"))
}

/// Selects these alone, and says which a job is given.
fn taken(window: &Window, paths: &[&str], selected: &[&str]) -> Vec<String> {
    let shown = window.shown();
    let whole_rows = [(None, 0..0)].into_iter().chain(selected.iter().map(|path| {
        let (parent, row) = shown.locate(find(&shown, path)).unwrap();
        (parent, row.get()..row.get() + 1)
    }));
    let edit = diogenes_store::SelectionEdit::ReplaceAll(Default::default());
    window.store.dispatch(Intent::SelectionEdited { document: window.document, collection: COLLECTION, generation: shown.generation(), edit });
    whole_rows.for_each(|(parent, rows)| window.select(parent, rows));
    window.resolved().iter().map(|entry| paths[entry.ordinal as usize].to_owned()).collect()
}

fn part(window: &Window, path: &str) -> Option<(u32, u32)> {
    let shown = window.shown();
    shown.shown_part_of(find(&shown, path)).map(|ShownPart { files, of }| (files, of))
}

#[test]
fn a_whole_folder_is_what_ark_takes_of_it() {
    let mut window = listed(ARKS);
    search(&mut window, "b.txt", WHOLE);
    assert_eq!(tree(&window.shown(), None), "docs[deep[b.txt]]");
    let (both, found) = (["docs/a.txt", "docs/deep/b.txt"], ["docs/deep/b.txt"]);
    assert_eq!(taken(&window, ARKS, &["docs"]), both);
    assert_eq!(taken(&window, ARKS, &["docs/deep/b.txt"]), found, "the file, and not the folder that it is in");
    assert_eq!(taken(&window, ARKS, &["docs/deep"]), found);
    assert_eq!(taken(&window, ARKS, &["docs", "docs/deep", "docs/deep/b.txt"]), both, "everything that has a row: each once, and nothing of `other`");

    search(&mut window, "b.txt", AS_SHOWN);
    assert_eq!(taken(&window, ARKS, &["docs"]), found, "what is seen in it (0003 D6.3)");
    search(&mut window, "", WHOLE);
    assert_eq!(taken(&window, ARKS, &["docs"]), both);
}

#[test]
fn a_folder_says_how_many_of_its_files_are_shown() {
    let paths = &["docs/a.txt", "docs/deep/b.txt", "docs/deep/", "docs/deep/empty/", "other/c.txt", "lib/b.txt", "x/y/only/", "x/note"];
    let mut window = listed(paths);
    for path in ["docs", "docs/deep", "other"] {
        assert_eq!(part(&window, path), None, "nothing is looked for");
    }
    for found_rows in [WHOLE, AS_SHOWN] {
        search(&mut window, "b.txt", found_rows);
        assert_eq!(part(&window, "docs"), Some((1, 2)), "at any depth, and no folder is a file");
        assert_eq!(part(&window, "docs/deep"), None, "no file of it is hidden");
        assert_eq!((part(&window, "lib"), part(&window, "lib/b.txt")), (None, None));
        search(&mut window, "docs", found_rows);
        assert_eq!(part(&window, "docs"), None, "what was found itself has everything in it");
        search(&mut window, "only", found_rows);
        assert_eq!((part(&window, "x"), part(&window, "x/y")), (Some((0, 1)), None), "a folder was found in it, and no file");
    }
    let hidden = find(&window.shown(), "x");
    search(&mut window, "c.txt", WHOLE);
    assert_eq!(window.shown().shown_part_of(hidden), None, "it has no row to say it on");

    search(&mut window, "b.txt", FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsNotSelected });
    assert!(children(&window.shown(), None).iter().all(|entry| window.shown().shown_part_of(*entry).is_none()), "nothing there is on the way");
    let mut side_by_side = Window::new(EntryPresentation::new(FACTS), Duration::ZERO);
    side_by_side.list(records(&["docs/", "docs/a.txt", "docs/b.txt"]));
    search(&mut side_by_side, "b.txt", WHOLE);
    assert!(every_entry(&side_by_side.shown()).iter().all(|entry| side_by_side.shown().shown_part_of(*entry).is_none()));
}

/// Against counting by hand, in a tree of any shape and with the folders listed anywhere.
#[test]
fn the_count_is_that_of_who_walks_through_both_lists() {
    let mut chance = 7_u32;
    let mut one_of = |many: u32| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 16) % many
    };
    let mut partly = 0;
    for _ in 0..200 {
        let mut paths: Vec<String> = (0..20).map(|_| (0..=one_of(4)).map(|_| ["a", "b", "c", "ab"][one_of(4) as usize]).collect::<Vec<_>>().join("/") + ["", "", "/"][one_of(3) as usize]).collect();
        paths.sort();
        paths.dedup_by(|one, other| one.trim_end_matches('/') == other.trim_end_matches('/'));
        let mut window = Window::new(in_folders(), Duration::ZERO);
        window.list(paths.iter().enumerate().map(|(ordinal, path)| entry_record(ordinal as u64, path)).collect());
        let whole = window.shown();
        fn files(shown: &CollectionSnapshot, entry: EntryId) -> u32 {
            if shown.is_expandable(entry) { children(shown, Some(entry)).into_iter().map(|inside| files(shown, inside)).sum() } else { 1 }
        }
        for text in ["a", "b/a", "ab/c"] {
            search(&mut window, text, WHOLE);
            let shown = window.shown();
            for folder in every_entry(&shown).into_iter().filter(|entry| shown.is_expandable(*entry)) {
                let expected = ShownPart { files: files(&shown, folder), of: files(&whole, folder) };
                assert_eq!(shown.shown_part_of(folder), Some(expected).filter(|part| part.files < part.of), "{text:?} in {paths:?}");
                partly += usize::from(expected.files < expected.of);
            }
        }
    }
    assert!(partly > 200, "{partly}");
}

/// What is hidden has no row, so no splice tells of it: the folder has to be told of by itself. Each step is held to all that a row
/// says, and that is in it (`says`).
#[test]
fn a_hidden_file_that_is_listed_later_is_counted_and_the_change_says_so() {
    let mut window = listed(&["docs/a.txt", "docs/deep/b.txt"]);
    search(&mut window, "b.txt", WHOLE);
    let begun = window.shown();
    window.sink.turns.clear();

    window.send(vec![entry_record(2, "docs/deep/late.txt")]);
    let deep = find(&begun, "docs/deep");
    window.until("the file", |_, shown| shown.shown_part_of(deep).is_some());
    assert_eq!((part(&window, "docs"), part(&window, "docs/deep")), (Some((1, 3)), Some((1, 2))));
    let transitions = window.transitions();
    let CollectionChange::CellsChanged(spans) = &transitions.last().unwrap().change else { panic!("{transitions:?}") };
    assert_eq!(spans.iter().map(|span| (span.parent, span.rows.clone())).collect::<Vec<_>>(), [
        (None, SnapshotRow::new(0)..SnapshotRow::new(1)),
        (Some(find(&begun, "docs")), SnapshotRow::new(0)..SnapshotRow::new(1)),
    ]);
    assert_transitions_hold(begun, &transitions);

    // Every file of it is shown, and then no more. The folders stay: they are in no splice.
    let begun = window.shown();
    window.sink.turns.clear();
    search(&mut window, "txt", WHOLE);
    assert_eq!((part(&window, "docs"), part(&window, "docs/deep")), (None, None));
    let transitions = window.transitions();
    let CollectionChange::Spliced(splices) = &transitions.last().unwrap().change else { panic!("{transitions:?}") };
    assert!(splices.iter().all(|splice| splice.removed == 0), "{splices:?}");
    assert_transitions_hold(begun, &transitions);
}

/// A folder past the limit has no row, or is listed after what is in it. What its path leads to is taken, and nothing is counted.
#[test]
fn an_archive_with_folders_that_get_no_row_counts_nothing_and_has_whole_folders() {
    let paths = &["in/a/one", "in/b/two", "in/b/", "in/", "out"];
    let limit = JobUnlistedFolderLimit::AtMost { always: 1, for_each_entry: 0 };
    let mut window = Window::tuned(in_folders(), StoreTuning { listing_cadence: Duration::ZERO, unlisted_folder_rows: limit, ..Default::default() });
    window.store.inbox().post(Message::JobEvent { job: window.job(), event: JobEvent::Entries(records(paths)) });
    window.until("the listing", |_, shown| every_entry(shown).iter().any(|entry| name(shown, *entry) == "out"));
    search(&mut window, "two", WHOLE);
    let shown = window.shown();
    assert!(every_entry(&shown).iter().all(|entry| shown.shown_part_of(*entry).is_none()));
    let folder = children(&shown, None).into_iter().find(|entry| name(&shown, *entry) == "in").expect("it is listed");
    let row = shown.locate(folder).unwrap().1.get();
    window.select(None, row..row + 1);
    assert_eq!(window.resolved().iter().map(|entry| entry.ordinal).collect::<Vec<_>>(), [0, 1, 2, 3], "also what has its row elsewhere, and what the search hides");
}

/// The words stand in the column of the size, and a folder has no size.
#[test]
fn how_much_is_shown_of_a_folder_is_not_sorted_by() {
    let paths = &["b/found", "a/found", "a/hidden", "a/hidden too", "c/found", "c/hidden"];
    let mut window = listed(paths);
    search(&mut window, "found", WHOLE);
    for direction in [SortDirection::Ascending, SortDirection::Descending] {
        window.sort(COLUMN_SIZE, direction);
        assert_eq!(tree(&window.shown(), None), "a[found] b[found] c[found]", "{direction:?}");
    }
    assert_eq!([part(&window, "a"), part(&window, "b"), part(&window, "c")], [Some((1, 3)), None, Some((1, 2))]);
}
