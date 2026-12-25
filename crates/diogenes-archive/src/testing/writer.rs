//! Writing toy archives. Built in memory and written out by `finish`, which is
//! all right for a toy.

use std::io::{Read, Write as _};

use diogenes_archive_model::{
    ArchiveCreateOptions, ArchiveReported, EntryCompressionMethod, EntryKind, EntryMetadata, EntryMetadataFacet, EntryMetadataSurface,
    EntryNameUnits, EntryPath, EntryRef, EntryUnixAttributes,
};
use diogenes_job_model::{JobSyscall, JobSyscallSite};

use super::format::{END, MAGIC_INDEPENDENT, ToyEntryKind, push_entry};
use super::session::ToyArchiveSession;
use crate::{ArchiveError, ArchiveRewriter, ArchiveSink, ArchiveWriteReport, ArchiveWriter, EntryWritten, JobStageContext};

#[derive(Debug)]
pub(super) struct ToyArchiveWriter {
    sink: ArchiveSink,
    cx: JobStageContext,
    bytes: Vec<u8>,
    not_stored: Vec<EntryMetadataFacet>,
}

/// How much is read or copied between two checkpoints.
const CHUNK: usize = 64 * 1024;

impl ToyArchiveWriter {
    pub(super) fn new(sink: &ArchiveSink, cx: &JobStageContext) -> Self {
        Self { sink: sink.clone(), cx: cx.clone(), bytes: MAGIC_INDEPENDENT.to_vec(), not_stored: Vec::new() }
    }
}

impl ArchiveWriter for ToyArchiveWriter {
    fn add(&mut self, meta: &EntryMetadata, data: &mut dyn Read, cx: &JobStageContext) -> Result<EntryWritten, ArchiveError> {
        let mut not_stored = not_stored_of(meta);
        let mut contents = Vec::new();
        let kind = match &meta.kind {
            ArchiveReported::Reported(EntryKind::Directory) => ToyEntryKind::Folder,
            ArchiveReported::Reported(EntryKind::Symlink { target }) => {
                contents = name_of(target);
                ToyEntryKind::Link
            }
            other => {
                // Stored as the file that its data makes it, and said so.
                match other {
                    ArchiveReported::Reported(EntryKind::Hardlink { .. }) => not_stored.push(EntryMetadataFacet::Hardlink),
                    ArchiveReported::Reported(EntryKind::Special(_)) => not_stored.push(EntryMetadataFacet::SpecialFile),
                    _ => {}
                }
                let mut chunk = vec![0; CHUNK];
                loop {
                    cx.checkpoint()?;
                    let count = data.read(&mut chunk).map_err(ArchiveError::from_read_error)?;
                    if count == 0 {
                        break;
                    }
                    contents.extend_from_slice(&chunk[..count]);
                }
                // The caller promised (`ArchiveWriter::add`). The toy format could
                // do without, and tar could not.
                if let ArchiveReported::Reported(promised) = meta.size
                    && promised != contents.len() as u64
                {
                    let what = format!("“{}” was to be {promised} bytes long and is {}", meta.path.decoded, contents.len());
                    return Err(ArchiveError::FacilityFailed { what });
                }
                ToyEntryKind::File
            }
        };
        push_entry(&mut self.bytes, kind, &name_of(&meta.path), &contents, None);

        for facet in &not_stored {
            if !self.not_stored.contains(facet) {
                self.not_stored.push(*facet);
            }
        }
        Ok(EntryWritten { not_stored: EntryMetadataSurface(not_stored) })
    }

    fn finish(mut self: Box<Self>) -> Result<ArchiveWriteReport, ArchiveError> {
        self.cx.checkpoint()?;
        self.bytes.push(END);

        let mut file = self.sink.open(&self.cx)?;
        let site = JobSyscallSite { call: JobSyscall::Write, path: self.sink.archive.clone() };
        let inside = self.cx.entering(site.clone());
        file.write_all(&self.bytes).map_err(|error| ArchiveError::io(site, &error))?;
        drop(inside);

        Ok(ArchiveWriteReport {
            not_stored: EntryMetadataSurface(self.not_stored),
            used: ArchiveCreateOptions { method: Some(EntryCompressionMethod::Stored), level: None, encryption: None },
        })
    }
}

/// The new archive is one of independent entries, whatever the old one was:
/// the toy format stores both alike.
#[derive(Debug)]
pub(super) struct ToyArchiveRewriter<'s> {
    from: &'s mut ToyArchiveSession,
    to: ToyArchiveWriter,
}

impl<'s> ToyArchiveRewriter<'s> {
    pub(super) fn new(from: &'s mut ToyArchiveSession, sink: &ArchiveSink, cx: &JobStageContext) -> Self {
        Self { from, to: ToyArchiveWriter::new(sink, cx) }
    }
}

impl ArchiveWriter for ToyArchiveRewriter<'_> {
    fn add(&mut self, meta: &EntryMetadata, data: &mut dyn Read, cx: &JobStageContext) -> Result<EntryWritten, ArchiveError> {
        self.to.add(meta, data, cx)
    }

    fn finish(self: Box<Self>) -> Result<ArchiveWriteReport, ArchiveError> {
        Box::new(self.to).finish()
    }
}

impl ArchiveRewriter for ToyArchiveRewriter<'_> {
    fn carry_over(&mut self, wanted: &EntryRef) -> Result<(), ArchiveError> {
        let entry = self.from.verified(wanted)?;
        let (start, end) = (entry.offset, entry.data_offset + entry.data_len);

        let mut stored = self.from.raw(start, end)?;
        let mut left = end - start;
        let mut chunk = vec![0; CHUNK];
        while left > 0 {
            self.to.cx.checkpoint()?;
            let count = stored.read(&mut chunk).map_err(ArchiveError::from_read_error)?;
            if count == 0 {
                return Err(ArchiveError::Damaged { what: "the file ends inside an entry that was to be kept".to_owned() });
            }
            self.to.bytes.extend_from_slice(&chunk[..count]);
            left -= count as u64;
        }
        Ok(())
    }
}

/// The name to store: the archive's own units if there are any, and otherwise
/// what people see.
fn name_of(path: &EntryPath) -> Vec<u8> {
    match path.stored_units() {
        Some(EntryNameUnits::Bytes(bytes)) => bytes.to_vec(),
        // The toy format stores UTF-8.
        Some(EntryNameUnits::Wide(units)) => String::from_utf16_lossy(units).into_bytes(),
        None => path.decoded.clone().into_bytes(),
    }
}

/// What `meta` reports and the toy format has no place for.
fn not_stored_of(meta: &EntryMetadata) -> Vec<EntryMetadataFacet> {
    fn is_reported<T>(fact: &ArchiveReported<T>) -> bool {
        matches!(fact, ArchiveReported::Reported(_))
    }
    fn has_names(fact: &ArchiveReported<Vec<String>>) -> bool {
        matches!(fact, ArchiveReported::Reported(names) if !names.is_empty())
    }

    let unix = match &meta.unix {
        ArchiveReported::Reported(unix) => unix.clone(),
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => EntryUnixAttributes::default(),
    };
    [
        (unix.mode.is_some(), EntryMetadataFacet::UnixMode),
        (unix.uid.is_some() || unix.gid.is_some() || unix.owner.is_some() || unix.group.is_some(), EntryMetadataFacet::UnixOwner),
        (is_reported(&meta.modified), EntryMetadataFacet::ModifiedTime),
        (is_reported(&meta.created), EntryMetadataFacet::CreatedTime),
        (is_reported(&meta.accessed), EntryMetadataFacet::AccessedTime),
        (is_reported(&meta.dos_attributes), EntryMetadataFacet::DosAttributes),
        (has_names(&meta.xattr_names), EntryMetadataFacet::Xattrs),
        (has_names(&meta.ntfs_stream_names), EntryMetadataFacet::NtfsStreams),
        (is_reported(&meta.comment), EntryMetadataFacet::Comment),
    ]
    .into_iter()
    .filter_map(|(reported, facet)| reported.then_some(facet))
    .collect()
}
