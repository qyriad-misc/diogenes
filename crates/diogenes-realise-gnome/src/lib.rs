//! The GNOME realiser: executes a GNOME plan against the
//! platform's own toolkit, and holds the UI-thread waker, the change sink
//! and the collection adapter (0001 D4; 0003 D9).
//!
//! It makes no idiom decision. It may not depend on an idiom crate or on
//! `diogenes-ui-hints`, so it cannot name a rule or a hint to branch on; if
//! it seems to need one, the plan is missing a noun (0001 D4.4).
//!
//! Its toolkit is the `gtk4` and `libadwaita` crates (provisional: `ARCHITECTURE.md`, G1).
//!
//! Nothing is implemented here yet: roadmap package M1.K, M1.L
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
