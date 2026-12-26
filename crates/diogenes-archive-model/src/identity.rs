//! Which archive, which listing of it, and which entry of that listing
//! (0007 D5).

use diogenes_job_model::JobTimestamp;
use serde::{Deserialize, Serialize};

use crate::{ArchiveOpenOptions, ArchiveReported, BackendBuildIdentity, BackendId, EntryChecksum, EntryMetadata, EntryNameUnits};

/// Enough about an archive file to notice that it is not the one that was
/// listed (0008 §3; placed here by 0012 C1). A worker that finds a different
/// archive fails with `ArchiveChangedSinceListed`, never guesses.
///
/// 0008 states the contents, "size + mtime + (for zip) central-directory
/// offset/len", and not the fields. `modified` is also where a platform shell
/// learns a rewritten archive's new time without asking the disk (0008 A7).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobArchiveFingerprint {
    pub size: u64,
    /// `None` if the file system would not say.
    pub modified: Option<JobTimestamp>,
    /// `None` for anything but a zip.
    pub zip_central_directory: Option<JobArchiveCentralDirectory>,
}

/// Where a zip keeps its directory: it moves when almost anything changes, and
/// costs nothing extra to know. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobArchiveCentralDirectory {
    pub offset: u64,
    pub len: u64,
}

/// What an entry's number is good for: this listing, by this build of this
/// backend, with these options, of these bytes (0007 D5).
///
/// Backends number entries differently, and some hide or merge them, so an
/// ordinal means nothing without its seal. Every job that addresses entries of
/// a listed document carries the seal and runs on the backend that made it
/// (0007 D4.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveListingSeal {
    pub backend: BackendId,
    pub build: BackendBuildIdentity,
    pub options: ArchiveOpenOptions,
    pub archive: JobArchiveFingerprint,
    pub entries: u64,
    /// FNV-1a 64 over each record's `(ordinal, check)` in listing order: a
    /// fixed function, never `DefaultHasher`, because two builds must agree.
    pub digest: u64,
}

/// One entry of a listing. A `JobEntryBatch` is a `Vec` of these (0007 D5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryRecord {
    /// Its place in the listing backend's own order, from 0. Unique where
    /// names are not.
    pub ordinal: u64,
    pub metadata: EntryMetadata,
    pub check: EntryCheck,
}

/// On which points an entry's own header, in front of its data, says something
/// else than the archive's directory, whose word is the one that is reported (0024
/// item 2). `Default` is "on none".
///
/// Nothing of an [`EntryRecord`]: whoever lists an archive has not looked (0037 item 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryOwnHeaderDisagreement {
    pub name: bool,
    /// Packed or unpacked.
    pub size: bool,
    pub method: bool,
    pub checksum: bool,
    /// There is no header where the index says. Then the other four are not set.
    pub absent: bool,
}

impl EntryOwnHeaderDisagreement {
    /// On any point.
    pub fn is_any(self) -> bool {
        self != Self::default()
    }
}

/// A way to say "that entry" to a later job (0007 D5). Not the store's
/// `EntryId`, which is about rows in a window.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryRef {
    /// In the SEALING backend's order.
    pub ordinal: u64,
    /// Verified before the entry is used. A mismatch is an error, never a
    /// guess at which entry was meant.
    pub check: EntryCheck,
}

/// What makes an [`EntryRef`] verifiable, and what a hand-off to another
/// backend must match exactly once (0007 D4.4, D5).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryCheck {
    /// From [`stored_name_hash`].
    pub stored_name_hash: u64,
    pub size: ArchiveReported<u64>,
    pub checksum: ArchiveReported<EntryChecksum>,
    /// Where the archive's index says that this entry begins, any shift applied: for a zip its
    /// own header, whether or not one is there; for a tar the header in front of it. In an
    /// unchanged file the place of the data is a function of this one, which costs nothing to
    /// know (0037 "Why").
    pub entry_offset: ArchiveReported<u64>,
}

/// [`EntryCheck::stored_name_hash`] (0007 D5): FNV-1a 64 over the stored name's
/// bytes, UTF-16LE for wide names. A backend that has only a decoded string
/// gives its UTF-8, as [`EntryNameUnits::Bytes`].
///
/// Here and not beside the backends' traits, because a check is made on both
/// sides of the job: by the backend that lists, and by the store, which keeps
/// columns and makes the check again from them (0007 D5; 0016 item 7).
pub fn stored_name_hash(name: EntryNameUnits<'_>) -> u64 {
    // <http://www.isthe.com/chongo/tech/comp/fnv/>. Not `DefaultHasher`, whose
    // function may change with the compiler.
    let fold = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    let start = 0xcbf2_9ce4_8422_2325;
    match name {
        EntryNameUnits::Bytes(bytes) => bytes.iter().copied().fold(start, fold),
        EntryNameUnits::Wide(units) => units.iter().flat_map(|unit| unit.to_le_bytes()).fold(start, fold),
    }
}

/// Which entries a job is about, as data (0007 D5; 0008 §3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntrySelection {
    All,
    /// The only form that may be handed off to another backend, since every
    /// entry can be checked (0007 D4.4).
    Refs(Vec<EntryRef>),
    /// For a contiguous selection of any size at constant cost.
    OrdinalRanges(Vec<EntryOrdinalRange>),
    /// Evaluated in the worker, against the archive as it finds it.
    Predicate(EntryPredicate),
}

/// Every entry from `first` to `last`, both included (0007 D5). The two ends
/// are checked, not what is between them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryOrdinalRange {
    pub first: EntryRef,
    pub last: EntryRef,
}

/// A glob set (0007 D5): an entry is selected if any of them matches its
/// `EntryPath::decoded`. No ruling fixes this shape or the globs' syntax.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryPredicate {
    pub globs: Vec<String>,
}
