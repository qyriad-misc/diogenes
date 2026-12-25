//! What can go wrong once an archive is open.

use std::fmt;
use std::io;

use diogenes_archive_model::{ArchiveFeature, EntryCheck, EntryPath, EntryRef};
use diogenes_job_model::JobSyscallSite;
use serde::{Deserialize, Serialize};

use crate::JobCancelled;

/// Why something asked of an open archive, a writer, a delegate or an applier
/// was not done (0007 D3, which names the type; no ruling fixes its shape).
///
/// Not a `BackendRefusal`: that says a candidate will not do, before any work,
/// and the chain goes on. This happens in the middle, and what becomes of the
/// entry or the job is the engine's decision. The variants are the cases the
/// engine must treat differently; each has a `JobError` or a `JobDiagnostic` it
/// turns into, so a text here is written for a person to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveError {
    /// [`JobStageContext::checkpoint`](crate::JobStageContext::checkpoint) or
    /// `ask` said so. Not a failure.
    Cancelled,
    /// The operating system refused something. `error` is its own text.
    Io { site: JobSyscallSite, error: String },
    /// The archive is not what its format says it should be, further in than
    /// opening it could tell: data that does not decode, or whose checksum
    /// differs.
    Damaged { what: String },
    /// Needs a password: none was given, or this one is wrong. `for_entry` is
    /// `None` if it is the archive's own directory that is encrypted. The
    /// engine asks and calls again.
    PasswordRequired { for_entry: Option<Box<EntryPath>> },
    /// This entry needs something this backend lacks, though the archive
    /// opened. For a pinned job it is what a hand-off starts from (0007 D4.4).
    Unsupported(ArchiveFeature),
    /// The entry asked for is not the one of that number here (0007 D5).
    /// Boxed, being several times the size of the others and the rarest.
    EntryDoesNotMatch(Box<ArchiveEntryMismatch>),
    /// The caller's sink ended the listing before the last entry, so there is
    /// no seal: it would vouch for entries nobody counted.
    ListingStopped,
    /// A platform facility or a loaded library failed in a way none of the
    /// above describes. `what` holds its own words, and names it.
    FacilityFailed { what: String },
}

/// The two views of an entry that did not match: becomes
/// `JobError::ListingNoLongerMatches`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveEntryMismatch {
    pub wanted: EntryRef,
    /// `None`: this archive has no entry of that number.
    pub found: Option<EntryCheck>,
}

impl ArchiveError {
    /// An error of the operating system's, at `site`.
    pub fn io(site: JobSyscallSite, error: &io::Error) -> Self {
        Self::Io { site, error: error.to_string() }
    }

    /// What went wrong behind a `Read` of this interface.
    ///
    /// `Read` can only say `io::Error`. A reader that knows more puts an
    /// `ArchiveError` inside it (there is a `From`), and this takes it out
    /// again. In particular a reader that does I/O wraps the system's error
    /// with the site it happened at. So an error with nothing inside comes from
    /// a decoder: the data ended early or made no sense, which is `Damaged`.
    pub fn from_read_error(error: io::Error) -> Self {
        match error.downcast::<Self>() {
            Ok(carried) => carried,
            Err(bare) => Self::Damaged { what: bare.to_string() },
        }
    }
}

/// For a `Read` to return. The kind is `Other` and never `Interrupted`, also
/// for a cancel: the standard library's loops retry an interrupted read.
impl From<ArchiveError> for io::Error {
    fn from(error: ArchiveError) -> Self {
        Self::other(error)
    }
}

/// So that `cx.checkpoint()?` is the whole of stopping.
impl From<JobCancelled> for ArchiveError {
    fn from(JobCancelled: JobCancelled) -> Self {
        Self::Cancelled
    }
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => JobCancelled.fmt(f),
            Self::Io { site, error } => write!(f, "{:?} failed on “{}”: {error}", site.call, site.path.os.to_string_lossy()),
            Self::Damaged { what } => write!(f, "the archive is damaged: {what}"),
            Self::PasswordRequired { for_entry: Some(entry) } => write!(f, "“{}” needs a password, or a different one", entry.decoded),
            Self::PasswordRequired { for_entry: None } => f.write_str("the archive needs a password, or a different one, before it can be listed"),
            Self::Unsupported(feature) => match feature {
                ArchiveFeature::Method(method) => write!(f, "this backend cannot read data compressed with {method:?}"),
                ArchiveFeature::Encryption(scheme) => write!(f, "this backend cannot read data encrypted with {scheme:?}"),
                ArchiveFeature::MultiVolume => f.write_str("this backend cannot read an archive split into volumes"),
                ArchiveFeature::Other(what) => write!(f, "this backend cannot do what the archive needs: {what}"),
            },
            Self::EntryDoesNotMatch(mismatch) => match &mismatch.found {
                Some(_) => write!(f, "entry {} is not the one that was listed under that number; list the archive again", mismatch.wanted.ordinal),
                None => write!(f, "the archive has no entry {}, which was listed; list the archive again", mismatch.wanted.ordinal),
            },
            Self::ListingStopped => f.write_str("the listing was stopped before its end, so its entries cannot be used"),
            Self::FacilityFailed { what } => f.write_str(what),
        }
    }
}

impl std::error::Error for ArchiveError {}
