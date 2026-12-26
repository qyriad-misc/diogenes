//! How a job runs: the threads that work, the one that supervises them, and what
//! they say to each other (0008 §1.1, §3).

mod accounting;
pub(crate) mod control;
pub(crate) mod extract;
mod ledger;
mod queue;
mod rate;
pub(crate) mod stage;
mod threads;
