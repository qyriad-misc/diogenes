//! A search in one list that selects the first thing it finds, so that keys have something to act on: with each text anew, and within one
//! text until somebody selects or deselects (0073 sections 1 and 2).

mod common;

use std::time::Duration;

use common::window::*;
use diogenes_store::testing::{COLLECTION, COLUMN_NAME, entry_record};
use diogenes_store::{CollectionSnapshot, EntryId, FilterSpec, FirstFind, FolderOnTheWay, FoundRowsLayout, Intent, SelectionEdit, SelectionMadeBy, SelectionRevision};
use diogenes_ui_model::SortDirection;

use SelectionMadeBy::{Somebody, TheSearch};

const FIRST: FoundRowsLayout = FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsSelectedUntilSomebodyChooses };

/// As `Window` has them, for a search with this layout.
#[derive(Debug)]
struct Search {
    window: Window,
    found_rows: FoundRowsLayout,
    listed: u64,
}

impl Search {
    fn over(paths: &[&str]) -> Self {
        Self::laid_out(FIRST, paths)
    }

    fn laid_out(found_rows: FoundRowsLayout, paths: &[&str]) -> Self {
        let mut search = Self { window: Window::new(in_folders(), Duration::ZERO), found_rows, listed: 0 };
        search.list(paths);
        search
    }

    /// More of the listing, whether or not the search finds it.
    fn list(&mut self, paths: &[&str]) {
        let known = known(&self.window.shown());
        self.window.send(paths.iter().zip(self.listed..).map(|(path, ordinal)| entry_record(ordinal, path)).collect());
        self.listed += paths.len() as u64;
        self.window.until("the batch", |_, shown| self::known(shown) > known);
    }

    fn ask_for(&self, text: &str) -> FilterSpec {
        let filter = FilterSpec { text: text.to_owned(), found_rows: self.found_rows, ..FilterSpec::default() };
        self.window.store.dispatch(Intent::FilterEdited { document: self.window.document, collection: COLLECTION, filter: filter.clone() });
        filter
    }

    fn type_in(&mut self, text: &str) {
        let filter = self.ask_for(text);
        self.window.until("the finds", |_, shown| *shown.filter() == filter);
    }

    fn rows(&self) -> Vec<String> {
        let shown = self.window.shown();
        children(&shown, None).into_iter().map(|entry| name(&shown, entry)).collect()
    }

    /// What is selected, and who made it.
    fn chosen(&self) -> (Vec<String>, SelectionMadeBy) {
        (self.window.selected(), self.made_by())
    }

    fn made_by(&self) -> SelectionMadeBy {
        self.window.store.with(|store| store.view().collection_selection(self.window.document, COLLECTION).unwrap().made_by)
    }

    fn revision(&self) -> SelectionRevision {
        self.window.store.with(|store| store.view().collection_selection(self.window.document, COLLECTION).unwrap().revision)
    }

    /// In how many turns the store has said that it set the selection.
    fn times_told(&self) -> usize {
        self.window.sink.turns.iter().filter(|turn| !turn.selections_set_by_store.is_empty()).count()
    }

    fn deselect_everything(&self) {
        let generation = self.window.shown().generation();
        self.window.store.dispatch(Intent::SelectionEdited { document: self.window.document, collection: COLLECTION, generation, edit: SelectionEdit::ReplaceAll(Default::default()) });
    }

    fn select_row(&self, called: &str) {
        let row = self.rows().iter().position(|name| name == called).expect("it is shown") as u32;
        self.window.select(None, row..row + 1);
    }
}

/// How many entries there are, shown or not.
fn known(shown: &CollectionSnapshot) -> usize {
    (0..).map(EntryId::new).take_while(|entry| shown.kind(*entry).is_some()).count()
}

fn of(names: &[&str], made_by: SelectionMadeBy) -> (Vec<String>, SelectionMadeBy) {
    (names.iter().map(|name| (*name).to_owned()).collect(), made_by)
}

/// The same text has the same answer, whichever way led to it.
#[test]
fn with_each_text_the_first_row_is_selected_alone() {
    let mut search = Search::over(&["backup", "big", "bin", "zebra"]);
    for (text, first) in [("b", "backup"), ("bi", "big"), ("bin", "bin"), ("bi", "big"), ("b", "backup")] {
        search.type_in(text);
        assert_eq!((&*search.rows()[0], search.chosen()), (first, of(&[first], TheSearch)), "{text:?}");
    }
    assert_eq!(search.window.diagnostics(), []);
}

#[test]
fn the_same_first_row_is_not_selected_once_more_and_nobody_is_told() {
    let mut search = Search::over(&["bin", "other"]);
    search.type_in("b");
    let (revision, told) = (search.revision(), search.times_told());
    for text in ["bi", "bin", "bi"] {
        search.type_in(text);
    }
    search.list(&["bison"]);
    assert_eq!((search.rows().len(), search.chosen()), (2, of(&["bin"], TheSearch)));
    assert_eq!((search.revision(), search.times_told()), (revision, told));
}

/// Whoever chose it, and whenever: before the search as well.
#[test]
fn another_text_takes_the_place_of_what_somebody_chose() {
    let mut search = Search::over(&["a1", "a2", "a3", "a12"]);
    search.select_row("a3");
    assert_eq!(search.made_by(), Somebody);
    search.type_in("a");
    assert_eq!(search.chosen(), of(&["a1"], TheSearch));

    search.deselect_everything();
    search.select_row("a2");
    search.select_row("a12");
    assert_eq!(search.chosen(), of(&["a12", "a2"], Somebody));
    search.type_in("a1");
    assert_eq!((search.rows().len(), search.chosen()), (2, of(&["a1"], TheSearch)), "`a12` is still found, and was chosen for another text");

    // The very first, by somebody: it is the search's with the next text, and nothing else of it is another.
    search.select_row("a1");
    assert_eq!(search.chosen(), of(&["a1"], Somebody));
    let revision = search.revision();
    search.type_in("a");
    assert_eq!((search.chosen(), search.revision()), (of(&["a1"], TheSearch), revision));
    // And it goes on to follow, although the worker was given the selection when it was still somebody's.
    search.list(&["a0"]);
    assert_eq!(search.chosen(), of(&["a0"], TheSearch));
}

#[test]
fn more_of_the_listing_moves_the_search_s_selection_to_the_new_first_row() {
    let mut search = Search::over(&["zeta.txt"]);
    search.type_in("txt");
    assert_eq!(search.chosen(), of(&["zeta.txt"], TheSearch));
    search.list(&["alpha.txt"]);
    assert_eq!((search.rows(), search.chosen()), (vec!["alpha.txt".to_owned(), "zeta.txt".to_owned()], of(&["alpha.txt"], TheSearch)));
    let (revision, told) = (search.revision(), search.times_told());
    search.list(&["omega.txt"]);
    assert_eq!((search.chosen(), search.revision(), search.times_told()), (of(&["alpha.txt"], TheSearch), revision, told));

    search.select_row("omega.txt");
    search.list(&["aaa.txt"]);
    assert_eq!(search.chosen(), of(&["alpha.txt", "omega.txt"], Somebody), "added to the first find, which is theirs now too");
}

#[test]
fn whoever_deselects_everything_has_chosen_that_until_the_next_text() {
    let mut search = Search::over(&["m.txt"]);
    search.type_in("t");
    search.deselect_everything();
    assert_eq!(search.chosen(), of(&[], Somebody));
    search.list(&["a.txt"]);
    search.window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!((search.rows().len(), search.chosen()), (2, of(&[], Somebody)));
    search.type_in("tx");
    assert_eq!(search.chosen(), of(&["m.txt"], TheSearch));
}

#[test]
fn where_nothing_is_found_the_first_that_comes_is_selected() {
    let mut search = Search::over(&["a", "b"]);
    search.select_row("a");
    search.type_in("txt");
    assert_eq!(search.chosen(), of(&[], TheSearch));
    search.list(&["m.txt"]);
    assert_eq!(search.chosen(), of(&["m.txt"], TheSearch));
}

#[test]
fn another_order_moves_the_search_s_selection_and_leaves_somebody_s() {
    let mut search = Search::over(&["a", "ab", "ac"]);
    search.type_in("a");
    search.window.sort(COLUMN_NAME, SortDirection::Descending);
    assert_eq!(search.chosen(), of(&["ac"], TheSearch));
    search.deselect_everything();
    search.select_row("ab");
    search.window.sort(COLUMN_NAME, SortDirection::Ascending);
    assert_eq!(search.chosen(), of(&["ab"], Somebody));
}

#[test]
fn after_the_archive_was_read_again_the_first_find_is_selected_whoever_had_chosen() {
    for chooses in [false, true] {
        let mut search = Search::over(&["a.txt", "b.txt", "c.txt"]);
        search.type_in("txt");
        if chooses {
            search.deselect_everything();
            search.select_row("c.txt");
        }
        search.window.read_again();
        search.listed = 0;
        search.window.send(records(&["y.txt", "x.txt"]));
        search.window.until("the other listing", |_, shown| children(shown, None).len() == 2);
        assert_eq!((search.rows(), search.chosen()), (vec!["x.txt".to_owned(), "y.txt".to_owned()], of(&["x.txt"], TheSearch)), "{chooses}");
        assert_eq!(search.window.diagnostics(), []);
    }
}

#[test]
fn what_stays_after_a_search_is_somebody_s() {
    let mut search = Search::over(&["docs/", "docs/a.txt", "readme.txt"]);
    search.type_in("read");
    search.type_in("");
    assert_eq!(search.chosen(), of(&["readme.txt"], Somebody));
    search.list(&["a first one"]);
    assert_eq!(search.chosen(), of(&["readme.txt"], Somebody));

    // What was found elsewhere cannot be seen there.
    search.type_in("a.txt");
    assert_eq!(search.chosen(), of(&["a.txt"], TheSearch));
    search.type_in("");
    assert_eq!(search.chosen(), of(&[], Somebody));
}

#[test]
fn where_it_is_not_asked_for_a_search_selects_nothing() {
    let in_folders = |a_folder_on_the_way| FoundRowsLayout::InTheirFolders { a_folder_on_the_way };
    for found_rows in [in_folders(FolderOnTheWay::IsWhatIsShownOfIt), in_folders(FolderOnTheWay::IsTheWholeFolder), FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsNotSelected }] {
        let mut search = Search::laid_out(found_rows, &["a1", "a2"]);
        search.type_in("a");
        search.list(&["a0"]);
        assert_eq!(search.chosen(), of(&[], Somebody), "{found_rows:?}");
        search.select_row("a2");
        let told = search.times_told();
        search.type_in("a2");
        search.type_in("a");
        assert_eq!((search.chosen(), search.times_told()), (of(&["a2"], Somebody), told), "{found_rows:?}");
    }
}

/// 0073 section 4: nobody acts on what was found for an earlier text.
#[test]
fn what_is_shown_is_what_was_asked_for_only_when_the_finds_are_there() {
    let mut search = Search::over(&["data", "docs"]);
    let is_current = |search: &Search| search.window.store.with(|store| store.view().shows_what_was_asked_for(search.window.document, COLLECTION));
    assert!(is_current(&search));
    search.type_in("d");
    assert!(is_current(&search));
    let docs = search.ask_for("docs");
    assert!(!is_current(&search));
    assert_eq!(search.chosen(), of(&["data"], TheSearch), "what Return would act on without asking");
    search.window.until("the finds", |_, shown| *shown.filter() == docs);
    assert!(is_current(&search));
    assert_eq!(search.chosen(), of(&["docs"], TheSearch));
    search.ask_for("do");
    search.ask_for("docs");
    assert!(is_current(&search), "typed and taken back: these are its finds");
}

/// A selection too large to be projected where the interface waits goes to a thread and back, and the first find takes its place all the same.
#[test]
fn a_large_selection_gives_way_to_the_first_find_as_well() {
    let paths: Vec<String> = (0..300).map(|number| format!("note {number}")).collect();
    let mut search = Search { window: Window::tuned(in_folders(), diogenes_store::StoreTuning { listing_cadence: Duration::ZERO, sync_projection_limit: 10, ..Default::default() }), found_rows: FIRST, listed: 0 };
    search.list(&paths.iter().map(|path| &**path).collect::<Vec<_>>());
    search.type_in("note");
    let filter = search.ask_for("note 2");
    // Chosen among the finds of the last text, while those of this one are on their way.
    search.window.select(None, 0..300);
    search.window.until("the finds", |_, shown| *shown.filter() == filter);
    assert_eq!(search.chosen(), of(&["note 2"], TheSearch));
    assert_eq!(search.window.diagnostics(), []);
}
