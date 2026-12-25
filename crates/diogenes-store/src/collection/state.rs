//! What the store keeps for one collection of one document. Bounded by the
//! user's gestures, whatever the document's size (0003 D2.1).

use std::collections::BTreeSet;
use std::sync::Arc;

use diogenes_ui_model::CollectionDeclaration;

use super::selection::RowsNotThere;
use super::{
    ChildOrder, CollectionChange, CollectionSelection, CollectionSnapshot, DerivationEpoch, DerivedSnapshot, EntryId, EntryTable, FilterSpec,
    SelectionEdit, SelectionRef, SnapshotGeneration, SortSpec,
};

#[derive(Debug)]
pub(crate) struct CollectionState {
    pub snapshot: Arc<CollectionSnapshot>,
    pub selection: CollectionSelection,
    /// What was last asked for; the snapshot may not have it yet.
    pub sort: SortSpec,
    pub filter: FilterSpec,
    pub epoch: DerivationEpoch,
    pub expanded: BTreeSet<EntryId>,
    /// The folder a folder-at-a-time view is in.
    pub folder: Option<EntryId>,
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
        let table = Arc::new(EntryTable::new(declaration));
        let snapshot = Arc::new(CollectionSnapshot::build(generation, table, sort, filter.clone(), &ChildOrder::new()));
        Self {
            selection: CollectionSelection::none_of(&snapshot),
            snapshot,
            sort,
            filter,
            epoch,
            expanded: BTreeSet::new(),
            folder: None,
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

    /// Shows a derived snapshot. Answers with the generation it replaced, and
    /// the change.
    ///
    /// # Panics
    ///
    /// If the selection was edited while the snapshot was being derived: what
    /// to do then (0003 D6.4) is roadmap package M1.G.
    pub fn install(&mut self, derived: DerivedSnapshot) -> Result<(SnapshotGeneration, CollectionChange), InstallRefusal> {
        let DerivedSnapshot { snapshot, change, selection, from_revision } = derived;
        let from = self.snapshot.generation();
        if snapshot.generation() <= from {
            return Err(InstallRefusal::NotNewer);
        }
        if selection.generation != snapshot.generation() {
            return Err(InstallRefusal::SelectionOfAnotherSnapshot);
        }
        if from_revision != self.selection.revision {
            unimplemented!(
                "the selection was edited while {snapshot:?} was being derived (it is at {:?}, the snapshot has {from_revision:?}); \
                 projecting it anew (0003 D6.4) is roadmap package M1.G",
                self.selection.revision,
            );
        }

        // The revision stays: it counts the user's edits, and the next snapshot
        // may be on its way already with this one's.
        self.selection = CollectionSelection { revision: from_revision, ..selection };
        self.snapshot = snapshot;
        // The folder that was shown may have gone, or be filtered out.
        self.folder = self.folder.filter(|folder| self.snapshot.locate(*folder).is_some());
        Ok((from, change))
    }
}
