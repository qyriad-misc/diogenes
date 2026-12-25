//! The listing, in columns.

use std::fmt;

use diogenes_ui_model::{CellValueType, ColumnId, CollectionDeclaration};

use super::{EntryId, SelectionSummary};
use super::free::free_elsewhere;
use crate::job::JobTimestamp;
use crate::{CellKind, CellValue, StoredCellValue};

/// Everything a document's listing says about its entries, for as long as the
/// document is open: immutable, `Send + Sync`, shared by every snapshot derived
/// from it (0003 D2.2).
///
/// It is document-sized, so the UI thread gets no way to walk it: it is reached
/// through [`CollectionSnapshot`](crate::CollectionSnapshot), one entry at a
/// time. The code that may iterate it runs on derivation workers and lives in
/// this crate (0003 D2.3).
///
/// How it maps an entry to the `EntryRef` a job is given (0007 D5) is roadmap
/// package M1.G. An `EntryRecord` is most of a kilobyte, so records are turned
/// into these columns and dropped, never kept.
pub struct EntryTable {
    names: TextColumn,
    parents: Vec<Option<EntryId>>,
    kinds: Vec<EntryRowKind>,
    columns: Vec<(ColumnId, EntryColumn)>,
    /// What `bytes` of a summary adds up.
    totalled: Option<ColumnId>,
    /// Of every entry, shown or not.
    totals: SelectionSummary,
}

/// What an entry is, as far as a list shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EntryRowKind {
    Directory,
    File,
    Symlink,
    Special,
}

/// One entry on its way into the table.
#[derive(Debug)]
pub(crate) struct EntryRow<'a> {
    pub parent: Option<EntryId>,
    pub kind: EntryRowKind,
    /// The last component of its path.
    pub name: &'a str,
    /// One for each declared column, in order. A cell of type `Kind` is not
    /// read: it is made from `kind` and `name`.
    pub cells: &'a [StoredCellValue],
}

#[derive(Debug)]
enum EntryColumn {
    /// Made from the entry's kind and name.
    Kind,
    Text(TextColumn),
    ByteCount(Vec<Option<u64>>),
    Timestamp(Vec<Option<JobTimestamp>>),
    Count(Vec<Option<u64>>),
    /// A whole of 0 is absent (0015 D4.2).
    Ratio(Vec<(u64, u64)>),
    Flag(Vec<Option<bool>>),
}

/// Many short texts in one allocation.
#[derive(Debug, Default)]
struct TextColumn {
    text: String,
    /// Where each ends; it begins where the one before it ends.
    ends: Vec<usize>,
    present: Vec<bool>,
}

impl TextColumn {
    fn push(&mut self, text: Option<&str>) {
        self.text.push_str(text.unwrap_or_default());
        self.ends.push(self.text.len());
        self.present.push(text.is_some());
    }

    fn get(&self, index: usize) -> Option<&str> {
        let begins = if index == 0 { 0 } else { self.ends[index - 1] };
        self.present[index].then(|| &self.text[begins..self.ends[index]])
    }
}

impl EntryTable {
    /// No entries yet, and the declared columns. A summary's `bytes` are the
    /// first summable `ByteCount` column's: 0003 D2.4 speaks of `bytes` alone
    /// and no ruling says of which column.
    pub(crate) fn new(declaration: &CollectionDeclaration) -> Self {
        let column_of = |value| match value {
            CellValueType::Text => EntryColumn::Text(TextColumn::default()),
            CellValueType::ByteCount => EntryColumn::ByteCount(Vec::new()),
            CellValueType::Timestamp => EntryColumn::Timestamp(Vec::new()),
            CellValueType::Kind => EntryColumn::Kind,
            CellValueType::Count => EntryColumn::Count(Vec::new()),
            CellValueType::Ratio => EntryColumn::Ratio(Vec::new()),
            CellValueType::Flag => EntryColumn::Flag(Vec::new()),
        };
        Self {
            names: TextColumn::default(),
            parents: Vec::new(),
            kinds: Vec::new(),
            columns: declaration.columns.iter().map(|column| (column.id, column_of(column.value))).collect(),
            totalled: declaration
                .columns
                .iter()
                .find(|column| column.summable && column.value == CellValueType::ByteCount)
                .map(|column| column.id),
            totals: SelectionSummary::default(),
        }
    }

    /// How many entries there are, folders included.
    pub fn entry_count(&self) -> u32 {
        // `push` keeps the count below `u32::MAX`.
        self.parents.len() as u32
    }

    /// Adds an entry. Its parent must be in the table already.
    ///
    /// # Panics
    ///
    /// If the entry is not what the declaration says one is: that is a mistake
    /// of the code that builds tables, all of which is in this crate. Also at
    /// 2³² − 1 entries; refusing such a listing with a message a person can read
    /// is the listing's (0003 "Consequences"; roadmap M1.G).
    pub(crate) fn push(&mut self, row: &EntryRow<'_>) -> EntryId {
        let id = u32::try_from(self.parents.len()).ok().filter(|id| *id < u32::MAX);
        let id = EntryId::new(id.expect("a collection holds at most 2^32 - 1 entries (0003 \"Consequences\")"));
        assert!(row.parent.is_none_or(|parent| parent < id), "the parent {:?} of {id:?} is not in the table", row.parent);
        assert_eq!(row.cells.len(), self.columns.len(), "an entry has one cell for each declared column");

        self.names.push(Some(row.name));
        self.parents.push(row.parent);
        self.kinds.push(row.kind);
        for ((column, values), cell) in self.columns.iter_mut().zip(row.cells) {
            values.push(*column, cell);
        }
        let is_directory = row.kind == EntryRowKind::Directory;
        self.totals.add(SelectionSummary { rows: 1, directories: u64::from(is_directory), bytes: self.bytes(id) });
        id
    }

    /// What all entries amount to, those a filter hides included. O(1).
    pub(crate) fn totals(&self) -> SelectionSummary {
        self.totals
    }

    pub(crate) fn name(&self, entry: EntryId) -> &str {
        self.names.get(entry.index()).unwrap_or_default()
    }

    pub(crate) fn parent(&self, entry: EntryId) -> Option<EntryId> {
        self.parents[entry.index()]
    }

    pub(crate) fn kind(&self, entry: EntryId) -> EntryRowKind {
        self.kinds[entry.index()]
    }

    pub(crate) fn column_ids(&self) -> impl Iterator<Item = ColumnId> + '_ {
        self.columns.iter().map(|(id, _)| *id)
    }

    /// What this entry adds to a summary's `bytes`.
    pub(crate) fn bytes(&self, entry: EntryId) -> u64 {
        match self.totalled.map(|column| self.cell(entry, column)) {
            Some(CellValue::ByteCount(bytes)) => bytes,
            _ => 0,
        }
    }

    pub(crate) fn cell(&self, entry: EntryId, column: ColumnId) -> CellValue<'_> {
        let Some((_, values)) = self.columns.iter().find(|(id, _)| *id == column) else { return CellValue::Absent };
        let index = entry.index();
        let cell = match values {
            EntryColumn::Kind => Some(CellValue::Kind(match self.kinds[index] {
                EntryRowKind::Directory => CellKind::Directory,
                EntryRowKind::File => CellKind::File { name: self.name(entry) },
                EntryRowKind::Symlink => CellKind::Symlink,
                EntryRowKind::Special => CellKind::Special,
            })),
            EntryColumn::Text(texts) => texts.get(index).map(CellValue::Text),
            EntryColumn::ByteCount(values) => values[index].map(CellValue::ByteCount),
            EntryColumn::Timestamp(values) => values[index].map(CellValue::Timestamp),
            EntryColumn::Count(values) => values[index].map(CellValue::Count),
            EntryColumn::Ratio(values) => match values[index] {
                (_, 0) => None,
                (part, whole) => Some(CellValue::Ratio { part, whole }),
            },
            EntryColumn::Flag(values) => values[index].map(CellValue::Flag),
        };
        cell.unwrap_or(CellValue::Absent)
    }
}

impl EntryColumn {
    fn push(&mut self, column: ColumnId, cell: &StoredCellValue) {
        match (self, cell) {
            (Self::Kind, _) => {}
            (Self::Text(texts), StoredCellValue::Text(text)) => texts.push(Some(text)),
            (Self::Text(texts), StoredCellValue::Absent) => texts.push(None),
            (Self::ByteCount(values), StoredCellValue::ByteCount(value)) | (Self::Count(values), StoredCellValue::Count(value)) => {
                values.push(Some(*value));
            }
            (Self::ByteCount(values) | Self::Count(values), StoredCellValue::Absent) => values.push(None),
            (Self::Timestamp(values), StoredCellValue::Timestamp(value)) => values.push(Some(*value)),
            (Self::Timestamp(values), StoredCellValue::Absent) => values.push(None),
            (Self::Ratio(values), StoredCellValue::Ratio { part, whole }) => values.push((*part, *whole)),
            (Self::Ratio(values), StoredCellValue::Absent) => values.push((0, 0)),
            (Self::Flag(values), StoredCellValue::Flag(value)) => values.push(Some(*value)),
            (Self::Flag(values), StoredCellValue::Absent) => values.push(None),
            (_, cell) => panic!("the column `{}` was given {cell:?}, which is not of its declared type", column.0),
        }
    }
}

/// As a snapshot's: it is the larger of the two.
impl Drop for EntryTable {
    fn drop(&mut self) {
        use std::mem::take;
        let entries = self.parents.len();
        free_elsewhere(entries, (take(&mut self.names), take(&mut self.parents), take(&mut self.kinds), take(&mut self.columns)));
    }
}

/// How large it is and what its columns are. Never the entries: a log line must
/// not be the size of a document.
impl fmt::Debug for EntryTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EntryTable")
            .field("entries", &self.entry_count())
            .field("columns", &self.column_ids().map(|column| column.0).collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}
