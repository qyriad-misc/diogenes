//! The archive manager's behaviour, with no toolkit: its state, its
//! `update` (an exhaustive match over the app's operations) and the wiring
//! of effects to the job host (0009 D4; 0001 A4).
//!
//! `application` is the part the store calls inside `update`, on the UI
//! thread, and is held to the store's deny-lists; the effect wiring is
//! outside that module and is not (0011 D8.5).
//!
//! Nothing is implemented here yet: roadmap package M1.J
//! (`docs/roadmap.md`).

mod application;
