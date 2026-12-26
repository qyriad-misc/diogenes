//! One entry as the archive's directory has it, and its own header before its
//! data (APPNOTE.TXT 4.3.7, 4.3.12, 4.5).

use std::fmt;
use std::num::NonZeroU64;

use diogenes_archive::{ArchiveError, ArchiveSourceReader};
use diogenes_archive_model::{ArchiveFeature, EntryCompressionMethod, EntryOwnHeaderDisagreement};

use crate::end::ZipDirectoryPlace;
use crate::entry::{ZipUnicodeField, method_named};
use crate::fields::{split, u16_at, u32_at};
use crate::problem::ZipProblem;
use crate::window::ArchiveWindow;

pub(crate) const SIGNATURE: &[u8] = b"PK\x01\x02";
const FIXED_LEN: usize = 46;
const LOCAL_SIGNATURE: &[u8] = b"PK\x03\x04";
const LOCAL_FIXED_LEN: usize = 30;
/// Signs the directory, inside it and after the last entry (4.3.13): this, a
/// length in two bytes, and that many more.
const DIRECTORY_SIGNATURE: &[u8] = b"PK\x05\x05";
const DIRECTORY_SIGNATURE_FIXED_LEN: usize = 6;

pub(crate) const FLAG_ENCRYPTED: u16 = 1 << 0;
/// The sizes and the checksum come after the data (4.4.4, bit 3).
const FLAG_DATA_DESCRIPTOR: u16 = 1 << 3;
pub(crate) const FLAG_STRONG_ENCRYPTION: u16 = 1 << 6;
pub(crate) const FLAG_UTF8: u16 = 1 << 11;

/// The method that says "see the 0x9901 field" (WinZip's AES specification:
/// <https://www.winzip.com/en/support/aes-encryption/>).
pub(crate) const METHOD_AES: u16 = 99;

/// Extra fields whose contents are read, by their ids (4.5.2, and Info-ZIP's
/// `proginfo/extrafld.txt` for those of others).
pub(crate) mod extra_id {
    pub(crate) const ZIP64: u16 = 0x0001;
    pub(crate) const NTFS: u16 = 0x000a;
    /// Info-ZIP: Unix times, in seconds.
    pub(crate) const EXTENDED_TIMESTAMP: u16 = 0x5455;
    /// Info-ZIP, before the one above: Unix times, and ids in the local header.
    pub(crate) const UNIX_1: u16 = 0x5855;
    pub(crate) const UNICODE_COMMENT: u16 = 0x6375;
    pub(crate) const UNICODE_PATH: u16 = 0x7075;
    /// Info-ZIP: ids, in the local header only.
    pub(crate) const UNIX_2: u16 = 0x7855;
    /// Info-ZIP: ids of any length.
    pub(crate) const UNIX_3: u16 = 0x7875;
    pub(crate) const WINZIP_AES: u16 = 0x9901;
}

/// An entry of the directory: what it says, unjudged.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZipDirectoryRecord<'a> {
    /// The system the entry's attributes are of, in the upper byte.
    pub(crate) made_by: u16,
    pub(crate) flags: u16,
    pub(crate) method: u16,
    pub(crate) dos_time: u16,
    pub(crate) dos_date: u16,
    pub(crate) crc32: u32,
    pub(crate) packed_size: u64,
    pub(crate) size: u64,
    pub(crate) external_attributes: u32,
    /// As written: not yet moved by [`ZipDirectoryPlace::shift`].
    pub(crate) local_header: u64,
    pub(crate) name: &'a [u8],
    pub(crate) extra: ZipExtraFields<'a>,
    pub(crate) comment: &'a [u8],
    /// Of the whole record.
    pub(crate) len: usize,
}

/// How long the digital signature at `at` is, if there is one (4.3.13): the last
/// thing in a directory.
pub(crate) fn directory_signature_len(reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow, at: u64) -> Result<Option<u64>, ArchiveError> {
    let fixed = window.get(reader, at, DIRECTORY_SIGNATURE_FIXED_LEN, 0)?;
    Ok(fixed.filter(|fixed| fixed.starts_with(DIRECTORY_SIGNATURE)).map(|fixed| DIRECTORY_SIGNATURE_FIXED_LEN as u64 + u64::from(u16_at(fixed, 4))))
}

/// Reads record number `ordinal`, which begins at `at`; `None` at the end of
/// the directory.
///
/// Where the end records begin decides where that is, and the number of entries is
/// compared afterwards: a loop over a claimed number would be the archive's to
/// prolong. `ahead` as in [`ArchiveWindow::get`].
pub(crate) fn read_record<'w>(
    reader: &mut dyn ArchiveSourceReader,
    window: &'w mut ArchiveWindow,
    directory: &ZipDirectoryPlace,
    at: u64,
    ordinal: u64,
    ahead: usize,
) -> Result<Option<ZipDirectoryRecord<'w>>, ZipProblem> {
    let left = (directory.offset + directory.len).saturating_sub(at);
    if left == 0 {
        return Ok(None);
    }
    // All or nothing: a listing without its end has no seal, so what was read
    // before the damage could be shown and never used (0014 item 5).
    let malformed = |what: &str| {
        let before = match ordinal {
            0 => "no entry can be found".to_owned(),
            1 => "the entry before it is sound, but the rest cannot be found".to_owned(),
            count => format!("the {count} entries before it are sound, but the rest cannot be found"),
        };
        Err(ZipProblem::Malformed { what: format!("in its directory, the record of entry {ordinal} {what}; {before}"), at })
    };

    let Some(fixed) = window.get(reader, at, FIXED_LEN.min(left.try_into().unwrap_or(FIXED_LEN)), ahead)? else {
        return malformed("is beyond the end of the file");
    };
    if fixed.starts_with(DIRECTORY_SIGNATURE) {
        // The last thing in a directory. What came after it would be entries that
        // other readers show and this one does not.
        let signature_len = fixed.get(4..DIRECTORY_SIGNATURE_FIXED_LEN).map(|len| DIRECTORY_SIGNATURE_FIXED_LEN as u64 + u64::from(u16_at(len, 0)));
        if signature_len != Some(left) {
            return malformed("is a digital signature that does not end where the directory does");
        }
        return Ok(None);
    }
    if !fixed.starts_with(SIGNATURE) {
        return malformed("does not begin like one");
    }
    if fixed.len() < FIXED_LEN {
        return malformed("is cut off");
    }
    let [name_len, extra_len, comment_len] = [28, 30, 32].map(|field| usize::from(u16_at(fixed, field)));
    let len = FIXED_LEN + name_len + extra_len + comment_len;
    if len as u64 > left {
        return malformed("is longer than what is left of the directory");
    }

    let Some(bytes) = window.get(reader, at, len, ahead)? else {
        return malformed("is beyond the end of the file");
    };
    let (fixed, variable) = bytes.split_at(FIXED_LEN);
    let (name, rest) = variable.split_at(name_len);
    let (extra, comment) = rest.split_at(extra_len);
    let extra = ZipExtraFields(extra);

    let mut record = ZipDirectoryRecord {
        made_by: u16_at(fixed, 4),
        flags: u16_at(fixed, 8),
        method: u16_at(fixed, 10),
        dos_time: u16_at(fixed, 12),
        dos_date: u16_at(fixed, 14),
        crc32: u32_at(fixed, 16),
        packed_size: u32_at(fixed, 20).into(),
        size: u32_at(fixed, 24).into(),
        external_attributes: u32_at(fixed, 38),
        local_header: u32_at(fixed, 42).into(),
        name,
        extra,
        comment,
        len,
    };
    let mut disk = u32::from(u16_at(fixed, 34));

    // Holds those of the four that did not fit, in this order (4.5.3). A field
    // with all bits set and no zip64 extra is a number like any other.
    if let Some(mut wide) = extra.get(extra_id::ZIP64) {
        for field in [&mut record.size, &mut record.packed_size, &mut record.local_header] {
            if *field == u64::from(u32::MAX) {
                let Some(value) = split::<8>(&mut wide) else {
                    return malformed("has a zip64 field that lacks a number it should hold");
                };
                *field = u64::from_le_bytes(value);
            }
        }
        if disk == u32::from(u16::MAX) {
            let Some(value) = split::<4>(&mut wide) else {
                return malformed("has a zip64 field that lacks the number of its disk");
            };
            disk = u32::from_le_bytes(value);
        }
    }
    if disk != 0 {
        return Err(ZipProblem::Unsupported(ArchiveFeature::MultiVolume));
    }
    Ok(Some(record))
}

/// Extra fields, one after another, each with an id and a length.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZipExtraFields<'a>(&'a [u8]);

impl<'a> ZipExtraFields<'a> {
    /// Ends at the first thing that is not one: some tools pad with zeros to
    /// align what follows, and nothing here depends on the rest.
    fn iter(self) -> impl Iterator<Item = (u16, &'a [u8])> {
        let mut rest = self.0;
        std::iter::from_fn(move || {
            let [id_low, id_high, len_low, len_high] = split::<4>(&mut rest)?;
            let (data, after) = rest.split_at_checked(u16::from_le_bytes([len_low, len_high]).into())?;
            rest = after;
            Some((u16::from_le_bytes([id_low, id_high]), data))
        })
    }

    /// The first of that id.
    pub(crate) fn get(self, wanted: u16) -> Option<&'a [u8]> {
        self.iter().find_map(|(id, data)| (id == wanted).then_some(data))
    }

    /// What the Unicode Path field says `stored` is called, if there is one and it
    /// was made for `stored`.
    fn unicode_path(self, stored: &[u8]) -> Option<String> {
        self.get(extra_id::UNICODE_PATH).and_then(ZipUnicodeField::parse)?.text_for(stored)
    }
}

/// The method an entry's data is compressed with, by number: for one of WinZip's
/// AES, the one inside.
pub(crate) fn method_number(method: u16, extra: ZipExtraFields<'_>) -> u16 {
    match extra.get(extra_id::WINZIP_AES) {
        Some(aes) if method == METHOD_AES && aes.len() >= 7 => u16_at(aes, 5),
        _ => method,
    }
}

/// What an entry's own header adds to its record in the directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ZipLocalHeader {
    pub(crate) data_offset: NonZeroU64,
    claims: ZipDataNumbers,
    /// Where whoever goes by this header reads something else than the directory
    /// says (0024 item 2).
    pub(crate) disagrees: EntryOwnHeaderDisagreement,
    /// It has times or owners that the directory lacks. They are not reported,
    /// and must not be said not to be there (0007 D6).
    pub(crate) says_more: bool,
}

/// What a header says of the data after it, as it stands there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ZipDataNumbers {
    method: u16,
    packed_size: u64,
    size: u64,
    crc32: u32,
}

/// What one of an entry's two headers says of its data, for a person to compare with
/// the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ZipDataClaims {
    pub(crate) method: EntryCompressionMethod,
    pub(crate) packed_size: u64,
    pub(crate) size: u64,
    pub(crate) crc32: u32,
}

impl ZipLocalHeader {
    pub(crate) fn claims(&self) -> ZipDataClaims {
        let ZipDataNumbers { method, packed_size, size, crc32 } = self.claims;
        ZipDataClaims { method: method_named(method), packed_size, size, crc32 }
    }
}

impl fmt::Display for ZipDataClaims {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { method, packed_size, size, crc32 } = self;
        write!(f, "{size} bytes with the checksum {crc32:08x}, in {packed_size} bytes of {method:?}")
    }
}

/// Reads the header at `at`, of the entry with the directory record `record`;
/// `None` if there is none there.
///
/// `ahead` as in [`ArchiveWindow::get`].
pub(crate) fn read_local_header(
    reader: &mut dyn ArchiveSourceReader,
    window: &mut ArchiveWindow,
    at: u64,
    record: &ZipDirectoryRecord<'_>,
    ahead: usize,
) -> Result<Option<ZipLocalHeader>, ArchiveError> {
    let Some(fixed) = window.get(reader, at, LOCAL_FIXED_LEN, ahead)? else { return Ok(None) };
    if !fixed.starts_with(LOCAL_SIGNATURE) {
        return Ok(None);
    }
    let (flags, method, crc32) = (u16_at(fixed, 6), u16_at(fixed, 8), u32_at(fixed, 14));
    let (mut packed_size, mut size) = (u64::from(u32_at(fixed, 18)), u64::from(u32_at(fixed, 22)));
    let name_len = usize::from(u16_at(fixed, 26));
    let len = LOCAL_FIXED_LEN + name_len + usize::from(u16_at(fixed, 28));

    let Some(bytes) = window.get(reader, at, len, ahead)? else { return Ok(None) };
    let (name, extra) = bytes[LOCAL_FIXED_LEN..].split_at(name_len);
    let extra = ZipExtraFields(extra);

    // The same bytes under different encodings are different names. Bit 13 of the
    // flags, by which a header says that its name is masked, excuses nothing: it is
    // for archives whose directory is encrypted (4.4.4, 7.2), which are refused, and
    // set in another it would only hide the disagreement.
    let same_encoding = name.is_ascii() || (flags ^ record.flags) & FLAG_UTF8 == 0;
    // And a Unicode Path field here is one more name, for whoever reads it here.
    let same_field = extra.unicode_path(name).is_none_or(|text| {
        record.name == text.as_bytes() || record.extra.unicode_path(record.name).as_deref() == Some(&*text)
    });

    // As in the directory: those that did not fit, in this order (4.5.3). One that
    // is missing leaves a number that is no entry's, and that is what is compared.
    if let Some(mut wide) = extra.get(extra_id::ZIP64) {
        for field in [&mut size, &mut packed_size] {
            if *field == u64::from(u32::MAX)
                && let Some(value) = split::<8>(&mut wide)
            {
                *field = u64::from_le_bytes(value);
            }
        }
    }
    // Written before the data was, a zero is no statement about it. A number that is
    // there all the same is one.
    let differs = |here: u64, there: u64| here != there && !(here == 0 && flags & FLAG_DATA_DESCRIPTOR != 0);
    let disagrees = EntryOwnHeaderDisagreement {
        name: name != record.name || !same_encoding || !same_field,
        size: differs(size, record.size) || differs(packed_size, record.packed_size),
        // WinZip's AES has the one that is used inside in a field.
        method: method != record.method || method_number(method, extra) != method_number(record.method, record.extra),
        checksum: differs(crc32.into(), record.crc32.into()),
        absent: false,
    };

    let says_more = [extra_id::NTFS, extra_id::EXTENDED_TIMESTAMP, extra_id::UNIX_1, extra_id::UNIX_2, extra_id::UNIX_3]
        .into_iter()
        .any(|id| {
            let (here, there) = (extra.get(id).unwrap_or_default(), record.extra.get(id).unwrap_or_default());
            match id {
                // Its first byte says what it has, and the directory's copy is
                // shorter by design.
                extra_id::EXTENDED_TIMESTAMP => here.first().unwrap_or(&0) & !there.first().unwrap_or(&0) != 0,
                _ => here.len() > there.len(),
            }
        });
    Ok(Some(ZipLocalHeader {
        data_offset: NonZeroU64::new(at + len as u64).expect("a header is before it"),
        claims: ZipDataNumbers { method: method_number(method, extra), packed_size, size, crc32 },
        disagrees,
        says_more,
    }))
}
