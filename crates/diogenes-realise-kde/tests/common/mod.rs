//! A store with a synthetic collection, and an adapter that shows it in a window, for
//! the tests and for the example `kde-collection-at-scale`. No archive and no shell.

#![allow(dead_code, reason = "each binary that includes this uses a part of it")]

use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{
    KdeApplication, KdeApplicationIdentity, KdeMainWindowMethods, KdeQtParented, KdeRowId, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods,
    new_xml_gui_window, qt,
};
use diogenes_plan::kde::{KdeActivationGesture, KdeCollectionExtent, KdeColumnPlan, KdeColumnWidth, KdeCurrentRowReveal, KdeFilesNotShownCell, KdeFolderOnTheWay, KdeIconName, KdeOutwardArrowOnOpenFolder, KdePartlyShownPlan, KdeRowInDoubtPlan, KdeRowsLookedAt, KdeScrollStep, KdeSortWords, KdeSpelledNamePlan, KdeTextElide, KdeTreeViewPlan, KdeViewPlaceholderPlan, KdeViewWithoutRowsPlan};
use diogenes_plan::{Because, PlanLabel, PlanMessage, PlanMessageText, PlannedColumnMemory, PlannedSortOffer, PlannedWidthMemory, PlanTold};
use diogenes_realise_kde::collection::{KdeCollectionAdapter, KdeCollectionAdapterParts, KdeCollectionSearch};
use diogenes_store::testing::{self, RecordingApplication, RecordingExecutor, SYNTHETIC_APP, SyntheticStep};
use diogenes_store::{
    AppState, CellValue, ChangeSink, CollectionSnapshot, DerivationRequest, DocumentId, DocumentLocation, Effect, EntryId, Intent, RequestOrigin,
    SnapshotRow, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning, StoreTurn, StoreView, UiThreadWaker,
};
use diogenes_ui_model::{EmptyListCase, CollectionDeclaration, ColumnId, Platform};

pub static DECLARATION: &CollectionDeclaration = &SYNTHETIC_APP.collections[0];

const BECAUSE: Because = Because::Authored { reason: "a test has no definition a plan could be resolved from" };

pub fn identity(component_name: &'static str) -> KdeApplicationIdentity<'static> {
    KdeApplicationIdentity {
        component_name,
        translation_domain: component_name,
        display_name: "Rows of a Store",
        version: "0.0.0",
        short_description: "Shows a synthetic collection",
        organization_domain: "example.org",
        desktop_file_name: "org.example.rows-of-a-store",
        bug_address: "https://example.org/bugs",
        licence: "EUPL-1.2",
        copyright: "",
        homepage: "",
        authors: &[],
    }
}

fn column(column: ColumnId, title: &'static str, width: KdeColumnWidth) -> KdeColumnPlan {
    KdeColumnPlan { column, title: PlanLabel::platform(title), width, shows_icon: false, initially_visible: true, sort_words: Some(KdeSortWords { ascending: PlanLabel::platform("A-Z"), descending: PlanLabel::platform("Z-A") }), because: BECAUSE }
}

pub fn row_in_doubt() -> KdeRowInDoubtPlan {
    let description = PlanMessage { text: PlanMessageText::Platform { text: "It is in doubt".into() }, shows_final_full_stop: true };
    KdeRowInDoubtPlan { emblem: KdeIconName("emblem-warning".into()), description, because: BECAUSE }
}

/// As `diogenes-idiom-kde`'s rules have it.
pub fn spelled_name() -> KdeSpelledNamePlan {
    KdeSpelledNamePlan {
        spoken: PlanLabel::platform("Spelled out: {parts}"),
        one_space: PlanLabel::platform("1 space"),
        several_spaces: PlanLabel::platform("{count} spaces"),
        one_character: PlanLabel::platform("character {number}"),
        several_characters: PlanLabel::platform("{count} times character {number}"),
        because: BECAUSE,
    }
}

/// As `diogenes-idiom-kde`'s rules have it.
pub fn partly_shown() -> KdePartlyShownPlan {
    let says = |text: &'static str| PlanMessage { text: PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: false };
    KdePartlyShownPlan {
        stands_for: KdeFolderOnTheWay::IsTheWholeFolder,
        text: says("{files} of {total} files"),
        text_of_one: says("{files} of {total} file"),
        in_a_cell: Some(KdeFilesNotShownCell { column: testing::COLUMN_SIZE, text: says("{more_files}"), because: BECAUSE }),
        because: BECAUSE,
    }
}

pub static NOTHING_IS_IN_IT: KdeViewPlaceholderPlan = KdeViewPlaceholderPlan { text: PlanLabel::platform("Nothing is in it"), because: BECAUSE };
pub static NOTHING_FOUND: KdeViewPlaceholderPlan = KdeViewPlaceholderPlan { text: PlanLabel::platform("Nothing found"), because: BECAUSE };

const NAMES: KdeColumnWidth = KdeColumnWidth::Contents { rows_looked_at: KdeRowsLookedAt::ToolkitsDefault, least_characters: 16 };

/// Written as `diogenes-idiom-kde`'s rules would have it, with its widths.
pub fn plan(shows: KdeCollectionExtent) -> KdeTreeViewPlan {
    KdeTreeViewPlan {
        collection: testing::COLLECTION,
        shows,
        columns: Cow::Owned(vec![
            KdeColumnPlan { shows_icon: true, ..column(testing::COLUMN_NAME, "Name", NAMES) },
            KdeColumnPlan {
                sort_words: Some(KdeSortWords { ascending: PlanLabel::platform("Smallest First"), descending: PlanLabel::platform("Largest First") }),
                ..column(testing::COLUMN_SIZE, "Size", KdeColumnWidth::WidestOfFormat)
            },
            column(testing::COLUMN_MODIFIED, "Modified", KdeColumnWidth::WidestOfFormat),
            column(testing::COLUMN_RATIO, "Ratio", KdeColumnWidth::WidestOfFormat),
            KdeColumnPlan { initially_visible: false, ..column(ColumnId("kind"), "Kind", KdeColumnWidth::Characters(16)) },
        ]),
        activation: testing::ACTION_SHOW_DETAILS,
        activation_gesture: KdeActivationGesture::SystemSetting,
        context_menu: None,
        opens_a_lone_folder: true,
        elides: KdeTextElide::Middle,
        scrolls_by: KdeScrollStep::Pixels,
        reveals: KdeCurrentRowReveal::Name,
        outward_arrow_on_open_folder: KdeOutwardArrowOnOpenFolder::ClosesIt,
        empty: KdeViewWithoutRowsPlan { document_is_empty: PlanTold::Told(NOTHING_IS_IN_IT.clone()), folder_is_empty: PlanTold::NotTold(BECAUSE), not_all_was_read: PlanTold::NotTold(BECAUSE) },
        sort_offer: PlannedSortOffer::EverySortable,
        column_memory: Some(PlannedColumnMemory { remembered_as: "list-columns".into(), widths: PlannedWidthMemory::Kept, reset: PlanLabel::platform("Reset Columns"), because: BECAUSE }),
    }
}

/// As much of a change sink as a collection needs.
#[derive(Debug)]
struct AdapterSink<'a>(KdeUiThread, &'a KdeCollectionAdapter);

impl ChangeSink for AdapterSink<'_> {
    fn apply(&mut self, store: &Store, turn: &StoreTurn) {
        self.1.apply(self.0, store, turn).expect("the window is open");
    }
}

#[derive(Debug)]
pub struct Stage {
    pub ui: KdeUiThread,
    pub store: StoreHandle,
    pub document: DocumentId,
    pub window: KdeQtParented<qt::KXmlGuiWindow>,
    pub adapter: Rc<KdeCollectionAdapter>,
    executor: RecordingExecutor,
}

impl Stage {
    /// An open document whose collection is empty, and its adapter in a window that
    /// is shown.
    pub fn new(ui: KdeUiThread, waker: Arc<dyn UiThreadWaker>, shows: KdeCollectionExtent) -> Self {
        let inbox = StoreInbox::new(waker);
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Kde, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let executor = RecordingExecutor::default();
        let store = StoreHandle::new(Store::new(state, Box::new(executor.clone()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, StoreTuning::default()));
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/synthetic.zip".into())], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().documents().next()).expect("the recording application opens what it is asked to");

        let window = new_xml_gui_window(ui);
        let parts = KdeCollectionAdapterParts {
            store: store.clone(),
            document,
            declaration: DECLARATION,
            plan: &plan(shows),
            row_in_doubt: &row_in_doubt(),
            spelled_name: &spelled_name(),
            search: Some(KdeCollectionSearch { opens_folders_up_to: Some(1_000), partly_shown: Some(&partly_shown()) }),
            // As the plan has it.
            without_rows: vec![(EmptyListCase::DocumentIsEmpty, &NOTHING_IS_IN_IT), (EmptyListCase::NothingFound, &NOTHING_FOUND), (EmptyListCase::NothingFoundInWhatWasRead, &NOTHING_FOUND)],
            phrases: SYNTHETIC_APP.phrases,
            messages: SYNTHETIC_APP.messages,
        };
        let adapter = KdeCollectionAdapter::new(ui, parts, |view| window.set_central_widget(ui, view)).expect("a new window is there");
        window.resize(ui, 1000, 700).expect("a new window is there");
        window.show(ui).expect("a new window is there");
        let stage = Self { ui, store, document, window, adapter: Rc::new(adapter), executor };
        stage.turn();
        stage
    }

    pub fn turn(&self) {
        self.store.run_turn(&mut AdapterSink(self.ui, &self.adapter));
    }

    /// Lays out and paints, as the event loop would.
    pub fn settle(&self) {
        KdeApplication::process_events(self.ui);
    }

    /// Gives the window another size, and lays out.
    ///
    /// On Wayland the compositor has a say. What it sends when it makes the window the active
    /// one, or confirms an earlier size, holds the size it knew then; if that crosses with our
    /// resizing it undoes it, and the window rightly has its old size again
    /// (`docs/research/kde-first-window.md`, "A size that the compositor takes back"). So this asks
    /// again until the window has the size, and whoever calls it can say what follows from that.
    pub fn resize(&self, width: i32, height: i32) {
        let started = Instant::now();
        loop {
            self.window.resize(self.ui, width, height).expect("the window is open");
            self.settle();
            let has = self.window.width(self.ui).expect("the window is open");
            if has == width {
                return;
            }
            assert!(started.elapsed() < Duration::from_secs(10), "the window was asked to be {width} wide and is {has} wide each time");
        }
    }

    pub fn view<R>(&self, read: impl FnOnce(StoreView<'_>) -> R) -> R {
        self.store.with(|store| read(store.view()))
    }

    pub fn snapshot(&self) -> Arc<CollectionSnapshot> {
        self.view(|view| view.shared_snapshot(self.document, DECLARATION.id)).expect("the document is open")
    }

    /// Posts what a worker would and stops there; `turn` shows it.
    pub fn post(&self, step: &SyntheticStep) {
        let message = self.view(|view| testing::derived(view, self.document, DECLARATION.id, step));
        self.store.inbox().post(message);
    }

    pub fn step(&self, step: &SyntheticStep) {
        self.post(step);
        self.turn();
    }

    pub fn show(&self, snapshot: Arc<CollectionSnapshot>) {
        let message = self.view(|view| testing::rebuilt(view, self.document, DECLARATION.id, snapshot));
        self.store.inbox().post(message);
        self.turn();
    }

    /// The order the store last asked its executor for.
    pub fn sort_asked_for(&self) -> Option<diogenes_store::SortSpec> {
        self.executor.take().into_iter().rev().find_map(|effect| match effect {
            Effect::Derive(DerivationRequest::Present(basis)) => Some(basis.sort),
            _ => None,
        })
    }

    /// Every row under every parent is asked of the model as Qt asks, and is the one the
    /// snapshot has there, name and all; and what Qt has selected is what the store
    /// has. O(n).
    pub fn check_against_snapshot(&self) {
        let snapshot = self.snapshot();
        assert_eq!(self.adapter.model().row_qt_sees(self.ui, KdeRowId::ROOT, snapshot.child_count(None) as usize, 0), None);
        self.check_below(&snapshot, None);

        let mut selected_by_qt: Vec<_> = self.adapter.view().selected_rows(self.ui).unwrap().into_iter().map(|range| (range.parent, range.top, range.bottom)).collect();
        selected_by_qt.sort_unstable_by_key(|&(parent, top, _)| (parent.0, top));
        let in_the_store: Vec<_> = self.view(|view| {
            let selection = view.collection_selection(self.document, DECLARATION.id).expect("the document is open");
            assert_eq!(selection.generation, snapshot.generation());
            let ranges = selection.by_parent.iter().flat_map(|(parent, rows)| {
                rows.iter().map(|rows| (parent.map_or(KdeRowId::ROOT, KdeCollectionAdapter::row_of), rows.start.get() as usize, rows.end.get() as usize - 1))
            });
            ranges.collect()
        });
        let selected_by_qt = selected_by_qt.into_iter().fold(Vec::new(), joined);
        assert_eq!(selected_by_qt, in_the_store, "what is selected");
    }

    fn check_below(&self, snapshot: &CollectionSnapshot, parent: Option<EntryId>) {
        let (model, parent_row) = (self.adapter.model(), parent.map_or(KdeRowId::ROOT, KdeCollectionAdapter::row_of));
        assert_eq!(model.row_count_qt_sees(self.ui, parent_row), snapshot.child_count(parent) as usize, "rows below {parent:?}");
        for row in 0..snapshot.child_count(parent) {
            let entry = snapshot.child_at(parent, SnapshotRow::new(row));
            let CellValue::Text(name) = snapshot.cell(entry, testing::COLUMN_NAME) else { panic!("{entry:?} has no name") };
            let seen = model.row_qt_sees(self.ui, parent_row, row as usize, 0);
            assert_eq!(seen, Some((KdeCollectionAdapter::row_of(entry), name.to_owned())), "row {row} below {parent:?}");
            if snapshot.is_expandable(entry) {
                self.check_below(snapshot, Some(entry));
            }
        }
    }
}

/// Qt may keep neighbours as two ranges.
fn joined(mut ranges: Vec<(KdeRowId, usize, usize)>, next: (KdeRowId, usize, usize)) -> Vec<(KdeRowId, usize, usize)> {
    match ranges.last_mut() {
        Some((parent, _, bottom)) if *parent == next.0 && *bottom + 1 == next.1 => *bottom = next.2,
        _ => ranges.push(next),
    }
    ranges
}
