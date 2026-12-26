//! One of each archive value that takes some building. `diogenes-job-proto`'s
//! tests include this file by path, since its types hold these.
#![allow(dead_code, reason = "each test crate that includes this file uses a part of it")]

use diogenes_archive_model::*;
use diogenes_job_model::{JobTimestamp, JobWireOsString, JobWirePath};

pub fn backend() -> BackendCandidate {
    BackendCandidate::Backend(BackendId("libarchive".to_owned()))
}

pub fn delegate() -> BackendCandidate {
    BackendCandidate::Delegate(ArchiveDelegateId("macos-ditto".to_owned()))
}

pub fn build() -> BackendBuildIdentity {
    BackendBuildIdentity {
        version: "libarchive 3.8.1".to_owned(),
        // Ill-formed on purpose: a library's path is a path like any other.
        loaded_from: Some(JobWirePath { os: JobWireOsString::Unix(b"/opt/\xff/libarchive.so.13".to_vec()), access_grant: None }),
        codecs: vec!["zlib".to_owned(), "zstd".to_owned()],
    }
}

pub fn tar_zst() -> ArchiveFormat {
    ArchiveFormat { container: ArchiveContainer::Tar, filters: vec![ArchiveStreamFilter::Zstd] }
}

pub fn encoding() -> EntryNameEncoding {
    EntryNameEncoding("Shift_JIS".to_owned())
}

/// A name that is not UTF-8, decoded by a guess, with a second name beside it.
pub fn path() -> EntryPath {
    EntryPath {
        stored: ArchiveReported::Reported(EntryStoredName::Bytes(b"..\\\x93\xfa\x96\x7b.txt".to_vec())),
        alternates: vec![EntryAlternateName {
            source: EntryAlternateNameSource::ZipUnicodePath,
            stored: EntryStoredName::Bytes("日本.txt".as_bytes().to_vec()),
            used: false,
        }],
        decoded: "..\\日本.txt".to_owned(),
        decoding: EntryNameDecoding { encoding: encoding(), basis: EntryNameDecodingBasis::Guessed { confidence: 80 }, lossy: false },
        hazards: vec![EntryPathHazard::Backslash, EntryPathHazard::ParentRef],
    }
}

pub fn check() -> EntryCheck {
    EntryCheck {
        stored_name_hash: u64::MAX,
        size: ArchiveReported::Reported(0),
        checksum: ArchiveReported::Reported(EntryChecksum::Crc32(0xdead_beef)),
        entry_offset: ArchiveReported::NotReportedByBackend,
    }
}

pub fn entry_ref() -> EntryRef {
    EntryRef { ordinal: 41, check: check() }
}

/// A DOS time: two-second steps and no zone.
pub fn timestamp() -> EntryTimestamp {
    EntryTimestamp { seconds: 315_532_800, nanos: 0, precision: EntryTimestampPrecision::TwoSeconds, zone: EntryTimestampZone::LocalUnspecified }
}

pub fn metadata() -> EntryMetadata {
    EntryMetadata {
        path: path(),
        kind: ArchiveReported::Reported(EntryKind::Symlink { target: path() }),
        size: ArchiveReported::Reported(u64::MAX),
        packed_size: ArchiveReported::NotReportedByBackend,
        modified: ArchiveReported::Reported(timestamp()),
        created: ArchiveReported::NotStored,
        accessed: ArchiveReported::NotReportedByBackend,
        unix: ArchiveReported::Reported(EntryUnixAttributes { mode: Some(0o120_777), uid: Some(0), ..EntryUnixAttributes::default() }),
        dos_attributes: ArchiveReported::Reported(0x20),
        method: ArchiveReported::Reported(EntryCompressionMethod::Other("BCJ2 + LZMA2".to_owned())),
        encryption: ArchiveReported::Reported(EntryEncryption::Encrypted { scheme: ArchiveReported::NotReportedByBackend }),
        checksum: ArchiveReported::NotStored,
        xattr_names: ArchiveReported::Reported(vec!["com.apple.quarantine".to_owned()]),
        ntfs_stream_names: ArchiveReported::NotStored,
        comment: ArchiveReported::Reported(String::new()),
    }
}

pub fn record() -> EntryRecord {
    EntryRecord {
        ordinal: 41,
        metadata: metadata(),
        check: check(),
    }
}

/// Two readings, the second of an archive with nothing in it.
pub fn dispute() -> ArchiveDispute {
    let reading = |offset, len, entries| ArchiveReading { directory: JobArchiveCentralDirectory { offset, len }, entries };
    ArchiveDispute { what: "at offset 512 one directory, at 4096 another".to_owned(), readings: vec![reading(512, 92, 2), reading(4096, 0, 0)] }
}

pub fn fingerprint() -> JobArchiveFingerprint {
    JobArchiveFingerprint {
        size: 1 << 40,
        modified: Some(JobTimestamp { seconds: 1_798_156_800, nanos: 5 }),
        zip_central_directory: Some(JobArchiveCentralDirectory { offset: 1 << 39, len: 7 }),
    }
}

pub fn seal() -> ArchiveListingSeal {
    ArchiveListingSeal {
        backend: BackendId("libarchive".to_owned()),
        build: build(),
        options: ArchiveOpenOptions { name_encoding: Some(encoding()), reading: ArchiveReadingChoice::Preferred },
        archive: fingerprint(),
        entries: 1_000_000,
        digest: 0xcbf2_9ce4_8422_2325,
    }
}

pub fn facts() -> ArchiveSessionFacts {
    ArchiveSessionFacts {
        format: tar_zst(),
        independence: EntryIndependence::Sequential,
        modifiability: ArchiveModifiability::None { because: "this backend cannot carry entries over".to_owned() },
        encryption: ArchiveReported::Reported(ArchiveEncryptionExtent::NoEntries),
        reports: EntryMetadataSurface(vec![EntryMetadataFacet::UnixMode]),
        compares_descriptions: true,
        anomalies: vec![ArchiveAnomaly::PrependedData { bytes: 2 }],
        contents: ArchiveContentsFacts::Known(findings()),
    }
}

pub fn findings() -> ArchiveContentsFindings {
    ArchiveContentsFindings {
        methods: vec![ArchiveMethodUse { method: EntryCompressionMethod::Stored, entries: 3, readable_here: true }],
        apple_double: ArchiveAppleDoublePresence::Sequestered,
        anomalies: vec![ArchiveAnomaly::DuplicateNames { count: 2 }],
    }
}

pub fn listing() -> ArchiveListing {
    ArchiveListing { seal: seal(), findings: findings() }
}

pub fn own_headers() -> ArchiveOwnHeaders {
    let disagree = EntryDisagreementCounts { name: u64::MAX, size: 0, method: 1, checksum: 2, absent: 3 };
    ArchiveOwnHeaders::Compared { entries: u64::MAX, disagree, end: OwnHeaderComparisonEnd::Stopped { because: "the disk is gone".to_owned() } }
}

pub fn scope() -> BackendRuleScope {
    BackendRuleScope {
        platform: Some(BackendRulePlatform::Macos),
        format: Some(tar_zst()),
        verb: Some(ArchiveVerb::ExtractAll),
        facts: Some(BackendFactsPredicate::CarriesAppleDouble),
    }
}

pub fn rule() -> BackendRule {
    BackendRule {
        id: BackendRuleId("linux.rar.read".to_owned()),
        when: scope(),
        order: vec![delegate(), backend()],
        because: "the only one that reads it".to_owned(),
        origin: BackendRuleOrigin::ShippedDefault,
    }
}

pub fn exclusion() -> BackendExclusion {
    BackendExclusion {
        candidate: backend(),
        scope: BackendRuleScope::default(),
        because: "it crashed twice".to_owned(),
        origin: BackendExclusionOrigin::HealthLedger,
    }
}

pub fn terms() -> ArchiveDelegateTerms {
    ArchiveDelegateTerms {
        progress: ArchiveDelegateProgress::Indeterminate,
        cancel: ArchiveDelegateCancel::KillOnly,
        prompts: ArchiveDelegatePrompts::OwnUi,
    }
}

pub fn strike() -> BackendStrike {
    BackendStrike { candidate: backend(), build: build(), archive: fingerprint(), format: None }
}

/// One refusal of every kind.
pub fn refusals() -> Vec<BackendRefusal> {
    vec![
        BackendRefusal::Absent { looked_for: "libarchive.so.13".to_owned(), error: "cannot open shared object file".to_owned() },
        BackendRefusal::NotInThisBuild { because: "feature kde-kio-archive is off".to_owned() },
        BackendRefusal::NotOffered { verb: ArchiveVerb::Rewrite, format: tar_zst() },
        BackendRefusal::NotThisFormat,
        BackendRefusal::Malformed { what: "bad header checksum".to_owned(), at: Some(512) },
        BackendRefusal::Unsupported(ArchiveFeature::Method(EntryCompressionMethod::Ppmd)),
        BackendRefusal::Failed { what: "Cannot allocate memory".to_owned() },
        BackendRefusal::SelfTestFailed { format: tar_zst(), failure: "read 3 bytes of 4".to_owned() },
        BackendRefusal::Quarantined(Box::new(strike())),
        BackendRefusal::Excluded(exclusion()),
        BackendRefusal::NeedsWorkerIsolation,
        BackendRefusal::NeedsLocalPath,
        BackendRefusal::TermsUnacceptable { terms: terms(), why: "nobody is there to answer".to_owned() },
    ]
}

pub fn hand_off() -> BackendHandOff {
    BackendHandOff { from: seal(), why: BackendRefusal::NotThisFormat, verified: 12 }
}

pub fn resolution() -> BackendResolution {
    BackendResolution {
        chosen: backend(),
        build: build(),
        facts: Some(facts()),
        passed_over: refusals().into_iter().map(|refusal| (delegate(), refusal)).collect(),
        governed_by: Some(rule()),
        hand_off: Some(hand_off()),
    }
}

/// Every way a probe can turn out, for a backend and for a delegate.
pub fn probes() -> Vec<BackendProbe> {
    let ArchiveSessionFacts { format, .. } = facts();
    let offer = BackendFormatOffer {
        format: format.clone(),
        list: true,
        read: BackendReadOffer::SequentialOnly,
        create: None,
        rewrite_carrying_over: false,
        encryption_read: Vec::new(),
        stored_names: BackendStoredNameOffer::Raw,
        name_encoding_override: true,
        reports: EntryMetadataSurface(vec![EntryMetadataFacet::UnixMode]),
        stores: EntryMetadataSurface::default(),
    };
    let findings = BackendProbeFindings {
        presence: BackendPresence { build: build(), offers: vec![offer], code: BackendCodeKind::Foreign },
        self_test: BackendSelfTestReport {
            formats: vec![
                BackendFormatSelfTest { format: format.clone(), failure: None },
                BackendFormatSelfTest { format, failure: Some("read 3 bytes of 4".to_owned()) },
            ],
        },
    };
    let ditto = || ArchiveDelegateId("macos-ditto".to_owned());
    vec![
        BackendProbe::Backend { id: BackendId("libarchive".to_owned()), found: Ok(findings) },
        BackendProbe::Backend { id: BackendId("libarchive".to_owned()), found: Err(refusals().remove(0)) },
        BackendProbe::Delegate { id: ditto(), found: Ok(ArchiveDelegatePresence { build: build(), code: BackendCodeKind::Rust }) },
        BackendProbe::Delegate { id: ditto(), found: Err(refusals().remove(1)) },
    ]
}

/// One choice of every kind; the last holds another choice.
pub fn choices() -> Vec<BackendChoice> {
    let chain = BackendChoice::Chain { rules: vec![rule()], exclusions: vec![exclusion()] };
    vec![
        chain.clone(),
        BackendChoice::Pinned { seal: seal(), hand_off: Some(rule()), exclusions: Vec::new() },
        BackendChoice::Delegate { delegate: ArchiveDelegateId("macos-ditto".to_owned()), rule: rule(), otherwise: Box::new(chain) },
    ]
}

pub fn selections() -> Vec<EntrySelection> {
    vec![
        EntrySelection::All,
        EntrySelection::Refs(vec![entry_ref()]),
        EntrySelection::OrdinalRanges(vec![EntryOrdinalRange { first: entry_ref(), last: entry_ref() }]),
        EntrySelection::Predicate(EntryPredicate { globs: vec!["docs/**/*.txt".to_owned()] }),
    ]
}
