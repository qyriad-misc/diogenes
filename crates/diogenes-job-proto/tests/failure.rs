//! What a person is told: what is said about each kind of end (0012 C5.2; roadmap
//! M0.2b, "a test per kind of end"). The words are asserted where they carry a
//! fact the person needs, not everywhere.

#[path = "../../diogenes-archive-model/tests/samples/mod.rs"]
mod samples;

use std::time::Duration;

use diogenes_archive_model::{
    ArchiveDelegateId, ArchiveDispute, ArchiveEncryptionScheme, ArchiveFeature, ArchiveOwnHeaders, ArchiveReading, ArchiveReadingChoice, ArchiveVerb,
    BackendExclusion, BackendExclusionOrigin, BackendRefusal, EntryCompressionMethod, JobArchiveCentralDirectory,
};
use diogenes_job_model::{
    JobCommitReport, JobEnd, JobFailure, JobFailureWayPast, JobId, JobInPlace, JobItemLabel, JobKillReason, JobOutcome, JobStagingDebt, JobStartError,
    JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath, JobWorkerExit,
};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome, JobError, JobMakes, diagnosis_of_end};

fn path(name: &str) -> JobWirePath {
    JobWirePath { os: JobWireOsString::Unix(name.as_bytes().to_vec()), access_grant: None }
}

fn label(name: &str) -> Option<JobItemLabel> {
    Some(JobItemLabel(name.to_owned()))
}

/// The failure of `end`, checked for what every one of them must have.
#[track_caller]
fn failure_of(whole: &ArchiveJobEnd) -> JobFailure {
    let end = &whole.end;
    let failure = end.failure().unwrap_or_else(|| panic!("{end:?} is a failure"));
    for sentence in [Some(&failure.what), failure.remedy.as_ref()].into_iter().flatten() {
        assert!(sentence.starts_with(|c: char| c.is_uppercase() || c == '“'), "a sentence: {sentence}");
        assert!(sentence.ends_with('.') && !sentence.ends_with(".."), "one that ends: {sentence}");
        // What only we call so, a place that is not shown, and a command there is not.
        for ours in ["backend", "delegate", "The job stopped", "nothing here", "this place", "Reload"] {
            assert!(!sentence.contains(ours), "{ours:?} says nothing to whoever reads it: {sentence}");
        }
        assert!(!sentence.contains("JobWire") && !sentence.contains("Some("), "words, not a debug dump: {sentence}");
        // 0024 item 3. The candidates of `samples`, and the offset of its refusal.
        for detail in ["libarchive", "macos-ditto", "gnome-autoar", "byte 512", "offset"] {
            assert!(!sentence.contains(detail), "{detail:?} is for the log: {sentence}");
        }
    }
    assert!(diagnosis(whole).is_some(), "and there is something to log");
    failure
}

fn failed(error: JobError) -> ArchiveJobEnd {
    failed_leaving(error, Vec::new())
}

fn failed_leaving(error: JobError, debris: Vec<JobWirePath>) -> ArchiveJobEnd {
    let found = ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
    ArchiveJobEnd::reported(ArchiveJobOutcome::failed(error, JobCommitReport::default(), Vec::new(), debris, found))
}

fn killed(staging_left: Option<JobStagingDebt>) -> ArchiveJobEnd {
    ArchiveJobEnd { end: JobEnd::Killed { waited: Duration::from_secs(5), why: JobKillReason::CancelNotHonoured, staging_left }, archive: None }
}

fn diagnosis(whole: &ArchiveJobEnd) -> Option<String> {
    diagnosis_of_end(&whole.end, whole.archive.as_ref())
}

#[test]
fn completing_is_not_a_failure_even_with_entries_left_out() {
    let committed = JobCommitReport { entries: 2, entries_left_out: 3, ..JobCommitReport::default() };
    assert_eq!(committed.entries_left_out(), 3);
    assert_eq!(JobEnd::Reported(JobOutcome::Completed { committed, account: Default::default() }).failure(), None);
}

#[test]
fn stopping_when_asked_is_not_a_failure() {
    let end = JobEnd::Reported(JobOutcome::Cancelled {
        committed: JobCommitReport::default(),
        abandoned: Vec::new(),
        debris: vec![path("/x/.diogenes-staging-1")],
    });
    assert_eq!(end.failure(), None);
}

/// 0070 section 2: what can be done, then what is there and whole, then what is not.
#[test]
fn a_failure_says_what_is_there_between_its_remedy_and_what_is_unfinished() {
    let end = |remedy: Option<&str>, in_place, debris| {
        let failure = JobFailure { what: "The disk is full.".to_owned(), to: None, remedy: remedy.map(str::to_owned), way_past: None };
        JobEnd::Reported(JobOutcome::Failed { failure, committed: JobCommitReport { in_place, ..Default::default() }, abandoned: Vec::new(), debris })
    };
    let remedy = |end: JobEnd| end.failure().unwrap().remedy;
    let (nothing, two) = (JobInPlace::default(), JobInPlace { things: 2, may_be_more: false });
    assert_eq!(
        remedy(end(Some("Make room."), two, vec![path("/x/.diogenes-staging-1")])).unwrap(),
        "Make room. 2 items were finished before this stopped, and were not removed. \
         Unfinished files were left in “/x/.diogenes-staging-1”. The app will try to remove them when it next starts."
    );
    assert_eq!(remedy(end(None, two, vec![])).unwrap(), "2 items were finished before this stopped, and were not removed.");
    assert_eq!(remedy(end(Some("Make room."), nothing, vec![])).unwrap(), "Make room.");
    assert_eq!(remedy(end(None, nothing, vec![])), None);
}

#[test]
fn not_starting_says_why() {
    let not_started = |error| failure_of(&ArchiveJobEnd::not_started(error));

    let failure = not_started(JobStartError::BuildMismatch { host: "h1".to_owned(), worker: "w2".to_owned() });
    assert!(failure.what.contains("h1") && failure.what.contains("w2"), "{failure:?}");

    let failure = not_started(JobStartError::WorkerNotSpawned { program: path("/opt/diogenes-job"), error: "ENOENT".to_owned() });
    assert!(failure.what.contains("ENOENT"), "{failure:?}");
    assert_eq!(failure.to, label("/opt/diogenes-job"));

    let failure = not_started(JobStartError::WorkerSaidNoHello { program: path("/opt/diogenes-job"), error: "end of file".to_owned() });
    assert!(failure.what.contains("end of file"), "{failure:?}");

    let failure = not_started(JobStartError::JournalNotWritten { journal: path("/state/jobs/1.journal"), error: "EROFS".to_owned() });
    assert_eq!(failure.to, label("/state/jobs/1.journal"));

    let site = JobSyscallSite { call: JobSyscall::Write, path: path("/mnt/nas/big") };
    let failure = not_started(JobStartError::DestinationDeviceStuck { stuck: JobId(1), site });
    assert_eq!(failure.to, label("/mnt/nas/big"));

    let failure = not_started(JobStartError::NotPrepared { error: "no thread for it (os error 11)".to_owned() });
    assert_eq!(failure.what, "The job could not be prepared: no thread for it.");
}

#[test]
fn a_dead_worker_names_the_last_entry_and_in_the_log_its_backend() {
    let end = |candidate, exit| ArchiveJobEnd::worker_died(exit, candidate, Some(samples::path()), "SECRET INTERNALS".to_owned());
    let died_using = |candidate, exit| failure_of(&end(candidate, exit));
    let died = |exit| died_using(Some(samples::backend()), exit);
    let failure = died(JobWorkerExit::Signal(11));
    assert!(failure.what.contains("working on the archive") && failure.what.contains("signal 11"), "{failure:?}");
    assert!(!failure.what.contains("SECRET"), "the tail is for a log, not a sentence: {failure:?}");
    assert_eq!(failure.to, label(&samples::path().decoded));

    // Windows: STATUS_ACCESS_VIOLATION, as people look it up.
    let failure = died(JobWorkerExit::Code(0xC000_0005_u32.cast_signed()));
    assert!(failure.what.contains("0xC0000005"), "{failure:?}");

    // A delegate kills a worker as well as a backend can, and a worker can die of neither.
    for (candidate, name) in [(samples::backend(), "libarchive"), (samples::delegate(), "macos-ditto")] {
        let diagnosis = diagnosis(&end(Some(candidate), JobWorkerExit::Signal(11))).unwrap();
        assert!(diagnosis.contains(name) && diagnosis.contains("signal 11"), "{diagnosis}");
    }
    let failure = died_using(None, JobWorkerExit::Signal(9));
    assert!(failure.what.contains("had not begun"), "nobody is blamed: {failure:?}");
}

#[test]
fn a_killed_job_says_where_it_left_its_files() {
    let failure = failure_of(&killed(Some(JobStagingDebt { directories: vec![path("/mnt/nas/.diogenes-staging-1")] })));
    assert!(failure.remedy.expect("something is left").contains("/mnt/nas/.diogenes-staging-1"));
    assert_eq!(failure_of(&killed(None)).remedy, None, "nothing is left, so there is nothing to do");
}

/// What could not be removed is told beside why the job failed, not instead of
/// it, and whether or not there was other advice to give.
#[test]
fn a_failed_job_says_what_it_left_behind() {
    let site = JobSyscallSite { call: JobSyscall::Write, path: path("/mnt/nas/big") };
    let no_advice = JobError::Io { site, error: "No space left on device".to_owned() };
    let advice = JobError::ArchiveDamaged { archive: path("a.zip"), what: "unexpected end of data".to_owned() };
    for error in [no_advice, advice] {
        let alone = failure_of(&failed(error.clone()));
        let with_debris = failure_of(&failed_leaving(error, vec![path("/mnt/nas/.diogenes-staging-1")]));
        assert_eq!(with_debris.what, alone.what);
        let remedy = with_debris.remedy.expect("something is left");
        assert!(remedy.starts_with(alone.remedy.as_deref().unwrap_or("")), "{remedy}");
        assert!(remedy.contains("/mnt/nas/.diogenes-staging-1"), "{remedy}");
    }
}

#[test]
fn a_changed_archive_is_named() {
    let (listed, found) = (samples::fingerprint(), samples::fingerprint());
    let failure = failure_of(&failed(JobError::ArchiveChangedSinceListed { archive: path("a.zip"), listed, found }));
    assert_eq!(failure.to, label("a.zip"));

    let failure = failure_of(&failed(JobError::ListingNoLongerMatches { archive: path("a.zip"), wanted: samples::entry_ref(), found: None }));
    assert!(failure.what.contains("41"), "{failure:?}");
}

/// 0068 section 2: the archive has not been changed, and to close it and open it again would be no help. Where the name leads is
/// for the log.
#[test]
fn a_name_that_leads_elsewhere_is_not_said_to_be_changed() {
    let place = |path: &str| JobWireOsString::Unix(path.as_bytes().to_vec());
    let end = failed(JobError::ArchiveLeadsElsewhere { archive: path("/dl/latest.zip"), held_to: place("/srv/old.zip"), found: place("/srv/new.zip") });
    let failure = failure_of(&end);
    assert_eq!(failure.what, "This name leads to another file now than to the one that was opened, so nothing was done with it.");
    assert_eq!(failure.to, label("/dl/latest.zip"));
    assert_eq!(failure.remedy.as_deref(), Some("To use the file that it leads to now, open that and try once more."));
    assert!(!format!("{failure:?}").contains("/srv"), "{failure:?}");
    assert_eq!(diagnosis(&end).unwrap(), "“/dl/latest.zip” leads to “/srv/new.zip” now, and the open archive is “/srv/old.zip”");
}

/// "The error *is* the `passed_over` list" (0007 D4.2): each candidate, with
/// its own text. In the log: a person is told what they come to.
#[test]
fn when_nothing_opens_it_every_refusal_is_logged() {
    let refusals = samples::refusals();
    let count = refusals.len();
    let passed_over = refusals.into_iter().map(|refusal| (samples::backend(), refusal)).collect();
    let end = failed(JobError::NoBackendAccepted { archive: path("a.rar"), passed_over });
    failure_of(&end);
    let diagnosis = diagnosis(&end).unwrap();
    assert_eq!(diagnosis.matches("libarchive: ").count(), count, "{diagnosis}");
    for own_text in [
        "cannot open shared object file",
        "feature kde-kio-archive is off",
        "at byte 512 (bad header checksum)",
        "Ppmd",
        "Cannot allocate memory",
        "read 3 bytes of 4",
        "it crashed twice",
        "nobody is there to answer",
    ] {
        assert!(diagnosis.contains(own_text), "{own_text:?} is missing from: {diagnosis}");
    }

    failure_of(&failed(JobError::NoBackendAccepted { archive: path("a.rar"), passed_over: Vec::new() }));
}

/// Three people with three things to do: one opened the wrong file, one has half
/// of it, one needs another app.
#[test]
fn when_nothing_opens_it_the_advice_fits_the_refusals() {
    let refused = |refusals: Vec<BackendRefusal>| {
        let passed_over = refusals.into_iter().map(|refusal| (samples::backend(), refusal)).collect();
        failure_of(&failed(JobError::NoBackendAccepted { archive: path("a"), passed_over }))
    };
    let not_offered = |verb| BackendRefusal::NotOffered { verb, format: samples::tar_zst() };

    let wrong_file = refused(vec![BackendRefusal::NotThisFormat, BackendRefusal::NotThisFormat]);
    assert!(wrong_file.what.contains("does not look like an archive"), "{wrong_file:?}");
    assert!(wrong_file.remedy.unwrap().contains("the file you meant"));

    let damaged = refused(vec![BackendRefusal::NotThisFormat, BackendRefusal::Malformed { what: "libarchive: at offset 7".to_owned(), at: None }]);
    assert!(damaged.what.contains("damaged"), "{damaged:?}");
    assert!(damaged.remedy.unwrap().contains("get it again"));

    for another_kind in [refused(vec![]), refused(vec![not_offered(ArchiveVerb::List)])] {
        assert!(another_kind.what.contains("cannot open this kind of archive"), "{another_kind:?}");
        assert!(another_kind.remedy.unwrap().contains("Another app"));
    }
    for (feature, says) in [
        (ArchiveFeature::MultiVolume, "is one of several parts"),
        (ArchiveFeature::Encryption(ArchiveEncryptionScheme::Rar5Aes), "is encrypted with RAR 5’s AES"),
        (ArchiveFeature::Encryption(ArchiveEncryptionScheme::EncryptedHeaders), "does not say what is in it without a password"),
        (ArchiveFeature::Method(EntryCompressionMethod::Other("WavPack".to_owned())), "uses the compression method “WavPack”"),
    ] {
        let needs_more = refused(vec![BackendRefusal::NotThisFormat, BackendRefusal::Unsupported(feature)]);
        assert!(needs_more.what.contains(says), "{needs_more:?}");
        assert!(needs_more.remedy.unwrap().contains("Another app"));
    }
    // What only the backend has words for is not repeated.
    let of_its_own = refused(vec![BackendRefusal::Unsupported(ArchiveFeature::Other("what libarchive lacks".to_owned()))]);
    assert_eq!(of_its_own.remedy, None, "{of_its_own:?}");
    let crashed = refused(vec![BackendRefusal::Excluded(samples::exclusion())]);
    assert!(crashed.what.contains("it crashed twice") && !crashed.what.contains("turned off"), "{crashed:?}");
    assert!(crashed.remedy.unwrap().contains("Another app"));
    let forbidden = BackendExclusion { origin: BackendExclusionOrigin::Distribution, ..samples::exclusion() };
    let forbidden = refused(vec![BackendRefusal::Excluded(forbidden)]);
    assert!(forbidden.what.contains("turned off"), "{forbidden:?}");
    // It opened, and is of a kind that can.
    let cannot_change_it = refused(vec![not_offered(ArchiveVerb::Rewrite)]);
    assert!(!cannot_change_it.what.contains("this kind of archive"), "{cannot_change_it:?}");
}

/// 0024 item 3, to the letter.
#[test]
fn a_disputed_archive_can_be_opened_anyway_if_there_is_something_to_open() {
    let disputed = |entries: &[u64]| {
        let reading = |(at, entries): (usize, &u64)| ArchiveReading { directory: JobArchiveCentralDirectory { offset: at as u64, len: 46 }, entries: *entries };
        let dispute = ArchiveDispute { what: "offset 7 and offset 9".to_owned(), readings: entries.iter().enumerate().map(reading).collect() };
        failed(JobError::ArchiveDisputed { archive: path("a.zip"), by: samples::backend(), asked: ArchiveReadingChoice::Undisputed, dispute: Box::new(dispute) })
    };
    const TWO_WAYS: &str = "This archive describes its contents in more than one way, and other apps may show different files.";
    const GET_IT: &str = "If it was downloaded or copied, get it again.";
    const ANYWAY: &str = " If you know where it came from, you can open it anyway.";

    let two = failure_of(&disputed(&[2, 1]));
    assert_eq!(two.what, format!("{TWO_WAYS} One description has 2 items, another has 1."));
    assert_eq!(two.remedy, Some(format!("{GET_IT}{ANYWAY}")));
    assert_eq!((two.to, two.way_past), (label("a.zip"), Some(JobFailureWayPast::OpenPreferredReading)));

    let one = failure_of(&disputed(&[1]));
    assert_eq!((one.what, one.way_past), (TWO_WAYS.to_owned(), Some(JobFailureWayPast::OpenPreferredReading)));
    assert!(failure_of(&disputed(&[1, 5, 0])).what.ends_with("One description has 1 item, another has 5, another has 0."));

    let none = failure_of(&disputed(&[]));
    assert_eq!((none.what, none.remedy, none.way_past), (TWO_WAYS.to_owned(), Some(GET_IT.to_owned()), None));

    let diagnosis = diagnosis(&disputed(&[2, 1])).unwrap();
    for detail in ["libarchive", "Undisputed", "offset 7 and offset 9", "the directory at offset 0 (46 bytes; entries: 2)"] {
        assert!(diagnosis.contains(detail), "{detail:?} is missing from: {diagnosis}");
    }
}

/// Which file it was: a job opens others too.
#[test]
fn an_archive_that_cannot_be_opened_is_called_the_archive() {
    let not_opened = failed(JobError::ArchiveNotOpened { archive: path("/mnt/nas/a.zip"), error: "No such file or directory (os error 2)".to_owned() });
    let failure = failure_of(&not_opened);
    assert_eq!(failure.what, "The archive could not be opened: No such file or directory.");
    assert_eq!(failure.to, label("/mnt/nas/a.zip"));
    assert!(failure.remedy.unwrap().contains("where it should be"));
    assert!(diagnosis(&not_opened).unwrap().contains("(os error 2)"));
}

#[test]
fn a_file_that_cannot_be_opened_says_what_to_look_at() {
    let failure = |call| {
        let site = JobSyscallSite { call, path: path("/mnt/nas/a.zip") };
        failure_of(&failed(JobError::Io { site, error: "No such file or directory (os error 2)".to_owned() }))
    };
    let missing = failure(JobSyscall::Open);
    assert!(missing.what.contains("No such file"), "{missing:?}");
    assert_eq!(missing.to, label("/mnt/nas/a.zip"));
    assert!(missing.remedy.is_some());
    assert_eq!(failure(JobSyscall::Read).remedy, None, "nothing that would surely help");
}

/// What is being written has another name until it is whole. The log has that one.
#[test]
fn no_person_reads_what_an_unfinished_file_is_called() {
    let staged = "/mnt/nas/.diogenes-staging-00000000000000000000000000000abc/3.part";
    let site = || JobSyscallSite { call: JobSyscall::Write, path: path(staged) };
    let full = failed(JobError::Io { site: site(), error: "No space left on device (os error 28)".to_owned() });
    assert_eq!(failure_of(&full).to, label("/mnt/nas"));
    assert!(diagnosis(&full).unwrap().contains(staged));
    let stuck = ArchiveJobEnd::not_started(JobStartError::DestinationDeviceStuck { stuck: JobId(1), site: site() });
    assert_eq!(failure_of(&stuck).to, label("/mnt/nas"));
}

#[test]
fn an_errors_number_is_for_the_log_and_not_for_a_person() {
    let failure = |error: &str| {
        let site = JobSyscallSite { call: JobSyscall::Open, path: path("/mnt/nas/a.zip") };
        failed(JobError::Io { site, error: error.to_owned() })
    };
    let missing = failure("No such file or directory (os error 2)");
    assert_eq!(failure_of(&missing).what, "A file could not be opened: No such file or directory.");
    let diagnosis = diagnosis(&missing).unwrap();
    assert!(diagnosis.contains("(os error 2)") && diagnosis.contains("/mnt/nas/a.zip"), "{diagnosis}");
    // Windows ends a sentence before the number, and some errors have only one.
    assert_eq!(failure_of(&failure("Access is denied. (os error 5)")).what, "A file could not be opened: Access is denied.");
    for whole in ["it is a folder (and no archive)", " (os error 5)"] {
        assert!(failure_of(&failure(whole)).what.contains(whole), "{whole}");
    }
    let not_written = failure_of(&ArchiveJobEnd::not_started(JobStartError::JournalNotWritten { journal: path("/state/1.journal"), error: "Read-only file system (os error 30)".to_owned() }));
    assert!(!not_written.what.contains("os error"), "{not_written:?}");
}

#[test]
fn a_hand_off_that_failed_shows_both_views_in_the_log() {
    let end = failed(JobError::HandOffNotVerified {
        from: Box::new(samples::seal()),
        why: Box::new(samples::refusals().remove(5)),
        to: samples::delegate(),
        entry: samples::entry_ref(),
        matches: 2,
    });
    assert!(failure_of(&end).what.contains("do not show the same entries"));
    let diagnosis = diagnosis(&end).unwrap();
    for part in ["libarchive", "Ppmd", "macos-ditto", "2 of its entries"] {
        assert!(diagnosis.contains(part), "{part:?} is missing from: {diagnosis}");
    }
}

#[test]
fn other_errors_carry_the_text_they_were_given() {
    let delegate = ArchiveDelegateId("gnome-autoar".to_owned());
    let end = failed(JobError::DelegateResultDiffers { delegate, difference: "3 files are missing".to_owned() });
    assert!(failure_of(&end).what.contains("3 files are missing"));
    assert!(diagnosis(&end).unwrap().contains("gnome-autoar"));

    // A backend's, which may hold anything.
    let end = failed(JobError::ArchiveDamaged { archive: path("a.zip"), what: "unexpected end at offset 7".to_owned() });
    assert!(failure_of(&end).what.contains("damaged"));
    assert!(diagnosis(&end).unwrap().contains("unexpected end at offset 7"));

    let site = JobSyscallSite { call: JobSyscall::Write, path: path("/x/b") };
    let failure = failure_of(&failed(JobError::Io { site, error: "No space left on device".to_owned() }));
    assert!(failure.what.contains("Writing") && failure.what.contains("No space left on device"), "{failure:?}");
    assert_eq!(failure.to, label("/x/b"));
}

/// 0036 section 4. The words of a page and of a script.
#[test]
fn a_job_that_would_make_too_much_says_the_numbers_and_what_to_do() {
    let folders = |entries, folders, is_all| failure_of(&failed(JobError::MakesTooManyFolders { archive: path("/x/a.zip"), entries, folders, is_all }));
    let whole = folders(200, 380_000, true);
    assert_eq!(whole.what, "This archive makes 380,000 folders that it does not list, for 200 items. Nothing was extracted.");
    assert_eq!((whole.to, whole.remedy.as_deref()), (label("/x/a.zip"), Some("If you trust it, allow it to make many folders.")));
    assert!(folders(1, 1_000_000, true).what.contains("1,000,000 folders that it does not list, for 1 item."));
    assert_eq!(folders(6, 10_000, false).what, "This archive makes more than 10,000 folders that it does not list, for its first 6 items. It was stopped there.");

    let room = |destination, bytes, free_files, free_bytes| {
        let makes = JobMakes { entries: 200, files: 200, folders: 380_000, unlisted_folders: 0, bytes };
        failed(JobError::NotEnoughRoom { destination: path(destination), makes, free_files, free_bytes })
    };
    let bytes = failure_of(&room("/mnt/Backup", Some(1_600_000_000), Some(1), Some(900_000_000)));
    assert_eq!(bytes.what, "Extracting this takes 1.6 GB, and “Backup” has 900.0 MB free. Nothing was extracted.");
    assert_eq!((bytes.to, bytes.remedy.as_deref()), (label("/mnt/Backup"), Some("Free some space, or choose another disk.")));
    let end = room("/", Some(5), Some(262_000), Some(5));
    assert_eq!(failure_of(&end).what, "Extracting this makes 380,200 files and folders, and “/” has room for 262,000 more. Nothing was extracted.");
    let one = JobMakes { entries: 1, files: 1, folders: 0, unlisted_folders: 0, bytes: Some(5) };
    let one = failure_of(&failed(JobError::NotEnoughRoom { destination: path("/mnt/Backup"), makes: one, free_files: Some(0), free_bytes: Some(5) }));
    assert_eq!(one.what, "Extracting this makes a file or folder, and “Backup” has room for no more. Nothing was extracted.");
    let diagnosis = diagnosis(&end).unwrap();
    assert!(diagnosis.contains("380000 folders") && diagnosis.contains("262000 files"), "{diagnosis}");

    let sizes = [(1, "1 byte"), (999, "999 bytes"), (1000, "1.0 kB"), (999_949, "999.9 kB"), (999_950, "1.0 MB"), (u64::MAX, "18.4 EB")];
    for (bytes, words) in sizes {
        let what = failure_of(&room("/x", Some(u64::MAX), None, Some(bytes.min(u64::MAX - 1)))).what;
        assert!(what.contains(&format!("has {words} free")), "{bytes}: {what}");
    }
}

#[test]
fn a_missing_password_names_the_entry_or_else_the_archive() {
    let required = |for_entry| failure_of(&failed(JobError::PasswordRequired { archive: path("a.7z"), for_entry }));
    assert_eq!(required(Some(samples::path())).to, label(&samples::path().decoded));
    assert_eq!(required(None).to, label("a.7z"));
}

/// 0008 §5: "say which name now holds which file".
#[test]
fn a_replace_that_failed_says_where_each_file_is() {
    let failure = failure_of(&failed(JobError::ReplaceLeftOriginal {
        archive: path("a.zip"),
        staged: path(".staged/a.zip"),
        error: "in use".to_owned(),
    }));
    assert!(failure.what.contains("untouched"), "{failure:?}");
    assert!(failure.remedy.expect("there is a file to rescue").contains(".staged/a.zip"));

    let vacant = |original| {
        let error = JobError::ReplaceLeftNameVacant { archive: path("a.zip"), original, staged: path(".staged/a.zip"), error: "1177".to_owned() };
        failure_of(&failed(error)).remedy.expect("there is a file to rescue")
    };
    let remedy = vacant(Some(path("a.zip~")));
    assert!(remedy.contains("a.zip~") && remedy.contains(".staged/a.zip"), "{remedy}");
    assert!(vacant(None).contains(".staged/a.zip"));
}
