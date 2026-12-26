//! Archives made to do harm: to the disk, to memory, or to whoever reads what the job
//! says.

use std::time::Duration;

use diogenes_archive::testing::ToyArchive;
use diogenes_archive_model::{ArchiveReported, EntryKind, EntrySpecialKind};

use super::super::*;
use super::support::*;

#[test]
fn a_name_that_leads_out_is_refused_and_the_rest_is_extracted() {
    for archive in [ToyArchive::independent(), ToyArchive::sequential()] {
        let archive = archive.file("../out-of-it", "x").file("/etc/out-of-it", "x").file("a/../../x", "x").file("n\0ul", "x").file("good", "1").file("./", "x");
        let ran = Setting::new(&archive.link("up", "../..").link("rooted", "/etc").link("fine", "good")).run();
        assert_eq!(ran.tree(), files([("good", "1"), ("fine", "-> good")]));
        assert_eq!(std::fs::read_dir(&ran.scratch.0).unwrap().count(), 2, "the archive, and where it was extracted to");
        assert_eq!((ran.counts(), ran.failures().len()), ((2, 7), 7));
        assert!(ran.failures()["../out-of-it"].contains("outside"), "{:?}", ran.failures());
    }
}

/// An entry behind a link of the archive's own is not extracted through it, in whichever
/// order they come: the link is made when every file is.
#[test]
fn links_are_made_last() {
    let archive = ToyArchive::independent().link("d", "elsewhere").folder("elsewhere").file("d/x", "1");
    let mut setting = Setting::new(&archive).unattended();
    setting.request.conflicts = JobConflictPolicy::Overwrite;
    let ran = setting.run();
    assert_eq!(ran.tree(), files([("d/x", "1"), ("elsewhere/", "")]));
    assert_eq!(ran.counts(), (2, 1));
}

/// What the directory says is what the person was shown and what is held to, both ways.
#[test]
fn a_size_that_lies_is_not_believed_and_not_exceeded() {
    let contents = "x".repeat(100_000);
    for (claimed, chunk) in [(10, 1000), (99_999, 1000), (100_001, 1000), (1 << 60, 1 << 20)] {
        for fill in [ToyArchive::independent, ToyArchive::sequential] {
            let backend = AlteredBackend::altering(move |record| {
                if record.metadata.path.decoded == "liar" {
                    record.metadata.size = ArchiveReported::Reported(claimed);
                }
            });
            // Once among the small ones and once through the lane, where room is made for
            // it beforehand.
            for stream_threshold in [0, u64::MAX] {
                let mut setting = Setting::new(&fill().file("liar", &contents).file("honest", "1")).through(backend.clone());
                setting.request.plan_overrides = JobPlanOverrides { chunk: Some(chunk), stream_threshold: Some(stream_threshold), ..Default::default() };
                let ran = setting.run();
                assert_eq!(ran.tree(), files([("honest", "1")]), "{claimed}");
                assert_eq!(ran.counts(), (1, 1));
                let last = ran.last_progress();
                assert!(last.bytes.done <= claimed.min(100_000) + 1, "{last:?}");
            }
        }
    }
}

/// 0008 "Revisit if": what crosses the boundary does not follow the number of entries.
#[test]
fn a_thousand_complaints_are_made_and_the_rest_counted() {
    let archive = (0..3000).fold(ToyArchive::independent().file("good", "1"), |archive, number| archive.file(format!("../{number}"), "x"));
    let ran = Setting::new(&archive).run();
    assert_eq!((ran.counts(), ran.failures().len()), ((1, 3000), 1000));
    assert_eq!(ran.diagnostics().last(), Some(&&JobDiagnostic::MoreEntriesNotNamed { count: 2000 }));

    // Names of 60 000 bytes: a thousand of them would not fit a frame.
    let long = "x".repeat(60_000);
    let archive = (0..200).fold(ToyArchive::independent(), |archive, number| archive.file(format!("../{number}{long}"), "x"));
    let ran = Setting::new(&archive).run();
    let bytes = postcard::to_stdvec(&ran.outcome).unwrap().len();
    assert!(bytes < 8 << 20, "{bytes} bytes");
    assert_eq!(ran.counts(), (0, 200));
}

/// Each would be tried under every number before it, if nobody remembered: two million
/// renames for these.
#[test]
fn many_entries_of_one_name_all_get_one_of_their_own() {
    for fill in [ToyArchive::independent, ToyArchive::sequential] {
        let archive = (0..2000).fold(fill(), |archive, number| archive.file("same", number.to_string()));
        let mut setting = Setting::new(&archive);
        setting.request.conflicts = JobConflictPolicy::KeepBoth;
        let ran = setting.run();
        let tree = ran.tree();
        assert_eq!((tree.len(), ran.counts()), (2000, (2000, 0)));
        // In the archive's order, whoever was fastest.
        assert_eq!((tree["same"].as_str(), tree["same (2)"].as_str(), tree["same (2000)"].as_str()), ("0", "1", "1999"));
        assert!(ran.took < Duration::from_secs(60), "{:?}", ran.took);
    }
}

#[test]
fn a_device_is_not_made() {
    let backend = AlteredBackend::altering(|record| {
        if record.metadata.path.decoded == "sda" {
            record.metadata.kind = ArchiveReported::Reported(EntryKind::Special(EntrySpecialKind::BlockDevice));
        }
    });
    let ran = Setting::new(&ToyArchive::independent().file("sda", "").file("a", "1")).through(backend).run();
    assert_eq!((ran.tree(), ran.counts()), (files([("a", "1")]), (1, 1)));
}

/// The venue decides what a panic means (`diogenes-job-host`), so it gets it, from
/// whichever thread, and not a job that waits for ever.
#[test]
fn a_panic_on_any_thread_ends_the_job_with_it() {
    for stream_threshold in [0, u64::MAX] {
        let archive = (0..100).fold(ToyArchive::independent(), |archive, number| archive.file(format!("f{number}"), "x"));
        let mut setting = Setting::new(&archive).places(|places| {
            places.interfering(|what, _, path, _| {
                assert!(what != "create" || !path.ends_with("f42"), "the backend was not what it seemed");
                None
            })
        });
        setting.request.plan_overrides.stream_threshold = Some(stream_threshold);
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| setting.run())).unwrap_err();
        assert!(panic.downcast_ref::<&str>().is_some_and(|message| message.contains("not what it seemed")));
    }
}

/// It comes by once, so there is nobody to ask whether to try it again.
#[test]
fn an_entry_of_a_stream_that_cannot_get_its_name_is_left_out() {
    let archive = ToyArchive::sequential().file("a", "1").file("b", "2");
    let setting = Setting::new(&archive).places(|places| {
        places.interfering(|what, _, path, _| {
            let site = JobSyscallSite { call: JobSyscall::Rename, path: wire(path) };
            (what == "commit" && path.ends_with("b")).then(|| Err(DestinationError::Failed(ArchiveError::Io { site, error: "Input/output error".to_owned() })))
        })
    });
    let ran = setting.run();
    assert_eq!((ran.tree(), ran.counts(), ran.prompts().len()), (files([("a", "1")]), (1, 1), 0));
}
