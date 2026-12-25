//! Sets of rows, as ranges.

use std::ops::Range;
use std::sync::Arc;

use super::SnapshotRow;

/// A set of rows under one parent: sorted, disjoint, coalesced half-open ranges
/// (0003 D6). "Select all" is one range, however many rows there are.
///
/// Membership is O(log ranges). It stays correct and quick at a million ranges,
/// which a sort can make of a selection that was one: a gesture's ranges are
/// few, a projection's need not be.
///
/// Rows mean something in one snapshot only; whoever holds one of these holds
/// that snapshot's generation too.
///
/// After a sort there can be hundreds of thousands of ranges, and the publication has them
/// too, so an edit cannot change them in place. They are kept in blocks, which a clone
/// shares, and an edit copies the one or two it changes. Copying them all took a third of
/// a millisecond, and asked the system for megabytes, for which `update` could be made to
/// wait (`docs/research/store-collections-at-scale.md`).
#[derive(Debug, Clone, Default)]
pub struct RowRanges {
    /// None is empty. How the ranges are divided means nothing.
    blocks: Vec<Arc<[RowRange]>>,
}

/// Of ranges in a block, at most: 16 KiB, which an allocator has at hand. In this crate's own
/// tests so few that a handful of ranges are in several.
const BLOCK: usize = if cfg!(test) { 4 } else { 2048 };

impl PartialEq for RowRanges {
    fn eq(&self, other: &Self) -> bool {
        self.blocks.iter().flat_map(|block| block.iter()).eq(other.blocks.iter().flat_map(|block| block.iter()))
    }
}

impl Eq for RowRanges {}

/// A `Range` that is `Copy`, as `Range` is not, so that a block is copied at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RowRange {
    start: SnapshotRow,
    end: SnapshotRow,
}

impl From<Range<SnapshotRow>> for RowRange {
    fn from(Range { start, end }: Range<SnapshotRow>) -> Self {
        Self { start, end }
    }
}

impl From<RowRange> for Range<SnapshotRow> {
    fn from(RowRange { start, end }: RowRange) -> Self {
        start..end
    }
}

impl RowRanges {
    /// No rows.
    pub const EMPTY: Self = Self { blocks: Vec::new() };

    /// These rows, whatever order they come in and however they overlap. Empty
    /// and reversed ranges count for nothing.
    pub fn from_ranges(ranges: impl IntoIterator<Item = Range<SnapshotRow>>) -> Self {
        let mut ranges: Vec<_> = ranges.into_iter().filter(|range| range.start < range.end).map(RowRange::from).collect();
        ranges.sort_by_key(|range| range.start);

        let mut merged: Vec<RowRange> = Vec::with_capacity(ranges.len());
        for range in ranges {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }
        Self { blocks: merged.chunks(BLOCK).map(Arc::from).collect() }
    }

    /// Is this row in the set? O(log ranges).
    pub fn contains(&self, row: SnapshotRow) -> bool {
        let (block, at) = self.first_ending_after(row);
        self.blocks.get(block).is_some_and(|block| block[at].start <= row)
    }

    /// The set's ranges that overlap `rows`, cut to it, in order: what a
    /// control that asks about the visible rows needs. O(log ranges) to begin.
    pub fn within(&self, rows: Range<SnapshotRow>) -> impl Iterator<Item = Range<SnapshotRow>> + '_ {
        let (block, at) = self.first_ending_after(rows.start);
        self.blocks[block..]
            .iter()
            .flat_map(|block| block.iter())
            .skip(at)
            .take_while(move |range| range.start < rows.end)
            .map(move |range| range.start.max(rows.start)..range.end.min(rows.end))
            .filter(|range| range.start < range.end)
    }

    /// Every range, in order. Bounded by the ranges, not the rows.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = Range<SnapshotRow>> + ExactSizeIterator + '_ {
        let left = self.blocks.iter().map(|block| block.len()).sum();
        Counted { ranges: self.blocks.iter().flat_map(|block| block.iter().copied().map(Range::from)), left }
    }

    /// How many rows. Adds up the ranges.
    pub fn row_count(&self) -> u64 {
        self.iter().map(|range| u64::from(range.end.get() - range.start.get())).sum()
    }

    /// Are there no rows?
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Adds these rows.
    pub fn insert(&mut self, rows: Range<SnapshotRow>) {
        if rows.start >= rows.end {
            return;
        }
        // Every range that overlaps `rows` or touches it becomes one with it.
        let first = self.first_where_not(|range| range.end < rows.start);
        let after = self.first_where_not(|range| range.start <= rows.end);
        let merged = if first < after {
            self.at(first).start.min(rows.start)..self.at(self.before(after)).end.max(rows.end)
        } else {
            rows
        };
        self.replace(first, after, [merged.into()]);
    }

    /// Takes these rows away.
    pub fn remove(&mut self, rows: Range<SnapshotRow>) {
        if rows.start >= rows.end {
            return;
        }
        let first = self.first_ending_after(rows.start);
        let after = self.first_where_not(|range| range.start < rows.end);
        if first >= after {
            return;
        }
        let before_it = self.at(first).start..rows.start;
        let behind_it = rows.end..self.at(self.before(after)).end;
        let kept = [before_it, behind_it].into_iter().filter(|range| range.start < range.end).map(RowRange::from);
        self.replace(first, after, kept);
    }

    fn first_ending_after(&self, row: SnapshotRow) -> RangePlace {
        self.first_where_not(|range| range.end <= row)
    }

    /// The place of the first range of which this is not so, given that it is so of all
    /// before that one. `(blocks.len(), 0)` if there is none.
    fn first_where_not(&self, so: impl Fn(&RowRange) -> bool) -> RangePlace {
        let block = self.blocks.partition_point(|block| block.last().is_some_and(&so));
        (block, self.blocks.get(block).map_or(0, |block| block.partition_point(so)))
    }

    fn at(&self, (block, at): RangePlace) -> RowRange {
        self.blocks[block][at]
    }

    /// There must be one.
    fn before(&self, (block, at): RangePlace) -> RangePlace {
        if at > 0 { (block, at - 1) } else { (block - 1, self.blocks[block - 1].len() - 1) }
    }

    /// Puts `new` where the ranges from `first` up to `after` were, and copies only the
    /// blocks those two are in.
    fn replace(&mut self, first: RangePlace, after: RangePlace, new: impl IntoIterator<Item = RowRange>) {
        // Behind the last range is the end of the last block, which then has room or is split.
        let (first, after) = (self.inside(first), self.inside(after));
        let head = self.blocks.get(first.0).map_or(&[][..], |block| &block[..first.1]);
        let tail = self.blocks.get(after.0).map_or(&[][..], |block| &block[after.1..]);
        let changed: Vec<_> = head.iter().copied().chain(new).chain(tail.iter().copied()).collect();
        // In halves, or the next edit in the same place would split it again.
        let into = if changed.len() > BLOCK { changed.len().div_ceil(changed.len().div_ceil(BLOCK)) } else { BLOCK };
        let end = (after.0 + 1).min(self.blocks.len());
        self.blocks.splice(first.0..end, changed.chunks(into).map(Arc::from));
    }

    fn inside(&self, place: RangePlace) -> RangePlace {
        match self.blocks.last() {
            Some(last) if place.0 == self.blocks.len() => (place.0 - 1, last.len()),
            _ => place,
        }
    }
}

/// Which block, and where in it.
type RangePlace = (usize, usize);

/// An iterator that knows how many are left, which one through blocks does not.
#[derive(Debug)]
struct Counted<I> {
    ranges: I,
    left: usize,
}

impl<I: Iterator> Iterator for Counted<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let next = self.ranges.next();
        self.left -= usize::from(next.is_some());
        next
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

impl<I: DoubleEndedIterator> DoubleEndedIterator for Counted<I> {
    fn next_back(&mut self) -> Option<I::Item> {
        let next = self.ranges.next_back();
        self.left -= usize::from(next.is_some());
        next
    }
}

impl<I: Iterator> ExactSizeIterator for Counted<I> {}

impl FromIterator<Range<SnapshotRow>> for RowRanges {
    fn from_iter<I: IntoIterator<Item = Range<SnapshotRow>>>(ranges: I) -> Self {
        Self::from_ranges(ranges)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(range: Range<u32>) -> Range<SnapshotRow> {
        SnapshotRow::new(range.start)..SnapshotRow::new(range.end)
    }

    /// Against the obvious implementation: a flag for each row.
    #[test]
    fn edits_agree_with_a_set_of_flags_and_stay_canonical() {
        const ROWS: u32 = 48;
        let mut ranges = RowRanges::EMPTY;
        let mut flags = [false; ROWS as usize];
        let mut random: u32 = 0x2545_F491;

        for _ in 0..20_000 {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            let (a, b, adds) = (random % ROWS, (random >> 8) % (ROWS + 1), random & (1 << 20) != 0);
            if adds { ranges.insert(rows(a..b)) } else { ranges.remove(rows(a..b)) }
            (a..b).for_each(|row| flags[row as usize] = adds);

            for row in 0..ROWS {
                assert_eq!(ranges.contains(SnapshotRow::new(row)), flags[row as usize], "row {row} of {ranges:?}");
            }
            assert_eq!(ranges.row_count(), flags.iter().filter(|flag| **flag).count() as u64);
            let all: Vec<_> = ranges.iter().collect();
            assert!(all.windows(2).all(|pair| pair[0].end < pair[1].start), "not coalesced: {ranges:?}");
            assert_eq!(ranges.iter().len(), all.len());
            assert!(ranges.iter().rev().eq(all.into_iter().rev()));
            assert!(ranges.blocks.iter().all(|block| (1..=BLOCK).contains(&block.len())), "{ranges:?}");
            assert_eq!(RowRanges::from_ranges(ranges.iter()), ranges);

            let within: RowRanges = ranges.within(rows(10..20)).collect();
            let expected = (10..20).filter(|row| flags[*row as usize]).map(|row| rows(row..row + 1)).collect();
            assert_eq!(within, expected);
        }
    }

    /// What an edit costs: not the ranges there are, but the blocks it is in.
    #[test]
    fn an_edit_copies_no_block_it_does_not_change() {
        let before: RowRanges = (0..1000).map(|n| rows(2 * n..2 * n + 1)).collect();
        for edit in [|ranges: &mut RowRanges| ranges.remove(rows(1000..1001)), |ranges: &mut RowRanges| ranges.insert(rows(1001..1002))] {
            let mut after = before.clone();
            edit(&mut after);
            let kept = after.blocks.iter().filter(|block| before.blocks.iter().any(|old| Arc::ptr_eq(old, block))).count();
            assert!(kept >= before.blocks.len() - 2, "{kept} of {}", before.blocks.len());
        }
    }

    #[test]
    fn select_all_is_one_range_and_a_million_ranges_are_searchable() {
        assert_eq!(RowRanges::from_ranges([rows(0..1_000_000)]).iter().len(), 1);

        let every_other: RowRanges = (0..1_000_000).map(|n| rows(2 * n..2 * n + 1)).collect();
        assert_eq!(every_other.iter().len(), 1_000_000);
        assert!(every_other.contains(SnapshotRow::new(1_000_000)));
        assert!(!every_other.contains(SnapshotRow::new(1_000_001)));
    }
}
