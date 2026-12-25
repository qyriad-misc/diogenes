//! The store: the one place state lives, on the UI thread. What a user did
//! arrives as an intent, what a worker reports arrives as a message, `update`
//! answers with effects, and each turn hands one `StoreTurn` to the
//! realiser's change sink (0003).
//!
//! What it holds is bounded by the definition and by the user's gestures,
//! never by the size of a document: document-sized data lives in immutable
//! snapshots built on worker threads (0003 D2). It has no platform
//! dependency and may not block (0003 D2.6).
//!
//! Three of its dependencies are written exceptions to "no UI crate
//! depends on an engine crate" (0009 D4.4; 0012 E3): `diogenes-job-model`
//! (the job vocabulary views read), `diogenes-job-proto` (messages carry
//! job events, and the store provides the one `JobObserver`) and
//! `diogenes-archive-model` (entries, the seal, the backend resolution).
//! What a realiser is handed about a job is made of job-model, ui-model and
//! store types only: realisers name job types as `diogenes_store::job::…`,
//! the one place the store re-exports anything of the engine's (0012 E4, E5).
//!
//! Nothing is implemented here yet: roadmap package M0.3b
//! (`docs/roadmap.md`).

// The store runs on the UI thread and may not block it (0003 D2.6). The
// deny-list these lints read is this crate's own `clippy.toml`;
// `cargo xtask layout --check` fails if this attribute is removed.
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
