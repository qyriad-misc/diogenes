//! Every question that the store has open, from the turn that brings it to its answer (0002 D7).
//!
//! | The question | Put by |
//! |---|---|
//! | what an action needs | `gather` |
//! | before something is destroyed, the app's own, before a Quit | [`message_box`] |
//! | a running job's | [`job`], with the box of [`message_box`] for whether to go ahead; if it is about a name that was refused, a box that says why comes first |

mod job;
pub(crate) mod message_box;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{KdeApplication, KdeDialogMethods, KdeDialogParent, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods, qt};
use diogenes_plan::kde::{KdeBeforeConsequence, KdeMessageBoxPlan};
use diogenes_store::job::{JobControl, JobId, JobPromptQuestion};
use diogenes_store::{DocumentId, Intent, PromptAnswer, PromptId, PromptQuestion, StoreView};
use diogenes_ui_model::ActionId;

use crate::collection::KdeCellFormat;
use crate::gather::ask_for_parameters;
use crate::page::KdePageTitle;
use crate::shell::{KdeInvocation, KdeShell};
use crate::window::KdeSceneWindow;
use crate::wording::report;
use job::{KdeJobAsking, KdeJobReply};
use message_box::new_message_box;

type Dialog = KdeQtParented<qt::QDialog>;
type Window = Rc<KdeSceneWindow>;

/// The prompts that have been put. The store has them in the order they came.
#[derive(Debug, Default)]
pub(crate) struct KdeAskedPrompts(RefCell<BTreeMap<PromptId, KdeAskedPrompt>>);

/// A question that has been put.
#[derive(Debug, Default)]
struct KdeAskedPrompt {
    /// What asks it, until it is answered. `None`: nobody could be asked, or nobody has to be.
    dialog: Option<Dialog>,
    /// The window it is asked in, which is not to be given a document meanwhile. The store does
    /// not know it ([`KdeShell::window_for`]). Of a question that is in none, nothing.
    window: Weak<KdeSceneWindow>,
}

impl KdeAskedPrompts {
    /// See [`KdeRealisedApp::questions`](crate::KdeRealisedApp::questions).
    pub(crate) fn dialogs(&self) -> Vec<(Dialog, Option<KdeQtParented<qt::KXmlGuiWindow>>)> {
        self.0.borrow().values().filter_map(|asked| Some((asked.dialog.clone()?, asked.window.upgrade().map(|window| window.widget.clone())))).collect()
    }
}

impl KdeAskedPrompt {
    fn is_in(&self, window: &Window) -> bool {
        std::ptr::eq(self.window.as_ptr(), Rc::as_ptr(window))
    }
}

impl KdeShell {
    /// Notes that this prompt has its answer. `false`: it has gone, or is asked anew, and wants
    /// none from this dialog.
    fn has_been_answered(&self, prompt: PromptId) -> bool {
        self.asked.0.borrow_mut().get_mut(&prompt).is_some_and(|asked| asked.dialog.take().is_some())
    }

    /// Whether a question that is still open was put in this window.
    pub(crate) fn is_asking(&self, window: &Window, view: StoreView<'_>) -> bool {
        let asked = self.asked.0.borrow();
        view.prompts().filter_map(|(prompt, _)| asked.get(&prompt)).any(|asked| asked.is_in(window))
    }

    /// Its questions go with a window, unanswered; and who closes it wants none of what they
    /// ask (0021 item 5, note 4). Those about its documents the store has withdrawn already.
    ///
    /// But a job that goes on still has to be told, and closing a window is no answer: its
    /// question is put again, in no window (0027 items 2.3, 4.5).
    pub(crate) fn dismiss_what_is_asked_in(&self, ui: KdeUiThread, closing: &Window) {
        let (asked_there, taken_down): (Vec<PromptId>, Vec<Option<Dialog>>) = {
            let mut asked = self.asked.0.borrow_mut();
            let there: Vec<_> = asked.iter().filter(|(_, asked)| asked.is_in(closing) && asked.dialog.is_some()).map(|(prompt, _)| *prompt).collect();
            there.into_iter().filter_map(|prompt| Some((prompt, asked.remove(&prompt)?.dialog))).unzip()
        };
        // Here, while nobody waits for what it says. On a real desktop Qt closes it with its window, but only once this
        // turn has put the job's question again: then its "Cancel" would be the answer to that.
        for dialog in taken_down.into_iter().flatten() {
            let _ = dialog.close(ui); // Gone: with its window.
        }
        let is_open_and_no_job_s = |prompt: &PromptId| {
            self.store.with(|store| store.view().prompts().any(|(open, question)| open == *prompt && !matches!(question, PromptQuestion::Job { .. })))
        };
        for prompt in asked_there.into_iter().filter(is_open_and_no_job_s) {
            self.asked.0.borrow_mut().insert(prompt, KdeAskedPrompt::default());
            self.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
        }
    }

    /// KDE's own window of this job has come, half a second into it, where nothing else of the desktop's shows jobs. It lies over what
    /// the job asks and has the keyboard, so that an Escape meant for the question would stop the job.
    pub(crate) fn bring_question_to_front(&self, ui: KdeUiThread, job: JobId) {
        let asks = self.store.with(|store| store.view().prompts().find(|(_, question)| matches!(question, PromptQuestion::Job { job: asks, .. } if *asks == job)).map(|(prompt, _)| prompt));
        let Some(dialog) = asks.and_then(|prompt| self.asked.0.borrow().get(&prompt)?.dialog.clone()) else { return };
        let ours: Vec<_> = self.windows().iter().map(|window| window.widget.upcast()).chain([dialog.upcast()]).collect();
        if KdeApplication::is_another_window_active(ui, &ours) {
            let _ = dialog.bring_to_front(ui); // Gone: answered just now.
        }
    }

    /// Takes down what has gone, and puts what is new.
    pub(crate) fn show_prompts(self: &Rc<Self>, ui: KdeUiThread, view: StoreView<'_>, invoked: &[KdeInvocation]) {
        let out_of_place = |(prompt, asked): (&PromptId, &KdeAskedPrompt)| match view.prompts().find(|(open, _)| open == prompt) {
            None => true,
            // It goes where the job's document goes, and when that closes into no window.
            Some((_, PromptQuestion::Job { .. })) => {
                let belongs_in = view.prompt_document(*prompt).and_then(|document| self.window_of(document));
                belongs_in.as_ref().map_or(asked.window.strong_count() > 0, |window| !asked.is_in(window))
            }
            Some(_) => false,
        };
        let taken_down: Vec<_> = {
            let mut asked = self.asked.0.borrow_mut();
            let ids: Vec<_> = asked.iter().filter(|asked| out_of_place(*asked)).map(|(prompt, _)| *prompt).collect();
            ids.into_iter().filter_map(|prompt| asked.remove(&prompt)?.dialog).collect()
        };
        for dialog in taken_down {
            let _ = dialog.close(ui); // Gone: with its window.
        }

        for (id, question) in view.prompts() {
            if self.asked.0.borrow().contains_key(&id) {
                continue;
            }
            // First, or an answer that is given at once would find nobody asked.
            self.asked.0.borrow_mut().insert(id, KdeAskedPrompt::default());
            match self.ask(ui, id, question, view, invoked) {
                KdeAsking::Dialog(dialog, window) => {
                    let asked = KdeAskedPrompt { dialog: Some(dialog.clone()), window: window.as_ref().map(Rc::downgrade).unwrap_or_default() };
                    self.asked.0.borrow_mut().insert(id, asked);
                    show(ui, &dialog, window.as_ref());
                }
                KdeAsking::AnsweredAlready(answer) => self.store.dispatch(Intent::PromptAnswered { prompt: id, answer }),
            }
        }
    }

    fn ask(self: &Rc<Self>, ui: KdeUiThread, prompt: PromptId, question: &PromptQuestion, view: StoreView<'_>, invoked: &[KdeInvocation]) -> KdeAsking {
        let window = match question {
            PromptQuestion::Gather { action, .. } | PromptQuestion::Consequence { action, .. } => self.window_for(ui, view.prompt_document(prompt), Some(*action), invoked),
            PromptQuestion::Declared { .. } | PromptQuestion::JobsUnfinished { .. } => self.window_for(ui, view.prompt_document(prompt), None, invoked),
            // Only in a window of its own document. No other has to do with it, and it would block
            // what is done there.
            PromptQuestion::Job { .. } => view.prompt_document(prompt).and_then(|document| self.window_of(document)),
        };
        let parent = window.as_ref().map(|window| window.widget.upcast());
        let parent = parent.as_ref();
        let shell = Rc::downgrade(self);
        let answered = move |answer| {
            // Taken down because the prompt has gone: there is nobody to answer.
            if let Some(shell) = shell.upgrade().filter(|shell| shell.has_been_answered(prompt)) {
                shell.store.dispatch(Intent::PromptAnswered { prompt, answer });
            }
        };

        let no_values = |_: &str| None;
        let put_box = |plan: &'static KdeMessageBoxPlan, answered| new_message_box(ui, self.wording, plan, parent, no_values, answered).map(Some);
        let asked: Result<Option<Dialog>, KdeQtObjectGone> = match question {
            PromptQuestion::Gather { action, initial, .. } => match self.plan.gathering.iter().find(|planned| planned.action == *action) {
                Some(planned) => ask_for_parameters(ui, self, planned, initial, parent, answered),
                None => Ok(None),
            },
            PromptQuestion::Consequence { action, .. } => match self.plan.consequences.iter().find(|planned| planned.action == *action).map(|planned| &planned.before) {
                Some(KdeBeforeConsequence::ProceedWithoutAsking) => return KdeAsking::AnsweredAlready(PromptAnswer::Proceed),
                Some(KdeBeforeConsequence::Ask(plan)) => put_box(plan, answered),
                None => Ok(None),
            },
            PromptQuestion::Declared { question, arguments } => match self.plan.questions.iter().find(|planned| planned.question == *question) {
                Some(planned) => {
                    let format = KdeCellFormat::new(ui);
                    let value_of = |name: &str| arguments.get(name).map(|value| format.text(value.as_cell()));
                    new_message_box(ui, self.wording, &planned.message_box, parent, value_of, answered).map(Some)
                }
                None => Ok(None),
            },
            PromptQuestion::JobsUnfinished { jobs } => match &self.plan.quit_with_jobs {
                Some(plan) => {
                    let value_of = |name: &str| match name {
                        "app" => Some(self.definition.identity.display_name.to_owned()),
                        "jobs" => Some(jobs.iter().filter_map(|job| self.in_words(view, *job)).collect::<Vec<_>>().join(", ")),
                        _ => None,
                    };
                    new_message_box(ui, self.wording, plan, parent, value_of, answered).map(Some)
                }
                None => Ok(None),
            },
            PromptQuestion::Job { job, question: JobPromptQuestion::Conflict { refused: Some(refused), .. }, .. } => {
                let shell = Rc::downgrade(self);
                let read = move |ui| {
                    if let Some(shell) = shell.upgrade() {
                        shell.ask_after_the_refusal(ui, prompt);
                    }
                };
                self.asking(ui, view, *job, parent).refusal(refused, read).map(Some)
            }
            PromptQuestion::Job { job, question, .. } => self.ask_for_a_job(ui, prompt, *job, question, view, parent).map(Some),
        };
        match asked {
            Ok(Some(dialog)) => return KdeAsking::Dialog(dialog, window),
            Ok(None) => report(format_args!("the plan has no way to ask {question:?}; it is dismissed")),
            Err(gone) => report(format_args!("nobody could be asked {question:?}: {gone}")),
        }
        // Left alone it would wait for ever, and dismissing is the least destructive of its
        // answers (0002 D7.3).
        KdeAsking::AnsweredAlready(PromptAnswer::Dismissed)
    }

    fn asking<'a>(&self, ui: KdeUiThread, view: StoreView<'a>, job: JobId, parent: KdeDialogParent<'a>) -> KdeJobAsking<'a> {
        let job = view.job(job);
        let is_in_doubt = job.and_then(|job| job.document).is_some_and(|document| view.contents_doubt(document).is_some());
        KdeJobAsking { ui, wording: self.wording, plan: &self.plan.job_questions, planned: job.and_then(|job| self.plan.jobs.iter().find(|planned| planned.operation == job.operation)), archive: job.map(|job| &job.archive), destination: job.and_then(|job| job.destination.as_ref()), is_in_doubt, parent }
    }

    fn ask_for_a_job(self: &Rc<Self>, ui: KdeUiThread, prompt: PromptId, job: JobId, question: &JobPromptQuestion, view: StoreView<'_>, parent: KdeDialogParent<'_>) -> Result<Dialog, KdeQtObjectGone> {
        let shell = Rc::downgrade(self);
        self.asking(ui, view, job, parent).dialog(question, move |reply| {
            if let Some(shell) = shell.upgrade().filter(|shell| shell.has_been_answered(prompt)) {
                shell.store.dispatch(match reply {
                    KdeJobReply::Answer(answer) => Intent::PromptAnswered { prompt, answer: PromptAnswer::Job(answer) },
                    KdeJobReply::StopJob => Intent::JobControlRequested { job, control: JobControl::Cancel },
                });
            }
        })
    }

    /// The box about a refused name has been read: the dialog takes its place, in the same window. If the
    /// question moves to another after that, it is put there from the beginning.
    fn ask_after_the_refusal(self: &Rc<Self>, ui: KdeUiThread, prompt: PromptId) {
        // Taken down, and not read: within a turn, and with the store in use.
        let Some(window) = self.asked.0.borrow().get(&prompt).filter(|asked| asked.dialog.is_some()).map(|asked| asked.window.upgrade()) else { return };
        let parent = window.as_ref().map(|window| window.widget.upcast());
        let next = self.store.with(|store| {
            let view = store.view();
            view.prompts().find(|(open, _)| *open == prompt).and_then(|(_, question)| match question {
                PromptQuestion::Job { job, question, .. } => Some(self.ask_for_a_job(ui, prompt, *job, question, view, parent.as_ref())),
                _ => None,
            })
        });
        match next {
            Some(Ok(dialog)) => {
                if let Some(asked) = self.asked.0.borrow_mut().get_mut(&prompt) {
                    asked.dialog = Some(dialog.clone());
                }
                show(ui, &dialog, window.as_ref());
            }
            Some(Err(gone)) => {
                report(format_args!("nobody could be asked for another name: {gone}"));
                self.has_been_answered(prompt);
                self.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
            }
            // The next turn takes it off the list.
            None => {}
        }
    }

    /// What a job does to what: "Extracting “backup.zip”".
    fn in_words(&self, view: StoreView<'_>, job: JobId) -> Option<String> {
        let job = view.job(job)?;
        let activity = self.plan.jobs.iter().find(|planned| planned.operation == job.operation).map(|planned| self.wording.plain(&planned.activity)).unwrap_or_default();
        Some(format!("{activity} “{}”", KdePageTitle::of(&job.archive).name))
    }

    /// Where a question is put: in the window of the document it is about, else in the one where
    /// the action was invoked that asks, else in the one in front.
    fn window_for(&self, ui: KdeUiThread, document: Option<DocumentId>, action: Option<ActionId>, invoked: &[KdeInvocation]) -> Option<Window> {
        let of_the_gesture = || invoked.iter().rev().find(|gesture| Some(gesture.action) == action).and_then(|gesture| self.window(gesture.window));
        document.and_then(|document| self.window_of(document)).or_else(of_the_gesture).or_else(|| self.front_window(ui))
    }
}

fn show(ui: KdeUiThread, dialog: &Dialog, window: Option<&Window>) {
    // Of a question without a window nobody may be thinking just now.
    let _ = if window.is_some() { dialog.open_over_its_parent(ui) } else { dialog.open_without_activating(ui) }; // Gone: with its window.
}

/// What came of asking.
#[derive(Debug)]
enum KdeAsking {
    /// This dialog asks, not shown yet, in this window or in none.
    Dialog(Dialog, Option<Window>),
    /// The plan has the answer, or there is nobody and nothing to ask.
    AnsweredAlready(PromptAnswer),
}
