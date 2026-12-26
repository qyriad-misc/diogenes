//! What can be wrong with a zip, in the archive's terms.

use std::fmt;

use diogenes_archive::{ArchiveError, BackendAttemptError, JobCancelled};
use diogenes_archive_model::{ArchiveDispute, ArchiveFeature, BackendRefusal};

/// Why the archive's directory could not be read. One type for both sides of
/// `open`, which report the same trouble as different errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ZipProblem {
    NotAZip,
    /// `at` is an offset in the file.
    Malformed { what: String, at: u64 },
    Unsupported(ArchiveFeature),
    /// It leads to more than one directory, or not to the one that was asked for
    /// (0024). Boxed, being the rarest.
    Disputed(Box<ArchiveDispute>),
    /// The source failed, or the job was cancelled: not about the zip.
    Stopped(ArchiveError),
}

impl ZipProblem {
    /// Whether it ends the job, whatever it was met in: it says nothing about what was being
    /// read. Everything else met while one of several readings is tried is that reading's
    /// own, and takes it out of those there are (0031 item 1.4). Passed on, it would become a
    /// refusal, after a dispute was found.
    pub(crate) fn ends_the_job(&self) -> bool {
        matches!(self, Self::Stopped(ArchiveError::Cancelled | ArchiveError::Io { .. } | ArchiveError::PasswordRequired { .. }))
    }
}

/// For the log, and for scripts.
impl fmt::Display for ZipProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAZip => f.write_str("it is no zip"),
            Self::Malformed { what, at } => write!(f, "{what} (at offset {at})"),
            Self::Unsupported(feature) => write!(f, "it needs {feature:?}"),
            Self::Disputed(dispute) => f.write_str(&dispute.what),
            Self::Stopped(error) => error.fmt(f),
        }
    }
}

impl From<ArchiveError> for ZipProblem {
    fn from(error: ArchiveError) -> Self {
        Self::Stopped(error)
    }
}

impl From<JobCancelled> for ZipProblem {
    fn from(cancelled: JobCancelled) -> Self {
        Self::Stopped(cancelled.into())
    }
}

/// While opening: may another candidate try (0016 item 1)?
impl From<ZipProblem> for BackendAttemptError {
    fn from(problem: ZipProblem) -> Self {
        match problem {
            ZipProblem::NotAZip => BackendRefusal::NotThisFormat.into(),
            ZipProblem::Malformed { what, at } => BackendRefusal::Malformed { what, at: Some(at) }.into(),
            ZipProblem::Unsupported(feature) => BackendRefusal::Unsupported(feature).into(),
            ZipProblem::Disputed(dispute) => Self::Disputed(dispute),
            ZipProblem::Stopped(error) => error.into(),
        }
    }
}

/// Once it is open, when all of this had been read before: the file is not what
/// it was.
impl From<ZipProblem> for ArchiveError {
    fn from(problem: ZipProblem) -> Self {
        match problem {
            ZipProblem::Stopped(error) => error,
            changed => Self::Damaged { what: format!("its directory is not what it was when it was opened: {changed}") },
        }
    }
}
