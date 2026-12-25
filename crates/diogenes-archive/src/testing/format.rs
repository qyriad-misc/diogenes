//! The toy format's bytes: making them and finding one's way in them.

use std::io;
use std::io::{Read, Seek, SeekFrom};

use diogenes_archive_model::{ArchiveContainer, ArchiveFormat, EntryIndependence};

use crate::JobCancelled;
use crate::listing::Fnv1a64;

/// What the toy backend calls its format: a container of the name "toy", and
/// no filters.
pub fn toy_format() -> ArchiveFormat {
    ArchiveFormat { container: ArchiveContainer::Other("toy".to_owned()), filters: Vec::new() }
}

/// An archive in the making, for a fixture. Entries are kept in the order they
/// are added, duplicates included, and nothing is checked: a fixture may be as
/// odd as a test needs.
#[derive(Debug, Clone)]
pub struct ToyArchive {
    bytes: Vec<u8>,
}

impl ToyArchive {
    /// One whose entries can be read in any order.
    pub fn independent() -> Self {
        Self { bytes: MAGIC_INDEPENDENT.to_vec() }
    }

    /// One whose entries can only be read one after another: its session has no
    /// indexed reader.
    pub fn sequential() -> Self {
        Self { bytes: MAGIC_SEQUENTIAL.to_vec() }
    }

    pub fn file(self, name: impl AsRef<[u8]>, data: impl AsRef<[u8]>) -> Self {
        self.entry(ToyEntryKind::File, name.as_ref(), data.as_ref(), None)
    }

    pub fn locked_file(self, name: impl AsRef<[u8]>, data: impl AsRef<[u8]>, password: &str) -> Self {
        self.entry(ToyEntryKind::File, name.as_ref(), data.as_ref(), Some(password))
    }

    pub fn folder(self, name: impl AsRef<[u8]>) -> Self {
        self.entry(ToyEntryKind::Folder, name.as_ref(), b"", None)
    }

    pub fn link(self, name: impl AsRef<[u8]>, target: impl AsRef<[u8]>) -> Self {
        self.entry(ToyEntryKind::Link, name.as_ref(), target.as_ref(), None)
    }

    /// This archive, locked as a whole: even its entries' names need `password`,
    /// so opening it asks for one.
    pub fn locked_as_a_whole(&self, password: &str) -> Vec<u8> {
        let mut inside = self.to_bytes();
        xor_with(password, 0, &mut inside);
        [MAGIC_LOCKED.as_slice(), &hash_of(password.as_bytes()).to_le_bytes(), &inside].concat()
    }

    /// The finished archive. Cut some off its end, or change some of it, for a
    /// damaged one.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.bytes.clone();
        bytes.push(END);
        bytes
    }

    fn entry(mut self, kind: ToyEntryKind, name: &[u8], data: &[u8], password: Option<&str>) -> Self {
        push_entry(&mut self.bytes, kind, name, data, password);
        self
    }
}

pub(super) const MAGIC_INDEPENDENT: &[u8; 4] = b"TOYI";
pub(super) const MAGIC_SEQUENTIAL: &[u8; 4] = b"TOYS";
/// The rest is a password's hash and a whole archive, locked with it.
pub(super) const MAGIC_LOCKED: &[u8; 4] = b"TOYL";
/// Where the next entry would start: there is none.
pub(super) const END: u8 = b'.';
/// An entry's bytes before its name.
const HEADER_LEN: usize = 30;
/// The largest name or link target believed: memory is not allocated only
/// because a file says it will be needed.
const LONGEST_NAME: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ToyEntryKind {
    File,
    Folder,
    Link,
}

/// One entry, as found by reading the archive through once.
#[derive(Debug, Clone)]
pub(super) struct ToyEntry {
    pub(super) kind: ToyEntryKind,
    pub(super) name: Vec<u8>,
    /// `None`: not locked.
    pub(super) password_hash: Option<u64>,
    pub(super) data_hash: u64,
    pub(super) data_len: u64,
    /// Of the entry's first byte.
    pub(super) offset: u64,
    pub(super) data_offset: u64,
    /// A link's data, read already because it is metadata.
    pub(super) link_target: Option<Vec<u8>>,
}

pub(super) fn hash_of(bytes: &[u8]) -> u64 {
    let mut hash = Fnv1a64::new();
    hash.write(bytes);
    hash.finish()
}

/// Locks and unlocks. `at` is the place of `bytes` in the entry's data.
pub(super) fn xor_with(password: &str, at: u64, bytes: &mut [u8]) {
    let key = password.as_bytes();
    if key.is_empty() {
        return;
    }
    let start = (at % key.len() as u64) as usize;
    for (byte, key) in bytes.iter_mut().zip(key.iter().cycle().skip(start)) {
        *byte ^= key;
    }
}

pub(super) fn push_entry(bytes: &mut Vec<u8>, kind: ToyEntryKind, name: &[u8], data: &[u8], password: Option<&str>) {
    let name_len = u32::try_from(name.len()).expect("a toy archive's names are shorter than 4 GiB");

    bytes.push(match kind {
        ToyEntryKind::File => b'f',
        ToyEntryKind::Folder => b'd',
        ToyEntryKind::Link => b'l',
    });
    bytes.push(if password.is_some() { b'*' } else { b'-' });
    bytes.extend(password.map_or(0, |password| hash_of(password.as_bytes())).to_le_bytes());
    bytes.extend(hash_of(data).to_le_bytes());
    bytes.extend(name_len.to_le_bytes());
    bytes.extend((data.len() as u64).to_le_bytes());
    bytes.extend(name);

    let data_at = bytes.len();
    bytes.extend(data);
    if let Some(password) = password {
        xor_with(password, 0, &mut bytes[data_at..]);
    }
}

/// Why the entries could not be found.
#[derive(Debug)]
pub(super) enum ToyIndexProblem {
    NotThisFormat,
    Malformed { what: String, at: u64 },
    /// From the source, and not about the format.
    Read(io::Error),
    Cancelled(JobCancelled),
}

/// Reads every header and skips the data. `go_on` is asked before each entry.
pub(super) fn index_entries(
    reader: &mut (impl Read + Seek + ?Sized),
    len: u64,
    mut go_on: impl FnMut() -> Result<(), JobCancelled>,
) -> Result<(EntryIndependence, Vec<ToyEntry>), ToyIndexProblem> {
    let mut magic = [0; 4];
    match reader.read_exact(&mut magic) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Err(ToyIndexProblem::NotThisFormat),
        Err(error) => return Err(ToyIndexProblem::Read(error)),
    }
    let independence = match &magic {
        MAGIC_INDEPENDENT => EntryIndependence::Independent,
        MAGIC_SEQUENTIAL => EntryIndependence::Sequential,
        _ => return Err(ToyIndexProblem::NotThisFormat),
    };

    let mut entries = Vec::new();
    let mut offset = magic.len() as u64;
    loop {
        go_on().map_err(ToyIndexProblem::Cancelled)?;

        let malformed = |what: &str| ToyIndexProblem::Malformed { what: what.to_owned(), at: offset };
        let cut_short = |error: io::Error, what: &str| match error.kind() {
            io::ErrorKind::UnexpectedEof => malformed(what),
            _ => ToyIndexProblem::Read(error),
        };

        let mut header = [0; HEADER_LEN];
        reader.read_exact(&mut header[..1]).map_err(|error| cut_short(error, "it has no end mark, so entries may be missing"))?;
        let kind = match header[0] {
            END => return Ok((independence, entries)),
            b'f' => ToyEntryKind::File,
            b'd' => ToyEntryKind::Folder,
            b'l' => ToyEntryKind::Link,
            _ => return Err(malformed("there is no entry where one should start")),
        };
        reader.read_exact(&mut header[1..]).map_err(|error| cut_short(error, "it ends in the middle of an entry"))?;

        let u64_at = |at: usize| u64::from_le_bytes(header[at..at + 8].try_into().expect("8 bytes"));
        let name_len = u64::from(u32::from_le_bytes(header[18..22].try_into().expect("4 bytes")));
        let data_len = u64_at(22);
        let data_offset = offset + HEADER_LEN as u64 + name_len;
        let Some(end) = data_offset.checked_add(data_len).filter(|end| *end <= len) else {
            return Err(malformed("an entry is longer than what is left of the file"));
        };
        if name_len > LONGEST_NAME || (kind == ToyEntryKind::Link && data_len > LONGEST_NAME) {
            return Err(malformed("a name is longer than 1 MiB"));
        }

        let mut name = vec![0; name_len as usize];
        reader.read_exact(&mut name).map_err(ToyIndexProblem::Read)?;
        let link_target = if kind == ToyEntryKind::Link {
            let mut target = vec![0; data_len as usize];
            reader.read_exact(&mut target).map_err(ToyIndexProblem::Read)?;
            Some(target)
        } else {
            reader.seek(SeekFrom::Start(end)).map_err(ToyIndexProblem::Read)?;
            None
        };

        entries.push(ToyEntry {
            kind,
            name,
            password_hash: (header[1] == b'*').then(|| u64_at(2)),
            data_hash: u64_at(10),
            data_len,
            offset,
            data_offset,
            link_target,
        });
        offset = end;
    }
}
