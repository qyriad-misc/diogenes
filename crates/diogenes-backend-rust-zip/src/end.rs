//! Finding a zip's directory, from the end of the file (APPNOTE.TXT 4.3.14 to
//! 4.3.16).
//!
//! A zip says where its directory is in up to three records at its end, each
//! able to contradict the others and the file. Readers that each believe a
//! different one show different files for one archive, so whatever does not fit
//! together is refused here, with what was claimed and where; a more lenient
//! candidate may then open it, and that is recorded (0007 D4.2).

use diogenes_archive::{ArchiveSourceReader, JobStageContext};
use diogenes_archive_model::{ArchiveEncryptionScheme, ArchiveFeature};

use crate::fields::{u16_at, u32_at, u64_at};
use crate::problem::ZipProblem;
use crate::record;
use crate::window::ArchiveWindow;

const END: &[u8] = b"PK\x05\x06";
const END_LEN: usize = 22;
const ZIP64_LOCATOR: &[u8] = b"PK\x06\x07";
const ZIP64_LOCATOR_LEN: usize = 20;
const ZIP64_END: &[u8] = b"PK\x06\x06";
const ZIP64_END_LEN: usize = 56;
/// "Archive extra data": what an encrypted directory begins with (4.3.11).
const ENCRYPTED_DIRECTORY: &[u8] = b"PK\x06\x08";

/// Where the directory is, and what is claimed about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ZipDirectoryPlace {
    /// In the file, also if something was put before the zip.
    pub(crate) offset: u64,
    pub(crate) len: u64,
    /// What the archive's own offsets have to be moved by: the length of
    /// something put before it without telling it.
    pub(crate) shift: u64,
    pub(crate) entries: ZipEntryCount,
}

/// How many entries the end record says there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZipEntryCount {
    /// In 16 bits, which some writers let overflow instead of writing zip64.
    Low16Bits(u16),
    All(u64),
}

impl ZipEntryCount {
    pub(crate) fn agrees_with(self, found: u64) -> bool {
        match self {
            Self::Low16Bits(count) => u64::from(count) == found & 0xffff,
            Self::All(count) => count == found,
        }
    }

    pub(crate) fn claimed(self) -> u64 {
        match self {
            Self::Low16Bits(count) => count.into(),
            Self::All(count) => count,
        }
    }
}

/// Looks for the end record, whose place depends on the length of a comment
/// after it that may hold anything, also something like an end record.
///
/// So each place that could be one is tried, the last first, and the first that
/// leads to a directory is it. Three things are refused, because readers that look
/// for the end in other ways would go elsewhere: a comment that is cut off; an
/// earlier end record that leads to another directory and whose comment reaches to
/// the end of the file, over the later one (an earlier one whose comment does not
/// is that of a zip inside this one); and a later one that is wrong and still leads
/// somewhere ([`leads_somewhere`]).
pub(crate) fn find_directory(reader: &mut dyn ArchiveSourceReader, archive_len: u64, cx: &JobStageContext) -> Result<ZipDirectoryPlace, ZipProblem> {
    let mut window = ArchiveWindow::new(archive_len);
    let tail_len = archive_len.min((END_LEN + usize::from(u16::MAX)) as u64);
    let tail_at = archive_len - tail_len;
    let tail = window.get(reader, tail_at, tail_len as usize, 0)?.ok_or_else(|| shorter_than_it_was(archive_len))?.to_vec();

    let mut found: Option<(u64, ZipDirectoryPlace)> = None;
    let mut first_problem = None;
    for at in (0..(tail.len() + 1).saturating_sub(END_LEN)).rev().filter(|at| tail[*at..].starts_with(END)) {
        cx.checkpoint()?;
        let end = &tail[at..at + END_LEN];
        let end_at = tail_at + at as u64;
        let left = tail.len() - at - END_LEN;
        let comment_len = usize::from(u16_at(end, 20));
        if found.is_some() && comment_len != left {
            continue;
        }

        match (directory_according_to(end, end_at, reader, &mut window), &found) {
            (Ok(_), None) if comment_len > left => {
                return malformed(format!("its comment is said to be {comment_len} bytes long, and the file ends after {left}"), end_at + END_LEN as u64);
            }
            (Ok(place), None) => found = Some((end_at, place)),
            // Never the same one: each says that its directory ends where it begins.
            (Ok(place), Some((later_at, later))) => {
                return malformed(
                    format!("it ends twice: here with a directory at {}, and at {later_at} with one at {}", place.offset, later.offset),
                    end_at,
                );
            }
            (Err(stopped @ ZipProblem::Stopped(_)), _) => return Err(stopped),
            (Err(problem), None) => {
                if leads_somewhere(end, end_at, reader, &mut window)? {
                    return Err(problem);
                }
                first_problem.get_or_insert(problem);
            }
            (Err(_), Some(_)) => {}
        }
    }
    if let Some((_, place)) = found {
        return Ok(place);
    }
    if let Some(problem) = first_problem {
        return Err(problem);
    }

    match window.get(reader, 0, 4, 0)? {
        Some(b"PK\x03\x04" | b"PK\x07\x08") => Err(ZipProblem::Malformed {
            what: "it begins like a zip, but its directory, which is at the end, is missing: the file is probably cut short".to_owned(),
            at: archive_len,
        }),
        _ => Err(ZipProblem::NotAZip),
    }
}

/// Whether a reader that is less strict could take this for the end of an archive:
/// there is a directory where it says, going by either of the two ways it says it,
/// or it has a zip64 locator. Otherwise it only looks like an end record, as
/// anything in a comment may.
fn leads_somewhere(end: &[u8], end_at: u64, reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow) -> Result<bool, ZipProblem> {
    let (len, offset) = (u64::from(u32_at(end, 12)), u64::from(u32_at(end, 16)));
    let places = [
        (Some(offset), record::SIGNATURE),
        (end_at.checked_sub(len), record::SIGNATURE),
        (end_at.checked_sub(ZIP64_LOCATOR_LEN as u64), ZIP64_LOCATOR),
    ];
    for (at, signature) in places {
        if let Some(at) = at
            && window.get(reader, at, signature.len(), 0)? == Some(signature)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn shorter_than_it_was(archive_len: u64) -> ZipProblem {
    ZipProblem::Malformed { what: "the file is shorter than it was when the job began".to_owned(), at: archive_len }
}

fn malformed<T>(what: String, at: u64) -> Result<T, ZipProblem> {
    Err(ZipProblem::Malformed { what, at })
}

/// The directory, if the end record `end`, found at `end_at`, is telling the
/// truth as far as can be seen without reading the directory.
fn directory_according_to(end: &[u8], end_at: u64, reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow) -> Result<ZipDirectoryPlace, ZipProblem> {
    let (mut disk, mut directory_disk) = (u32::from(u16_at(end, 4)), u32::from(u16_at(end, 6)));
    let (mut entries_here, mut entries) = (u64::from(u16_at(end, 8)), u64::from(u16_at(end, 10)));
    let (mut len, mut offset) = (u64::from(u32_at(end, 12)), u64::from(u32_at(end, 16)));
    let mut count = ZipEntryCount::Low16Bits(u16_at(end, 10));
    let mut directory_end = end_at;

    if let Some((zip64_at, zip64)) = zip64_end(end_at, reader, window)? {
        // Whoever reads only the old record must not see another archive than
        // whoever reads both. A field is left to the new one by all its bits
        // being set (4.4.1.4), and says the same otherwise.
        let either = |name: &str, old: &mut u64, all_set: u64, new: u64| {
            if *old != all_set && *old != new {
                return malformed(format!("its two end records disagree: the {name} is {old} in one and {new} in the other (zip64, at {zip64_at})"), end_at);
            }
            *old = new;
            Ok(())
        };
        let (mut disk_64, mut directory_disk_64) = (disk.into(), directory_disk.into());
        either("disk", &mut disk_64, 0xffff, u32_at(&zip64, 16).into())?;
        either("disk of the directory", &mut directory_disk_64, 0xffff, u32_at(&zip64, 20).into())?;
        either("number of entries on this disk", &mut entries_here, 0xffff, u64_at(&zip64, 24))?;
        either("number of entries", &mut entries, 0xffff, u64_at(&zip64, 32))?;
        either("length of the directory", &mut len, 0xffff_ffff, u64_at(&zip64, 40))?;
        either("offset of the directory", &mut offset, 0xffff_ffff, u64_at(&zip64, 48))?;
        (disk, directory_disk) = (u32_at(&zip64, 16), u32_at(&zip64, 20));
        count = ZipEntryCount::All(entries);
        directory_end = zip64_at;
    }

    if disk != 0 || directory_disk != 0 || entries_here != entries {
        return Err(ZipProblem::Unsupported(ArchiveFeature::MultiVolume));
    }

    // The directory ends where the end records begin, so its length says where
    // it starts, whatever was put before the archive.
    let Some(start) = directory_end.checked_sub(len) else {
        return malformed(format!("its directory is said to be {len} bytes long, and only {directory_end} come before the end record"), end_at);
    };
    let Some(shift) = start.checked_sub(offset) else {
        return malformed(format!("its directory is said to start at {offset}, but by its length it starts at {start}"), end_at);
    };

    if len > 0 {
        let signature = window.get(reader, start, 4, 0)?;
        if signature == Some(ENCRYPTED_DIRECTORY) {
            return Err(ZipProblem::Unsupported(ArchiveFeature::Encryption(ArchiveEncryptionScheme::EncryptedHeaders)));
        }
        if signature != Some(record::SIGNATURE) {
            return malformed(format!("its directory should start here, going by its length, and does not (it is said to start at {offset})"), start);
        }
    }
    // Something in front explains why it is not where it is said to be, unless
    // there is one there too. Go's `archive/zip` prefers that one; Python's
    // `zipfile` goes by the length.
    if shift > 0 && window.get(reader, offset, 4, 0)? == Some(record::SIGNATURE) {
        return malformed(format!("it has two directories: one here, where it is said to start, and one at {start}, going by its length"), offset);
    }
    Ok(ZipDirectoryPlace { offset: start, len, shift, entries: count })
}

/// The zip64 end record and its place, if there is a locator for one.
///
/// It is looked for where it is said to be, and, since that is wrong when
/// something was put before the archive, straight before the locator. Either
/// way it must end where the locator begins. A record can be longer than it needs
/// to be and hold a second one at its end, so both can be there: refused, since
/// a reader that looks in one of the two places only never learns of the other.
fn zip64_end(end_at: u64, reader: &mut dyn ArchiveSourceReader, window: &mut ArchiveWindow) -> Result<Option<(u64, [u8; ZIP64_END_LEN])>, ZipProblem> {
    let Some(locator_at) = end_at.checked_sub(ZIP64_LOCATOR_LEN as u64) else { return Ok(None) };
    let locator = window.get(reader, locator_at, ZIP64_LOCATOR_LEN, 0)?.ok_or_else(|| shorter_than_it_was(end_at))?;
    if !locator.starts_with(ZIP64_LOCATOR) {
        return Ok(None);
    }
    if u32_at(locator, 16) > 1 {
        return Err(ZipProblem::Unsupported(ArchiveFeature::MultiVolume));
    }

    let declared = u64_at(locator, 8);
    let mut ends: Option<(u64, [u8; ZIP64_END_LEN])> = None;
    for at in [Some(declared), locator_at.checked_sub(ZIP64_END_LEN as u64)].into_iter().flatten() {
        let Some(found) = window.get(reader, at, ZIP64_END_LEN, 0)? else { continue };
        // Its length field counts what comes after that field.
        let ends_at = at.checked_add(12).and_then(|from| from.checked_add(u64_at(found, 4)));
        if !found.starts_with(ZIP64_END) || ends_at != Some(locator_at) {
            continue;
        }
        if let Some((other, _)) = ends.filter(|(other, _)| *other != at) {
            return malformed(format!("it has two zip64 end records, here and at {other}"), at);
        }
        ends = Some((at, found.try_into().expect("the length asked for")));
    }
    if ends.is_some() {
        return Ok(ends);
    }
    malformed(format!("it says that it has a zip64 end record at {declared}, and there is none there or before this"), locator_at)
}
