//! The Windows shell extension: a `cdylib` that puts the app's verbs in
//! File Explorer's context menu through `IExplorerCommand`. It links no UI
//! toolkit (0005 D8–D9).
//!
//! The layer `product-binary` is `ARCHITECTURE.md`'s assignment (G8); no
//! ruling states it. 0009 D4.5 says what a product *binary* does when built
//! for the wrong OS; for this library, which has no `main`, no ruling does,
//! and it is empty there like a toolkit crate.
//!
//! Nothing is implemented here yet: roadmap package M8.Win-g
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "windows")]
