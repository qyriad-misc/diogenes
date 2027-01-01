//! One presentation of a collection, and the coordinates into it.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diogenes_ui_model::{ColumnId, SortDirection};

use super::free::free_elsewhere;
use super::{CollectionArrangement, EntryRowKind, EntryTable};
use crate::{CellKind, CellValue};

/// Who an entry *is*, for the life of one open document. Never reused within
/// it, and meaningless in another document (0003 D5).
///
/// Not the archive's own numbering: a job is given an `EntryRef`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(u32);

impl EntryId {
    /// The entry a toolkit remembered by number. Only for a number that came
    /// from [`get`](Self::get).
    pub const fn new(number: u32) -> Self {
        Self(number)
    }

    /// As a number, for a toolkit that can remember nothing else: Qt's
    /// `internalId` (0004 D5.2). Below `u32::MAX`, so that adding 1 to make room
    /// for the root cannot overflow.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Where a row *sits* among its parent's children, in exactly one
/// [`CollectionSnapshot`] (0003 D5). From 0. Never keep one across a
/// transition; keep the [`EntryId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnapshotRow(u32);

impl SnapshotRow {
    /// The row at this position, as a toolkit counts them.
    pub const fn new(position: u32) -> Self {
        Self(position)
    }

    /// Its position.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Which snapshot. Unique in the process, over all documents and collections,
/// and increasing with every snapshot of a collection (0003 D5).
///
/// That it is unique is what tells apart the transitions of two documents that
/// show the same declared collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnapshotGeneration(u64);

impl SnapshotGeneration {
    /// The generations below this are for the empty snapshots documents begin
    /// with, which `update` numbers from its own state: it must be a function of
    /// its arguments, and so may not touch the process-wide counter.
    const FIRST_DERIVED: u64 = 1 << 32;

    pub(crate) const fn of_empty(number: u32) -> Self {
        Self(number as u64)
    }

    /// A new one, for a worker that has built a snapshot. Any thread.
    pub(crate) fn next_derived() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(SnapshotGeneration::FIRST_DERIVED);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// What a collection is sorted by (0003 D3). No ruling fixes this shape: a
/// column and a direction are what every platform's header can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortSpec {
    /// The column, which must be declared sortable.
    pub column: ColumnId,
    /// Which end comes first.
    pub direction: SortDirection,
}

/// What narrows a collection (0003 D3; "a text narrowing", 0002 D5). The
/// default narrows nothing.
///
/// **An entry is found if its path contains the text**: `docs/a` finds `docs/a.txt`, and `docs` finds
/// everything in that folder. The whole document is searched, wherever a view is in it. What has a row, and what a folder's row
/// stands for, is for [`found_rows`](Self::found_rows) to say:
///
/// - [`InTheirFolders`](FoundRowsLayout::InTheirFolders): everything that is found has a row. A folder on the way to it is shown as
///   well, and nothing else in it is. What such a folder stands for when it is selected is [`FolderOnTheWay`]'s to say, and how much of it is
///   shown, [`CollectionSnapshot::shown_part_of`]'s. The same entries are found whether they are shown in folders or side by side.
/// - [`InOneList`](FoundRowsLayout::InOneList): only what was found *itself* has one, which is what a match ends in the own part of
///   the path of, the "/" before its name included. `docs` gives the folder and not each thing in it, and `docs/` what stands
///   directly in it. **A folder is then the whole folder,** also what does not have the text. With what is in them these are the
///   same entries (0061 sections 2 to 4).
///
/// It is a language of its own, with no special characters. Letters are compared as a selection by
/// name compares them (0035 section 4), so that what one finds the other finds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterSpec {
    /// What the user typed, as they typed it: spaces count. Empty: everything is shown.
    pub text: String,
    /// Take a capital and its small letter for one. Exactly as written, unless this is asked for:
    /// a surface where people expect otherwise asks for it.
    pub ignoring_case: bool,
    /// How what is found is laid out. Does nothing while `text` is empty. From the plan, as `ignoring_case` is.
    pub found_rows: FoundRowsLayout,
}

impl FilterSpec {
    /// Is anything looked for? Ask this and do not compare with the default: how the finds would be laid out is no search.
    pub fn narrows(&self) -> bool {
        !self.text.is_empty()
    }

    /// Whether what it shows is one list of finds, side by side under the root.
    pub fn is_one_list(&self) -> bool {
        self.narrows() && matches!(self.found_rows, FoundRowsLayout::InOneList { .. })
    }

    /// Whether the first row is selected by the search itself.
    pub(crate) fn selects_the_first_find(&self) -> bool {
        self.narrows() && matches!(self.found_rows, FoundRowsLayout::InOneList { first_find: FirstFind::IsSelectedUntilSomebodyChooses, .. })
    }

    /// Whether a folder that is selected stands for everything that the archive has in it, though the search may not show all of that.
    pub(crate) fn has_whole_folders(&self) -> bool {
        let is_whole = match self.found_rows {
            FoundRowsLayout::InTheirFolders { a_folder_on_the_way } => a_folder_on_the_way == FolderOnTheWay::IsTheWholeFolder,
            FoundRowsLayout::InOneList { .. } => true,
        };
        self.narrows() && is_whole
    }
}

/// How a search lays out what it found (0061 section 1).
///
/// A view that shows one folder at a time must not use [`InTheirFolders`](Self::InTheirFolders): it would show a folder that is
/// only on the way to a find, and nobody could see how little of it that row stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundRowsLayout {
    /// Where they are, with the folders on the way to them. For trees.
    InTheirFolders {
        /// What somebody gets who selects such a folder.
        a_folder_on_the_way: FolderOnTheWay,
    },
    /// Every entry that was found itself, side by side under the root. No folder on the way.
    InOneList {
        /// What is below the folder one is in stands before the rest. At the top of the document it does nothing.
        nearest_first: bool,
        /// Whether the search selects the first row.
        first_find: FirstFind,
    },
}

impl Default for FoundRowsLayout {
    fn default() -> Self {
        Self::InTheirFolders { a_folder_on_the_way: FolderOnTheWay::default() }
    }
}

/// What is acted on when a folder is selected that a search shows only because a find is in it (0061, amendment 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FolderOnTheWay {
    /// The folder and everything in it, shown or not. Whoever asks for this has the row say how much of it is shown
    /// ([`CollectionSnapshot::shown_part_of`]), or more comes of it than anybody could know.
    IsTheWholeFolder,
    /// What is shown in it, and nothing that the search hides (0003 D6.3).
    #[default]
    IsWhatIsShownOfIt,
}

/// What a search does with the first thing that it finds (0073).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FirstFind {
    /// Nothing. What was selected and is still shown stays selected.
    #[default]
    IsNotSelected,
    /// It is selected, alone, with the first rows of every new text, whatever was selected before. Within one text the selection
    /// then follows the first row, through more of the listing and other orders, until somebody selects or deselects: that is theirs
    /// until the next text. Who made it is in [`CollectionSelection::made_by`](super::CollectionSelection::made_by).
    IsSelectedUntilSomebodyChooses,
}

/// What a run of rows amounts to (0003 D5). Counts the rows themselves and not
/// what is inside a folder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RangeSummary {
    /// How many rows.
    pub rows: u64,
    /// How many of them are folders.
    pub directories: u64,
    /// The sum of their sizes; one whose size is unknown adds nothing. `None`: it is not known, because the rows up to the last of these come to more
    /// than a `u64` holds. No disk has so much, and an archive may say it.
    pub bytes: Option<u64>,
}

/// How much of a folder a search shows: [`CollectionSnapshot::shown_part_of`]. In it at any depth, and everything but folders counts as a
/// file, as where facts count them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShownPart {
    /// The files in it that are shown.
    pub files: u32,
    /// All files in it.
    pub of: u32,
}

/// A question type-ahead asks (0003 A5; 0005 "Consequences", (e)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefixSearch<'a> {
    /// Among whose children.
    pub parent: Option<EntryId>,
    /// The first row to look at.
    pub start: SnapshotRow,
    /// Go on from the first row after the last one.
    pub wrap: bool,
    /// What the name begins with, as typed.
    pub prefix: &'a str,
}

/// This build cannot answer a prefix search.
///
/// Nobody has yet found a way that is not O(n) when the order is not by name,
/// and the snapshot may have no O(n) method (0003 A5; roadmap M7.D). An adapter
/// that gets this does nothing with the key, and says so once in its log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefixSearchUnavailable;

impl fmt::Display for PrefixSearchUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("typing a name to select it is not implemented yet: a prefix search without walking every row is roadmap package M7.D")
    }
}

impl std::error::Error for PrefixSearchUnavailable {}

/// One presentation of a collection: these entries, in this order (0003 D5).
///
/// Immutable and `Send + Sync`: built on a worker, read anywhere without locks,
/// kept for as long as anyone holds the `Arc`. A forest, whose root is the
/// parent `None`; a flat presentation has all its rows there. Children are
/// present whether or not their parent is expanded, which is the store's to
/// know and not the snapshot's.
///
/// **Every method is O(1) or O(log n).** There is deliberately no iterator and
/// no call that touches every entry: whoever seems to need one is on the wrong
/// thread (0003 D2.3).
///
/// Methods that take an [`EntryId`] expect one of this document.
pub struct CollectionSnapshot {
    generation: SnapshotGeneration,
    table: Arc<EntryTable>,
    sort: SortSpec,
    filter: FilterSpec,
    arrangement: CollectionArrangement,
    /// Of one list of finds that is divided: which folder's come first, and how many they are.
    nearest: Option<NearestRows>,
    /// Shared by snapshots that differ only in what is known of their entries.
    rows: Arc<SnapshotRows>,
}

/// Which entries, and where each is.
struct SnapshotRows {
    /// Every entry that is in this snapshot; siblings adjacent, in order.
    order: Vec<EntryId>,
    root: ChildSpan,
    /// By `EntryTable::index_of`: where its children are in `order`.
    children: Vec<ChildSpan>,
    /// By the same: where it is in `order`, or `NOWHERE`.
    places: Vec<u32>,
    /// Over `order`, each one longer than it: the sum of everything before.
    directories_before: Vec<u32>,
    bytes_before: Vec<u64>,
    /// The folders here of whose files a search in folders hides some, by `EntryTable::index_of` and in its order.
    partly_shown: Vec<(u32, ShownPart)>,
}

const NOWHERE: u32 = u32::MAX;

/// Where a list of finds is divided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NearestRows {
    /// What is in it, at any depth, is near.
    pub folder: EntryId,
    pub rows: u32,
}

#[derive(Debug, Clone, Copy, Default)]
struct ChildSpan {
    start: u32,
    len: u32,
}

/// The children of each parent, in order: what a derivation decides.
pub(crate) type ChildOrder = BTreeMap<Option<EntryId>, Vec<EntryId>>;

impl CollectionSnapshot {
    /// O(n). For workers and for the empty snapshot of a new document. What
    /// `children` lists under a parent that is itself not shown is not shown. Of one list of finds, everything is listed under
    /// `None`, and nothing under anything else.
    pub(crate) fn build(
        generation: SnapshotGeneration,
        table: Arc<EntryTable>,
        sort: SortSpec,
        filter: FilterSpec,
        arrangement: CollectionArrangement,
        children: &ChildOrder,
    ) -> Self {
        let entries = table.entry_count() as usize;
        let mut order = Vec::with_capacity(entries);
        let mut spans = vec![ChildSpan::default(); entries];
        let mut places = vec![NOWHERE; entries];

        let is_one_list = filter.is_one_list();
        let mut append_children_of = |parent: Option<EntryId>, order: &mut Vec<EntryId>| {
            let start = order.len() as u32;
            for child in children.get(&parent).into_iter().flatten() {
                debug_assert!(is_one_list && parent.is_none() || table.parent(*child) == parent, "{child:?} is listed under a parent that is not its own");
                if let Some(index) = table.index_of(*child) {
                    places[index] = order.len() as u32;
                }
                order.push(*child);
            }
            ChildSpan { start, len: order.len() as u32 - start }
        };

        let root = append_children_of(None, &mut order);
        // Of one list what a find has in it is not looked for: there is no such row.
        let mut next = if is_one_list { order.len() } else { 0 };
        while next < order.len() {
            let entry = order[next];
            if let Some(index) = table.index_of(entry).filter(|_| table.can_contain(entry)) {
                spans[index] = append_children_of(Some(entry), &mut order);
            }
            next += 1;
        }

        let mut directories_before = Vec::with_capacity(order.len() + 1);
        let mut bytes_before = Vec::with_capacity(order.len() + 1);
        let (mut directories, mut bytes) = (0, 0_u64);
        directories_before.push(directories);
        bytes_before.push(bytes);
        for entry in &order {
            directories += u32::from(table.kind(*entry) == EntryRowKind::Directory);
            // An archive states its sizes, and may lie: saturate, do not wrap. `summarise` knows by it that a sum is none.
            bytes = bytes.saturating_add(table.bytes(*entry));
            directories_before.push(directories);
            bytes_before.push(bytes);
        }

        let partly_shown = if filter.narrows() && !is_one_list { partly_shown(&table, &places) } else { Vec::new() };
        let rows = SnapshotRows { order, root, children: spans, places, directories_before, bytes_before, partly_shown };
        Self { generation, table, sort, filter, arrangement, nearest: None, rows: Arc::new(rows) }
    }

    /// The same, where the first rows of its one list are those near to somebody.
    pub(crate) fn divided(self, nearest: Option<NearestRows>) -> Self {
        debug_assert!(nearest.is_none_or(|nearest| self.filter.is_one_list() && nearest.rows <= self.child_count(None)));
        Self { nearest, ..self }
    }

    pub(crate) fn nearest(&self) -> Option<NearestRows> {
        self.nearest
    }

    /// Of a search that is laid out in one list with what is nearest first: how many of the rows are near, that is in the folder
    /// that the view is in, at any depth. They are the first, and the rest are from elsewhere. `None`: the list is not divided, because
    /// nothing is looked for, or the rows are laid out otherwise, or the view is at the top, where everything is near (0061 section 3).
    pub fn nearest_rows(&self) -> Option<u32> {
        self.nearest.map(|nearest| nearest.rows)
    }

    /// The same rows of a table that has the same entries and knows more of them, though nothing that
    /// they are sorted, narrowed or added up by; and an arrangement that moves none of them. O(1).
    pub(crate) fn of_the_same_rows(&self, generation: SnapshotGeneration, table: Arc<EntryTable>, arrangement: CollectionArrangement) -> Self {
        debug_assert!(table.continues(&self.table) && table.entry_count() == self.table.entry_count());
        Self { generation, table, sort: self.sort, filter: self.filter.clone(), arrangement, nearest: self.nearest, rows: Arc::clone(&self.rows) }
    }

    /// Which snapshot this is.
    pub fn generation(&self) -> SnapshotGeneration {
        self.generation
    }

    /// What it is sorted by. The sort the *user* last asked for, which a header
    /// should indicate, may be ahead of it:
    /// [`StoreView::sort_requested`](crate::StoreView::sort_requested).
    pub fn sort(&self) -> &SortSpec {
        &self.sort
    }

    /// What it is narrowed by.
    pub fn filter(&self) -> &FilterSpec {
        &self.filter
    }

    /// How its rows compare, beside the sort. As with the sort, what the person has asked for may be
    /// ahead of it.
    pub fn arrangement(&self) -> CollectionArrangement {
        self.arrangement
    }

    /// How many children `parent` has here; `None` asks about the root. 0 for a
    /// parent that is not in this snapshot.
    pub fn child_count(&self, parent: Option<EntryId>) -> u32 {
        self.span(parent).len
    }

    /// The child at `row` of `parent`.
    ///
    /// # Panics
    ///
    /// If `row` is not below [`child_count`](Self::child_count). It was then
    /// taken from another snapshot, and any answer would be the wrong entry.
    pub fn child_at(&self, parent: Option<EntryId>, row: SnapshotRow) -> EntryId {
        let span = self.span(parent);
        assert!(
            row.get() < span.len,
            "row {} of {parent:?} was asked of {:?}, which has {} rows there; a row is good for one snapshot only",
            row.get(),
            self.generation,
            span.len,
        );
        self.rows.order[(span.start + row.get()) as usize]
    }

    /// Where an entry is: its parent, and its row there. `None`: the entry is
    /// not in this snapshot (filtered out, or removed). In one list of finds every row is under the root, whatever folder the entry
    /// is in, and what is in a found folder has none unless it was found itself.
    pub fn locate(&self, entry: EntryId) -> Option<(Option<EntryId>, SnapshotRow)> {
        let place = self.rows.places.get(self.table.index_of(entry)?).copied().filter(|place| *place != NOWHERE)?;
        let parent = if self.filter.is_one_list() { None } else { self.table.parent(entry) };
        Some((parent, SnapshotRow::new(place - self.span(parent).start)))
    }

    /// Whose children a view of one folder at a time shows while it is in `folder`: that folder's, or the root's, where a search
    /// has laid out what it found in one list.
    pub fn parent_shown(&self, folder: Option<EntryId>) -> Option<EntryId> {
        folder.filter(|_| !self.filter.is_one_list())
    }

    /// Can it be opened up, or gone into? True for every folder, an empty one
    /// too; for none where the collection is declared `Flat`, whose rows are side
    /// by side.
    pub fn is_expandable(&self, entry: EntryId) -> bool {
        self.locate(entry).is_some() && self.table.can_contain(entry)
    }

    /// The value in one cell, for the platform to format. `Absent` also for a
    /// column the collection does not declare, and for an entry of an earlier
    /// listing of the same document.
    pub fn cell(&self, entry: EntryId, column: ColumnId) -> CellValue<'_> {
        if self.table.index_of(entry).is_none() {
            return CellValue::Absent;
        }
        self.table.cell(entry, column)
    }

    /// What sort of thing an entry is, for its icon: every row has one, whether or not a column
    /// of type `Kind` is declared (0020 item 2). `None` for an entry of an earlier listing of the
    /// same document.
    pub fn kind(&self, entry: EntryId) -> Option<CellKind<'_>> {
        self.table.index_of(entry)?;
        Some(self.table.cell_kind(entry))
    }

    /// What `rows` of `parent` amount to: O(1) whatever their number. Rows past
    /// the end count for nothing.
    pub fn summarise(&self, parent: Option<EntryId>, rows: Range<SnapshotRow>) -> RangeSummary {
        let span = self.span(parent);
        let end = rows.end.get().min(span.len);
        let start = rows.start.get().min(end);
        let (first, last) = ((span.start + start) as usize, (span.start + end) as usize);
        RangeSummary {
            rows: u64::from(end - start),
            directories: u64::from(self.rows.directories_before[last] - self.rows.directories_before[first]),
            bytes: Some(self.rows.bytes_before[last]).filter(|bytes| *bytes < u64::MAX || first == last).map(|bytes| bytes - self.rows.bytes_before[first]),
        }
    }

    /// The first row whose name begins with what was typed, for the platform's
    /// type-ahead. `Ok(None)`: there is none.
    ///
    /// # Errors
    ///
    /// Always, until roadmap package M7.D: see [`PrefixSearchUnavailable`].
    pub fn find_prefix(&self, _search: PrefixSearch<'_>) -> Result<Option<SnapshotRow>, PrefixSearchUnavailable> {
        Err(PrefixSearchUnavailable)
    }

    /// Whether the archive says two things of this entry, so that another program may show or extract
    /// it as something else (0024 item 3): its own header differs from the list of contents in its
    /// name, its size, its method or its checksum, or is not there. **Say it beside the row's icon, with an
    /// accessible description, and never by colour alone.**
    ///
    /// It becomes true while the rows are shown, some time after the listing is complete, since the
    /// headers are compared only then (0037 item 4.7). The row stays where it is: the
    /// change is a [`CellsChanged`](super::CollectionChange::CellsChanged) unless something else is new too.
    pub fn is_in_doubt(&self, entry: EntryId) -> bool {
        self.table.is_in_doubt(entry)
    }

    /// The folder that an entry is in, whether or not a filter leaves either of them; `None` for one
    /// at the root, and for an entry of an earlier listing. With it a view that shows a folder at a
    /// time can name the way to where it is, and offer the way up, while a filter hides both.
    pub fn folder_of(&self, entry: EntryId) -> Option<EntryId> {
        self.table.index_of(entry)?;
        self.table.parent(entry)
    }

    /// Is it a folder that a view of one at a time can be in? Also one that the filter hides: whoever types in
    /// it is not thrown out by a letter that nothing in it has, and can go up from it all the same.
    pub(crate) fn can_be_in(&self, folder: EntryId) -> bool {
        self.is_expandable(folder) || (self.filter.narrows() && self.table.index_of(folder).is_some() && self.table.can_contain(folder))
    }

    /// Of a folder that is on the way to what was found: how many of the files in it are shown, and how many there are. `None`: none of its
    /// files is hidden, or nothing is looked for in folders. O(log n).
    ///
    /// `None` too, whatever is hidden, if the archive leads through more unlisted folders than get a row: what is in a folder's
    /// rows is then not all that its path leads to (0047 item 5), and a count of them would be wrong.
    ///
    /// It is another with each text, and as more is listed. A step that is [`Spliced`](super::CollectionChange::Spliced) does not say of which folders.
    pub fn shown_part_of(&self, folder: EntryId) -> Option<ShownPart> {
        let index = self.table.index_of(folder)? as u32;
        let parts = &self.rows.partly_shown;
        parts.binary_search_by_key(&index, |(folder, _)| *folder).ok().map(|at| parts[at].1)
    }

    /// The folders of which another part is shown here than in `earlier`, whose table this one's continues. For workers.
    pub(crate) fn shown_in_part_otherwise_than(&self, earlier: &Self) -> Vec<EntryId> {
        let (now, before) = (&self.rows.partly_shown, &earlier.rows.partly_shown);
        let differs = |index: u32| self.shown_part_of(self.table.id_at(index as usize)) != earlier.shown_part_of(self.table.id_at(index as usize));
        let mut differ: Vec<_> = now.iter().chain(before).map(|(index, _)| *index).filter(|index| differs(*index)).collect();
        differ.sort_unstable();
        differ.dedup();
        differ.into_iter().map(|index| self.table.id_at(index as usize)).collect()
    }

    /// Every entry that is in this snapshot, siblings side by side. For workers. Equal for two
    /// snapshots of one listing: the same rows in the same places.
    pub(crate) fn order(&self) -> &[EntryId] {
        &self.rows.order
    }

    pub(crate) fn table(&self) -> &Arc<EntryTable> {
        &self.table
    }

    /// Every child of `parent`, in order. For workers: whoever walks it walks a
    /// document.
    pub(crate) fn children_of(&self, parent: Option<EntryId>) -> &[EntryId] {
        let span = self.span(parent);
        &self.rows.order[span.start as usize..(span.start + span.len) as usize]
    }

    /// The bytes it occupies, as far as they grow with its entries and without its
    /// table: for measuring (0003 Deferred 6).
    pub(crate) fn heap_bytes(&self) -> usize {
        fn of<T>(values: &Vec<T>) -> usize {
            values.capacity() * size_of::<T>()
        }
        let rows = &self.rows;
        of(&rows.order) + of(&rows.children) + of(&rows.places) + of(&rows.directories_before) + of(&rows.bytes_before) + of(&rows.partly_shown)
    }

    /// The children of every parent, as `build` takes them. O(n): workers only.
    pub(crate) fn child_order(&self) -> ChildOrder {
        let mut children = ChildOrder::from([(None, self.children_of(None).to_vec())]);
        for entry in &self.rows.order {
            let inside = self.children_of(Some(*entry));
            if !inside.is_empty() {
                children.insert(Some(*entry), inside.to_vec());
            }
        }
        children
    }

    fn span(&self, parent: Option<EntryId>) -> ChildSpan {
        match parent {
            None => self.rows.root,
            Some(parent) => {
                let index = self.table.index_of(parent);
                index.and_then(|index| self.rows.children.get(index)).copied().unwrap_or_default()
            }
        }
    }
}

/// Of each folder that has a place, and some of whose files have none, how many have. O(n), once from the last entry to the first: what is in
/// a folder comes after it.
fn partly_shown(table: &EntryTable, places: &[u32]) -> Vec<(u32, ShownPart)> {
    if !table.folders_contain() || table.passes_folders_over() {
        return Vec::new();
    }
    let mut parts = vec![ShownPart::default(); places.len()];
    let mut partly_shown = Vec::new();
    for (index, place) in places.iter().enumerate().rev() {
        let entry = table.id_at(index);
        let inside = if table.kind(entry) == EntryRowKind::Directory {
            let part = parts[index];
            if part.files < part.of && *place != NOWHERE {
                partly_shown.push((index as u32, part));
            }
            part
        } else {
            ShownPart { files: u32::from(*place != NOWHERE), of: 1 }
        };
        if let Some(above) = table.parent(entry).and_then(|parent| table.index_of(parent)) {
            parts[above].files += inside.files;
            parts[above].of += inside.of;
        }
    }
    partly_shown.reverse();
    partly_shown
}

/// Costs the thread that lets go last nothing to speak of, whatever the size.
impl Drop for SnapshotRows {
    fn drop(&mut self) {
        use std::mem::take;
        let columns = (take(&mut self.directories_before), take(&mut self.bytes_before), take(&mut self.partly_shown));
        free_elsewhere(self.places.len(), (take(&mut self.order), take(&mut self.children), take(&mut self.places), columns));
    }
}

impl fmt::Debug for SnapshotRows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SnapshotRows({})", self.order.len())
    }
}

/// Which it is and how large. Never the entries: a log line must not be the
/// size of a document.
impl fmt::Debug for CollectionSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CollectionSnapshot")
            .field("generation", &self.generation.0)
            .field("shown", &self.rows.order.len())
            .field("sort", &self.sort)
            .field("filter", &self.filter)
            .finish_non_exhaustive()
    }
}
