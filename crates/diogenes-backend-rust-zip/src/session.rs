//! An open zip: what was learnt by opening it, and listing it.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher as _, RandomState};
use std::io::Read;
use std::num::NonZeroU64;
use std::ops::ControlFlow;
use std::sync::Arc;

use diogenes_archive::{
    ArchiveEntryMismatch, ArchiveError, ArchiveIndexedReader, ArchiveListingDigest, ArchiveSecrets, ArchiveSequentialReader, ArchiveSession,
    ArchiveSource, ArchiveSourceReader, JobStageContext,
};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveAppleDoublePresence, ArchiveEncryptionExtent, ArchiveFeature, ArchiveListingSeal, ArchiveMethodUse,
    ArchiveModifiability, ArchiveOpenOptions, ArchiveReported, ArchiveSessionFacts, EntryCompanionRole, EntryCompressionMethod, EntryIndependence, EntryOwnHeaderDisagreement, EntryPath,
    EntryRecord, EntryRef, JobArchiveCentralDirectory, JobArchiveFingerprint, classify_entry_companion,
};

use crate::end::{ZipDirectoryPlace, find_directory};
use crate::entry::method_named;
use crate::problem::ZipProblem;
use crate::record::{ZipDirectoryRecord, ZipLocalHeader, extra_id, read_local_header, read_record};
use crate::window::{ArchiveWindow, CHUNK};
use crate::{RustZipBackend, zip_format, zip_surface};

#[derive(Debug)]
pub(crate) struct ZipSession {
    reader: Box<dyn ArchiveSourceReader>,
    learnt: Arc<ZipLearnt>,
}

/// What opening found out: shared between a session and its clones.
#[derive(Debug)]
struct ZipLearnt {
    archive: JobArchiveFingerprint,
    options: ArchiveOpenOptions,
    directory: ZipDirectoryPlace,
    entries: Vec<ZipIndexedEntry>,
    facts: ArchiveSessionFacts,
}

/// All that is kept of an entry, 24 bytes: where to read the rest. The directory
/// itself is not kept, since a listing reads it again in one pass, and one record
/// is one short read.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZipIndexedEntry {
    record_at: u64,
    /// `None`: where its own header should be, there is none.
    pub(crate) data_offset: Option<NonZeroU64>,
    pub(crate) local_header_says_more: bool,
    pub(crate) own_header_disagrees: EntryOwnHeaderDisagreement,
}

/// Enough for one header or record, with an ordinary name and extra fields.
const ONE_HEADER: usize = 512;

/// What a link's target may be long, at most. Linux's limit is 4096 bytes and
/// Windows' 32767 UTF-16 units.
const LONGEST_LINK_TARGET: u64 = 64 * 1024;

/// Where in the file a symlink says where it points.
#[derive(Debug, Clone, Copy)]
struct LinkTargetPlace {
    at: u64,
    len: usize,
}

impl LinkTargetPlace {
    /// `None` if the entry is no link, or if reading its data takes what is not here
    /// yet: decompressing, decrypting (roadmap package M2.E). Zip tools store so
    /// short a thing as it is.
    fn of(record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry) -> Option<Self> {
        let is_plain = record.method == 0 && !record.is_encrypted() && record.size == record.packed_size && record.size <= LONGEST_LINK_TARGET;
        let data_offset = entry.data_offset.filter(|_| record.is_symlink() && is_plain)?;
        Some(Self { at: data_offset.get(), len: record.size as usize })
    }
}

impl ZipSession {
    /// Reads the whole directory, and the header of every entry: how many of them
    /// disagree with it is a fact about the archive, and facts are known when it is
    /// open (0016 Deferred 1).
    pub(crate) fn open(source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Self, ZipProblem> {
        let mut reader = source.open_seekable().map_err(ArchiveError::from_read_error)?;
        let directory = find_directory(&mut *reader, source.len(), cx)?;

        let mut entries = Vec::new();
        let mut gathering = ZipFactsGathering::default();
        let mut window = ArchiveWindow::new(source.len());
        let mut local_headers = ZipLocalHeaders::new(source.len());
        let mut unshared = ZipUnsharedBytes { left: source.len() };
        let mut at = directory.offset;
        let mut ordinal = 0;
        while let Some(record) = read_record(&mut *reader, &mut window, &directory, at, ordinal, CHUNK)? {
            cx.checkpoint()?;
            let header_at = record.local_header.checked_add(directory.shift);
            let header = header_at.map(|at| local_headers.read(&mut *reader, at, &record)).transpose()?.flatten();
            let entry = ZipIndexedEntry {
                record_at: at,
                data_offset: header.map(|header| header.data_offset),
                local_header_says_more: header.is_some_and(|header| header.says_more),
                own_header_disagrees: header.map(|header| header.disagrees).unwrap_or_default(),
            };
            if let (Some(header), Some(header_at)) = (header, header_at) {
                unshared.take(header.data_offset.get() - header_at, ordinal, header_at)?;
            }
            if let Some(target) = LinkTargetPlace::of(&record, &entry) {
                unshared.take(target.len as u64, ordinal, target.at)?;
            }
            entries.push(entry);
            gathering.add(&record, entry.own_header_disagrees, header.and(header_at), options);
            at += record.len as u64;
            ordinal += 1;
        }
        if !directory.entries.agrees_with(ordinal) {
            return Err(ZipProblem::Malformed {
                what: format!(
                    "it is said to have {} entries, and its directory holds {ordinal}; readers that believe one or the other show different files",
                    directory.entries.claimed(),
                ),
                at: directory.offset,
            });
        }

        let archive = JobArchiveFingerprint {
            size: source.len(),
            modified: source.modified(),
            zip_central_directory: Some(JobArchiveCentralDirectory { offset: directory.offset, len: directory.len }),
        };
        let facts = gathering.finish(&directory);
        Ok(Self { reader, learnt: Arc::new(ZipLearnt { archive, options: options.clone(), directory, entries, facts }) })
    }
}

/// How many more bytes of the file entries may have to themselves, as headers and
/// as links' targets.
///
/// Nothing in a zip forbids that entries share them. So a record of 46 bytes can
/// cost a header of 128 KiB to look through, or a link's target of 64 KiB to report,
/// again and again the same one, and a small file as much time and memory as it
/// likes: the trick of <https://www.bamsoftware.com/hacks/zipbomb/>, which works on a
/// listing too. Entries that share nothing cannot need more than the file has. Nor
/// do those that share honestly, as when a tool keeps one copy of equal files:
/// a header is about as long as its record, which is in the file as well.
#[derive(Debug)]
struct ZipUnsharedBytes {
    left: u64,
}

impl ZipUnsharedBytes {
    fn take(&mut self, bytes: u64, ordinal: u64, at: u64) -> Result<(), ZipProblem> {
        let Some(left) = self.left.checked_sub(bytes) else {
            let what = format!(
                "its entries lie on top of each other: up to entry {ordinal}, their headers and the targets of links are together longer than the whole file, \
                 which is how a small file is made to unpack into a huge one"
            );
            return Err(ZipProblem::Malformed { what, at });
        };
        self.left = left;
        Ok(())
    }
}

/// The headers in front of entries' data, one per entry and spread over the
/// whole file.
#[derive(Debug)]
struct ZipLocalHeaders {
    window: ArchiveWindow,
    previous_at: u64,
    /// The most that is read before reading ahead has shown to be of no use: twice
    /// the file. The directory says where to read next, and in an order made for
    /// it, every 256 KiB read ahead would serve one entry.
    worthwhile: u64,
}

impl ZipLocalHeaders {
    fn new(archive_len: u64) -> Self {
        Self { window: ArchiveWindow::new(archive_len), previous_at: 0, worthwhile: archive_len.saturating_mul(2) }
    }

    /// Among small entries one read serves many; among large ones, reading on
    /// would be reading data that nobody asked for.
    fn read(&mut self, reader: &mut dyn ArchiveSourceReader, at: u64, record: &ZipDirectoryRecord<'_>) -> Result<Option<ZipLocalHeader>, ArchiveError> {
        let is_near = at.checked_sub(self.previous_at).is_some_and(|gap| gap < 32 * 1024);
        self.previous_at = at;
        let ahead = if is_near && self.window.fetched() < self.worthwhile { 256 * 1024 } else { ONE_HEADER };
        read_local_header(reader, &mut self.window, at, record, ahead)
    }
}

/// Numbers and not entries: every entry may be one of them (0024 item 2).
#[derive(Debug, Clone, Copy, Default)]
struct ZipDisagreementCount {
    name: u64,
    size: u64,
    method: u64,
    checksum: u64,
}

impl ZipDisagreementCount {
    fn add(&mut self, entry: EntryOwnHeaderDisagreement) {
        self.name += u64::from(entry.name);
        self.size += u64::from(entry.size);
        self.method += u64::from(entry.method);
        self.checksum += u64::from(entry.checksum);
    }
}

/// [`ArchiveSessionFacts`], from records as they go by.
#[derive(Debug, Default)]
struct ZipFactsGathering {
    /// Hashed with a key of this run's, so that an archive cannot be made to
    /// have two names of one hash. Eight bytes each instead of the name.
    names: Vec<u64>,
    hasher: RandomState,
    methods: BTreeMap<u16, u64>,
    any_encrypted: bool,
    own_headers_disagree: ZipDisagreementCount,
    first_header_at: Option<u64>,
    any_without_header: bool,
    apple_double: Option<ArchiveAppleDoublePresence>,
}

impl ZipFactsGathering {
    fn add(&mut self, record: &ZipDirectoryRecord<'_>, disagrees: EntryOwnHeaderDisagreement, header_at: Option<u64>, options: &ArchiveOpenOptions) {
        self.names.push(self.hasher.hash_one(record.name));
        *self.methods.entry(record.method_number()).or_default() += 1;
        self.any_encrypted |= record.is_encrypted();
        self.own_headers_disagree.add(disagrees);
        self.any_without_header |= header_at.is_none();
        self.first_header_at = self.first_header_at.into_iter().chain(header_at).min();

        // Decoding a million names to find that none is one costs more than the
        // rest of this function. All encodings here keep ASCII.
        let could_be_companion = record.name.starts_with(b"__MACOSX/")
            || record.name.windows(2).any(|pair| pair == b"._")
            || record.extra.get(extra_id::UNICODE_PATH).is_some();
        if could_be_companion {
            self.apple_double = match (classify_entry_companion(&record.path(options)), self.apple_double) {
                (EntryCompanionRole::AppleDoubleSequestered, _) => Some(ArchiveAppleDoublePresence::Sequestered),
                (EntryCompanionRole::AppleDoubleInline, None) => Some(ArchiveAppleDoublePresence::Inline),
                (_, already) => already,
            };
        }
    }

    fn finish(mut self, directory: &ZipDirectoryPlace) -> ArchiveSessionFacts {
        self.names.sort_unstable();
        let duplicates: usize = self.names.chunk_by(|a, b| a == b).map(<[_]>::len).filter(|same| *same > 1).sum();
        // Without entries the archive starts with its directory. If a header is
        // not where it should be, there is no telling which is the first; that
        // the offsets are off is still known.
        let starts_at = match self.first_header_at {
            _ if self.any_without_header => directory.shift,
            Some(first) => first,
            None => directory.offset,
        };

        let mut anomalies = Vec::new();
        if duplicates > 0 {
            anomalies.push(ArchiveAnomaly::DuplicateNames { count: duplicates as u64 });
        }
        if starts_at > 0 {
            anomalies.push(ArchiveAnomaly::PrependedData { bytes: starts_at });
        }
        let ZipDisagreementCount { name, size, method, checksum } = self.own_headers_disagree;
        if name + size + method + checksum > 0 {
            anomalies.push(ArchiveAnomaly::OwnHeadersDisagree { name, size, method, checksum });
        }

        // Two numbers can have one name (Zstandard's). An archive can use all 65536,
        // so where a method is has to be looked up and not looked for.
        let mut methods: Vec<ArchiveMethodUse> = Vec::new();
        let mut known: HashMap<EntryCompressionMethod, usize> = HashMap::new();
        for (number, entries) in self.methods {
            let method = method_named(number);
            let place = *known.entry(method.clone()).or_insert(methods.len());
            match methods.get_mut(place) {
                Some(known) => known.entries += entries,
                // Roadmap package M2.E reads the first.
                None => methods.push(ArchiveMethodUse { method, entries, readable_here: false }),
            }
        }

        ArchiveSessionFacts {
            format: zip_format(),
            independence: EntryIndependence::Independent,
            // Roadmap package M5.A.
            modifiability: ArchiveModifiability::None { because: "this version can list zip archives and not change them yet".to_owned() },
            encryption: ArchiveReported::Reported(match self.any_encrypted {
                true => ArchiveEncryptionExtent::SomeEntries,
                false => ArchiveEncryptionExtent::NoEntries,
            }),
            methods,
            anomalies,
            apple_double: self.apple_double.unwrap_or(ArchiveAppleDoublePresence::None),
            reports: zip_surface(),
            compares_descriptions: true,
        }
    }
}

impl ZipLearnt {
    /// Entry `ordinal`, read again from the directory. `ahead` as in
    /// [`ArchiveWindow::get`].
    fn read_entry(
        &self,
        reader: &mut dyn ArchiveSourceReader,
        window: &mut ArchiveWindow,
        ordinal: u64,
        entry: &ZipIndexedEntry,
        ahead: usize,
    ) -> Result<EntryRecord, ArchiveError> {
        let Some(record) = read_record(reader, window, &self.directory, entry.record_at, ordinal, ahead)? else {
            return Err(ArchiveError::Damaged { what: format!("entry {ordinal} is gone from its directory: the file has changed since it was opened") });
        };
        let link_target = self.link_target(reader, &record, entry)?;
        Ok(record.entry(ordinal, entry, link_target, &self.options))
    }

    /// Where a symlink points, which is its data. `None` if that cannot be read
    /// ([`LinkTargetPlace`]), or is not what its checksum is of.
    fn link_target(&self, reader: &mut dyn ArchiveSourceReader, record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry) -> Result<Option<EntryPath>, ArchiveError> {
        let Some(LinkTargetPlace { at, len }) = LinkTargetPlace::of(record, entry) else { return Ok(None) };
        let mut data = ArchiveWindow::new(self.archive.size);
        let target = data.get(reader, at, len, 0)?;
        Ok(target.filter(|target| crc32fast::hash(target) == record.crc32).map(|target| record.path_in_data(target, &self.options)))
    }
}

/// Until roadmap package M2.E. The offer says so as well, so a chain does not
/// come here (0007 D2).
fn reading_is_not_here_yet() -> ArchiveError {
    ArchiveError::Unsupported(ArchiveFeature::Other("reading the contents of entries, which is not written yet".to_owned()))
}

impl ArchiveSession for ZipSession {
    fn facts(&self) -> &ArchiveSessionFacts {
        &self.learnt.facts
    }

    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListingSeal, ArchiveError> {
        let Self { reader, learnt } = self;
        let mut window = ArchiveWindow::new(learnt.archive.size);
        let mut digest = ArchiveListingDigest::new();
        for (ordinal, entry) in (0..).zip(&learnt.entries) {
            cx.checkpoint()?;
            let record = learnt.read_entry(&mut **reader, &mut window, ordinal, entry, CHUNK)?;
            digest.add(&record);
            if sink(record).is_break() {
                return Err(ArchiveError::ListingStopped);
            }
        }

        Ok(ArchiveListingSeal {
            backend: RustZipBackend::backend_id(),
            build: RustZipBackend::build(),
            options: learnt.options.clone(),
            archive: learnt.archive.clone(),
            entries: digest.entries(),
            digest: digest.digest(),
        })
    }

    /// Always `Some`, for [`record`](ArchiveIndexedReader::record).
    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
        Some(self)
    }

    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
        let reader = self.reader.reopen().map_err(ArchiveError::from_read_error)?;
        Ok(Box::new(Self { reader, learnt: self.learnt.clone() }))
    }

    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
        Err(reading_is_not_here_yet())
    }
}

impl ArchiveIndexedReader for ZipSession {
    fn record(&mut self, wanted: &EntryRef) -> Result<EntryRecord, ArchiveError> {
        let mismatch = |found| ArchiveError::EntryDoesNotMatch(Box::new(ArchiveEntryMismatch { wanted: wanted.clone(), found }));
        let learnt = &*self.learnt;
        let Some(entry) = usize::try_from(wanted.ordinal).ok().and_then(|index| learnt.entries.get(index)) else {
            return Err(mismatch(None));
        };
        let record = learnt.read_entry(&mut *self.reader, &mut ArchiveWindow::new(learnt.archive.size), wanted.ordinal, entry, ONE_HEADER)?;
        if record.check != wanted.check {
            return Err(mismatch(Some(record.check)));
        }
        Ok(record)
    }

    fn open_entry(&mut self, wanted: &EntryRef, _secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, ArchiveError> {
        self.record(wanted)?;
        Err(reading_is_not_here_yet())
    }
}
