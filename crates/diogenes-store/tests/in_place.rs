//! What a job that was stopped had finished, and how loud its end is (0070).

mod common;

use common::{Bench, extract_job};
use diogenes_job_model::{JobCommitReport, JobEnd, JobKillReason, JobOutcome, JobStartError};
use diogenes_job_proto::ArchiveJobEnd;
use diogenes_store::job::{JobAccount, JobAccountCause, JobAccountPart, JobEndStanding, JobFailure, JobId, JobInPlace, JobPromptRoute, JobWireOsString, JobWirePath};
use diogenes_store::testing::{RecordingApplication, job_cancelled_having_finished, job_failed_having_finished, job_worker_died};
use diogenes_store::{DocumentLocation, Message, OpenedDocument, OperationItemCompletion, OperationItemEnd, RequestOrigin, StoreDiagnostic, StoreJobEnding};

const NOTHING: JobInPlace = JobInPlace { things: 0, may_be_more: false };
const ONE: JobInPlace = JobInPlace { things: 1, may_be_more: false };
const MANY: JobInPlace = JobInPlace { things: 412, may_be_more: false };
const SOME: JobInPlace = JobInPlace { things: 3, may_be_more: true };
const PERHAPS: JobInPlace = JobInPlace { things: 0, may_be_more: true };

/// What a script hears of each, the nothing among them.
const SAID: [(JobInPlace, &str); 5] = [
    (NOTHING, ""),
    (ONE, " One item was finished before this stopped, and was not removed."),
    (MANY, " 412 items were finished before this stopped, and were not removed."),
    (SOME, " Some items were finished before this stopped, and were not removed."),
    (PERHAPS, " Some items may have been finished before this stopped."),
];
const UNFINISHED: &str = " Unfinished files were left in “/out/.staging-1”. The app will try to remove them when it next starts.";

fn debris() -> Vec<JobWirePath> {
    vec![JobWirePath { os: JobWireOsString::Unix(b"/out/.staging-1".to_vec()), access_grant: None }]
}

fn cause() -> JobFailure {
    JobFailure { what: "The disk is full.".to_owned(), to: None, remedy: Some("Make room and try again.".to_owned()), way_past: None }
}

/// An extraction that ends like this, and what the log has of it.
fn ended(end: impl FnOnce(JobId) -> Message) -> (StoreJobEnding, Vec<StoreDiagnostic>) {
    let mut bench = Bench::new(RecordingApplication { jobs_on_perform: [extract_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() });
    bench.intent(common::rename(RequestOrigin::FileManager));
    let job = bench.view().jobs().next().unwrap().0;
    let message = end(job);
    bench.message(message);
    (bench.view().job(job).unwrap().ending.clone().unwrap(), bench.diagnostics())
}

fn shortfall(end: StoreJobEnding) -> String {
    let asked_for = DocumentLocation::File("/a.zip".into());
    OperationItemCompletion { asked_for, document: OpenedDocument::NotOpen, end: OperationItemEnd::JobEnded(end) }.shortfall().unwrap()
}

/// A table over every ending there is. Each way in which a job can end comes to one of them, so those are gone through.
#[test]
fn how_loud_every_end_is() {
    use JobEndStanding::{AsChosen, NeedsAttention, Plain};
    let completed = |cause: Option<JobAccountCause>| {
        move |job| {
            let account = JobAccount::of(cause.map(|cause| JobAccountPart { cause, count: 2, named: vec![] }).into_iter().collect());
            let committed = JobCommitReport { entries_left_out: account.counts().entries_left_out(), in_place: MANY, ..Default::default() };
            Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, account }), archive: None }
        }
    };
    let concluded = |end: JobEnd| move |job| Message::JobEnded { job, end, archive: None };
    let killed = JobEnd::Killed { waited: std::time::Duration::ZERO, why: JobKillReason::CancelNotHonoured, staging_left: None };
    let not_started = ArchiveJobEnd::not_started(JobStartError::NotPrepared { error: "x".to_owned() }).end;
    let is = |end: Box<dyn FnOnce(JobId) -> Message>| ended(end).0.standing();

    // What a job that ran to its end made is what was asked for, and is no news.
    assert_eq!(is(Box::new(completed(None))), Plain);
    assert_eq!(is(Box::new(completed(Some(JobAccountCause::KeptExistingAsChosen)))), AsChosen);
    assert_eq!(is(Box::new(completed(Some(JobAccountCause::Damaged)))), NeedsAttention);
    for (in_place, _) in SAID {
        for left in [vec![], debris()] {
            let expected = if in_place == NOTHING && left.is_empty() { Plain } else { NeedsAttention };
            let cancelled = left.clone();
            assert_eq!(is(Box::new(move |job| job_cancelled_having_finished(job, in_place, cancelled))), expected, "{in_place:?}, {left:?}");
            assert_eq!(is(Box::new(move |job| job_failed_having_finished(job, cause(), in_place, left))), NeedsAttention);
        }
    }
    assert_eq!(is(Box::new(job_worker_died)), NeedsAttention);
    assert_eq!(is(Box::new(concluded(killed))), NeedsAttention);
    assert_eq!(is(Box::new(concluded(not_started))), NeedsAttention);
}

/// "`shortfall`: “This was cancelled.” and then the sentence, and then `left_behind`"; and "a failed job says its remedy,
/// then this, then the unfinished files".
#[test]
fn a_script_hears_what_is_there_and_then_what_is_unfinished() {
    for (in_place, sentence) in SAID {
        for (left, unfinished) in [(vec![], ""), (debris(), UNFINISHED)] {
            let (cancelled, _) = ended(|job| job_cancelled_having_finished(job, in_place, left.clone()));
            assert_eq!(shortfall(cancelled), format!("This was cancelled.{sentence}{unfinished}"));
            let (failed, _) = ended(|job| job_failed_having_finished(job, cause(), in_place, left));
            assert_eq!(shortfall(failed), format!("The disk is full. Make room and try again.{sentence}{unfinished}"));
        }
    }
    // One for which there is no remedy.
    let (failed, _) = ended(|job| job_failed_having_finished(job, JobFailure { remedy: None, ..cause() }, ONE, vec![]));
    assert_eq!(shortfall(failed), "The disk is full. One item was finished before this stopped, and was not removed.");
}

/// All there is of it where nobody has a window, until the record of 0053 is built.
#[test]
fn the_log_has_every_job_that_left_something_finished() {
    for (in_place, _) in SAID {
        let (_, said) = ended(|job| job_cancelled_having_finished(job, in_place, debris()));
        let told = said.iter().find_map(|said| if let StoreDiagnostic::CancelledJobLeftInPlace { in_place, .. } = said { Some(*in_place) } else { None });
        assert_eq!(told, (in_place != NOTHING).then_some(in_place), "{said:?}");
        assert!(said.iter().any(|said| matches!(said, StoreDiagnostic::CancelledJobLeftFiles { .. })), "the one does not take the place of the other: {said:?}");

        let (_, said) = ended(|job| job_failed_having_finished(job, cause(), in_place, vec![]));
        let [said @ StoreDiagnostic::JobFailed { .. }] = &said[..] else { panic!("{said:?}") };
        assert_eq!(said.to_string().contains(&format!("{} (files, links and new folders) are in place", in_place.things)), in_place != NOTHING, "{said}");
        assert_eq!(said.to_string().contains("at least"), in_place.may_be_more, "{said}");
    }
}

/// The click was on its way when the job ended, or somebody clicked twice. What it left is told as it was.
#[test]
fn a_cancel_that_comes_after_the_end_changes_nothing() {
    use diogenes_store::Intent;
    use diogenes_store::job::JobControl;

    let mut bench = Bench::new(RecordingApplication { jobs_on_perform: [extract_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() });
    bench.intent(common::rename(RequestOrigin::FileManager));
    let job = bench.view().jobs().next().unwrap().0;
    bench.message(job_cancelled_having_finished(job, SOME, debris()));
    let (before, said) = (bench.view().job(job).unwrap().ending.clone(), bench.diagnostics().len());
    for _ in 0..2 {
        assert!(bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel }).is_empty());
    }
    assert_eq!((bench.view().job(job).unwrap().ending.clone(), bench.view().job(job).unwrap().control_pending), (before, None));
    assert_eq!(bench.diagnostics().len(), said);
}
