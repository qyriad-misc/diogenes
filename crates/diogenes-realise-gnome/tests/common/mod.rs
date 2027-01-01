//! A store with a synthetic collection, and an adapter that shows it, for the tests
//! and for the example `gnome_collection_at_scale`. No archive and no shell.

#![allow(dead_code, reason = "each binary that includes this uses a part of it")]

pub mod listed;

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use diogenes_plan::gnome::{
    GnomeActivationGesture, GnomeCollectionExtent, GnomeColumnPlan, GnomeColumnViewPlan, GnomeColumnWidth, GnomeEmptyListPlan, GnomeFirstFind, GnomeFoundHeadings, GnomeFoundPlace, GnomeFoundRowsPlan, GnomeIconName, GnomeListTab, GnomeListTabPlan, GnomeRowInDoubtPlan, GnomeRowMarkPlace, GnomeSelectionIdiom, GnomeSpelledNamePlan,
};
use diogenes_plan::{Because, PlanLabel, PlanMessage, PlanMessageText, PlannedSortOffer, PlanTold};
use diogenes_realise_gnome::collection::{GnomeCollectionAdapter, GnomeCollectionAdapterParts, GnomeRowObject};
use diogenes_store::testing::{self, RecordingApplication, RecordingExecutor, SYNTHETIC_APP, SyntheticStep};
use diogenes_store::{
    AppState, ChangeSink, CollectionSnapshot, DerivationRequest, DocumentId, DocumentLocation, Effect, EntryId, Intent, RequestOrigin,
    SnapshotRow, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning, StoreTurn, StoreView, UiThreadWaker,
};
use diogenes_ui_model::{CollectionDeclaration, ColumnId, Platform};
use gtk::prelude::*;

pub static DECLARATION: &CollectionDeclaration = &SYNTHETIC_APP.collections[0];

const BECAUSE: Because = Because::Authored { reason: "a test has no definition a plan could be resolved from" };

fn column(column: ColumnId, title: &'static str, width: GnomeColumnWidth) -> GnomeColumnPlan {
    GnomeColumnPlan { column, title: PlanLabel::platform(title), width, shows_icon: false, initially_visible: true, because: BECAUSE }
}

/// Written as `diogenes-idiom-gnome`'s rules would have it, with its widths.
pub fn plan() -> GnomeColumnViewPlan {
    GnomeColumnViewPlan {
        collection: testing::COLLECTION,
        shows: GnomeCollectionExtent::OneFolder,
        columns: Cow::Owned(vec![
            GnomeColumnPlan { shows_icon: true, ..column(testing::COLUMN_NAME, "Name", GnomeColumnWidth::Expand { least_characters: 16 }) },
            column(testing::COLUMN_SIZE, "Size", GnomeColumnWidth::WidestOfFormat),
            column(testing::COLUMN_MODIFIED, "Modified", GnomeColumnWidth::WidestOfFormat),
            column(testing::COLUMN_RATIO, "Ratio", GnomeColumnWidth::WidestOfFormat),
            GnomeColumnPlan { initially_visible: false, ..column(ColumnId("kind"), "Kind", GnomeColumnWidth::Characters(16)) },
        ]),
        activation: testing::ACTION_SHOW_DETAILS,
        activation_gesture: GnomeActivationGesture::DoubleClick,
        selection: GnomeSelectionIdiom::Extended,
        tab: GnomeListTabPlan { leads: GnomeListTab::OutOfTheList, because: BECAUSE },
        context_menu: None,
        entry_transfer: None,
        sort_offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
        chooser: None,
        column_memory: None,
        empty: GnomeEmptyListPlan { icon: GnomeIconName("folder-symbolic".into()), document_is_empty: PlanTold::Told(PlanLabel::platform("Nothing")), folder_is_empty: PlanTold::Told(PlanLabel::platform("Nothing in It")), not_all_was_read: PlanTold::NotTold(BECAUSE), because: BECAUSE },
    }
}

pub fn row_in_doubt() -> GnomeRowInDoubtPlan {
    GnomeRowInDoubtPlan {
        icon: GnomeIconName("dialog-warning-symbolic".into()),
        place: GnomeRowMarkPlace::AfterName,
        description: PlanMessage { text: PlanMessageText::Platform { text: IN_DOUBT.into() }, shows_final_full_stop: true },
        because: BECAUSE,
    }
}

/// As `diogenes-idiom-gnome`'s rules have it.
pub fn spelled_name() -> GnomeSpelledNamePlan {
    GnomeSpelledNamePlan {
        spoken: PlanLabel::platform("Spelled out: {parts}"),
        one_space: PlanLabel::platform("1 space"),
        several_spaces: PlanLabel::platform("{count} spaces"),
        one_character: PlanLabel::platform("character {number}"),
        several_characters: PlanLabel::platform("{count} times character {number}"),
        because: BECAUSE,
    }
}

pub const fn found() -> GnomeFoundRowsPlan {
    const fn heading(text: &'static str) -> PlanMessage {
        PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: false }
    }
    GnomeFoundRowsPlan {
        nearest_first: true,
        first_find: GnomeFirstFind::IsSelectedUntilSomebodyChooses,
        first_find_because: BECAUSE,
        place: GnomeFoundPlace::UnderTheName,
        headings: GnomeFoundHeadings { near: heading("In {folder}"), elsewhere: heading("Elsewhere in {document}") },
        because: BECAUSE,
    }
}

pub const IN_DOUBT: &str = "In doubt.";

/// As much of a change sink as a collection needs.
#[derive(Debug, Clone)]
pub struct AdapterSink(pub Rc<GnomeCollectionAdapter>);

impl ChangeSink for AdapterSink {
    fn apply(&mut self, store: &Store, turn: &StoreTurn) {
        self.0.apply(store, turn);
    }
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub store: StoreHandle,
    pub document: DocumentId,
    pub adapter: Rc<GnomeCollectionAdapter>,
    executor: RecordingExecutor,
}

impl Stage {
    /// An open document whose collection is empty, and its adapter.
    pub fn new(waker: Arc<dyn UiThreadWaker>) -> Self {
        Self::planned(waker, &plan())
    }

    /// The same, with a list that somebody has planned otherwise.
    pub fn planned(waker: Arc<dyn UiThreadWaker>, plan: &GnomeColumnViewPlan) -> Self {
        let inbox = StoreInbox::new(waker);
        let state = AppState {
            store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)),
            application: RecordingApplication::default(),
        };
        let executor = RecordingExecutor::default();
        let store = StoreHandle::new(Store::new(state, Box::new(executor.clone()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, StoreTuning::default()));
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/synthetic.zip".into())], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().documents().next()).expect("the recording application opens what it is asked to");
        let adapter = GnomeCollectionAdapter::new(GnomeCollectionAdapterParts {
            store: store.clone(),
            document,
            declaration: DECLARATION,
            plan,
            phrases: SYNTHETIC_APP.phrases,
            row_in_doubt: &row_in_doubt(),
            spelled_name: &spelled_name(),
            found: Some(&found()),
            messages: SYNTHETIC_APP.messages,
        });
        let stage = Self { store, document, adapter: Rc::new(adapter), executor };
        stage.turn();
        stage
    }

    pub fn turn(&self) {
        self.store.run_turn(&mut AdapterSink(Rc::clone(&self.adapter)));
    }

    pub fn view<R>(&self, read: impl FnOnce(StoreView<'_>) -> R) -> R {
        self.store.with(|store| read(store.view()))
    }

    pub fn snapshot(&self) -> Arc<CollectionSnapshot> {
        self.view(|view| view.shared_snapshot(self.document, DECLARATION.id)).expect("the document is open")
    }

    pub fn folder(&self) -> Option<EntryId> {
        self.view(|view| view.current_folder(self.document, DECLARATION.id))
    }

    /// Posts what a worker would and stops there; `turn` shows it.
    pub fn post(&self, step: &SyntheticStep) {
        let message = self.view(|view| testing::derived(view, self.document, DECLARATION.id, step));
        self.store.inbox().post(message);
    }

    pub fn post_rebuilt(&self, to: Arc<CollectionSnapshot>) {
        let message = self.view(|view| testing::rebuilt(view, self.document, DECLARATION.id, to));
        self.store.inbox().post(message);
    }

    pub fn step(&self, step: &SyntheticStep) {
        self.post(step);
        self.turn();
    }

    pub fn show(&self, snapshot: Arc<CollectionSnapshot>) {
        self.post_rebuilt(snapshot);
        self.turn();
    }

    /// What the store asked of its executor since the last call.
    pub fn effects(&self) -> Vec<Effect> {
        self.executor.take()
    }

    /// Answers a request for another order as far as a synthetic collection can: it can
    /// be turned around. `false`: nothing was asked, or something it cannot do.
    pub fn sort_as_asked(&self) -> bool {
        let shown = *self.snapshot().sort();
        let asked = self.effects().into_iter().rev().find_map(|effect| match effect {
            Effect::Derive(DerivationRequest::Present(basis)) => Some(basis.sort),
            _ => None,
        });
        let turns_around = asked.is_some_and(|asked| asked.column == shown.column && asked.direction != shown.direction);
        if turns_around {
            self.post(&SyntheticStep::Reverse);
        }
        turns_around
    }

    /// Every position of the list model is asked for, and is what the snapshot has there;
    /// and so is every answer about the selection. O(n), and makes a row object for each.
    pub fn check_against_snapshot(&self) {
        let (snapshot, folder, model) = (self.snapshot(), self.folder(), self.adapter.model());
        assert_eq!(model.n_items(), snapshot.child_count(folder));
        assert_eq!(model.shown_snapshot().map(|shown| shown.generation()), Some(snapshot.generation()));
        self.view(|view| {
            let selection = view.collection_selection(self.document, DECLARATION.id).expect("the document is open");
            for at in 0..model.n_items() {
                let row = SnapshotRow::new(at);
                assert_eq!(entry_at(model, at), snapshot.child_at(folder, row), "row {at}");
                assert_eq!(model.is_selected(at), selection.contains(folder, row), "whether row {at} is selected");
            }
        });
        assert!(model.item(model.n_items()).is_none());
    }
}

pub fn entry_at(model: &impl IsA<gtk::gio::ListModel>, position: u32) -> EntryId {
    model.item(position).and_downcast::<GnomeRowObject>().expect("a row object at every position").entry()
}

/// Someone who believes the signals, as GTK does: keeps a copy of the list and
/// changes it by nothing but what `items-changed` says, asking for the new rows in
/// the handler.
#[derive(Debug, Clone, Default)]
pub struct Believer {
    rows: Rc<RefCell<Vec<EntryId>>>,
    pub signals: Rc<RefCell<Vec<(u32, u32, u32)>>>,
}

impl Believer {
    pub fn of(model: &impl IsA<gtk::gio::ListModel>) -> Self {
        let believer = Self::default();
        *believer.rows.borrow_mut() = (0..model.n_items()).map(|at| entry_at(model, at)).collect();
        let (rows, signals) = (Rc::clone(&believer.rows), Rc::clone(&believer.signals));
        model.connect_items_changed(move |model, at, removed, added| {
            let new = (at..at + added).map(|at| entry_at(model, at));
            rows.borrow_mut().splice(at as usize..(at + removed) as usize, new);
            assert_eq!(model.n_items() as usize, rows.borrow().len(), "after ({at}, {removed}, {added})");
            signals.borrow_mut().push((at, removed, added));
        });
        believer
    }

    /// Panics unless what it came to believe is so.
    pub fn check(&self, model: &impl IsA<gtk::gio::ListModel>) {
        let now: Vec<_> = (0..model.n_items()).map(|at| entry_at(model, at)).collect();
        assert!(*self.rows.borrow() == now, "the signals did not say what happened to the list");
    }

    pub fn signals(&self) -> Vec<(u32, u32, u32)> {
        self.signals.take()
    }
}
