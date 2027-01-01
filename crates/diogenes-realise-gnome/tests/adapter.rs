//! The adapter over a store, in a window. Needs a display, so:
//!
//! ```sh
//! tools/headless-run --desktop gnome -- cargo test -p diogenes-realise-gnome
//! ```
//!
//! Any critical message from GTK or GLib ends the run.

#![cfg(target_os = "linux")]

mod common;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Believer, DECLARATION, Stage, entry_at};
use diogenes_plan::gnome::GnomeColumnViewPlan;
use diogenes_plan::{PlanLabel, PlannedColumnMemory, PlannedSortOffer, PlannedWidthMemory};
use diogenes_realise_gnome::GnomeWindowMemory;
use diogenes_realise_gnome::collection::{GnomeSteadyList, LONGEST_SPLICE_IN_ONE_SIGNAL};
use diogenes_store::testing::{COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_SIZE, CountingWaker, SyntheticCollection, SyntheticStep};
use diogenes_store::{
    CellValue, DerivationRequest, Effect, EntryId, Intent, RowRanges, SelectionEdit, SnapshotRow, SortSpec, Splice, StoreDiagnostic,
};
use diogenes_ui_model::{ColumnId, SortDirection};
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

/// A list whose plan has this in place of the platform's own.
fn stage_that_offers(offer: PlannedSortOffer) -> Stage {
    glib::log_set_always_fatal(glib::LogLevels::LEVEL_CRITICAL | glib::LogLevels::LEVEL_ERROR);
    let plan = GnomeColumnViewPlan { sort_offer: offer, ..common::plan() };
    let stage = Stage::planned(Arc::new(CountingWaker::default()), &plan);
    stage.show(SyntheticCollection::new(DECLARATION).entries(400).folder_every(4).snapshot());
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

/// Has the adapter hear of a key, which this does not press: no test can.
fn hear_of_a_key(stage: &Stage) {
    let listeners = stage.adapter.column_view().observe_controllers();
    let keys: gtk::EventControllerKey = listeners.iter::<glib::Object>().filter_map(|one| one.ok().and_downcast()).next().expect("the adapter listens to keys");
    keys.emit_by_name::<bool>("key-pressed", &[&0_u32, &0_u32, &gtk::gdk::ModifierType::empty()]);
}

/// As a key does that moves the focus there.
fn focus(stage: &Stage, position: u32) {
    hear_of_a_key(stage);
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
    // All but the name, those that are there as well.
    assert!(columns.iter().all(|column| column.header_menu().is_some_and(|menu| menu.n_items() == 4)));
    assert_eq!(visible(), 4);
    WidgetExt::activate_action(view, "columns.kind", None).unwrap();
    assert_eq!(visible(), 5);
    assert!(labels(view.upcast_ref()).contains(&"Kind".to_owned()));
    WidgetExt::activate_action(view, "columns.kind", None).unwrap();
    assert_eq!(visible(), 4);
}

/// By which of these three a command may sort: the size, the time, and the kind, which is not there at first.
fn offered(stage: &Stage) -> [bool; 3] {
    [COLUMN_SIZE, COLUMN_MODIFIED, ColumnId("kind")].map(|column| stage.adapter.columns().can_be_sorted_by(column))
}

/// 0063 sections 1 and 4, with GNOME's own value.
#[gtk::test]
fn the_order_stays_if_the_column_it_is_by_is_put_away() {
    let stage = stage_with(400, 4);
    let _shown = Shown::new(&stage);
    let view = stage.adapter.column_view();
    let sort = || stage.view(|view| *view.sort_requested(stage.document, DECLARATION.id).unwrap());
    let by_size = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending };
    let on_size = [("Size".to_owned(), "descending")];

    stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: DECLARATION.id, sort: by_size });
    stage.turn();
    assert_eq!((arrows(&stage), offered(&stage)), (on_size.to_vec(), [true, true, false]));
    WidgetExt::activate_action(view, "columns.size", None).unwrap();
    stage.turn();
    assert_eq!((sort(), offered(&stage)), (by_size, [true, true, false]), "what it is sorted by is still offered");
    assert_eq!(arrows(&stage), [], "no title says that the list is sorted by it, for it is not");
    WidgetExt::activate_action(view, "columns.size", None).unwrap();
    stage.turn();
    assert_eq!((sort(), arrows(&stage)), (by_size, on_size.to_vec()), "and with the column the arrow is back");

    // By another, one that is away is offered no longer.
    WidgetExt::activate_action(view, "columns.size", None).unwrap();
    let by_time = SortSpec { column: COLUMN_MODIFIED, direction: SortDirection::Descending };
    stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: DECLARATION.id, sort: by_time });
    stage.turn();
    assert_eq!((arrows(&stage), offered(&stage)), (vec![("Modified".to_owned(), "descending")], [false, true, false]));

    // "Reset Columns" says nothing about the order either.
    WidgetExt::activate_action(view, "columns.modified", None).unwrap();
    stage.adapter.columns().as_planned();
    stage.turn();
    assert_eq!((sort(), arrows(&stage)), (by_time, vec![("Modified".to_owned(), "descending")]));
}

/// 0063 section 5: with a value that is not GNOME's own, `ShownColumns`, by which alone one can tell that the plan is read.
#[gtk::test]
fn a_list_goes_back_to_its_own_order_if_the_column_it_is_sorted_by_is_put_away() {
    let stage = stage_that_offers(PlannedSortOffer::ShownColumns);
    let _shown = Shown::new(&stage);
    let view = stage.adapter.column_view();
    let sort = || stage.view(|view| *view.sort_requested(stage.document, DECLARATION.id).unwrap());
    let own = SortSpec { column: DECLARATION.default_sort.0, direction: DECLARATION.default_sort.1 };
    let by_size = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending };

    stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: DECLARATION.id, sort: by_size });
    WidgetExt::activate_action(view, "columns.ratio", None).unwrap();
    assert_eq!(sort(), by_size, "another column says nothing about the order");
    WidgetExt::activate_action(view, "columns.size", None).unwrap();
    assert_eq!((sort(), offered(&stage)), (own, [false, true, false]));
    WidgetExt::activate_action(view, "columns.size", None).unwrap();
    assert_eq!(sort(), own, "and it stays when the column is back");
    assert!(WidgetExt::activate_action(view, "columns.name", None).is_err(), "the column with the icon cannot be put away");
}

/// What is in a row that is shown, one for each column that is: its label, and for the name the box with that in its first line.
fn contents_of_a_row(stage: &Stage) -> Vec<gtk::Widget> {
    fn cells(under: &gtk::Widget, found: &mut Vec<gtk::Widget>) {
        if under.type_().name() == "DiogenesGnomeCollectionCell" {
            found.push(under.last_child().expect("a cell has something in it"));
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

fn labels_of_a_row(stage: &Stage) -> Vec<gtk::Label> {
    let first = |content: gtk::Widget| std::iter::successors(Some(content), WidgetExt::first_child).find_map(|within| within.downcast().ok());
    contents_of_a_row(stage).into_iter().map(|content| first(content).expect("a label, or boxes that begin with one")).collect()
}

fn widths_of_a_row(stage: &Stage) -> Vec<i32> {
    contents_of_a_row(stage).iter().map(WidgetExt::width).collect()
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
    // libadwaita draws nothing at an edge beyond which there is nothing.
    assert!(["undershoot-start", "undershoot-end"].iter().all(|edge| stage.adapter.widget().has_css_class(edge)), "and the edge says so");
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
    let widths = widths_of_a_row(&stage);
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

/// The titles with an arrow, each with which way it points: GTK gives the widget `sort-indicator` of any other the class `unsorted`.
fn arrows(stage: &Stage) -> Vec<(String, &'static str)> {
    fn look(under: &gtk::Widget, title: &str, found: &mut Vec<(String, &'static str)>) {
        // That of a column that is put away stays where it was, and is hidden.
        if !under.is_visible() {
            return;
        }
        let title = if under.type_().name() == "GtkColumnViewTitle" { labels(under).concat() } else { title.to_owned() };
        if under.css_name() == "sort-indicator" {
            found.extend(["ascending", "descending"].into_iter().filter(|way| under.has_css_class(way)).map(|way| (title.clone(), way)));
        }
        let mut child = under.first_child();
        while let Some(next) = child {
            look(&next, &title, found);
            child = next.next_sibling();
        }
    }
    let mut found = Vec::new();
    look(stage.adapter.column_view().upcast_ref(), "", &mut found);
    found
}

/// 0063 section 4: the title that the list was sorted by before says so no longer, whoever asked for another order.
#[gtk::test]
fn one_title_has_an_arrow_whoever_has_sorted() {
    let stage = stage_with(40, 4);
    let _shown = Shown::new(&stage);
    let one = |title: &str, way| vec![(title.to_owned(), way)];
    let sorted_by_command = |column, direction| {
        stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: COLLECTION, sort: SortSpec { column, direction } });
        stage.turn();
        arrows(&stage)
    };
    assert_eq!(arrows(&stage), one("Name", "ascending"), "the declared default");
    assert_eq!(sorted_by_command(COLUMN_SIZE, SortDirection::Descending), one("Size", "descending"));
    assert_eq!(sorted_by_command(COLUMN_SIZE, SortDirection::Ascending), one("Size", "ascending"));
    assert_eq!(sorted_by_command(COLUMN_MODIFIED, SortDirection::Ascending), one("Modified", "ascending"));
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

/// 0047 item 11. An archive in no order: the row that is first when the list gets the keyboard is not first for long, and
/// nobody has chosen it.
#[gtk::test]
fn a_shuffled_archive_stays_at_its_beginning_while_its_rows_arrive_and_when_it_is_sorted() {
    let stage = stage_with(200, 1);
    let shown = Shown::new(&stage);
    let scrolled = || stage.adapter.widget().vadjustment().value();
    stage.adapter.column_view().grab_focus();
    shown.settle();
    let was_first = entry_at(stage.adapter.model(), 0);
    assert_eq!(stage.adapter.focused_entry(), Some(was_first), "GTK has put the focus on the first row, or this test shows nothing");

    // Others come before it, and more behind.
    for _ in 0..3 {
        stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 10_000)));
        shown.settle();
        assert_eq!(scrolled(), 0.0, "while rows arrive");
    }
    assert_eq!(stage.adapter.focused_entry(), Some(entry_at(stage.adapter.model(), 0)), "the arrow keys go on from what is on the screen");
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(scrolled(), 0.0, "after a sort");
    assert!(shown.list_has_focus(&stage));

    // Without the keyboard it is the same.
    assert!(shown.elsewhere.grab_focus());
    stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 10_000)));
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(scrolled(), 0.0);

    stage.adapter.column_view().grab_focus();
    shown.settle();
    // Whoever has scrolled is looking at something, and rows that come above it do not push it away.
    stage.adapter.widget().vadjustment().set_value(5_000.0);
    shown.settle();
    stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 100)));
    shown.settle();
    assert!(scrolled() > 5_000.0, "it is at {}", scrolled());

    // The row that GTK gave the focus is not the first any more, and still nobody has chosen it. To follow it would lead to the far end.
    let place = stage.adapter.focused_entry().expect("the list had the keyboard");
    assert_ne!(entry_at(stage.adapter.model(), 0), place, "or this shows nothing");
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(scrolled(), 0.0, "a sort shows the beginning");
}

/// A row that somebody has gone to is theirs, though nothing is selected and though it was the first.
#[gtk::test]
fn a_row_that_somebody_went_to_with_a_key_is_followed() {
    let stage = stage_with(20_000, 1);
    let shown = Shown::new(&stage);
    stage.adapter.column_view().grab_focus();
    shown.settle();

    // A key that does nothing in the list, as Ctrl+F.
    hear_of_a_key(&stage);
    shown.settle();
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(stage.adapter.widget().vadjustment().value(), 0.0, "nobody has gone anywhere");

    focus(&stage, 3);
    shown.settle();
    let gone_to = entry_at(stage.adapter.model(), 3);
    assert_eq!(stage.adapter.focused_entry(), Some(gone_to));
    stage.step(&SyntheticStep::Reverse);
    shown.settle();
    assert_eq!(stage.adapter.focused_entry(), Some(gone_to));
    assert!(stage.adapter.widget().vadjustment().value() > 10_000.0);
}

/// 0047 item 1. What comes above the list takes its height from it, and the rows stay where they are on the screen.
/// Otherwise whatever comes after a list of a hundred thousand rows is a hundred thousand presses away.
#[gtk::test]
fn tab_leads_out_of_the_list_and_not_to_its_next_row() {
    let stage = stage();
    let shown = Shown::new(&stage);
    stage.show(SyntheticCollection::new(DECLARATION).entries(300).folder_every(10).snapshot());
    shown.settle();
    for direction in [gtk::DirectionType::TabForward, gtk::DirectionType::TabBackward] {
        focus(&stage, 3);
        shown.settle();
        assert!(shown.list_has_focus(&stage));
        shown.window.child_focus(direction);
        assert!(!shown.list_has_focus(&stage), "{direction:?}");
    }
}

#[gtk::test]
fn rows_stay_under_the_pointer_when_something_comes_above_them() {
    for from_the_top in [0.0, 333.0, 7_000.0, f64::MAX] {
        let stage = stage_with(1_000, 1);
        let above = gtk::Box::builder().height_request(47).visible(false).build();
        let steady = GnomeSteadyList::new(stage.adapter.widget());
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&above);
        content.append(&steady);
        let window = gtk::Window::builder().default_width(700).default_height(400).child(&content).build();
        window.present();
        let shown = Shown { window, elsewhere: gtk::Button::new() };
        shown.settle();
        let along = stage.adapter.widget().vadjustment();
        along.set_value(from_the_top.min(along.upper()));
        shown.settle();
        // Where on the screen the first row in view is, by where the list is and how far it is scrolled.
        let on_the_screen = || f64::from(steady.compute_bounds(&content).unwrap().y()) - along.value();
        let before = on_the_screen();

        // Nobody's pointer is over it, so the rows go down.
        steady.hold();
        above.set_visible(true);
        shown.settle();
        assert!((on_the_screen() - before).abs() > 1.0 || from_the_top == f64::MAX, "at {from_the_top} nothing moved, so this shows nothing");
        above.set_visible(false);
        shown.settle();
        along.set_value(from_the_top.min(along.upper()));
        shown.settle();

        // In every frame that is drawn: what a callback finds is the layout of the one before.
        let furthest = Rc::new(Cell::new(0.0_f64));
        let (seen, along_too, content_too) = (Rc::clone(&furthest), along.clone(), content.clone());
        let looks = steady.add_tick_callback(move |steady, _| {
            let at = f64::from(steady.compute_bounds(&content_too).unwrap().y()) - along_too.value();
            seen.set(seen.get().max((at - before).abs()));
            glib::ControlFlow::Continue
        });
        steady.hold_as_if_the_pointer_were_over_it();
        above.set_visible(true);
        shown.settle();
        looks.remove();
        assert!((on_the_screen() - before).abs() < 1.0, "at {from_the_top} the rows went from {before} to {}", on_the_screen());
        assert!(furthest.get() < 1.0, "at {from_the_top} they were away by {} for a frame", furthest.get());
        assert_eq!(stage.adapter.widget().height(), 400 - 47);
        // It holds for that change and for no other.
        above.set_visible(false);
        shown.settle();
    }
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
            row_in_doubt: &common::row_in_doubt(),
            spelled_name: &common::spelled_name(),
            found: Some(&common::found()),
            messages: &[],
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

/// While a page stands in its place the list is out of the window, and goes on hearing of rows.
#[gtk::test]
fn a_list_that_is_out_of_its_window_goes_on() {
    for has_a_place in [true, false] {
        let stage = stage_with(400, 4);
        let shown = Shown::new(&stage);
        let content = shown.window.child().and_downcast::<gtk::Box>().unwrap();
        for _ in 0..3 {
            if has_a_place {
                focus(&stage, 3);
            } else {
                stage.adapter.column_view().grab_focus();
            }
            shown.settle();
            stage.step(&SyntheticStep::Splice(splice(None, 0, stage.adapter.model().n_items(), 0)));
            content.remove(stage.adapter.widget());
            shown.settle();
            stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 40)));
            content.append(stage.adapter.widget());
            stage.adapter.column_view().grab_focus();
            shown.settle();
            assert!(labels(stage.adapter.column_view().upcast_ref()).len() > 40, "the rows are shown");
            stage.check_against_snapshot();
        }
    }
}

// ---- which columns there are (0056) ----------------------------------------

/// `name -kind size`: one that is not there has a `-`.
fn arranged(stage: &Stage) -> String {
    let there = stage.adapter.columns().there();
    there.iter().map(|there| format!("{}{}", if there.is_there { "" } else { "-" }, there.column.0)).collect::<Vec<_>>().join(" ")
}

const AS_PLANNED: &str = "name size modified ratio -kind";

#[gtk::test]
fn a_column_changes_places_whether_it_is_there_or_not() {
    let stage = stage_with(40, 4);
    let shown = Shown::new(&stage);
    let columns = stage.adapter.columns();
    let heard = Rc::new(Cell::new(0));
    let hears = Rc::clone(&heard);
    columns.follow(move |_| hears.set(hears.get() + 1));
    assert_eq!(arranged(&stage), AS_PLANNED);

    columns.step(COLUMN_SIZE, true);
    assert_eq!((arranged(&stage).as_str(), heard.get()), ("name modified size ratio -kind", 1), "one change is heard of once");
    columns.show(COLUMN_SIZE, false);
    columns.step(COLUMN_SIZE, true);
    columns.show(COLUMN_SIZE, true);
    assert_eq!(arranged(&stage), "name modified ratio size -kind", "one that is away keeps its place, and can be moved");

    // At either end there is nothing to change places with, and nobody moves the name.
    let before = heard.get();
    columns.step(COLUMN_MODIFIED, false);
    columns.step(ColumnId("kind"), true);
    columns.step(COLUMN_NAME, true);
    assert_eq!((arranged(&stage).as_str(), heard.get()), ("name modified ratio size -kind", before));

    // As a drag does it: GTK takes it out and puts it in, and of the moment between nobody hears.
    let view = stage.adapter.column_view();
    let name = view.columns().item(0).and_downcast::<gtk::ColumnViewColumn>().unwrap();
    view.insert_column(2, &name);
    assert_eq!((arranged(&stage).as_str(), heard.get()), ("modified ratio name size -kind", before + 1));
    // The name stands still between two that change places over it.
    columns.step(COLUMN_SIZE, false);
    assert_eq!(arranged(&stage), "modified size name ratio -kind");
    shown.settle();
    stage.check_against_snapshot();
}

/// The arrow is on the column, and the column may go for a walk.
#[gtk::test]
fn a_list_stays_sorted_by_a_column_that_is_moved() {
    let stage = stage_with(40, 4);
    let _shown = Shown::new(&stage);
    stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: COLLECTION, sort: SortSpec { column: COLUMN_SIZE, direction: SortDirection::Descending } });
    stage.turn();
    stage.adapter.columns().step(COLUMN_SIZE, true);
    stage.turn();
    let sorter = stage.adapter.column_view().sorter().and_downcast::<gtk::ColumnViewSorter>().unwrap();
    assert_eq!(sorter.primary_sort_column().and_then(|column| column.id()).as_deref(), Some("size"));
    assert_eq!(sorter.primary_sort_order(), gtk::SortType::Descending);
    assert_eq!(stage.store.with(|store| store.view().sort_requested(stage.document, COLLECTION).unwrap().column), COLUMN_SIZE);
}

/// 0056 section 5: hide and move; a new view has it; reset; a new view is the plan's first one.
#[gtk::test]
fn a_new_list_has_the_columns_that_were_chosen_last_until_they_are_reset() {
    static KEPT: PlannedColumnMemory = PlannedColumnMemory {
        remembered_as: Cow::Borrowed("rows-columns"),
        widths: PlannedWidthMemory::EndsWithTheWindow,
        reset: PlanLabel::platform("Reset Columns"),
        because: diogenes_plan::Because::Authored { reason: "a test has no definition a plan could be resolved from" },
    };
    let memory = GnomeWindowMemory::default();
    let begun = || {
        let stage = stage_with(40, 4);
        memory.begin_columns(stage.adapter.columns(), &KEPT);
        stage
    };

    let first = begun();
    assert_eq!(arranged(&first), AS_PLANNED);
    first.adapter.columns().show(COLUMN_SIZE, false);
    first.adapter.columns().show(ColumnId("kind"), true);
    first.adapter.columns().step(ColumnId("kind"), false);
    let left = "name -size modified kind ratio";
    assert_eq!(arranged(&first), left);

    let second = begun();
    assert_eq!(arranged(&second), left);
    // Each has its own.
    second.adapter.columns().show(COLUMN_MODIFIED, false);
    assert_eq!(arranged(&first), left);
    assert_eq!(arranged(&begun()), "name -size -modified kind ratio", "the last change counts");

    memory.reset_columns(second.adapter.columns(), &KEPT);
    assert_eq!(arranged(&second), AS_PLANNED);
    assert!(memory.columns("rows-columns").is_empty(), "the plan's columns are not written down, so that a later version's are seen");
    assert_eq!(arranged(&begun()), AS_PLANNED);
}

/// The declared order may be by a column that somebody has put away for good. Then the plan says what becomes of it.
#[gtk::test]
fn a_list_begins_sorted_by_a_column_that_is_not_there_only_if_the_plan_keeps_orders() {
    for (offer, sorted_by) in [(PlannedSortOffer::ShownColumnsAndTheOneInForce, COLUMN_SIZE), (PlannedSortOffer::EverySortable, COLUMN_SIZE), (PlannedSortOffer::ShownColumns, COLUMN_NAME)] {
        let stage = stage_that_offers(offer);
        let sort = SortSpec { column: COLUMN_SIZE, direction: SortDirection::Ascending };
        stage.store.dispatch(Intent::SortRequested { document: stage.document, collection: COLLECTION, sort });
        stage.adapter.columns().begin_with(&["name".to_owned(), "-size".to_owned()], "a-test");
        stage.turn();
        assert_eq!(stage.store.with(|store| store.view().sort_requested(stage.document, COLLECTION).unwrap().column), sorted_by, "{offer:?}");
        assert_eq!(arranged(&stage), "name -size modified ratio -kind", "what was not known is as planned");
    }
}
