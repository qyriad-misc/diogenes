//! The toy backend, and an archive in memory for it to open.

use std::io;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diogenes_archive_model::{
    ArchiveCreateOptions, ArchiveEncryptionScheme, ArchiveFeature, ArchiveOpenOptions, BackendBuildIdentity, BackendCodeKind,
    BackendCreateOffer, BackendFormatOffer, BackendFormatSelfTest, BackendId, BackendPresence, BackendReadOffer, BackendRefusal,
    BackendSelfTestReport, BackendStoredNameOffer, EntryCompressionMethod, EntryMetadataFacet, EntryMetadataSurface,
};
use diogenes_job_model::{JobWireOsString, JobWirePath};

use super::format::{ToyArchive, ToyIndexProblem, index_entries, toy_format};
use super::session::ToyArchiveSession;
use super::writer::ToyArchiveWriter;
use crate::{
    ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSession, ArchiveSink, ArchiveSource, ArchiveSourceReader, ArchiveWriter,
    JobStageContext,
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

    /// Lists and reads a fixture of each kind, then writes an archive and reads
    /// that. `Err` says what differed.
    fn try_everything(&self, cx: &JobStageContext) -> Result<(), String> {
        let expected = [("hello.txt".to_owned(), b"hello".to_vec()), ("folder/again.txt".to_owned(), b"and again".to_vec())];
        let fill = |empty: ToyArchive| expected.iter().fold(empty, |archive, (name, data)| archive.file(name, data)).to_bytes();

        for fixture in [fill(ToyArchive::independent()), fill(ToyArchive::sequential())] {
            let found = self.read_everything(fixture, cx)?;
            if found != expected {
                return Err(format!("a fixture was read as {found:?}"));
            }
        }

        let file = TemporaryFile::new("diogenes-toy-self-test");
        let sink = ArchiveSink { archive: wire_path(&file.0), format: toy_format() };
        let mut session = self.open_fixture(fill(ToyArchive::independent()), cx)?;
        let mut metadata = Vec::new();
        session
            .list(&mut |record| { metadata.push(record.metadata); ControlFlow::Continue(()) }, cx)
            .map_err(|error| error.to_string())?;

        let mut writer = self.create(&sink, &ArchiveCreateOptions::default(), cx).map_err(|refusal| format!("{refusal:?}"))?;
        for (metadata, (_, data)) in metadata.iter().zip(&expected) {
            writer.add(metadata, &mut data.as_slice(), cx).map_err(|error| error.to_string())?;
        }
        writer.finish().map_err(|error| error.to_string())?;

        let written = std::fs::read(&file.0).map_err(|error| format!("what was written could not be opened: {error}"))?;
        let found = self.read_everything(written, cx)?;
        if found != expected {
            return Err(format!("what was written was read back as {found:?}"));
        }
        Ok(())
    }

    fn open_fixture(&self, archive: Vec<u8>, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, String> {
        self.open(&ToyArchiveSource::new(archive), &ArchiveOpenOptions::default(), cx).map_err(|refusal| format!("{refusal:?}"))
    }

    fn read_everything(&self, archive: Vec<u8>, cx: &JobStageContext) -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut entries = self.open_fixture(archive, cx)?.into_sequential().map_err(|error| error.to_string())?;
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
            encryption_read: vec![toy_encryption()],
            stored_names: BackendStoredNameOffer::Raw,
            name_encoding_override: false,
            reports: toy_surface(),
            stores: toy_surface(),
        };
        Ok(BackendPresence { build: Self::build(), offers: vec![offer], code: self.code })
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendRefusal> {
        if let Some(refusal) = &self.refuses_to_open {
            return Err(refusal.clone());
        }

        // The source has seen this error too, and that is what stops the chain
        // (see `ArchiveBackend::open`).
        let unreadable = |error: io::Error| BackendRefusal::Malformed { what: ArchiveError::from_read_error(error).to_string(), at: None };
        let mut reader = source.open_seekable().map_err(unreadable)?;
        let (independence, entries) = index_entries(&mut *reader, source.len(), || cx.checkpoint().is_ok()).map_err(|problem| match problem {
            ToyIndexProblem::NotThisFormat => BackendRefusal::NotThisFormat,
            ToyIndexProblem::Malformed { what, at } => BackendRefusal::Malformed { what, at: Some(at) },
            ToyIndexProblem::Read(error) => unreadable(error),
            ToyIndexProblem::Cancelled => BackendRefusal::Malformed { what: ArchiveError::Cancelled.to_string(), at: None },
        })?;
        Ok(Box::new(ToyArchiveSession::new(self.id(), reader, source.len(), independence, entries, options)))
    }

    fn create(&self, sink: &ArchiveSink, options: &ArchiveCreateOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveWriter>, BackendRefusal> {
        Self::refuse_options(options)?;
        Ok(Box::new(ToyArchiveWriter::new(sink, cx)))
    }

    fn self_test(&self, cx: &JobStageContext) -> BackendSelfTestReport {
        let failure = self.try_everything(cx).err();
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

/// An archive in memory, of any format: nothing here looks at the bytes. It has
/// no `local_path`.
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

/// A name in the temporary directory that nobody else has, removed on drop.
#[derive(Debug)]
struct TemporaryFile(PathBuf);

impl TemporaryFile {
    fn new(stem: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        Self(std::env::temp_dir().join(format!("{stem}-{}-{number}", std::process::id())))
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        // It may never have been made, and a self-test has nobody to tell.
        let _ = std::fs::remove_file(&self.0);
    }
}
