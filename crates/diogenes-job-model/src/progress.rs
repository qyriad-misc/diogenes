//! How far along a job is, for showing.

use serde::{Deserialize, Serialize};

/// Where the job has got to. A sample of the present, not an increment.
///
/// That is why it, alone of everything a job reports, may be dropped: the
/// next snapshot replaces the last, so losing one loses nothing, while a
/// queue of them would make a slow view fall behind the job. Events are never
/// dropped, because each says something no later one repeats (0008 §3).
///
/// Bytes *and* entries, always both: one huge file and a million tiny ones
/// each look stuck by the other's measure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobProgressSnapshot {
    /// Uncompressed payload: written when extracting, consumed when adding.
    pub bytes: JobAmount,
    /// Entries whose processing has ended: committed, skipped or failed.
    pub entries: JobAmount,
    /// An entry being worked on at the moment of the sample, not a log of
    /// them. A label and not the archive's own record of the entry, so that
    /// a view needs no archive vocabulary (0012 C5.2).
    pub current_entry: Option<JobItemLabel>,
    /// Smoothed by the engine. `None` until there is enough to go on. How
    /// (and whether) to say "time remaining" is each platform's idiom.
    pub bytes_per_second: Option<u64>,
    /// Files, links and folders that the job has taken back so far: what it had staged, and
    /// folders that it made and nothing came of. It is what still moves in a job that is
    /// `CleaningUp`, for a person and for the host, which ends a cancelled worker that has
    /// gone silent and not one that is at work (0036 §5).
    pub removed: u64,
}

/// So much, out of so much (0008 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAmount {
    pub done: u64,
    pub total: JobTotal,
}

/// What is known about a total. Three answers and not an `Option`, so that a
/// view never shows a percentage of a number that is still growing (0008 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobTotal {
    Known(u64),
    /// At least this much so far: a stream still being read.
    AtLeast(u64),
    Unknown,
}

/// What to call an item when showing it. Never parsed, never fed back to a
/// backend. For an archive entry it is `EntryPath.decoded` (0012 C5.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobItemLabel(pub String);
