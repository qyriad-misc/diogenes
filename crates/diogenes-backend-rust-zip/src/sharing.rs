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
//!
//! Where an entry's data begins is behind its own header, and to read them all is most of
//! what opening an archive costs. In nearly every archive it need not be known. An entry's
//! *stretch* is what the directory says it takes at the least, from its header's place to 30
//! bytes and the packed size later. If no two stretches overlap, nothing can be beyond the
//! bound, whatever the headers claim: data begins at least 30 bytes after its header, so what
//! can be read of an entry is no longer than its stretch; stretches that do not overlap
//! add up to at most the file; and so all entries together unpack to at most 1032 times that,
//! which is where the bound begins to refuse (0037 item 2.2). If any two do overlap, every
//! header is read and the entries' real extents decide.

use std::num::NonZeroU64;

use diogenes_archive::{ArchiveSourceReader, JobStageContext};

use crate::contents::{DEFLATE_MOST, ZipReadableMethod};
use crate::end::ZipDirectoryPlace;
use crate::problem::ZipProblem;
use crate::record::{LOCAL_FIXED_LEN, ZipDirectoryRecord, read_record};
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
    fn of(record: &ZipDirectoryRecord<'_>, data_offset: Option<NonZeroU64>, archive_len: u64) -> Option<Self> {
        let start = data_offset?.get();
        let end = start.saturating_add(record.packed_size).min(archive_len);
        // One whose method is not read here unpacks to nothing here.
        let most = |packed_size| ZipReadableMethod::numbered(record.method).map_or(0, |method| method.most_of(packed_size));
        (start < end).then(|| Self { start, end, unpacks_to: record.size.min(most(end - start)) })
    }
}

/// Looks on while the directory is read, and notes whether each entry's stretch begins after all
/// before it. That is so in what nearly every tool writes, and then none overlap and nothing has
/// to be kept to know it.
#[derive(Debug)]
pub(crate) struct ZipStretches {
    archive_len: u64,
    furthest_end: u64,
    is_in_order: bool,
}

impl ZipStretches {
    pub(crate) fn new(archive_len: u64) -> Self {
        Self { archive_len, furthest_end: 0, is_in_order: true }
    }

    pub(crate) fn add(&mut self, record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry) {
        if let Some((start, end)) = self.of(record, entry) {
            self.is_in_order &= start >= self.furthest_end;
            self.furthest_end = self.furthest_end.max(end);
        }
    }

    /// Whether any two do. Unless they were in order, this reads the directory again, and holds
    /// 16 bytes for each entry while it does.
    pub(crate) fn overlap(self, entries: &[ZipIndexedEntry], directory: &ZipDirectoryPlace, reader: &mut dyn ArchiveSourceReader, cx: &JobStageContext) -> Result<bool, ZipProblem> {
        if self.is_in_order {
            return Ok(false);
        }

        let mut window = ArchiveWindow::new(self.archive_len);
        let mut stretches = Vec::with_capacity(entries.len());
        for (ordinal, entry) in (0..).zip(entries) {
            cx.checkpoint()?;
            let record = read_record(reader, &mut window, directory, entry.record_at(), ordinal, CHUNK)?;
            stretches.extend(record.and_then(|record| self.of(&record, entry)));
        }
        stretches.sort_unstable();
        // By their starts, so one that overlaps any later one overlaps the next.
        Ok(stretches.windows(2).any(|pair| pair[1].0 < pair[0].1))
    }

    /// From the header's place on, and no further than the file goes. `None` if it is not in the
    /// file at all, and nothing can be read of it.
    fn of(&self, record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry) -> Option<(u64, u64)> {
        let start = entry.header_at()?;
        let end = start.saturating_add(LOCAL_FIXED_LEN as u64).saturating_add(record.packed_size).min(self.archive_len);
        (start < end).then_some((start, end))
    }
}

/// Looks on while every header is read, and notes whether each entry's data begins after
/// all data before it. That is so in what nearly every tool writes, and then nothing is
/// shared and nothing has to be kept to know it.
#[derive(Debug)]
pub(crate) struct ZipDataOrder {
    archive_len: u64,
    furthest_end: u64,
    is_kept: bool,
    /// By entry.
    data_offsets: Vec<Option<NonZeroU64>>,
}

impl ZipDataOrder {
    pub(crate) fn new(archive_len: u64) -> Self {
        Self { archive_len, furthest_end: 0, is_kept: true, data_offsets: Vec::new() }
    }

    /// `data_offset`: of the next entry; `None` if it has no header, and so no data.
    pub(crate) fn add(&mut self, record: &ZipDirectoryRecord<'_>, data_offset: Option<NonZeroU64>) {
        self.data_offsets.push(data_offset);
        if let Some(extent) = ZipDataExtent::of(record, data_offset, self.archive_len) {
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
        for (index, (entry, data_offset)) in entries.iter().zip(&self.data_offsets).enumerate() {
            cx.checkpoint()?;
            let record = read_record(reader, &mut window, directory, entry.record_at(), index as u64, CHUNK)?;
            extents.extend(record.and_then(|record| ZipDataExtent::of(&record, *data_offset, self.archive_len)).map(|extent| (extent, index)));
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
