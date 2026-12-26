//! From a table to a snapshot of it: the order of the rows, how that relates to
//! what is shown, and the selection carried over (0003 D5, D6.3, D7). No thread
//! and no clock; a derivation worker drives it.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::Arc;

use diogenes_ui_model::SortDirection;

use super::{
    ChildOrder, CollectionArrangement, CollectionChange, CollectionSnapshot, DerivationBasis, DerivationEpoch, DerivedSnapshot, EntryId, EntryRowKind, EntryTable, FilterSpec,
    NameOrder, SnapshotGeneration, SnapshotRow, SortSpec, Splice, TextCollation,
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
    names: ChildrenByName,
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
    pub fn new(collation: Arc<dyn TextCollation>) -> Self {
        Self { names: ChildrenByName::new(collation), last: None }
    }

    /// The table as `basis` wants it. O(n), on a worker.
    ///
    /// The filter is not applied, and the snapshot says so: how text is matched is
    /// roadmap package M3.A's.
    pub fn present(&mut self, table: &EntryTable, basis: &DerivationBasis, is_overtaken: IsOvertaken<'_>) -> Result<Presented, Overtaken> {
        // The store installs an epoch's snapshots in the order they are made. Of
        // an older epoch it installs none that it had not when it made this
        // request, so what the new epoch begins from is what the request says.
        let from = match &self.last {
            Some((epoch, last)) if *epoch == basis.epoch => Arc::clone(last),
            _ => Arc::clone(&basis.from),
        };
        self.names.extend(table, is_overtaken)?;

        let continues = table.continues(from.table());
        let is_new_order = basis.sort != *from.sort() || basis.arrangement != from.arrangement();
        let shown_first = is_new_order && continues && from.table().entry_count() > 0;
        let table = if shown_first { Arc::clone(from.table()) } else { Arc::new(table.clone()) };

        let children = self.names.sorted(&table, basis.sort, basis.arrangement, is_overtaken)?;
        let to = CollectionSnapshot::build(SnapshotGeneration::next_derived(), table, basis.sort, FilterSpec::default(), basis.arrangement, &children);
        drop(children);
        if is_overtaken() {
            return Err(Overtaken);
        }

        let change = if shown_first {
            CollectionChange::Permuted
        } else if continues {
            CollectionChange::Spliced(splices(&from, &to))
        } else {
            CollectionChange::Rebuilt
        };
        let to = Arc::new(to);
        self.last = Some((basis.epoch, Arc::clone(&to)));
        Ok(Presented { is_behind: shown_first && self.names.has_more_than(to.table()), derived: carried_over(basis, to, change) })
    }
}

/// A snapshot, with the selection of `basis` as rows of it (0003 D6.3).
/// O(selected).
pub(crate) fn carried_over(basis: &DerivationBasis, snapshot: Arc<CollectionSnapshot>, change: CollectionChange) -> DerivedSnapshot {
    let selection = basis.selection.projected(&basis.from, &snapshot);
    DerivedSnapshot { snapshot, change, selection, from_revision: basis.selection.revision }
}

/// One covering splice for each parent whose rows differ, but for what is inside a
/// folder that such a splice takes away and brings back (0003 D5).
fn splices(from: &CollectionSnapshot, to: &CollectionSnapshot) -> Vec<Splice> {
    let mut revised = to.table().revised_since(from.table()).to_vec();
    revised.sort_unstable();
    let is_kept = |old: &EntryId, new: &EntryId| old == new && revised.binary_search(old).is_err();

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
}

/// How many steps go by between two looks at whether it is still wanted.
const STEPS_BETWEEN_LOOKS: usize = 8192;

impl ChildrenByName {
    fn new(collation: Arc<dyn TextCollation>) -> Self {
        Self { collation, covers: None, children: ChildOrder::new(), unsorted: BTreeSet::new() }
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

    /// The children of every parent of `table`, which this covers, in this order.
    fn sorted(&self, table: &EntryTable, sort: SortSpec, arrangement: CollectionArrangement, is_overtaken: IsOvertaken<'_>) -> Result<ChildOrder, Overtaken> {
        let CollectionArrangement { folders_first, names: NameOrder::Portable } = arrangement;
        let mut sorted = ChildOrder::new();
        for (parent, by_name) in &self.children {
            if is_overtaken() {
                return Err(Overtaken);
            }
            let mut children: Vec<_> = by_name.iter().copied().filter(|entry| table.index_of(*entry).is_some()).collect();
            if children.is_empty() {
                continue;
            }
            if table.is_name(sort.column) {
                if sort.direction == SortDirection::Descending {
                    children.reverse();
                }
            } else {
                sort_by_value(&mut children, table, sort, &*self.collation, is_overtaken)?;
            }
            if folders_first {
                let (mut folders, others): (Vec<_>, Vec<_>) = children.into_iter().partition(|entry| table.kind(*entry) == EntryRowKind::Directory);
                folders.extend(others);
                children = folders;
            }
            sorted.insert(*parent, children);
        }
        Ok(sorted)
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
    keyed.sort_by(|(a_begins, a_ends, a), (b_begins, b_ends, b)| {
        let by_key = keys[*a_begins..*a_ends].cmp(&keys[*b_begins..*b_ends]);
        by_key.then_with(|| text_of(*a).cmp(text_of(*b))).then(a.cmp(b))
    });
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
        decorated.push((cell, begins..keys.len(), *entry));
    }
    decorated.sort_by(|(a, a_key, _), (b, b_key, _)| {
        let ascending = match (a.is_absent(), b.is_absent()) {
            (false, false) => match (a, b) {
                (CellValue::Text(a), CellValue::Text(b)) => keys[a_key.clone()].cmp(&keys[b_key.clone()]).then_with(|| a.cmp(b)),
                // Values of one column are of one type. Kinds have no order.
                _ => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            },
            (a_absent, b_absent) => return a_absent.cmp(&b_absent),
        };
        match sort.direction {
            SortDirection::Ascending => ascending,
            SortDirection::Descending => ascending.reverse(),
        }
    });
    for (place, (_, _, entry)) in by_name.iter_mut().zip(decorated) {
        *place = entry;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{CollectionSelection, EntryArrangement, EntryFact, EntryListing, EntryPresentation, PortableNaturalOrder};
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

    /// What the threads that drive this cannot be made to show every time, because it depends on
    /// which of them is first: that a sort says whether there is more to come, and that a listing
    /// that begins anew is not taken for the last one going on.
    #[test]
    fn a_new_order_says_whether_more_has_come_and_a_new_listing_leaves_nothing_behind() {
        let declaration = &SYNTHETIC_APP.collections[0];
        let presentation = EntryPresentation { arrangement: EntryArrangement::SideBySide, ..EntryPresentation::new([(COLUMN_NAME, EntryFact::Name)]) };
        let mut listing = EntryListing::new(declaration, presentation, Default::default());
        let mut presenter = CollectionPresenter::new(Arc::new(PortableNaturalOrder));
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
