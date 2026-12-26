//! Entries whose data is, in whole or in part, other entries' data too (0022 item 1; 0024
//! item 5).
//!
//! Nothing in a zip forbids it, and it is done for two reasons. A tool that keeps one
//! copy of equal files does; and so does whoever wants a small file to unpack into a
//! huge one (<https://www.bamsoftware.com/hacks/zipbomb/>): deflate alone makes at most
//! 1032 bytes of one, and a million entries that point at the same megabyte make a
//! million times that.
//!
//! So the bound is what the trick is there to get round. Entries that share data may
//! unpack, together, to no more than a file of the archive's length could without any
//! sharing. In the directory's order, those beyond it are listed and cannot be read.
//! That this is settled when the archive is opened, and not by who reads first, is so
//! that every session on it, and every thread, refuses the same ones.

use diogenes_archive::{ArchiveSourceReader, JobStageContext};

use crate::contents::{DEFLATE_MOST, ZipReadableMethod};
use crate::end::ZipDirectoryPlace;
use crate::problem::ZipProblem;
use crate::record::{ZipDirectoryRecord, read_record};
use crate::session::ZipIndexedEntry;
use crate::window::{ArchiveWindow, CHUNK};

/// The compressed data of one entry, in the file.
#[derive(Debug, Clone, Copy)]
struct ZipDataExtent {
    start: u64,
    end: u64,
    /// What it can unpack to at most, and is listed with.
    unpacks_to: u64,
}

impl ZipDataExtent {
    /// `None` if it has no data, which it can share with nobody.
    fn of(record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry, archive_len: u64) -> Option<Self> {
        let start = entry.data_offset?.get();
        let end = start.saturating_add(record.packed_size).min(archive_len);
        // One whose method is not read here unpacks to nothing here.
        let most = |packed_size| ZipReadableMethod::numbered(record.method).map_or(0, |method| method.most_of(packed_size));
        (start < end).then(|| Self { start, end, unpacks_to: record.size.min(most(end - start)) })
    }
}

/// Looks on while the directory is read, and notes whether each entry's data begins after
/// all data before it. That is so in what nearly every tool writes, and then nothing is
/// shared and nothing has to be kept to know it.
#[derive(Debug)]
pub(crate) struct ZipDataOrder {
    archive_len: u64,
    furthest_end: u64,
    is_kept: bool,
}

impl ZipDataOrder {
    pub(crate) fn new(archive_len: u64) -> Self {
        Self { archive_len, furthest_end: 0, is_kept: true }
    }

    pub(crate) fn add(&mut self, record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry) {
        if let Some(extent) = ZipDataExtent::of(record, entry, self.archive_len) {
            self.is_kept &= extent.start >= self.furthest_end;
            self.furthest_end = self.furthest_end.max(extent.end);
        }
    }

    /// How many entries share data, and marks those that are beyond the bound. Unless the
    /// order was kept, this reads the directory again, and holds up to 48 bytes for each
    /// entry while it does.
    pub(crate) fn find_shared(
        self,
        entries: &mut [ZipIndexedEntry],
        directory: &ZipDirectoryPlace,
        reader: &mut dyn ArchiveSourceReader,
        cx: &JobStageContext,
    ) -> Result<u64, ZipProblem> {
        if self.is_kept {
            return Ok(0);
        }

        let mut window = ArchiveWindow::new(self.archive_len);
        let mut extents = Vec::new();
        for (index, entry) in entries.iter().enumerate() {
            cx.checkpoint()?;
            let record = read_record(reader, &mut window, directory, entry.record_at(), index as u64, CHUNK)?;
            extents.extend(record.and_then(|record| ZipDataExtent::of(&record, entry, self.archive_len)).map(|extent| (extent, index)));
        }
        extents.sort_unstable_by_key(|(extent, index)| (extent.start, *index));

        // One shares data with an earlier one if it starts before the furthest end so
        // far, and with a later one if the next starts before its own end.
        let mut furthest_end = 0;
        let mut sharing = Vec::new();
        for (at, (extent, index)) in extents.iter().enumerate() {
            let next_starts_inside = extents.get(at + 1).is_some_and(|(next, _)| next.start < extent.end);
            if extent.start < furthest_end || next_starts_inside {
                sharing.push((*index, extent.unpacks_to));
            }
            furthest_end = furthest_end.max(extent.end);
        }

        sharing.sort_unstable();
        let mut left = self.archive_len.saturating_mul(DEFLATE_MOST);
        for (index, unpacks_to) in &sharing {
            match left.checked_sub(*unpacks_to) {
                Some(rest) => left = rest,
                None => entries[*index].is_beyond_the_shared_bound = true,
            }
        }
        Ok(sharing.len() as u64)
    }
}
