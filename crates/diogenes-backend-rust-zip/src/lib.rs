//! The `rust-zip` archive backend. One crate per backend or delegate, named by
//! its id in 0007 verbatim (0009 D4.3); 0007 D1 and D3 say what this one is
//! and what it must refuse.
//!
//! It is part of the floor: pure Rust, compiled in on every platform (0007 D1).
//! It opens, lists and reads; writing is roadmap package M5.A. It reads what is stored
//! or deflated and not encrypted. An entry that is neither is listed, and says so when
//! it is opened.
//!
//! # Why it reads the directory itself
//!
//! What a listing owes its reader is mostly what a zip library exists to hide:
//! every record, also two of one name (the `zip` crate keeps one per name, 0007
//! "What was checked"); names as bytes, with the flag and the extra fields that
//! say how to read them; the second name in front of each entry's data; and where
//! in the file the trouble is when there is some. All of it is in a few records
//! of fixed layout. Decompression, which is not, is a library's.
//!
//! # What it believes
//!
//! A zip says most things twice. The rules, each of which some other reader does
//! not share, which is why they are written down:
//!
//! - **The directory decides.** Entries, order, names, sizes and checksums are its;
//!   an ordinal is a place in it. An entry's own header gives the place of its
//!   data, and is compared with the directory by name, size, method and checksum. An
//!   entry without one is listed; the others are not worse for it.
//! - **It is opened and listed from the directory alone** (0037), and an entry is known by the
//!   place the directory gives it (`EntryCheck::entry_offset`). Own headers lie all over the
//!   file, and to read them all was most of what opening took: half a minute on a share. They
//!   are read when they are needed: of links, for their targets; of all entries, where the
//!   directory shows that some lie on top of each other (`sharing`); by `compare_own_headers`,
//!   when nobody waits any more; and each before its data, where it is compared again.
//! - **No session believes another.** What protects whoever reads is worked out by each, from
//!   the archive's bytes, and a job that is pinned to a listing is told nothing of what that found.
//! - **What comes out is what was listed, or an error.** An entry is decoded by the
//!   directory's method and sizes and held to its size and checksum, whatever its own
//!   header says. If that holds, it is what was promised. If not, the error has what both
//!   headers claim (0024 item 4; `contents`).
//! - **There must be one place where the directory can start** (0024 item 1). The
//!   records at the end say it up to six times, by place and by length. If all that
//!   leads anywhere leads to one place, that is the archive: it is opened, and each
//!   number that is false about it is an `EndRecordWrong`. Whoever believes that
//!   number sees the same files, or fewer, or none. If two places are led to, two
//!   programs show different files, and the archive is `Disputed`, which no more
//!   lenient candidate gets to see. `end` has the rule.
//! - **The reading that is preferred**, when someone asks for one: the last end
//!   record's before an earlier one's, zip64 before the old fields, the place before
//!   the length; the first of these that opens (0031 item 1.2). It is a rule and not a
//!   guess because a seal must be reproducible.
//! - **What is offered of a disputed archive was tried.** Each directory that is led to is
//!   read as if it were to be opened, at most four, and `ArchiveDispute::readings` has those
//!   that open. After a dispute was found, nothing is `Refused` (0031 item 2).
//! - **All or nothing.** Damage inside the directory refuses the archive, and says
//!   how many entries come before it: a part of a listing has no seal, and no job
//!   could use it (0014 item 5).
//! - **Data before the archive** is allowed and reported (`PrependedData`), whether
//!   the archive knows about it or not. So is data after it (`TrailingData`).
//! - **Nothing is allocated for a claim.** Memory grows with the records that were
//!   found, by 32 bytes for each, and for a moment by 56 more if some lie on top of each other;
//!   and by no number that the archive states.
//! - **Nothing is paid for twice.** Entries may share a header or a link's target,
//!   as they do when a tool keeps one copy of equal files. Once what they claim for
//!   themselves is together longer than the file, it is made to cost more than its
//!   size, and the archive is `Malformed` (`ZipUnsharedBytes`, 0022 item 1). If it is only the
//!   headers that claim it, and by the directory nothing is shared, two descriptions
//!   disagree: the archive opens, and the comparison stops there (0037 item 3.4).
//! - **Entries may share their data** (`EntriesShareData`), and together unpack to no more
//!   than a file of that length could without sharing: 1032 times its length. Those beyond
//!   that, in the directory's order, are listed and cannot be read (`sharing`).
//!
//! The layer `engine` is `ARCHITECTURE.md`'s assignment (G8); no ruling
//! states it.

mod contents;
mod end;
mod entry;
mod fields;
mod problem;
mod record;
mod self_test;
mod session;
mod sharing;
mod times;
mod window;

use diogenes_archive::{ArchiveBackend, ArchiveSession, ArchiveSource, BackendAttemptError, JobStageContext};
use diogenes_archive_model::{
    ArchiveContainer, ArchiveFeature, ArchiveFormat, ArchiveOpenOptions, BackendBuildIdentity, BackendCodeKind,
    BackendFormatOffer, BackendFormatSelfTest, BackendId, BackendPresence, BackendReadOffer, BackendRefusal, BackendSelfTestReport,
    BackendStoredNameOffer, EntryMetadataFacet, EntryMetadataSurface, EntryNameDeclaration, EntryNameDecodingBasis, EntryNameUnits,
    decode_entry_name,
};

use crate::session::ZipSession;

/// Lists and reads zip archives, in Rust alone.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustZipBackend;

impl RustZipBackend {
    fn backend_id() -> BackendId {
        BackendId("rust-zip".to_owned())
    }

    fn build() -> BackendBuildIdentity {
        BackendBuildIdentity { version: env!("CARGO_PKG_VERSION").to_owned(), loaded_from: None, codecs: Vec::new() }
    }
}

fn zip_format() -> ArchiveFormat {
    ArchiveFormat { container: ArchiveContainer::Zip, filters: Vec::new() }
}

fn zip_surface() -> EntryMetadataSurface {
    use EntryMetadataFacet as Facet;
    EntryMetadataSurface(vec![
        Facet::UnixMode,
        Facet::UnixOwner,
        Facet::Symlink,
        Facet::SpecialFile,
        Facet::AppleDouble,
        Facet::DosAttributes,
        Facet::ModifiedTime,
        Facet::CreatedTime,
        Facet::AccessedTime,
        Facet::SubSecondTime,
        Facet::Comment,
        Facet::Checksum,
    ])
}

impl ArchiveBackend for RustZipBackend {
    fn id(&self) -> BackendId {
        Self::backend_id()
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        let offer = BackendFormatOffer {
            format: zip_format(),
            list: true,
            read: BackendReadOffer::IndexedPossible,
            create: None,
            rewrite_carrying_over: false,
            encryption_read: Vec::new(),
            stored_names: BackendStoredNameOffer::Raw,
            name_encoding_override: true,
            reports: zip_surface(),
            stores: EntryMetadataSurface::default(),
        };
        Ok(BackendPresence { build: Self::build(), offers: vec![offer], code: BackendCodeKind::Rust })
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        // A listing under other names than were asked for would be sealed with
        // the wish it did not grant. Another candidate may know the encoding.
        if let Some(encoding) = &options.name_encoding {
            let (_, tried) = decode_entry_name(EntryNameUnits::Bytes(b""), &EntryNameDeclaration::default(), Some(encoding));
            if tried.basis != EntryNameDecodingBasis::UserOverride {
                return Err(BackendRefusal::Unsupported(ArchiveFeature::Other(format!("names in the encoding “{}”", encoding.0))).into());
            }
        }
        Ok(Box::new(ZipSession::open(source, options, cx)?))
    }

    /// Lists the archive that readers disagree on most plainly, and reads an entry by each
    /// method there is.
    fn self_test(&self, cx: &JobStageContext) -> BackendSelfTestReport {
        let failure = self_test::list_two_of_one_name(self, cx).and_then(|()| self_test::read_stored_and_deflated(self, cx)).err();
        if cx.checkpoint().is_err() {
            return BackendSelfTestReport::default();
        }
        BackendSelfTestReport { formats: vec![BackendFormatSelfTest { format: zip_format(), failure }] }
    }
}
