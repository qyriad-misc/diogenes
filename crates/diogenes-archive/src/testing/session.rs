//! An open toy archive: listing it and reading its entries.

use std::io;
use std::io::{Read, SeekFrom};
use std::ops::ControlFlow;
use std::sync::Arc;

use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveCreateOptions, ArchiveEncryptionExtent, ArchiveListing, ArchiveListingSeal, ArchiveMethodUse,
    ArchiveModifiability, ArchiveOpenOptions, ArchiveReported, ArchiveSessionFacts, BackendId, EntryCheck, EntryChecksum,
    EntryCompressionMethod, EntryEncryption, EntryIndependence, EntryKind, EntryMetadata, EntryNameDecoding, EntryNameDecodingBasis,
    EntryNameEncoding, EntryNameUnits, EntryPath, EntryRecord, EntryRef, EntryStoredName, JobArchiveFingerprint, entry_path_hazards,
    stored_name_hash,
};

use super::backend::{ToyArchiveBackend, toy_encryption, toy_surface};
use super::format::{ToyEntry, ToyEntryKind, hash_of, toy_format, xor_with};
use super::writer::ToyArchiveRewriter;
use crate::listing::Fnv1a64;
use crate::{
    ArchiveEntryMismatch, ArchiveError, ArchiveIndexedReader, ArchiveListingDigest, ArchiveRewriter, ArchiveSecrets,
    ArchiveSequentialReader, ArchiveSession, ArchiveSink, ArchiveSourceReader, BackendAttemptError, JobStageContext,
};

#[derive(Debug)]
pub(super) struct ToyArchiveSession {
    reader: Box<dyn ArchiveSourceReader>,
    learnt: Arc<ToyArchiveLearnt>,
}

/// What opening found out: shared between a session and its clones.
#[derive(Debug)]
struct ToyArchiveLearnt {
    backend: BackendId,
    archive: JobArchiveFingerprint,
    options: ArchiveOpenOptions,
    /// The one that opened an archive locked as a whole.
    password: Option<String>,
    entries: Vec<ToyEntry>,
    facts: ArchiveSessionFacts,
    findings: ArchiveContentsFindings,
}

impl ToyArchiveSession {
    pub(super) fn new(
        backend: BackendId,
        reader: Box<dyn ArchiveSourceReader>,
        archive: JobArchiveFingerprint,
        password: Option<String>,
        independence: EntryIndependence,
        entries: Vec<ToyEntry>,
        options: &ArchiveOpenOptions,
    ) -> Self {
        let findings = findings_of(&entries);
        let facts = facts_of(independence, &entries, password.is_some(), findings.clone());
        Self { reader, learnt: Arc::new(ToyArchiveLearnt { backend, archive, options: options.clone(), password, entries, facts, findings }) }
    }

    /// For [`ToyArchiveBackend::learning_contents_by_listing`]. Before it is cloned.
    pub(super) fn learning_contents_by_listing(mut self) -> Self {
        Arc::get_mut(&mut self.learnt).expect("it is not shared yet").facts.contents = ArchiveContentsFacts::AfterAllEntries;
        self
    }

    /// The entry `wanted` names, if it is still that entry.
    pub(super) fn verified(&self, wanted: &EntryRef) -> Result<&ToyEntry, ArchiveError> {
        let entry = usize::try_from(wanted.ordinal).ok().and_then(|index| self.learnt.entries.get(index));
        let found = entry.map(check_of);
        match entry {
            Some(entry) if found.as_ref() == Some(&wanted.check) => Ok(entry),
            _ => Err(ArchiveError::EntryDoesNotMatch(Box::new(ArchiveEntryMismatch { wanted: wanted.clone(), found }))),
        }
    }

    /// The archive's own bytes from `from` to `to`.
    pub(super) fn raw(&mut self, from: u64, to: u64) -> Result<impl Read + '_, ArchiveError> {
        self.reader.seek(SeekFrom::Start(from)).map_err(ArchiveError::from_read_error)?;
        Ok((&mut self.reader).take(to - from))
    }
}

impl ArchiveSession for ToyArchiveSession {
    fn facts(&self) -> &ArchiveSessionFacts {
        &self.learnt.facts
    }

    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError> {
        let learnt = &*self.learnt;
        let mut digest = ArchiveListingDigest::new();
        for (ordinal, entry) in (0..).zip(&learnt.entries) {
            cx.checkpoint()?;
            let record = record_of(ordinal, entry);
            digest.add(&record);
            if sink(record).is_break() {
                return Err(ArchiveError::ListingStopped);
            }
        }

        let seal = ArchiveListingSeal {
            backend: learnt.backend.clone(),
            build: ToyArchiveBackend::build(),
            options: learnt.options.clone(),
            archive: learnt.archive.clone(),
            entries: digest.entries(),
            digest: digest.digest(),
        };
        Ok(ArchiveListing { seal, findings: learnt.findings.clone() })
    }

    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
        match self.learnt.facts.independence {
            EntryIndependence::Independent => Some(self),
            EntryIndependence::SolidBlocks | EntryIndependence::Sequential => None,
        }
    }

    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
        let reader = self.reader.reopen().map_err(ArchiveError::from_read_error)?;
        Ok(Box::new(Self { reader, learnt: self.learnt.clone() }))
    }

    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
        Ok(Box::new(ToySequentialReader { reader: self.reader, learnt: self.learnt, next: 0, current: ToyEntryData::NoEntry }))
    }

    fn begin_rewrite<'s>(
        &'s mut self,
        sink: &ArchiveSink,
        options: &ArchiveCreateOptions,
        cx: &JobStageContext,
    ) -> Result<Box<dyn ArchiveRewriter + 's>, BackendAttemptError> {
        ToyArchiveBackend::refuse_options(options)?;
        Ok(Box::new(ToyArchiveRewriter::new(self, sink, cx)))
    }
}

impl ArchiveIndexedReader for ToyArchiveSession {
    fn record(&mut self, wanted: &EntryRef) -> Result<EntryRecord, ArchiveError> {
        Ok(record_of(wanted.ordinal, self.verified(wanted)?))
    }

    fn open_entry(&mut self, wanted: &EntryRef, secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, ArchiveError> {
        let entry = self.verified(wanted)?;
        let password = self.learnt.unlock(entry, secrets)?;
        let data_offset = entry.data_offset;
        let data = ToyEntryData::Open(ToyEntryProgress::new(entry, password));

        self.reader.seek(SeekFrom::Start(data_offset)).map_err(ArchiveError::from_read_error)?;
        Ok(Box::new(ToyEntryReader { reader: &mut *self.reader, data }))
    }
}

#[derive(Debug)]
struct ToySequentialReader {
    reader: Box<dyn ArchiveSourceReader>,
    learnt: Arc<ToyArchiveLearnt>,
    next: usize,
    /// The data of the entry before `next`.
    current: ToyEntryData,
}

impl ArchiveSequentialReader for ToySequentialReader {
    fn next_entry(&mut self, secrets: &ArchiveSecrets) -> Result<Option<(EntryRecord, &mut dyn Read)>, ArchiveError> {
        let Some(entry) = self.learnt.entries.get(self.next) else {
            return Ok(None);
        };
        self.current = match self.learnt.unlock(entry, secrets) {
            Ok(password) => ToyEntryData::Open(ToyEntryProgress::new(entry, password)),
            Err(locked) if *secrets == ArchiveSecrets::Declined => ToyEntryData::Locked(locked),
            Err(locked) => return Err(locked),
        };
        self.reader.seek(SeekFrom::Start(entry.data_offset)).map_err(ArchiveError::from_read_error)?;

        let record = record_of(self.next as u64, entry);
        self.next += 1;
        Ok(Some((record, self)))
    }
}

/// Reads the current entry.
impl Read for ToySequentialReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.current.read_from(&mut *self.reader, buffer)
    }
}

#[derive(Debug)]
struct ToyEntryReader<'a> {
    reader: &'a mut dyn ArchiveSourceReader,
    data: ToyEntryData,
}

impl Read for ToyEntryReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.data.read_from(self.reader, buffer)
    }
}

/// An entry's data while it is being read. The archive's reader is elsewhere
/// and stands where this has got to.
#[derive(Debug)]
enum ToyEntryData {
    NoEntry,
    Open(ToyEntryProgress),
    /// Every read fails with this.
    Locked(ArchiveError),
}

#[derive(Debug)]
struct ToyEntryProgress {
    password: Option<String>,
    done: u64,
    len: u64,
    hash: Fnv1a64,
    expected_hash: u64,
    /// For the message, if the data is damaged.
    name: String,
}

impl ToyEntryProgress {
    fn new(entry: &ToyEntry, password: Option<String>) -> Self {
        // A link's data is its target, which is metadata: there is none to read.
        let (len, expected_hash) = match entry.kind {
            ToyEntryKind::File => (entry.data_len, entry.data_hash),
            ToyEntryKind::Folder | ToyEntryKind::Link => (0, hash_of(b"")),
        };
        Self { password, done: 0, len, hash: Fnv1a64::new(), expected_hash, name: String::from_utf8_lossy(&entry.name).into_owned() }
    }
}

impl ToyEntryData {
    fn read_from(&mut self, reader: &mut dyn ArchiveSourceReader, buffer: &mut [u8]) -> io::Result<usize> {
        let progress = match self {
            Self::Open(progress) => progress,
            Self::Locked(locked) => return Err(locked.clone().into()),
            Self::NoEntry => return Ok(0),
        };
        if buffer.is_empty() {
            return Ok(0);
        }

        if progress.done == progress.len {
            if progress.hash.finish() != progress.expected_hash {
                return Err(ArchiveError::Damaged { what: format!("the contents of “{}” do not match their checksum", progress.name) }.into());
            }
            return Ok(0);
        }

        let wanted = usize::try_from(progress.len - progress.done).unwrap_or(usize::MAX).min(buffer.len());
        let count = reader.read(&mut buffer[..wanted])?;
        if count == 0 {
            return Err(ArchiveError::Damaged { what: format!("the file ends inside “{}”", progress.name) }.into());
        }
        if let Some(password) = &progress.password {
            xor_with(password, progress.done, &mut buffer[..count]);
        }
        progress.hash.write(&buffer[..count]);
        progress.done += count as u64;
        Ok(count)
    }
}

impl ToyArchiveLearnt {
    /// The password to read `entry` with, or `None` if it needs none.
    fn unlock(&self, entry: &ToyEntry, secrets: &ArchiveSecrets) -> Result<Option<String>, ArchiveError> {
        let Some(expected) = entry.password_hash else {
            return Ok(None);
        };
        let known = match secrets {
            ArchiveSecrets::NotAsked => self.password.as_ref(),
            ArchiveSecrets::Password(password) => Some(&password.0),
            ArchiveSecrets::Declined => None,
        };
        match known {
            Some(password) if hash_of(password.as_bytes()) == expected => Ok(Some(password.clone())),
            _ => Err(ArchiveError::PasswordRequired { for_entry: Some(Box::new(path_of(&entry.name))) }),
        }
    }
}

fn findings_of(entries: &[ToyEntry]) -> ArchiveContentsFindings {
    let mut names: Vec<&[u8]> = entries.iter().map(|entry| entry.name.as_slice()).collect();
    names.sort_unstable();
    let duplicates: usize = names.chunk_by(|a, b| a == b).map(<[_]>::len).filter(|same| *same > 1).sum();
    ArchiveContentsFindings {
        methods: vec![ArchiveMethodUse { method: EntryCompressionMethod::Stored, entries: entries.len() as u64, readable_here: true }],
        // The toy format says there is none; a real backend asks
        // `classify_entry_companion`, which has no body before roadmap package
        // M1.H.
        apple_double: ArchiveAppleDoublePresence::None,
        anomalies: if duplicates > 0 { vec![ArchiveAnomaly::DuplicateNames { count: duplicates as u64 }] } else { Vec::new() },
    }
}

fn facts_of(independence: EntryIndependence, entries: &[ToyEntry], locked_as_a_whole: bool, findings: ArchiveContentsFindings) -> ArchiveSessionFacts {
    let locked = entries.iter().any(|entry| entry.password_hash.is_some());

    ArchiveSessionFacts {
        format: toy_format(),
        independence,
        modifiability: match locked_as_a_whole {
            // The writer cannot lock what it writes, and carrying entries over
            // would unlock them in silence.
            true => ArchiveModifiability::None { because: "the archive is locked as a whole, and this backend cannot write one that is".to_owned() },
            false => ArchiveModifiability::CarryOverRewrite,
        },
        encryption: ArchiveReported::Reported(match (locked_as_a_whole, locked) {
            (true, _) => ArchiveEncryptionExtent::Headers,
            (false, true) => ArchiveEncryptionExtent::SomeEntries,
            (false, false) => ArchiveEncryptionExtent::NoEntries,
        }),
        reports: toy_surface(),
        compares_descriptions: false,
        anomalies: Vec::new(),
        contents: ArchiveContentsFacts::Known(findings),
    }
}

fn record_of(ordinal: u64, entry: &ToyEntry) -> EntryRecord {
    let check = check_of(entry);
    let metadata = EntryMetadata {
        path: path_of(&entry.name),
        kind: ArchiveReported::Reported(match (entry.kind, &entry.link_target) {
            (ToyEntryKind::File, _) => EntryKind::File,
            (ToyEntryKind::Folder, _) => EntryKind::Directory,
            (ToyEntryKind::Link, target) => EntryKind::Symlink { target: path_of(target.as_deref().unwrap_or_default()) },
        }),
        size: check.size,
        packed_size: check.size,
        modified: ArchiveReported::NotStored,
        created: ArchiveReported::NotStored,
        accessed: ArchiveReported::NotStored,
        unix: ArchiveReported::NotStored,
        dos_attributes: ArchiveReported::NotStored,
        method: ArchiveReported::Reported(EntryCompressionMethod::Stored),
        encryption: ArchiveReported::Reported(match entry.password_hash {
            Some(_) => EntryEncryption::Encrypted { scheme: ArchiveReported::Reported(toy_encryption()) },
            None => EntryEncryption::Unencrypted,
        }),
        checksum: check.checksum.clone(),
        xattr_names: ArchiveReported::NotStored,
        ntfs_stream_names: ArchiveReported::NotStored,
        comment: ArchiveReported::NotStored,
    };
    EntryRecord { ordinal, metadata, check }
}

fn check_of(entry: &ToyEntry) -> EntryCheck {
    EntryCheck {
        stored_name_hash: stored_name_hash(EntryNameUnits::Bytes(&entry.name)),
        size: ArchiveReported::Reported(entry.data_len),
        checksum: ArchiveReported::Reported(EntryChecksum::Other {
            algorithm: "FNV-1a 64".to_owned(),
            value: entry.data_hash.to_le_bytes().to_vec(),
        }),
        entry_offset: ArchiveReported::Reported(entry.offset),
    }
}

/// The toy format allows UTF-8 only, so there is nothing to guess. (A real
/// backend calls `decode_entry_name`, which has no body before M1.H.)
fn path_of(name: &[u8]) -> EntryPath {
    let decoded = String::from_utf8_lossy(name).into_owned();
    let lossy = std::str::from_utf8(name).is_err();

    let hazards = entry_path_hazards(&decoded);
    EntryPath {
        stored: ArchiveReported::Reported(if lossy { EntryStoredName::Bytes(name.to_vec()) } else { EntryStoredName::Utf8SameAsDecoded }),
        alternates: Vec::new(),
        decoded,
        decoding: EntryNameDecoding {
            encoding: EntryNameEncoding("UTF-8".to_owned()),
            basis: EntryNameDecodingBasis::FormatMandates,
            lossy,
        },
        hazards,
    }
}
