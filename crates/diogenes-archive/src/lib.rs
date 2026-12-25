//! What an archive backend is: the traits for an entry-level backend, a
//! whole-verb delegate and a destination applier, and the resolution of an
//! ordered chain of candidates by trying them against the actual file
//! (0007 D3–D4).
//!
//! It also declares what a backend is handed while it works
//! (`JobStageContext`, constructed by the engine) and the candidate set
//! (`ArchiveCandidateSet`: ids to code, for the process a job runs in), so
//! that a backend names both without linking the engine (0012 C2, C3).
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M0.3c
//! (`docs/roadmap.md`).
