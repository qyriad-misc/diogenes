//! The `kde-kio-archive` archive backend. One crate per backend or delegate, named by
//! its id in 0007 verbatim (0009 D4.3); 0007 D1 and D3 say what this one is
//! and what it must refuse.
//!
//! It links QtCore and KIO core (through the `core` units of
//! `diogenes-kde-qt6c-sys`), which is why `diogenes-archive-candidates`
//! links it behind a Cargo feature: a `cfg` cannot tell KDE from GNOME
//! (0009 D4.3; 0012 C3). It is the
//! one backend that links a platform library, so it is not a default member
//! (0009 D4.6).
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M6.F
//! (`docs/roadmap.md`).
