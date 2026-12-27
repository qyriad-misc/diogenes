//! How much a job says that it will make, and what it asks before it begins (0036 sections 1 to 4).

use std::collections::BTreeSet;

use diogenes_archive::testing::ToyArchive;
use diogenes_archive_model::{ArchiveReported, EntryKind};
use diogenes_job_model::{JobAmount, JobCommand, JobDoubt, JobOutcome, JobPromptAnswer, JobPromptQuestion, JobTotal, JobUnlistedFolderLimit};
use diogenes_job_proto::{JobMakes, JobRoomPolicy};

use super::super::*;
use super::support::*;
use crate::DestinationNamingRules;

/// So that a few folders are many.
const FEW: JobUnlistedFolderLimit = JobUnlistedFolderLimit::AtMost { always: 3, for_each_entry: 1 };

fn limited_to(limit: JobUnlistedFolderLimit, archive: &ToyArchive) -> Setting {
    let mut setting = Setting::new(archive);
    setting.tuning.unlisted_folders = limit;
    setting
}

fn with_room_for(archive: &ToyArchive, free_files: Option<u64>, free_bytes: Option<u64>) -> Setting {
    Setting::new(archive).places(|mut places| {
        (places.facts.free_files, places.facts.free_bytes) = (free_files, free_bytes);
        places
    })
}

fn doubts(ran: &Ran) -> Vec<JobDoubt> {
    ran.prompts().iter().filter_map(|prompt| if let JobPromptQuestion::GoAhead { doubt } = &prompt.question { Some(*doubt) } else { None }).collect()
}

#[track_caller]
fn error(ran: &Ran) -> &JobError {
    match (&ran.outcome, &ran.archive.error) {
        // No finished work is thrown away, since there is none.
        (JobOutcome::Failed { committed, debris, .. }, Some(error)) => {
            assert_eq!((committed, &debris[..]), (&JobCommitReport::default(), &[][..]), "{:?}", ran.diagnostics());
            error
        }
        other => panic!("{other:?}"),
    }
}

fn may_not_fit(ran: &Ran) -> usize {
    ran.diagnostics().iter().filter(|diagnostic| matches!(diagnostic, JobDiagnostic::MayNotFit { .. })).count()
}

// ---- the count ------------------------------------------------------------------------------

/// Against the plainest way to count: a set of every folder's whole name.
#[test]
fn every_folder_is_counted_once_however_the_disk_tells_names_apart() {
    // Names that share beginnings, differ by case, by normalisation and by what a sort puts between
    // them, and folders listed before, after and twice.
    let parts = ["a", "A", "a!", "a-b", "b", "é", "e\u{301}", "É"];
    let mut state = 7u64;
    let mut next = |below: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % below
    };
    for rules in [DestinationNamingRules::UNIX, DestinationNamingRules::WINDOWS, DestinationNamingRules::MACOS] {
        let same = |name: &str| match rules {
            DestinationNamingRules::UNIX => name.to_owned(),
            DestinationNamingRules::WINDOWS => name.to_uppercase(),
            _ => name.replace("e\u{301}", "é").to_lowercase().replace("e\u{301}", "é"),
        };
        for _ in 0..40 {
            let (mut archive, mut folders, mut listed, mut entries) = (ToyArchive::independent().folder("./"), BTreeSet::new(), BTreeSet::new(), 1);
            for number in 0..next(30) {
                let way: Vec<&str> = (0..next(5)).map(|_| parts[next(parts.len())]).collect();
                let above = |depth: usize| same(&way[..depth].join("/"));
                folders.extend((1..=way.len()).map(above));
                entries += 1;
                if next(3) == 0 && !way.is_empty() {
                    listed.insert(above(way.len()));
                    archive = archive.folder(format!("{}/", way.join("/")));
                } else {
                    archive = archive.file([&way[..], &[&format!("file{number}")]].concat().join("/"), "x");
                }
            }
            let setting = Setting::new(&archive).places(|mut places| {
                places.facts.naming = rules;
                places
            });
            // The count is all that this is about.
            let ran = setting.run_replying(|event| if let JobEvent::Planned { .. } = event { vec![JobCommand::Cancel] } else { vec![] });
            let makes = ran.makes().unwrap();
            assert_eq!((makes.entries, makes.folders, makes.unlisted_folders), (entries, folders.len() as u64, (folders.len() - listed.len()) as u64), "{rules:?}: {folders:?}, {listed:?}");
        }
    }
}

/// What the job says beforehand is what is there afterwards.
#[test]
fn what_is_said_beforehand_is_made() {
    let archive = ToyArchive::independent().file("d/e/a", "1234").folder("d/empty/").file("d/f/b", "5").file("c", "").file("d/f/b", "again");
    for conflicts in [JobConflictPolicy::Skip, JobConflictPolicy::Overwrite, JobConflictPolicy::KeepBoth] {
        let mut setting = Setting::new(&archive);
        setting.request.conflicts = conflicts;
        let ran = setting.run_for_real();
        let (files, bytes) = if conflicts == JobConflictPolicy::KeepBoth { (4, 10) } else { (3, 5) };
        assert_eq!(ran.makes(), Some(JobMakes { entries: 5, files, folders: 4, unlisted_folders: 3, bytes: Some(bytes) }), "{conflicts:?}");
        assert_eq!(ran.tree().keys().filter(|name| !name.ends_with('/')).count() as u64, files);
        assert_eq!(ran.report().folders, 4);
        assert_eq!(ran.last_progress().folders, JobAmount { done: 4, total: JobTotal::Known(4) });
    }
}

/// One whose name leads out of the destination is an entry that the job is about, and makes nothing.
#[test]
fn what_is_refused_is_counted_among_the_entries_and_makes_nothing() {
    for (archive, folders) in [(ToyArchive::independent(), Some(2)), (ToyArchive::sequential(), None)] {
        let archive = archive.file("../out/of/here", "x").file("a/b/c", "x");
        // Two of them, for two entries.
        let ran = limited_to(JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: 1 }, &archive).unattended().run();
        assert_eq!(ran.counts(), (1, 1), "{folders:?}");
        assert_eq!(ran.makes().map(|makes| (makes.entries, makes.files, makes.folders)), folders.map(|folders| (2, 1, folders)));
    }
}

/// A second name for a file takes no room, and a link to anything does.
#[test]
fn a_hard_link_is_no_file_of_its_own() {
    let archive = ToyArchive::independent().file("a", "1234").link("soft", "a").link("hard", "a");
    let mut setting = Setting::new(&archive).through(AlteredBackend::altering(|record| {
        if record.metadata.path.decoded == "hard" {
            let ArchiveReported::Reported(EntryKind::Symlink { target }) = record.metadata.kind.clone() else { panic!("{record:?}") };
            record.metadata.kind = ArchiveReported::Reported(EntryKind::Hardlink { target });
        }
    }));
    setting = setting.places(|mut places| {
        places.facts.free_files = Some(2);
        places
    });
    let ran = setting.unattended().run();
    assert_eq!(ran.makes(), Some(JobMakes { entries: 3, files: 2, folders: 0, unlisted_folders: 0, bytes: Some(4) }));
    assert_eq!(ran.counts(), (3, 0), "two files are what there is room for");
}

/// An entry of which nobody knows the size, and sizes that add up to more than there are numbers.
#[test]
fn a_sum_that_is_not_known_is_not_compared() {
    let archive = ToyArchive::independent().file("a", "1").file("b", "2");
    for size in [ArchiveReported::NotStored, ArchiveReported::Reported(u64::MAX)] {
        let backend = AlteredBackend::altering(move |record| record.metadata.size = size);
        let ran = with_room_for(&archive, None, Some(1)).through(backend).run_replying(|event| if let JobEvent::Planned { .. } = event { vec![JobCommand::Cancel] } else { vec![] });
        assert_eq!((ran.makes().unwrap().bytes, doubts(&ran).len()), (None, 0), "{size:?}");
    }
}

#[test]
fn an_archive_without_an_index_and_a_test_say_nothing_beforehand() {
    let ran = limited_to(FEW, &ToyArchive::sequential().file("a/b/c", "x")).run_for_real();
    assert_eq!((ran.makes(), ran.report().folders), (None, 2));
    let totals: BTreeSet<_> = ran.events().filter_map(|event| if let JobEvent::Progress(progress) = event { Some(format!("{:?}", progress.folders.total)) } else { None }).collect();
    assert!(totals.iter().all(|total| ["Unknown", "Known(2)", "Known(0)"].contains(&&**total)), "{totals:?}");

    let deep = ToyArchive::independent().file("a/b/c/d/e/f", "x");
    let ran = limited_to(FEW, &deep).test(|_| vec![]);
    assert_eq!((ran.makes(), doubts(&ran)), (None, vec![]));
    assert_eq!(ran.last_progress().folders, JobAmount { done: 0, total: JobTotal::Known(0) });
}

/// What was made and taken back, or never had its place, is not there.
#[test]
fn the_report_has_the_folders_that_are_there() {
    // The first is left out, and with it the two that were on the way to it.
    let archive = ToyArchive::independent().locked_file("top/a/b/locked", "x", "secret").file("top/c/d", "x").folder("top/empty/");
    let ran = Setting::new(&archive).unattended().run_for_real();
    assert_eq!((ran.plan().commit, ran.report().folders), (JobCommitUnit::StagedRoot, 3), "{:?}", ran.tree());
    let ran = Setting::new(&archive).put("top/mine", "mine").unattended().run_for_real();
    assert_eq!((ran.plan().commit, ran.report().folders), (JobCommitUnit::PerFile, 2), "`top` is somebody's: {:?}", ran.tree());

    // Stopped with one file at its place, and a folder that nothing came into.
    let archive = ToyArchive::independent().file("c/d", "new").file("taken", "new").folder("empty/");
    let ran = Setting::new(&archive).put("taken", "old").run_for_real_replying(|event| match event {
        JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => vec![JobCommand::Cancel],
        _ => vec![],
    });
    let JobOutcome::Cancelled { committed, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    assert_eq!((committed.folders, ran.tree()), (1, files([("c/d", "new"), ("taken", "old")])));
}

// ---- folders ----------------------------------------------------------------------------------

/// A hundred ways of a hundred folders are as many as may be; one folder more is not (0036, test 2).
/// To the default's own numbers, and without making them: there is room for none.
#[test]
fn ten_thousand_folders_for_a_few_entries_are_allowed_and_one_more_is_not() {
    let archive = |extra: &str| (0..100).fold(ToyArchive::independent().file(format!("{extra}f"), ""), |archive, way| archive.file(format!("{way}/{}f", "d/".repeat(99)), ""));
    let mut asked = Vec::new();
    for extra in ["", "one/"] {
        let ran = with_room_for(&archive(extra), Some(1), None).run_replying(|event| if let JobEvent::PromptRaised(_) = event { vec![JobCommand::Cancel] } else { vec![] });
        asked.push(doubts(&ran)[0]);
    }
    assert!(matches!(asked[0], JobDoubt::NotEnoughRoom { files: 101, folders: 10_000, .. }), "{asked:?}");
    assert_eq!(asked[1], JobDoubt::ManyUnlistedFolders { entries: 101, folders: 10_001, is_all: true });
}

/// Many entries for each folder are what an honest archive has, whatever its size.
#[test]
fn a_tree_with_more_files_than_folders_is_never_asked_about() {
    let archive = (0..9_000).fold(ToyArchive::independent(), |archive, folder| (0..3).fold(archive, |archive, file| archive.file(format!("{folder}/{file}"), "")));
    let stop = |event: &JobEvent| if let JobEvent::Planned { .. } = event { vec![JobCommand::Cancel] } else { vec![] };
    let ran = Setting::new(&archive).run_replying(stop);
    assert_eq!((ran.makes().unwrap().unlisted_folders, doubts(&ran)), (9_000, vec![]));
}

const DEEP: [&str; 2] = ["a/b/c/d/e/f", "g"];

fn deep(kind: fn() -> ToyArchive) -> ToyArchive {
    kind().file(DEEP[0], "deep").file(DEEP[1], "flat")
}

#[test]
fn nothing_is_there_when_somebody_is_asked_and_only_yes_makes_it() {
    for answer in [Some(JobPromptAnswer::GoAhead), Some(JobPromptAnswer::Dismissed), None] {
        let setting = limited_to(FEW, &deep(ToyArchive::independent));
        let (out, archive) = (setting.out(), setting.request.archive.clone());
        let ran = setting.run_for_real_replying(|event| match event {
            // It says that it waits, and for this.
            JobEvent::StateChanged(JobState::AwaitingDecision { prompts }) => {
                assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "not even the staging");
                vec![answer.clone().map_or(JobCommand::Cancel, |answer| answered(prompts[0], answer))]
            }
            _ => vec![],
        });
        assert_eq!(doubts(&ran), [JobDoubt::ManyUnlistedFolders { entries: 2, folders: 5, is_all: true }], "once");
        match answer {
            Some(JobPromptAnswer::GoAhead) => assert_eq!((ran.counts(), ran.tree().len()), ((2, 0), 2)),
            Some(_) => assert_eq!(*error(&ran), JobError::MakesTooManyFolders { archive, entries: 2, folders: 5, is_all: true }),
            None => assert!(matches!(&ran.outcome, JobOutcome::Cancelled { committed, .. } if *committed == JobCommitReport::default()), "{:?}", ran.outcome),
        }
        if answer != Some(JobPromptAnswer::GoAhead) {
            assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
        }
    }
}

#[test]
fn a_job_that_nobody_sees_is_refused_and_runs_if_its_caller_knows_better() {
    let setting = limited_to(FEW, &deep(ToyArchive::independent)).unattended();
    let archive = setting.request.archive.clone();
    let ran = setting.run_for_real();
    assert_eq!(*error(&ran), JobError::MakesTooManyFolders { archive, entries: 2, folders: 5, is_all: true });
    assert_eq!((ran.prompts().len(), ran.tree().len()), (0, 0));

    let ran = limited_to(JobUnlistedFolderLimit::Unlimited, &deep(ToyArchive::independent)).unattended().run_for_real();
    assert_eq!(ran.counts(), (2, 0));
}

/// Only what somebody wants of the archive is counted.
#[test]
fn a_part_of_an_archive_is_judged_by_itself() {
    let archive = (0..4).fold(ToyArchive::independent(), |archive, number| archive.file(format!("{number}/a/f"), "x"));
    let all = limited_to(FEW, &archive).unattended().run();
    assert!(matches!(error(&all), JobError::MakesTooManyFolders { entries: 4, folders: 8, .. }));
    let mut setting = limited_to(FEW, &archive).unattended();
    let one = || diogenes_archive_model::EntryPredicate { globs: vec!["2/**".to_owned()] };
    setting.request.selection = EntrySelection::Predicate(one());
    let ran = setting.run();
    assert_eq!((ran.counts(), ran.makes().unwrap()), ((1, 0), JobMakes { entries: 1, files: 1, folders: 2, unlisted_folders: 2, bytes: Some(1) }));
}

/// Without an index it is asked before the folder that is one too many, and only once.
#[test]
fn folders_that_come_by_are_counted_as_they_come() {
    // Three for the first two; then `a/b/c` is listed after all and makes room for one.
    let archive = || ToyArchive::sequential().file("a/b/c/1", "x").file("a/b/c/2", "x").folder("a/b/c/").file("a/d/3", "x");
    let last = |archive: ToyArchive| archive.file("e/f/g/4", "x").file("h/i/j/k/l/m/5", "x");
    let ran = limited_to(FEW, &archive()).unattended().run_for_real();
    assert_eq!(ran.counts(), (4, 0), "three that nobody listed");
    let three = JobUnlistedFolderLimit::AtMost { always: 3, for_each_entry: 0 };
    assert_eq!(limited_to(three, &archive()).unattended().run_for_real().counts(), (4, 0), "`a/d` takes the place of the one that was listed after all");

    // The fifth entry may have five of them, and has six.
    let setting = limited_to(FEW, &last(archive())).unattended();
    let path = setting.request.archive.clone();
    let ran = setting.run_for_real();
    let (JobOutcome::Failed { committed, .. }, Some(error)) = (&ran.outcome, &ran.archive.error) else { panic!("{:?}", ran.outcome) };
    assert_eq!(*error, JobError::MakesTooManyFolders { archive: path, entries: 5, folders: 5, is_all: false });
    assert!(ran.tree().keys().all(|name| name.starts_with("a/")), "no folder of the last is left: {:?}", ran.tree());
    // Which files were done by then is a matter of the threads, and either of the two in the listed folder has it count.
    let is_listed_there = ran.tree().keys().any(|name| name.starts_with("a/b/c/"));
    assert_eq!(committed.entries as usize, ran.tree().len() + usize::from(is_listed_there), "what it had done is there, and the folder that is listed: {:?}", ran.tree());

    let ran = limited_to(FEW, &last(archive())).run_for_real_replying(always(JobPromptAnswer::GoAhead));
    assert_eq!(doubts(&ran), [JobDoubt::ManyUnlistedFolders { entries: 5, folders: 5, is_all: false }]);
    assert_eq!((ran.counts(), ran.report().folders), ((6, 0), 13));

    let ran = limited_to(FEW, &last(archive())).run_for_real_replying(|event| if let JobEvent::PromptRaised(_) = event { vec![JobCommand::Cancel] } else { vec![] });
    assert!(matches!(ran.outcome, JobOutcome::Cancelled { .. }), "{:?}", ran.outcome);
}

/// `Docs/` and `docs/` are one folder there, and an archive that spells it in many ways makes one.
#[test]
fn folders_that_are_one_for_the_disk_count_once_as_they_come() {
    let archive = ["dir", "Dir", "dIr", "diR", "DIR", "DIr"].iter().enumerate().fold(ToyArchive::sequential(), |archive, (number, dir)| archive.file(format!("{dir}/{number}"), "x"));
    let none = JobUnlistedFolderLimit::AtMost { always: 1, for_each_entry: 0 };
    let ran = limited_to(none, &archive).with_names_as_on_windows().unattended().run();
    assert_eq!(ran.counts(), (6, 0));
    let ran = limited_to(none, &archive).unattended().run();
    assert!(matches!(ran.archive.error, Some(JobError::MakesTooManyFolders { entries: 2, folders: 1, is_all: false, .. })), "{:?}", ran.outcome);
}

// ---- room --------------------------------------------------------------------------------------

/// Four things and five bytes.
fn small() -> ToyArchive {
    ToyArchive::independent().file("d/a", "123").file("b", "45").folder("d/")
}

#[test]
fn what_does_not_fit_is_asked_about_and_refused() {
    for (free_files, free_bytes, fits) in [
        (Some(3), Some(5), true),
        (Some(2), Some(5), false),
        (Some(3), Some(4), false),
        (Some(0), None, false),
        (None, Some(0), false),
        (None, None, true),
    ] {
        let setting = with_room_for(&small(), free_files, free_bytes).unattended();
        let destination = wire(&setting.out());
        let ran = setting.run();
        let makes = JobMakes { entries: 3, files: 2, folders: 1, unlisted_folders: 0, bytes: Some(5) };
        assert_eq!(ran.makes(), Some(makes));
        if fits {
            assert_eq!((ran.counts(), may_not_fit(&ran)), ((3, 0), 0), "{free_files:?}, {free_bytes:?}");
        } else {
            assert_eq!(*error(&ran), JobError::NotEnoughRoom { destination, makes, free_files, free_bytes });
            assert!(ran.tree().is_empty());
        }

        let ran = with_room_for(&small(), free_files, free_bytes).run_replying(always(JobPromptAnswer::GoAhead));
        let doubt = JobDoubt::NotEnoughRoom { files: 2, folders: 1, bytes: Some(5), free_files, free_bytes };
        assert_eq!((doubts(&ran), ran.counts()), (if fits { vec![] } else { vec![doubt] }, (3, 0)));
    }
}

/// An extraction that is repeated and skips what is there needs no room.
#[test]
fn where_something_of_it_may_be_there_already_it_is_only_said() {
    let ran = with_room_for(&small(), Some(0), Some(0)).put("d/a", "old").unattended().run();
    assert_eq!((may_not_fit(&ran), ran.counts()), (1, (2, 1)));
    // As the disk has the name.
    let ran = with_room_for(&small(), Some(0), Some(0)).put("D/x", "old").with_names_as_on_windows().unattended().run();
    assert_eq!((may_not_fit(&ran), ran.counts()), (1, (3, 0)));
    // Something else is there.
    let ran = with_room_for(&small(), Some(0), Some(0)).put("e", "old").unattended().run();
    assert!(matches!(error(&ran), JobError::NotEnoughRoom { .. }));
    // As many as are looked for, and one more, after which nobody knows.
    for (names, is_refused) in [(1000, true), (1001, false)] {
        let archive = (0..names).fold(ToyArchive::independent(), |archive, number| archive.file(number.to_string(), ""));
        let ran = with_room_for(&archive, Some(0), None).unattended().run();
        assert_eq!((matches!(ran.outcome, JobOutcome::Failed { .. }), may_not_fit(&ran)), (is_refused, usize::from(!is_refused)), "{names}");
    }
    // Somebody knows better.
    let mut setting = with_room_for(&small(), Some(0), Some(0)).unattended();
    setting.tuning.room = JobRoomPolicy::TakeWhatThereIs;
    let ran = setting.run();
    assert_eq!((may_not_fit(&ran), ran.counts()), (1, (3, 0)));
}

/// Both at once: folders first, then room, each once (0036 §4).
#[test]
fn one_question_comes_after_the_other() {
    let ask = |answers: [JobPromptAnswer; 2]| {
        let mut setting = with_room_for(&deep(ToyArchive::independent), Some(1), None);
        setting.tuning.unlisted_folders = FEW;
        let mut answers = answers.into_iter();
        setting.run_replying(move |event| if let JobEvent::PromptRaised(prompt) = event { vec![answered(prompt.id, answers.next().unwrap())] } else { vec![] })
    };
    let ran = ask([JobPromptAnswer::GoAhead, JobPromptAnswer::GoAhead]);
    assert!(matches!(doubts(&ran)[..], [JobDoubt::ManyUnlistedFolders { .. }, JobDoubt::NotEnoughRoom { .. }]), "{:?}", doubts(&ran));
    assert_eq!(ran.counts(), (2, 0));
    assert!(matches!(error(&ask([JobPromptAnswer::GoAhead, JobPromptAnswer::Dismissed])), JobError::NotEnoughRoom { .. }));
    // An answer to another question is none.
    let of_another = JobPromptAnswer::Conflict { choice: JobConflictChoice::Overwrite, scope: diogenes_job_model::JobPromptScope::AllOfThisKind };
    assert!(matches!(error(&ask([of_another, JobPromptAnswer::GoAhead])), JobError::MakesTooManyFolders { .. }));
}

/// Yes is an answer to the question, and no promise: the disk fills all the same, and that is dealt
/// with entry by entry.
#[test]
fn a_disk_that_fills_after_all_leaves_what_fitted() {
    let archive = (0..20).fold(ToyArchive::independent(), |archive, number| archive.file(format!("{number:02}"), "x"));
    let setting = with_room_for(&archive, Some(5), None).places(|places| {
        places.interfering(|what, _, path, _| {
            let is_late = path.file_name().unwrap().to_str().unwrap().parse::<u32>().is_ok_and(|number| number >= 5);
            (what == "create" && is_late).then(|| Err(DestinationError::Failed(ArchiveError::io(JobSyscallSite { call: JobSyscall::Open, path: wire(path) }, &io::Error::from(io::ErrorKind::StorageFull)))))
        })
    });
    let skips = JobPromptAnswer::EntryFailed { choice: diogenes_job_model::JobEntryFailedChoice::Skip, scope: diogenes_job_model::JobPromptScope::AllOfThisKind };
    let ran = setting.run_replying(move |event| match event {
        JobEvent::PromptRaised(prompt) => vec![answered(prompt.id, if matches!(prompt.question, JobPromptQuestion::GoAhead { .. }) { JobPromptAnswer::GoAhead } else { skips.clone() })],
        _ => vec![],
    });
    assert_eq!((ran.counts(), ran.tree().len(), doubts(&ran).len()), ((5, 15), 5, 1));
}
