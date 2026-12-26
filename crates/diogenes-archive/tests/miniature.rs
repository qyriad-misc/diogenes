//! The contract the traits' documentation states, held to by the toy
//! implementation of each, through trait objects alone.

use std::io::{self, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend, ToyArchiveDelegate, ToyArchiveSource, ToyCompanionSource, ToyDestinationApplier, toy_format};
use diogenes_archive::{
    ArchiveBackend, ArchiveError, ArchiveIndexedReader, ArchiveListingDigest, ArchiveOperationDelegate, ArchiveRewriter, ArchiveSecrets,
    ArchiveSequentialReader, ArchiveSession, ArchiveSink, ArchiveSource, ArchiveSourceReader, ArchiveWholeVerb, ArchiveWriter,
    BackendAttemptError, DestinationApplier, JobCancelled, JobChildToken, JobStageContext, JobStageControl, JobStageCounters, JobSyscallToken,
};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveContentsFacts, ArchiveCreateOptions, ArchiveListing, ArchiveEncryptionExtent, ArchiveEncryptionScheme, ArchiveFeature, ArchiveListingSeal,
    ArchiveModifiability, ArchiveOpenOptions, ArchiveReported,
    ArchiveVerb, BackendRefusal, EntryCompanionRole, EntryIndependence, EntryMetadataFacet, EntryMetadataSurface, EntryRecord, EntryRef,
    EntryUnixAttributes,
};
use diogenes_job_model::{
    JobPassword, JobPromptAnswer, JobPromptQuestion, JobPromptScope, JobSyscall, JobSyscallSite, JobTimestamp, JobWireOsString, JobWirePath,
};
use diogenes_job_proto::{DestinationApplied, JobDiagnostic, JobStagingPlan};

/// 0007 D3 "as written": every trait can be an object, those a job moves
/// between threads are `Send`, and those it shares are `Sync`.
#[test]
fn the_traits_are_object_safe_and_as_thread_safe_as_ruled() {
    fn send<T: ?Sized + Send>() {}
    fn shared<T: ?Sized + Send + Sync>() {}

    shared::<dyn ArchiveBackend>();
    shared::<dyn ArchiveOperationDelegate>();
    shared::<dyn DestinationApplier>();
    shared::<dyn ArchiveSource>();
    shared::<JobStageContext>();
    send::<dyn ArchiveSession>();
    send::<dyn ArchiveIndexedReader>();
    send::<dyn ArchiveSequentialReader>();
    send::<dyn ArchiveWriter>();
    send::<dyn ArchiveRewriter>();
    send::<dyn ArchiveSourceReader>();
}

// ---- listing ---------------------------------------------------------------

#[test]
fn a_listing_has_every_record_once_in_order_and_its_seal_counts_them() {
    let archive = ToyArchive::independent().folder("d/").file("same", "old").file("same", "new").link("l", "d/x");
    let mut session = open(&archive.to_bytes());
    assert_eq!(session.facts().contents.known().unwrap().anomalies, [ArchiveAnomaly::DuplicateNames { count: 2 }]);

    let (records, seal) = list(&mut *session);

    let named: Vec<(u64, &str)> = records.iter().map(|record| (record.ordinal, record.metadata.path.decoded.as_str())).collect();
    assert_eq!(named, [(0, "d/"), (1, "same"), (2, "same"), (3, "l")]);
    assert_ne!(records[1].check, records[2].check, "one name, two entries");

    let mut digest = ArchiveListingDigest::new();
    records.iter().for_each(|record| digest.add(record));
    assert_eq!((seal.entries, seal.digest), (4, digest.digest()));
}

/// 0037 item 1: what the facts leave open is in the listing, and what they say is said again.
#[test]
fn a_listing_says_what_is_true_of_all_entries_whether_or_not_that_was_known_before() {
    let archive = ToyArchive::sequential().file("same", "old").file("same", "new").to_bytes();
    let cx = JobStageContext::detached();
    let findings = |backend: ToyArchiveBackend| {
        let mut session = backend.open(&ToyArchiveSource::new(archive.clone()), &ArchiveOpenOptions::default(), &cx).unwrap();
        let known = session.facts().contents.clone();
        (known, session.list(&mut |_| ControlFlow::Continue(()), &cx).unwrap().findings)
    };
    let (known, listed) = findings(ToyArchiveBackend::new("toy"));
    assert_eq!(listed.anomalies, [ArchiveAnomaly::DuplicateNames { count: 2 }]);
    assert_eq!(known, ArchiveContentsFacts::Known(listed.clone()));
    assert_eq!(findings(ToyArchiveBackend::new("toy").learning_contents_by_listing()), (ArchiveContentsFacts::AfterAllEntries, listed));
}

/// 0007 D5: ordinals and checks reproduce across re-opens, or no later job can
/// address an entry.
#[test]
fn opening_the_same_bytes_again_gives_the_same_seal() {
    let bytes = ToyArchive::sequential().file("a", "1").file("b", "2").to_bytes();
    assert_eq!(list(&mut *open(&bytes)), list(&mut *open(&bytes)));

    let other = ToyArchive::sequential().file("b", "2").file("a", "1").to_bytes();
    assert_ne!(list(&mut *open(&bytes)).1.digest, list(&mut *open(&other)).1.digest, "the order is part of a listing");
}

#[test]
fn a_listing_that_was_stopped_has_no_seal() {
    let mut session = open(&ToyArchive::independent().file("a", "").file("b", "").to_bytes());
    let mut seen = 0;
    let stopped = session.list(&mut |_| { seen += 1; ControlFlow::Break(()) }, &JobStageContext::detached());
    assert_eq!(stopped, Err(ArchiveError::ListingStopped));
    assert_eq!(seen, 1);
}

// ---- opening and refusing ----------------------------------------------------

#[test]
fn a_refusal_says_whether_it_is_not_this_format_or_a_broken_one() {
    let whole = ToyArchive::independent().file("a", "contents").to_bytes();

    assert_eq!(refusal(b"PK\x03\x04 and so on"), BackendRefusal::NotThisFormat);
    assert_eq!(refusal(b""), BackendRefusal::NotThisFormat);
    for cut in [whole.len() - 1, whole.len() - 3, 10] {
        assert!(matches!(refusal(&whole[..cut]), BackendRefusal::Malformed { at: Some(_), .. }), "cut to {cut}");
    }
}

/// 0007 D4.2, 0016 item 1: a dead disk stops the chain and is not a refusal, and
/// certainly not one that calls the archive damaged.
#[test]
fn an_error_of_the_source_is_not_a_refusal() {
    #[derive(Debug)]
    struct DeadShare;
    impl ArchiveSource for DeadShare {
        fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
            Ok(Box::new(DeadShareReader))
        }
        fn local_path(&self) -> Option<&Path> {
            None
        }
        fn len(&self) -> u64 {
            1000
        }
        fn modified(&self) -> Option<JobTimestamp> {
            None
        }
    }
    #[derive(Debug)]
    struct DeadShareReader;
    impl Read for DeadShareReader {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            let site = JobSyscallSite { call: JobSyscall::Read, path: wire("/mnt/nas/a.toy".as_ref()) };
            Err(ArchiveError::io(site, &io::Error::other("host is down")).into())
        }
    }
    impl Seek for DeadShareReader {
        fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
            Ok(0)
        }
    }
    impl ArchiveSourceReader for DeadShareReader {
        fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
            Ok(Box::new(Self))
        }
    }

    let failed = ToyArchiveBackend::new("toy").open(&DeadShare, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap_err();
    let BackendAttemptError::Io { site, error } = failed else { panic!("{failed:?}") };
    assert_eq!((site.call, site.path, error.as_str()), (JobSyscall::Read, wire("/mnt/nas/a.toy".as_ref()), "host is down"));
}

/// A seal says of the archive what the source said, its time included, so that
/// nobody has to correct one afterwards (0016 item 9).
#[test]
fn a_seal_has_the_archives_time_from_the_source() {
    #[derive(Debug)]
    struct Dated(ToyArchiveSource);
    impl ArchiveSource for Dated {
        fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
            self.0.open_seekable()
        }
        fn local_path(&self) -> Option<&Path> {
            None
        }
        fn len(&self) -> u64 {
            self.0.len()
        }
        fn modified(&self) -> Option<JobTimestamp> {
            Some(JobTimestamp { seconds: 1_766_660_000, nanos: 5 })
        }
    }

    let source = Dated(ToyArchiveSource::new(ToyArchive::independent().file("a", "").to_bytes()));
    let mut session = ToyArchiveBackend::new("toy").open(&source, &ArchiveOpenOptions::default(), &JobStageContext::detached()).unwrap();
    let (_, seal) = list(&mut *session);
    assert_eq!((seal.archive.size, seal.archive.modified), (source.len(), source.modified()));
}

/// 0007 D3 gives `create` and `begin_rewrite` defaults; they name the format.
#[test]
fn a_backend_that_only_reads_declines_to_write_by_default() {
    #[derive(Debug)]
    struct ReadsOnlySession(Box<dyn ArchiveSession>);
    impl ArchiveSession for ReadsOnlySession {
        fn facts(&self) -> &diogenes_archive_model::ArchiveSessionFacts {
            self.0.facts()
        }
        fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError> {
            self.0.list(sink, cx)
        }
        fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
            self.0.indexed()
        }
        fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
            self.0.try_clone()
        }
        fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
            self.0.into_sequential()
        }
    }
    impl ArchiveBackend for ReadsOnlyBackend {
        fn id(&self) -> diogenes_archive_model::BackendId {
            self.0.id()
        }
        fn presence(&self) -> Result<diogenes_archive_model::BackendPresence, BackendRefusal> {
            self.0.presence()
        }
        fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
            Ok(Box::new(ReadsOnlySession(self.0.open(source, options, cx)?)))
        }
        fn self_test(&self, cx: &JobStageContext) -> diogenes_archive_model::BackendSelfTestReport {
            self.0.self_test(cx)
        }
    }
    #[derive(Debug)]
    struct ReadsOnlyBackend(ToyArchiveBackend);

    let backend = ReadsOnlyBackend(ToyArchiveBackend::new("reads-only"));
    let cx = JobStageContext::detached();
    let sink = ArchiveSink { archive: wire("/nowhere".as_ref()), format: toy_format() };
    let options = ArchiveCreateOptions::default();

    let declined = backend.create(&sink, &options, &cx).unwrap_err();
    assert_eq!(declined, BackendRefusal::NotOffered { verb: ArchiveVerb::Create, format: toy_format() }.into());

    let source = ToyArchiveSource::new(ToyArchive::independent().to_bytes());
    let mut session = backend.open(&source, &ArchiveOpenOptions::default(), &cx).unwrap();
    let declined = session.begin_rewrite(&sink, &options, &cx).unwrap_err();
    assert_eq!(declined, BackendRefusal::NotOffered { verb: ArchiveVerb::Rewrite, format: toy_format() }.into());
}

// ---- reading -------------------------------------------------------------------

#[test]
fn entries_are_read_in_any_order_and_by_ordinal_not_by_name() {
    let mut session = open(&ToyArchive::independent().file("same", "old").file("same", "new").to_bytes());
    let refs = refs(&mut *session);
    let reader = session.indexed().expect("independent entries can be read in any order");
    assert_eq!(read(reader, &refs[1], &ArchiveSecrets::NotAsked).unwrap(), b"new");
    assert_eq!(read(reader, &refs[0], &ArchiveSecrets::NotAsked).unwrap(), b"old");
    assert_eq!(read(reader, &refs[1], &ArchiveSecrets::NotAsked).unwrap(), b"new", "repeatedly");
}

/// 0016 item 9: a job that was given one `EntryRef` learns what the entry is
/// without a listing.
#[test]
fn an_entrys_record_is_the_one_the_listing_gave() {
    let mut session = open(&ToyArchive::independent().file("same", "old").folder("d/").file("same", "new").to_bytes());
    let (records, _) = list(&mut *session);
    for record in &records {
        let wanted = EntryRef { ordinal: record.ordinal, check: record.check.clone() };
        assert_eq!(session.indexed().unwrap().record(&wanted).as_ref(), Ok(record));
    }

    let swapped = EntryRef { ordinal: 0, check: records[2].check.clone() };
    assert!(matches!(session.indexed().unwrap().record(&swapped), Err(ArchiveError::EntryDoesNotMatch(_))));
}

#[test]
fn a_reference_to_another_entry_is_an_error_and_never_a_guess() {
    let mut session = open(&ToyArchive::independent().file("a", "1").file("b", "2").to_bytes());
    let refs = refs(&mut *session);
    let reader = session.indexed().unwrap();

    let swapped = EntryRef { ordinal: 0, check: refs[1].check.clone() };
    let Err(ArchiveError::EntryDoesNotMatch(mismatch)) = read(reader, &swapped, &ArchiveSecrets::NotAsked) else { panic!() };
    assert_eq!((mismatch.wanted, mismatch.found), (swapped, Some(refs[0].check.clone())));

    let beyond = EntryRef { ordinal: 2, check: refs[1].check.clone() };
    let Err(ArchiveError::EntryDoesNotMatch(mismatch)) = read(reader, &beyond, &ArchiveSecrets::NotAsked) else { panic!() };
    assert_eq!(mismatch.found, None);
}

/// 0008 §4's fan-out: a handle for each worker, none disturbing another.
#[test]
fn clones_read_at_the_same_time_on_threads_of_their_own() {
    let contents: Vec<Vec<u8>> = (0..8_u8).map(|n| vec![n; 100_000]).collect();
    let archive = contents.iter().enumerate().fold(ToyArchive::independent(), |archive, (n, data)| archive.file(format!("{n}"), data));
    let mut session = open(&archive.to_bytes());
    let refs = refs(&mut *session);

    std::thread::scope(|scope| {
        for (entry, expected) in refs.iter().zip(&contents) {
            let mut clone = session.try_clone().unwrap();
            scope.spawn(move || assert_eq!(&read(clone.indexed().unwrap(), entry, &ArchiveSecrets::NotAsked).unwrap(), expected));
        }
    });
}

#[test]
fn a_sequential_archive_has_no_index_and_reads_through_once_skipping_what_is_not_read() {
    let mut session = open(&ToyArchive::sequential().file("a", "first").file("b", "second").file("c", "third").to_bytes());
    assert_eq!(session.facts().independence, EntryIndependence::Sequential);
    assert!(session.indexed().is_none());
    let (listed, _) = list(&mut *session);

    let mut entries = session.into_sequential().unwrap();
    let (first, _unread) = entries.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap();
    let (second, data) = entries.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap();
    let mut half = [0; 3];
    data.read_exact(&mut half).unwrap();
    assert_eq!(&half, b"sec");
    let (third, data) = entries.next_entry(&ArchiveSecrets::NotAsked).unwrap().unwrap();
    assert_eq!(io::read_to_string(data).unwrap(), "third");
    assert!(entries.next_entry(&ArchiveSecrets::NotAsked).unwrap().is_none());

    assert_eq!([first, second, third].as_slice(), listed, "the records a listing gives");
}

#[test]
fn damaged_data_is_an_error_at_its_end_and_not_a_short_file() {
    let mut bytes = ToyArchive::independent().file("a", "contents").to_bytes();
    let last_of_data = bytes.len() - 2;
    bytes[last_of_data] ^= 1;

    let mut session = open(&bytes);
    let refs = refs(&mut *session);
    let damaged = read(session.indexed().unwrap(), &refs[0], &ArchiveSecrets::NotAsked).unwrap_err();
    assert_eq!(damaged, ArchiveError::Damaged { what: "the contents of “a” do not match their checksum".to_owned() });
}

#[test]
fn an_error_from_a_decoder_is_damage_and_a_typed_one_is_itself() {
    let from_a_decoder = io::Error::new(io::ErrorKind::InvalidData, "corrupt deflate stream");
    assert_eq!(ArchiveError::from_read_error(from_a_decoder), ArchiveError::Damaged { what: "corrupt deflate stream".to_owned() });
    assert_eq!(ArchiveError::from_read_error(ArchiveError::Cancelled.into()), ArchiveError::Cancelled);
}

/// A decoder may wrap what it was given. A cancel or a dead disk inside must not
/// come out as a damaged archive.
#[test]
fn what_a_decoder_wrapped_is_found() {
    let wrapped = |inside: io::Error| io::Error::new(io::ErrorKind::InvalidData, io::Error::other(inside));
    assert_eq!(ArchiveError::from_read_error(wrapped(ArchiveError::Cancelled.into())), ArchiveError::Cancelled);

    for from_the_system in [io::Error::from_raw_os_error(5), wrapped(io::Error::from_raw_os_error(5))] {
        let error = ArchiveError::from_read_error(from_the_system);
        assert!(matches!(error, ArchiveError::FacilityFailed { .. }), "{error:?}");
    }
}

// ---- passwords -------------------------------------------------------------------

#[test]
fn a_locked_entry_wants_the_right_password() {
    let mut session = open(&ToyArchive::independent().locked_file("a", "secret contents", "hunter2").to_bytes());
    let refs = refs(&mut *session);
    let reader = session.indexed().unwrap();

    for not_it in [ArchiveSecrets::NotAsked, ArchiveSecrets::Declined, password("hunter3")] {
        let Err(ArchiveError::PasswordRequired { for_entry: Some(entry) }) = read(reader, &refs[0], &not_it) else { panic!("{not_it:?}") };
        assert_eq!(entry.decoded, "a");
    }
    assert_eq!(read(reader, &refs[0], &password("hunter2")).unwrap(), b"secret contents");
}

/// 0008 §3: a sequential job parks for a password, and an unattended one skips.
#[test]
fn a_sequential_reader_waits_at_a_locked_entry_until_there_is_an_answer() {
    let archive = ToyArchive::sequential().locked_file("a", "one", "k").locked_file("b", "two", "k").file("c", "three");
    let mut entries = open(&archive.to_bytes()).into_sequential().unwrap();

    for not_yet in [ArchiveSecrets::NotAsked, password("wrong")] {
        assert!(matches!(entries.next_entry(&not_yet), Err(ArchiveError::PasswordRequired { .. })));
    }
    let (record, data) = entries.next_entry(&password("k")).unwrap().unwrap();
    assert_eq!((record.ordinal, io::read_to_string(data).unwrap()), (0, "one".to_owned()));

    let (record, data) = entries.next_entry(&ArchiveSecrets::Declined).unwrap().unwrap();
    assert_eq!(record.ordinal, 1);
    let locked = ArchiveError::from_read_error(io::read_to_string(data).unwrap_err());
    assert!(matches!(locked, ArchiveError::PasswordRequired { .. }));

    let (record, data) = entries.next_entry(&ArchiveSecrets::Declined).unwrap().unwrap();
    assert_eq!((record.ordinal, io::read_to_string(data).unwrap()), (2, "three".to_owned()));
}

/// 0007 D4.2: an archive whose names are locked asks while it is opened, and
/// stops the chain if nobody answers.
#[test]
fn an_archive_locked_as_a_whole_asks_before_it_opens() {
    let archive = ToyArchive::independent().file("a", "one").locked_file("b", "two", "k");
    let locked = archive.locked_as_a_whole("k");
    let source = ToyArchiveSource::new(locked.as_slice());
    let opened = |answers: &[&str]| {
        let asked = Arc::new(Answers { left: answers.iter().rev().map(|answer| (*answer).to_owned()).collect::<Vec<_>>().into(), attempts: Vec::new().into() });
        let cx = JobStageContext::new(Arc::default(), asked.clone());
        let opened = ToyArchiveBackend::new("toy").open(&source, &ArchiveOpenOptions::default(), &cx);
        (opened, asked.attempts.lock().unwrap().clone())
    };

    assert_eq!(opened(&[]).0.err(), Some(BackendAttemptError::PasswordRequired), "dismissed");
    assert_eq!(opened(&["wrong"]).0.err(), Some(BackendAttemptError::PasswordRequired), "wrong, then dismissed");

    let (session, attempts) = opened(&["wrong", "k"]);
    assert_eq!(attempts, [1, 2]);
    let mut session = session.unwrap();
    assert_eq!(session.facts().encryption, ArchiveReported::Reported(ArchiveEncryptionExtent::Headers));
    assert!(matches!(session.facts().modifiability, ArchiveModifiability::None { .. }));
    let (records, seal) = list(&mut *session);
    assert_eq!(records.iter().map(|record| record.metadata.path.decoded.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(seal.archive.size, locked.len() as u64, "the size of the file, not of what is inside");

    // The same password opens the entry, so nobody is asked for it again.
    let refs = refs(&mut *session);
    let mut clone = session.try_clone().unwrap();
    assert_eq!(read(clone.indexed().unwrap(), &refs[1], &ArchiveSecrets::NotAsked).unwrap(), b"two");
}

#[test]
fn a_password_is_never_in_a_debug_form() {
    assert_eq!(format!("{:?}", password("hunter2")), "ArchiveSecrets::Password(<redacted>)");
}

// ---- writing ---------------------------------------------------------------------

#[test]
fn a_new_archive_reads_back_and_says_what_it_could_not_store() {
    let folder = Folder::new();
    let (cx, counters) = counting();
    let mut metadata = list(&mut *open(&ToyArchive::independent().file("a", "one").file("b", "three").to_bytes())).0;
    metadata[1].metadata.unix = ArchiveReported::Reported(EntryUnixAttributes { mode: Some(0o644), ..Default::default() });

    let sink = folder.sink("new.toy");
    let mut writer = ToyArchiveBackend::new("toy").create(&sink, &ArchiveCreateOptions::default(), &cx).unwrap();
    let first = writer.add(&metadata[0].metadata, &mut &b"one"[..], &cx).unwrap();
    let second = writer.add(&metadata[1].metadata, &mut &b"three"[..], &cx).unwrap();
    let report = writer.finish().unwrap();

    assert_eq!(first.not_stored, EntryMetadataSurface(vec![]));
    assert_eq!(second.not_stored, EntryMetadataSurface(vec![EntryMetadataFacet::UnixMode]));
    assert_eq!(report.not_stored, second.not_stored);
    assert!(report.used.method.is_some(), "the backend chose, and says what");
    assert_eq!(counters.bytes.load(Ordering::Relaxed), 0, "the engine counts, in the reader it hands over");
    assert_eq!(contents(&folder.0.join("new.toy")), [("a".to_owned(), b"one".to_vec()), ("b".to_owned(), b"three".to_vec())]);
}

/// 0016 item 9. A real format may have written the size by then, so whoever
/// drives the writer must not get it wrong unnoticed.
#[test]
fn a_file_of_another_length_than_was_promised_is_not_added() {
    let folder = Folder::new();
    let cx = JobStageContext::detached();
    let meta = list(&mut *open(&ToyArchive::independent().file("a", "one").to_bytes())).0.remove(0).metadata;
    let mut writer = ToyArchiveBackend::new("toy").create(&folder.sink("new.toy"), &ArchiveCreateOptions::default(), &cx).unwrap();
    assert!(matches!(writer.add(&meta, &mut &b"grown"[..], &cx), Err(ArchiveError::FacilityFailed { .. })));
}

#[test]
fn an_option_that_cannot_be_honoured_is_refused() {
    let scheme = ArchiveEncryptionScheme::WinZipAes;
    let options = ArchiveCreateOptions { encryption: Some(scheme.clone()), ..Default::default() };
    let sink = ArchiveSink { archive: wire("/nowhere".as_ref()), format: toy_format() };
    let refused = ToyArchiveBackend::new("toy").create(&sink, &options, &JobStageContext::detached()).unwrap_err();
    assert_eq!(refused, BackendRefusal::Unsupported(ArchiveFeature::Encryption(scheme)).into());
}

#[test]
fn an_error_opening_the_staged_archive_names_it() {
    let sink = ArchiveSink { archive: wire("/no/such/folder/new.toy".as_ref()), format: toy_format() };
    let cx = JobStageContext::detached();
    let writer = ToyArchiveBackend::new("toy").create(&sink, &ArchiveCreateOptions::default(), &cx).unwrap();
    let Err(ArchiveError::Io { site, .. }) = writer.finish() else { panic!() };
    assert_eq!((site.call, site.path), (JobSyscall::Open, sink.archive));
}

/// Deleting from an archive (0007 D3): what stays is copied as it is, without
/// its password and without its contents being counted as payload.
#[test]
fn a_rewrite_carries_entries_over_without_opening_them() {
    let folder = Folder::new();
    let (cx, counters) = counting();
    let mut session = open(&ToyArchive::independent().file("gone", "x").locked_file("kept", "secret", "k").file("same", "s").to_bytes());
    let refs = refs(&mut *session);
    let added = list(&mut *open(&ToyArchive::independent().file("added", "new").to_bytes())).0.remove(0).metadata;

    let mut rewriter = session.begin_rewrite(&folder.sink("new.toy"), &ArchiveCreateOptions::default(), &cx).unwrap();
    rewriter.carry_over(&refs[1]).unwrap();
    rewriter.carry_over(&refs[2]).unwrap();
    rewriter.add(&added, &mut &b"new"[..], &cx).unwrap();
    rewriter.finish().unwrap();
    assert_eq!(counters.bytes.load(Ordering::Relaxed), 0);

    let mut rewritten = open(&std::fs::read(folder.0.join("new.toy")).unwrap());
    let (records, _) = list(&mut *rewritten);
    let names: Vec<&str> = records.iter().map(|record| record.metadata.path.decoded.as_str()).collect();
    assert_eq!(names, ["kept", "same", "added"]);
    let kept = EntryRef { ordinal: 0, check: records[0].check.clone() };
    assert_eq!(read(rewritten.indexed().unwrap(), &kept, &password("k")).unwrap(), b"secret");

    let mut rewriter = session.begin_rewrite(&folder.sink("other.toy"), &ArchiveCreateOptions::default(), &cx).unwrap();
    let not_there = EntryRef { ordinal: 9, check: refs[0].check.clone() };
    assert!(matches!(rewriter.carry_over(&not_there), Err(ArchiveError::EntryDoesNotMatch(_))));
}

// ---- stopping ----------------------------------------------------------------------

#[test]
fn a_cancelled_job_stops_every_long_operation() {
    let folder = Folder::new();
    let archive = ToyArchive::independent().file("a", "1").file("b", "2");
    let cancelled = || cancelled_after(1);

    let mut session = open(&archive.to_bytes());
    assert_eq!(session.list(&mut |_| ControlFlow::Continue(()), &cancelled()), Err(ArchiveError::Cancelled));

    let refused = ToyArchiveBackend::new("toy").open(&ToyArchiveSource::new(archive.to_bytes()), &ArchiveOpenOptions::default(), &cancelled());
    assert_eq!(refused.err(), Some(BackendAttemptError::Cancelled));

    let refs = refs(&mut *session);
    let mut rewriter = session.begin_rewrite(&folder.sink("new.toy"), &ArchiveCreateOptions::default(), &cancelled()).unwrap();
    rewriter.carry_over(&refs[0]).unwrap();
    assert_eq!(rewriter.carry_over(&refs[1]), Err(ArchiveError::Cancelled), "by the context it was made with");
    drop(rewriter);
    assert!(!folder.0.join("new.toy").exists());

    assert!(ToyArchiveBackend::new("toy").self_test(&cancelled()).formats.is_empty(), "stopped is not tested");
}

// ---- probing --------------------------------------------------------------------------

#[test]
fn the_self_test_passes_for_every_format_offered() {
    let backend = ToyArchiveBackend::new("toy");
    let offered: Vec<_> = backend.presence().unwrap().offers.into_iter().map(|offer| offer.format).collect();
    let tested = backend.self_test(&JobStageContext::detached()).formats;
    assert_eq!(tested.iter().map(|test| test.format.clone()).collect::<Vec<_>>(), offered);
    assert!(tested.iter().all(|test| test.failure.is_none()), "{tested:?}");
}

#[test]
fn a_backend_told_to_refuse_fails_its_self_test_with_the_reason() {
    let refusing = ToyArchiveBackend::new("toy").refusing(BackendRefusal::NeedsLocalPath);
    let report = refusing.self_test(&JobStageContext::detached());
    assert_eq!(report.formats[0].failure.as_deref(), Some("Refused(NeedsLocalPath)"));
}

// ---- delegates and appliers ----------------------------------------------------------------

#[test]
fn a_delegate_does_whole_verbs_inside_staging() {
    let folder = Folder::new();
    let delegate: Box<dyn ArchiveOperationDelegate> = Box::new(ToyArchiveDelegate::new("toy-facility"));
    let (cx, counters) = counting();
    let archive = ToyArchive::independent().folder("d").file("d/a", "1").locked_file("b", "2", "k").to_bytes();
    std::fs::write(folder.0.join("in.toy"), archive).unwrap();
    std::fs::create_dir(folder.0.join("staging")).unwrap();
    let staging = JobStagingPlan { directories: vec![wire(&folder.0.join("staging"))] };

    let extract = ArchiveWholeVerb::ExtractAll { archive: wire(&folder.0.join("in.toy")), format: toy_format() };
    delegate.offers(&extract).unwrap();
    let report = delegate.run(&extract, &staging, &cx).unwrap();
    assert_eq!(report.warnings, ["“b” is locked and was left out"]);
    assert_eq!(std::fs::read(folder.0.join("staging/d/a")).unwrap(), b"1");
    assert_eq!(counters.entries.load(Ordering::Relaxed), 3, "its terms say it reports entries");

    std::fs::create_dir(folder.0.join("staging2")).unwrap();
    let staging = JobStagingPlan { directories: vec![wire(&folder.0.join("staging2"))] };
    let compress =
        ArchiveWholeVerb::Compress { inputs: vec![wire(&folder.0.join("staging/d/a"))], format: toy_format(), options: Default::default() };
    delegate.run(&compress, &staging, &cx).unwrap();
    assert_eq!(contents(&folder.0.join("staging2/archive.toy")), [("a".to_owned(), b"1".to_vec())]);
}

#[test]
fn a_delegate_does_not_write_outside_staging() {
    let folder = Folder::new();
    std::fs::write(folder.0.join("in.toy"), ToyArchive::independent().file("../out", "1").to_bytes()).unwrap();
    std::fs::create_dir(folder.0.join("staging")).unwrap();
    let staging = JobStagingPlan { directories: vec![wire(&folder.0.join("staging"))] };
    let extract = ArchiveWholeVerb::ExtractAll { archive: wire(&folder.0.join("in.toy")), format: toy_format() };

    let refused = ToyArchiveDelegate::new("toy-facility").run(&extract, &staging, &JobStageContext::detached());
    assert!(matches!(refused, Err(ArchiveError::FacilityFailed { .. })));
    assert!(!folder.0.join("out").exists());
}

#[test]
fn an_applier_carries_the_archives_marker_to_each_file() {
    let folder = Folder::new();
    let applier: Box<dyn DestinationApplier> = Box::new(ToyDestinationApplier::new("toy-marker"));
    let cx = JobStageContext::detached();
    let archive = wire(&folder.0.join("in.toy"));
    let entry = list(&mut *open(&ToyArchive::independent().file("a", "").to_bytes())).0.remove(0).metadata;
    let staged = folder.0.join("a");
    std::fs::write(&staged, "contents").unwrap();

    let nothing = applier.prepare(&archive, &cx).unwrap();
    assert_eq!(applier.apply(&nothing, &staged, &entry, &mut ToyCompanionSource::default()).unwrap(), []);

    std::fs::write(folder.0.join("in.toy.marker"), "+marked").unwrap();
    let plan = applier.prepare(&archive, &cx).unwrap();
    let mut companions = ToyCompanionSource { companions: vec![(EntryCompanionRole::AppleDoubleInline, b"+fork".to_vec())] };
    let applied = applier.apply(&plan, &staged, &entry, &mut companions).unwrap();
    assert!(matches!(applied.as_slice(), [DestinationApplied::Applied { .. }, DestinationApplied::Applied { .. }]), "{applied:?}");
    assert_eq!(std::fs::read(&staged).unwrap(), b"contents+marked+fork");

    assert!(applier.apply(&plan, &folder.0.join("missing"), &entry, &mut ToyCompanionSource::default()).is_err());
}

// ---- help ------------------------------------------------------------------------------------

fn open(archive: &[u8]) -> Box<dyn ArchiveSession> {
    try_open(archive).unwrap()
}

fn refusal(archive: &[u8]) -> BackendRefusal {
    match try_open(archive).unwrap_err() {
        BackendAttemptError::Refused(refusal) => refusal,
        other => panic!("not a refusal: {other:?}"),
    }
}

fn try_open(archive: &[u8]) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
    ToyArchiveBackend::new("toy").open(&ToyArchiveSource::new(archive), &ArchiveOpenOptions::default(), &JobStageContext::detached())
}

fn list(session: &mut dyn ArchiveSession) -> (Vec<EntryRecord>, ArchiveListingSeal) {
    let mut records = Vec::new();
    let seal = session.list(&mut |record| { records.push(record); ControlFlow::Continue(()) }, &JobStageContext::detached()).unwrap().seal;
    (records, seal)
}

fn refs(session: &mut dyn ArchiveSession) -> Vec<EntryRef> {
    list(session).0.into_iter().map(|record| EntryRef { ordinal: record.ordinal, check: record.check }).collect()
}

fn read(reader: &mut dyn ArchiveIndexedReader, entry: &EntryRef, secrets: &ArchiveSecrets) -> Result<Vec<u8>, ArchiveError> {
    let mut data = Vec::new();
    reader.open_entry(entry, secrets)?.read_to_end(&mut data).map_err(ArchiveError::from_read_error)?;
    Ok(data)
}

/// Names and data of a toy archive on disk.
fn contents(archive: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries = open(&std::fs::read(archive).unwrap()).into_sequential().unwrap();
    let mut found = Vec::new();
    while let Some((record, data)) = entries.next_entry(&ArchiveSecrets::NotAsked).unwrap() {
        let mut bytes = Vec::new();
        data.read_to_end(&mut bytes).unwrap();
        found.push((record.metadata.path.decoded, bytes));
    }
    found
}

fn password(text: &str) -> ArchiveSecrets {
    ArchiveSecrets::Password(JobPassword(text.to_owned()))
}

fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

/// A context whose counters can be looked at, and which cancels after so
/// many checkpoints.
#[derive(Debug)]
struct CancelsAfter(AtomicU32);

impl JobStageControl for CancelsAfter {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        self.0.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1)).map(|_| ()).map_err(|_| JobCancelled)
    }
    fn entering(&self, _: JobSyscallSite) -> JobSyscallToken {
        JobSyscallToken(0)
    }
    fn left(&self, _: JobSyscallToken) {}
    fn ask(&self, _: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        Ok(JobPromptAnswer::Dismissed)
    }
    fn note(&self, _: JobDiagnostic) {}
    fn child_started(&self, _: u32) -> JobChildToken {
        JobChildToken(0)
    }
    fn child_reaped(&self, _: JobChildToken) {}
}

/// Gives these passwords, last first, and then dismisses.
#[derive(Debug)]
struct Answers {
    left: Mutex<Vec<String>>,
    attempts: Mutex<Vec<u32>>,
}

impl JobStageControl for Answers {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        Ok(())
    }
    fn entering(&self, _: JobSyscallSite) -> JobSyscallToken {
        JobSyscallToken(0)
    }
    fn left(&self, _: JobSyscallToken) {}
    fn ask(&self, question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        let JobPromptQuestion::Password { for_entry: None, attempt } = question else { panic!("{question:?}") };
        self.attempts.lock().unwrap().push(attempt);
        Ok(match self.left.lock().unwrap().pop() {
            Some(password) => JobPromptAnswer::Password { password: JobPassword(password), scope: JobPromptScope::ThisOne },
            None => JobPromptAnswer::Dismissed,
        })
    }
    fn note(&self, _: JobDiagnostic) {}
    fn child_started(&self, _: u32) -> JobChildToken {
        JobChildToken(0)
    }
    fn child_reaped(&self, _: JobChildToken) {}
}

fn counting() -> (JobStageContext, Arc<JobStageCounters>) {
    let counters = Arc::new(JobStageCounters::default());
    (JobStageContext::new(counters.clone(), Arc::new(CancelsAfter(AtomicU32::new(u32::MAX)))), counters)
}

fn cancelled_after(checkpoints: u32) -> JobStageContext {
    JobStageContext::new(Arc::default(), Arc::new(CancelsAfter(AtomicU32::new(checkpoints))))
}

/// An empty folder of the test's own, removed afterwards.
#[derive(Debug)]
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("diogenes-archive-test-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn sink(&self, name: &str) -> ArchiveSink {
        ArchiveSink { archive: wire(&self.0.join(name)), format: toy_format() }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
