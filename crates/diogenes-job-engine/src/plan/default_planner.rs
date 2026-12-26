//! 0008 §4's table, as a function.

use std::num::NonZeroU32;

use diogenes_archive_model::EntryIndependence;
use diogenes_job_proto::{JobCommitUnit, JobDurability, JobExecutionPlan, JobPipelineShape, JobPlanReason};

use super::{JobDeviceAnswer, JobDeviceFacts, JobEntrySizeHistogram, JobExecutionPlanner, JobOutputKind, JobPlanFacts};

/// Entries this large go through the stream lane (0008 §4).
const STREAM_THRESHOLD: u64 = 64 * 1024 * 1024;
/// Bytes in a chunk, and chunks in flight: 8 MiB for a lane, whatever the entry's
/// size (0008 §4).
const CHUNK: u32 = 1024 * 1024;
const DEPTH: u32 = 8;

/// The most threads that write at once where nothing speaks against many (0008 §4).
const MOST_WORKERS: u32 = 8;
/// And behind one decoder, which is seldom faster than a few files can be made.
const MOST_WRITERS_BEHIND_ONE_DECODER: u32 = 4;

/// The planner this crate ships: 0008 §4's table, with 0016 item 4's facts.
///
/// The numbers are first defaults, and what was measured of them is in
/// `docs/research/extraction-throughput.md`. Each can be overridden for a job
/// (`JobPlanOverrides`).
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultJobExecutionPlanner;

impl JobExecutionPlanner for DefaultJobExecutionPlanner {
    fn plan(&self, facts: &JobPlanFacts) -> JobExecutionPlan {
        let mut reasons = Vec::new();
        let shape = shape(facts, &mut reasons);
        let (commit, durability) = leaving_staging(facts, &mut reasons);

        let large = facts.entry_sizes.at_least(STREAM_THRESHOLD);
        if large > 0 && matches!(shape, JobPipelineShape::PerEntryFanOut { .. }) {
            because(&mut reasons, format!("{large} of the entries one after another through the stream lane: they are of {} MiB or more", STREAM_THRESHOLD >> 20));
        }
        JobExecutionPlan { shape, stream_threshold: STREAM_THRESHOLD, chunk: CHUNK, depth: DEPTH, commit, durability, reasons }
    }
}

fn because(reasons: &mut Vec<JobPlanReason>, reason: impl Into<String>) {
    reasons.push(JobPlanReason(reason.into()));
}

fn shape(facts: &JobPlanFacts, reasons: &mut Vec<JobPlanReason>) -> JobPipelineShape {
    // What is written to decides. A job that writes nothing has only what it reads,
    // and one that makes an archive has one writer whatever the disk is.
    let extracts_to = facts.output.filter(|output| matches!(output.kind, JobOutputKind::NewFolder | JobOutputKind::ExistingFolder));
    let (device, called) = match extracts_to {
        Some(output) => (output.device, "destination"),
        None => (facts.source, "source"),
    };
    let (at_once, why) = threads_for(device, called, facts.machine.cores);

    let one_after_another = match facts.archive {
        None => None,
        Some(archive) => match (archive.independence, archive.indexed) {
            (EntryIndependence::Independent, true) => None,
            (EntryIndependence::Independent, false) => Some("whoever reads this archive can only read it from start to end"),
            (EntryIndependence::SolidBlocks, _) => Some("the archive's entries were compressed together"),
            (EntryIndependence::Sequential, _) => Some("in this archive each entry comes after all the data before it"),
        },
    };
    if let Some(one_after_another) = one_after_another {
        because(reasons, format!("one decoder, in archive order: {one_after_another}"));
        let writers = if facts.output.is_some() { at_once.min(MOST_WRITERS_BEHIND_ONE_DECODER) } else { 0 };
        if writers > 0 {
            because(reasons, format!("{} behind it: {why}", counted(writers, "writer")));
        }
        return JobPipelineShape::SequentialDecode { writers };
    }

    let small = facts.entry_sizes.count() - facts.entry_sizes.at_least(STREAM_THRESHOLD);
    let useful = u32::try_from(small).unwrap_or(u32::MAX).max(1);
    let workers = at_once.min(useful);
    if workers < at_once {
        because(reasons, format!("{}: there is no more for others to do", counted(workers, "worker")));
    } else {
        because(reasons, format!("{}: {why}", counted(workers, "worker")));
    }
    let closers = if extracts_to.is_some() && facts.machine.closing_is_slow { workers.saturating_mul(2) } else { 0 };
    if closers > 0 {
        because(reasons, format!("{closers} threads that only close files: closing one can take long here, because it is scanned then"));
    }
    JobPipelineShape::PerEntryFanOut { workers, closers }
}

/// 0008 §4's row "Workers `W` from the destination", and why.
///
/// A disk that did not say that it is near is taken for one that may be far, if it is
/// known only not to seek: few threads cost a fast disk some speed, and many cost a
/// slow one all of its.
fn threads_for(device: JobDeviceFacts, called: &str, cores: NonZeroU32) -> (u32, String) {
    use JobDeviceAnswer::{No, Unknown, Yes};
    match (device.seek_penalty, device.remote) {
        (Yes, _) => (1, format!("the {called} is slow to go from one place to another")),
        (_, Yes) => (4, format!("the {called} is on the network, where waiting is most of the work")),
        (No, No) => {
            let workers = cores.get().min(MOST_WORKERS);
            (workers, format!("the {called} is a local disk that can do several things at once, and there are {}", counted(cores.get(), "core")))
        }
        (Unknown, _) => (2, format!("it is not known whether the {called} is slow to go from one place to another")),
        (No, Unknown) => (2, format!("it is not known whether the {called} is on the network")),
    }
}

/// 0008 §5's table.
fn leaving_staging(facts: &JobPlanFacts, reasons: &mut Vec<JobPlanReason>) -> (JobCommitUnit, JobDurability) {
    let Some(output) = facts.output else {
        because(reasons, "no commit and no durability: the job writes nothing");
        return (JobCommitUnit::PerFile, JobDurability::None);
    };

    let commit = if !output.can_stage {
        because(reasons, "written under final names at once: nothing can be staged beside the destination, so a crash can leave a half-written file");
        JobCommitUnit::InPlaceBestEffort
    } else {
        match output.kind {
            JobOutputKind::NewFolder => {
                because(reasons, "all of it appears at once: it lies in one folder, which does not exist yet");
                JobCommitUnit::StagedRoot
            }
            JobOutputKind::ExistingFolder => {
                because(reasons, "each file appears when it is complete: they go among files that are there already, or into more than one folder");
                JobCommitUnit::PerFile
            }
            JobOutputKind::NewArchive | JobOutputKind::ReplacedArchive => {
                because(reasons, "the archive appears when it is complete");
                JobCommitUnit::WholeArchive
            }
        }
    };
    if output.can_stage && output.device.atomic_no_replace == JobDeviceAnswer::No {
        because(reasons, "the destination cannot give a file a name only if it is free, in one step: something that takes the name in that moment can be lost");
    }

    let durability = match output.kind {
        JobOutputKind::ReplacedArchive => {
            because(reasons, "the new archive is on the disk before it takes the old one's name: the old one is the only copy");
            JobDurability::SyncOnCommit
        }
        JobOutputKind::NewFolder | JobOutputKind::ExistingFolder | JobOutputKind::NewArchive => JobDurability::None,
    };
    (commit, durability)
}

fn counted(count: u32, what: &str) -> String {
    if count == 1 { format!("1 {what}") } else { format!("{count} {what}s") }
}

impl JobEntrySizeHistogram {
    pub(crate) fn count(&self) -> u64 {
        self.by_bit_length.iter().sum::<u64>() + self.unknown
    }

    /// How many are of `bytes` or more, for a power of two. Not those whose size
    /// nobody knows.
    fn at_least(&self, bytes: u64) -> u64 {
        debug_assert!(bytes.is_power_of_two());
        self.by_bit_length[bytes.trailing_zeros() as usize + 1..].iter().sum()
    }
}
