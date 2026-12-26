//! A zip writer that writes what it is told, true or not. Every number a zip
//! states can be set apart from what it is about, which no zip library allows.
//!
//! Layouts from APPNOTE.TXT 4.3, extra fields from there and from Info-ZIP's
//! `proginfo/extrafld.txt`. Shares nothing with the backend it tests, so that a
//! mistaken idea of the format is not made on both sides.

pub const FLAG_ENCRYPTED: u16 = 1 << 0;
/// The sizes and the checksum follow the data (4.4.4, bit 3).
pub const FLAG_DATA_DESCRIPTOR: u16 = 1 << 3;
pub const FLAG_STRONG_ENCRYPTION: u16 = 1 << 6;
pub const FLAG_UTF8: u16 = 1 << 11;
pub const FLAG_LOCAL_HEADER_MASKED: u16 = 1 << 13;

pub const STORED: u16 = 0;
pub const DEFLATE: u16 = 8;

/// 2026-12-25 12:34:56, in no time zone.
const DOS_TIME: u16 = 12 << 11 | 34 << 5 | (56 / 2);
const DOS_DATE: u16 = (2026 - 1980) << 9 | 12 << 5 | 25;

/// One entry, as its two headers and its data are to be written.
#[derive(Debug, Clone)]
pub struct Entry {
    pub name: Vec<u8>,
    /// In front of the data, if that name is to be another.
    pub local_name: Option<Vec<u8>>,
    pub flags: u16,
    pub local_flags: Option<u16>,
    pub local_method: Option<u16>,
    /// The checksum, the packed size and the size in front of the data, if those are
    /// to be others.
    pub local_numbers: Option<[u32; 3]>,
    pub method: u16,
    /// The host system, and the version in the lower byte.
    pub made_by: u16,
    pub external_attributes: u32,
    pub dos_time: u16,
    pub dos_date: u16,
    pub crc32: u32,
    /// Before compression.
    pub size: u32,
    /// As it stands in the file.
    pub data: Vec<u8>,
    pub extra: Vec<u8>,
    pub local_extra: Vec<u8>,
    pub comment: Vec<u8>,
    pub disk: u16,
    /// Of the data, in both headers, if that is to be another than it has.
    pub claimed_packed_size: Option<u32>,
    /// What the directory gives as the place of the entry's header.
    pub claimed_header: Option<u32>,
}

impl Entry {
    /// Stored, as a FAT system's tool writes it: no Unix mode.
    pub fn file(name: impl AsRef<[u8]>, data: impl AsRef<[u8]>) -> Self {
        let (name, data) = (name.as_ref().to_vec(), data.as_ref().to_vec());
        Self {
            name,
            local_name: None,
            flags: 0,
            local_flags: None,
            local_method: None,
            local_numbers: None,
            method: STORED,
            made_by: 20,
            external_attributes: 0,
            dos_time: DOS_TIME,
            dos_date: DOS_DATE,
            crc32: crc32(&data),
            size: data.len() as u32,
            data,
            extra: Vec::new(),
            local_extra: Vec::new(),
            comment: Vec::new(),
            disk: 0,
            claimed_packed_size: None,
            claimed_header: None,
        }
    }

    /// Made on Unix, with this mode, file type bits included.
    pub fn unix(self, mode: u32) -> Self {
        Self { made_by: 3 << 8 | 30, external_attributes: mode << 16, ..self }
    }

    pub fn flags(self, flags: u16) -> Self {
        Self { flags, ..self }
    }

    /// The same field in both headers.
    pub fn extra(mut self, id: u16, data: &[u8]) -> Self {
        self = self.central_extra(id, data);
        self.local_extra.extend(extra(id, data));
        self
    }

    pub fn central_extra(mut self, id: u16, data: &[u8]) -> Self {
        self.extra.extend(extra(id, data));
        self
    }

    /// In front of the data only: a header that takes long to look through.
    pub fn with_a_long_header(mut self, bytes: usize) -> Self {
        self.local_extra.extend(extra(0xcafe, &vec![0; bytes]));
        self
    }

    /// Info-ZIP's Unicode Path field, made for the name `made_for`.
    pub fn unicode_path(self, text: &str, made_for: &[u8]) -> Self {
        let field = [&[1], &crc32(made_for).to_le_bytes()[..], text.as_bytes()].concat();
        self.extra(0x7075, &field)
    }

    /// Compressed, in the one way that needs no compressor: a single block that
    /// deflate calls "stored" (RFC 1951, 3.2.4).
    pub fn deflated(mut self) -> Self {
        let len = u16::try_from(self.data.len()).expect("one block holds 65535 bytes");
        self.data = [&[1], &len.to_le_bytes()[..], &(!len).to_le_bytes(), &self.data].concat();
        self.method = DEFLATE;
        self
    }

    /// Compressed by someone else, whose output this is.
    pub fn deflated_as(self, data: &[u8]) -> Self {
        Self { data: data.to_vec(), method: DEFLATE, ..self }
    }

    fn packed_size(&self) -> u32 {
        self.claimed_packed_size.unwrap_or(self.data.len() as u32)
    }

    /// The signature, up to the crc, that both headers have in common.
    fn common(&self, flags: u16, method: u16) -> Vec<u8> {
        [20, flags, method, self.dos_time, self.dos_date].map(u16::to_le_bytes).concat()
    }

    fn header(&self) -> Vec<u8> {
        let name = self.local_name.as_ref().unwrap_or(&self.name);
        [
            b"PK\x03\x04".to_vec(),
            self.common(self.local_flags.unwrap_or(self.flags), self.local_method.unwrap_or(self.method)),
            self.local_numbers.unwrap_or([self.crc32, self.packed_size(), self.size]).map(u32::to_le_bytes).concat(),
            [name.len(), self.local_extra.len()].map(|len| (len as u16).to_le_bytes()).concat(),
            name.clone(),
            self.local_extra.clone(),
        ]
        .concat()
    }

    fn record(&self, header_at: u32, zip64: bool) -> Vec<u8> {
        let mut numbers = [self.size, self.packed_size(), self.claimed_header.unwrap_or(header_at)];
        let mut extras = self.extra.clone();
        if zip64 {
            extras.extend(extra(0x0001, &numbers.map(|number| u64::from(number).to_le_bytes()).concat()));
            numbers = [u32::MAX; 3];
        }
        let [size, packed, header] = numbers;
        [
            b"PK\x01\x02".to_vec(),
            self.made_by.to_le_bytes().to_vec(),
            self.common(self.flags, self.method),
            [self.crc32, packed, size].map(u32::to_le_bytes).concat(),
            [self.name.len(), extras.len(), self.comment.len()].map(|len| (len as u16).to_le_bytes()).concat(),
            [self.disk, 0].map(u16::to_le_bytes).concat(),
            [self.external_attributes, header].map(u32::to_le_bytes).concat(),
            self.name.clone(),
            extras,
            self.comment.clone(),
        ]
        .concat()
    }
}

/// An extra field: its id, its length, and what it holds.
fn extra(id: u16, data: &[u8]) -> Vec<u8> {
    [&id.to_le_bytes()[..], &(data.len() as u16).to_le_bytes(), data].concat()
}

/// What the record or records at the end are to state.
#[derive(Debug, Clone, Copy)]
pub struct End {
    pub disk: u16,
    pub entries: u64,
    pub directory_len: u64,
    pub directory_at: u64,
}

/// A whole zip.
#[derive(Debug, Clone)]
pub struct Zip {
    /// In front of the zip, which does not know of it: its offsets count from
    /// its own first header.
    pub before: Vec<u8>,
    pub entries: Vec<Entry>,
    /// The order of the directory, by index into `entries`, whose order is that
    /// of the data. An entry may be there twice, or not at all.
    pub directory: Vec<usize>,
    /// Every number that zip64 can hold is held by zip64.
    pub zip64: bool,
    pub comment: Vec<u8>,
    pub after: Vec<u8>,
    /// Changes what the end record states; given the truth.
    pub claim: fn(&mut End),
    /// Likewise for the zip64 end record.
    pub claim_zip64: fn(&mut End),
}

impl Zip {
    pub fn of(entries: impl Into<Vec<Entry>>) -> Self {
        let entries = entries.into();
        Self {
            before: Vec::new(),
            directory: (0..entries.len()).collect(),
            entries,
            zip64: false,
            comment: Vec::new(),
            after: Vec::new(),
            claim: |_| (),
            claim_zip64: |_| (),
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut body = Vec::new();
        let mut headers_at = Vec::new();
        for entry in &self.entries {
            headers_at.push(body.len() as u32);
            body.extend(entry.header());
            body.extend(&entry.data);
        }

        let directory_at = body.len() as u64;
        for index in &self.directory {
            body.extend(self.entries[*index].record(headers_at[*index], self.zip64));
        }
        let truth = End { disk: 0, entries: self.directory.len() as u64, directory_len: body.len() as u64 - directory_at, directory_at };

        let mut end = truth;
        (self.claim)(&mut end);
        if self.zip64 {
            let mut wide = truth;
            (self.claim_zip64)(&mut wide);
            let zip64_at = body.len() as u64;
            body.extend(b"PK\x06\x06");
            body.extend(44u64.to_le_bytes());
            body.extend([45u16, 45].map(u16::to_le_bytes).concat());
            body.extend([u32::from(wide.disk); 2].map(u32::to_le_bytes).concat());
            body.extend([wide.entries, wide.entries, wide.directory_len, wide.directory_at].map(u64::to_le_bytes).concat());
            body.extend(b"PK\x06\x07\0\0\0\0");
            body.extend(zip64_at.to_le_bytes());
            body.extend(1u32.to_le_bytes());
        }
        body.extend(end_record(&end, &self.comment));
        [&self.before[..], &body, &self.after].concat()
    }
}

/// The record a zip ends with. Numbers that do not fit have all bits set.
pub fn end_record(end: &End, comment: &[u8]) -> Vec<u8> {
    let entries = u16::try_from(end.entries).unwrap_or(u16::MAX);
    [
        b"PK\x05\x06".to_vec(),
        [end.disk, end.disk, entries, entries].map(u16::to_le_bytes).concat(),
        [end.directory_len, end.directory_at].map(|number| u32::try_from(number).unwrap_or(u32::MAX).to_le_bytes()).concat(),
        (comment.len() as u16).to_le_bytes().to_vec(),
        comment.to_vec(),
    ]
    .concat()
}

/// CRC-32 as zip has it, a bit at a time (APPNOTE.TXT 4.4.7).
pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, byte| (0..8).fold(crc ^ u32::from(*byte), |crc, _| if crc & 1 == 1 { crc >> 1 ^ 0xedb8_8320 } else { crc >> 1 }))
}
