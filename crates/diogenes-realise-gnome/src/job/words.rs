//! What a job is called, and how it is said that one has ended.

use diogenes_plan::gnome::{GnomeJobPlan, GnomeJobSurface, GnomePlan};
use diogenes_plan::{PlanArgument, PlanJobLineWords, PlanLabel};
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
    /// left nothing, finished or not.
    pub(super) more: Option<String>,
    /// Whether it has a row until somebody closes that. What is only as somebody chose has none (0033 section 5).
    pub(super) has_a_row: bool,
}

/// How the end of a job comes to somebody who has a window (0058 section 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GnomeJobEndTold {
    InAToast { title: String },
    InAnAlert { heading: String, body: String },
    /// It was cancelled and left nothing, finished or not. Nothing else may be this.
    KnownToWhoeverDidIt,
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
            _ => fill(&self.wording.plain(&self.plan.job_presentation.several), &[(PlanArgument::Count, &count(jobs.len() as u64))]),
        }
    }

    /// `None` while it runs.
    pub(super) fn ended(&self, job: &StoreJobState) -> Option<GnomeJobEnded> {
        let words = &self.plan.job_presentation.ended;
        let (sentence, more) = match job.ending.as_ref()? {
            StoreJobEnding::Completed { account, .. } => (&words.completed, self.in_sentences(*account)),
            StoreJobEnding::Cancelled { in_place, left_behind } => {
                let unfinished = left_behind.as_deref().map(|left| legible_text(left).into_owned());
                let more: Vec<_> = self.in_place(*in_place, unfinished.is_some()).into_iter().chain(unfinished).collect();
                (&words.cancelled, (!more.is_empty()).then(|| more.join(" ")))
            }
            StoreJobEnding::Failed(failure) => (&words.failed, Some(failure_in_words(failure))),
        };
        let has_a_row = standing_of(job) == Some(JobEndStanding::NeedsAttention);
        Some(GnomeJobEnded { sentence: self.of(sentence, job), more, has_a_row })
    }

    /// `None` while it runs. Whoever adds an ending says here how it is told.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub(super) fn told(&self, job: &StoreJobState) -> Option<GnomeJobEndTold> {
        let GnomeJobEnded { sentence: heading, more, has_a_row: _ } = self.ended(job)?;
        let ending = job.ending.as_ref()?;
        Some(match ending {
            StoreJobEnding::Completed { .. } => GnomeJobEndTold::InAToast { title: more.unwrap_or_else(|| self.of(&self.plan.job_presentation.toast.completed, job)) },
            StoreJobEnding::Failed(_) | StoreJobEnding::Cancelled { left_behind: Some(_), .. } => GnomeJobEndTold::InAnAlert { heading, body: more.unwrap_or_default() },
            StoreJobEnding::Cancelled { left_behind: None, .. } => match ending.standing() {
                JobEndStanding::Plain => GnomeJobEndTold::KnownToWhoeverDidIt,
                JobEndStanding::AsChosen | JobEndStanding::NeedsAttention => GnomeJobEndTold::InAToast { title: more.unwrap_or(heading) },
            },
        })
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
            JobTotal::Known(total) => fill(&self.wording.plain(known), &[(PlanArgument::Done, &written(done)), (PlanArgument::Total, &written(total))]),
            JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&self.wording.plain(unknown), &[(PlanArgument::Done, &written(done))]),
        })
    }

    fn of(&self, label: &PlanLabel, job: &StoreJobState) -> String {
        let planned = self.planned(job);
        let word = |of: fn(&'static GnomeJobPlan) -> &'static PlanLabel| planned.map(|planned| self.wording.plain(of(planned))).unwrap_or_default();
        let (activity, act) = (word(|planned| &planned.activity), word(|planned| &planned.act));
        // One in another archive has no name that may be shown. Its argument stays, to be noticed: no
        // app of ours starts a job on one yet.
        let archive = name_of(&job.archive);
        let mut arguments = vec![(PlanArgument::Activity, activity.as_str()), (PlanArgument::Act, act.as_str())];
        arguments.extend(archive.as_deref().map(|archive| (PlanArgument::WorkedOn, archive)));
        fill(&self.wording.plain(label), &arguments)
    }
}

/// How loud the end of a job is. `None`: it has not ended.
pub(super) fn standing_of(job: &StoreJobState) -> Option<JobEndStanding> {
    job.ending.as_ref().map(StoreJobEnding::standing)
}

/// Whether the row and the toast of a job offer its destination because of what it had finished when it was cancelled. Also if
/// it left something unfinished behind besides. Of one that failed the sentence is all there is (0070 amendment 2).
pub(super) fn has_things_in_place(job: &StoreJobState) -> bool {
    matches!(&job.ending, Some(StoreJobEnding::Cancelled { in_place, .. }) if !in_place.is_nothing())
}

/// Whether its row has the button for that.
pub(super) fn row_offers_the_folder(job: &StoreJobState) -> bool {
    has_things_in_place(job) && job.destination.is_some()
}

/// As the locale writes a number.
pub(crate) fn count(of: u64) -> String {
    GnomeCellFormat { clock: GnomeClockFormat::TwentyFourHours }.text(CellValue::Count(of))
}

#[cfg(test)]
mod tests {
    use diogenes_plan::gnome::GnomeJobQueuedWords;
    use diogenes_store::DocumentLocation;
    use diogenes_store::job::{JobAccountCounts, JobControl, JobFailure, JobId, JobInPlace, JobProgressSnapshot, JobWireOsString, JobWirePath};
    use diogenes_store::testing::JobSituation;

    use super::*;
    use crate::wording::in_slots::{assert_filled, label_of};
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
        for (ending, says) in [(done, format!("Finished {activity}")), (StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }, format!("Cancelled {activity}")), (StoreJobEnding::Failed(failure), format!("Failed to {act}"))] {
            let title = WORDS.ended(&StoreJobState { ending: Some(ending), ..job(long) }).unwrap().sentence;
            assert_eq!(title, format!("{says} “{long}”"));
            assert_ne!(title.chars().next(), running.chars().next(), "{title}");
        }
    }

    #[test]
    fn whatever_has_a_row_is_told_and_only_what_was_cancelled_and_left_nothing_is_not() {
        let ended = |ending| WORDS.ended(&StoreJobState { ending: Some(ending), ..job("a.zip") }).unwrap();
        let done = |account: JobAccountCounts| StoreJobEnding::Completed { entries_left_out: account.entries_left_out(), account };
        const NONE: JobAccountCounts = JobAccountCounts::NONE;
        assert_eq!(WORDS.ended(&job("a.zip")), None);
        assert_eq!(ended(done(NONE)).more, None);
        assert_eq!(ended(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }).more, None);
        assert_eq!(ended(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: Some("a\0b".to_owned()) }).more.unwrap(), "a\u{FFFD}b");
        let failure = JobFailure { what: "It broke.".to_owned(), to: None, remedy: Some("Mend it.".to_owned()), way_past: None };
        assert_eq!(ended(StoreJobEnding::Failed(failure.clone())).more.unwrap(), "It broke.\n\nMend it.");

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Told { Toast, Alert, Nothing }
        // Whose row stays, and what a window says of it (0058 section 1).
        let rows = [
            (done(NONE), false, Told::Toast),
            (done(JobAccountCounts { kept_as_chosen: 2, ..NONE }), false, Told::Toast),
            (done(JobAccountCounts { called_otherwise: 1, ..NONE }), true, Told::Toast),
            (done(JobAccountCounts { left_out: 1, kept_as_chosen: 2, ..NONE }), true, Told::Toast),
            (StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }, false, Told::Nothing),
            (StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: Some("a".to_owned()) }, true, Told::Alert),
            (StoreJobEnding::Cancelled { in_place: JobInPlace { things: 1, may_be_more: false }, left_behind: None }, true, Told::Toast),
            (StoreJobEnding::Cancelled { in_place: JobInPlace { things: 0, may_be_more: true }, left_behind: None }, true, Told::Toast),
            (StoreJobEnding::Cancelled { in_place: JobInPlace { things: 1, may_be_more: false }, left_behind: Some("a".to_owned()) }, true, Told::Alert),
            (StoreJobEnding::Failed(JobFailure { remedy: None, ..failure.clone() }), true, Told::Alert),
            (StoreJobEnding::Failed(failure), true, Told::Alert),
        ];
        for (ending, has_a_row, wanted) in rows {
            let job = StoreJobState { ending: Some(ending), ..job("a.zip") };
            let ended = WORDS.ended(&job).unwrap();
            let told = match WORDS.told(&job).unwrap() {
                GnomeJobEndTold::InAToast { title } => { assert!(!title.is_empty()); Told::Toast }
                GnomeJobEndTold::InAnAlert { heading, body } => { assert_eq!((heading, Some(body)), (ended.sentence, ended.more)); Told::Alert }
                GnomeJobEndTold::KnownToWhoeverDidIt => Told::Nothing,
            };
            assert_eq!((ended.has_a_row, told), (has_a_row, wanted), "{:?}", job.ending);
            let left_nothing = matches!(job.ending, Some(StoreJobEnding::Cancelled { .. })) && standing_of(&job) == Some(JobEndStanding::Plain);
            assert_eq!(told == Told::Nothing, left_nothing);
            assert!(!has_a_row || told != Told::Nothing, "a row behind a button that nobody has pressed tells nobody anything");
        }
        assert_eq!(WORDS.told(&job("a.zip")), None);
        let Some(GnomeJobEndTold::InAToast { title: plain }) = WORDS.told(&StoreJobState { ending: Some(done(NONE)), ..job("a.zip") }) else { panic!("a plain success has a toast") };
        assert!(plain.contains("a.zip") && !plain.contains("{activity}"), "{plain}");
    }

    /// 0070 section 4: in the toast, the row, the alert and the notification alike, and what is finished before what is not.
    #[test]
    fn what_a_cancelled_job_had_finished_is_told_before_what_is_unfinished() {
        let more = |things, may_be_more, left: Option<&str>| {
            let ending = StoreJobEnding::Cancelled { in_place: JobInPlace { things, may_be_more }, left_behind: left.map(str::to_owned) };
            let job = StoreJobState { ending: Some(ending), ..job("a.zip") };
            if left.is_none() && let Some(GnomeJobEndTold::InAToast { title }) = WORDS.told(&job) {
                assert_eq!(Some(title), WORDS.ended(&job).unwrap().more, "the toast says what the row says");
            }
            WORDS.ended(&job).unwrap().more
        };
        for (things, may_be_more, sentence) in [
            (1, false, "One specimen was finished before this stopped, and was not removed."),
            (1200, false, &format!("{} specimens were finished before this stopped, and were not removed.", count(1200))),
            (1200, true, "Some specimens were finished before this stopped, and were not removed."),
            (0, true, "Some specimens may have been finished before this stopped."),
        ] {
            let alone = more(things, may_be_more, None).unwrap();
            assert_eq!(alone.trim_end_matches('.'), sentence.trim_end_matches('.'));
            assert_eq!(more(things, may_be_more, Some("Unfinished.")).unwrap(), format!("{sentence} Unfinished."));
        }
        assert_eq!((more(0, false, None), more(0, false, Some("Unfinished.")).unwrap()), (None, "Unfinished.".to_owned()));
    }

    /// 0070 section 4 and its amendment 2.
    #[test]
    fn a_row_offers_the_folder_of_a_cancelled_job_that_may_have_left_something_there() {
        let cancelled = |things, may_be_more, left: Option<&str>| StoreJobEnding::Cancelled { in_place: JobInPlace { things, may_be_more }, left_behind: left.map(str::to_owned) };
        let failure = JobFailure { what: "It broke.".to_owned(), to: None, remedy: Some("One specimen was finished before this stopped, and was not removed.".to_owned()), way_past: None };
        for (ending, offers) in [
            (cancelled(1, false, None), true),
            (cancelled(0, true, None), true),
            (cancelled(1, false, Some("Unfinished.")), true),
            (cancelled(0, false, Some("Unfinished.")), false),
            (cancelled(0, false, None), false),
            (StoreJobEnding::Failed(failure), false),
            (StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }, false),
        ] {
            let to = |destination| StoreJobState { ending: Some(ending.clone()), destination, ..job("a.zip") };
            assert_eq!(row_offers_the_folder(&to(Some(JobWirePath { os: JobWireOsString::Unix(b"/out".to_vec()), access_grant: None }))), offers, "{ending:?}");
            assert!(!row_offers_the_folder(&to(None)), "there is no folder to show");
        }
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
                JobTotal::Known(total) => fill(&words.wording.plain(&row.making_folders), &[(PlanArgument::Done, &count(done)), (PlanArgument::Total, &count(total))]),
                JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&words.wording.plain(&row.making_folders_of_an_unknown_total), &[(PlanArgument::Done, &count(done))]),
            });
        }
        let size = |bytes| glib::format_size(bytes).to_string();
        Some(match bytes.total {
            // Of empty files alone. "0 bytes of 0 bytes" tells nobody anything, and the bar goes by their number.
            JobTotal::Known(0) => return None,
            JobTotal::Known(total) => fill(&words.wording.plain(&presentation.row.of_a_known_total), &[(PlanArgument::Done, &size(bytes.done)), (PlanArgument::Total, &size(total))]),
            JobTotal::AtLeast(_) | JobTotal::Unknown => fill(&words.wording.plain(&presentation.row.of_an_unknown_total), &[(PlanArgument::Done, &size(bytes.done))]),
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

    /// 0065 section 4.
    #[test]
    fn whatever_the_words_of_a_job_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        let mut plan = WORDS.plan.clone();
        let presentation = &mut plan.job_presentation;
        (presentation.one, presentation.several, presentation.toast.completed) = (label_of(&Slot::GNOME_JOB), label_of(&Slot::SEVERAL_JOBS), label_of(&Slot::GNOME_TOAST));
        let (ended, row) = (&mut presentation.ended, &mut presentation.row);
        (ended.completed, ended.cancelled, ended.failed) = (label_of(&Slot::GNOME_JOB_THAT_IS_DONE), label_of(&Slot::GNOME_JOB_THAT_WAS_CANCELLED), label_of(&Slot::GNOME_JOB_THAT_FAILED));
        (row.of_a_known_total, row.of_an_unknown_total) = (label_of(&Slot::AMOUNT_OF_A_KNOWN_TOTAL), label_of(&Slot::AMOUNT_OF_AN_UNKNOWN_TOTAL));
        (row.making_folders, row.making_folders_of_an_unknown_total) = (label_of(&Slot::FOLDERS_OF_A_KNOWN_TOTAL), label_of(&Slot::FOLDERS_OF_AN_UNKNOWN_TOTAL));
        let words = GnomeJobWords { plan: Box::leak(Box::new(plan)), ..WORDS };

        let one = job("a.zip");
        assert_filled(&Slot::GNOME_JOB, &words.called(&one));
        assert_filled(&Slot::SEVERAL_JOBS, &words.together(&[(JobId(1), &one), (JobId(2), &one)]));
        let failure = JobFailure { what: "It broke.".to_owned(), to: None, remedy: None, way_past: None };
        for (slot, ending) in [
            (Slot::GNOME_JOB_THAT_IS_DONE, StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }),
            (Slot::GNOME_JOB_THAT_WAS_CANCELLED, StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }),
            (Slot::GNOME_JOB_THAT_FAILED, StoreJobEnding::Failed(failure)),
        ] {
            let job = StoreJobState { ending: Some(ending), ..job("a.zip") };
            assert_filled(&slot, &words.ended(&job).unwrap().sentence);
            if let Some(GnomeJobEndTold::InAToast { title }) = words.told(&job) {
                assert_filled(&Slot::GNOME_TOAST, &title);
            }
        }
        // Of each amount that there can be.
        let mut lines = std::collections::BTreeSet::new();
        for situation in JobSituation::every() {
            let (state, job) = situation.brought_about();
            let view = state.store.view();
            lines.extend(words.line(view.job(job).unwrap(), view.job_circumstances(job).unwrap()));
        }
        assert!(lines.iter().any(|line| line.contains(" and ")) && !lines.iter().any(|line| line.contains('{')), "{lines:?}");
    }
}
