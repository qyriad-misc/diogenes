//! Runs of the GNOME app with more extractions than may be at work: what the row of one that waits
//! says, and that an archive opens beside them all the same (0034).
//!
//! Which limit the app meets is a matter of the disk, and what a disk says of itself differs from one
//! machine to the next, and from one CI runner to the next. So where one job is to wait for another's disk, it is an example that takes every disk for one
//! that seeks. Where four are to be at work it is the staged app, in `/dev/shm`, which says everywhere that it does not.

use std::path::Path;
use std::time::Duration;

use archiver_definition::ARCHIVER;
use diogenes_plan::{PlanArgument, PlanLabel};
use diogenes_ui_model::JobCircumstance;

use super::BusObject;
use super::against_plan_gnome::compare_job_line;
use super::gnome::GnomeChecks;
use super::gnome_jobs::{extract, extract_and_hold, is_shown, show_jobs, words};
use super::job_runs::{LARGE, SMALL, ask_helper, compare_opens_beside, wait_until, windows, with_session_of};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::AppSession;
use crate::stage::StagedProduct;

/// Those that may be at work at once (`JobHostConfig::other_jobs`).
const AT_WORK: usize = 4;

pub(super) fn compare_waits(checks: &GnomeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, where_disks_seek: &Path, report: &mut VerifyReport) {
    let queued = &checks.plan().job_presentation.row.queued;
    let runs = [
        ("job-waits-for-the-disk", std::env::temp_dir(), Some(where_disks_seek), 1, &queued.same_device),
        ("job-waits-for-others", "/dev/shm".into(), None, AT_WORK, &queued.at_once),
    ];
    for (scenario, place, instead, in_front, says) in runs {
        // Of several, all but the first would soon ask about the small one, and be at work for 30 s more only.
        let files = if in_front == 1 { &[LARGE, SMALL][..] } else { &[LARGE] };
        let folder = place.join(format!("diogenes-verify-waits-{}-{scenario}", std::process::id()));
        with_session_of(instead, checks, staged, captures, settle_seconds, report, scenario, &folder, files, |session, report| {
            compare(checks, scenario, &folder, session, in_front, says, report);
        });
    }
}

fn compare(checks: &GnomeChecks, scenario: &'static str, folder: &Path, session: &AppSession, in_front: usize, says: &PlanLabel, report: &mut VerifyReport) {
    // Each is held as soon as it has a worker, so all of them are there until they are let go.
    let held = (0..in_front).try_fold(String::new(), |_, _| {
        let held = extract_and_hold(checks, session, folder)?;
        std::thread::sleep(Duration::from_millis(500));
        Ok::<_, String>(held)
    });
    // The last may have come between: whoever is there now is held again.
    let held = held.and_then(|_| ask_helper(session, &["hold", &folder.to_string_lossy()])).and_then(|held| extract(checks, session).map(|()| held));
    let held = match held {
        Ok(held) => held,
        Err(problem) => return report.compared(scenario, "everything", Err(problem)),
    };
    std::thread::sleep(Duration::from_secs(1));

    let waits = || -> Result<ComparisonOutcome, String> {
        let shown = show_jobs(checks, session, "waiting")?;
        let mut differences = if is_shown(&shown, &words(says)) { Vec::new() } else { vec![format!("no row says “{}”", words(says))] };
        let workers = ask_helper(session, &["hold", &folder.to_string_lossy()])?.split_whitespace().count();
        if workers != in_front {
            differences.push(format!("{in_front} should be at work, and there are {workers} workers"));
        }
        Ok(ComparisonOutcome::of(differences, || format!("behind {in_front}, its row says “{}”", words(says))))
    };
    report.compared(scenario, "the row of an extraction that waits", waits());
    if in_front == 1 {
        // Both rows are in sight. The first was stopped with its first byte, and may not have said yet how far it is.
        let mut line = |at, job| windows(session, "both").and_then(|shown| compare_job_line(checks, &shown, at, job, report));
        let mut first = line(0, &[JobCircumstance::HasAmounts]);
        for _ in 0..10 {
            if matches!(first, Ok(ComparisonOutcome::Pass(_))) {
                break;
            }
            first = ask_helper(session, &[&["step", "30"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat()).and_then(|_| line(0, &[JobCircumstance::HasAmounts]));
        }
        let second = line(1, &[JobCircumstance::Queued]);
        report.compared(scenario, "the line of the extraction at work", first);
        report.compared(scenario, "the line of the one that waits", second);
    }

    let path = format!("/{}", ARCHIVER.identity.id.replace('.', "/"));
    let app = BusObject { bus_name: ARCHIVER.identity.id, path: &path, interface: "org.freedesktop.Application" };
    report.compared(scenario, "an archive is opened", compare_opens_beside(session, app, folder, &format!("{in_front} at work and one that waits")));

    if in_front > 1 {
        // Whichever is done first, the others ask too, and one that begins then is not known from them.
        let let_go = ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat());
        if let Err(problem) = let_go {
            report.compared(scenario, "letting them go on", Err(problem));
        }
        return;
    }
    // Every name is taken by the first that is done, so whoever begins after it asks.
    let heading = words(&checks.plan().job_questions.name_taken.dialog.heading);
    let begins = || -> Result<ComparisonOutcome, String> {
        ask_helper(session, &[&["go"], &held.split_whitespace().collect::<Vec<_>>()[..]].concat())?;
        let asks = [LARGE, SMALL].map(|(name, _)| heading.replace(&PlanArgument::Name.to_string(), name));
        let is_asked = || windows(session, "begun").is_ok_and(|shown| asks.iter().any(|asks| is_shown(&shown, asks)));
        let differences = if wait_until(is_asked) { Vec::new() } else { vec!["the one in front of it went on, and it does not begin".to_owned()] };
        Ok(ComparisonOutcome::of(differences, || "when the one in front of it is done it begins, and asks about a name that is taken now".to_owned()))
    };
    report.compared(scenario, "after the one in front of it", begins());
}
