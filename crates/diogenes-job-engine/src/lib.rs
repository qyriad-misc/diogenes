//! The job engine: `run_job`, the pipelines that read an archive and write
//! a destination, the planner that tells many small entries from one huge
//! one, and the primitives by which output leaves staging (0008 §2–§5).
//!
//! It knows no host and no toolkit (0008 §2). It runs every job among the
//! candidates of `diogenes-archive-candidates` (`run_job`), or among a set
//! a caller who knows better hands it (`run_job_among`) (0012 C3).
//!
//! Nothing is implemented here yet: roadmap package M0.3c (signatures), M1.I, M2.B to M2.D
//! (`docs/roadmap.md`).
