//! The one list of the archive backends this build carries:
//! `linked_archive_candidates()`, built once per process (0012 C3).
//!
//! Backends are crates, not features (0009 D4.3), and this crate is where
//! they are linked: the floor everywhere; the `dlopen` backends on every
//! Linux build; the macOS and Windows delegates on their own OS; and
//! `kde-kio-archive` behind this crate's one Cargo feature. Every candidate
//! 0007 D1 names for a platform has a row on that platform, built or
//! `NotInThisBuild`.
//!
//! The engine runs every job among this set, in the worker process and
//! in-process alike, so both hosts know the same candidates and no
//! composition root registers anything (0012 C3).
//!
//! The layer `engine` is 0012's.
//!
//! Nothing is implemented here yet: roadmap package M0.3c lands the
//! signature (`docs/roadmap.md`; 0012 "For M0").
