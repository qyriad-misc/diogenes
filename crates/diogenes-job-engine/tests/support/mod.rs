//! Sets of candidates, and backends that misbehave.

mod fakes;

use std::sync::Arc;

use diogenes_archive::{ArchiveBackend, ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet};
use diogenes_archive_model::BackendCandidate;

pub use fakes::{CarelessZipBackend, ComparingBackend, ComparisonEnding, EndlessBackend, Gate, MisbehavingBackend, Misbehaviour};

pub fn linked(backend: impl ArchiveBackend + 'static) -> ArchiveCandidateRow {
    ArchiveCandidateRow { candidate: BackendCandidate::Backend(backend.id()), linkage: ArchiveCandidateLinkage::Backend(Arc::new(backend)) }
}

pub fn set(rows: impl IntoIterator<Item = ArchiveCandidateRow>) -> ArchiveCandidateSet {
    ArchiveCandidateSet::new(rows.into_iter().collect(), vec![]).unwrap()
}
