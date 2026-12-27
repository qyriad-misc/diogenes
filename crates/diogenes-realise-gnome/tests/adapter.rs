//! The adapter over a store, in a window. Needs a display, so:
//!
//! ```sh
//! tools/headless-run --desktop gnome -- cargo test -p diogenes-realise-gnome
//! ```
//!
//! Any critical message from GTK or GLib ends the run.

#![cfg(target_os = "linux")]

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Believer, DECLARATION, Stage, entry_at};
use diogenes_realise_gnome::collection::LONGEST_SPLICE_IN_ONE_SIGNAL;
use diogenes_store::testing::{COLUMN_NAME, COLUMN_SIZE, CountingWaker, SyntheticCollection, SyntheticStep};
use diogenes_store::{
    CellValue, DerivationRequest, Effect, EntryId, Intent, RowRanges, SelectionEdit, SnapshotRow, SortSpec, Splice, StoreDiagnostic,
};
use diogenes_ui_model::SortDirection;
use gtk::glib;
use gtk::prelude::*;

fn row(position: u32) -> SnapshotRow {
    SnapshotRow::new(position)
}

fn splice(parent: Option<EntryId>, at: u32, removed: u32, inserted: u32) -> Splice {
    Splice { parent, at: row(at), removed, inserted }
}

fn stage() -> Stage {
    glib::log_set_always_fatal(glib::LogLevels::LEVEL_CRITICAL | glib::LogLevels::LEVEL_ERROR);
    Stage::new(Arc::new(CountingWaker::default()))
}

fn stage_with(entries: u32, folder_every: u32) -> Stage {
    let stage = stage();
    stage.show(SyntheticCollection::new(DECLARATION).entries(entries).folder_every(folder_every).snapshot());
    stage
}

/// A window with the list in it and a button that is not.
#[derive(Debug)]
struct Shown {
    window: gtk::Window,
    elsewhere: gtk::Button,
}

impl Shown {
    fn new(stage: &Stage) -> Self {
        let elsewhere = gtk::Button::with_label("elsewhere");
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&elsewhere);
        content.append(stage.adapter.widget());
        let window = gtk::Window::builder().default_width(700).default_height(400).child(&content).build();
        window.present();
        let shown = Self { window, elsewhere };
        shown.settle();
        shown
    }

    /// Lets GTK lay out and draw.
    fn settle(&self) {
        let until = Instant::now() + Duration::from_millis(150);
        while Instant::now() < until {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn list_has_focus(&self, stage: &Stage) -> bool {
        GtkWindowExt::focus(&self.window).is_some_and(|focus| focus.is_ancestor(stage.adapter.column_view()))
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        self.window.destroy();
    }
}

fn labels(under: &gtk::Widget) -> Vec<String> {
    let mut found: Vec<_> = under.downcast_ref::<gtk::Label>().map(|label| label.text().into()).into_iter().collect();
    let mut child = under.first_child();
    while let Some(next) = child {
        found.extend(labels(&next));
        child = next.next_sibling();
    }
    found
}

fn focus(stage: &Stage, position: u32) {
    stage.adapter.column_view().scroll_to(position, None, gtk::ListScrollFlags::FOCUS, None);
    stage.adapter.column_view().grab_focus();
}

#[gtk::test]
fn whoever_believes_the_signals_has_the_snapshots_rows() {
    let stage = stage();
    let _shown = Shown::new(&stage);
    let believer = Believer::of(stage.adapter.model());
    let check = |expected: &[(u32, u32, u32)], what: &str| {
        assert_eq!(believer.signals(), expected, "{what}");
        believer.check(stage.adapter.model());
        stage.check_against_snapshot();
    };

    stage.show(SyntheticCollection::new(DECLARATION).entries(3000).folder_every(10).snapshot());
    check(&[(0, 0, 300)], "the first listing");

    let inside = Some(stage.snapshot().child_at(None, row(7)));
    stage.step(&SyntheticStep::Splice(splice(None, 300, 0, 40)));
    check(&[(300, 0, 40)], "an append");
    stage.step(&SyntheticStep::SpliceEach(vec![splice(inside, 0, 2, 5), splice(None, 100, 30, 10)]));
    check(&[(100, 30, 10)], "splices of two parents, one of them shown");
    stage.step(&SyntheticStep::Splice(splice(inside, 1, 1, 1)));
    check(&[], "a splice of a parent that is not shown");
    stage.step(&SyntheticStep::ChangeCells { parent: None, at: row(0), rows: 20 });
    check(&[], "changed cells");
    stage.step(&SyntheticStep::Reverse);
    check(&[(0, 320, 0), (0, 0, 320)], "a sort");
    stage.show(SyntheticCollection::new(DECLARATION).entries(50).snapshot());
    check(&[(0, 320, 0), (0, 0, 50)], "rebuilt");

    // Two steps in one turn: the store makes one of them.
    stage.post(&SyntheticStep::Reverse);
    stage.turn();
    stage.post(&SyntheticStep::Splice(splice(None, 0, 50, 0)));
    stage.turn();
    check(&[(0, 50, 0), (0, 0, 50), (0, 50, 0)], "everything removed");
    stage.show(SyntheticCollection::new(DECLARATION).snapshot());
    check(&[], "nothing rebuilt as nothing");
}

/// 0020 item 4: GTK would ask for every one of the new rows in search of the one it lost.
#[gtk::test]
fn a_splice_of_very_many_rows_is_replayed_in_two_signals() {
    let stage = stage_with(20, 1);
    let shown = Shown::new(&stage);
    focus(&stage, 5);
    shown.settle();
    let believer = Believer::default();
    let signals = Rc::clone(&believer.signals);
    stage.adapter.model().connect_items_changed(move |_, at, removed, added| signals.borrow_mut().push((at, removed, added)));
    let asked = || stage.adapter.model().row_object_census().asked;

    let before = asked();
    stage.step(&SyntheticStep::Splice(splice(None, 0, 20, LONGEST_SPLICE_IN_ONE_SIGNAL + 1)));
    assert_eq!(believer.signals(), [(0, 20, 0), (0, 0, LONGEST_SPLICE_IN_ONE_SIGNAL + 1)]);
    assert!(asked() - before < 1000, "GTK asked for {} rows", asked() - before);
    assert!(shown.list_has_focus(&stage));

    // Nothing can be lost by an append, however long.
    stage.step(&SyntheticStep::Splice(splice(None, 5, 0, LONGEST_SPLICE_IN_ONE_SIGNAL + 1)));
    assert_eq!(believer.signals(), [(5, 0, LONGEST_SPLICE_IN_ONE_SIGNAL + 1)]);
    stage.step(&SyntheticStep::Splice(splice(None, 0, 2, 50)));
    assert_eq!(believer.signals(), [(0, 2, 50)], "and a short one keeps the widgets");
}

/// GTK asks in the middle of an emission, and so may anyone. Nothing may be borrowed
/// then, and the answers must fit what has been signalled so far.
#[gtk::test]
fn a_handler_can_ask_anything_during_a_signal() {
    let stage = stage_with(400, 4);
    let _shown = Shown::new(&stage);
    let model = stage.adapter.model();
    assert!(model.select_range(10, 5, true));

    let told: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
    let seen = Rc::clone(&told);
    model.connect_items_changed(move |model, _, _, _| {
        let rows = model.n_items();
        let selected = model.selection_in_range(0, rows.max(1));
        assert_eq!(selected.size(), (0..rows).filter(|at| model.is_selected(*at)).count() as u64);
        assert!((0..rows).all(|at| model.item(at).is_some()) && model.item(rows).is_none());
        assert_eq!(model.property::<u32>("n-items"), rows);
        // Not a gesture of the user's: refused, and the store hears nothing.
        assert!(!model.select_item(0, true) && !model.select_all() && !model.unselect_all());
        seen.borrow_mut().push((rows, u32::try_from(selected.size()).unwrap()));
    });
    let selection_signals = Rc::new(Cell::new(0));
    let counted = Rc::clone(&selection_signals);
    model.connect_selection_changed(move |model, at, rows| {
        assert!(at + rows <= model.n_items());
        let _ = model.selection_in_range(at, rows);
        counted.set(counted.get() + 1);
    });

    stage.step(&SyntheticStep::Reverse);
    assert_eq!(told.take(), [(0, 0), (100, 5)], "empty and nothing selected; then full, with the selection already in its new place");
    assert!((85..90).all(|at| model.is_selected(at)));
    assert_eq!(selection_signals.get(), 1);
    stage.check_against_snapshot();
}

#[gtk::test]
fn a_selection_is_edited_as_ranges_in_the_store() {
    let stage = stage_with(400, 4);
    let model = stage.adapter.model();
    let ranges = || {
        stage.view(|view| {
            let selection = view.collection_selection(stage.document, DECLARATION.id).unwrap();
            let rows = selection.by_parent.get(&stage.folder()).cloned().unwrap_or(RowRanges::EMPTY);
            (rows.iter().map(|rows| (rows.start.get(), rows.end.get())).collect::<Vec<_>>(), selection.revision)
        })
    };
    let told: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
    let hears = Rc::clone(&told);
    model.connect_selection_changed(move |_, at, rows| hears.borrow_mut().push((at, rows)));

    assert!(model.select_all());
    let (all, revision) = ranges();
    assert_eq!(all, [(0, 100)], "one range, however many rows");
    assert_eq!(told.take(), [(0, 100)]);
    assert!(model.unselect_range(20, 10) && model.select_item(25, false));
    assert_eq!(ranges().0, [(0, 20), (25, 26), (30, 100)]);
    assert_eq!(told.take(), [(20, 10), (25, 1)]);
    assert_ne!(ranges().1, revision);
    assert!(model.select_item(3, true));
    assert_eq!(ranges().0, [(3, 4)]);
    assert_eq!(told.take(), [(0, 100)]);

    // A rubber band: of the rows in the mask, these.
    let (selected, mask) = (gtk::Bitset::new_range(10, 20), gtk::Bitset::new_range(0, 50));
    selected.add_range(40, 5);
    selected.add_range(90, 5);
    assert!(model.set_selection(&selected, &mask));
    assert_eq!(ranges().0, [(10, 30), (40, 45)], "outside the mask nothing changes");
    assert!(model.set_selection(&selected, &gtk::Bitset::new_range(0, 100)));
    assert_eq!(ranges().0, [(10, 30), (40, 45), (90, 95)]);
    assert_eq!(model.selection_in_range(25, 20).size(), 10);
    assert_eq!(model.selection().size(), 30);

    assert!(!model.select_item(100, false), "there is no such row");
    assert!(model.unselect_all());
    assert_eq!(ranges().0, []);
    told.take();

    // Edited by someone else, a script or a menu: heard of in the next turn, once.
    stage.store.dispatch(Intent::SelectionEdited {
        document: stage.document,
        collection: DECLARATION.id,
        generation: stage.snapshot().generation(),
        edit: SelectionEdit::Add { parent: None, rows: row(5)..row(9) },
    });
    assert_eq!(told.take(), []);
    stage.turn();
    assert_eq!(told.take(), [(0, 100)]);
    stage.store.dispatch(Intent::ExpansionChanged {
        document: stage.document,
        collection: DECLARATION.id,
        entry: entry_at(model, 0),
        expanded: true,
    });
    stage.turn();
    assert_eq!(told.take(), []);

    // An edit made while the store is being read is applied afterwards, and what GTK read
    // too early it is told to read again.
    stage.store.with(|_| assert!(model.select_item(50, true)));
    assert_eq!(ranges().0, [(50, 51)]);
    told.take();
    stage.turn();
    assert_eq!(told.take(), [(0, 100)]);
    let refused = stage.store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).count());
    assert_eq!(refused, 0, "the store had no complaint about an edit");
}

#[gtk::test]
fn a_column_that_is_not_there_from_the_start_is_in_the_headers_menu() {
    let stage = stage_with(400, 4);
    let _shown = Shown::new(&stage);
    let view = stage.adapter.column_view();
    let columns: Vec<_> = view.columns().iter::<gtk::ColumnViewColumn>().map(Result::unwrap).collect();
    let visible = || columns.iter().filter(|column| column.is_visible()).count();
    assert!(columns.iter().all(|column| column.header_menu().is_some_and(|menu| menu.n_items() == 1)));
    assert_eq!(visible(), 4);
    WidgetExt::activate_action(view, "columns.kind", None).unwrap();
    assert_eq!(visible(), 5);
    assert!(labels(view.upcast_ref()).contains(&"Kind".to_owned()));
    WidgetExt::activate_action(view, "columns.kind", None).unwrap();
    assert_eq!(visible(), 4);
}

/// The labels of a row that is shown, one for each column that is.
fn labels_of_a_row(stage: &Stage) -> Vec<gtk::Label> {
    fn cells(under: &gtk::Widget, found: &mut Vec<gtk::Label>) {
        if under.type_().name() == "DiogenesGnomeCollectionCell" {
            found.push(under.last_child().and_downcast().expect("a cell ends in its label"));
        }
        let mut child = under.first_child();
        while let Some(next) = child {
            cells(&next, found);
            child = next.next_sibling();
        }
    }
    let mut found = Vec::new();
    cells(stage.adapter.column_view().upcast_ref(), &mut found);
    let columns = stage.adapter.column_view().columns();
    let visible = columns.iter::<gtk::ColumnViewColumn>().filter(|column| column.as_ref().unwrap().is_visible()).count();
    found.truncate(visible);
    found
}

fn widths_of_a_row(stage: &Stage) -> Vec<i32> {
    labels_of_a_row(stage).iter().map(WidgetExt::width).collect()
}

fn is_cut_off(label: &gtk::Label) -> bool {
    label.layout().is_ellipsized()
}

fn how_much_does_not_fit(stage: &Stage) -> f64 {
    let sideways = stage.adapter.widget().hadjustment();
    sideways.upper() - sideways.page_size()
}

/// 0043 sections 1 to 3. The plan has the name, two columns as wide as the widest text of their formats, and the ratio.
#[gtk::test]
fn a_narrow_window_takes_from_the_name_down_to_sixteen_characters_and_then_scrolls() {
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    let wide = widths_of_a_row(&stage);
    assert!(labels_of_a_row(&stage)[1..].iter().all(|label| !is_cut_off(label)), "a value is shown whole");
    assert_eq!(how_much_does_not_fit(&stage), 0.0);

    shown.window.set_default_size(300, 400);
    shown.settle();
    let narrow = widths_of_a_row(&stage);
    assert_eq!(narrow[1..], wide[1..], "a value keeps its room, however narrow the window is");
    assert!(narrow[0] < wide[0]);
    // As GTK counts characters: by the wider of a letter and a digit.
    let metrics = labels_of_a_row(&stage)[0].pango_context().metrics(None, None);
    let sixteen = metrics.approximate_char_width().max(metrics.approximate_digit_width()) * 16 / gtk::pango::SCALE;
    assert!((sixteen..sixteen + 4).contains(&narrow[0]), "{} pixels for sixteen characters, which take {sixteen}", narrow[0]);
    assert!(how_much_does_not_fit(&stage) > 0.0, "what does not fit is there to be scrolled to");
}

#[gtk::test]
fn a_column_holds_still_whatever_its_rows_say() {
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    let before = widths_of_a_row(&stage);
    let size = &labels_of_a_row(&stage)[1];
    size.set_text("1844674407370955161500% of something that no format writes");
    shown.settle();
    assert_eq!(widths_of_a_row(&stage), before);
    assert!(is_cut_off(size));
}

#[gtk::test]
fn a_width_that_a_person_gave_a_column_is_kept_until_they_give_it_back() {
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    // Where nothing is left over. Else GTK gives it to the name, whatever its own width is.
    shown.window.set_default_size(300, 400);
    shown.settle();
    let ours = widths_of_a_row(&stage);
    let columns = stage.adapter.column_view().columns();
    // What GTK does when an edge is dragged, and on a double click there (`header_drag_begin`, `header_pressed`).
    for at in [0, 2] {
        let column = columns.item(at).and_downcast::<gtk::ColumnViewColumn>().unwrap();
        column.set_fixed_width(60);
        shown.settle();
        let label = &labels_of_a_row(&stage)[at as usize];
        assert!(label.width() < 60 && is_cut_off(label), "column {at}: {} pixels, and it ends in \"…\"", label.width());
        column.set_fixed_width(-1);
        shown.settle();
        assert_eq!(widths_of_a_row(&stage), ours, "column {at}");
    }
}

#[gtk::test]
fn columns_are_measured_again_for_larger_text() {
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    let before = widths_of_a_row(&stage);
    let settings = gtk::Settings::default().unwrap();
    let dpi = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(dpi * 3 / 2);
    shown.settle();
    let larger = labels_of_a_row(&stage);
    let widths: Vec<_> = larger.iter().map(WidgetExt::width).collect();
    settings.set_gtk_xft_dpi(dpi);
    assert!((1..4).all(|at| widths[at] * 10 >= before[at] * 13), "{before:?}, and {widths:?} for text half as large again");
    assert!(larger[1..].iter().all(|label| !is_cut_off(label)));
    shown.settle();
    assert_eq!(widths_of_a_row(&stage), before);
}

#[gtk::test]
fn times_have_room_in_whichever_format_the_clock_has() {
    let desktop = gtk::gio::Settings::new("org.gnome.desktop.interface");
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    let before = widths_of_a_row(&stage);
    // The session keeps its settings in a file, and GLib once said for a moment that it could not be written.
    let until = Instant::now() + Duration::from_secs(5);
    while !desktop.is_writable("clock-format") && Instant::now() < until {
        shown.settle();
    }
    desktop.set_string("clock-format", "12h").unwrap();
    shown.settle();
    let modified = labels_of_a_row(&stage).swap_remove(2);
    let (text, width, is_cut_off) = (modified.text(), modified.width(), is_cut_off(&modified));
    desktop.reset("clock-format");
    assert!(text.ends_with('M') && width > before[2] && !is_cut_off, "{text}: {width} pixels, and {} before", before[2]);
}

/// Sorting is asked for, and happens when the store says so (0003 D7.2).
#[gtk::test]
fn a_header_asks_the_store_to_sort() {
    let stage = stage_with(400, 4);
    let _shown = Shown::new(&stage);
    let view = stage.adapter.column_view();
    let column = |at| view.columns().item(at).and_downcast::<gtk::ColumnViewColumn>().unwrap();
    let asked = || {
        let sorts = stage.effects().into_iter().filter_map(|effect| match effect {
            Effect::Derive(DerivationRequest::Present(basis)) => Some(basis.sort),
            _ => None,
        });
        sorts.collect::<Vec<_>>()
    };
    let arrow = || {
        let sorter = view.sorter().and_downcast::<gtk::ColumnViewSorter>().unwrap();
        (sorter.primary_sort_column().and_then(|column| column.id()).map(String::from), sorter.primary_sort_order())
    };
    assert_eq!(asked(), []);
    assert_eq!(arrow(), (Some("name".to_owned()), gtk::SortType::Ascending), "the declared default");

    let believer = Believer::of(stage.adapter.model());
    view.sort_by_column(Some(&column(0)), gtk::SortType::Descending);
    let descending = SortSpec { column: COLUMN_NAME, direction: SortDirection::Descending };
    assert_eq!(asked(), [descending]);
    stage.turn();
    assert_eq!(believer.signals(), [], "the view waits for the store");
    assert_eq!(arrow().1, gtk::SortType::Descending, "the arrow does not");
    stage.step(&SyntheticStep::Reverse);
    assert_eq!(believer.signals(), [(0, 100, 0), (0, 0, 100)]);

    view.sort_by_column(Some(&column(1)), gtk::SortType::Ascending);
    assert_eq!(asked(), [SortSpec { column: COLUMN_SIZE, direction: SortDirection::Ascending }]);
    // Asked for elsewhere: the arrow follows, and nobody is asked again.
    stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: DECLARATION.id, sort: descending });
    assert_eq!(asked(), [descending]);
    stage.turn();
    assert_eq!(arrow(), (Some("name".to_owned()), gtk::SortType::Descending));
    assert_eq!(asked(), []);
}

#[gtk::test]
fn after_a_sort_the_same_entry_has_the_focus_if_the_list_had_it() {
    let stage = stage_with(40_000, 4);
    let shown = Shown::new(&stage);
    focus(&stage, 2000);
    shown.settle();
    let entry = entry_at(stage.adapter.model(), 2000);
    assert_eq!(stage.adapter.focused_entry(), Some(entry));
    assert!(shown.list_has_focus(&stage));

    let name = |entry| match stage.snapshot().cell(entry, COLUMN_NAME) {
        CellValue::Text(name) => name.to_owned(),
        other => panic!("{other:?}"),
    };
    stage.step(&SyntheticStep::Reverse);
    assert!(shown.list_has_focus(&stage));
    assert_eq!(stage.adapter.focused_entry(), Some(entry));
    shown.settle();
    let focused = GtkWindowExt::focus(&shown.window).unwrap();
    assert!(labels(&focused).contains(&name(entry)), "the row GTK focuses is the entry's: {:?}", labels(&focused));

    // The focus is somewhere else, and stays there; the place in the list is kept.
    assert!(shown.elsewhere.grab_focus());
    for _ in 0..2 {
        stage.step(&SyntheticStep::Reverse);
        shown.settle();
        assert!(shown.elsewhere.is_focus());
        assert_eq!(stage.adapter.focused_entry(), Some(entry));
    }

    // It has gone: the list keeps the focus, at its beginning.
    focus(&stage, 0);
    shown.settle();
    stage.show(SyntheticCollection::new(DECLARATION).entries(0).snapshot());
    shown.settle();
    stage.show(SyntheticCollection::new(DECLARATION).entries(10).snapshot());
    shown.settle();
    assert!(shown.list_has_focus(&stage) || GtkWindowExt::focus(&shown.window).as_ref() == Some(stage.adapter.column_view().upcast_ref()));
    stage.check_against_snapshot();
}

/// 0010 amendment 7. The window gives the list the focus when it shows it, and GTK puts that on the
/// first row. Nobody chose that row, so nobody wants to be taken to where a sort puts it.
#[gtk::test]
fn a_list_that_nobody_has_touched_stays_at_its_beginning() {
    let stage = stage_with(40_000, 4);
    let shown = Shown::new(&stage);
    let scrolled = || stage.adapter.widget().vadjustment().value();
    let at_the_top = |what: &str| {
        shown.settle();
        assert_eq!(scrolled(), 0.0, "{what}");
        assert!(shown.list_has_focus(&stage), "{what}");
    };
    stage.adapter.column_view().grab_focus();
    at_the_top("as it opens");
    let first = entry_at(stage.adapter.model(), 0);
    assert_eq!(stage.adapter.focused_entry(), Some(first), "GTK has put the focus on the first row, or this test shows nothing");

    // Twice, as whoever wants the largest on top clicks twice.
    for _ in 0..2 {
        stage.step(&SyntheticStep::Reverse);
        at_the_top("after a sort");
    }
    // Sorted while it does not have the focus, as from a menu.
    assert!(shown.elsewhere.grab_focus());
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(scrolled(), 0.0);
    stage.adapter.column_view().grab_focus();

    // The first row, but selected: it is followed to the other end.
    let first = entry_at(stage.adapter.model(), 0);
    assert!(stage.adapter.model().select_item(0, true));
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(stage.adapter.focused_entry(), Some(first));
    assert!(scrolled() > 10_000.0, "it is at {}", scrolled());
}

/// What a secondary click is about: the row under it, wherever in the row, and nothing for the header
/// and for the room under the last row.
#[gtk::test]
fn a_point_is_of_the_row_that_is_there() {
    let stage = stage_with(8, 1);
    let shown = Shown::new(&stage);
    let view = stage.adapter.column_view();
    let (width, height) = (f64::from(view.width()), f64::from(view.height()));
    let rows: Vec<_> = (0..height as u32).map(|y| stage.adapter.row_at(width - 3.0, f64::from(y))).collect();
    assert_eq!((rows[2], *rows.last().unwrap()), (None, None), "the header, and below the rows");
    let mut met: Vec<_> = rows.iter().flatten().copied().collect();
    met.dedup();
    assert_eq!(met, (0..stage.adapter.model().n_items()).collect::<Vec<_>>());
    let of_fourth = rows.iter().position(|row| *row == Some(3)).unwrap() as f64 + 2.0;
    assert!([1.0, 30.0, width / 2.0].iter().all(|x| stage.adapter.row_at(*x, of_fourth) == Some(3)));

    assert_eq!(stage.adapter.row_with_focus(), None, "the list does not have the focus");
    focus(&stage, 4);
    shown.settle();
    assert_eq!(stage.adapter.row_with_focus().map(|(row, _)| row), Some(4));
}

/// The app gives an empty list the keyboard. The list has it then, and no row of it, also once there are some. The
/// menu of the Menu key has to be at a row all the same, and not below everything.
#[gtk::test]
fn a_list_that_had_the_keyboard_before_its_rows_has_it_at_the_first() {
    let stage = stage();
    let shown = Shown::new(&stage);
    stage.adapter.column_view().grab_focus();
    stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 8)));
    shown.settle();

    let (row, place) = stage.adapter.row_with_focus().expect("the list has the keyboard");
    assert_eq!(row, 0);
    assert_eq!(stage.adapter.row_at(30.0, f64::from(place.y() + place.height() / 2)), Some(0), "{place:?}");
    assert_eq!(stage.adapter.row_at(30.0, f64::from(place.y() + place.height() + 5)), Some(1), "{place:?}");
}

#[gtk::test]
fn it_shows_the_folder_the_store_is_in() {
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    let believer = Believer::of(stage.adapter.model());
    let go_to = |parent| {
        stage.store.dispatch(Intent::LocationRequested { document: stage.document, collection: DECLARATION.id, parent });
        stage.turn();
    };

    // Opened by the user.
    let folder = entry_at(stage.adapter.model(), 60);
    focus(&stage, 60);
    shown.settle();
    stage.adapter.column_view().emit_by_name::<()>("activate", &[&60_u32]);
    assert_eq!(believer.signals(), [], "the view waits for the store");
    stage.turn();
    assert_eq!(believer.signals(), [(0, 100, 0), (0, 0, 3)]);
    assert_eq!(stage.adapter.model().shown_folder(), Some(folder));
    stage.check_against_snapshot();
    assert!(shown.list_has_focus(&stage), "the keyboard goes along into the folder");

    go_to(None);
    assert_eq!(believer.signals(), [(0, 3, 0), (0, 0, 100)]);
    shown.settle();
    assert_eq!(stage.adapter.focused_entry(), Some(folder), "one comes out where one went in");

    // It goes away while one is in it, in one turn with the step that takes it.
    go_to(Some(folder));
    believer.signals();
    stage.step(&SyntheticStep::Splice(splice(None, 50, 20, 0)));
    assert_eq!(believer.signals(), [(0, 3, 0), (0, 0, 80)]);
    assert_eq!(stage.adapter.model().shown_folder(), None);
    believer.check(stage.adapter.model());
    stage.check_against_snapshot();
}

#[gtk::test]
fn activating_a_file_selects_it_and_invokes_the_planned_action() {
    let stage = stage();
    stage.show(SyntheticCollection::new(DECLARATION).entries(20).snapshot());
    let model = stage.adapter.model();
    let shown_details = || stage.store.read(diogenes_store::testing::DETAILS_SHOWN, None);
    assert!(shown_details());

    stage.adapter.column_view().emit_by_name::<()>("activate", &[&7_u32]);
    assert!(!shown_details(), "the plan's activation is the action that toggles it");
    assert_eq!((model.selection().size(), model.is_selected(7)), (1, true));
    // One of several that are selected: all of them are meant.
    assert!(model.select_range(5, 5, true));
    stage.adapter.column_view().emit_by_name::<()>("activate", &[&7_u32]);
    assert_eq!(model.selection().size(), 5);
}

#[gtk::test]
fn changed_cells_are_read_again_where_they_are_shown() {
    let stage = stage();
    stage.show(SyntheticCollection::new(DECLARATION).entries(20).snapshot());
    let _shown = Shown::new(&stage);
    let before = labels(stage.adapter.widget().upcast_ref());
    let made = stage.adapter.model().row_object_census().made;

    stage.step(&SyntheticStep::ChangeCells { parent: None, at: row(3), rows: 2 });
    let after = labels(stage.adapter.widget().upcast_ref());
    assert_eq!(before.len(), after.len());
    let size = |at| match stage.snapshot().cell(entry_at(stage.adapter.model(), at), COLUMN_SIZE) {
        CellValue::ByteCount(bytes) => String::from(glib::format_size(bytes)),
        other => panic!("{other:?}"),
    };
    assert!(after.contains(&size(3)) && !before.contains(&size(3)));
    assert!(before.contains(&size(5)) && after.contains(&size(5)));
    // Two rows of three columns that are not names.
    let differ = before.iter().zip(&after).filter(|(before, after)| before != after).count();
    assert!((1..=6).contains(&differ), "{differ} labels changed");
    assert_eq!(stage.adapter.model().row_object_census().made, made, "no row was replaced for it");
}

/// The view holds columns, factories, cells, row objects and the model; if any of
/// those held the view or the model, none would ever be freed.
#[gtk::test]
fn nothing_outlives_its_window() {
    let stage = stage_with(400, 4);
    let shown = Shown::new(&stage);
    focus(&stage, 3);
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    let (model, view) = (stage.adapter.model().downgrade(), stage.adapter.column_view().downgrade());
    let row = stage.adapter.model().item(0).unwrap().downgrade();
    drop(stage);
    drop(shown);
    let until = Instant::now() + Duration::from_millis(200);
    while Instant::now() < until {
        glib::MainContext::default().iteration(false);
    }
    assert!(view.upgrade().is_none(), "the view is still held");
    assert!(model.upgrade().is_none(), "the model is still held");
    assert!(row.upgrade().is_none(), "a row object is still held");
}

/// The turn that opened the document may be one the adapter was made before.
#[gtk::test]
fn an_adapter_made_late_replays_nothing() {
    let stage = stage_with(400, 4);
    stage.post(&SyntheticStep::Reverse);
    // The store takes it in a turn whose sink has no adapter yet for the document.
    let mut turns = diogenes_store::testing::RecordingSink::default();
    stage.store.run_turn(&mut turns);
    let late = diogenes_realise_gnome::collection::GnomeCollectionAdapter::new(
        diogenes_realise_gnome::collection::GnomeCollectionAdapterParts {
            store: stage.store.clone(),
            document: stage.document,
            declaration: DECLARATION,
            plan: &common::plan(),
            phrases: &[],
        },
    );
    let believer = Believer::of(late.model());
    stage.store.run_turn(&mut common::AdapterSink(Rc::new(late)));
    assert_eq!(believer.signals(), []);

    // The other adapter missed a turn: it is shown anew, with a warning, and right.
    let other = Believer::of(stage.adapter.model());
    stage.step(&SyntheticStep::Splice(splice(None, 0, 1, 1)));
    assert_eq!(other.signals(), [(0, 100, 0), (0, 0, 100)]);
    stage.check_against_snapshot();
}
