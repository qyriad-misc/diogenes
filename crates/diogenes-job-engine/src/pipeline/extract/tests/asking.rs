//! What a job asks, what waits for the answer, and what does not (0008 §3, "Prompts").

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use diogenes_archive::testing::ToyArchive;
use diogenes_job_model::JobPromptScope::{AllOfThisKind, ThisOne};
use diogenes_job_model::{
    JobAmount, JobCommand, JobEntryFailedChoice, JobFileKind, JobOutcome, JobPassword, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptScope, JobTotal,
};

use super::super::*;
use super::support::*;

fn conflict(choice: JobConflictChoice, scope: JobPromptScope) -> JobPromptAnswer {
    JobPromptAnswer::Conflict { choice, scope }
}

/// **A conflict gates the commit and not the extraction.** Nobody answers until every
/// other entry has been committed and the taken ones have been extracted. There are more
/// of those than threads, so if a conflict held up the thread that met it, none would be
/// left for the others, and this job would never end.
#[test]
fn everything_else_goes_on_while_a_question_is_open_and_nothing_is_replaced() {
    for fill in [ToyArchive::independent, ToyArchive::sequential] {
        let archive = (0..100).fold(fill(), |archive, number| archive.file(format!("f{number}"), "new"));
        let is_taken = |number: usize| number.is_multiple_of(10);
        let setting = (0..100).filter(|number| is_taken(*number)).fold(Setting::new(&archive), |setting, number| setting.put(&format!("f{number}"), "old"));
        let out = setting.out();
        let mut open = None;
        let mut looked = false;
        let ran = setting.run_replying(|event| match event {
            JobEvent::PromptRaised(prompt) if open.is_none() => {
                open = Some(prompt.id);
                vec![]
            }
            // Said when all is done that can be done without an answer.
            JobEvent::StateChanged(JobState::AwaitingDecision { prompts }) if !looked => {
                looked = true;
                assert_eq!(prompts, &[open.unwrap()]);
                let there = tree(&out);
                for number in 0..100 {
                    let expected = if is_taken(number) { "old" } else { "new" };
                    assert_eq!(there[&format!("f{number}")], expected);
                }
                let staged: Vec<&String> = there.iter().filter(|(name, _)| name.starts_with(STAGING)).map(|(_, contents)| contents).collect();
                assert_eq!(staged, ["new"; 10], "they are extracted, and wait");
                vec![answered(open.unwrap(), conflict(JobConflictChoice::Overwrite, AllOfThisKind))]
            }
            _ => vec![],
        });

        assert!(looked);
        assert_eq!(ran.prompts().len(), 1, "later conflicts queue behind the same prompt");
        assert_eq!(ran.counts(), (100, 0));
        assert!(ran.tree().values().all(|contents| contents == "new"));
        // Work went on with the question open: it was running, and only then waiting.
        let raised = ran.events().position(|event| matches!(event, JobEvent::PromptRaised(_))).unwrap();
        let waiting = ran.events().position(|event| matches!(event, JobEvent::StateChanged(JobState::AwaitingDecision { .. }))).unwrap();
        assert!(raised < waiting);
    }
}

/// The question has the file that is there as it is on disk, and the incoming one as the
/// archive says (0012 C5.2, amended by 0032): a person decides by the two dates, and the staged file was
/// made a moment ago.
#[test]
fn a_conflict_shows_both_files() {
    use diogenes_archive_model::{ArchiveReported, EntryTimestamp, EntryTimestampPrecision, EntryTimestampZone};

    let in_1980 = EntryTimestamp { seconds: 315_532_800, nanos: 0, precision: EntryTimestampPrecision::TwoSeconds, zone: EntryTimestampZone::Utc };
    for modified in [ArchiveReported::Reported(in_1980), ArchiveReported::NotStored] {
        for commit in [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort] {
            conflict_shows_both_files(modified, commit);
        }
    }
}

fn conflict_shows_both_files(listed: diogenes_archive_model::ArchiveReported<diogenes_archive_model::EntryTimestamp>, commit: JobCommitUnit) {
    let mut setting = Setting::new(&ToyArchive::independent().file("d/a.txt", "newer")).put("d/a.txt", "old");
    setting = setting.through(AlteredBackend::altering(move |record| record.metadata.modified = listed));
    setting.request.plan_overrides.commit = Some(commit);
    let ran = setting.run_replying(|event| {
        let JobEvent::PromptRaised(prompt) = event else { return vec![] };
        let JobPromptQuestion::Conflict { existing, incoming, .. } = &prompt.question else { panic!("{prompt:?}") };
        for (facts, size) in [(existing, 3), (incoming, 5)] {
            assert_eq!((facts.label.0.replace('\\', "/").as_str(), facts.size), ("d/a.txt", Some(size)));
            let is_somewhere = commit == JobCommitUnit::PerFile || size == 3;
            assert_eq!(facts.path.is_some(), is_somewhere);
            if let Some(path) = &facts.path {
                assert_eq!(std::fs::metadata(path.os.to_os_string().unwrap()).unwrap().len(), size);
            }
        }
        assert!(existing.modified.is_some_and(|there| there.seconds > 1_700_000_000));
        assert_eq!(incoming.modified.map(|there| there.seconds), entry::reported(listed).map(|listed| listed.seconds));
        vec![answered(prompt.id, JobPromptAnswer::Dismissed)]
    });
    assert_eq!(ran.tree(), files([("d/a.txt", "old")]));
    assert_eq!(ran.counts(), (0, 1));
}

/// Of a folder nobody may be offered to replace it, since it is not replaced (0008 amendment 60): so the question
/// says what is there, and what comes. A link is itself, whatever it leads to.
#[test]
fn a_question_says_which_of_the_two_is_a_folder() {
    let asked = |archive: &ToyArchive, commit, put: &dyn Fn(&std::path::Path), choice| {
        let mut setting = Setting::new(archive);
        setting.request.plan_overrides.commit = Some(commit);
        put(&setting.out().join("a"));
        let ran = setting.run_for_real_replying(always(conflict(choice, ThisOne)));
        let [prompt] = ran.prompts()[..] else { panic!("{:?}", ran.prompts()) };
        let JobPromptQuestion::Conflict { existing, incoming, .. } = &prompt.question else { panic!("{prompt:?}") };
        ((existing.kind, incoming.kind, existing.kind.can_be_replaced()), ran.counts(), ran.tree())
    };
    let folder = |at: &std::path::Path| {
        std::fs::create_dir(at).unwrap();
        std::fs::write(at.join("theirs"), "old").unwrap();
    };
    for commit in [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort] {
        let file = ToyArchive::independent().file("a", "new");
        let (kinds, counts, tree) = asked(&file, commit, &folder, JobConflictChoice::Overwrite);
        assert_eq!((kinds, counts), ((JobFileKind::Folder, JobFileKind::File, false), (0, 1)), "{commit:?}");
        assert_eq!(tree, files([("a/theirs", "old")]), "what is in it is there");
        let (_, counts, tree) = asked(&file, commit, &folder, JobConflictChoice::KeepBoth);
        assert_eq!((counts, tree), ((1, 0), files([("a (2)", "new"), ("a/theirs", "old")])));

        let old = |at: &std::path::Path| std::fs::write(at, "old").unwrap();
        let (kinds, counts, tree) = asked(&file, commit, &old, JobConflictChoice::Overwrite);
        assert_eq!((kinds, counts, tree), ((JobFileKind::File, JobFileKind::File, true), (1, 0), files([("a", "new")])));

        #[cfg(unix)]
        {
            let to_a_folder = |at: &std::path::Path| std::os::unix::fs::symlink("/", at).unwrap();
            let (kinds, counts, tree) = asked(&file, commit, &to_a_folder, JobConflictChoice::Overwrite);
            assert_eq!((kinds, counts, tree), ((JobFileKind::Link, JobFileKind::File, true), (1, 0), files([("a", "new")])));
            let link = ToyArchive::independent().link("a", "b");
            assert_eq!(asked(&link, commit, &folder, JobConflictChoice::Skip).0, (JobFileKind::Folder, JobFileKind::Link, false), "{commit:?}");
        }
    }
}

#[test]
fn each_answer_does_what_it_says_and_reaches_as_far_as_it_says() {
    let archive = ["a.txt", "b.txt", "c.txt", "d.txt"].iter().fold(ToyArchive::sequential(), |archive, name| archive.file(name, "new"));
    let run = |answers: &[JobPromptAnswer]| {
        let setting = ["a.txt", "b.txt", "c.txt", "d.txt"].iter().fold(Setting::new(&archive), |setting, name| setting.put(name, "old"));
        let mut answers = answers.iter();
        // One writer, so that they come in order.
        let mut setting = setting;
        setting.request.plan_overrides.shape = Some(JobPipelineShape::SequentialDecode { writers: 1 });
        setting.run_replying(|event| match event {
            JobEvent::PromptRaised(prompt) => vec![answered(prompt.id, answers.next().unwrap().clone())],
            _ => vec![],
        })
    };
    use JobConflictChoice::{KeepBoth, Overwrite, Skip};

    let ran = run(&[conflict(Overwrite, ThisOne), conflict(KeepBoth, ThisOne), JobPromptAnswer::Dismissed, conflict(Skip, ThisOne)]);
    assert_eq!(ran.tree(), files([("a.txt", "new"), ("b (2).txt", "new"), ("b.txt", "old"), ("c.txt", "old"), ("d.txt", "old")]));
    assert_eq!((ran.counts(), ran.prompts().len()), ((2, 2), 4));

    let ran = run(&[JobPromptAnswer::Dismissed, conflict(KeepBoth, AllOfThisKind)]);
    let tree = ran.tree();
    assert_eq!((ran.counts(), ran.prompts().len(), tree.len()), ((3, 1), 2, 7));
    assert_eq!([&tree["b (2).txt"], &tree["c (2).txt"], &tree["d (2).txt"]], ["new"; 3]);
}

/// Whatever had the name can be gone by the time somebody would be asked: then there is no
/// question, and the entry gets its name.
#[test]
fn nobody_is_asked_about_a_name_that_is_free_again() {
    let archive = ToyArchive::independent().file("a", "new").file("b", "new");
    let setting = Setting::new(&archive).put("a", "old").put("b", "old");
    let out = setting.out();
    let mut open = None;
    let ran = setting.run_replying(|event| match event {
        JobEvent::PromptRaised(prompt) => {
            assert!(open.is_none(), "{prompt:?}");
            let JobPromptQuestion::Conflict { incoming, .. } = &prompt.question else { panic!("{prompt:?}") };
            open = Some((prompt.id, if incoming.label.0 == "a" { "b" } else { "a" }));
            vec![]
        }
        // Both are staged by then, and one waits behind the other's question.
        JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => {
            let (prompt, other) = open.unwrap();
            let _ = std::fs::remove_file(out.join(other));
            vec![answered(prompt, conflict(JobConflictChoice::Overwrite, ThisOne))]
        }
        _ => vec![],
    });
    assert_eq!((ran.tree(), ran.counts()), (files([("a", "new"), ("b", "new")]), (2, 0)));
}

/// 0008 §3: only when what is staged and undecided is too much does the job park.
#[test]
fn at_the_bound_the_job_parks_and_an_answer_sets_it_going() {
    // By entries, then by bytes.
    for (limit, most_staged) in [(JobStagedLimit { bytes: u64::MAX, entries: 5 }, 5 + 4), (JobStagedLimit { bytes: 9, entries: u64::MAX }, 3 + 4)] {
        let archive = (0..100).fold(ToyArchive::independent(), |archive, number| archive.file(format!("f{number}"), "new"));
        let mut setting = (0..100).fold(Setting::new(&archive), |setting, number| setting.put(&format!("f{number}"), "old"));
        setting.tuning.max_staged_uncommitted = limit;
        let staging = setting.out().join(STAGING);
        let (mut open, mut parked, mut done_then) = (JobPromptId(0), false, 0);
        let ran = setting.run_replying(|event| match event {
            JobEvent::PromptRaised(prompt) => {
                open = prompt.id;
                vec![]
            }
            JobEvent::StateChanged(JobState::AwaitingDecision { prompts }) if !parked => {
                parked = true;
                assert_eq!(prompts, &[open]);
                // Those that four workers had begun when it was reached come on top.
                done_then = std::fs::read_dir(&staging).unwrap().count();
                assert!((3..=most_staged).contains(&done_then), "{done_then} are staged");
                vec![answered(open, conflict(JobConflictChoice::Overwrite, AllOfThisKind))]
            }
            _ => vec![],
        });
        assert!(parked, "{:?}", ran.states());
        assert_eq!(ran.counts(), (100, 0));
        let waiting = ran.states().iter().position(|state| matches!(state, JobState::AwaitingDecision { .. })).unwrap();
        assert_eq!(ran.states()[waiting + 1], &JobState::Running);
    }
}

/// A script never hangs on a dialog nobody can see.
#[test]
fn an_unattended_job_asks_nothing_and_says_what_it_skipped() {
    let archive = ToyArchive::independent().file("a", "new").file("b", "new").file("b", "again").locked_file("c", "secret", "sesame").file("d", "new");
    let ran = Setting::new(&archive).put("a", "old").unattended().run();
    assert_eq!(ran.prompts().len(), 0);
    assert_eq!(ran.tree(), files([("a", "old"), ("b", "new"), ("d", "new")]));
    assert_eq!(ran.counts(), (2, 3));
    let skipped: Vec<(&str, bool)> = ran.diagnostics().into_iter().filter_map(|note| match note {
        JobDiagnostic::ConflictSkipped { entry, existing } => Some((entry.decoded.as_str(), !existing.os.to_string_lossy().contains(STAGING))),
        _ => None,
    }).collect();
    assert_eq!(skipped, [("a", true), ("b", true)]);
    assert!(ran.failures()["c"].contains("password"), "{:?}", ran.failures());
}

#[test]
fn a_policy_decides_without_asking_or_remarking() {
    for (policy, expected, counts) in [
        (JobConflictPolicy::Skip, files([("a", "old"), ("b", "1")]), (1, 2)),
        (JobConflictPolicy::Overwrite, files([("a", "new"), ("b", "2")]), (3, 0)),
        (JobConflictPolicy::KeepBoth, files([("a", "old"), ("a (2)", "new"), ("b", "1"), ("b (2)", "2")]), (3, 0)),
    ] {
        let mut setting = Setting::new(&ToyArchive::independent().file("a", "new").file("b", "1").file("b", "2")).put("a", "old");
        setting.request.conflicts = policy;
        let ran = setting.run();
        assert_eq!((ran.tree(), ran.counts(), ran.prompts().len()), (expected, counts, 0), "{policy:?}");
        assert!(!ran.diagnostics().iter().any(|note| matches!(note, JobDiagnostic::ConflictSkipped { .. })), "it was asked for");
    }
}

/// What would only be skipped is not decoded first.
#[test]
fn what_is_known_to_be_skipped_is_not_extracted() {
    let backend = AlteredBackend::new();
    let read = backend.read.clone();
    let mut setting = Setting::new(&ToyArchive::independent().file("a", "x".repeat(1000)).file("b", "12")).put("a", "old").through(backend);
    setting.request.conflicts = JobConflictPolicy::Skip;
    let ran = setting.run();
    assert_eq!((ran.counts(), read.load(Ordering::Relaxed)), ((1, 1), 2));
    let last = ran.last_progress();
    assert_eq!(last.bytes, JobAmount { done: 2, total: JobTotal::Known(2) });
}

/// A file is where the archive has a folder, and the other way round. Neither is ever
/// replaced by the other.
#[test]
fn a_folder_is_not_replaced_by_a_file() {
    let archive = ToyArchive::independent().file("folder", "new").file("file/in-it", "new").file("other", "1");
    let mut setting = Setting::new(&archive).put("folder/kept", "old").put("file", "old");
    setting.request.conflicts = JobConflictPolicy::Overwrite;
    let ran = setting.run();
    assert_eq!(ran.tree(), files([("file", "old"), ("folder/kept", "old"), ("other", "1")]));
    assert_eq!((ran.counts(), ran.failures().len()), ((1, 2), 2));
}

// ---- passwords ---------------------------------------------------------------------

fn password(password: &str, scope: JobPromptScope) -> JobPromptAnswer {
    JobPromptAnswer::Password { password: JobPassword(password.to_owned()), scope }
}

/// "Independent-entry formats defer the affected entries." There are more of them than
/// threads, as above.
#[test]
fn locked_entries_wait_and_the_others_do_not() {
    let locked = (0..10).fold(ToyArchive::independent(), |archive, number| archive.locked_file(format!("locked{number}"), "found", "sesame"));
    let archive = (0..50).fold(locked, |archive, number| archive.file(format!("f{number}"), "open"));
    let setting = Setting::new(&archive);
    let out = setting.out();
    let mut open = None;
    let ran = setting.run_replying(|event| match event {
        JobEvent::PromptRaised(prompt) => {
            let JobPromptQuestion::Password { for_entry: Some(entry), attempt } = &prompt.question else { panic!("{prompt:?}") };
            assert!(entry.0.starts_with("locked"));
            if *attempt == 1 {
                open = Some(prompt.id);
                return vec![];
            }
            assert_eq!(*attempt, 2, "so that it can be said that the first was wrong");
            vec![answered(prompt.id, password("sesame", AllOfThisKind))]
        }
        JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => match open.take() {
            Some(open) => {
                assert_eq!(tree(&out).keys().filter(|name| name.starts_with('f')).count(), 50, "all that is not locked is there");
                vec![answered(open, password("wrong", AllOfThisKind))]
            }
            None => vec![],
        },
        _ => vec![],
    });
    assert_eq!((ran.counts(), ran.prompts().len()), ((60, 0), 2));
    assert_eq!(ran.tree().values().filter(|contents| *contents == "found").count(), 10);
}

#[test]
fn entries_can_have_a_password_each() {
    for fill in [ToyArchive::independent, ToyArchive::sequential] {
        let archive = (0..6).fold(fill(), |archive, number| archive.locked_file(format!("f{number}"), "x", ["odd", "even"][number % 2]));
        for scope in [ThisOne, AllOfThisKind] {
            let ran = Setting::new(&archive).run_replying(|event| {
                let JobEvent::PromptRaised(prompt) = event else { return vec![] };
                let JobPromptQuestion::Password { for_entry: Some(entry), .. } = &prompt.question else { panic!("{prompt:?}") };
                let number: usize = entry.0[1..].parse().unwrap();
                vec![answered(prompt.id, password(["odd", "even"][number % 2], scope))]
            });
            assert_eq!(ran.counts(), (6, 0));
        }
    }
}

/// There is no other way to say "I do not know it", and an archive may hold a million.
#[test]
fn a_password_that_is_not_given_is_asked_for_once() {
    for fill in [ToyArchive::independent, ToyArchive::sequential] {
        let archive = (0..20).fold(fill().file("open", "1"), |archive, number| archive.locked_file(format!("f{number}"), "x", "sesame"));
        let ran = Setting::new(&archive).run_replying(always(JobPromptAnswer::Dismissed));
        assert_eq!((ran.counts(), ran.prompts().len(), ran.failures().len()), ((1, 20), 1, 20));
        assert_eq!(ran.tree(), files([("open", "1")]));
    }
}

/// One that is given for all is not asked for again, also where entries come by once.
#[test]
fn a_password_for_all_is_asked_for_once() {
    for fill in [ToyArchive::independent, ToyArchive::sequential] {
        let archive = (0..20).fold(fill(), |archive, number| archive.locked_file(format!("f{number}"), "x", "sesame"));
        let ran = Setting::new(&archive).run_replying(always(password("sesame", AllOfThisKind)));
        assert_eq!((ran.counts(), ran.prompts().len()), ((20, 0), 1));
    }
}

// ---- entries that failed ---------------------------------------------------------------

/// A disk that is full until `is_full` says otherwise.
fn on_a_full_disk(setting: Setting, is_full: Arc<AtomicBool>, tried: Arc<AtomicU32>) -> Setting {
    setting.places(|places| {
        places.interfering(move |what, _, path, _| {
            if what != "create" || !path.to_string_lossy().contains("big") {
                return None;
            }
            tried.fetch_add(1, Ordering::Relaxed);
            let site = JobSyscallSite { call: JobSyscall::Open, path: wire(path) };
            is_full.load(Ordering::Relaxed).then(|| Err(DestinationError::Failed(ArchiveError::Io { site, error: "No space left on device".to_owned() })))
        })
    })
}

#[test]
fn an_entry_that_the_disk_refused_can_be_tried_again() {
    let archive = (0..20).fold(ToyArchive::independent().file("big1", "1").file("big2", "2"), |archive, number| archive.file(format!("f{number}"), "x"));
    let (is_full, tried) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicU32::new(0)));
    let ran = on_a_full_disk(Setting::new(&archive), is_full.clone(), tried.clone()).run_replying(|event| {
        let JobEvent::PromptRaised(prompt) = event else { return vec![] };
        let JobPromptQuestion::EntryFailed { entry, error } = &prompt.question else { panic!("{prompt:?}") };
        assert!(entry.0.starts_with("big") && error.what.contains("No space left"), "{prompt:?}");
        assert_eq!(error.to.as_ref(), Some(entry));
        // The person makes room, and says so for all.
        is_full.store(false, Ordering::Relaxed);
        vec![answered(prompt.id, JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Retry, scope: AllOfThisKind })]
    });
    assert_eq!((ran.counts(), ran.prompts().len()), ((22, 0), 1));
    assert_eq!(ran.tree()["big2"], "2");
}

/// A standing answer must not become a loop.
#[test]
fn trying_again_without_being_asked_is_done_once() {
    let archive = ToyArchive::independent().file("big1", "1").file("big2", "2").file("small", "3");
    let tried = Arc::new(AtomicU32::new(0));
    let mut answers = 0;
    let ran = on_a_full_disk(Setting::new(&archive), Arc::new(AtomicBool::new(true)), tried.clone()).run_replying(|event| {
        let JobEvent::PromptRaised(prompt) = event else { return vec![] };
        answers += 1;
        let choice = if answers == 1 { JobEntryFailedChoice::Retry } else { JobEntryFailedChoice::Skip };
        vec![answered(prompt.id, JobPromptAnswer::EntryFailed { choice, scope: AllOfThisKind })]
    });
    assert_eq!((ran.counts(), ran.prompts().len()), ((1, 2), 2));
    assert!((3..=4).contains(&tried.load(Ordering::Relaxed)), "{tried:?}");
    assert_eq!(ran.failures().len(), 2);
}

/// Damage stays, so there is nothing to ask.
#[test]
fn a_damaged_entry_is_reported_and_not_asked_about() {
    let archive = ToyArchive::independent().file("bad", "12345").file("good", "1");
    let mut bytes = archive.to_bytes();
    let at = bytes.windows(5).position(|five| five == b"12345").unwrap();
    bytes[at] = b'x';
    let setting = Setting::new(&archive);
    std::fs::write(setting.scratch.0.join("archive.toy"), &bytes).unwrap();
    let ran = setting.run();
    assert_eq!((ran.counts(), ran.prompts().len()), ((1, 1), 0));
    assert_eq!(ran.tree(), files([("good", "1")]));
    assert!(ran.failures()["bad"].contains("damaged"), "{:?}", ran.failures());
}

/// Failures that wait for an answer are bounded as well, or a full disk would have the
/// whole archive opened entry by entry, for nothing.
#[test]
fn a_disk_that_refuses_everything_stops_the_job_from_trying() {
    let archive = (0..3000).fold(ToyArchive::independent(), |archive, number| archive.file(format!("big{number}"), "x"));
    let tried = Arc::new(AtomicU32::new(0));
    let mut then = 0;
    let ran = on_a_full_disk(Setting::new(&archive), Arc::new(AtomicBool::new(true)), tried.clone()).run_replying(|event| match event {
        JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => {
            then = tried.load(Ordering::Relaxed);
            vec![JobCommand::Cancel]
        }
        _ => vec![],
    });
    assert!((1000..1010).contains(&then), "{then}");
    assert!(matches!(&ran.outcome, JobOutcome::Cancelled { abandoned, debris, .. } if abandoned.is_empty() && debris.is_empty()), "{:?}", ran.outcome);
    assert!(ran.took < Duration::from_secs(60));
}
