//! What a job that was stopped says is there: not the folders that it made and took back (0033, 0036 §5).
//!
//! Whether a listed folder stays is known only when the job has ended, by whether something came into it.
//! So none of these may rest on which thread is faster.

use std::time::Instant;

use diogenes_archive::testing::ToyArchive;
use diogenes_job_model::{JobCommand, JobOutcome, JobUnlistedFolderLimit};

use super::super::*;
use super::support::*;

/// The last entry of it needs more folders than may be, so the job asks there, with everything before
/// that entry read.
fn asks_at_the_end(archive: ToyArchive) -> Setting {
    let mut setting = Setting::new(&archive.file("x/x/x/x/last", "x"));
    setting.tuning.unlisted_folders = JobUnlistedFolderLimit::AtMost { always: 3, for_each_entry: 0 };
    setting
}

fn cancel_when_asked(event: &JobEvent) -> Vec<JobCommand> {
    if let JobEvent::PromptRaised(_) = event { vec![JobCommand::Cancel] } else { vec![] }
}

#[track_caller]
fn of_a_stopped_job(ran: &Ran) -> &JobCommitReport {
    match &ran.outcome {
        JobOutcome::Cancelled { committed, .. } | JobOutcome::Failed { committed, .. } => committed,
        other => panic!("{other:?}"),
    }
}

/// Waits for what another thread does.
#[track_caller]
fn wait_until(what: &str, is_so: impl Fn() -> bool) {
    let since = Instant::now();
    while !is_so() {
        assert!(since.elapsed().as_secs() < 60, "in vain: {what}");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// On a hosted macOS runner the stop came first, and the report had an entry of which nothing was there.
#[test]
fn a_listed_folder_counts_if_something_came_into_it_before_the_stop() {
    let archive = || ToyArchive::sequential().file("b/1", "x").folder("a/").folder("b/");

    // The stop first: the file gets no name before it.
    let ran = asks_at_the_end(archive())
        .places(|places| {
            places.interfering(|what, _, _, cx| {
                (what == "commit").then(|| {
                    wait_until("the stop", || cx.checkpoint().is_err());
                    Err(DestinationError::Failed(ArchiveError::Cancelled))
                })
            })
        })
        .run_replying(cancel_when_asked);
    assert_eq!((of_a_stopped_job(&ran).entries, ran.tree()), (0, files([])));

    // The file first, in the double and in the destination that ships.
    for is_real in [false, true] {
        let setting = asks_at_the_end(archive());
        let file = setting.out().join("b/1");
        let cancel = move |event: &JobEvent| {
            let commands = cancel_when_asked(event);
            if !commands.is_empty() {
                wait_until("the file", || file.exists());
            }
            commands
        };
        let ran = if is_real { setting.run_for_real_replying(cancel) } else { setting.run_replying(cancel) };
        let committed = of_a_stopped_job(&ran);
        assert_eq!((committed.entries, committed.bytes, ran.tree()), (2, 1, files([("b/1", "x")])), "`b/` and what is in it, for real: {is_real}; {committed:?}, {:?}", ran.diagnostics());
        assert_eq!(committed.folders, u64::from(is_real), "the double does not count them");
    }
}

/// Of each of them as many entries go as stood for it, whatever a disk takes for one name; a folder that was
/// there before stays, and so does its entry.
#[test]
fn every_entry_of_a_folder_that_was_taken_back_is_taken_back() {
    let archive = ToyArchive::sequential().folder("a/").folder("a/").folder("a/in/it/").folder("theirs/").folder("theirs/new/");
    for is_failed in [false, true] {
        let mut setting = asks_at_the_end(archive.clone());
        if is_failed {
            setting = setting.unattended();
        }
        std::fs::create_dir(setting.out().join("theirs")).unwrap();
        let ran = setting.run_for_real_replying(cancel_when_asked);
        let committed = of_a_stopped_job(&ran);
        assert_eq!((committed.entries, committed.folders, ran.tree()), (1, 0, files([("theirs/", "")])));
        assert_eq!(ran.in_place(), (0, false), "an entry dealt with is nothing that the job put there");
    }

    let setting = asks_at_the_end(ToyArchive::sequential().folder("Docs/").folder("docs/").folder("other/")).with_names_as_on_windows();
    let ran = setting.run_replying(cancel_when_asked);
    assert_eq!((of_a_stopped_job(&ran).entries, ran.tree()), (0, files([])));
}

/// However the files get to their places, and where all entries are known beforehand.
#[test]
fn a_stopped_job_with_an_index_counts_what_is_there() {
    use JobCommitUnit::{InPlaceBestEffort, PerFile, StagedRoot};
    let archive = ToyArchive::independent().folder("top/").folder("top/empty/").file("top/c/d", "new").folder("top/c/").file("top/taken", "new").file("top/taken", "again");
    for commit in [PerFile, InPlaceBestEffort, StagedRoot] {
        let mut setting = Setting::new(&archive);
        setting.request.plan_overrides.commit = Some(commit);
        let ran = setting.run_for_real_replying(|event| match event {
            // Of the second `top/taken`. Everything else is done.
            JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => vec![JobCommand::Cancel],
            _ => vec![],
        });
        let committed = of_a_stopped_job(&ran);
        assert_eq!(ran.plan().commit, commit);
        let (expected, tree) = match commit {
            // It appears whole or not at all.
            StagedRoot => ((0, 0, 0, 0), files([])),
            _ => ((4, 6, 2, 4), files([("top/c/d", "new"), ("top/taken", "new")])),
        };
        assert_eq!(((committed.entries, committed.bytes, committed.folders, committed.in_place.things), ran.tree()), (expected, tree), "{commit:?}");
        assert!(!committed.in_place.may_be_more, "{commit:?}");
    }
}

/// `./` is an entry for the destination. If the job had to make that, it goes with the rest.
#[test]
fn an_entry_for_the_destination_itself_goes_with_it() {
    for was_there in [true, false] {
        let setting = asks_at_the_end(ToyArchive::sequential().folder("./").folder("a/"));
        let out = setting.out();
        if !was_there {
            std::fs::remove_dir(&out).unwrap();
        }
        let ran = setting.run_for_real_replying(cancel_when_asked);
        assert_eq!((of_a_stopped_job(&ran).entries, out.exists()), (u64::from(was_there), was_there));
    }
}

/// Nobody knows which folders will be there once a thread that was given up on comes back and goes on
/// with removing them. So none is said to be.
#[test]
fn a_job_that_was_given_up_on_while_it_cleaned_up_counts_no_folder() {
    let (let_go, held) = std::sync::mpsc::channel::<()>();
    let held = Mutex::new(held);
    let setting = asks_at_the_end(ToyArchive::sequential().file("b/1", "x").folder("b/").folder("a/")).places(|places| {
        places.interfering(move |what, _, path, cx| {
            if what == "remove" {
                let _marked = cx.entering(JobSyscallSite { call: JobSyscall::Remove, path: wire(path) });
                let _ = held.lock().unwrap().recv();
            }
            None
        })
    }).giving_up_soon();
    let (file, out) = (setting.out().join("b/1"), setting.out());
    let ran = setting.run_replying(move |event| {
        let commands = cancel_when_asked(event);
        if !commands.is_empty() {
            wait_until("the file", || file.exists());
        }
        commands
    });
    let JobOutcome::Cancelled { committed, abandoned, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    assert_eq!((committed.entries, committed.bytes, committed.folders, abandoned.len()), (1, 1, 0, 1), "the file");
    assert_eq!(ran.in_place(), (1, true), "of the folders nobody knows");
    drop(let_go);
    wait_until("the folder goes after the job has ended", || !out.join("a").exists());
}

/// Nothing of them is taken back then.
#[test]
fn a_job_that_ran_to_its_end_counts_its_empty_folders() {
    let archive = ToyArchive::sequential().folder("./").folder("a/").folder("a/").folder("b/c/");
    let ran = Setting::new(&archive).run_for_real();
    assert_eq!((ran.counts(), ran.report().folders, ran.tree()), ((4, 0), 3, files([("a/", ""), ("b/c/", "")])));
}
