//! Writing an archive, whole: there is no editing in place in v1 (0007 D3).

use std::fmt::Debug;
use std::fs::{File, OpenOptions};
use std::io;
use std::io::Read;

use diogenes_archive_model::{ArchiveCreateOptions, ArchiveFormat, EntryMetadata, EntryMetadataSurface, EntryRef};
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobWirePath};
use serde::{Deserialize, Serialize};

use crate::{ArchiveError, JobStageContext};

/// Where a new archive goes and what it is to be. 0007 D3 passes the type and
/// does not show it; no ruling fixes this shape.
///
/// The format is here because nothing else that reaches
/// [`ArchiveBackend::create`](crate::ArchiveBackend::create) holds it, and a
/// backend that writes `.tar.gz` and `.tar.xz` has to be told which.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveSink {
    /// Inside the job's staging directory, which exists. Never the archive's
    /// final name: the engine commits (0008 §5).
    pub archive: JobWirePath,
    pub format: ArchiveFormat,
}

impl ArchiveSink {
    /// Opens the staged archive for writing (and reading, for a format that
    /// goes back to fill in a header), empty.
    pub fn open(&self, cx: &JobStageContext) -> Result<File, ArchiveError> {
        let site = JobSyscallSite { call: JobSyscall::Open, path: self.archive.clone() };
        let Some(path) = self.archive.os.to_os_string() else {
            let foreign = io::Error::new(io::ErrorKind::InvalidInput, "this path is from another operating system");
            return Err(ArchiveError::io(site, &foreign));
        };

        let _inside = cx.entering(site.clone());
        OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path).map_err(|error| ArchiveError::io(site, &error))
    }
}

/// Writes one new archive, entry by entry, in the order of the calls (0007
/// D3).
///
/// After an error the writer is finished: it is dropped, and what it wrote is
/// staging for the engine to remove. The same if it is dropped without
/// [`finish`](Self::finish), so `Drop` must not try to complete the archive.
pub trait ArchiveWriter: Debug + Send {
    /// Adds one entry: everything `meta` reports that the format can store, and
    /// `data` to its end.
    ///
    /// The name is `meta.path.stored` if that is reported, and otherwise
    /// `decoded`. A folder or a link has no data. Read in chunks of at most 1
    /// MiB, with a [`checkpoint`](JobStageContext::checkpoint) for each; an error
    /// from `data` goes through [`ArchiveError::from_read_error`]. Do not count
    /// the bytes: `data` is the engine's reader, and it does.
    ///
    /// If `meta.size` is reported, `data` holds exactly that many bytes or fails.
    /// The caller sees to it, also for a file that is being written to meanwhile,
    /// so that a format which stores the size *before* the data, like tar, needs
    /// neither to go back nor to hold an entry in memory (0016 item 9). If it is
    /// not reported, such a format returns
    /// [`Unsupported`](ArchiveError::Unsupported).
    fn add(&mut self, meta: &EntryMetadata, data: &mut dyn Read, cx: &JobStageContext) -> Result<EntryWritten, ArchiveError>;

    /// Writes what comes after the last entry, and hands all of it to the
    /// operating system. Whether it has reached the device is the engine's
    /// affair (0008 §5 G3), and so is the name it gets.
    fn finish(self: Box<Self>) -> Result<ArchiveWriteReport, ArchiveError>;
}

/// A writer that can also copy from the session it came from (0007 D3).
pub trait ArchiveRewriter: ArchiveWriter {
    /// Copies an entry of the session without re-encoding it: data, name and
    /// metadata as they are stored, the ones this backend does not understand
    /// included. Needs no password for a locked entry.
    ///
    /// Verify `entry` as [`open_entry`](crate::ArchiveIndexedReader::open_entry)
    /// does. An entry can be large, so checkpoint with a clone of the context
    /// given to `begin_rewrite`. The bytes are not counted: no payload was
    /// consumed.
    fn carry_over(&mut self, entry: &EntryRef) -> Result<(), ArchiveError>;
}

/// What became of one added entry (0007 D3). No ruling fixes the shape beyond
/// "name every facet NOT stored".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryWritten {
    /// What the metadata reported about this entry and the archive does not
    /// hold now. Empty: everything was stored.
    pub not_stored: EntryMetadataSurface,
}

/// What became of the archive (0007 D3). No ruling fixes the shape beyond
/// "name every facet NOT stored".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveWriteReport {
    /// Every facet that any added entry lost, once.
    pub not_stored: EntryMetadataSurface,
    /// The options with the backend's own choices in the place of each `None`
    /// it had to decide.
    pub used: ArchiveCreateOptions,
}
