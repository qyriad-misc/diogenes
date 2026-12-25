//! Archive vocabulary as data: backend and format identities, what a
//! backend offers and what one opened archive is observed to be, entry
//! records and references, and the pure functions over them, `choose_backend`
//! among them (0007 D2, D4–D6).
//!
//! Nothing but serde, std and `diogenes-job-model`, so that every value
//! here can cross the job boundary (0007 A1; 0008 §2; 0012 C1). The wire
//! path types are declared below this crate, in `diogenes-job-model`, and
//! are named from there: nothing is re-exported (0012 E1).
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.
//!
//! Nothing is implemented here yet: roadmap package M0.2b
//! (`docs/roadmap.md`).
