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
use std::ops::ControlFlow;
use std::path::PathBuf;

use diogenes_archive::testing::ToyArchiveSource;
use diogenes_archive::{ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSession, BackendAttemptError, JobStageContext};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveAppleDoublePresence, ArchiveFeature, ArchiveListingSeal, ArchiveOpenOptions, ArchiveReported, BackendRefusal, EntryChecksum, EntryKind,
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

fn refusal(path: &str) -> BackendRefusal {
    match try_open(&read(path), &ArchiveOpenOptions::default()) {
        Err(BackendAttemptError::Refused(refusal)) => refusal,
        other => panic!("{path}: {other:?}"),
    }
}

fn list(session: &mut dyn ArchiveSession) -> (Vec<EntryRecord>, ArchiveListingSeal) {
    let mut records = Vec::new();
    let mut keep = |record| {
        records.push(record);
        ControlFlow::Continue(())
    };
    let seal = session.list(&mut keep, &JobStageContext::detached()).unwrap();
    (records, seal)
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
# does not\".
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
    for anomaly in &facts.anomalies {
        writeln!(out, "  anomaly: {anomaly:?}").unwrap();
    }
    let methods: Vec<String> = facts.methods.iter().map(|used| format!("{} {:?}", used.entries, used.method)).collect();
    writeln!(out, "  methods: {}; encryption: {}", methods.join(", "), reported(&facts.encryption)).unwrap();
    if facts.apple_double != ArchiveAppleDoublePresence::None {
        writeln!(out, "  AppleDouble: {:?}", facts.apple_double).unwrap();
    }

    for EntryRecord { ordinal, metadata, check, own_header_disagrees } in &records {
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
            reported(&check.data_offset),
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
        let EntryOwnHeaderDisagreement { name, size, method, checksum } = own_header_disagrees;
        let points = [(name, "name"), (size, "size"), (method, "method"), (checksum, "checksum")];
        let points: Vec<&str> = points.into_iter().filter_map(|(disagrees, point)| disagrees.then_some(point)).collect();
        if !points.is_empty() {
            writeln!(out, "      its own header has another {}", points.join(", ")).unwrap();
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
    assert_eq!(session.facts().anomalies, [ArchiveAnomaly::DuplicateNames { count: 2 }]);
    let (records, _) = list(&mut *session);
    assert_eq!(names(&records), ["notes.txt", "notes.txt"]);
    assert_ne!(records[0].check, records[1].check, "one name, two entries");
    let offsets: Vec<_> = records.iter().map(|record| record.check.data_offset).collect();
    assert_eq!(offsets, [39, 82].map(ArchiveReported::Reported));
}

/// 0007 D3, acceptance.
#[test]
fn a_header_that_names_its_entry_differently_is_reported() {
    let mut session = open("zip/cdlh.zip");
    let one_name = [ArchiveAnomaly::OwnHeadersDisagree { name: 1, size: 0, method: 0, checksum: 0 }];
    let its_name = EntryOwnHeaderDisagreement { name: true, ..Default::default() };
    assert_eq!(session.facts().anomalies, one_name);
    let (records, _) = list(&mut *session);
    assert_eq!(names(&records), ["safe.txt"], "the directory decides");
    assert_eq!(records[0].own_header_disagrees, its_name);
    for other in ["flag-disagrees", "field-disagrees", "masked-name"] {
        let mut session = open(&format!("zip/{other}.zip"));
        assert_eq!(session.facts().anomalies, one_name, "{other}");
        assert_eq!(list(&mut *session).0[0].own_header_disagrees, its_name, "{other}");
    }
}

/// 0024 item 2, "What an own header's disagreement is". Each point by itself, and
/// what is no statement is not taken for a false one.
#[test]
fn a_header_is_compared_with_the_directory_on_four_points() {
    let mut session = open("zip/own-headers-disagree.zip");
    assert_eq!(session.facts().anomalies, [ArchiveAnomaly::OwnHeadersDisagree { name: 0, size: 2, method: 1, checksum: 2 }]);
    assert!(!session.facts().others_may_show_different_files(), "the names are the same");

    let none = EntryOwnHeaderDisagreement::default();
    let (size, method, checksum) =
        (EntryOwnHeaderDisagreement { size: true, ..none }, EntryOwnHeaderDisagreement { method: true, ..none }, EntryOwnHeaderDisagreement { checksum: true, ..none });
    let expected = [size, size, method, checksum, none, checksum, none, none];
    let found: Vec<EntryOwnHeaderDisagreement> = list(&mut *session).0.iter().map(|record| record.own_header_disagrees).collect();
    assert_eq!(found, expected);
}

/// 0007 "What was checked", the third row for this backend: the directory's
/// order, nothing folded, the bytes as they are.
#[test]
fn a_reversed_directory_is_listed_in_its_own_order() {
    let mut session = open("zip/rev.zip");
    assert_eq!(session.facts().anomalies, []);
    assert_eq!(session.facts().apple_double, ArchiveAppleDoublePresence::Sequestered);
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
    for ordinal in [2, u64::MAX] {
        let missing = EntryRef { ordinal, ..crossed.clone() };
        let Err(ArchiveError::EntryDoesNotMatch(mismatch)) = reader.record(&missing) else { panic!("found an entry") };
        assert_eq!(mismatch.found, None);
    }
}

/// Reading is roadmap package M2.E. Until then it is refused in words, not by a
/// panic: these methods are in reach of any caller.
#[test]
fn contents_are_declined() {
    let mut session = open("zip/plain.zip");
    let (records, _) = list(&mut *session);
    let wanted = EntryRef { ordinal: 1, check: records[1].check.clone() };
    let declined = session.indexed().unwrap().open_entry(&wanted, &ArchiveSecrets::NotAsked).err();
    assert!(matches!(declined, Some(ArchiveError::Unsupported(ArchiveFeature::Other(_)))), "{declined:?}");
    let declined = session.into_sequential().err();
    assert!(matches!(declined, Some(ArchiveError::Unsupported(ArchiveFeature::Other(_)))), "{declined:?}");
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
        if session.facts().apple_double != ArchiveAppleDoublePresence::None {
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
fn an_entry_without_a_header_of_its_own_is_listed_without_an_offset() {
    let (records, _) = list(&mut *open("zip/header-outside.zip"));
    assert_eq!(names(&records), ["beyond-the-end.txt", "in-the-middle.txt", "sound.txt"]);
    let has_data: Vec<bool> = records.iter().map(|record| matches!(record.check.data_offset, ArchiveReported::Reported(_))).collect();
    assert_eq!(has_data, [false, false, true]);
}

#[test]
fn what_is_refused_is_refused_for_what_it_is() {
    assert_eq!(refusal("zip/not-a-zip.zip"), BackendRefusal::NotThisFormat);
    assert_eq!(refusal("tar/dup.tar"), BackendRefusal::NotThisFormat);
    for split in ["zip/split.zip", "zip/two-ends-one-split.zip"] {
        assert_eq!(refusal(split), BackendRefusal::Unsupported(ArchiveFeature::MultiVolume), "{split}");
    }
    let damaged = [
        "cut-short",
        "cut-comment",
        "cut-directory",
        "two-ends",
        "two-directories",
        "zip64-two-ends",
        "entry-after-signature",
        "count-too-large",
        "count-too-small",
        "zip64-lies",
        "zip64-disagrees",
        "directory-outside",
        "directory-too-long",
        "directory-too-short",
    ];
    for name in damaged {
        let refusal = refusal(&format!("zip/{name}.zip"));
        assert!(matches!(refusal, BackendRefusal::Malformed { at: Some(_), .. }), "{name}: {refusal:?}");
    }
}

#[test]
fn the_self_test_passes() {
    let report = RustZipBackend.self_test(&JobStageContext::detached());
    assert_eq!(report.formats.len(), 1);
    assert_eq!(report.formats[0].failure, None);
}

/// Hostile input, by the thousand: every fixture cut at every length, and with
/// every byte of it changed in four ways. Nothing panics, and whatever opens can
/// be listed to its end and sealed with what was listed.
#[test]
fn no_damage_makes_it_panic() {
    let try_out = |bytes: &[u8]| {
        if let Ok(mut session) = try_open(bytes, &ArchiveOpenOptions::default()) {
            let (records, seal) = list(&mut *session);
            assert_eq!(records.len() as u64, seal.entries);
        }
    };
    for fixture in fixtures::all().into_iter().filter(|fixture| fixture.path.starts_with("zip/")) {
        for len in 0..fixture.bytes.len() {
            try_out(&fixture.bytes[..len]);
        }
        let mut changed = fixture.bytes.clone();
        for at in 0..changed.len() {
            for byte in [0, 0xff, changed[at] ^ 1, changed[at].wrapping_add(0x80)] {
                changed[at] = byte;
                try_out(&changed);
            }
            changed[at] = fixture.bytes[at];
        }
    }
}
