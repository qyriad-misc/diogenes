//! From a directory record to what is reported of an entry (0007 D5, D6).

use diogenes_archive_model::{
    ArchiveEncryptionScheme, ArchiveOpenOptions, ArchiveReported, EntryAlternateName, EntryAlternateNameSource, EntryCheck, EntryChecksum,
    EntryCompressionMethod, EntryEncryption, EntryKind, EntryMetadata, EntryNameDeclaration, EntryNameDecodingBasis, EntryNameUnits, EntryPath,
    EntryRecord, EntrySpecialKind, EntryStoredName, EntryUnixAttributes, decode_entry_name, entry_path_hazards, stored_name_hash,
};

use crate::fields::{split, u16_at};
use crate::record::{FLAG_ENCRYPTED, FLAG_STRONG_ENCRYPTION, FLAG_UTF8, ZipDirectoryRecord, extra_id};
use crate::session::ZipIndexedEntry;
use crate::times::{ZipExtraTimes, dos_time};

/// "Version made by", upper byte (APPNOTE.TXT 4.4.2.2).
mod made_on {
    pub(super) const FAT: u16 = 0;
    pub(super) const UNIX: u16 = 3;
    pub(super) const NTFS: u16 = 10;
    pub(super) const VFAT: u16 = 14;
    pub(super) const DARWIN: u16 = 19;
}

/// The method that says "see the 0x9901 field" (WinZip's AES specification:
/// <https://www.winzip.com/en/support/aes-encryption/>).
const METHOD_AES: u16 = 99;
const DOS_DIRECTORY: u32 = 0x10;

impl ZipDirectoryRecord<'_> {
    pub(crate) fn path(&self, options: &ArchiveOpenOptions) -> EntryPath {
        let field = self.extra.get(extra_id::UNICODE_PATH).and_then(ZipUnicodeField::parse);
        decode(self.name, self.flags, field, options)
    }

    /// What an entry's data says when the data is a name: a link's target.
    pub(crate) fn path_in_data(&self, target: &[u8], options: &ArchiveOpenOptions) -> EntryPath {
        decode(target, self.flags, None, options)
    }

    pub(crate) fn is_encrypted(&self) -> bool {
        self.flags & FLAG_ENCRYPTED != 0 || self.method == METHOD_AES
    }

    /// By number; for an entry of WinZip's AES, the one inside.
    pub(crate) fn method_number(&self) -> u16 {
        match self.extra.get(extra_id::WINZIP_AES) {
            Some(aes) if self.method == METHOD_AES && aes.len() >= 7 => u16_at(aes, 5),
            _ => self.method,
        }
    }

    /// Whether its data is where it points, and to be read as a name.
    pub(crate) fn is_symlink(&self) -> bool {
        self.unix_mode().is_some_and(|mode| mode & 0o170_000 == 0o120_000)
    }

    pub(crate) fn check(&self, indexed: &ZipIndexedEntry) -> EntryCheck {
        EntryCheck {
            stored_name_hash: stored_name_hash(EntryNameUnits::Bytes(self.name)),
            size: ArchiveReported::Reported(self.size),
            checksum: self.checksum(),
            // Without a header of its own the entry has no data to have an
            // offset. That is damage, and concerns this entry alone.
            data_offset: indexed.data_offset.map_or(ArchiveReported::NotStored, |offset| ArchiveReported::Reported(offset.get())),
        }
    }

    /// `link_target`: of a symlink, if it could be read.
    pub(crate) fn entry(&self, ordinal: u64, indexed: &ZipIndexedEntry, link_target: Option<EntryPath>, options: &ArchiveOpenOptions) -> EntryRecord {
        let check = self.check(indexed);
        let path = self.path(options);

        // What only the entry's own header has is there, and was not read.
        let not_here = match indexed.local_header_says_more {
            true => ArchiveReported::NotReportedByBackend,
            false => ArchiveReported::NotStored,
        };
        let or_local = |time| if time == ArchiveReported::NotStored { not_here } else { time };
        let times = ZipExtraTimes::of(self.extra);
        let modified = match times.modified {
            time @ ArchiveReported::Reported(_) => time,
            other => dos_time(self.dos_date, self.dos_time).map_or(other, ArchiveReported::Reported),
        };

        let metadata = EntryMetadata {
            kind: self.kind(link_target),
            path,
            size: check.size,
            packed_size: ArchiveReported::Reported(self.packed_size),
            modified: or_local(modified),
            created: or_local(times.created),
            accessed: or_local(times.accessed),
            unix: match self.unix() {
                Some(unix) => ArchiveReported::Reported(unix),
                None if indexed.local_header_says_more => ArchiveReported::NotReportedByBackend,
                None => ArchiveReported::NotStored,
            },
            dos_attributes: self.dos_attributes(),
            method: ArchiveReported::Reported(method_named(self.method_number())),
            encryption: ArchiveReported::Reported(self.encryption()),
            checksum: check.checksum.clone(),
            // Zip has no place for either. macOS's tools keep them in entries of
            // their own, which are listed as such.
            xattr_names: ArchiveReported::NotStored,
            ntfs_stream_names: ArchiveReported::NotStored,
            comment: self.comment(options),
        };
        EntryRecord { ordinal, metadata, check }
    }

    fn kind(&self, link_target: Option<EntryPath>) -> ArchiveReported<EntryKind> {
        if self.is_symlink() {
            // A link without its target is not something `EntryKind` can say.
            // The mode still says that it is one.
            return link_target.map_or(ArchiveReported::NotReportedByBackend, |target| ArchiveReported::Reported(EntryKind::Symlink { target }));
        }

        let is_dos_directory = self.dos_attributes_if_any().is_some_and(|attributes| attributes & DOS_DIRECTORY != 0);
        ArchiveReported::Reported(match self.unix_mode().unwrap_or_default() & 0o170_000 {
            0o060_000 => EntryKind::Special(EntrySpecialKind::BlockDevice),
            0o020_000 => EntryKind::Special(EntrySpecialKind::CharacterDevice),
            0o010_000 => EntryKind::Special(EntrySpecialKind::Fifo),
            0o140_000 => EntryKind::Special(EntrySpecialKind::Socket),
            0o040_000 => EntryKind::Directory,
            // Older than attributes, and what every tool writes (4.3.8).
            _ if self.name.ends_with(b"/") || is_dos_directory => EntryKind::Directory,
            _ => EntryKind::File,
        })
    }

    /// `None` also for 0, which writers that know no mode leave there: it would
    /// make a file that nobody may read.
    fn unix_mode(&self) -> Option<u32> {
        let mode = self.external_attributes >> 16;
        (matches!(self.made_by >> 8, made_on::UNIX | made_on::DARWIN) && mode != 0).then_some(mode)
    }

    fn unix(&self) -> Option<EntryUnixAttributes> {
        let (uid, gid) = self.extra.get(extra_id::UNIX_3).and_then(unix_ids).unzip();
        let unix = EntryUnixAttributes { mode: self.unix_mode(), uid, gid, owner: None, group: None };
        (unix != EntryUnixAttributes::default()).then_some(unix)
    }

    fn dos_attributes(&self) -> ArchiveReported<u32> {
        self.dos_attributes_if_any().map_or(ArchiveReported::NotStored, ArchiveReported::Reported)
    }

    /// The low byte. Unix tools fill it in too, if they do, so there a 0 says
    /// nothing.
    fn dos_attributes_if_any(&self) -> Option<u32> {
        let attributes = self.external_attributes & 0xff;
        match self.made_by >> 8 {
            made_on::FAT | made_on::NTFS | made_on::VFAT => Some(attributes),
            made_on::UNIX | made_on::DARWIN if attributes != 0 => Some(attributes),
            _ => None,
        }
    }

    fn encryption(&self) -> EntryEncryption {
        if !self.is_encrypted() {
            return EntryEncryption::Unencrypted;
        }
        EntryEncryption::Encrypted {
            scheme: ArchiveReported::Reported(match () {
                () if self.method == METHOD_AES => ArchiveEncryptionScheme::WinZipAes,
                () if self.flags & FLAG_STRONG_ENCRYPTION != 0 => ArchiveEncryptionScheme::Other("PKWARE strong encryption".to_owned()),
                () => ArchiveEncryptionScheme::ZipCrypto,
            }),
        }
    }

    /// Version 2 of WinZip's AES leaves the field empty, so that it does not
    /// give a short file away.
    fn checksum(&self) -> ArchiveReported<EntryChecksum> {
        let aes_version = self.extra.get(extra_id::WINZIP_AES).filter(|aes| self.method == METHOD_AES && aes.len() >= 7).map(|aes| u16_at(aes, 0));
        match aes_version {
            Some(2) if self.crc32 == 0 => ArchiveReported::NotStored,
            _ => ArchiveReported::Reported(EntryChecksum::Crc32(self.crc32)),
        }
    }

    fn comment(&self, options: &ArchiveOpenOptions) -> ArchiveReported<String> {
        if self.comment.is_empty() {
            return ArchiveReported::NotStored;
        }
        let field = self.extra.get(extra_id::UNICODE_COMMENT).and_then(ZipUnicodeField::parse);
        ArchiveReported::Reported(decode(self.comment, self.flags, field, options).decoded)
    }
}

/// Info-ZIP's Unicode Path or Unicode Comment field (APPNOTE.TXT 4.6.8,
/// 4.6.9): the same text in UTF-8, and the checksum of the text it was made for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZipUnicodeField<'a> {
    made_for: u32,
    text: &'a [u8],
}

impl<'a> ZipUnicodeField<'a> {
    pub(crate) fn parse(mut field: &'a [u8]) -> Option<Self> {
        let [1] = split::<1>(&mut field)? else { return None };
        let made_for = u32::from_le_bytes(split::<4>(&mut field)?);
        Some(Self { made_for, text: field })
    }

    /// The text, unless a tool that did not know the field has since changed
    /// what it belongs to.
    pub(crate) fn text_for(self, stored: &[u8]) -> Option<String> {
        if crc32fast::hash(stored) != self.made_for {
            return None;
        }
        String::from_utf8(self.text.to_vec()).ok()
    }
}

fn decode(stored: &[u8], flags: u16, field: Option<ZipUnicodeField<'_>>, options: &ArchiveOpenOptions) -> EntryPath {
    let declared = EntryNameDeclaration {
        mandated: None,
        unicode_path: field.and_then(|field| field.text_for(stored)),
        utf8_flag: flags & FLAG_UTF8 != 0,
        // There is no detector yet (0007 Deferred 5).
        archive_guess: None,
    };
    let (decoded, decoding) = decode_entry_name(EntryNameUnits::Bytes(stored), &declared, options.name_encoding.as_ref());

    let stored_as = |bytes: &[u8]| match bytes == decoded.as_bytes() {
        true => EntryStoredName::Utf8SameAsDecoded,
        false => EntryStoredName::Bytes(bytes.to_vec()),
    };
    EntryPath {
        stored: ArchiveReported::Reported(stored_as(stored)),
        alternates: field
            .map(|field| EntryAlternateName {
                source: EntryAlternateNameSource::ZipUnicodePath,
                stored: stored_as(field.text),
                used: decoding.basis == EntryNameDecodingBasis::ExtraField,
            })
            .into_iter()
            .collect(),
        hazards: entry_path_hazards(&decoded),
        decoded,
        decoding,
    }
}

/// Info-ZIP's third Unix field: a version, then twice a length and a number of
/// that length.
fn unix_ids(mut field: &[u8]) -> Option<(u64, u64)> {
    let [1] = split::<1>(&mut field)? else { return None };
    let mut id = || {
        let [len] = split::<1>(&mut field)?;
        let (bytes, rest) = field.split_at_checked(len.into())?;
        field = rest;
        let mut number = [0; 8];
        number.get_mut(..bytes.len())?.copy_from_slice(bytes);
        Some(u64::from_le_bytes(number))
    };
    Some((id()?, id()?))
}

/// APPNOTE.TXT 4.4.5.
pub(crate) fn method_named(number: u16) -> EntryCompressionMethod {
    use EntryCompressionMethod as Method;
    let other = |name: &str| Method::Other(format!("{name} (zip method {number})"));
    match number {
        0 => Method::Stored,
        1 => other("Shrink"),
        2..=5 => other("Reduce"),
        6 => other("Implode"),
        8 => Method::Deflate,
        9 => Method::Deflate64,
        12 => Method::Bzip2,
        14 => Method::Lzma,
        // 20 was Zstandard's number for a while.
        20 | 93 => Method::Zstd,
        94 => other("MP3"),
        95 => Method::Xz,
        96 => other("JPEG"),
        97 => other("WavPack"),
        98 => Method::Ppmd,
        _ => Method::Other(format!("zip method {number}")),
    }
}
