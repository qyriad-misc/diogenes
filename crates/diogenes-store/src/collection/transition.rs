//! How one snapshot relates to the next.

use std::ops::Range;
use std::sync::Arc;

use diogenes_ui_model::{CollectionId, ColumnId};

use super::{CollectionSnapshot, EntryId, SnapshotGeneration, SnapshotRow};
use crate::DocumentId;

/// How the snapshot an adapter is showing relates to the next one. Exactly one
/// claim (0003 D5), and what an adapter may rely on is what is claimed here and
/// nothing more. How each toolkit replays it is that realiser's (0003 D9 and
/// its amendments).
///
/// Of the selection nothing is claimed: whatever the change, the store's is
/// already that of the new snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectionChange {
    /// Same structure; positions are valid in both snapshots; these cells differ. With no span at
    /// all, nothing that can be seen does: another filter that leaves the same rows.
    CellsChanged(Vec<CellSpan>),
    /// At most ONE splice per parent. Outside the splices, identity and order
    /// are unchanged. A folder that a splice takes away takes everything inside
    /// it along, and one that it brings has its contents in the new snapshot;
    /// neither has splices of its own.
    ///
    /// Nothing is claimed of how much is shown of a folder that stays
    /// ([`shown_part_of`](CollectionSnapshot::shown_part_of)): it may be another
    /// for each folder on the way to what came or went. Whoever shows that asks
    /// again for the rows in view.
    ///
    /// They are in no particular order, and any order will do. A control that is
    /// told of one parent at a time asks about all of them in between, so keep
    /// both snapshots until the last is told, and answer for each parent from
    /// the one it has been told of: before its splice the old, after it the new.
    /// (A folder only the new one has is answered from the new.) If a control is
    /// told of the removal and of the insertion apart, as Qt's is, the state
    /// between them is in neither snapshot: the old one's rows under that parent
    /// without the `removed`. `tests/toy_adapters.rs` in this crate does it.
    Spliced(Vec<Splice>),
    /// Under every parent: the same members in a new order.
    Permuted,
    /// None of the above is claimed. Positions carry nothing; identities carry
    /// everything (translate through [`CollectionSnapshot::locate`]).
    Rebuilt,
}

/// Cells whose values differ: `columns` of `rows` of `parent`. Positions are
/// the same in both snapshots.
///
/// The derivation workers make at most one for each parent, a *covering* one as a [`Splice`] is: from the
/// first row that differs to the last, and some between may be as they were. It names every column, since
/// what differs may be the mark of a row [in doubt](CollectionSnapshot::is_in_doubt), and in which column
/// that is shown is the platform's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellSpan {
    /// Under which parent.
    pub parent: Option<EntryId>,
    /// Which of its rows.
    pub rows: Range<SnapshotRow>,
    /// Which columns.
    pub columns: ColumnSet,
}

/// Some of a collection's columns. No ruling fixes this shape. In a `Vec`
/// because a collection has a handful.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColumnSet(Vec<ColumnId>);

impl ColumnSet {
    /// Is this column in the set?
    pub fn contains(&self, column: ColumnId) -> bool {
        self.0.contains(&column)
    }

    /// The columns, in no particular order of display.
    pub fn iter(&self) -> impl Iterator<Item = ColumnId> + '_ {
        self.0.iter().copied()
    }
}

impl FromIterator<ColumnId> for ColumnSet {
    fn from_iter<I: IntoIterator<Item = ColumnId>>(columns: I) -> Self {
        let mut columns: Vec<_> = columns.into_iter().collect();
        columns.sort_unstable();
        columns.dedup();
        Self(columns)
    }
}

/// Rows `at .. at+removed` of the old snapshot were replaced by rows
/// `at .. at+inserted` of the new one (0003 D5). An append is
/// `(old_len, 0, k)`. Scattered inserts under one parent are one *covering*
/// splice from the first changed row to the last, so an entry may be both in
/// what is removed and in what is inserted: carry focus by identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Splice {
    /// Under which parent.
    pub parent: Option<EntryId>,
    /// The first row, in both snapshots.
    pub at: SnapshotRow,
    /// How many rows of the old snapshot go.
    pub removed: u32,
    /// How many rows of the new one take their place.
    pub inserted: u32,
}

/// From the snapshot that is shown to the next (0003 D5). In a
/// [`StoreTurn`](crate::StoreTurn) there is at most one per collection of a
/// document, so an adapter goes from `from` to `to` in one step.
///
/// `document` and `collection` say which adapter is meant, and only then does
/// `from` say whether it is where the store thinks it is (0017 item 1).
#[derive(Debug, Clone)]
pub struct CollectionTransition {
    /// Of which document.
    pub document: DocumentId,
    /// The declared collection.
    pub collection: CollectionId,
    /// The generation it leads on from: `shown.generation()` of its adapter.
    pub from: SnapshotGeneration,
    /// What to show from now on.
    pub to: Arc<CollectionSnapshot>,
    /// How the two relate.
    pub change: CollectionChange,
}

impl CollectionTransition {
    /// This, and then a step on to `to`, as one step (0003 D5.3).
    pub(crate) fn then(self, to: Arc<CollectionSnapshot>, change: CollectionChange) -> Self {
        Self { to, change: self.change.then(change), ..self }
    }
}

impl CollectionChange {
    /// This, and then another, as one claim (0003 D5.3).
    pub(crate) fn then(self, next: Self) -> Self {
        match (self, next) {
            (Self::Permuted, Self::Permuted) => Self::Permuted,
            (Self::CellsChanged(spans), Self::CellsChanged(more)) => Self::CellsChanged(covering(spans, more)),
            _ => Self::Rebuilt,
        }
    }
}

/// Both, as one span for each parent and its columns. The interface waits for this, and an archive can have an entry in doubt
/// in each of its folders: so it goes once through what are two lists in order, and never through one for
/// each of the other.
fn covering(mut spans: Vec<CellSpan>, more: Vec<CellSpan>) -> Vec<CellSpan> {
    spans.extend(more);
    spans.sort_by_key(|span| span.parent);
    spans.dedup_by(|next, kept| {
        let is_one = next.parent == kept.parent && next.columns == kept.columns;
        if is_one {
            kept.rows = kept.rows.start.min(next.rows.start)..kept.rows.end.max(next.rows.end);
        }
        is_one
    });
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two steps that came in one turn, from an archive with a doubt in every folder.
    #[test]
    fn changed_cells_of_two_steps_are_one_span_for_each_folder() {
        const FOLDERS: u32 = 100_000;
        let span = |parent: u32, row: u32| CellSpan {
            parent: Some(EntryId::new(parent)),
            rows: SnapshotRow::new(row)..SnapshotRow::new(row + 1),
            columns: ColumnSet(vec![ColumnId("name")]),
        };
        let step = |row| CollectionChange::CellsChanged((0..FOLDERS).map(|folder| span(folder, row)).collect());
        let CollectionChange::CellsChanged(both) = step(7).then(step(2)) else { panic!("cells and cells are cells") };
        // Were each compared with each, this test would not end.
        assert_eq!(both.len(), FOLDERS as usize);
        assert!(both.iter().zip(0..).all(|(span, folder)| span.parent == Some(EntryId::new(folder)) && span.rows == (SnapshotRow::new(2)..SnapshotRow::new(8))));
    }
}
