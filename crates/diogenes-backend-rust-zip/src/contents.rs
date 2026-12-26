//! What an entry holds: found by the directory's word, decoded, and compared with it
//! (0007 D5; 0024 item 4).
//!
//! The directory gives the method, the sizes and the checksum, and the place of the entry's own
//! header, whose length gives that of the data. What that header says of the data is not
//! asked, also where it is something else; but if the contents then
//! are not what was listed, both are in the error, since one of the two is wrong.
//!
//! Nothing here believes a size. No more is handed out than was listed, one byte beyond
//! that ends it, and what is held in memory is one piece of the file.

use std::io::{self, SeekFrom};

use diogenes_archive::{ArchiveError, ArchiveSourceReader, JobStageContext};
use diogenes_archive_model::{ArchiveFeature, EntryCompressionMethod};
use flate2::{Decompress, FlushDecompress, Status};

use crate::entry::method_named;
use crate::record::{ZipDataClaims, ZipDirectoryRecord, ZipLocalHeader};
use crate::session::ZipIndexedEntry;
use crate::window::CHUNK;

/// How much compressed data is read at a time.
const PACKED_CHUNK: usize = 128 * 1024;

/// The most that deflate makes of one byte: a match of 258 bytes for two bits (RFC 1951,
/// 3.2.5 and 3.2.6).
pub(crate) const DEFLATE_MOST: u64 = 1032;

/// The methods whose data can be read here (0007 Deferred 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZipReadableMethod {
    Stored,
    Deflate,
}

impl ZipReadableMethod {
    pub(crate) fn numbered(number: u16) -> Option<Self> {
        match number {
            0 => Some(Self::Stored),
            8 => Some(Self::Deflate),
            _ => None,
        }
    }

    /// The most that `packed_size` bytes can unpack to, whatever is said of it.
    pub(crate) fn most_of(self, packed_size: u64) -> u64 {
        match self {
            Self::Stored => packed_size,
            Self::Deflate => packed_size.saturating_mul(DEFLATE_MOST),
        }
    }
}

/// Where an entry's data is and what is to come of it, all by the directory.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZipPackedData {
    method: ZipReadableMethod,
    at: u64,
    packed_size: u64,
    size: u64,
    crc32: u32,
}

impl ZipPackedData {
    /// Or why nobody here can read it, wherever it is.
    pub(crate) fn readable(record: &ZipDirectoryRecord<'_>) -> Result<ZipReadableData, ArchiveError> {
        if let Some(scheme) = record.encryption_scheme() {
            // And not `PasswordRequired`, which would ask a person for something of no use.
            return Err(ArchiveError::Unsupported(ArchiveFeature::Encryption(scheme)));
        }
        let Some(method) = ZipReadableMethod::numbered(record.method) else {
            return Err(ArchiveError::Unsupported(ArchiveFeature::Method(method_named(record.method))));
        };
        Ok(ZipReadableData { method, packed_size: record.packed_size, size: record.size, crc32: record.crc32 })
    }
}

/// An entry's data by the directory, before anybody knows where it begins.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZipReadableData {
    method: ZipReadableMethod,
    packed_size: u64,
    size: u64,
    crc32: u32,
}

impl ZipReadableData {
    /// Where it is, by the entry's own header if there is one, or why there is no reading it:
    /// `name` is for the message.
    pub(crate) fn at(self, own_header: Option<&ZipLocalHeader>, entry: &ZipIndexedEntry, name: &str) -> Result<ZipPackedData, ArchiveError> {
        let Some(own_header) = own_header else {
            return Err(ArchiveError::Damaged { what: format!("there is no header, and so no data, where the archive's directory says that “{name}” is") });
        };
        if entry.is_beyond_the_shared_bound {
            let what = format!(
                "the data of “{name}” is also that of other entries, which together would unpack to more than a file of this size can hold \
                 if every entry had data of its own: that is how a small file is made to fill a disk"
            );
            return Err(ArchiveError::Damaged { what });
        }
        let Self { method, packed_size, size, crc32 } = self;
        Ok(ZipPackedData { method, at: own_header.data_offset.get(), packed_size, size, crc32 })
    }
}

/// Reads entries' data, one after another, and keeps what that takes from one to the
/// next.
#[derive(Debug, Default)]
pub(crate) struct ZipDecoder {
    /// Made for the first entry that needs it.
    inflate: Option<Decompress>,
    /// Compressed bytes that were read, of which those from `used` on are still to be
    /// decoded.
    packed: Vec<u8>,
    used: usize,
}

/// An entry's data on its way out. The file's reader and the decoder are elsewhere, and
/// stand where this has got to.
#[derive(Debug)]
pub(crate) enum ZipEntryContents {
    /// It is no file, so there is nothing to read (`ArchiveIndexedReader::open_entry`).
    Nothing,
    Open(ZipContentsProgress),
    /// Every read fails with this.
    Failed(ArchiveError),
}

#[derive(Debug)]
pub(crate) struct ZipContentsProgress {
    data: ZipPackedData,
    /// Compressed bytes that were not read from the file yet.
    packed_left: u64,
    done: u64,
    crc32: crc32fast::Hasher,
    name: String,
    /// What the entry's own header says, if that is something else.
    own_header: Option<ZipDataClaims>,
}

/// What a step of decoding came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ZipDecoded {
    Bytes(usize),
    /// There are no more.
    End,
}

impl ZipDecoder {
    /// `reader` is left at the data of `data`, where the reads of what is returned have
    /// to find it.
    pub(crate) fn begin(
        &mut self,
        reader: &mut dyn ArchiveSourceReader,
        data: ZipPackedData,
        name: String,
        own_header: Option<ZipDataClaims>,
    ) -> Result<ZipEntryContents, ArchiveError> {
        reader.seek(SeekFrom::Start(data.at)).map_err(ArchiveError::from_read_error)?;
        self.packed.clear();
        self.used = 0;
        if data.method == ZipReadableMethod::Deflate {
            // Without the header that zlib puts in front of it (4.4.5).
            self.inflate.get_or_insert_with(|| Decompress::new(false)).reset(false);
        }
        Ok(ZipEntryContents::Open(ZipContentsProgress { data, packed_left: data.packed_size, done: 0, crc32: crc32fast::Hasher::new(), name, own_header }))
    }
}

impl ZipEntryContents {
    /// As `Read` has it: 0 is the end, and that what came is what was listed.
    pub(crate) fn read_from(&mut self, reader: &mut dyn ArchiveSourceReader, decoder: &mut ZipDecoder, buffer: &mut [u8], cx: &JobStageContext) -> io::Result<usize> {
        let progress = match self {
            Self::Nothing => return Ok(0),
            Self::Failed(error) => return Err(error.clone().into()),
            Self::Open(_) if buffer.is_empty() => return Ok(0),
            Self::Open(progress) => progress,
        };
        progress.read_from(reader, decoder, buffer, cx).map_err(|error| {
            if matches!(error, ArchiveError::Damaged { .. }) {
                // Whoever reads on must not find something that looks like an end.
                *self = Self::Failed(error.clone());
            }
            error.into()
        })
    }
}

impl ZipContentsProgress {
    fn read_from(&mut self, reader: &mut dyn ArchiveSourceReader, decoder: &mut ZipDecoder, buffer: &mut [u8], cx: &JobStageContext) -> Result<usize, ArchiveError> {
        let left = self.data.size - self.done;
        if left > 0 {
            let most = usize::try_from(left).unwrap_or(usize::MAX).min(buffer.len()).min(CHUNK);
            return match self.decode(reader, decoder, &mut buffer[..most], cx)? {
                ZipDecoded::Bytes(count) => {
                    self.crc32.update(&buffer[..count]);
                    self.done += count as u64;
                    Ok(count)
                }
                ZipDecoded::End => Err(self.is_not_what_was_listed(&format!("its data ends after {} bytes", self.done))),
            };
        }

        // All that was listed is there. Is there more?
        if self.decode(reader, decoder, &mut [0], cx)? != ZipDecoded::End {
            return Err(self.is_not_what_was_listed("its data goes on after that many bytes"));
        }
        let found = self.crc32.clone().finalize();
        if found != self.data.crc32 {
            return Err(self.is_not_what_was_listed(&format!("its data has the checksum {found:08x}")));
        }
        Ok(0)
    }

    fn decode(&mut self, reader: &mut dyn ArchiveSourceReader, decoder: &mut ZipDecoder, buffer: &mut [u8], cx: &JobStageContext) -> Result<ZipDecoded, ArchiveError> {
        match self.data.method {
            ZipReadableMethod::Stored => {
                let most = usize::try_from(self.packed_left).unwrap_or(usize::MAX).min(buffer.len());
                if most == 0 {
                    return Ok(ZipDecoded::End);
                }
                let count = read_some(reader, &mut buffer[..most])?;
                self.has_read(count)?;
                Ok(ZipDecoded::Bytes(count))
            }
            ZipReadableMethod::Deflate => self.inflate(reader, decoder, buffer, cx),
        }
    }

    /// Data can go on for as long as it likes without anything coming of it, so this
    /// looks for a cancel by itself.
    fn inflate(&mut self, reader: &mut dyn ArchiveSourceReader, decoder: &mut ZipDecoder, buffer: &mut [u8], cx: &JobStageContext) -> Result<ZipDecoded, ArchiveError> {
        let ZipDecoder { inflate, packed, used } = decoder;
        let inflate = inflate.as_mut().expect("an entry that needs it was begun with it");
        loop {
            if *used == packed.len() && self.packed_left > 0 {
                cx.checkpoint()?;
                packed.resize(usize::try_from(self.packed_left).unwrap_or(usize::MAX).min(PACKED_CHUNK), 0);
                // Until it is filled, nothing of it is there to be decoded.
                *used = packed.len();
                let count = read_some(reader, packed)?;
                packed.truncate(count);
                *used = 0;
                self.has_read(count)?;
            }

            let (read_before, written_before) = (inflate.total_in(), inflate.total_out());
            let status = match inflate.decompress(&packed[*used..], buffer, FlushDecompress::None) {
                Ok(status) => status,
                // Not after how many bytes: some may have been written before this, and how
                // many depends on the size of `buffer`.
                Err(_) => return Err(self.is_not_what_was_listed("its compressed data makes no sense")),
            };
            let (read, written) = ((inflate.total_in() - read_before) as usize, (inflate.total_out() - written_before) as usize);
            *used += read;
            if written > 0 {
                return Ok(ZipDecoded::Bytes(written));
            }
            // What comes after the end that the data itself has is nobody's, and is not
            // looked at. Nor does it matter whether the data has such an end, if all that
            // was listed came of it.
            if status == Status::StreamEnd || (read == 0 && self.packed_left == 0) {
                return Ok(ZipDecoded::End);
            }
            if read == 0 && *used < packed.len() {
                return Err(self.is_not_what_was_listed("its compressed data leads nowhere"));
            }
        }
    }

    fn has_read(&mut self, count: usize) -> Result<(), ArchiveError> {
        if count == 0 {
            return Err(self.is_not_what_was_listed(&format!("the file ends {} bytes before its data does", self.packed_left)));
        }
        self.packed_left -= count as u64;
        Ok(())
    }

    /// With what the entry's own header has to say of it, if that is something else (0024
    /// item 4).
    fn is_not_what_was_listed(&self, found: &str) -> ArchiveError {
        let ZipPackedData { method, packed_size, size, crc32, at: _ } = self.data;
        let method = match method {
            ZipReadableMethod::Stored => EntryCompressionMethod::Stored,
            ZipReadableMethod::Deflate => EntryCompressionMethod::Deflate,
        };
        let listed = ZipDataClaims { method, packed_size, size, crc32 };
        let own_header = match &self.own_header {
            Some(claims) => format!("; the entry's own header says something else: {claims}"),
            None => String::new(),
        };
        let what = format!("“{}” is not what the archive's directory says it is, which is {listed}: {found}{own_header}", self.name);
        ArchiveError::Damaged { what }
    }
}

/// One read, and what went wrong with it by its site.
fn read_some(reader: &mut dyn ArchiveSourceReader, buffer: &mut [u8]) -> Result<usize, ArchiveError> {
    loop {
        match reader.read(buffer) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            read => return read.map_err(ArchiveError::from_read_error),
        }
    }
}
