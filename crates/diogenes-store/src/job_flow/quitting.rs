//! The end of the app, where jobs stand against it (0027 item 5): for a Quit that has to end the process. One that
//! closes the windows is `CloseEverythingRequested`, which begins nothing that could still be taken back.

use diogenes_ui_model::{OperationId, OperationRuns};

use crate::answering::IntentOutcome;
use crate::job::{JobControl, JobId};
use crate::prompt::OpenPrompt;
use crate::state::Flow;
use crate::{
    DocumentLocation, OperationRefusal, OperationRefusalReason, PromptAnswer, PromptId, PromptQuestion, RequestAttendance,
    StoreDiagnostic, StoreJobState, StorePlatformRequest, StoreState, legible_text,
};

/// Of all requests to quit together: each that was not refused is answered, and all alike.
#[derive(Debug, Default)]
pub(crate) enum QuitProgress {
    #[default]
    NotAsked,
    /// Whether to stop the jobs is being asked.
    Asking { prompt: PromptId, requests: u32 },
    /// It is decided. Everything has closed, and the jobs that were stopped are cleaning up.
    Stopping { requests: u32 },
    /// Whoever asked has been told to end the process. It may be some time before that is gone, and
    /// more inputs may lie in the same turn.
    Decided,
}

/// What is said of anything that is to be begun now.
pub(crate) const WHILE_QUITTING: &str = "This app is quitting. Open it again when it has, and ask once more.";

pub(crate) fn refused_while_quitting() -> OperationRefusal {
    OperationRefusal { operation: OperationId(""), reason: OperationRefusalReason::NotNow, message: WHILE_QUITTING.to_owned() }
}

/// So many jobs are named in one sentence. More is a list that nobody reads.
const NAMED: usize = 3;

impl StoreState {
    /// From here on nothing is begun.
    pub(crate) fn is_ending(&self) -> bool {
        matches!(self.quit, QuitProgress::Stopping { .. } | QuitProgress::Decided)
    }

    pub(super) fn add_to_unfinished_jobs(&mut self, job: JobId) {
        // Ids are counted up, so it belongs at the end.
        if let Some(jobs) = self.unfinished_jobs_asked_about() {
            jobs.push(job);
        }
    }

    pub(super) fn remove_from_unfinished_jobs(&mut self, job: JobId) {
        if let Some(jobs) = self.unfinished_jobs_asked_about()
            && let Ok(at) = jobs.binary_search(&job)
        {
            jobs.remove(at);
        }
    }

    fn unfinished_jobs_asked_about(&mut self) -> Option<&mut Vec<JobId>> {
        let QuitProgress::Asking { prompt, .. } = self.quit else { return None };
        match &mut self.prompts.get_mut(prompt)?.question {
            PromptQuestion::JobsUnfinished { jobs } => Some(jobs),
            _ => None,
        }
    }

    /// For whoever asked and is not there to be asked back: they are told what stands against it.
    fn refused_because_of_jobs(&self) -> OperationRefusal {
        let jobs = self.view().jobs_that_outlive_windows().take(NAMED).map(|(_, job)| self.in_words(job));
        let mut named = jobs.collect::<Vec<_>>().join(", ");
        let others = self.jobs_for_the_person.len().saturating_sub(NAMED);
        if others > 0 {
            named += &format!(", and {others} more");
        }
        OperationRefusal {
            operation: OperationId(""),
            reason: OperationRefusalReason::NotNow,
            message: format!("This app was not closed, because it is still at work: {named}. Wait until that is done, or cancel it, and ask again."),
        }
    }

    /// The activity and the archive: "Extracting “backup.zip”".
    fn in_words(&self, job: &StoreJobState) -> String {
        let archive = match &job.archive {
            DocumentLocation::File(path) => {
                let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                format!("“{}”", legible_text(&name))
            }
            // Its temporary file is never to be shown as a place (0006 D1.2).
            DocumentLocation::Nested { .. } => "an archive inside another archive".to_owned(),
        };
        let activity = self.definition.operations.iter().find(|declared| declared.id == job.operation).and_then(|declared| match declared.runs {
            OperationRuns::AsJob { activity, .. } => self.definition.phrases.iter().find(|phrase| phrase.key == activity && phrase.offered_on.contains(self.platform)),
            OperationRuns::InUpdate => None,
        });
        activity.map_or_else(|| archive.clone(), |activity| format!("{} {archive}", activity.sentence_style))
    }
}

impl Flow<'_> {
    pub(crate) fn quit_requested(&mut self, attendance: RequestAttendance) -> IntentOutcome {
        let is_free_to_go = self.store.jobs_for_the_person.is_empty();
        match &mut self.store.quit {
            // It is on its way, whoever asks.
            QuitProgress::Stopping { requests } => *requests += 1,
            // Nothing has been begun since, or it was told to stop.
            QuitProgress::Decided => self.decide_quit(1, true),
            _ if attendance == RequestAttendance::Unattended && !is_free_to_go => {
                return IntentOutcome::Refused(self.store.refused_because_of_jobs());
            }
            QuitProgress::Asking { requests, .. } => *requests += 1,
            QuitProgress::NotAsked if is_free_to_go => self.stop_everything(1),
            QuitProgress::NotAsked => {
                let prompt = self.store.next_prompt_id();
                let question = PromptQuestion::JobsUnfinished { jobs: self.store.jobs_for_the_person.iter().copied().collect() };
                self.store.prompts.insert(prompt, OpenPrompt { question, about: None, invocation: None, is_set_aside: false });
                self.store.quit = QuitProgress::Asking { prompt, requests: 1 };
            }
        }
        IntentOutcome::Completed
    }

    /// `Err`: it does not fit, and the question stays open.
    pub(crate) fn unfinished_jobs_answered(&mut self, prompt: PromptId, answer: &PromptAnswer) -> Result<IntentOutcome, StoreDiagnostic> {
        let QuitProgress::Asking { requests, .. } = self.store.quit else { return Err(StoreDiagnostic::UnknownPrompt { prompt }) };
        match answer {
            PromptAnswer::Proceed => self.stop_everything(requests),
            PromptAnswer::Dismissed => {
                self.store.prompts.remove(prompt);
                self.decide_quit(requests, false);
            }
            _ => return Err(StoreDiagnostic::JobAnswerDoesNotFit { prompt }),
        }
        Ok(IntentOutcome::Completed)
    }

    /// Of a Quit that leaves the jobs alone.
    pub(crate) fn close_everything(&mut self) {
        self.refuse_all_that_wait();
        self.close_every_document();
    }

    fn close_every_document(&mut self) {
        let open: Vec<_> = self.store.documents.keys().copied().collect();
        open.into_iter().for_each(|document| self.close(document));
    }

    fn stop_everything(&mut self, requests: u32) {
        // First, so that what the application starts when it hears of the closing stops as well.
        self.store.quit = QuitProgress::Stopping { requests };
        self.refuse_all_that_wait();
        let jobs: Vec<_> = self.store.jobs_for_the_person.iter().copied().collect();
        for job in jobs {
            self.effects.extend(self.store.control_job(job, JobControl::Cancel));
        }
        self.close_every_document();
        // What is left was asked by the app about no document, this question among them.
        self.store.prompts.clear();
    }

    /// After every input: the last job may have ended with it.
    ///
    /// Only the jobs that outlive windows are waited for. The others make nothing that has to be
    /// cleaned up, and one of them may be a listing of a dead drive.
    pub(crate) fn quit_if_nothing_is_left(&mut self) {
        if let QuitProgress::Asking { requests, .. } = self.store.quit
            && self.store.jobs_for_the_person.is_empty()
        {
            self.stop_everything(requests);
        }
        // Looked at again: the application may have begun one when it heard that a document closes.
        if let QuitProgress::Stopping { requests } = self.store.quit
            && self.store.jobs_for_the_person.is_empty()
        {
            self.decide_quit(requests, true);
        }
    }

    fn decide_quit(&mut self, requests: u32, ends: bool) {
        self.store.quit = if ends { QuitProgress::Decided } else { QuitProgress::NotAsked };
        let decided = (0..requests).map(|_| StorePlatformRequest::QuitDecided { ends });
        self.store.outbox.platform_requests.extend(decided);
    }
}
