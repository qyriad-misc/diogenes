//! What one opened archive was observed to be (0007 D2).

use serde::{Deserialize, Serialize};

use crate::{ArchiveFormat, ArchiveReported, BackendCandidate, EntryCompressionMethod, EntryMetadataSurface};

/// OBSERVED, about one opened archive. The store keeps it as small state after
/// the `List` job, and everything the app says about an existing archive comes
/// from it: what is enabled on the document, the execution plan, "opening an
/// entry costs a full pass" (0007 D2).
///
/// A type apart from [`BackendFormatOffer`](crate::BackendFormatOffer) because
/// it answers a different question. A backend that *can* rewrite zips says
/// nothing about whether *this* zip can be rewritten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveSessionFacts {
    pub format: ArchiveFormat,
    pub independence: EntryIndependence,
    pub modifiability: ArchiveModifiability,
    pub encryption: ArchiveReported<ArchiveEncryptionExtent>,
    pub methods: Vec<ArchiveMethodUse>,
    pub anomalies: Vec<ArchiveAnomaly>,
    pub apple_double: ArchiveAppleDoublePresence,
    /// What THIS session reports, which may be less than the offer.
    pub reports: EntryMetadataSurface,
}

/// Whether one entry can be decoded without decoding others (0008 §4; placed
/// here by 0012 C1). Stated per archive and not per format, because a 7z is
/// solid or it is not (0007 D2). The planner chooses parallel or sequential
/// extraction from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryIndependence {
    Independent,
    /// Within a block entries depend on those before; blocks do not depend on
    /// each other.
    SolidBlocks,
    /// Every entry comes after all the data before it.
    Sequential,
}

/// Whether this archive, in this session, can be changed (0007 D2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveModifiability {
    /// By writing a new archive that carries unchanged entries over.
    CarryOverRewrite,
    /// Add and Delete are disabled on the document and `because` is shown.
    None { because: String },
}

/// How much of an archive is encrypted (0007 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveEncryptionExtent {
    NoEntries,
    SomeEntries,
    /// Names included.
    Headers,
}

/// One compression method this archive uses (0007 D2). `readable_here` is
/// about this session's backend, so that a document can say in advance that
/// some of its entries will not open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveMethodUse {
    pub method: EntryCompressionMethod,
    pub entries: u64,
    pub readable_here: bool,
}

/// Something about the archive that readers disagree on. Kept and shown and
/// not resolved in silence, because these are how one archive shows two people
/// two sets of files (0007 D2; "What was checked").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveAnomaly {
    /// `count` entries have a name another entry has too.
    DuplicateNames { count: u64 },
    /// The entry's own header and the archive's directory name it differently.
    LocalNameDisagrees { ordinal: u64 },
    /// Data before the archive's start: a self-extractor, or something hiding.
    PrependedData { bytes: u64 },
    /// An earlier candidate called this archive malformed, in its own words
    /// (`text`), and the one in use accepted it all the same (0007 D4.2).
    OpenedLeniently { refused_by: BackendCandidate, text: String },
}

/// Whether, and how, an archive carries macOS metadata as companion entries
/// (0007 D2). From [`classify_entry_companion`](crate::classify_entry_companion).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveAppleDoublePresence {
    None,
    /// Under `__MACOSX/`.
    Sequestered,
    /// As `._name` beside `name`.
    Inline,
}
