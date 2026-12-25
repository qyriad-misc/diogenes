//! The raw Windows App SDK binding: committed `windows-bindgen` output,
//! and nothing hand-written (0005 D7, D9).
//!
//! The layer `ui-toolkit` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M8.Win-a
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "windows")]
