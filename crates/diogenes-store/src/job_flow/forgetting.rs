//! When a job that has ended is forgotten (0026 amendment by M2.G). Without that a sink goes through
//! every job there ever was, in every turn, and an app that runs for weeks keeps growing.
//!
//! | An ended job | is kept |
//! |---|---|
//! | the latest listing of an open document | as long as that is so: it says whether what is shown is all |
//! | one that served a document that has closed, or a listing that was overtaken | no longer: nobody wants to know |
//! | another, with something to tell: it failed, left something behind, or needs attention ([`JobEndStanding`]) | with the latest [`ended_jobs_kept`] of its kind |
//! | another | likewise |
//!
//! Those with something to tell are counted by themselves, so that the one failure among
//! hundreds of files is not pushed out by the successes that came after it.
//!
//! One that somebody has put away is counted like any other, or whoever puts everything away would
//! keep more jobs than one who does not (0040 item 13).
//!
//! No job goes before a sink has seen how it ended: they are forgotten as a turn begins, and what a
//! turn before that has ended has been shown by then.
//!
//! [`ended_jobs_kept`]: crate::StoreTuning::ended_jobs_kept

use std::collections::VecDeque;

use diogenes_ui_model::OperationJobServes;

use crate::collection::free_accounts;
use crate::job::{JobEndStanding, JobId};
use crate::{StoreJobEnding, StoreState};

/// The ended jobs that no document holds on to, each kind in the order in which they ended.
#[derive(Debug, Default)]
pub(crate) struct EndedJobs {
    unwanted: Vec<JobId>,
    with_something_to_tell: VecDeque<JobId>,
    plain: VecDeque<JobId>,
}

impl StoreState {
    /// This job has ended, or its document has let go of it. Nothing for one that runs, or that its
    /// document still holds on to.
    pub(crate) fn may_be_forgotten(&mut self, job: JobId) {
        let Some(record) = self.jobs.get(&job) else { return };
        let Some(ending) = &record.view.ending else { return };
        // It will be asked about once more, when its worker has gone.
        if record.compares {
            return;
        }
        let its_document = record.view.document.and_then(|document| self.documents.get(&document));
        let is_latest_listing = its_document.is_some_and(|document| document.archive.listing == Some(job));
        if is_latest_listing {
            return;
        }

        let is_unwanted = record.serves == OperationJobServes::TheDocument && (its_document.is_none() || record.lists.is_some());
        let has_something_to_tell = match ending {
            StoreJobEnding::Completed { account, .. } => account.standing() == JobEndStanding::NeedsAttention,
            StoreJobEnding::Cancelled { left_behind } => left_behind.is_some(),
            StoreJobEnding::Failed(_) => true,
        };
        if is_unwanted {
            self.ended_jobs.unwanted.push(job);
        } else if has_something_to_tell {
            self.ended_jobs.with_something_to_tell.push_back(job);
        } else {
            self.ended_jobs.plain.push_back(job);
        }
    }

    /// As a turn begins. Each job is looked at once in its life, however many there are.
    pub(crate) fn forget_ended_jobs(&mut self, kept: usize) {
        let EndedJobs { unwanted, with_something_to_tell, plain } = &mut self.ended_jobs;
        let too_many = |ended: &mut VecDeque<JobId>| ended.len().saturating_sub(kept);
        let (telling, plainly) = (too_many(with_something_to_tell), too_many(plain));
        let forgotten = unwanted.drain(..).chain(with_something_to_tell.drain(..telling)).chain(plain.drain(..plainly));
        let mut accounts = Vec::new();
        for job in forgotten {
            let account = self.jobs.remove(&job).and_then(|record| record.account);
            accounts.extend(account.and_then(|account| self.accounts.forget(account)));
        }
        free_accounts(accounts, Vec::new());
    }

    /// It has ended, whether or not anything is known of it any more.
    pub(crate) fn is_over(&self, job: JobId) -> bool {
        self.jobs.get(&job).map_or_else(|| self.jobs_started().include(job), |record| record.view.ending.is_some())
    }
}
