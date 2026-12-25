//! The job vocabulary a supervisor, a view and a commander read: job and
//! prompt ids, wire paths, commands and controls, states, progress, the
//! questions a job asks and the facts it shows about a file (0012, "The
//! crates"; C1, C5).
//!
//! A type lives here if and only if a realiser reads it through the store,
//! or a platform facility sends it, or the archive data crate must name it,
//! **and** it names no type of `diogenes-archive-model`. Cargo proves the
//! second half: this crate has no workspace dependency (0012 E2), and
//! `cargo xtask layout --check` fails if it gains one. That is what lets a
//! realiser, and an application with no archives, show a job without
//! archive vocabulary in its closure. Everything else that crosses the
//! worker boundary is in `diogenes-job-proto`.
//!
//! serde and std, like the other two data crates; no `Instant`, closure or
//! `Arc` (0012 C4).
//!
//! The layer `engine` is 0012's.
//!
//! Nothing is implemented here yet: roadmap package M0.2b
//! (`docs/roadmap.md`).
