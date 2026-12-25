//! Ids to code, for the process a job runs in (0012 C3).

use std::fmt;
use std::sync::Arc;

use diogenes_archive_model::{ArchiveDelegateId, BackendCandidate, BackendId, BackendRefusal};
use diogenes_job_proto::DestinationApplierId;

use crate::{ArchiveBackend, ArchiveOperationDelegate, DestinationApplier};

/// What stands behind a candidate's name in this build (0012 C3).
#[derive(Debug, Clone)]
pub enum ArchiveCandidateLinkage {
    Backend(Arc<dyn ArchiveBackend>),
    Delegate(Arc<dyn ArchiveOperationDelegate>),
    /// The candidate has a name on this platform and this build does not carry
    /// it. `because` is shown to people: "feature kde-kio-archive is off".
    ///
    /// Not the same as a backend whose `presence` is `Absent`, which was looked
    /// for on this machine: telling someone that their installed libarchive is
    /// missing would be wrong (0012 "Why").
    NotInThisBuild { because: &'static str },
}

/// One candidate this build has a name for (0012 C3).
#[derive(Debug, Clone)]
pub struct ArchiveCandidateRow {
    pub candidate: BackendCandidate,
    pub linkage: ArchiveCandidateLinkage,
}

/// Every candidate and applier a job can use. Immutable once built (0012 C3).
///
/// The build's own is `diogenes-archive-candidates`'
/// `linked_archive_candidates()`; a test makes one of fakes and gives it to
/// `run_job_among`. The rows' order means nothing: which candidate is tried
/// first is a rule's to say (0007 D4).
#[derive(Debug, Clone)]
pub struct ArchiveCandidateSet {
    rows: Vec<ArchiveCandidateRow>,
    appliers: Vec<Arc<dyn DestinationApplier>>,
}

impl ArchiveCandidateSet {
    /// Refuses a duplicate candidate, a duplicate applier id, and a row whose
    /// object reports another id (0012 C3): each would have a job run, and
    /// blame, something other than what its record names.
    ///
    /// `appliers` in the order they are to run in (0007 D6).
    pub fn new(rows: Vec<ArchiveCandidateRow>, appliers: Vec<Arc<dyn DestinationApplier>>) -> Result<Self, ArchiveCandidateSetProblem> {
        for (index, row) in rows.iter().enumerate() {
            let reported = match &row.linkage {
                ArchiveCandidateLinkage::Backend(backend) => BackendCandidate::Backend(backend.id()),
                ArchiveCandidateLinkage::Delegate(delegate) => BackendCandidate::Delegate(delegate.id()),
                ArchiveCandidateLinkage::NotInThisBuild { .. } => row.candidate.clone(),
            };
            if reported != row.candidate {
                return Err(ArchiveCandidateSetProblem::RowReportsAnotherId { row: row.candidate.clone(), reported });
            }
            if rows[..index].iter().any(|earlier| earlier.candidate == row.candidate) {
                return Err(ArchiveCandidateSetProblem::DuplicateCandidate(row.candidate.clone()));
            }
        }

        for (index, applier) in appliers.iter().enumerate() {
            let id = applier.id();
            if appliers[..index].iter().any(|earlier| earlier.id() == id) {
                return Err(ArchiveCandidateSetProblem::DuplicateApplier(id));
            }
        }

        Ok(Self { rows, appliers })
    }

    /// The backend of that name, or `NotInThisBuild` with the row's reason, or
    /// with "this build has no candidate of that name". It is not yet known to
    /// be on this machine: ask its `presence`.
    pub fn backend(&self, id: &BackendId) -> Result<&dyn ArchiveBackend, BackendRefusal> {
        match self.linkage(&BackendCandidate::Backend(id.clone()))? {
            ArchiveCandidateLinkage::Backend(backend) => Ok(&**backend),
            other => unreachable!("`new` refuses a row whose object is not what it is for: {id:?} is {other:?}"),
        }
    }

    /// The delegate of that name; otherwise as [`backend`](Self::backend).
    pub fn delegate(&self, id: &ArchiveDelegateId) -> Result<&dyn ArchiveOperationDelegate, BackendRefusal> {
        match self.linkage(&BackendCandidate::Delegate(id.clone()))? {
            ArchiveCandidateLinkage::Delegate(delegate) => Ok(&**delegate),
            other => unreachable!("`new` refuses a row whose object is not what it is for: {id:?} is {other:?}"),
        }
    }

    /// Every row, the ones this build does not carry included: what a
    /// `ProbeBackends` job walks (0007 D4.7).
    pub fn rows(&self) -> &[ArchiveCandidateRow] {
        &self.rows
    }

    /// In 0007 D6's fixed order, which is the order they run in.
    pub fn appliers(&self) -> &[Arc<dyn DestinationApplier>] {
        &self.appliers
    }

    /// What is linked for `candidate`: never `NotInThisBuild`, which is the
    /// error.
    fn linkage(&self, candidate: &BackendCandidate) -> Result<&ArchiveCandidateLinkage, BackendRefusal> {
        match self.rows.iter().find(|row| row.candidate == *candidate).map(|row| &row.linkage) {
            Some(ArchiveCandidateLinkage::NotInThisBuild { because }) => Err(BackendRefusal::NotInThisBuild { because: (*because).to_owned() }),
            Some(linked) => Ok(linked),
            None => Err(BackendRefusal::NotInThisBuild { because: "this build has no candidate of that name".to_owned() }),
        }
    }
}

/// Why a set of candidates was refused (0012 C3): a mistake in the program
/// that made it. No ruling fixes the variants' shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveCandidateSetProblem {
    DuplicateCandidate(BackendCandidate),
    DuplicateApplier(DestinationApplierId),
    /// The row is for one candidate and the object in it says it is another,
    /// or is a delegate where the row names a backend.
    RowReportsAnotherId { row: BackendCandidate, reported: BackendCandidate },
}

impl fmt::Display for ArchiveCandidateSetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateCandidate(candidate) => write!(f, "two rows are for the {}; keep one", in_words(candidate)),
            Self::DuplicateApplier(DestinationApplierId(id)) => write!(f, "two destination appliers are called “{id}”; keep one, or rename one"),
            Self::RowReportsAnotherId { row, reported } => write!(
                f,
                "the row for the {} holds the {}; give the row the id its object reports",
                in_words(row),
                in_words(reported),
            ),
        }
    }
}

impl std::error::Error for ArchiveCandidateSetProblem {}

fn in_words(candidate: &BackendCandidate) -> String {
    match candidate {
        BackendCandidate::Backend(BackendId(id)) => format!("backend “{id}”"),
        BackendCandidate::Delegate(ArchiveDelegateId(id)) => format!("delegate “{id}”"),
    }
}
