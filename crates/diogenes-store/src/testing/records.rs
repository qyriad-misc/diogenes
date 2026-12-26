//! What a listing sends, out of nothing.

use std::ops::Range;

use diogenes_archive_model::{
    ArchiveReported, EntryCheck, EntryChecksum, EntryEncryption, EntryKind, EntryMetadata, EntryNameDecoding, EntryNameDecodingBasis,
    EntryNameEncoding, EntryNameUnits, EntryPath, EntryRecord, EntryStoredName, EntryTimestamp, EntryTimestampPrecision, EntryTimestampZone,
    stored_name_hash,
};
use diogenes_job_proto::JobEntryBatch;

/// A record as `rust-zip` makes them: what an ordinary zip says of an entry of
/// this name, which is a folder if it ends in `/`. The size, the time and the
/// checksum are made from `ordinal`.
pub fn entry_record(ordinal: u64, path: &str) -> EntryRecord {
    let is_folder = path.ends_with('/');
    let scattered = u64::from((ordinal as u32).wrapping_mul(2_654_435_761));
    let size = ArchiveReported::Reported(if is_folder { 0 } else { scattered });
    let checksum = ArchiveReported::Reported(EntryChecksum::Crc32(scattered as u32));
    EntryRecord {
        ordinal,
        metadata: EntryMetadata {
            path: EntryPath {
                stored: ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded),
                alternates: vec![],
                decoded: path.to_owned(),
                decoding: EntryNameDecoding {
                    encoding: EntryNameEncoding("UTF-8".to_owned()),
                    basis: EntryNameDecodingBasis::FlagSaysUtf8,
                    lossy: false,
                },
                hazards: vec![],
            },
            kind: ArchiveReported::Reported(if is_folder { EntryKind::Directory } else { EntryKind::File }),
            size,
            packed_size: if is_folder { size } else { ArchiveReported::Reported(scattered / 2) },
            modified: ArchiveReported::Reported(EntryTimestamp {
                seconds: scattered as i64 / 3,
                nanos: 0,
                precision: EntryTimestampPrecision::Second,
                zone: EntryTimestampZone::Utc,
            }),
            created: ArchiveReported::NotStored,
            accessed: ArchiveReported::NotStored,
            unix: ArchiveReported::NotStored,
            dos_attributes: ArchiveReported::NotStored,
            method: ArchiveReported::NotStored,
            encryption: ArchiveReported::Reported(EntryEncryption::Unencrypted),
            checksum: checksum.clone(),
            xattr_names: ArchiveReported::NotStored,
            ntfs_stream_names: ArchiveReported::NotStored,
            comment: ArchiveReported::NotStored,
        },
        check: EntryCheck {
            stored_name_hash: stored_name_hash(EntryNameUnits::Bytes(path.as_bytes())),
            size,
            checksum,
            entry_offset: ArchiveReported::Reported(ordinal * 100),
        },
        own_header_disagrees: Default::default(),
    }
}

/// Part of a listing of any length, a thousand files to a folder, with names of 40
/// letters or so. The same numbers give the same records. The folders are not
/// listed, as in most zips.
pub fn entry_records(ordinals: Range<u64>) -> JobEntryBatch {
    ordinals.map(|ordinal| entry_record(ordinal, &format!("a project/folder {:04}/some file {ordinal:07}.txt", ordinal / 1000))).collect()
}
