//! The archive manager as the store sees it: `ArchiverApplication`, the
//! app's implementation of the store's `StoreApplication` (0011).
//!
//! The store calls this inside `update`, on the UI thread and inside the
//! store's time budget, so this module is held to the store's own rule: no
//! file system, no network, no blocking wait (0003 D2.6; 0011 D8.5).
//! `../clippy.toml` is a copy of the store's deny-list, which `cargo xtask
//! layout --check` compares, and the attribute below turns its lints on for
//! this module alone. Whatever must wait is returned as an effect.
//!
//! Nothing is implemented here yet: roadmap package M1.J (`docs/roadmap.md`).

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
