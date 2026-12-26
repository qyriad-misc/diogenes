//! What a job asks a person, from the event to the answer (0008 §3; 0002 D7).

use crate::job::{JobCommand, JobId, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute};
use crate::prompt::OpenPrompt;
use crate::{Effect, PromptAnswer, PromptId, PromptQuestion, StoreDiagnostic, StoreState};

impl StoreState {
    /// A job that runs has asked something.
    pub(super) fn job_asks(&mut self, job: JobId, JobPrompt { id, question }: JobPrompt) -> Option<Effect> {
        let record = self.jobs.get(&job)?;
        // Its question crossed with the cancel, which was its answer.
        if record.was_told_to_stop() {
            return None;
        }
        // The engine sees to this by itself. Whatever does not would wait for ever for somebody
        // who is not there.
        if record.prompts == JobPromptRoute::Unattended {
            self.diagnostics.write(StoreDiagnostic::UnattendedJobAsked { job });
            return Some(Effect::CommandJob { job, command: JobCommand::Answer { prompt: id, answer: JobPromptAnswer::Dismissed } });
        }

        // Of a document that has closed there is no window to ask in.
        let about = record.view.document.filter(|document| self.documents.contains_key(document));
        self.withdraw_job_question(job, id);
        let prompt = self.next_prompt_id();
        self.prompts.insert(prompt, OpenPrompt { question: PromptQuestion::Job { job, prompt: id, question }, about, invocation: None });
        self.jobs.get_mut(&job)?.asks.insert(id, prompt);
        None
    }

    /// `Err`: it does not fit, and the question stays open.
    pub(crate) fn job_question_answered(&mut self, prompt: PromptId, answer: PromptAnswer) -> Result<Option<Effect>, StoreDiagnostic> {
        let asked = self.prompts.get(prompt).map(|open| &open.question);
        let Some(PromptQuestion::Job { job, prompt: id, question }) = asked else { return Err(StoreDiagnostic::UnknownPrompt { prompt }) };
        let (job, id) = (*job, *id);
        let answer = match answer {
            PromptAnswer::Dismissed => JobPromptAnswer::Dismissed,
            PromptAnswer::Job(answer) if answers(&answer, question) => answer,
            _ => return Err(StoreDiagnostic::JobAnswerDoesNotFit { prompt }),
        };
        Ok(self.command_job(job, JobCommand::Answer { prompt: id, answer }))
    }

    /// Nobody needs to answer it any more. Nothing for one that is not open: its answer and its
    /// withdrawal have crossed.
    pub(super) fn withdraw_job_question(&mut self, job: JobId, id: JobPromptId) {
        if let Some(prompt) = self.jobs.get_mut(&job).and_then(|record| record.asks.remove(&id)) {
            self.prompts.remove(prompt);
        }
    }

    pub(super) fn withdraw_questions_of(&mut self, job: JobId) {
        let asked = self.jobs.get_mut(&job).map(|record| std::mem::take(&mut record.asks)).unwrap_or_default();
        for prompt in asked.into_values() {
            self.prompts.remove(prompt);
        }
    }
}

/// The engine takes an answer of another kind for none at all, and so would skip what a person
/// has just decided.
fn answers(answer: &JobPromptAnswer, question: &JobPromptQuestion) -> bool {
    match answer {
        JobPromptAnswer::Conflict { .. } | JobPromptAnswer::KeepBothAs { .. } => matches!(question, JobPromptQuestion::Conflict { .. }),
        JobPromptAnswer::Password { .. } => matches!(question, JobPromptQuestion::Password { .. }),
        JobPromptAnswer::EntryFailed { .. } => matches!(question, JobPromptQuestion::EntryFailed { .. }),
        JobPromptAnswer::Dismissed => true,
    }
}
