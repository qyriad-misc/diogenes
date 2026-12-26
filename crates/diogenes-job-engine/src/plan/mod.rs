//! What a job's shape is decided from (0008 §4). None of this leaves the
//! engine; the decision does, as `JobExecutionPlan`.

use std::fmt::Debug;
use std::num::NonZeroU32;

use diogenes_archive_model::{ArchiveReported, EntryIndependence};
use diogenes_job_proto::JobExecutionPlan;

/// Decides how a job is carried out (0008 §4).
///
/// Pure: the same facts give the same plan, whatever machine it runs on. It
/// does no I/O and asks the system nothing, because the engine already has, so
/// that the plan for a Windows machine with 64 cores can be tested anywhere
/// (0016 item 4). Every decision gets a `JobPlanReason`. The caller's
/// `JobPlanOverrides` are the engine's to apply afterwards; a planner never sees
/// them.
pub trait JobExecutionPlanner: Debug {
    fn plan(&self, facts: &JobPlanFacts) -> JobExecutionPlan;
}

/// What is known when a job is planned: everything 0008 §4's and §5's tables
/// read (0016 item 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobPlanFacts {
    /// `None`: no archive is read, because the job makes a new one.
    pub archive: Option<JobOpenedArchiveFacts>,
    /// Of the entries this job is about.
    pub entry_sizes: JobEntrySizeHistogram,
    /// Where the job reads: the archive, or on add the input files.
    pub source: JobDeviceFacts,
    /// `None`: the job writes nothing (`List`, `Test`).
    pub output: Option<JobOutputFacts>,
    pub machine: JobMachineFacts,
}

/// How the entries of the opened archive can be reached. Two facts, because an
/// archive of independent entries does not help if the backend that opened it
/// only streams, as libarchive does with a zip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobOpenedArchiveFacts {
    /// From `ArchiveSessionFacts`, so of the archive and not of its format (0008
    /// A2).
    pub independence: EntryIndependence,
    /// `ArchiveSession::indexed` is `Some`. Without it there is no fan-out.
    pub indexed: bool,
}

/// Where a job writes, and what: what the commit unit and the durability follow
/// from (0008 §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobOutputFacts {
    pub device: JobDeviceFacts,
    pub kind: JobOutputKind,
    /// The place the host named for staging could be made, on the output's own
    /// volume. If not, only `InPlaceBestEffort` is left (0008 §5 G4).
    pub can_stage: bool,
}

/// What a job's output becomes part of (0008 §5's table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobOutputKind {
    /// Everything lies in one folder that does not exist yet, so one rename
    /// commits it all.
    NewFolder,
    /// Files among others that are there already.
    ExistingFolder,
    NewArchive,
    /// The one archive the person had: losing it would lose what is in it.
    ReplacedArchive,
}

/// What the machine contributes. A value, so that a test can be about another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobMachineFacts {
    /// That this process may use.
    pub cores: NonZeroU32,
    /// Closing a written file can take long, because a virus scanner reads it
    /// then: Windows (0008 §4, "Close pool"). The effect and not the platform,
    /// which is all a planner needs of it.
    pub closing_is_slow: bool,
}

impl JobMachineFacts {
    /// The machine this runs on. If it does not say how many cores it has: one.
    pub fn here() -> Self {
        let cores = std::thread::available_parallelism().ok().and_then(|cores| NonZeroU32::try_from(cores).ok());
        Self { cores: cores.unwrap_or(NonZeroU32::MIN), closing_is_slow: cfg!(windows) }
    }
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
