//! What the store keeps for one collection of one document. Bounded by the
//! user's gestures, whatever the document's size (0003 D2.1).

use std::collections::BTreeSet;
use std::sync::Arc;

use diogenes_ui_model::CollectionDeclaration;

use super::selection::RowsNotThere;
use super::{
    ChildOrder, CollectionArrangement, CollectionChange, CollectionSelection, CollectionSnapshot, DerivationEpoch, DerivedSnapshot, EntryId, EntryTable, FilterSpec,
    RowRanges, SelectionEdit, SelectionMadeBy, SelectionRef, SnapshotGeneration, SnapshotRow, SortSpec,
};

#[derive(Debug)]
pub(crate) struct CollectionState {
    pub snapshot: Arc<CollectionSnapshot>,
    pub selection: CollectionSelection,
    /// What was last asked for; the snapshot may not have it yet.
    pub sort: SortSpec,
    pub filter: FilterSpec,
    pub arrangement: CollectionArrangement,
    pub epoch: DerivationEpoch,
    pub expanded: BTreeSet<EntryId>,
    /// The folder a folder-at-a-time view is in.
    pub folder: Option<EntryId>,
    /// Where somebody went out of a search, until the first snapshot without it is there. The finds stay until then, and then folder
    /// and selection are what they are to be, in one step (0061 section 5).
    pending: Option<PendingPlace>,
    /// A snapshot that is ready and not shown, because its selection is being
    /// projected anew (0003 D6.4).
    held: Option<HeldSnapshot>,
    /// Up to this one, a snapshot that comes back from the worker has been
    /// overtaken by one derived from it, and that is as it should be.
    overtaken: Option<SnapshotGeneration>,
}

/// A place that a view goes to once a search has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PendingPlace {
    folder: Option<EntryId>,
    /// Alone, if there is one.
    selected: Option<EntryId>,
}

/// What came of asking to go somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Going {
    /// One is there already.
    IsThere,
    /// One is there now, and the selection is another.
    HasGone,
    /// One will be, with the snapshot that is asked for already.
    OnTheWay,
    /// One will be. The search has been ended, and nobody has asked for a snapshot without it yet.
    AfterTheSearch,
}

/// The snapshot itself is with the worker that projects the selection.
#[derive(Debug)]
struct HeldSnapshot {
    generation: SnapshotGeneration,
    /// From what is shown to it.
    change: CollectionChange,
}

/// What became of a derived snapshot.
#[derive(Debug)]
pub(crate) enum Installation {
    /// It is shown, in place of the one with this generation, to which it relates
    /// so. `is_selection_set`: what is selected is not simply what was, but what the store made of it.
    Shown { from: SnapshotGeneration, change: CollectionChange, is_selection_set: bool },
    /// The user has edited a large selection meanwhile. The old snapshot stays
    /// until a worker has projected the newer selection onto this one.
    Held(DerivedSnapshot),
    /// One derived from it was here first, and says all that it would have.
    Overtaken,
}

/// Why an edit of the selection was dropped.
#[derive(Debug)]
pub(crate) enum EditRefusal {
    AnotherSnapshot,
    RowsNotThere(RowsNotThere),
}

/// Why a derived snapshot was dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InstallRefusal {
    NotNewer,
    SelectionOfAnotherSnapshot,
}

impl CollectionState {
    /// An empty presentation, so that an adapter has something to show from the
    /// start.
    pub fn new(declaration: &CollectionDeclaration, generation: SnapshotGeneration, epoch: DerivationEpoch) -> Self {
        let (column, direction) = declaration.default_sort;
        let (sort, filter) = (SortSpec { column, direction }, FilterSpec::default());
        let arrangement = CollectionArrangement::default();
        let table = Arc::new(EntryTable::new(declaration));
        let snapshot = Arc::new(CollectionSnapshot::build(generation, table, sort, filter.clone(), arrangement, &ChildOrder::new()));
        Self {
            selection: CollectionSelection::none_of(&snapshot),
            snapshot,
            sort,
            filter,
            arrangement,
            epoch,
            expanded: BTreeSet::new(),
            folder: None,
            pending: None,
            held: None,
            overtaken: None,
        }
    }

    pub fn selected(&self) -> SelectionRef {
        SelectionRef { snapshot: Arc::clone(&self.snapshot), by_parent: Arc::clone(&self.selection.by_parent) }
    }

    pub fn edit_selection(&mut self, generation: SnapshotGeneration, edit: SelectionEdit) -> Result<(), EditRefusal> {
        if generation != self.snapshot.generation() {
            return Err(EditRefusal::AnotherSnapshot);
        }
        self.selection.edit(edit, &self.snapshot).map_err(EditRefusal::RowsNotThere)
    }

    /// Shows a derived snapshot, with a selection that is current (0003 D6.4):
    /// one of up to `sync_projection_limit` rows is projected here if it has to be.
    pub fn install(&mut self, derived: DerivedSnapshot, sync_projection_limit: u32) -> Result<Installation, InstallRefusal> {
        let DerivedSnapshot { snapshot, change, selection, from_revision } = derived;
        let from = self.snapshot.generation();
        if self.overtaken >= Some(snapshot.generation()) {
            return Ok(Installation::Overtaken);
        }
        if snapshot.generation() <= from {
            return Err(InstallRefusal::NotNewer);
        }
        if selection.generation != snapshot.generation() {
            return Err(InstallRefusal::SelectionOfAnotherSnapshot);
        }

        let change = match self.held.take() {
            // The one that was held, back from the worker.
            Some(held) if held.generation == snapshot.generation() => held.change,
            // The worker derived this one from it, and has it still.
            Some(held) => {
                self.overtaken = Some(held.generation);
                held.change.then(change)
            }
            None => change,
        };

        let selection = if from_revision == self.selection.revision {
            // The revision stays: it counts the user's edits, and the next snapshot
            // may be on its way already with this one's. Who made it may have changed without an edit, and then the worker's copy is old.
            CollectionSelection { revision: from_revision, made_by: self.selection.made_by, ..selection }
        } else if self.selection.summary.rows <= u64::from(sync_projection_limit) {
            self.selection.projected(&self.snapshot, &snapshot)
        } else {
            self.held = Some(HeldSnapshot { generation: snapshot.generation(), change: change.clone() });
            return Ok(Installation::Held(DerivedSnapshot { snapshot, change, selection, from_revision }));
        };

        let was_one_list = self.snapshot.filter().is_one_list();
        let is_another_question = self.snapshot.filter() != snapshot.filter();
        // Within one text nothing that is selected is hidden, so the document no longer has it.
        let has_gone = self.selection.summary.rows > 0 && selection.summary.rows == 0;
        self.selection = selection;
        self.snapshot = snapshot;
        // The folder that was shown may have gone. One that the filter hides has not: nothing is in it for now.
        self.folder = self.folder.filter(|folder| self.snapshot.can_be_in(*folder));
        let is_selection_set = if let Some(place) = self.pending.take_if(|_| !self.snapshot.filter().narrows()) {
            self.arrive_at(place, was_one_list);
            true
        } else if was_one_list && !self.snapshot.filter().is_one_list() {
            self.keep_selected_what_is_in_the_folder();
            true
        } else if self.snapshot.filter().selects_the_first_find()
            && (is_another_question || has_gone || self.selection.made_by == SelectionMadeBy::TheSearch)
        {
            self.select_the_first_find()
        } else {
            false
        };
        Ok(Installation::Shown { from, change, is_selection_set })
    }

    /// Goes to a folder. Nothing is selected in another one, and
    /// what was selected in the last one no longer is: a view of one folder does not show it, and
    /// what cannot be seen is not selected (0003 D6.3; 0020 item 3).
    ///
    /// A search in one list ends with it, also if the folder is the one that one is in: nobody ever stands in a folder that is
    /// narrowed without a sign of it (0061 section 5).
    pub fn go_to(&mut self, folder: Option<EntryId>) -> Going {
        if self.pending.is_some() || self.filter.is_one_list() || self.snapshot.filter().is_one_list() {
            return self.go_after_the_search(PendingPlace { folder, selected: None });
        }
        if self.folder == folder {
            return Going::IsThere;
        }
        self.arrive_at(PendingPlace { folder, selected: None }, false);
        Going::HasGone
    }

    /// Goes to the folder that an entry of the snapshot's table is in, with the entry selected alone. Ends a search, however it is laid out.
    pub fn show_in_its_folder(&mut self, entry: EntryId) -> Going {
        let place = PendingPlace { folder: self.snapshot.folder_of(entry), selected: Some(entry) };
        if self.pending.is_some() || self.filter.narrows() || self.snapshot.filter().narrows() {
            return self.go_after_the_search(place);
        }
        self.arrive_at(place, false);
        Going::HasGone
    }

    /// Something else is looked for, or nothing. Whoever types another letter is not taken elsewhere by what they asked for before it;
    /// to say again what is wanted already changes nothing.
    pub fn look_for(&mut self, filter: FilterSpec) {
        if self.filter != filter {
            self.pending = None;
            self.filter = filter;
        }
    }

    fn go_after_the_search(&mut self, place: PendingPlace) -> Going {
        self.pending = Some(place);
        if !self.filter.narrows() {
            return Going::OnTheWay;
        }
        self.filter.text.clear();
        Going::AfterTheSearch
    }

    fn arrive_at(&mut self, PendingPlace { folder, selected }: PendingPlace, out_of_one_list: bool) {
        let was_in = std::mem::replace(&mut self.folder, folder.filter(|folder| self.snapshot.can_be_in(*folder)));
        // Out of a search and to where one was: as if one had only ended it.
        if out_of_one_list && selected.is_none() && was_in == self.folder {
            return self.keep_selected_what_is_in_the_folder();
        }
        let row = selected.and_then(|entry| self.snapshot.locate(entry));
        self.select_only(row.map(|(parent, row)| (parent, RowRanges::from_ranges([row..SnapshotRow::new(row.get() + 1)]))));
    }

    /// Of what a search found and somebody selected, that which can still be seen (0061 section 5).
    fn keep_selected_what_is_in_the_folder(&mut self) {
        let there = self.selection.by_parent.get(&self.folder).cloned();
        self.select_only(there.map(|rows| (self.folder, rows)));
    }

    /// Selects the first row alone, in the name of the search; and if there is none yet, the first that comes will be.
    /// `false`: that was so already, and nobody need be told.
    fn select_the_first_find(&mut self) -> bool {
        let first = SnapshotRow::new(0);
        let has_rows = self.snapshot.child_count(None) > 0;
        let is_so = self.selection.summary.rows == u64::from(has_rows) && (!has_rows || self.selection.contains(None, first));
        if !is_so {
            self.select_only(has_rows.then(|| (None, RowRanges::from_ranges([first..SnapshotRow::new(1)]))));
        }
        self.selection.made_by = SelectionMadeBy::TheSearch;
        !is_so
    }

    fn select_only(&mut self, rows: Option<(Option<EntryId>, RowRanges)>) {
        let edit = SelectionEdit::ReplaceAll(rows.into_iter().collect());
        self.selection.edit(edit, &self.snapshot).expect("these are rows of this snapshot");
    }

    /// Another order or filter is wanted, and nothing derived for the last one will
    /// be shown.
    pub fn expects(&mut self, epoch: DerivationEpoch) {
        self.epoch = epoch;
        self.held = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{FirstFind, FoundRowsLayout};
    use crate::testing::{SYNTHETIC_APP, SyntheticStep, SyntheticCollection};

    const ROWS: u32 = 100;

    fn all() -> SelectionEdit {
        SelectionEdit::Add { parent: None, rows: SnapshotRow::new(0)..SnapshotRow::new(ROWS) }
    }

    fn showing_rows() -> CollectionState {
        let declaration = &SYNTHETIC_APP.collections[0];
        let mut state = CollectionState::new(declaration, SnapshotGeneration::of_empty(1), DerivationEpoch(1));
        let snapshot = SyntheticCollection::new(declaration).entries(ROWS).snapshot();
        let selection = CollectionSelection::none_of(&snapshot);
        let derived = DerivedSnapshot { snapshot, change: CollectionChange::Rebuilt, selection, from_revision: Default::default() };
        assert!(matches!(state.install(derived, 0), Ok(Installation::Shown { .. })));
        state
    }

    /// What a worker makes of `from`, with the selection as `state` has it now.
    fn derived(state: &CollectionState, from: &CollectionSnapshot, step: &SyntheticStep) -> DerivedSnapshot {
        let (snapshot, change) = step.from_snapshot(&SYNTHETIC_APP.collections[0], from);
        let selection = state.selection.projected(&state.snapshot, &snapshot);
        DerivedSnapshot { snapshot, change, selection, from_revision: state.selection.revision }
    }

    #[test]
    fn a_large_selection_edited_meanwhile_holds_the_snapshot_until_it_is_projected() {
        let mut state = showing_rows();
        let shown = state.snapshot.generation();
        let next = derived(&state, &state.snapshot, &SyntheticStep::Reverse);
        state.edit_selection(shown, all()).unwrap();

        let Ok(Installation::Held(held)) = state.install(next.clone(), ROWS - 1) else { panic!() };
        assert_eq!(state.snapshot.generation(), shown, "never shown with the selection of another moment");
        // Edited again before it comes back: once more.
        let projected = DerivedSnapshot { from_revision: state.selection.revision, ..held };
        let one = SelectionEdit::Remove { parent: None, rows: SnapshotRow::new(0)..SnapshotRow::new(1) };
        state.edit_selection(shown, one).unwrap();
        let Ok(Installation::Held(held)) = state.install(projected, ROWS - 2) else { panic!() };

        let selection = state.selection.projected(&state.snapshot, &held.snapshot);
        let back = DerivedSnapshot { selection, from_revision: state.selection.revision, ..held };
        let Ok(Installation::Shown { from, change, .. }) = state.install(back, 0) else { panic!() };
        assert_eq!((from, change), (shown, CollectionChange::Permuted));
        assert_eq!(state.selection.summary.rows, u64::from(ROWS) - 1);
        assert!(!state.selection.contains(None, SnapshotRow::new(ROWS - 1)), "the first row is now the last");
        // And at the limit it is done on the spot.
        let next = derived(&state, &state.snapshot, &SyntheticStep::Reverse);
        state.edit_selection(state.snapshot.generation(), all()).unwrap();
        assert!(matches!(state.install(next, ROWS), Ok(Installation::Shown { .. })));
        assert_eq!(state.selection.summary.rows, u64::from(ROWS));
    }

    /// The worker does not know that one is held, and derives the next from it.
    #[test]
    fn a_snapshot_derived_from_a_held_one_takes_its_place() {
        for (step, expected) in [
            (SyntheticStep::Reverse, CollectionChange::Permuted),
            (SyntheticStep::ChangeCells { parent: None, at: SnapshotRow::new(0), rows: 1 }, CollectionChange::Rebuilt),
        ] {
            let mut state = showing_rows();
            let shown = state.snapshot.generation();
            let first = derived(&state, &state.snapshot, &SyntheticStep::Reverse);
            state.edit_selection(shown, all()).unwrap();
            let Ok(Installation::Held(held)) = state.install(first, 0) else { panic!() };

            let second = derived(&state, &held.snapshot, &step);
            let Ok(Installation::Shown { from, change, .. }) = state.install(second, 0) else { panic!() };
            assert_eq!((from, change), (shown, expected), "from what is shown, not from what was held");

            // The first comes back all the same, and is no mistake of anybody's.
            let selection = state.selection.projected(&state.snapshot, &held.snapshot);
            let back = DerivedSnapshot { selection, from_revision: state.selection.revision, ..held };
            assert!(matches!(state.install(back, 0), Ok(Installation::Overtaken)));
        }
    }

    /// A batch was under way when the search chose: the worker began with a selection that was nobody's choice yet. With nothing found there is
    /// no edit that would tell it, and with something the revision is another and the selection is carried over here.
    #[test]
    fn a_batch_that_was_under_way_does_not_make_the_search_s_selection_somebody_s() {
        let found_rows = FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsSelectedUntilSomebodyChooses };
        let filter = FilterSpec { text: "x".to_owned(), found_rows, ..FilterSpec::default() };
        for found_at_first in [vec![], vec![7, 8]] {
            let mut state = showing_rows();
            let table = Arc::clone(state.snapshot.table());
            let (sort, arrangement) = (*state.snapshot.sort(), state.snapshot.arrangement());
            let finds = |entries: &[u32]| {
                let children = ChildOrder::from([(None, entries.iter().copied().map(EntryId::new).collect())]);
                CollectionSnapshot::build(SnapshotGeneration::next_derived(), Arc::clone(&table), sort, filter.clone(), arrangement, &children)
            };
            let as_the_worker_has_it = |snapshot: CollectionSnapshot| {
                let selection = CollectionSelection::none_of(&snapshot);
                DerivedSnapshot { snapshot: Arc::new(snapshot), change: CollectionChange::Rebuilt, selection, from_revision: Default::default() }
            };
            assert!(matches!(state.install(as_the_worker_has_it(finds(&found_at_first)), ROWS), Ok(Installation::Shown { .. })));
            assert_eq!(state.selection.made_by, SelectionMadeBy::TheSearch);

            assert!(matches!(state.install(as_the_worker_has_it(finds(&[3, 7, 8])), ROWS), Ok(Installation::Shown { .. })));
            assert_eq!((state.selection.made_by, state.selection.summary.rows), (SelectionMadeBy::TheSearch, 1), "{found_at_first:?}");
            assert!(state.selection.contains(None, SnapshotRow::new(0)), "{found_at_first:?}: the first row as it is now");
        }
    }
}
