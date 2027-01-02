//! What Qt is answered.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use diogenes_kde_toolkit::{KdeCellValue, KdeItemModelSource, KdeRowId, KdeRowPlace, qt};
use diogenes_plan::kde::{KdeColumnPlan, KdePartlyShownPlan};
use diogenes_plan::{PlanArgument, PlanMessage, render_label, render_message};
use diogenes_store::{CellKind, CellValue, CollectionSnapshot, EntryId, ShownPart, SnapshotRow, SpelledText, Splice, fit_for_a_tooltip, spelled_text};
use diogenes_ui_model::{CollectionDeclaration, ColumnAlignment, ColumnId, MessageDeclaration, PhraseDeclaration};

use super::KdeCellFormat;
use super::columns::KdeColumnsThere;
use super::spelled::KdeSpelledNameWords;
use crate::wording::fill;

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
    /// Every planned one, there or not.
    columns: Vec<KdeShownColumn>,
    there: Rc<KdeColumnsThere>,
    format: KdeCellFormat,
    remarks: KdeRowRemarks,
    /// See [`all_alike_while`](Self::all_alike_while).
    are_alike: Cell<bool>,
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

/// How a row says that the archive says two things about it: a `KdeRowInDoubtPlan`.
#[derive(Debug)]
pub(super) struct KdeRowInDoubt {
    pub(super) emblem: String,
    pub(super) description: KdeRowSentence,
}

/// One of the things that a row says of itself.
#[derive(Debug, Clone)]
pub(super) struct KdeRowSentence {
    says: String,
    /// It ends with a full stop already, or another sign.
    is_closed: bool,
}

impl KdeRowSentence {
    pub(super) fn of(message: &PlanMessage, messages: &[MessageDeclaration]) -> Self {
        Self { says: render_message(message, messages), is_closed: message.shows_final_full_stop }
    }
}

/// Whom a row tells what it has to say of itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KdeToldTo {
    /// In a tool tip, a line each.
    TheEye,
    /// By a screen reader, one after the other.
    TheEar,
}

/// What a row can say of itself beside what is in its cells.
#[derive(Debug)]
pub(super) struct KdeRowRemarks {
    pub(super) in_doubt: KdeRowInDoubt,
    pub(super) spelled_name: KdeSpelledNameWords,
    /// `None`: there is no search here, or nothing that has anything in it.
    pub(super) partly_shown: Option<KdeRowPartlyShown>,
}

/// How the row of a folder says that a search hides some of its files: a `KdePartlyShownPlan`.
#[derive(Debug)]
pub(super) struct KdeRowPartlyShown {
    /// The sentence, with "{files}" and "{total}" still in it.
    text: KdeRowSentence,
    /// The same of a folder with one file.
    text_of_one: KdeRowSentence,
    /// The column in whose cell the files are that are not shown, and the cell's text with "{more_files}" still in it.
    in_a_cell: Option<(ColumnId, String)>,
}

impl KdeRowPartlyShown {
    pub(super) fn of(plan: &KdePartlyShownPlan, messages: &[MessageDeclaration]) -> Self {
        Self {
            text: KdeRowSentence::of(&plan.text, messages),
            text_of_one: KdeRowSentence::of(&plan.text_of_one, messages),
            in_a_cell: plan.in_a_cell.as_ref().map(|cell| (cell.column, render_message(&cell.text, messages))),
        }
    }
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
        there: Rc<KdeColumnsThere>,
        phrases: &[PhraseDeclaration],
        format: KdeCellFormat,
        remarks: KdeRowRemarks,
    ) -> Self {
        let columns = columns.iter().map(|planned| KdeShownColumn {
            column: planned.column,
            title: render_label(&planned.title, phrases),
            alignment: declaration.columns.iter().find(|declared| declared.id == planned.column).map_or(ColumnAlignment::Leading, |declared| declared.alignment),
            shows_icon: planned.shows_icon,
        });
        Self {
            columns: columns.collect(),
            there,
            format,
            remarks,
            are_alike: Cell::new(false),
            state: RefCell::new(KdeRowsState { shown, step: None }),
        }
    }

    /// How it writes values.
    pub(super) fn format(&self) -> &KdeCellFormat {
        &self.format
    }

    /// Whatever asks for an icon meanwhile gets the same one for every row. For who only wants to know how wide a row is: all icons are as wide, and to
    /// find out which it is takes twice as long as to measure the name (`docs/research/kde-idiom-rules.md`).
    pub(super) fn all_alike_while<R>(&self, measure: impl FnOnce() -> R) -> R {
        self.are_alike.set(true);
        let measured = measure();
        self.are_alike.set(false);
        measured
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

    /// The picture of what sort of thing it is, by its name if it is a file. Always one,
    /// or the name would stand where the pictures of the others are.
    fn icon(&self, kind: Option<CellKind<'_>>, is_in_doubt: bool) -> KdeCellValue {
        let (name, otherwise) = kind.map_or_else(|| self.format.icon_of_anything(), |kind| self.format.icon_of(kind));
        match is_in_doubt {
            true => KdeCellValue::ThemeIconUnder { name, otherwise, emblem: self.remarks.in_doubt.emblem.clone() },
            false => KdeCellValue::ThemeIconOr { name, otherwise },
        }
    }

    /// "1 of 2 files", of a folder that a search shows with some of its files hidden.
    fn how_much_is_shown(&self, entry: EntryId) -> Option<KdeRowSentence> {
        let partly_shown = self.remarks.partly_shown.as_ref()?;
        let part = self.shown_part_of(entry)?;
        let KdeRowSentence { says, is_closed } = if part.of == 1 { &partly_shown.text_of_one } else { &partly_shown.text };
        Some(KdeRowSentence { says: self.fill_with(part, says), is_closed: *is_closed })
    }

    /// "+1", of the same folder: what whoever takes it gets and does not see. In this column, if that is the one which says it.
    fn what_comes_along(&self, entry: EntryId, column: ColumnId) -> Option<String> {
        let (_, text) = self.remarks.partly_shown.as_ref()?.in_a_cell.as_ref().filter(|(says_it, _)| *says_it == column)?;
        Some(self.fill_with(self.shown_part_of(entry)?, text))
    }

    fn shown_part_of(&self, entry: EntryId) -> Option<ShownPart> {
        self.state.borrow().describing(entry).shown_part_of(entry)
    }

    fn fill_with(&self, part: ShownPart, text: &str) -> String {
        how_much_is_shown(part, text, |files| self.format.count(files), |files| self.format.count_added(files))
    }

    fn text(&self, entry: EntryId, column: ColumnId) -> String {
        self.what_comes_along(entry, column).unwrap_or_else(|| self.format.text(self.state.borrow().describing(entry).cell(entry, column)))
    }

    /// What to say of what is hidden in the name of `entry`, which stands in `column`. `None`: nothing is.
    fn of_what_is_hidden<R>(&self, entry: EntryId, column: ColumnId, say: impl FnOnce(&SpelledText<'_>) -> R) -> Option<R> {
        match self.state.borrow().describing(entry).cell(entry, column) {
            CellValue::Text(name) => spelled_text(name).as_ref().map(say),
            _ => None,
        }
    }

    /// What a row says of itself beside its cells, `column` being that of the cell. The doubt first and what is hidden in the name next, which are
    /// about the thing itself, and only in the cell that says which row it is; how much is shown goes with the search.
    fn says_besides(&self, entry: EntryId, column: &KdeShownColumn, to: KdeToldTo) -> KdeCellValue {
        let doubt = (column.shows_icon && self.state.borrow().describing(entry).is_in_doubt(entry)).then(|| self.remarks.in_doubt.description.clone());
        let hidden = column.shows_icon.then(|| {
            self.of_what_is_hidden(entry, column.column, |spelled| match to {
                KdeToldTo::TheEye => Some(fit_for_a_tooltip(&spelled.to_string()).into_owned()),
                // Else it is the name already.
                KdeToldTo::TheEar => (!spelled.nothing_is_seen()).then(|| self.remarks.spelled_name.spoken(spelled, &self.format)),
            })
        });
        let hidden = hidden.flatten().flatten().map(|says| KdeRowSentence { says, is_closed: false });
        let how_much = self.how_much_is_shown(entry);

        let mut told = String::new();
        let mut is_closed = true;
        for sentence in [doubt, hidden, how_much].into_iter().flatten() {
            if !told.is_empty() {
                told.push_str(match to {
                    KdeToldTo::TheEye => "\n",
                    KdeToldTo::TheEar if is_closed => " ",
                    KdeToldTo::TheEar => ". ",
                });
            }
            told.push_str(&sentence.says);
            is_closed = sentence.is_closed;
        }
        if told.is_empty() { KdeCellValue::Unset } else { KdeCellValue::Text(told) }
    }

    /// By the number that Qt knows it by now.
    fn column(&self, number: usize) -> Option<&KdeShownColumn> {
        self.columns.get(self.there.planned(number)?)
    }
}

/// Of the Icon Naming Specification, so every theme has it.
const FOR_ANY_ROW: &str = "text-x-generic";

const TRAILING: i32 = (qt::QT_ALIGNMENTFLAG_ALIGNRIGHT | qt::QT_ALIGNMENTFLAG_ALIGNVCENTER) as i32;

impl KdeItemModelSource for KdeCollectionRows {
    fn row_count(&self, parent: KdeRowId) -> usize {
        self.state.borrow().count(entry_of(parent)) as usize
    }

    fn column_count(&self) -> usize {
        self.there.count()
    }

    fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
        Some(row_id(Some(self.state.borrow().at(entry_of(parent), u32::try_from(row).ok()?)?)))
    }

    fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
        let (parent, row) = self.state.borrow().locate(entry_of(row)?)?;
        Some(KdeRowPlace { parent: row_id(parent), row: row as usize })
    }

    fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
        let (Some(entry), Some(column)) = (entry_of(row), self.column(column)) else { return KdeCellValue::Unset };
        match role {
            qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(self.text(entry, column.column)),
            qt::QT_ITEMDATAROLE_DECORATIONROLE if column.shows_icon && self.are_alike.get() => KdeCellValue::ThemeIcon(FOR_ANY_ROW.to_owned()),
            qt::QT_ITEMDATAROLE_DECORATIONROLE if column.shows_icon => {
                let state = self.state.borrow();
                let snapshot = state.describing(entry);
                self.icon(snapshot.kind(entry), snapshot.is_in_doubt(entry))
            }
            // How much is shown, wherever on the row the pointer is: the cell has only a number, or its column may not be there.
            qt::QT_ITEMDATAROLE_TOOLTIPROLE => self.says_besides(entry, column, KdeToldTo::TheEye),
            // Once for the row, in the cell that says which it is.
            qt::QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE if column.shows_icon => self.says_besides(entry, column, KdeToldTo::TheEar),
            // The cell shows none at all, and a screen reader would say nothing. Without an answer it says what the cell shows.
            qt::QT_ITEMDATAROLE_ACCESSIBLETEXTROLE if column.shows_icon => {
                let only_hidden = self.of_what_is_hidden(entry, column.column, |spelled| spelled.nothing_is_seen().then(|| self.remarks.spelled_name.parts(spelled, &self.format)));
                only_hidden.flatten().map_or(KdeCellValue::Unset, KdeCellValue::Text)
            }
            // In place of the short form that is seen there, which is a number without a word.
            qt::QT_ITEMDATAROLE_ACCESSIBLETEXTROLE if self.what_comes_along(entry, column.column).is_some() => {
                self.how_much_is_shown(entry).map_or(KdeCellValue::Unset, |sentence| KdeCellValue::Text(sentence.says))
            }
            qt::QT_ITEMDATAROLE_TEXTALIGNMENTROLE if column.alignment == ColumnAlignment::Trailing => KdeCellValue::Integer(TRAILING),
            _ => KdeCellValue::Unset,
        }
    }

    fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
        match (role, self.column(column)) {
            (qt::QT_ITEMDATAROLE_DISPLAYROLE, Some(column)) => KdeCellValue::Text(column.title.clone()),
            _ => KdeCellValue::Unset,
        }
    }
}

/// A number that is added has its sign: `count_added`.
fn how_much_is_shown(ShownPart { files, of }: ShownPart, text: &str, count: impl Fn(u32) -> String, count_added: impl Fn(u32) -> String) -> String {
    fill(text, |argument| match argument {
        PlanArgument::Files => Some(count(files)),
        PlanArgument::Total => Some(count(of)),
        // There is no such part of which all is shown.
        PlanArgument::MoreFiles => Some(count_added(of - files)),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0065 section 4.
    #[test]
    fn whatever_is_said_of_a_folder_shown_in_part_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        for slot in [Slot::FOLDER_SHOWN_IN_PART, Slot::KDE_FILES_NOT_SHOWN] {
            let says = how_much_is_shown(ShownPart { files: 1, of: 13 }, &slot.text_with_all(), |files| files.to_string(), |files| format!("+{files}"));
            crate::wording::in_slots::assert_filled(&slot, &says);
        }
    }
}
