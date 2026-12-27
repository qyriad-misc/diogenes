//! From the records of a listing to the rows of a table: which folder each entry
//! is in, and what of it is kept (0003 "Consequences"; 0007 D5). No thread and no
//! clock; a derivation worker drives it.

use std::collections::HashMap;
use std::collections::hash_map::{DefaultHasher, RandomState};
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::Arc;

use diogenes_archive_model::{ArchiveReported, EntryEncryption, EntryKind, EntryMetadata, EntryRecord, EntryTimestamp, EntryTimestampZone};
use diogenes_job_proto::JobEntryBatch;
use diogenes_ui_model::{CellValueType, CollectionDeclaration, ColumnId};

use super::table::TableFull;
use super::{EntryId, EntryRow, EntryRowKind, EntryTable, NameCollations};
use crate::StoredCellValue;
use crate::job::{JobId, JobTimestamp, JobUnlistedFolderLimit};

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
    ///
    /// Not so many as an archive likes: past
    /// [`StoreTuning::unlisted_folder_rows`](crate::StoreTuning::unlisted_folder_rows) none
    /// gets one, until the archive is listed anew. What is in such a folder is then under the
    /// deepest one that has a row, with the rest of its path as its name (0036 section 6).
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
    /// The two orders of names that a person chooses between. A platform with an order of its own replaces both, and
    /// never one.
    pub collations: NameCollations,
    /// The machine's zone, for times without one.
    pub wall_clock: Arc<dyn ArchiveWallClock>,
}

impl EntryPresentation {
    /// These columns, arranged as declared, in the
    /// [portable orders](NameCollations::portable), with zone-less times
    /// [read as UTC](WallClockInUtc).
    pub fn new(facts: impl IntoIterator<Item = (ColumnId, EntryFact)>) -> Self {
        Self {
            facts: facts.into_iter().collect(),
            arrangement: EntryArrangement::AsDeclared,
            collations: NameCollations::portable(),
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
    unlisted_folder_rows: JobUnlistedFolderLimit,
}

/// Which row is which folder, and how many of them the archive does not list.
#[derive(Debug)]
struct FolderIndex {
    /// Of folders only, and of a path no more than its hash: a path may go through as many folders
    /// as it has letters, and each of those has a path of its own.
    known: HashMap<FolderPathHash, KnownFolder>,
    root: FolderPathHasher,
    /// Where the last entry was, because the next one is mostly there too. It stays right: the only
    /// row for a folder that is made without asking for another way is that entry's own, and that is
    /// inside.
    last: Option<WayToFolder>,
    limit: JobUnlistedFolderLimit,
    /// How many have been read, this one among them.
    entries: u64,
    /// Rows for folders that no entry stands for, so far.
    unlisted: u64,
    /// There is no row for such a folder from here on, whatever comes (0036 section 6).
    limit_passed: Option<UnlistedFolderLimitPassed>,
}

/// How far a listing had got when it named more unlisted folders than get a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UnlistedFolderLimitPassed {
    /// Those that have one.
    pub folders: u64,
    /// The entries there were, the one that went too far among them.
    pub entries: u64,
}

#[derive(Debug, Clone, Copy)]
struct KnownFolder {
    entry: EntryId,
    /// The archive has an entry for it, and not only for what is in it.
    archived: bool,
}

/// The rows on the way to a folder, as far as there are any.
#[derive(Debug)]
struct WayToFolder {
    path: String,
    /// The deepest folder of the path that has a row; it is the path's own if `rest` is `None`.
    /// `None`: the root.
    deepest: Option<EntryId>,
    /// Where in the path the first part begins that has no row.
    rest: Option<usize>,
    hasher: FolderPathHasher,
}

/// Stands for a folder's path in the index. 128 bits under keys that nobody outside knows, so an
/// archive cannot be made to have two folders with the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct FolderPathHash(u64, u64);

/// Goes down a path by its parts, and knows at each what it has come through.
#[derive(Debug, Clone)]
struct FolderPathHasher(DefaultHasher, DefaultHasher);

impl FolderPathHasher {
    fn at_root() -> Self {
        // Each has keys of its own.
        Self(RandomState::new().build_hasher(), RandomState::new().build_hasher())
    }

    fn enter(&mut self, part: &str) {
        // A `str` marks its end, so "a", "b" is not "ab".
        part.hash(&mut self.0);
        part.hash(&mut self.1);
    }

    fn hash(&self) -> FolderPathHash {
        FolderPathHash(self.0.finish(), self.1.finish())
    }

    fn hash_inside(&self, part: &str) -> FolderPathHash {
        let mut inside = self.clone();
        inside.enter(part);
        inside.hash()
    }
}

impl EntryListing {
    pub fn new(declaration: &CollectionDeclaration, presentation: EntryPresentation, unlisted_folder_rows: JobUnlistedFolderLimit) -> Self {
        Self {
            columns: declaration.columns.iter().map(|column| column.id).collect(),
            table: presentation.empty_table(declaration),
            listing: None,
            folders: presentation.uses_folders(declaration).then(|| FolderIndex::new(unlisted_folder_rows)),
            unlisted_folder_rows,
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
                self.folders = self.folders.is_some().then(|| FolderIndex::new(self.unlisted_folder_rows));
            }
            self.listing = Some(listing);
            self.table.begin_listing(listing);
        }
        let mut cells = Vec::with_capacity(self.columns.len());
        for record in &batch {
            if let Err(full) = self.add(record, &mut cells) {
                self.table.cut_short();
                return Err(full);
            }
        }
        Ok(())
    }

    /// What the archive says otherwise in these entries' own headers, by where the listing has them
    /// (0037 item 4.7). `false`: nothing that is in the table has changed by it.
    pub fn mark_in_doubt(&mut self, listing: JobId, ordinals: impl IntoIterator<Item = u64>) -> bool {
        // Of a listing that another has taken the place of nothing is shown.
        self.listing == Some(listing) && self.table.mark_in_doubt(ordinals)
    }

    /// Where the listing that is in the table went past the limit on rows for unlisted folders, if
    /// it did.
    pub fn unlisted_folder_limit_passed(&self) -> Option<UnlistedFolderLimitPassed> {
        self.folders.as_ref().and_then(|folders| folders.limit_passed)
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
        folders.entries += 1;

        // The archive's own root, "/" or "./", has a row like any other, because it
        // can be extracted. It contains nothing.
        let Some((inside, name)) = folder_and_name(whole) else {
            self.table.push(&row(None, path))?;
            return Ok(());
        };
        let way = folders.way_to(inside, &mut self.table, self.columns.len())?;
        let parent = way.deepest;
        if way.rest.is_some() {
            self.table.has_passed_a_folder_over();
        }
        let shown_name = match way.rest {
            None => name,
            Some(rest) => &whole[rest..offset_in(whole, name) + name.len()],
        };
        if kind != EntryRowKind::Directory {
            self.table.push(&row(parent, shown_name))?;
            return Ok(());
        }
        let hash = way.hasher.hash_inside(name);
        match folders.known.get_mut(&hash) {
            // Its contents came before it. It has a row, which now gets its values.
            Some(known) if !known.archived => {
                self.table.revise(known.entry, &row(parent, shown_name))?;
                known.archived = true;
                folders.unlisted -= 1;
            }
            // The archive lists it twice. Both are entries, and both have a row;
            // what is in it is in the first.
            Some(_) => {
                self.table.push(&row(parent, shown_name))?;
            }
            None => {
                let entry = self.table.push(&row(parent, shown_name))?;
                folders.known.insert(hash, KnownFolder { entry, archived: true });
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
            Some((&path[..offset_in(path, last)], last))
        }
        ordinary => Some(ordinary),
    }
}

/// The parts of a path that say something: not "" and not ".". `..` is a name like
/// any other, because a path is shown here and not followed.
pub(super) fn components(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|component| !matches!(*component, "" | "."))
}

/// Where `part`, which was taken out of `path`, begins in it.
fn offset_in(path: &str, part: &str) -> usize {
    part.as_ptr() as usize - path.as_ptr() as usize
}

impl FolderIndex {
    fn new(limit: JobUnlistedFolderLimit) -> Self {
        Self { known: HashMap::new(), root: FolderPathHasher::at_root(), last: None, limit, entries: 0, unlisted: 0, limit_passed: None }
    }

    /// The way to the folder of this path, after a row was made for every part of it that had
    /// none, or for as many as may be.
    fn way_to(&mut self, path: &str, table: &mut EntryTable, columns: usize) -> Result<&WayToFolder, TableFull> {
        let way = match self.last.take().filter(|last| last.path == path) {
            Some(last) => last,
            None => self.find_way_to(path, table, columns)?,
        };
        Ok(self.last.insert(way))
    }

    fn find_way_to(&mut self, path: &str, table: &mut EntryTable, columns: usize) -> Result<WayToFolder, TableFull> {
        let mut hasher = self.root.clone();
        let parts: Vec<_> = components(path)
            .map(|name| {
                hasher.enter(name);
                (hasher.hash(), name)
            })
            .collect();

        // From the deepest up. Mostly that has a row; and past the limit one may have a row although
        // the one above it has none.
        let known = parts.iter().enumerate().rev().find_map(|(at, (hash, _))| self.known.get(hash).map(|known| (at, known.entry)));
        let (mut deepest, mut next) = known.map_or((None, 0), |(at, entry)| (Some(entry), at + 1));
        // A loop and not a recursion: a path may have as many parts as it has letters.
        while let Some((hash, name)) = parts.get(next)
            && self.may_have_one_more()
        {
            let nothing_known = vec![StoredCellValue::Absent; columns];
            let entry = table.push(&EntryRow { parent: deepest, kind: EntryRowKind::Directory, name, cells: &nothing_known, archived: None })?;
            self.known.insert(*hash, KnownFolder { entry, archived: false });
            self.unlisted += 1;
            deepest = Some(entry);
            next += 1;
        }
        let rest = parts.get(next).map(|(_, name)| offset_in(path, name));
        Ok(WayToFolder { path: path.to_owned(), deepest, rest, hasher })
    }

    /// One more row for a folder that the archive does not list. The first "no" is the last answer.
    fn may_have_one_more(&mut self) -> bool {
        if self.limit_passed.is_none() && !self.limit.allows(self.unlisted + 1, self.entries) {
            self.limit_passed = Some(UnlistedFolderLimitPassed { folders: self.unlisted, entries: self.entries });
        }
        self.limit_passed.is_none()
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
    use super::super::table::ListedEntries;
    use super::*;
    use crate::testing::{COLLECTION, SYNTHETIC_APP, entry_record};

    fn listing(arrangement: EntryArrangement) -> EntryListing {
        assert_eq!(SYNTHETIC_APP.collections[0].id, COLLECTION);
        let presentation = EntryPresentation { arrangement, ..EntryPresentation::new([(crate::testing::COLUMN_NAME, EntryFact::Name)]) };
        EntryListing::new(&SYNTHETIC_APP.collections[0], presentation, JobUnlistedFolderLimit::default())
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

    // ---- more unlisted folders than get a row ------------------------------------------------

    fn at_most(folders: u64) -> EntryListing {
        let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new([(crate::testing::COLUMN_NAME, EntryFact::Name)]) };
        let limit = JobUnlistedFolderLimit::AtMost { always: folders, for_each_entry: 0 };
        EntryListing::new(&SYNTHETIC_APP.collections[0], presentation, limit)
    }

    /// The names of a row and of those above it.
    fn read_off(table: &EntryTable, entry: EntryId) -> Vec<&str> {
        let mut names: Vec<_> = std::iter::successors(Some(entry), |entry| table.parent(*entry)).map(|entry| table.name(entry)).collect();
        names.reverse();
        names
    }

    /// Every row, as `folder > folder > name`, with a `?` where the archive has no such entry.
    fn rows(listing: &EntryListing) -> Vec<String> {
        let table = listing.table();
        let row = |entry| read_off(table, entry).join(" > ") + if table.entry_ref(entry).is_none() { " ?" } else { "" };
        table.ids().map(row).collect()
    }

    #[test]
    fn past_the_limit_an_entry_is_under_the_deepest_folder_that_has_a_row() {
        for (folders, paths, expected) in [
            // The limit is passed in the middle of a path.
            (2, &["a/b/c/d/x"][..], &["a ?", "a > b ?", "a > b > c/d/x"][..]),
            // None gets a row afterwards, though its path is short; what has one goes on having it.
            (2, &["a/b/c/x", "e/y", "a/z", "a/b/w"], &["a ?", "a > b ?", "a > b > c/x", "e/y", "a > z", "a > b > w"]),
            // None at all, and the root's own entries.
            (0, &["x", "a/y", "./", "/b//c/./z"], &["x", "a/y", "./", "b//c/./z"]),
            // A folder that is listed after what is in it, and what comes then.
            (0, &["a/x", "a/", "a/y"], &["a/x", "a", "a > y"]),
            // The entry before it was in a folder below, which had to do without.
            (0, &["a/b/x", "a/", "a/b/y"], &["a/b/x", "a", "a > b/y"]),
            // One in the middle that is listed is under its name's rest too, and contains.
            (0, &["a/b/c/", "a/b/c/x", "a/b/c/d/y"], &["a/b/c", "a/b/c > x", "a/b/c > d/y"]),
            // And stays the deepest, when one above it is listed as well.
            (0, &["a/b/c/", "a/", "a/b/c/x", "a/b/y"], &["a/b/c", "a", "a/b/c > x", "a > b/y"]),
            // Twice, with other parts that say nothing. What is in it is in the first.
            (0, &["a/b/", "a//b/./", "a/b/x"], &["a/b", "a//b", "a/b > x"]),
            // Names that a disk may take for the same are not.
            (1, &["a/x", "A/x", "\u{e9}/x", "e\u{301}/x", "a/y"], &["a ?", "a > x", "A/x", "\u{e9}/x", "e\u{301}/x", "a > y"]),
            // Nor are two paths whose parts end elsewhere.
            (0, &["ab/", "a/b/", "ab/x", "a/b/x"], &["ab", "a/b", "ab > x", "a/b > x"]),
            // A file is no folder, and `..` is a name.
            (0, &["a", "a/x", "a/../y"], &["a", "a/x", "a/../y"]),
        ] {
            let mut listing = at_most(folders);
            take(&mut listing, 1, paths).unwrap();
            assert_eq!(rows(&listing), expected, "at most {folders}: {paths:?}");
        }
    }

    /// One that is listed after all no longer counts, until the limit was passed: then it is too late.
    #[test]
    fn a_folder_that_is_listed_later_makes_room_for_another() {
        let mut listing = at_most(1);
        take(&mut listing, 1, &["a/x", "a/", "b/x", "b/", "c/d/x"]).unwrap();
        assert_eq!(rows(&listing), ["a", "a > x", "b", "b > x", "c ?", "c > d/x"]);
        assert_eq!(listing.unlisted_folder_limit_passed(), Some(UnlistedFolderLimitPassed { folders: 1, entries: 5 }));
        take(&mut listing, 1, &["c/", "e/x"]).unwrap();
        assert_eq!(rows(&listing)[4..], ["c", "c > d/x", "e/x"]);
    }

    /// Four for each entry, of those that have been read.
    #[test]
    fn the_limit_grows_with_the_entries_and_is_not_passed_by_an_honest_tree() {
        let mut listing = listing(EntryArrangement::InFolders);
        for n in 0..5_000 {
            take(&mut listing, 1, &[&format!("{n}/a/b/c/x")]).unwrap();
        }
        assert_eq!((listing.unlisted_folder_limit_passed(), listing.table().entry_count()), (None, 25_000));
        take(&mut listing, 1, &["y/a/b/c/d/e/f"]).unwrap();
        assert_eq!(listing.unlisted_folder_limit_passed(), Some(UnlistedFolderLimitPassed { folders: 20_004, entries: 5_001 }));
        assert_eq!(rows(&listing).last().unwrap(), "y > a > b > c > d/e/f");
    }

    /// The next listing of the same document has all of its rows again, and its own limit.
    #[test]
    fn listed_again_the_limit_begins_anew() {
        let mut listing = at_most(2);
        take(&mut listing, 1, &["a/b/c/x", "d/"]).unwrap();
        assert!(listing.unlisted_folder_limit_passed().is_some());
        take(&mut listing, 2, &["d/b/x"]).unwrap();
        assert_eq!(rows(&listing), ["d ?", "d > b ?", "d > b > x"]);
        assert_eq!(listing.unlisted_folder_limit_passed(), None);
        take(&mut listing, 2, &["a/x"]).unwrap();
        assert_eq!(rows(&listing)[3..], ["a/x"]);
        assert_eq!(listing.unlisted_folder_limit_passed(), Some(UnlistedFolderLimitPassed { folders: 2, entries: 2 }));
    }

    /// Paths of few names, so that all of it happens: against a reading of the rule that keeps every
    /// path and looks through all of them.
    #[test]
    fn whatever_the_order_each_entry_is_where_the_rule_says() {
        let mut random = 1_u64;
        let mut below = move |limit: u64| {
            random = random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (random >> 33) % limit
        };
        for round in 0..3_000 {
            let limit = below(6);
            let mut listing = at_most(limit);
            let mut folders: Vec<(String, Option<EntryId>)> = vec![(String::new(), None)];
            for _ in 0..12 {
                let parts: Vec<_> = (0..=below(5)).map(|_| ["a", "b", "c"][below(3) as usize]).collect();
                let (whole, is_folder) = (parts.join("/"), below(3) == 0);
                let path = if is_folder { format!("{whole}/") } else { whole.clone() };
                let had = listing.table().clone();
                take(&mut listing, 1, &[&path]).unwrap();
                let table = listing.table();
                let new: Vec<_> = table.ids().skip(had.entry_count() as usize).collect();

                for entry in new.iter().filter(|entry| table.entry_ref(**entry).is_none()) {
                    folders.push((read_off(table, *entry).join("/"), Some(*entry)));
                }
                // If there is none, this was a folder that had a row.
                let Some(entry) = new.last().filter(|entry| table.entry_ref(**entry).is_some()) else {
                    assert!(is_folder && folders.iter().any(|(folder, _)| *folder == whole), "{round}: {path}");
                    continue;
                };
                assert_eq!(read_off(table, *entry).join("/"), whole, "{round}: its path can be read off");
                let around = folders.iter().filter(|(folder, _)| folder.is_empty() || whole.strip_prefix(&**folder).is_some_and(|rest| rest.starts_with('/')));
                let deepest = around.max_by_key(|(folder, _)| folder.len()).unwrap();
                assert_eq!(table.parent(*entry), deepest.1, "{round}: {path} is under {:?}", deepest.0);
                if is_folder && !folders.iter().any(|(folder, _)| *folder == whole) {
                    folders.push((whole, Some(*entry)));
                }
            }
            let unlisted = listing.table().ids().filter(|entry| listing.table().entry_ref(*entry).is_none()).count();
            assert!(unlisted as u64 <= limit, "{round}: {unlisted} of {limit}");
        }
    }

    /// The store hears no remark of a listing that another has taken the place of. If one is on its way to the
    /// worker by then, the entry with the same number is another one.
    #[test]
    fn a_remark_on_an_entry_of_an_earlier_listing_marks_none_of_this_one() {
        let mut listing = listing(EntryArrangement::InFolders);
        take(&mut listing, 1, &["a", "b"]).unwrap();
        take(&mut listing, 2, &["c", "d"]).unwrap();
        assert!(!listing.mark_in_doubt(JobId(1), [0, 1]) && listing.table().ids().all(|entry| !listing.table().is_in_doubt(entry)));
        assert!(listing.mark_in_doubt(JobId(2), [1]) && !listing.mark_in_doubt(JobId(2), [1, 9]));
        assert!(listing.table().ids().map(|entry| listing.table().is_in_doubt(entry)).eq([false, true]));
    }

    #[test]
    fn a_listing_longer_than_there_are_numbers_is_refused_and_keeps_what_it_has() {
        for arrangement in [EntryArrangement::InFolders, EntryArrangement::SideBySide] {
            let mut listing = listing(arrangement);
            listing.leave_room_for_three();
            assert_eq!(take(&mut listing, 1, &["a", "b", "c", "d"]), Err(TableFull));
            assert_eq!(listing.table().entry_count(), 3);
            assert_eq!(listing.table().listed(), ListedEntries { listing: Some(JobId(1)), entries: 3, is_cut_short: true });
            let last = listing.table().ids().last().unwrap();
            assert!(last.get().checked_add(1).is_some_and(|with_the_root| with_the_root < u32::MAX));
        }
        let mut listing = listing(EntryArrangement::SideBySide);
        assert_eq!(listing.take(JobId(1), vec![entry_record(u64::from(u32::MAX), "a")]), Err(TableFull));
    }
}
