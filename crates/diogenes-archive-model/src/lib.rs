//! Archive vocabulary as data: backend and format identities, what a
//! backend offers and what one opened archive is observed to be, entry
//! records and references, and the pure functions over them, `choose_backend`
//! among them (0007 D2, D4–D6).
//!
//! Nothing but serde, std and `diogenes-job-model`, so that every value
//! here can cross the job boundary (0007 A1; 0008 §2; 0012 C1). The wire
//! path types are declared below this crate, in `diogenes-job-model`, and
//! are named from there: nothing is re-exported (0012 E1).
//!
//! Three distinctions run through the whole crate and are kept as types
//! because collapsing any of them loses an answer someone needs:
//!
//! - what a backend *promises* ([`BackendFormatOffer`]) and what one archive
//!   *turned out to be* ([`ArchiveSessionFacts`]) (0007 D2);
//! - a fact the archive does not hold and a fact this backend did not say
//!   ([`ArchiveReported`]) (0007 D6);
//! - the name an entry is *stored* under, the name it is *shown* under
//!   ([`EntryPath`]), and the name it gets on disk, which is not decided here
//!   but by the engine's `destination_name` (0007 D6).
//!
//! **"No ruling fixes this shape"** means here what it means in
//! `diogenes-job-model`: a ruling names the type and does not say what is in
//! it, so it has the smallest shape its description allows.
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.

mod backend;
mod delegate;
mod entry;
mod entry_name;
mod entry_path;
mod format;
mod identity;
mod probe;
mod selection;
mod session;

pub use backend::{
    ArchiveDelegateId, ArchiveVerb, BackendBuildIdentity, BackendCandidate, BackendCreateOffer, BackendFormatOffer, BackendId,
    BackendReadOffer, BackendStoredNameOffer, EntryMetadataFacet, EntryMetadataSurface,
};
pub use delegate::{ArchiveDelegateCancel, ArchiveDelegateProgress, ArchiveDelegatePrompts, ArchiveDelegateTerms};
pub use entry::{
    ArchiveReported, EntryChecksum, EntryEncryption, EntryKind, EntryMetadata, EntrySpecialKind, EntryTimestamp, EntryTimestampPrecision,
    EntryTimestampZone, EntryUnixAttributes,
};
pub use entry_name::{case_folded, letter_ignoring_case};
pub use entry_path::{
    EntryAlternateName, EntryAlternateNameSource, EntryCompanionRole, EntryNameDeclaration, EntryNameDecoding, EntryNameDecodingBasis,
    EntryNameEncoding, EntryNameEncodingGuess, EntryNameUnits, EntryPath, EntryPathHazard, EntryStoredName, classify_entry_companion, decode_entry_name,
    entry_path_hazards,
};
pub use format::{
    ArchiveContainer, ArchiveCreateOptions, ArchiveEncryptionScheme, ArchiveFormat, ArchiveOpenOptions, ArchiveReadingChoice,
    ArchiveStreamFilter, EntryCompressionMethod,
};
pub use identity::{
    ArchiveListingSeal, EntryCheck, EntryOrdinalRange, EntryOwnHeaderDisagreement, EntryPredicate, EntryRecord, EntryRef, EntrySelection,
    JobArchiveCentralDirectory, JobArchiveFingerprint, stored_name_hash,
};
pub use probe::{
    ArchiveDelegatePresence, BackendCodeKind, BackendFormatSelfTest, BackendPresence, BackendProbe, BackendProbeFindings, BackendSelfTestReport,
};
pub use selection::{
    ArchiveDocumentBackendState, ArchiveFeature, BackendChoice, BackendChoiceRequest, BackendExclusion, BackendExclusionOrigin,
    BackendFactsPredicate, BackendHandOff, BackendRefusal, BackendResolution, BackendRule, BackendRuleId, BackendRuleOrigin,
    BackendRulePlatform, BackendRuleScope, BackendStrike, choose_backend, governing_rule,
};
pub use session::{
    ArchiveAnomaly, ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveDispute, ArchiveEncryptionExtent,
    ArchiveEndStatement, ArchiveListing, ArchiveMethodUse, ArchiveModifiability, ArchiveOwnHeaders, ArchiveReading, ArchiveSessionFacts,
    EntryDisagreementCounts, EntryIndependence, OwnHeaderComparisonEnd,
};
