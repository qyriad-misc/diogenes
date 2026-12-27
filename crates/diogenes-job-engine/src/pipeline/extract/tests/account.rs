//! What a job's end tells of what did not come out as asked (0033 section 1): each cause, how
//! many, and which. That the numbers add up and that what is told to be somewhere is there is
//! looked at after every job of these tests (`Ran::assert_the_account_is_true`).

use diogenes_archive::testing::ToyArchive;
use diogenes_archive_model::{ArchiveReported, EntryKind, EntrySpecialKind};
use diogenes_job_model::JobAccountCause::*;
use diogenes_job_model::JobPromptScope::{AllOfThisKind, ThisOne};
use diogenes_job_model::{JobAccountCause, JobAccountFate, JobPromptAnswer, JobPromptScope, JobTypedName};

use super::super::*;
use super::support::*;
use super::writing::with_hard_links;
use JobConflictChoice::{KeepBoth, Overwrite, Skip};

/// One cause with all its items named: what the archive calls each, and where it is.
fn told<const N: usize>(cause: JobAccountCause, named: [(&str, &str); N]) -> Told {
    (cause, N as u64, named.map(|(item, place)| (item.to_owned(), place.to_owned())).to_vec())
}

fn chosen(count: u64) -> Told {
    (KeptExistingAsChosen, count, vec![])
}

fn conflict(choice: JobConflictChoice, scope: JobPromptScope) -> JobPromptAnswer {
    JobPromptAnswer::Conflict { choice, scope }
}

fn typed(name: &str) -> JobPromptAnswer {
    JobPromptAnswer::KeepBothAs { name: JobTypedName(name.to_owned()) }
}

/// These answers in turn, and the last for good.
fn in_turn(answers: &[JobPromptAnswer]) -> impl FnMut(&JobEvent) -> Vec<diogenes_job_model::JobCommand> {
    let mut answers = answers.iter().cloned().peekable();
    let mut last = None;
    move |event| match event {
        JobEvent::PromptRaised(prompt) => {
            last = answers.next().or_else(|| last.take());
            vec![answered(prompt.id, last.clone().unwrap())]
        }
        _ => vec![],
    }
}

/// Damaged is whatever is called `bad…`: it is not as long as is said of it.
fn with_damage() -> AlteredBackend {
    AlteredBackend::altering(|record| {
        let path = &record.metadata.path.decoded;
        if path.rsplit('/').next().unwrap().starts_with("bad") {
            record.metadata.size = ArchiveReported::Reported(1000);
        }
        if path == "device" {
            record.metadata.kind = ArchiveReported::Reported(EntryKind::Special(EntrySpecialKind::BlockDevice));
        }
    })
}

/// Read by number and read in order; committed out of staging, or written in place.
fn by_every_route(fill: impl Fn(ToyArchive) -> ToyArchive, check: impl Fn(Setting, &str)) {
    for (archive, order) in [(ToyArchive::independent(), "indexed"), (ToyArchive::sequential(), "in order")] {
        for commit in [JobCommitUnit::PerFile, JobCommitUnit::InPlaceBestEffort] {
            let mut setting = Setting::new(&fill(archive.clone()));
            setting.request.plan_overrides.commit = Some(commit);
            check(setting, &format!("{order}, {commit:?}"));
        }
    }
}

// ---- the tests of 0033 section 7 -------------------------------------------------------------

/// The case that the diagnostics get wrong: they name a thousand of the renames and neither of the
/// two files that are missing.
#[test]
fn what_is_missing_is_named_beside_any_number_of_renames() {
    for bad_first in [true, false] {
        let damaged = |archive: ToyArchive| archive.file("bad1", "x").file("bad2", "x");
        let mail = |archive| (0..1400).fold(archive, |archive: ToyArchive, number| archive.file(format!("{number}:2,S"), "x"));
        let archive = if bad_first { mail(damaged(ToyArchive::independent())) } else { damaged(mail(ToyArchive::independent())) };
        let ran = Setting::new(&archive).through(with_damage()).with_names_as_on_windows().run();
        assert_eq!(ran.counts(), (1400, 2));
        let [missing, renamed] = &ran.told()[..] else { panic!("{:?}", ran.told()) };
        assert_eq!(*missing, told(Damaged, [("bad1", ""), ("bad2", "")]));
        assert_eq!((renamed.0, renamed.1, renamed.2.len()), (RenamedByRule, 1400, 500));
        assert!(renamed.2.iter().all(|(item, place)| *place == item.replace(':', "_")));
    }
}

#[test]
fn a_folder_that_was_renamed_is_told_once_whatever_is_in_it() {
    let files = |archive| (0..20).fold(archive, |archive: ToyArchive, number| archive.file(format!("in/aux/{number}"), "x"));
    // Whether the archive lists the folder or not, and in whichever order.
    for fill in [|archive: ToyArchive| archive, |archive: ToyArchive| archive.folder("in/aux")] {
        by_every_route(|archive| fill(files(fill(archive))), |setting, route| {
            let ran = setting.with_names_as_on_windows().run();
            assert_eq!(ran.told(), [told(RenamedByRule, [("in/aux", "in/_aux")])], "{route}");
        });
    }
}

/// The judge's case: today's diagnostic says that `ab:c` is called `ab_c`, which is the person's own.
#[test]
fn a_name_is_told_only_of_what_is_there() {
    let cases: [(JobPromptAnswer, Vec<Told>); 5] = [
        (conflict(Skip, ThisOne), vec![chosen(1)]),
        (JobPromptAnswer::Dismissed, vec![chosen(1)]),
        (conflict(KeepBoth, ThisOne), vec![told(RenamedByRule, [("ab:c", "ab_c (2)")])]),
        (typed("mine"), vec![told(RenamedByRule, [("ab:c", "mine")])]),
        (conflict(Overwrite, ThisOne), vec![told(RenamedByRule, [("ab:c", "ab_c")])]),
    ];
    for (answer, expected) in cases {
        by_every_route(|archive| archive.file("ab:c", "new"), |setting, route| {
            let ran = setting.with_names_as_on_windows().put("ab_c", "old").run_replying(always(answer.clone()));
            assert_eq!(ran.told(), expected, "{route}, {answer:?}");
        });
    }
}

/// Every cause, by the way in which it comes about.
#[test]
fn every_cause_is_told_of_what_it_is() {
    let refusing = |what: &'static str, ending: &'static str| {
        move |doing: &str, _: ExtractionPlace, path: &std::path::Path, _: &diogenes_archive::JobStageContext| {
            let site = JobSyscallSite { call: JobSyscall::Write, path: wire(path) };
            (doing == what && path.ends_with(ending)).then(|| Err(DestinationError::Failed(ArchiveError::Io { site, error: "No space left on device".to_owned() })))
        }
    };
    let one = ToyArchive::independent;
    let run = |archive: ToyArchive| Setting::new(&archive).through(with_damage()).unattended().run();
    let cases: Vec<(Ran, Vec<Told>)> = vec![
        (run(one().file("bad", "x").file("good", "x")), vec![told(Damaged, [("bad", "")])]),
        (run(one().locked_file("a", "x", "sesame").file("b", "x")), vec![told(NeedsPassword, [("a", "")])]),
        (run(one().file("device", "").file("b", "x")), vec![told(NotSupported, [("device", "")])]),
        (run(one().file("../a", "x").file("b", "x").link("up", "..")), vec![told(NoPlaceForIt, [("../a", ""), ("up", "")])]),
        // Its name can not be on any disk.
        (run(one().file("x".repeat(300), "x").file("b", "x")), vec![told(NoPlaceForIt, [(&"x".repeat(300), "")])]),
        // What it would be a name for is left out itself, and each is told by its own cause.
        (
            Setting::new(&one().file("bad", "x").link("to-bad", "=bad").file("b", "x")).through(AlteredBackend::altering({
                let (damage, links) = (with_damage().alter, with_hard_links().alter);
                move |record| {
                    damage(record);
                    links(record);
                }
            })).unattended().run(),
            vec![told(Damaged, [("bad", "")]), told(NothingToLinkTo, [("to-bad", "")])],
        ),
        (Setting::new(&one().file("a", "x").file("b", "x")).places(|places| places.interfering(refusing("create", "a"))).unattended().run(), vec![told(SystemRefused, [("a", "")])]),
        (Setting::new(&one().file("a", "x").file("b", "x")).put("a", "old").unattended().run(), vec![told(TakenAndNobodyAsked, [("a", "")])]),
        (Setting::new(&one().file("aa:", "x")).with_names_as_on_windows().unattended().run(), vec![told(RenamedByRule, [("aa:", "aa_")])]),
        (Setting::new(&one().file("Docs/a", "x").file("docs/b", "x")).with_names_as_on_windows().unattended().run(), vec![told(FoldersMerged, [("docs", "Docs")])]),
        (
            {
                let mut setting = Setting::new(&one().file("a", "x")).put("a", "old").unattended();
                setting.request.conflicts = JobConflictPolicy::Skip;
                setting.run()
            },
            vec![chosen(1)],
        ),
    ];
    for (ran, expected) in &cases {
        assert_eq!(ran.told(), *expected);
        // Why, as a question would have put it, and not whose it is, which the item says.
        for item in ran.account().parts().iter().flat_map(|part| &part.named) {
            if let JobAccountFate::NotThere(because) = &item.fate {
                let said = ran.failures();
                assert!(said.get(&item.item.0).is_none_or(|said| *said == because.what), "{item:?}: {said:?}");
            }
        }
    }
    let seen: std::collections::BTreeSet<_> = cases.iter().flat_map(|(_, told)| told.iter().map(|told| told.0)).collect();
    let rest: Vec<_> = JobAccountCause::ALL.into_iter().filter(|cause| !seen.contains(cause)).collect();
    assert_eq!(rest, [IncompleteFileLeft, RenamedBecauseTaken], "which have tests of their own below");
}

#[test]
fn a_million_entries_left_out_are_counted_to_the_last_and_weigh_little() {
    const ALL: u64 = 1_000_000;
    // By a rule and not in the archive, or the test would be of how fast one is written.
    let archive = (0..ALL).fold(ToyArchive::independent().file("good", "1"), |archive, number| archive.file(format!("../a folder of some length/{number}"), ""));
    let ran = Setting::new(&archive).run();
    assert_eq!(ran.counts(), (1, ALL));
    let [(NoPlaceForIt, ALL, named)] = &ran.told()[..] else { panic!("{:?}", ran.account().counts()) };
    assert_eq!(named.len(), 500);
    let (all, account) = (postcard::to_stdvec(&ran.outcome).unwrap().len(), postcard::to_stdvec(ran.account()).unwrap().len());
    println!("the outcome is {all} bytes on the wire, {account} of them the account, which takes about {} in memory", ran.account().bytes_held());
    assert!(account < 256 * 1024 && all < 1 << 20, "{account} of {all}");
}

// ---- what else can happen to a name ------------------------------------------------------------

/// A policy that was given beforehand, a choice for one and a choice for all the others, are one
/// thing to whoever is told.
#[test]
fn skip_for_one_and_skip_for_all_are_told_as_chosen() {
    by_every_route(
        |archive| (0..6).fold(archive, |archive, number| archive.file(format!("f{number}"), "new")).file("bad", "x"),
        |setting, route| {
            let setting = (0..5).fold(setting, |setting, number| setting.put(&format!("f{number}"), "old")).through(with_damage());
            let ran = setting.run_replying(in_turn(&[conflict(Skip, ThisOne), conflict(Skip, AllOfThisKind)]));
            assert_eq!((ran.counts(), ran.told()), ((1, 6), vec![told(Damaged, [("bad", "")]), chosen(5)]), "{route}");
        },
    );
}

/// "Keep Both" and a typed name are the person's own, and no news to them.
#[test]
fn a_name_that_somebody_chose_is_not_told() {
    for answer in [conflict(KeepBoth, ThisOne), typed("b")] {
        by_every_route(|archive| archive.file("a", "new"), |setting, route| {
            let ran = setting.put("a", "old").run_replying(always(answer.clone()));
            assert_eq!((ran.counts(), ran.told()), ((1, 0), vec![]), "{route}, {answer:?}");
        });
    }
}

/// A link gets its name by code of its own, and is told of like a file.
#[test]
fn a_link_is_told_of_as_a_file_is() {
    for answer in [conflict(KeepBoth, ThisOne), conflict(Skip, ThisOne)] {
        by_every_route(|archive| archive.file("f", "f").link("so:", "f").link("ha:", "=f").link("other:", "f"), |setting, route| {
            let ran = setting.with_names_as_on_windows().put("so_", "old").put("ha_", "old").through(with_hard_links()).run_replying(always(answer.clone()));
            let expected = match answer {
                JobPromptAnswer::Conflict { choice: Skip, .. } => vec![told(RenamedByRule, [("other:", "other_")]), chosen(2)],
                _ => vec![told(RenamedByRule, [("ha:", "ha_ (2)"), ("other:", "other_"), ("so:", "so_ (2)")])],
            };
            assert_eq!(ran.told(), expected, "{route}");
        });
    }
}

/// What had the name is gone when the question is made, and is there again when the name is used:
/// then the job chooses, and nobody else knows.
#[test]
fn a_name_that_the_job_chose_by_itself_is_told() {
    let commits = std::sync::atomic::AtomicU32::new(0);
    let setting = Setting::new(&ToyArchive::independent().file("a", "new")).places(|places| {
        places.interfering(move |what, place, path, _| {
            // Twice it is said to be taken, and nobody can find by what.
            let is_it = what == "commit" && place == ExtractionPlace::Destination && path.ends_with("a");
            (is_it && commits.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 2).then(|| Err(DestinationError::Taken { path: wire(path) }))
        })
    });
    let ran = setting.run_replying(panic_on_questions);
    assert_eq!((ran.tree(), ran.told()), (files([("a (2)", "new")]), vec![told(RenamedBecauseTaken, [("a", "a (2)")])]));
}

fn panic_on_questions(event: &JobEvent) -> Vec<diogenes_job_model::JobCommand> {
    assert!(!matches!(event, JobEvent::PromptRaised(_)), "{event:?}");
    vec![]
}

/// One new folder that is committed as a whole, and whose name somebody takes meanwhile: it gets
/// another, and what lies in it lies elsewhere than was thought when it got its name.
#[test]
fn a_new_folder_that_gets_another_name_takes_what_is_in_it_along() {
    for (top, called, with_it) in [("top", "top (2)", RenamedBecauseTaken), ("aux", "_aux (2)", RenamedByRule)] {
        let archive = ToyArchive::independent().file(format!("{top}/a:b"), "1").file(format!("{top}/sub/c"), "2");
        let setting = Setting::new(&archive).with_names_as_on_windows().places(|places| {
            places.interfering(|what, place, path, _| {
                if what == "commit" && place == ExtractionPlace::Destination && !path.to_string_lossy().ends_with(')') {
                    let _ = std::fs::create_dir(path);
                }
                None
            })
        });
        let ran = setting.run();
        assert_eq!(ran.plan().commit, JobCommitUnit::StagedRoot);
        let (file, place) = (format!("{top}/a:b"), format!("{called}/a_b"));
        let expected = match with_it {
            RenamedByRule => vec![told(RenamedByRule, [(top, called), (&file, &place)])],
            _ => vec![told(RenamedByRule, [(&file, &place)]), told(RenamedBecauseTaken, [(top, called)])],
        };
        assert_eq!(ran.told(), expected);
    }
}

/// The archive's own second entry takes the place of the first, which is then nowhere.
#[test]
fn an_entry_that_another_replaced_is_not_told_any_more() {
    by_every_route(|archive| archive.file("aa:b", "1").file("aa?b", "2").file("c", "3"), |mut setting, route| {
        setting.request.conflicts = JobConflictPolicy::Overwrite;
        let ran = setting.with_names_as_on_windows().run();
        assert_eq!((ran.tree()["aa_b"].as_str(), ran.told()), ("2", vec![told(RenamedByRule, [("aa?b", "aa_b")])]), "{route}");
    });
}

/// However slow the first of them is to be written: the archive's order decides which is the last, and
/// not which of the writers is faster (`mod.rs`, "The order things are made in").
#[test]
fn the_second_entry_of_a_name_waits_for_the_first() {
    by_every_route(|archive| archive.file("aa:b", "1").file("aa?b", "2").file("aa|b", "3").file("c", "4"), |mut setting, route| {
        setting.request.conflicts = JobConflictPolicy::Overwrite;
        let creates = std::sync::atomic::AtomicU32::new(0);
        let ran = setting.with_names_as_on_windows().places(|places| {
            places.interfering(move |what, _, path, _| {
                if what == "create" && path.ends_with("aa_b") && creates.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
                None
            })
        }).run();
        assert_eq!((ran.tree()["aa_b"].as_str(), ran.told()), ("3", vec![told(RenamedByRule, [("aa|b", "aa_b")])]), "{route}");
    });
}

/// 0047 item 6: whoever reads `caf�.txt` in the list finds `caf�.txt` on the disk, and the report has nothing to say.
/// The log has it. What the rules changed besides is told, and so is the second of two that have become one name.
#[test]
fn a_name_that_lost_something_in_decoding_is_told_only_if_it_reads_otherwise() {
    let lost = |ran: &Ran| {
        let lost = |said: &&JobDiagnostic| matches!(said, JobDiagnostic::DestinationNameChanged { changes, .. } if changes.contains(&diogenes_job_proto::DestinationNameChange::InvalidUtf8Replaced));
        ran.diagnostics().into_iter().filter(lost).count()
    };
    let fill = |archive: ToyArchive| archive.file(b"caf\xe9.txt", "1").file(b"\xe9/a", "2").folder(b"\xe8b").link(b"to\xe9", "a").file("good", "3");
    by_every_route(fill, |setting, route| {
        let ran = setting.with_names_as_on_windows().run();
        assert_eq!((ran.told(), lost(&ran)), (vec![], 4), "{route}");
        assert_eq!(ran.tree()["caf\u{fffd}.txt"], "1", "{route}");
    });
    by_every_route(|archive| archive.file(b"caf\xe9?", "1").file(b"\xe9:/a", "2").file("good", "3"), |setting, route| {
        let ran = setting.with_names_as_on_windows().run();
        assert_eq!(ran.told(), [told(RenamedByRule, [("caf\u{fffd}?", "caf\u{fffd}_"), ("\u{fffd}:", "\u{fffd}_")])], "{route}");
    });
    by_every_route(|archive| archive.file(b"a\xe9", "1").file(b"a\xe8", "2").file("good", "3"), |setting, route| {
        let ran = setting.with_names_as_on_windows().run_replying(always(conflict(KeepBoth, ThisOne)));
        assert_eq!(ran.told(), [told(RenamedByRule, [("a\u{fffd}", "a\u{fffd} (2)")])], "{route}");
    });
}

// ---- folders -----------------------------------------------------------------------------------

/// Once for each folder that is not where the archive has it, for its own name alone.
#[test]
fn folders_that_are_one_here_are_told_once_each() {
    by_every_route(
        |archive| archive.file("Docs/Sub/a", "1").file("docs/Sub/b", "2").file("docs/c", "3").file("DOCS/sub/d:", "4").file("Docs/e", "5"),
        |setting, route| {
            let ran = setting.with_names_as_on_windows().run();
            assert_eq!(ran.counts(), (5, 0), "{route}");
            let one_folder = ran.tree().keys().map(|name| name.split('/').next().unwrap().to_owned()).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(one_folder.len(), 1, "{route}: {:?}", ran.tree());
            let here = one_folder.first().unwrap().as_str();
            let folders = |ran: &Ran| ran.told().iter().find(|told| told.0 == FoldersMerged).unwrap().1;
            let changes = ran.diagnostics().into_iter().filter(|said| matches!(said, JobDiagnostic::DestinationNameChanged { changes, .. } if changes[..] == [diogenes_job_proto::DestinationNameChange::CaseFoldCollision]));
            assert_eq!(changes.count() as u64, folders(&ran), "{route}: 0032 item 2");
            // With an index they are made in the order of names, and else as they come by.
            let (first, merged): (&str, &[(&str, &str)]) = if route.starts_with("indexed") {
                ("DOCS", &[("Docs", "DOCS"), ("Docs/Sub", "DOCS/sub"), ("docs", "DOCS"), ("docs/Sub", "DOCS/sub")])
            } else {
                ("Docs", &[("DOCS", "Docs"), ("DOCS/sub", "Docs/Sub"), ("docs", "Docs")])
            };
            let merged: Vec<_> = merged.iter().map(|(folder, place)| ((*folder).to_owned(), (*place).to_owned())).collect();
            let sub = &merged.iter().find(|(folder, _)| folder.ends_with("ub")).unwrap().1;
            assert_eq!(here, first, "{route}");
            assert_eq!(ran.told(), [told(RenamedByRule, [("DOCS/sub/d:", &format!("{sub}/d_"))]), (FoldersMerged, merged.len() as u64, merged)], "{route}");
        },
    );
    // Where case counts they are two, and there is nothing to tell.
    let ran = Setting::new(&ToyArchive::independent().file("Docs/a", "1").file("docs/b", "2")).run();
    assert_eq!(ran.told(), []);
}

/// macOS' rules take a letter with an accent for the letter and the accent.
#[test]
fn folders_that_differ_by_normalisation_are_one_too() {
    let archive = ToyArchive::independent().file("caf\u{e9}/a", "1").file("cafe\u{301}/b", "2");
    let ran = Setting::new(&archive).places(|mut places| {
        places.facts.naming = crate::DestinationNamingRules::MACOS;
        places
    }).run();
    assert_eq!(ran.told(), [told(FoldersMerged, [("caf\u{e9}", "cafe\u{301}")])]);
    let said = ran.diagnostics().into_iter().filter(|said| matches!(said, JobDiagnostic::DestinationNameChanged { changes, .. } if changes[..] == [diogenes_job_proto::DestinationNameChange::NormalisationCollision]));
    assert_eq!(said.count(), 1);
}

/// The rules are a table, and the disk has its own. Where both take two folders for one, it is
/// called what is told.
#[test]
fn the_real_disk_calls_a_folder_what_is_told_of_it() {
    let ran = Setting::new(&ToyArchive::independent().file("docs/b", "2").file("Docs/a", "1").folder("docs")).run_for_real();
    let mut folders: Vec<_> = ran.tree().keys().map(|name| name.split('/').next().unwrap().to_owned()).collect();
    folders.dedup();
    println!("observed: “Docs” and “docs” are {folders:?} here");
    let expected = if folders.len() == 1 { vec![told(FoldersMerged, [("docs", &*folders[0])])] } else { vec![] };
    assert_eq!(ran.told(), expected);
}

/// Of a folder in which nothing came to lie there is nothing to tell: if nobody listed it, it is
/// taken back when the job ends (0036 section 5).
#[test]
fn a_folder_is_told_only_if_it_stays() {
    by_every_route(|archive| archive.file("aux/bad", "x").file("Con/bad", "x").folder("Con").file("Docs/a", "1").file("docs/bad", "2"), |setting, route| {
        let ran = setting.with_names_as_on_windows().through(with_damage()).run();
        assert_eq!(ran.told(), [told(Damaged, [("Con/bad", ""), ("aux/bad", ""), ("docs/bad", "")]), told(RenamedByRule, [("Con", "_Con")])], "{route}");
    });
}

// ---- unfinished files -------------------------------------------------------------------------

/// Where nothing is staged, what is left of an entry that failed lies among the person's files.
#[test]
fn an_unfinished_file_that_stays_is_told() {
    let mut setting = Setting::new(&ToyArchive::independent().file("d/bad", "x").file("b", "1")).through(with_damage()).places(keeping_what_is_discarded);
    setting.request.plan_overrides.commit = Some(JobCommitUnit::InPlaceBestEffort);
    let ran = setting.run();
    assert_eq!(ran.told(), [told(Damaged, [("d/bad", "")]), told(IncompleteFileLeft, [("d/bad", "d/bad")])]);
    assert_eq!(ran.counts(), (1, 1), "one entry, and not two");
    let said = ran.diagnostics().into_iter().filter(|said| matches!(said, JobDiagnostic::IncompleteFileLeft { error, .. } if error.contains("in use")));
    assert_eq!(said.count(), 1, "the log has why");
}

/// The disk refused it, somebody has it tried again, and it takes the place of what was left.
#[test]
fn an_unfinished_file_that_was_replaced_is_not_told_any_more() {
    use diogenes_job_model::{JobEntryFailedChoice, JobPromptQuestion};

    let mut setting = Setting::new(&ToyArchive::independent().file("d/a", "x").file("b", "1")).places(|places| {
        let creates = std::sync::atomic::AtomicU32::new(0);
        keeping_what_is_discarded(places).interfering(move |what, _, path, _| {
            if what != "create" || !path.ends_with("d/a") || creates.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > 0 {
                return None;
            }
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "").unwrap();
            // Which nobody can write to.
            Some(Ok(std::fs::File::open(path).unwrap()))
        })
    });
    setting.request.plan_overrides.commit = Some(JobCommitUnit::InPlaceBestEffort);
    let ran = setting.run_replying(|event| match event {
        JobEvent::PromptRaised(prompt) => match &prompt.question {
            JobPromptQuestion::EntryFailed { .. } => vec![answered(prompt.id, JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Retry, scope: ThisOne })],
            JobPromptQuestion::Conflict { .. } => vec![answered(prompt.id, conflict(Overwrite, ThisOne))],
            other => panic!("{other:?}"),
        },
        _ => vec![],
    });
    assert_eq!((ran.prompts().len(), ran.tree(), ran.told()), (2, files([("b", "1"), ("d/a", "x")]), vec![]));
}

fn keeping_what_is_discarded(mut places: PlacesDouble) -> PlacesDouble {
    places.keeps_what_is_discarded = true;
    places
}

// ---- a job that does not run to its end ---------------------------------------------------------

/// It has no account: what it says of itself is how much was committed, and how much of what it had
/// come to was left out.
#[test]
fn a_cancelled_job_counts_what_it_left_out_once() {
    let archive = ToyArchive::independent().file("aux/bad", "x").file("aux/good", "1").file("aux/taken", "2");
    let mut setting = Setting::new(&archive).with_names_as_on_windows().through(with_damage()).put("_aux/taken", "old");
    setting.request.plan_overrides.shape = Some(JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 });
    let ran = setting.run_replying(|event| match event {
        JobEvent::PromptRaised(_) => vec![diogenes_job_model::JobCommand::Cancel],
        _ => vec![],
    });
    let diogenes_job_model::JobOutcome::Cancelled { committed, .. } = &ran.outcome else { panic!("{:?}", ran.outcome) };
    assert_eq!((committed.entries, committed.entries_left_out), (1, 1));
}
