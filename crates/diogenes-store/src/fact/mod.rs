//! Facts: labelled values about a document, or about what is selected in it (0025 item 5).
//!
//! A fact is no observable. It is an answer, worked out when somebody asks, on a thread of its own,
//! because an answer may take a look at a million entries. Who asks is
//!
//! - **a pane or a window that shows a fact sheet.** Its realiser says that the part has come into view,
//!   with [`Intent::FactsWatched`](crate::Intent::FactsWatched). From then on the store has the facts worked
//!   out whenever they could have changed, [`StoreView::facts`](crate::StoreView::facts) has the last
//!   answer, and [`StoreTurn::facts_changed`](crate::StoreTurn::facts_changed) says that it is another;
//! - **a script**, for any entry, shown or not: its endpoint takes the
//!   [publication](crate::StoreInbox::publication), makes a [`FactBasis`] of it, and asks the
//!   [`StoreFactSource`] on its own thread. No turn is taken and no pane need be open.
//!
//! What the facts are the application says, once for both.

mod flow;
mod watched;
mod worker;

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use diogenes_ui_model::{FactId, FactSheetId, PartId};

use crate::collection::everything_selected;
use crate::{DocumentPublication, EntryId, SelectedRows, SelectionRef, SelectionSummary, StoredCellValue};

pub(crate) use watched::WatchedParts;
pub(crate) use worker::FactThreads;

/// Works facts out: the application's, given to
/// [`DerivationWorkers::new`](crate::DerivationWorkers::new) and to the automation endpoint.
///
/// **It opens no file** (0003 D7.5). A fact that needs the disk is a job's to find, and comes here in what the
/// publication says of the archive.
pub trait StoreFactSource: fmt::Debug + Send + Sync {
    /// The facts of this sheet about `basis`. One that is left out is absent, and is not shown (0002 D1).
    ///
    /// Never called on the UI thread. For several entries what a fact is, is the source's to say: a size is
    /// their sum, and a date is left out.
    ///
    /// Whoever goes through many entries looks at `cancelled` now and then, as
    /// [`FactBasis::visit`] does: an answer that nobody waits for any more may be anything.
    fn facts(&self, sheet: FactSheetId, basis: &FactBasis, cancelled: &AtomicBool) -> Vec<(FactId, StoredCellValue)>;
}

/// For a definition without fact sheets: it knows none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoFactSource;

impl StoreFactSource for NoFactSource {
    fn facts(&self, _: FactSheetId, _: &FactBasis, _: &AtomicBool) -> Vec<(FactId, StoredCellValue)> {
        Vec::new()
    }
}

/// Whose facts are asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactSubject {
    /// The document's.
    Document,
    /// Those of one entry: the one that is selected, or that a script asks about.
    Entry(EntryId),
    /// Of two or more.
    Entries {
        /// Which.
        selected: SelectionRef,
        /// How many they are and what they come to. The store keeps it current, so counts and a total size
        /// need no [visit](FactBasis::visit).
        summary: SelectionSummary,
    },
}

/// All that a fact may be made of: the document as it was published last, and whose facts are wanted. O(1) to
/// make and to clone.
#[derive(Debug, Clone)]
pub struct FactBasis {
    /// The document: where it is, what was observed about it, and its entries.
    pub publication: Arc<DocumentPublication>,
    /// Whose facts.
    pub subject: FactSubject,
}

/// Nobody waits for the answer any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactsCancelled;

impl fmt::Display for FactsCancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("something else is to be known by now; stop, and answer with anything")
    }
}

impl std::error::Error for FactsCancelled {}

impl FactBasis {
    /// Calls `each` with every entry that the facts are about, once, in no particular order: for a sum
    /// that nobody keeps. Read what they show from
    /// [`publication.browser`](DocumentPublication::browser), which has the cells of every entry, shown or
    /// not.
    ///
    /// - **The document:** all of them, those that a filter hides too, and the folders that only a name implies.
    /// - **An entry:** it, and if it is a folder everything in it that is extracted with it: where what a filter hides in a folder is left
    ///   out of that ([`FolderOnTheWay`](crate::FolderOnTheWay)), it is left out here, unless the filter hides the entry itself.
    /// - **Several:** the same of each.
    ///
    /// # Errors
    ///
    /// When `cancelled` is true.
    ///
    /// # Panics
    ///
    /// On the UI thread, which would stand still for as long as it takes (0003 D2.3).
    pub fn visit(&self, cancelled: &AtomicBool, mut each: impl FnMut(EntryId)) -> Result<(), FactsCancelled> {
        const ENTRIES_BETWEEN_LOOKS: usize = 8192;
        let DocumentPublication { entries, browser, published_on, .. } = &*self.publication;
        assert_ne!(*published_on, thread::current().id(), "`FactBasis::visit` was called on the UI thread; it goes through as many entries as there are");

        let of = |rows: &SelectedRows| everything_selected(browser, rows);
        let chosen = match &self.subject {
            FactSubject::Document => None,
            FactSubject::Entries { selected, .. } => Some(everything_selected(&selected.snapshot, &selected.by_parent)),
            FactSubject::Entry(entry) => Some(match browser.locate(*entry) {
                Some((parent, row)) => of(&SelectedRows::one(parent, row)),
                None => entries.everything_in(*entry),
            }),
        };
        let mut look = (0..ENTRIES_BETWEEN_LOOKS).cycle();
        let mut visit = |entry| {
            if look.next() == Some(0) && cancelled.load(Ordering::Relaxed) {
                return Err(FactsCancelled);
            }
            each(entry);
            Ok(())
        };
        match chosen {
            Some(chosen) => chosen.into_iter().try_for_each(&mut visit),
            None => entries.ids().try_for_each(&mut visit),
        }
    }
}

/// Facts that a part shows are to be worked out, for
/// [`Effect::DeriveFacts`](crate::Effect::DeriveFacts). A newer one for the same part takes its place.
#[derive(Debug, Clone)]
pub struct FactRequest {
    /// Which part is in view.
    pub part: PartId,
    /// Its sheet.
    pub sheet: FactSheetId,
    /// About what. The answer carries the revision of its publication.
    pub basis: FactBasis,
}

/// What a selection comes to as a subject. `None`: nothing is selected.
fn subject_of(publication: &DocumentPublication, summary: SelectionSummary) -> Option<FactSubject> {
    let selected = &publication.selection;
    match summary.rows {
        0 => None,
        1 => {
            let (parent, rows) = selected.by_parent.iter().next()?;
            Some(FactSubject::Entry(selected.snapshot.child_at(*parent, rows.iter().next()?.start)))
        }
        _ => Some(FactSubject::Entries { selected: selected.clone(), summary }),
    }
}

