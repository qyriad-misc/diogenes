//! What can go wrong: before there is anything to work with, and after.

use std::fmt;
use std::io;

use diogenes_archive_model::{ArchiveDispute, ArchiveFeature, BackendRefusal, EntryCheck, EntryPath, EntryRef};
use diogenes_job_model::JobSyscallSite;
use serde::{Deserialize, Serialize};

use crate::JobCancelled;

/// Why a backend did not give the session, writer or rewriter it was asked for
/// ([`ArchiveBackend::open`](crate::ArchiveBackend::open),
/// [`create`](crate::ArchiveBackend::create),
/// [`begin_rewrite`](crate::ArchiveSession::begin_rewrite)).
///
/// The question it answers is whether to try another candidate. After
/// `Refused`, yes. After the others, no. 0007 D4.2 has three things that stop the
/// chain, since no other candidate would fare better, and since a job that went
/// on would call a sound archive on a dead disk damaged (0016 item 1). The fourth,
/// `Disputed`, stops it because another candidate *would* fare better: by not
/// looking (0024).
///
/// `?` makes one from a [`BackendRefusal`], from a [`JobCancelled`] and from an
/// [`ArchiveError`], so reading the source while opening is
/// `reader.read_exact(&mut header).map_err(ArchiveError::from_read_error)?`.
///
/// It has no `Display`: a refusal is put in words in one place, by
/// `JobError::failure`, and the rest becomes a `JobError` that is too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendAttemptError {
    /// This candidate will not do. The next is tried, and this is recorded.
    Refused(BackendRefusal),
    /// The job was cancelled. Not a failure.
    Cancelled,
    /// The operating system refused something about a *file*: the archive being
    /// read, or the one being written. As in [`ArchiveError::Io`].
    Io { site: JobSyscallSite, error: String },
    /// The archive as a whole needs a password, and nobody gave one that opens
    /// it: the question was dismissed, or there was nobody to ask.
    PasswordRequired,
    /// Readers of this archive are led to different directories, and the options do
    /// not say which to open, or name one that is not there (0024 item 2). Boxed,
    /// being the rarest.
    Disputed(Box<ArchiveDispute>),
}

impl From<BackendRefusal> for BackendAttemptError {
    fn from(refusal: BackendRefusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<JobCancelled> for BackendAttemptError {
    fn from(JobCancelled: JobCancelled) -> Self {
        Self::Cancelled
    }
}

/// The same trouble, met before there was anything to work with. Damage is then
/// this candidate's opinion, and another may differ.
impl From<ArchiveError> for BackendAttemptError {
    fn from(error: ArchiveError) -> Self {
        Self::Refused(match error {
            ArchiveError::Cancelled => return Self::Cancelled,
            ArchiveError::Io { site, error } => return Self::Io { site, error },
            ArchiveError::PasswordRequired { .. } => return Self::PasswordRequired,
            ArchiveError::Damaged { what } => BackendRefusal::Malformed { what, at: None },
            ArchiveError::Unsupported(feature) => BackendRefusal::Unsupported(feature),
            ArchiveError::FacilityFailed { what } => BackendRefusal::Failed { what },
            // Nothing that opens an archive has reason to say these.
            other @ (ArchiveError::EntryDoesNotMatch(_) | ArchiveError::ListingStopped) => BackendRefusal::Failed { what: other.to_string() },
        })
    }
}

/// Why something asked of an open archive, a writer, a delegate or an applier
/// was not done (0007 D3, which names the type; no ruling fixes its shape).
///
/// Not a [`BackendAttemptError`]: that is about whether to try another
/// candidate, before any work. This happens in the middle, and what becomes of the
/// entry or the job is the engine's decision. The variants are the cases the
/// engine must treat differently; each has a `JobError` or a `JobDiagnostic` it
/// turns into, so a text here is written for a person to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveError {
    /// [`JobStageContext::checkpoint`](crate::JobStageContext::checkpoint) or
    /// `ask` said so. Not a failure.
    Cancelled,
    /// The operating system refused something, whoever asked it: the engine's
    /// reader, or a facility that was given a name. `error` is its own text.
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
    /// again, also from inside what a decoder wrapped around it. In particular a
    /// reader that does I/O wraps the system's error with the site it happened
    /// at. So an error with nothing inside comes from a decoder: the data ended
    /// early or made no sense, which is `Damaged`.
    ///
    /// A bare error *of the system's* is a reader's mistake, there being no site.
    /// It becomes `FacilityFailed`: a dead disk must not be reported as a damaged
    /// archive.
    pub fn from_read_error(error: io::Error) -> Self {
        let mut layer = &error;
        loop {
            if layer.raw_os_error().is_some() {
                return Self::FacilityFailed { what: format!("reading failed: {error}") };
            }

            let mut inside = layer.get_ref().map(|inside| inside as &(dyn std::error::Error + 'static));
            layer = loop {
                let Some(found) = inside else { return Self::Damaged { what: error.to_string() } };
                if let Some(carried) = found.downcast_ref::<Self>() {
                    return carried.clone();
                }
                // Not by `source`: an `io::Error` leaves out what it holds.
                if let Some(wrapped) = found.downcast_ref::<io::Error>() {
                    break wrapped;
                }
                inside = found.source();
            };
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
