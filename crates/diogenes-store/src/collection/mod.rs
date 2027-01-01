//! Collections: the immutable snapshots a view answers from, how one relates
//! to the next, and the selection (0003 D5–D6).
//!
//! # Writing a collection adapter
//!
//! An adapter shows one collection of one document in the platform's own list
//! control (0003 D9). It runs on the UI thread and does five things:
//!
//! 1. **It holds `shown`**, an [`Arc<CollectionSnapshot>`](CollectionSnapshot),
//!    first taken from [`StoreView::shared_snapshot`](crate::StoreView::shared_snapshot),
//!    which has an empty one from the moment the document opens. Every question the
//!    control asks is answered from `shown`, by position:
//!    [`child_count`](CollectionSnapshot::child_count),
//!    [`child_at`](CollectionSnapshot::child_at),
//!    [`cell`](CollectionSnapshot::cell). All are O(1) and never block. The store
//!    does not change a snapshot; `shown` stays true until you replace it.
//! 2. **It carries identities, not rows.** A [`SnapshotRow`] means something in
//!    one snapshot only. Whatever must outlive it (focus, the scroll anchor, a
//!    cached item object) is kept by [`EntryId`] and found again with
//!    [`locate`](CollectionSnapshot::locate). Item objects are made for the rows
//!    the control asks for, never for all.
//! 3. **It replays transitions.** In [`ChangeSink::apply`](crate::ChangeSink::apply),
//!    for the [`CollectionTransition`] of its `document` and `collection`: answer
//!    from `shown` until the point at which the control's protocol wants the new
//!    state, replace `shown` by `to`, and finish. [`CollectionChange`] says what
//!    may be relied on, and [`Spliced`](CollectionChange::Spliced) what to
//!    answer half way. If `from` is not `shown.generation()`, treat the change
//!    as [`Rebuilt`](CollectionChange::Rebuilt) and log both: never guess
//!    (0003 D5.4). An adapter made in this turn, for a document that has just
//!    opened, begins with the snapshot as it is and replays nothing.
//! 4. **It reports the selection by position**, as
//!    [`Intent::SelectionEdited`](crate::Intent::SelectionEdited) with
//!    `shown.generation()`, for what the *user* did. Not while it applies a
//!    transition: what the control emits then is its own doing (0003 D6.6). A
//!    control that lets the model answer "is this selected?" is answered from
//!    [`StoreView::collection_selection`](crate::StoreView::collection_selection),
//!    with no second copy (0003 D6.2).
//! 5. **It takes the selection back** after a transition that lost it, and for
//!    every collection in
//!    [`StoreTurn::selections_set_by_store`](crate::StoreTurn::selections_set_by_store).
//!    The selection of the new snapshot is already in the store by then.
//!
//! The adapter's document and collection go with every intent it dispatches: a
//! [`CollectionId`](diogenes_ui_model::CollectionId) is the same in every document
//! (0017 item 1).
//!
//! ## An outline, or a folder at a time
//!
//! A snapshot holds every folder's children, whichever way they are shown.
//!
//! *An outline* asks about any parent. Which folders are open is
//! [`StoreView::is_expanded`](crate::StoreView::is_expanded), told with
//! [`ExpansionChanged`](crate::Intent::ExpansionChanged). A control forgets it of
//! rows that are taken out, so after a transition open again what it has lost:
//! after a splice, the open folders among the rows put in and inside them; after
//! `Rebuilt`, all of [`StoreView::expanded`](crate::StoreView::expanded) that
//! `locate` finds.
//!
//! *A search in an outline* shows folders that are only on the way to what was found, with little of what is in them. The row says how
//! little: [`shown_part_of`](CollectionSnapshot::shown_part_of). With
//! [`IsTheWholeFolder`](FolderOnTheWay::IsTheWholeFolder) whoever selects it gets the rest too, and its row is what tells them.
//!
//! *A folder at a time* shows the children of
//! [`StoreView::current_folder`](crate::StoreView::current_folder), and a row of
//! the control is a [`SnapshotRow`] of that parent. The adapter remembers which
//! folder it shows. In every turn, with a transition or without, it compares:
//! another folder replaces all its rows, whatever the transition claims (the
//! folder may have gone, and the store is then at the root; one that a filter hides has not gone, and is
//! empty for now). The same folder:
//! splices and cells of other parents are none of its business.
//!
//! *Such a view lays out a search in one list*
//! ([`FoundRowsLayout::InOneList`]): while [`filter`](CollectionSnapshot::filter) of the snapshot it shows
//! [`is_one_list`](FilterSpec::is_one_list), it shows the children of the root, wherever `current_folder` is, which stays what it
//! was. Going anywhere ends the search, and so does
//! [`FoundEntryShownInFolder`](crate::Intent::FoundEntryShownInFolder); both arrive as one transition, with the folder and the
//! selection as they then are (0061 section 5).
//!
//! Sorting and filtering are requested (`SortRequested`, `FilterEdited`) and come
//! back as transitions; the control sorts nothing itself.
//!
//! Not written yet: prefix search (M7.D). To write an
//! adapter without an archive, make snapshots with [`testing`](crate::testing).
//!
//! # Where snapshots come from
//!
//! An application's effect executor hands every
//! [`Effect::Derive`](crate::Effect::Derive) to its [`DerivationWorkers`], which it
//! has told, in an [`EntryPresentation`], what the declared columns show. That is
//! all an application does about it. The workers turn a listing's records into an
//! [`EntryTable`], that into snapshots, and post them; they also turn a
//! [`SelectionRef`] into the `EntryRef`s a job is given.

mod derivation;
mod filter;
mod free;
mod listing;
mod order;
mod present;
mod ranges;
mod selected_rows;
mod selection;
mod snapshot;
mod state;
mod table;
mod transition;
mod worker;

pub use derivation::{DerivationBasis, DerivationEpoch, DerivationRequest, DerivedSnapshot};
pub use listing::{ArchiveWallClock, EntryArrangement, EntryFact, EntryPresentation, WallClockInUtc};
pub use order::{CollectionArrangement, NameCollations, NameOrder, PortableNaturalOrder, TextCollation};
pub use ranges::RowRanges;
pub use selected_rows::SelectedRows;
pub use selection::{CollectionSelection, SelectionEdit, SelectionMadeBy, SelectionRef, SelectionRevision, SelectionSummary};
pub use snapshot::{
    CollectionSnapshot, EntryId, FilterSpec, FirstFind, FolderOnTheWay, FoundRowsLayout, PrefixSearch, PrefixSearchUnavailable, RangeSummary, ShownPart, SnapshotGeneration, SnapshotRow, SortSpec,
};
pub use table::EntryTable;
pub use transition::{CellSpan, CollectionChange, CollectionTransition, ColumnSet, Splice};

pub use worker::DerivationWorkers;

pub(crate) use free::{free_accounts, free_records};
pub(crate) use worker::everything_selected;
pub(crate) use listing::{EntryListing, UnlistedFolderLimitPassed};
pub(crate) use present::{CollectionPresenter, carried_over};
pub(crate) use snapshot::{ChildOrder, NearestRows};
pub(crate) use state::{CollectionState, EditRefusal, Going, InstallRefusal, Installation};
pub(crate) use table::{EntryRow, EntryRowKind};
