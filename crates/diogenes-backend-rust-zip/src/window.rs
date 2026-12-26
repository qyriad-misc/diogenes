//! Reading the file a piece at a time, at any offset.

use std::io::{Read, SeekFrom};

use diogenes_archive::{ArchiveError, ArchiveSourceReader};

/// The most that is read, and held, at once: what a stage may do between two
/// checkpoints (`diogenes_archive`, "Stopping").
pub(crate) const CHUNK: usize = 1024 * 1024;

/// A piece of the file, kept because the next thing wanted is mostly in it.
///
/// Every length asked of it comes from 16-bit fields, or is a constant or below
/// one, so nothing an archive claims about its size becomes an allocation.
#[derive(Debug)]
pub(crate) struct ArchiveWindow {
    /// Where the file ended when the job opened it. Nothing is sought beyond.
    archive_len: u64,
    start: u64,
    bytes: Vec<u8>,
    /// Bytes read so far, those that were read again included.
    fetched: u64,
}

impl ArchiveWindow {
    pub(crate) fn new(archive_len: u64) -> Self {
        Self { archive_len, start: 0, bytes: Vec::new(), fetched: 0 }
    }

    pub(crate) fn archive_len(&self) -> u64 {
        self.archive_len
    }

    pub(crate) fn fetched(&self) -> u64 {
        self.fetched
    }

    /// The `len` bytes at `at`; `None` if the file ends before the last of
    /// them. If they have to be fetched, up to `ahead` are.
    pub(crate) fn get(&mut self, reader: &mut dyn ArchiveSourceReader, at: u64, len: usize, ahead: usize) -> Result<Option<&[u8]>, ArchiveError> {
        if at.checked_add(len as u64).is_none_or(|end| end > self.archive_len) {
            return Ok(None);
        }

        if self.held(at, len).is_none() {
            self.bytes.clear();
            self.start = at;
            reader.seek(SeekFrom::Start(at)).map_err(ArchiveError::from_read_error)?;
            reader.take(len.max(ahead) as u64).read_to_end(&mut self.bytes).map_err(ArchiveError::from_read_error)?;
            self.fetched += self.bytes.len() as u64;
        }
        Ok(self.held(at, len))
    }

    fn held(&self, at: u64, len: usize) -> Option<&[u8]> {
        let from = usize::try_from(at.checked_sub(self.start)?).ok()?;
        self.bytes.get(from..from.checked_add(len)?)
    }
}
