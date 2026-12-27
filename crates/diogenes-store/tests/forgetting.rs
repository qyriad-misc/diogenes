//! Which jobs are still there after they have ended, and for how long, at hundreds of them.

mod common;

use common::{Rig, extract_job, progress};
use diogenes_archive_model::{BackendCandidate, BackendId};
use diogenes_job_model::{JobCommitReport, JobEnd, JobKillReason, JobOutcome, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, JobEvent};
use diogenes_store::job::{JobId, JobPromptRoute, JobState, JobWireOsString, JobWirePath};
use diogenes_store::testing::{OPERATION_OPEN, RecordingApplication, account_of_damaged, job_ended};
use diogenes_store::{
    ChangeSink, DocumentId, DocumentListing, Intent, JobWork, Message, RequestOrigin, Store, StoreDiagnostic, StoreJobEnding, StoreTuning, StoreTurn,
};

const KEPT: usize = 10;
const HUNDREDS: usize = 500;

/// Remembers every job it saw, and how each ended, as a sink that notifies does.
#[derive(Debug, Default)]
struct Watching {
    ended: std::collections::BTreeMap<JobId, StoreJobEnding>,
    /// The most jobs it had to go through in one turn.
    most: usize,
}

impl ChangeSink for Watching {
    fn apply(&mut self, store: &Store, _: &StoreTurn) {
        self.most = self.most.max(store.view().jobs().count());
        self.ended.extend(store.view().jobs().filter_map(|(id, job)| Some((id, job.ending.clone()?))));
    }
}

fn rig(application: RecordingApplication) -> Rig {
    // Everything that has arrived is in one turn, however slow the machine.
    Rig::new(application, StoreTuning { ended_jobs_kept: KEPT, turn_budget: std::time::Duration::from_secs(600), ..Default::default() })
}

/// Has the app start as many jobs as it was made with, up to `count`.
fn start(rig: &Rig, count: usize) -> Vec<JobId> {
    let before = known(rig).len();
    (0..count).for_each(|_| rig.store.dispatch(common::rename(RequestOrigin::FileManager)));
    known(rig).split_off(before)
}

fn known(rig: &Rig) -> Vec<JobId> {
    rig.store.with(|store| store.view().jobs().map(|(job, _)| job).collect())
}

fn completed(entries_left_out: u64) -> JobEnd {
    let committed = JobCommitReport { entries_left_out, ..Default::default() };
    JobEnd::Reported(JobOutcome::Completed { committed, account: account_of_damaged(entries_left_out, []) })
}

fn cancelled(debris: Vec<JobWirePath>) -> JobEnd {
    JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris })
}

fn died() -> ArchiveJobEnd {
    let candidate = Some(BackendCandidate::Backend(BackendId("x".to_owned())));
    ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new())
}

fn extractions(count: usize) -> Vec<JobWork> {
    vec![extract_job(None, JobPromptRoute::Interactive); count]
}

#[test]
fn of_hundreds_of_jobs_the_last_are_kept_and_each_end_was_seen() {
    let rig = rig(RecordingApplication { jobs_on_perform: extractions(HUNDREDS + 1).into(), ..Default::default() });
    let mut jobs = start(&rig, HUNDREDS + 1);
    assert_eq!(jobs.len(), HUNDREDS + 1);
    let running = jobs.pop().unwrap();
    let mut sink = Watching::default();

    // More at once than are kept.
    let (at_once, one_by_one) = jobs.split_at(HUNDREDS / 2);
    at_once.iter().for_each(|job| rig.store.inbox().post(Message::JobEnded { job: *job, end: completed(0), archive: None }));
    rig.store.run_turn(&mut sink);
    assert_eq!(sink.ended.len(), at_once.len(), "each is shown once, however many end together");

    sink.most = 0;
    for job in one_by_one {
        rig.store.inbox().post(Message::JobEnded { job: *job, end: completed(0), archive: None });
        rig.store.run_turn(&mut sink);
        assert!(rig.store.with(|store| store.view().job(*job).is_some()));
    }
    assert_eq!(sink.ended.len(), HUNDREDS);
    let still_to_end = one_by_one.len();
    assert_eq!(sink.most, KEPT + 1 + still_to_end, "those that run, those that are kept, and the one that has just ended");

    rig.store.run_turn(&mut sink);
    let mut last = jobs[HUNDREDS - KEPT..].to_vec();
    last.push(running);
    assert_eq!(known(&rig), last, "a job that runs is never forgotten, however old it is");
}

/// What a mass of files comes to: one failed, and the others were fine.
#[test]
fn what_there_is_to_tell_is_not_pushed_out_by_what_went_well() {
    let debris = JobWirePath { os: JobWireOsString::Unix(b"/out/.staging-1".to_vec()), access_grant: None };
    let ends = [JobEnd::Killed { waited: std::time::Duration::ZERO, why: JobKillReason::CancelNotHonoured, staging_left: None }, completed(3), cancelled(vec![debris])];
    let rig = rig(RecordingApplication { jobs_on_perform: extractions(HUNDREDS).into(), ..Default::default() });
    let jobs = start(&rig, HUNDREDS);
    let (telling, plain) = jobs.split_at(ends.len());
    for (job, end) in telling.iter().zip(ends) {
        rig.store.inbox().post(Message::JobEnded { job: *job, end, archive: None });
    }
    for (nth, job) in plain.iter().enumerate() {
        let end = if nth % 2 == 0 { completed(0) } else { cancelled(vec![]) };
        rig.store.inbox().post(Message::JobEnded { job: *job, end, archive: None });
        rig.store.run_turn(&mut Watching::default());
    }
    rig.store.run_turn(&mut Watching::default());
    assert_eq!(known(&rig), [telling, &plain[plain.len() - KEPT..]].concat());
}

/// Opening and closing archives all evening leaves nothing, and does not push out what was extracted.
#[test]
fn a_listing_is_kept_as_long_as_its_document_shows_what_came_of_it() {
    let rig = rig(RecordingApplication { lists_for: Some(OPERATION_OPEN), jobs_on_perform: extractions(1).into(), ..Default::default() });
    let extraction = start(&rig, 1)[0];
    rig.store.inbox().post(Message::JobEnded { job: extraction, end: completed(0), archive: None });

    let turn = || rig.store.run_turn(&mut Watching::default());
    let listing = |document| rig.store.with(|store| match store.view().listing(document) {
        Some(DocumentListing::Underway { job }) => Some(job),
        _ => None,
    });
    let open = |path: &str| {
        let document = rig.open(path);
        (document, listing(document).unwrap())
    };
    let end = |job, end| {
        rig.store.inbox().post(Message::JobEnded { job, end, archive: None });
        turn();
    };

    let kept: Vec<(DocumentId, JobId)> = (0..2 * KEPT).map(|nth| open(&format!("/kept-{nth}.zip"))).collect();
    kept.iter().for_each(|(_, job)| end(*job, completed(0)));
    for nth in 0..HUNDREDS {
        let (document, job) = open(&format!("/{nth}.zip"));
        // Closed when it was listed, and while it is.
        if nth % 2 == 0 {
            end(job, completed(0));
            rig.store.dispatch(Intent::CloseRequested { documents: vec![document] });
        } else {
            rig.store.dispatch(Intent::CloseRequested { documents: vec![document] });
            assert!(rig.store.with(|store| store.view().job(job).is_some()), "it is stopping");
            end(job, cancelled(vec![]));
            assert!(rig.store.with(|store| store.view().job(job).is_some()), "and has a turn to show that it has");
        }
        turn();
    }
    let listings: Vec<JobId> = kept.iter().map(|(_, job)| *job).collect();
    assert_eq!(known(&rig), [&[extraction][..], &listings].concat());
    assert!(rig.store.with(|store| kept.iter().all(|(document, _)| store.view().listing(*document) == Some(DocumentListing::Complete))));
}

/// 0007 D4.6: each attempt that died is forgotten, and a listing takes its place.
#[test]
fn an_attempt_that_died_is_forgotten_once_it_was_seen() {
    let rig = rig(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    let document = rig.open("/a.zip");
    let first = known(&rig)[0];
    let mut sink = Watching::default();
    rig.store.inbox().post(job_ended(first, died()));
    rig.store.run_turn(&mut sink);
    assert!(matches!(sink.ended.get(&first), Some(StoreJobEnding::Failed(_))));
    rig.store.inbox().post(Message::JobProgressed { job: first, progress: progress(1) });
    rig.store.run_turn(&mut sink);
    let [second] = known(&rig)[..] else { panic!("{:?}", known(&rig)) };
    assert_eq!(rig.store.with(|store| store.view().listing(document).map(|listing| matches!(listing, DocumentListing::Underway { job } if job == second))), Some(true));
}

/// What was on its way when it was forgotten is late, and not from nowhere.
#[test]
fn a_forgotten_job_is_known_to_have_ended() {
    let rig = rig(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    let document = rig.open("/a.zip");
    let job = known(&rig)[0];
    rig.store.dispatch(Intent::CloseRequested { documents: vec![document] });
    rig.store.inbox().post(Message::JobEnded { job, end: cancelled(vec![]), archive: None });
    rig.store.run_turn(&mut Watching::default());
    rig.store.inbox().post_latest_progress(job, progress(7));
    rig.store.run_turn(&mut Watching::default());
    assert_eq!(known(&rig), []);
    // What is said about jobs. A turn that a busy machine held up is said too
    // (`UpdateOverBudget`), and is no part of what this test is about.
    let said = || rig.store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).cloned().collect::<Vec<_>>());
    assert_eq!(said(), [], "a sample that crossed with the end is nobody's mistake");

    let input = "Message::JobEvent";
    for (job, expected) in [
        (job, StoreDiagnostic::JobAlreadyEnded { input, job }),
        (JobId(job.0 + 1), StoreDiagnostic::UnknownJob { input, job: JobId(job.0 + 1) }),
        (JobId(1), StoreDiagnostic::UnknownJob { input, job: JobId(1) }),
    ] {
        rig.store.inbox().post(Message::JobEvent { job, event: JobEvent::StateChanged(JobState::Running) });
        rig.store.run_turn(&mut Watching::default());
        assert_eq!(said().last(), Some(&expected));
    }
}
