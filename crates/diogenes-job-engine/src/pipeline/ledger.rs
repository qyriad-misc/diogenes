//! What a job has done so far, for whoever asks: the sampler, and the outcome.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use diogenes_archive_model::{ArchiveOwnHeaders, EntryDisagreementCounts, OwnHeaderComparisonEnd};
use diogenes_job_model::{JobAccount, JobAccountCause, JobAccountClass, JobAccountItem, JobAmount, JobCommitReport, JobInPlace, JobItemLabel, JobTotal, JobWirePath};
use diogenes_job_proto::ArchiveJobFindings;

use super::accounting::JobAccounting;

/// Written by the job's stages, read by its control thread, which must be able to
/// say what was committed also when a stage will never answer again.
#[derive(Debug)]
pub(crate) struct JobLedger {
    committed_entries: AtomicU64,
    committed_bytes: AtomicU64,
    /// Entries whose folder is there, and may be taken back yet: if the job is stopped and nothing is
    /// in it. They are committed when that is known, and never if the job is given up on before.
    folder_entries: AtomicU64,
    /// Of the job's own, once it has cleaned up.
    folders_there: AtomicU64,
    /// Names in the destination that files and links of this job have, each once (0070).
    files_there: AtomicU64,
    /// Something of the job's may be there that is not counted.
    may_be_more_there: AtomicBool,
    /// From now on a thread that does not come back can have put something into its place.
    puts_things_into_place: AtomicBool,
    /// What was left out is counted here and nowhere else, so that no two numbers have to agree.
    account: Mutex<JobAccounting>,
    /// The control thread has shown the label there was and would like another.
    wants_a_label: AtomicBool,
    rest: Mutex<JobLedgerRest>,
}

#[derive(Debug)]
struct JobLedgerRest {
    current_entry: Option<JobItemLabel>,
    expected: JobExpected,
    /// What is there and must not stay: the staging directories, from before they
    /// are made until they are gone.
    staging: Vec<JobWirePath>,
    own_headers: ArchiveOwnHeaders,
}

/// What a job will come to. `None`: nobody knows before the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct JobExpected {
    pub(crate) entries: Option<u64>,
    /// Of payload.
    pub(crate) bytes: Option<u64>,
    /// Of an `Extract`, if none of them is there yet.
    pub(crate) folders: Option<u64>,
}

/// How far a job is by each of its measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct JobDone {
    pub(crate) entries: JobAmount,
    pub(crate) bytes: JobAmount,
    pub(crate) folders: JobAmount,
}

impl JobLedger {
    /// Of a job that moves no payload and does not know how many entries there are:
    /// a listing, or any job before it has looked.
    pub(crate) fn new() -> Self {
        Self {
            committed_entries: AtomicU64::new(0),
            committed_bytes: AtomicU64::new(0),
            folder_entries: AtomicU64::new(0),
            folders_there: AtomicU64::new(0),
            files_there: AtomicU64::new(0),
            may_be_more_there: AtomicBool::new(false),
            puts_things_into_place: AtomicBool::new(false),
            account: Mutex::default(),
            wants_a_label: AtomicBool::new(true),
            rest: Mutex::new(JobLedgerRest { current_entry: None, expected: JobExpected { entries: None, bytes: Some(0), folders: Some(0) }, staging: Vec::new(), own_headers: ArchiveOwnHeaders::NotCompared }),
        }
    }

    pub(crate) fn committed(&self, entries: u64, bytes: u64) {
        self.committed_entries.fetch_add(entries, Ordering::Relaxed);
        self.committed_bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    /// One entry has its folder, for as long as the job is not stopped.
    pub(crate) fn has_a_folder(&self) {
        self.folder_entries.fetch_add(1, Ordering::Relaxed);
    }

    /// The folders that entries stand for stay from now on, but for those of `taken_back` entries.
    pub(crate) fn folders_stay(&self, taken_back: u64) {
        let there = self.folder_entries.swap(0, Ordering::Relaxed);
        self.committed(there.saturating_sub(taken_back), 0);
    }

    /// One entry that was asked for is not there, and nobody chose that. `item`: which, and why.
    pub(crate) fn left_out(&self, cause: JobAccountCause, item: impl FnOnce() -> JobAccountItem) {
        debug_assert_eq!(cause.class(), JobAccountClass::LeftOut);
        self.account(|account| account.add(cause, item));
    }

    /// One entry that was asked for is not there, because somebody chose what has its name.
    pub(crate) fn kept_as_chosen(&self) {
        self.account(|account| account.add_unnamed(JobAccountCause::KeptExistingAsChosen));
    }

    /// For what is told of things that are there.
    pub(crate) fn account(&self, change: impl FnOnce(&mut JobAccounting)) {
        change(&mut self.account.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// Of a job that has run to its end. After [`report`](Self::report), which counts by it.
    pub(crate) fn take_account(&self) -> JobAccount {
        std::mem::take(&mut *self.account.lock().unwrap_or_else(PoisonError::into_inner)).finish()
    }

    /// Whether what was made is less than what was asked for.
    pub(crate) fn has_left_something_out(&self) -> bool {
        self.entries_left_out() > 0
    }

    pub(crate) fn entries_left_out(&self) -> u64 {
        self.account.lock().unwrap_or_else(PoisonError::into_inner).counts().entries_left_out()
    }

    pub(crate) fn report(&self) -> JobCommitReport {
        let folders = self.folders_there.load(Ordering::Relaxed);
        JobCommitReport {
            entries: self.committed_entries.load(Ordering::Relaxed),
            bytes: self.committed_bytes.load(Ordering::Relaxed),
            folders,
            entries_left_out: self.entries_left_out(),
            in_place: JobInPlace {
                things: self.files_there.load(Ordering::Relaxed) + folders,
                may_be_more: self.may_be_more_there.load(Ordering::Relaxed),
            },
        }
    }

    /// The same of a job whose threads were given up on: a call that they are in may have put something into its
    /// place, or will yet. Not if nothing was to get one before all of the job's work was done.
    pub(crate) fn report_of_what_was_given_up(&self) -> JobCommitReport {
        if self.puts_things_into_place.load(Ordering::Relaxed) {
            self.more_may_be_there();
        }
        self.report()
    }

    /// To be said before the first of them is moved or made where the person wants it.
    pub(crate) fn puts_things_into_place(&self) {
        self.puts_things_into_place.store(true, Ordering::Relaxed);
    }

    /// So many files and links have names in the destination now that nothing of this job had before.
    pub(crate) fn have_their_places(&self, files: u64) {
        self.files_there.fetch_add(files, Ordering::Relaxed);
    }

    /// Nobody can find out whether something is there, or whether it was counted already.
    pub(crate) fn more_may_be_there(&self) {
        self.may_be_more_there.store(true, Ordering::Relaxed);
    }

    /// What it has learnt of the archive so far.
    pub(crate) fn findings(&self) -> ArchiveJobFindings {
        ArchiveJobFindings { changed: None, own_headers: self.rest().own_headers.clone() }
    }

    /// The same of a job whose threads will never answer again: nothing of it is under way any
    /// more.
    pub(crate) fn findings_of_what_was_given_up(&self) -> ArchiveJobFindings {
        let mut found = self.findings();
        if let ArchiveOwnHeaders::Compared { end: end @ OwnHeaderComparisonEnd::Underway, .. } = &mut found.own_headers {
            *end = OwnHeaderComparisonEnd::Stopped { because: "the system did not come back from reading the archive".to_owned() };
        }
        found
    }

    /// How far a listing has come with comparing the entries' own headers.
    pub(crate) fn own_headers_are(&self, own_headers: ArchiveOwnHeaders) {
        self.rest().own_headers = own_headers;
    }

    /// Of a job that reads entries' data: so many more were compared for that by one handle on
    /// the archive, by a backend that compares any.
    pub(crate) fn own_headers_met(&self, (more, how): (u64, EntryDisagreementCounts)) {
        if let ArchiveOwnHeaders::Compared { entries, disagree, end: _ } = &mut self.rest().own_headers {
            *entries += more;
            disagree.add_all(how);
        }
    }

    /// Called for every entry, and makes the label only if someone will see it.
    pub(crate) fn working_on(&self, label: impl FnOnce() -> JobItemLabel) {
        if self.wants_a_label.load(Ordering::Relaxed) && self.wants_a_label.swap(false, Ordering::Relaxed) {
            let label = label();
            self.rest().current_entry = Some(label);
        }
    }

    pub(crate) fn sample_current_entry(&self) -> Option<JobItemLabel> {
        self.wants_a_label.store(true, Ordering::Relaxed);
        self.rest().current_entry.clone()
    }

    pub(crate) fn expect(&self, expected: JobExpected) {
        self.rest().expected = expected;
    }

    /// `bytes` were written for nothing: that attempt is over, and whoever makes
    /// another begins anew. What is done never shrinks, so the total grows.
    pub(crate) fn wasted(&self, bytes: u64) {
        self.adjust(|expected| expected.saturating_add(bytes));
    }

    /// `bytes` that were expected will not be written, their entry being left out.
    pub(crate) fn will_not_come(&self, bytes: u64) {
        self.adjust(|expected| expected.saturating_sub(bytes));
    }

    /// So many of each are done; how many there will be is known here.
    pub(crate) fn amounts(&self, done_entries: u64, done_bytes: u64, done_folders: u64) -> JobDone {
        let expected = self.rest().expected;
        // Never more than all of it: the numbers are read one after the other.
        let amount = |done, total: Option<u64>| JobAmount { done, total: total.map_or(JobTotal::AtLeast(done), |total| JobTotal::Known(total.max(done))) };
        // Of folders the number so far says nothing about how many will come.
        let folders = JobAmount { done: done_folders, total: expected.folders.map_or(JobTotal::Unknown, |total| JobTotal::Known(total.max(done_folders))) };
        JobDone { entries: amount(done_entries, expected.entries), bytes: amount(done_bytes, expected.bytes), folders }
    }

    /// That the job made in the destination, and has not taken back.
    pub(crate) fn folders_there(&self, folders: u64) {
        self.folders_there.store(folders, Ordering::Relaxed);
    }

    pub(crate) fn staging_begins(&self, directories: Vec<JobWirePath>) {
        self.rest().staging = directories;
    }

    /// What could not be removed, or nothing.
    pub(crate) fn staging_ends(&self, left: Vec<JobWirePath>) {
        self.rest().staging = left;
    }

    pub(crate) fn debris(&self) -> Vec<JobWirePath> {
        self.rest().staging.clone()
    }

    fn adjust(&self, change: impl FnOnce(u64) -> u64) {
        let mut rest = self.rest();
        rest.expected.bytes = rest.expected.bytes.map(change);
    }

    fn rest(&self) -> MutexGuard<'_, JobLedgerRest> {
        self.rest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use diogenes_job_model::{JobAccountFate, JobWireOsString};

    use super::*;

    /// 0033 section 1: `entries_left_out == left_out + kept_as_chosen`, whatever else there is to tell.
    #[test]
    fn what_was_left_out_is_what_the_account_has_of_it() {
        let ledger = JobLedger::new();
        let item = || JobAccountItem { item: JobItemLabel("a".to_owned()), fate: JobAccountFate::NowAt(JobWireOsString::Unix(vec![])) };
        for (nth, cause) in JobAccountCause::ALL.into_iter().enumerate() {
            for _ in 0..=nth {
                match cause.class() {
                    JobAccountClass::LeftOut => ledger.left_out(cause, item),
                    JobAccountClass::KeptAsChosen => ledger.kept_as_chosen(),
                    JobAccountClass::LeftIncomplete | JobAccountClass::CalledOtherwise => ledger.account(|account| account.add(cause, item)),
                }
            }
        }
        let report = ledger.report();
        let account = ledger.take_account();
        assert_eq!(account.parts().iter().map(|part| part.count).collect::<Vec<_>>(), (1..=12).collect::<Vec<_>>());
        let counts = account.counts();
        assert_eq!((report.entries_left_out, counts.left_out, counts.kept_as_chosen), (28 + 12, 28, 12));
    }
}
