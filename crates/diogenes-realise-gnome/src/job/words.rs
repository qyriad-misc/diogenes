//! What a job is called, and how it is said that one has ended.

use diogenes_plan::gnome::{GnomeJobPlan, GnomeJobSurface, GnomePlan};
use diogenes_plan::{PlanJobLineWords, PlanLabel};
use diogenes_store::job::{JobAmount, JobEndStanding, JobQueueReason, JobState, JobTotal};
use diogenes_store::{CellValue, StoreJobEnding, StoreJobState, legible_text};
use diogenes_ui_model::{JobCircumstance, JobCircumstances};
use gtk::glib;

use super::ShownJob;
use crate::collection::{GnomeCellFormat, GnomeClockFormat};
use crate::wording::{GnomeWording, failure_in_words, fill, name_of};

/// Renders what `GnomeJobPresentationPlan` says of jobs.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GnomeJobWords {
    pub(crate) plan: &'static GnomePlan,
    pub(crate) wording: GnomeWording,
}

/// How a job has ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GnomeJobEnded {
    /// Which job, and how.
    pub(super) sentence: String,
    /// What there is to tell besides. `None` of a plain success, and of a cancelled job that
    /// left nothing.
    pub(super) more: Option<String>,
    /// Whether it has a row until somebody closes that. What is only as somebody chose has none (0033 section 5).
    pub(super) has_a_row: bool,
}

impl GnomeJobWords {
    fn planned(&self, job: &StoreJobState) -> Option<&'static GnomeJobPlan> {
        self.plan.jobs.iter().find(|planned| planned.operation == job.operation)
    }

    pub(super) fn is_planned_with_window(&self, job: &StoreJobState, surface: GnomeJobSurface) -> bool {
        self.planned(job).is_some_and(|planned| planned.with_window.contains(&surface))
    }

    pub(super) fn is_planned_without_window(&self, job: &StoreJobState, is_meant: impl Fn(GnomeJobSurface) -> bool) -> bool {
        self.planned(job).is_some_and(|planned| planned.without_window.iter().any(|surface| is_meant(*surface)))
    }

    /// "Extracting “backup.zip”".
    pub(crate) fn called(&self, job: &StoreJobState) -> String {
        self.of(&self.plan.job_presentation.one, job)
    }

    /// The same of one, and how many of several.
    pub(super) fn together(&self, jobs: &[ShownJob<'_>]) -> String {
        match jobs {
            [(_, only)] => self.called(only),
            _ => fill(&self.wording.plain(&self.plan.job_presentation.several), &[("count", &count(jobs.len() as u64))]),
        }
    }

    /// `None` while it runs.
    pub(super) fn ended(&self, job: &StoreJobState) -> Option<GnomeJobEnded> {
        let words = &self.plan.job_presentation.ended;
        let (sentence, more) = match job.ending.as_ref()? {
            StoreJobEnding::Completed { account, .. } => (&words.completed, self.in_sentences(*account)),
            StoreJobEnding::Cancelled { left_behind } => (&words.cancelled, left_behind.as_deref().map(|left| legible_text(left).into_owned())),
            StoreJobEnding::Failed(failure) => (&words.failed, Some(failure_in_words(failure))),
        };
        let has_a_row = more.is_some() && standing_of(job).is_none_or(|standing| standing == JobEndStanding::NeedsAttention);
        Some(GnomeJobEnded { sentence: self.of(sentence, job), more, has_a_row })
    }

    /// What a toast says of a job that is done. `None`: it is not.
    pub(super) fn toast(&self, job: &StoreJobState) -> Option<String> {
        let Some(StoreJobEnding::Completed { account, .. }) = &job.ending else { return None };
        Some(self.in_sentences(*account).unwrap_or_else(|| self.of(&self.plan.job_presentation.toast.completed, job)))
    }

    /// The line of a job that has not ended, of which `now` is true: what the plan tells of that. `None`: nothing.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub(super) fn line(&self, job: &StoreJobState, now: JobCircumstances) -> Option<String> {
        let presentation = &self.plan.job_presentation;
        let told = presentation.row.line.told(now)?;
        let words = match presentation.words_for(told)? {
            PlanJobLineWords::One(label) => return Some(self.wording.plain(label)),
            PlanJobLineWords::ByQueueReason { at_once, same_device, unfinished } => {
                let JobState::Queued { reason } = job.state else { return None };
                return Some(self.wording.plain(match reason {
                    JobQueueReason::JobsAtOnce { .. } => at_once,
                    JobQueueReason::JobsOnDestinationDevice { .. } => same_device,
                    JobQueueReason::JobsUnfinished { .. } => unfinished,
                }));
            }
            PlanJobLineWords::ByWhetherTheTotalIsKnown { known, unknown } => (known, unknown),
        };
        let progress = job.progress.as_ref()?;
        let (JobAmount { done, total }, written): (_, fn(u64) -> String) = match told {
            JobCircumstance::MakesFolders => (progress.folders, count),
            JobCircumstance::HasAmounts => (progress.bytes, |bytes| glib::format_size(bytes).to_string()),
            // These have no amount.
            JobCircumstance::CleaningUp | JobCircumstance::ToldToStop | JobCircumstance::AsksSomething | JobCircumstance::Queued | JobCircumstance::Stalled | JobCircumstance::StandsStill => return None,
        };
        let (known, unknown) = words;
        Some(match total {
            JobTotal::Known(total) => fill(&self.wording.plain(known), &[("done", &written(done)), ("total", &written(total))]),
            JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&self.wording.plain(unknown), &[("done", &written(done))]),
        })
    }

    fn of(&self, label: &PlanLabel, job: &StoreJobState) -> String {
        let planned = self.planned(job);
        let word = |of: fn(&'static GnomeJobPlan) -> &'static PlanLabel| planned.map(|planned| self.wording.plain(of(planned))).unwrap_or_default();
        let (activity, act) = (word(|planned| &planned.activity), word(|planned| &planned.act));
        // One in another archive has no name that may be shown. Its argument stays, to be noticed: no
        // app of ours starts a job on one yet.
        let archive = name_of(&job.archive);
        let mut arguments = vec![("activity", activity.as_str()), ("act", act.as_str())];
        arguments.extend(archive.as_deref().map(|archive| ("archive", archive)));
        fill(&self.wording.plain(label), &arguments)
    }
}

/// How loud the end of a job is that is done. `None`: it is not done.
pub(super) fn standing_of(job: &StoreJobState) -> Option<JobEndStanding> {
    match &job.ending {
        Some(StoreJobEnding::Completed { account, .. }) => Some(account.standing()),
        Some(StoreJobEnding::Cancelled { .. } | StoreJobEnding::Failed(_)) | None => None,
    }
}

/// As the locale writes a number.
pub(crate) fn count(of: u64) -> String {
    GnomeCellFormat { clock: GnomeClockFormat::TwentyFourHours }.text(CellValue::Count(of))
}

#[cfg(test)]
mod tests {
    use diogenes_plan::gnome::GnomeJobQueuedWords;
    use diogenes_store::DocumentLocation;
    use diogenes_store::job::{JobAccountCounts, JobControl, JobFailure, JobId, JobProgressSnapshot};
    use diogenes_store::testing::JobSituation;

    use super::*;
    use crate::toy_plans;

    const WORDS: GnomeJobWords = GnomeJobWords { plan: &toy_plans::written::GNOME_PLAN, wording: GnomeWording { phrases: &[], messages: &[] } };

    fn job(archive: &str) -> StoreJobState {
        StoreJobState {
            operation: WORDS.plan.jobs[0].operation,
            document: None,
            archive: DocumentLocation::File(format!("/somewhere/{archive}").into()),
            destination: None,
            state: JobState::Planning,
            progress: None,
            control_pending: None,
            ending: None,
            put_away: false,
        }
    }

    #[test]
    fn a_job_is_called_by_what_it_does_and_to_what() {
        let (one, other) = (job("{count}\n.zip"), job("b.zip"));
        let called = WORDS.called(&one);
        assert!(called.contains("{count}⏎.zip"), "{called}");
        assert_eq!(WORDS.together(&[(JobId(1), &one)]), called);
        let together = WORDS.together(&[(JobId(1), &one), (JobId(2), &other)]);
        assert!(together.contains('2') && !together.contains("zip"), "{together}");
    }

    /// 0057: the shell cuts the title of a notification at its end, and of the first two there may be nothing below it.
    #[test]
    fn the_title_of_an_end_says_first_how() {
        let long = "family-photos-2026-summer-in-portugal-originals.zip";
        let running = WORDS.called(&job(long));
        let failure = JobFailure { what: "It broke.".to_owned(), to: None, remedy: None, way_past: None };
        let done = StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE };
        let planned = &WORDS.plan.jobs[0];
        let [activity, act] = [&planned.activity, &planned.act].map(|word| WORDS.wording.plain(word));
        for (ending, says) in [(done, format!("Finished {activity}")), (StoreJobEnding::Cancelled { left_behind: None }, format!("Cancelled {activity}")), (StoreJobEnding::Failed(failure), format!("Failed to {act}"))] {
            let title = WORDS.ended(&StoreJobState { ending: Some(ending), ..job(long) }).unwrap().sentence;
            assert_eq!(title, format!("{says} “{long}”"));
            assert_ne!(title.chars().next(), running.chars().next(), "{title}");
        }
    }

    #[test]
    fn only_a_plain_success_has_nothing_to_tell() {
        let ended = |ending| WORDS.ended(&StoreJobState { ending: Some(ending), ..job("a.zip") }).unwrap();
        let done = |account: JobAccountCounts| StoreJobEnding::Completed { entries_left_out: account.entries_left_out(), account };
        const NONE: JobAccountCounts = JobAccountCounts::NONE;
        assert_eq!(WORDS.ended(&job("a.zip")), None);
        assert_eq!(ended(done(NONE)).more, None);
        assert_eq!(ended(StoreJobEnding::Cancelled { left_behind: None }).more, None);
        assert_eq!(ended(StoreJobEnding::Cancelled { left_behind: Some("a\0b".to_owned()) }).more.unwrap(), "a\u{FFFD}b");
        let failure = JobFailure { what: "It broke.".to_owned(), to: None, remedy: Some("Mend it.".to_owned()), way_past: None };
        assert_eq!(ended(StoreJobEnding::Failed(failure.clone())).more.unwrap(), "It broke.\n\nMend it.");

        // Whose row stays, and who has a toast.
        let rows = [
            (done(NONE), false, true),
            (done(JobAccountCounts { kept_as_chosen: 2, ..NONE }), false, true),
            (done(JobAccountCounts { called_otherwise: 1, ..NONE }), true, true),
            (done(JobAccountCounts { left_out: 1, kept_as_chosen: 2, ..NONE }), true, true),
            (StoreJobEnding::Cancelled { left_behind: None }, false, false),
            (StoreJobEnding::Cancelled { left_behind: Some("a".to_owned()) }, true, false),
            (StoreJobEnding::Failed(failure), true, false),
        ];
        for (ending, has_a_row, has_a_toast) in rows {
            let job = StoreJobState { ending: Some(ending), ..job("a.zip") };
            assert_eq!((WORDS.ended(&job).unwrap().has_a_row, WORDS.toast(&job).is_some()), (has_a_row, has_a_toast), "{:?}", job.ending);
        }
        let plain = WORDS.toast(&StoreJobState { ending: Some(done(NONE)), ..job("a.zip") }).unwrap();
        assert!(plain.contains("a.zip") && !plain.contains("{activity}"), "{plain}");
    }

    /// The line as `GnomeJobWords` had it before the plan had its order (0054): first what stops, then what waits, then how far it is. It is
    /// kept word for word, and compared with what the plan says now.
    fn line_before(words: &GnomeJobWords, job: &StoreJobState, is_waiting: bool) -> Option<String> {
        let presentation = &words.plan.job_presentation;
        match (&job.state, job.control_pending) {
            (JobState::CleaningUp, _) => return Some(words.wording.plain(&presentation.row.cleaning_up)),
            (JobState::Cancelling, _) | (_, Some(JobControl::Cancel)) => return Some(words.wording.plain(&presentation.row.cancelling)),
            _ => {}
        }
        if is_waiting {
            return Some(words.wording.plain(&presentation.waiting));
        }
        if let JobState::Queued { reason } = job.state {
            let GnomeJobQueuedWords { at_once, same_device, unfinished } = &presentation.row.queued;
            return Some(words.wording.plain(match reason {
                JobQueueReason::JobsAtOnce { .. } => at_once,
                JobQueueReason::JobsOnDestinationDevice { .. } => same_device,
                JobQueueReason::JobsUnfinished { .. } => unfinished,
            }));
        }
        let progress @ JobProgressSnapshot { bytes, .. } = job.progress.as_ref()?;
        if let Some(JobAmount { done, total }) = progress.folders_being_made() {
            let row = &presentation.row;
            return Some(match total {
                JobTotal::Known(total) => fill(&words.wording.plain(&row.making_folders), &[("done", &count(done)), ("total", &count(total))]),
                JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&words.wording.plain(&row.making_folders_of_an_unknown_total), &[("done", &count(done))]),
            });
        }
        let size = |bytes| glib::format_size(bytes).to_string();
        Some(match bytes.total {
            // Of empty files alone. "0 bytes of 0 bytes" tells nobody anything, and the bar goes by their number.
            JobTotal::Known(0) => return None,
            JobTotal::Known(total) => fill(&words.wording.plain(&presentation.row.of_a_known_total), &[("done", &size(bytes.done)), ("total", &size(total))]),
            JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&words.wording.plain(&presentation.row.of_an_unknown_total), &[("done", &size(bytes.done))]),
        })
    }

    #[test]
    fn no_line_says_anything_else_than_before_the_plan_had_its_order() {
        let mut told = std::collections::BTreeMap::new();
        for situation in JobSituation::every() {
            let (state, job) = situation.brought_about();
            let view = state.store.view();
            let (shown, now) = (view.job(job).unwrap(), view.job_circumstances(job).unwrap());
            let line = WORDS.line(shown, now);
            assert_eq!(line, line_before(&WORDS, shown, view.is_waiting_for_an_answer(job)), "{situation:?}");
            *told.entry(line).or_insert(0) += 1;
        }
        // Each of the texts was there, and "nothing" too: what stops and what cleans up, an answer that is waited for, three queues, folders
        // and bytes of both kinds.
        assert_eq!(told.len(), 11, "{told:#?}");
    }

    #[test]
    fn the_line_has_the_numbers_in_it_as_people_write_them() {
        let line = |is: fn(&JobSituation) -> bool| {
            let every = JobSituation::every();
            let (state, job) = every.iter().find(|situation| situation.state == JobState::Running && !situation.asks && situation.control.is_none() && is(situation)).unwrap().brought_about();
            WORDS.line(state.store.view().job(job).unwrap(), state.store.view().job_circumstances(job).unwrap())
        };
        assert_eq!(line(|situation| situation.progress.is_none()), None);
        assert_eq!(line(|situation| situation.progress.as_ref().is_some_and(|progress| progress.folders.done == 0 && progress.bytes.total == JobTotal::Known(0))), None);
        let known = line(|situation| situation.progress.as_ref().is_some_and(|progress| progress.bytes.done == 1000 && progress.bytes.total == JobTotal::Known(2000))).unwrap();
        assert!(known.contains("1.0\u{a0}kB") && known.contains("2.0\u{a0}kB"), "{known}");
        let growing = line(|situation| situation.progress.as_ref().is_some_and(|progress| progress.bytes.total == JobTotal::AtLeast(2000))).unwrap();
        assert!(growing.contains("1.0\u{a0}kB") && !growing.contains("2.0"), "{growing}");
        // 0036 section 1: until something else can be told.
        assert_eq!(line(|situation| situation.progress.as_ref().is_some_and(|progress| progress.folders.total == JobTotal::Known(38))).unwrap(), "Making folders: 12 of 38");
        assert_eq!(line(|situation| situation.progress.as_ref().is_some_and(|progress| progress.folders.done == 12 && progress.folders.total == JobTotal::Unknown)).unwrap(), "Making folders: 12");
    }
}
