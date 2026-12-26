//! What a listing is sealed with (0007 D5), computed in one place.
//!
//! A seal is only good if whoever checks it computes what its maker computed.
//! 0007 D5 fixes the function, FNV-1a 64, and what goes in; no ruling fixes in
//! which bytes a record's `(ordinal, check)` goes in, so they are written down
//! here once, and backends and the engine both call this.

use diogenes_archive_model::{ArchiveReported, EntryCheck, EntryChecksum, EntryRecord};

/// `ArchiveListingSeal::entries` and `digest`, folded from records as they go
/// by, so that nobody keeps them (0007 D5; 0014 item 5).
///
/// The bytes, for each record: the ordinal and the name's hash, 8 each; then
/// size, checksum and entry offset, each a byte saying `Reported` (0),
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
        self.add_check(record.ordinal, &record.check);
    }

    /// All of a record that goes in.
    fn add_check(&mut self, ordinal: u64, check: &EntryCheck) {
        let EntryCheck { stored_name_hash, size, checksum, entry_offset } = check;

        self.entries += 1;
        self.hash.write(&ordinal.to_le_bytes());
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
        self.reported(entry_offset, |hash, offset| hash.write(&offset.to_le_bytes()));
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

    /// The bytes are this crate's own choice, so a change to them has to be
    /// noticed. The number was computed apart from this code, from the layout
    /// written above.
    #[test]
    fn the_digest_is_of_the_documented_bytes() {
        let check = |size, checksum, entry_offset| EntryCheck { stored_name_hash: 0x0102_0304_0506_0708, size, checksum, entry_offset };
        let mut digest = ArchiveListingDigest::new();
        digest.add_check(0, &check(ArchiveReported::Reported(5), ArchiveReported::Reported(EntryChecksum::Crc32(0xdead_beef)), ArchiveReported::NotStored));
        let other = EntryChecksum::Other { algorithm: "ab".to_owned(), value: vec![9, 8, 7] };
        digest.add_check(1, &check(ArchiveReported::NotReportedByBackend, ArchiveReported::Reported(other), ArchiveReported::Reported(258)));
        assert_eq!((digest.entries(), digest.digest()), (2, 0x1475_461a_add7_d1f2));
    }
}
