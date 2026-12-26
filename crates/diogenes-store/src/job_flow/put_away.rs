//! What a person has read and closed: the end of a job, and what a job of an earlier run has left
//! behind (0033 sections 3 and 6).

use crate::job::{JobId, JobSweepFinding, JobWirePath};
use crate::{StoreDiagnostic, StoreLeftover, StoreLeftoverId, StoreLeftoverStanding, StoreState};

impl StoreState {
    /// Nothing for one that has been forgotten meanwhile: the click was in flight. The job stays until
    /// it would have gone in any case.
    pub(crate) fn put_ended_job_away(&mut self, job: JobId) -> Result<(), StoreDiagnostic> {
        const INPUT: &str = "Intent::EndedJobPutAway";
        let was_started = self.jobs_started().include(job);
        match self.jobs.get_mut(&job) {
            Some(record) if record.view.ending.is_some() => record.view.put_away = true,
            Some(_) => return Err(StoreDiagnostic::JobStillRuns { input: INPUT, job }),
            None if was_started => {}
            None => return Err(StoreDiagnostic::UnknownJob { input: INPUT, job }),
        }
        Ok(())
    }

    /// The log has every finding. A person is told of the two that they can act on.
    pub(crate) fn earlier_run_was_swept(&mut self, finding: JobSweepFinding) {
        let to_tell: Option<(Vec<JobWirePath>, _)> = match &finding {
            JobSweepFinding::CouldNotRemove { left, .. } => Some((left.iter().map(|(place, _)| place.clone()).collect(), StoreLeftoverStanding::WillTryAgain)),
            JobSweepFinding::GivenUp { places, .. } => Some((places.clone(), StoreLeftoverStanding::GivenUp)),
            JobSweepFinding::Cleaned { .. } | JobSweepFinding::InUse { .. } | JobSweepFinding::NotUnderstood { .. } => None,
        };
        if let Some((places, standing)) = to_tell {
            let id = self.next_leftover_id();
            self.leftovers.push(StoreLeftover { id, places, standing });
        }
        self.diagnostics.write(StoreDiagnostic::EarlierRunSwept(finding));
    }

    pub(crate) fn put_leftover_away(&mut self, leftover: StoreLeftoverId) -> Result<(), StoreDiagnostic> {
        let at = self.leftovers.iter().position(|there| there.id == leftover).ok_or(StoreDiagnostic::UnknownLeftover { leftover })?;
        self.leftovers.remove(at);
        Ok(())
    }
}
