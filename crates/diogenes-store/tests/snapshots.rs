//! Snapshots and transitions, as an adapter sees them. The replay below is an
//! adapter: it believes the claims and nothing else.

use std::collections::BTreeMap;

use diogenes_store::testing::{COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, SYNTHETIC_APP, SyntheticCollection, SyntheticStep, document_id, transition};
use diogenes_store::{
    CellKind, CellValue, CollectionChange, CollectionSnapshot, CollectionTransition, EntryId, PrefixSearch, SnapshotRow, Splice, StoredCellValue,
};
use diogenes_ui_model::{CollectionDeclaration, ColumnId};

static DECLARATION: &CollectionDeclaration = &SYNTHETIC_APP.collections[0];

fn row(position: u32) -> SnapshotRow {
    SnapshotRow::new(position)
}

type Shown = BTreeMap<Option<EntryId>, Vec<EntryId>>;

fn children(snapshot: &CollectionSnapshot, parent: Option<EntryId>) -> Vec<EntryId> {
    (0..snapshot.child_count(parent)).map(|at| snapshot.child_at(parent, row(at))).collect()
}

fn load(shown: &mut Shown, snapshot: &CollectionSnapshot, parent: Option<EntryId>) {
    let rows = children(snapshot, parent);
    for folder in rows.iter().filter(|entry| snapshot.is_expandable(**entry)) {
        load(shown, snapshot, Some(*folder));
    }
    shown.insert(parent, rows);
}

fn unload(shown: &mut Shown, parent: EntryId) {
    for child in shown.remove(&Some(parent)).into_iter().flatten() {
        unload(shown, child);
    }
}

fn replay(shown: &mut Shown, transition: &CollectionTransition) {
    let to = &transition.to;
    match &transition.change {
        CollectionChange::CellsChanged(_) => {}
        CollectionChange::Spliced(splices) => {
            for splice in splices {
                let at = splice.at.get();
                let new: Vec<_> = (at..at + splice.inserted).map(|at| to.child_at(splice.parent, row(at))).collect();
                let gone: Vec<_> = shown.get_mut(&splice.parent).unwrap().splice(at as usize..(at + splice.removed) as usize, new.clone()).collect();
                gone.into_iter().for_each(|entry| unload(shown, entry));
                new.into_iter().filter(|entry| to.is_expandable(*entry)).for_each(|folder| load(shown, to, Some(folder)));
            }
        }
        CollectionChange::Permuted => {
            for (parent, rows) in shown.iter_mut() {
                rows.sort_by_key(|entry| {
                    let (under, at) = to.locate(*entry).expect("the same members");
                    assert_eq!(under, *parent);
                    at
                });
            }
        }
        CollectionChange::Rebuilt => {
            shown.clear();
            load(shown, to, None);
        }
    }
}

fn whole(snapshot: &CollectionSnapshot) -> Shown {
    let mut shown = Shown::new();
    load(&mut shown, snapshot, None);
    shown
}

#[test]
fn replaying_what_is_claimed_gives_what_is_there() {
    let mut snapshot = SyntheticCollection::new(DECLARATION).entries(100).folder_every(10).snapshot();
    let mut shown = whole(&snapshot);
    assert_eq!(shown.len(), 11);
    let folder = snapshot.child_at(None, row(4));
    let splice = |parent, at, removed, inserted| SyntheticStep::Splice(Splice { parent, at: row(at), removed, inserted });

    for step in [
        splice(None, 10, 0, 5),
        splice(None, 2, 1, 0),
        splice(Some(folder), 3, 2, 4),
        SyntheticStep::Reverse,
        SyntheticStep::ChangeCells { parent: Some(folder), at: row(0), rows: 3 },
        splice(None, 0, 14, 1),
    ] {
        let next = transition(document_id(0), DECLARATION, &snapshot, &step);
        assert_eq!(next.from, snapshot.generation());
        assert!(next.to.generation() > next.from);
        replay(&mut shown, &next);
        assert_eq!(shown, whole(&next.to), "after {step:?}");
        snapshot = next.to;
    }
}

#[test]
fn every_entry_is_where_it_says_and_one_that_is_gone_is_nowhere() {
    let snapshot = SyntheticCollection::new(DECLARATION).entries(100).folder_every(10).snapshot();
    let folder = snapshot.child_at(None, row(2));
    let inside = children(&snapshot, Some(folder));
    assert_eq!(inside.len(), 9);
    for (parent, rows) in whole(&snapshot) {
        for (at, entry) in rows.into_iter().enumerate() {
            assert_eq!(snapshot.locate(entry), Some((parent, row(at as u32))));
        }
    }

    let without = transition(document_id(0), DECLARATION, &snapshot, &SyntheticStep::Splice(Splice { parent: None, at: row(2), removed: 1, inserted: 0 })).to;
    for entry in inside.into_iter().chain([folder]) {
        assert_eq!(without.locate(entry), None, "a folder takes what is in it along");
    }
    assert_eq!(without.child_count(Some(folder)), 0);
    assert!(!without.is_expandable(folder));
}

#[test]
fn changed_cells_are_the_ones_claimed() {
    let from = SyntheticCollection::new(DECLARATION).entries(50).snapshot();
    let next = transition(document_id(0), DECLARATION, &from, &SyntheticStep::ChangeCells { parent: None, at: row(10), rows: 5 });
    let CollectionChange::CellsChanged(spans) = &next.change else { panic!("{:?}", next.change) };
    let [span] = &spans[..] else { panic!("{spans:?}") };
    for at in 0..50 {
        let entry = from.child_at(None, row(at));
        assert_eq!(next.to.child_at(None, row(at)), entry);
        for column in DECLARATION.columns {
            let claimed = span.rows.contains(&row(at)) && span.columns.contains(column.id);
            let same = from.cell(entry, column.id) == next.to.cell(entry, column.id);
            assert_eq!(same, !claimed, "row {at}, {:?}", column.id);
        }
    }
}

#[test]
fn a_summary_is_the_sum_of_its_rows() {
    let snapshot = SyntheticCollection::new(DECLARATION).entries(300).folder_every(7).snapshot();
    let rows = children(&snapshot, None);
    for (first, last) in [(0, 0), (0, 1), (3, 20), (0, rows.len()), (5, 1000)] {
        let summary = snapshot.summarise(None, row(first as u32)..row(last as u32));
        let counted = &rows[first..last.min(rows.len())];
        let bytes = counted.iter().map(|entry| match snapshot.cell(*entry, COLUMN_SIZE) {
            CellValue::ByteCount(bytes) => bytes,
            CellValue::Absent => 0,
            other => panic!("{other:?}"),
        });
        assert_eq!(summary.rows, counted.len() as u64);
        assert_eq!(summary.directories, counted.iter().filter(|entry| snapshot.is_expandable(**entry)).count() as u64);
        assert_eq!(summary.bytes, Some(bytes.sum::<u64>()));
    }
}

#[test]
fn cells_have_their_declared_types_and_can_be_absent() {
    let snapshot = SyntheticCollection::new(DECLARATION).entries(97).folder_every(97).snapshot();
    let folder = snapshot.child_at(None, row(0));
    let file = snapshot.child_at(Some(folder), row(0));
    assert_eq!(snapshot.cell(folder, ColumnId("kind")), CellValue::Kind(CellKind::Directory));
    let CellValue::Text(name) = snapshot.cell(file, COLUMN_NAME) else { panic!() };
    assert_eq!(snapshot.cell(file, ColumnId("kind")), CellValue::Kind(CellKind::File { name }));
    assert!(matches!(snapshot.cell(file, COLUMN_MODIFIED), CellValue::Timestamp(_)));
    assert!(matches!(snapshot.cell(file, COLUMN_RATIO), CellValue::Ratio { .. }));

    let unknown = snapshot.child_at(Some(folder), row(95));
    assert_eq!(snapshot.cell(unknown, COLUMN_SIZE), CellValue::Absent);
    assert_eq!(snapshot.cell(file, ColumnId("no-such")), CellValue::Absent);
}

/// An icon needs it, and a definition does not have to show a column of kinds for that (0020
/// item 2).
#[test]
fn every_row_has_a_kind_whatever_the_columns_are() {
    let only_names: &CollectionDeclaration = Box::leak(Box::new(CollectionDeclaration { columns: &DECLARATION.columns[..1], ..*DECLARATION }));
    assert_eq!(only_names.columns[0].id, COLUMN_NAME);
    let snapshot = SyntheticCollection::new(only_names).entries(300).folder_every(150).snapshot();
    let folder = snapshot.child_at(None, row(0));
    assert_eq!(snapshot.kind(folder), Some(CellKind::Directory));
    let kinds: Vec<_> = children(&snapshot, Some(folder)).into_iter().map(|entry| (entry, snapshot.kind(entry).unwrap())).collect();
    assert!(kinds.iter().any(|(_, kind)| *kind == CellKind::Symlink));
    for (entry, kind) in kinds {
        if let CellKind::File { name } = kind {
            assert_eq!(snapshot.cell(entry, COLUMN_NAME), CellValue::Text(name));
        }
    }
}

#[test]
fn ratios_compare_exactly_and_one_to_nothing_is_absent() {
    let ratio = |part, whole| StoredCellValue::Ratio { part, whole };
    assert_eq!(ratio(1, 4), ratio(2, 8));
    assert_eq!(ratio(5, 0), StoredCellValue::Absent);
    assert_ne!(ratio(0, 4), StoredCellValue::Absent);
    let (near, nearer) = (ratio(u64::MAX - 2, u64::MAX - 1), ratio(u64::MAX - 1, u64::MAX));
    assert!(near.as_cell() < nearer.as_cell(), "as floating point they are the same");
    assert_eq!(StoredCellValue::Count(1).as_cell().partial_cmp(&StoredCellValue::ByteCount(1).as_cell()), None);
}

#[test]
fn a_million_rows_are_built_and_logged_in_a_line() {
    let snapshot = SyntheticCollection::new(DECLARATION).entries(1_000_000).folder_every(1_000).snapshot();
    assert_eq!(snapshot.child_count(None), 1_000);
    let last = snapshot.child_at(None, row(999));
    assert_eq!(snapshot.child_count(Some(last)), 999);
    let logged = format!("{:?}", transition(document_id(0), DECLARATION, &snapshot, &SyntheticStep::Reverse));
    assert!(logged.len() < 500, "{logged}");
}

#[test]
fn a_prefix_search_says_who_will_write_it() {
    let snapshot = SyntheticCollection::new(DECLARATION).entries(1).snapshot();
    let refused = snapshot.find_prefix(PrefixSearch { parent: None, start: row(0), wrap: true, prefix: "f" });
    assert!(refused.unwrap_err().to_string().contains("M7.D"));
}

#[test]
#[should_panic(expected = "a row is good for one snapshot only")]
fn a_row_of_another_snapshot_is_not_answered() {
    SyntheticCollection::new(DECLARATION).entries(3).snapshot().child_at(None, row(3));
}
