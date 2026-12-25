//! What can be wrong with a zip, in the archive's terms.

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
        let what = match problem {
            ZipProblem::Stopped(error) => return error,
            ZipProblem::Malformed { what, at } => format!("{what} (at offset {at})"),
            ZipProblem::NotAZip => "it is no longer a zip".to_owned(),
            ZipProblem::Disputed(dispute) => dispute.what,
            ZipProblem::Unsupported(feature) => format!("it now needs {feature:?}"),
        };
        Self::Damaged { what: format!("its directory is not what it was when it was opened: {what}") }
    }
}
