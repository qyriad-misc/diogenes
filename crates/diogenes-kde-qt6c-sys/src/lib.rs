//! The raw KDE binding: the vendored, generated C ABI over Qt 6 and KDE
//! Frameworks 6 (libqt6c units, unedited and hash-checked), the small
//! hand-written C++ supplement with its line budget, and the raw Rust
//! declarations for both (0004 D2, D4).
//!
//! The `core` and `gui` features of 0004 D2.8 arrive with the first units
//! (roadmap M1.M): `core` units link no GUI library, which is what lets the
//! job worker use KIO.
//!
//! The layer `ui-toolkit` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M1.M
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
