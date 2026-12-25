//! Sets of rows, as ranges.

use std::ops::Range;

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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RowRanges {
    ranges: Vec<RowRange>,
}

/// A `Range` that is `Copy`, as `Range` is not: after a sort there can be hundreds
/// of thousands, and an edit copies them all (the publication has them too), which
/// one `memcpy` does in time and a million clones do not.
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
    pub const EMPTY: Self = Self { ranges: Vec::new() };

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
        Self { ranges: merged }
    }

    /// Is this row in the set? O(log ranges).
    pub fn contains(&self, row: SnapshotRow) -> bool {
        self.ranges.get(self.first_ending_after(row)).is_some_and(|range| range.start <= row)
    }

    /// The set's ranges that overlap `rows`, cut to it, in order: what a
    /// control that asks about the visible rows needs. O(log ranges) to begin.
    pub fn within(&self, rows: Range<SnapshotRow>) -> impl Iterator<Item = Range<SnapshotRow>> + '_ {
        self.ranges[self.first_ending_after(rows.start)..]
            .iter()
            .take_while(move |range| range.start < rows.end)
            .map(move |range| range.start.max(rows.start)..range.end.min(rows.end))
            .filter(|range| range.start < range.end)
    }

    /// Every range, in order. Bounded by the ranges, not the rows.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = Range<SnapshotRow>> + ExactSizeIterator + '_ {
        self.ranges.iter().copied().map(Range::from)
    }

    /// How many rows. Adds up the ranges.
    pub fn row_count(&self) -> u64 {
        self.ranges.iter().map(|range| u64::from(range.end.get() - range.start.get())).sum()
    }

    /// Are there no rows?
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Adds these rows.
    pub fn insert(&mut self, rows: Range<SnapshotRow>) {
        if rows.start >= rows.end {
            return;
        }
        // Every range that overlaps `rows` or touches it becomes one with it.
        let first = self.ranges.partition_point(|range| range.end < rows.start);
        let after = self.ranges.partition_point(|range| range.start <= rows.end);
        let merged = match self.ranges.get(first..after) {
            Some([only]) => only.start.min(rows.start)..only.end.max(rows.end),
            Some([low, .., high]) => low.start.min(rows.start)..high.end.max(rows.end),
            _ => rows,
        };
        self.ranges.splice(first..after, [merged.into()]);
    }

    /// Takes these rows away.
    pub fn remove(&mut self, rows: Range<SnapshotRow>) {
        if rows.start >= rows.end {
            return;
        }
        let first = self.first_ending_after(rows.start);
        let after = self.ranges.partition_point(|range| range.start < rows.end);
        if first >= after {
            return;
        }
        let before_it = self.ranges[first].start..rows.start;
        let behind_it = rows.end..self.ranges[after - 1].end;
        let kept = [before_it, behind_it].into_iter().filter(|range| range.start < range.end).map(RowRange::from);
        self.ranges.splice(first..after, kept);
    }

    fn first_ending_after(&self, row: SnapshotRow) -> usize {
        self.ranges.partition_point(|range| range.end <= row)
    }
}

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
            assert!(ranges.ranges.windows(2).all(|pair| pair[0].end < pair[1].start), "not coalesced: {ranges:?}");
            assert_eq!(RowRanges::from_ranges(ranges.iter()), ranges);

            let within: RowRanges = ranges.within(rows(10..20)).collect();
            let expected = (10..20).filter(|row| flags[*row as usize]).map(|row| rows(row..row + 1)).collect();
            assert_eq!(within, expected);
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
