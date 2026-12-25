//! The toy backend, and an archive in memory for it to open.

use std::io;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;

use diogenes_archive_model::{
    ArchiveCreateOptions, ArchiveEncryptionScheme, ArchiveFeature, ArchiveOpenOptions, BackendBuildIdentity, BackendCodeKind,
    ArchiveReadingChoice, BackendCreateOffer, BackendFormatOffer, BackendFormatSelfTest, BackendId, BackendPresence, BackendReadOffer, BackendRefusal,
    BackendSelfTestReport, BackendStoredNameOffer, EntryCompressionMethod, EntryMetadataFacet, EntryMetadataSurface, JobArchiveFingerprint,
};
use diogenes_job_model::{JobPromptAnswer, JobPromptQuestion, JobTimestamp, JobWireOsString, JobWirePath};

use super::format::{MAGIC_LOCKED, ToyArchive, ToyIndexProblem, hash_of, index_entries, toy_format, xor_with};
use super::session::ToyArchiveSession;
use super::writer::ToyArchiveWriter;
use crate::{
    ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSession, ArchiveSink, ArchiveSource, ArchiveSourceReader, ArchiveWriter,
    BackendAttemptError, JobStageContext,
};

/// A pure-Rust backend for the toy format that lists, reads, creates and
/// rewrites. Any number of them, under different names, make a chain.
#[derive(Debug, Clone)]
pub struct ToyArchiveBackend {
    id: BackendId,
    refuses_to_open: Option<BackendRefusal>,
    code: BackendCodeKind,
}

impl ToyArchiveBackend {
    pub fn new(id: &str) -> Self {
        Self { id: BackendId(id.to_owned()), refuses_to_open: None, code: BackendCodeKind::Rust }
    }

    /// Declines every archive with `refusal`, so that the chain goes on to the
    /// next candidate. Its `presence` is unchanged.
    pub fn refusing(self, refusal: BackendRefusal) -> Self {
        Self { refuses_to_open: Some(refusal), ..self }
    }

    /// Says that it runs foreign code (it does not), as a loaded library does.
    pub fn as_foreign_code(self) -> Self {
        Self { code: BackendCodeKind::Foreign, ..self }
    }

    pub(super) fn build() -> BackendBuildIdentity {
        BackendBuildIdentity { version: "toy 1".to_owned(), loaded_from: None, codecs: Vec::new() }
    }

    /// Why `options` cannot be honoured, if they cannot.
    pub(super) fn refuse_options(options: &ArchiveCreateOptions) -> Result<(), BackendRefusal> {
        let ArchiveCreateOptions { method, level, encryption } = options;
        if let Some(method) = method.as_ref().filter(|method| **method != EntryCompressionMethod::Stored) {
            return Err(BackendRefusal::Unsupported(ArchiveFeature::Method(method.clone())));
        }
        if level.is_some() {
            return Err(BackendRefusal::Unsupported(ArchiveFeature::Other("a compression level, where nothing is compressed".to_owned())));
        }
        if let Some(scheme) = encryption {
            return Err(BackendRefusal::Unsupported(ArchiveFeature::Encryption(scheme.clone())));
        }
        Ok(())
    }

    /// Reads a fixture of each kind. `Err` says what differed.
    fn read_fixtures(&self, cx: &JobStageContext) -> Result<(), String> {
        let expected = [("hello.txt".to_owned(), b"hello".to_vec()), ("folder/again.txt".to_owned(), b"and again".to_vec())];
        let fill = |empty: ToyArchive| expected.iter().fold(empty, |archive, (name, data)| archive.file(name, data)).to_bytes();

        for fixture in [fill(ToyArchive::independent()), fill(ToyArchive::sequential())] {
            let found = self.read_everything(fixture, cx)?;
            if found != expected {
                return Err(format!("a fixture was read as {found:?}"));
            }
        }
        Ok(())
    }

    fn read_everything(&self, archive: Vec<u8>, cx: &JobStageContext) -> Result<Vec<(String, Vec<u8>)>, String> {
        let session = self.open(&ToyArchiveSource::new(archive), &ArchiveOpenOptions::default(), cx).map_err(|error| format!("{error:?}"))?;
        let mut entries = session.into_sequential().map_err(|error| error.to_string())?;
        let mut found = Vec::new();
        while let Some((record, data)) = entries.next_entry(&ArchiveSecrets::NotAsked).map_err(|error| error.to_string())? {
            let mut bytes = Vec::new();
            data.read_to_end(&mut bytes).map_err(|error| error.to_string())?;
            found.push((record.metadata.path.decoded, bytes));
        }
        Ok(found)
    }
}

impl ArchiveBackend for ToyArchiveBackend {
    fn id(&self) -> BackendId {
        self.id.clone()
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        let offer = BackendFormatOffer {
            format: toy_format(),
            list: true,
            read: BackendReadOffer::IndexedPossible,
            create: Some(BackendCreateOffer {
                methods: vec![EntryCompressionMethod::Stored],
                levels: None,
                zip64: false,
                encryption_write: Vec::new(),
            }),
            rewrite_carrying_over: true,
            encryption_read: vec![toy_encryption(), ArchiveEncryptionScheme::EncryptedHeaders],
            stored_names: BackendStoredNameOffer::Raw,
            name_encoding_override: false,
            reports: toy_surface(),
            stores: toy_surface(),
        };
        Ok(BackendPresence { build: Self::build(), offers: vec![offer], code: self.code })
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        if let Some(refusal) = &self.refuses_to_open {
            return Err(refusal.clone().into());
        }
        if let ArchiveReadingChoice::At(_) = options.reading {
            // It does not look for a second directory, and there is no first.
            return Err(BackendRefusal::Unsupported(ArchiveFeature::Other("a choice of directory, of which this format has none".to_owned())).into());
        }

        let mut reader = source.open_seekable().map_err(ArchiveError::from_read_error)?;
        let password = directory_password(&mut *reader, cx)?;
        if let Some(password) = &password {
            reader = Box::new(ToyUnlockingReader { locked: reader, password: password.clone() });
        }

        reader.seek(SeekFrom::Start(0)).map_err(ArchiveError::from_read_error)?;
        let len = source.len() - if password.is_some() { LOCKED_START } else { 0 };
        let (independence, entries) = index_entries(&mut *reader, len, || cx.checkpoint()).map_err(|problem| match problem {
            ToyIndexProblem::NotThisFormat => BackendRefusal::NotThisFormat.into(),
            ToyIndexProblem::Malformed { what, at } => BackendRefusal::Malformed { what, at: Some(at) }.into(),
            ToyIndexProblem::Read(error) => ArchiveError::from_read_error(error).into(),
            ToyIndexProblem::Cancelled(cancelled) => BackendAttemptError::from(cancelled),
        })?;
        let archive = JobArchiveFingerprint { size: source.len(), modified: source.modified(), zip_central_directory: None };
        Ok(Box::new(ToyArchiveSession::new(self.id(), reader, archive, password, independence, entries, options)))
    }

    fn create(&self, sink: &ArchiveSink, options: &ArchiveCreateOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveWriter>, BackendAttemptError> {
        Self::refuse_options(options)?;
        Ok(Box::new(ToyArchiveWriter::new(sink, cx)))
    }

    fn self_test(&self, cx: &JobStageContext) -> BackendSelfTestReport {
        let failure = self.read_fixtures(cx).err();
        if cx.checkpoint().is_err() {
            // Whatever failed may have failed because it was stopped: not
            // tested, which is what leaving the format out says.
            return BackendSelfTestReport::default();
        }
        BackendSelfTestReport { formats: vec![BackendFormatSelfTest { format: toy_format(), failure }] }
    }
}

pub(super) fn toy_encryption() -> ArchiveEncryptionScheme {
    ArchiveEncryptionScheme::Other("toy xor".to_owned())
}

pub(super) fn toy_surface() -> EntryMetadataSurface {
    EntryMetadataSurface(vec![EntryMetadataFacet::Symlink, EntryMetadataFacet::Checksum])
}

/// Where the archive inside a locked one starts: after the magic and the
/// password's hash.
const LOCKED_START: u64 = 12;

/// The password of an archive that is locked as a whole, asked for until one
/// fits; `None` if it is not locked.
fn directory_password(reader: &mut dyn ArchiveSourceReader, cx: &JobStageContext) -> Result<Option<String>, BackendAttemptError> {
    let mut start = Vec::new();
    reader.take(LOCKED_START).read_to_end(&mut start).map_err(ArchiveError::from_read_error)?;
    let Some(hash) = start.strip_prefix(MAGIC_LOCKED).and_then(|hash| hash.try_into().ok()) else {
        return Ok(None);
    };

    for attempt in 1.. {
        match cx.ask(JobPromptQuestion::Password { for_entry: None, attempt })? {
            JobPromptAnswer::Password { password, .. } if hash_of(password.0.as_bytes()) == u64::from_le_bytes(hash) => return Ok(Some(password.0)),
            JobPromptAnswer::Password { .. } => {}
            _ => break,
        }
    }
    Err(BackendAttemptError::PasswordRequired)
}

/// The archive inside a locked one, with places counted from its own start.
#[derive(Debug)]
struct ToyUnlockingReader {
    locked: Box<dyn ArchiveSourceReader>,
    password: String,
}

impl Read for ToyUnlockingReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let at = self.locked.stream_position()? - LOCKED_START;
        let count = self.locked.read(buffer)?;
        xor_with(&self.password, at, &mut buffer[..count]);
        Ok(count)
    }
}

impl Seek for ToyUnlockingReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to {
            SeekFrom::Start(at) => SeekFrom::Start(at + LOCKED_START),
            from_elsewhere => from_elsewhere,
        };
        Ok(self.locked.seek(to)? - LOCKED_START)
    }
}

impl ArchiveSourceReader for ToyUnlockingReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        let mut again = Self { locked: self.locked.reopen()?, password: self.password.clone() };
        again.seek(SeekFrom::Start(0))?;
        Ok(Box::new(again))
    }
}

/// An archive in memory, of any format: nothing here looks at the bytes. It has
/// no `local_path` and no time.
#[derive(Debug, Clone)]
pub struct ToyArchiveSource {
    bytes: Arc<[u8]>,
}

impl ToyArchiveSource {
    pub fn new(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self { bytes: bytes.into() }
    }
}

impl ArchiveSource for ToyArchiveSource {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(ToySourceReader(Cursor::new(self.bytes.clone()))))
    }

    fn local_path(&self) -> Option<&Path> {
        None
    }

    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn modified(&self) -> Option<JobTimestamp> {
        None
    }
}

#[derive(Debug)]
struct ToySourceReader(Cursor<Arc<[u8]>>);

impl Read for ToySourceReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Seek for ToySourceReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.0.seek(to)
    }
}

impl ArchiveSourceReader for ToySourceReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(Self(Cursor::new(self.0.get_ref().clone()))))
    }
}

pub(super) fn wire_path(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}
