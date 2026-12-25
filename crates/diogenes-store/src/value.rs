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
    /// `part` out of `whole`, to be shown as a percentage. May exceed the whole.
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

/// The values that fill the `{names}` in a phrase or a message (0002 D8.1;
/// 0015 D2.5). No ruling fixes this shape.
///
/// A value, never a sentence: `"{archive} is locked."` takes a name. Words that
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
