//! A search whose finds are laid out in one list: what has a row there, in which order, what a folder's row stands for, and what
//! becomes of folder and selection when somebody goes out of it (0061 sections 2 to 5).

mod common;

use std::time::Duration;

use common::window::*;
use diogenes_store::testing::{ACTION_FOLDERS_FIRST, COLLECTION, COLUMN_NAME, COLUMN_SIZE, entry_record, entry_records};
use diogenes_store::{
    ActionContext, CollectionChange, CollectionSnapshot, EntryId, EntryPresentation, FilterSpec, FirstFind, FoundRowsLayout, Intent, PortableNaturalOrder, SnapshotRow, SortSpec, StoreDiagnostic,
    TextCollation as _,
};
use diogenes_ui_model::SortDirection;

const PATHS: &[&str] = &["readme.txt", "docs/", "docs/a.txt", "docs/deep/", "docs/deep/b.txt", "docs/docs-old.txt", "other/", "other/read me.txt", "other/b.txt", "empty/"];

const NEAREST: FoundRowsLayout = FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsNotSelected };
const TOGETHER: FoundRowsLayout = FoundRowsLayout::InOneList { nearest_first: false, first_find: FirstFind::IsNotSelected };

fn ask_for(window: &Window, text: &str, found_rows: FoundRowsLayout) -> FilterSpec {
    let filter = FilterSpec { text: text.to_owned(), found_rows, ..FilterSpec::default() };
    window.store.dispatch(Intent::FilterEdited { document: window.document, collection: COLLECTION, filter: filter.clone() });
    filter
}

fn search(window: &mut Window, text: &str, found_rows: FoundRowsLayout) {
    let filter = ask_for(window, text, found_rows);
    window.until("the finds", |_, shown| *shown.filter() == filter);
}

fn go_to(window: &Window, parent: Option<EntryId>) {
    window.store.dispatch(Intent::LocationRequested { document: window.document, collection: COLLECTION, parent });
}

fn is_in(window: &Window) -> Option<EntryId> {
    window.store.with(|store| store.view().current_folder(window.document, COLLECTION))
}

fn path_of(shown: &CollectionSnapshot, entry: EntryId) -> String {
    let way: Vec<_> = std::iter::successors(Some(entry), |inside| shown.folder_of(*inside)).map(|entry| name(shown, entry)).collect();
    way.into_iter().rev().collect::<Vec<_>>().join("/")
}

/// The paths of the rows, in their order.
fn finds(window: &Window) -> Vec<String> {
    let shown = window.shown();
    children(&shown, None).into_iter().map(|entry| path_of(&shown, entry)).collect()
}

/// Wherever it is, shown or not.
fn entry_at(window: &Window, path: &str) -> EntryId {
    let shown = window.shown();
    (0..u32::MAX).map(EntryId::new).find(|entry| path_of(&shown, *entry) == path).unwrap()
}

fn listing(paths: &[&str]) -> Window {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(records(paths));
    window
}

fn ordinals(window: &Window) -> Vec<u64> {
    window.resolved().iter().map(|entry| entry.ordinal).collect()
}

#[test]
fn only_what_was_found_itself_has_a_row() {
    let mut window = listing(PATHS);
    for (text, expected) in [
        ("b.txt", &["docs/deep/b.txt", "other/b.txt"][..]),
        // The folder, and not each thing in it; but what has the text in its own name as well.
        ("docs", &["docs", "docs/docs-old.txt"]),
        // The "/" before a name is a letter of it, so one more leads into the folder.
        ("docs/", &["docs/a.txt", "docs/deep", "docs/docs-old.txt"]),
        ("deep/b", &["docs/deep/b.txt"]),
        ("s/d", &["docs/deep", "docs/docs-old.txt"]),
        // No folder is on the way, and one with nothing in it is found by its name and by nothing after it.
        ("empty", &["empty"]),
        ("empty/", &[]),
        ("read", &["other/read me.txt", "readme.txt"]),
        ("nothing is called this", &[]),
    ] {
        search(&mut window, text, TOGETHER);
        let mut found = finds(&window);
        found.sort();
        assert_eq!(found, expected, "{text:?}");
        let shown = window.shown();
        assert_eq!(shown.nearest_rows(), None);
        for (row, entry) in children(&shown, None).into_iter().enumerate() {
            assert_eq!(shown.locate(entry), Some((None, SnapshotRow::new(row as u32))), "it is under the root, whatever it is in");
            assert_eq!(shown.child_count(Some(entry)), 0);
        }
    }
    search(&mut window, "docs", TOGETHER);
    let (shown, docs, a) = (window.shown(), entry_at(&window, "docs"), entry_at(&window, "docs/a.txt"));
    assert!(shown.is_expandable(docs), "one can go into it");
    assert_eq!((shown.locate(a), shown.folder_of(a)), (None, Some(docs)), "what is in a found folder has no row, and is where it is");
    // Nothing is looked for: the layout does nothing.
    search(&mut window, "", NEAREST);
    assert_eq!(tree(&window.shown(), None), "docs[a.txt deep[b.txt] docs-old.txt] empty[] other[b.txt read me.txt] readme.txt");
    assert_eq!(window.diagnostics(), []);
}

#[test]
fn what_is_below_the_folder_one_is_in_comes_first() {
    let mut window = listing(PATHS);
    search(&mut window, "txt", NEAREST);
    let at_the_top = ["docs/a.txt", "docs/deep/b.txt", "other/b.txt", "docs/docs-old.txt", "other/read me.txt", "readme.txt"];
    assert_eq!((finds(&window), window.shown().nearest_rows()), (at_the_top.map(str::to_owned).to_vec(), None), "everything is near, and names are in one order");

    let docs = entry_at(&window, "docs");
    search(&mut window, "", NEAREST);
    go_to(&window, Some(docs));
    for (text, near, expected) in [
        ("txt", 3, &["docs/a.txt", "docs/deep/b.txt", "docs/docs-old.txt", "other/b.txt", "other/read me.txt", "readme.txt"][..]),
        // A folder is not in itself.
        ("docs", 1, &["docs/docs-old.txt", "docs"]),
        ("read", 0, &["other/read me.txt", "readme.txt"]),
        ("a.t", 1, &["docs/a.txt"]),
        // Folders are among the others, although they are asked to come first.
        ("d", 2, &["docs/deep", "docs/docs-old.txt", "docs", "other/read me.txt", "readme.txt"]),
    ] {
        search(&mut window, text, NEAREST);
        assert_eq!((finds(&window), window.shown().nearest_rows()), (expected.iter().map(|path| (*path).to_owned()).collect(), Some(near)), "{text:?}");
        assert_eq!(is_in(&window), Some(docs), "it is never left");
    }
    window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!(finds(&window), ["docs/docs-old.txt", "docs/deep", "readme.txt", "other/read me.txt", "docs"], "each part as the list is sorted");
    assert_eq!(window.transitions().last().unwrap().change, CollectionChange::Permuted);
    let before = finds(&window);
    window.store.dispatch(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() });
    window.store.run_turn(&mut window.sink);
    let filter = ask_for(&window, "de", NEAREST);
    window.until("the next letter", |_, shown| *shown.filter() == filter);
    search(&mut window, "d", NEAREST);
    assert_eq!(finds(&window), before, "whether folders are to come first makes no difference");

    search(&mut window, "d", TOGETHER);
    assert_eq!(window.shown().nearest_rows(), None);
    assert_eq!(window.diagnostics(), []);
}

/// A row of one list is under the root, and in folders it is under its own: nothing smaller is true. From letter to letter
/// it is what it is everywhere.
#[test]
fn into_the_list_and_out_of_it_nothing_is_claimed() {
    let mut window = listing(PATHS);
    let change = |window: &Window| window.transitions().last().unwrap().change.clone();
    search(&mut window, "t", TOGETHER);
    assert_eq!(change(&window), CollectionChange::Rebuilt);
    search(&mut window, "tx", TOGETHER);
    assert!(matches!(change(&window), CollectionChange::Spliced(splices) if splices.len() == 1 && splices[0].parent.is_none()));
    search(&mut window, "txt", TOGETHER);
    assert_eq!(change(&window), CollectionChange::CellsChanged(vec![]));
    search(&mut window, "", TOGETHER);
    assert_eq!(change(&window), CollectionChange::Rebuilt);
}

/// W1 of `docs/research/m3-gnome-looked-at.md`: a folder that was found was extracted with a part of what is in it.
#[test]
fn a_found_folder_is_the_whole_folder_and_each_entry_comes_once() {
    let mut window = listing(PATHS);
    search(&mut window, "docs", NEAREST);
    let row = window.shown().locate(entry_at(&window, "docs")).unwrap().1.get();
    window.select(None, row..row + 1);
    assert_eq!(ordinals(&window), [1, 2, 3, 4, 5]);
    // With something in it that was found too.
    window.select(None, 0..2);
    assert_eq!(ordinals(&window), [1, 2, 3, 4, 5]);
    // On the way to a find no folder has a row, so none is taken.
    search(&mut window, "b.txt", NEAREST);
    window.select(None, 0..2);
    assert_eq!(ordinals(&window), [4, 8]);
    // Side by side a folder's row is that entry and no more, searched or not.
    let mut flat = Window::new(EntryPresentation::new(FACTS), Duration::ZERO);
    flat.list(records(PATHS));
    search(&mut flat, "empty", TOGETHER);
    flat.select(None, 0..1);
    assert_eq!(ordinals(&flat), [9]);
}

#[test]
fn of_the_selection_what_is_in_the_folder_one_was_in_outlives_the_search() {
    let mut window = listing(PATHS);
    let docs = entry_at(&window, "docs");
    go_to(&window, Some(docs));
    search(&mut window, "txt", NEAREST);
    window.select(None, 0..6);
    let turns = window.sink.turns.len();
    search(&mut window, "", NEAREST);
    assert_eq!((is_in(&window), window.selected()), (Some(docs), vec!["a.txt".to_owned(), "docs-old.txt".to_owned()]), "not `b.txt`, which is deeper");
    assert!(window.sink.turns[turns..].iter().any(|turn| !turn.transitions.is_empty() && turn.selections_set_by_store == [(window.document, COLLECTION)]));
    // The worker projected all six. Its next word must not bring them back.
    window.send(vec![entry_record(10, "docs/new.txt")]);
    window.until("one more", |_, shown| every_entry(shown).iter().any(|entry| name(shown, *entry) == "new.txt"));
    assert_eq!(window.selected(), ["a.txt", "docs-old.txt"]);
    assert_eq!(window.diagnostics(), []);
}

/// Nobody ever stands in a folder that is narrowed without a sign of it (N1).
#[test]
fn to_go_anywhere_ends_the_search_and_is_shown_in_one_step() {
    let mut window = listing(PATHS);
    let (docs, deep) = (entry_at(&window, "docs"), entry_at(&window, "docs/deep"));
    let filter = |window: &Window| window.store.with(|store| store.view().filter_requested(window.document, COLLECTION).unwrap().text.clone());
    go_to(&window, Some(docs));

    for (parent, kept) in [(Some(deep), &[][..]), (None, &[]), (Some(docs), &["a.txt"])] {
        go_to(&window, Some(docs));
        window.store.run_turn(&mut window.sink);
        search(&mut window, "t", NEAREST);
        let row = window.shown().locate(entry_at(&window, "docs/a.txt")).unwrap().1.get();
        window.select(None, row..row + 1);
        let shown = window.shown().generation();
        go_to(&window, parent);
        assert_eq!((filter(&window), is_in(&window), window.shown().generation()), (String::new(), Some(docs), shown), "the finds stay until the rest is there");
        let turns = window.sink.turns.len();
        window.until("the folder", |_, shown| !shown.filter().narrows());
        assert_eq!((is_in(&window), window.selected()), (parent, kept.iter().map(|name| (*name).to_owned()).collect()));
        assert_eq!(window.sink.turns[turns..].iter().filter(|turn| !turn.transitions.is_empty()).count(), 1);
        assert_eq!(every_entry(&window.shown()).len(), PATHS.len(), "all of it");
    }

    // Before the finds have come it is the same.
    go_to(&window, Some(docs));
    ask_for(&window, "b.txt", NEAREST);
    go_to(&window, Some(deep));
    window.until("the folder", |view, shown| !shown.filter().narrows() && view.current_folder(window_document(view), COLLECTION) == Some(deep));
    // A search in folders hides nothing without a sign: it goes on.
    window.filter("b.txt");
    go_to(&window, Some(docs));
    assert_eq!((filter(&window).as_str(), is_in(&window)), ("b.txt", Some(docs)));
    assert_eq!(window.diagnostics(), []);
}

fn window_document(view: diogenes_store::StoreView<'_>) -> diogenes_store::DocumentId {
    view.document_at(&common::file("/a.zip")).unwrap()
}

#[test]
fn another_letter_or_another_place_takes_back_where_one_was_going() {
    let mut window = listing(PATHS);
    let (docs, deep) = (entry_at(&window, "docs"), entry_at(&window, "docs/deep"));
    search(&mut window, "b", NEAREST);
    go_to(&window, Some(docs));
    search(&mut window, "b.", NEAREST);
    search(&mut window, "", NEAREST);
    assert_eq!(is_in(&window), None, "somebody who typed on has not gone");

    search(&mut window, "b", NEAREST);
    go_to(&window, Some(docs));
    go_to(&window, Some(deep));
    // What an entry says that is emptied because the filter is: nothing new.
    ask_for(&window, "", NEAREST);
    window.until("the place", |_, shown| !shown.filter().narrows());
    assert_eq!(is_in(&window), Some(deep));
    assert_eq!(window.diagnostics(), []);
}

#[test]
fn a_find_can_be_shown_where_it_is() {
    let mut window = listing(PATHS);
    let show = |window: &Window, entry| window.store.dispatch(Intent::FoundEntryShownInFolder { document: window.document, collection: COLLECTION, entry });
    let (docs, deep, b) = (entry_at(&window, "docs"), entry_at(&window, "docs/deep"), entry_at(&window, "docs/deep/b.txt"));
    for text in ["b.txt", "deep"] {
        search(&mut window, text, NEAREST);
        window.select(None, 0..1);
        let (entry, folder, called) = if text == "deep" { (deep, docs, "deep") } else { (b, deep, "b.txt") };
        show(&window, entry);
        window.until("its folder", |_, shown| !shown.filter().narrows());
        assert_eq!((is_in(&window), window.selected()), (Some(folder), vec![called.to_owned()]), "a folder is selected, and not gone into");
    }
    // Without a search at once; and out of one in folders too, which could hide it.
    show(&window, entry_at(&window, "readme.txt"));
    assert_eq!((is_in(&window), window.selected()), (None, vec!["readme.txt".to_owned()]));
    window.filter("readme");
    show(&window, b);
    window.until("its folder", |_, shown| !shown.filter().narrows());
    assert_eq!((is_in(&window), window.selected()), (Some(deep), vec!["b.txt".to_owned()]));
    assert_eq!(window.diagnostics(), []);
    show(&window, EntryId::new(4_000));
    assert!(matches!(&window.diagnostics()[..], [StoreDiagnostic::NoSuchEntry { .. }]), "{:?}", window.diagnostics());
}

/// The archive is read again while somebody searches in one of its folders: the folder is not there any more, so nothing is near.
#[test]
fn a_folder_of_another_listing_is_near_nothing() {
    let mut window = listing(PATHS);
    go_to(&window, Some(entry_at(&window, "docs")));
    search(&mut window, "b.txt", NEAREST);
    assert_eq!(window.shown().nearest_rows(), Some(1));
    window.read_again();
    window.send(records(&["b.txt", "docs/b.txt"]));
    window.until("the other listing", |_, shown| shown.nearest_rows().is_none());
    assert_eq!((finds(&window), window.shown().nearest_rows(), is_in(&window)), (vec!["b.txt".to_owned(), "docs/b.txt".to_owned()], None, None));
    assert_eq!(window.diagnostics(), []);
}

/// The names of a listing are kept in order for the next letter. Those of another listing are other names, also if there are as many.
#[test]
fn the_names_of_another_listing_are_put_in_order_anew() {
    let mut window = listing(&["c1", "b1", "a1"]);
    search(&mut window, "1", TOGETHER);
    assert_eq!(finds(&window), ["a1", "b1", "c1"]);
    window.read_again();
    window.send(records(&["x1", "y1", "z1"]));
    window.until("the other listing", |_, shown| children(shown, None).iter().any(|entry| name(shown, *entry) == "z1"));
    assert_eq!(finds(&window), ["x1", "y1", "z1"]);
}

/// Everything at once, with whatever the threads make of it, against somebody who looks at every path: what is found itself, in
/// which order, how many are near, and that with what is in them they are what the text finds.
#[test]
fn whatever_is_asked_while_a_listing_arrives_the_list_is_right_in_the_end() {
    let mut chance = 23_u32;
    let mut one_of = move |many: u32| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 16) % many
    };
    let parts = ["a", "ab", "b", "aba", "x y", "10", "9"];
    let texts = ["", "a", "ab", "b/a", "/", "9", "0/", "b/", "zz", "aba", "ab/ab", "a/a", "/a"];
    let mut divided = 0;
    for round in 0..80 {
        let mut window = Window::new(in_folders(), Duration::from_millis(u64::from(one_of(2))));
        let begun = window.shown();
        let mut paths = Vec::new();
        let mut asked = (String::new(), TOGETHER);
        let mut sort = SortSpec { column: COLUMN_NAME, direction: SortDirection::Ascending };
        for _ in 0..8 {
            let batch: Vec<_> = (0..one_of(30))
                .map(|_| {
                    let path = (0..=one_of(4)).map(|_| parts[one_of(parts.len() as u32) as usize]).collect::<Vec<_>>().join("/") + if one_of(3) == 0 { "/" } else { "" };
                    paths.push(path.clone());
                    entry_record(paths.len() as u64 - 1, &path)
                })
                .collect();
            window.send(batch);
            for _ in 0..one_of(4) {
                match one_of(5) {
                    0 | 1 => asked = (texts[one_of(texts.len() as u32) as usize].to_owned(), [TOGETHER, NEAREST, NEAREST][one_of(3) as usize]),
                    2 => {
                        sort.direction = [SortDirection::Ascending, SortDirection::Descending][one_of(2) as usize];
                        window.store.dispatch(Intent::SortRequested { document: window.document, collection: COLLECTION, sort });
                    }
                    3 => {
                        // Into some folder. It ends the search, and the next one begins there.
                        let shown = window.shown();
                        let folders: Vec<_> = every_entry(&shown).into_iter().filter(|entry| shown.is_expandable(*entry)).collect();
                        if !folders.is_empty() {
                            let folder = folders[one_of(folders.len() as u32) as usize];
                            go_to(&window, Some(folder));
                            window.until("the folder", |view, shown| !shown.filter().is_one_list() && view.current_folder(window_document(view), COLLECTION) == Some(folder));
                        }
                    }
                    _ => window.store.dispatch(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() }),
                }
                ask_for(&window, &asked.0, asked.1);
            }
            window.store.run_turn(&mut window.sink);
        }
        let last = paths.len();
        window.send(vec![entry_record(last as u64, "the last")]);
        paths.push("the last".to_owned());
        ask_for(&window, "", TOGETHER);
        window.until("the listing", |_, shown| !shown.filter().narrows() && every_entry(shown).iter().any(|entry| name(shown, *entry) == "the last"));
        let everything = window.shown();
        let folders: Vec<_> = every_entry(&everything).into_iter().filter(|entry| everything.child_count(Some(*entry)) > 0).collect();
        if round % 4 != 0 {
            go_to(&window, Some(folders[one_of(folders.len() as u32) as usize]));
            asked.1 = if round % 4 == 1 { asked.1 } else { NEAREST };
        }
        let folder = is_in(&window);
        search(&mut window, &asked.0, asked.1);
        let shown = window.shown();
        let shown_end = assert_transitions_hold(begun, &window.transitions());
        assert_eq!(shown_end.generation(), shown.generation());
        if !shown.filter().is_one_list() {
            continue;
        }

        let text = &asked.0;
        let near = folder.filter(|_| asked.1 == NEAREST);
        let is_near = |entry: &EntryId| near.is_none_or(|folder| std::iter::successors(shown.folder_of(*entry), |inside| shown.folder_of(*inside)).any(|inside| inside == folder));
        let mut expected: Vec<_> = every_entry(&everything)
            .into_iter()
            .filter(|entry| {
                let path = path_of(&everything, *entry);
                let own = path.len() - name(&everything, *entry).len();
                // Where a match ends, and where the own part begins, with the "/" before it.
                (0..path.len()).any(|at| path[at..].starts_with(&**text) && at + text.len() > own.saturating_sub(1))
            })
            .collect();
        let key = |entry: &EntryId| {
            let mut key = Vec::new();
            PortableNaturalOrder.sort_key(&name(&everything, *entry), &mut key);
            (key, name(&everything, *entry), *entry)
        };
        expected.sort_by_cached_key(key);
        if sort.direction == SortDirection::Descending {
            expected.reverse();
        }
        expected.sort_by_key(|entry| !is_near(entry));
        assert_eq!(children(&shown, None), expected, "round {round}: {text:?} from {folder:?}");
        assert_eq!(shown.nearest_rows(), near.map(|_| expected.iter().filter(|entry| is_near(entry)).count() as u32));
        divided += usize::from(shown.nearest_rows().is_some_and(|rows| rows > 0 && (rows as usize) < expected.len()));

        window.select(None, 0..expected.len() as u32);
        let listed_twice = |ordinal: usize| paths[..ordinal].contains(&paths[ordinal]) || paths[ordinal + 1..].contains(&paths[ordinal]);
        let taken = ordinals(&window);
        for (ordinal, path) in paths.iter().enumerate().filter(|(ordinal, _)| !listed_twice(*ordinal)) {
            let is_found = path.strip_suffix('/').unwrap_or(path).contains(&**text);
            assert_eq!(taken.contains(&(ordinal as u64)), is_found, "round {round}: {path:?} by {text:?}");
        }
        assert_eq!(window.diagnostics(), []);
    }
    assert!(divided > 10, "{divided}");
}

/// The first letters of a search find nearly everything, and what comes of them must be what sorting the finds alone would give.
#[test]
fn many_finds_and_few_are_in_the_same_order() {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    window.list(entry_records(0..4_000));
    search(&mut window, "some", TOGETHER);
    let many = children(&window.shown(), None);
    assert_eq!(many.len(), 4_000);
    search(&mut window, "99", TOGETHER);
    let few = children(&window.shown(), None);
    assert!(few.len() < 1_000 && !few.is_empty());
    let shown = window.shown();
    assert_eq!(few, many.into_iter().filter(|entry| shown.locate(*entry).is_some()).collect::<Vec<_>>());
    window.sort(COLUMN_SIZE, SortDirection::Descending);
    assert_eq!(children(&window.shown(), None).len(), few.len());
}
