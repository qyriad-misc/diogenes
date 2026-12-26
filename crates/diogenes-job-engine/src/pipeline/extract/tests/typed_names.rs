//! Names that somebody types because another is taken (0028 item 6): used exactly as typed or
//! refused, by each way that a file gets to its name.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use diogenes_archive::testing::ToyArchive;
use diogenes_job_model::JobPromptScope::{AllOfThisKind, ThisOne};
use diogenes_job_model::{JobCommand, JobFileFacts, JobPromptAnswer, JobPromptQuestion, JobPromptScope, JobRefusedName, JobTypedName};

use super::super::*;
use super::support::*;
use super::writing::with_hard_links;
use crate::DestinationNamingRules;
use JobConflictChoice::{KeepBoth, Overwrite, Skip};

fn typed(name: &str) -> JobPromptAnswer {
    JobPromptAnswer::KeepBothAs { name: JobTypedName(name.to_owned()) }
}

fn conflict(choice: JobConflictChoice, scope: JobPromptScope) -> JobPromptAnswer {
    JobPromptAnswer::Conflict { choice, scope }
}

/// A question as somebody sees it: which entry, which file has the name and what is in that, and
/// what they typed last.
#[derive(Debug, PartialEq, Eq)]
struct Asked {
    incoming: String,
    existing: String,
    size: Option<u64>,
    refused: Option<JobRefusedName>,
}

impl Asked {
    fn of(question: &JobPromptQuestion) -> Self {
        let JobPromptQuestion::Conflict { existing: JobFileFacts { label, size, .. }, incoming, refused } = question else { panic!("{question:?}") };
        let shown = |label: &diogenes_job_model::JobItemLabel| label.0.replace('\\', "/");
        Self { incoming: shown(&incoming.label), existing: shown(label), size: *size, refused: refused.clone() }
    }

    fn about(incoming: &str, existing: &str, size: u64) -> Self {
        Self { incoming: incoming.to_owned(), existing: existing.to_owned(), size: Some(size), refused: None }
    }
}

/// These answers, one for each question.
fn one_by_one(answers: &[JobPromptAnswer]) -> impl FnMut(&JobEvent) -> Vec<JobCommand> {
    let mut answers = answers.to_vec().into_iter();
    move |event| match event {
        JobEvent::PromptRaised(prompt) => {
            let next = answers.next().unwrap_or_else(|| panic!("nobody was to be asked this: {prompt:?}"));
            vec![answered(prompt.id, next)]
        }
        _ => vec![],
    }
}

fn asked(ran: &Ran) -> Vec<Asked> {
    ran.prompts().into_iter().map(|prompt| Asked::of(&prompt.question)).collect()
}

/// Every way to a name: committed out of staging, or written where it belongs; of an archive
/// with an index, whose entries can be had again, and of one that comes by once.
fn by_every_route(fill: impl Fn(ToyArchive) -> ToyArchive, check: impl Fn(Setting, &str)) {
    for (archive, order) in [(ToyArchive::independent(), "indexed"), (ToyArchive::sequential(), "in order")] {
        for commit in [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort] {
            let mut setting = Setting::new(&fill(archive.clone()));
            setting.request.plan_overrides.commit = Some(commit);
            check(setting, &format!("{order}, {commit:?}"));
        }
    }
}

/// How each entry that is not called what the archive calls it is said to be called.
fn renamed(ran: &Ran) -> Vec<(String, String)> {
    let name = |note: &JobDiagnostic| match note {
        JobDiagnostic::DestinationNameChanged { entry, name, .. } => Some((entry.decoded.clone(), name.to_string_lossy().replace('\\', "/"))),
        _ => None,
    };
    ran.diagnostics().into_iter().filter_map(name).collect()
}

/// 0028 item 6.2. Not one of them is repaired into something else, skipped, or let out of the
/// folder.
#[test]
fn a_name_that_cannot_be_is_asked_about_again_with_its_reason() {
    let too_long = "x".repeat(300);
    let refused = ["", ".", "..", "../b.txt", "/b.txt", "c/b.txt", "c\\b.txt", "nul.txt", "b.", "b:s", &too_long];
    by_every_route(
        |archive| archive.file("d/a.txt", "new").file("z", "new"),
        |setting, route| {
            let setting = setting.put("d/a.txt", "old").places(|mut places| {
                places.facts.naming = DestinationNamingRules::WINDOWS;
                places
            });
            let answers: Vec<_> = refused.iter().map(|name| typed(name)).chain([typed("b.txt")]).collect();
            let ran = setting.run_replying(one_by_one(&answers));

            let asked = asked(&ran);
            assert_eq!(asked.len(), refused.len() + 1, "{route}");
            for (number, asked) in asked.into_iter().enumerate() {
                let why = asked.refused.clone();
                assert_eq!(Asked { refused: None, ..asked }, Asked::about("d/a.txt", "d/a.txt", 3), "{route}: the same question");
                assert_eq!(why.as_ref().map(|why| why.typed.0.as_str()), number.checked_sub(1).map(|before| refused[before]), "{route}");
                assert!(why.is_none_or(|why| why.because.remedy.is_some()));
            }
            assert_eq!(ran.tree(), files([("d/a.txt", "old"), ("d/b.txt", "new"), ("z", "new")]), "{route}");
            assert_eq!(ran.counts(), (2, 0), "{route}");
            assert_eq!(renamed(&ran), [("d/a.txt".to_owned(), "d/b.txt".to_owned())], "{route}");
        },
    );
}

/// The same name is one at a destination that has other rules.
#[cfg(unix)]
#[test]
fn what_can_be_a_name_is_the_destinations_to_say() {
    let ran = Setting::new(&ToyArchive::independent().file("a", "new")).put("a", "old").run_replying(one_by_one(&[typed("nul.txt")]));
    assert_eq!(ran.tree(), files([("a", "old"), ("nul.txt", "new")]));
}

/// 0028 item 6.4: then the question is about that name, and what is answered is about that file.
#[test]
fn a_typed_name_that_is_taken_is_asked_about_itself() {
    let cases = [
        // "Replace" replaces the file of the new name, and not the first's.
        (vec![conflict(Overwrite, ThisOne)], files([("a", "old"), ("b", "new"), ("c", "old c")]), (1, 0)),
        (vec![conflict(Skip, ThisOne)], files([("a", "old"), ("b", "old b"), ("c", "old c")]), (0, 1)),
        // Numbered from it.
        (vec![conflict(KeepBoth, ThisOne)], files([("a", "old"), ("b", "old b"), ("b (2)", "new"), ("c", "old c")]), (1, 0)),
        (vec![typed("c"), conflict(Overwrite, ThisOne)], files([("a", "old"), ("b", "old b"), ("c", "new")]), (1, 0)),
        // One that cannot be leaves the question where it was.
        (vec![typed("x/y"), conflict(Overwrite, ThisOne)], files([("a", "old"), ("b", "new"), ("c", "old c")]), (1, 0)),
        (vec![typed("d")], files([("a", "old"), ("b", "old b"), ("c", "old c"), ("d", "new")]), (1, 0)),
    ];
    for (then, expected, counts) in cases {
        by_every_route(
            |archive| archive.file("a", "new"),
            |setting, route| {
                let setting = setting.put("a", "old").put("b", "old b").put("c", "old c");
                let answers: Vec<_> = std::iter::once(typed("b")).chain(then.iter().cloned()).collect();
                let ran = setting.run_replying(one_by_one(&answers));
                assert_eq!((ran.tree(), ran.counts()), (expected.clone(), counts), "{route}, {then:?}");
                let asked = asked(&ran);
                assert_eq!(asked[..2], [Asked::about("a", "a", 3), Asked::about("a", "b", 5)], "{route}");
                match (&then[0], &asked[2..]) {
                    (JobPromptAnswer::KeepBothAs { name }, [third]) if name.0 == "c" => assert_eq!(*third, Asked::about("a", "c", 5)),
                    (JobPromptAnswer::KeepBothAs { name }, [third]) => assert_eq!((third.existing.as_str(), third.refused.as_ref().unwrap().typed.0.as_str()), ("b", &*name.0)),
                    (_, rest) => assert_eq!(rest, []),
                }
            },
        );
    }
}

/// It has no scope: one name cannot serve two files.
#[test]
fn a_typed_name_says_nothing_about_the_next_file() {
    by_every_route(
        |archive| archive.file("a", "new").file("b", "new"),
        |setting, route| {
            let ran = setting.put("a", "old").put("b", "old").run_replying(|event| {
                let JobEvent::PromptRaised(prompt) = event else { return vec![] };
                let name = format!("{}, too", Asked::of(&prompt.question).incoming);
                vec![answered(prompt.id, typed(&name))]
            });
            assert_eq!(ran.tree(), files([("a", "old"), ("a, too", "new"), ("b", "old"), ("b, too", "new")]), "{route}");
            assert_eq!(ran.prompts().len(), 2);
        },
    );
}

/// 0028 item 6.5. A hard link names its file as the archive does. The file has the name that was
/// typed, or the one that the engine chose, or that of a file it replaced.
#[test]
fn a_hard_link_follows_a_typed_name() {
    for (answers, at) in [
        (vec![typed("b")], "b"),
        (vec![typed("theirs"), conflict(KeepBoth, ThisOne)], "theirs (2)"),
        (vec![typed("theirs"), conflict(Overwrite, ThisOne)], "theirs"),
        (vec![conflict(KeepBoth, ThisOne)], "a (2)"),
    ] {
        by_every_route(
            |archive| archive.file("a", "new").link("d/to-a", "=a"),
            |setting, route| {
                let setting = setting.put("a", "old").put("theirs", "old").through(with_hard_links());
                let ran = setting.run_replying(one_by_one(&answers));
                assert_eq!(ran.counts(), (2, 0), "{route}: {:?}", ran.failures());
                std::fs::write(ran.scratch.0.join("out/d/to-a"), "changed").unwrap();
                let tree = ran.tree();
                assert_eq!((tree[at].as_str(), tree["a"].as_str()), ("changed", "old"), "{route}: one file of two names");
            },
        );
    }
}

/// 0028 item 6.6. A link has no data and is made last, by code of its own.
#[test]
fn the_name_of_a_link_can_be_typed_too() {
    let too_long = "x".repeat(300);
    by_every_route(
        |archive| archive.file("f", "f").link("s", "f").link("h", "=f").link("to-h", "=h"),
        |setting, route| {
            let setting = setting.put("s", "old").put("h", "old").put("b", "old b").through(with_hard_links());
            // Hard links first.
            let answers = [typed("b"), typed("../h"), typed(&too_long), typed("h2"), typed("b"), typed(&too_long), conflict(Overwrite, ThisOne)];
            let ran = setting.run_replying(one_by_one(&answers));
            assert_eq!(ran.tree(), files([("b", "-> f"), ("f", "f"), ("h", "old"), ("h2", "f"), ("s", "old"), ("to-h", "f")]), "{route}");
            assert_eq!(ran.counts(), (4, 0), "{route}");
            let about: Vec<_> = asked(&ran).into_iter().map(|asked| (asked.incoming, asked.existing, asked.refused.map(|refused| refused.typed.0))).collect();
            let expected = [("h", "h", None), ("h", "b", None), ("h", "b", Some("../h")), ("h", "b", Some(&*too_long)), ("s", "s", None), ("s", "b", None), ("s", "b", Some(&too_long))];
            assert_eq!(about, expected.map(|(incoming, existing, refused)| (incoming.to_owned(), existing.to_owned(), refused.map(str::to_owned))), "{route}");
        },
    );
}

/// Second entries of a name are the way for a job that makes one new folder to meet a taken one.
#[test]
fn a_name_can_be_typed_in_a_folder_that_is_not_there_yet() {
    for fill in [ToyArchive::independent, ToyArchive::sequential] {
        let mut setting = Setting::new(&fill().file("top/a", "1").file("top/c", "3").file("top/a", "2"));
        setting.request.plan_overrides.commit = Some(JobCommitUnit::StagedRoot);
        let ran = setting.run_replying(one_by_one(&[typed("c"), typed("../b"), typed("b")]));
        assert_eq!(ran.tree(), files([("top/a", "1"), ("top/b", "2"), ("top/c", "3")]));
        assert_eq!(ran.counts(), (3, 0));
        assert_eq!(asked(&ran)[..2], [Asked::about("top/a", "top/a", 1), Asked::about("top/a", "top/c", 1)]);
    }
}

/// A name that is another by the text and the same by the disk's own rules is the disk's to
/// tell: by case, and by Unicode normalisation. Never is a neighbour written over.
#[test]
fn the_disk_says_whether_a_typed_name_is_its_neighbours() {
    for (neighbour, typed_name) in [("\u{e9}.txt", "e\u{301}.txt"), ("b.txt", "B.TXT")] {
        for commit in [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort] {
            let mut setting = Setting::new(&ToyArchive::independent().file("a", "new")).put("a", "old").put(neighbour, "theirs");
            setting.request.plan_overrides.commit = Some(commit);
            let are_one = setting.out().join(typed_name).exists();
            println!("observed: {neighbour:?} and {typed_name:?} are {}", if are_one { "one name here" } else { "two names here" });
            let ran = setting.run_for_real_replying(one_by_one(&[typed(typed_name), conflict(Skip, ThisOne)]));
            let tree = ran.tree();
            assert_eq!((tree[neighbour].as_str(), ran.prompts().len(), ran.counts().0), ("theirs", 1 + usize::from(are_one), u64::from(!are_one)));
            if !are_one {
                assert_eq!(tree[typed_name], "new");
            }
        }
    }
}

/// With the destination that ships: it refuses a name that is too long, and nothing gets out of
/// the folder.
#[test]
fn the_real_disk_refuses_a_name_that_is_too_long() {
    let too_long = "x".repeat(300);
    for commit in [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort] {
        let mut setting = Setting::new(&ToyArchive::independent().file("d/a", "new")).put("d/a", "old");
        setting.request.plan_overrides.commit = Some(commit);
        let ran = setting.run_for_real_replying(one_by_one(&[typed(&too_long), typed(".."), typed("../b"), typed("b")]));
        assert_eq!((ran.tree(), ran.counts()), (files([("d/a", "old"), ("d/b", "new")]), (1, 0)));
        let asked = asked(&ran);
        assert!(asked[1].refused.as_ref().unwrap().because.what.contains("too long"), "{asked:?}");
        assert!(asked.iter().all(|asked| asked.existing == "d/a"));
    }
}

/// The job ends as it would with any other answer outstanding, and with nothing left over.
#[test]
fn a_job_can_be_cancelled_when_a_name_was_refused() {
    by_every_route(
        |archive| archive.file("a", "new"),
        |setting, route| {
            let ran = setting.put("a", "old").run_replying(|event| {
                let JobEvent::PromptRaised(prompt) = event else { return vec![] };
                match Asked::of(&prompt.question).refused {
                    None => vec![answered(prompt.id, typed(""))],
                    Some(_) => vec![JobCommand::Cancel],
                }
            });
            assert!(matches!(ran.outcome, diogenes_job_proto::JobOutcome::Cancelled { .. }), "{route}: {:?}", ran.outcome);
            assert_eq!(ran.tree(), files([("a", "old")]), "{route}");
        },
    );
}

/// Where nothing is staged an entry goes back to be read when somebody has decided. By then there
/// can be an answer for all others, and it is not about this one.
#[test]
fn what_was_decided_about_one_file_holds_when_all_others_are_skipped() {
    for (answer, expected) in [(conflict(Overwrite, ThisOne), files([("a", "new"), ("b", "old")])), (typed("c"), files([("a", "old"), ("b", "old"), ("c", "new")]))] {
        let flags = [(); 2].map(|()| Arc::new(AtomicBool::new(false)));
        let [is_decided, others_are_skipped] = flags.clone();
        let looks_at_b = AtomicU32::new(0);
        // When they are opened: `b` when `a` has been decided about, so that it is asked about
        // second; `a`, which goes back then, when an answer for all others stands.
        let hold = move |record: &mut EntryRecord| {
            let until = match record.metadata.path.decoded.as_str() {
                // The first look is when the entries are gathered.
                "b" if looks_at_b.fetch_add(1, Ordering::Relaxed) > 0 => &flags[0],
                "a" if flags[0].load(Ordering::Relaxed) => &flags[1],
                _ => return,
            };
            let since = Instant::now();
            while !until.load(Ordering::Relaxed) {
                assert!(since.elapsed() < Duration::from_secs(60), "{record:?}");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let mut setting = Setting::new(&ToyArchive::independent().file("a", "new").file("b", "new")).put("a", "old").put("b", "old").through(AlteredBackend::altering(hold));
        setting.request.plan_overrides.commit = Some(JobCommitUnit::InPlaceBestEffort);
        setting.request.plan_overrides.shape = Some(JobPipelineShape::PerEntryFanOut { workers: 2, closers: 0 });
        let ran = setting.run_replying(|event| match event {
            JobEvent::PromptRaised(prompt) if Asked::of(&prompt.question).incoming == "a" => {
                is_decided.store(true, Ordering::Relaxed);
                vec![answered(prompt.id, answer.clone())]
            }
            JobEvent::PromptRaised(prompt) => vec![answered(prompt.id, conflict(Skip, AllOfThisKind))],
            // `b` is counted once that answer stands.
            JobEvent::Progress(progress) if progress.entries.done > 0 => {
                others_are_skipped.store(true, Ordering::Relaxed);
                vec![]
            }
            _ => vec![],
        });
        assert_eq!((ran.tree(), ran.counts()), (expected, (1, 1)));
    }
}
