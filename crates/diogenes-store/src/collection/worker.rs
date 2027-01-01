//! The threads that derivations run on (0003 D7.3, D7.4).
//!
//! Two for each collection of each open document. The first takes requests in the
//! order they come and turns records into columns at once, because a batch is
//! megabytes and a listing sends hundreds in a second. The second makes snapshots,
//! one at a time, of whatever the first has got to, and at most one in a cadence.
//! With one thread for both, batches would lie in the queue for as long as a sort
//! takes, and the table exists so that they need not.
//!
//! Neither is ever the UI thread, so this file may wait and may read a clock.
#![expect(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "these are the derivation threads (0003 D7.3): waiting is what they do between requests, and nothing here is called by `update`"
)]

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use diogenes_archive_model::EntryRef;
use diogenes_ui_model::{AppDefinition, CollectionId};

use super::{CollectionPresenter, CollectionSnapshot, DerivationBasis, DerivationEpoch, DerivationRequest, EntryId, EntryListing, EntryPresentation, EntryTable, NameCollations, SelectedRows, SelectionRef, UnlistedFolderLimitPassed, carried_over};
use crate::job::{JobId, JobUnlistedFolderLimit};
use crate::fact::FactThreads;
use crate::{DocumentId, FactRequest, Message, StoreFactSource, StoreInbox, StoreTuning};

/// Does the store's [`Effect::Derive`](crate::Effect::Derive): turns the records of
/// a listing into snapshots, sorts them, carries the selection over, and posts the
/// results to the store's inbox (0003 D7).
///
/// An application's effect executor owns one, made before the store with the same
/// inbox, and passes every request on. Nothing here waits, so all of it may be
/// called on the UI thread, where an executor is.
///
/// The rows of a listing appear while it runs: the first as soon as there are any,
/// and then once in [`StoreTuning::listing_cadence`] (0003 D7.4). Another order is
/// not held back by the cadence, and whatever is being made for an older one is
/// given up. Dropping this ends the threads as soon as each is done with what it is
/// doing.
#[derive(Debug)]
pub struct DerivationWorkers {
    definition: &'static AppDefinition,
    presentation: EntryPresentation,
    cadence: Duration,
    unlisted_folder_rows: JobUnlistedFolderLimit,
    inbox: StoreInbox,
    running: BTreeMap<(DocumentId, CollectionId), RunningDerivations>,
    facts: FactThreads,
}

/// The two threads of one collection.
#[derive(Debug)]
struct RunningDerivations {
    requests: Sender<DerivationRequest>,
    /// One of them has, and nothing more comes of them.
    have_panicked: Arc<AtomicBool>,
    /// The last that they were given anything of.
    listing: Option<JobId>,
}

impl DerivationWorkers {
    /// None are running until a document asks for something. `facts` says what a definition's fact sheets
    /// show; [`NoFactSource`](crate::NoFactSource) if it has none.
    ///
    /// # Panics
    ///
    /// If `presentation` does not say what a column of the listed collection, the
    /// first declared, shows, or says something of another type than it is declared
    /// with. Both are mistakes in the application's own code.
    pub fn new(
        definition: &'static AppDefinition,
        presentation: EntryPresentation,
        facts: Arc<dyn StoreFactSource>,
        inbox: StoreInbox,
        tuning: &StoreTuning,
    ) -> Self {
        if let Some(listed) = definition.collections.first() {
            presentation.assert_covers(listed);
        }
        Self {
            definition,
            presentation,
            cadence: tuning.listing_cadence,
            unlisted_folder_rows: tuning.unlisted_folder_rows,
            facts: FactThreads::new(facts, inbox.clone()),
            inbox,
            running: BTreeMap::new(),
        }
    }

    /// Passes a request on to the threads of its collection. They answer with
    /// [`Message::SnapshotDerived`], or [`Message::DerivationFailed`], and say with
    /// [`Message::UnlistedFoldersWithoutRows`] if an archive names more folders than get a row.
    pub fn submit(&mut self, request: DerivationRequest) {
        let basis = match &request {
            DerivationRequest::Ingest { basis, .. } | DerivationRequest::MarkInDoubt { basis, .. } | DerivationRequest::Present(basis) | DerivationRequest::ProjectSelection { basis, .. } => basis,
            DerivationRequest::Forget { document } => {
                self.running.retain(|(of, _), _| of != document);
                self.facts.forget_all_of(*document);
                return;
            }
            DerivationRequest::ForgetFacts { document, part } => return self.facts.forget(*document, *part),
        };
        let key @ (document, collection) = (basis.document, basis.collection);
        let failed = |because: String| Message::DerivationFailed { document, collection, because };

        let worker = match self.running.entry(key) {
            Entry::Occupied(running) => running.into_mut(),
            Entry::Vacant(vacant) => {
                let Some(declaration) = self.definition.collections.iter().find(|declared| declared.id == collection) else {
                    let because = "the definition its workers were given does not declare it, so it stays empty; give them the store's".to_owned();
                    return self.inbox.post(failed(because));
                };
                let listing = EntryListing::new(declaration, self.presentation.clone(), self.unlisted_folder_rows);
                match start(listing, self.presentation.collations.clone(), self.cadence, self.inbox.clone(), key) {
                    Ok(worker) => vacant.insert(worker),
                    Err(error) => {
                        let because = format!("no thread could be started to work on it ({error}); it stays as it is. Open the archive again");
                        return self.inbox.post(failed(because));
                    }
                }
            }
        };
        if let DerivationRequest::Ingest { listing, .. } = &request
            && worker.listing.replace(*listing) != Some(*listing)
            && worker.have_panicked.load(Ordering::Acquire)
        {
            // They said so of an earlier listing, and somebody waits for this one.
            self.inbox.post(failed("a thread that works on it panicked while an earlier listing was shown, so there are no rows of this one. Close the archive, and open it again".to_owned()));
        }
        // An error: that thread has ended, and has said why.
        let _ = worker.requests.send(request);
    }

    /// Has facts worked out, for [`Effect::DeriveFacts`](crate::Effect::DeriveFacts), on a thread that each
    /// part in view has. Answered with [`Message::FactsDerived`], or [`Message::FactsNotDerived`] if the source
    /// panics; not at all if the part is asked for something newer meanwhile.
    pub fn derive_facts(&mut self, request: FactRequest) {
        self.facts.submit(request);
    }

    /// Turns a selection into the entries a job is given, in the archive's order, on
    /// a thread of its own, and calls `then` with them there (0003 D1.3; 0007 D5).
    ///
    /// A selected folder stands for everything in it that is in the snapshot, itself
    /// included if the archive has an entry for it, and also if its row is not under
    /// the folder's because that was listed later (0047 item 5); what a filter hides is not in
    /// the snapshot (0003 D6.3). In one list of finds
    /// ([`FoundRowsLayout::InOneList`](super::FoundRowsLayout::InOneList)) it stands for everything in it that the archive has: nothing
    /// there says that something is hidden (0061 section 4). So it does in folders, if the filter says so
    /// ([`FolderOnTheWay::IsTheWholeFolder`](super::FolderOnTheWay::IsTheWholeFolder)). Where entries are shown side by side, a folder's
    /// row is that entry and no more. Each entry comes once.
    ///
    /// There is no such call on [`SelectionRef`], which an application holds inside
    /// `update`: this is O(selected).
    ///
    /// # Errors
    ///
    /// If no thread can be started. `then` is dropped: whoever waits for the job
    /// must be told that it was not started.
    pub fn resolve(&self, selection: SelectionRef, then: impl FnOnce(Vec<EntryRef>) + Send + 'static) -> std::io::Result<()> {
        thread::Builder::new().name("diogenes-resolve".to_owned()).spawn(move || then(entries_of(&selection))).map(drop)
    }
}

/// See [`DerivationWorkers::resolve`].
fn entries_of(selection: &SelectionRef) -> Vec<EntryRef> {
    let table = selection.snapshot.table();
    let entries = everything_selected(&selection.snapshot, &selection.by_parent);
    let mut refs: Vec<_> = entries.into_iter().filter_map(|entry| table.entry_ref(entry)).collect();
    refs.sort_by_key(|entry| entry.ordinal);
    refs
}

/// These rows, and whatever of the snapshot is in them if they are folders, wherever its row is; of a search whose folders are whole
/// ([`FilterSpec::has_whole_folders`](super::FilterSpec::has_whole_folders)), whatever of the table is in them, which its rows do not show. Each once.
/// O(selected); of a listing with more unlisted folders than get a row, and of such a search with a folder selected, O(n), however many
/// the folders are.
pub(crate) fn everything_selected(snapshot: &CollectionSnapshot, rows: &SelectedRows) -> Vec<EntryId> {
    let table = snapshot.table();
    let mut entries = Vec::new();
    // A folder and something in it may both have been selected.
    let mut is_taken = vec![false; table.entry_count() as usize];
    let mut take = |entry: EntryId, entries: &mut Vec<EntryId>| {
        if let Some(taken) = table.index_of(entry).map(|index| &mut is_taken[index])
            && !std::mem::replace(taken, true)
        {
            entries.push(entry);
        }
    };
    for (parent, rows) in rows.iter() {
        let siblings = snapshot.children_of(*parent);
        for range in rows.iter() {
            siblings[range.start.get() as usize..range.end.get() as usize].iter().for_each(|entry| take(*entry, &mut entries));
        }
    }
    let are_whole = snapshot.filter().has_whole_folders();
    if are_whole || table.passes_folders_over() {
        let folders: Vec<_> = entries.iter().copied().filter(|entry| table.can_contain(*entry)).collect();
        if !folders.is_empty() {
            let inside = table.is_in_one_of(&folders).into_iter().enumerate().filter(|(_, is_inside)| *is_inside);
            // What a filter hides stays out where a folder is what is shown of it.
            inside.map(|(index, _)| table.id_at(index)).filter(|entry| are_whole || snapshot.locate(*entry).is_some()).for_each(|entry| take(entry, &mut entries));
        }
        return entries;
    }
    let mut next = 0;
    while let Some(entry) = entries.get(next).copied() {
        if table.can_contain(entry) {
            snapshot.children_of(Some(entry)).iter().for_each(|inside| take(*inside, &mut entries));
        }
        next += 1;
    }
    entries
}

/// What the first thread has got to, for the second.
#[derive(Debug)]
struct Wanted {
    /// The table as it now is, and how it is to be presented. `None` before the
    /// first request.
    latest: Option<(EntryTable, DerivationBasis)>,
    /// There is something in it that no snapshot has.
    is_new: bool,
    /// It is wanted now, and not when the cadence allows.
    at_once: bool,
    /// The first thread has ended, and nothing more will be wanted.
    over: bool,
}

#[derive(Debug)]
struct Exchange {
    wanted: Mutex<Wanted>,
    changed: Condvar,
}

impl Exchange {
    fn wanted(&self) -> MutexGuard<'_, Wanted> {
        // Every statement that writes to it leaves it whole.
        self.wanted.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, how: impl FnOnce(&mut Wanted)) {
        how(&mut self.wanted());
        self.changed.notify_one();
    }

    /// Is a snapshot of this epoch no longer worth finishing?
    fn is_overtaken(&self, epoch: DerivationEpoch) -> bool {
        let wanted = self.wanted();
        wanted.over || wanted.latest.as_ref().is_some_and(|(_, basis)| basis.epoch > epoch)
    }

    /// Waits until there is something to present, and until `due` unless it is
    /// wanted at once. `None`: never again.
    fn next(&self, due: Option<Instant>) -> Option<(EntryTable, DerivationBasis)> {
        let mut wanted = self.wanted();
        loop {
            if wanted.over {
                return None;
            }
            let early = due.map(|due| due.saturating_duration_since(Instant::now())).filter(|early| !early.is_zero());
            wanted = match early {
                Some(early) if wanted.is_new && !wanted.at_once => {
                    self.changed.wait_timeout(wanted, early).unwrap_or_else(PoisonError::into_inner).0
                }
                _ if !wanted.is_new => self.changed.wait(wanted).unwrap_or_else(PoisonError::into_inner),
                _ => {
                    (wanted.is_new, wanted.at_once) = (false, false);
                    return wanted.latest.clone();
                }
            };
        }
    }
}

/// Which collection two threads work for, and how they reach the store. Tells the
/// store if the thread that has it panics: the rows would otherwise stand still and
/// nobody know why.
#[derive(Debug, Clone)]
struct Correspondent {
    inbox: StoreInbox,
    /// Shared with [`RunningDerivations`].
    have_panicked: Arc<AtomicBool>,
    document: DocumentId,
    collection: CollectionId,
}

impl Correspondent {
    fn failed(&self, because: impl Into<String>) {
        self.inbox.post(Message::DerivationFailed { document: self.document, collection: self.collection, because: because.into() });
    }
}

impl Drop for Correspondent {
    fn drop(&mut self) {
        if thread::panicking() {
            self.have_panicked.store(true, Ordering::Release);
            self.failed("a thread that works on it has panicked, which is a mistake in it; its rows stay as they are. Open the archive again");
        }
    }
}

fn start(
    listing: EntryListing,
    collations: NameCollations,
    cadence: Duration,
    inbox: StoreInbox,
    (document, collection): (DocumentId, CollectionId),
) -> std::io::Result<RunningDerivations> {
    let have_panicked = Arc::new(AtomicBool::new(false));
    let store = Correspondent { inbox, have_panicked: Arc::clone(&have_panicked), document, collection };
    let exchange = Arc::new(Exchange { wanted: Mutex::new(Wanted { latest: None, is_new: false, at_once: false, over: false }), changed: Condvar::new() });
    let (requests, received) = mpsc::channel();

    let presenter = CollectionPresenter::new(collations);
    let (its_store, its_exchange) = (store.clone(), Arc::clone(&exchange));
    thread::Builder::new().name("diogenes-present".to_owned()).spawn(move || present(presenter, &its_store, &its_exchange, cadence))?;

    // It ends the other when it ends, by whatever way. If it is never started, the
    // closure is dropped, and that ends it too.
    let ends_the_other = EndsTheOther(exchange);
    thread::Builder::new().name("diogenes-ingest".to_owned()).spawn(move || ingest(listing, &store, &ends_the_other.0, &received))?;
    Ok(RunningDerivations { requests, have_panicked, listing: None })
}

#[derive(Debug)]
struct EndsTheOther(Arc<Exchange>);

impl Drop for EndsTheOther {
    fn drop(&mut self) {
        self.0.change(|wanted| wanted.over = true);
    }
}

fn ingest(mut listing: EntryListing, store: &Correspondent, exchange: &Exchange, requests: &Receiver<DerivationRequest>) {
    // The listing that has more than there is room for. The next one begins the table anew.
    let mut too_long = None;
    // The listing of which the store has heard that it names more folders than get a row.
    let mut said_limit_passed = None;
    while let Ok(request) = requests.recv() {
        match request {
            DerivationRequest::Ingest { basis, listing: job, batch } => {
                if too_long == Some(job) {
                    continue;
                }
                if listing.take(job, batch).is_err() {
                    too_long = Some(job);
                    store.failed(format!(
                        "the archive has more entries than can be shown (at most {}, folders included). The first {} are; the rest are left out",
                        u32::MAX - 1,
                        listing.table().entry_count(),
                    ));
                }
                if let Some(UnlistedFolderLimitPassed { folders, entries }) = listing.unlisted_folder_limit_passed()
                    && said_limit_passed != Some(job)
                {
                    said_limit_passed = Some(job);
                    let (document, collection) = (store.document, store.collection);
                    store.inbox.post(Message::UnlistedFoldersWithoutRows { document, collection, folders, entries });
                }
                exchange.change(|wanted| {
                    wanted.latest = Some((listing.table().clone(), basis));
                    wanted.is_new = true;
                });
            }
            DerivationRequest::MarkInDoubt { basis, listing: job, remarks } => {
                if listing.mark_in_doubt(job, remarks.iter().map(|remark| remark.ordinal)) {
                    exchange.change(|wanted| {
                        wanted.latest = Some((listing.table().clone(), basis));
                        wanted.is_new = true;
                    });
                }
            }
            DerivationRequest::Present(basis) => {
                exchange.change(|wanted| {
                    wanted.latest = Some((listing.table().clone(), basis));
                    (wanted.is_new, wanted.at_once) = (true, true);
                });
            }
            DerivationRequest::ProjectSelection { basis, derived } => {
                let derived = carried_over(&basis, derived.snapshot, derived.change);
                let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
                // The next snapshot begins from the newer selection too.
                exchange.change(|wanted| {
                    if let Some((_, latest)) = &mut wanted.latest {
                        *latest = basis;
                    }
                });
                store.inbox.post(Message::SnapshotDerived { document, collection, epoch, derived });
            }
            // For the thread and not for its work: `submit` lets go of the sender.
            DerivationRequest::Forget { .. } | DerivationRequest::ForgetFacts { .. } => return,
        }
    }
}

fn present(mut presenter: CollectionPresenter, store: &Correspondent, exchange: &Exchange, cadence: Duration) {
    let mut due = None;
    while let Some((table, basis)) = exchange.next(due) {
        let Ok(presented) = presenter.present(&table, &basis, &|| exchange.is_overtaken(basis.epoch)) else { continue };
        // A cadence from when it is ready, so that a listing that takes long to
        // sort does not do so without a pause.
        due = Some(Instant::now() + cadence);
        if presented.is_behind {
            exchange.change(|wanted| wanted.is_new = true);
        }
        let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
        store.inbox.post(Message::SnapshotDerived { document, collection, epoch, derived: presented.derived });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{COLLECTION, COLUMN_NAME, CountingWaker, SYNTHETIC_APP, entry_records};
    use crate::{CollectionSelection, CollectionSnapshot, EntryArrangement, EntryFact, FilterSpec, FirstFind, FoundRowsLayout, RowRanges, SnapshotGeneration, SnapshotRow, SortSpec, StoreInput};
    use diogenes_ui_model::SortDirection;

    fn listing() -> EntryListing {
        let presentation = EntryPresentation { arrangement: EntryArrangement::SideBySide, ..EntryPresentation::new([(COLUMN_NAME, EntryFact::Name)]) };
        EntryListing::new(&SYNTHETIC_APP.collections[0], presentation, JobUnlistedFolderLimit::default())
    }

    /// Of a collection that shows nothing yet.
    fn basis_of(listing: &EntryListing, epoch: u64) -> DerivationBasis {
        let sort = SortSpec { column: COLUMN_NAME, direction: SortDirection::Ascending };
        let table = Arc::new(listing.table().clone());
        let from = Arc::new(CollectionSnapshot::build(SnapshotGeneration::next_derived(), table, sort, FilterSpec::default(), Default::default(), &Default::default()));
        DerivationBasis {
            document: DocumentId(1),
            collection: COLLECTION,
            epoch: DerivationEpoch(epoch),
            sort,
            filter: FilterSpec::default(),
            arrangement: Default::default(),
            folder: None,
            selection: CollectionSelection::none_of(&from),
            from,
        }
    }

    fn nothing_wanted() -> Exchange {
        Exchange { wanted: Mutex::new(Wanted { latest: None, is_new: false, at_once: false, over: false }), changed: Condvar::new() }
    }

    /// A sort of a million rows is not finished for somebody who has asked for another since, or
    /// has closed the window. More rows for the same order are no reason to give it up.
    #[test]
    fn what_is_being_made_is_given_up_for_a_newer_order_and_for_the_end() {
        let (exchange, listing) = (nothing_wanted(), listing());
        let is_overtaken = || exchange.is_overtaken(DerivationEpoch(5));
        assert!(!is_overtaken(), "nothing has been asked for");
        for (epoch, overtaken) in [(4, false), (5, false), (6, true)] {
            exchange.change(|wanted| wanted.latest = Some((listing.table().clone(), basis_of(&listing, epoch))));
            assert_eq!(is_overtaken(), overtaken, "by {epoch}");
        }
        exchange.change(|wanted| (wanted.latest, wanted.over) = (None, true));
        assert!(is_overtaken());
    }

    /// 0047 item 5, against a reading of the rule that has every path whole: whatever the order and the limit, a folder
    /// stands for what its path leads to, whether a filter shows the folder or not.
    #[test]
    fn a_folder_stands_for_everything_that_its_path_leads_to() {
        let mut random = 1_u64;
        let mut below = move |limit: u64| {
            random = random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (random >> 33) % limit
        };
        let mut late = 0;
        for _ in 0..2_000 {
            let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new([(COLUMN_NAME, EntryFact::Name)]) };
            let limit = JobUnlistedFolderLimit::AtMost { always: below(4), for_each_entry: 0 };
            let mut listing = EntryListing::new(&SYNTHETIC_APP.collections[0], presentation, limit);
            let mut paths: Vec<String> = Vec::new();
            for _ in 0..12 {
                let parts: Vec<_> = (0..=below(4)).map(|_| ["a", "b"][below(2) as usize]).collect();
                let path = parts.join("/") + if below(3) == 0 { "/" } else { "" };
                // Of a folder that is listed twice the first has what is in it, within the limit.
                if !paths.contains(&path) {
                    paths.push(path);
                }
            }
            let batch = paths.iter().zip(0..).map(|(path, ordinal)| crate::testing::entry_record(ordinal, path)).collect();
            let basis = basis_of(&listing, 1);
            listing.take(JobId(1), batch).unwrap();

            let everything = CollectionPresenter::new(NameCollations::portable()).present(listing.table(), &basis, &|| false).unwrap().derived.snapshot;
            let table = everything.table();
            let ordinals = |entries: Vec<EntryId>| {
                let mut ordinals: Vec<_> = entries.into_iter().filter_map(|entry| table.entry_ref(entry)).map(|entry| entry.ordinal).collect();
                ordinals.sort_unstable();
                ordinals
            };
            for (path, ordinal) in paths.iter().zip(0..).filter(|(path, _)| path.ends_with('/')) {
                let entry = table.ids().find(|entry| table.entry_ref(*entry).is_some_and(|entry| entry.ordinal == ordinal)).unwrap();
                let expected: Vec<u64> = paths.iter().zip(0..).filter(|(other, at)| *at == ordinal || (other.starts_with(&**path) && other.len() > path.len())).map(|(_, at)| at).collect();
                let (parent, row) = everything.locate(entry).unwrap();
                assert_eq!(ordinals(everything_selected(&everything, &SelectedRows::one(parent, row))), expected, "{path} of {paths:?}");
                assert_eq!(ordinals(table.everything_in(entry)), expected, "{path} of {paths:?}, hidden");
                late += usize::from(table.passes_folders_over());
            }

            // Everything selected in one list of finds: each folder there is whole, by the same reading.
            for text in ["a", "b/", "/b", "a/b"] {
                let filter = FilterSpec { text: text.to_owned(), found_rows: FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsNotSelected }, ..FilterSpec::default() };
                let basis = DerivationBasis { filter, ..basis_of(&listing, 2) };
                let list = CollectionPresenter::new(NameCollations::portable()).present(table, &basis, &|| false).unwrap().derived.snapshot;
                let rows = RowRanges::from_ranges([SnapshotRow::new(0)..SnapshotRow::new(list.child_count(None))]);
                let expected: Vec<u64> = paths.iter().zip(0..).filter(|(path, _)| path.strip_suffix('/').unwrap_or(path).contains(text)).map(|(_, at)| at).collect();
                assert_eq!(ordinals(everything_selected(&list, &SelectedRows::from(BTreeMap::from([(None, rows)])))), expected, "{text:?} in {paths:?}");
            }
        }
        assert!(late > 1_000, "{late}");
    }

    /// A listing that is too long is told of once, and says nothing about the next one: the
    /// document would otherwise stay as it is, whatever is read into it.
    #[test]
    fn a_listing_that_was_too_long_does_not_keep_the_next_one_out() {
        let mut listing = listing();
        listing.leave_room_for_three();
        let basis = basis_of(&listing, 1);
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let store = Correspondent { inbox: inbox.clone(), have_panicked: Arc::default(), document: DocumentId(1), collection: COLLECTION };
        let exchange = nothing_wanted();
        let (requests, received) = mpsc::channel();
        for job in [1, 1, 2, 2] {
            requests.send(DerivationRequest::Ingest { basis: basis.clone(), listing: JobId(job), batch: entry_records(0..5) }).unwrap();
        }
        drop(requests);

        // The numbers of the entries there were are used up, so of the second none fits either;
        // that it was tried is what there is to see.
        ingest(listing, &store, &exchange, &received);
        let told = std::iter::from_fn(|| inbox.take_next()).filter(|said| matches!(said, StoreInput::Message(Message::DerivationFailed { .. }))).count();
        assert_eq!(told, 2, "once for each listing, and not once for each batch");
    }
}
