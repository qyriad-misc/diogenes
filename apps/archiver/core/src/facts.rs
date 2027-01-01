//! What is known of an archive and of what is in it, for whoever asks: a pane beside the list, the window of
//! Properties, a script (0025 item 5).
//!
//! **Not on the UI thread, and not from the disk.** It is computed when somebody asks, from what the
//! listing job has found. Nothing here is known better than that job knew it, and where it did not get
//! to the end, or has not yet, that is said and never shown as a zero (0037 item 4.5).

use std::fmt::Write as _;
use std::sync::atomic::AtomicBool;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::*;
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveContainer, ArchiveContentsFindings, ArchiveEncryptionExtent, ArchiveFormat, ArchiveMethodUse, ArchiveOwnHeaders, ArchiveReported, ArchiveSessionFacts, ArchiveStreamFilter,
    EntryCompressionMethod, EntryDisagreementCounts, JobArchiveFingerprint, OwnHeaderComparisonEnd,
};
use diogenes_store::{
    CellKind, CellValue, DocumentLocation, EntryId, FactBasis, FactSubject, FactsCancelled, PublishedListing, StoreFactSource, StoredCellKind, StoredCellValue, spelled_text,
};
use diogenes_ui_model::{ColumnId, FactId, FactSheetId, MessageKey, PhraseKey};

/// The archiver's facts: what each fact that the definition declares is, of an archive, of one thing in it, and
/// of several.
#[derive(Debug, Clone, Copy, Default)]
pub struct ArchiverFactSource {}

impl StoreFactSource for ArchiverFactSource {
    fn facts(&self, sheet: FactSheetId, basis: &FactBasis, cancelled: &AtomicBool) -> Vec<(FactId, StoredCellValue)> {
        let Some(sheet) = ARCHIVER.fact_sheets.iter().find(|declared| declared.id == sheet) else { return Vec::new() };
        // Nobody waits for it any more, so it may be anything.
        let Ok(totals) = EntryTotals::of(basis, cancelled) else { return Vec::new() };
        let publication = &*basis.publication;
        let fact: &dyn Fn(FactId) -> Option<StoredCellValue> = match &basis.subject {
            FactSubject::Document => &|fact| {
                let archive = ArchiveAsRead {
                    location: &publication.location,
                    // Nothing has asked for it yet, and in the next moment it is being read.
                    read: publication.listing.unwrap_or(PublishedListing::Underway),
                    session: publication.session.as_deref(),
                    file: publication.archive_file.as_ref(),
                    own_headers: publication.own_headers.as_ref(),
                    totals,
                };
                fact_of_archive(fact, &archive)
            },
            FactSubject::Entry(entry) => &|fact| fact_of_entry(fact, basis, *entry, totals),
            FactSubject::Entries { .. } => &|fact| fact_of_all(fact, totals),
        };
        sheet.facts.iter().filter_map(|declared| Some((declared.id, fact(declared.id)?))).collect()
    }
}

/// What jobs have found out about an archive, as far as they have got.
#[derive(Debug, Clone, Copy)]
struct ArchiveAsRead<'a> {
    location: &'a DocumentLocation,
    read: PublishedListing,
    /// `None`: no backend has opened it.
    session: Option<&'a ArchiveSessionFacts>,
    /// `None` likewise.
    own_headers: Option<&'a ArchiveOwnHeaders>,
    /// Its own file. `None`: it is not listed yet, or never was to its end.
    file: Option<&'a JobArchiveFingerprint>,
    /// Of the entries that have been read.
    totals: EntryTotals,
}

impl<'a> ArchiveAsRead<'a> {
    fn findings(&self) -> Option<&'a ArchiveContentsFindings> {
        self.session.and_then(|session| session.contents.known())
    }

    /// How many entries the archive itself has, if that is known: each has a method. The list has folders
    /// besides that no entry stands for.
    fn items(&self) -> u64 {
        self.findings().map_or(0, |findings| findings.methods.iter().map(|used| used.entries).sum())
    }
}

/// What entries come to together, whatever is in the folders among them included.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct EntryTotals {
    /// Everything that is no folder.
    files: u64,
    /// The folders, those too that only the names of others speak of: they are in the list.
    folders: u64,
    /// The sizes that are known, added up.
    size: AddedUp,
    /// The sizes that they have in the archive, added up. `None`: not known of any.
    packed_size: Option<AddedUp>,
}

/// A sum of sizes that an archive says. It may say anything, and of a million things.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AddedUp {
    Bytes(u64),
    /// More than a `u64` holds. A file system has no room for it, so that nobody can want the number; that it is no size of anything is what there is to tell.
    MoreThanCanBe,
}

impl Default for AddedUp {
    fn default() -> Self {
        Self::Bytes(0)
    }
}

impl AddedUp {
    fn and(self, more: u64) -> Self {
        match self {
            Self::Bytes(bytes) => bytes.checked_add(more).map_or(Self::MoreThanCanBe, Self::Bytes),
            Self::MoreThanCanBe => Self::MoreThanCanBe,
        }
    }

    fn told(self) -> StoredCellValue {
        match self {
            Self::Bytes(bytes) => StoredCellValue::ByteCount(bytes),
            Self::MoreThanCanBe => said(MESSAGE_MORE_THAN_CAN_BE, &[]),
        }
    }
}

impl EntryTotals {
    /// Of all that `basis` is about.
    fn of(basis: &FactBasis, cancelled: &AtomicBool) -> Result<Self, FactsCancelled> {
        let list = &basis.publication.browser;
        let mut totals = Self::default();
        basis.visit(cancelled, |entry| {
            match list.kind(entry) {
                Some(CellKind::Directory) => totals.folders += 1,
                _ => totals.files += 1,
            }
            if let CellValue::ByteCount(size) = list.cell(entry, COLUMN_SIZE) {
                totals.size = totals.size.and(size);
            }
            if let CellValue::ByteCount(packed) = list.cell(entry, COLUMN_PACKED_SIZE) {
                totals.packed_size = Some(totals.packed_size.unwrap_or_default().and(packed));
            }
        })?;
        Ok(totals)
    }

    fn ratio(self) -> Option<StoredCellValue> {
        match (self.packed_size?, self.size) {
            (AddedUp::Bytes(part), AddedUp::Bytes(whole)) if whole > 0 => Some(StoredCellValue::Ratio { part, whole }),
            _ => None,
        }
    }
}

/// Of one thing in the archive: what its columns say. A folder has a size here, which it has not in the list: that
/// of everything in it, which is what would be extracted.
fn fact_of_entry(fact: FactId, basis: &FactBasis, entry: EntryId, totals: EntryTotals) -> Option<StoredCellValue> {
    let list = &basis.publication.browser;
    let is_folder = matches!(list.kind(entry), Some(CellKind::Directory));
    let shown = |column: ColumnId| owned(list.cell(entry, column));
    match fact {
        FACT_NAME => shown(COLUMN_NAME),
        FACT_NAME_SPELLED => match list.cell(entry, COLUMN_NAME) {
            CellValue::Text(name) => spelled(name),
            _ => None,
        },
        FACT_KIND => shown(COLUMN_KIND),
        FACT_MODIFIED => shown(COLUMN_MODIFIED),
        FACT_CREATED => shown(COLUMN_CREATED),
        FACT_COMMENT => shown(COLUMN_COMMENT),
        // "No" is what everybody expects, and is not said.
        FACT_ENCRYPTED => shown(COLUMN_ENCRYPTED).filter(|value| matches!(value, StoredCellValue::Flag(true))),
        // The folder itself is none of what is in it.
        _ if is_folder => fact_of_all(fact, EntryTotals { folders: totals.folders.saturating_sub(1), ..totals }),
        FACT_SIZE => shown(COLUMN_SIZE),
        FACT_PACKED_SIZE => shown(COLUMN_PACKED_SIZE),
        FACT_RATIO => shown(COLUMN_RATIO),
        _ => None,
    }
}

/// Of several, or of what is in a folder: what can be added up. What each of them has of its own, a name or a date, is
/// left out.
fn fact_of_all(fact: FactId, totals: EntryTotals) -> Option<StoredCellValue> {
    match fact {
        FACT_FILES => count(totals.files),
        FACT_FOLDERS => count(totals.folders),
        FACT_SIZE => Some(totals.size.told()),
        FACT_PACKED_SIZE => totals.packed_size.map(AddedUp::told),
        FACT_RATIO => totals.ratio(),
        _ => None,
    }
}

/// None at all is nothing to tell.
fn count(count: u64) -> Option<StoredCellValue> {
    (count > 0).then_some(StoredCellValue::Count(count))
}

/// `None`: nothing is hidden in it, and it says itself what it is.
fn spelled(name: &str) -> Option<StoredCellValue> {
    spelled_text(name).map(|spelled| StoredCellValue::Text(spelled.to_string()))
}

fn owned(value: CellValue<'_>) -> Option<StoredCellValue> {
    Some(match value {
        CellValue::Text(text) => StoredCellValue::Text(text.to_owned()),
        CellValue::ByteCount(bytes) => StoredCellValue::ByteCount(bytes),
        CellValue::Timestamp(instant) => StoredCellValue::Timestamp(instant),
        CellValue::Kind(kind) => StoredCellValue::Kind(match kind {
            CellKind::Directory => StoredCellKind::Directory,
            CellKind::File { name } => StoredCellKind::File { name: name.to_owned() },
            CellKind::Symlink => StoredCellKind::Symlink,
            CellKind::Special => StoredCellKind::Special,
        }),
        CellValue::Count(count) => StoredCellValue::Count(count),
        CellValue::Ratio { part, whole } => StoredCellValue::Ratio { part, whole },
        CellValue::Flag(flag) => StoredCellValue::Flag(flag),
        CellValue::Absent => return None,
    })
}

/// Of the archive. `None`: it is not known, or is not so, and is not shown.
fn fact_of_archive(fact: FactId, archive: &ArchiveAsRead<'_>) -> Option<StoredCellValue> {
    let ArchiveAsRead { location, read, session, file, own_headers, totals } = *archive;
    // Half a sum looks like a whole one.
    let whole = (read == PublishedListing::Complete).then_some(totals);
    let findings = || archive.findings();
    let anomalies = || session.into_iter().flat_map(|session| &session.anomalies).chain(findings().into_iter().flat_map(|findings| &findings.anomalies));

    match fact {
        FACT_NAME => match location {
            DocumentLocation::File(path) => Some(StoredCellValue::Text(path.file_name()?.to_string_lossy().into_owned())),
            // Its temporary file is never to be shown (0006 D1.2).
            DocumentLocation::Nested { .. } => None,
        },
        FACT_NAME_SPELLED => match location {
            DocumentLocation::File(path) => spelled(&path.file_name()?.to_string_lossy()),
            DocumentLocation::Nested { .. } => None,
        },
        FACT_FORMAT => session.map(|session| StoredCellValue::Text(format_called(&session.format))),
        FACT_CONTENTS => {
            let is_known = read == PublishedListing::Complete && findings().is_some();
            let why = match read {
                PublishedListing::Underway => MESSAGE_STILL_READING,
                // It has no end if it is no archive, and nobody knows whether a file that could not be opened is one.
                PublishedListing::Complete | PublishedListing::NotToItsEnd if session.is_none() => MESSAGE_NOT_READ_AS_AN_ARCHIVE,
                PublishedListing::Complete | PublishedListing::NotToItsEnd => MESSAGE_NOT_READ_TO_ITS_END,
            };
            (!is_known).then(|| said(why, &[]))
        }
        FACT_ARCHIVE_SIZE => file.map(|file| StoredCellValue::ByteCount(file.size)),
        FACT_MODIFIED => file?.modified.map(StoredCellValue::Timestamp),
        FACT_FILES => whole.map(|whole| StoredCellValue::Count(whole.files)),
        FACT_FOLDERS => count(whole?.folders),
        FACT_SIZE => whole.map(|whole| whole.size.told()),
        FACT_PACKED_SIZE => whole?.packed_size.map(AddedUp::told),
        FACT_RATIO => whole?.ratio(),
        FACT_METHODS => methods_called(&findings()?.methods).map(StoredCellValue::Text),
        FACT_ENCRYPTION => match session?.encryption {
            ArchiveReported::Reported(extent) => Some(said(
                match extent {
                    ArchiveEncryptionExtent::NoEntries => MESSAGE_NOTHING_ENCRYPTED,
                    ArchiveEncryptionExtent::SomeEntries => MESSAGE_SOME_FILES_ENCRYPTED,
                    ArchiveEncryptionExtent::Headers => MESSAGE_NAMES_ENCRYPTED_TOO,
                },
                &[],
            )),
            ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => None,
        },
        FACT_SAME_NAMES => anomalies().find_map(|anomaly| if let ArchiveAnomaly::DuplicateNames { count: files } = anomaly { count(*files) } else { None }),
        FACT_SHARED_DATA => anomalies().find_map(|anomaly| if let ArchiveAnomaly::EntriesShareData { entries } = anomaly { count(*entries) } else { None }),
        FACT_DATA_BEFORE => anomalies().find_map(|anomaly| if let ArchiveAnomaly::PrependedData { bytes } = anomaly { Some(StoredCellValue::ByteCount(*bytes)) } else { None }),
        FACT_DATA_AFTER => anomalies().find_map(|anomaly| if let ArchiveAnomaly::TrailingData { bytes } = anomaly { Some(StoredCellValue::ByteCount(*bytes)) } else { None }),
        FACT_CONTRADICTIONS => contradictions(own_headers?, archive.items()),
        // Of what is in it, and an archive has none of these.
        _ => None,
    }
}

/// "Compared 7,000 of 20,000 items so far." What is not known yet is never a zero. `items`: how many there are in
/// the archive itself, to which each has a method. The list has folders besides that no entry stands for. Of a single item it is not said how
/// many of them were compared.
fn contradictions(own_headers: &ArchiveOwnHeaders, items: u64) -> Option<StoredCellValue> {
    let ArchiveOwnHeaders::Compared { entries, disagree, end } = own_headers else { return None };
    let (found, is_exact) = that_disagree(*disagree);
    let found_words = ("found", grouped(found));
    // Whatever was counted, a part is never more than the whole.
    let of_all = [("compared", grouped(*entries)), ("total", grouped(items.max(*entries))), found_words.clone()];
    let found_words = &[found_words];
    let is_one = items.max(*entries) == 1;
    Some(match (end, found) {
        (OwnHeaderComparisonEnd::Underway, 0) if is_one => said(MESSAGE_STILL_COMPARED, &[]),
        // It has been compared, so that this is all there is to find.
        (OwnHeaderComparisonEnd::Underway, _) if is_one && is_exact => said(MESSAGE_FOUND, found_words),
        (OwnHeaderComparisonEnd::Underway, _) if is_one => said(MESSAGE_FOUND_AT_LEAST, found_words),
        (OwnHeaderComparisonEnd::Underway, 0) => said(MESSAGE_COMPARED_SO_FAR, &of_all),
        (OwnHeaderComparisonEnd::Underway, _) if is_exact => said(MESSAGE_FOUND_AND_COMPARED_SO_FAR, &of_all),
        (OwnHeaderComparisonEnd::Underway, _) => said(MESSAGE_FOUND_AT_LEAST_AND_COMPARED_SO_FAR, &of_all),
        (OwnHeaderComparisonEnd::Finished, 0) => said(MESSAGE_NONE_FOUND, &[]),
        (OwnHeaderComparisonEnd::Finished, _) if is_exact => said(MESSAGE_FOUND, found_words),
        (OwnHeaderComparisonEnd::Finished, _) => said(MESSAGE_FOUND_AT_LEAST, found_words),
        (OwnHeaderComparisonEnd::Stopped { because: _ }, 0) => said(MESSAGE_NOT_KNOWN_FOR_ALL, &[]),
        (OwnHeaderComparisonEnd::Stopped { because: _ }, _) => said(MESSAGE_FOUND_AND_NOT_KNOWN_FOR_ALL, found_words),
        (OwnHeaderComparisonEnd::LongerThanTheFile, _) => said(MESSAGE_CANNOT_ALL_BE_TRUE, &[]),
    })
}

/// How many entries disagree, and whether that is all of them: one that does so on two points is counted
/// for both, and which those are the counts do not say.
fn that_disagree(counts: EntryDisagreementCounts) -> (u64, bool) {
    let EntryDisagreementCounts { name, size, method, checksum, absent } = counts;
    let points = [name, size, method, checksum];
    // One without a header disagrees on nothing else.
    let at_least = points.into_iter().max().unwrap_or(0).saturating_add(absent);
    (at_least, points.into_iter().filter(|point| *point > 0).count() <= 1)
}

/// Most of an archive first. An archive can name thousands, and nobody reads more than a few.
fn methods_called(methods: &[ArchiveMethodUse]) -> Option<String> {
    const MOST: usize = 6;
    let mut most_used: Vec<_> = methods.iter().collect();
    most_used.sort_by_key(|used| std::cmp::Reverse(used.entries));
    let mut called = most_used.iter().take(MOST).map(|used| method_called(&used.method)).collect::<Vec<_>>().join(", ");
    if most_used.len() > MOST {
        called.push_str(", …");
    }
    (!called.is_empty()).then_some(called)
}

/// Names, which are the same in every language, but for the one that is a word.
fn method_called(method: &EntryCompressionMethod) -> String {
    match method {
        EntryCompressionMethod::Stored => word(PHRASE_STORED),
        EntryCompressionMethod::Deflate => "Deflate".to_owned(),
        EntryCompressionMethod::Deflate64 => "Deflate64".to_owned(),
        EntryCompressionMethod::Bzip2 => "bzip2".to_owned(),
        EntryCompressionMethod::Lzma => "LZMA".to_owned(),
        EntryCompressionMethod::Lzma2 => "LZMA2".to_owned(),
        EntryCompressionMethod::Xz => "XZ".to_owned(),
        EntryCompressionMethod::Zstd => "Zstandard".to_owned(),
        EntryCompressionMethod::Ppmd => "PPMd".to_owned(),
        EntryCompressionMethod::Other(name) => name.clone(),
    }
}

/// "ZIP", or for one that is compressed as a whole "TAR (Zstandard)".
fn format_called(format: &ArchiveFormat) -> String {
    let container = match &format.container {
        ArchiveContainer::Zip => "ZIP",
        ArchiveContainer::Tar => "TAR",
        ArchiveContainer::SevenZ => "7z",
        ArchiveContainer::Rar => "RAR",
        ArchiveContainer::Cpio => "cpio",
        ArchiveContainer::Ar => "ar",
        ArchiveContainer::Iso9660 => "ISO 9660",
        ArchiveContainer::Cab => "CAB",
        ArchiveContainer::Xar => "xar",
        ArchiveContainer::Lha => "LHA",
        ArchiveContainer::AppleArchive => "Apple Archive",
        ArchiveContainer::RawStream => "",
        ArchiveContainer::Other(name) => name,
    };
    let filters = format.filters.iter().map(|filter| match filter {
        ArchiveStreamFilter::Gzip => "gzip",
        ArchiveStreamFilter::Bzip2 => "bzip2",
        ArchiveStreamFilter::Xz => "XZ",
        ArchiveStreamFilter::Lzma => "LZMA",
        ArchiveStreamFilter::Zstd => "Zstandard",
        ArchiveStreamFilter::Lz4 => "LZ4",
        ArchiveStreamFilter::Lzip => "lzip",
        ArchiveStreamFilter::Compress => "compress",
        ArchiveStreamFilter::Other(name) => name,
    });
    let filters = filters.collect::<Vec<_>>().join(", ");
    match (container, &*filters) {
        (container, "") => container.to_owned(),
        ("", filters) => filters.to_owned(),
        (container, filters) => format!("{container} ({filters})"),
    }
}

fn word(phrase: PhraseKey) -> String {
    ARCHIVER.phrases.iter().find(|declared| declared.key == phrase).map_or(phrase.0, |declared| declared.sentence_style).to_owned()
}

/// The words of the definition as a value, with its arguments in their places and without its last full
/// stop, which no value beside a label has.
fn said(message: MessageKey, arguments: &[(&str, String)]) -> StoredCellValue {
    let mut text = ARCHIVER.messages.iter().find(|declared| declared.key == message).map_or(message.0, |declared| declared.text).to_owned();
    for (name, value) in arguments {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    StoredCellValue::Text(text.strip_suffix('.').unwrap_or(&text).to_owned())
}

/// As English has it, like the words around it. The definition has no other language yet (0002 Deferred 3),
/// and whoever brings one has the platform write the numbers in these sentences.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        let _ = text.write_char(digit); // A `String` takes everything.
    }
    text
}

#[cfg(test)]
mod tests {
    use diogenes_archive_model::{ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveModifiability, EntryIndependence, EntryMetadataSurface};
    use diogenes_store::job::JobTimestamp;

    use super::*;

    fn session(contents: ArchiveContentsFacts) -> ArchiveSessionFacts {
        ArchiveSessionFacts {
            format: ArchiveFormat { container: ArchiveContainer::Zip, filters: vec![] },
            independence: EntryIndependence::Independent,
            modifiability: ArchiveModifiability::None { because: "for a test".to_owned() },
            encryption: ArchiveReported::Reported(ArchiveEncryptionExtent::SomeEntries),
            reports: EntryMetadataSurface::default(),
            compares_descriptions: true,
            anomalies: vec![ArchiveAnomaly::PrependedData { bytes: 512 }],
            contents,
        }
    }

    fn findings(methods: Vec<ArchiveMethodUse>) -> ArchiveContentsFindings {
        ArchiveContentsFindings { methods, apple_double: ArchiveAppleDoublePresence::None, anomalies: vec![ArchiveAnomaly::DuplicateNames { count: 2 }] }
    }

    fn used(method: EntryCompressionMethod, entries: u64) -> ArchiveMethodUse {
        ArchiveMethodUse { method, entries, readable_here: true }
    }

    /// Each as "id: value", in the sheet's order.
    fn told(sheet: FactSheetId, archive: &ArchiveAsRead<'_>) -> Vec<String> {
        let sheet = ARCHIVER.fact_sheets.iter().find(|declared| declared.id == sheet).unwrap();
        let facts = sheet.facts.iter().filter_map(|fact| Some((fact.id, fact_of_archive(fact.id, archive)?)));
        let told = |(fact, value): (FactId, StoredCellValue)| match value {
            StoredCellValue::Text(text) => format!("{}: {text}", fact.0),
            StoredCellValue::Count(count) | StoredCellValue::ByteCount(count) => format!("{}: {count}", fact.0),
            StoredCellValue::Ratio { part, whole } => format!("{}: {part}/{whole}", fact.0),
            StoredCellValue::Timestamp(time) => format!("{}: at {}", fact.0, time.seconds),
            other => panic!("{other:?}"),
        };
        facts.map(told).collect()
    }

    fn at(place: &str) -> DocumentLocation {
        DocumentLocation::File(place.into())
    }

    const FILE: JobArchiveFingerprint = JobArchiveFingerprint { size: 700, modified: Some(JobTimestamp { seconds: 86_400, nanos: 0 }), zip_central_directory: None };
    const TOTALS: EntryTotals = EntryTotals { files: 19_000, folders: 1_000, size: AddedUp::Bytes(300), packed_size: Some(AddedUp::Bytes(100)) };

    #[test]
    fn an_archive_that_was_read_to_its_end() {
        let methods = vec![used(EntryCompressionMethod::Stored, 1), used(EntryCompressionMethod::Deflate, 19_999)];
        let session = session(ArchiveContentsFacts::Known(findings(methods)));
        let compared = ArchiveOwnHeaders::Compared { entries: 20_000, disagree: EntryDisagreementCounts { size: 3, ..Default::default() }, end: OwnHeaderComparisonEnd::Finished };
        let location = at("/tmp/a.zip");
        let archive = ArchiveAsRead { location: &location, read: PublishedListing::Complete, session: Some(&session), file: Some(&FILE), own_headers: Some(&compared), totals: TOTALS };
        assert_eq!(
            told(SHEET_ARCHIVE_FACTS, &archive),
            [
                "format: ZIP", "archive-size: 700", "modified: at 86400", "files: 19000", "folders: 1000", "size: 300", "packed-size: 100", "ratio: 100/300", "methods: Deflate, Stored", "encryption: Some files",
                "same-names: 2", "data-before: 512", "contradictions: 3 found",
            ]
        );
        assert_eq!(told(SHEET_DETAILS, &archive)[..3], ["name: a.zip", "format: ZIP", "archive-size: 700"]);
    }

    /// 0037 item 4.5: what is not known yet is said as that, and no sum stands for less than it says.
    #[test]
    fn a_name_is_spelled_out_if_something_is_hidden_in_it_and_only_beside_the_list() {
        let named = |sheet, place: &str| {
            let location = at(place);
            let archive = ArchiveAsRead { location: &location, read: PublishedListing::Complete, session: None, file: None, own_headers: None, totals: EntryTotals::default() };
            told(sheet, &archive).into_iter().filter(|fact| fact.starts_with("name")).collect::<Vec<_>>()
        };
        assert_eq!(named(SHEET_DETAILS, "/tmp/a .zip "), ["name: a .zip ", "name-spelled: a .zip␣"]);
        assert_eq!(named(SHEET_DETAILS, "/tmp /a b.zip"), ["name: a b.zip"], "of its folder nothing is said");
        assert_eq!(named(SHEET_ARCHIVE_FACTS, "/tmp/a .zip "), [""; 0], "the title of that window has the name");
    }

    #[test]
    fn what_is_not_known_is_said_and_is_no_zero() {
        let session = session(ArchiveContentsFacts::AfterAllEntries);
        let location = at("/tmp/a.tar");
        let of = |read| ArchiveAsRead { location: &location, read, session: Some(&session), file: None, own_headers: Some(&ArchiveOwnHeaders::NotCompared), totals: TOTALS };
        for (read, why) in [
            (PublishedListing::Underway, "contents: Still being read"),
            (PublishedListing::NotToItsEnd, "contents: Not known: the archive was not read to its end"),
        ] {
            assert_eq!(told(SHEET_ARCHIVE_FACTS, &of(read)), ["format: ZIP", why, "encryption: Some files", "data-before: 512"]);
        }
        // Refused: no backend has opened it.
        let refused = ArchiveAsRead { read: PublishedListing::NotToItsEnd, session: None, file: None, own_headers: None, totals: EntryTotals::default(), location: &location };
        assert_eq!(told(SHEET_ARCHIVE_FACTS, &refused), ["contents: Not known: this file could not be read as an archive"]);
    }

    /// No sum that was cut is told as one, and no share of it.
    #[test]
    fn sizes_that_come_to_more_than_can_be_are_no_number() {
        assert_eq!(AddedUp::Bytes(u64::MAX - 1).and(1), AddedUp::Bytes(u64::MAX));
        let cut = AddedUp::Bytes(u64::MAX).and(1);
        assert_eq!((cut, cut.and(1)), (AddedUp::MoreThanCanBe, AddedUp::MoreThanCanBe));
        let totals = |size, packed| EntryTotals { files: 2, folders: 0, size, packed_size: Some(packed) };
        let more = StoredCellValue::Text("More than any disk can hold".to_owned());
        assert_eq!(fact_of_all(FACT_SIZE, totals(cut, AddedUp::Bytes(5))), Some(more.clone()));
        assert_eq!(fact_of_all(FACT_PACKED_SIZE, totals(AddedUp::Bytes(5), cut)), Some(more));
        for (size, packed) in [(cut, AddedUp::Bytes(5)), (AddedUp::Bytes(5), cut), (cut, cut)] {
            assert_eq!(fact_of_all(FACT_RATIO, totals(size, packed)), None);
        }
    }

    #[test]
    fn how_far_the_two_descriptions_were_compared() {
        let none = EntryDisagreementCounts::default();
        let of_names = EntryDisagreementCounts { name: 1_200, ..none };
        let stopped = || OwnHeaderComparisonEnd::Stopped { because: "no matter".to_owned() };
        for (disagree, end, expected) in [
            (none, OwnHeaderComparisonEnd::Underway, "Compared 7,000 of 20,000 items so far"),
            (of_names, OwnHeaderComparisonEnd::Underway, "1,200 found. Compared 7,000 of 20,000 items so far"),
            // As at the end: one that differs on two points may be counted twice, or two once.
            (EntryDisagreementCounts { name: 2, size: 1, ..none }, OwnHeaderComparisonEnd::Underway, "At least 2 found. Compared 7,000 of 20,000 items so far"),
            (none, OwnHeaderComparisonEnd::Finished, "None found"),
            (of_names, OwnHeaderComparisonEnd::Finished, "1,200 found"),
            (EntryDisagreementCounts { absent: 1, ..of_names }, OwnHeaderComparisonEnd::Finished, "1,201 found"),
            // Two or three entries: the counts do not say.
            (EntryDisagreementCounts { name: 2, size: 1, ..none }, OwnHeaderComparisonEnd::Finished, "At least 2 found"),
            (none, stopped(), "Not known for all items"),
            (of_names, stopped(), "At least 1,200 found. Not known for all items"),
            (none, OwnHeaderComparisonEnd::LongerThanTheFile, "Found. What is said of the items cannot all be true"),
        ] {
            let value = contradictions(&ArchiveOwnHeaders::Compared { entries: 7_000, disagree, end }, 20_000);
            assert!(matches!(&value, Some(StoredCellValue::Text(text)) if text == expected), "{value:?}, and not {expected}");
        }
        // "Compared 0 of 1 items so far" is what it must not say.
        for (disagree, expected) in [
            (none, "Still being compared"),
            (EntryDisagreementCounts { size: 1, ..none }, "1 found"),
            (EntryDisagreementCounts { name: 1, size: 1, ..none }, "At least 1 found"),
        ] {
            for entries in [0, 1] {
                let value = contradictions(&ArchiveOwnHeaders::Compared { entries, disagree, end: OwnHeaderComparisonEnd::Underway }, 1);
                assert!(matches!(&value, Some(StoredCellValue::Text(text)) if text == expected), "{value:?}, and not {expected}");
            }
        }
        assert!(contradictions(&ArchiveOwnHeaders::NotCompared, 5).is_none(), "there is nothing to compare, and nothing to say");
    }

    /// Of a sheet that somebody extends: a value of another type would be dropped by the store.
    #[test]
    fn every_value_is_of_the_type_that_its_fact_declares() {
        let session = session(ArchiveContentsFacts::Known(ArchiveContentsFindings {
            anomalies: vec![ArchiveAnomaly::DuplicateNames { count: 2 }, ArchiveAnomaly::EntriesShareData { entries: 2 }, ArchiveAnomaly::TrailingData { bytes: 1 }],
            ..findings(vec![used(EntryCompressionMethod::Xz, 1)])
        }));
        let compared = ArchiveOwnHeaders::Compared { entries: 1, disagree: Default::default(), end: OwnHeaderComparisonEnd::Finished };
        let location = at("/tmp/a.zip");
        for read in [PublishedListing::Complete, PublishedListing::Underway] {
            let archive = ArchiveAsRead { location: &location, read, session: Some(&session), file: Some(&FILE), own_headers: Some(&compared), totals: TOTALS };
            for sheet in ARCHIVER.fact_sheets {
                for declared in sheet.facts {
                    let value = fact_of_archive(declared.id, &archive);
                    assert!(value.as_ref().is_none_or(|value| value.as_cell().value_type() == Some(declared.value)), "{declared:?}: {value:?}");
                }
            }
        }
    }

    #[test]
    fn an_archive_with_every_method_there_is_names_a_few() {
        let methods: Vec<_> = (0..65_536).map(|number| used(EntryCompressionMethod::Other(format!("method {number}")), number)).collect();
        let called = methods_called(&methods).unwrap();
        assert!(called.starts_with("method 65535, method 65534, ") && called.ends_with(", …") && called.len() < 100, "{called}");
    }

    #[test]
    fn numbers_and_formats() {
        assert_eq!([0, 999, 1_000, 1_234_567].map(grouped), ["0", "999", "1,000", "1,234,567"]);
        let called = |container, filters| format_called(&ArchiveFormat { container, filters });
        assert_eq!(called(ArchiveContainer::Tar, vec![ArchiveStreamFilter::Zstd]), "TAR (Zstandard)");
        assert_eq!(called(ArchiveContainer::RawStream, vec![ArchiveStreamFilter::Gzip]), "gzip");
    }
}
