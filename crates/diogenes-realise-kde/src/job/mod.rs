//! Jobs where KDE shows jobs (0004 D5.4; 0012 C8; 0027 items 3 to 5): a `KdeJobPlan` for each,
//! and what is said when one has ended.
//!
//! A `KJob` is a view of the store's `StoreJobState`, brought up to date in every turn, and
//! executes nothing. What a person does to it anywhere is dispatched as
//! `Intent::JobControlRequested`.
//!
//! **What keeps the process** when there is no window is a `KJob`'s own `QEventLoopLocker`, and
//! nothing else. So whether there is one is the whole of the question how long the process lives:
//!
//! | A job | has a `KJob` |
//! |---|---|
//! | runs | shown as the plan says |
//! | was told to stop, and serves the person | one that is shown nowhere, until it has ended |
//! | was told to stop, and serves its document only | none: it may be a listing of a dead drive |
//! | has ended | none |

mod ending;
mod message;
mod row;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{KdeApplication, KdeJobAmount, KdeJobHandlers, KdeJobMethods, KdeJobProgress, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods, new_job, qt};
use diogenes_plan::PlanLabel;
use diogenes_plan::kde::{KdeJobPlan, KdeJobQueuedWords, KdeJobSurface, KdeJobUnit, KdePlan};
use diogenes_store::job::{JobAmount, JobControl, JobId, JobProgressSnapshot, JobQueueReason, JobState, JobTotal};
use diogenes_store::{CellValue, Intent, StoreJobEnding, StoreJobState, StoreView};

use crate::collection::KdeCellFormat;
use crate::page::KdePageTitle;
use crate::shell::KdeShell;
use crate::window::KdeSceneWindow;
use crate::wording::{fill, report};
use ending::tell_ending;
use row::KdeJobRow;

pub(crate) use message::KdeJobEndMessage;
pub(crate) use row::KdeJobRows;

/// KDE's window has come by then, and has been given the keyboard.
const AFTER_KDE_HAS: Duration = Duration::from_millis(200);

/// The jobs that the store has, by what is shown of them.
#[derive(Debug, Default)]
pub(crate) struct KdeShownJobs(RefCell<BTreeMap<JobId, KdeShownJob>>, RefCell<Vec<KdeQtParented<qt::QDialog>>>);

/// One job. Without either `KJob`, one that has ended, and of whose end all has been said.
#[derive(Debug, Default)]
struct KdeShownJob {
    view: Option<KdeJobView>,
    /// It was told to stop, and is cleaning up. Shown nowhere.
    stopping: Option<KdeQtParented<qt::KJob>>,
}

/// A job that is shown.
#[derive(Debug)]
struct KdeJobView {
    kjob: KdeQtParented<qt::KJob>,
    plan: Option<&'static KdeJobPlan>,
    since: Instant,
    /// KDE's own tracker has it.
    is_with_kde: bool,
    row: Option<KdeJobRow>,
    /// What its info message says, if it waits for something or makes folders.
    says: Option<String>,
    progress: Option<JobProgressSnapshot>,
}

impl KdeShownJobs {
    /// The boxes that tell how a job ended, as long as nobody has read them.
    pub(crate) fn told(&self, ui: KdeUiThread) -> Vec<KdeQtParented<qt::QDialog>> {
        let mut told = self.1.borrow_mut();
        told.retain(|dialog| dialog.is_wanted_visible(ui) == Ok(true));
        told.clone()
    }

    /// Takes one down, wherever it is shown.
    fn take_view(&self, job: JobId) -> Option<KdeJobView> {
        self.0.borrow_mut().get_mut(&job)?.view.take()
    }

    fn with_view<R>(&self, job: JobId, change: impl FnOnce(&mut KdeJobView) -> R) -> Option<R> {
        self.0.borrow_mut().get_mut(&job)?.view.as_mut().map(change)
    }
}

impl KdeShell {
    /// Brings everything that shows a job up to date. After the windows have their documents,
    /// for a job's row is in the window of its own.
    pub(crate) fn show_jobs(self: &Rc<Self>, ui: KdeUiThread, view: StoreView<'_>) {
        for (id, job) in view.jobs() {
            let is_known = self.jobs.0.borrow().contains_key(&id);
            if !is_known {
                self.jobs.0.borrow_mut().insert(id, KdeShownJob::default());
                if job.ending.is_none() {
                    let shown = self.new_view(ui, id, job);
                    self.jobs.0.borrow_mut().insert(id, KdeShownJob { view: Some(shown), stopping: None });
                }
            }
            if let Some(ending) = &job.ending {
                let is_told = is_known && self.jobs.0.borrow().get(&id).is_none_or(|shown| shown.view.is_none() && shown.stopping.is_none());
                if !is_told {
                    // First: while a box is open there is a window, and the process stays for it.
                    tell_ending(ui, self, view, id, job, ending);
                    self.finish(ui, id, ending);
                }
            } else if is_told_to_stop(job) {
                self.show_no_more(ui, id);
            } else if self.bring_up_to_date(ui, id, job, view.is_waiting_for_an_answer(id)).is_err() {
                // Only Qt could have deleted a `KJob` that has not finished, and nothing makes it.
                report(format_args!("{id:?} is shown no more, because Qt has deleted what showed it"));
                drop(self.jobs.take_view(id));
            }
        }

        // Of one that was forgotten the end was seen above, in the turn that brought it.
        self.jobs.0.borrow_mut().retain(|job, _| view.job(*job).is_some());
    }

    fn new_view(self: &Rc<Self>, ui: KdeUiThread, id: JobId, job: &StoreJobState) -> KdeJobView {
        let plan = self.plan.jobs.iter().find(|planned| planned.operation == job.operation);
        if plan.is_none() {
            report(format_args!("the plan does not say where a job of `{}` shows, so nothing shows it. This is a mistake in the resolver.", job.operation.0));
        }
        let control = |control| {
            let shell = self.weak();
            Box::new(move |ui| {
                if let Some(shell) = shell.upgrade() {
                    shell.control(ui, id, control);
                }
                // As the plan has it: whoever asked sees at once that it was heard.
                true
            })
        };
        let handlers = KdeJobHandlers { kill: control(JobControl::Cancel), suspend: control(JobControl::Pause), resume: control(JobControl::Resume) };
        KdeJobView { kjob: new_job(ui, handlers), plan, since: Instant::now(), is_with_kde: false, row: None, says: None, progress: None }
    }

    /// A person has pressed a button of a tracker's, or this follows what was asked elsewhere, of
    /// which the store knows.
    fn control(&self, ui: KdeUiThread, id: JobId, control: JobControl) {
        let (is_wanted, outlives_windows) = self.store.with(|store| {
            let view = store.view();
            let is_wanted = view.job(id).is_some_and(|job| job.ending.is_none() && !is_told_to_stop(job) && match control {
                JobControl::Cancel => true,
                JobControl::Pause => !is_to_stand_still(job),
                JobControl::Resume => is_to_stand_still(job),
            });
            (is_wanted, view.jobs_that_outlive_windows().any(|(job, _)| job == id))
        });
        if control == JobControl::Cancel && outlives_windows {
            // Before the one that ends with this lets go of the process.
            self.keep_until_it_has_ended(ui, id);
        }
        if is_wanted {
            self.store.dispatch(Intent::JobControlRequested { job: id, control });
        }
    }

    fn keep_until_it_has_ended(&self, ui: KdeUiThread, id: JobId) {
        if self.jobs.0.borrow().get(&id).is_some_and(|shown| shown.stopping.is_none()) {
            let nothing = || Box::new(|_ui| true);
            let stopping = new_job(ui, KdeJobHandlers { kill: nothing(), suspend: nothing(), resume: nothing() });
            if let Some(shown) = self.jobs.0.borrow_mut().get_mut(&id) {
                shown.stopping = Some(stopping);
            }
        }
    }

    fn show_no_more(&self, ui: KdeUiThread, id: JobId) {
        if let Some(shown) = self.jobs.take_view(id) {
            // By way of `control`, as if it had been cancelled where it is shown. Gone: it was.
            let _ = shown.kjob.kill(ui);
            shown.take_row(ui, self);
        }
    }

    fn finish(&self, ui: KdeUiThread, id: JobId, ending: &StoreJobEnding) {
        let Some(KdeShownJob { view, stopping }) = self.jobs.0.borrow_mut().get_mut(&id).map(std::mem::take) else { return };
        if let Some(shown) = view {
            let _ = match ending {
                StoreJobEnding::Completed { .. } => shown.kjob.finish(ui, None),
                StoreJobEnding::Failed(failure) => shown.kjob.finish(ui, Some(&diogenes_store::legible_text(&failure.what))),
                StoreJobEnding::Cancelled { .. } => shown.kjob.kill(ui).map(drop),
            }; // Gone: as in `show_no_more`.
            shown.take_row(ui, self);
        }
        if let Some(stopping) = stopping {
            let _ = stopping.finish(ui, None); // Nothing deletes it but this.
        }
    }

    fn bring_up_to_date(self: &Rc<Self>, ui: KdeUiThread, id: JobId, job: &StoreJobState, asks: bool) -> Result<(), KdeQtObjectGone> {
        let window = job.document.and_then(|document| self.window_of(document));
        // Cloned out, so that nothing is borrowed while Qt calls back.
        let Some((kjob, plan, is_with_kde, since, said)) =
            self.jobs.with_view(id, |shown| (shown.kjob.clone(), shown.plan, shown.is_with_kde, shown.since, shown.says.clone()))
        else {
            return Ok(());
        };
        let Some(plan) = plan else { return Ok(()) };
        let surfaces = if window.is_some() { &plan.with_window } else { &plan.without_window };

        if !is_with_kde && surfaces.contains(&KdeJobSurface::KioJobTracker) {
            self.jobs.with_view(id, |shown| shown.is_with_kde = true);
            self.introduce(ui, &kjob, plan, job)?;
            let shell = self.weak();
            KdeApplication::run_after(ui, row::BEFORE_IT_SHOWS + AFTER_KDE_HAS, move |ui| {
                if let Some(shell) = shell.upgrade() {
                    shell.bring_question_to_front(ui, id);
                }
            });
        }
        self.keep_row(ui, id, job, plan, &kjob, window.filter(|_| surfaces.contains(&KdeJobSurface::WindowJobTracker)), since)?;

        let is_new_progress = self.jobs.with_view(id, |shown| {
            let is_new = shown.progress != job.progress;
            shown.progress.clone_from(&job.progress);
            is_new
        });
        if let Some(progress) = job.progress.as_ref().filter(|_| is_new_progress == Some(true)) {
            let folders = match self.plan.making_folders.bar_measures {
                KdeJobUnit::Directories => progress.folders_being_made().map(amount),
                KdeJobUnit::Bytes => None,
            };
            kjob.set_progress(ui, KdeJobProgress { bytes: amount(progress.bytes), items: amount(progress.entries), folders, bytes_per_second: progress.bytes_per_second })?;
        }
        if kjob.is_suspended(ui)? != is_to_stand_still(job) {
            kjob.set_suspended(ui, is_to_stand_still(job))?;
        }
        let says = waits_for(self.plan, job, asks).map(|words| self.wording.plain(words)).or_else(|| self.making_folders(ui, job));
        if said != says {
            kjob.say(ui, says.as_deref().unwrap_or_default())?;
            self.jobs.with_view(id, |shown| shown.says.clone_from(&says));
        }
        let activity = says.unwrap_or_else(|| self.wording.plain(&plan.activity));
        let row = self.jobs.with_view(id, |shown| shown.row.clone()).flatten();
        row.map_or(Ok(()), |row| row.say(ui, &activity))
    }

    /// How many, while there is nothing else to tell of the job (0036 section 1). Not of one that stands still.
    fn making_folders(&self, ui: KdeUiThread, job: &StoreJobState) -> Option<String> {
        let JobAmount { done, total } = job.progress.as_ref().filter(|_| !is_to_stand_still(job))?.folders_being_made()?;
        let format = KdeCellFormat::new(ui);
        let count = |number| Some(format.text(CellValue::Count(number)));
        let words = &self.plan.making_folders;
        Some(match total {
            JobTotal::Known(total) => fill(&self.wording.plain(&words.of_a_known_total), |name| match name {
                "done" => count(done),
                "total" => count(total),
                _ => None,
            }),
            JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&self.wording.plain(&words.of_an_unknown_total), |name| (name == "done").then(|| count(done)).flatten()),
        })
    }

    /// Has KDE show it, and tells KDE what it is. In this order: what a signal says is heard by who
    /// is there already.
    fn introduce(&self, ui: KdeUiThread, kjob: &KdeQtParented<qt::KJob>, plan: &KdeJobPlan, job: &StoreJobState) -> Result<(), KdeQtObjectGone> {
        // Its very name, or nothing: a folder that is nearly called this is another folder.
        let destination = job.destination.as_ref().and_then(|folder| folder.os.to_os_string()?.into_string().ok());
        if let Some(folder) = &destination {
            kjob.set_destination(ui, folder)?;
        }
        if plan.reports_progress_immediately {
            kjob.report_immediately(ui)?;
        }
        kjob.show_where_kde_does(ui)?;
        let archive = KdePageTitle::of(&job.archive).location;
        let about = self.wording.plain(&plan.about_label);
        let written_to = job.destination.as_ref().map(|folder| diogenes_store::legible_text(&folder.os.to_string_lossy()).into_owned());
        let destination_label = self.wording.plain(&plan.destination_label);
        kjob.describe(ui, &self.wording.plain(&plan.activity), (&about, &archive), written_to.as_ref().map(|folder| (destination_label.as_str(), folder.as_str())))
    }

    /// Its row is in `window`, wherever it was before, or nowhere.
    #[expect(clippy::too_many_arguments, reason = "it is one step of `bring_up_to_date`, which has them all")]
    fn keep_row(
        &self,
        ui: KdeUiThread,
        id: JobId,
        job: &StoreJobState,
        plan: &KdeJobPlan,
        kjob: &KdeQtParented<qt::KJob>,
        window: Option<Rc<KdeSceneWindow>>,
        since: Instant,
    ) -> Result<(), KdeQtObjectGone> {
        let is_there = self.jobs.with_view(id, |shown| match (&shown.row, &window) {
            (Some(row), Some(window)) => row.is_in(window.number),
            (row, window) => row.is_none() && window.is_none(),
        });
        if is_there != Some(false) {
            return Ok(());
        }
        if let Some(row) = self.jobs.with_view(id, |shown| shown.row.take()).flatten() {
            row.take_down(ui, self);
        }
        let Some(window) = window else { return Ok(()) };
        let wait = if plan.reports_progress_immediately { Duration::ZERO } else { row::BEFORE_IT_SHOWS.saturating_sub(since.elapsed()) };
        let row = window.jobs.add_row(ui, window.number, kjob, &self.wording.plain(&plan.activity), &KdePageTitle::of(&job.archive).name, wait)?;
        self.jobs.with_view(id, |shown| shown.row = Some(row));
        Ok(())
    }
}

impl KdeJobView {
    fn take_row(self, ui: KdeUiThread, shell: &KdeShell) {
        if let Some(row) = self.row {
            row.take_down(ui, shell);
        }
    }
}

/// What stands between the job and its work, if anything does. `asks`: a question of its is open.
fn waits_for(plan: &'static KdePlan, job: &StoreJobState, asks: bool) -> Option<&'static PlanLabel> {
    if asks {
        return Some(&plan.job_questions.while_unanswered);
    }
    let JobState::Queued { reason } = job.state else { return None };
    let KdeJobQueuedWords { at_once, same_device, unfinished } = &plan.queued;
    Some(match reason {
        JobQueueReason::JobsAtOnce { .. } => at_once,
        JobQueueReason::JobsOnDestinationDevice { .. } => same_device,
        JobQueueReason::JobsUnfinished { .. } => unfinished,
    })
}

/// It will end, whoever has said so and however long that takes. Not by `CleaningUp`: a job that
/// has done everything does that too.
fn is_told_to_stop(job: &StoreJobState) -> bool {
    job.control_pending == Some(JobControl::Cancel) || matches!(job.state, JobState::Cancelling)
}

/// It is paused, or about to be. What was asked last counts, and not what it has got round to.
fn is_to_stand_still(job: &StoreJobState) -> bool {
    match job.control_pending {
        Some(JobControl::Pause) => true,
        Some(JobControl::Resume) => false,
        Some(JobControl::Cancel) | None => matches!(job.state, JobState::Paused { .. }),
    }
}

/// A total that is still growing is none: a percentage of it would go back.
fn amount(JobAmount { done, total }: JobAmount) -> KdeJobAmount {
    KdeJobAmount {
        done,
        total: match total {
            JobTotal::Known(total) => Some(total),
            JobTotal::AtLeast(_) | JobTotal::Unknown => None,
        },
    }
}
