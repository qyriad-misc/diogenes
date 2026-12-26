//! What a caller who knows better says, and what no caller can have.

use diogenes_job_proto::{JobCommitUnit, JobExecutionPlan, JobPipelineShape, JobPlanOverrides, JobPlanReason};

use super::JobPlanFacts;

/// `plan` with every field that `overrides` names in place of the planner's (0008
/// §4), and what cannot be done put back to what can, with a reason that says so: an
/// override is a wish about how, and the job is still to be done.
///
/// A wish is never judged for being unwise. Sixty-four workers on one spinning disk
/// is what is then done.
pub(crate) fn overridden(plan: JobExecutionPlan, overrides: JobPlanOverrides, facts: &JobPlanFacts) -> JobExecutionPlan {
    let planned = plan.clone();
    let JobPlanOverrides { shape, stream_threshold, chunk, depth, commit, durability, reasons } = overrides;
    let mut plan = JobExecutionPlan {
        shape: shape.unwrap_or(plan.shape),
        stream_threshold: stream_threshold.unwrap_or(plan.stream_threshold),
        chunk: chunk.unwrap_or(plan.chunk),
        depth: depth.unwrap_or(plan.depth),
        commit: commit.unwrap_or(plan.commit),
        durability: durability.unwrap_or(plan.durability),
        reasons: plan.reasons,
    };
    plan.reasons.extend(reasons.into_iter().flatten());

    let mut not_as_asked = |what: &str| plan.reasons.push(JobPlanReason(format!("not as asked for: {what}")));
    let writes = facts.output.is_some();
    plan.shape = match plan.shape {
        JobPipelineShape::PerEntryFanOut { .. } if facts.archive.is_some_and(|archive| !archive.indexed) => {
            not_as_asked("whoever reads this archive cannot read its entries in any order, so there is one decoder");
            match planned.shape {
                sequential @ JobPipelineShape::SequentialDecode { .. } => sequential,
                JobPipelineShape::PerEntryFanOut { workers, .. } => JobPipelineShape::SequentialDecode { writers: workers },
            }
        }
        JobPipelineShape::PerEntryFanOut { workers: 0, closers } => {
            not_as_asked("without a worker nothing would be done, so there is one");
            JobPipelineShape::PerEntryFanOut { workers: 1, closers }
        }
        JobPipelineShape::SequentialDecode { writers: 0 } if writes => {
            not_as_asked("without a writer nothing would be written, so there is one");
            JobPipelineShape::SequentialDecode { writers: 1 }
        }
        shape => shape,
    };
    if plan.chunk == 0 || plan.depth == 0 {
        not_as_asked("the stream lane needs one chunk of one byte at the least");
        plan.chunk = plan.chunk.max(1);
        plan.depth = plan.depth.max(1);
    }

    let possible = match (plan.commit, planned.commit) {
        // Any job can do without its guarantees, and any extraction can go file by
        // file.
        (JobCommitUnit::InPlaceBestEffort, _) | (JobCommitUnit::PerFile, JobCommitUnit::StagedRoot) => true,
        (asked, planned) => asked == planned,
    };
    if !possible {
        not_as_asked("this job's output cannot leave staging that way, or there is no staging");
        plan.commit = planned.commit;
    }
    plan
}
