//! What a user's machine can be asked: does this backend still read what it
//! read when it was built?

use std::io;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::Path;

use diogenes_archive::{ArchiveBackend, ArchiveError, ArchiveSecrets, ArchiveSource, ArchiveSourceReader, JobStageContext};
use diogenes_archive_model::{ArchiveAnomaly, ArchiveOpenOptions, EntryRecord, EntryRef};
use diogenes_job_model::JobTimestamp;

use crate::RustZipBackend;

/// Generated, like every file there: `tests/corpus/README.md`.
const TWO_OF_ONE_NAME: &[u8] = include_bytes!("../../../tests/corpus/zip/dup.zip");

const DEFLATED: &[u8] = include_bytes!("../../../tests/corpus/zip/deflate.zip");

/// The fixture that readers disagree on most plainly. `Err` says what differed.
pub(crate) fn list_two_of_one_name(backend: &RustZipBackend, cx: &JobStageContext) -> Result<(), String> {
    let mut session = backend.open(&EmbeddedArchive(TWO_OF_ONE_NAME), &ArchiveOpenOptions::default(), cx).map_err(|error| format!("{error:?}"))?;

    let mut names = Vec::new();
    session
        .list(
            &mut |record| {
                names.push(record.metadata.path.decoded);
                ControlFlow::Continue(())
            },
            cx,
        )
        .map_err(|error| error.to_string())?;

    let findings = session.facts().contents.known().ok_or("the facts of a zip say nothing of what is in it")?;
    let anomalies: Vec<_> = session.facts().anomalies.iter().chain(&findings.anomalies).cloned().collect();
    match names == ["notes.txt", "notes.txt"] && anomalies == [ArchiveAnomaly::DuplicateNames { count: 2 }] {
        true => Ok(()),
        false => Err(format!("a fixture with two entries called notes.txt was listed as {names:?}, with {anomalies:?}")),
    }
}

/// Both methods, each in one entry. The second is compressed with codes of its own, in two
/// blocks. `Err` says what differed.
pub(crate) fn read_stored_and_deflated(backend: &RustZipBackend, cx: &JobStageContext) -> Result<(), String> {
    for (archive, ordinal, len, crc32) in [(TWO_OF_ONE_NAME, 1, 4, 0x340a_50c8), (DEFLATED, 1, 1984, 0x1819_1362)] {
        let mut session = backend.open(&EmbeddedArchive(archive), &ArchiveOpenOptions::default(), cx).map_err(|error| format!("{error:?}"))?;
        let mut wanted = None;
        let mut find = |record: EntryRecord| {
            if record.ordinal == ordinal {
                wanted = Some(EntryRef { ordinal, check: record.check });
            }
            ControlFlow::Continue(())
        };
        session.list(&mut find, cx).map_err(|error| error.to_string())?;
        let wanted = wanted.ok_or("a fixture has fewer entries than it had")?;

        let mut contents = Vec::new();
        let reader = session.indexed().ok_or("a zip has no index")?;
        let mut data = reader.open_entry(&wanted, &ArchiveSecrets::NotAsked).map_err(|error| error.to_string())?;
        data.read_to_end(&mut contents).map_err(|error| ArchiveError::from_read_error(error).to_string())?;
        let found = (contents.len(), crc32fast::hash(&contents));
        if found != (len, crc32) {
            return Err(format!("entry {ordinal} of a fixture was read as {} bytes with the checksum {:08x}", found.0, found.1));
        }
    }
    Ok(())
}

/// An archive compiled into the program.
#[derive(Debug, Clone, Copy)]
struct EmbeddedArchive(&'static [u8]);

impl ArchiveSource for EmbeddedArchive {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(EmbeddedArchiveReader(Cursor::new(self.0))))
    }

    fn local_path(&self) -> Option<&Path> {
        None
    }

    fn len(&self) -> u64 {
        self.0.len() as u64
    }

    fn modified(&self) -> Option<JobTimestamp> {
        None
    }
}

#[derive(Debug)]
struct EmbeddedArchiveReader(Cursor<&'static [u8]>);

impl Read for EmbeddedArchiveReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Seek for EmbeddedArchiveReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.0.seek(to)
    }
}

impl ArchiveSourceReader for EmbeddedArchiveReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(Self(Cursor::new(*self.0.get_ref()))))
    }
}
