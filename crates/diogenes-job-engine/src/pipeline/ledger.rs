//! What a job has done so far, for whoever asks: the sampler, and the outcome.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use diogenes_archive_model::{ArchiveOwnHeaders, EntryDisagreementCounts, OwnHeaderComparisonEnd};
use diogenes_job_model::{JobAmount, JobItemLabel, JobTotal, JobWirePath};
use diogenes_job_proto::JobCommitReport;

/// Written by the job's stages, read by its control thread, which must be able to
/// say what was committed also when a stage will never answer again.
#[derive(Debug)]
pub(crate) struct JobLedger {
    committed_entries: AtomicU64,
    committed_bytes: AtomicU64,
    left_out: AtomicU64,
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
}

impl JobLedger {
    /// Of a job that moves no payload and does not know how many entries there are:
    /// a listing, or any job before it has looked.
    pub(crate) fn new() -> Self {
        Self {
            committed_entries: AtomicU64::new(0),
            committed_bytes: AtomicU64::new(0),
            left_out: AtomicU64::new(0),
            wants_a_label: AtomicBool::new(true),
            rest: Mutex::new(JobLedgerRest { current_entry: None, expected: JobExpected { entries: None, bytes: Some(0) }, staging: Vec::new(), own_headers: ArchiveOwnHeaders::NotCompared }),
        }
    }

    pub(crate) fn committed(&self, entries: u64, bytes: u64) {
        self.committed_entries.fetch_add(entries, Ordering::Relaxed);
        self.committed_bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    pub(crate) fn left_out(&self, entries: u64) {
        self.left_out.fetch_add(entries, Ordering::Relaxed);
    }

    pub(crate) fn report(&self) -> JobCommitReport {
        JobCommitReport {
            entries: self.committed_entries.load(Ordering::Relaxed),
            bytes: self.committed_bytes.load(Ordering::Relaxed),
            entries_left_out: self.left_out.load(Ordering::Relaxed),
            own_headers: self.rest().own_headers.clone(),
            ..JobCommitReport::default()
        }
    }

    /// The same of a job whose threads will never answer again: nothing of it is under way any
    /// more.
    pub(crate) fn report_of_what_was_given_up(&self) -> JobCommitReport {
        let mut report = self.report();
        if let ArchiveOwnHeaders::Compared { end: end @ OwnHeaderComparisonEnd::Underway, .. } = &mut report.own_headers {
            *end = OwnHeaderComparisonEnd::Stopped { because: "the system did not come back from reading the archive".to_owned() };
        }
        report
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

    /// Entries and bytes, of which `done` are.
    pub(crate) fn amounts(&self, done_entries: u64, done_bytes: u64) -> (JobAmount, JobAmount) {
        let expected = self.rest().expected;
        // Never more than all of it: the numbers are read one after the other.
        let amount = |done, total: Option<u64>| JobAmount { done, total: total.map_or(JobTotal::AtLeast(done), |total| JobTotal::Known(total.max(done))) };
        (amount(done_entries, expected.entries), amount(done_bytes, expected.bytes))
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
