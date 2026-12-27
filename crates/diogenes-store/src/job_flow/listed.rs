//! When a listing is complete, which is before its job ends (0037 item 4).
//!
//! A `List` job says `Listed` when it has sent every entry, and then compares what the archive
//! says twice of each. From `Listed` on the listing stands, whatever becomes of its worker, and to
//! everybody who looks at the job it has ended: no surface shows it as a task, and whoever waited
//! for it is answered. Only its document still holds on to it, to stop it when nobody wants to
//! know any more.

use std::sync::Arc;

use diogenes_archive_model::{ArchiveContentsFacts, ArchiveListing, ArchiveOwnHeaders, EntryDisagreementCounts, OwnHeaderComparisonEnd};
use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_job_proto::{ArchiveJobEnding, JobEvent, diagnosis_of_end};

use super::{JobHasEnded, being_read_by};
use crate::collection::free_records;
use crate::job::{JobAccountCounts, JobCommand, JobControl, JobId, JobPromptAnswer, JobState};
use crate::{DerivationRequest, Effect, StoreDiagnostic, StoreJobEnding, StoreState};

/// Nothing is left out of a listing.
const LISTED: StoreJobEnding = StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE };

impl StoreState {
    /// It has sent everything there is.
    pub(super) fn is_listed(&mut self, job: JobId, listing: ArchiveListing) -> Option<Effect> {
        let record = self.jobs.get_mut(&job)?;
        let read = being_read_by(&mut self.documents, record, job);
        let is_wanted = read.is_some();
        if !is_wanted && record.is_stopping {
            // Its document has closed, and this crossed with the cancel.
            return None;
        }
        record.compares = true;
        record.view.control_pending = None;
        record.view.ending = Some(LISTED);
        if let Some((_, document)) = read {
            let ArchiveListing { seal, findings } = listing;
            document.archive.seal = Some(seal);
            if let Some(facts) = &mut document.archive.facts {
                Arc::make_mut(facts).contents = ArchiveContentsFacts::Known(findings);
            }
        }
        self.withdraw_questions_of(job);
        // Quitting does not ask about it.
        self.jobs_for_the_person.remove(&job);
        self.remove_from_unfinished_jobs(job);

        let answered = self.parked.job_has_ended(job, &LISTED);
        self.outbox.answers.extend(answered.into_iter().map(|(reply, completion)| (reply, Ok(completion))));
        if is_wanted {
            self.show_that_nothing_was_found(job)
        } else {
            // Another listing has taken its place.
            self.control_job(job, JobControl::Cancel)
        }
    }

    /// If a listing that is complete has found nothing, nothing has said so to the worker, which
    /// has the entries of an earlier one: they are not in the archive.
    pub(super) fn show_that_nothing_was_found(&mut self, job: JobId) -> Option<Effect> {
        let (id, document) = being_read_by(&mut self.documents, self.jobs.get(&job)?, job)?;
        document.archive.entries_of.filter(|earlier| *earlier != job)?;
        document.archive.entries_of = None;
        let basis = self.listing_basis(id)?;
        Some(Effect::Derive(DerivationRequest::Ingest { basis, listing: job, batch: Vec::new() }))
    }

    /// What a listing says that is complete.
    pub(super) fn event_after_listed(&mut self, job: JobId, event: JobEvent) -> Result<Option<Effect>, StoreDiagnostic> {
        let Some(record) = self.jobs.get_mut(&job) else { return Ok(None) };
        let too_late = |input| Err(StoreDiagnostic::JobAlreadyEnded { input, job });
        match event {
            JobEvent::OwnHeaders { compared, differ } => {
                if let Some((id, document)) = being_read_by(&mut self.documents, record, job) {
                    let mut disagree = match document.archive.own_headers {
                        Some(ArchiveOwnHeaders::Compared { disagree, .. }) => disagree,
                        _ => EntryDisagreementCounts::default(),
                    };
                    differ.iter().for_each(|remark| disagree.add(remark.disagrees));
                    document.archive.own_headers_are(ArchiveOwnHeaders::Compared { entries: compared, disagree, end: OwnHeaderComparisonEnd::Underway });
                    // Which they are is not the store's to know: a worker marks their rows (0037 item 4.7).
                    let basis = if differ.is_empty() { None } else { self.listing_basis(id) };
                    return Ok(basis.map(|basis| Effect::Derive(DerivationRequest::MarkInDoubt { basis, listing: job, remarks: differ })));
                }
            }
            JobEvent::StateChanged(state) => record.is_stopping |= state == JobState::Cancelling,
            JobEvent::Diagnostic(diagnostic) => self.diagnostics.write(StoreDiagnostic::Job { job, diagnostic: Box::new(diagnostic) }),
            // Nobody is asked about something that nobody sees being done, and it must not wait.
            JobEvent::PromptRaised(prompt) => {
                return Ok(Some(Effect::CommandJob { job, command: JobCommand::Answer { prompt: prompt.id, answer: JobPromptAnswer::Dismissed } }));
            }
            JobEvent::Hosted { .. } | JobEvent::Progress(_) | JobEvent::PromptWithdrawn(_) | JobEvent::Finished(_) => {}
            JobEvent::Entries(batch) => {
                free_records(batch);
                return too_late("JobEvent::Entries");
            }
            JobEvent::Planned { .. } => return too_late("JobEvent::Planned"),
            JobEvent::Listed(_) => return too_late("JobEvent::Listed"),
            JobEvent::BackendProbed(_) => return too_late("JobEvent::BackendProbed"),
        }
        Ok(None)
    }

    /// The job of a listing that was complete has ended. Whatever became of it is no failure of the
    /// listing: nothing is listed again, no candidate is left out for it, and the job's ending stays
    /// as it is. What there is to tell goes to the log.
    pub(super) fn comparison_ended(&mut self, job: JobId, end: &JobEnd, archive: Option<&ArchiveJobEnding>) -> JobHasEnded {
        self.hear_of_own_headers(job, end, archive);
        let record = self.jobs.get_mut(&job).expect("the caller has seen it");
        record.compares = false;
        let attendance = record.begun.attendance;
        if let Some(document) = record.lists_for().and_then(|document| self.documents.get_mut(&document)) {
            document.jobs.remove(&job);
        }
        self.may_be_forgotten(job);
        JobHasEnded { attendance, ending: LISTED, listing_died_of: None }
    }

    /// What the end of any job says about entries' own headers: of a listing, how the comparison
    /// came out; of another, what it met in the entries that it read.
    pub(super) fn hear_of_own_headers(&mut self, job: JobId, end: &JobEnd, of_its_archive: Option<&ArchiveJobEnding>) {
        let Some(record) = self.jobs.get(&job) else { return };
        // A listing that ended before it was complete compared nothing, and what became of it is told.
        let is_about_own_headers = record.lists.is_none() || record.compares;
        let was_told_to_stop = record.is_stopping;
        let reported = match of_its_archive {
            Some(ArchiveJobEnding::Reported(report)) => Some(&report.own_headers),
            Some(ArchiveJobEnding::WorkerDied { .. }) | None => None,
        };
        let mut found = reported.cloned().filter(|own_headers| *own_headers != ArchiveOwnHeaders::NotCompared);

        if record.lists.is_some() {
            if let Some((_, document)) = being_read_by(&mut self.documents, record, job) {
                let archive = &mut document.archive;
                match found.take() {
                    Some(own_headers) => archive.own_headers_are(own_headers),
                    None if matches!(end, JobEnd::Reported(JobOutcome::Completed { .. })) => archive.own_headers = Some(ArchiveOwnHeaders::NotCompared),
                    None => {}
                }
                // Also if a worker ends and says that it is at it.
                archive.comparing_stopped(match end {
                    JobEnd::Reported(JobOutcome::Cancelled { .. }) => "it was cancelled".to_owned(),
                    end => diagnosis_of_end(end, of_its_archive).unwrap_or_else(|| "its worker is gone".to_owned()),
                });
                found.clone_from(&archive.own_headers);
            }
        } else if let Some(listing) = record.entries_from
            && let Some(document) = record.view.document.and_then(|document| self.documents.get_mut(&document))
            && document.archive.listing == Some(listing)
            && found.as_ref().is_some_and(ArchiveOwnHeaders::others_may_show_different_files)
        {
            document.archive.is_told_otherwise = true;
        }

        if let Some(ArchiveOwnHeaders::Compared { disagree, end, .. }) = &found {
            let is_worth_a_word = match end {
                OwnHeaderComparisonEnd::Finished | OwnHeaderComparisonEnd::Underway => false,
                OwnHeaderComparisonEnd::LongerThanTheFile => true,
                OwnHeaderComparisonEnd::Stopped { .. } => !was_told_to_stop,
            };
            if is_about_own_headers && (is_worth_a_word || *disagree != EntryDisagreementCounts::default()) {
                self.diagnostics.write(StoreDiagnostic::OwnHeaders { job, found: Box::new(found.expect("it was looked into")) });
            }
        }
    }
}
