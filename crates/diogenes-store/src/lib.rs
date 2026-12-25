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
//! Its dependency on `diogenes-job-proto` is the one written exception to
//! "no UI crate depends on an engine crate" (0009 D4.4); see
//! `ARCHITECTURE.md`, C4 and C5.
//!
//! Nothing is implemented here yet: roadmap package M0.3b
//! (`docs/roadmap.md`).

// The store runs on the UI thread and may not block it (0003 D2.6). The
// deny-list these lints read is this crate's own `clippy.toml`;
// `cargo xtask layout --check` fails if this attribute is removed.
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
