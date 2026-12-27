//! What ended jobs tell of the entries that did not come out as asked (0033 section 3): the names,
//! which are many, for as long as there is room for them. How many there were stays with the job.

use std::collections::BTreeMap;

use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_job_proto::ArchiveJobEnding;

use crate::collection::free_accounts;
use crate::job::{JobAccount, JobAccountCounts, JobId};
use crate::{StoreDiagnostic, StoreJobEnding, StoreState};

/// The accounts that name something, of jobs that have not been forgotten.
#[derive(Debug, Default)]
pub(crate) struct JobAccountsKept {
    /// By the order in which their jobs ended. A job knows its own.
    in_order: BTreeMap<JobAccountNumber, JobAccountKept>,
    /// What all of them take.
    bytes: usize,
    given: JobAccountNumber,
}

#[derive(Debug)]
struct JobAccountKept {
    account: JobAccount,
    /// What it takes. To count that again is to go through every name.
    bytes: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct JobAccountNumber(u64);

impl JobAccountsKept {
    /// Gives back what had to go for it, the oldest first and it itself last.
    fn keep(&mut self, account: JobAccount, at_most: usize) -> (JobAccountNumber, Vec<JobAccount>) {
        self.given.0 += 1;
        let bytes = account.bytes_held();
        self.bytes += bytes;
        self.in_order.insert(self.given, JobAccountKept { account, bytes });
        let mut gone = Vec::new();
        while self.bytes > at_most
            && let Some((_, oldest)) = self.in_order.pop_first()
        {
            self.bytes -= oldest.bytes;
            gone.push(oldest.account);
        }
        (self.given, gone)
    }

    pub(super) fn forget(&mut self, account: JobAccountNumber) -> Option<JobAccount> {
        let gone = self.in_order.remove(&account)?;
        self.bytes -= gone.bytes;
        Some(gone.account)
    }
}

impl StoreState {
    /// How a job that ran to its end has ended. `entries_left_out` is what the worker says beside its
    /// account, and has to be what that comes to. If it is not, what is told is the more there may be
    /// to look for: a missing file must not be taken for a plain success.
    pub(super) fn completed(&mut self, job: JobId, entries_left_out: u64, account: &JobAccount) -> StoreJobEnding {
        let mut counts = account.counts();
        let accounted_for = counts.entries_left_out();
        if accounted_for != entries_left_out {
            self.diagnostics.write(StoreDiagnostic::AccountDoesNotAddUp { job, entries_left_out, accounted_for });
            counts = JobAccountCounts { left_out: counts.left_out.saturating_add(entries_left_out.saturating_sub(accounted_for)), ..counts };
        }
        StoreJobEnding::Completed { entries_left_out: counts.entries_left_out(), account: counts }
    }

    /// Takes the names out of the end of a job that everybody has heard of, and lets go of the rest of
    /// that: thousands of texts, which the UI thread does not free.
    pub(crate) fn keep_account(&mut self, job: JobId, end: JobEnd, archive: Option<Box<ArchiveJobEnding>>) {
        let JobEnd::Reported(JobOutcome::Completed { account, .. }) = end else { return };
        let diagnostics = match archive.map(|archive| *archive) {
            Some(ArchiveJobEnding::Reported(report)) => report.diagnostics,
            Some(ArchiveJobEnding::WorkerDied { .. }) | None => Vec::new(),
        };
        let mut gone = Vec::new();
        match self.jobs.get_mut(&job) {
            Some(record) if account.names_something() => {
                let (number, too_much) = self.accounts.keep(account, self.job_accounts_kept_bytes);
                record.account = Some(number);
                gone = too_much;
            }
            _ => gone.push(account),
        }
        free_accounts(gone, diagnostics);
    }

    pub(crate) fn account_of(&self, job: JobId) -> Option<&JobAccount> {
        self.accounts.in_order.get(&self.jobs.get(&job)?.account?).map(|kept| &kept.account)
    }
}
