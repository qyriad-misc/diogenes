//! What an archive is, before any backend is asked: enough to find the rule
//! that governs it (0007 D4.2: "magic first, extension as a hint").
//!
//! A guess at the outside of a file, and nobody relies on it further: a backend
//! that opens the file says what it is in its session facts. Cpio's old binary form
//! is left to its name: two bytes are no evidence.
//!
//! The signatures, and where each is written down:
//!
//! | | |
//! |---|---|
//! | zip | APPNOTE.TXT 4.3.7, 4.3.16, 8.5.3 <https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT> |
//! | tar | `ustar` at 257: POSIX `pax`, "ustar Interchange Format" <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/pax.html> |
//! | gzip | RFC 1952, 2.3.1 |
//! | zstd | RFC 8878, 3.1.1 |
//! | the rest | as `file` 5.45 knows them; each was put to it (`docs/research/listing-job-scale.md`) |

use std::ffi::OsStr;
use std::io::{Read, SeekFrom};
use std::path::Path;

use diogenes_archive::{ArchiveError, ArchiveSource, ArchiveSourceReader};
use diogenes_archive_model::{ArchiveContainer, ArchiveFormat, ArchiveStreamFilter};

/// `None`: nothing here knows it, neither its bytes nor its name. A backend may.
pub(crate) fn sniff_format(source: &dyn ArchiveSource) -> Result<Option<ArchiveFormat>, ArchiveError> {
    let mut reader = source.open_seekable().map_err(ArchiveError::from_read_error)?;
    let hint = source.local_path().and_then(Path::file_name).and_then(format_by_name);

    let start = read_piece(&mut *reader, 0, 512)?;
    if let Some(container) = container_by_start(&start) {
        return Ok(Some(ArchiveFormat { container, filters: Vec::new() }));
    }
    if let Some(filter) = filter_by_start(&start) {
        // Whether a tar is inside takes decompressing to see, so the name decides.
        // A compressed tar that is not called one is taken for one compressed
        // stream, until something here can decompress.
        let container = match hint {
            Some(ArchiveFormat { container: ArchiveContainer::Tar, .. }) => ArchiveContainer::Tar,
            _ => ArchiveContainer::RawStream,
        };
        return Ok(Some(ArchiveFormat { container, filters: vec![filter] }));
    }

    if read_piece(&mut *reader, ISO_9660_DESCRIPTOR_AT, 6)?.get(1..) == Some(b"CD001") {
        return Ok(Some(ArchiveFormat { container: ArchiveContainer::Iso9660, filters: Vec::new() }));
    }
    // A zip is found from its end, and may have anything before it: a program
    // that unpacks itself is one.
    let end = read_piece(&mut *reader, source.len().saturating_sub(ZIP_END_WITHIN), ZIP_END_WITHIN)?;
    if end.windows(4).any(|bytes| bytes == b"PK\x05\x06") {
        return Ok(Some(ArchiveFormat { container: ArchiveContainer::Zip, filters: Vec::new() }));
    }

    Ok(hint)
}

/// The first volume descriptor is in sector 16, of 2048 bytes; its first byte is
/// a type.
const ISO_9660_DESCRIPTOR_AT: u64 = 16 * 2048;

/// The end record and the longest comment that can follow it.
const ZIP_END_WITHIN: u64 = 22 + 0xffff;

/// Up to `len` bytes from `at`: fewer if the file ends.
fn read_piece(reader: &mut dyn ArchiveSourceReader, at: u64, len: u64) -> Result<Vec<u8>, ArchiveError> {
    let mut piece = Vec::new();
    reader.seek(SeekFrom::Start(at)).map_err(ArchiveError::from_read_error)?;
    reader.take(len).read_to_end(&mut piece).map_err(ArchiveError::from_read_error)?;
    Ok(piece)
}

fn container_by_start(start: &[u8]) -> Option<ArchiveContainer> {
    let known: [(usize, &[u8], ArchiveContainer); 13] = [
        (0, b"PK\x03\x04", ArchiveContainer::Zip),
        // Without entries, and one that is, or once was, in several parts.
        (0, b"PK\x05\x06", ArchiveContainer::Zip),
        (0, b"PK\x07\x08", ArchiveContainer::Zip),
        (0, b"7z\xbc\xaf\x27\x1c", ArchiveContainer::SevenZ),
        (0, b"Rar!\x1a\x07", ArchiveContainer::Rar),
        (0, b"MSCF\0\0\0\0", ArchiveContainer::Cab),
        (0, b"xar!", ArchiveContainer::Xar),
        (0, b"!<arch>\n", ArchiveContainer::Ar),
        (0, b"070701", ArchiveContainer::Cpio),
        (0, b"070702", ArchiveContainer::Cpio),
        (0, b"070707", ArchiveContainer::Cpio),
        (257, b"ustar", ArchiveContainer::Tar),
        (2, b"-lh", ArchiveContainer::Lha),
    ];
    known.into_iter().find(|(at, magic, _)| start.get(*at..).is_some_and(|rest| rest.starts_with(magic))).map(|(_, _, container)| container)
}

fn filter_by_start(start: &[u8]) -> Option<ArchiveStreamFilter> {
    let known: [(&[u8], ArchiveStreamFilter); 7] = [
        (b"\x1f\x8b", ArchiveStreamFilter::Gzip),
        (b"BZh", ArchiveStreamFilter::Bzip2),
        (b"\xfd7zXZ\0", ArchiveStreamFilter::Xz),
        (b"\x28\xb5\x2f\xfd", ArchiveStreamFilter::Zstd),
        (b"\x04\x22\x4d\x18", ArchiveStreamFilter::Lz4),
        (b"LZIP", ArchiveStreamFilter::Lzip),
        (b"\x1f\x9d", ArchiveStreamFilter::Compress),
    ];
    known.into_iter().find(|(magic, _)| start.starts_with(magic)).map(|(_, filter)| filter)
}

/// What a file of this name is usually. Names that are not Unicode are read as
/// far as they are: only the ending counts, and it is ASCII.
fn format_by_name(name: &OsStr) -> Option<ArchiveFormat> {
    use ArchiveContainer::{Cab, Cpio, Iso9660, Lha, Rar, RawStream, SevenZ, Tar, Xar, Zip};
    use ArchiveStreamFilter::{Bzip2, Compress, Gzip, Lz4, Lzip, Lzma, Xz, Zstd};

    let name = name.to_string_lossy().to_ascii_lowercase();
    let endings: [(&str, ArchiveContainer, Option<ArchiveStreamFilter>); 34] = [
        // Before the endings they end with.
        (".tar.gz", Tar, Some(Gzip)),
        (".tar.bz2", Tar, Some(Bzip2)),
        (".tar.xz", Tar, Some(Xz)),
        (".tar.lzma", Tar, Some(Lzma)),
        (".tar.zst", Tar, Some(Zstd)),
        (".tar.lz4", Tar, Some(Lz4)),
        (".tar.lz", Tar, Some(Lzip)),
        (".tar.z", Tar, Some(Compress)),
        (".tgz", Tar, Some(Gzip)),
        (".tbz2", Tar, Some(Bzip2)),
        (".tbz", Tar, Some(Bzip2)),
        (".txz", Tar, Some(Xz)),
        (".tlz", Tar, Some(Lzma)),
        (".tzst", Tar, Some(Zstd)),
        (".taz", Tar, Some(Compress)),
        (".tar", Tar, None),
        (".zip", Zip, None),
        (".jar", Zip, None),
        (".7z", SevenZ, None),
        (".rar", Rar, None),
        (".cab", Cab, None),
        (".cpio", Cpio, None),
        (".iso", Iso9660, None),
        (".lha", Lha, None),
        (".lzh", Lha, None),
        (".xar", Xar, None),
        (".gz", RawStream, Some(Gzip)),
        (".bz2", RawStream, Some(Bzip2)),
        (".xz", RawStream, Some(Xz)),
        (".lzma", RawStream, Some(Lzma)),
        (".zst", RawStream, Some(Zstd)),
        (".lz4", RawStream, Some(Lz4)),
        (".lz", RawStream, Some(Lzip)),
        (".z", RawStream, Some(Compress)),
    ];
    let (_, container, filter) = endings.into_iter().find(|(ending, ..)| name.ends_with(ending))?;
    Some(ArchiveFormat { container, filters: filter.into_iter().collect() })
}

#[cfg(test)]
mod tests {
    use std::io;

    use diogenes_archive::testing::ToyArchiveSource;
    use diogenes_job_model::JobTimestamp;

    use super::*;

    /// Bytes under a name.
    #[derive(Debug)]
    struct NamedSource(&'static str, ToyArchiveSource);

    impl ArchiveSource for NamedSource {
        fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>> {
            self.1.open_seekable()
        }

        fn local_path(&self) -> Option<&Path> {
            Some(Path::new(self.0))
        }

        fn len(&self) -> u64 {
            self.1.len()
        }

        fn modified(&self) -> Option<JobTimestamp> {
            None
        }
    }

    fn sniff(name: &'static str, bytes: &[u8]) -> Option<ArchiveFormat> {
        sniff_format(&NamedSource(name, ToyArchiveSource::new(bytes))).unwrap()
    }

    fn format(container: ArchiveContainer, filters: &[ArchiveStreamFilter]) -> Option<ArchiveFormat> {
        Some(ArchiveFormat { container, filters: filters.to_vec() })
    }

    #[test]
    fn the_bytes_win_over_the_name() {
        assert_eq!(sniff("holiday.zip", b"Rar!\x1a\x07\x01\0"), format(ArchiveContainer::Rar, &[]));
        assert_eq!(sniff("no-ending", b"PK\x03\x04"), format(ArchiveContainer::Zip, &[]));
        let mut tar = vec![0; 1024];
        tar[257..262].copy_from_slice(b"ustar");
        assert_eq!(sniff("x.zip", &tar), format(ArchiveContainer::Tar, &[]));
    }

    #[test]
    fn the_name_speaks_where_the_bytes_do_not() {
        assert_eq!(sniff("old.TAR", &[0; 1024]), format(ArchiveContainer::Tar, &[]));
        assert_eq!(sniff("x.tar.gz", b"\x1f\x8b\x08"), format(ArchiveContainer::Tar, &[ArchiveStreamFilter::Gzip]));
        assert_eq!(sniff("x.tgz", b"BZh9"), format(ArchiveContainer::Tar, &[ArchiveStreamFilter::Bzip2]), "misnamed, and still a tar");
        assert_eq!(sniff("x.gz", b"\x1f\x8b\x08"), format(ArchiveContainer::RawStream, &[ArchiveStreamFilter::Gzip]));
        assert_eq!(sniff("letter.txt", b"Dear"), None);
        assert_eq!(sniff("empty", b""), None);
    }

    #[test]
    fn a_zip_is_known_by_its_end_and_an_image_by_its_middle() {
        let program = [b"MZ".as_slice(), &[0; 100_000], b"PK\x05\x06", &[0; 18]].concat();
        assert_eq!(sniff("setup.exe", &program), format(ArchiveContainer::Zip, &[]));
        let image = [vec![0; 16 * 2048], b"\x01CD001\x01".to_vec()].concat();
        assert_eq!(sniff("disk", &image), format(ArchiveContainer::Iso9660, &[]));
    }
}
