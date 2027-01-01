//! How many finished things a job that was stopped says are there (0070): each once, never one of somebody
//! else's, and "at least" where nobody can know. What becomes of folders is in `taken_back`.
//!
//! Each of them that runs with the destination that ships is also held to the disk itself, by
//! `assert_what_is_in_place_is_true`.

use diogenes_archive::testing::ToyArchive;
use diogenes_job_model::{JobCommand, JobConflictChoice, JobOutcome, JobPromptAnswer, JobPromptScope, JobTypedName};

use super::super::*;
use super::super::own_places::{OwnPlace, OwnPlaces};
use super::support::*;
use super::writing;
use diogenes_job_proto::JobStagingPlan;
use crate::{JobDestination, JobDestinationReplaced};

fn conflict(choice: JobConflictChoice) -> JobPromptAnswer {
    JobPromptAnswer::Conflict { choice, scope: JobPromptScope::ThisOne }
}

/// One answer for each question, and then the job is cancelled.
fn then_cancel(answers: impl IntoIterator<Item = JobPromptAnswer>) -> impl FnMut(&JobEvent) -> Vec<JobCommand> {
    let mut answers = answers.into_iter().collect::<Vec<_>>().into_iter();
    move |event| match event {
        JobEvent::PromptRaised(prompt) => vec![answers.next().map_or(JobCommand::Cancel, |answer| answered(prompt.id, answer))],
        _ => vec![],
    }
}

/// With one thread that writes, so that whatever comes before a question has been done when it is asked.
fn committing(archive: &ToyArchive, commit: JobCommitUnit) -> Setting {
    let mut setting = Setting::new(archive);
    setting.request.plan_overrides.commit = Some(commit);
    setting.request.plan_overrides.shape = Some(JobPipelineShape::SequentialDecode { writers: 1 });
    setting
}

/// A thread has come to where it will not come back from.
fn cancel_when(is_there: &std::sync::mpsc::Receiver<()>) -> Vec<JobCommand> {
    is_there.recv_timeout(std::time::Duration::from_secs(60)).unwrap();
    vec![JobCommand::Cancel]
}

const IN_THE_DESTINATION: [JobCommitUnit; 2] = [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort];

/// "The same archive stopped after “Replace” let the second `top/taken` take the place of the first gives no more", and
/// the third neither.
#[test]
fn what_replaces_something_of_the_jobs_own_is_not_one_more() {
    use JobConflictChoice::Overwrite;
    let archive = ToyArchive::sequential().folder("top/").file("top/c/d", "new").file("top/taken", "1").file("top/taken", "2").file("top/taken", "3").file("top/taken", "4");
    for commit in IN_THE_DESTINATION {
        let ran = committing(&archive, commit).run_for_real_replying(then_cancel([conflict(Overwrite), conflict(Overwrite)]));
        assert!(matches!(ran.outcome, JobOutcome::Cancelled { .. }), "{:?}", ran.outcome);
        assert_eq!((ran.in_place(), ran.tree()), ((4, false), files([("top/c/d", "new"), ("top/taken", "3")])), "{commit:?}: two files and two folders");
    }
}

/// And what replaces a stranger's is one more, once.
#[test]
fn what_replaces_a_strangers_is_one_more() {
    use JobConflictChoice::Overwrite;
    let archive = ToyArchive::sequential().file("theirs", "1").file("theirs", "2").file("theirs", "3");
    for commit in IN_THE_DESTINATION {
        let setting = committing(&archive, commit).put("theirs", "the person's").put("left alone", "the person's");
        let ran = setting.run_for_real_replying(then_cancel([conflict(Overwrite), conflict(Overwrite)]));
        assert_eq!((ran.in_place(), &*ran.tree()["theirs"]), ((1, false), "2"), "{commit:?}");
    }
}

/// Under the names that they got, which are others' sometimes: a name that somebody typed can be one that the archive has
/// for something else.
#[test]
fn places_are_counted_and_not_entries() {
    use JobConflictChoice::{KeepBoth, Overwrite};
    let archive = ToyArchive::sequential().file("a", "1").file("b", "2").file("a", "3").file("a", "4").file("a", "5");
    let typed = JobPromptAnswer::KeepBothAs { name: JobTypedName("b".to_owned()) };
    for commit in IN_THE_DESTINATION {
        // Another `a` beside the first; one that is to be called `b`, which is there, and replaces that.
        let ran = committing(&archive, commit).run_for_real_replying(then_cancel([conflict(KeepBoth), typed.clone(), conflict(Overwrite)]));
        assert_eq!((ran.in_place(), ran.tree()), ((3, false), files([("a", "1"), ("a (2)", "3"), ("b", "4")])), "{commit:?}");
    }
}

#[test]
fn a_link_is_one_thing_and_takes_the_place_of_a_file() {
    if cfg!(windows) {
        return; // Not everybody may make one there.
    }
    let archive = ToyArchive::sequential().file("a", "1").link("l", "a").link("h", "=a").link("a", "l").file("z", "1").file("z", "2");
    for commit in IN_THE_DESTINATION {
        let mut setting = committing(&archive, commit).through(writing::with_hard_links());
        // `z`, then the link that is called as the file, and then the job has ended.
        setting.request.conflicts = JobConflictPolicy::Overwrite;
        let ran = setting.run_for_real();
        assert_eq!(ran.in_place(), (4, false), "{commit:?}: {:?}", ran.tree());
    }
}

/// Where a disk takes two names for one, by its rules, and where it does so without having said it.
#[test]
fn names_that_are_one_on_the_disk_are_one_place() {
    let archive = ToyArchive::independent().file("Docs/Read", "1").file("docs/READ", "2").file("z", "1").file("z", "2");
    let folding = |knows: bool| {
        let setting = committing(&archive, JobCommitUnit::PerFile).with_names_as_on_windows();
        let setting = setting.places(|mut places| {
            if !knows {
                places.facts.naming = crate::DestinationNamingRules::UNIX;
            }
            // What the one that ships says of a file that is as new as the job.
            places.replaced = JobDestinationReplaced::SomethingNewer;
            places
        });
        setting.run_replying(then_cancel([conflict(JobConflictChoice::Overwrite)]))
    };
    let (known, not_known) = (folding(true), folding(false));
    assert_eq!(known.in_place(), (2, false), "{:?}", known.tree());
    assert_eq!(not_known.tree().len(), 2, "{:?}", not_known.tree());
    assert_eq!(not_known.in_place(), (2, true), "it may be one of its own, so it is not counted");
}

/// Somebody else writes there at the same time. What they put there is not the job's, and if it replaces that, it cannot
/// tell it from its own.
#[test]
fn what_a_stranger_puts_there_meanwhile_is_not_counted_for_sure() {
    use JobConflictChoice::Overwrite;
    let archive = ToyArchive::sequential().file("a", "1").file("a", "2").file("b", "2").file("c", "2").file("c", "2");
    let setting = committing(&archive, JobCommitUnit::InPlaceBestEffort);
    let out = setting.out();
    let mut answers = then_cancel([conflict(Overwrite), conflict(Overwrite)]);
    let ran = setting.run_for_real_replying(|event| {
        if let JobEvent::PromptRaised(_) = event
            && !out.join("b").exists()
        {
            std::fs::write(out.join("b"), "a stranger's").unwrap();
        }
        answers(event)
    });
    assert_eq!((ran.in_place(), ran.tree()), ((2, true), files([("a", "2"), ("b", "2"), ("c", "2")])));
}

/// Somebody removes what the job put there, and has their own in its place.
#[test]
fn a_place_of_the_jobs_stays_one_whoever_was_there_in_between() {
    let archive = ToyArchive::sequential().file("a", "1").file("a", "2").file("a", "3");
    for commit in IN_THE_DESTINATION {
        let setting = committing(&archive, commit);
        let file = setting.out().join("a");
        let mut answers = then_cancel([conflict(JobConflictChoice::Overwrite)]);
        let ran = setting.run_for_real_replying(|event| {
            if let JobEvent::PromptRaised(_) = event
                && std::fs::read(&file).unwrap() == b"1"
            {
                std::fs::remove_file(&file).unwrap();
                std::fs::write(&file, "a stranger's").unwrap();
            }
            answers(event)
        });
        assert_eq!((ran.in_place(), ran.tree()), ((1, false), files([("a", "2")])), "{commit:?}");
    }
}

/// Somebody removes a folder that the job made, and the job makes it again.
#[test]
fn a_folder_that_was_made_twice_is_one_folder() {
    let archive = ToyArchive::sequential().file("a", "1").file("d/e/1", "1").file("a", "2").file("d/e/2", "2").file("a", "3");
    let setting = committing(&archive, JobCommitUnit::InPlaceBestEffort);
    let out = setting.out();
    let mut answers = then_cancel([conflict(JobConflictChoice::Overwrite)]);
    let mut is_removed = false;
    // Not through `run_for_real_replying`: of the file that went with the folder the job knows nothing.
    let staging = JobStagingPlan { directories: vec![wire(&out.join(STAGING))] };
    let places = JobDestination::new(&wire(&out), &staging).unwrap();
    let ran = setting.run_in(places, |event| {
        if let JobEvent::PromptRaised(_) = event
            && !std::mem::replace(&mut is_removed, true)
        {
            std::fs::remove_dir_all(out.join("d")).unwrap();
        }
        answers(event)
    });
    assert_eq!(ran.tree(), files([("a", "2"), ("d/e/2", "2")]));
    assert_eq!(ran.in_place(), (5, false), "three files were finished, and two folders are there; whether somebody removed any nobody looks");
}

/// A rename can have been done and the system say that it was not.
#[test]
fn a_file_that_is_gone_from_the_staging_may_be_there() {
    for is_moved in [true, false] {
        let setting = Setting::new(&ToyArchive::independent().file("a", "1").file("b", "1")).unattended().places(|places| {
            places.interfering(move |what, _, path, _| {
                (what == "commit" && path.ends_with("a")).then(|| {
                    if is_moved {
                        std::fs::rename(path.parent().unwrap().join(STAGING).join("a"), path).unwrap();
                    }
                    Err(DestinationError::Failed(ArchiveError::io(JobSyscallSite { call: JobSyscall::Rename, path: wire(path) }, &io::ErrorKind::NotFound.into())))
                })
            })
        });
        let ran = setting.run();
        assert_eq!((ran.in_place(), ran.counts()), ((1, is_moved), (1, 1)), "{:?}", ran.tree());
    }
}

/// Of a tree that appears at once there is nothing until it does, whoever was given up on.
#[test]
fn a_job_that_was_given_up_on_says_what_may_be_there_only_if_something_can_be() {
    let given_up_on = |commit: JobCommitUnit, at: &'static str| {
        let (let_go, held) = std::sync::mpsc::channel::<()>();
        let held = Mutex::new(held);
        let (told, is_told) = std::sync::mpsc::channel::<()>();
        let told = Mutex::new(told);
        let setting = committing(&ToyArchive::independent().file("top/a", "1"), commit).places(|places| {
            places.interfering(move |what, place, path, cx| {
                if what == at && (what != "commit" || place == ExtractionPlace::Destination) {
                    let _marked = cx.entering(JobSyscallSite { call: JobSyscall::Write, path: wire(path) });
                    let _ = told.lock().unwrap().send(());
                    let _ = held.lock().unwrap().recv();
                }
                None
            })
        });
        let ran = setting.giving_up_soon().run_replying(|event| match event {
            JobEvent::Planned { .. } => cancel_when(&is_told),
            _ => vec![],
        });
        let JobOutcome::Cancelled { abandoned, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
        assert!(!abandoned.is_empty());
        drop(let_go);
        ran.in_place()
    };
    assert_eq!(given_up_on(JobCommitUnit::StagedRoot, "create"), (0, false));
    assert_eq!(given_up_on(JobCommitUnit::StagedRoot, "commit"), (0, true));
    assert_eq!(given_up_on(JobCommitUnit::PerFile, "create"), (0, true));
    assert_eq!(given_up_on(JobCommitUnit::PerFile, "commit"), (0, true));
}

/// Nobody is told that something may be there of a job that writes nothing.
#[test]
fn a_test_that_was_given_up_on_has_put_nothing_anywhere() {
    let (let_go, held) = std::sync::mpsc::channel::<()>();
    let held = Mutex::new(held);
    let (told, is_told) = std::sync::mpsc::channel::<()>();
    let told = Mutex::new(told);
    let on_read = move || {
        let _ = told.lock().unwrap().send(());
        let _ = held.lock().unwrap().recv();
    };
    let backend = AlteredBackend { on_read: Arc::new(on_read), ..AlteredBackend::new() };
    let setting = Setting::new(&ToyArchive::independent().file("a", "1")).through(backend).giving_up_soon();
    let ran = setting.test(|event| if let JobEvent::Planned { .. } = event { cancel_when(&is_told) } else { vec![] });
    let JobOutcome::Cancelled { abandoned, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    assert!(!abandoned.is_empty());
    assert_eq!(ran.in_place(), (0, false));
    drop(let_go);
}

/// What it takes: for each file a hash, and to remember it. `cargo test --release -- --ignored --nocapture a_million`.
#[test]
#[ignore = "a measurement"]
fn a_million_places() {
    let places = OwnPlaces::new(&crate::DestinationNamingRules::UNIX);
    let names: Vec<DestinationName> = (0..1_000_000).map(|n| DestinationName { components: vec!["photos".into(), format!("{:03}", n % 1000).into(), format!("IMG_{n:07}.jpg").into()], changes: vec![] }).collect();
    let since = std::time::Instant::now();
    let more = names.iter().filter(|name| places.take(name, JobDestinationReplaced::Nothing) == OwnPlace::OneMore).count();
    assert_eq!(more, names.len());
    println!("{:?} for a million", since.elapsed());
}
