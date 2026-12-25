//! What is known about one entry, and how it is known not to be known
//! (0007 D6).

use serde::{Deserialize, Serialize};

use crate::{ArchiveEncryptionScheme, EntryCompressionMethod, EntryPath};

/// A fact about an entry or an archive, or which of two reasons there is none
/// (0007 D6).
///
/// `NotStored`: the archive holds no such fact for this entry (the format has
/// no place for it, or this entry omits it). `NotReportedByBackend`: it may be
/// there; this backend did not say. Only the second is a reason to prefer
/// another backend. Neither is ever replaced by a default: a file with no
/// recorded time is not a file from 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveReported<T> {
    Reported(T),
    NotStored,
    NotReportedByBackend,
}

/// Everything a backend said about one entry (0007 D6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryMetadata {
    pub path: EntryPath,
    pub kind: ArchiveReported<EntryKind>,
    pub size: ArchiveReported<u64>,
    pub packed_size: ArchiveReported<u64>,
    pub modified: ArchiveReported<EntryTimestamp>,
    pub created: ArchiveReported<EntryTimestamp>,
    pub accessed: ArchiveReported<EntryTimestamp>,
    pub unix: ArchiveReported<EntryUnixAttributes>,
    pub dos_attributes: ArchiveReported<u32>,
    pub method: ArchiveReported<EntryCompressionMethod>,
    pub encryption: ArchiveReported<EntryEncryption>,
    pub checksum: ArchiveReported<EntryChecksum>,
    /// Names only. Values are read with the entry, when they are wanted.
    pub xattr_names: ArchiveReported<Vec<String>>,
    pub ntfs_stream_names: ArchiveReported<Vec<String>>,
    pub comment: ArchiveReported<String>,
}

/// What an entry is (0007 D6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryKind {
    File,
    Directory,
    /// `target` as stored: it may point anywhere, and whether it may be
    /// created is decided when it is extracted.
    Symlink { target: EntryPath },
    /// `target` is another entry of the same archive.
    Hardlink { target: EntryPath },
    Special(EntrySpecialKind),
}

/// A Unix file that is none of the usual kinds. No ruling fixes this list
/// (0007 D6 writes `Special(..)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntrySpecialKind {
    BlockDevice,
    CharacterDevice,
    Fifo,
    Socket,
}

/// A time as the archive holds it (0007 D6), which is often less than a time.
/// For a file on disk, and for anything a realiser sees, there is
/// `diogenes-job-model`'s `JobTimestamp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryTimestamp {
    /// Since the Unix epoch, rounded towards the past; in `zone`.
    pub seconds: i64,
    pub nanos: u32,
    /// How finely the archive could say it. Two times that differ by less than
    /// the coarser precision are not known to differ.
    pub precision: EntryTimestampPrecision,
    pub zone: EntryTimestampZone,
}

/// The step an archive's clock ticks in (0007 D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryTimestampPrecision {
    /// DOS time, which zip's basic field uses.
    TwoSeconds,
    Second,
    Micros,
    /// NTFS's step.
    HundredNanos,
    Nanos,
}

/// What an archive's time is relative to (0007 D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryTimestampZone {
    Utc,
    /// A wall clock somewhere, and the archive does not say where. `seconds`
    /// is that clock's reading counted as if it were UTC.
    LocalUnspecified,
}

/// Ownership and permissions as archived. "Each itself optional" (0007 D6):
/// formats store some without the others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryUnixAttributes {
    /// The permission bits, with any file type bits the archive had.
    pub mode: Option<u32>,
    /// 64 bits, because pax headers store ids as decimal text of any length.
    pub uid: Option<u64>,
    pub gid: Option<u64>,
    pub owner: Option<String>,
    pub group: Option<String>,
}

/// Whether an entry's data is encrypted. No ruling fixes this shape. The
/// scheme is reported separately, because a backend may know only that there
/// is a lock.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryEncryption {
    Unencrypted,
    Encrypted { scheme: ArchiveReported<ArchiveEncryptionScheme> },
}

/// A stored checksum of an entry's uncompressed data, never one we computed.
/// No ruling fixes this shape: the one zip, 7z and rar share, and room for
/// the rest under the format's own name for them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EntryChecksum {
    Crc32(u32),
    Other { algorithm: String, value: Vec<u8> },
}
