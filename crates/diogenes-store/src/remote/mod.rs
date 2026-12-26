//! Requests and reads from other threads (0003 D8).
//!
//! The verbs that need more than this module, and what a script reads that is
//! neither an entry nor a selection, are roadmap package M4.A.

mod publication;
mod reply;

pub use publication::{DocumentPublication, PublishedListing};
pub use reply::{AwaitedJob, PendingOutcome, ReplySlot};

pub(crate) use reply::reply_pair;
