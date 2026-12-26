//! An open zip: what was learnt by opening it, listing it, and reading its entries.

use std::borrow::BorrowMut;
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher as _, RandomState};
use std::io::{self, Read};
use std::ops::ControlFlow;
use std::sync::Arc;

use diogenes_archive::{
    ArchiveEntryMismatch, ArchiveError, ArchiveIndexedReader, ArchiveListingDigest, ArchiveSecrets, ArchiveSequentialReader, ArchiveSession,
    ArchiveSource, ArchiveSourceReader, JobStageContext, OwnHeaderComparison,
};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveEncryptionExtent, ArchiveListing, ArchiveListingSeal,
    ArchiveMethodUse, ArchiveModifiability, ArchiveOpenOptions, ArchiveReported, ArchiveSessionFacts, EntryCompanionRole, EntryCompressionMethod,
    EntryDisagreementCounts, EntryIndependence, EntryKind,
    EntryOwnHeaderDisagreement, EntryRecord, EntryRef, JobArchiveFingerprint, classify_entry_companion,
};

use crate::contents::{ZipDecoder, ZipEntryContents, ZipPackedData, ZipReadableMethod};
use crate::end::{ZipDirectoryPlace, ZipFoundDirectory, find_directory};
use crate::entry::method_named;
use crate::problem::ZipProblem;
use crate::record::{LOCAL_SIGNATURE, ZipDirectoryRecord, ZipLocalHeader, extra_id, read_local_header, read_record};
use crate::sharing::{ZipDataOrder, ZipStretches};
use crate::window::{ArchiveWindow, CHUNK};
use crate::{RustZipBackend, zip_format, zip_surface};

#[derive(Debug)]
pub(crate) struct ZipSession {
    file: ZipOpenFile,
    learnt: Arc<ZipLearnt>,
}

/// What a session has for itself: a place in the file, and what it takes to decode.
#[derive(Debug)]
struct ZipOpenFile {
    reader: Box<dyn ArchiveSourceReader>,
    decoder: ZipDecoder,
    own_headers_met: (u64, EntryDisagreementCounts),
    /// The one the archive was opened with, for whoever reads from it later.
    cx: JobStageContext,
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
    /// Where the directory says that its own header is; `u64::MAX` if that is beyond any
    /// number.
    header_at: u64,
    /// It shares its data, and is one too many of those that do (`sharing`).
    pub(crate) is_beyond_the_shared_bound: bool,
}

impl ZipIndexedEntry {
    pub(crate) fn record_at(&self) -> u64 {
        self.record_at
    }

    /// Where the directory says that its own header is, any shift applied. `None` if there can
    /// be no such place.
    pub(crate) fn header_at(&self) -> Option<u64> {
        (self.header_at != u64::MAX).then_some(self.header_at)
    }
}

const _: () = assert!(size_of::<ZipIndexedEntry>() == 24, "there is one for each of a million entries");

/// Enough for one header or record, with an ordinary name and extra fields.
const ONE_HEADER: usize = 512;

/// What a link's target may be long, at most. Linux's limit is 4096 bytes and
/// Windows' 32767 UTF-16 units.
const LONGEST_LINK_TARGET: u64 = 64 * 1024;

/// Whether `record` is a symlink whose data may say where it points. If not, that is not to be
/// found out: it is encrypted or damaged, or no target.
///
/// A listing reads the data, and reports it. So what comes of compressed data is held to a
/// few times what it took to write it down, or a megabyte of links could be listed with
/// a gigabyte of targets. No path packs that well.
fn has_a_link_target(record: &ZipDirectoryRecord<'_>) -> bool {
    record.is_symlink()
        && record.size.max(record.packed_size) <= LONGEST_LINK_TARGET
        && match ZipReadableMethod::numbered(record.method) {
            None => false,
            Some(ZipReadableMethod::Stored) => record.size == record.packed_size,
            Some(ZipReadableMethod::Deflate) => record.size <= 4 * (record.packed_size + record.len as u64),
        }
}

impl ZipSession {
    pub(crate) fn open(source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Self, ZipProblem> {
        let mut reader = source.open_seekable().map_err(ArchiveError::from_read_error)?;
        let mut found = find_directory(&mut *reader, source.len(), options, cx)?;
        let directory = found.place;
        let index = match found.index.take() {
            Some(index) => index,
            None => read_index(&mut *reader, source.len(), &directory, options, cx)?,
        };
        let count = index.entries.len() as u64;
        found.check_choice(options.reading, count)?;

        let archive = JobArchiveFingerprint {
            size: source.len(),
            modified: source.modified(),
            zip_central_directory: Some(directory.into()),
        };
        let facts = index.gathering.finish(&found, count);
        let file = ZipOpenFile { reader, decoder: ZipDecoder::default(), own_headers_met: Default::default(), cx: cx.clone() };
        Ok(Self { file, learnt: Arc::new(ZipLearnt { archive, options: options.clone(), directory, entries: index.entries, facts }) })
    }
}

/// What reading a whole directory gives: all it takes to open it.
#[derive(Debug)]
pub(crate) struct ZipIndex {
    pub(crate) entries: Vec<ZipIndexedEntry>,
    gathering: ZipFactsGathering,
}

/// Reads the whole directory, and of the entries' own headers no more than it takes: those of
/// links, whose records say where they point; and all of them only if entries lie on top of each
/// other by what the directory says (0037 item 2). Whether what the others say agrees with it is
/// found out when nobody waits any more, or when their data is wanted.
///
/// To try whether a directory can be opened and to open it are this one thing, so that
/// what was offered of a disputed archive is what opens (0031 item 1). Every session does it for
/// itself: which entries it refuses rests on the archive's bytes and on nothing that an earlier
/// job has found.
pub(crate) fn read_index(
    reader: &mut dyn ArchiveSourceReader,
    archive_len: u64,
    directory: &ZipDirectoryPlace,
    options: &ArchiveOpenOptions,
    cx: &JobStageContext,
) -> Result<ZipIndex, ZipProblem> {
    let mut entries = Vec::new();
    let mut gathering = ZipFactsGathering::default();
    let mut window = ArchiveWindow::new(archive_len);
    let mut stretches = ZipStretches::new(archive_len);
    let mut links = ZipLocalHeaders::new(archive_len);
    let mut unshared = ZipUnsharedBytes { left: archive_len };
    let mut at = directory.offset;
    let mut ordinal = 0;
    while let Some(record) = read_record(reader, &mut window, directory, at, ordinal, CHUNK)? {
        cx.checkpoint()?;
        let header_at = record.local_header.checked_add(directory.shift);
        let entry = ZipIndexedEntry { record_at: at, header_at: header_at.unwrap_or(u64::MAX), is_beyond_the_shared_bound: false };
        stretches.add(&record, &entry);
        if has_a_link_target(&record)
            && let Some(header_at) = entry.header_at()
            && let Some(header) = links.read(reader, header_at, &record)?
        {
            unshared.take(header.data_offset.get() - header_at, ordinal, header_at)?;
            unshared.take(record.packed_size, ordinal, header.data_offset.get())?;
        }
        entries.push(entry);
        gathering.add(&record, header_at, options);
        at += record.len as u64;
        ordinal += 1;
    }
    if stretches.overlap(&entries, directory, reader, cx)? {
        gathering.sharing_data = look_at_every_header(reader, archive_len, directory, &mut entries, cx)?;
    }
    gathering.has_a_header_first = match gathering.first_header_at {
        Some(first) => ArchiveWindow::new(archive_len).get(reader, first, LOCAL_SIGNATURE.len(), 0)?.is_some_and(|bytes| bytes == LOCAL_SIGNATURE),
        None => false,
    };
    Ok(ZipIndex { entries, gathering })
}

/// Of an archive whose entries lie on top of each other: reads the header of each, refuses the
/// archive if they and the targets of links are more than the file, and marks the entries that are
/// beyond the bound for data that is shared. How many share.
fn look_at_every_header(
    reader: &mut dyn ArchiveSourceReader,
    archive_len: u64,
    directory: &ZipDirectoryPlace,
    entries: &mut [ZipIndexedEntry],
    cx: &JobStageContext,
) -> Result<u64, ZipProblem> {
    let mut window = ArchiveWindow::new(archive_len);
    let mut local_headers = ZipLocalHeaders::new(archive_len);
    let mut data_order = ZipDataOrder::new(archive_len);
    let mut unshared = ZipUnsharedBytes { left: archive_len };
    for (ordinal, entry) in (0..).zip(entries.iter()) {
        cx.checkpoint()?;
        let Some(record) = read_record(reader, &mut window, directory, entry.record_at, ordinal, CHUNK)? else { break };
        let header = match entry.header_at() {
            Some(at) => local_headers.read(reader, at, &record)?.map(|header| (at, header)),
            None => None,
        };
        if let Some((header_at, header)) = header {
            unshared.take(header.data_offset.get() - header_at, ordinal, header_at)?;
            if has_a_link_target(&record) {
                unshared.take(record.packed_size, ordinal, header.data_offset.get())?;
            }
        }
        data_order.add(&record, header.map(|(_, header)| header.data_offset));
    }
    data_order.find_shared(entries, directory, reader, cx)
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

/// Those of the headers in front of entries' data that are wanted, spread over the whole
/// file.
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

/// [`ArchiveSessionFacts`], from records as they go by.
#[derive(Debug, Default)]
struct ZipFactsGathering {
    /// Hashed with a key of this run's, so that an archive cannot be made to
    /// have two names of one hash. Eight bytes each instead of the name.
    names: Vec<u64>,
    hasher: RandomState,
    methods: BTreeMap<u16, u64>,
    any_encrypted: bool,
    sharing_data: u64,
    /// Where the directory says that the entry begins that lies first.
    first_header_at: Option<u64>,
    /// Whether one does.
    has_a_header_first: bool,
    apple_double: Option<ArchiveAppleDoublePresence>,
}

impl ZipFactsGathering {
    fn add(&mut self, record: &ZipDirectoryRecord<'_>, header_at: Option<u64>, options: &ArchiveOpenOptions) {
        self.names.push(self.hasher.hash_one(record.name));
        *self.methods.entry(record.method_number()).or_default() += 1;
        self.any_encrypted |= record.is_encrypted();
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

    fn finish(mut self, found: &ZipFoundDirectory, entries: u64) -> ArchiveSessionFacts {
        let directory = &found.place;
        self.names.sort_unstable();
        let duplicates: usize = self.names.chunk_by(|a, b| a == b).map(<[_]>::len).filter(|same| *same > 1).sum();
        // Without entries the archive starts with its directory. If no header is where the
        // first should be, there is no telling where it starts; that the offsets are off is still
        // known.
        let starts_at = match self.first_header_at {
            Some(first) if self.has_a_header_first => first,
            Some(_) => directory.shift,
            None => directory.offset,
        };

        let mut anomalies = found.anomalies(entries);
        if starts_at > 0 {
            anomalies.push(ArchiveAnomaly::PrependedData { bytes: starts_at });
        }
        if found.trailing() > 0 {
            anomalies.push(ArchiveAnomaly::TrailingData { bytes: found.trailing() });
        }
        let mut of_entries = Vec::new();
        if duplicates > 0 {
            of_entries.push(ArchiveAnomaly::DuplicateNames { count: duplicates as u64 });
        }
        if self.sharing_data > 0 {
            of_entries.push(ArchiveAnomaly::EntriesShareData { entries: self.sharing_data });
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
                None => methods.push(ArchiveMethodUse { method, entries, readable_here: ZipReadableMethod::numbered(number).is_some() }),
            }
        }

        ArchiveSessionFacts {
            format: zip_format(),
            independence: EntryIndependence::Independent,
            // Roadmap package M5.A.
            modifiability: ArchiveModifiability::None { because: "this version can read zip archives and not change them yet".to_owned() },
            encryption: ArchiveReported::Reported(match self.any_encrypted {
                true => ArchiveEncryptionExtent::SomeEntries,
                false => ArchiveEncryptionExtent::NoEntries,
            }),
            reports: zip_surface(),
            compares_descriptions: true,
            anomalies,
            contents: ArchiveContentsFacts::Known(ArchiveContentsFindings {
                methods,
                apple_double: self.apple_double.unwrap_or(ArchiveAppleDoublePresence::None),
                anomalies: of_entries,
            }),
        }
    }
}

impl ZipLearnt {
    fn indexed(&self, ordinal: u64) -> Option<&ZipIndexedEntry> {
        self.entries.get(usize::try_from(ordinal).ok()?)
    }

    /// The record of entry `ordinal`, read again from the directory. `ahead` as in
    /// [`ArchiveWindow::get`].
    fn read_record<'w>(
        &self,
        reader: &mut dyn ArchiveSourceReader,
        window: &'w mut ArchiveWindow,
        ordinal: u64,
        entry: &ZipIndexedEntry,
        ahead: usize,
    ) -> Result<ZipDirectoryRecord<'w>, ArchiveError> {
        read_record(reader, window, &self.directory, entry.record_at, ordinal, ahead)?
            .ok_or_else(|| ArchiveError::Damaged { what: format!("entry {ordinal} is gone from its directory: the file has changed since it was opened") })
    }

    /// What is reported of it. `links`: for the own headers of links, which say where their
    /// targets are.
    fn entry_of(&self, file: &mut ZipOpenFile, links: &mut ZipLocalHeaders, record: &ZipDirectoryRecord<'_>, ordinal: u64, entry: &ZipIndexedEntry) -> Result<EntryRecord, ArchiveError> {
        let link_target = match entry.header_at().filter(|_| has_a_link_target(record)) {
            Some(at) => match links.read(&mut *file.reader, at, record)?.map(|header| ZipPackedData::readable(record)?.at(Some(&header), entry, "")) {
                Some(Ok(data)) => file.read_link_target(data)?.map(|target| record.path_in_data(&target, &self.options)),
                Some(Err(_)) | None => None,
            },
            None => None,
        };
        Ok(record.entry(ordinal, entry, link_target, &self.options))
    }

    /// Its data, from the start. `listed` is what [`entry_of`](Self::entry_of) says of it.
    ///
    /// Its own header says where that begins, and is compared with the directory here and now,
    /// whatever a listing has found: nobody has told this session, and the file may be another.
    fn contents_of(&self, file: &mut ZipOpenFile, record: &ZipDirectoryRecord<'_>, entry: &ZipIndexedEntry, listed: &EntryRecord) -> Result<ZipEntryContents, ArchiveError> {
        let name = &listed.metadata.path.decoded;
        let is_link = match &listed.metadata.kind {
            ArchiveReported::Reported(EntryKind::File) => false,
            ArchiveReported::Reported(_) => return Ok(ZipEntryContents::Nothing),
            // A link whose target could not be told. Its data is no file's: whoever took it
            // for one would make a file with a path in it.
            ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => true,
        };

        let readable = ZipPackedData::readable(record)?;
        let own_header = match entry.header_at() {
            Some(at) => read_local_header(&mut *file.reader, &mut ArchiveWindow::new(self.archive.size), at, record, ONE_HEADER)?,
            None => None,
        };
        let disagrees = disagreement(own_header.as_ref());
        file.own_headers_met.0 += 1;
        file.own_headers_met.1.add(disagrees);
        let data = readable.at(own_header.as_ref(), entry, name)?;
        if is_link {
            return Err(ArchiveError::Damaged { what: format!("“{name}” is a link, and its data does not say where to") });
        }
        // In case the data is not what was listed.
        let claims = own_header.filter(|_| disagrees.size || disagrees.method || disagrees.checksum).map(|header| header.claims());
        file.decoder.begin(&mut *file.reader, data, name.clone(), claims)
    }
}

/// `None`: there is no header where the directory says.
fn disagreement(own_header: Option<&ZipLocalHeader>) -> EntryOwnHeaderDisagreement {
    own_header.map_or(EntryOwnHeaderDisagreement { absent: true, ..Default::default() }, |header| header.disagrees)
}

impl ZipOpenFile {
    /// `None` if it is damaged, or is not what its checksum is of.
    fn read_link_target(&mut self, data: ZipPackedData) -> Result<Option<Vec<u8>>, ArchiveError> {
        let mut contents = self.decoder.begin(&mut *self.reader, data, String::new(), None)?;
        let mut target = Vec::new();
        match (ZipContentsReader { file: self, contents: &mut contents }).read_to_end(&mut target).map_err(ArchiveError::from_read_error) {
            Ok(_) => Ok(Some(target)),
            Err(ArchiveError::Damaged { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// One entry's data, for as long as nothing else is asked of the session.
#[derive(Debug)]
struct ZipContentsReader<'f, C> {
    file: &'f mut ZipOpenFile,
    contents: C,
}

impl<C: BorrowMut<ZipEntryContents>> Read for ZipContentsReader<'_, C> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let ZipOpenFile { reader, decoder, cx, own_headers_met: _ } = &mut *self.file;
        self.contents.borrow_mut().read_from(&mut **reader, decoder, buffer, cx)
    }
}

impl ArchiveSession for ZipSession {
    fn facts(&self) -> &ArchiveSessionFacts {
        &self.learnt.facts
    }

    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError> {
        let Self { file, learnt } = self;
        let mut window = ArchiveWindow::new(learnt.archive.size);
        let mut links = ZipLocalHeaders::new(learnt.archive.size);
        let mut digest = ArchiveListingDigest::new();
        for (ordinal, entry) in (0..).zip(&learnt.entries) {
            cx.checkpoint()?;
            let record = learnt.read_record(&mut *file.reader, &mut window, ordinal, entry, CHUNK)?;
            let record = learnt.entry_of(file, &mut links, &record, ordinal, entry)?;
            digest.add(&record);
            if sink(record).is_break() {
                return Err(ArchiveError::ListingStopped);
            }
        }

        let seal = ArchiveListingSeal {
            backend: RustZipBackend::backend_id(),
            build: RustZipBackend::build(),
            options: learnt.options.clone(),
            archive: learnt.archive.clone(),
            entries: digest.entries(),
            digest: digest.digest(),
        };
        let findings = learnt.facts.contents.known().expect("a directory says it, and it is read when a zip is opened").clone();
        Ok(ArchiveListing { seal, findings })
    }

    fn compare_own_headers(
        &mut self,
        sink: &mut dyn FnMut(u64, EntryOwnHeaderDisagreement) -> ControlFlow<()>,
        cx: &JobStageContext,
    ) -> Result<OwnHeaderComparison, ArchiveError> {
        let Self { file, learnt } = self;
        let mut window = ArchiveWindow::new(learnt.archive.size);
        let mut local_headers = ZipLocalHeaders::new(learnt.archive.size);
        // What 0022 item 1 bounds, for whoever reads them all: no more than the file has, once.
        let mut left = learnt.archive.size;
        for (ordinal, entry) in (0..).zip(&learnt.entries) {
            cx.checkpoint()?;
            let record = learnt.read_record(&mut *file.reader, &mut window, ordinal, entry, CHUNK)?;
            let own_header = match entry.header_at() {
                Some(at) => local_headers.read(&mut *file.reader, at, &record)?.map(|header| (header.data_offset.get() - at, header)),
                None => None,
            };
            if sink(ordinal, disagreement(own_header.as_ref().map(|(_, header)| header))).is_break() {
                return Err(ArchiveError::ListingStopped);
            }
            match left.checked_sub(own_header.map_or(0, |(len, _)| len)) {
                Some(rest) => left = rest,
                None => return Ok(OwnHeaderComparison::LongerThanTheFile),
            }
        }
        Ok(OwnHeaderComparison::Finished)
    }

    /// Always `Some`: a zip has an index, or it did not open.
    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
        Some(self)
    }

    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
        let reader = self.file.reader.reopen().map_err(ArchiveError::from_read_error)?;
        let file = ZipOpenFile { reader, decoder: ZipDecoder::default(), own_headers_met: Default::default(), cx: self.file.cx.clone() };
        Ok(Box::new(Self { file, learnt: self.learnt.clone() }))
    }

    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
        let Self { file, learnt } = *self;
        let (window, links) = (ArchiveWindow::new(learnt.archive.size), ZipLocalHeaders::new(learnt.archive.size));
        Ok(Box::new(ZipSequentialReader { file, learnt, window, links, next: 0, contents: ZipEntryContents::Nothing }))
    }
}

impl ZipSession {
    /// The entry that `wanted` is, and `then` with its record as it stands in the
    /// directory.
    fn verified<T>(
        &mut self,
        wanted: &EntryRef,
        then: impl FnOnce(&ZipLearnt, &mut ZipOpenFile, &ZipDirectoryRecord<'_>, &ZipIndexedEntry, EntryRecord) -> Result<T, ArchiveError>,
    ) -> Result<T, ArchiveError> {
        let Self { file, learnt } = self;
        let mismatch = |found| ArchiveError::EntryDoesNotMatch(Box::new(ArchiveEntryMismatch { wanted: wanted.clone(), found }));
        let entry = learnt.indexed(wanted.ordinal).ok_or_else(|| mismatch(None))?;
        let mut window = ArchiveWindow::new(learnt.archive.size);
        let record = learnt.read_record(&mut *file.reader, &mut window, wanted.ordinal, entry, ONE_HEADER)?;
        let listed = learnt.entry_of(file, &mut ZipLocalHeaders::new(learnt.archive.size), &record, wanted.ordinal, entry)?;
        if listed.check != wanted.check {
            return Err(mismatch(Some(listed.check)));
        }
        then(learnt, file, &record, entry, listed)
    }
}

impl ArchiveIndexedReader for ZipSession {
    fn record(&mut self, wanted: &EntryRef) -> Result<EntryRecord, ArchiveError> {
        self.verified(wanted, |_, _, _, _, listed| Ok(listed))
    }

    /// The secrets are of no use yet: what is encrypted is `Unsupported`, as the offer
    /// says.
    fn open_entry(&mut self, wanted: &EntryRef, _secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, ArchiveError> {
        let contents = self.verified(wanted, |learnt, file, record, entry, listed| learnt.contents_of(file, record, entry, &listed))?;
        Ok(Box::new(ZipContentsReader { file: &mut self.file, contents }))
    }

    fn own_headers_met(&self) -> (u64, EntryDisagreementCounts) {
        self.file.own_headers_met
    }
}

/// The entries in the directory's order, which is the order they are listed in. Their
/// data may lie in another.
#[derive(Debug)]
struct ZipSequentialReader {
    file: ZipOpenFile,
    learnt: Arc<ZipLearnt>,
    /// Of the directory.
    window: ArchiveWindow,
    links: ZipLocalHeaders,
    next: u64,
    /// Of the entry before `next`.
    contents: ZipEntryContents,
}

impl ArchiveSequentialReader for ZipSequentialReader {
    /// Nothing is skipped by reading it: the next entry's place is known. An entry whose
    /// data cannot be read is given with a reader that says so.
    fn next_entry(&mut self, _secrets: &ArchiveSecrets) -> Result<Option<(EntryRecord, &mut dyn Read)>, ArchiveError> {
        let Self { file, learnt, window, links, next, contents } = self;
        *contents = ZipEntryContents::Nothing;
        let Some(entry) = learnt.indexed(*next) else { return Ok(None) };
        let record = learnt.read_record(&mut *file.reader, window, *next, entry, CHUNK)?;
        let listed = learnt.entry_of(file, links, &record, *next, entry)?;
        *contents = match learnt.contents_of(file, &record, entry, &listed) {
            Err(error @ (ArchiveError::Damaged { .. } | ArchiveError::Unsupported(_))) => ZipEntryContents::Failed(error),
            contents => contents?,
        };
        *next += 1;
        Ok(Some((listed, self)))
    }

    fn own_headers_met(&self) -> (u64, EntryDisagreementCounts) {
        self.file.own_headers_met
    }
}

/// Reads the data of the current entry.
impl Read for ZipSequentialReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        ZipContentsReader { file: &mut self.file, contents: &mut self.contents }.read(buffer)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use diogenes_archive::testing::ToyArchiveSource;

    use super::*;

    /// Numbers that are the same every time.
    #[derive(Debug)]
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, limit: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 33) as usize) % limit
        }

        fn one_in(&mut self, sides: usize) -> bool {
            self.below(sides) == 0
        }
    }

    /// Headers strewn over a few hundred bytes, which lie about their lengths, and a directory
    /// whose records point at them, at nothing, and at one of them several times.
    fn strewn(dice: &mut Dice) -> (Vec<u8>, ZipDirectoryPlace) {
        let mut bytes = vec![0; 40 + dice.below(400)];
        let headers: Vec<usize> = (0..1 + dice.below(8)).map(|_| dice.below(bytes.len() - 30)).collect();
        for at in &headers {
            let header = &mut bytes[*at..*at + 30];
            header[..4].copy_from_slice(LOCAL_SIGNATURE);
            let len = if dice.one_in(3) { dice.below(200) } else { 0 };
            header[28..30].copy_from_slice(&(len as u16).to_le_bytes());
        }
        let offset = bytes.len() as u64;
        // In the order in which they lie, mostly. Then a stretch can only overlap the next.
        let mut wanted: Vec<usize> = (0..1 + dice.below(8)).map(|_| headers[dice.below(headers.len())]).collect();
        // Or made to be beyond the bound: long ones that hold each other, and pack as well as can be.
        let is_a_trick = dice.one_in(6);
        if is_a_trick {
            wanted = (0..8).map(|_| wanted[0] % 40).collect();
            wanted.iter().for_each(|at| bytes[*at..*at + 4].copy_from_slice(LOCAL_SIGNATURE));
        } else if !dice.one_in(3) {
            wanted.sort_unstable();
            wanted.dedup();
        }
        for (number, at) in wanted.iter().enumerate() {
            let room = wanted.get(number + 1).map_or(100, |next| next.saturating_sub(at + 30));
            let packed = if is_a_trick || dice.one_in(6) { dice.below(1000) } else { dice.below(room + 1) } as u32;
            let method = if is_a_trick || dice.one_in(2) { 8u16 } else { 0 };
            // From nothing to all that the packed size could make, and lies beyond that.
            let size = if dice.one_in(8) { u32::MAX - 1 } else { (packed * 1032) >> if is_a_trick { 0 } else { dice.below(12) } };
            let mode = if dice.one_in(10) { 0o120_777u32 << 16 } else { 0 };
            let at = if dice.one_in(20) { 0x00ff_ffff } else { *at as u32 };
            bytes.extend(b"PK\x01\x02\x14\x03\x14\0\0\0");
            bytes.extend(method.to_le_bytes());
            bytes.extend([0; 8]);
            bytes.extend([packed, size].map(u32::to_le_bytes).concat());
            bytes.extend([0; 10]);
            bytes.extend([mode, at].map(u32::to_le_bytes).concat());
        }
        let len = bytes.len() as u64 - offset;
        (bytes, ZipDirectoryPlace { offset, len, shift: 0 })
    }

    /// How many archives, which a person can have more of: 400 000 take a few seconds in a release
    /// build.
    fn how_many() -> u32 {
        std::env::var("DIOGENES_RANDOM_ARCHIVES").ok().and_then(|count| count.parse().ok()).unwrap_or(20_000)
    }

    /// 0037 item 2.2, beside what it stands in for: where the directory shows nothing on top of
    /// anything, the entries' real extents, whatever their headers claim, put none beyond the
    /// bound. And where it does show it, the archive opens or not, and refuses the entries, as if
    /// every header had been read from the first.
    #[test]
    fn what_the_directory_decides_is_what_the_headers_would() {
        let cx = JobStageContext::detached();
        let options = ArchiveOpenOptions::default();
        let mut dice = Dice(1);
        let (mut apart, mut on_top, mut marked, mut refused, mut hidden) = (0, 0, 0, 0, 0);
        for number in 0..how_many() {
            let (bytes, directory) = strewn(&mut dice);
            let len = bytes.len() as u64;
            let mut reader = ToyArchiveSource::new(bytes).open_seekable().unwrap();

            // By the extents alone, without what headers may cost.
            let (mut entries, mut records) = (Vec::new(), ArchiveWindow::new(len));
            let (mut stretches, mut extents) = (ZipStretches::new(len), ZipDataOrder::new(len));
            let mut at = directory.offset;
            while let Some(record) = read_record(&mut *reader, &mut records, &directory, at, entries.len() as u64, CHUNK).unwrap() {
                let entry = ZipIndexedEntry { record_at: at, header_at: record.local_header, is_beyond_the_shared_bound: false };
                let header = read_local_header(&mut *reader, &mut ArchiveWindow::new(len), record.local_header, &record, 0).unwrap();
                stretches.add(&record, &entry);
                extents.add(&record, header.map(|header| header.data_offset));
                entries.push(entry);
                at += record.len as u64;
            }
            let overlap = stretches.overlap(&entries, &directory, &mut *reader, &cx).unwrap();
            let sharing = extents.find_shared(&mut entries, &directory, &mut *reader, &cx).unwrap();
            let beyond = |entries: &[ZipIndexedEntry]| (0..).zip(entries).filter(|(_, entry)| entry.is_beyond_the_shared_bound).map(|(index, _): (usize, _)| index).collect::<BTreeSet<_>>();
            let expected = beyond(&entries);

            let opened = read_index(&mut *reader, len, &directory, &options, &cx);
            if overlap {
                on_top += 1;
                marked += usize::from(!expected.is_empty());
                let every = look_at_every_header(&mut *reader, len, &directory, &mut entries, &cx);
                match (&opened, every) {
                    (Ok(index), Ok(count)) => {
                        assert_eq!((beyond(&index.entries), index.gathering.sharing_data), (expected, count), "archive {number}");
                        assert_eq!(count, sharing, "archive {number}");
                    }
                    (Err(ZipProblem::Malformed { .. }), Err(ZipProblem::Malformed { .. })) => refused += 1,
                    other => panic!("archive {number}: {other:?}"),
                }
            } else {
                apart += 1;
                hidden += usize::from(sharing > 0);
                assert_eq!(expected, BTreeSet::new(), "archive {number}");
                match opened {
                    Ok(index) => assert_eq!((beyond(&index.entries), index.gathering.sharing_data), (expected, 0), "archive {number}"),
                    // Links whose headers and targets are longer than the file.
                    Err(ZipProblem::Malformed { .. }) => refused += 1,
                    Err(other) => panic!("archive {number}: {other:?}"),
                }
            }
        }
        println!("{apart} without overlap, of which {hidden} share data all the same; {on_top} with, of which {marked} have entries beyond the bound; {refused} refused");
        let few = how_many() as usize / 100;
        assert!(apart > 10 * few && on_top > 10 * few && marked > few && hidden > few / 2 && refused > few / 2, "it says little");
    }
}
