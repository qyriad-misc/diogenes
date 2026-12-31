//! What a person does to a list's columns: by which it can be sorted, and what of a choice of columns is remembered (0056).
//!
//! One type for all four plans, as with [`SettingDefaultPlan`](crate::SettingDefaultPlan): there is no noun of a platform in it.

use std::borrow::Cow;
use std::fmt;

use diogenes_ui_model::{CellValueType, ColumnId};

use crate::{Because, PlanLabel};

/// Whether there is a widest text among those that such a value is ordinarily written as, so that a column can be made to fit it (0067 section 1).
///
/// A name can be as long as it likes, and so can a type's; a count has as many digits as it takes. A platform's formatter says which text it is,
/// and has one exactly where this is `true`.
pub const fn has_a_widest_text(value: CellValueType) -> bool {
    match value {
        CellValueType::ByteCount | CellValueType::Timestamp | CellValueType::Ratio | CellValueType::Flag => true,
        CellValueType::Text | CellValueType::Kind | CellValueType::Count => false,
    }
}

/// By which columns a list can be sorted with a command (0056 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlannedSortOffer {
    /// Only those that are there: an order that no title explains is not offered. If the one that the list is sorted by is put
    /// away, the list goes back to its declared `default_sort`, or, if that is by the same column, to the identifying one, ascending.
    ShownColumns,
    /// Every sortable one. The menu says by which it is. The sort stays if its column is put away.
    EverySortable,
}

/// What a new view takes over from what somebody did to a list's columns (0056 section 4).
///
/// Not the sort: every document begins in its `default_sort`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlannedColumnMemory {
    /// The key it is written under; on macOS the `autosaveName`. No setting: no page shows it, the store does not know of it, no
    /// script sees it (0025 item 4.4).
    pub remembered_as: Cow<'static, str>,
    /// Whether how wide they are is part of it.
    pub widths: PlannedWidthMemory,
    /// The command that puts all of it back as planned, in this view and in what is kept.
    /// Not an `Option`: what no command can put back may not be kept.
    pub reset: PlanLabel,
    /// Why it is kept, and that much of it.
    pub because: Because,
}

/// What becomes of the width that somebody gave a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlannedWidthMemory {
    /// They end with the window, because they are measured from the font (0043).
    EndsWithTheWindow,
    /// They are written with the rest.
    Kept,
}

/// What is written, for GNOME, KDE and Windows: one text for each column, `size`, `size=120`, `-created`, `-created=150`, where `-`
/// says that it is not there. Empty: as planned.
///
/// AppKit writes its own on macOS.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptColumns {
    /// Every column that was known, hidden ones too, in the person's order. A column that is put away keeps its place, and one that
    /// a later version adds can be told from one that somebody put away.
    pub columns: Vec<KeptColumn>,
}

/// One column, as it was left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptColumn {
    /// Its wire id, which begins with no `-` and has no `=` in it.
    pub id: String,
    /// Whether it was there.
    pub is_there: bool,
    /// How wide somebody made it, where that is [kept](PlannedWidthMemory::Kept). In the platform's own unit, and never 0.
    pub width: Option<u32>,
}

/// A column of a view that begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnThere {
    /// Which.
    pub column: ColumnId,
    /// Whether it is there.
    pub is_there: bool,
    /// How wide somebody made it.
    pub width: Option<u32>,
}

/// Something in what was kept that is left out. It costs a layout and no work, so nobody is asked; it is logged, with the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptColumnProblem {
    /// This list has no such column: another version had it.
    Unknown(String),
    /// It is there more than once. The first counts.
    Twice(String),
    /// It is no column's text.
    NotReadable(String),
}

impl fmt::Display for KeptColumnProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(id) => write!(f, "this list has no column {id:?}, so it is left out"),
            Self::Twice(id) => write!(f, "the column {id:?} is there more than once, and only the first counts"),
            Self::NotReadable(text) => write!(f, "{text:?} does not describe a column, so it is left out"),
        }
    }
}

impl KeptColumn {
    fn read(text: &str) -> Option<Self> {
        let (is_there, rest) = match text.strip_prefix('-') {
            Some(rest) => (false, rest),
            None => (true, text),
        };
        let (id, width) = match rest.split_once('=') {
            Some((id, width)) => (id, Some(width.parse().ok().filter(|width| *width > 0)?)),
            None => (rest, None),
        };
        // `+120` is a number to `parse`, and nothing that is written here.
        let is_ours = !id.is_empty() && !id.starts_with('-') && !rest.contains('+');
        is_ours.then(|| Self { id: id.to_owned(), is_there, width })
    }
}

impl fmt::Display for KeptColumn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.is_there { "" } else { "-" };
        write!(f, "{mark}{}", self.id)?;
        match self.width {
            Some(width) => write!(f, "={width}"),
            None => Ok(()),
        }
    }
}

impl From<ColumnThere> for KeptColumn {
    fn from(there: ColumnThere) -> Self {
        Self { id: there.column.0.to_owned(), is_there: there.is_there, width: there.width }
    }
}

impl KeptColumns {
    /// What was written.
    pub fn read(texts: &[String]) -> (Self, Vec<KeptColumnProblem>) {
        let mut columns: Vec<KeptColumn> = Vec::new();
        let mut problems = Vec::new();
        for text in texts {
            match KeptColumn::read(text) {
                None => problems.push(KeptColumnProblem::NotReadable(text.clone())),
                Some(column) if columns.iter().any(|other| other.id == column.id) => problems.push(KeptColumnProblem::Twice(column.id)),
                Some(column) => columns.push(column),
            }
        }
        (Self { columns }, problems)
    }

    /// What is to be written.
    pub fn written(&self) -> Vec<String> {
        self.columns.iter().map(KeptColumn::to_string).collect()
    }

    /// What a view begins with. `planned` has each column with whether it is there at first, in the plan's order.
    ///
    /// A column that was not known, because a later version added it, is there or not as the plan says, and stands after the one that
    /// it follows in the plan. The identifying column is always there, whatever was written.
    pub fn against(&self, planned: &[(ColumnId, bool)], identifying: ColumnId) -> (Vec<ColumnThere>, Vec<KeptColumnProblem>) {
        let mut there: Vec<ColumnThere> = Vec::with_capacity(planned.len());
        let mut problems = Vec::new();
        for kept in &self.columns {
            let Some((column, _)) = planned.iter().find(|(column, _)| column.0 == kept.id) else {
                problems.push(KeptColumnProblem::Unknown(kept.id.clone()));
                continue;
            };
            if there.iter().any(|other| other.column == *column) {
                problems.push(KeptColumnProblem::Twice(kept.id.clone()));
                continue;
            }
            there.push(ColumnThere { column: *column, is_there: kept.is_there || *column == identifying, width: kept.width });
        }
        // In the plan's order, so the one before it has its place already.
        let mut before = None;
        for &(column, is_there) in planned {
            if !there.iter().any(|other| other.column == column) {
                let place = before.and_then(|before| there.iter().position(|other| other.column == before)).map_or(0, |place| place + 1);
                there.insert(place, ColumnThere { column, is_there: is_there || column == identifying, width: None });
            }
            before = Some(column);
        }
        (there, problems)
    }
}

/// How the name is made under which the columns of a list are remembered: a rule, so that it is the same on every platform that
/// writes [`KeptColumns`].
pub fn columns_remembered_as(collection: diogenes_ui_model::PartId) -> String {
    format!("{}-columns", collection.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: ColumnId = ColumnId("name");
    const SIZE: ColumnId = ColumnId("size");
    const MODIFIED: ColumnId = ColumnId("modified");
    const PACKED: ColumnId = ColumnId("packed-size");
    const PLANNED: &[(ColumnId, bool)] = &[(NAME, true), (SIZE, true), (MODIFIED, true), (PACKED, false)];

    fn begins_with(texts: &[&str]) -> (Vec<String>, Vec<KeptColumnProblem>) {
        let (kept, mut problems) = KeptColumns::read(&texts.iter().map(|text| (*text).to_owned()).collect::<Vec<_>>());
        let (there, more) = kept.against(PLANNED, NAME);
        problems.extend(more);
        (there.into_iter().map(|there| KeptColumn::from(there).to_string()).collect(), problems)
    }

    #[test]
    fn what_is_written_reads_the_same() {
        let texts = ["size", "size-on-disk=120", "-created", "-changed=150"].map(str::to_owned);
        let (kept, problems) = KeptColumns::read(&texts);
        assert_eq!(kept.written(), texts);
        assert_eq!(problems, []);
        assert_eq!(kept.columns[3], KeptColumn { id: "changed".to_owned(), is_there: false, width: Some(150) });
    }

    #[test]
    fn nothing_written_is_the_plan() {
        assert_eq!(begins_with(&[]), (["name", "size", "modified", "-packed-size"].map(str::to_owned).to_vec(), vec![]));
    }

    #[test]
    fn the_persons_order_and_choice_hold() {
        let left = ["name", "packed-size=90", "modified", "-size"];
        assert_eq!(begins_with(&left), (left.map(str::to_owned).to_vec(), vec![]));
    }

    #[test]
    fn a_column_that_a_later_version_added_stands_after_the_one_it_follows_in_the_plan() {
        // `modified` is new here, and follows `size`, which somebody has moved.
        assert_eq!(begins_with(&["name", "packed-size", "size"]).0, ["name", "packed-size", "size", "modified"]);
        assert_eq!(begins_with(&["name", "-size", "packed-size"]).0, ["name", "-size", "modified", "packed-size"]);
        // The first one follows none.
        assert_eq!(begins_with(&["packed-size", "size", "modified"]).0, ["name", "packed-size", "size", "modified"]);
    }

    #[test]
    fn the_column_that_says_what_a_row_is_cannot_be_kept_away() {
        assert_eq!(begins_with(&["-name", "size", "modified", "packed-size"]).0[0], "name");
    }

    #[test]
    fn what_makes_no_sense_is_left_out_and_said() {
        let (there, problems) = begins_with(&["", "-", "--size", "size=", "size=0", "size=-3", "size=+3", "size=99999999999", "size=1=2", "=7", "colour", "size=80", "-size", "ß"]);
        assert_eq!(there, ["name", "size=80", "modified", "-packed-size"]);
        let unreadable = problems.iter().filter(|problem| matches!(problem, KeptColumnProblem::NotReadable(_))).count();
        assert_eq!(unreadable, 10, "{problems:?}");
        assert!(problems.contains(&KeptColumnProblem::Twice("size".to_owned())));
        assert!(problems.contains(&KeptColumnProblem::Unknown("colour".to_owned())));
        assert!(problems.contains(&KeptColumnProblem::Unknown("ß".to_owned())));
    }
}
