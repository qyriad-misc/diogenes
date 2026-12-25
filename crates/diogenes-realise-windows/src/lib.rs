//! The Windows realiser: executes a Windows plan against the
//! platform's own toolkit, and holds the UI-thread waker, the change sink
//! and the collection adapter (0001 D4; 0003 D9).
//!
//! It makes no idiom decision. It may not depend on an idiom crate or on
//! `diogenes-ui-hints`, so it cannot name a rule or a hint to branch on; if
//! it seems to need one, the plan is missing a noun (0001 D4.4).
//!
//! Its toolkit is `diogenes-winui-sys` and the `windows` crate (0005 D7).
//!
//! Nothing is implemented here yet: roadmap package M8.Win-b to M8.Win-f
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "windows")]
