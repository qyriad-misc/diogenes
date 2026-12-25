//! The job hosts: `JobHost`, the host that spawns `diogenes-job` as a
//! worker process, the host that runs a job in-process, and the staging
//! journal (0008 §2, §5).
//!
//! It depends on the engine only for the in-process host, and on no toolkit
//! (0008 §2). Both hosts call `run_job`, so both know the same candidates
//! (0012 C3).
//!
//! Nothing is implemented here yet: roadmap package M0.3c (signatures), M1.I, M2.A
//! (`docs/roadmap.md`).
