//! What an archive is, technically, and how one is opened or written.

use serde::{Deserialize, Serialize};

use crate::{EntryNameEncoding, JobArchiveCentralDirectory};

/// A container and the stream filters around it, outermost last: a `.tar.zst`
/// is `Tar` + `[Zstd]` (0007 D2). Two parts, because support for one says
/// nothing about support for the other.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveFormat {
    pub container: ArchiveContainer,
    pub filters: Vec<ArchiveStreamFilter>,
}

/// How entries are laid out (0007 D2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveContainer {
    Zip,
    Tar,
    SevenZ,
    Rar,
    Cpio,
    Ar,
    Iso9660,
    Cab,
    Xar,
    Lha,
    AppleArchive,
    /// No container: one compressed stream, shown as one entry.
    RawStream,
    /// By the name the backend that knows it uses.
    Other(String),
}

/// A compression applied to a container as a whole (0007 D2). Compression of
/// entries one by one is [`EntryCompressionMethod`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveStreamFilter {
    Gzip,
    Bzip2,
    Xz,
    Lzma,
    Zstd,
    Lz4,
    Lzip,
    /// Unix `compress`: `.Z`.
    Compress,
    Other(String),
}

/// How one entry's data is compressed inside its container. No ruling fixes
/// this list (0007 D2 and D6 name methods without enumerating them); `Other`
/// carries the backend's own name for one that is not here, so that a method
/// nobody here can read can still be named to the person asking why.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryCompressionMethod {
    Stored,
    Deflate,
    Deflate64,
    Bzip2,
    Lzma,
    Lzma2,
    Xz,
    Zstd,
    Ppmd,
    Other(String),
}

/// How data, or the archive's own directory, is encrypted. The variants
/// before `Other` are the ones 0007 D2 lists, whose list ends in "…".
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveEncryptionScheme {
    ZipCrypto,
    WinZipAes,
    SevenZAes,
    Rar5Aes,
    /// Names are encrypted too: nothing can be listed without the password.
    EncryptedHeaders,
    Other(String),
}

/// What a caller decides about reading an archive, before it is opened.
///
/// Part of [`ArchiveListingSeal`](crate::ArchiveListingSeal), because the same
/// bytes opened with other options may list differently (0007 D5). Passwords
/// are not here and must not be: a seal is kept and shown. `Default` is "no
/// opinion about anything". The fields are 0007 D6's and 0024 item 2's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveOpenOptions {
    /// "The names in this archive are Shift-JIS." `None`: decide by
    /// `decode_entry_name`'s own order of evidence.
    pub name_encoding: Option<EntryNameEncoding>,
    /// May be left out where it is written by hand, like the field above.
    #[serde(default)]
    pub reading: ArchiveReadingChoice,
}

/// What to do with an archive that leads to more than one directory (0024 item 2).
///
/// A choice of reading and not a permission: "open it anyway" would leave open
/// *what* is opened, and a seal has to be reproducible. One default for a person, a
/// script and a file manager's verb. A backend that does not compare what an
/// archive says twice
/// ([`compares_descriptions`](crate::ArchiveSessionFacts::compares_descriptions))
/// ignores the first two, and declines `At`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveReadingChoice {
    /// Do not open it.
    #[default]
    Undisputed,
    /// Open the reading the backend's written rule prefers, and report the dispute.
    Preferred,
    /// Open this one: one of [`ArchiveDispute::readings`](crate::ArchiveDispute). It
    /// may also name the only reading of an archive that nobody disputes.
    At(JobArchiveCentralDirectory),
}

/// What a caller decides about writing an archive. `None` leaves the choice to
/// the backend, and what it chose is in its report. Each is an answer to
/// something [`BackendCreateOffer`](crate::BackendCreateOffer) offers.
/// Passwords are not here, as in [`ArchiveOpenOptions`]. No ruling fixes this
/// shape: 0007 D3 passes the type and does not show it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveCreateOptions {
    pub method: Option<EntryCompressionMethod>,
    /// On `method`'s own scale.
    pub level: Option<i32>,
    /// `None`: not encrypted. This one is not left to the backend.
    pub encryption: Option<ArchiveEncryptionScheme>,
}
