//! The KDE Plasma realiser: executes a KDE Plasma plan against the
//! platform's own toolkit, and holds the UI-thread waker, the change sink
//! and the collection adapter (0001 D4; 0003 D9).
//!
//! It makes no idiom decision. It may not depend on an idiom crate or on
//! `diogenes-ui-hints`, so it cannot name a rule or a hint to branch on; if
//! it seems to need one, the plan is missing a noun (0001 D4.4).
//!
//! Its toolkit is `diogenes-kde-toolkit`, and only that: the raw binding
//! beneath it, `diogenes-kde-qt6c-sys`, is not a dependency of this crate
//! (0004 D2.3), so that every Qt object the realiser holds is held under the
//! toolkit crate's ownership and threading rules (0004 D3).
//!
//! [`collection`] shows a collection of a document; the shell around it is roadmap
//! package M1.N's (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]

pub mod collection;
