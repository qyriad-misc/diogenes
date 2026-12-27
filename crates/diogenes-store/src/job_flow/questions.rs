//! What a job asks a person, from the event to the answer (0008 §3; 0002 D7).

use diogenes_ui_model::{OperationId, OperationJobDoubts, OperationRuns};

use crate::job::{JobCommand, JobId, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute};
use crate::prompt::OpenPrompt;
use crate::{Effect, PromptAnswer, PromptId, PromptQuestion, StoreDiagnostic, StoreState};

impl StoreState {
    /// A job that runs has asked something.
    pub(super) fn job_asks(&mut self, job: JobId, JobPrompt { id, question }: JobPrompt) -> Option<Effect> {
        let record = self.jobs.get(&job)?;
        // Its question crossed with the cancel, which was its answer.
        if record.is_stopping {
            return None;
        }
        // The engine sees to this by itself. Whatever does not would wait for ever for somebody
        // who is not there.
        if record.prompts == JobPromptRoute::Unattended {
            self.diagnostics.write(StoreDiagnostic::UnattendedJobAsked { job });
            return Some(Effect::CommandJob { job, command: JobCommand::Answer { prompt: id, answer: JobPromptAnswer::Dismissed } });
        }

        // Whoever would be asked could not be told what they would agree to.
        let operation = record.view.operation;
        if matches!(question, JobPromptQuestion::GoAhead { .. }) && !self.may_ask_to_go_on(operation) {
            self.diagnostics.write(StoreDiagnostic::JobDoubtNotDeclared { job, operation });
            return Some(Effect::CommandJob { job, command: JobCommand::Answer { prompt: id, answer: JobPromptAnswer::Dismissed } });
        }

        // Of a document that has closed there is no window to ask in.
        let about = record.view.document.filter(|document| self.documents.contains_key(document));
        self.withdraw_job_question(job, id);
        let prompt = self.next_prompt_id();
        self.prompts.insert(prompt, OpenPrompt { question: PromptQuestion::Job { job, prompt: id, question }, about, invocation: None, is_set_aside: false });
        self.jobs.get_mut(&job)?.asks.insert(id, prompt);
        None
    }

    /// Whether the operation declares that its job may ask if it is to go on (0051 section 1).
    fn may_ask_to_go_on(&self, operation: OperationId) -> bool {
        self.definition.operations.iter().any(|declared| {
            declared.id == operation && matches!(declared.runs, OperationRuns::AsJob { doubts: OperationJobDoubts::MayAsk { .. }, .. })
        })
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

    /// Somebody leaves it for later. The worker never hears of it (0028 item 3).
    pub(crate) fn set_job_question_aside(&mut self, prompt: PromptId) -> Result<(), StoreDiagnostic> {
        let open = self.prompts.get_mut(prompt).ok_or(StoreDiagnostic::UnknownPrompt { prompt })?;
        if !matches!(open.question, PromptQuestion::Job { .. }) {
            return Err(StoreDiagnostic::OnlyJobQuestionsCanBeSetAside { prompt });
        }
        open.is_set_aside = true;
        Ok(())
    }

    /// Only somebody who asks for them brings them back, and no timer: in a small extraction that
    /// would be at once, and Escape would seem broken (0028 item 3.2).
    pub(crate) fn bring_job_questions_back(&mut self, job: JobId) {
        let Some(record) = self.jobs.get(&job) else { return };
        for prompt in record.asks.values() {
            if let Some(open) = self.prompts.get_mut(*prompt) {
                open.is_set_aside = false;
            }
        }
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
        JobPromptAnswer::GoAhead => matches!(question, JobPromptQuestion::GoAhead { .. }),
        JobPromptAnswer::Dismissed => true,
    }
}
