//! The Windows automation surface: an `IDispatch` local server whose
//! DISPIDs come from the plan's artifact, so that the object model scripts
//! see is a projection of the same definition as the menus (0005 D9;
//! 0002 D2).
//!
//! The layer `ui-toolkit` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M8.Win-g
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "windows")]
