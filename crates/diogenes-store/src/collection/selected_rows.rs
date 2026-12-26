//! The selected rows under every folder.

use std::collections::BTreeMap;
use std::ops::Index;
use std::sync::Arc;

use super::free::free_elsewhere;
use super::{EntryId, RowRanges, SnapshotRow};

/// The selected rows under each parent, in the order of the parents. One without any is not in it.
///
/// It is read as a `BTreeMap` is. It is none because an outline can have something selected in a
/// hundred thousand folders, and the publication has the same rows, so that an edit has to leave them as
/// they are there: a map was copied whole for each, 10 ms of the interface's time
/// (`docs/research/store-collections-at-scale.md`, "A selection under many folders"). They are in blocks, which
/// a clone shares, as the ranges under one folder are, and an edit copies the one that it changes.
#[derive(Debug, Clone, Default)]
pub struct SelectedRows {
    /// None is empty. How the parents are divided means nothing.
    blocks: Vec<Arc<[UnderParent]>>,
}

type UnderParent = (Option<EntryId>, RowRanges);

/// Of parents in a block, at most. In this crate's own tests so few that a handful are in several.
const BLOCK: usize = if cfg!(test) { 4 } else { 256 };
/// What letting go of a parent's rows costs, in rows of a snapshot's columns.
const COLUMN_ROWS_A_PARENT_IS_WORTH: usize = 10;

impl SelectedRows {
    /// The rows under this parent. `None`: none is selected there.
    pub fn get(&self, parent: &Option<EntryId>) -> Option<&RowRanges> {
        let block = self.blocks.get(self.block_of(parent))?;
        let at = block.binary_search_by_key(parent, |(parent, _)| *parent).ok()?;
        Some(&block[at].1)
    }

    /// Every parent under which something is selected, in order, and what.
    pub fn iter(&self) -> impl Iterator<Item = (&Option<EntryId>, &RowRanges)> + '_ {
        self.blocks.iter().flat_map(|block| block.iter()).map(|(parent, rows)| (parent, rows))
    }

    /// What is selected under each.
    pub fn values(&self) -> impl Iterator<Item = &RowRanges> + '_ {
        self.iter().map(|(_, rows)| rows)
    }

    /// Is nothing selected?
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// One row.
    pub(crate) fn one(parent: Option<EntryId>, row: SnapshotRow) -> Self {
        [(parent, RowRanges::from_ranges([row..SnapshotRow::new(row.get() + 1)]))].into_iter().collect()
    }

    /// Changes the rows under one parent.
    pub(crate) fn edit(&mut self, parent: Option<EntryId>, change: impl FnOnce(&mut RowRanges)) {
        // Behind the last parent is the end of the last block, which then has room or is split.
        let block = self.block_of(&parent).min(self.blocks.len().saturating_sub(1));
        let mut parents = self.blocks.get(block).map_or_else(Vec::new, |block| block.to_vec());
        match parents.binary_search_by_key(&parent, |(parent, _)| *parent) {
            Ok(at) => {
                change(&mut parents[at].1);
                if parents[at].1.is_empty() {
                    parents.remove(at);
                }
            }
            Err(at) => {
                let mut rows = RowRanges::EMPTY;
                change(&mut rows);
                if rows.is_empty() {
                    return;
                }
                parents.insert(at, (parent, rows));
            }
        }
        let size = if parents.len() > BLOCK { parents.len().div_ceil(2) } else { BLOCK };
        let instead = parents.chunks(size).map(Arc::from).collect::<Vec<_>>();
        self.blocks.splice(block..(block + 1).min(self.blocks.len()), instead);
    }

    /// The first block that ends at this parent or behind it.
    fn block_of(&self, parent: &Option<EntryId>) -> usize {
        self.blocks.partition_point(|block| block.last().is_some_and(|(last, _)| last < parent))
    }
}

impl FromIterator<UnderParent> for SelectedRows {
    /// From parents in any order, each once. One without rows is left out.
    fn from_iter<I: IntoIterator<Item = UnderParent>>(parents: I) -> Self {
        let mut parents: Vec<_> = parents.into_iter().filter(|(_, rows)| !rows.is_empty()).collect();
        parents.sort_by_key(|(parent, _)| *parent);
        debug_assert!(parents.windows(2).all(|pair| pair[0].0 < pair[1].0), "a parent comes twice");
        let mut blocks = Vec::with_capacity(parents.len().div_ceil(BLOCK));
        let mut parents = parents.into_iter().peekable();
        while parents.peek().is_some() {
            blocks.push(parents.by_ref().take(BLOCK).collect());
        }
        Self { blocks }
    }
}

impl From<BTreeMap<Option<EntryId>, RowRanges>> for SelectedRows {
    fn from(parents: BTreeMap<Option<EntryId>, RowRanges>) -> Self {
        parents.into_iter().collect()
    }
}

impl PartialEq for SelectedRows {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Eq for SelectedRows {}

/// With what an adapter has read out of its toolkit.
impl PartialEq<SelectedRows> for BTreeMap<Option<EntryId>, RowRanges> {
    fn eq(&self, other: &SelectedRows) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Index<&Option<EntryId>> for SelectedRows {
    type Output = RowRanges;

    /// # Panics
    ///
    /// If nothing is selected under it.
    fn index(&self, parent: &Option<EntryId>) -> &RowRanges {
        self.get(parent).unwrap_or_else(|| panic!("nothing is selected under {parent:?}"))
    }
}

/// As a snapshot's: a selection in every folder of a large archive goes on another thread.
impl Drop for SelectedRows {
    fn drop(&mut self) {
        let ours_alone = self.blocks.iter().filter(|block| Arc::strong_count(block) == 1).count() * BLOCK;
        free_elsewhere(ours_alone * COLUMN_ROWS_A_PARENT_IS_WORTH, std::mem::take(&mut self.blocks));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SnapshotRow;

    /// Against a map, whatever is done to it.
    #[test]
    fn it_is_read_and_edited_as_a_map_is() {
        let rows = |from: u32, len: u32| SnapshotRow::new(from)..SnapshotRow::new(from + len);
        let mut chance = 3_u32;
        let mut one_of = |many: u32| {
            chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (chance >> 16) % many
        };
        let (mut map, mut selected) = (BTreeMap::<Option<EntryId>, RowRanges>::new(), SelectedRows::default());
        let mut most = 0;
        for step in 0..5_000 {
            let parent = one_of(40).checked_sub(1).map(EntryId::new);
            let (from, len, adds) = (one_of(5), one_of(4), one_of(20) < if step % 1_000 < 500 { 15 } else { 3 });
            let change = |ranges: &mut RowRanges| if adds { ranges.insert(rows(from, len)) } else { ranges.remove(rows(from, len)) };
            let before = selected.clone();
            let was = map.clone();
            selected.edit(parent, change);
            change(map.entry(parent).or_default());
            map.retain(|_, rows| !rows.is_empty());

            assert!(map == selected && was == before, "step {step}");
            assert!(selected.blocks.iter().all(|block| !block.is_empty() && block.len() <= BLOCK));
            assert_eq!(selected.get(&parent), map.get(&parent));
            assert_eq!(selected.is_empty(), map.is_empty());
            let made_at_once = SelectedRows::from(map.clone());
            assert!(selected == made_at_once);
            most = most.max(map.len());
        }
        assert!(most > 20, "{most}");
    }

    #[test]
    fn an_edit_shares_every_block_but_the_one_it_changes() {
        let one = || RowRanges::from_ranges([SnapshotRow::new(0)..SnapshotRow::new(1)]);
        let before: SelectedRows = (0..100).map(|parent| (Some(EntryId::new(parent)), one())).collect();
        let mut after = before.clone();
        after.edit(Some(EntryId::new(50)), |rows| rows.remove(SnapshotRow::new(0)..SnapshotRow::new(1)));
        let shared = after.blocks.iter().filter(|block| before.blocks.iter().any(|old| Arc::ptr_eq(old, block))).count();
        assert_eq!((shared, after.blocks.len()), (24, 25));
    }
}
