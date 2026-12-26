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
    /// Folders that the job has made where they are to stay, of all that it makes if none of them
    /// is there yet (0036 section 1). Many can come before the first entry.
    pub folders: JobAmount,
    /// Files, links and folders that the job has taken back so far: what it had staged, and
    /// folders that it made and nothing came of. It is what still moves in a job that is
    /// `CleaningUp`, for a person and for the host, which ends a cancelled worker that has
    /// gone silent and not one that is at work (0036 §5).
    pub removed: u64,
}

impl JobProgressSnapshot {
    /// Whether making folders is all that there is to see of the job: some are made and more are
    /// to come, and of its entries nothing is done yet. Then a row says how many (0036 section 1).
    pub fn folders_being_made(&self) -> Option<JobAmount> {
        let JobAmount { done, total } = self.folders;
        let is_before_the_first_entry = self.entries.done == 0 && self.bytes.done == 0;
        let more_will_come = match total {
            JobTotal::Known(total) => done < total,
            JobTotal::AtLeast(_) | JobTotal::Unknown => true,
        };
        (is_before_the_first_entry && done > 0 && more_will_come).then_some(self.folders)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_told_of_only_until_there_is_something_else_to_tell() {
        let amount = |done, total| JobAmount { done, total };
        let nothing = amount(0, JobTotal::Known(9));
        let of = |folders| JobProgressSnapshot { bytes: nothing, entries: nothing, current_entry: None, bytes_per_second: None, folders, removed: 0 };
        let some = amount(12_000, JobTotal::Known(380_000));
        assert_eq!(of(some).folders_being_made(), Some(some));
        let of_unknown = amount(12_000, JobTotal::Unknown);
        assert_eq!(of(of_unknown).folders_being_made(), Some(of_unknown));

        assert_eq!(of(amount(0, JobTotal::Known(380_000))).folders_being_made(), None, "it has not begun with them");
        assert_eq!(of(amount(5, JobTotal::Known(5))).folders_being_made(), None, "they are all there");
        let one = amount(1, JobTotal::Known(9));
        assert_eq!(JobProgressSnapshot { entries: one, ..of(some) }.folders_being_made(), None);
        assert_eq!(JobProgressSnapshot { bytes: one, ..of(some) }.folders_being_made(), None);
    }
}
