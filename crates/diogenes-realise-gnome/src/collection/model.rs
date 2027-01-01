//! The list, as GTK asks about it.

use std::ops::Range;
use std::sync::Arc;

use diogenes_store::{CollectionSnapshot, DocumentId, EntryId, Intent, SelectionEdit, SelectionRevision, SnapshotRow, StoreHandle};
use diogenes_ui_model::CollectionId;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::GnomeRowObject;

/// Whose rows these are, and whom to tell.
#[derive(Debug)]
pub(super) struct GnomeCollectionSource {
    pub store: StoreHandle,
    pub document: DocumentId,
    pub collection: CollectionId,
}

/// The children of one folder in one snapshot, or what a search found wherever one is: what a position means. In a view of
/// one folder a position *is* a [`SnapshotRow`] (0010 D4.2).
#[derive(Debug, Clone)]
pub(super) struct GnomeShownFolder {
    pub snapshot: Arc<CollectionSnapshot>,
    /// Where one is, also while a search shows what is elsewhere.
    pub folder: Option<EntryId>,
}

impl GnomeShownFolder {
    /// Whose children the rows are.
    pub fn parent(&self) -> Option<EntryId> {
        self.snapshot.parent_shown(self.folder)
    }

    pub fn is_one_list(&self) -> bool {
        self.snapshot.filter().is_one_list()
    }

    pub fn count(&self) -> u32 {
        self.snapshot.child_count(self.parent())
    }

    /// Where an entry is, if it is one of the rows.
    pub fn position_of(&self, entry: EntryId) -> Option<u32> {
        self.snapshot.locate(entry).filter(|(parent, _)| *parent == self.parent()).map(|(_, row)| row.get())
    }
}

/// How many row objects there have been: for finding out what GTK asks for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GnomeRowObjectCensus {
    /// How often a row was asked for.
    pub asked: u64,
    /// How often an object had to be made for it.
    pub made: u64,
    /// How many are alive now. Counting walks the cache.
    pub alive: usize,
}

mod imp {
    use std::cell::{Cell, OnceCell, RefCell};
    use std::collections::HashMap;
    use std::sync::OnceLock;

    use diogenes_store::{EntryId, SelectionEdit, SelectionRevision, SnapshotRow};
    use gtk::gio;
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use super::{GnomeCollectionSource, GnomeRowObject, GnomeShownFolder, runs_of};

    /// The row objects GTK has at the moment, so that an entry is the same object
    /// for as long as anyone holds it: GTK recognises a row that moved by its
    /// object's address, and a changed value is told to the object.
    ///
    /// Weak, so that a row scrolled away is freed. What is left of it is swept out
    /// when the map has doubled, which costs O(1) for each object made.
    #[derive(Debug, Default)]
    pub struct GnomeRowObjectCache {
        rows: HashMap<EntryId, glib::WeakRef<GnomeRowObject>>,
        sweep_at: usize,
        pub(super) asked: u64,
        pub(super) made: u64,
    }

    impl GnomeRowObjectCache {
        const SMALLEST_SWEEP: usize = 1024;

        fn get(&mut self, entry: EntryId) -> GnomeRowObject {
            self.asked += 1;
            if let Some(row) = self.rows.get(&entry).and_then(glib::WeakRef::upgrade) {
                return row;
            }
            self.made += 1;
            if self.rows.len() >= self.sweep_at.max(Self::SMALLEST_SWEEP) {
                self.rows.retain(|_, row| row.upgrade().is_some());
                self.sweep_at = self.rows.len() * 2;
            }
            let row = GnomeRowObject::new(entry);
            self.rows.insert(entry, row.downgrade());
            row
        }

        pub(super) fn alive(&self) -> Vec<GnomeRowObject> {
            self.rows.values().filter_map(glib::WeakRef::upgrade).collect()
        }
    }

    /// **The rule for every `RefCell` here: none is borrowed while a signal is
    /// emitted.** A handler asks the model questions at once, GTK's first of all,
    /// and each of them borrows.
    #[derive(Debug, Default)]
    pub struct GnomeCollectionModel {
        pub(super) source: OnceCell<GnomeCollectionSource>,
        /// `None` before there is anything, and between the two signals of a
        /// replacement: the list is then empty and nothing in it is selected.
        pub(super) shown: RefCell<Option<GnomeShownFolder>>,
        pub(super) rows: RefCell<GnomeRowObjectCache>,
        /// While the adapter replays a transition. What GTK does to the selection
        /// then is not the user's doing and is not reported (0003 D6.6).
        pub(super) replaying: Cell<bool>,
        /// The state of the selection GTK was last told to read.
        pub(super) told: Cell<Option<SelectionRevision>>,
        /// What the open document is called where something of it is said to be at its top.
        pub(super) document_name: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GnomeCollectionModel {
        const NAME: &'static str = "DiogenesGnomeCollectionModel";
        type Type = super::GnomeCollectionModel;
        type Interfaces = (gio::ListModel, gtk::SelectionModel, gtk::SectionModel);
    }

    impl ObjectImpl for GnomeCollectionModel {
        /// As GTK's own models have them. It listens to `notify::n-items` to tell
        /// a screen reader "row 3 of 1000000" again when the million changes
        /// (`gtk_list_item_manager_model_n_items_changed_cb`, GTK 4.24.1).
        fn properties() -> &'static [glib::ParamSpec] {
            static PROPERTIES: OnceLock<Vec<glib::ParamSpec>> = OnceLock::new();
            PROPERTIES.get_or_init(|| {
                vec![
                    glib::ParamSpecGType::builder("item-type").read_only().build(),
                    glib::ParamSpecUInt::builder("n-items").read_only().build(),
                ]
            })
        }

        fn property(&self, _id: usize, pspec: &glib::ParamSpec) -> glib::Value {
            match pspec.name() {
                "item-type" => self.item_type().to_value(),
                "n-items" => self.n_items().to_value(),
                other => unreachable!("GObject asks only for what `properties` lists, and that is not `{other}`"),
            }
        }
    }

    impl ListModelImpl for GnomeCollectionModel {
        fn item_type(&self) -> glib::Type {
            GnomeRowObject::static_type()
        }

        fn n_items(&self) -> u32 {
            self.shown.borrow().as_ref().map_or(0, GnomeShownFolder::count)
        }

        fn item(&self, position: u32) -> Option<glib::Object> {
            let entry = {
                let shown = self.shown.borrow();
                let shown = shown.as_ref().filter(|shown| position < shown.count())?;
                shown.snapshot.child_at(shown.parent(), SnapshotRow::new(position))
            };
            Some(self.rows.borrow_mut().get(entry).upcast())
        }
    }

    /// Two parts while a search has put what is near first, and otherwise one. GTK asks only while there are headings.
    impl SectionModelImpl for GnomeCollectionModel {
        fn section(&self, position: u32) -> (u32, u32) {
            let shown = self.shown.borrow();
            let (rows, near) = shown.as_ref().map_or((0, 0), |shown| (shown.count(), shown.snapshot.nearest_rows().unwrap_or(0)));
            match position {
                // As the interface has it for a position where nothing is.
                past if past >= rows => (rows, u32::MAX),
                near_by if near_by < near => (0, near),
                _ => (near, rows),
            }
        }
    }

    /// Answers come from the store, with no second copy (0003 D6.2; 0010 D4.3).
    /// Every edit is one of ranges; the interface's own defaults would build a
    /// bitset, and `select_all` would fill it with every row.
    ///
    /// Each returns whether it was understood, which is `false` only while a
    /// transition is replayed or for rows that are not there.
    impl SelectionModelImpl for GnomeCollectionModel {
        fn is_selected(&self, position: u32) -> bool {
            self.obj().with_selected_rows(|rows| rows.contains(SnapshotRow::new(position))).unwrap_or(false)
        }

        fn selection_in_range(&self, position: u32, n_items: u32) -> gtk::Bitset {
            let selected = gtk::Bitset::new_empty();
            let asked = SnapshotRow::new(position)..SnapshotRow::new(position.saturating_add(n_items));
            self.obj().with_selected_rows(|rows| {
                rows.within(asked).for_each(|run| {
                    selected.add_range(run.start.get(), run.end.get() - run.start.get());
                });
            });
            selected
        }

        fn select_all(&self) -> bool {
            self.select_range(0, self.n_items(), false)
        }

        fn unselect_all(&self) -> bool {
            self.obj().select_only([])
        }

        fn select_item(&self, position: u32, unselect_rest: bool) -> bool {
            self.select_range(position, 1, unselect_rest)
        }

        fn select_range(&self, position: u32, n_items: u32, unselect_rest: bool) -> bool {
            let rows = position..position.saturating_add(n_items);
            if unselect_rest { self.obj().select_only([rows]) } else { self.obj().edit([(true, rows)]) }
        }

        fn unselect_item(&self, position: u32) -> bool {
            self.unselect_range(position, 1)
        }

        fn unselect_range(&self, position: u32, n_items: u32) -> bool {
            self.obj().edit([(false, position..position.saturating_add(n_items))])
        }

        /// Of the rows in `mask`, those in `selected` are selected and the others
        /// not. What a rubber band and Ctrl+Shift+click come to.
        fn set_selection(&self, selected: &gtk::Bitset, mask: &gtk::Bitset) -> bool {
            let end = self.n_items();
            if end > 0 && mask.size_in_range(0, end - 1) == u64::from(end) {
                return self.obj().select_only(runs_of(selected, end));
            }
            let on = mask.copy();
            on.intersect(selected);
            let off = mask.copy();
            off.subtract(selected);
            let off = runs_of(&off, end).into_iter().map(|run| (false, run));
            self.obj().edit(off.chain(runs_of(&on, end).into_iter().map(|run| (true, run))))
        }
    }

    impl GnomeCollectionModel {
        pub(super) fn source(&self) -> &GnomeCollectionSource {
            self.source.get().expect("`new`, the only constructor, sets it")
        }

        pub(super) fn dispatch(&self, edit: SelectionEdit) {
            let generation = self.shown.borrow().as_ref().map(|shown| shown.snapshot.generation());
            let Some(generation) = generation else { return };
            let source = self.source();
            source.store.dispatch(super::Intent::SelectionEdited {
                document: source.document,
                collection: source.collection,
                generation,
                edit,
            });
        }
    }
}

glib::wrapper! {
    /// What a `GtkColumnView` shows of a collection: `GListModel`,
    /// `GtkSelectionModel` and `GtkSectionModel` in one object (0010 D4.1; 0061 section 6).
    ///
    /// It answers from the snapshot it shows and, about the selection, from the
    /// store. Only its [`GnomeCollectionAdapter`](super::GnomeCollectionAdapter)
    /// changes what it shows.
    ///
    /// **The invariant GTK relies on and does not check:** after
    /// `items-changed(at, removed, added)` the model has exactly `removed` rows
    /// fewer and `added` more than when it last signalled, and rows outside are the
    /// ones they were. If not, the view shows wrong rows or crashes much later.
    /// So what is shown is changed in two methods here and nowhere else, each of
    /// which changes it, ends its borrows, and signals.
    pub struct GnomeCollectionModel(ObjectSubclass<imp::GnomeCollectionModel>)
        @implements gtk::gio::ListModel, gtk::SelectionModel, gtk::SectionModel;
}

impl GnomeCollectionModel {
    pub(super) fn new(source: GnomeCollectionSource) -> Self {
        let model: Self = glib::Object::new();
        model.imp().source.set(source).expect("the object is a line old");
        model
    }

    /// The snapshot being shown. `None` before the first and between the two signals
    /// of a replacement.
    pub fn shown_snapshot(&self) -> Option<Arc<CollectionSnapshot>> {
        self.imp().shown.borrow().as_ref().map(|shown| Arc::clone(&shown.snapshot))
    }

    /// The folder one is in; `None` is the root. While a search shows what it found in one list, the rows are from everywhere.
    pub fn shown_folder(&self) -> Option<EntryId> {
        self.imp().shown.borrow().as_ref().and_then(|shown| shown.folder)
    }

    /// Whose children the rows are, for whoever says which of them are selected.
    fn shown_parent(&self) -> Option<EntryId> {
        self.imp().shown.borrow().as_ref().and_then(GnomeShownFolder::parent)
    }

    /// `true`: it is another name.
    pub(super) fn call_document(&self, name: &str) -> bool {
        let is_another = *self.imp().document_name.borrow() != name;
        if is_another {
            self.imp().document_name.replace(name.to_owned());
        }
        is_another
    }

    pub(super) fn document_name(&self) -> String {
        self.imp().document_name.borrow().clone()
    }

    pub(super) fn shown(&self) -> Option<GnomeShownFolder> {
        self.imp().shown.borrow().clone()
    }

    /// See [`GnomeRowObjectCensus`].
    pub fn row_object_census(&self) -> GnomeRowObjectCensus {
        let rows = self.imp().rows.borrow();
        GnomeRowObjectCensus { asked: rows.asked, made: rows.made, alive: rows.alive().len() }
    }

    /// Shows something else entirely, in the two signals of 0010 D4.4: first the
    /// list is empty, then it is full. With one signal GTK would look for the
    /// focused row among all the new ones and fetch every one of them. `between` is done while it is empty.
    pub(super) fn replace(&self, next: GnomeShownFolder, between: impl FnOnce()) {
        self.while_replaying(|| {
            let removed = self.imp().shown.take().map_or(0, |shown| shown.count());
            if removed > 0 {
                self.items_changed(0, removed, 0);
                self.notify("n-items");
            }
            between();
            let added = next.count();
            self.imp().shown.replace(Some(next));
            if added > 0 {
                self.items_changed(0, 0, added);
                self.notify("n-items");
            }
        });
    }

    /// Goes on to the next snapshot of the same folder, in which `removed` rows at
    /// `at` have become `added`, and nothing else about the rows has changed. All
    /// zero: only values have.
    pub(super) fn step(&self, to: Arc<CollectionSnapshot>, (at, removed, added): (u32, u32, u32)) {
        self.while_replaying(|| {
            if let Some(shown) = &mut *self.imp().shown.borrow_mut() {
                shown.snapshot = to;
            }
            if removed > 0 || added > 0 {
                self.items_changed(at, removed, added);
            }
            if removed != added {
                self.notify("n-items");
            }
        });
    }

    /// Edits are refused meanwhile: what GTK does to the selection then is nobody's choice.
    pub(super) fn while_replaying(&self, replay: impl FnOnce()) {
        self.imp().replaying.set(true);
        replay();
        self.imp().replaying.set(false);
    }

    /// Has GTK read the values again of the rows it has objects for and
    /// `concerns` picks.
    pub(super) fn say_values_changed(&self, concerns: impl Fn(EntryId) -> bool) {
        // Out of the cache first: a handler may ask for a row.
        let alive = self.imp().rows.borrow().alive();
        alive.iter().filter(|row| concerns(row.entry())).for_each(GnomeRowObject::say_values_changed);
    }

    /// Has GTK read the selection again, if it changed since it last did, or
    /// `regardless`.
    pub(super) fn refresh_selection(&self, regardless: bool) {
        let now = self.selection_revision();
        if self.imp().told.replace(now) != now || regardless {
            let rows = self.n_items();
            if rows > 0 {
                self.selection_changed(0, rows);
            }
        }
    }

    fn selection_revision(&self) -> Option<SelectionRevision> {
        let source = self.imp().source();
        source.store.with(|store| Some(store.view().collection_selection(source.document, source.collection)?.revision))
    }

    /// `None`: nothing is selected, or what is belongs to a snapshot that is not
    /// shown yet, whose rows would be the wrong ones.
    fn with_selected_rows<R>(&self, read: impl FnOnce(&diogenes_store::RowRanges) -> R) -> Option<R> {
        let (generation, folder) = {
            let shown = self.imp().shown.borrow();
            let shown = shown.as_ref()?;
            (shown.snapshot.generation(), shown.parent())
        };
        let source = self.imp().source();
        source.store.with(|store| {
            let selection = store.view().collection_selection(source.document, source.collection)?;
            (selection.generation == generation).then_some(())?;
            selection.by_parent.get(&folder).map(read)
        })
    }

    /// Selects these rows and nothing else, in other folders neither.
    fn select_only(&self, rows: impl IntoIterator<Item = Range<u32>>) -> bool {
        let end = self.n_items();
        let rows: Vec<_> = rows.into_iter().collect();
        if self.imp().replaying.get() || rows.iter().any(|run| run.end > end) {
            return false;
        }
        let rows = diogenes_store::RowRanges::from_ranges(rows.into_iter().map(snapshot_rows));
        let parent = self.shown_parent();
        self.imp().dispatch(SelectionEdit::ReplaceAll([(parent, rows)].into_iter().collect()));
        self.tell_own_edit(0..end);
        true
    }

    /// Selects (`true`) and unselects these rows, and leaves the others.
    fn edit(&self, edits: impl IntoIterator<Item = (bool, Range<u32>)>) -> bool {
        let (parent, end) = (self.shown_parent(), self.n_items());
        let edits: Vec<_> = edits.into_iter().filter(|(_, run)| !run.is_empty()).collect();
        if self.imp().replaying.get() || edits.iter().any(|(_, run)| run.end > end) {
            return false;
        }
        for (select, run) in &edits {
            let rows = snapshot_rows(run.clone());
            self.imp().dispatch(if *select { SelectionEdit::Add { parent, rows } } else { SelectionEdit::Remove { parent, rows } });
        }
        let first = edits.iter().map(|(_, run)| run.start).min();
        let last = edits.iter().map(|(_, run)| run.end).max();
        if let (Some(first), Some(last)) = (first, last) {
            self.tell_own_edit(first..last);
        }
        true
    }

    /// The store has applied a `dispatch` before it returns, so that whoever asks
    /// on this signal gets the new answer. The exception is a call from inside a
    /// turn or a read, which it applies afterwards: then the revision is not new
    /// yet, and `refresh_selection` finds it to be so in the turn that follows.
    fn tell_own_edit(&self, rows: Range<u32>) {
        self.imp().told.set(self.selection_revision());
        if !rows.is_empty() {
            self.selection_changed(rows.start, rows.end - rows.start);
        }
    }
}

fn snapshot_rows(rows: Range<u32>) -> Range<SnapshotRow> {
    SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end)
}

/// The runs of consecutive positions below `end` in a set. `GtkBitset` gives out
/// one position at a time, and a rubber band can hold a million; but it counts a
/// range quickly, so the end of each run is searched for.
fn runs_of(set: &gtk::Bitset, end: u32) -> Vec<Range<u32>> {
    let mut runs = Vec::new();
    let mut from = 0;
    while from < end {
        let Some((_, start)) = gtk::BitsetIter::init_at(set, from).filter(|(_, start)| *start < end) else { break };
        let is_full_to = |last: u32| set.size_in_range(start, last) == u64::from(last - start) + 1;
        let (mut full, mut not_full) = (start, end);
        while not_full - full > 1 {
            let middle = full + (not_full - full) / 2;
            if is_full_to(middle) { full = middle } else { not_full = middle }
        }
        runs.push(start..full + 1);
        from = full + 1;
    }
    runs
}
