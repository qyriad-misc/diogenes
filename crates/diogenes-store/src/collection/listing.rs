//! From the records of a listing to the rows of a table: which folder each entry
//! is in, and what of it is kept (0003 "Consequences"; 0007 D5). No thread and no
//! clock; a derivation worker drives it.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use diogenes_archive_model::{ArchiveReported, EntryEncryption, EntryKind, EntryMetadata, EntryRecord, EntryTimestamp, EntryTimestampZone};
use diogenes_job_proto::JobEntryBatch;
use diogenes_ui_model::{CellValueType, CollectionDeclaration, ColumnId};

use super::table::TableFull;
use super::{EntryId, EntryRow, EntryRowKind, EntryTable, PortableNaturalOrder, TextCollation};
use crate::StoredCellValue;
use crate::job::{JobId, JobTimestamp};

/// What a column shows of an archive's entry.
///
/// A definition says of a column what it is called and what type its values have,
/// and not where they come from; **no ruling says who does**. The application says
/// it here, as data, where it makes its derivation workers.
///
/// What an entry may have and is missing here (its method, its checksum, its
/// owner) needs a decision about how it is written, which belongs to whoever
/// first shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryFact {
    /// Its name; where entries are side by side, its whole path. Text.
    Name,
    /// The size of its content. A byte count; absent for a folder, whatever the
    /// archive says.
    Size,
    /// The size its content has in the archive. As `Size`.
    PackedSize,
    /// The packed size as a part of the size. A ratio.
    PackedRatio,
    /// When it was changed. A timestamp, as are the next two.
    Modified,
    /// When it was made.
    Created,
    /// When it was read.
    Accessed,
    /// What sort of thing it is. Of type `Kind`.
    Kind,
    /// Is a password needed for it? A flag.
    Encrypted,
    /// What someone wrote about it. Text.
    Comment,
}

impl EntryFact {
    /// The type a column must be declared with to show this.
    pub const fn value_type(self) -> CellValueType {
        match self {
            Self::Name | Self::Comment => CellValueType::Text,
            Self::Size | Self::PackedSize => CellValueType::ByteCount,
            Self::PackedRatio => CellValueType::Ratio,
            Self::Modified | Self::Created | Self::Accessed => CellValueType::Timestamp,
            Self::Kind => CellValueType::Kind,
            Self::Encrypted => CellValueType::Flag,
        }
    }
}

/// How the entries of a listing are laid out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EntryArrangement {
    /// As the collection says it is: `InFolders` if it is declared
    /// `Hierarchical`, `SideBySide` if `Flat`.
    #[default]
    AsDeclared,
    /// Each entry in the folder its path names. A folder the archive does not
    /// list, because it is only part of some name, gets a row all the same.
    InFolders,
    /// Every entry at the root, under its whole path, and no row that is not an
    /// entry.
    SideBySide,
}

/// The time a clock on some wall showed, as an instant.
///
/// Zip's basic field says "14:30" and not where. It is read in this machine's
/// zone, which is what the file managers do, and which `std` cannot find out: that
/// takes the system's zone data, and the store has no platform in it. Whoever puts
/// an app together supplies it.
pub trait ArchiveWallClock: Send + Sync + fmt::Debug {
    /// The Unix time at which that clock read `seconds`, which are counted as if
    /// it had stood in UTC. In the hour that a zone repeats or leaves out, either
    /// neighbour will do.
    fn instant_of(&self, seconds: i64) -> i64;
}

/// Reads such a time as UTC. Off by the machine's distance from it, which is a
/// guess that is at least the same everywhere; for tests, and until there is
/// something better.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WallClockInUtc;

impl ArchiveWallClock for WallClockInUtc {
    fn instant_of(&self, seconds: i64) -> i64 {
        seconds
    }
}

/// How an archive's entries become rows: what an application tells its
/// [`DerivationWorkers`](super::DerivationWorkers). Every field may be set by a
/// caller who knows better.
#[derive(Debug, Clone)]
pub struct EntryPresentation {
    /// What each declared column shows.
    pub facts: Vec<(ColumnId, EntryFact)>,
    /// In folders, or side by side.
    pub arrangement: EntryArrangement,
    /// The order of names.
    pub collation: Arc<dyn TextCollation>,
    /// The machine's zone, for times without one.
    pub wall_clock: Arc<dyn ArchiveWallClock>,
}

impl EntryPresentation {
    /// These columns, arranged as declared, in the
    /// [portable order](PortableNaturalOrder), with zone-less times
    /// [read as UTC](WallClockInUtc).
    pub fn new(facts: impl IntoIterator<Item = (ColumnId, EntryFact)>) -> Self {
        Self {
            facts: facts.into_iter().collect(),
            arrangement: EntryArrangement::AsDeclared,
            collation: Arc::new(PortableNaturalOrder),
            wall_clock: Arc::new(WallClockInUtc),
        }
    }

    fn fact_of(&self, column: ColumnId) -> Option<EntryFact> {
        self.facts.iter().find(|(known, _)| *known == column).map(|(_, fact)| *fact)
    }

    /// # Panics
    ///
    /// If a declared column is given no fact, or one of another type: both are
    /// mistakes in the application's own code, and would be an empty column.
    pub(crate) fn assert_covers(&self, declaration: &CollectionDeclaration) {
        for column in declaration.columns {
            let (id, collection) = (column.id.0, declaration.id.0);
            let fact = self
                .fact_of(column.id)
                .unwrap_or_else(|| panic!("nothing says what the column `{id}` of `{collection}` shows; add it to `EntryPresentation::facts`"));
            assert!(
                fact.value_type() == column.value,
                "the column `{id}` of `{collection}` is declared {:?} and is to show {fact:?}, which is {:?}; correct one of them",
                column.value,
                fact.value_type(),
            );
        }
    }

    pub(crate) fn empty_table(&self, declaration: &CollectionDeclaration) -> EntryTable {
        EntryTable::with_facts(declaration, |column| self.fact_of(column), self.uses_folders(declaration))
    }

    fn uses_folders(&self, declaration: &CollectionDeclaration) -> bool {
        match self.arrangement {
            EntryArrangement::AsDeclared => declaration.is_hierarchical(),
            EntryArrangement::InFolders => true,
            EntryArrangement::SideBySide => false,
        }
    }
}

/// The table of one collection while a listing fills it.
#[derive(Debug)]
pub(crate) struct EntryListing {
    presentation: EntryPresentation,
    columns: Vec<ColumnId>,
    table: EntryTable,
    /// Whose entries are in it.
    listing: Option<JobId>,
    folders: Option<FolderIndex>,
}

/// Which row is which folder. Of folders only, and so much smaller than the
/// table, but for an archive of nothing else.
#[derive(Debug, Default)]
struct FolderIndex {
    inside: HashMap<Option<EntryId>, HashMap<Box<str>, KnownFolder>>,
    /// Where the last entry was, because the next one is mostly there too.
    last: Option<(String, Option<EntryId>)>,
}

#[derive(Debug, Clone, Copy)]
struct KnownFolder {
    entry: EntryId,
    /// The archive has an entry for it, and not only for what is in it.
    archived: bool,
}

impl EntryListing {
    pub fn new(declaration: &CollectionDeclaration, presentation: EntryPresentation) -> Self {
        Self {
            columns: declaration.columns.iter().map(|column| column.id).collect(),
            table: presentation.empty_table(declaration),
            listing: None,
            folders: presentation.uses_folders(declaration).then(FolderIndex::default),
            presentation,
        }
    }

    /// The table as it is now. Cheap to clone.
    pub fn table(&self) -> &EntryTable {
        &self.table
    }

    /// Adds a batch, and drops the records. `Err`: the table can take no more,
    /// and has what came before.
    pub fn take(&mut self, listing: JobId, batch: JobEntryBatch) -> Result<(), TableFull> {
        if self.listing != Some(listing) {
            if self.listing.is_some() {
                self.table = self.table.begun_anew();
                self.folders = self.folders.is_some().then(FolderIndex::default);
            }
            self.listing = Some(listing);
        }
        let mut cells = Vec::with_capacity(self.columns.len());
        for record in &batch {
            self.add(record, &mut cells)?;
        }
        Ok(())
    }

    /// As if the archive had been listed again and again: three numbers are left.
    #[cfg(test)]
    pub fn leave_room_for_three(&mut self) {
        self.table = self.table.beginning_at(u32::MAX - 4);
    }

    fn add(&mut self, record: &EntryRecord, cells: &mut Vec<StoredCellValue>) -> Result<(), TableFull> {
        let path = record.metadata.path.decoded.as_str();
        let kind = kind_of(&record.metadata);
        cells.clear();
        cells.extend(self.columns.iter().map(|column| match self.presentation.fact_of(*column) {
            Some(fact) => cell_of(fact, &record.metadata, kind, &*self.presentation.wall_clock),
            None => StoredCellValue::Absent,
        }));
        let row = |parent, name| EntryRow { parent, kind, name, cells, archived: Some((record.ordinal, &record.check)) };

        let whole = path.strip_suffix('/').filter(|rest| !rest.is_empty()).unwrap_or(path);
        let Some(folders) = &mut self.folders else {
            self.table.push(&row(None, whole))?;
            return Ok(());
        };

        // The archive's own root, "/" or "./", has a row like any other, because it
        // can be extracted. It contains nothing.
        let Some((inside, name)) = folder_and_name(whole) else {
            self.table.push(&row(None, path))?;
            return Ok(());
        };
        let parent = folders.at(inside, &mut self.table, self.columns.len())?;
        if kind != EntryRowKind::Directory {
            self.table.push(&row(parent, name))?;
            return Ok(());
        }
        match folders.inside.get_mut(&parent).and_then(|known| known.get_mut(name)) {
            // Its contents came before it. It has a row, which now gets its values.
            Some(known) if !known.archived => {
                self.table.revise(known.entry, &row(parent, name))?;
                known.archived = true;
            }
            // The archive lists it twice. Both are entries, and both have a row;
            // what is in it is in the first.
            Some(_) => {
                self.table.push(&row(parent, name))?;
            }
            None => {
                let entry = self.table.push(&row(parent, name))?;
                folders.inside.entry(parent).or_default().insert(name.into(), KnownFolder { entry, archived: true });
            }
        }
        Ok(())
    }
}

/// The last part of a path, and what is before it. `None`: it has no parts.
fn folder_and_name(path: &str) -> Option<(&str, &str)> {
    match path.rsplit_once('/').unwrap_or(("", path)) {
        (_, "" | ".") => {
            let last = components(path).last()?;
            Some((&path[..last.as_ptr() as usize - path.as_ptr() as usize], last))
        }
        ordinary => Some(ordinary),
    }
}

/// The parts of a path that say something: not "" and not ".". `..` is a name like
/// any other, because a path is shown here and not followed.
fn components(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|component| !matches!(*component, "" | "."))
}

impl FolderIndex {
    /// The folder of this path, with a row for every part of it that has none yet.
    fn at(&mut self, path: &str, table: &mut EntryTable, columns: usize) -> Result<Option<EntryId>, TableFull> {
        if path.is_empty() {
            return Ok(None);
        }
        if let Some((last, folder)) = &self.last
            && last == path
        {
            return Ok(*folder);
        }

        // A loop and not a recursion: a path may have as many parts as it has
        // letters.
        let mut folder = None;
        for name in components(path) {
            let known = self.inside.get(&folder).and_then(|inside| inside.get(name));
            folder = Some(match known {
                Some(known) => known.entry,
                None => {
                    let nothing_known = vec![StoredCellValue::Absent; columns];
                    let row = EntryRow { parent: folder, kind: EntryRowKind::Directory, name, cells: &nothing_known, archived: None };
                    let entry = table.push(&row)?;
                    self.inside.entry(folder).or_default().insert(name.into(), KnownFolder { entry, archived: false });
                    entry
                }
            });
        }
        self.last = Some((path.to_owned(), folder));
        Ok(folder)
    }
}

fn kind_of(metadata: &EntryMetadata) -> EntryRowKind {
    match &metadata.kind {
        ArchiveReported::Reported(EntryKind::Directory) => EntryRowKind::Directory,
        // The same content under a second name.
        ArchiveReported::Reported(EntryKind::File | EntryKind::Hardlink { .. }) => EntryRowKind::File,
        ArchiveReported::Reported(EntryKind::Symlink { .. }) => EntryRowKind::Symlink,
        ArchiveReported::Reported(EntryKind::Special(_)) => EntryRowKind::Special,
        // Every format that has no kinds writes a folder's name so.
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => {
            if metadata.path.decoded.ends_with('/') { EntryRowKind::Directory } else { EntryRowKind::File }
        }
    }
}

fn cell_of(fact: EntryFact, metadata: &EntryMetadata, kind: EntryRowKind, wall_clock: &dyn ArchiveWallClock) -> StoredCellValue {
    let has_content = kind != EntryRowKind::Directory;
    let size = |reported: &ArchiveReported<u64>| match reported {
        ArchiveReported::Reported(size) if has_content => Some(*size),
        _ => None,
    };
    let time = |reported: &ArchiveReported<EntryTimestamp>| match reported {
        ArchiveReported::Reported(time) => {
            let seconds = match time.zone {
                EntryTimestampZone::Utc => time.seconds,
                EntryTimestampZone::LocalUnspecified => wall_clock.instant_of(time.seconds),
            };
            StoredCellValue::Timestamp(JobTimestamp { seconds, nanos: time.nanos })
        }
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => StoredCellValue::Absent,
    };
    match fact {
        // The table has these three from elsewhere.
        EntryFact::Name | EntryFact::Kind | EntryFact::Size => StoredCellValue::Absent,
        EntryFact::PackedSize => size(&metadata.packed_size).map_or(StoredCellValue::Absent, StoredCellValue::ByteCount),
        EntryFact::PackedRatio => match (size(&metadata.packed_size), size(&metadata.size)) {
            (Some(part), Some(whole)) => StoredCellValue::Ratio { part, whole },
            _ => StoredCellValue::Absent,
        },
        EntryFact::Modified => time(&metadata.modified),
        EntryFact::Created => time(&metadata.created),
        EntryFact::Accessed => time(&metadata.accessed),
        EntryFact::Encrypted => match &metadata.encryption {
            ArchiveReported::Reported(encryption) => StoredCellValue::Flag(matches!(encryption, EntryEncryption::Encrypted { .. })),
            ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => StoredCellValue::Absent,
        },
        EntryFact::Comment => match &metadata.comment {
            ArchiveReported::Reported(comment) => StoredCellValue::Text(comment.clone()),
            ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => StoredCellValue::Absent,
        },
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{COLLECTION, SYNTHETIC_APP, entry_record};

    fn listing(arrangement: EntryArrangement) -> EntryListing {
        assert_eq!(SYNTHETIC_APP.collections[0].id, COLLECTION);
        let presentation = EntryPresentation { arrangement, ..EntryPresentation::new([(crate::testing::COLUMN_NAME, EntryFact::Name)]) };
        EntryListing::new(&SYNTHETIC_APP.collections[0], presentation)
    }

    fn take(listing: &mut EntryListing, job: u128, paths: &[&str]) -> Result<(), TableFull> {
        listing.take(JobId(job), paths.iter().zip(0..).map(|(path, ordinal)| entry_record(ordinal, path)).collect())
    }

    /// An id is never used again in a document (0003 D5), so what a toolkit or the
    /// selection still holds of the old listing finds nothing in the new one, and
    /// not another entry.
    #[test]
    fn listed_again_every_entry_has_an_id_of_its_own() {
        let mut listing = listing(EntryArrangement::InFolders);
        take(&mut listing, 1, &["f/a", "b"]).unwrap();
        let before = listing.table().clone();
        take(&mut listing, 1, &["f/c"]).unwrap();
        assert_eq!(listing.table().entry_count(), 4);
        assert!(listing.table().continues(&before));

        take(&mut listing, 2, &["f/a"]).unwrap();
        let after = listing.table();
        assert!(!after.continues(&before));
        assert_eq!(after.ids().map(|entry| after.name(entry)).collect::<Vec<_>>(), ["f", "a"]);
        for old in before.ids() {
            assert_eq!(after.index_of(old), None);
        }
        assert_eq!(after.ids().next().map(EntryId::get), Some(4));
    }

    /// The table that a snapshot has does not change under it, whatever is added
    /// and whichever folder turns out to be listed after all.
    #[test]
    fn a_table_that_was_handed_out_stays_as_it_is() {
        let mut listing = listing(EntryArrangement::InFolders);
        take(&mut listing, 1, &["f/a"]).unwrap();
        let before = listing.table().clone();
        let folder = before.ids().next().unwrap();
        assert_eq!(before.entry_ref(folder), None);
        for _ in 0..3 {
            take(&mut listing, 1, &vec!["x"; 3000]).unwrap();
        }
        take(&mut listing, 1, &["f/"]).unwrap();

        assert_eq!((before.entry_count(), before.entry_ref(folder)), (2, None));
        let after = listing.table();
        assert_eq!(after.entry_count(), 2 + 9000);
        assert!(after.entry_ref(folder).is_some());
        assert_eq!(after.revised_since(&before), [folder]);
        assert_eq!(after.totals().directories, 1);
        assert_eq!(after.totals().rows, 9002);
    }

    #[test]
    fn a_listing_longer_than_there_are_numbers_is_refused_and_keeps_what_it_has() {
        for arrangement in [EntryArrangement::InFolders, EntryArrangement::SideBySide] {
            let mut listing = listing(arrangement);
            listing.leave_room_for_three();
            assert_eq!(take(&mut listing, 1, &["a", "b", "c", "d"]), Err(TableFull));
            assert_eq!(listing.table().entry_count(), 3);
            let last = listing.table().ids().last().unwrap();
            assert!(last.get().checked_add(1).is_some_and(|with_the_root| with_the_root < u32::MAX));
        }
        let mut listing = listing(EntryArrangement::SideBySide);
        assert_eq!(listing.take(JobId(1), vec![entry_record(u64::from(u32::MAX), "a")]), Err(TableFull));
    }
}
