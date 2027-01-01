//! What a job says, for a crate whose tests are the job and that may not name the wire
//! protocol: a realiser (0012 E3).

use diogenes_archive_model::{
    ArchiveAppleDoublePresence, ArchiveContentsFindings, ArchiveListing, ArchiveListingSeal, BackendBuildIdentity, BackendId, EntryOwnHeaderDisagreement, JobArchiveFingerprint,
};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, EntryOwnHeaderRemark, JobDiagnostic, JobEntryBatch, JobEvent};

use crate::Message;
use crate::job::{JobAccount, JobAccountCause, JobAccountFate, JobAccountItem, JobAccountPart, JobFailure, JobId, JobInPlace, JobItemLabel, JobPrompt, JobPromptId, JobPromptQuestion, JobState, JobWirePath};

/// It does something else now.
pub fn job_is(job: JobId, state: JobState) -> Message {
    Message::JobEvent { job, event: JobEvent::StateChanged(state) }
}

/// It asks this, by its own number for the question.
pub fn job_asks(job: JobId, id: JobPromptId, question: JobPromptQuestion) -> Message {
    Message::JobEvent { job, event: JobEvent::PromptRaised(JobPrompt { id, question }) }
}

/// It wants no answer to that question any more.
pub fn job_takes_back(job: JobId, id: JobPromptId) -> Message {
    Message::JobEvent { job, event: JobEvent::PromptWithdrawn(id) }
}

/// A listing has found these: `testing::entry_record` makes one. Nobody above the store may name a job's events.
pub fn job_finds(job: JobId, entries: JobEntryBatch) -> Message {
    Message::JobEvent { job, event: JobEvent::Entries(entries) }
}

/// A listing that has sent so many entries, which are all there are, in an archive that nothing is
/// odd about. Its job goes on (0037 item 3).
pub fn job_has_listed(job: JobId, entries: u64) -> Message {
    let seal = ArchiveListingSeal {
        backend: BackendId("rust-zip".to_owned()),
        build: BackendBuildIdentity { version: "1".to_owned(), loaded_from: None, codecs: vec![] },
        options: Default::default(),
        archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
        entries,
        digest: 0,
    };
    let findings = ArchiveContentsFindings { methods: vec![], apple_double: ArchiveAppleDoublePresence::None, anomalies: vec![] };
    Message::JobEvent { job, event: JobEvent::Listed(ArchiveListing { seal, findings }) }
}

/// It has compared so many of the entries' own headers by now, and has just found that these have
/// another name.
pub fn job_has_compared(job: JobId, compared: u64, other_names: impl IntoIterator<Item = u64>) -> Message {
    let disagrees = EntryOwnHeaderDisagreement { name: true, ..Default::default() };
    let differ = other_names.into_iter().map(|ordinal| EntryOwnHeaderRemark { ordinal, disagrees }).collect();
    Message::JobEvent { job, event: JobEvent::OwnHeaders { compared, differ } }
}

/// It has something for the log, in these words.
pub fn job_remarks(job: JobId, because: &str) -> Message {
    Message::JobEvent { job, event: JobEvent::Diagnostic(JobDiagnostic::GuaranteeDegraded { because: because.to_owned() }) }
}

/// It ran to its end, and left out so many of the entries it was asked for.
pub fn job_completed(job: JobId, entries_left_out: u64) -> Message {
    let committed = JobCommitReport { entries_left_out, ..Default::default() };
    job_accounts_for(job, committed, account_of_damaged(entries_left_out, []))
}

/// The same, with all that did not come out as asked.
pub fn job_accounted_for(job: JobId, account: JobAccount) -> Message {
    let committed = JobCommitReport { entries_left_out: account.counts().entries_left_out(), ..Default::default() };
    job_accounts_for(job, committed, account)
}

fn job_accounts_for(job: JobId, committed: JobCommitReport, account: JobAccount) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, account }), archive: None }
}

/// So many entries were damaged, and these are the first of them.
pub fn account_of_damaged(entries: u64, named: impl IntoIterator<Item = String>) -> JobAccount {
    let because = JobFailure { what: "This entry is damaged.".to_owned(), to: None, remedy: None, way_past: None };
    let named = named.into_iter().map(|name| JobAccountItem { item: JobItemLabel(name), fate: JobAccountFate::NotThere(because.clone()) }).collect();
    JobAccount::of(vec![JobAccountPart { cause: JobAccountCause::Damaged, count: entries, named }])
}

/// It has stopped, as it was told to, and has left nothing behind.
pub fn job_cancelled(job: JobId) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: vec![], debris: vec![] }), archive: None }
}

/// The same, but for what it could not remove at these places.
pub fn job_cancelled_leaving(job: JobId, debris: Vec<JobWirePath>) -> Message {
    job_cancelled_having_finished(job, JobInPlace::default(), debris)
}

/// It has stopped, as it was told to. What it had finished stays where it is, and it could not remove what is at these places.
pub fn job_cancelled_having_finished(job: JobId, in_place: JobInPlace, debris: Vec<JobWirePath>) -> Message {
    let committed = JobCommitReport { in_place, ..Default::default() };
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Cancelled { committed, abandoned: vec![], debris }), archive: None }
}

/// It could not go on, for this reason, and had finished some of it.
pub fn job_failed_having_finished(job: JobId, failure: JobFailure, in_place: JobInPlace, debris: Vec<JobWirePath>) -> Message {
    let committed = JobCommitReport { in_place, ..Default::default() };
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Failed { failure, committed, abandoned: vec![], debris }), archive: None }
}

/// Its process was gone in the middle of it.
pub fn job_worker_died(job: JobId) -> Message {
    job_ended(job, ArchiveJobEnd::worker_died(JobWorkerExit::Signal(9), None, None, String::new()))
}

/// It has ended like this: both sides, as a host tells them.
pub fn job_ended(job: JobId, ArchiveJobEnd { end, archive }: ArchiveJobEnd) -> Message {
    Message::JobEnded { job, end, archive: archive.map(Box::new) }
}
