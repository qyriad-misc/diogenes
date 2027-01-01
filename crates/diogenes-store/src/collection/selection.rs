//! What is selected, and what an action is given of it (0003 D6).

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use super::{CollectionSnapshot, EntryId, RangeSummary, RowRanges, SelectedRows, SnapshotGeneration, SnapshotRow};

/// Which state of a selection. Changes with every edit of the user's, so that a
/// worker's projection of an older one is recognised (0003 D6.3–D6.4); not when
/// a transition carries the same selection over. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct SelectionRevision(pub(crate) u64);

/// How much is selected: all that enablement and status text may depend on
/// (0003 D2.4). Kept current by the store; reading it costs nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectionSummary {
    /// How many rows.
    pub rows: u64,
    /// How many of them are folders.
    pub directories: u64,
    /// The sum of their own sizes; not of what is inside selected folders. `None`: it is not known, because what is listed comes to more than a `u64`
    /// holds.
    pub bytes: Option<u64>,
}

/// Of nothing.
impl Default for SelectionSummary {
    fn default() -> Self {
        Self { rows: 0, directories: 0, bytes: Some(0) }
    }
}

impl SelectionSummary {
    pub(crate) fn add(&mut self, more: impl Into<Self>) {
        let more = more.into();
        self.rows += more.rows;
        self.directories += more.directories;
        self.bytes = self.bytes.zip(more.bytes).and_then(|(bytes, more)| bytes.checked_add(more));
    }
}

impl From<RangeSummary> for SelectionSummary {
    fn from(RangeSummary { rows, directories, bytes }: RangeSummary) -> Self {
        Self { rows, directories, bytes }
    }
}

/// Who chose what is selected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionMadeBy {
    /// Somebody, or the store because of where they asked to go.
    #[default]
    Somebody,
    /// A search, so that keys have something to act on. It follows the first row, until somebody selects or deselects
    /// ([`FirstFind`](super::FirstFind)).
    TheSearch,
}

/// What is selected in one collection of one document, as rows of one snapshot
/// (0003 D6).
#[derive(Debug, Clone)]
pub struct CollectionSelection {
    /// The snapshot these rows index.
    pub generation: SnapshotGeneration,
    /// The selected rows under each parent. A parent without any is not a key.
    /// Shared until edited.
    pub by_parent: Arc<SelectedRows>,
    /// Which state of the selection this is.
    pub revision: SelectionRevision,
    /// What it amounts to.
    pub summary: SelectionSummary,
    /// Who made it. It can change without the [`revision`](Self::revision), which counts edits.
    pub made_by: SelectionMadeBy,
}

impl CollectionSelection {
    pub(crate) fn none_of(snapshot: &CollectionSnapshot) -> Self {
        Self {
            generation: snapshot.generation(),
            by_parent: Arc::default(),
            revision: SelectionRevision::default(),
            summary: SelectionSummary::default(),
            made_by: SelectionMadeBy::default(),
        }
    }

    /// Is this row selected? What a model-side selection is asked for every
    /// visible row. `row` is one of the snapshot with this `generation`.
    pub fn contains(&self, parent: Option<EntryId>, row: SnapshotRow) -> bool {
        self.by_parent.get(&parent).is_some_and(|rows| rows.contains(row))
    }

    /// The same entries, as rows of `to`; what is not in `to` is no longer
    /// selected, so that nothing is ever done to rows a filter hides
    /// (0003 D6.3). O(selected): workers only.
    pub(crate) fn projected(&self, from: &CollectionSnapshot, to: &CollectionSnapshot) -> Self {
        debug_assert_eq!(self.generation, from.generation(), "the selection is one of another snapshot");
        let mut by_parent: BTreeMap<Option<EntryId>, Vec<Range<SnapshotRow>>> = BTreeMap::new();
        for (parent, ranges) in self.by_parent.iter() {
            for row in ranges.iter().flat_map(|range| range.start.get()..range.end.get()) {
                if let Some((parent, row)) = to.locate(from.child_at(*parent, SnapshotRow::new(row))) {
                    by_parent.entry(parent).or_default().push(row..SnapshotRow::new(row.get() + 1));
                }
            }
        }
        let by_parent = by_parent.into_iter().map(|(parent, rows)| (parent, RowRanges::from_ranges(rows))).collect();
        Self { generation: to.generation(), summary: summary_of(&by_parent, to), by_parent: Arc::new(by_parent), revision: self.revision, made_by: self.made_by }
    }

    /// Applies what the toolkit reports, verbatim, and it is somebody's from then on. Costs what the edit's own
    /// ranges cost, never the rows in them.
    ///
    /// Refuses, changing nothing, rows that are not there.
    pub(crate) fn edit(&mut self, edit: SelectionEdit, snapshot: &CollectionSnapshot) -> Result<(), RowsNotThere> {
        let check = |parent: Option<EntryId>, end: SnapshotRow| {
            let rows = snapshot.child_count(parent);
            if end.get() <= rows { Ok(()) } else { Err(RowsNotThere { parent, asked: end.get(), rows }) }
        };

        match edit {
            SelectionEdit::ReplaceAll(by_parent) => {
                let by_parent = SelectedRows::from(by_parent);
                for (parent, rows) in by_parent.iter() {
                    check(*parent, rows.iter().next_back().map_or(SnapshotRow::new(0), |last| last.end))?;
                }
                self.summary = summary_of(&by_parent, snapshot);
                self.by_parent = Arc::new(by_parent);
            }
            SelectionEdit::Add { parent, rows } => {
                check(parent, rows.end)?;
                let by_parent = Arc::make_mut(&mut self.by_parent);
                self.summary = without(self.summary, by_parent.get(&parent), parent, &rows, snapshot);
                self.summary.add(snapshot.summarise(parent, rows.clone()));
                by_parent.edit(parent, |selected| selected.insert(rows));
            }
            SelectionEdit::Remove { parent, rows } => {
                check(parent, rows.end)?;
                let by_parent = Arc::make_mut(&mut self.by_parent);
                self.summary = without(self.summary, by_parent.get(&parent), parent, &rows, snapshot);
                by_parent.edit(parent, |selected| selected.remove(rows));
            }
        }
        // What made it unknown may have gone. It costs a look at every range, and only while an archive says such sizes.
        if self.summary.bytes.is_none() {
            self.summary = summary_of(&self.by_parent, snapshot);
        }
        self.revision = SelectionRevision(self.revision.0 + 1);
        self.made_by = SelectionMadeBy::Somebody;
        Ok(())
    }
}

/// `summary`, less whatever of `rows` is in `selected`.
fn without(
    mut summary: SelectionSummary,
    selected: Option<&RowRanges>,
    parent: Option<EntryId>,
    rows: &Range<SnapshotRow>,
    snapshot: &CollectionSnapshot,
) -> SelectionSummary {
    for range in selected.into_iter().flat_map(|selected| selected.within(rows.clone())) {
        let gone = snapshot.summarise(parent, range);
        summary.rows -= gone.rows;
        summary.directories -= gone.directories;
        summary.bytes = summary.bytes.zip(gone.bytes).map(|(bytes, gone)| bytes - gone);
    }
    summary
}

fn summary_of(by_parent: &SelectedRows, snapshot: &CollectionSnapshot) -> SelectionSummary {
    let mut summary = SelectionSummary::default();
    for (parent, rows) in by_parent.iter() {
        rows.iter().for_each(|range| summary.add(snapshot.summarise(*parent, range)));
    }
    summary
}

/// An edit spoke of rows its snapshot does not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RowsNotThere {
    pub parent: Option<EntryId>,
    pub asked: u32,
    pub rows: u32,
}

/// What the user did to the selection, by position (0003 D6). Select All is
/// one `Add` of one range for each parent shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionEdit {
    /// This, and nothing else, is selected now.
    ReplaceAll(BTreeMap<Option<EntryId>, RowRanges>),
    /// These rows too.
    Add {
        /// Under which parent.
        parent: Option<EntryId>,
        /// Which of its rows.
        rows: Range<SnapshotRow>,
    },
    /// These rows no longer.
    Remove {
        /// Under which parent.
        parent: Option<EntryId>,
        /// Which of its rows.
        rows: Range<SnapshotRow>,
    },
}

/// A selection as an action or a job is given it: O(1) to make and to clone,
/// and unaffected by anything the user does afterwards. A worker turns it into
/// entries (0003 D1.3, D6; roadmap M1.G has the code that does).
#[derive(Debug, Clone)]
pub struct SelectionRef {
    /// The snapshot the rows index.
    pub snapshot: Arc<CollectionSnapshot>,
    /// The selected rows under each parent.
    pub by_parent: Arc<SelectedRows>,
}

/// The same rows of the same snapshot. Compares ranges and never entries: two
/// snapshots are the same if their generation is (0013 C12.1 asks that this be
/// cheap).
impl PartialEq for SelectionRef {
    fn eq(&self, other: &Self) -> bool {
        self.snapshot.generation() == other.snapshot.generation() && self.by_parent == other.by_parent
    }
}

impl Eq for SelectionRef {}

impl SelectionRef {
    /// What it amounts to. Costs what its ranges cost: for the selection as it is
    /// now, `StoreView::selection_summary` has the answer ready.
    pub(crate) fn summary(&self) -> SelectionSummary {
        summary_of(&self.by_parent, &self.snapshot)
    }
}

#[cfg(test)]
mod tests {
    use diogenes_archive_model::ArchiveReported;

    use super::*;
    use crate::collection::{CollectionArrangement, EntryArrangement, EntryFact, EntryListing, EntryPresentation, FilterSpec, SortSpec};
    use diogenes_ui_model::SortDirection;
    use crate::job::JobId;
    use crate::testing::{COLUMN_NAME, COLUMN_SIZE, SYNTHETIC_APP, entry_record};

    /// An archive may say of two files that they have 8 EB each. What cannot be added up is not known, and what can be is right all the
    /// same once those two are out of it.
    #[test]
    fn a_sum_that_does_not_fit_is_none_and_not_the_largest_that_does() {
        const HALF: u64 = 1 << 63;
        let presentation = EntryPresentation { arrangement: EntryArrangement::SideBySide, ..EntryPresentation::new([(COLUMN_NAME, EntryFact::Name), (COLUMN_SIZE, EntryFact::Size)]) };
        let mut listing = EntryListing::new(&SYNTHETIC_APP.collections[0], presentation, Default::default());
        let batch = [5, HALF, HALF, 7].into_iter().zip(0..).map(|(size, ordinal)| {
            let mut record = entry_record(ordinal, &format!("{ordinal}"));
            record.check.size = ArchiveReported::Reported(size);
            record
        });
        listing.take(JobId(1), batch.collect()).unwrap();
        let table = listing.table();
        assert_eq!((table.totals().rows, table.totals().bytes), (4, None));

        let children = [(None, table.ids().collect())].into_iter().collect();
        let sort = SortSpec { column: COLUMN_NAME, direction: SortDirection::Ascending };
        let snapshot = CollectionSnapshot::build(SnapshotGeneration::next_derived(), Arc::new(table.clone()), sort, FilterSpec::default(), CollectionArrangement::default(), &children);
        let rows = |rows: Range<u32>| SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end);
        let sum = |of| snapshot.summarise(None, rows(of)).bytes;
        assert_eq!([sum(0..1), sum(0..2), sum(1..2)], [Some(5), Some(HALF + 5), Some(HALF)]);
        assert_eq!([sum(0..3), sum(2..4), sum(4..4)], [None, None, Some(0)]);

        let mut selection = CollectionSelection::none_of(&snapshot);
        let mut edit = |edit| {
            selection.edit(edit, &snapshot).unwrap();
            selection.summary
        };
        assert_eq!(edit(SelectionEdit::Add { parent: None, rows: rows(0..4) }), SelectionSummary { rows: 4, directories: 0, bytes: None });
        assert_eq!(edit(SelectionEdit::Remove { parent: None, rows: rows(1..4) }), SelectionSummary { rows: 1, directories: 0, bytes: Some(5) });
        assert_eq!(edit(SelectionEdit::Remove { parent: None, rows: rows(0..1) }), SelectionSummary::default());
    }
}
