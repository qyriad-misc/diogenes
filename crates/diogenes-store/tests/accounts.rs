//! What a job's end tells beside that it ended (0033 sections 1, 3 and 6): how much did not come out as
//! asked, which, for how long the names are kept, and what is done with it once it has been read.

mod common;

use std::time::Duration;

use common::{Bench, extract_job, rename, started};
use diogenes_archive_model::ArchiveOwnHeaders;
use diogenes_job_model::{JobCommitReport, JobEnd, JobKillReason, JobOutcome, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome, JobEvent, JobObserver as _};
use diogenes_store::job::{
    JobAccount, JobAccountCause, JobAccountCounts, JobAccountPart, JobEndStanding, JobId, JobLeftBecause, JobLeftPlace, JobPromptRoute, JobSweepFinding, JobWireOsString, JobWirePath,
};
use diogenes_store::testing::{RecordingApplication, RecordingSink, account_of_damaged, job_accounted_for, job_completed, job_ended, job_worker_died};
use diogenes_store::{Intent, Message, RequestOrigin, StoreDiagnostic, StoreJobEnding, StoreLeftoverId, StoreLeftoverStanding, StoreTuning};

fn start(bench: &mut Bench) -> JobId {
    bench.state.application.jobs_on_perform.push_back(extract_job(None, JobPromptRoute::Interactive));
    started(&bench.intent(rename(RequestOrigin::FileManager)))[0].0
}

fn bench() -> Bench {
    Bench::new(RecordingApplication::default())
}

fn part(cause: JobAccountCause, count: u64) -> JobAccountPart {
    JobAccountPart { cause, count, named: vec![] }
}

fn ending(bench: &Bench, job: JobId) -> StoreJobEnding {
    bench.view().job(job).unwrap().ending.clone().unwrap()
}

#[test]
fn an_end_says_how_many_of_each_class_and_the_names_are_beside_it() {
    let mut bench = bench();
    let job = start(&mut bench);
    let mut parts = account_of_damaged(2, ["a".to_owned(), "b".to_owned()]).parts().to_vec();
    parts.extend([part(JobAccountCause::KeptExistingAsChosen, 300), part(JobAccountCause::RenamedByRule, 5), part(JobAccountCause::IncompleteFileLeft, 1)]);
    let account = JobAccount::of(parts);
    bench.message(job_accounted_for(job, account.clone()));

    let counts = JobAccountCounts { left_out: 2, left_incomplete: 1, called_otherwise: 5, kept_as_chosen: 300 };
    assert_eq!(ending(&bench, job), StoreJobEnding::Completed { entries_left_out: 302, account: counts });
    assert_eq!(counts.standing(), JobEndStanding::NeedsAttention);
    assert_eq!(bench.view().job_account(job), Some(&account), "every name, and nothing else");
    assert!(matches!(&bench.diagnostics()[..], [StoreDiagnostic::JobNotAllAsAsked { job: of, counts: said }] if (*of, *said) == (job, counts)), "{:?}", bench.diagnostics());
}

/// The log says it if nobody ever reads what a window has of it (0053 section 1), and names nothing out of the archive.
#[test]
fn the_log_has_an_end_that_needs_attention_and_no_other() {
    let logged = |account: JobAccount| {
        let mut bench = bench();
        let job = start(&mut bench);
        bench.message(job_accounted_for(job, account));
        bench.diagnostics().iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    assert_eq!(logged(JobAccount::default()), [""; 0]);
    assert_eq!(logged(JobAccount::of(vec![part(JobAccountCause::KeptExistingAsChosen, 300)])), [""; 0], "that is as somebody chose");
    let [line] = &logged(account_of_damaged(2, ["my secret letter.txt".to_owned(), "b".to_owned()]))[..] else { panic!("one line") };
    assert!(line.contains("2 left out") && !line.contains("secret"), "{line}");
}

/// Then there is no "Details".
#[test]
fn where_nothing_is_named_there_is_no_account() {
    let mut bench = bench();
    for account in [JobAccount::default(), JobAccount::of(vec![part(JobAccountCause::KeptExistingAsChosen, 3)])] {
        let job = start(&mut bench);
        bench.message(job_accounted_for(job, account.clone()));
        assert_eq!(bench.view().job_account(job), None);
        assert!(matches!(ending(&bench, job), StoreJobEnding::Completed { account: counts, .. } if counts == account.counts()));
    }
}

/// `entries_left_out == left_out + kept_as_chosen` holds in the store whatever a worker says, and
/// something that is missing is never taken for a plain success.
#[test]
fn numbers_that_do_not_add_up_are_put_right_by_the_larger_one() {
    let said = |entries_left_out: u64, account: JobAccount| {
        let mut bench = bench();
        let job = start(&mut bench);
        let committed = JobCommitReport { entries_left_out, ..Default::default() };
        bench.message(Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, account }), archive: None });
        let StoreJobEnding::Completed { entries_left_out, account } = ending(&bench, job) else { panic!() };
        assert_eq!(entries_left_out, account.left_out + account.kept_as_chosen);
        let said_so = bench.diagnostics().iter().filter(|said| matches!(said, StoreDiagnostic::AccountDoesNotAddUp { .. })).count();
        (account.left_out, account.kept_as_chosen, account.standing(), said_so)
    };
    assert_eq!(said(3, JobAccount::default()), (3, 0, JobEndStanding::NeedsAttention, 1));
    assert_eq!(said(3, JobAccount::of(vec![part(JobAccountCause::KeptExistingAsChosen, 2)])), (1, 2, JobEndStanding::NeedsAttention, 1));
    assert_eq!(said(0, account_of_damaged(1, [])), (1, 0, JobEndStanding::NeedsAttention, 1));
    assert_eq!(said(u64::MAX, JobAccount::default()), (u64::MAX, 0, JobEndStanding::NeedsAttention, 1));
}

/// The names of the oldest go for those of the newest, and how many there were stays.
#[test]
fn names_are_kept_up_to_a_limit_for_all_jobs_together() {
    let of = |job: usize, names: usize| account_of_damaged(names as u64, (0..names).map(|name| format!("{job}/{name}")));
    let size = of(1, 100).bytes_held();
    let rig = common::Rig::new(
        RecordingApplication { jobs_on_perform: vec![extract_job(None, JobPromptRoute::Interactive); 6].into(), ..Default::default() },
        StoreTuning { job_accounts_kept_bytes: 2 * size + size / 2, ended_jobs_kept: 3, ..Default::default() },
    );
    let mut jobs = Vec::new();
    let mut end = |names: usize| {
        rig.store.dispatch(rename(RequestOrigin::FileManager));
        let job = rig.store.with(|store| store.view().jobs().map(|(job, _)| job).last().unwrap());
        jobs.push(job);
        rig.store.inbox().post(job_accounted_for(job, of(jobs.len(), names)));
        rig.store.run_turn(&mut RecordingSink::default());
        rig.store.with(|store| jobs.iter().map(|job| store.view().job(*job).map(|_| store.view().job_account(*job).is_some())).collect::<Vec<_>>())
    };
    assert_eq!(end(100), [Some(true)]);
    assert_eq!(end(100), [Some(true); 2]);
    assert_eq!(end(100), [Some(false), Some(true), Some(true)], "the counts are there still");
    // A small one takes the place of none, and the job before is forgotten by the number of jobs.
    assert_eq!(end(1)[1..], [Some(true); 3]);
    // One for which there is no room at all takes everything with it, and is not kept either.
    assert_eq!(end(300)[2..], [Some(false); 3]);
    // What was let go of does not count any more.
    assert_eq!(end(200)[3..], [Some(false), Some(false), Some(true)]);
}

/// The names of a job that has been forgotten take no room from those of the next.
#[test]
fn names_go_with_the_job_they_are_of() {
    let account = || account_of_damaged(100, (0..100).map(|name| name.to_string()));
    let rig = common::Rig::new(
        RecordingApplication { jobs_on_perform: vec![extract_job(None, JobPromptRoute::Interactive); 6].into(), ..Default::default() },
        // For the one that is kept, the one that has just ended, and half of another.
        StoreTuning { job_accounts_kept_bytes: 5 * account().bytes_held() / 2, ended_jobs_kept: 1, ..Default::default() },
    );
    for _ in 0..6 {
        rig.store.dispatch(rename(RequestOrigin::FileManager));
        let job = rig.store.with(|store| store.view().jobs().map(|(job, _)| job).last().unwrap());
        rig.store.inbox().post(job_accounted_for(job, account()));
        rig.store.run_turn(&mut RecordingSink::default());
        let named = rig.store.with(|store| store.view().jobs().map(|(job, _)| store.view().job_account(job).is_some()).collect::<Vec<_>>());
        assert!(named.iter().all(|named| *named) && named.len() <= 2, "{named:?}");
    }
}

/// No account crosses from a job that did not run to its end, and none is made up.
#[test]
fn a_worker_that_died_has_failed_and_accounts_for_nothing() {
    let died = ArchiveJobEnd::worker_died(JobWorkerExit::Signal(9), None, None, String::new());
    let without_an_archive = |end| ArchiveJobEnd { end, archive: None };
    let killed = without_an_archive(JobEnd::Killed { waited: Duration::ZERO, why: JobKillReason::CancelNotHonoured, staging_left: None });
    let cancelled = without_an_archive(JobEnd::Reported(JobOutcome::Cancelled { committed: JobCommitReport { entries_left_out: 4, ..Default::default() }, abandoned: vec![], debris: vec![] }));
    for (end, is_failure) in [(died, true), (killed, true), (cancelled, false)] {
        let mut bench = bench();
        let job = start(&mut bench);
        bench.message(job_ended(job, end));
        assert_eq!(bench.view().job_account(job), None);
        assert!(match ending(&bench, job) {
            StoreJobEnding::Failed(_) => is_failure,
            StoreJobEnding::Cancelled { left_behind: None, .. } => !is_failure,
            other => panic!("{other:?}"),
        });
    }
}

/// The host tells an end twice, as the job's last event and by itself. One copy of the names is enough.
#[test]
fn an_end_is_posted_once() {
    let rig = common::Rig::new(RecordingApplication { jobs_on_perform: vec![extract_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() }, StoreTuning::default());
    rig.store.run_turn(&mut RecordingSink::default());
    let observer = rig.store.inbox().observer(JobId(7));
    let found = ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
    let outcome = ArchiveJobOutcome::completed(Default::default(), account_of_damaged(1, []), vec![], found);
    let before = rig.waker.wakes();
    observer.event(&JobEvent::Finished(outcome.clone()));
    assert_eq!(rig.waker.wakes(), before, "nothing is posted");
    let ArchiveJobEnd { end, archive } = ArchiveJobEnd::reported(outcome);
    observer.ended(&end, archive.as_ref());
    assert_eq!(rig.waker.wakes(), before + 1);
}

// ---- once it has been read ---------------------------------------------------------------------

#[test]
fn an_end_can_be_put_away_and_a_job_that_runs_cannot() {
    let mut bench = bench();
    let (ended, failed, running) = (start(&mut bench), start(&mut bench), start(&mut bench));
    bench.message(job_accounted_for(ended, account_of_damaged(1, ["a".to_owned()])));
    bench.message(job_worker_died(failed));
    let before = bench.diagnostics().len();
    for job in [ended, failed, running] {
        assert!(!bench.view().job(job).unwrap().put_away);
        // The second click was in flight.
        (0..2).for_each(|_| drop(bench.intent(Intent::EndedJobPutAway { job })));
    }
    let put_away = |job| bench.view().job(job).unwrap().put_away;
    assert_eq!([ended, failed, running].map(put_away), [true, true, false]);
    assert!(bench.view().job_account(ended).is_some(), "a script can still ask");
    let input = "Intent::EndedJobPutAway";
    assert_eq!(bench.diagnostics()[before..], [StoreDiagnostic::JobStillRuns { input, job: running }, StoreDiagnostic::JobStillRuns { input, job: running }]);

    let unknown = JobId(1);
    bench.intent(Intent::EndedJobPutAway { job: unknown });
    assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::UnknownJob { input, job: unknown }));
}

/// 0040 item 13: by the same count, or whoever puts everything away would keep more than who does not.
#[test]
fn a_job_that_was_put_away_is_forgotten_as_any_other() {
    let jobs = 8;
    let rig = common::Rig::new(
        RecordingApplication { jobs_on_perform: vec![extract_job(None, JobPromptRoute::Interactive); jobs].into(), ..Default::default() },
        StoreTuning { ended_jobs_kept: 3, ..Default::default() },
    );
    let known = || rig.store.with(|store| store.view().jobs().map(|(job, _)| job).collect::<Vec<_>>());
    let mut all = Vec::new();
    for nth in 0..jobs {
        rig.store.dispatch(rename(RequestOrigin::FileManager));
        let job = *known().last().unwrap();
        all.push(job);
        rig.store.inbox().post(job_completed(job, 1));
        rig.store.run_turn(&mut RecordingSink::default());
        if nth % 2 == 0 {
            rig.store.dispatch(Intent::EndedJobPutAway { job });
        }
        rig.store.run_turn(&mut RecordingSink::default());
    }
    assert_eq!(known(), all[jobs - 3..]);
    // Of one that has been forgotten there is nothing to put away, and nothing to say.
    rig.store.dispatch(Intent::EndedJobPutAway { job: all[0] });
    assert!(rig.store.with(|store| store.diagnostics().all(|said| matches!(said, StoreDiagnostic::JobNotAllAsAsked { .. }))));
}

/// What somebody chose pushes nothing out that they have yet to read.
#[test]
fn an_end_as_chosen_is_counted_with_the_plain_ones() {
    let rig = common::Rig::new(
        RecordingApplication { jobs_on_perform: vec![extract_job(None, JobPromptRoute::Interactive); 5].into(), ..Default::default() },
        StoreTuning { ended_jobs_kept: 1, ..Default::default() },
    );
    let mut jobs = Vec::new();
    for account in [account_of_damaged(1, []), JobAccount::of(vec![part(JobAccountCause::KeptExistingAsChosen, 9)]), JobAccount::default(), JobAccount::of(vec![part(JobAccountCause::KeptExistingAsChosen, 9)])] {
        rig.store.dispatch(rename(RequestOrigin::FileManager));
        let job = rig.store.with(|store| store.view().jobs().map(|(job, _)| job).last().unwrap());
        jobs.push(job);
        rig.store.inbox().post(job_accounted_for(job, account));
        rig.store.run_turn(&mut RecordingSink::default());
    }
    rig.store.dispatch(rename(RequestOrigin::FileManager));
    rig.store.run_turn(&mut RecordingSink::default());
    let ended = rig.store.with(|store| store.view().jobs().filter(|(_, job)| job.ending.is_some()).map(|(job, _)| job).collect::<Vec<_>>());
    assert_eq!(ended, [jobs[0], jobs[3]]);
}

// ---- what an earlier run left ---------------------------------------------------------------------

fn place(path: &str) -> JobWirePath {
    JobWirePath { os: JobWireOsString::Unix(path.as_bytes().to_vec()), access_grant: None }
}

fn not_removed(path: &str) -> JobLeftPlace {
    JobLeftPlace { place: place(path), because: JobLeftBecause::NotRemoved("EACCES".to_owned()) }
}

/// Of a place in a folder that was not there nobody can be shown anything, and what is shown is never the place
/// itself: that may be a file, which some application would open.
#[test]
fn only_a_folder_that_was_there_is_offered() {
    let here = |path: &str| JobWirePath { os: JobWireOsString::from_os_str(path.as_ref()), access_grant: None };
    let left = |path: &str, because| JobLeftPlace { place: here(path), because };
    let removed_not = || JobLeftBecause::NotRemoved("EACCES".to_owned());
    let told = |finding| {
        let mut bench = bench();
        bench.message(Message::EarlierRunSwept { finding });
        let told = bench.view().leftovers()[0].clone();
        (told.standing, told.folder_to_show)
    };
    let job = JobId(1);
    let could_not = |left| JobSweepFinding::CouldNotRemove { job, left };
    assert_eq!(told(could_not(vec![left("/disk/.a.part", removed_not())])), (StoreLeftoverStanding::WillTryAgain, Some(here("/disk"))));
    assert_eq!(told(could_not(vec![left("/away/.a", JobLeftBecause::FolderNotThere)])), (StoreLeftoverStanding::FolderNotThere, None));
    let both = vec![left("/away/.a", JobLeftBecause::FolderNotThere), left("/disk/.a", removed_not())];
    assert_eq!(told(could_not(both)), (StoreLeftoverStanding::WillTryAgain, Some(here("/disk"))));
    assert_eq!(told(JobSweepFinding::GivenUp { job, places: vec![here("/away/.a")] }), (StoreLeftoverStanding::GivenUp, None));
}

/// Every finding is in the log, and a person is told of the two that they can act on.
#[test]
fn of_what_a_sweep_finds_a_person_hears_what_they_can_act_on() {
    let mut bench = bench();
    let job = JobId(1);
    let findings = [
        JobSweepFinding::Cleaned { job, removed: vec![place("/a")] },
        JobSweepFinding::CouldNotRemove { job, left: vec![not_removed("/b"), not_removed("/c")] },
        JobSweepFinding::InUse { job },
        JobSweepFinding::GivenUp { job, places: vec![place("/d")] },
        JobSweepFinding::NotUnderstood { journal: place("/e"), error: "no JSON".to_owned() },
    ];
    for finding in findings.clone() {
        assert!(bench.message(Message::EarlierRunSwept { finding }).is_empty());
    }
    assert_eq!(bench.diagnostics(), findings.map(StoreDiagnostic::EarlierRunSwept));
    let told: Vec<_> = bench.view().leftovers().iter().map(|left| (left.standing, left.places.clone())).collect();
    assert_eq!(told, [(StoreLeftoverStanding::WillTryAgain, vec![place("/b"), place("/c")]), (StoreLeftoverStanding::GivenUp, vec![place("/d")])]);
    assert_eq!(bench.view().documents().count() + bench.view().jobs().count(), 0, "it opens nothing, and is no job");

    let [first, second] = [0, 1].map(|nth| bench.view().leftovers()[nth].id);
    assert_ne!(first, second);
    bench.intent(Intent::LeftoverPutAway { leftover: first });
    assert_eq!(bench.view().leftovers().iter().map(|left| left.id).collect::<Vec<_>>(), [second]);
    for leftover in [first, StoreLeftoverId(99)] {
        bench.intent(Intent::LeftoverPutAway { leftover });
        assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::UnknownLeftover { leftover }));
    }
}
