//! What one opened archive was observed to be (0007 D2).

use serde::{Deserialize, Serialize};

use crate::{
    ArchiveFormat, ArchiveListingSeal, ArchiveReported, BackendCandidate, EntryCompressionMethod, EntryMetadataSurface, EntryOwnHeaderDisagreement,
    JobArchiveCentralDirectory,
};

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
    /// What THIS session reports, which may be less than the offer.
    pub reports: EntryMetadataSurface,
    /// Whether this backend looks for contradictions at all. `false`: that
    /// `anomalies` names none means nothing.
    pub compares_descriptions: bool,
    /// Found without going through the entries.
    pub anomalies: Vec<ArchiveAnomaly>,
    /// What is true of all entries, if this session knows it already.
    pub contents: ArchiveContentsFacts,
}

/// What is true of all entries, or when that will be known (0037 item 1).
///
/// One value for the group and not one for each fact, because in every format they become
/// known together: from an index, or by going through everything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveContentsFacts {
    /// The index says it. So for every zip.
    Known(ArchiveContentsFindings),
    /// Only going through every entry tells, and a listing says it at its end
    /// ([`ArchiveListing::findings`]). Not "none".
    AfterAllEntries,
}

impl ArchiveContentsFacts {
    /// `None`: nobody has gone through all entries yet, which is not to say that there is
    /// nothing to be found.
    pub fn known(&self) -> Option<&ArchiveContentsFindings> {
        match self {
            Self::Known(findings) => Some(findings),
            Self::AfterAllEntries => None,
        }
    }
}

/// What is true of an archive's entries taken together (0037 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveContentsFindings {
    pub methods: Vec<ArchiveMethodUse>,
    pub apple_double: ArchiveAppleDoublePresence,
    /// `DuplicateNames`, `EntriesShareData`, and what else a stream shows only at its end.
    pub anomalies: Vec<ArchiveAnomaly>,
}

/// What a listing has when it has gone through every entry: what later jobs address the
/// entries by, and what is true of all of them (0037 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveListing {
    pub seal: ArchiveListingSeal,
    /// If the session knew them when it opened, the same ones.
    pub findings: ArchiveContentsFindings,
}

/// How far entries' own headers were compared with the index, and what came of it (0037
/// item 1). `Default` is "not at all".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveOwnHeaders {
    /// The format has no second description of an entry, or this backend compares none.
    #[default]
    NotCompared,
    /// So many `entries` were compared. A zero in `disagree` is about those and no others:
    /// ask `end` whether there were more.
    Compared { entries: u64, disagree: EntryDisagreementCounts, end: OwnHeaderComparisonEnd },
}

impl ArchiveOwnHeaders {
    /// Whether another program may show other files, as
    /// [`ArchiveSessionFacts::others_may_show_different_files`] has it, by what was compared so
    /// far: a header has another name, or the headers cannot all be true (0037 item 4.2).
    pub fn others_may_show_different_files(&self) -> bool {
        match self {
            Self::NotCompared => false,
            Self::Compared { entries: _, disagree, end } => disagree.name > 0 || *end == OwnHeaderComparisonEnd::LongerThanTheFile,
        }
    }
}

/// How many entries' own headers say something else than the index, on each point. Numbers and
/// not entries, because every entry may be one of them (0024 item 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryDisagreementCounts {
    pub name: u64,
    pub size: u64,
    pub method: u64,
    pub checksum: u64,
    /// There is no header where the index says.
    pub absent: u64,
}

impl EntryDisagreementCounts {
    /// Counts one more entry.
    pub fn add(&mut self, entry: EntryOwnHeaderDisagreement) {
        let EntryOwnHeaderDisagreement { name, size, method, checksum, absent } = entry;
        self.add_all(Self { name: name.into(), size: size.into(), method: method.into(), checksum: checksum.into(), absent: absent.into() });
    }

    /// Adds what somebody else has counted of other entries.
    pub fn add_all(&mut self, more: Self) {
        let Self { name, size, method, checksum, absent } = more;
        self.name = self.name.saturating_add(name);
        self.size = self.size.saturating_add(size);
        self.method = self.method.saturating_add(method);
        self.checksum = self.checksum.saturating_add(checksum);
        self.absent = self.absent.saturating_add(absent);
    }
}

/// Whether own headers are still being compared, and if not, why not (0037 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwnHeaderComparisonEnd {
    Underway,
    /// All that were to be compared: every entry of a listing, or those whose data a job read.
    Finished,
    /// Together they claim to be longer than the file. They cannot all be true.
    LongerThanTheFile,
    /// Cancelled, unreadable, or the worker died. In words, for the log and for scripts.
    Stopped { because: String },
}

impl ArchiveSessionFacts {
    /// Whether another program may show other files than this session lists (0024
    /// item 3): what the notice above a listing is about.
    ///
    /// Not so with duplicates, data around the archive, or data that entries share: every reader found shows the same files for
    /// those. `false` says little if `compares_descriptions` is `false`. What the entries' own
    /// headers say is not known yet when an archive is open; ask
    /// [`ArchiveOwnHeaders::others_may_show_different_files`] as well.
    pub fn others_may_show_different_files(&self) -> bool {
        self.anomalies.iter().any(|anomaly| match anomaly {
            ArchiveAnomaly::Disputed(_) | ArchiveAnomaly::EndRecordWrong { .. } | ArchiveAnomaly::OpenedLeniently { .. } => true,
            ArchiveAnomaly::DuplicateNames { .. }
            | ArchiveAnomaly::PrependedData { .. }
            | ArchiveAnomaly::TrailingData { .. }
            | ArchiveAnomaly::EntriesShareData { .. } => false,
        })
    }
}

/// An archive that leads readers to different places (0024 items 1 and 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveDispute {
    /// What leads where, with offsets, and why a reading that is whole cannot be opened.
    /// For the log and for scripts, not for a page.
    pub what: String,
    /// Those that can be opened, the preferred one first. Each has been tried: its
    /// directory is whole and it keeps the bound of 0022 item 1. At most 4. Empty: there
    /// is no way past.
    pub readings: Vec<ArchiveReading>,
}

/// One set of entries that a disputed archive can be read as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveReading {
    /// What [`ArchiveReadingChoice::At`](crate::ArchiveReadingChoice) names it by.
    pub directory: JobArchiveCentralDirectory,
    pub entries: u64,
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
///
/// Each is one value for the archive, however many entries it is about: these
/// travel in one event. That an entry's own header disagrees is none of these, because it is
/// not known when the archive is open or listed: see [`ArchiveOwnHeaders`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveAnomaly {
    /// `count` entries have a name another entry has too.
    DuplicateNames { count: u64 },
    /// Data before the archive's start: a self-extractor, or something hiding.
    PrependedData { bytes: u64 },
    /// An earlier candidate called this archive malformed, in its own words
    /// (`text`), and the one in use accepted it all the same (0007 D4.2).
    OpenedLeniently { refused_by: BackendCandidate, text: String },
    /// Opened by `Preferred` or `At`, though it leads elsewhere too.
    Disputed(ArchiveDispute),
    /// The archive has one directory and says something false about it. `what` has
    /// both numbers. At most one for each `about`.
    EndRecordWrong { about: ArchiveEndStatement, what: String },
    /// Data after the archive's end that its comment does not account for.
    TrailingData { bytes: u64 },
    /// The compressed data of so many entries is, in whole or in part, another
    /// entry's too: a tool that keeps one copy of equal files, or a small file made to
    /// unpack into a huge one. What a backend lets them unpack to together is bounded
    /// (0022 item 1; 0024 item 5).
    EntriesShareData { entries: u64 },
}

/// What an archive's end says about its directory (0024 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveEndStatement {
    EntryCount,
    DirectoryPlace,
    DirectoryLength,
    CommentLength,
    /// That there are more files to it.
    Volumes,
    /// Where the zip64 end record is, or that there is one, or only one.
    Zip64,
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
