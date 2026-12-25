//! What Qt is answered.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use diogenes_kde_toolkit::{KdeCellValue, KdeItemModelSource, KdeRowId, KdeRowPlace, qt};
use diogenes_plan::kde::KdeColumnPlan;
use diogenes_plan::render_label;
use diogenes_store::{CellKind, CellValue, CollectionSnapshot, EntryId, SnapshotRow, Splice};
use diogenes_ui_model::{CellValueType, CollectionDeclaration, ColumnAlignment, ColumnId, PhraseDeclaration};

use super::KdeCellFormat;

/// `internalId` = entry id + 1, so that 0 is the root (0004 D5.2).
pub(super) fn row_id(entry: Option<EntryId>) -> KdeRowId {
    entry.map_or(KdeRowId::ROOT, |entry| KdeRowId(entry.get() as usize + 1))
}

/// Back again; `None` is the root.
pub(super) fn entry_of(row: KdeRowId) -> Option<EntryId> {
    let number = row.0.checked_sub(1)?;
    Some(EntryId::new(u32::try_from(number).expect("Qt hands back only ids that `row_id` made")))
}

/// The model's rows, answered from the snapshot that is shown (0003 D5.2).
#[derive(Debug)]
pub(super) struct KdeCollectionRows {
    columns: Vec<KdeShownColumn>,
    /// The declared column that says what sort of thing an entry is, if there is one.
    kind: Option<ColumnId>,
    format: KdeCellFormat,
    /// Never borrowed across a call into the toolkit, which asks back.
    state: RefCell<KdeRowsState>,
}

/// One column, as Qt asks about it.
#[derive(Debug)]
struct KdeShownColumn {
    column: ColumnId,
    title: String,
    alignment: ColumnAlignment,
    shows_icon: bool,
}

#[derive(Debug)]
struct KdeRowsState {
    shown: Arc<CollectionSnapshot>,
    step: Option<KdeStep>,
}

/// On the way from `shown` to `next`, one parent at a time.
#[derive(Debug)]
struct KdeStep {
    next: Arc<CollectionSnapshot>,
    /// The parents already answered from `next`.
    switched: BTreeSet<Option<EntryId>>,
    /// Its `removed` rows are out, and its `inserted` not yet in: a state that is in
    /// neither snapshot.
    halfway: Option<Splice>,
}

impl KdeRowsState {
    /// The snapshot that says what is below this parent now, and whether the parent
    /// is halfway through its splice.
    fn below(&self, parent: Option<EntryId>) -> (&CollectionSnapshot, Option<Splice>) {
        match &self.step {
            None => (&self.shown, None),
            // A folder that `next` alone has was brought by a splice above it.
            Some(step) if step.switched.contains(&parent) || parent.is_some_and(|parent| self.shown.locate(parent).is_none()) => (&step.next, None),
            Some(step) => (&self.shown, step.halfway.filter(|splice| splice.parent == parent)),
        }
    }

    fn count(&self, parent: Option<EntryId>) -> u32 {
        let (snapshot, halfway) = self.below(parent);
        snapshot.child_count(parent) - halfway.map_or(0, |splice| splice.removed)
    }

    fn at(&self, parent: Option<EntryId>, row: u32) -> Option<EntryId> {
        let (snapshot, halfway) = self.below(parent);
        let further = halfway.filter(|splice| row >= splice.at.get()).map_or(0, |splice| splice.removed);
        let row = row.checked_add(further).filter(|&row| row < snapshot.child_count(parent))?;
        Some(snapshot.child_at(parent, SnapshotRow::new(row)))
    }

    fn locate(&self, entry: EntryId) -> Option<(Option<EntryId>, u32)> {
        if let Some(step) = &self.step
            && let Some((parent, row)) = step.next.locate(entry)
            && std::ptr::eq(self.below(parent).0, &*step.next)
        {
            return Some((parent, row.get()));
        }

        let (parent, row) = self.shown.locate(entry)?;
        let (snapshot, halfway) = self.below(parent);
        if !std::ptr::eq(snapshot, &*self.shown) {
            return None; // Its parent has been told of the next snapshot, and there it is not.
        }
        match halfway {
            Some(splice) if row.get() >= splice.at.get() => Some((parent, (row.get() - splice.at.get()).checked_sub(splice.removed)? + splice.at.get())),
            _ => Some((parent, row.get())),
        }
    }

    /// The one that has the entry's values: the newer, if it has the entry at all.
    fn describing(&self, entry: EntryId) -> &CollectionSnapshot {
        match &self.step {
            Some(step) if step.next.locate(entry).is_some() => &step.next,
            _ => &self.shown,
        }
    }
}

impl KdeCollectionRows {
    /// Begins with `shown`.
    pub(super) fn new(
        shown: Arc<CollectionSnapshot>,
        declaration: &'static CollectionDeclaration,
        columns: &[KdeColumnPlan],
        phrases: &[PhraseDeclaration],
        format: KdeCellFormat,
    ) -> Self {
        let columns = columns.iter().map(|planned| KdeShownColumn {
            column: planned.column,
            title: render_label(&planned.title, phrases),
            alignment: declaration.columns.iter().find(|declared| declared.id == planned.column).map_or(ColumnAlignment::Leading, |declared| declared.alignment),
            shows_icon: planned.shows_icon,
        });
        Self {
            columns: columns.collect(),
            kind: declaration.columns.iter().find(|column| column.value == CellValueType::Kind).map(|column| column.id),
            format,
            state: RefCell::new(KdeRowsState { shown, step: None }),
        }
    }

    /// The snapshot that is shown.
    pub(super) fn shown(&self) -> Arc<CollectionSnapshot> {
        Arc::clone(&self.state.borrow().shown)
    }

    // The four below are what the adapter does inside a change of the model, and
    // nothing else changes an answer.

    /// Everything is answered from `next` from now on.
    pub(super) fn show(&self, next: Arc<CollectionSnapshot>) {
        *self.state.borrow_mut() = KdeRowsState { shown: next, step: None };
    }

    /// Splices are going to be told. Until each is, nothing changes.
    pub(super) fn begin_splices(&self, next: Arc<CollectionSnapshot>) {
        self.state.borrow_mut().step = Some(KdeStep { next, switched: BTreeSet::new(), halfway: None });
    }

    /// The rows this splice removes are gone.
    pub(super) fn take_out(&self, splice: Splice) {
        self.with_step(|step| step.halfway = Some(splice));
    }

    /// The parent of this splice is as in the next snapshot.
    pub(super) fn switch(&self, splice: Splice) {
        self.with_step(|step| {
            step.halfway = None;
            step.switched.insert(splice.parent);
        });
    }

    fn with_step(&self, change: impl FnOnce(&mut KdeStep)) {
        change(self.state.borrow_mut().step.as_mut().expect("the adapter began the splices"));
    }

    /// Without a declared column that says so, a folder is what can be gone into, and
    /// the rest are taken for files, each by its name. In a flat list nothing can be
    /// gone into, so a folder or a link there has a file's icon.
    fn icon(&self, snapshot: &CollectionSnapshot, entry: EntryId, named_by: ColumnId) -> KdeCellValue {
        let kind = match (self.kind.map(|kind| snapshot.cell(entry, kind)), snapshot.cell(entry, named_by)) {
            (Some(CellValue::Kind(kind)), _) => kind,
            _ if snapshot.is_expandable(entry) => CellKind::Directory,
            (_, CellValue::Text(name)) => CellKind::File { name },
            _ => CellKind::File { name: "" },
        };
        match self.format.type_of(kind) {
            Some(found) => KdeCellValue::ThemeIconOr { name: found.icon, otherwise: found.generic_icon },
            None => KdeCellValue::Unset,
        }
    }
}

const TRAILING: i32 = (qt::QT_ALIGNMENTFLAG_ALIGNRIGHT | qt::QT_ALIGNMENTFLAG_ALIGNVCENTER) as i32;

impl KdeItemModelSource for KdeCollectionRows {
    fn row_count(&self, parent: KdeRowId) -> usize {
        self.state.borrow().count(entry_of(parent)) as usize
    }

    fn column_count(&self) -> usize {
        self.columns.len()
    }

    fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
        Some(row_id(Some(self.state.borrow().at(entry_of(parent), u32::try_from(row).ok()?)?)))
    }

    fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
        let (parent, row) = self.state.borrow().locate(entry_of(row)?)?;
        Some(KdeRowPlace { parent: row_id(parent), row: row as usize })
    }

    fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
        let (Some(entry), Some(column)) = (entry_of(row), self.columns.get(column)) else { return KdeCellValue::Unset };
        match role {
            qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(self.format.text(self.state.borrow().describing(entry).cell(entry, column.column))),
            qt::QT_ITEMDATAROLE_DECORATIONROLE if column.shows_icon => self.icon(self.state.borrow().describing(entry), entry, column.column),
            qt::QT_ITEMDATAROLE_TEXTALIGNMENTROLE if column.alignment == ColumnAlignment::Trailing => KdeCellValue::Integer(TRAILING),
            _ => KdeCellValue::Unset,
        }
    }

    fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
        match (role, self.columns.get(column)) {
            (qt::QT_ITEMDATAROLE_DISPLAYROLE, Some(column)) => KdeCellValue::Text(column.title.clone()),
            _ => KdeCellValue::Unset,
        }
    }
}
