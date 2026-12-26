//! `rust-zip` on the corpus (0007 D8): what it makes of every fixture is
//! written down in `tests/corpus/expected/rust-zip.txt`, and the cases the
//! rulings name are stated here as well.
//!
//! After a deliberate change, `DIOGENES_WRITE_EXPECTED=1 cargo test -p
//! diogenes-backend-rust-zip --test corpus` writes the file anew; the diff is
//! what to review.

#[path = "../../../tests/corpus/generate/fixtures/mod.rs"]
mod fixtures;

use std::fmt::Write as _;
use std::io::Read as _;
use std::ops::ControlFlow;
use std::path::PathBuf;

use diogenes_archive::testing::{ToyArchiveSource, assert_a_dispute_is_answered_by_whoever_found_it};
use diogenes_archive::{ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSession, BackendAttemptError, JobStageContext, OwnHeaderComparison};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveDispute, ArchiveEncryptionScheme, ArchiveEndStatement,
    ArchiveFeature, ArchiveListing, ArchiveListingSeal, ArchiveMethodUse,
    ArchiveOpenOptions,
    ArchiveReading, ArchiveReadingChoice, ArchiveReported, JobArchiveCentralDirectory, BackendReadOffer, BackendRefusal, EntryCheck, EntryChecksum,
    EntryCompressionMethod, EntryDisagreementCounts, EntryKind,
    EntryMetadataFacet,
    EntryNameDecodingBasis, EntryNameEncoding, EntryOwnHeaderDisagreement, EntryPath, EntryPathHazard, EntryRecord, EntryRef, EntryStoredName,
};
use diogenes_backend_rust_zip::RustZipBackend;

fn corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus")
}

fn read(path: &str) -> Vec<u8> {
    let path = corpus().join(path);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn try_open(bytes: &[u8], options: &ArchiveOpenOptions) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
    RustZipBackend.open(&ToyArchiveSource::new(bytes), options, &JobStageContext::detached())
}

fn open(path: &str) -> Box<dyn ArchiveSession> {
    try_open(&read(path), &ArchiveOpenOptions::default()).unwrap_or_else(|error| panic!("{path}: {error:?}"))
}

fn list(session: &mut dyn ArchiveSession) -> (Vec<EntryRecord>, ArchiveListingSeal) {
    let mut records = Vec::new();
    let mut keep = |record| {
        records.push(record);
        ControlFlow::Continue(())
    };
    let ArchiveListing { seal, findings } = session.list(&mut keep, &JobStageContext::detached()).unwrap();
    assert_eq!(session.facts().contents, ArchiveContentsFacts::Known(findings), "a directory says it all when it is opened");
    (records, seal)
}

fn findings(session: &dyn ArchiveSession) -> &ArchiveContentsFindings {
    session.facts().contents.known().unwrap()
}

/// What each entry's own header says against the directory.
fn own_headers(session: &mut dyn ArchiveSession) -> (Vec<EntryOwnHeaderDisagreement>, OwnHeaderComparison) {
    let mut found = Vec::new();
    let mut keep = |ordinal, disagrees| {
        assert_eq!(ordinal, found.len() as u64, "each once, in the listing's order");
        found.push(disagrees);
        ControlFlow::Continue(())
    };
    let ended = session.compare_own_headers(&mut keep, &JobStageContext::detached()).unwrap();
    (found, ended)
}

/// What an entry holds, or why that cannot be had.
fn contents(session: &mut dyn ArchiveSession, record: &EntryRecord) -> Result<Vec<u8>, ArchiveError> {
    let wanted = EntryRef { ordinal: record.ordinal, check: record.check.clone() };
    let mut contents = Vec::new();
    session.indexed().unwrap().open_entry(&wanted, &ArchiveSecrets::NotAsked)?.read_to_end(&mut contents).map_err(ArchiveError::from_read_error)?;
    Ok(contents)
}

/// The same of every entry, in one pass.
fn all_in_order(session: Box<dyn ArchiveSession>) -> Vec<(EntryRecord, Result<Vec<u8>, ArchiveError>)> {
    let mut reader = session.into_sequential().unwrap();
    let mut all = Vec::new();
    while let Some((record, data)) = reader.next_entry(&ArchiveSecrets::NotAsked).unwrap() {
        let mut contents = Vec::new();
        let read = data.read_to_end(&mut contents).map_err(ArchiveError::from_read_error);
        all.push((record, read.map(|_| contents)));
    }
    all
}

fn names(records: &[EntryRecord]) -> Vec<&str> {
    records.iter().map(|record| record.metadata.path.decoded.as_str()).collect()
}

// ---- the corpus itself ------------------------------------------------------

/// 0007 D8: no fixture whose origin is not known.
#[test]
fn every_file_in_the_corpus_is_what_the_generator_writes() {
    let mut generated: Vec<PathBuf> = Vec::new();
    for fixture in fixtures::all() {
        assert_eq!(read(fixture.path), fixture.bytes, "{} differs: run the generator with --write (tests/corpus/README.md)", fixture.path);
        assert!(!fixture.interesting.is_empty());
        generated.push(corpus().join(fixture.path));
    }

    for directory in ["zip", "tar"] {
        for file in std::fs::read_dir(corpus().join(directory)).unwrap() {
            let path = file.unwrap().path();
            assert!(generated.contains(&path), "nothing generates {}", path.display());
        }
    }
}

#[test]
fn every_fixture_is_read_as_written_down() {
    let mut found = "\
# What rust-zip makes of each zip in the corpus. Written by its test:
#     DIOGENES_WRITE_EXPECTED=1 cargo test -p diogenes-backend-rust-zip --test corpus
# For each entry: its number, name, and what the name rests on; then what is
# reported. `-` is \"the archive does not say\"; `?` is \"it may, and this backend
# does not\". `at` is where the directory says that the entry begins. `contents` is what
# comes of reading a file, or why nothing does.
"
    .to_owned();
    for fixture in fixtures::all().into_iter().filter(|fixture| fixture.path.starts_with("zip/")) {
        writeln!(found, "\n{}", fixture.path).unwrap();
        match try_open(&fixture.bytes, &ArchiveOpenOptions::default()) {
            Ok(mut session) => describe(&mut *session, &mut found),
            Err(BackendAttemptError::Refused(BackendRefusal::Malformed { what, at })) => {
                writeln!(found, "  refused: malformed at {}: {what}", at.unwrap()).unwrap();
            }
            Err(BackendAttemptError::Refused(refusal)) => writeln!(found, "  refused: {refusal:?}").unwrap(),
            Err(BackendAttemptError::Disputed(dispute)) => {
                let readings = dispute.readings.iter().map(|ArchiveReading { directory, entries }| {
                    format!("{} bytes at {}, {entries} entries", directory.len, directory.offset)
                });
                writeln!(found, "  refused: disputed: {}. Can be opened: [{}]", dispute.what, readings.collect::<Vec<_>>().join("; ")).unwrap();
            }
            Err(stopped) => panic!("{}: {stopped:?}", fixture.path),
        }
    }

    let path = corpus().join("expected/rust-zip.txt");
    if std::env::var_os("DIOGENES_WRITE_EXPECTED").is_some() {
        std::fs::write(&path, &found).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    for (number, (found, expected)) in found.lines().zip(expected.lines()).enumerate() {
        assert_eq!(found, expected, "line {} of {}", number + 1, path.display());
    }
    assert_eq!(found, expected);
}

fn describe(session: &mut dyn ArchiveSession, out: &mut String) {
    let facts = session.facts().clone();
    let (records, seal) = list(session);
    let directory = seal.archive.zip_central_directory.unwrap();
    writeln!(out, "  directory at {}, {} bytes; {} entries", directory.offset, directory.len, seal.entries).unwrap();
    let found = findings(session).clone();
    for anomaly in facts.anomalies.iter().chain(&found.anomalies) {
        writeln!(out, "  anomaly: {anomaly:?}").unwrap();
    }
    let readable = |used: &ArchiveMethodUse| if used.readable_here { "" } else { " (not readable here)" };
    let methods: Vec<String> = found.methods.iter().map(|used| format!("{} {:?}{}", used.entries, used.method, readable(used))).collect();
    writeln!(out, "  methods: {}; encryption: {}", methods.join(", "), reported(&facts.encryption)).unwrap();
    if found.apple_double != ArchiveAppleDoublePresence::None {
        writeln!(out, "  AppleDouble: {:?}", found.apple_double).unwrap();
    }
    let (disagree, ended) = own_headers(session);
    if ended != OwnHeaderComparison::Finished {
        writeln!(out, "  own headers: {ended:?}").unwrap();
    }

    for EntryRecord { ordinal, metadata, check } in &records {
        writeln!(out, "  {ordinal} {}", path(&metadata.path)).unwrap();
        let kind = match &metadata.kind {
            ArchiveReported::Reported(EntryKind::Symlink { target }) => format!("Symlink to {}", path(target)),
            kind => reported(kind),
        };
        let time = |time: &ArchiveReported<diogenes_archive_model::EntryTimestamp>| match time {
            ArchiveReported::Reported(time) => format!("{}.{:09} {:?} {:?}", time.seconds, time.nanos, time.precision, time.zone),
            other => reported(other),
        };
        writeln!(
            out,
            "      {kind}; size {} packed {} at {}; {}; {}; {}",
            reported(&metadata.size),
            reported(&metadata.packed_size),
            reported(&check.entry_offset),
            reported(&metadata.method),
            match &metadata.checksum {
                ArchiveReported::Reported(EntryChecksum::Crc32(crc)) => format!("CRC {crc:08x}"),
                other => reported(other),
            },
            reported(&metadata.encryption),
        )
        .unwrap();
        writeln!(
            out,
            "      modified {}; created {}; accessed {}; dos {}; comment {}",
            time(&metadata.modified),
            time(&metadata.created),
            time(&metadata.accessed),
            reported(&metadata.dos_attributes),
            reported(&metadata.comment),
        )
        .unwrap();
        match &metadata.unix {
            ArchiveReported::Reported(unix) => {
                let number = |number: Option<String>| number.unwrap_or("-".to_owned());
                let mode = number(unix.mode.map(|mode| format!("{mode:06o}")));
                let [uid, gid] = [unix.uid, unix.gid].map(|id| number(id.map(|id| id.to_string())));
                writeln!(out, "      unix mode {mode} uid {uid} gid {gid}").unwrap();
            }
            other => writeln!(out, "      unix {}", reported(other)).unwrap(),
        }
        let EntryOwnHeaderDisagreement { name, size, method, checksum, absent } = disagree.get(*ordinal as usize).copied().unwrap_or_default();
        let points = [(name, "name"), (size, "size"), (method, "method"), (checksum, "checksum")];
        let points: Vec<&str> = points.into_iter().filter_map(|(disagrees, point)| disagrees.then_some(point)).collect();
        if absent {
            assert_eq!(points, [""; 0], "what is not there says nothing");
            writeln!(out, "      it has no header of its own there").unwrap();
        }
        if !points.is_empty() {
            writeln!(out, "      its own header has another {}", points.join(", ")).unwrap();
        }
        match contents(session, &records[*ordinal as usize]) {
            Ok(contents) if metadata.kind == ArchiveReported::Reported(EntryKind::File) => {
                writeln!(out, "      contents: {} bytes, as listed", contents.len()).unwrap();
            }
            Ok(contents) => assert_eq!(contents, b"", "what is no file has none"),
            Err(error) => writeln!(out, "      contents: {error}").unwrap(),
        }
    }
}

fn reported<T: std::fmt::Debug>(fact: &ArchiveReported<T>) -> String {
    match fact {
        ArchiveReported::Reported(value) => format!("{value:?}"),
        ArchiveReported::NotStored => "-".to_owned(),
        ArchiveReported::NotReportedByBackend => "?".to_owned(),
    }
}

fn path(path: &EntryPath) -> String {
    let stored = |name: &EntryStoredName| match name {
        EntryStoredName::Bytes(bytes) => format!("“{}”", bytes.escape_ascii()),
        same => format!("{same:?}"),
    };
    let mut text = format!("{:?} ({} {:?}", path.decoded, path.decoding.encoding.0, path.decoding.basis);
    if path.decoding.lossy {
        text += " LOSSY";
    }
    text += ")";
    if let ArchiveReported::Reported(name @ EntryStoredName::Bytes(_)) = &path.stored {
        text += &format!(" stored as {}", stored(name));
    }
    for other in &path.alternates {
        text += &format!(" also {:?} {} used: {}", other.source, stored(&other.stored), other.used);
    }
    if !path.hazards.is_empty() {
        text += &format!(" {:?}", path.hazards);
    }
    text
}

// ---- what the rulings name ---------------------------------------------------

/// 0007 D3, acceptance.
#[test]
fn both_entries_of_one_name_are_listed_and_flagged() {
    let mut session = open("zip/dup.zip");
    assert_eq!((&session.facts().anomalies[..], &findings(&*session).anomalies[..]), (&[][..], &[ArchiveAnomaly::DuplicateNames { count: 2 }][..]));
    let (records, _) = list(&mut *session);
    assert_eq!(names(&records), ["notes.txt", "notes.txt"]);
    assert_ne!(records[0].check, records[1].check, "one name, two entries");
    let offsets: Vec<_> = records.iter().map(|record| record.check.entry_offset).collect();
    assert_eq!(offsets, [0, 43].map(ArchiveReported::Reported));
}

/// 0007 D3, acceptance.
#[test]
fn a_header_that_names_its_entry_differently_is_reported() {
    let mut session = open("zip/cdlh.zip");
    let its_name = EntryOwnHeaderDisagreement { name: true, ..Default::default() };
    let (records, _) = list(&mut *session);
    assert_eq!(names(&records), ["safe.txt"], "the directory decides");
    assert_eq!(own_headers(&mut *session), (vec![its_name], OwnHeaderComparison::Finished));
    for other in ["flag-disagrees", "field-disagrees", "masked-name"] {
        let mut session = open(&format!("zip/{other}.zip"));
        assert_eq!(own_headers(&mut *session), (vec![its_name], OwnHeaderComparison::Finished), "{other}");
    }
}

/// 0024 item 2, "What an own header's disagreement is". Each point by itself, and
/// what is no statement is not taken for a false one.
#[test]
fn a_header_is_compared_with_the_directory_on_four_points() {
    let mut session = open("zip/own-headers-disagree.zip");

    let none = EntryOwnHeaderDisagreement::default();
    let (size, method, checksum) =
        (EntryOwnHeaderDisagreement { size: true, ..none }, EntryOwnHeaderDisagreement { method: true, ..none }, EntryOwnHeaderDisagreement { checksum: true, ..none });
    let expected = [size, size, method, checksum, none, checksum, none, none, method];
    assert_eq!(own_headers(&mut *session), (expected.to_vec(), OwnHeaderComparison::Finished));
}

/// 0037 items 2 and 3.4: what lies on top of nothing by the directory is listed, whatever the
/// entries' own headers claim. The comparison stops where they claim more than there is.
#[test]
fn headers_that_cannot_all_be_true_are_no_reason_to_refuse_an_archive() {
    let mut session = open("zip/headers-longer-than-file.zip");
    let (found, ended) = own_headers(&mut *session);
    assert_eq!((found.len(), ended), (2, OwnHeaderComparison::LongerThanTheFile));
    let read = read_all("zip/headers-longer-than-file.zip");
    assert!(matches!(&read[0].1, Err(ArchiveError::Damaged { .. })), "{read:?}");
    assert_eq!(read[1], ("sound.txt".to_owned(), Ok("two\n".to_owned())));
}

/// 0007 "What was checked", the third row for this backend: the directory's
/// order, nothing folded, the bytes as they are.
#[test]
fn a_reversed_directory_is_listed_in_its_own_order() {
    let mut session = open("zip/rev.zip");
    assert_eq!(session.facts().anomalies, []);
    assert_eq!(findings(&*session).apple_double, ArchiveAppleDoublePresence::Sequestered);
    let (records, _) = list(&mut *session);
    assert_eq!(names(&records), ["ò\\.txt", "b.txt", "__MACOSX/._a.txt", "a.txt"]);
    let first = &records[0].metadata.path;
    assert_eq!(first.stored, ArchiveReported::Reported(EntryStoredName::Bytes(b"\x95\x5c.txt".to_vec())));
    assert_eq!(first.decoding.basis, EntryNameDecodingBasis::Guessed { confidence: 0 });
    assert_eq!(first.hazards, [EntryPathHazard::Backslash], "of the name as shown, wrong guess and all");
}

/// 0007 D5: or no later job can address an entry.
#[test]
fn opening_again_gives_the_same_ordinals_and_seal() {
    for fixture in fixtures::all() {
        let [once, again] = [(); 2].map(|()| try_open(&fixture.bytes, &ArchiveOpenOptions::default()));
        let (Ok(mut once), Ok(mut again)) = (once, again) else { continue };
        let first = list(&mut *once);
        assert_eq!(first, list(&mut *again), "{}", fixture.path);
        assert_eq!(first, list(&mut *once), "{}, listed twice", fixture.path);
        let mut clone = once.try_clone().unwrap();
        assert_eq!(first, list(&mut *clone), "{}, a clone", fixture.path);
        assert_eq!(once.facts(), clone.facts());
    }
}

/// 0016 item 9.2.
#[test]
fn one_record_is_the_one_the_listing_gave() {
    for fixture in fixtures::all() {
        let Ok(mut session) = try_open(&fixture.bytes, &ArchiveOpenOptions::default()) else { continue };
        let (records, _) = list(&mut *session);
        let reader = session.indexed().unwrap();
        for record in records.iter().rev() {
            let wanted = EntryRef { ordinal: record.ordinal, check: record.check.clone() };
            assert_eq!(reader.record(&wanted).unwrap(), *record, "{}", fixture.path);
        }
    }
}

#[test]
fn a_reference_to_another_entry_is_an_error_and_never_a_guess() {
    let mut session = open("zip/dup.zip");
    let (records, _) = list(&mut *session);
    let reader = session.indexed().unwrap();

    let crossed = EntryRef { ordinal: 0, check: records[1].check.clone() };
    let Err(ArchiveError::EntryDoesNotMatch(mismatch)) = reader.record(&crossed) else { panic!("found an entry") };
    assert_eq!((mismatch.wanted, mismatch.found.as_ref()), (crossed.clone(), Some(&records[0].check)));
    // The same in everything but where the directory has it: another entry (0037 item 1).
    let elsewhere = EntryCheck { entry_offset: records[1].check.entry_offset, ..records[0].check.clone() };
    let moved = EntryRef { ordinal: 0, check: elsewhere };
    assert!(matches!(reader.record(&moved), Err(ArchiveError::EntryDoesNotMatch(_))));
    assert!(matches!(reader.open_entry(&moved, &ArchiveSecrets::NotAsked), Err(ArchiveError::EntryDoesNotMatch(_))));
    for ordinal in [2, u64::MAX] {
        let missing = EntryRef { ordinal, ..crossed.clone() };
        let Err(ArchiveError::EntryDoesNotMatch(mismatch)) = reader.record(&missing) else { panic!("found an entry") };
        assert_eq!(mismatch.found, None);
    }
}

// ---- reading ---------------------------------------------------------------------

/// By name, in the directory's order.
fn read_all(path: &str) -> Vec<(String, Result<String, ArchiveError>)> {
    let mut session = open(path);
    let (records, _) = list(&mut *session);
    let read = |record: EntryRecord| {
        let contents = contents(&mut *session, &record).map(|contents| String::from_utf8(contents).unwrap());
        (record.metadata.path.decoded, contents)
    };
    records.into_iter().map(read).collect()
}

/// 0007 D8, for the offer's `read`: any entry, in any order, as often as wanted, from
/// several threads at once, and all in one pass.
#[test]
fn an_entry_is_read_the_same_whichever_way() {
    assert_eq!(RustZipBackend.presence().unwrap().offers[0].read, BackendReadOffer::IndexedPossible);
    for fixture in fixtures::all() {
        let Ok(mut session) = try_open(&fixture.bytes, &ArchiveOpenOptions::default()) else { continue };
        let (records, _) = list(&mut *session);
        let once: Vec<_> = records.iter().map(|record| contents(&mut *session, record)).collect();
        for (record, once) in records.iter().zip(&once).rev() {
            assert_eq!(contents(&mut *session, record), *once, "{}, again and backwards", fixture.path);
        }
        let clones: Vec<_> = (0..3).map(|_| session.try_clone().unwrap()).collect();
        std::thread::scope(|scope| {
            for mut clone in clones {
                let (records, once) = (&records, &once);
                scope.spawn(move || {
                    let read: Vec<_> = records.iter().map(|record| contents(&mut *clone, record)).collect();
                    assert_eq!(read, *once, "{}, on a thread", fixture.path);
                });
            }
        });
        assert_eq!(all_in_order(session), records.into_iter().zip(once).collect::<Vec<_>>(), "{}, in one pass", fixture.path);
    }
}

#[test]
fn what_was_put_in_comes_out() {
    let sound = |name: &str, contents: &str| (name.to_owned(), Ok(contents.to_owned()));
    assert_eq!(read_all("zip/dup.zip"), [sound("notes.txt", "old\n"), sound("notes.txt", "new\n")]);
    // Its offsets are too small, and in the other the sizes are in zip64 fields.
    assert_eq!(read_all("zip/prepended.zip"), [sound("folder/", ""), sound("folder/stored.txt", "stored\n"), sound("deflated.txt", "deflated\n")]);
    assert_eq!(read_all("zip/zip64.zip"), [sound("a.txt", "a\n"), sound("b.txt", "b\n")]);

    let short = "so so so so so short\n";
    let long: String = (0..60).map(|number| format!("line {number} of the text, squared {}\n", number * number)).collect();
    let expected = [
        sound("fixed-codes.txt", short),
        sound("two-blocks.txt", &long),
        sound("stored-block.txt", short),
        sound("empty.txt", ""),
        sound("empty-of-no-bytes.txt", ""),
        sound("with-more-after-it.txt", short),
        sound("without-its-end.txt", &long),
    ];
    assert_eq!(read_all("zip/deflate.zip"), expected);
}

/// An entry that was left in the middle leaves nothing behind for the next.
#[test]
fn an_entry_can_be_left_in_the_middle() {
    let mut session = open("zip/deflate.zip");
    let (records, _) = list(&mut *session);
    let whole = contents(&mut *session, &records[1]).unwrap();
    for len in [1, 100, 1983] {
        let wanted = EntryRef { ordinal: 1, check: records[1].check.clone() };
        let mut some = vec![0; len];
        session.indexed().unwrap().open_entry(&wanted, &ArchiveSecrets::NotAsked).unwrap().read_exact(&mut some).unwrap();
        assert_eq!(some, whole[..len]);
        assert_eq!(contents(&mut *session, &records[1]).unwrap(), whole);
        assert_eq!(contents(&mut *session, &records[0]).unwrap(), b"so so so so so short\n");
    }

    let mut reader = session.into_sequential().unwrap();
    let mut sizes = Vec::new();
    while let Some((record, data)) = reader.next_entry(&ArchiveSecrets::NotAsked).unwrap() {
        sizes.push((record.ordinal, data.read(&mut [0; 7]).unwrap()));
    }
    assert_eq!(sizes, [(0, 7), (1, 7), (2, 7), (3, 0), (4, 0), (5, 7), (6, 7)]);
    assert!(reader.next_entry(&ArchiveSecrets::NotAsked).unwrap().is_none(), "and it stays so");
}

/// Damaged data is an error after what was sound of it, never an end, and not one that is
/// told once and then forgotten.
#[test]
fn contents_that_are_not_as_listed_never_look_like_an_end() {
    let mut session = open("zip/contents-not-as-listed.zip");
    let (records, _) = list(&mut *session);
    for record in &records {
        let wanted = EntryRef { ordinal: record.ordinal, check: record.check.clone() };
        let mut data = session.indexed().unwrap().open_entry(&wanted, &ArchiveSecrets::NotAsked).unwrap();
        let (mut buffer, mut read) = ([0; 4], 0);
        let error = loop {
            match data.read(&mut buffer) {
                Ok(count) => {
                    assert_ne!(count, 0, "{record:?}");
                    read += count as u64;
                    assert!(matches!(record.metadata.size, ArchiveReported::Reported(size) if read <= size), "{record:?}");
                }
                Err(error) => break ArchiveError::from_read_error(error),
            }
        };
        assert!(matches!(error, ArchiveError::Damaged { .. }), "{error}");
        assert_eq!(ArchiveError::from_read_error(data.read(&mut buffer).unwrap_err()), error, "and again");
    }
}

/// What is wrong with an entry is wrong with it however it is read: a job that fails with
/// one buffer must not say something else with another. Fuzzing found that it did.
#[test]
fn what_is_wrong_does_not_depend_on_how_much_is_read_at_a_time() {
    let mut bytes = read("zip/deflate.zip");
    // After the first of the two blocks and the empty one behind it, 1000 bytes in: the kind
    // of block that there is not.
    let empty_block = bytes.windows(4).position(|bytes| bytes == b"\0\0\xff\xff").unwrap();
    bytes[empty_block + 4] = 7;
    let mut session = try_open(&bytes, &ArchiveOpenOptions::default()).unwrap();
    let record = list(&mut *session).0.swap_remove(1);
    let wanted = EntryRef { ordinal: 1, check: record.check };
    let mut found = Vec::new();
    for len in [1, 700, 4096] {
        let mut data = session.indexed().unwrap().open_entry(&wanted, &ArchiveSecrets::NotAsked).unwrap();
        let mut buffer = vec![0; len];
        found.push(loop {
            match data.read(&mut buffer) {
                Ok(count) => assert_ne!(count, 0),
                Err(error) => break ArchiveError::from_read_error(error),
            }
        });
    }
    assert!(matches!(&found[0], ArchiveError::Damaged { what } if what.contains("makes no sense")), "{found:?}");
    assert!(found.iter().all(|error| *error == found[0]), "{found:?}");
}

/// Not `PasswordRequired`: the person would be asked for something that is of no use.
#[test]
fn what_cannot_be_read_here_says_which_method_or_encryption_it_is() {
    let found: Vec<_> = read_all("zip/methods.zip").into_iter().map(|(name, contents)| (name, contents.err())).collect();
    let method = |method| Some(ArchiveError::Unsupported(ArchiveFeature::Method(method)));
    let locked = |scheme| Some(ArchiveError::Unsupported(ArchiveFeature::Encryption(scheme)));
    let of = |name: &str| found.iter().find(|(found, _)| found == name).unwrap().1.clone();
    assert_eq!((of("store"), of("deflate"), of("stored-with-a-stray-aes-field")), (None, None, None));
    assert_eq!(of("deflate64"), method(EntryCompressionMethod::Deflate64));
    assert_eq!(of("zstd"), method(EntryCompressionMethod::Zstd));
    assert_eq!(of("unknown"), method(EntryCompressionMethod::Other("zip method 1234".to_owned())));
    assert_eq!(of("locked-zipcrypto"), locked(ArchiveEncryptionScheme::ZipCrypto));
    assert_eq!(of("locked-aes-2"), locked(ArchiveEncryptionScheme::WinZipAes));
    assert!(matches!(of("locked-pkware"), Some(ArchiveError::Unsupported(ArchiveFeature::Encryption(ArchiveEncryptionScheme::Other(_))))));
    assert_eq!(found.iter().filter(|(_, error)| error.is_none()).count(), 3);

    let readable: Vec<_> = findings(&*open("zip/methods.zip")).methods.iter().filter(|used| used.readable_here).map(|used| used.method.clone()).collect();
    assert_eq!(readable, [EntryCompressionMethod::Stored, EntryCompressionMethod::Deflate], "and it is known beforehand");
}

/// A link's data is its target and no file's. If it cannot be told, a file with a path in
/// it would be the wrong thing to make of it.
#[test]
fn a_link_has_no_contents() {
    let mut session = open("zip/links.zip");
    let (records, _) = list(&mut *session);
    let target = |name: &str| match &records.iter().find(|record| record.metadata.path.decoded == name).unwrap().metadata.kind {
        ArchiveReported::Reported(EntryKind::Symlink { target }) => Some(target.decoded.clone()),
        _ => None,
    };
    assert_eq!(target("link").as_deref(), Some("folder/target.txt"));
    assert_eq!(target("deflated-link").as_deref(), Some("folder/target.txt"));

    let read: Vec<_> = read_all("zip/links.zip");
    let of = |name: &str| read.iter().find(|(found, _)| found == name).unwrap().1.clone();
    for name in ["link", "deflated-link", "pipe", "socket", "folder-by-mode"] {
        assert_eq!(of(name).as_deref(), Ok(""), "{name}");
    }
    assert_eq!(of("no-link-on-fat").as_deref(), Ok("folder/target.txt"));
    assert_eq!(of("locked-link"), Err(ArchiveError::Unsupported(ArchiveFeature::Encryption(ArchiveEncryptionScheme::ZipCrypto))));
    for name in ["link-with-two-lengths", "link-with-a-wrong-checksum"] {
        assert_eq!(target(name), None);
        assert!(matches!(of(name), Err(ArchiveError::Damaged { what }) if what.contains("does not say where to")), "{name}");
    }
}

/// What a handle has compared once all entries have been read with it, one by one; and what
/// it has in one pass, which is the same.
fn met_by_reading_all(path: &str) -> (u64, EntryDisagreementCounts) {
    let mut session = open(path);
    for record in list(&mut *session).0 {
        let _ = contents(&mut *session, &record);
    }
    let met = session.indexed().unwrap().own_headers_met();
    assert_eq!(session.try_clone().unwrap().indexed().unwrap().own_headers_met(), Default::default(), "a clone starts at 0");
    let mut reader = open(path).into_sequential().unwrap();
    while reader.next_entry(&ArchiveSecrets::NotAsked).unwrap().is_some() {}
    assert_eq!(reader.own_headers_met(), met);
    met
}

// ---- 0024 item 4, row by row ----------------------------------------------------------

/// "Own header has another name: extracted under the listed name; a diagnostic."
#[test]
fn an_entry_whose_own_header_has_another_name_is_read_as_the_one_that_was_listed() {
    assert_eq!(read_all("zip/cdlh.zip"), [("safe.txt".to_owned(), Ok("payload\n".to_owned()))]);
    assert_eq!(met_by_reading_all("zip/cdlh.zip"), (1, EntryDisagreementCounts { name: 1, ..Default::default() }));
    for other in ["flag-disagrees", "field-disagrees", "masked-name"] {
        assert!(read_all(&format!("zip/{other}.zip"))[0].1.is_ok(), "{other}");
    }
}

/// "Own header has another size, method or checksum: decoded by the directory's method and
/// sizes, checked against the directory's checksum. If it holds: extracted, with a
/// diagnostic."
#[test]
fn an_entry_whose_own_header_has_other_numbers_is_read_if_the_directorys_hold() {
    let read = read_all("zip/own-headers-disagree.zip");
    let (locked, sound) = read.split_last().unwrap();
    assert_eq!(sound.len(), 8);
    for (name, contents) in sound {
        assert_eq!(contents.as_deref(), Ok("ten bytes."), "{name}");
    }
    assert_eq!(locked.1, Err(ArchiveError::Unsupported(ArchiveFeature::Encryption(ArchiveEncryptionScheme::WinZipAes))));
    // The ninth has no data to be had, so nothing was asked of its header.
    assert_eq!(met_by_reading_all("zip/own-headers-disagree.zip"), (8, EntryDisagreementCounts { size: 2, method: 1, checksum: 2, ..Default::default() }));
}

/// "If not: that entry fails, and the message has both claims." And no other entry does.
#[test]
fn an_entry_that_the_directorys_numbers_do_not_fit_fails_with_both_claims() {
    let read = read_all("zip/contents-not-as-listed.zip");
    let told = |name: &str| match &read.iter().find(|(found, _)| found == name).unwrap().1 {
        Err(ArchiveError::Damaged { what }) => what.clone(),
        other => panic!("{name}: {other:?}"),
    };
    let own = "the entry's own header says something else: ";
    for (name, listed, claimed) in [
        ("own-header-knows-the-size.txt", "20 bytes with the checksum f3d75623, in 12 bytes of Deflate", "21 bytes with the checksum f3d75623, in 12 bytes of Deflate"),
        ("own-header-knows-the-method.txt", "in 12 bytes of Stored", "in 12 bytes of Deflate"),
        ("own-header-knows-the-checksum.txt", "21 bytes with the checksum 0c28a9dc", "21 bytes with the checksum f3d75623"),
    ] {
        let told = told(name);
        let (before, after) = told.split_once(own).unwrap_or_else(|| panic!("{told}"));
        assert!(before.contains(name) && before.contains(listed) && after.contains(claimed), "{told}");
    }
    assert!(!told("wrong-checksum.txt").contains(own), "both headers have the wrong one");
}

/// "No own header where the directory says: that entry fails."
#[test]
fn an_entry_without_a_header_of_its_own_fails_alone() {
    let read = read_all("zip/header-outside.zip");
    for (name, contents) in &read[..2] {
        assert!(matches!(contents, Err(ArchiveError::Damaged { what }) if what.contains("there is no header") && what.contains(name.as_str())), "{contents:?}");
    }
    assert_eq!(read[2], ("sound.txt".to_owned(), Ok("three".to_owned())));
}

/// "Shares data with others: extracted, within the bound." What is beyond it is in
/// `hostile.rs`.
#[test]
fn entries_that_share_data_are_read_and_counted() {
    assert_eq!(findings(&*open("zip/overlap.zip")).anomalies.last(), Some(&ArchiveAnomaly::EntriesShareData { entries: 2 }));
    let shared = |name: &str| (name.to_owned(), Ok("shared".to_owned()));
    assert_eq!(read_all("zip/overlap.zip"), [shared("first.txt"), shared("second.txt")]);
    // Out of order is not on top of each other.
    assert_eq!(open("zip/rev.zip").facts().anomalies, []);
}

#[test]
fn an_encoding_is_honoured_or_refused() {
    let bytes = read("zip/name-encodings.zip");
    let with = |encoding: &str| ArchiveOpenOptions { name_encoding: Some(EntryNameEncoding(encoding.to_owned())), ..Default::default() };

    let (records, seal) = list(&mut *try_open(&bytes, &with("cp437")).unwrap());
    assert_eq!(names(&records)[3], "declared-utf-8-├╝ber.txt", "it wins over the flag");
    assert!(records.iter().all(|record| record.metadata.path.decoding.basis == EntryNameDecodingBasis::UserOverride));
    assert_eq!(seal.options, with("cp437"));

    let refused = try_open(&bytes, &with("Shift_JIS")).err();
    assert!(matches!(&refused, Some(BackendAttemptError::Refused(BackendRefusal::Unsupported(ArchiveFeature::Other(what)))) if what.contains("Shift_JIS")));
}

/// 0007 D8: every facet that is offered has a fixture, and none is reported that
/// is not offered.
#[test]
fn what_is_offered_is_what_the_corpus_shows() {
    use EntryMetadataFacet as Facet;
    let presence = RustZipBackend.presence().unwrap();
    let mut shown: Vec<Facet> = Vec::new();
    for fixture in fixtures::all() {
        let Ok(mut session) = try_open(&fixture.bytes, &ArchiveOpenOptions::default()) else { continue };
        assert_eq!(session.facts().reports, presence.offers[0].reports);
        if findings(&*session).apple_double != ArchiveAppleDoublePresence::None {
            shown.push(Facet::AppleDouble);
        }
        for EntryRecord { metadata, .. } in list(&mut *session).0 {
            let times = [metadata.modified, metadata.created, metadata.accessed];
            let unix = if let ArchiveReported::Reported(unix) = metadata.unix { unix } else { Default::default() };
            let is_reported = |facet| match facet {
                Facet::UnixMode => unix.mode.is_some(),
                Facet::UnixOwner => unix.uid.is_some() || unix.gid.is_some() || unix.owner.is_some() || unix.group.is_some(),
                Facet::Symlink => matches!(metadata.kind, ArchiveReported::Reported(EntryKind::Symlink { .. })),
                Facet::Hardlink => matches!(metadata.kind, ArchiveReported::Reported(EntryKind::Hardlink { .. })),
                Facet::SpecialFile => matches!(metadata.kind, ArchiveReported::Reported(EntryKind::Special(_))),
                Facet::Xattrs => matches!(metadata.xattr_names, ArchiveReported::Reported(_)),
                Facet::AppleDouble => false,
                Facet::NtfsStreams => matches!(metadata.ntfs_stream_names, ArchiveReported::Reported(_)),
                Facet::DosAttributes => matches!(metadata.dos_attributes, ArchiveReported::Reported(_)),
                Facet::ModifiedTime => matches!(metadata.modified, ArchiveReported::Reported(_)),
                Facet::CreatedTime => matches!(metadata.created, ArchiveReported::Reported(_)),
                Facet::AccessedTime => matches!(metadata.accessed, ArchiveReported::Reported(_)),
                Facet::SubSecondTime => times.iter().any(|time| matches!(time, ArchiveReported::Reported(time) if time.nanos != 0)),
                Facet::Comment => matches!(metadata.comment, ArchiveReported::Reported(_)),
                Facet::Checksum => matches!(metadata.checksum, ArchiveReported::Reported(_)),
            };
            let all = [
                Facet::UnixMode,
                Facet::UnixOwner,
                Facet::Symlink,
                Facet::Hardlink,
                Facet::SpecialFile,
                Facet::Xattrs,
                Facet::NtfsStreams,
                Facet::DosAttributes,
                Facet::ModifiedTime,
                Facet::CreatedTime,
                Facet::AccessedTime,
                Facet::SubSecondTime,
                Facet::Comment,
                Facet::Checksum,
            ];
            shown.extend(all.into_iter().filter(|facet| is_reported(*facet)));
        }
    }

    let offered = &presence.offers[0].reports.0;
    for facet in offered {
        assert!(shown.contains(facet), "{facet:?} is offered, and no fixture shows it");
    }
    for facet in shown {
        assert!(offered.contains(&facet), "{facet:?} was reported and is not offered");
    }
}

/// Each of the three ways the end record has of saying it, by itself.
#[test]
fn a_part_of_a_split_archive_is_known_by_any_of_its_numbers() {
    let plain = read("zip/plain.zip");
    let end = plain.windows(4).position(|bytes| bytes == b"PK\x05\x06").unwrap();
    for (at, says) in [(4, "this is disk 1"), (6, "the directory is on disk 1"), (8, "this disk has one entry fewer")] {
        let mut split = plain.clone();
        split[end + at] ^= 1;
        let refused = try_open(&split, &ArchiveOpenOptions::default()).err();
        assert_eq!(refused, Some(BackendRefusal::Unsupported(ArchiveFeature::MultiVolume).into()), "{says}");
    }
}

/// A damaged entry does not cost the others.
#[test]
fn an_entry_without_a_header_of_its_own_is_listed_with_the_place_where_it_should_be() {
    let (records, _) = list(&mut *open("zip/header-outside.zip"));
    assert_eq!(names(&records), ["beyond-the-end.txt", "in-the-middle.txt", "sound.txt"]);
    assert!(records.iter().all(|record| matches!(record.check.entry_offset, ArchiveReported::Reported(_))), "{records:?}");
}

// ---- what an end says, and where it leads (0024 item 1) -------------------------

/// What becomes of an archive under the default options.
#[derive(Debug, PartialEq)]
enum Outcome {
    /// So many entries, and what is said of its end that is not so.
    Opens(u64, Vec<ArchiveEndStatement>),
    /// How many entries each reading has, the preferred one first.
    Disputed(Vec<u64>),
    Malformed,
    MultiVolume,
    NotAZip,
}

fn outcome(bytes: &[u8]) -> Outcome {
    match try_open(bytes, &ArchiveOpenOptions::default()) {
        Ok(mut session) => {
            let facts = session.facts().clone();
            assert!(facts.compares_descriptions);
            assert!(!facts.anomalies.iter().any(|anomaly| matches!(anomaly, ArchiveAnomaly::Disputed(_))));
            let wrong: Vec<ArchiveEndStatement> =
                facts.anomalies.iter().filter_map(|anomaly| if let ArchiveAnomaly::EndRecordWrong { about, .. } = anomaly { Some(*about) } else { None }).collect();
            assert!((1..wrong.len()).all(|index| !wrong[index..].contains(&wrong[index - 1])), "one for each: {wrong:?}");
            assert_eq!(facts.others_may_show_different_files(), !wrong.is_empty());
            Outcome::Opens(list(&mut *session).0.len() as u64, wrong)
        }
        Err(BackendAttemptError::Disputed(dispute)) => Outcome::Disputed(dispute.readings.iter().map(|reading| reading.entries).collect()),
        Err(BackendAttemptError::Refused(BackendRefusal::Malformed { at: Some(_), .. })) => Outcome::Malformed,
        Err(BackendAttemptError::Refused(BackendRefusal::Unsupported(ArchiveFeature::MultiVolume))) => Outcome::MultiVolume,
        Err(BackendAttemptError::Refused(BackendRefusal::NotThisFormat)) => Outcome::NotAZip,
        Err(other) => panic!("{other:?}"),
    }
}

/// Its two tables, and what is as it was before. Every fixture that is about the end
/// of a file is here by name; every other one opens, and nothing is wrong with its
/// end.
#[test]
fn an_archive_opens_if_it_leads_to_one_place_and_is_disputed_if_to_two() {
    use ArchiveEndStatement::*;
    let table = [
        // Refused before, and opened now with a remark.
        ("count-too-small", Outcome::Opens(3, vec![EntryCount])),
        ("count-too-large", Outcome::Opens(3, vec![EntryCount])),
        ("cut-comment", Outcome::Opens(3, vec![CommentLength])),
        ("zip64-disagrees", Outcome::Opens(3, vec![EntryCount])),
        ("zip64-lies", Outcome::Opens(3, vec![EntryCount, DirectoryLength])),
        ("zip64-two-ends", Outcome::Opens(2, vec![Zip64])),
        ("directory-outside", Outcome::Opens(3, vec![DirectoryPlace])),
        ("directory-too-long", Outcome::Opens(3, vec![DirectoryLength])),
        ("directory-a-little-short", Outcome::Opens(3, vec![DirectoryLength])),
        // Refused before, and disputed now.
        ("two-ends", Outcome::Disputed(vec![1, 3])),
        ("two-ends-one-split", Outcome::Disputed(vec![1, 3])),
        // Whole, and of two sets of entries that are longer than the file.
        ("two-ends-last-piled-up", Outcome::Disputed(vec![3])),
        ("two-ends-both-piled-up", Outcome::Disputed(vec![])),
        // The first archive's directory is not whole, going by the second's end.
        ("two-directories", Outcome::Disputed(vec![1])),
        // As Go shows it.
        ("length-of-the-last-record", Outcome::Disputed(vec![2, 1])),
        ("zip64-and-old-directory", Outcome::Disputed(vec![2, 1])),
        ("cut-comment-after-another-end", Outcome::Disputed(vec![1, 1])),
        // One start and no reading.
        ("cut-directory", Outcome::Malformed),
        ("directory-too-short", Outcome::Malformed),
        ("entry-after-signature", Outcome::Malformed),
        // No start.
        ("cut-short", Outcome::Malformed),
        ("not-a-zip", Outcome::NotAZip),
        ("split", Outcome::MultiVolume),
    ];
    for (name, expected) in &table {
        assert_eq!(outcome(&read(&format!("zip/{name}.zip"))), *expected, "{name}");
    }
    assert_eq!(outcome(&read("tar/dup.tar")), Outcome::NotAZip);

    for fixture in fixtures::all().into_iter().filter(|fixture| fixture.path.starts_with("zip/")) {
        if table.iter().all(|(name, _)| fixture.path != format!("zip/{name}.zip")) {
            let found = outcome(&fixture.bytes);
            assert!(matches!(&found, Outcome::Opens(_, wrong) if wrong.is_empty()), "{}: {found:?}", fixture.path);
        }
    }
}

fn with_reading(reading: ArchiveReadingChoice) -> ArchiveOpenOptions {
    ArchiveOpenOptions { reading, ..Default::default() }
}

fn dispute(bytes: &[u8], reading: ArchiveReadingChoice) -> ArchiveDispute {
    match try_open(bytes, &with_reading(reading)) {
        Err(BackendAttemptError::Disputed(dispute)) => *dispute,
        other => panic!("{other:?}"),
    }
}

/// 0024 item 2, each way of choosing: what is opened, that the dispute is reported,
/// and that the choice and the directory are in the seal.
#[test]
fn a_disputed_archive_is_opened_by_whoever_says_which_reading() {
    // The preferred reading first: the last end record's before an earlier one's,
    // zip64 before the old fields, place before length.
    let table: [(&str, &[&[&str]]); 6] = [
        ("two-ends", &[&["the-other-archive.txt"], &["folder/", "folder/stored.txt", "deflated.txt"]]),
        ("two-ends-one-split", &[&["the-other-archive.txt"], &["folder/", "folder/stored.txt", "deflated.txt"]]),
        ("two-directories", &[&["second-archive.txt"]]),
        ("length-of-the-last-record", &[&["a.txt", "b.txt"], &["b.txt"]]),
        ("zip64-and-old-directory", &[&["a.txt", "b.txt"], &["b.txt"]]),
        ("cut-comment-after-another-end", &[&["a.txt"], &["the-other-archive.txt"]]),
    ];
    for (name, expected) in table {
        let bytes = read(&format!("zip/{name}.zip"));
        let dispute = dispute(&bytes, ArchiveReadingChoice::Undisputed);
        assert_eq!(dispute.readings.len(), expected.len(), "{name}: {dispute:?}");

        let opens = |choice, reading: &ArchiveReading, expected: &[&str]| {
            let mut session = try_open(&bytes, &with_reading(choice)).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            assert_eq!(session.facts().anomalies[0], ArchiveAnomaly::Disputed(dispute.clone()), "{name}");
            assert!(session.facts().others_may_show_different_files());
            let (records, seal) = list(&mut *session);
            assert_eq!(names(&records), expected, "{name}, {choice:?}");
            assert_eq!(seal.options.reading, choice);
            assert_eq!(seal.archive.zip_central_directory, Some(reading.directory));
            assert_eq!(seal.entries, reading.entries);
            // Its data is where that directory says, moved by what is in front. Where a
            // place and a length are of two directories, what they differ by is not
            // that, and nothing tells the two cases apart.
            let is_found = records.iter().all(|record| record.metadata.kind == ArchiveReported::Reported(EntryKind::Directory) || contents(&mut *session, record).is_ok());
            let is_of_two = name == "two-directories" || (name == "length-of-the-last-record" && expected == ["b.txt"]);
            assert_eq!(is_found, !is_of_two, "{name}, {choice:?}");
            // As a job that is pinned by the seal opens it.
            assert_eq!(list(&mut *try_open(&bytes, &seal.options).unwrap()), (records, seal), "{name}");
        };
        opens(ArchiveReadingChoice::Preferred, &dispute.readings[0], expected[0]);
        for (reading, expected) in dispute.readings.iter().zip(expected) {
            opens(ArchiveReadingChoice::At(reading.directory), reading, expected);
        }
    }
}

/// 0031 item 1: "Open Anyway" is offered for what opens, and for nothing else.
#[test]
fn what_is_offered_of_a_disputed_archive_opens_and_nothing_is_refused_after_it() {
    let disputes: Vec<(&str, ArchiveDispute)> =
        fixtures::all().iter().filter_map(|fixture| Some((fixture.path, assert_a_dispute_is_answered_by_whoever_found_it(&RustZipBackend, &fixture.bytes)?))).collect();
    assert_eq!(disputes.len(), 8, "{disputes:?}");

    // The preferred one is whole, and why it is not offered is said for the log.
    let what = |name: &str| &disputes.iter().find(|(path, _)| *path == format!("zip/{name}.zip")).unwrap().1.what;
    assert_eq!(what("two-ends-last-piled-up").matches("cannot be opened: its entries lie on top of each other").count(), 1);
    assert_eq!(what("two-ends-both-piled-up").matches("cannot be opened: its entries lie on top of each other").count(), 2);
}

/// What is false about the reading that was opened is told as well, and nothing of
/// what an end says that leads elsewhere.
#[test]
fn an_opened_reading_has_the_remarks_that_are_about_it() {
    let about = |name: &str, choice: fn(&ArchiveDispute) -> ArchiveReadingChoice| -> Vec<ArchiveEndStatement> {
        let bytes = read(&format!("zip/{name}.zip"));
        let choice = choice(&dispute(&bytes, ArchiveReadingChoice::Undisputed));
        let session = try_open(&bytes, &with_reading(choice)).unwrap();
        let wrong = session.facts().anomalies.iter().filter_map(|anomaly| if let ArchiveAnomaly::EndRecordWrong { about, .. } = anomaly { Some(*about) } else { None });
        wrong.collect()
    };
    let second = |dispute: &ArchiveDispute| ArchiveReadingChoice::At(dispute.readings[1].directory);
    use ArchiveEndStatement::*;
    assert_eq!(about("two-ends-one-split", |_| ArchiveReadingChoice::Preferred), [Volumes]);
    assert_eq!(about("two-ends-one-split", second), []);
    assert_eq!(about("length-of-the-last-record", |_| ArchiveReadingChoice::Preferred), [DirectoryLength]);
    assert_eq!(about("cut-comment-after-another-end", |_| ArchiveReadingChoice::Preferred), [CommentLength]);
}

/// 0024 item 2.2.
#[test]
fn a_reading_that_is_not_there_is_disputed_again() {
    let elsewhere = ArchiveReadingChoice::At(JobArchiveCentralDirectory { offset: 1, len: 46 });
    let bytes = read("zip/two-ends.zip");
    assert_eq!(dispute(&bytes, elsewhere), dispute(&bytes, ArchiveReadingChoice::Undisputed));

    // Also of an archive that leads to one place, and naming that one opens it.
    let bytes = read("zip/plain.zip");
    let [only] = dispute(&bytes, elsewhere).readings[..] else { panic!("one reading") };
    assert_eq!(only.entries, 3);
    let session = try_open(&bytes, &with_reading(ArchiveReadingChoice::At(only.directory))).unwrap();
    assert_eq!(session.facts().anomalies, [], "and nothing is disputed");

    // Two starts, neither of them whole: there is nothing to prefer.
    let mut bytes = read("zip/two-directories.zip");
    let second = bytes.windows(4).rposition(|bytes| bytes == b"PK\x01\x02").unwrap();
    bytes[second + 28..second + 30].copy_from_slice(&[0xff, 0xff]);
    assert_eq!(dispute(&bytes, ArchiveReadingChoice::Undisputed).readings, []);
    assert_eq!(dispute(&bytes, ArchiveReadingChoice::Preferred).readings, []);
}

/// What zip64's records and its marks, all bits set, can say that is not so.
#[test]
fn a_locator_is_a_statement_too() {
    use ArchiveEndStatement::*;
    let changed = |name: &str, change: &dyn Fn(&mut Vec<u8>, usize)| {
        let mut bytes = read(&format!("zip/{name}.zip"));
        let end = bytes.windows(4).rposition(|bytes| bytes == b"PK\x05\x06").unwrap();
        change(&mut bytes, end);
        outcome(&bytes)
    };
    let locator = |declared: u64| [b"PK\x06\x07\0\0\0\0", &declared.to_le_bytes()[..], &[1, 0, 0, 0]].concat();

    // It says another place than the one where the record is.
    assert_eq!(changed("zip64", &|bytes, end| bytes[end - 12] ^= 1), Outcome::Opens(2, vec![Zip64]));
    // There is none, and the old record has it all.
    assert_eq!(changed("dup", &|bytes, end| drop(bytes.splice(end..end, locator(7)))), Outcome::Opens(2, vec![Zip64]));
    // The old one leaves its length to a record that is not there, or gives a place
    // that would mean that something was put before the archive.
    assert_eq!(changed("dup", &|bytes, end| bytes[end + 12..end + 16].fill(0xff)), Outcome::Opens(2, vec![DirectoryLength]));
    let another_shift = |bytes: &mut Vec<u8>, end: usize| bytes[end + 16..end + 20].copy_from_slice(&[5, 0, 0, 0]);
    assert_eq!(changed("zip64", &another_shift), Outcome::Disputed(vec![2]), "one directory, and two places for each entry");

    // 0022 item 2: a real end whose directory is not to be found is not passed over
    // for an earlier one.
    let another_end = |bytes: &mut Vec<u8>, _: usize| bytes.extend([&locator(7)[..], b"PK\x05\x06\0\0\0\0\x01\0\x01\0\x09\0\0\0\x05\0\0\0\0\0"].concat());
    assert_eq!(changed("dup", &another_end), Outcome::Malformed);
    let looks_like_an_end = |bytes: &mut Vec<u8>, _: usize| bytes.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0\x09\0\0\0\x05\0\0\0\0\0");
    assert_eq!(changed("dup", &looks_like_an_end), Outcome::Opens(2, vec![]));
}

/// Whoever is asked what is wrong gets both numbers.
#[test]
fn a_false_statement_is_told_with_what_is_true() {
    let anomalies = open("zip/count-too-small.zip").facts().anomalies.clone();
    let [ArchiveAnomaly::EndRecordWrong { what, .. }] = &anomalies[..] else { panic!("{anomalies:?}") };
    assert!(what.contains("the number of entries is 1, and it is 3"), "{what}");
}

#[test]
fn data_after_the_archive_is_reported() {
    assert_eq!(open("zip/appended.zip").facts().anomalies, [ArchiveAnomaly::TrailingData { bytes: 22 }]);
}

/// There is one directory, in a second place too: at the offset that it gives, and an
/// encrypted one where its length leads. That is one start more.
#[test]
fn an_encrypted_directory_is_a_place_too() {
    let mut bytes = read("zip/plain.zip");
    let end = bytes.windows(4).rposition(|bytes| bytes == b"PK\x05\x06").unwrap();
    let directory = u32::from_le_bytes(bytes[end + 16..end + 20].try_into().unwrap()) as usize;
    bytes[directory..directory + 4].copy_from_slice(b"PK\x06\x08");
    let encrypted = BackendRefusal::Unsupported(ArchiveFeature::Encryption(ArchiveEncryptionScheme::EncryptedHeaders));
    assert_eq!(try_open(&bytes, &ArchiveOpenOptions::default()).err(), Some(encrypted.into()));

    let second = bytes.windows(4).position(|bytes| bytes == b"PK\x01\x02").unwrap();
    bytes[end + 12..end + 16].copy_from_slice(&((end - second) as u32).to_le_bytes());
    let dispute = dispute(&bytes, ArchiveReadingChoice::Undisputed);
    assert!(dispute.what.contains("an encrypted directory"), "{dispute:?}");
    assert_eq!(dispute.readings.len(), 1);
}

#[test]
fn the_self_test_passes() {
    let report = RustZipBackend.self_test(&JobStageContext::detached());
    assert_eq!(report.formats.len(), 1);
    assert_eq!(report.formats[0].failure, None);
}

/// Hostile input, by the thousand: every fixture cut at every length, and with
/// every byte of it changed in four ways. Nothing panics, and whatever opens can
/// be listed to its end and sealed with what was listed. What can be read of it is what
/// was listed, and the same in one pass as entry by entry; half of them are read, as that
/// takes most of the time.
#[test]
fn no_damage_makes_it_panic() {
    let try_out = |bytes: &[u8], reads: bool| {
        if let Ok(mut session) = try_open(bytes, &ArchiveOpenOptions::default()) {
            let (records, seal) = list(&mut *session);
            assert_eq!(records.len() as u64, seal.entries);
            if !reads {
                return;
            }
            let one_by_one: Vec<_> = records.iter().map(|record| contents(&mut *session, record)).collect();
            for (record, contents) in records.iter().zip(&one_by_one) {
                if let (Ok(contents), ArchiveReported::Reported(EntryKind::File)) = (contents, &record.metadata.kind) {
                    assert_eq!(ArchiveReported::Reported(contents.len() as u64), record.metadata.size);
                    assert_eq!(ArchiveReported::Reported(EntryChecksum::Crc32(crc32fast::hash(contents))), record.metadata.checksum);
                }
            }
            let in_one_pass: Vec<_> = records.into_iter().zip(one_by_one).collect();
            assert_eq!(all_in_order(session), in_one_pass);
        }
    };
    for fixture in fixtures::all().into_iter().filter(|fixture| fixture.path.starts_with("zip/")) {
        for len in 0..fixture.bytes.len() {
            try_out(&fixture.bytes[..len], len % 2 == 0);
        }
        let mut changed = fixture.bytes.clone();
        for at in 0..changed.len() {
            for (byte, reads) in [(0, false), (0xff, true), (changed[at] ^ 1, true), (changed[at].wrapping_add(0x80), false)] {
                changed[at] = byte;
                try_out(&changed, reads);
            }
            changed[at] = fixture.bytes[at];
        }
    }
}
