//! The GNOME realiser: executes a GNOME plan against the
//! platform's own toolkit, and holds the UI-thread waker, the change sink
//! and the collection adapter (0001 D4; 0003 D9).
//!
//! It makes no idiom decision. It may not depend on an idiom crate or on
//! `diogenes-ui-hints`, so it cannot name a rule or a hint to branch on; if
//! it seems to need one, the plan is missing a noun (0001 D4.4).
//!
//! Its toolkit is the `gtk4` and `libadwaita` crates, and every widget is built
//! in Rust (0010 D1).
//!
//! What exists: [`collection`] (roadmap M1.L). The shell around it (window,
//! header bar, menus, waker, change sink) is roadmap package M1.K and is not
//! written; [`collection`] says what it asks of it.

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]

pub mod collection;
