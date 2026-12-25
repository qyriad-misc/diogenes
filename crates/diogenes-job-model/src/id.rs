//! What a job, and a question a job asks, are called.

use serde::{Deserialize, Serialize};

/// Which job. Unique across app instances, because two of them may share a
/// destination folder and a journal directory (0008 §3, §5).
///
/// The store assigns it: its instance nonce in the high 64 bits, a counter in
/// the low (0008 A18; 0011 D1, D5). Nothing else invents one.
///
/// In JSON it is a number of up to 128 bits. serde reads it back exactly;
/// JavaScript, and tools that hold numbers as doubles, do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JobId(pub u128);

/// Which of one job's questions. Meaningful only beside that job's
/// [`JobId`]; an answer names it so that an answer to a question since
/// withdrawn cannot land on a later one (0008 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JobPromptId(pub u64);
