//! What a listing is sealed with (0007 D5), computed in one place.
//!
//! A seal is only good if whoever checks it computes what its maker computed.
//! 0007 D5 fixes the function, FNV-1a 64, and what goes in; no ruling fixes in
//! which bytes a record's `(ordinal, check)` goes in, so they are written down
//! here once, and backends and the engine both call this.

use diogenes_archive_model::{ArchiveReported, EntryCheck, EntryChecksum, EntryNameUnits, EntryRecord};

/// `EntryCheck::stored_name_hash` (0007 D5): FNV-1a 64 over the stored name's
/// bytes, UTF-16LE for wide names. A backend that has only a decoded string
/// gives its UTF-8, as [`EntryNameUnits::Bytes`].
pub fn stored_name_hash(name: EntryNameUnits<'_>) -> u64 {
    let mut hash = Fnv1a64::new();
    match name {
        EntryNameUnits::Bytes(bytes) => hash.write(bytes),
        EntryNameUnits::Wide(units) => units.iter().for_each(|unit| hash.write(&unit.to_le_bytes())),
    }
    hash.finish()
}

/// `ArchiveListingSeal::entries` and `digest`, folded from records as they go
/// by, so that nobody keeps them (0007 D5; 0014 item 5).
///
/// The bytes, for each record: the ordinal and the name's hash, 8 each; then
/// size, checksum and data offset, each a byte saying `Reported` (0),
/// `NotStored` (1) or `NotReportedByBackend` (2), followed if reported by the
/// value. A checksum's value is a 0 and the CRC's 4 bytes, or a 1 and the
/// algorithm's name and the value, each after its length in 8. All integers are
/// little-endian.
#[derive(Debug, Clone)]
pub struct ArchiveListingDigest {
    entries: u64,
    hash: Fnv1a64,
}

impl ArchiveListingDigest {
    pub fn new() -> Self {
        Self { entries: 0, hash: Fnv1a64::new() }
    }

    /// Folds in the next record. In listing order: another order is another
    /// digest.
    pub fn add(&mut self, record: &EntryRecord) {
        let EntryCheck { stored_name_hash, size, checksum, data_offset } = &record.check;

        self.entries += 1;
        self.hash.write(&record.ordinal.to_le_bytes());
        self.hash.write(&stored_name_hash.to_le_bytes());
        self.reported(size, |hash, size| hash.write(&size.to_le_bytes()));
        self.reported(checksum, |hash, checksum| match checksum {
            EntryChecksum::Crc32(crc) => {
                hash.write(&[0]);
                hash.write(&crc.to_le_bytes());
            }
            EntryChecksum::Other { algorithm, value } => {
                hash.write(&[1]);
                for part in [algorithm.as_bytes(), value] {
                    hash.write(&(part.len() as u64).to_le_bytes());
                    hash.write(part);
                }
            }
        });
        self.reported(data_offset, |hash, offset| hash.write(&offset.to_le_bytes()));
    }

    /// How many records were added.
    pub fn entries(&self) -> u64 {
        self.entries
    }

    pub fn digest(&self) -> u64 {
        self.hash.finish()
    }

    fn reported<T>(&mut self, fact: &ArchiveReported<T>, value: impl FnOnce(&mut Fnv1a64, &T)) {
        match fact {
            ArchiveReported::Reported(reported) => {
                self.hash.write(&[0]);
                value(&mut self.hash, reported);
            }
            ArchiveReported::NotStored => self.hash.write(&[1]),
            ArchiveReported::NotReportedByBackend => self.hash.write(&[2]),
        }
    }
}

/// A listing of nothing.
impl Default for ArchiveListingDigest {
    fn default() -> Self {
        Self::new()
    }
}

/// FNV-1a, 64 bits. <http://www.isthe.com/chongo/tech/comp/fnv/>. Not
/// `DefaultHasher`, whose function may change with the compiler: two builds must
/// agree (0007 D5).
#[derive(Debug, Clone)]
pub(crate) struct Fnv1a64(u64);

impl Fnv1a64 {
    pub(crate) fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    pub(crate) fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    pub(crate) fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The published test vectors for "", "a" and "foobar".
    #[test]
    fn the_hash_is_fnv_1a() {
        for (text, expected) in [("", 0xcbf2_9ce4_8422_2325_u64), ("a", 0xaf63_dc4c_8601_ec8c), ("foobar", 0x8594_4171_f739_67e8)] {
            assert_eq!(stored_name_hash(EntryNameUnits::Bytes(text.as_bytes())), expected, "{text:?}");
        }
    }

    #[test]
    fn a_wide_name_is_hashed_as_utf_16le() {
        assert_eq!(stored_name_hash(EntryNameUnits::Wide(&[0x0061, 0xd800])), stored_name_hash(EntryNameUnits::Bytes(&[0x61, 0x00, 0x00, 0xd8])));
    }
}
