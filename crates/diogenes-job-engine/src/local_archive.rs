//! The archive a job reads: a local file, opened once (0007 D3).

use std::fs::File;
use std::io;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use diogenes_archive::{ArchiveError, ArchiveSource, ArchiveSourceReader, JobStageContext};
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobTimestamp, JobWirePath};

/// Every reader is of the one file that was opened, whatever has its name by
/// now, and marks its system calls and reports their errors with that name (0016
/// item 1).
#[derive(Debug)]
pub(crate) struct LocalArchive {
    path: PathBuf,
    len: u64,
    modified: Option<JobTimestamp>,
    file: Arc<OpenedFile>,
}

/// What all readers share.
#[derive(Debug)]
struct OpenedFile {
    file: File,
    name: JobWirePath,
    len: u64,
    cx: JobStageContext,
}

impl LocalArchive {
    /// `name.access_grant` is not used yet: it is for a sandboxed macOS app, and
    /// what turns one into access is the platform's (0008 Deferred 1).
    pub(crate) fn open(name: &JobWirePath, cx: &JobStageContext) -> Result<Self, ArchiveError> {
        let site = |call| JobSyscallSite { call, path: name.clone() };
        let Some(path) = name.os.to_os_string().map(PathBuf::from) else {
            let error = "this path was written down on another kind of system and names no file on this one".to_owned();
            return Err(ArchiveError::Io { site: site(JobSyscall::Open), error });
        };

        let marked = cx.entering(site(JobSyscall::Open));
        let opened = File::open(&path);
        drop(marked);
        // A folder opens on Unix and cannot be read; Windows denies access to it,
        // which sends people to look for the wrong thing.
        let marked = cx.entering(site(JobSyscall::ReadMetadata));
        let metadata = match &opened {
            Ok(file) => file.metadata(),
            Err(_) => std::fs::metadata(&path),
        };
        drop(marked);
        if metadata.as_ref().is_ok_and(|metadata| metadata.is_dir()) {
            return Err(ArchiveError::Io { site: site(JobSyscall::Open), error: "it is a folder, and an archive is a file".to_owned() });
        }
        let file = opened.map_err(|error| ArchiveError::io(site(JobSyscall::Open), &error))?;
        let metadata = metadata.map_err(|error| ArchiveError::io(site(JobSyscall::ReadMetadata), &error))?;

        let len = metadata.len();
        let file = Arc::new(OpenedFile { file, name: name.clone(), len, cx: cx.clone() });
        Ok(Self { path, len, modified: metadata.modified().ok().and_then(timestamp), file })
    }
}

impl ArchiveSource for LocalArchive {
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(LocalArchiveReader { file: self.file.clone(), at: 0 }))
    }

    fn local_path(&self) -> Option<&Path> {
        Some(&self.path)
    }

    fn len(&self) -> u64 {
        self.len
    }

    fn modified(&self) -> Option<JobTimestamp> {
        self.modified
    }
}

/// Reads at explicit offsets, so that any number of these share one handle.
#[derive(Debug)]
struct LocalArchiveReader {
    file: Arc<OpenedFile>,
    at: u64,
}

impl Read for LocalArchiveReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let OpenedFile { file, name, cx, .. } = &*self.file;
        let site = JobSyscallSite { call: JobSyscall::Read, path: name.clone() };
        let read = loop {
            let marked = cx.entering(site.clone());
            let read = read_at(file, buffer, self.at);
            drop(marked);
            match read {
                // Here and not by the caller, who cannot see it once it is wrapped.
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                read => break read,
            }
        };
        let count = read.map_err(|error| ArchiveError::io(site, &error))?;
        self.at += count as u64;
        Ok(count)
    }
}

impl Seek for LocalArchiveReader {
    /// Asks the system nothing.
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let place = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
            SeekFrom::End(by) => self.file.len.checked_add_signed(by),
        };
        // From the archive's own numbers, so it is the archive that makes no
        // sense.
        self.at = place.ok_or_else(|| ArchiveError::Damaged { what: format!("it refers to a place before its start or beyond any file ({to:?})") })?;
        Ok(self.at)
    }
}

impl ArchiveSourceReader for LocalArchiveReader {
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
        Ok(Box::new(Self { file: self.file.clone(), at: 0 }))
    }
}

#[cfg(unix)]
fn read_at(file: &File, buffer: &mut [u8], at: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, buffer, at)
}

/// It also moves the handle's own position, which nothing here uses.
#[cfg(windows)]
fn read_at(file: &File, buffer: &mut [u8], at: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, buffer, at)
}

/// `None` for a time beyond any calendar: as if the file system had not said.
pub(crate) fn timestamp(time: SystemTime) -> Option<JobTimestamp> {
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) => Some(JobTimestamp { seconds: since.as_secs().try_into().ok()?, nanos: since.subsec_nanos() }),
        Err(before) => {
            let before = before.duration();
            let whole = 0i64.checked_sub_unsigned(before.as_secs())?;
            Some(match before.subsec_nanos() {
                0 => JobTimestamp { seconds: whole, nanos: 0 },
                nanos => JobTimestamp { seconds: whole.checked_sub(1)?, nanos: 1_000_000_000 - nanos },
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_time_before_1970_is_rounded_towards_the_past() {
        let quarter = Duration::from_millis(250);
        assert_eq!(timestamp(UNIX_EPOCH + quarter), Some(JobTimestamp { seconds: 0, nanos: 250_000_000 }));
        assert_eq!(timestamp(UNIX_EPOCH - quarter), Some(JobTimestamp { seconds: -1, nanos: 750_000_000 }));
        assert_eq!(timestamp(UNIX_EPOCH - Duration::from_secs(2)), Some(JobTimestamp { seconds: -2, nanos: 0 }));
    }
}
