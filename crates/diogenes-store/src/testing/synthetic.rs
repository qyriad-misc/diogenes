//! Snapshots and transitions of any size, out of nothing.

use std::fmt::Write as _;
use std::sync::Arc;

use diogenes_ui_model::{CellValueType, CollectionDeclaration, CollectionId, SortDirection};

use crate::collection::{ChildOrder, EntryRow, EntryRowKind};
use crate::job::JobTimestamp;
use crate::{
    CellSpan, CollectionArrangement, CollectionChange, CollectionSelection, CollectionSnapshot, CollectionTransition, ColumnSet, DerivedSnapshot, DocumentId,
    EntryId, EntryTable, FilterSpec, Message, SnapshotGeneration, SnapshotRow, SortSpec, Splice, StoreView, StoredCellValue,
};

/// A listing that no archive ever had, for a collection as declared. The same
/// numbers give the same rows.
///
/// Every declared column is filled with values of its type, including, here and
/// there, an absent one.
#[derive(Debug, Clone)]
pub struct SyntheticCollection {
    declaration: &'static CollectionDeclaration,
    entries: u32,
    folder_every: Option<u32>,
}

impl SyntheticCollection {
    /// No entries yet.
    pub const fn new(declaration: &'static CollectionDeclaration) -> Self {
        Self { declaration, entries: 0, folder_every: None }
    }

    /// This many, folders included.
    #[must_use]
    pub const fn entries(self, entries: u32) -> Self {
        Self { entries, ..self }
    }

    /// Every `n`th entry is a folder at the root, and the entries up to the next
    /// one are inside it. Without this all are at the root, and none is a folder.
    ///
    /// # Panics
    ///
    /// If `n` is 0.
    #[must_use]
    pub const fn folder_every(self, n: u32) -> Self {
        assert!(n > 0, "a folder after every 0 entries is not a listing");
        Self { folder_every: Some(n), ..self }
    }

    /// The rows, in the declared default order. Call it on any thread; a million
    /// take a moment.
    pub fn snapshot(&self) -> Arc<CollectionSnapshot> {
        let mut table = EntryTable::new(self.declaration);
        let mut children = ChildOrder::new();
        let mut folder = None;
        for number in 0..self.entries {
            let is_folder = self.folder_every.is_some_and(|n| number % n == 0);
            let parent = if is_folder { None } else { folder };
            let entry = push(&mut table, self.declaration, number, parent, is_folder);
            if is_folder {
                folder = Some(entry);
            }
            children.entry(parent).or_default().push(entry);
        }
        let (column, direction) = self.declaration.default_sort;
        snapshot_of(table, SortSpec { column, direction }, FilterSpec::default(), CollectionArrangement::default(), &children)
    }
}

/// What to do to a snapshot to get the next one. Rows are of the snapshot it is
/// done to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyntheticStep {
    /// Take `removed` rows of `parent` away at `at`, and put `inserted` new files
    /// there. Appending is `at` the end with `removed` 0.
    Splice(Splice),
    /// The same under several parents in one step. At most one for each parent,
    /// all with rows of the snapshot this is done to, and none under a folder
    /// that another takes away.
    SpliceEach(Vec<Splice>),
    /// Turn the order of every parent's children around, and the direction of
    /// the sort with it.
    Reverse,
    /// Give these rows of `parent` other values in every column but their names,
    /// under the same ids.
    ChangeCells {
        /// Under which parent.
        parent: Option<EntryId>,
        /// The first row.
        at: SnapshotRow,
        /// How many.
        rows: u32,
    },
}

impl SyntheticStep {
    /// The next snapshot, and what is claimed of it. `declaration` is the one
    /// `from` was made for. O(n), whatever the step.
    ///
    /// # Panics
    ///
    /// If the step speaks of rows that `from` does not have.
    pub fn from_snapshot(
        &self,
        declaration: &'static CollectionDeclaration,
        from: &CollectionSnapshot,
    ) -> (Arc<CollectionSnapshot>, CollectionChange) {
        let mut children = from.child_order();
        let mut sort = *from.sort();
        let there = |parent: Option<EntryId>, at: SnapshotRow, rows: u32| {
            let known = from.child_count(parent);
            assert!(
                at.get().checked_add(rows).is_some_and(|end| end <= known),
                "{self:?} was asked of {from:?}, which has {known} rows under {parent:?}"
            );
            at.get() as usize..(at.get() + rows) as usize
        };

        match self {
            Self::Splice(splice) => Self::SpliceEach(vec![*splice]).from_snapshot(declaration, from),
            Self::SpliceEach(splices) => {
                let mut table = copied(declaration, from.table(), |_| 0);
                for (nth, splice) in splices.iter().enumerate() {
                    let removed = there(splice.parent, splice.at, splice.removed);
                    assert!(
                        splice.parent.is_none_or(|parent| from.is_expandable(parent)),
                        "{splice:?} puts rows under an entry that is not a folder of {from:?}"
                    );
                    assert!(
                        splices[..nth].iter().all(|earlier| earlier.parent != splice.parent),
                        "{splices:?} has two splices under one parent; state one that covers both"
                    );
                    let begins = table.entry_count();
                    let new: Vec<_> =
                        (0..splice.inserted).map(|n| push(&mut table, declaration, begins + n, splice.parent, false)).collect();
                    children.entry(splice.parent).or_default().splice(removed, new);
                }
                let to = snapshot_of(table, sort, from.filter().clone(), from.arrangement(), &children);
                let of_what_went = splices.iter().filter_map(|splice| splice.parent).find(|parent| to.locate(*parent).is_none());
                assert!(of_what_went.is_none(), "{splices:?} has a splice under {of_what_went:?}, which another takes away");
                (to, CollectionChange::Spliced(splices.clone()))
            }
            Self::Reverse => {
                children.values_mut().for_each(|siblings| siblings.reverse());
                sort.direction = match sort.direction {
                    SortDirection::Ascending => SortDirection::Descending,
                    SortDirection::Descending => SortDirection::Ascending,
                };
                let to = CollectionSnapshot::build(
                    SnapshotGeneration::next_derived(),
                    Arc::clone(from.table()),
                    sort,
                    from.filter().clone(),
                    from.arrangement(),
                    &children,
                );
                (Arc::new(to), CollectionChange::Permuted)
            }
            Self::ChangeCells { parent, at, rows } => {
                let _ = there(*parent, *at, *rows);
                let span = *at..SnapshotRow::new(at.get() + rows);
                let table = copied(declaration, from.table(), |entry| match from.locate(entry) {
                    Some((under, row)) if under == *parent && span.contains(&row) => 7919,
                    _ => 0,
                });
                let columns: ColumnSet =
                    declaration.columns.iter().filter(|column| !holds_the_name(column.value)).map(|column| column.id).collect();
                let change = CollectionChange::CellsChanged(vec![CellSpan { parent: *parent, rows: span, columns }]);
                (snapshot_of(table, sort, from.filter().clone(), from.arrangement(), &children), change)
            }
        }
    }
}

/// A document's id, for a test that has no store to be given one by. Not the id
/// of any document of a store.
pub const fn document_id(number: u32) -> DocumentId {
    DocumentId(u64::MAX - number as u64)
}

/// `from` and the step on from it, as the adapter of `document` receives it: for
/// testing one without a store.
pub fn transition(
    document: DocumentId,
    declaration: &'static CollectionDeclaration,
    from: &CollectionSnapshot,
    step: &SyntheticStep,
) -> CollectionTransition {
    let (to, change) = step.from_snapshot(declaration, from);
    CollectionTransition { document, collection: declaration.id, from: from.generation(), to, change }
}

/// The message a derivation worker would post for this step from what the
/// store shows now, with the selection carried over. Post it before anything
/// else changes the selection.
///
/// # Panics
///
/// If the document is not open, or the definition has no such collection.
pub fn derived(view: StoreView<'_>, document: DocumentId, collection: CollectionId, step: &SyntheticStep) -> Message {
    let declaration = view.definition().collections.iter().find(|declared| declared.id == collection);
    let declaration = declaration.unwrap_or_else(|| panic!("the definition declares no collection `{}`", collection.0));
    let from = view.snapshot(document, collection).unwrap_or_else(|| panic!("{document:?} is not open"));
    let (to, change) = step.from_snapshot(declaration, from);
    message(view, document, collection, to, change)
}

/// The message that puts `to` in place of whatever the store shows, claiming
/// nothing about how the two relate: how a first listing is put in. The
/// selection is gone.
///
/// # Panics
///
/// If the document is not open, or the definition has no such collection.
pub fn rebuilt(view: StoreView<'_>, document: DocumentId, collection: CollectionId, to: Arc<CollectionSnapshot>) -> Message {
    message(view, document, collection, to, CollectionChange::Rebuilt)
}

fn message(
    view: StoreView<'_>,
    document: DocumentId,
    collection: CollectionId,
    to: Arc<CollectionSnapshot>,
    change: CollectionChange,
) -> Message {
    let state = view.state.documents.get(&document).and_then(|document| document.collections.get(&collection));
    let state = state.unwrap_or_else(|| panic!("{document:?} is not open, or has no collection `{}`", collection.0));
    // The ids of one synthetic listing mean nothing in another, so only a step
    // from what is shown can carry the selection over.
    let selection = match change {
        CollectionChange::Rebuilt => CollectionSelection::none_of(&to),
        _ => state.selection.projected(&state.snapshot, &to),
    };
    let derived = DerivedSnapshot { from_revision: state.selection.revision, snapshot: to, change, selection };
    Message::SnapshotDerived { document, collection, epoch: state.epoch, derived }
}

fn snapshot_of(table: EntryTable, sort: SortSpec, filter: FilterSpec, arrangement: CollectionArrangement, children: &ChildOrder) -> Arc<CollectionSnapshot> {
    Arc::new(CollectionSnapshot::build(SnapshotGeneration::next_derived(), Arc::new(table), sort, filter, arrangement, children))
}

/// The same entries under the same ids; the values of each are made from its
/// number and `shift` of it.
fn copied(declaration: &CollectionDeclaration, from: &EntryTable, shift: impl Fn(EntryId) -> u32) -> EntryTable {
    let mut table = EntryTable::new(declaration);
    let mut cells = Vec::new();
    for number in 0..from.entry_count() {
        let entry = EntryId::new(number);
        let name = from.name(entry);
        let shift = shift(entry);
        cells.clear();
        cells.extend(declaration.columns.iter().map(|column| {
            if shift == 0 || holds_the_name(column.value) {
                stored(from.cell(entry, column.id))
            } else {
                value_of(column.value, number.wrapping_add(shift), name)
            }
        }));
        table.push(&EntryRow { parent: from.parent(entry), kind: from.kind(entry), name, cells: &cells, archived: None }).expect(FEW_ENOUGH);
    }
    table
}

fn push(table: &mut EntryTable, declaration: &CollectionDeclaration, number: u32, parent: Option<EntryId>, is_folder: bool) -> EntryId {
    let mut name = String::with_capacity(24);
    let kind = match number {
        _ if is_folder => EntryRowKind::Directory,
        // Here and there, so that nobody forgets that there are such things.
        n if n % 1009 == 1008 => EntryRowKind::Special,
        n if n % 101 == 100 => EntryRowKind::Symlink,
        _ => EntryRowKind::File,
    };
    let extension = if is_folder { "" } else { [".txt", ".png", ".rs", ".tar", ""][(number % 5) as usize] };
    write!(name, "{} {number:07}{extension}", if is_folder { "folder" } else { "file" }).expect("writing to a String cannot fail");

    let cells: Vec<_> = declaration.columns.iter().map(|column| value_of(column.value, number, &name)).collect();
    table.push(&EntryRow { parent, kind, name: &name, cells: &cells, archived: None }).expect(FEW_ENOUGH)
}

const FEW_ENOUGH: &str = "a test makes fewer than 2^32 - 1 entries";

fn holds_the_name(value: CellValueType) -> bool {
    matches!(value, CellValueType::Text | CellValueType::Kind)
}

fn value_of(value: CellValueType, number: u32, name: &str) -> StoredCellValue {
    let scattered = u64::from(number.wrapping_mul(2_654_435_761));
    // Every 97th is unknown, so that nobody forgets that a cell can be.
    if number % 97 == 96 && !holds_the_name(value) {
        return StoredCellValue::Absent;
    }
    match value {
        CellValueType::Text => StoredCellValue::Text(name.to_owned()),
        CellValueType::ByteCount => StoredCellValue::ByteCount(scattered),
        CellValueType::Timestamp => StoredCellValue::Timestamp(JobTimestamp { seconds: scattered as i64 / 3, nanos: 0 }),
        // Not read: the table makes it from the entry's kind.
        CellValueType::Kind => StoredCellValue::Absent,
        CellValueType::Count => StoredCellValue::Count(scattered % 10_000),
        CellValueType::Ratio => StoredCellValue::Ratio { part: scattered % 1_001, whole: 1_000 },
        CellValueType::Flag => StoredCellValue::Flag(scattered % 2 == 0),
    }
}

fn stored(cell: crate::CellValue<'_>) -> StoredCellValue {
    use crate::CellValue;
    match cell {
        CellValue::Text(text) => StoredCellValue::Text(text.to_owned()),
        CellValue::ByteCount(bytes) => StoredCellValue::ByteCount(bytes),
        CellValue::Timestamp(instant) => StoredCellValue::Timestamp(instant),
        CellValue::Count(count) => StoredCellValue::Count(count),
        CellValue::Ratio { part, whole } => StoredCellValue::Ratio { part, whole },
        CellValue::Flag(flag) => StoredCellValue::Flag(flag),
        CellValue::Kind(_) | CellValue::Absent => StoredCellValue::Absent,
    }
}
