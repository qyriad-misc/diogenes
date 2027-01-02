//! What a search shows, laid out by the store's own threads and shown by the adapter: the rows and their two parts, the headings GTK makes
//! of those, where each row says that it is, and where one stands when a search begins, goes on and ends (0061 section 6).
//!
//! Needs a display, as `adapter.rs` does.

#![cfg(target_os = "linux")]

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::listed::ListedArchive;
use common::{Believer, entry_at};
use diogenes_store::testing::{COLLECTION, COLUMN_NAME};
use diogenes_store::{CellValue, CollectionSnapshot, EntryId, Intent, SelectionMadeBy, SortSpec, StoreTuning};
use diogenes_ui_model::SortDirection;
use gtk::glib;
use gtk::prelude::*;

/// An archive that is listed by the test, in a window.
#[derive(Debug)]
struct Archive {
    in_window: ListedArchive,
    window: gtk::Window,
    listed: u64,
}

impl Drop for Archive {
    fn drop(&mut self) {
        self.window.destroy();
    }
}

impl std::ops::Deref for Archive {
    type Target = ListedArchive;

    fn deref(&self) -> &ListedArchive {
        &self.in_window
    }
}

impl Archive {
    fn new(paths: &[&str]) -> Self {
        glib::log_set_always_fatal(glib::LogLevels::LEVEL_CRITICAL | glib::LogLevels::LEVEL_ERROR);
        let in_window = ListedArchive::new(StoreTuning { listing_cadence: Duration::ZERO, ..StoreTuning::default() });
        let window = gtk::Window::builder().default_width(700).default_height(400).child(in_window.adapter.widget()).build();
        window.present();
        let mut archive = Self { in_window, window, listed: 0 };
        archive.list(paths);
        archive.settle();
        archive
    }

    fn list(&mut self, paths: &[&str]) {
        self.send(self.listed, paths);
        self.listed += paths.len() as u64;
        let last = paths.last().map(|path| path.trim_end_matches('/').rsplit('/').next().unwrap_or(path).to_owned()).unwrap_or_default();
        self.until("the listing", |archive| {
            let shown = archive.shown();
            every_entry(&shown).any(|entry| name(&shown, entry) == last)
        });
    }

    fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        loop {
            self.turn();
            if holds(self) {
                return;
            }
            assert!(began.elapsed() < Duration::from_secs(60), "never came: {what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn search(&self, text: &str) {
        let filter = self.ask_for(text);
        self.until("the finds", |archive| *archive.shown().filter() == filter);
    }

    fn sort(&self, direction: SortDirection) {
        let sort = SortSpec { column: COLUMN_NAME, direction };
        self.store.dispatch(Intent::SortRequested { document: self.document, collection: COLLECTION, sort });
        self.until("the order", |archive| *archive.shown().sort() == sort);
    }

    fn go_to(&self, path: Option<&str>) {
        let parent = path.map(|path| self.entry(path));
        self.store.dispatch(Intent::LocationRequested { document: self.document, collection: COLLECTION, parent });
        self.until("the folder", |archive| archive.folder() == parent && !archive.shown().filter().narrows());
    }

    fn entry(&self, path: &str) -> EntryId {
        let shown = self.shown();
        every_entry(&shown).find(|entry| path_of(&shown, *entry) == path).unwrap_or_else(|| panic!("{path} was listed"))
    }

    /// Lets GTK lay out and draw.
    fn settle(&self) {
        let until = Instant::now() + Duration::from_millis(150);
        while Instant::now() < until {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn rows(&self) -> Vec<String> {
        let shown = self.shown();
        let model = self.adapter.model();
        (0..model.n_items()).map(|at| path_of(&shown, entry_at(model, at))).collect()
    }

    /// What one sees from the top of the list down, without the titles of the columns: headings in brackets, and of each row its name and place.
    fn seen(&self) -> Vec<String> {
        let view = self.adapter.column_view();
        let height = f64::from(view.height());
        let mut found: Vec<(i32, String)> = Vec::new();
        walk(view.upcast_ref(), &mut |widget| {
            let is_heading = widget.css_name() == "header" && widget.parent().is_some_and(|parent| parent.css_name() == "listview");
            let is_row = widget.css_name() == "row" && widget.parent().is_some_and(|parent| parent.css_name() == "listview");
            if (!is_heading && !is_row) || !widget.is_mapped() {
                return;
            }
            let Some(bounds) = widget.compute_bounds(view) else { return };
            // What only begins above the edge of the rows is not seen whole, and what is far below was only prepared.
            let list = widget.parent().and_then(|list| list.compute_bounds(view)).expect("it is in the view");
            if bounds.y() < list.y() || f64::from(bounds.y() + bounds.height()) > height {
                return;
            }
            let mut texts = Vec::new();
            walk(widget, &mut |inside| texts.extend(inside.downcast_ref::<gtk::Label>().filter(|label| label.is_mapped()).map(|label| label.text().to_string())));
            let text = if is_heading { format!("[{}]", texts.join(" ")) } else { texts.into_iter().take(if self.shown().filter().is_one_list() { 2 } else { 1 }).collect::<Vec<_>>().join(" < ") };
            found.push((bounds.y() as i32, text));
        });
        found.sort();
        found.into_iter().map(|(_, text)| text).collect()
    }

    /// The rows that are selected, and who made that so.
    fn selected(&self) -> (Vec<u32>, SelectionMadeBy) {
        let model = self.adapter.model();
        let made_by = self.store.with(|store| store.view().collection_selection(self.document, COLLECTION).expect("the document is open").made_by);
        ((0..model.n_items()).filter(|row| model.is_selected(*row)).collect(), made_by)
    }

    /// What GTK does for a click on a row: with Ctrl, with Shift.
    fn click(&self, row: u32, ctrl: bool, shift: bool) {
        let mut list = None;
        walk(self.adapter.column_view().upcast_ref(), &mut |widget| if widget.css_name() == "listview" { list = Some(widget.clone()) });
        list.expect("a column view has a list in it").activate_action("list.select-item", Some(&(row, ctrl, shift).to_variant())).expect("every list has it");
        self.turn();
    }

    fn scrolled(&self) -> f64 {
        self.adapter.column_view().vadjustment().map_or(0.0, |along| along.value())
    }
}

fn walk(under: &gtk::Widget, each: &mut dyn FnMut(&gtk::Widget)) {
    each(under);
    let mut child = under.first_child();
    while let Some(next) = child {
        walk(&next, each);
        child = next.next_sibling();
    }
}

/// Shown or not.
fn every_entry(shown: &CollectionSnapshot) -> impl Iterator<Item = EntryId> + '_ {
    (0..).map(EntryId::new).take_while(|entry| shown.kind(*entry).is_some())
}

fn name(shown: &CollectionSnapshot, entry: EntryId) -> String {
    match shown.cell(entry, COLUMN_NAME) {
        CellValue::Text(name) => name.to_owned(),
        other => panic!("{other:?}"),
    }
}

fn path_of(shown: &CollectionSnapshot, entry: EntryId) -> String {
    let mut way: Vec<_> = std::iter::successors(Some(entry), |inside| shown.folder_of(*inside)).map(|entry| name(shown, entry)).collect();
    way.reverse();
    way.join("/")
}

const PATHS: &[&str] = &["readme.txt", "docs/", "docs/a.txt", "docs/deep/", "docs/deep/b.txt", "other/", "other/c.txt"];

#[gtk::test]
fn each_find_says_where_it_is_and_a_heading_stands_over_each_part() {
    let archive = Archive::new(PATHS);
    assert_eq!(archive.seen(), ["docs", "other", "readme.txt"]);

    // At the top everything is near, and nothing has to be said of it. What is at the top has the document's name for a place.
    archive.search("t");
    archive.settle();
    assert_eq!(archive.seen(), ["a.txt < docs/", "b.txt < docs/deep/", "c.txt < other/", "other < synthetic.zip", "readme.txt < synthetic.zip"]);

    archive.search("");
    archive.go_to(Some("docs"));
    archive.search("t");
    archive.settle();
    assert_eq!(
        archive.seen(),
        ["[In docs]", "a.txt < docs/", "b.txt < docs/deep/", "[Elsewhere in synthetic.zip]", "c.txt < other/", "other < synthetic.zip", "readme.txt < synthetic.zip"]
    );
    // A part without rows has no heading.
    archive.search("txt");
    archive.search("b.t");
    archive.settle();
    assert_eq!(archive.seen(), ["[In docs]", "b.txt < docs/deep/"]);
    archive.search("read");
    archive.settle();
    assert_eq!(archive.seen(), ["[Elsewhere in synthetic.zip]", "readme.txt < synthetic.zip"]);

    // Without a search a list is in one piece again, and says nothing of places.
    archive.search("");
    archive.settle();
    assert_eq!(archive.seen(), ["a.txt", "deep"]);
    walk(archive.adapter.column_view().upcast_ref(), &mut |widget| assert!(!(widget.has_css_class("caption") && widget.is_mapped()), "a line for the place of what is where one looks"));
}

/// GTK draws its own tooltip as wide as a name that has no place to break, and that ended the app with the pointer at rest on the heading. So nothing in the
/// list has one with a text from the archive, and the heading has ours (`tooltip.rs`, which holds how large that gets).
#[gtk::test]
fn a_heading_with_an_endless_name_in_it_does_not_leave_its_tooltip_to_gtk() {
    let folder = "a".repeat(65_000);
    let archive = Archive::new(&[&format!("{folder}/"), &format!("{folder}/some.txt"), "some other.txt"]);
    archive.go_to(Some(&folder));
    archive.search("some");
    archive.settle();
    let mut headings = 0;
    walk(archive.adapter.column_view().upcast_ref(), &mut |widget| {
        let of_gtk = widget.tooltip_text().map_or(0, |text| text.len());
        assert!(of_gtk < 100, "{of_gtk} bytes in a tooltip of GTK's own, on {widget:?}");
        headings += u32::from(widget.has_tooltip() && widget.parent().is_some_and(|parent| parent.css_name() == "header"));
    });
    assert_eq!(headings, 2);
}

/// An archive can put a file into any number of folders. What is said of the way is its end, and as much for each row whatever the depth.
#[gtk::test]
fn of_a_very_long_way_the_end_is_said() {
    let deep = "folder/".repeat(5000) + "last/x.txt";
    let archive = Archive::new(&[&deep]);
    archive.search("x.txt");
    archive.settle();
    let seen = archive.seen();
    let place = seen[0].strip_prefix("x.txt < ").expect("a name and its place");
    assert!(place.starts_with("…/folder/") && place.ends_with("/folder/last/"), "{place}");
    assert!(place.len() < 1100, "{}", place.len());
}

/// The first row is where the keyboard goes on from, and the heading over it is there as well: also of a list that is much longer than the window,
/// with each letter, and when it had been scrolled.
#[gtk::test]
fn an_answer_begins_at_its_top_with_its_heading() {
    let paths: Vec<String> = (0..200).map(|number| format!("docs/note {number}.txt")).chain((0..200).map(|number| format!("other/note {number}.txt"))).collect();
    let archive = Archive::new(&paths.iter().map(|path| &**path).collect::<Vec<_>>());
    archive.go_to(Some("docs"));
    let first = |archive: &Archive| archive.seen().into_iter().take(2).collect::<Vec<_>>();
    for (text, expected) in [("n", "note 0.txt < docs/"), ("no", "note 0.txt < docs/"), ("note 1", "note 1.txt < docs/"), ("note 19", "note 19.txt < docs/"), ("note", "note 0.txt < docs/")] {
        // Somebody has looked further down, with the keyboard or without.
        if archive.shown().filter().is_one_list() {
            archive.adapter.column_view().scroll_to(archive.adapter.model().n_items() - 1, None, gtk::ListScrollFlags::FOCUS, None);
            archive.settle();
        }
        archive.search(text);
        archive.settle();
        assert_eq!((first(&archive), archive.scrolled()), (vec!["[In docs]".to_owned(), expected.to_owned()], 0.0), "{text:?}");
        // Laid out once more, GTK goes by the row that it believes to be at the edge.
        archive.window.set_default_size(700, if archive.window.height() == 400 { 380 } else { 400 });
        archive.settle();
        assert_eq!((&*first(&archive)[0], archive.scrolled()), ("[In docs]", 0.0), "the window has another size: {text:?}");
        archive.adapter.column_view().grab_focus();
        archive.settle();
        assert_eq!(archive.adapter.row_with_focus().map(|(row, _)| row), Some(0), "{text:?}");
        assert_eq!(first(&archive)[0], "[In docs]", "the keyboard comes into the list and the heading stays: {text:?}");
    }
    // The order is another, and nobody has a place.
    archive.sort(SortDirection::Descending);
    archive.settle();
    assert_eq!(archive.rows().len(), 400);
}

/// What the search has selected is nobody's place. A batch and a sort show the new beginning, with its heading, and the row that is selected and that the
/// keyboard goes on from is the new first one (0073 section 5). Once somebody has taken it, it is a place like any other.
#[gtk::test]
fn a_batch_and_a_sort_show_the_new_first_find_until_somebody_has_taken_it() {
    let paths: Vec<String> = (100..300).map(|number| format!("docs/note {number}")).chain(["other/note".to_owned()]).collect();
    let mut archive = Archive::new(&paths.iter().map(|path| &**path).collect::<Vec<_>>());
    archive.go_to(Some("docs"));
    archive.search("note");
    archive.settle();
    assert_eq!(archive.selected(), (vec![0], SelectionMadeBy::TheSearch));

    let first = |archive: &Archive| archive.seen().into_iter().take(2).collect::<Vec<_>>();
    for (batch, name) in [("docs/note 050", "note 050"), ("docs/note 020", "note 020")] {
        archive.list(&[batch]);
        archive.settle();
        assert_eq!((first(&archive), archive.scrolled()), (vec!["[In docs]".to_owned(), format!("{name} < docs/")], 0.0));
        assert_eq!(archive.selected(), (vec![0], SelectionMadeBy::TheSearch), "{name}");
    }
    archive.sort(SortDirection::Descending);
    archive.settle();
    assert_eq!((first(&archive), archive.scrolled()), (vec!["[In docs]".to_owned(), "note 299 < docs/".to_owned()], 0.0));
    assert_eq!(archive.selected(), (vec![0], SelectionMadeBy::TheSearch));
    assert!(archive.adapter.take_the_keyboard());
    archive.settle();
    assert_eq!((archive.adapter.row_with_focus().map(|(row, _)| row), archive.selected()), (Some(0), (vec![0], SelectionMadeBy::Somebody)));
    assert_eq!(first(&archive)[0], "[In docs]");

    // Theirs now: it stays selected and under the keyboard, wherever it goes.
    let taken = archive.adapter.focused_entry();
    archive.list(&["docs/note 500"]);
    archive.settle();
    assert_eq!((archive.adapter.focused_entry(), archive.adapter.row_with_focus().map(|(row, _)| row), archive.selected()), (taken, Some(1), (vec![1], SelectionMadeBy::Somebody)));
}

/// Whoever reads further down while the archive is listed is not taken back to the top by each batch, but the keyboard goes to the first find.
#[gtk::test]
fn a_batch_does_not_take_back_whoever_has_scrolled_and_the_keyboard_goes_to_the_first_find() {
    let paths: Vec<String> = (100..300).map(|number| format!("note {number}")).collect();
    let mut archive = Archive::new(&paths.iter().map(|path| &**path).collect::<Vec<_>>());
    archive.search("note");
    archive.settle();
    let along = archive.adapter.column_view().vadjustment().unwrap();
    along.set_value(2000.0);
    archive.settle();
    let seen = archive.seen();
    archive.list(&["note 050"]);
    archive.settle();
    assert_eq!((archive.seen(), archive.selected()), (seen, (vec![0], SelectionMadeBy::TheSearch)), "the same rows are in view");
    archive.adapter.column_view().grab_focus();
    archive.settle();
    assert_eq!((archive.adapter.row_with_focus().map(|(row, _)| row), &*archive.seen()[0]), (Some(0), "note 050 < synthetic.zip"));
}

/// GTK keeps the row that Shift+click goes on from, and is told of the first find without the selection becoming anybody's (0073 Deferred 2).
#[gtk::test]
fn shift_and_ctrl_go_on_from_the_first_find() {
    let mut archive = Archive::new(&["a 5", "a 6", "a 7", "a 8", "b"]);
    archive.search("a ");
    assert_eq!(archive.selected(), (vec![0], SelectionMadeBy::TheSearch));
    archive.click(2, false, true);
    assert_eq!(archive.selected(), (vec![0, 1, 2], SelectionMadeBy::Somebody));
    // With another text, after a batch and after a sort: from what is first then.
    archive.search("a");
    archive.click(1, false, true);
    assert_eq!(archive.selected(), (vec![0, 1], SelectionMadeBy::Somebody));
    archive.search("a ");
    archive.list(&["a 1"]);
    archive.click(2, false, true);
    assert_eq!(archive.selected(), (vec![0, 1, 2], SelectionMadeBy::Somebody));
    archive.search("a");
    archive.sort(SortDirection::Descending);
    archive.click(1, false, true);
    assert_eq!(archive.selected(), (vec![0, 1], SelectionMadeBy::Somebody));

    archive.search("a ");
    archive.click(3, true, false);
    assert_eq!(archive.selected(), (vec![0, 3], SelectionMadeBy::Somebody), "Ctrl adds to it");
    archive.search("a");
    archive.click(2, false, false);
    assert_eq!(archive.selected(), (vec![2], SelectionMadeBy::Somebody), "a plain click does not");
}

/// Out of a search one stands at what one went to, and the rest of the time where one was.
#[gtk::test]
fn out_of_a_search_one_stands_where_one_went() {
    let archive = Archive::new(PATHS);
    archive.search("b.txt");
    let found = archive.entry("docs/deep/b.txt");
    archive.store.dispatch(Intent::FoundEntryShownInFolder { document: archive.document, collection: COLLECTION, entry: found });
    archive.until("its folder", |archive| !archive.shown().filter().narrows());
    archive.settle();
    assert_eq!((archive.rows(), archive.adapter.focused_entry()), (vec!["docs/deep/b.txt".to_owned()], Some(found)));
    assert!(archive.adapter.model().is_selected(0));

    // Return on a folder that was found: into it.
    archive.search("other");
    archive.adapter.column_view().emit_by_name::<()>("activate", &[&0_u32]);
    archive.until("the folder", |archive| !archive.shown().filter().narrows());
    assert_eq!(archive.rows(), ["other/c.txt"]);
    // On a file it selects it, wherever it is.
    archive.search("a.txt");
    archive.adapter.column_view().emit_by_name::<()>("activate", &[&0_u32]);
    let selection = archive.store.with(|store| store.view().collection_selection(archive.document, COLLECTION).cloned()).expect("the document is open");
    assert_eq!((selection.summary.rows, archive.adapter.model().is_selected(0)), (1, true));
}

/// Somebody who has the snapshots before and after, and hears each signal: what GTK believes of rows and parts is so. A row that the signal leaves alone
/// begins a part afterwards if it did before, or GTK would keep a heading in the middle of a part, or have none.
#[gtk::test]
fn whatever_is_typed_while_a_listing_arrives_gtk_has_the_parts_right() {
    let mut chance = 7_u32;
    let mut one_of = move |many: u32| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 16) % many
    };
    let names = ["a", "ab", "b", "ba", "c", "abc"];
    let texts = ["a", "ab", "b", "abc", "c", "", "bc", "ca", "b1", "a2", "1", "2", "ba", "3"];
    let (mut in_steps, mut wider) = (0, 0);
    for round in 0..25 {
        let mut archive = Archive::new(&["a/a", "a/b", "a/c/b", "b/a", "b/ab", "c/abc", "last"]);
        let model = archive.adapter.model().clone();
        let believer = Believer::of(&model);
        let starts = |model: &diogenes_realise_gnome::collection::GnomeCollectionModel| -> Vec<bool> {
            // A list in one piece has no headings, and GTK does not ask for its parts.
            let is_divided = model.shown_snapshot().is_some_and(|shown| shown.nearest_rows().is_some());
            (0..model.n_items()).map(|row| is_divided && model.section(row).0 == row).collect()
        };
        let believed = Rc::new(RefCell::new(starts(&model)));
        let heard = Rc::clone(&believed);
        model.connect_items_changed(move |model, at, removed, added| {
            let now = starts(model);
            let mut before = heard.borrow_mut();
            let (at, removed, added) = (at as usize, removed as usize, added as usize);
            assert_eq!(before[..at], now[..at], "({at}, {removed}, {added}) leaves rows alone that begin a part or no longer do");
            assert_eq!(before[at + removed..], now[at + added..], "({at}, {removed}, {added}) leaves rows alone that begin a part or no longer do");
            *before = now;
        });
        // At the top nothing is near, and there are no parts.
        archive.go_to([Some("a"), Some("b"), None][round % 3]);
        for _ in 0..20 {
            match one_of(12) {
                0 | 1 => {
                    let paths: Vec<_> = (0..1 + one_of(3)).map(|_| format!("{}/{}{}", names[one_of(3) as usize], names[one_of(6) as usize], one_of(50))).collect();
                    archive.list(&paths.iter().map(|path| &**path).collect::<Vec<_>>());
                }
                2 => archive.go_to([None, Some("a"), Some("b")][one_of(3) as usize]),
                3 => archive.sort([SortDirection::Ascending, SortDirection::Descending][one_of(2) as usize]),
                _ => archive.search(texts[one_of(texts.len() as u32) as usize]),
            }
            for (_, removed, added) in believer.signals() {
                in_steps += u32::from(removed > 0 && added > 0);
                wider += 1;
            }
            believer.check(&model);
            let (shown, rows) = (archive.shown(), model.n_items());
            let near = shown.nearest_rows();
            for row in 0..rows {
                let expected = match near {
                    Some(near) if row < near => (0, near),
                    Some(near) => (near, rows),
                    None => (0, rows),
                };
                assert_eq!(model.section(row), expected, "round {round}, row {row}");
            }
            assert_eq!(model.section(rows), (rows, u32::MAX));
            if one_of(4) == 0 {
                archive.settle();
                let headings: Vec<_> = archive.seen().into_iter().filter(|text| text.starts_with('[')).collect();
                let folder = archive.folder().map(|folder| name(&shown, folder)).unwrap_or_default();
                let expected: Vec<_> = near
                    .into_iter()
                    .flat_map(|near| [(near > 0).then(|| format!("[In {folder}]")), (near < rows).then(|| "[Elsewhere in synthetic.zip]".to_owned())])
                    .flatten()
                    .collect();
                // The second may be below the edge.
                assert!(headings == expected || (rows > 6 && headings == expected[..1]), "round {round}: {headings:?} for {expected:?}; {:?}", archive.seen());
            }
        }
    }
    assert!(in_steps > 20 && wider > 100, "{in_steps} {wider}");
}
