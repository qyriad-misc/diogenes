//! What a user's machine can be asked: does this backend still read what it
//! read when it was built?

use std::io;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::path::Path;

use diogenes_archive::{ArchiveBackend, ArchiveSource, ArchiveSourceReader, JobStageContext};
use diogenes_archive_model::{ArchiveAnomaly, ArchiveOpenOptions};
use diogenes_job_model::JobTimestamp;

use crate::RustZipBackend;

/// Generated, like every file there: `tests/corpus/README.md`.
const TWO_OF_ONE_NAME: &[u8] = include_bytes!("../../../tests/corpus/zip/dup.zip");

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

    let anomalies = &session.facts().anomalies;
    match names == ["notes.txt", "notes.txt"] && *anomalies == [ArchiveAnomaly::DuplicateNames { count: 2 }] {
        true => Ok(()),
        false => Err(format!("a fixture with two entries called notes.txt was listed as {names:?}, with {anomalies:?}")),
    }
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
