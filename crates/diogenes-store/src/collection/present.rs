//! From a table to a snapshot of it: the order of the rows, how that relates to
//! what is shown, and the selection carried over (0003 D5, D6.3, D7). No thread
//! and no clock; a derivation worker drives it.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

use diogenes_ui_model::SortDirection;

use super::filter::FilterMatches;
use super::{
    CellSpan, ChildOrder, CollectionArrangement, CollectionChange, CollectionSnapshot, ColumnSet, DerivationBasis, DerivationEpoch, DerivedSnapshot, EntryId, EntryRowKind, EntryTable, FilterSpec, FoundRowsLayout,
    NameCollations, NameOrder, NearestRows, SnapshotGeneration, SnapshotRow, SortSpec, Splice, TextCollation,
};
use crate::CellValue;

/// A derivation was given up, because something newer is wanted (0003 D7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Overtaken;

/// Asked now and then in the middle of a derivation: is something newer wanted?
pub(crate) type IsOvertaken<'a> = &'a dyn Fn() -> bool;

/// Makes the snapshots of one collection, each from the one before.
#[derive(Debug)]
pub(crate) struct CollectionPresenter {
    collations: NameCollations,
    names: ChildrenByName,
    /// What `names` are in.
    names_are: NameOrder,
    /// What the last filter leaves, if there is one.
    matches: Option<(FilterSpec, FilterMatches)>,
    /// The last one made, and what it was an answer to. The store may not have it
    /// yet.
    last: Option<(DerivationEpoch, Arc<CollectionSnapshot>)>,
}

/// What came of one derivation.
#[derive(Debug)]
pub(crate) struct Presented {
    pub derived: DerivedSnapshot,
    /// It does not have everything that is in the table yet: a new order is shown
    /// for the rows there are before more arrive, so that a sort is `Permuted`
    /// and nothing else (0003 D7.2).
    pub is_behind: bool,
}

impl CollectionPresenter {
    pub fn new(collations: NameCollations) -> Self {
        let names_are = NameOrder::default();
        Self { names: ChildrenByName::new(Arc::clone(collations.of(names_are))), collations, names_are, matches: None, last: None }
    }

    /// The table as `basis` wants it. O(n), on a worker.
    ///
    /// What it claims is the least that is true: that some cells differ, that rows came and went, that
    /// they are in another order, or, if both the order and the filter are new, nothing. Nothing either from folders to one list of
    /// finds or back: a row of the one is under another parent in the other.
    pub fn present(&mut self, table: &EntryTable, basis: &DerivationBasis, is_overtaken: IsOvertaken<'_>) -> Result<Presented, Overtaken> {
        // The store installs an epoch's snapshots in the order they are made. Of
        // an older epoch it installs none that it had not when it made this
        // request, so what the new epoch begins from is what the request says.
        let from = match &self.last {
            Some((epoch, last)) if *epoch == basis.epoch => Arc::clone(last),
            _ => Arc::clone(&basis.from),
        };
        let continues = table.continues(from.table());
        let has_rows = !from.order().is_empty();
        let is_one_list = basis.filter.is_one_list();
        // Side by side no folder comes first, whoever asks for it, and to ask moves nothing.
        let moves_folders = table.folders_contain() && !is_one_list && basis.arrangement.folders_first != from.arrangement().folders_first;
        let is_another_order = basis.sort != *from.sort() || basis.arrangement.names != from.arrangement().names || moves_folders;
        let is_new_order = has_rows && is_another_order;
        let is_new_filter = basis.filter != *from.filter();
        // A listing begun anew has none of the folders of the last.
        let near = basis.folder.filter(|folder| {
            matches!(basis.filter.found_rows, FoundRowsLayout::InOneList { nearest_first: true, .. }) && is_one_list && table.index_of(*folder).is_some()
        });
        let is_same_presentation = !is_another_order && !is_new_filter && from.nearest().map(|nearest| nearest.folder) == near;

        // More is known of the entries, and there are no others: a comparison of a million headers
        // says so four times in a second, and nothing need be sorted for it.
        if continues && is_same_presentation && table.entry_count() == from.table().entry_count() && table.revised_since(from.table()).is_empty() {
            let to = from.of_the_same_rows(SnapshotGeneration::next_derived(), Arc::new(table.clone()), basis.arrangement);
            return Ok(self.made(basis, Arc::new(to), &from, continues, false));
        }

        if self.names_are != basis.arrangement.names {
            self.names_are = basis.arrangement.names;
            self.names = ChildrenByName::new(Arc::clone(self.collations.of(self.names_are)));
        }
        self.names.extend(table, is_overtaken)?;
        let shown_first = is_new_order && !is_new_filter && continues;
        let table = if shown_first { Arc::clone(from.table()) } else { Arc::new(table.clone()) };
        let is_shown: &dyn Fn(EntryId) -> bool = if shown_first {
            // The same members, whatever has been listed since.
            &|entry| from.locate(entry).is_some()
        } else {
            self.narrow(&table, &basis.filter, is_overtaken)?;
            match &self.matches {
                Some((_, matches)) => &|entry| matches.is_shown(entry),
                None => &|entry| table.index_of(entry).is_some(),
            }
        };

        let (children, nearest) = if is_one_list {
            let (finds, nearest) = self.names.found(&table, basis.sort, near, is_shown, is_overtaken)?;
            (ChildOrder::from([(None, finds)]), nearest)
        } else {
            (self.names.sorted(&table, basis.sort, basis.arrangement, is_shown, is_overtaken)?, None)
        };
        let to = CollectionSnapshot::build(SnapshotGeneration::next_derived(), Arc::clone(&table), basis.sort, basis.filter.clone(), basis.arrangement, &children);
        let to = to.divided(nearest);
        drop(children);
        if is_overtaken() {
            return Err(Overtaken);
        }
        Ok(self.made(basis, Arc::new(to), &from, continues, is_new_order))
    }

    fn made(&mut self, basis: &DerivationBasis, to: Arc<CollectionSnapshot>, from: &CollectionSnapshot, continues: bool, is_new_order: bool) -> Presented {
        let is_new_filter = to.filter() != from.filter();
        let has_same_layout = to.filter().is_one_list() == from.filter().is_one_list();
        let change = match (continues && has_same_layout, is_new_order, is_new_filter) {
            (true, false, _) => difference(from, &to),
            (true, true, false) => CollectionChange::Permuted,
            (true, true, true) | (false, _, _) => CollectionChange::Rebuilt,
        };
        self.last = Some((basis.epoch, Arc::clone(&to)));
        let is_behind = change == CollectionChange::Permuted && self.names.has_more_than(to.table());
        Presented { is_behind, derived: carried_over(basis, to, change) }
    }

    /// Finds what `filter` leaves of `table`. Of a filter that is there already, of what is new.
    fn narrow(&mut self, table: &EntryTable, filter: &FilterSpec, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
        if self.matches.as_ref().is_none_or(|(of, _)| of != filter) {
            self.matches = FilterMatches::new(filter, table).map(|matches| (filter.clone(), matches));
        }
        match &mut self.matches {
            Some((_, matches)) => matches.extend(table, is_overtaken),
            None => Ok(()),
        }
    }
}

/// A snapshot, with the selection of `basis` as rows of it (0003 D6.3).
/// O(selected).
pub(crate) fn carried_over(basis: &DerivationBasis, snapshot: Arc<CollectionSnapshot>, change: CollectionChange) -> DerivedSnapshot {
    let selection = basis.selection.projected(&basis.from, &snapshot);
    DerivedSnapshot { snapshot, change, selection, from_revision: basis.selection.revision }
}

/// Between two snapshots in one order: the same rows, of which more is known, or others.
fn difference(from: &CollectionSnapshot, to: &CollectionSnapshot) -> CollectionChange {
    let mut differ = to.table().in_doubt_since(from.table());
    differ.extend(to.table().revised_since(from.table()));
    if from.order() == to.order() {
        // Only here. In a splice such a folder would be taken out with all that is in it, and it is a folder that stays.
        differ.extend(to.shown_in_part_otherwise_than(from));
        CollectionChange::CellsChanged(spans(to, &differ))
    } else {
        differ.sort_unstable();
        CollectionChange::Spliced(splices(from, to, &differ))
    }
}

/// One covering span for each parent under which one of these is.
fn spans(to: &CollectionSnapshot, differ: &[EntryId]) -> Vec<CellSpan> {
    let mut rows: BTreeMap<Option<EntryId>, Range<u32>> = BTreeMap::new();
    for (parent, row) in differ.iter().filter_map(|entry| to.locate(*entry)) {
        let row = row.get();
        rows.entry(parent).and_modify(|rows| *rows = rows.start.min(row)..rows.end.max(row + 1)).or_insert(row..row + 1);
    }
    let columns: ColumnSet = to.table().column_ids().collect();
    let span = |(parent, rows): (_, Range<u32>)| CellSpan { parent, rows: SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end), columns: columns.clone() };
    rows.into_iter().map(span).collect()
}

/// One covering splice for each parent whose rows differ, but for what is inside a
/// folder that such a splice takes away and brings back (0003 D5). `differ` are, in order, the
/// entries that are not what they were, though they are in both.
fn splices(from: &CollectionSnapshot, to: &CollectionSnapshot, differ: &[EntryId]) -> Vec<Splice> {
    let is_kept = |old: &EntryId, new: &EntryId| old == new && differ.binary_search(old).is_err();

    let mut splices = Vec::new();
    let mut parents = vec![None];
    while let Some(parent) = parents.pop() {
        let (old, new) = (from.children_of(parent), to.children_of(parent));
        let before = old.iter().zip(new).take_while(|(old, new)| is_kept(old, new)).count();
        let (old_rest, new_rest) = (&old[before..], &new[before..]);
        let after = old_rest.iter().rev().zip(new_rest.iter().rev()).take_while(|(old, new)| is_kept(old, new)).count();
        let (removed, inserted) = (old_rest.len() - after, new_rest.len() - after);
        if removed + inserted > 0 {
            splices.push(Splice { parent, at: SnapshotRow::new(before as u32), removed: removed as u32, inserted: inserted as u32 });
        }
        let kept = old[..before].iter().chain(&old_rest[removed..]);
        parents.extend(kept.copied().filter(|entry| to.table().can_contain(*entry)).map(Some));
    }
    splices
}

/// Every parent's children by name, ascending, kept from one snapshot to the next:
/// what is there already need not be sorted again, and every other order is this
/// one, sorted again by something else.
#[derive(Debug)]
struct ChildrenByName {
    collation: Arc<dyn TextCollation>,
    /// How far it has got, as a table of no more than it covers.
    covers: Option<EntryTable>,
    children: ChildOrder,
    /// Parents that have gained children and are not in order yet.
    unsorted: BTreeSet<Option<EntryId>>,
    /// All of them together, whichever parent they have, and how many of the first entries that is. Only since a search in one list
    /// found many.
    together: Vec<EntryId>,
}

/// How many steps go by between two looks at whether it is still wanted.
pub(super) const STEPS_BETWEEN_LOOKS: usize = 8192;

impl ChildrenByName {
    fn new(collation: Arc<dyn TextCollation>) -> Self {
        Self { collation, covers: None, children: ChildOrder::new(), unsorted: BTreeSet::new(), together: Vec::new() }
    }

    fn has_more_than(&self, table: &EntryTable) -> bool {
        self.covers.as_ref().is_some_and(|covers| {
            covers.entry_count() > table.entry_count() || !covers.revised_since(table).is_empty()
        })
    }

    fn extend(&mut self, table: &EntryTable, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
        let known = match &self.covers {
            Some(covers) if table.continues(covers) => covers.entry_count(),
            _ => {
                self.children.clear();
                self.unsorted.clear();
                self.together.clear();
                0
            }
        };
        for entry in table.ids().skip(known as usize) {
            let parent = table.parent(entry);
            self.children.entry(parent).or_default().push(entry);
            self.unsorted.insert(parent);
        }
        self.covers = Some(table.clone());

        while let Some(parent) = self.unsorted.first().copied() {
            if let Some(children) = self.children.get_mut(&parent) {
                sort_by_text(children, |entry| table.name(entry), &*self.collation, is_overtaken)?;
            }
            self.unsorted.remove(&parent);
        }
        Ok(())
    }

    /// Of every parent of `table`, which this covers, the children that are to be shown, in this order.
    fn sorted(
        &self,
        table: &EntryTable,
        sort: SortSpec,
        arrangement: CollectionArrangement,
        is_shown: &dyn Fn(EntryId) -> bool,
        is_overtaken: IsOvertaken<'_>,
    ) -> Result<ChildOrder, Overtaken> {
        let CollectionArrangement { folders_first, names: _ } = arrangement;
        let mut sorted = ChildOrder::new();
        for (parent, by_name) in &self.children {
            if is_overtaken() {
                return Err(Overtaken);
            }
            let mut children: Vec<_> = by_name.iter().copied().filter(|entry| is_shown(*entry)).collect();
            if children.is_empty() {
                continue;
            }
            self.put_in_order(&mut children, table, sort, is_overtaken)?;
            // Where every row has its whole path, that would tear each folder from what is in it (0048 section 7).
            if folders_first && table.folders_contain() {
                let (mut folders, others): (Vec<_>, Vec<_>) = children.into_iter().partition(|entry| table.kind(*entry) == EntryRowKind::Directory);
                folders.extend(others);
                children = folders;
            }
            sorted.insert(*parent, children);
        }
        Ok(sorted)
    }

    /// Of all of `table`, which this covers, what is to be shown, in this order and in one list; what is in `near` first.
    /// Folders do not come first: they stand among what is found elsewhere too (0061 section 3).
    fn found(
        &mut self,
        table: &EntryTable,
        sort: SortSpec,
        near: Option<EntryId>,
        is_shown: &dyn Fn(EntryId) -> bool,
        is_overtaken: IsOvertaken<'_>,
    ) -> Result<(Vec<EntryId>, Option<NearestRows>), Overtaken> {
        let mut finds: Vec<_> = table.ids().filter(|entry| is_shown(*entry)).collect();
        if finds.len() > table.entry_count() as usize / 4 {
            // The first letters of a search find nearly everything, and each of them would sort nearly everything again.
            self.sort_together(is_overtaken)?;
            finds.clear();
            finds.extend(self.together.iter().copied().filter(|entry| is_shown(*entry)));
        } else {
            sort_by_text(&mut finds, |entry| table.name(entry), &*self.collation, is_overtaken)?;
        }
        self.put_in_order(&mut finds, table, sort, is_overtaken)?;
        let Some(folder) = near else { return Ok((finds, None)) };

        let is_near = table.is_in_one_of(&[folder]);
        let (mut finds, elsewhere): (Vec<_>, Vec<_>) = finds.into_iter().partition(|entry| table.index_of(*entry).is_some_and(|index| is_near[index]));
        let nearest = NearestRows { folder, rows: finds.len() as u32 };
        finds.extend(elsewhere);
        Ok((finds, Some(nearest)))
    }

    /// All names that there are, in one order, kept for the next search. Those that are new are put to those that were there.
    fn sort_together(&mut self, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
        let Some(covers) = self.covers.as_ref().filter(|covers| covers.entry_count() as usize > self.together.len()) else { return Ok(()) };
        let mut together = self.together.clone();
        together.extend(covers.ids().skip(together.len()));
        sort_by_text(&mut together, |entry| covers.name(entry), &*self.collation, is_overtaken)?;
        // Only now: if it is given up, what was in order still is.
        self.together = together;
        Ok(())
    }

    /// What is by name, ascending, by this instead.
    fn put_in_order(&self, by_name: &mut [EntryId], table: &EntryTable, sort: SortSpec, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
        if !table.is_name(sort.column) {
            return sort_by_value(by_name, table, sort, &*self.collation, is_overtaken);
        }
        if sort.direction == SortDirection::Descending {
            by_name.reverse();
        }
        Ok(())
    }
}

/// By collation key, then by code point, then as the archive lists them. Quick for
/// what is in order already, wholly or in runs, which a sorted list with more at
/// its end is.
fn sort_by_text<'t>(
    entries: &mut [EntryId],
    text_of: impl Fn(EntryId) -> &'t str,
    collation: &dyn TextCollation,
    is_overtaken: IsOvertaken<'_>,
) -> Result<(), Overtaken> {
    if entries.len() < 2 {
        return Ok(());
    }
    let mut keys = Vec::new();
    let mut keyed = Vec::with_capacity(entries.len());
    for (nth, entry) in entries.iter().enumerate() {
        if nth % STEPS_BETWEEN_LOOKS == 0 && is_overtaken() {
            return Err(Overtaken);
        }
        let begins = keys.len();
        collation.sort_key(text_of(*entry), &mut keys);
        keyed.push((begins, keys.len(), *entry));
    }
    sort_in_runs(&mut keyed, |(a_begins, a_ends, a), (b_begins, b_ends, b)| {
        let by_key = keys[*a_begins..*a_ends].cmp(&keys[*b_begins..*b_ends]);
        by_key.then_with(|| text_of(*a).cmp(text_of(*b))).then(a.cmp(b))
    }, is_overtaken)?;
    for (place, (_, _, entry)) in entries.iter_mut().zip(keyed) {
        *place = entry;
    }
    Ok(())
}

/// Rows that are equal stay by name, ascending, whichever the direction. What is
/// absent comes last in both: that nothing is known of a size does not make it a
/// small one.
fn sort_by_value(
    by_name: &mut [EntryId],
    table: &EntryTable,
    sort: SortSpec,
    collation: &dyn TextCollation,
    is_overtaken: IsOvertaken<'_>,
) -> Result<(), Overtaken> {
    if let Some(sorted) = sorted_by_number(by_name, table, sort, is_overtaken)? {
        by_name.copy_from_slice(&sorted);
        return Ok(());
    }
    let mut decorated = Vec::with_capacity(by_name.len());
    let mut keys = Vec::new();
    for (nth, entry) in by_name.iter().enumerate() {
        if nth % STEPS_BETWEEN_LOOKS == 0 && is_overtaken() {
            return Err(Overtaken);
        }
        let cell = table.cell(*entry, sort.column);
        let begins = keys.len();
        if let CellValue::Text(text) = cell {
            collation.sort_key(text, &mut keys);
        }
        decorated.push((cell, (begins, keys.len()), *entry));
    }
    let key_of = |(begins, ends): (usize, usize)| &keys[begins..ends];
    sort_in_runs(&mut decorated, |(a, a_key, _), (b, b_key, _)| {
        let ascending = match (a.is_absent(), b.is_absent()) {
            (false, false) => match (a, b) {
                (CellValue::Text(a), CellValue::Text(b)) => key_of(*a_key).cmp(key_of(*b_key)).then_with(|| a.cmp(b)),
                // Values of one column are of one type. Kinds have no order.
                _ => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            },
            (a_absent, b_absent) => return a_absent.cmp(&b_absent),
        };
        match sort.direction {
            SortDirection::Ascending => ascending,
            SortDirection::Descending => ascending.reverse(),
        }
    }, is_overtaken)?;
    for (place, (_, _, entry)) in by_name.iter_mut().zip(decorated) {
        *place = entry;
    }
    Ok(())
}

/// The same where every value is one whole number, as sizes and times are: a third of the time that
/// comparing cells takes. `None`: it is not.
fn sorted_by_number(by_name: &[EntryId], table: &EntryTable, sort: SortSpec, is_overtaken: IsOvertaken<'_>) -> Result<Option<Vec<EntryId>>, Overtaken> {
    let mut numbered = Vec::with_capacity(by_name.len());
    let mut absent = Vec::new();
    for (nth, entry) in by_name.iter().enumerate() {
        if nth % STEPS_BETWEEN_LOOKS == 0 && is_overtaken() {
            return Err(Overtaken);
        }
        let number = match table.cell(*entry, sort.column) {
            CellValue::ByteCount(number) | CellValue::Count(number) => u128::from(number),
            CellValue::Flag(flag) => u128::from(flag),
            // The time before 1970 is negative. Moved up by as much as there can be of it.
            CellValue::Timestamp(time) => (time.seconds.wrapping_sub(i64::MIN) as u64 as u128) << 32 | u128::from(time.nanos),
            CellValue::Absent => {
                absent.push(*entry);
                continue;
            }
            CellValue::Text(_) | CellValue::Kind(_) | CellValue::Ratio { .. } => return Ok(None),
        };
        numbered.push((if sort.direction == SortDirection::Descending { !number } else { number }, *entry));
    }
    sort_in_runs(&mut numbered, |(one, _), (other, _)| one.cmp(other), is_overtaken)?;
    Ok(Some(numbered.into_iter().map(|(_, entry)| entry).chain(absent).collect()))
}

/// How many are sorted at once, without a look at whether it is still wanted: some milliseconds. In this crate's own
/// tests so few that a handful of rows are several runs.
const RUN: usize = if cfg!(test) { 4 } else { 1 << 15 };

/// Stable, as `sort_by` is, which cannot be given up half way: a million names take it most of a second,
/// and somebody who types or clicks again waits for that. So runs of them are sorted, and then merged.
fn sort_in_runs<T: Copy>(items: &mut Vec<T>, compare: impl Fn(&T, &T) -> Ordering, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
    for run in items.chunks_mut(RUN) {
        if is_overtaken() {
            return Err(Overtaken);
        }
        run.sort_by(&compare);
    }
    let mut merged = Vec::new();
    let mut run = RUN;
    while run < items.len() {
        merged.clear();
        merged.reserve_exact(items.len());
        for pair in items.chunks(2 * run) {
            let (one, other) = pair.split_at(run.min(pair.len()));
            merge(one, other, &mut merged, &compare, is_overtaken)?;
        }
        std::mem::swap(items, &mut merged);
        run *= 2;
    }
    Ok(())
}

fn merge<T: Copy>(mut one: &[T], mut other: &[T], merged: &mut Vec<T>, compare: &impl Fn(&T, &T) -> Ordering, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
    // In order already, as most are of a list that has more at its end.
    let is_in_order = one.last().zip(other.first()).is_none_or(|(last, first)| compare(last, first) != Ordering::Greater);
    while !is_in_order && let (Some(first), Some(second)) = (one.first(), other.first()) {
        if merged.len().is_multiple_of(STEPS_BETWEEN_LOOKS) && is_overtaken() {
            return Err(Overtaken);
        }
        if compare(first, second) == Ordering::Greater {
            merged.push(*second);
            other = &other[1..];
        } else {
            merged.push(*first);
            one = &one[1..];
        }
    }
    merged.extend_from_slice(one);
    merged.extend_from_slice(other);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{CollectionSelection, EntryArrangement, EntryFact, EntryListing, EntryPresentation};
    use crate::job::JobId;
    use crate::testing::{COLLECTION, COLUMN_NAME, SYNTHETIC_APP, entry_record};
    use crate::DocumentId;

    const NEVER: IsOvertaken<'static> = &|| false;

    fn listing_of(job: u128, names: &[&str], listing: &mut EntryListing) {
        let batch = names.iter().zip(0..).map(|(name, ordinal)| entry_record(ordinal, name)).collect();
        listing.take(JobId(job), batch).unwrap();
    }

    fn names(derived: &DerivedSnapshot) -> Vec<String> {
        let shown = &derived.snapshot;
        shown.children_of(None).iter().map(|entry| shown.table().name(*entry).to_owned()).collect()
    }

    /// As the standard library's sort, whatever the number of runs, equals in their order included; and
    /// not at all once nobody wants it.
    #[test]
    fn runs_come_to_one_sorted_whole() {
        let mut chance = 11_u32;
        for length in (0..70).chain([1_000]) {
            let items: Vec<(u32, usize)> = (0..length)
                .map(|place| {
                    chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    // Now and then in order already.
                    (if length % 3 == 0 { place as u32 } else { (chance >> 16) % 10 }, place)
                })
                .collect();
            let (mut ours, mut theirs) = (items.clone(), items.clone());
            sort_in_runs(&mut ours, |a, b| a.0.cmp(&b.0), NEVER).unwrap();
            theirs.sort_by_key(|item| item.0);
            assert_eq!(ours, theirs);
        }
        assert_eq!(sort_in_runs(&mut vec![3, 2, 1], Ord::cmp, &|| true), Err(Overtaken));
    }

    /// Another order and another filter at once, which the threads make in one step only if both are asked
    /// for in time. No smaller claim is true of it: rows have come and gone, and the others are elsewhere.
    #[test]
    fn a_new_order_with_a_new_filter_claims_nothing() {
        let declaration = &SYNTHETIC_APP.collections[0];
        let presentation = EntryPresentation { arrangement: EntryArrangement::SideBySide, ..EntryPresentation::new([(COLUMN_NAME, EntryFact::Name)]) };
        let mut listing = EntryListing::new(declaration, presentation, Default::default());
        listing_of(1, &["ab", "b", "c", "a"], &mut listing);
        let mut presenter = CollectionPresenter::new(NameCollations::portable());
        let mut ask = |epoch, direction, text: &str, from: &Arc<CollectionSnapshot>| {
            let basis = DerivationBasis {
                document: DocumentId(1),
                collection: COLLECTION,
                epoch: DerivationEpoch(epoch),
                sort: SortSpec { column: COLUMN_NAME, direction },
                filter: FilterSpec { text: text.to_owned(), ..FilterSpec::default() },
                arrangement: CollectionArrangement::default(),
                folder: None,
                selection: CollectionSelection::none_of(from),
                from: Arc::clone(from),
            };
            presenter.present(listing.table(), &basis, NEVER).unwrap().derived
        };
        let (up, down) = (SortDirection::Ascending, SortDirection::Descending);
        let nothing = CollectionSnapshot::build(
            SnapshotGeneration::next_derived(),
            Arc::new(listing.table().beginning_at(0)),
            SortSpec { column: COLUMN_NAME, direction: up },
            FilterSpec::default(),
            CollectionArrangement::default(),
            &ChildOrder::new(),
        );
        let all = ask(1, up, "", &Arc::new(nothing));
        assert_eq!(names(&all), ["a", "ab", "b", "c"]);
        // Each from what is shown, which is everything, upwards. `None`: rows have come and gone.
        for (epoch, direction, text, expected, claimed) in [
            (2, down, "b", &["b", "ab"][..], Some(CollectionChange::Rebuilt)),
            (3, down, "", &["c", "b", "ab", "a"], Some(CollectionChange::Permuted)),
            (4, up, "b", &["ab", "b"], None),
            (5, up, "", &["a", "ab", "b", "c"], Some(CollectionChange::CellsChanged(vec![]))),
        ] {
            let next = ask(epoch, direction, text, &all.snapshot);
            assert_eq!(names(&next), expected);
            let claims = Some(next.change).filter(|change| !matches!(change, CollectionChange::Spliced(_)));
            assert_eq!(claims, claimed, "{text:?}, {direction:?}");
        }
    }

    /// What the threads that drive this cannot be made to show every time, because it depends on
    /// which of them is first: that a sort says whether there is more to come, and that a listing
    /// that begins anew is not taken for the last one going on.
    #[test]
    fn a_new_order_says_whether_more_has_come_and_a_new_listing_leaves_nothing_behind() {
        let declaration = &SYNTHETIC_APP.collections[0];
        let presentation = EntryPresentation { arrangement: EntryArrangement::SideBySide, ..EntryPresentation::new([(COLUMN_NAME, EntryFact::Name)]) };
        let mut listing = EntryListing::new(declaration, presentation, Default::default());
        let mut presenter = CollectionPresenter::new(NameCollations::portable());
        let mut epoch = 1;
        let mut ask = |direction, from: &Arc<CollectionSnapshot>| {
            epoch += 1;
            DerivationBasis {
                document: DocumentId(1),
                collection: COLLECTION,
                epoch: DerivationEpoch(epoch),
                sort: SortSpec { column: COLUMN_NAME, direction },
                filter: FilterSpec::default(),
                arrangement: CollectionArrangement::default(),
                folder: None,
                selection: CollectionSelection::none_of(from),
                from: Arc::clone(from),
            }
        };
        let (up, down) = (SortDirection::Ascending, SortDirection::Descending);
        let nothing = Arc::new(CollectionSnapshot::build(
            SnapshotGeneration::next_derived(),
            Arc::new(listing.table().clone()),
            SortSpec { column: COLUMN_NAME, direction: up },
            FilterSpec::default(),
            CollectionArrangement::default(),
            &ChildOrder::new(),
        ));

        listing_of(1, &["b", "a"], &mut listing);
        let first = presenter.present(listing.table(), &ask(up, &nothing), NEVER).unwrap();
        assert_eq!((names(&first.derived), first.is_behind), (vec!["a".to_owned(), "b".to_owned()], false));

        // Nothing has come since.
        let sorted = presenter.present(listing.table(), &ask(down, &first.derived.snapshot), NEVER).unwrap();
        assert_eq!((names(&sorted.derived), &sorted.derived.change, sorted.is_behind), (vec!["b".to_owned(), "a".to_owned()], &CollectionChange::Permuted, false));

        // Something has. It is not in the new order yet, and somebody must come back for it.
        listing_of(1, &["c"], &mut listing);
        let basis = ask(up, &sorted.derived.snapshot);
        let behind = presenter.present(listing.table(), &basis, NEVER).unwrap();
        assert_eq!((names(&behind.derived), &behind.derived.change, behind.is_behind), (vec!["a".to_owned(), "b".to_owned()], &CollectionChange::Permuted, true));
        let whole = presenter.present(listing.table(), &basis, NEVER).unwrap();
        assert_eq!((names(&whole.derived), whole.is_behind), (vec!["a".to_owned(), "b".to_owned(), "c".to_owned()], false));

        // Read again: fewer than there were, and as many.
        for (job, again) in [(2, &["z"][..]), (3, &["y", "x", "w", "v"][..])] {
            listing_of(job, again, &mut listing);
            let anew = presenter.present(listing.table(), &ask(up, &whole.derived.snapshot), NEVER).unwrap();
            let mut expected: Vec<String> = again.iter().map(|name| (*name).to_owned()).collect();
            expected.sort();
            assert_eq!((names(&anew.derived), &anew.derived.change, anew.is_behind), (expected, &CollectionChange::Rebuilt, false));
        }
    }
}
