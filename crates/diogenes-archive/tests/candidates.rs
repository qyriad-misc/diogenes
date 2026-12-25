//! What a candidate set refuses, and what it answers (0012 C3).

use std::sync::Arc;

use diogenes_archive::testing::{ToyArchiveBackend, ToyArchiveDelegate, ToyDestinationApplier};
use diogenes_archive::{ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet, ArchiveCandidateSetProblem, DestinationApplier};
use diogenes_archive_model::{ArchiveDelegateId, BackendCandidate, BackendId, BackendRefusal};
use diogenes_job_proto::DestinationApplierId;

fn backend(id: &str) -> BackendCandidate {
    BackendCandidate::Backend(BackendId(id.to_owned()))
}

fn delegate(id: &str) -> BackendCandidate {
    BackendCandidate::Delegate(ArchiveDelegateId(id.to_owned()))
}

fn row(candidate: BackendCandidate, linkage: ArchiveCandidateLinkage) -> ArchiveCandidateRow {
    ArchiveCandidateRow { candidate, linkage }
}

fn linked_backend(id: &str) -> ArchiveCandidateLinkage {
    ArchiveCandidateLinkage::Backend(Arc::new(ToyArchiveBackend::new(id)))
}

fn linked_delegate(id: &str) -> ArchiveCandidateLinkage {
    ArchiveCandidateLinkage::Delegate(Arc::new(ToyArchiveDelegate::new(id)))
}

const ABSENT: ArchiveCandidateLinkage = ArchiveCandidateLinkage::NotInThisBuild { because: "feature x is off" };

#[test]
fn a_candidate_is_found_by_its_id_and_its_kind() {
    // One id for a backend and a delegate is two candidates.
    let set = ArchiveCandidateSet::new(
        vec![row(backend("toy"), linked_backend("toy")), row(delegate("toy"), linked_delegate("toy")), row(backend("off"), ABSENT)],
        vec![],
    )
    .unwrap();

    assert_eq!(set.backend(&BackendId("toy".to_owned())).unwrap().id(), BackendId("toy".to_owned()));
    assert_eq!(set.delegate(&ArchiveDelegateId("toy".to_owned())).unwrap().id(), ArchiveDelegateId("toy".to_owned()));
    assert_eq!(set.rows().len(), 3);
}

#[test]
fn a_lookup_that_finds_nothing_says_why() {
    let set = ArchiveCandidateSet::new(vec![row(backend("off"), ABSENT)], vec![]).unwrap();
    let because = |because: &str| BackendRefusal::NotInThisBuild { because: because.to_owned() };

    assert_eq!(set.backend(&BackendId("off".to_owned())).unwrap_err(), because("feature x is off"));
    assert_eq!(set.backend(&BackendId("unheard-of".to_owned())).unwrap_err(), because("this build has no candidate of that name"));
    // It is a backend's row, so there is no such delegate.
    assert_eq!(set.delegate(&ArchiveDelegateId("off".to_owned())).unwrap_err(), because("this build has no candidate of that name"));
}

#[test]
fn a_second_row_for_a_candidate_is_refused_whatever_it_holds() {
    for second in [linked_backend("toy"), ABSENT] {
        let problem = ArchiveCandidateSet::new(vec![row(backend("toy"), linked_backend("toy")), row(backend("toy"), second)], vec![]).unwrap_err();
        assert_eq!(problem, ArchiveCandidateSetProblem::DuplicateCandidate(backend("toy")));
        assert_eq!(problem.to_string(), "two rows are for the backend “toy”; keep one");
    }
}

#[test]
fn a_row_whose_object_is_another_candidate_is_refused() {
    for (named, linkage, reported) in [
        (backend("a"), linked_backend("b"), backend("b")),
        (delegate("a"), linked_delegate("b"), delegate("b")),
        // The right id on the wrong kind of thing.
        (backend("a"), linked_delegate("a"), delegate("a")),
        (delegate("a"), linked_backend("a"), backend("a")),
    ] {
        let problem = ArchiveCandidateSet::new(vec![row(named.clone(), linkage)], vec![]).unwrap_err();
        assert_eq!(problem, ArchiveCandidateSetProblem::RowReportsAnotherId { row: named, reported });
    }
}

#[test]
fn appliers_keep_their_order_and_have_one_name_each() {
    let applier = |id: &str| Arc::new(ToyDestinationApplier::new(id)) as Arc<dyn DestinationApplier>;

    let set = ArchiveCandidateSet::new(vec![], vec![applier("second-by-name"), applier("first-by-name")]).unwrap();
    let ids: Vec<String> = set.appliers().iter().map(|applier| applier.id().0).collect();
    assert_eq!(ids, ["second-by-name", "first-by-name"]);

    let problem = ArchiveCandidateSet::new(vec![], vec![applier("a"), applier("b"), applier("a")]).unwrap_err();
    assert_eq!(problem, ArchiveCandidateSetProblem::DuplicateApplier(DestinationApplierId("a".to_owned())));
}
