//! Every question that the store has open, put as the plan says (0002 D7; 0027 items 2.3, 4.5).
//!
//! | Question | Put by |
//! |---|---|
//! | `Gather` | [`crate::gather`], step by step |
//! | `Job` | `job`: one dialog for each kind |
//! | `Consequence`, `Declared`, `JobsUnfinished` | this, with the dialog of `alert` and nothing in it |

pub(crate) mod alert;
pub(crate) mod job;

use std::cell::RefCell;
use std::collections::BTreeMap;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeBeforeConsequence};
use diogenes_store::job::JobControl;
use diogenes_store::{Intent, PhraseArguments, PromptAnswer, PromptId, PromptQuestion, StoreView, legible_text};
use gtk::glib;

use self::alert::{GnomeAlert, GnomeShownAlert};
use self::job::{GnomeJobQuestion, GnomeJobReply};
use crate::collection::GnomeCellFormat;
use crate::gather::GnomeGathering;
use crate::job::GnomeJobWords;
use crate::shell::GnomeShell;
use crate::wording::{fill_by_name, name_of};

/// The questions that are being asked.
#[derive(Debug, Default)]
pub(crate) struct GnomePrompts {
    asked: RefCell<BTreeMap<PromptId, GnomeAskedPrompt>>,
}

/// A question that has been put.
#[derive(Debug)]
struct GnomeAskedPrompt {
    /// Taken down by being dropped.
    asks: GnomeAsking,
    /// The window it is asked in, which is not to be given a document meanwhile. The store does
    /// not know it: a question that is about no document is put in the window in front.
    window: Option<adw::ApplicationWindow>,
    /// Whether it is a job that asks. Such a question outlives the window.
    is_a_jobs: bool,
}

/// What asks. Dropped, it takes itself down and answers nothing.
#[derive(Debug)]
enum GnomeAsking {
    Steps(#[expect(dead_code, reason = "held for its end")] GnomeAskingTask),
    Alert(GnomeShownAlert),
    /// It is answered already.
    Nothing,
}

#[derive(Debug)]
struct GnomeAskingTask(glib::JoinHandle<()>);

impl Drop for GnomeAskingTask {
    fn drop(&mut self) {
        // For one that has answered it does nothing.
        self.0.abort();
    }
}

impl GnomePrompts {
    /// Takes down what has been answered or withdrawn, and puts what is new.
    pub(crate) fn show(&self, shell: &GnomeShell, view: StoreView<'_>) {
        let gone: Vec<_> = {
            let mut asked = self.asked.borrow_mut();
            let ids: Vec<_> = asked.keys().copied().filter(|id| !view.prompts().any(|(open, _)| open == *id)).collect();
            ids.into_iter().filter_map(|id| asked.remove(&id)).collect()
        };
        drop(gone);

        for (id, question) in view.prompts() {
            if !self.asked.borrow().contains_key(&id) {
                let asked = ask(shell, id, question, view);
                self.asked.borrow_mut().insert(id, asked);
            }
        }
    }

    /// Whether a question that is still open was put in this window.
    pub(crate) fn is_asking_in(&self, window: &adw::ApplicationWindow, view: StoreView<'_>) -> bool {
        let asked = self.asked.borrow();
        view.prompts().filter_map(|(prompt, _)| asked.get(&prompt)).any(|asked| asked.window.as_ref() == Some(window))
    }

    /// Whether what is in front in `window` is a question of a job.
    pub(crate) fn a_job_asks_in_front_of(&self, window: &adw::ApplicationWindow) -> bool {
        let Some(front) = window.visible_dialog() else { return false };
        let is_in_front = |asked: &GnomeAskedPrompt| matches!(&asked.asks, GnomeAsking::Alert(alert) if alert.is(&front));
        self.asked.borrow().values().any(|asked| asked.is_a_jobs && is_in_front(asked))
    }

    /// `window` is about to go. A job's question that was put in it is not answered by that, and
    /// the next [`show`](Self::show) puts it anew. Any other is dismissed, if it is still open: whoever
    /// closed the window has left what they had begun in it (0021 item 5.4).
    pub(crate) fn leave(&self, shell: &GnomeShell, window: &adw::ApplicationWindow, view: StoreView<'_>) {
        let left: Vec<_> = {
            let mut asked = self.asked.borrow_mut();
            let ids: Vec<_> = asked.iter().filter(|(_, asked)| asked.window.as_ref() == Some(window)).map(|(id, _)| *id).collect();
            ids.into_iter().filter_map(|id| Some((id, asked.remove(&id)?))).collect()
        };
        for (prompt, asked) in left {
            drop(asked);
            let still_open = view.prompts().find(|(open, _)| *open == prompt).map(|(_, question)| question);
            match still_open {
                None | Some(PromptQuestion::Job { .. }) => {}
                Some(_) => {
                    self.asked.borrow_mut().insert(prompt, dismissed(shell, prompt));
                }
            }
        }
    }
}

fn ask(shell: &GnomeShell, prompt: PromptId, question: &PromptQuestion, view: StoreView<'_>) -> GnomeAskedPrompt {
    let plan = shell.plan;
    match question {
        PromptQuestion::Gather { action, initial, .. } => {
            let Some(plan) = plan.gathering.iter().find(|planned| planned.action == *action) else { return not_planned(shell, prompt, question) };
            let window = shell.window_for(view.prompt_document(prompt));
            let gathering = GnomeGathering {
                prompt,
                plan,
                definition: shell.definition,
                wording: shell.wording,
                store: shell.store.clone(),
                shell: shell.weak(),
                archive: view.prompt_document(prompt).and_then(|document| view.location(document)).and_then(name_of),
                parent: window.clone(),
                initial: initial.clone(),
            };
            // Begins from the loop, when this turn is over.
            GnomeAskedPrompt { asks: GnomeAsking::Steps(GnomeAskingTask(glib::spawn_future_local(gathering.ask()))), window, is_a_jobs: false }
        }
        PromptQuestion::Consequence { action, .. } => match plan.consequences.iter().find(|planned| planned.action == *action).map(|planned| &planned.before) {
            Some(GnomeBeforeConsequence::Ask(dialog)) => put(shell, prompt, dialog, &PhraseArguments::NONE, view),
            Some(GnomeBeforeConsequence::ProceedWithoutAsking) => {
                shell.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
                GnomeAskedPrompt { asks: GnomeAsking::Nothing, window: None, is_a_jobs: false }
            }
            None => not_planned(shell, prompt, question),
        },
        PromptQuestion::Declared { question: declared, arguments } => match plan.questions.iter().find(|planned| planned.question == *declared) {
            Some(planned) => put(shell, prompt, &planned.dialog, arguments, view),
            None => not_planned(shell, prompt, question),
        },
        PromptQuestion::JobsUnfinished { .. } => match &plan.quit_with_jobs {
            Some(planned) => put(shell, prompt, &planned.dialog, &PhraseArguments::NONE, view),
            None => not_planned(shell, prompt, question),
        },
        PromptQuestion::Job { job, prompt: _, question } => {
            let state = view.job(*job);
            // Only in a window of its own document. No other has to do with it, and it would block what is done there.
            let document = view.prompt_document(prompt);
            let window = document.and_then(|document| shell.window_of(document));
            let question = GnomeJobQuestion {
                question,
                called: state.map(|state| GnomeJobWords { plan, wording: shell.wording }.called(state)).unwrap_or_default(),
                planned: state.and_then(|state| plan.jobs.iter().find(|planned| planned.operation == state.operation)),
                archive: state.and_then(|state| name_of(&state.archive)),
                destination: state.and_then(|state| Some(legible_text(&state.destination.as_ref()?.last_name_lossy()).into_owned())),
                plan: &plan.job_questions,
                wording: shell.wording,
            };
            let (store, job) = (shell.store.clone(), *job);
            let shown = question.put(window.as_ref(), move |reply| {
                store.dispatch(match reply {
                    GnomeJobReply::CloseWindow => Intent::CloseRequested { documents: document.into_iter().collect() },
                    GnomeJobReply::Answer(answer) => Intent::PromptAnswered { prompt, answer: PromptAnswer::Job(answer) },
                    GnomeJobReply::StopJob => Intent::JobControlRequested { job, control: JobControl::Cancel },
                    // It leaves `prompts()` with that, and is put again when it is back there.
                    GnomeJobReply::SetAside => Intent::JobQuestionSetAside { prompt },
                });
            });
            GnomeAskedPrompt { asks: GnomeAsking::Alert(shown), window, is_a_jobs: true }
        }
    }
}

/// A dialog with nothing in it but its words and its responses.
fn put(shell: &GnomeShell, prompt: PromptId, plan: &'static GnomeAlertDialogPlan, arguments: &PhraseArguments, view: StoreView<'_>) -> GnomeAskedPrompt {
    let heading = shell.wording.plain(&plan.heading);
    let body = plan.body.as_ref().map(|body| shell.wording.message(body));
    // Asked for by the names in the words, since that is all that `PhraseArguments` answers to.
    let format = GnomeCellFormat::of_the_desktop();
    let names = heading.split('{').skip(1).chain(body.iter().flat_map(|body| body.split('{').skip(1))).filter_map(|rest| rest.split_once('}'));
    let values: Vec<_> = names.filter_map(|(name, _)| Some((name, format.text(arguments.get(name)?.as_cell())))).collect();
    let values: Vec<_> = values.iter().map(|(name, value)| (*name, value.as_str())).collect();
    let alert = GnomeAlert::new(plan, shell.wording, &fill_by_name(&heading, &values), body.as_ref().map(|body| fill_by_name(body, &values)).as_deref());

    let window = shell.window_for(view.prompt_document(prompt));
    let store = shell.store.clone();
    let shown = alert.present(window.as_ref(), move |answer| {
        let answer = match answer {
            Some(GnomeAlertAnswer::Proceed) => PromptAnswer::Proceed,
            Some(GnomeAlertAnswer::Choose(choice)) => PromptAnswer::Chose(choice),
            Some(GnomeAlertAnswer::Dismiss) | None => PromptAnswer::Dismissed,
            Some(GnomeAlertAnswer::AnswerJob(answer)) => {
                glib::g_critical!("diogenes", "the plan answers a question that is no job's with {answer:?}; the question is dismissed. This is a mistake in the resolver or in an override.");
                PromptAnswer::Dismissed
            }
        };
        store.dispatch(Intent::PromptAnswered { prompt, answer });
    });
    GnomeAskedPrompt { asks: GnomeAsking::Alert(shown), window, is_a_jobs: false }
}

/// Left alone it would wait for ever, and dismissing is the least destructive of its answers (0002 D7.3).
fn not_planned(shell: &GnomeShell, prompt: PromptId, question: &PromptQuestion) -> GnomeAskedPrompt {
    glib::g_critical!("diogenes", "the plan does not say how to put {question:?}; it is dismissed. This is a mistake in the resolver or in an override.");
    dismissed(shell, prompt)
}

fn dismissed(shell: &GnomeShell, prompt: PromptId) -> GnomeAskedPrompt {
    shell.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
    GnomeAskedPrompt { asks: GnomeAsking::Nothing, window: None, is_a_jobs: false }
}
