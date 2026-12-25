//! The one list of the archive backends this build carries:
//! [`linked_archive_candidates`], built once per process (0012 C3).
//!
//! Backends are crates, not features (0009 D4.3), and this crate is where
//! they are linked: the floor everywhere; the `dlopen` backends on every
//! Linux build, and libarchive on macOS too (0016 item 5); the macOS and Windows
//! delegates on their own OS; and
//! `kde-kio-archive` behind this crate's one Cargo feature. Every candidate
//! 0007 D1 names for a platform has a row on that platform, built or
//! `NotInThisBuild`.
//!
//! The engine runs every job among this set, in the worker process and
//! in-process alike, so both hosts know the same candidates and no
//! composition root registers anything (0012 C3).
//!
//! **To land a backend**, change its row below from `not_built` to an
//! [`ArchiveCandidateRow`] with the object, and nothing else here
//! (`docs/roadmap.md`, "How to use this file").
//!
//! The layer `engine` is 0012's.

use std::sync::{Arc, LazyLock};

use diogenes_archive::{ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet, DestinationApplier};
use diogenes_archive_model::{ArchiveDelegateId, BackendCandidate, BackendId};
use diogenes_backend_rust_zip::RustZipBackend;

/// The only list of what this build carries. Built once per process (0012 C3).
///
/// Building it loads nothing and does no I/O: a facility is looked for when its
/// `presence` is asked. So this may be called on any thread.
pub fn linked_archive_candidates() -> &'static ArchiveCandidateSet {
    static LINKED: LazyLock<ArchiveCandidateSet> = LazyLock::new(|| {
        ArchiveCandidateSet::new(rows(), appliers()).unwrap_or_else(|problem| {
            panic!("the candidate list in crates/diogenes-archive-candidates/src/lib.rs is wrong: {problem}")
        })
    });
    &LINKED
}

/// One row for each candidate of 0007 D1 on this platform. On Linux that is
/// GNOME's and KDE's together: which is consulted is a rule's to say, not the
/// link's (0009 D4.3).
fn rows() -> Vec<ArchiveCandidateRow> {
    Vec::from([
        // The floor, on every platform.
        ArchiveCandidateRow { candidate: backend("rust-zip"), linkage: ArchiveCandidateLinkage::Backend(Arc::new(RustZipBackend)) },
        not_built(backend("rust-tar"), "the rust-tar backend is not written yet (roadmap package M6.A)"),
        not_built(backend("rust-7z"), "the rust-7z backend is not written yet (roadmap package M6.H)"),

        // Loaded at run time (0007 D7).
        // On macOS it is the system's own copy, which Apple treats as private:
        // an App Store build excludes the candidate, in a rule and not here
        // (0007 D4, note 1; 0016 item 5).
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        not_built(backend("libarchive"), "the libarchive backend is not written yet (roadmap package M6.B)"),
        #[cfg(target_os = "linux")]
        not_built(delegate("gnome-autoar"), "the gnome-autoar delegate is not written yet (roadmap package M6.E)"),

        // Behind a feature, because it links QtCore and KIO core.
        #[cfg(all(target_os = "linux", feature = "kde-kio-archive"))]
        not_built(backend("kde-kio-archive"), "the kde-kio-archive backend is not written yet (roadmap package M6.F)"),
        #[cfg(all(target_os = "linux", not(feature = "kde-kio-archive")))]
        not_built(backend("kde-kio-archive"), "feature kde-kio-archive is off"),

        // The platforms' own programs, run as children.
        #[cfg(target_os = "macos")]
        not_built(delegate("macos-ditto"), "the macos-ditto delegate is not written yet (roadmap package M6.L)"),
        #[cfg(target_os = "windows")]
        not_built(delegate("windows-tar-exe"), "the windows-tar-exe delegate is not written yet (roadmap package M6.M)"),
    ])
}

/// In 0007 D6's fixed order. None is written, and which crate each belongs in
/// is not ruled (0007 "Amendments", 13; roadmap package M6.G).
fn appliers() -> Vec<Arc<dyn DestinationApplier>> {
    Vec::new()
}

fn backend(id: &str) -> BackendCandidate {
    BackendCandidate::Backend(BackendId(id.to_owned()))
}

fn delegate(id: &str) -> BackendCandidate {
    BackendCandidate::Delegate(ArchiveDelegateId(id.to_owned()))
}

/// `because` is shown to people, in the place of the backend.
fn not_built(candidate: BackendCandidate, because: &'static str) -> ArchiveCandidateRow {
    ArchiveCandidateRow { candidate, linkage: ArchiveCandidateLinkage::NotInThisBuild { because } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0012 C3: every candidate 0007 D1 names for a platform has a row on it.
    /// The table is 0007's, so that a row lost under a `cfg` is noticed.
    #[test]
    fn every_candidate_0007_names_for_this_platform_has_a_row() {
        let platform_specific = match std::env::consts::OS {
            "linux" => vec![backend("libarchive"), backend("kde-kio-archive"), delegate("gnome-autoar")],
            "macos" => vec![backend("libarchive"), delegate("macos-ditto")],
            "windows" => vec![delegate("windows-tar-exe")],
            other => panic!("0007 D1 names no candidates for {other}"),
        };
        let mut expected = vec![backend("rust-zip"), backend("rust-tar"), backend("rust-7z")];
        expected.extend(platform_specific);
        expected.sort();

        let mut listed: Vec<BackendCandidate> = linked_archive_candidates().rows().iter().map(|row| row.candidate.clone()).collect();
        listed.sort();
        assert_eq!(listed, expected);
    }

    #[test]
    fn the_list_is_built_once() {
        assert!(std::ptr::eq(linked_archive_candidates(), linked_archive_candidates()));
    }
}
