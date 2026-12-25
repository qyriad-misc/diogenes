//! The rules that make the raw Qt/KF6 ABI usable from Rust: who owns an
//! object, how strings and lists cross, where callback state lives, and
//! proof of being on the GUI thread (0004 D3).
//!
//! It is app-independent and plan-independent: it depends on
//! `diogenes-kde-qt6c-sys` and on nothing else of ours, which
//! `cargo xtask layout --check` enforces.
//!
//! Nothing is implemented here yet: roadmap package M1.M
//! (`docs/roadmap.md`).

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
