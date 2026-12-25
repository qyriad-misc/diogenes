//! What a job's shape is decided from (0008 §4). None of this leaves the
//! engine; the decision does, as `JobExecutionPlan`.

use std::fmt::Debug;

use diogenes_archive_model::{ArchiveReported, EntryIndependence};
use diogenes_job_proto::JobExecutionPlan;

/// Decides how a job is carried out (0008 §4).
///
/// Pure: the same planner and facts give the same plan, and it does no I/O,
/// because the engine has already asked the devices. Every decision gets a
/// `JobPlanReason`. The caller's `JobPlanOverrides` are the engine's to apply
/// afterwards; a planner never sees them.
///
/// The facts are the archive and the devices. What else 0008 §4's table reads,
/// the number of cores and the platform's closing threads among them, belongs
/// to the planner's own value.
pub trait JobExecutionPlanner: Debug {
    fn plan(&self, facts: &JobPlanFacts) -> JobExecutionPlan;
}

/// What is known when a job is planned (0008 §4, which lists these three; the
/// fields' shapes are fixed by no ruling).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobPlanFacts {
    /// From the opened archive's `ArchiveSessionFacts`, so per archive and not
    /// per format (0008 A2).
    pub independence: EntryIndependence,
    /// Of the entries this job is about.
    pub entry_sizes: JobEntrySizeHistogram,
    /// Where the job reads: the archive, or on add the input files.
    pub source: JobDeviceFacts,
    /// `None`: the job writes nothing (`List`, `Test`).
    pub destination: Option<JobDeviceFacts>,
}

/// How the entries of a job are spread over sizes: whether it is many small
/// ones, one huge one, or both. No ruling fixes this shape: counts by power of
/// two, of a constant size whatever the archive's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobEntrySizeHistogram {
    /// `[0]` counts empty entries; `[n]` those of 2ⁿ⁻¹ bytes or more and less
    /// than 2ⁿ.
    pub by_bit_length: [u64; 65],
    /// Entries whose size the archive or the backend did not give.
    pub unknown: u64,
}

impl JobEntrySizeHistogram {
    pub const EMPTY: Self = Self { by_bit_length: [0; 65], unknown: 0 };

    /// Counts one entry.
    pub fn add(&mut self, size: ArchiveReported<u64>) {
        match size {
            ArchiveReported::Reported(bytes) => self.by_bit_length[(u64::BITS - bytes.leading_zeros()) as usize] += 1,
            ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => self.unknown += 1,
        }
    }
}

/// What a device said about itself, or would not (0008 §4). `Default` is a
/// device that said nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct JobDeviceFacts {
    /// Reading in many places at once is slower than in one: a spinning disk.
    pub seek_penalty: JobDeviceAnswer,
    /// On the other side of a network.
    pub remote: JobDeviceAnswer,
    /// It can rename a file only if the new name is free, in one step. Without
    /// that the guarantees of 0008 §5 degrade (G4).
    pub atomic_no_replace: JobDeviceAnswer,
}

/// "Each Yes | No | Unknown" (0008 §4, which does not name the type). Not an
/// `Option<bool>`, because a rule must say what it does with each: an unknown
/// seek penalty has a row of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum JobDeviceAnswer {
    Yes,
    No,
    #[default]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_power_of_two_starts_a_bucket() {
        let mut sizes = JobEntrySizeHistogram::EMPTY;
        for bytes in [0, 1, 2, 3, 4, u64::MAX] {
            sizes.add(ArchiveReported::Reported(bytes));
        }
        sizes.add(ArchiveReported::NotStored);
        sizes.add(ArchiveReported::NotReportedByBackend);

        assert_eq!(sizes.by_bit_length[..5], [1, 1, 2, 1, 0]);
        assert_eq!(sizes.by_bit_length[64], 1);
        assert_eq!(sizes.unknown, 2);
    }
}
