//! Who can open archives, and what each of them promises (0007 D1, D2).

use std::ops::RangeInclusive;

use diogenes_job_model::JobWirePath;
use serde::{Deserialize, Serialize};

use crate::{ArchiveEncryptionScheme, ArchiveFormat, EntryCompressionMethod};

/// An entry-level backend: "rust-zip", "libarchive", "kde-kio-archive" (0007
/// D2). Text and not an enum, because it is written in rule files and typed
/// by people; which ids exist is `linked_archive_candidates()`'s to say.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BackendId(pub String);

/// A platform facility that performs a whole verb and cannot be asked about
/// entries: "gnome-autoar", "macos-ditto", "windows-tar-exe" (0007 D1, D2). A
/// type apart from [`BackendId`], so that a delegate cannot be asked to read
/// an entry by mistake.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ArchiveDelegateId(pub String);

/// Something that may be tried (0007 D2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BackendCandidate {
    Backend(BackendId),
    Delegate(ArchiveDelegateId),
}

/// Exactly which build of a backend answered (0007 D2). Health is recorded and
/// listings are sealed against this and not against the id alone, because an
/// upgraded system library is a different program under the same name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendBuildIdentity {
    /// For a Rust backend, the app's build id; for a found library, what it
    /// says of itself (libarchive: `archive_version_details()`).
    pub version: String,
    /// The library or program that was found. `None`: compiled in.
    pub loaded_from: Option<JobWirePath>,
    pub codecs: Vec<String>,
}

/// What may be asked of a candidate (0007 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveVerb {
    List,
    ReadEntries,
    ExtractAll,
    Create,
    Rewrite,
    Test,
}

/// DECLARED, per backend build and format, without touching an archive. An
/// UPPER BOUND: `false`/`None` is a promise that it cannot; `true`/`Some`
/// means "may: ask the session" (0007 D2).
///
/// It is used to skip a candidate that promises it cannot do the verb, to
/// choose a writer when there is no archive to open yet, for static artifacts
/// (which formats the app claims to edit), and on the "backends" page. For
/// nothing else: everything about an existing archive comes from
/// [`ArchiveSessionFacts`](crate::ArchiveSessionFacts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendFormatOffer {
    pub format: ArchiveFormat,
    pub list: bool,
    pub read: BackendReadOffer,
    pub create: Option<BackendCreateOffer>,
    /// Can write an archive with some entries changed and the rest copied
    /// without re-encoding them.
    pub rewrite_carrying_over: bool,
    pub encryption_read: Vec<ArchiveEncryptionScheme>,
    pub stored_names: BackendStoredNameOffer,
    /// Can be told "the names are Shift-JIS" when opening.
    pub name_encoding_override: bool,
    /// Facets it can report.
    pub reports: EntryMetadataSurface,
    /// Facets its writer can store.
    pub stores: EntryMetadataSurface,
}

/// How entries' data can be reached, at best (0007 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendReadOffer {
    None,
    /// One forward pass in archive order.
    SequentialOnly,
    /// Any entry in any order, if the archive at hand allows it.
    IndexedPossible,
}

/// What a backend's writer can do (0007 D2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendCreateOffer {
    pub methods: Vec<EntryCompressionMethod>,
    /// `None`: there is no level to choose. No ruling fixes this field's type.
    pub levels: Option<RangeInclusive<i32>>,
    pub zip64: bool,
    pub encryption_write: Vec<ArchiveEncryptionScheme>,
}

/// Whether a backend hands over names as they are stored (0007 D2). One that
/// has already decoded them has thrown away what "Reopen names as…" needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendStoredNameOffer {
    Raw,
    DecodedOnly,
}

/// A set of facets, in no significant order (0007 D2).
///
/// "Preserves X" is three facts, and only one is the backend's: the format can
/// store it, the session reports it, and a `DestinationApplier` can apply it
/// at this destination.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryMetadataSurface(pub Vec<EntryMetadataFacet>);

/// One kind of thing that may be known about an entry besides its name and
/// its data (0007 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryMetadataFacet {
    UnixMode,
    UnixOwner,
    Symlink,
    Hardlink,
    SpecialFile,
    Xattrs,
    AppleDouble,
    NtfsStreams,
    DosAttributes,
    ModifiedTime,
    CreatedTime,
    AccessedTime,
    SubSecondTime,
    Comment,
    Checksum,
}
