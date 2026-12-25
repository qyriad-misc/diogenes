//! How a job will be carried out: many small files and one huge one want
//! opposite things, so the shape is chosen per job, and the choice is data
//! with its reasons (0008 §4).

use serde::{Deserialize, Serialize};

/// Computed by the engine in `Planning`, where the device probes it needs may
/// block, and reported in [`JobEvent::Planned`](crate::JobEvent::Planned) (0008
/// §4). What it is computed *from* (`JobPlanFacts`) never leaves the engine
/// and is not declared here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobExecutionPlan {
    pub shape: JobPipelineShape,
    /// Entries at least this large, in bytes, use the stream lane.
    pub stream_threshold: u64,
    /// Bytes per chunk in the stream lane. With `depth` it bounds the lane's
    /// memory, whatever the entry's size.
    pub chunk: u32,
    /// Chunks in flight.
    pub depth: u32,
    pub commit: JobCommitUnit,
    pub durability: JobDurability,
    pub reasons: Vec<JobPlanReason>,
}

/// How entries are spread over threads (0008 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum JobPipelineShape {
    /// Each worker has its own handle on the archive and takes an entry end to
    /// end. `closers` are threads that only close files, which is where a
    /// Windows virus scanner's latency lands; 0 elsewhere.
    PerEntryFanOut { workers: u32, closers: u32 },
    /// One decoder in archive order, because the format allows no other.
    SequentialDecode { writers: u32 },
}

/// How finished work gets its final name (0008 §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobCommitUnit {
    /// The job makes one new top-level folder: one rename commits it all.
    StagedRoot,
    /// Merging into what is there: one rename per file.
    PerFile,
    /// A changed archive replaces the old one.
    WholeArchive,
    /// Staging is impossible here. A crash can leave a half-written file under
    /// its final name, and the plan and a diagnostic say so (§5 G4).
    InPlaceBestEffort,
}

/// What has reached the device by the time a name is final. Separate from
/// whether names are atomic, which they are either way (0008 §5 G3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobDurability {
    /// The default for extraction: the archive is still there.
    None,
    /// Whenever an existing archive is replaced.
    SyncOnCommit,
    SyncEveryFile,
}

/// "2 writers: destination seek penalty unknown" (0008 §4): one decision and
/// what it rests on, for a person to read. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobPlanReason(pub String);

/// Every [`JobExecutionPlan`] field as `Option<_>` (0008 §3): a caller who
/// knows better than the planner says so field by field. `Default` overrides
/// nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobPlanOverrides {
    pub shape: Option<JobPipelineShape>,
    pub stream_threshold: Option<u64>,
    pub chunk: Option<u32>,
    pub depth: Option<u32>,
    pub commit: Option<JobCommitUnit>,
    pub durability: Option<JobDurability>,
    /// The caller's reasons for the fields above. Unlike them, added to the
    /// planner's and not put in their place: a plan whose reasons had been
    /// overridden would no longer say why it is what it is.
    pub reasons: Option<Vec<JobPlanReason>>,
}
