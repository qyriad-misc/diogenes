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
use diogenes_plan::kde::{KdeJobPlan, KdeJobSurface, KdeJobUnit, KdePlan};
use diogenes_plan::{PlanArgument, PlanJobLineWords, PlanLabel};
use diogenes_store::job::{JobAmount, JobControl, JobId, JobProgressSnapshot, JobQueueReason, JobState, JobTotal};
use diogenes_store::{CellValue, Intent, StoreJobEnding, StoreJobState, StoreView};
use diogenes_ui_model::{JobCircumstance, JobCircumstances};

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
    /// What its info message says, if it says anything: the plan's `job_line`.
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
                continue;
            }
            // It has not ended.
            let now = view.job_circumstances(id).unwrap_or_default();
            if now.holds(JobCircumstance::ToldToStop) {
                self.show_no_more(ui, id);
            } else if self.bring_up_to_date(ui, id, job, now).is_err() {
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
            let is_wanted = view.job_circumstances(id).is_some_and(|now| !now.holds(JobCircumstance::ToldToStop) && match control {
                JobControl::Cancel => true,
                JobControl::Pause => !now.holds(JobCircumstance::StandsStill),
                JobControl::Resume => now.holds(JobCircumstance::StandsStill),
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

    fn bring_up_to_date(self: &Rc<Self>, ui: KdeUiThread, id: JobId, job: &StoreJobState, now: JobCircumstances) -> Result<(), KdeQtObjectGone> {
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
        let stands_still = now.holds(JobCircumstance::StandsStill);
        if kjob.is_suspended(ui)? != stands_still {
            kjob.set_suspended(ui, stands_still)?;
        }
        let says = self.job_line(ui, job, now);
        if said != says {
            kjob.say(ui, says.as_deref().unwrap_or_default())?;
            self.jobs.with_view(id, |shown| shown.says.clone_from(&says));
        }
        let activity = says.unwrap_or_else(|| self.wording.plain(&plan.activity));
        let row = self.jobs.with_view(id, |shown| shown.row.clone()).flatten();
        row.map_or(Ok(()), |row| row.say(ui, &activity))
    }

    /// What the plan tells of a job that has not ended, of which `now` is true. `None`: nothing.
    fn job_line(&self, ui: KdeUiThread, job: &StoreJobState, now: JobCircumstances) -> Option<String> {
        let (label, amount) = words_told(self.plan, job, now)?;
        let words = self.wording.plain(label);
        let Some(amount) = amount else { return Some(words) };
        let format = KdeCellFormat::new(ui);
        Some(with_the_amount(&words, amount, |number| format.text(CellValue::Count(number))))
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

fn with_the_amount(words: &str, JobAmount { done, total }: JobAmount, count: impl Fn(u64) -> String) -> String {
    fill(words, |argument| match (argument, total) {
        (PlanArgument::Done, _) => Some(count(done)),
        (PlanArgument::Total, JobTotal::Known(total)) => Some(count(total)),
        _ => None,
    })
}

/// The words for what the plan tells, with the amount that belongs in them if there is one.
#[deny(clippy::wildcard_enum_match_arm)]
fn words_told(plan: &'static KdePlan, job: &StoreJobState, now: JobCircumstances) -> Option<(&'static PlanLabel, Option<JobAmount>)> {
    let told = plan.job_line.told(now)?;
    let (known, unknown) = match plan.words_for(told)? {
        PlanJobLineWords::One(label) => return Some((label, None)),
        PlanJobLineWords::ByQueueReason { at_once, same_device, unfinished } => {
            let JobState::Queued { reason } = job.state else { return None };
            let label = match reason {
                JobQueueReason::JobsAtOnce { .. } => at_once,
                JobQueueReason::JobsOnDestinationDevice { .. } => same_device,
                JobQueueReason::JobsUnfinished { .. } => unfinished,
            };
            return Some((label, None));
        }
        PlanJobLineWords::ByWhetherTheTotalIsKnown { known, unknown } => (known, unknown),
    };
    let amount = match told {
        JobCircumstance::MakesFolders => job.progress.as_ref()?.folders,
        // These have no words with an amount: `KJob` has the bytes as numbers.
        JobCircumstance::HasAmounts | JobCircumstance::CleaningUp | JobCircumstance::ToldToStop | JobCircumstance::AsksSomething | JobCircumstance::Queued | JobCircumstance::Stalled | JobCircumstance::StandsStill => return None,
    };
    let label = match amount.total {
        JobTotal::Known(_) => known,
        JobTotal::AtLeast(_) | JobTotal::Unknown => unknown,
    };
    Some((label, Some(amount)))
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

#[cfg(test)]
mod tests {
    use diogenes_plan::kde::KdeJobQueuedWords;
    use diogenes_store::testing::JobSituation;

    use super::*;
    use crate::toy_plans::written::KDE_PLAN as PLAN;

    /// What this file said before the plan had its order (0054), of a job that is shown: first what stands between it and its work, and then
    /// how many folders it has made, but not of one that stands still. Kept as it was, and compared with what the plan says now.
    fn words_before(job: &StoreJobState, asks: bool) -> Option<(&'static PlanLabel, Option<JobAmount>)> {
        let is_to_stand_still = match job.control_pending {
            Some(JobControl::Pause) => true,
            Some(JobControl::Resume) => false,
            Some(JobControl::Cancel) | None => matches!(job.state, JobState::Paused { .. }),
        };
        if asks {
            return Some((&PLAN.job_questions.while_unanswered, None));
        }
        if let JobState::Queued { reason } = job.state {
            let KdeJobQueuedWords { at_once, same_device, unfinished } = &PLAN.queued;
            let label = match reason {
                JobQueueReason::JobsAtOnce { .. } => at_once,
                JobQueueReason::JobsOnDestinationDevice { .. } => same_device,
                JobQueueReason::JobsUnfinished { .. } => unfinished,
            };
            return Some((label, None));
        }
        let folders = job.progress.as_ref().filter(|_| !is_to_stand_still)?.folders_being_made()?;
        let words = &PLAN.making_folders;
        Some((if matches!(folders.total, JobTotal::Known(_)) { &words.of_a_known_total } else { &words.of_an_unknown_total }, Some(folders)))
    }

    #[test]
    fn no_line_says_anything_else_than_before_but_that_of_a_job_that_cleans_up() {
        let (mut told, mut is_new) = (std::collections::BTreeSet::new(), 0);
        for situation in JobSituation::every() {
            let (app, job) = situation.brought_about();
            let view = app.store.view();
            let (shown, now) = (view.job(job).unwrap(), view.job_circumstances(job).unwrap());
            let words = words_told(&PLAN, shown, now);
            told.insert(format!("{words:?}"));
            if now.holds(JobCircumstance::ToldToStop) {
                // It is taken away from KDE, and no line of it was ever asked for.
                assert_eq!(words, None, "{situation:?}");
            } else if situation.state == JobState::CleaningUp {
                assert_eq!(words, Some((&PLAN.cleaning_up, None)), "{situation:?}");
                is_new += 1;
            } else {
                assert_eq!(words, words_before(shown, view.is_waiting_for_an_answer(job)), "{situation:?}");
            }
        }
        // Nothing, what cleans up, an answer that is waited for, three queues, and folders of both kinds.
        assert_eq!((told.len(), is_new), (8, 7 * (3 + 3)), "{told:#?}");
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_line_of_a_job_takes_is_filled() {
        use crate::wording::in_slots::assert_filled;
        use diogenes_plan::PlanTextSlot as Slot;

        for (slot, total) in [(Slot::FOLDERS_OF_A_KNOWN_TOTAL, JobTotal::Known(38)), (Slot::FOLDERS_OF_AN_UNKNOWN_TOTAL, JobTotal::AtLeast(38)), (Slot::FOLDERS_OF_AN_UNKNOWN_TOTAL, JobTotal::Unknown)] {
            assert_filled(&slot, &with_the_amount(&slot.text_with_all(), JobAmount { done: 12, total }, |number| number.to_string()));
        }
    }
}
