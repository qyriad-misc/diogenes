//! Two collection adapters written from the documentation of `collection`
//! alone, over toolkits reduced to what they insist on: that every answer agrees
//! with what the toolkit has been told so far. One is shaped like Qt's item
//! model, one like GTK's list model. No toolkit is needed to find out that the
//! contract cannot be kept.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diogenes_store::testing::{SYNTHETIC_APP, SyntheticCollection, SyntheticStep, document_id, transition};
use diogenes_store::{CollectionChange, CollectionSnapshot, CollectionTransition, EntryId, SnapshotRow, Splice};
use diogenes_ui_model::CollectionDeclaration;

static DECLARATION: &CollectionDeclaration = &SYNTHETIC_APP.collections[0];

fn row(position: u32) -> SnapshotRow {
    SnapshotRow::new(position)
}

/// A tree. Rows are taken out and put in, under one parent at a time, in two
/// notifications, and the toolkit asks questions after each.
#[derive(Debug)]
struct TreeAdapter {
    shown: Arc<CollectionSnapshot>,
    next: Option<Arc<CollectionSnapshot>>,
    /// The parents already answered from `next`.
    switched: BTreeSet<Option<EntryId>>,
    /// Between taking out and putting in.
    halfway: Option<Splice>,
}

impl TreeAdapter {
    fn of(&self, parent: Option<EntryId>) -> &CollectionSnapshot {
        match &self.next {
            // A folder that `next` alone has was brought by a splice above it.
            Some(next) if self.switched.contains(&parent) || parent.is_some_and(|parent| self.shown.locate(parent).is_none()) => next,
            _ => &self.shown,
        }
    }

    fn count(&self, parent: Option<EntryId>) -> u32 {
        let count = self.of(parent).child_count(parent);
        self.halfway.filter(|splice| splice.parent == parent).map_or(count, |splice| count - splice.removed)
    }

    fn at(&self, parent: Option<EntryId>, at: u32) -> EntryId {
        let further = self.halfway.filter(|splice| splice.parent == parent && at >= splice.at.get()).map_or(0, |splice| splice.removed);
        self.of(parent).child_at(parent, row(at + further))
    }

    fn apply(&mut self, transition: &CollectionTransition, tree: &mut ToyTree) {
        assert_eq!(transition.from, self.shown.generation());
        self.next = Some(Arc::clone(&transition.to));
        match &transition.change {
            CollectionChange::Spliced(splices) => {
                for splice in splices {
                    let (first, parent) = (splice.at.get(), splice.parent);
                    self.halfway = Some(*splice);
                    tree.rows_removed(self, parent, first, splice.removed);
                    self.halfway = None;
                    self.switched.insert(parent);
                    tree.rows_inserted(self, parent, first, splice.inserted);
                }
                self.finish();
            }
            CollectionChange::CellsChanged(_) => self.finish(),
            CollectionChange::Permuted | CollectionChange::Rebuilt => {
                self.finish();
                tree.reset(self);
            }
        }
        tree.check(self);
    }

    fn finish(&mut self) {
        self.shown = self.next.take().expect("a transition is being applied");
        self.switched.clear();
    }
}

/// What the toolkit believes, having asked for a row once, when told of it.
#[derive(Debug, Default)]
struct ToyTree {
    rows: BTreeMap<Option<EntryId>, Vec<EntryId>>,
}

impl ToyTree {
    fn load(&mut self, model: &TreeAdapter, parent: Option<EntryId>) {
        let rows: Vec<_> = (0..model.count(parent)).map(|at| model.at(parent, at)).collect();
        rows.iter().for_each(|entry| self.load(model, Some(*entry)));
        self.rows.insert(parent, rows);
    }

    fn unload(&mut self, parent: EntryId) {
        for child in self.rows.remove(&Some(parent)).unwrap_or_default() {
            self.unload(child);
        }
    }

    fn reset(&mut self, model: &TreeAdapter) {
        self.rows.clear();
        self.load(model, None);
    }

    fn rows_removed(&mut self, model: &TreeAdapter, parent: Option<EntryId>, at: u32, count: u32) {
        let gone: Vec<_> = self.rows.get_mut(&parent).unwrap().drain(at as usize..(at + count) as usize).collect();
        gone.into_iter().for_each(|entry| self.unload(entry));
        self.check(model);
    }

    fn rows_inserted(&mut self, model: &TreeAdapter, parent: Option<EntryId>, at: u32, count: u32) {
        let new: Vec<_> = (at..at + count).map(|at| model.at(parent, at)).collect();
        new.iter().for_each(|entry| self.load(model, Some(*entry)));
        self.rows.get_mut(&parent).unwrap().splice(at as usize..at as usize, new);
        self.check(model);
    }

    /// Every question it could ask is answered as it has been told.
    fn check(&self, model: &TreeAdapter) {
        for (parent, rows) in &self.rows {
            assert_eq!(model.count(*parent), rows.len() as u32, "under {parent:?}");
            for (at, entry) in rows.iter().enumerate() {
                assert_eq!(model.at(*parent, at as u32), *entry, "row {at} under {parent:?}");
            }
        }
    }
}

fn splice(parent: Option<EntryId>, at: u32, removed: u32, inserted: u32) -> Splice {
    Splice { parent, at: row(at), removed, inserted }
}

#[test]
fn a_tree_that_is_told_parent_by_parent_is_never_contradicted() {
    let shown = SyntheticCollection::new(DECLARATION).entries(60).folder_every(10).snapshot();
    let folder = |at| Some(shown.child_at(None, row(at)));
    let steps = [
        // Folders whose own rows change while rows above them move.
        SyntheticStep::SpliceEach(vec![splice(None, 0, 1, 3), splice(folder(2), 4, 3, 1), splice(folder(4), 9, 0, 6)]),
        SyntheticStep::SpliceEach(vec![splice(folder(2), 0, 7, 0), splice(None, 3, 1, 0)]),
        SyntheticStep::Splice(splice(None, 0, 7, 2)),
        SyntheticStep::Reverse,
    ];

    let mut model = TreeAdapter { shown: Arc::clone(&shown), next: None, switched: BTreeSet::new(), halfway: None };
    let mut tree = ToyTree::default();
    tree.reset(&model);
    for step in steps {
        let next = transition(document_id(0), DECLARATION, &model.shown, &step);
        model.apply(&next, &mut tree);
        assert_eq!(model.shown.generation(), next.to.generation());
    }
}

/// One folder of a collection as a flat list: the splices of other parents are
/// none of its business, and going to another folder replaces everything.
#[derive(Debug)]
struct FolderAdapter {
    shown: Arc<CollectionSnapshot>,
    folder: Option<EntryId>,
}

impl FolderAdapter {
    /// `folder` is `StoreView::current_folder` after the turn. Answers with
    /// (position, removed, added) for each `items_changed`.
    fn apply(&mut self, transition: Option<&CollectionTransition>, folder: Option<EntryId>) -> Vec<(u32, u32, u32)> {
        let before = self.shown.child_count(self.folder);
        let elsewhere = std::mem::replace(&mut self.folder, folder) != folder;
        let change = transition.map(|transition| {
            assert_eq!(transition.from, self.shown.generation());
            self.shown = Arc::clone(&transition.to);
            &transition.change
        });
        match change {
            _ if elsewhere => vec![(0, before, 0), (0, 0, self.shown.child_count(folder))],
            None | Some(CollectionChange::CellsChanged(_)) => vec![],
            Some(CollectionChange::Spliced(splices)) => splices
                .iter()
                .filter(|splice| splice.parent == folder)
                .map(|splice| (splice.at.get(), splice.removed, splice.inserted))
                .collect(),
            Some(CollectionChange::Permuted | CollectionChange::Rebuilt) => vec![(0, before, 0), (0, 0, self.shown.child_count(folder))],
        }
    }
}

#[test]
fn a_list_of_one_folder_counts_right_whatever_happens_around_it() {
    let shown = SyntheticCollection::new(DECLARATION).entries(60).folder_every(10).snapshot();
    let folder = Some(shown.child_at(None, row(2)));
    let mut list = FolderAdapter { shown, folder };
    let mut rows = list.shown.child_count(folder);
    let steps = [
        (SyntheticStep::SpliceEach(vec![splice(None, 0, 1, 3), splice(folder, 4, 3, 1)]), folder),
        (SyntheticStep::Reverse, folder),
        // It is taken away, and the store has gone to the root.
        (SyntheticStep::Splice(splice(None, 0, 8, 0)), None),
    ];
    for (step, folder) in steps {
        let next = transition(document_id(0), DECLARATION, &list.shown, &step);
        for (at, removed, added) in list.apply(Some(&next), folder) {
            assert!(at + removed <= rows);
            rows = rows - removed + added;
        }
        assert_eq!(rows, list.shown.child_count(folder), "after {step:?}");
    }
}
