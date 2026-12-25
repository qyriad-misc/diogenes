//! The `windows-tar-exe` archive backend. One crate per backend or delegate, named by
//! its id in 0007 verbatim (0009 D4.3); 0007 D1 and D3 say what this one is
//! and what it must refuse.
//!
//! It runs a subprocess and links nothing; it can extract everything and
//! nothing less (0007 D1).
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet, and no package of `docs/roadmap.md`
//! owns this crate.
