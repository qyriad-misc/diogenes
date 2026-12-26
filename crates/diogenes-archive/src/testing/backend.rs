//! The toy backend, and an archive in memory for it to open.

use std::io;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::Arc;

use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveCreateOptions, ArchiveDispute, ArchiveEncryptionScheme, ArchiveFeature, ArchiveListing, ArchiveOpenOptions, BackendBuildIdentity, BackendCodeKind,
    ArchiveReadingChoice, BackendCreateOffer, BackendFormatOffer, BackendFormatSelfTest, BackendId, BackendPresence, BackendReadOffer, BackendRefusal,
    BackendSelfTestReport, BackendStoredNameOffer, EntryCompressionMethod, EntryMetadataFacet, EntryMetadataSurface, JobArchiveCentralDirectory,
    JobArchiveFingerprint,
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
    knows_contents_when_it_opens: bool,
}

impl ToyArchiveBackend {
    pub fn new(id: &str) -> Self {
        Self { id: BackendId(id.to_owned()), refuses_to_open: None, code: BackendCodeKind::Rust, knows_contents_when_it_opens: true }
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

    /// Says of what is true of all entries that only a listing's end tells it, as a backend
    /// for a stream does (it knows).
    pub fn learning_contents_by_listing(self) -> Self {
        Self { knows_contents_when_it_opens: false, ..self }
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
        let session = ToyArchiveSession::new(self.id(), reader, archive, password, independence, entries, options);
        Ok(Box::new(if self.knows_contents_when_it_opens { session } else { session.learning_contents_by_listing() }))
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

/// Holds a backend with `compares_descriptions: true` to what
/// [`ArchiveBackend::open`] says of an archive that says two things (0031 item 2): for
/// its own tests to call, with every disputed fixture there is.
///
/// Opens `bytes` as `Undisputed`. If that is `Disputed`: each of `readings` opens by
/// `At`; `Preferred` opens the first; with none, `Preferred` is `Disputed` again, and so
/// is `At` with a place that is not among them. Never `Refused`. Returns the dispute, so
/// that a caller can see that there was one.
#[track_caller]
pub fn assert_a_dispute_is_answered_by_whoever_found_it(backend: &dyn ArchiveBackend, bytes: &[u8]) -> Option<ArchiveDispute> {
    let cx = JobStageContext::detached();
    let source = ToyArchiveSource::new(bytes);
    let open = |reading| backend.open(&source, &ArchiveOpenOptions { reading, ..Default::default() }, &cx);
    let Err(BackendAttemptError::Disputed(dispute)) = open(ArchiveReadingChoice::Undisputed) else { return None };
    let dispute = *dispute;
    assert!(dispute.readings.len() <= 4, "{dispute:?}");

    let first = dispute.readings.first().map(|reading| (ArchiveReadingChoice::Preferred, reading));
    let each = dispute.readings.iter().map(|reading| (ArchiveReadingChoice::At(reading.directory), reading));
    for (choice, reading) in first.into_iter().chain(each) {
        let mut session = open(choice).unwrap_or_else(|error| panic!("{choice:?} was offered and ends in {error:?}: {dispute:?}"));
        let facts = session.facts();
        assert!(facts.compares_descriptions, "it found a dispute");
        assert!(facts.anomalies.contains(&ArchiveAnomaly::Disputed(dispute.clone())), "{choice:?} says nothing of the dispute: {:?}", facts.anomalies);
        let listing = session.list(&mut |_| ControlFlow::Continue(()), &cx).unwrap_or_else(|error| panic!("{choice:?} was offered and cannot be listed: {error}"));
        let ArchiveListing { seal, findings } = listing;
        assert!(session.facts().contents.known().is_none_or(|known| *known == findings), "{choice:?} finds {findings:?} and said something else when it opened");
        assert_eq!((seal.archive.zip_central_directory, seal.entries), (Some(reading.directory), reading.entries), "{choice:?} opened another");
    }

    let nowhere = ArchiveReadingChoice::At(JobArchiveCentralDirectory { offset: source.len() + 1, len: 1 });
    for choice in dispute.readings.is_empty().then_some(ArchiveReadingChoice::Preferred).into_iter().chain([nowhere]) {
        match open(choice) {
            Err(BackendAttemptError::Disputed(again)) => assert_eq!(*again, dispute, "{choice:?}"),
            other => panic!("{choice:?} is not to be had, and that is `Disputed` again and not {other:?}: {dispute:?}"),
        }
    }
    Some(dispute)
}

pub(super) fn wire_path(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}
