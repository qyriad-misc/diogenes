//! Collections of items, and sheets of facts.

use diogenes_ui_hints::{CollectionShape, ColumnStanding};

use crate::{CollectionId, ColumnId, FactId, FactSheetId, NounPhrase, PhraseKey, PlatformSet};

/// Many items of one sort that a document holds, to be browsed, sorted,
/// narrowed and selected: the entries of an archive (0002 D1).
///
/// It says what an item *has*, not how the items are laid out; whether they
/// become a table, an outline or a folder at a time is each plan's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectionDeclaration {
    /// Which collection this is.
    pub id: CollectionId,
    /// What a user calls one item, and several: "file". Used in counts, in
    /// status text and in the title of a menu about items.
    pub item: NounPhrase,
    /// Whether items may contain items.
    pub shape: CollectionShape,
    /// What is known about each item, in reading order. Exactly one column is
    /// [`Identifying`](ColumnStanding::Identifying).
    pub columns: &'static [ColumnDeclaration],
    /// The order items are in before the user has chosen one.
    pub default_sort: (ColumnId, SortDirection),
    /// Where the collection exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl CollectionDeclaration {
    /// A flat collection of which nothing else is stated: the item's noun, the
    /// columns and the column to sort by must be.
    pub const fn new(id: CollectionId) -> Self {
        Self {
            id,
            item: NounPhrase::UNSTATED,
            shape: CollectionShape::Flat,
            columns: &[],
            default_sort: (ColumnId::UNSTATED, SortDirection::Ascending),
            offered_on: PlatformSet::ALL,
        }
    }

    /// May items contain items?
    ///
    /// For the store, which puts an archive's entries into folders if they may and
    /// side by side if not, and may not name the hint this is read from (as with
    /// [`OperationDeclaration::is_destructive`](crate::OperationDeclaration::is_destructive);
    /// 0017 item 3). Not for a realiser: its plan says how the collection is shown.
    pub const fn is_hierarchical(&self) -> bool {
        matches!(self.shape, CollectionShape::Hierarchical)
    }
}

/// One thing that is known about every item of a collection (0002 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnDeclaration {
    /// Which column this is, among its collection's.
    pub id: ColumnId,
    /// What the user reads above it.
    pub title: PhraseKey,
    /// What kind of value it holds. The platform formats it.
    pub value: CellValueType,
    /// Which edge its values line up on.
    pub alignment: ColumnAlignment,
    /// Whether, and by what, the collection can be sorted on it.
    pub sort: ColumnSort,
    /// Does adding up its values mean something? A size does, a date does not.
    /// What a selection summary may total.
    pub summable: bool,
    /// How much it matters to someone looking at the collection.
    pub standing: ColumnStanding,
    /// Where the column exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ColumnDeclaration {
    /// A column of text, sorted as people sort words and shown by default. Its
    /// title must be stated.
    pub const fn new(id: ColumnId) -> Self {
        Self {
            id,
            title: PhraseKey::UNSTATED,
            value: CellValueType::Text,
            alignment: ColumnAlignment::Leading,
            sort: ColumnSort::ByCollatedText,
            summable: false,
            standing: ColumnStanding::ShownByDefault,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// What kind of value a cell or a fact holds.
///
/// The value stays typed all the way to the platform, which formats it as its
/// own file manager would; nothing central turns a size into "4.2 MB"
/// (0003 D5.5). The store's `CellValue` has one variant for each of these, and
/// one for "absent", which any of them may be.
///
/// The first four are those 0003 D5.5 lists; the last three are 0015 D4's. A
/// member is here because platforms *present* such a value in their own way
/// (which edge, which unit, which word), and not to choose a format: there is
/// deliberately none for "text in a fixed-width font" or "two decimals".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellValueType {
    /// Text to be shown as it is.
    Text,
    /// A size in bytes.
    ByteCount,
    /// A moment in time.
    Timestamp,
    /// What sort of file it is, which the platform puts in its own words.
    Kind,
    /// How many of something there are, as a whole number: digits grouped as
    /// the user's locale groups them. The title or label says of what ("Files"),
    /// so this is not the "12 items" some file managers show in place of a
    /// folder's size; that is theirs to make from the item's noun.
    Count,
    /// How large one quantity is as a part of another: shown as a percentage,
    /// written as the user's locale writes one. A quarter is 25 %; more than the
    /// whole is possible, since compressing can enlarge. Which quantity is
    /// divided by which is for the title or label to make plain: archivers
    /// disagree about "ratio".
    ///
    /// It never reads as 0 % or 100 % unless it is exactly that. It is a whole
    /// percentage, rounded to the nearest. Where that would be 0 or 100 and is not
    /// exact, it has one decimal: "0.5%", "99.6%", "100.4%". Where the decimal
    /// would not help either, it says on which side it lies: "<0.1%", ">99.9%",
    /// ">100%". `ShareReading::of` in `diogenes-store` decides this; nobody else
    /// rounds (0055).
    Ratio,
    /// Yes or no, in the platform's own words or as the mark it uses for them.
    /// Also what an [`Observable<bool>`](crate::Observable) is declared as.
    Flag,
}

/// Which edge a column's values line up on (0002 D1, from 0005).
///
/// Leading and trailing, not left and right: the platform mirrors both for a
/// right-to-left locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnAlignment {
    /// Where reading starts. For text.
    Leading,
    /// Where reading ends. For quantities, so that magnitudes line up.
    Trailing,
}

/// Whether, and by what, a collection can be sorted on a column (0002 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnSort {
    /// Sorting on it would mean nothing.
    NotSortable,
    /// By the value itself: sizes by size, times by time.
    ByValue,
    /// By the text, in the order people of the user's locale expect and not by
    /// code point.
    ByCollatedText,
}

/// Which end of an order comes first.
///
/// Named by 0002 D1 (`default_sort`) without a listing; two members are all it
/// can mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
pub enum SortDirection {
    /// Smallest, earliest or alphabetically first at the top.
    Ascending,
    /// Largest, latest or alphabetically last at the top.
    Descending,
}

/// A set of labelled facts that belong together, in reading order: what a
/// properties window or an information panel shows (0002 D1).
///
/// Declared once and shown by any [`DetailPart`](crate::DetailPart), so that
/// the two never drift apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactSheetDeclaration {
    /// Which sheet this is.
    pub id: FactSheetId,
    /// Its facts, in reading order.
    pub facts: &'static [FactDeclaration],
    /// Where the sheet exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl FactSheetDeclaration {
    /// A sheet with no facts on it yet.
    pub const fn new(id: FactSheetId) -> Self {
        Self { id, facts: &[], offered_on: PlatformSet::ALL }
    }
}

/// One labelled fact. Its value is small run-time state (0003); a fact whose
/// value is absent is not shown, so a sheet may list facts that not every
/// document has (0002 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactDeclaration {
    /// Which fact this is, among its sheet's.
    pub id: FactId,
    /// What the user reads beside the value.
    pub label: PhraseKey,
    /// What kind of value it has. The platform formats it.
    pub value: CellValueType,
    /// Where the fact exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
    /// The fact that this one says again in another form, for whom that one does not say enough, as a name is spelled out in which
    /// something is hidden. So it says what that one does not, and a platform that cuts that one where there is little room does not cut this one.
    pub another_form_of: Option<FactId>,
}

impl FactDeclaration {
    /// A fact whose value is text. Its label must be stated.
    pub const fn new(id: FactId) -> Self {
        Self { id, label: PhraseKey::UNSTATED, value: CellValueType::Text, offered_on: PlatformSet::ALL, another_form_of: None }
    }
}
