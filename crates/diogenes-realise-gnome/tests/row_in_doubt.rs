//! What a list makes of a row that is in doubt (0050 section 5), in a window as wide as somebody has it, with the store's own derivations:
//!
//! ```sh
//! tools/headless-run --desktop gnome -- cargo test -p diogenes-realise-gnome
//! ```
//!
//! Any critical message from GTK or GLib ends the run.

#![cfg(target_os = "linux")]

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{AdapterSink, DECLARATION, IN_DOUBT};
use diogenes_plan::gnome::GnomeRowMarkPlace;
use diogenes_realise_gnome::collection::{GnomeCollectionAdapter, GnomeCollectionAdapterParts};
use diogenes_store::job::JobId;
use diogenes_store::testing::{
    COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, CountingWaker, OPERATION_OPEN, RecordingApplication, RecordingSettingStorage, SYNTHETIC_APP, entry_record, job_finds, job_has_compared, job_has_listed,
};
use diogenes_store::{
    AppState, DerivationWorkers, DocumentLocation, Effect, EffectExecutor, EntryArrangement, EntryFact, EntryPresentation, Intent, Message, NoFactSource, RequestOrigin, Store, StoreHandle, StoreInbox, StoreInstanceNonce,
    StoreState, StoreTuning, StoreView,
};
use diogenes_ui_model::{ColumnId, Platform};
use gtk::glib;
use gtk::prelude::*;

const SHORT: &str = "abc";
const LONG: &str = "a photograph of the harbour in the last light of a long evening.jpg";
const FOLDER: &str = "scans/";
/// Far from the first two.
const FAR_BELOW: &str = "file 300.txt";
/// The numbers of those four in the archive.
const DOUBTFUL: [u64; 4] = [0, 1, 2, 300];
const ENTRIES: u64 = 400;
/// Its label is a few pixels wide, and has nothing to see in it (0071).
const BLANKS: &str = "   ";

/// Derives as an app does. Whoever tests lists the archive.
#[derive(Debug, Clone)]
struct Deriving {
    workers: Rc<RefCell<DerivationWorkers>>,
    lists: Rc<RefCell<Vec<JobId>>>,
}

impl EffectExecutor for Deriving {
    fn execute(&mut self, effect: Effect, _view: StoreView<'_>) {
        match effect {
            Effect::Derive(request) => self.workers.borrow_mut().submit(request),
            Effect::DeriveFacts(request) => self.workers.borrow_mut().derive_facts(request),
            Effect::StartJob(request) => self.lists.borrow_mut().push(request.id),
            // It opens one archive, and nothing waits to be told where that is.
            Effect::CommandJob { .. } | Effect::FindPlaces { .. } => {}
        }
    }
}

/// An archive in a window.
#[derive(Debug)]
struct Archive {
    store: StoreHandle,
    listing: JobId,
    adapter: Rc<GnomeCollectionAdapter>,
    window: gtk::Window,
}

impl Drop for Archive {
    fn drop(&mut self) {
        self.window.destroy();
    }
}

impl Archive {
    /// It has been listed, and nothing in it is in doubt so far.
    fn new(place: GnomeRowMarkPlace, width: i32) -> Self {
        glib::log_set_always_fatal(glib::LogLevels::LEVEL_CRITICAL | glib::LogLevels::LEVEL_ERROR);
        let facts = [(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size), (COLUMN_MODIFIED, EntryFact::Modified), (COLUMN_RATIO, EntryFact::PackedRatio), (ColumnId("kind"), EntryFact::Kind)];
        let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new(facts) };
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let tuning = StoreTuning { listing_cadence: Duration::ZERO, ..Default::default() };
        let workers = DerivationWorkers::new(&SYNTHETIC_APP, presentation, Arc::new(NoFactSource), inbox.clone(), &tuning);
        let lists: Rc<RefCell<Vec<JobId>>> = Rc::default();
        let executor = Deriving { workers: Rc::new(RefCell::new(workers)), lists: Rc::clone(&lists) };
        let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application };
        let store = StoreHandle::new(Store::new(state, Box::new(executor), Box::new(RecordingSettingStorage::default()), inbox, tuning));
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/shore.zip".into())], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().documents().next()).expect("the recording application opens what it is asked to");

        let mut row_in_doubt = common::row_in_doubt();
        row_in_doubt.place = place;
        let adapter = Rc::new(GnomeCollectionAdapter::new(GnomeCollectionAdapterParts {
            store: store.clone(),
            document,
            declaration: DECLARATION,
            plan: &common::plan(),
            phrases: SYNTHETIC_APP.phrases,
            row_in_doubt: &row_in_doubt,
            spelled_name: &common::spelled_name(),
            found: Some(&common::found()),
            messages: SYNTHETIC_APP.messages,
        }));
        let window = gtk::Window::builder().default_width(width).default_height(400).child(adapter.widget()).build();
        window.present();

        let listing = lists.borrow()[0];
        let archive = Self { store, listing, adapter, window };
        let names = [SHORT.to_owned(), LONG.to_owned(), FOLDER.to_owned(), BLANKS.to_owned()].into_iter().chain((4..ENTRIES).map(|at| format!("file {at:03}.txt")));
        archive.send(job_finds(listing, names.zip(0..).map(|(name, at)| entry_record(at, &name)).collect()));
        archive.send(job_has_listed(listing, ENTRIES));
        archive.until("every row", |archive| u64::from(archive.adapter.model().n_items()) == ENTRIES);
        assert_eq!(archive.window.width(), width);
        archive
    }

    fn send(&self, message: Message) {
        self.store.inbox().post(message);
    }

    fn settle(&self) {
        let until = Instant::now() + Duration::from_millis(200);
        while Instant::now() < until {
            self.store.run_turn(&mut AdapterSink(Rc::clone(&self.adapter)));
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        while !holds(self) {
            assert!(began.elapsed() < Duration::from_secs(20), "never came: {what}");
            self.settle();
        }
        self.settle();
    }

    fn doubts(&self) {
        self.send(job_has_compared(self.listing, ENTRIES, DOUBTFUL));
        self.until("the doubt", |archive| !archive.marks_shown().is_empty());
    }

    fn scroll_to(&self, row: u32) {
        self.adapter.column_view().scroll_to(row, None, gtk::ListScrollFlags::NONE, None);
        self.settle();
    }

    /// Where it is in the list, which is in the order of the names.
    fn row_of(&self, name: &str) -> u32 {
        let name = name.trim_end_matches('/');
        let (snapshot, model) = (self.adapter.model().shown_snapshot().unwrap(), self.adapter.model());
        let is_it = |at: &u32| matches!(snapshot.cell(common::entry_at(model, *at), COLUMN_NAME), diogenes_store::CellValue::Text(text) if text == name);
        (0..model.n_items()).find(is_it).unwrap_or_else(|| panic!("no row {name}"))
    }

    /// Every cell that is seen, column by column in every row.
    fn cells(&self) -> Vec<gtk::Widget> {
        let mut cells = Vec::new();
        all_below(self.adapter.column_view().upcast_ref(), &mut |widget| {
            if widget.type_().name() == "DiogenesGnomeCollectionCell" && widget.is_mapped() {
                cells.push(widget.clone());
            }
        });
        cells
    }

    /// The cells of the names that are seen, as they are.
    fn names(&self) -> Vec<NameCell> {
        self.cells().into_iter().filter(|cell| cell.first_child().is_some_and(|first| first.is::<gtk::Image>())).map(NameCell::of).filter(|name| !name.says().is_empty()).collect()
    }

    fn name(&self, says: &str) -> NameCell {
        let says = says.trim_end_matches('/');
        self.names().into_iter().find(|name| name.says() == says).unwrap_or_else(|| panic!("{says} is not seen; there are {:?}", self.names().iter().map(NameCell::says).collect::<Vec<_>>()))
    }

    fn marks_shown(&self) -> Vec<String> {
        self.names().iter().filter(|name| name.mark.is_visible()).map(NameCell::says).collect()
    }

    /// The width of every column, and how wide all is that can be scrolled to.
    fn widths(&self) -> (Vec<i32>, f64) {
        let columns = self.adapter.column_view().columns().iter::<gtk::ColumnViewColumn>().filter(|column| column.as_ref().unwrap().is_visible()).count();
        (self.cells().iter().take(columns).map(|cell| cell.parent().expect("a cell is in GTK's").width()).collect(), self.adapter.widget().hadjustment().upper())
    }
}

/// The cell with the icon.
#[derive(Debug)]
struct NameCell {
    cell: gtk::Widget,
    icon: gtk::Image,
    label: gtk::Label,
    mark: gtk::Image,
}

impl NameCell {
    fn of(cell: gtk::Widget) -> Self {
        let (mut images, mut labels) = (Vec::new(), Vec::new());
        all_below(&cell, &mut |widget| {
            images.extend(widget.clone().downcast::<gtk::Image>());
            labels.extend(widget.clone().downcast::<gtk::Label>());
        });
        let [icon, mark] = images.try_into().expect("the icon and the mark");
        Self { cell, icon, mark, label: labels.remove(0) }
    }

    fn says(&self) -> String {
        self.label.text().into()
    }

    fn is_cut(&self) -> bool {
        self.label.layout().is_ellipsized()
    }

    /// From where to where a part of it is, from its left edge.
    fn along(&self, part: &impl IsA<gtk::Widget>) -> (f32, f32) {
        let bounds = part.compute_bounds(&self.cell).expect("they are in one window");
        (bounds.x(), bounds.x() + bounds.width())
    }
}

/// In the order in which a screen reader comes to them.
fn all_below(widget: &gtk::Widget, look: &mut impl FnMut(&gtk::Widget)) {
    look(widget);
    let mut child = widget.first_child();
    while let Some(next) = child {
        all_below(&next, look);
        child = next.next_sibling();
    }
}

const WIDTHS: [i32; 3] = [360, 460, 890];

/// The first of 0050 section 5, and what makes it true: the mark has its room from the letters.
#[gtk::test]
fn no_column_moves_when_a_doubt_comes_or_a_doubtful_row_is_scrolled_to() {
    for place in [GnomeRowMarkPlace::AfterName, GnomeRowMarkPlace::InPlaceOfTypeIcon] {
        for width in WIDTHS {
            let archive = Archive::new(place, width);
            let before = archive.widths();
            assert!(before.0.len() == 4 && before.0.iter().all(|width| *width > 0), "{before:?}");
            assert!(archive.marks_shown().is_empty());

            archive.doubts();
            assert_eq!(archive.widths(), before, "{place:?} at {width}, when the doubt comes");
            archive.scroll_to(150);
            assert!(archive.marks_shown().is_empty());
            assert_eq!(archive.widths(), before, "{place:?} at {width}, with none in view");
            archive.scroll_to(archive.row_of(FAR_BELOW));
            assert_eq!(archive.marks_shown(), [FAR_BELOW]);
            assert_eq!(archive.widths(), before, "{place:?} at {width}, with one in view again");
            archive.scroll_to(archive.row_of(LONG));
            assert_eq!(archive.widths(), before, "{place:?} at {width}, back at the long name");
        }
    }
}

#[gtk::test]
fn a_mark_stands_six_pixels_after_the_last_letter_and_is_whole_at_every_width() {
    for width in WIDTHS {
        let archive = Archive::new(GnomeRowMarkPlace::AfterName, width);
        archive.scroll_to(archive.row_of(LONG));
        let room_before = archive.name(LONG).label.width();
        archive.doubts();
        let mut left_edges = Vec::new();
        for says in [SHORT, LONG, FOLDER] {
            archive.scroll_to(archive.row_of(says));
            let name = archive.name(says);
            let ((label, last_letter), (mark, end)) = (name.along(&name.label), name.along(&name.mark));
            assert_eq!((mark - last_letter, end - mark), (6.0, 16.0), "{says} at {width}");
            assert!(end <= name.cell.width() as f32, "{says} at {width}: the mark ends at {end} of {}", name.cell.width());
            assert_eq!(label, 22.0, "{says} at {width}: the name begins where every name does");
            assert_eq!(name.is_cut(), says == LONG && width < 890, "{says} at {width}");
            left_edges.push(mark);
        }
        assert!(left_edges[0] < 60.0, "a short name has its mark beside it, and not at the end of the column: {left_edges:?}");
        archive.scroll_to(archive.row_of(LONG));
        let given_way = room_before - archive.name(LONG).label.width();
        assert_eq!(given_way, if width < 890 { 22 } else { 0 }, "at {width}");
    }
}

/// It must not be overlooked, and is never its colour alone.
#[gtk::test]
fn a_mark_is_as_large_as_it_is_drawn_for_and_not_dimmed() {
    for place in [GnomeRowMarkPlace::AfterName, GnomeRowMarkPlace::InPlaceOfTypeIcon] {
        let archive = Archive::new(place, 890);
        archive.doubts();
        let mark = archive.name(SHORT).mark;
        assert_eq!((mark.pixel_size(), mark.width(), mark.icon_name().as_deref()), (16, 16, Some("dialog-warning-symbolic")));
        assert_eq!(mark.tooltip_text().as_deref(), Some(IN_DOUBT));
        assert!(mark.has_css_class("warning"));
        let mut at = Some(mark.upcast::<gtk::Widget>());
        while let Some(widget) = at {
            assert!(!widget.has_css_class("dim-label") && !widget.has_css_class("dimmed") && widget.opacity() == 1.0, "{widget:?}");
            at = widget.parent();
        }
    }
}

/// In the tree of widgets, which is that of a screen reader: the name, and then what is said of it.
#[gtk::test]
fn the_name_comes_before_the_doubt() {
    let archive = Archive::new(GnomeRowMarkPlace::AfterName, 890);
    archive.doubts();
    let (name, mut order) = (archive.name(SHORT), Vec::new());
    all_below(&name.cell, &mut |widget| {
        if *widget == name.label || *widget == name.mark {
            order.push(widget.clone());
        }
    });
    assert_eq!(order, [name.label.clone().upcast::<gtk::Widget>(), name.mark.clone().upcast()]);
    assert_ne!(name.mark.accessible_role(), gtk::AccessibleRole::Presentation);

    // Here it would be said before the name, and the row says it.
    let archive = Archive::new(GnomeRowMarkPlace::InPlaceOfTypeIcon, 890);
    archive.doubts();
    assert_eq!(archive.name(SHORT).mark.accessible_role(), gtk::AccessibleRole::Presentation);
}

#[gtk::test]
fn a_cell_that_is_used_again_shows_what_its_row_is() {
    for place in [GnomeRowMarkPlace::AfterName, GnomeRowMarkPlace::InPlaceOfTypeIcon] {
        let archive = Archive::new(place, 890);
        archive.doubts();
        let doubtful = |says: &str| [SHORT, LONG, FOLDER.trim_end_matches('/'), FAR_BELOW].contains(&says);
        let mut marked = 0;
        for row in [150, 0, archive.row_of(FAR_BELOW), 200, archive.row_of(SHORT), archive.row_of(LONG)] {
            archive.scroll_to(row);
            for name in archive.names() {
                let (says, is_marked) = (name.says(), name.mark.is_visible());
                assert_eq!(is_marked, doubtful(&says), "{place:?}: {says}");
                assert_eq!(name.icon.is_visible(), !is_marked || place == GnomeRowMarkPlace::AfterName, "{place:?}: {says}");
                assert!(name.icon.gicon().is_some(), "{says}");
                marked += usize::from(is_marked);
            }
        }
        assert!(marked >= 4, "{marked}");
    }
}

/// As GTK asks when a pointer rests on it.
#[gtk::test]
fn a_name_that_is_cut_or_hides_something_has_a_tooltip_and_one_that_is_whole_has_none() {
    let shows_one = |name: &NameCell| name.cell.has_tooltip() && name.cell.emit_by_name::<bool>("query-tooltip", &[&1_i32, &1_i32, &false, &glib::Object::new::<gtk::Tooltip>()]);
    for (width, is_cut) in [(360, true), (890, false)] {
        let archive = Archive::new(GnomeRowMarkPlace::AfterName, width);
        archive.scroll_to(archive.row_of(LONG));
        assert_eq!(shows_one(&archive.name(LONG)), is_cut, "at {width}");
        archive.scroll_to(archive.row_of(SHORT));
        assert!(!shows_one(&archive.name(SHORT)), "at {width}");
        archive.scroll_to(archive.row_of(BLANKS));
        let blanks = archive.name(BLANKS);
        assert!(shows_one(&blanks) && !blanks.label.has_tooltip(), "at {width}: it is the cell's, for the label is {} wide and the cell {}", blanks.label.width(), blanks.cell.width());
    }
}
