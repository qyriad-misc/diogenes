//! The first thing said, each way.

use serde::{Deserialize, Serialize};

/// "This is the build I am" (0008 §2). Compared before anything else is read;
/// different ids are `JobStartError::BuildMismatch`.
///
/// The only type here that two *different* builds may have to understand.
/// `build_id` therefore stays the first field and stays a string: then any
/// build can read any other's hello far enough to say whose it is, even if a
/// later one adds fields after it. A mismatch the person can act on is the
/// point; "the frame did not decode" would not be one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobHello {
    pub build_id: String,
}
