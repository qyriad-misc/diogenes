//! Every type of this crate crosses the job boundary unchanged, in both of
//! the wire's encodings (0008 §2; roadmap M0.2b).

mod samples;
#[path = "../../diogenes-job-model/tests/support/mod.rs"]
mod support;

use diogenes_archive_model::*;
use samples::*;
use support::{WireCoverage, assert_round_trips};

#[test]
fn every_type_round_trips() {
    let mut wire = WireCoverage::default();
    let other = || "other".to_owned();

    // format.rs
    wire.samples(&[tar_zst()]);
    wire.samples(&[
        ArchiveContainer::Zip,
        ArchiveContainer::Tar,
        ArchiveContainer::SevenZ,
        ArchiveContainer::Rar,
        ArchiveContainer::Cpio,
        ArchiveContainer::Ar,
        ArchiveContainer::Iso9660,
        ArchiveContainer::Cab,
        ArchiveContainer::Xar,
        ArchiveContainer::Lha,
        ArchiveContainer::AppleArchive,
        ArchiveContainer::RawStream,
        ArchiveContainer::Other(other()),
    ]);
    wire.samples(&[
        ArchiveStreamFilter::Gzip,
        ArchiveStreamFilter::Bzip2,
        ArchiveStreamFilter::Xz,
        ArchiveStreamFilter::Lzma,
        ArchiveStreamFilter::Zstd,
        ArchiveStreamFilter::Lz4,
        ArchiveStreamFilter::Lzip,
        ArchiveStreamFilter::Compress,
        ArchiveStreamFilter::Other(other()),
    ]);
    wire.samples(&[
        EntryCompressionMethod::Stored,
        EntryCompressionMethod::Deflate,
        EntryCompressionMethod::Deflate64,
        EntryCompressionMethod::Bzip2,
        EntryCompressionMethod::Lzma,
        EntryCompressionMethod::Lzma2,
        EntryCompressionMethod::Xz,
        EntryCompressionMethod::Zstd,
        EntryCompressionMethod::Ppmd,
        EntryCompressionMethod::Other(other()),
    ]);
    wire.samples(&[
        ArchiveEncryptionScheme::ZipCrypto,
        ArchiveEncryptionScheme::WinZipAes,
        ArchiveEncryptionScheme::SevenZAes,
        ArchiveEncryptionScheme::Rar5Aes,
        ArchiveEncryptionScheme::EncryptedHeaders,
        ArchiveEncryptionScheme::Other(other()),
    ]);
    let readings = [ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred, ArchiveReadingChoice::At(dispute().readings[0].directory)];
    wire.samples(&readings);
    wire.samples(&[ArchiveOpenOptions::default(), ArchiveOpenOptions { name_encoding: Some(encoding()), reading: readings[2] }]);
    wire.samples(&[
        ArchiveCreateOptions::default(),
        ArchiveCreateOptions { method: Some(EntryCompressionMethod::Zstd), level: Some(-7), encryption: Some(ArchiveEncryptionScheme::WinZipAes) },
    ]);

    // backend.rs
    wire.samples(&[BackendId("rust-zip".to_owned())]);
    wire.samples(&[ArchiveDelegateId("gnome-autoar".to_owned())]);
    wire.samples(&[backend(), delegate()]);
    wire.samples(&[build(), BackendBuildIdentity { version: String::new(), loaded_from: None, codecs: Vec::new() }]);
    wire.samples(&[
        ArchiveVerb::List,
        ArchiveVerb::ReadEntries,
        ArchiveVerb::ExtractAll,
        ArchiveVerb::Create,
        ArchiveVerb::Rewrite,
        ArchiveVerb::Test,
    ]);
    let create = BackendCreateOffer {
        methods: vec![EntryCompressionMethod::Zstd],
        levels: Some(-7..=22),
        zip64: true,
        encryption_write: vec![ArchiveEncryptionScheme::WinZipAes],
    };
    wire.samples(&[create.clone(), BackendCreateOffer { levels: None, ..create.clone() }]);
    let every_facet = [
        EntryMetadataFacet::UnixMode,
        EntryMetadataFacet::UnixOwner,
        EntryMetadataFacet::Symlink,
        EntryMetadataFacet::Hardlink,
        EntryMetadataFacet::SpecialFile,
        EntryMetadataFacet::Xattrs,
        EntryMetadataFacet::AppleDouble,
        EntryMetadataFacet::NtfsStreams,
        EntryMetadataFacet::DosAttributes,
        EntryMetadataFacet::ModifiedTime,
        EntryMetadataFacet::CreatedTime,
        EntryMetadataFacet::AccessedTime,
        EntryMetadataFacet::SubSecondTime,
        EntryMetadataFacet::Comment,
        EntryMetadataFacet::Checksum,
    ];
    wire.samples(&every_facet);
    wire.samples(&[EntryMetadataSurface(every_facet.to_vec()), EntryMetadataSurface::default()]);
    wire.samples(&[BackendFormatOffer {
        format: tar_zst(),
        list: true,
        read: BackendReadOffer::SequentialOnly,
        create: Some(create),
        rewrite_carrying_over: false,
        encryption_read: vec![ArchiveEncryptionScheme::ZipCrypto],
        stored_names: BackendStoredNameOffer::Raw,
        name_encoding_override: true,
        reports: EntryMetadataSurface(every_facet.to_vec()),
        stores: EntryMetadataSurface::default(),
    }]);
    wire.samples(&[BackendReadOffer::None, BackendReadOffer::SequentialOnly, BackendReadOffer::IndexedPossible]);
    wire.samples(&[BackendStoredNameOffer::Raw, BackendStoredNameOffer::DecodedOnly]);

    // delegate.rs
    wire.samples(&[terms()]);
    wire.samples(&[ArchiveDelegateProgress::Bytes, ArchiveDelegateProgress::Entries, ArchiveDelegateProgress::Indeterminate]);
    wire.samples(&[ArchiveDelegateCancel::Cooperative, ArchiveDelegateCancel::KillOnly]);
    wire.samples(&[ArchiveDelegatePrompts::Routed, ArchiveDelegatePrompts::OwnUi, ArchiveDelegatePrompts::Unavailable]);

    // session.rs
    wire.samples(&[facts(), ArchiveSessionFacts { contents: ArchiveContentsFacts::AfterAllEntries, ..facts() }]);
    wire.samples(&[ArchiveContentsFacts::Known(findings()), ArchiveContentsFacts::AfterAllEntries]);
    wire.samples(&[findings()]);
    wire.samples(&[listing()]);
    wire.samples(&[own_headers(), ArchiveOwnHeaders::default()]);
    wire.samples(&[EntryDisagreementCounts::default(), EntryDisagreementCounts { name: 1, size: 2, method: 3, checksum: 4, absent: 5 }]);
    wire.samples(&[
        OwnHeaderComparisonEnd::Underway,
        OwnHeaderComparisonEnd::Finished,
        OwnHeaderComparisonEnd::LongerThanTheFile,
        OwnHeaderComparisonEnd::Stopped { because: other() },
    ]);
    wire.samples(&[EntryIndependence::Independent, EntryIndependence::SolidBlocks, EntryIndependence::Sequential]);
    wire.samples(&[ArchiveModifiability::CarryOverRewrite, ArchiveModifiability::None { because: other() }]);
    wire.samples(&[ArchiveEncryptionExtent::NoEntries, ArchiveEncryptionExtent::SomeEntries, ArchiveEncryptionExtent::Headers]);
    wire.samples(&[ArchiveMethodUse { method: EntryCompressionMethod::Ppmd, entries: 1, readable_here: false }]);
    wire.samples(&[
        ArchiveAnomaly::DuplicateNames { count: 2 },
        ArchiveAnomaly::PrependedData { bytes: 512 },
        ArchiveAnomaly::OpenedLeniently { refused_by: backend(), text: other() },
        ArchiveAnomaly::Disputed(dispute()),
        ArchiveAnomaly::EndRecordWrong { about: ArchiveEndStatement::EntryCount, what: other() },
        ArchiveAnomaly::TrailingData { bytes: 7 },
        ArchiveAnomaly::EntriesShareData { entries: 2 },
    ]);
    wire.samples(&[dispute(), ArchiveDispute { what: String::new(), readings: Vec::new() }]);
    wire.samples(&dispute().readings);
    wire.samples(&[
        ArchiveEndStatement::EntryCount,
        ArchiveEndStatement::DirectoryPlace,
        ArchiveEndStatement::DirectoryLength,
        ArchiveEndStatement::CommentLength,
        ArchiveEndStatement::Volumes,
        ArchiveEndStatement::Zip64,
    ]);
    wire.samples(&[ArchiveAppleDoublePresence::None, ArchiveAppleDoublePresence::Sequestered, ArchiveAppleDoublePresence::Inline]);

    // entry.rs
    wire.samples(&[ArchiveReported::Reported(7_u64), ArchiveReported::NotStored, ArchiveReported::NotReportedByBackend]);
    wire.samples(&[metadata()]);
    wire.samples(&[
        EntryKind::File,
        EntryKind::Directory,
        EntryKind::Symlink { target: path() },
        EntryKind::Hardlink { target: path() },
        EntryKind::Special(EntrySpecialKind::Fifo),
    ]);
    wire.samples(&[EntrySpecialKind::BlockDevice, EntrySpecialKind::CharacterDevice, EntrySpecialKind::Fifo, EntrySpecialKind::Socket]);
    wire.samples(&[timestamp()]);
    wire.samples(&[
        EntryTimestampPrecision::TwoSeconds,
        EntryTimestampPrecision::Second,
        EntryTimestampPrecision::Micros,
        EntryTimestampPrecision::HundredNanos,
        EntryTimestampPrecision::Nanos,
    ]);
    wire.samples(&[EntryTimestampZone::Utc, EntryTimestampZone::LocalUnspecified]);
    wire.samples(&[
        EntryUnixAttributes::default(),
        EntryUnixAttributes { mode: Some(0o755), uid: Some(u64::MAX), gid: Some(0), owner: Some(other()), group: Some(String::new()) },
    ]);
    wire.samples(&[
        EntryEncryption::Unencrypted,
        EntryEncryption::Encrypted { scheme: ArchiveReported::Reported(ArchiveEncryptionScheme::ZipCrypto) },
    ]);
    wire.samples(&[EntryChecksum::Crc32(u32::MAX), EntryChecksum::Other { algorithm: "BLAKE2sp".to_owned(), value: vec![0xff; 32] }]);

    // entry_path.rs
    wire.samples(&[path()]);
    wire.samples(&[
        EntryStoredName::Bytes(vec![0xff, 0x00, 0x80]),
        EntryStoredName::Wide(vec![0xd800, 0x0041, 0xdc00]),
        EntryStoredName::Utf8SameAsDecoded,
    ]);
    wire.samples(&[EntryAlternateName { source: EntryAlternateNameSource::PaxPath, stored: EntryStoredName::Utf8SameAsDecoded, used: true }]);
    wire.samples(&[EntryAlternateNameSource::ZipUnicodePath, EntryAlternateNameSource::PaxPath]);
    wire.samples(&[EntryNameDecoding { encoding: encoding(), basis: EntryNameDecodingBasis::UserOverride, lossy: true }]);
    wire.samples(&[encoding()]);
    wire.samples(&[
        EntryNameDecodingBasis::FormatMandates,
        EntryNameDecodingBasis::FlagSaysUtf8,
        EntryNameDecodingBasis::ExtraField,
        EntryNameDecodingBasis::ValidUtf8,
        EntryNameDecodingBasis::Guessed { confidence: 1 },
        EntryNameDecodingBasis::UserOverride,
        EntryNameDecodingBasis::DecodedByBackend,
    ]);
    wire.samples(&[
        EntryPathHazard::Absolute,
        EntryPathHazard::ParentRef,
        EntryPathHazard::Backslash,
        EntryPathHazard::DriveLetter,
        EntryPathHazard::Nul,
        EntryPathHazard::EmptyComponent,
    ]);
    let guess = EntryNameEncodingGuess { encoding: encoding(), confidence: 80 };
    wire.samples(std::slice::from_ref(&guess));
    wire.samples(&[
        EntryNameDeclaration::default(),
        EntryNameDeclaration { mandated: Some(encoding()), unicode_path: Some("é".to_owned()), utf8_flag: true, archive_guess: Some(guess) },
    ]);
    wire.samples(&[
        EntryCompanionRole::None,
        EntryCompanionRole::AppleDoubleSequestered,
        EntryCompanionRole::AppleDoubleInline,
        EntryCompanionRole::DsStore,
    ]);

    // identity.rs
    wire.samples(&[fingerprint(), JobArchiveFingerprint { size: 0, modified: None, zip_central_directory: None }]);
    wire.samples(&[JobArchiveCentralDirectory { offset: u64::MAX, len: 22 }]);
    wire.samples(&[seal()]);
    wire.samples(&[record()]);
    wire.samples(&[EntryOwnHeaderDisagreement::default(), EntryOwnHeaderDisagreement { name: true, size: true, method: true, checksum: true, absent: true }]);
    wire.samples(&[entry_ref()]);
    wire.samples(&[check()]);
    wire.samples(&selections());
    wire.samples(&[EntryOrdinalRange { first: entry_ref(), last: entry_ref() }]);
    wire.samples(&[EntryPredicate { globs: vec![other()] }]);

    // probe.rs
    wire.samples(&probes());
    for probe in probes() {
        if let BackendProbe::Backend { found: Ok(findings), .. } = probe {
            wire.samples(std::slice::from_ref(&findings.presence));
            wire.samples(&findings.self_test.formats);
            wire.samples(&[findings.self_test.clone(), BackendSelfTestReport::default()]);
            wire.samples(&[findings]);
        } else if let BackendProbe::Delegate { found: Ok(presence), .. } = probe {
            wire.samples(&[presence]);
        }
    }
    wire.samples(&[BackendCodeKind::Rust, BackendCodeKind::Foreign]);

    // selection.rs
    wire.samples(&[rule()]);
    wire.samples(&[BackendRuleId(other())]);
    wire.samples(&[scope(), BackendRuleScope::default()]);
    wire.samples(&[BackendRulePlatform::Macos, BackendRulePlatform::Windows, BackendRulePlatform::Kde, BackendRulePlatform::Gnome]);
    wire.samples(&[BackendFactsPredicate::CarriesAppleDouble]);
    wire.samples(&[
        BackendRuleOrigin::ShippedDefault,
        BackendRuleOrigin::UserSetting,
        BackendRuleOrigin::Automation,
        BackendRuleOrigin::JobOverride,
    ]);
    wire.samples(&[exclusion()]);
    wire.samples(&[
        BackendExclusionOrigin::Rule(BackendRuleOrigin::JobOverride),
        BackendExclusionOrigin::HealthLedger,
        BackendExclusionOrigin::Distribution,
    ]);
    wire.samples(&choices());
    wire.samples(&[resolution(), BackendResolution { governed_by: None, ..resolution() }]);
    wire.samples(&[hand_off()]);
    wire.samples(&refusals());
    wire.samples(&[
        ArchiveFeature::Method(EntryCompressionMethod::Ppmd),
        ArchiveFeature::Encryption(ArchiveEncryptionScheme::Rar5Aes),
        ArchiveFeature::MultiVolume,
        ArchiveFeature::Other(other()),
    ]);
    wire.samples(&[strike()]);
    wire.samples(&[BackendChoiceRequest { platform: BackendRulePlatform::Gnome, verb: ArchiveVerb::List, format: None }]);
    wire.samples(&[ArchiveDocumentBackendState { seal: seal(), facts: facts(), resolution: resolution() }]);

    wire.assert_complete(env!("CARGO_MANIFEST_DIR"));
}

/// Options that somebody wrote before there was a choice of reading, or without
/// one: whoever leaves it out has not chosen.
#[test]
fn a_reading_may_be_left_out() {
    let options: ArchiveOpenOptions = serde_json::from_str("{}").expect("both may be left out");
    assert_eq!(options, ArchiveOpenOptions::default());
    assert_eq!(options.reading, ArchiveReadingChoice::Undisputed);
}

/// 0024 item 3, the list.
#[test]
fn only_some_anomalies_mean_that_others_may_show_other_files() {
    let table = [
        (ArchiveAnomaly::Disputed(dispute()), true),
        (ArchiveAnomaly::EndRecordWrong { about: ArchiveEndStatement::CommentLength, what: String::new() }, true),
        (ArchiveAnomaly::OpenedLeniently { refused_by: backend(), text: String::new() }, true),
        (ArchiveAnomaly::DuplicateNames { count: 2 }, false),
        (ArchiveAnomaly::PrependedData { bytes: 1 }, false),
        (ArchiveAnomaly::TrailingData { bytes: 1 }, false),
        (ArchiveAnomaly::EntriesShareData { entries: 2 }, false),
    ];
    let with = |anomalies| ArchiveSessionFacts { anomalies, ..facts() }.others_may_show_different_files();
    for (anomaly, expected) in table {
        assert_eq!(with(vec![ArchiveAnomaly::DuplicateNames { count: 2 }, anomaly.clone()]), expected, "{anomaly:?}");
    }
    assert!(!with(vec![]));
}

/// 0037 item 4.2: another name, or headers that cannot all be true. The other points mean the
/// same files, and so does a comparison that did not get to its end.
#[test]
fn only_some_of_what_own_headers_say_means_that_others_may_show_other_files() {
    use OwnHeaderComparisonEnd::*;
    let none = EntryDisagreementCounts::default();
    let others = EntryDisagreementCounts { size: 9, method: 9, checksum: 9, absent: 9, ..none };
    for end in [Underway, Finished, LongerThanTheFile, Stopped { because: String::new() }] {
        for (disagree, by_name) in [(none, false), (others, false), (EntryDisagreementCounts { name: 1, ..none }, true)] {
            let own_headers = ArchiveOwnHeaders::Compared { entries: 9, disagree, end: end.clone() };
            assert_eq!(own_headers.others_may_show_different_files(), by_name || end == LongerThanTheFile, "{own_headers:?}");
        }
    }
    assert!(!ArchiveOwnHeaders::NotCompared.others_may_show_different_files());
}

/// Every unit there is: a stored name is whatever the archive held, and is the
/// only thing that still identifies an entry whose name did not decode.
#[test]
fn a_stored_name_keeps_every_unit() {
    assert_round_trips(&EntryStoredName::Bytes((0..=u8::MAX).collect()));
    assert_round_trips(&EntryStoredName::Wide((0..=u16::MAX).collect()));
}

/// The shorthand leaves nothing out: the units of a name are the same however
/// it is written, and a name the backend did not hand over has none.
#[test]
fn a_stored_name_has_its_units_even_when_it_is_the_shorthand() {
    let in_utf8 = |stored| EntryPath { stored, decoded: "日本.txt".to_owned(), ..path() };
    let short = in_utf8(ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded));
    let long = in_utf8(ArchiveReported::Reported(EntryStoredName::Bytes("日本.txt".into())));
    assert_eq!(short.stored_units(), Some(EntryNameUnits::Bytes("日本.txt".as_bytes())));
    assert_eq!(short.stored_units(), long.stored_units());

    let wide = in_utf8(ArchiveReported::Reported(EntryStoredName::Wide(vec![0xd800, 0x41])));
    assert_eq!(wide.stored_units(), Some(EntryNameUnits::Wide(&[0xd800, 0x41])));
    assert_eq!(in_utf8(ArchiveReported::NotReportedByBackend).stored_units(), None);
}

/// "Neither is ever replaced by a default" (0007 D6): the two ways of not
/// knowing, and knowing zero, stay three things on the wire.
#[test]
fn not_stored_and_not_reported_and_zero_are_told_apart() {
    let ways = [ArchiveReported::Reported(0_u64), ArchiveReported::NotStored, ArchiveReported::NotReportedByBackend];
    let on_the_wire: Vec<Vec<u8>> = ways.iter().map(|way| postcard::to_stdvec(way).expect("encodes")).collect();
    assert_ne!(on_the_wire[0], on_the_wire[1]);
    assert_ne!(on_the_wire[1], on_the_wire[2]);
    assert_ne!(on_the_wire[0], on_the_wire[2]);
}

/// 0007 D4 writes the origins as an order, and D4.1 lets the highest win.
#[test]
fn a_later_origin_outranks_an_earlier_one() {
    assert!(BackendRuleOrigin::ShippedDefault < BackendRuleOrigin::UserSetting);
    assert!(BackendRuleOrigin::UserSetting < BackendRuleOrigin::Automation);
    assert!(BackendRuleOrigin::Automation < BackendRuleOrigin::JobOverride);
}

/// A RAR called `x.zip`: the rule that governs is the one for what the archive
/// is, and a rule for no format in particular waits its turn (0014 item 4).
#[test]
fn the_rule_that_governs_is_for_the_format_that_was_found() {
    let format = |container| ArchiveFormat { container, filters: Vec::new() };
    let rule_for = |id: &str, format| BackendRule {
        id: BackendRuleId(id.to_owned()),
        when: BackendRuleScope { format, ..BackendRuleScope::default() },
        ..rule()
    };
    let rules = [
        rule_for("zip", Some(format(ArchiveContainer::Zip))),
        rule_for("rar", Some(format(ArchiveContainer::Rar))),
        rule_for("anything", None),
        rule_for("cab, too late", Some(format(ArchiveContainer::Cab))),
    ];
    let governs = |rules: &[BackendRule], container| governing_rule(rules, &format(container)).map(|rule| rule.id.0.clone());
    assert_eq!(governs(&rules, ArchiveContainer::Rar).as_deref(), Some("rar"));
    assert_eq!(governs(&rules, ArchiveContainer::Cab).as_deref(), Some("anything"));
    assert_eq!(governs(&rules[..2], ArchiveContainer::Cab), None);
}

#[test]
fn a_probe_says_whom_it_is_about() {
    let candidates: Vec<BackendCandidate> = probes().iter().map(BackendProbe::candidate).collect();
    assert_eq!(candidates, [backend(), backend(), delegate(), delegate()]);
}

/// The published test vectors for "", "a" and "foobar"
/// (<http://www.isthe.com/chongo/src/fnv/test_fnv.c>).
#[test]
fn a_stored_names_hash_is_fnv_1a() {
    for (text, expected) in [("", 0xcbf2_9ce4_8422_2325_u64), ("a", 0xaf63_dc4c_8601_ec8c), ("foobar", 0x8594_4171_f739_67e8)] {
        assert_eq!(stored_name_hash(EntryNameUnits::Bytes(text.as_bytes())), expected, "{text:?}");
    }
    let wide = EntryNameUnits::Wide(&[0x0061, 0xd800]);
    assert_eq!(stored_name_hash(wide), stored_name_hash(EntryNameUnits::Bytes(&[0x61, 0x00, 0x00, 0xd8])), "UTF-16LE");
}

/// 0016 item 7. What a listing must flag, whichever backend made it.
#[test]
fn a_names_hazards_are_found_whatever_separates_it() {
    use EntryPathHazard::*;
    let table: &[(&str, &[EntryPathHazard])] = &[
        ("folder/file.txt", &[]),
        ("folder/", &[]),
        ("./a", &[]),
        ("..a/b..", &[]),
        ("a:b", &[DriveLetter]),
        ("ab:c", &[]),
        ("日本/語.txt", &[]),
        ("/etc/passwd", &[Absolute]),
        ("//server/share", &[Absolute, EmptyComponent]),
        ("../x", &[ParentRef]),
        ("a/..", &[ParentRef]),
        ("a/../", &[ParentRef]),
        ("..", &[ParentRef]),
        ("..\\x", &[ParentRef, Backslash]),
        ("\\x", &[Absolute, Backslash]),
        ("C:\\x", &[Backslash, DriveLetter]),
        ("a\0b", &[Nul]),
        ("a//b", &[EmptyComponent]),
        ("", &[EmptyComponent]),
        ("/", &[Absolute, EmptyComponent]),
    ];
    for (name, expected) in table {
        assert_eq!(entry_path_hazards(name), *expected, "{name:?}");
    }
}

/// Said on every platform, since a listing does not know where its entries will go
/// (0016 item 7). And what is *not* said: a name that Windows reserves or cannot
/// write is not one that leads out. It is changed when it is written, by
/// `destination_name` under Windows' rules, which reports each change (0007 D6).
#[test]
fn what_windows_makes_of_a_name_is_flagged_if_it_leads_elsewhere() {
    use EntryPathHazard::*;
    let table: &[(&str, &[EntryPathHazard])] = &[
        ("C:x", &[DriveLetter]),
        ("c:/x", &[DriveLetter]),
        ("C:\\..\\x", &[ParentRef, Backslash, DriveLetter]),
        ("a/..\\..\\x", &[ParentRef, Backslash]),
        ("\\\\server\\share\\x", &[Absolute, Backslash, EmptyComponent]),
        ("\\\\?\\C:\\x", &[Absolute, Backslash, EmptyComponent]),
        ("\\\\.\\COM1", &[Absolute, Backslash, EmptyComponent]),
        ("folder\\", &[Backslash]),
        ("é:x", &[]),
        ("CON", &[]),
        ("nul.txt", &[]),
        ("COM¹", &[]),
        ("file.txt:stream", &[]),
        ("trailing-dot.", &[]),
        ("trailing-space ", &[]),
        ("what?*<>|\"", &[]),
    ];
    for (name, expected) in table {
        assert_eq!(entry_path_hazards(name), *expected, "{name:?}");
    }
}
