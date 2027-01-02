//! Typed values, for cells, observables and the arguments of phrases. Nothing
//! here turns one into text: the platform formats it (0003 D5.5).

use std::cmp::Ordering;

use diogenes_ui_model::CellValueType;

use crate::job::JobTimestamp;

/// One value of a collection's cell, borrowed from the snapshot that holds it
/// (0003 D5.5; 0015 D4). One variant for each
/// [`CellValueType`], and `Absent`, which a cell of any type may be.
///
/// Format it with the platform's own formatters, for visible cells only.
///
/// Equality is of values and not of spellings: 1/4 equals 2/8, and a ratio to
/// a whole of 0 is `Absent`, however it was made.
#[derive(Debug, Clone, Copy)]
pub enum CellValue<'snapshot> {
    /// Text. It may be anything an archive can hold: show what
    /// [`legible_text`](crate::legible_text) makes of it.
    Text(&'snapshot str),
    /// A size in bytes.
    ByteCount(u64),
    /// An instant. An archive's zone-less time has been read in this machine's
    /// zone before it gets here. (That it is a `JobTimestamp` is fixed by no
    /// ruling.)
    Timestamp(JobTimestamp),
    /// What sort of thing it is, to be named by the platform.
    Kind(CellKind<'snapshot>),
    /// How many, as a whole number.
    Count(u64),
    /// `part` out of `whole`, to be shown as a percentage: what
    /// [`ShareReading::of`] makes of it. May exceed the whole.
    Ratio {
        /// The quantity measured.
        part: u64,
        /// What it is measured against.
        whole: u64,
    },
    /// Yes or no.
    Flag(bool),
    /// Nothing is known, or there is nothing to know. Leave the cell empty; do
    /// not show a zero.
    Absent,
}

/// What a platform needs in order to say, in its own words, what sort of file
/// something is, and to pick its icon. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellKind<'snapshot> {
    /// A folder.
    Directory,
    /// A file of this name. The type is the platform's to find from the name
    /// alone (`SHGetFileInfo` with `SHGFI_USEFILEATTRIBUTES`, `UTType`,
    /// `QMimeDatabase`, `g_content_type_guess`): there is no such file on disk.
    File {
        /// The last component of its path.
        name: &'snapshot str,
    },
    /// A symbolic link.
    Symlink,
    /// A device, a pipe or a socket.
    Special,
}

/// A [`CellValue`] that owns its text: what the store keeps, and what a message
/// carries. No ruling fixes this type; 0003 D5.5 describes the borrowed one.
#[derive(Debug, Clone)]
pub enum StoredCellValue {
    /// See [`CellValue::Text`].
    Text(String),
    /// See [`CellValue::ByteCount`].
    ByteCount(u64),
    /// See [`CellValue::Timestamp`].
    Timestamp(JobTimestamp),
    /// See [`CellValue::Kind`].
    Kind(StoredCellKind),
    /// See [`CellValue::Count`].
    Count(u64),
    /// See [`CellValue::Ratio`].
    Ratio {
        /// The quantity measured.
        part: u64,
        /// What it is measured against.
        whole: u64,
    },
    /// See [`CellValue::Flag`].
    Flag(bool),
    /// See [`CellValue::Absent`].
    Absent,
}

/// A [`CellKind`] that owns its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredCellKind {
    /// See [`CellKind::Directory`].
    Directory,
    /// See [`CellKind::File`].
    File {
        /// The last component of its path.
        name: String,
    },
    /// See [`CellKind::Symlink`].
    Symlink,
    /// See [`CellKind::Special`].
    Special,
}

impl CellValue<'_> {
    /// The type a column, fact or observable must be declared with to hold
    /// this. `None` for `Absent`, which fits any.
    pub const fn value_type(&self) -> Option<CellValueType> {
        match self {
            Self::Text(_) => Some(CellValueType::Text),
            Self::ByteCount(_) => Some(CellValueType::ByteCount),
            Self::Timestamp(_) => Some(CellValueType::Timestamp),
            Self::Kind(_) => Some(CellValueType::Kind),
            Self::Count(_) => Some(CellValueType::Count),
            Self::Ratio { .. } => Some(CellValueType::Ratio),
            Self::Flag(_) => Some(CellValueType::Flag),
            Self::Absent => None,
        }
    }

    pub(crate) const fn is_absent(&self) -> bool {
        matches!(self, Self::Absent | Self::Ratio { whole: 0, .. })
    }
}

impl PartialEq for CellValue<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp(other) == Some(Ordering::Equal)
    }
}

impl Eq for CellValue<'_> {}

/// By value, within one type; values of different types, and different kinds,
/// have no order. Ratios are cross-multiplied, so nothing is rounded
/// (0015 D4.2). Text compares by code point, which is *not* the order a column
/// `ByCollatedText` is sorted in: that is [`TextCollation`](crate::TextCollation)'s.
impl PartialOrd for CellValue<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.is_absent() || other.is_absent() {
            return (self.is_absent() && other.is_absent()).then_some(Ordering::Equal);
        }
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => Some(a.cmp(b)),
            (Self::ByteCount(a), Self::ByteCount(b)) | (Self::Count(a), Self::Count(b)) => Some(a.cmp(b)),
            (Self::Timestamp(a), Self::Timestamp(b)) => Some(a.cmp(b)),
            (Self::Kind(a), Self::Kind(b)) => (a == b).then_some(Ordering::Equal),
            (Self::Ratio { part: a, whole: a_whole }, Self::Ratio { part: b, whole: b_whole }) => {
                Some((u128::from(*a) * u128::from(*b_whole)).cmp(&(u128::from(*b) * u128::from(*a_whole))))
            }
            (Self::Flag(a), Self::Flag(b)) => Some(a.cmp(b)),
            _ => None,
        }
    }
}

impl StoredCellValue {
    /// The same value, borrowed.
    pub fn as_cell(&self) -> CellValue<'_> {
        match self {
            Self::Text(text) => CellValue::Text(text),
            Self::ByteCount(bytes) => CellValue::ByteCount(*bytes),
            Self::Timestamp(instant) => CellValue::Timestamp(*instant),
            Self::Kind(kind) => CellValue::Kind(match kind {
                StoredCellKind::Directory => CellKind::Directory,
                StoredCellKind::File { name } => CellKind::File { name },
                StoredCellKind::Symlink => CellKind::Symlink,
                StoredCellKind::Special => CellKind::Special,
            }),
            Self::Count(count) => CellValue::Count(*count),
            Self::Ratio { part, whole } => CellValue::Ratio { part: *part, whole: *whole },
            Self::Flag(flag) => CellValue::Flag(*flag),
            Self::Absent => CellValue::Absent,
        }
    }
}

impl PartialEq for StoredCellValue {
    fn eq(&self, other: &Self) -> bool {
        self.as_cell() == other.as_cell()
    }
}

impl Eq for StoredCellValue {}

/// A percentage as it is to be written. How many decimals it has is part of what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharePercent {
    /// No decimal: 33 is "33%".
    Whole(u128),
    /// One decimal, always written: 996 is "99.6%".
    Tenths(u128),
}

/// What a [`CellValue::Ratio`] reads as. It never reads as 0 % or 100 % unless it is exactly that
/// (0055).
///
/// A realiser writes the number with exactly its decimals, as a percentage in the user's locale, with
/// "<" or ">" directly before the whole of it. It does no arithmetic of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareReading {
    /// This, rounded to the nearest if need be: "33%", "0.5%".
    Is(SharePercent),
    /// Something, but less than this: "<0.1%".
    Below(SharePercent),
    /// More than this, by less than can be written: ">99.9%", ">100%".
    Above(SharePercent),
}

impl ShareReading {
    /// `None`: there is no whole to be a part of, so nothing is known (0015 D4.2).
    pub fn of(part: u64, whole: u64) -> Option<Self> {
        // An archive may say anything, and a hundred times that does not fit into a `u64`.
        let (part, whole) = (u128::from(part), u128::from(whole));
        if whole == 0 {
            return None;
        }
        let nearest = |steps: u128| (part * steps + whole / 2) / whole;

        let percent = nearest(100);
        let is_exact = part * 100 == percent * whole;
        if is_exact || !matches!(percent, 0 | 100) {
            return Some(Self::Is(SharePercent::Whole(percent)));
        }
        Some(match nearest(1000) {
            0 => Self::Below(SharePercent::Tenths(1)),
            1000 if part < whole => Self::Above(SharePercent::Tenths(999)),
            1000 => Self::Above(SharePercent::Whole(100)),
            tenths => Self::Is(SharePercent::Tenths(tenths)),
        })
    }

    /// The number to write, and what stands directly before it: "<", ">" or nothing.
    pub const fn sign_and_percent(self) -> (&'static str, SharePercent) {
        match self {
            Self::Is(percent) => ("", percent),
            Self::Below(percent) => ("<", percent),
            Self::Above(percent) => (">", percent),
        }
    }
}

impl SharePercent {
    /// For a formatter: 99.6, and the 1 decimal to write it with. It is rounded already. Above 2^53
    /// it is the nearest that an `f64` can be.
    pub fn number_and_decimals(self) -> (f64, u8) {
        match self {
            Self::Whole(percent) => (percent as f64, 0),
            Self::Tenths(tenths) => (tenths as f64 / 10.0, 1),
        }
    }
}

/// The values that fill the `{names}` in a phrase or a message (0002 D8.1;
/// 0015 D2.5). No ruling fixes this shape.
///
/// A value, never a sentence: `"{document} is locked."` takes a name. Words that
/// arrive at run time are shown beside a message, not inside one. Each platform
/// formats a value its own way, so a size is given as a `ByteCount` and not as
/// text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhraseArguments(Vec<(&'static str, StoredCellValue)>);

impl PhraseArguments {
    /// For wording without arguments.
    pub const NONE: Self = Self(Vec::new());

    /// These, and `value` for `{name}`; it replaces an earlier one.
    #[must_use]
    pub fn with(mut self, name: &'static str, value: StoredCellValue) -> Self {
        self.0.retain(|(known, _)| *known != name);
        self.0.push((name, value));
        self
    }

    /// What `{name}` stands for. `None`: the wording asks for something nobody
    /// supplied; show the name in its braces, so that it is noticed.
    pub fn get(&self, name: &str) -> Option<&StoredCellValue> {
        self.0.iter().find(|(known, _)| *known == name).map(|(_, value)| value)
    }
}
