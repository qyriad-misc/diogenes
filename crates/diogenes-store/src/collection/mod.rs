//! Collections: the immutable snapshots a view answers from, how one relates
//! to the next, and the selection (0003 D5–D6).
//!
//! # Writing a collection adapter
//!
//! An adapter shows one collection of one document in the platform's own list
//! control (0003 D9). It runs on the UI thread and does five things:
//!
//! 1. **It holds `shown`**, an [`Arc<CollectionSnapshot>`](CollectionSnapshot),
//!    first taken from [`StoreView::snapshot`](crate::StoreView::snapshot), which
//!    has an empty one from the moment the document opens. Every question the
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
//!    for the [`CollectionTransition`] whose `from` is `shown.generation()`: answer
//!    from `shown` until the point at which the control's protocol wants the new
//!    state, replace `shown` by `to`, and finish. [`CollectionChange`] says what
//!    may be relied on. If `from` is another generation, treat the change as
//!    [`Rebuilt`](CollectionChange::Rebuilt) and log both: never guess
//!    (0003 D5.4).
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
//! Sorting and filtering are requested (`SortRequested`, `FilterEdited`) and come
//! back as transitions; the control sorts nothing itself.
//!
//! Not written yet: building a snapshot from a listing (roadmap M1.G), sorting
//! and filtering (M3.A), prefix search (M7.D). To write an adapter before that,
//! make snapshots with [`testing`](crate::testing).

mod derivation;
mod free;
mod ranges;
mod selection;
mod snapshot;
mod state;
mod table;
mod transition;

pub use derivation::{DerivationEpoch, DerivationRequest, DerivedSnapshot, TextCollation};
pub use ranges::RowRanges;
pub use selection::{CollectionSelection, SelectionEdit, SelectionRef, SelectionRevision, SelectionSummary};
pub use snapshot::{
    CollectionSnapshot, EntryId, FilterSpec, PrefixSearch, PrefixSearchUnavailable, RangeSummary, SnapshotGeneration, SnapshotRow, SortSpec,
};
pub use table::EntryTable;
pub use transition::{CellSpan, CollectionChange, CollectionTransition, ColumnSet, Splice};

pub(crate) use snapshot::ChildOrder;
pub(crate) use state::{CollectionState, EditRefusal, InstallRefusal};
pub(crate) use table::{EntryRow, EntryRowKind};
