//! Runs of the KDE app with more extractions than may be at work, or paused where Plasma has the
//! button for that: what is said of one that waits, and that an archive opens beside them all the
//! same (0034).
//!
//! `gnome_waits` says what the disk has to do with it: here it is always the example that takes every one for one that seeks. A session has no Plasma, and
//! `tools/headless/job-view-server.py` stands in for its list of jobs.

use std::path::Path;
use std::time::Duration;

use diogenes_plan::PlanLabel;
use diogenes_plan::kde::KdeJobQueuedWords;
use diogenes_ui_model::JobCircumstance;

use super::BusObject;
use super::job_runs::{LARGE, SMALL, ask_helper, compare_opens_beside, wait_until, windows, with_session_of};
use super::against_plan_kde::compare_job_line;
use super::kde::KdeChecks;
use super::kde_jobs::{JobViewEvent, events, extract, label, path_of_the_app, press_in_the_list, start_job_view_server};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::AppSession;
use crate::stage::StagedProduct;

/// Those that may have begun and not ended (`JobHostConfig::other_jobs`).
const UNFINISHED: u32 = 8;

pub(super) fn compare_waits(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, where_disks_seek: &Path, report: &mut VerifyReport) {
    for (scenario, compare) in [("job-waits-for-the-disk", compare_disk as fn(&JobsRun<'_>, &mut VerifyReport)), ("jobs-paused", compare_paused)] {
        let folder = super::files_of_the_runs().join(format!("diogenes-verify-waits-{}-{scenario}", std::process::id()));
        with_session_of(Some(where_disks_seek), checks, staged, captures, settle_seconds, report, scenario, &folder, &[LARGE, SMALL], |session, report| {
            let run = JobsRun { checks, scenario, folder: &folder, session };
            match start_job_view_server(session, &session.capture(LOG)) {
                Ok(()) => compare(&run, report),
                Err(problem) => report.compared(scenario, "everything", Err(problem)),
            }
        });
    }
}

const LOG: &str = "job-views.jsonl";

#[derive(Debug)]
struct JobsRun<'a> {
    checks: &'a KdeChecks,
    scenario: &'static str,
    folder: &'a Path,
    session: &'a AppSession,
}

impl JobsRun<'_> {
    fn words(&self) -> &KdeJobQueuedWords {
        &self.checks.plan().queued
    }

    fn events_of(&self, job: u32) -> Vec<JobViewEvent> {
        // A line that is being written is read the next time.
        events(&self.session.capture(LOG)).unwrap_or_default().into_iter().filter(|event| event.job == job).collect()
    }

    /// The last info message that Plasma has of a job.
    fn says(&self, job: u32) -> Option<String> {
        let events = self.events_of(job);
        let said = events.iter().flat_map(|event| [event.hints.get("infoMessage"), event.properties.get("infoMessage")]).flatten();
        said.last().and_then(|said| said.as_str()).map(ToOwned::to_owned)
    }

    /// The `job`th extraction of the run, once it is in Plasma's list.
    fn extract(&self, job: u32) -> Result<(), String> {
        extract(self.checks, self.session)?;
        wait_until(|| !self.events_of(job).is_empty()).then_some(()).ok_or_else(|| format!("extraction {job} never came to Plasma's list"))
    }

    fn hold(&self) -> Result<Vec<String>, String> {
        Ok(ask_helper(self.session, &["hold", &self.folder.to_string_lossy()])?.split_whitespace().map(ToOwned::to_owned).collect())
    }

    fn go(&self, held: &[String]) -> Result<(), String> {
        ask_helper(self.session, &[&["go"], &held.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat()).map(drop)
    }

    /// What Plasma and the window say of a job that waits.
    fn compare_waiting(&self, job: u32, says: &PlanLabel, capture: &str) -> Result<ComparisonOutcome, String> {
        let says = label(says);
        let is_told = wait_until(|| self.says(job).as_deref() == Some(&*says));
        std::thread::sleep(Duration::from_secs(1));
        let mut differences = Vec::new();
        if !is_told {
            differences.push(format!("Plasma should be told “{says}” of extraction {job}; it was told {:?}", self.says(job)));
        }
        if !windows(self.session, capture)?.iter().any(|window| window.find(|node| node.role == "label" && node.name == says && node.is_showing()).is_some()) {
            differences.push(format!("no row in the window says “{says}”"));
        }
        Ok(ComparisonOutcome::of(differences, || format!("Plasma and the row in the window have “{says}”")))
    }

    /// It has its place, and nothing says any more that it waits.
    fn compare_begins(&self, job: u32) -> ComparisonOutcome {
        let waiting = [&self.words().at_once, &self.words().same_device, &self.words().unfinished].map(label);
        let has_begun = wait_until(|| self.says(job).is_some_and(|said| !waiting.contains(&said)));
        let differences = if has_begun { Vec::new() } else { vec![format!("Plasma still has {:?} of extraction {job}", self.says(job))] };
        ComparisonOutcome::of(differences, || "it begins, and Plasma is told no more that it waits".to_owned())
    }

    fn compare_opens_beside(&self, jobs: &str) -> Result<ComparisonOutcome, String> {
        let (window, path) = (self.checks.window_on_the_bus(self.session)?, path_of_the_app());
        compare_opens_beside(self.session, BusObject { bus_name: &window, path: &path, interface: "org.freedesktop.Application" }, self.folder, jobs)
    }
}

fn compare_disk(run: &JobsRun<'_>, report: &mut VerifyReport) {
    let begun = run.extract_held().and_then(|held| run.extract(2).map(|()| held));
    let held = match begun {
        Ok(held) => held,
        Err(problem) => return report.compared(run.scenario, "everything", Err(problem)),
    };
    let waits = run.hold().and_then(|workers| match workers.len() {
        1 => run.compare_waiting(2, &run.words().same_device, "waiting"),
        many => Ok(ComparisonOutcome::Differs(vec![format!("one should be at work, and there are {many} workers")])),
    });
    report.compared(run.scenario, "an extraction that waits", waits);
    for (at, job) in [(0, &[JobCircumstance::HasAmounts][..]), (1, &[JobCircumstance::Queued])] {
        let line = windows(run.session, "both").and_then(|shown| compare_job_line(run.checks, &shown, at, job, report));
        report.compared(run.scenario, format!("the line of extraction {}", at + 1), line);
    }

    let cancelled = press_in_the_list(run.session, 2, "cancel").map(|()| {
        let is_gone = wait_until(|| run.events_of(2).iter().any(|event| event.did == "terminate"));
        let differences = if is_gone && run.events_of(1).iter().all(|event| event.did != "terminate") { Vec::new() } else { vec!["it did not go by itself".to_owned()] };
        ComparisonOutcome::of(differences, || "it goes at once, and the one in front of it stays".to_owned())
    });
    report.compared(run.scenario, "cancelling it", cancelled);

    let next = run.extract(3).and_then(|()| run.compare_waiting(3, &run.words().same_device, "waiting-again")).and_then(|_| run.go(&held)).map(|()| run.compare_begins(3));
    report.compared(run.scenario, "after the one in front of it", next);
}

fn compare_paused(run: &JobsRun<'_>, report: &mut VerifyReport) {
    let height = |capture: &str| windows(run.session, capture).map(|shown| shown.iter().find(|window| window.role == "frame").and_then(|frame| frame.extents).map(|extents| extents.height));
    let without_jobs = height("without-jobs");
    // One that is paused while it waits begins paused. So the first is held until all are told, and none asks anything.
    let paused = run.extract_held().and_then(|held| {
        press_in_the_list(run.session, 1, "suspend")?;
        (2..=UNFINISHED).try_for_each(|job| {
            run.extract(job)?;
            press_in_the_list(run.session, job, "suspend")
        })?;
        run.go(&held)?;
        // Each has begun when nothing says any more that it waits.
        (2..=UNFINISHED).try_for_each(|job| match run.compare_begins(job) {
            ComparisonOutcome::Pass(_) => Ok(()),
            other => Err(format!("a paused extraction keeps its place from extraction {job}: {other:?}")),
        })
    });
    if let Err(problem) = paused {
        return report.compared(run.scenario, "everything", Err(problem));
    }
    // Before there is another tab, which has a list of its own.
    let ninth = run.extract(UNFINISHED + 1).and_then(|()| run.compare_waiting(UNFINISHED + 1, &run.words().unfinished, "waiting"));
    report.compared(run.scenario, format!("an extraction beside {UNFINISHED} that are paused"), ninth);
    for (at, job) in [(0, &[JobCircumstance::StandsStill, JobCircumstance::HasAmounts][..]), (UNFINISHED as usize, &[JobCircumstance::Queued])] {
        let line = windows(run.session, "all").and_then(|shown| compare_job_line(run.checks, &shown, at, job, report));
        report.compared(run.scenario, format!("the line of extraction {}", at + 1), line);
    }
    let keeps_it = without_jobs.and_then(|before| Ok((before, height("waiting")?))).map(|(before, after)| match before == after {
        true => ComparisonOutcome::Pass(format!("with {} rows it is as high as with none: the list gives way", UNFINISHED + 1)),
        false => ComparisonOutcome::Differs(vec![format!("its height was {before:?} without a job, and is {after:?} with {} rows (waiting.png)", UNFINISHED + 1)]),
    });
    report.compared(run.scenario, "the height of the window", keeps_it);
    report.compared(run.scenario, "an archive is opened", run.compare_opens_beside(&format!("{UNFINISHED} paused extractions")));

    let resumed = press_in_the_list(run.session, 1, "resume").map(|()| {
        let is_done = wait_until(|| run.events_of(1).iter().any(|event| event.did == "terminate" && event.error == 0));
        if is_done { run.compare_begins(UNFINISHED + 1) } else { ComparisonOutcome::Differs(vec!["the first was resumed, and does not come to its end".to_owned()]) }
    });
    report.compared(run.scenario, "the first is resumed and done, and the one that waited", resumed);
}

impl JobsRun<'_> {
    fn extract_held(&self) -> Result<Vec<String>, String> {
        extract(self.checks, self.session)?;
        let held = self.hold()?;
        wait_until(|| !self.events_of(1).is_empty()).then_some(held).ok_or_else(|| "the first extraction never came to Plasma's list".to_owned())
    }
}
