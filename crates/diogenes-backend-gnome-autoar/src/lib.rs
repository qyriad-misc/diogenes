//! The `gnome-autoar` archive backend. One crate per backend or delegate, named by
//! its id in 0007 verbatim (0009 D4.3); 0007 D1 and D3 say what this one is
//! and what it must refuse.
//!
//! The library is opened with `dlopen` and has no link-time dependency (0007 D7).
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M6.E
//! (`docs/roadmap.md`).
