//! The listing, in columns.
//!
//! An `EntryRecord` is most of a kilobyte, so none is kept: what a row shows, and
//! what a job needs in order to address the entry again, are copied out of it into
//! columns (0003 D2.2; 0007 D5). `docs/research/store-collections-at-scale.md` has
//! what that comes to for each entry.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::Arc;

use diogenes_archive_model::{ArchiveReported, EntryCheck, EntryChecksum, EntryRef};
use diogenes_ui_model::{CellValueType, CollectionDeclaration, ColumnId};

use super::free::free_elsewhere;
use super::listing::components;
use super::{EntryFact, EntryId, SelectionSummary};
use crate::job::{JobId, JobTimestamp};
use crate::{CellKind, CellValue, StoredCellValue};

/// Everything a document's listing says about its entries, as far as it had got
/// when this was made: immutable, `Send + Sync`, shared by every snapshot derived
/// from it (0003 D2.2).
///
/// It is document-sized, so the UI thread gets no way to walk it: it is reached
/// through [`CollectionSnapshot`](crate::CollectionSnapshot), one entry at a
/// time. The code that may iterate it runs on derivation workers and lives in
/// this crate (0003 D2.3).
///
/// A listing grows while it is shown. The entries are therefore in chunks, which
/// the table before and the table after share, so that the next one costs the
/// entries that are new and not those that were there.
#[derive(Clone)]
pub struct EntryTable {
    schema: Arc<TableSchema>,
    /// Each full but the last.
    chunks: Vec<Arc<EntryChunk>>,
    entries: u32,
    /// The number of its first entry. Not 0 when the archive was listed before:
    /// an id is never used again in a document (0003 D5).
    first: u32,
    /// Entries whose values have changed since they were added, in the order that
    /// happened. What a later table has more of is what differs.
    revised: Arc<Vec<EntryId>>,
    /// Of which the archive says two things, one bit for each entry up to the last such. Apart from the chunks,
    /// because it comes after the entries, and would otherwise have every chunk copied for a bit.
    in_doubt: Arc<Vec<u64>>,
    /// Of every entry, shown or not.
    totals: SelectionSummary,
    /// Wide enough for as many entries as there can be, whatever they say. `totals` has it if it fits there.
    bytes_in_all: u128,
    listed: ListedEntries,
    /// Some folder that a name leads through had no row when that name came, because there were too many
    /// (0036 section 6). So a folder's rows may not be all that its path leads to.
    passes_folders_over: bool,
}

/// What of a listing is in a table. The store hears that a listing is complete before the last of it is here.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ListedEntries {
    /// Whose entries they are. `None`: no listing's.
    pub listing: Option<JobId>,
    /// How many there are; not those that only the name of something in them implies.
    pub entries: u64,
    /// There was no room for the rest, and it will not come.
    pub is_cut_short: bool,
}

/// What every chunk of a table has in common.
#[derive(Debug)]
struct TableSchema {
    /// The declared columns, in order, and where each is.
    columns: Vec<(ColumnId, ColumnPlace)>,
    /// What `bytes` of a summary adds up.
    totalled: Option<ColumnId>,
    /// Do folders contain what is in them, or does everything lie side by side?
    folders_contain: bool,
}

#[derive(Debug, Clone, Copy)]
enum ColumnPlace {
    /// Made from the entry's kind and name.
    Kind,
    /// The entry's name.
    Name,
    /// The size that is kept for the entry's check.
    Size,
    /// In `EntryChunk::columns`, at this index.
    Stored(usize, CellValueType),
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
    /// What it is called where it is shown.
    pub name: &'a str,
    /// One for each declared column, in order. Not read for a column that the
    /// table makes from something else it has.
    pub cells: &'a [StoredCellValue],
    /// How a job addresses it. `None`: the archive has no such entry. A folder
    /// that is only implied by the names of what is in it.
    pub archived: Option<(u64, &'a EntryCheck)>,
}

/// There are as many entries as there can be numbers for (0003 "Consequences"),
/// or their names are longer than any archive's that was not made for this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TableFull;

const CHUNK_BITS: u32 = 12;
/// Of a listing's batch (0008), so that a batch mostly fills one.
const CHUNK: usize = 1 << CHUNK_BITS;

/// Stands for "no parent" and "no ordinal". No id is that large: see `push`.
const NONE: u32 = u32::MAX;

#[derive(Debug, Clone, Default)]
struct EntryChunk {
    names: TextColumn,
    parents: Vec<u32>,
    marks: Vec<EntryMarks>,
    // The entry's address: its `EntryRef`, taken apart.
    ordinals: Vec<u32>,
    name_hashes: Vec<u64>,
    sizes: Vec<u64>,
    crcs: Vec<u32>,
    entry_offsets: Vec<u64>,
    /// Checksums that are no CRC-32, by index.
    other_checksums: BTreeMap<u32, EntryChecksum>,
    columns: Vec<StoredColumn>,
}

/// An entry's kind, and of each fact of its check whether there is one: four
/// answers of two bits each.
#[derive(Debug, Clone, Copy, Default)]
struct EntryMarks(u8);

#[derive(Debug, Clone, Copy)]
enum MarkedFact {
    Size = 2,
    Checksum = 4,
    EntryOffset = 6,
}

impl EntryMarks {
    fn new(kind: EntryRowKind, check: Option<&EntryCheck>) -> Self {
        fn state<T>(reported: &ArchiveReported<T>) -> u8 {
            match reported {
                ArchiveReported::NotStored => 0,
                ArchiveReported::NotReportedByBackend => 1,
                ArchiveReported::Reported(_) => 2,
            }
        }
        let mut marks = match kind {
            EntryRowKind::Directory => 0,
            EntryRowKind::File => 1,
            EntryRowKind::Symlink => 2,
            EntryRowKind::Special => 3,
        };
        if let Some(check) = check {
            marks |= state(&check.size) << MarkedFact::Size as u8;
            marks |= state(&check.checksum) << MarkedFact::Checksum as u8;
            marks |= state(&check.entry_offset) << MarkedFact::EntryOffset as u8;
        }
        Self(marks)
    }

    fn kind(self) -> EntryRowKind {
        match self.0 & 3 {
            0 => EntryRowKind::Directory,
            1 => EntryRowKind::File,
            2 => EntryRowKind::Symlink,
            _ => EntryRowKind::Special,
        }
    }

    fn reported<T>(self, fact: MarkedFact, value: impl FnOnce() -> T) -> ArchiveReported<T> {
        match (self.0 >> fact as u8) & 3 {
            0 => ArchiveReported::NotStored,
            1 => ArchiveReported::NotReportedByBackend,
            _ => ArchiveReported::Reported(value()),
        }
    }
}

/// Values of one type, of which any may be missing.
#[derive(Debug, Clone)]
enum StoredColumn {
    Text { texts: TextColumn, present: Vec<bool> },
    /// A byte count or a count.
    Number { values: Vec<u64>, present: Vec<bool> },
    /// `nanos` of `ABSENT_NANOS`: there is none.
    Timestamp { seconds: Vec<i64>, nanos: Vec<u32> },
    /// A whole of 0 is absent (0015 D4.2).
    Ratio(Vec<(u64, u64)>),
    Flag(Vec<Option<bool>>),
}

/// More than a second has.
const ABSENT_NANOS: u32 = u32::MAX;

/// Many short texts in one allocation.
#[derive(Debug, Clone, Default)]
struct TextColumn {
    text: String,
    /// Where each ends; it begins where the one before it ends. A chunk's texts
    /// come to less than 4 GiB: see `EntryChunk::has_room`.
    ends: Vec<u32>,
}

impl TextColumn {
    fn push(&mut self, text: &str) {
        self.text.push_str(text);
        self.ends.push(self.text.len() as u32);
    }

    fn range(&self, index: usize) -> std::ops::Range<usize> {
        let begins = if index == 0 { 0 } else { self.ends[index - 1] };
        begins as usize..self.ends[index] as usize
    }

    fn get(&self, index: usize) -> &str {
        &self.text[self.range(index)]
    }
}

impl EntryTable {
    /// No entries yet, and the declared columns, with every value kept as given
    /// (but kinds, which are made). A summary's `bytes` are the first summable
    /// `ByteCount` column's: 0003 D2.4 speaks of `bytes` alone and no ruling says
    /// of which column.
    pub(crate) fn new(declaration: &CollectionDeclaration) -> Self {
        Self::with_facts(declaration, |_| None, true)
    }

    /// The same, for rows made from an archive's entries: `fact_of` a column is
    /// what it shows, and a name or a size is then not kept twice.
    pub(crate) fn with_facts(
        declaration: &CollectionDeclaration,
        fact_of: impl Fn(ColumnId) -> Option<EntryFact>,
        folders_contain: bool,
    ) -> Self {
        let mut stored = 0;
        let place_of = |(column, value)| match (value, fact_of(column)) {
            (CellValueType::Kind, _) => ColumnPlace::Kind,
            (_, Some(EntryFact::Name)) => ColumnPlace::Name,
            (_, Some(EntryFact::Size)) => ColumnPlace::Size,
            _ => {
                stored += 1;
                ColumnPlace::Stored(stored - 1, value)
            }
        };
        let declared = declaration.columns.iter();
        let schema = TableSchema {
            columns: declared.clone().map(|column| column.id).zip(declared.map(|column| (column.id, column.value)).map(place_of)).collect(),
            totalled: declaration
                .columns
                .iter()
                .find(|column| column.summable && column.value == CellValueType::ByteCount)
                .map(|column| column.id),
            folders_contain,
        };
        Self { schema: Arc::new(schema), chunks: Vec::new(), entries: 0, first: 0, revised: Arc::default(), in_doubt: Arc::default(), bytes_in_all: 0, totals: SelectionSummary::default(), listed: ListedEntries::default(), passes_folders_over: false }
    }

    /// The same columns and no entries. Those to come get other ids than any in
    /// here: the archive is being listed again.
    pub(crate) fn begun_anew(&self) -> Self {
        self.beginning_at(self.first.saturating_add(self.entries))
    }

    pub(super) fn beginning_at(&self, first: u32) -> Self {
        Self {
            schema: Arc::clone(&self.schema),
            chunks: Vec::new(),
            entries: 0,
            first,
            revised: Arc::default(),
            in_doubt: Arc::default(),
            totals: SelectionSummary::default(),
            bytes_in_all: 0,
            listed: ListedEntries::default(),
            passes_folders_over: false,
        }
    }

    pub(crate) fn listed(&self) -> ListedEntries {
        self.listed
    }

    /// Whose entries are put in from now on.
    pub(crate) fn begin_listing(&mut self, listing: JobId) {
        self.listed.listing = Some(listing);
    }

    pub(crate) fn cut_short(&mut self) {
        self.listed.is_cut_short = true;
    }

    pub(crate) fn has_passed_a_folder_over(&mut self) {
        self.passes_folders_over = true;
    }

    /// Whether [`is_led_through`](Self::is_led_through) finds more than going down by the rows does.
    pub(crate) fn passes_folders_over(&self) -> bool {
        self.passes_folders_over
    }

    /// How many entries there are, folders included.
    pub fn entry_count(&self) -> u32 {
        self.entries
    }

    /// Every id there is, in the order added.
    pub(crate) fn ids(&self) -> impl Iterator<Item = EntryId> + use<> {
        (self.first..self.first + self.entries).map(EntryId::new)
    }

    /// Where an entry is among all of them. `None`: it is from an earlier listing
    /// of the document, and in this one there is no such entry.
    pub(crate) fn index_of(&self, entry: EntryId) -> Option<usize> {
        entry.get().checked_sub(self.first).filter(|index| *index < self.entries).map(|index| index as usize)
    }

    /// An entry and all that is in it, at any depth. O(n): workers only.
    pub(crate) fn everything_in(&self, entry: EntryId) -> Vec<EntryId> {
        let Some(first) = self.index_of(entry) else { return Vec::new() };
        if !self.can_contain(entry) {
            return vec![entry];
        }
        if self.passes_folders_over {
            let inside = self.is_led_through(&[entry]).into_iter().enumerate().filter(|(_, is_inside)| *is_inside);
            return [entry].into_iter().chain(inside.map(|(index, _)| self.id_at(index))).collect();
        }
        // What is in a folder comes after it.
        let mut is_in_it = vec![false; self.entries as usize - first];
        is_in_it[0] = true;
        let mut inside = vec![entry];
        for index in first + 1..self.entries as usize {
            let next = self.id_at(index);
            if self.parent(next).and_then(|parent| self.index_of(parent)?.checked_sub(first)).is_some_and(|parent| is_in_it[parent]) {
                is_in_it[index - first] = true;
                inside.push(next);
            }
        }
        inside
    }

    /// Of every entry, in order, whether it is in one of these folders, at any depth. Not the folders themselves, unless one is
    /// in another. Goes once through the table, however many folders there are: workers only.
    pub(crate) fn is_in_one_of(&self, folders: &[EntryId]) -> Vec<bool> {
        if self.passes_folders_over {
            return self.is_led_through(folders);
        }
        let mut is_chosen = vec![false; self.entries as usize];
        folders.iter().filter(|folder| self.can_contain(**folder)).filter_map(|folder| self.index_of(*folder)).for_each(|index| is_chosen[index] = true);
        // What an entry is in comes before it.
        let mut is_in = Vec::with_capacity(self.entries as usize);
        for entry in self.ids() {
            is_in.push(self.parent(entry).and_then(|parent| self.index_of(parent)).is_some_and(|parent| is_chosen[parent] || is_in[parent]));
        }
        is_in
    }

    /// Of every entry, in order, whether its path leads through one of these folders, wherever its row is: past the
    /// limit on rows for unlisted folders, a folder may be listed after something in it, which then keeps
    /// the row it has (0047 item 5). Not the folders themselves. Goes once through all names: workers only.
    pub(crate) fn is_led_through(&self, folders: &[EntryId]) -> Vec<bool> {
        // Their paths as a tree, by its nodes' numbers. The first is the root, where every path begins.
        const ROOT: u32 = 0;
        const OUTSIDE: u32 = u32::MAX;
        const INSIDE: u32 = u32::MAX - 1;
        let mut steps: HashMap<(u32, &str), u32> = HashMap::new();
        let mut is_chosen = vec![false];
        for folder in folders {
            let mut way: Vec<_> = std::iter::successors(Some(*folder), |entry| self.parent(*entry)).collect();
            way.reverse();
            let mut node = ROOT;
            for part in way.into_iter().flat_map(|entry| components(self.name(entry))) {
                node = *steps.entry((node, part)).or_insert_with(|| {
                    is_chosen.push(false);
                    is_chosen.len() as u32 - 1
                });
            }
            // An archive's own root, "./", contains nothing.
            is_chosen[node as usize] = node != ROOT;
        }

        // What an entry is in comes before it, so where that is is known.
        let mut places: Vec<u32> = Vec::with_capacity(self.entries as usize);
        for entry in self.ids() {
            let from = self.parent(entry).and_then(|parent| self.index_of(parent)).map_or(ROOT, |parent| places[parent]);
            places.push(components(self.name(entry)).fold(from, |place, part| match place {
                OUTSIDE | INSIDE => place,
                node if is_chosen[node as usize] => INSIDE,
                node => steps.get(&(node, part)).copied().unwrap_or(OUTSIDE),
            }));
        }
        places.into_iter().map(|place| place == INSIDE).collect()
    }

    /// The id of the entry at an index that [`index_of`](Self::index_of) gave.
    pub(crate) fn id_at(&self, index: usize) -> EntryId {
        EntryId::new(self.first + index as u32)
    }

    /// Adds an entry. Its parent must be in the table already.
    ///
    /// # Panics
    ///
    /// If the entry is not what the declaration says one is: that is a mistake
    /// of the code that builds tables, all of which is in this crate.
    pub(crate) fn push(&mut self, row: &EntryRow<'_>) -> Result<EntryId, TableFull> {
        // The largest number means "none", and `EntryId::get` promises that 1
        // can be added to an id.
        let id = self.first.checked_add(self.entries).filter(|id| *id < NONE - 1).map(EntryId::new).ok_or(TableFull)?;
        assert!(
            row.parent.is_none_or(|parent| self.index_of(parent).is_some()),
            "the parent {:?} of {id:?} is not in the table",
            row.parent
        );
        assert_eq!(row.cells.len(), self.schema.columns.len(), "an entry has one cell for each declared column");
        let ordinal = ordinal_of(row)?;
        let begins_a_chunk = (self.entries as usize).is_multiple_of(CHUNK);
        if !begins_a_chunk && !self.chunks.last().is_none_or(|last| last.has_room(row)) {
            return Err(TableFull);
        }

        if begins_a_chunk {
            if let Some(full) = self.chunks.last_mut().and_then(Arc::get_mut) {
                full.names.text.shrink_to_fit();
            }
            self.chunks.push(Arc::new(EntryChunk::new(&self.schema)));
        }
        let schema = Arc::clone(&self.schema);
        // Copied if a snapshot has it: at most one chunk for each snapshot.
        if let Some(last) = self.chunks.last_mut() {
            Arc::make_mut(last).push(&schema, row, ordinal);
        }
        self.entries += 1;
        self.listed.entries += u64::from(row.archived.is_some());

        self.totals.add(self.amount_of(id));
        self.bytes_in_all += u128::from(self.bytes(id));
        Ok(id)
    }

    /// Gives an entry that is there other values: a folder that was only implied
    /// turns out to be in the archive as well. Its place, its kind and its name
    /// stay.
    pub(crate) fn revise(&mut self, entry: EntryId, row: &EntryRow<'_>) -> Result<(), TableFull> {
        let (Some(index), ordinal) = (self.index_of(entry), ordinal_of(row)?) else { return Ok(()) };
        if !self.chunks[index >> CHUNK_BITS].has_room(row) {
            return Err(TableFull);
        }
        let before = self.bytes(entry);
        self.listed.entries += u64::from(row.archived.is_some() && !self.is_listed(entry));
        let schema = Arc::clone(&self.schema);
        Arc::make_mut(&mut self.chunks[index >> CHUNK_BITS]).replace(&schema, index % CHUNK, row, ordinal);
        Arc::make_mut(&mut self.revised).push(entry);
        self.bytes_in_all = self.bytes_in_all - u128::from(before) + u128::from(self.bytes(entry));
        self.totals.bytes = u64::try_from(self.bytes_in_all).ok();
        Ok(())
    }

    /// The entries whose values differ from those they had in `earlier`, a table
    /// this one was made from by adding.
    pub(crate) fn revised_since(&self, earlier: &Self) -> &[EntryId] {
        self.revised.get(earlier.revised.len()..).unwrap_or_default()
    }

    /// Notes that the archive says two things of each of these, which are named by where the listing has
    /// them. O(n). `false`: none that is here, or it was known.
    pub(crate) fn mark_in_doubt(&mut self, ordinals: impl IntoIterator<Item = u64>) -> bool {
        let mut ordinals: Vec<u32> = ordinals.into_iter().filter_map(|ordinal| u32::try_from(ordinal).ok()).filter(|ordinal| *ordinal != NONE).collect();
        ordinals.sort_unstable();
        // They come in the listing's order, so that nearly every entry is outside.
        let (Some(first), Some(last)) = (ordinals.first().copied(), ordinals.last().copied()) else { return false };

        let mut is_news = false;
        for (number, chunk) in self.chunks.iter().enumerate() {
            for (at, ordinal) in chunk.ordinals.iter().enumerate() {
                if !(first..=last).contains(ordinal) || ordinals.binary_search(ordinal).is_err() {
                    continue;
                }
                let index = (number << CHUNK_BITS) + at;
                let (word, bit) = (index / 64, 1 << (index % 64));
                if self.in_doubt.get(word).is_none_or(|word| word & bit == 0) {
                    let in_doubt = Arc::make_mut(&mut self.in_doubt);
                    if in_doubt.len() <= word {
                        in_doubt.resize(word + 1, 0);
                    }
                    in_doubt[word] |= bit;
                    is_news = true;
                }
            }
        }
        is_news
    }

    /// `false` too for an entry of an earlier listing.
    pub(crate) fn is_in_doubt(&self, entry: EntryId) -> bool {
        self.index_of(entry).is_some_and(|index| self.in_doubt.get(index / 64).is_some_and(|word| word >> (index % 64) & 1 == 1))
    }

    /// The entries that are in doubt here and were not in `earlier`, a table this one was made from.
    pub(crate) fn in_doubt_since(&self, earlier: &Self) -> Vec<EntryId> {
        if Arc::ptr_eq(&self.in_doubt, &earlier.in_doubt) {
            return Vec::new();
        }
        let mut new = Vec::new();
        for (at, word) in self.in_doubt.iter().enumerate() {
            let mut bits = word & !earlier.in_doubt.get(at).copied().unwrap_or(0);
            while bits != 0 {
                new.push(self.id_at(at * 64 + bits.trailing_zeros() as usize));
                bits &= bits - 1;
            }
        }
        new
    }

    /// Was this one made from `earlier` by adding to it?
    pub(crate) fn continues(&self, earlier: &Self) -> bool {
        self.first == earlier.first && self.entries >= earlier.entries
    }

    /// What all entries amount to: those a filter hides included, and the folders that only the name of
    /// something in them implies. O(1).
    pub fn totals(&self) -> SelectionSummary {
        self.totals
    }

    fn amount_of(&self, entry: EntryId) -> SelectionSummary {
        let is_directory = self.kind(entry) == EntryRowKind::Directory;
        SelectionSummary { rows: 1, directories: u64::from(is_directory), bytes: Some(self.bytes(entry)) }
    }

    /// # Panics
    ///
    /// If the entry is not in this table. Ask [`index_of`](Self::index_of) about
    /// one that may not be.
    fn place(&self, entry: EntryId) -> (&EntryChunk, usize) {
        let index = self.index_of(entry).unwrap_or_else(|| panic!("{entry:?} is not one of {self:?}"));
        (&self.chunks[index >> CHUNK_BITS], index % CHUNK)
    }

    pub(crate) fn name(&self, entry: EntryId) -> &str {
        let (chunk, index) = self.place(entry);
        chunk.names.get(index)
    }

    pub(crate) fn parent(&self, entry: EntryId) -> Option<EntryId> {
        let (chunk, index) = self.place(entry);
        Some(chunk.parents[index]).filter(|parent| *parent != NONE).map(EntryId::new)
    }

    pub(crate) fn kind(&self, entry: EntryId) -> EntryRowKind {
        let (chunk, index) = self.place(entry);
        chunk.marks[index].kind()
    }

    /// Are entries inside one another at all?
    pub(crate) fn folders_contain(&self) -> bool {
        self.schema.folders_contain
    }

    /// Does the archive itself have this entry? `false` for a folder that only the name of something in it
    /// implies, and for an entry of an earlier listing.
    pub fn is_listed(&self, entry: EntryId) -> bool {
        self.index_of(entry).is_some_and(|index| self.chunks[index >> CHUNK_BITS].ordinals[index % CHUNK] != NONE)
    }

    /// Is it a folder with things in it, or that could have?
    pub(crate) fn can_contain(&self, entry: EntryId) -> bool {
        self.schema.folders_contain && self.kind(entry) == EntryRowKind::Directory
    }

    /// How to say "that entry" to a job (0007 D5). `None`: a folder that is only
    /// implied, which the archive does not have.
    pub(crate) fn entry_ref(&self, entry: EntryId) -> Option<EntryRef> {
        let (chunk, index) = self.place(entry);
        let ordinal = Some(chunk.ordinals[index]).filter(|ordinal| *ordinal != NONE)?;
        let marks = chunk.marks[index];
        let check = EntryCheck {
            stored_name_hash: chunk.name_hashes[index],
            size: marks.reported(MarkedFact::Size, || chunk.sizes[index]),
            checksum: marks.reported(MarkedFact::Checksum, || match chunk.other_checksums.get(&(index as u32)) {
                Some(other) => other.clone(),
                None => EntryChecksum::Crc32(chunk.crcs[index]),
            }),
            entry_offset: marks.reported(MarkedFact::EntryOffset, || chunk.entry_offsets[index]),
        };
        Some(EntryRef { ordinal: u64::from(ordinal), check })
    }

    /// Does this column show the entries' names?
    pub(crate) fn is_name(&self, column: ColumnId) -> bool {
        self.schema.columns.iter().any(|(id, place)| *id == column && matches!(place, ColumnPlace::Name))
    }

    pub(crate) fn column_ids(&self) -> impl Iterator<Item = ColumnId> + '_ {
        self.schema.columns.iter().map(|(id, _)| *id)
    }

    /// What this entry adds to a summary's `bytes`.
    pub(crate) fn bytes(&self, entry: EntryId) -> u64 {
        match self.schema.totalled.map(|column| self.cell(entry, column)) {
            Some(CellValue::ByteCount(bytes)) => bytes,
            _ => 0,
        }
    }

    /// As a platform is told it, whatever the columns are.
    pub(crate) fn cell_kind(&self, entry: EntryId) -> CellKind<'_> {
        let (chunk, index) = self.place(entry);
        match chunk.marks[index].kind() {
            EntryRowKind::Directory => CellKind::Directory,
            EntryRowKind::File => CellKind::File { name: chunk.names.get(index) },
            EntryRowKind::Symlink => CellKind::Symlink,
            EntryRowKind::Special => CellKind::Special,
        }
    }

    pub(crate) fn cell(&self, entry: EntryId, column: ColumnId) -> CellValue<'_> {
        let Some((_, place)) = self.schema.columns.iter().find(|(id, _)| *id == column) else { return CellValue::Absent };
        let (chunk, index) = self.place(entry);
        let kind = chunk.marks[index].kind();
        match place {
            ColumnPlace::Kind => CellValue::Kind(self.cell_kind(entry)),
            ColumnPlace::Name => CellValue::Text(chunk.names.get(index)),
            // An archive gives a folder a size of 0, which says nothing about it.
            ColumnPlace::Size if kind == EntryRowKind::Directory => CellValue::Absent,
            ColumnPlace::Size => match chunk.marks[index].reported(MarkedFact::Size, || chunk.sizes[index]) {
                ArchiveReported::Reported(size) => CellValue::ByteCount(size),
                ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => CellValue::Absent,
            },
            ColumnPlace::Stored(at, value) => chunk.columns[*at].cell(index, *value),
        }
    }

    /// The bytes this table occupies, as far as they grow with its entries: for
    /// measuring (0003 Deferred 6).
    pub(crate) fn heap_bytes(&self) -> usize {
        self.chunks.iter().map(|chunk| chunk.heap_bytes()).sum()
    }
}

/// Ordinals count a listing's entries from 0, so one that does not fit is from a
/// listing with more entries than can be shown.
fn ordinal_of(row: &EntryRow<'_>) -> Result<u32, TableFull> {
    match row.archived {
        None => Ok(NONE),
        Some((ordinal, _)) => u32::try_from(ordinal).ok().filter(|ordinal| *ordinal != NONE).ok_or(TableFull),
    }
}

impl EntryChunk {
    fn new(schema: &TableSchema) -> Self {
        let stored = schema.columns.iter().filter_map(|(_, place)| match place {
            ColumnPlace::Stored(_, value) => Some(StoredColumn::new(*value)),
            ColumnPlace::Kind | ColumnPlace::Name | ColumnPlace::Size => None,
        });
        Self { columns: stored.collect(), ..Self::default() }
    }

    /// Would this row's texts still end below 4 GiB? Of 4096 entries that is a
    /// megabyte for each, so only an archive made to do it gets there.
    fn has_room(&self, row: &EntryRow<'_>) -> bool {
        let stored = self.columns.iter().filter_map(|column| match column {
            StoredColumn::Text { texts, .. } => Some(texts.text.len()),
            _ => None,
        });
        let new = row.cells.iter().map(|cell| if let StoredCellValue::Text(text) = cell { text.len() } else { 0 }).max();
        let longest = stored.chain([self.names.text.len()]).max().unwrap_or(0);
        u32::try_from(longest.saturating_add(new.unwrap_or(0).max(row.name.len()))).is_ok()
    }

    fn push(&mut self, schema: &TableSchema, row: &EntryRow<'_>, ordinal: u32) {
        let index = self.parents.len();
        self.names.push(row.name);
        self.parents.push(row.parent.map_or(NONE, EntryId::get));
        self.marks.push(EntryMarks::default());
        self.ordinals.push(NONE);
        self.name_hashes.push(0);
        self.sizes.push(0);
        self.crcs.push(0);
        self.entry_offsets.push(0);
        for column in &mut self.columns {
            column.push_absent();
        }
        self.replace(schema, index, row, ordinal);
    }

    /// Everything about an entry but its name and its parent.
    fn replace(&mut self, schema: &TableSchema, index: usize, row: &EntryRow<'_>, ordinal: u32) {
        let check = row.archived.map(|(_, check)| check);
        self.marks[index] = EntryMarks::new(row.kind, check);
        self.ordinals[index] = ordinal;
        if let Some(check) = check {
            let or_0 = |reported: &ArchiveReported<u64>| if let ArchiveReported::Reported(value) = reported { *value } else { 0 };
            self.name_hashes[index] = check.stored_name_hash;
            self.sizes[index] = or_0(&check.size);
            self.entry_offsets[index] = or_0(&check.entry_offset);
            match &check.checksum {
                ArchiveReported::Reported(EntryChecksum::Crc32(crc)) => self.crcs[index] = *crc,
                ArchiveReported::Reported(other) => {
                    self.other_checksums.insert(index as u32, other.clone());
                }
                ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => {}
            }
        }
        for ((column, place), cell) in schema.columns.iter().zip(row.cells) {
            if let ColumnPlace::Stored(at, value) = place {
                self.columns[*at].set(index, *column, *value, cell);
            }
        }
    }

    fn heap_bytes(&self) -> usize {
        fn of<T>(values: &Vec<T>) -> usize {
            values.capacity() * size_of::<T>()
        }
        let texts = |texts: &TextColumn| texts.text.capacity() + of(&texts.ends);
        let address = of(&self.ordinals) + of(&self.name_hashes) + of(&self.sizes) + of(&self.crcs) + of(&self.entry_offsets);
        let stored = self.columns.iter().map(|column| match column {
            StoredColumn::Text { texts: column, present } => texts(column) + of(present),
            StoredColumn::Number { values, present } => of(values) + of(present),
            StoredColumn::Timestamp { seconds, nanos } => of(seconds) + of(nanos),
            StoredColumn::Ratio(values) => of(values),
            StoredColumn::Flag(values) => of(values),
        });
        texts(&self.names) + of(&self.parents) + of(&self.marks) + address + stored.sum::<usize>()
    }
}

impl StoredColumn {
    fn new(value: CellValueType) -> Self {
        match value {
            CellValueType::Text | CellValueType::Kind => Self::Text { texts: TextColumn::default(), present: Vec::new() },
            CellValueType::ByteCount | CellValueType::Count => Self::Number { values: Vec::new(), present: Vec::new() },
            CellValueType::Timestamp => Self::Timestamp { seconds: Vec::new(), nanos: Vec::new() },
            CellValueType::Ratio => Self::Ratio(Vec::new()),
            CellValueType::Flag => Self::Flag(Vec::new()),
        }
    }

    fn push_absent(&mut self) {
        match self {
            Self::Text { texts, present } => {
                texts.push("");
                present.push(false);
            }
            Self::Number { values, present } => {
                values.push(0);
                present.push(false);
            }
            Self::Timestamp { seconds, nanos } => {
                seconds.push(0);
                nanos.push(ABSENT_NANOS);
            }
            Self::Ratio(values) => values.push((0, 0)),
            Self::Flag(values) => values.push(None),
        }
    }

    fn set(&mut self, index: usize, column: ColumnId, declared: CellValueType, cell: &StoredCellValue) {
        match (self, cell) {
            (Self::Text { texts, present }, StoredCellValue::Text(text)) => {
                texts.replace(index, text);
                present[index] = true;
            }
            (Self::Text { texts, present }, StoredCellValue::Absent) => {
                texts.replace(index, "");
                present[index] = false;
            }
            (Self::Number { values, present }, StoredCellValue::ByteCount(value)) if declared == CellValueType::ByteCount => {
                (values[index], present[index]) = (*value, true);
            }
            (Self::Number { values, present }, StoredCellValue::Count(value)) if declared == CellValueType::Count => {
                (values[index], present[index]) = (*value, true);
            }
            (Self::Number { present, .. }, StoredCellValue::Absent) => present[index] = false,
            (Self::Timestamp { seconds, nanos }, StoredCellValue::Timestamp(value)) => {
                (seconds[index], nanos[index]) = (value.seconds, value.nanos.min(ABSENT_NANOS - 1));
            }
            (Self::Timestamp { nanos, .. }, StoredCellValue::Absent) => nanos[index] = ABSENT_NANOS,
            (Self::Ratio(values), StoredCellValue::Ratio { part, whole }) => values[index] = (*part, *whole),
            (Self::Ratio(values), StoredCellValue::Absent) => values[index] = (0, 0),
            (Self::Flag(values), StoredCellValue::Flag(value)) => values[index] = Some(*value),
            (Self::Flag(values), StoredCellValue::Absent) => values[index] = None,
            (_, cell) => panic!("the column `{}` was given {cell:?}, and is declared {declared:?}", column.0),
        }
    }

    fn cell(&self, index: usize, declared: CellValueType) -> CellValue<'_> {
        match self {
            Self::Text { texts, present } if present[index] => CellValue::Text(texts.get(index)),
            Self::Number { values, present } if present[index] => match declared {
                CellValueType::Count => CellValue::Count(values[index]),
                _ => CellValue::ByteCount(values[index]),
            },
            Self::Timestamp { seconds, nanos } if nanos[index] != ABSENT_NANOS => {
                CellValue::Timestamp(JobTimestamp { seconds: seconds[index], nanos: nanos[index] })
            }
            Self::Ratio(values) if values[index].1 != 0 => CellValue::Ratio { part: values[index].0, whole: values[index].1 },
            Self::Flag(values) => values[index].map_or(CellValue::Absent, CellValue::Flag),
            Self::Text { .. } | Self::Number { .. } | Self::Timestamp { .. } | Self::Ratio(_) => CellValue::Absent,
        }
    }
}

impl TextColumn {
    /// Quick for the last, which is where nearly all are written. Elsewhere it
    /// moves what is behind it, at most a chunk's.
    fn replace(&mut self, index: usize, text: &str) {
        let range = self.range(index);
        if self.text[range.clone()] == *text {
            return;
        }
        let (before, after) = (range.len() as u32, text.len() as u32);
        self.text.replace_range(range, text);
        for end in &mut self.ends[index..] {
            *end = *end - before + after;
        }
    }
}

/// As a snapshot's: it is the larger of the two. What another table still has is
/// not freed here, and costs nothing.
impl Drop for EntryTable {
    fn drop(&mut self) {
        let ours_alone = self.chunks.iter().filter(|chunk| Arc::strong_count(chunk) == 1).count() * CHUNK;
        free_elsewhere(ours_alone, (std::mem::take(&mut self.chunks), std::mem::take(&mut self.revised)));
    }
}

/// How large it is and what its columns are. Never the entries: a log line must
/// not be the size of a document.
impl fmt::Debug for EntryTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EntryTable")
            .field("entries", &self.entry_count())
            .field("first", &self.first)
            .field("columns", &self.column_ids().map(|column| column.0).collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}
