# Decision 0003: A UI-thread store over identity-keyed immutable snapshots

## Status

Decided 2026-12-24; litigated.
Motion: `motions/03-state-and-data-flow.md`. Briefs: `briefs/03-for.md`, `briefs/03-against.md`.
Outcome: **synthesis**. The *for* side wins the threading question (one writer, on the UI
thread). The *against* side wins the shape of the collection contract (identity is the key,
immutable versioned snapshots, the realiser holds the snapshot it is showing and is handed
the transition to the next one, reads are possible from any thread, and the reducer is kept
away from document-sized data by the API and not by a rule).

Decision 0008 (job engine) landed while this was being judged. It binds this record and
does not conflict with it; D1.3, D3, D4.5 and D8.2 are written in its types. What 0008 calls
"the realiser's UiWaker (motion 03)" is `UiThreadWaker` below. `docs/research/` was empty
when the briefs were written; what has landed since (`abstract-ui-prior-art.md`,
`windows.md`, `macos.md`) was read and contradicts nothing here.

## Decision

Constants named below are fields of one `StoreTuning` struct with these values as documented
defaults: they are defaults, not ceilings.

### D1. Ownership and threading

1. There is **one `Store` per process, confined to the UI thread** (`!Send`, constructed
   there). It holds application state and, keyed by `DocumentId`, the state of every open
   document. There is no per-document writer thread.
2. **Only `update` mutates state**:

   ```rust
   /// No I/O, no toolkit, no threads, no clock. A plain function to test.
   fn update(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect>;

   #[derive(Debug)]
   pub enum StoreInput {
       Intent(Intent),                                   // a user gesture, from a realiser
       Message(Message),                                 // from a worker, via the inbox
       Remote { intent: Intent, reply: ReplySlot },      // from an automation thread, via the inbox
   }
   ```

3. **Effects are data.** The store hands them to an `EffectExecutor` supplied at
   construction, whose only permitted behaviour is to enqueue work elsewhere and return.
   Tests supply a recording executor.

   ```rust
   #[derive(Debug)]
   pub enum Effect {
       /// Not yet a `JobSpec`: 0008 wants the selection "as DATA", and turning a
       /// `SelectionRef` into entry ids is O(selected). The executor resolves it on a
       /// worker thread, builds the `JobSpec`, then calls `JobHost::start`.
       StartJob(JobRequest),
       CommandJob { job: JobId, command: JobCommand },   // Pause | Resume | Cancel | Answer
       Derive(DerivationRequest),                        // D7
   }
   ```

4. Rejected as the contract: an async executor inside the store; native-binding MVVM; a
   serialised view model. (A realiser may use its toolkit's bindings *internally* where that
   is the idiom. What runs behind the inbox is Decision 0008's business, not the store's.)

### D2. The bounded-state rule (what makes D1 safe)

1. State inside the store is **bounded by the central definition and by the user's gestures,
   never by the size of a document**: declared observable keys, prompts, job summaries, sort
   and filter specs, the expanded set, selection *as ranges*, and `Arc`s to snapshots.
2. Document-sized data lives only in immutable values built by workers and shared by `Arc`:
   `EntryTable` (the listing) and `CollectionSnapshot` (one derived presentation of it).
3. `update` reaches a collection **only** through `CollectionSnapshot`, whose API (D5) has
   no O(n) method and no iterator. Iteration over an `EntryTable` is exposed only in the
   module the derivation workers use. An identity *set* of selected entries is never
   materialised on the UI thread; it is resolved on a worker from a `SelectionRef` (D6).
4. Enablement predicates and status texts that depend on the selection read only
   `SelectionSummary { rows, directories, bytes }`, kept current in O(1) per edited range
   through `CollectionSnapshot::summarise`.
5. **Budgets, measured not assumed.** `UPDATE_BUDGET` = 2 ms per input, `TURN_BUDGET` = 4 ms
   per turn (release builds). Every `update` call is timed in every build. Exceeding the
   budget writes a diagnostic naming the input (its `Debug`), the elapsed time and the
   budget. A **required scale test** in the store crate drives a scripted session (list,
   select all, sort, filter, invoke an action on the selection, answer a prompt) over a
   synthetic 10⁶-entry document with a recording executor and fails if any `update` exceeds
   `UPDATE_BUDGET`. It is platform-neutral, so one run in the Linux sandbox covers all four
   frontends.
6. The store crate has no platform dependencies and denies `std::fs`, `std::net` and blocking
   waits through clippy's `disallowed-methods`/`disallowed-types`.

### D3. Inputs

```rust
#[derive(Debug)]
pub enum Intent {
    ActionInvoked    { action: ActionId, context: ActionContext },
    PromptAnswered   { prompt: PromptId, answer: PromptAnswer },
    SortRequested    { collection: CollectionId, sort: SortSpec },
    FilterEdited     { collection: CollectionId, filter: FilterSpec },
    SelectionEdited  { collection: CollectionId, generation: SnapshotGeneration, edit: SelectionEdit },
    ExpansionChanged { collection: CollectionId, entry: EntryId, expanded: bool },
}

#[derive(Debug)]
pub enum Message {
    /// 0008's discrete events, FIFO, never coalesced: `Hosted`, `Planned`, `StateChanged`,
    /// `PromptRaised`, `PromptWithdrawn`, `Diagnostic`, `Entries`, `Finished`.
    JobEvent        { job: JobId, event: JobEvent },
    /// 0008's only lossy variant. Latest-wins: delivered from a per-job slot, not the queue.
    JobProgressed   { job: JobId, progress: JobProgressSnapshot },
    JobEnded        { job: JobId, end: JobEnd },
    SnapshotDerived { collection: CollectionId, epoch: DerivationEpoch, derived: DerivedSnapshot },
}
```

`update` does not look inside `JobEvent::Entries(JobEntryBatch)`: it moves the batch into
`Effect::Derive(DerivationRequest::Ingest { document, batch })`, which is O(1).

Motion 02 may add intents (navigation, for one); the shape is fixed: an intent is a `Debug`
value that names what the user did, never a closure.

### D4. The loop primitive and the turn

```rust
/// The one thing a platform must supply to the store.
/// Callable from any thread, *including the UI thread*. Must return without running the
/// callback: the callback runs later, on the UI thread, from the loop.
pub trait UiThreadWaker: Send + Sync + Debug { fn wake(&self); }

/// `Send + Sync + Clone`. What workers and automation threads hold.
#[derive(Debug, Clone)]
pub struct StoreInbox { /* queue, AtomicBool wake_pending, Arc<dyn UiThreadWaker>, publications */ }
impl StoreInbox {
    pub fn post(&self, message: Message);                                    // FIFO
    pub fn post_latest_progress(&self, job: JobId, progress: JobProgressSnapshot); // one slot per job, overwritten
    pub fn request(&self, intent: Intent) -> PendingOutcome;                 // D8
    pub fn publication(&self, document: DocumentId) -> Option<Arc<DocumentPublication>>; // D8
}

/// What realisers hold. `Rc` inside, so it cannot leave the UI thread.
#[derive(Debug, Clone)]
pub struct StoreHandle { /* Rc<RefCell<Store>>, deferred intents */ }
impl StoreHandle {
    pub fn dispatch(&self, intent: Intent);
    pub fn read<T>(&self, key: Observable<T>) -> T;
    pub fn with<R>(&self, read: impl FnOnce(&Store) -> R) -> R;
    pub fn run_turn(&self, sink: &mut dyn ChangeSink);   // the wake callback
}

pub trait ChangeSink: Debug { fn apply(&mut self, store: &Store, turn: &StoreTurn); }

#[derive(Debug)]
pub struct StoreTurn {
    pub changed: ChangeSet,                        // bitset over declared `Observable` keys
    pub transitions: Vec<CollectionTransition>,    // at most one per collection (D5)
    pub selections_set_by_store: Vec<CollectionId>,
}
```

1. Coalescing lives in shared code: `post` sets `wake_pending` and calls the platform
   `wake()` only on the false→true edge; `run_turn` clears the flag before draining. A flood
   of messages costs one pending wake.
2. `dispatch` applies `update` **immediately** (a synchronous read straight after sees the
   new state), hands effects to the executor, and requests a wake. Widgets are updated in
   the turn, not in `dispatch`.
3. `run_turn` drains the inbox through `update` until it is empty or `TURN_BUDGET` is spent
   (then it re-wakes), builds one `StoreTurn`, and calls `sink.apply` with the store borrowed
   **shared**. Toolkit callbacks that fire re-entrantly during `apply` may read; a
   `dispatch` made then is queued and applied after `apply` returns, followed by another
   turn if anything changed. `dispatch` never panics on re-entry.
4. "Run this closure on the UI thread" is not a primitive. Where a realiser wants it, it is a
   convenience built on the waker inside that realiser.
5. The store crate provides the one `JobObserver` (0008 §3) the app uses. It is
   `Send + Sync`, may be called from any thread, and does nothing but forward: `progress` →
   `post_latest_progress`, `event` → `post(Message::JobEvent)`, `ended` →
   `post(Message::JobEnded)`. This is how "the waker is the only thing the job host needs
   from a toolkit" (0008) is met.

### D5. The collection contract

```rust
/// Who an entry *is*, for the life of one open document. Never reused within it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(u32);

/// Where a row *sits* among its parent's children, in exactly one `CollectionSnapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SnapshotRow(u32);

/// Unique per process; increases with every snapshot of a collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnapshotGeneration(u64);

/// Immutable, `Send + Sync`. Built on a worker; read anywhere without locks.
/// A forest: `parent == None` is the root. A flat presentation is a snapshot whose rows are
/// all children of the root. Children are present whether or not their parent is expanded.
#[derive(Debug)]
pub struct CollectionSnapshot { /* generation, Arc<EntryTable>, per-parent order, inverse map, prefix columns */ }

impl CollectionSnapshot {
    // Every method is O(1) or O(log n). There is deliberately no O(n) call and no iterator.
    pub fn generation(&self) -> SnapshotGeneration;
    pub fn sort(&self) -> &SortSpec;
    pub fn filter(&self) -> &FilterSpec;
    pub fn child_count(&self, parent: Option<EntryId>) -> u32;
    pub fn child_at(&self, parent: Option<EntryId>, row: SnapshotRow) -> EntryId;
    /// `None`: the entry is not in this snapshot (filtered out, or removed).
    pub fn locate(&self, entry: EntryId) -> Option<(Option<EntryId>, SnapshotRow)>;
    pub fn is_expandable(&self, entry: EntryId) -> bool;
    pub fn cell(&self, entry: EntryId, column: ColumnId) -> CellValue<'_>;
    pub fn summarise(&self, parent: Option<EntryId>, rows: Range<SnapshotRow>) -> RangeSummary;
}

/// How the snapshot an adapter is showing relates to the next one. Exactly one claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectionChange {
    /// Same structure; positions are valid in both snapshots; these cells differ.
    CellsChanged(Vec<CellSpan>),          // CellSpan { parent, rows: Range<SnapshotRow>, columns: ColumnSet }
    /// At most ONE splice per parent. Outside the splices, identity and order are unchanged.
    Spliced(Vec<Splice>),
    /// Under every parent: the same members in a new order.
    Permuted,
    /// None of the above is claimed. Positions carry nothing; identities carry everything
    /// (translate through `locate`).
    Rebuilt,
}

/// Rows `at .. at+removed` of the old snapshot were replaced by rows `at .. at+inserted` of
/// the new one. An append is `(old_len, 0, k)`. Scattered inserts under one parent are one
/// *covering* splice from the first changed row to the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Splice { pub parent: Option<EntryId>, pub at: SnapshotRow, pub removed: u32, pub inserted: u32 }

#[derive(Debug)]
pub struct CollectionTransition {
    pub collection: CollectionId,
    pub from: SnapshotGeneration,
    pub to: Arc<CollectionSnapshot>,
    pub change: CollectionChange,
}
```

1. **Row index or identity? Both, as separate types.** Toolkits are answered by position
   (`SnapshotRow`) inside one snapshot. Everything that must outlive a snapshot (selection,
   expansion, focus, scroll anchor, action targets, automation references) is carried by
   `EntryId`. A `SnapshotRow` is never stored across a transition.
2. **The adapter owns `shown`.** Each collection adapter holds the `Arc<CollectionSnapshot>`
   it is currently answering from. The store never mutates a model under a toolkit. On a
   transition the adapter answers from `shown` until the point its toolkit's protocol calls
   for the new state, replaces `shown` with `to`, and finishes. A `CollectionId` has exactly
   one adapter.
3. **At most one transition per collection per turn.** If several are pending the store
   composes them: `Permuted∘Permuted = Permuted`; `CellsChanged∘CellsChanged = CellsChanged`
   (union); anything else is `Rebuilt` from the first `from` to the last `to`.
4. An adapter that receives `from != shown.generation()` treats the change as `Rebuilt` and
   writes a diagnostic (collection, both generations). It does not guess.
5. **Cells are typed values** (`CellValue<'snapshot>`: text, byte count, timestamp, kind,
   absent; the variant set follows the column types Motion 02 declares). The realiser formats
   them with its platform's formatters, for visible cells only. The core never preformats.
6. Per-item toolkit objects (a `GObject` per GTK row, an item object per `NSOutlineView`
   node) are created lazily by the adapter, cached by `EntryId`, and never for all rows.
   The core creates none.

### D6. Selection, expansion, focus

```rust
/// Sorted, disjoint, coalesced half-open ranges. O(log r) membership. Must stay correct and
/// fast at 10⁵–10⁶ ranges: a sorted 500 000-row selection fragments (see "What was checked").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowRanges { /* Vec<Range<SnapshotRow>> */ }

#[derive(Debug, Clone)]
pub struct CollectionSelection {
    pub generation: SnapshotGeneration,                       // the snapshot these rows index
    pub by_parent: Arc<BTreeMap<Option<EntryId>, RowRanges>>, // copy-on-write
    pub revision: SelectionRevision,
    pub summary: SelectionSummary,
}

#[derive(Debug)]
pub enum SelectionEdit {
    ReplaceAll(BTreeMap<Option<EntryId>, RowRanges>),
    Add    { parent: Option<EntryId>, rows: Range<SnapshotRow> },
    Remove { parent: Option<EntryId>, rows: Range<SnapshotRow> },
}

/// What an action or a job is given: O(1) to make, resolved to `EntryId`s on a worker.
#[derive(Debug, Clone)]
pub struct SelectionRef { pub snapshot: Arc<CollectionSnapshot>, pub by_parent: Arc<BTreeMap<Option<EntryId>, RowRanges>> }
```

1. **The toolkit owns gestures; the store owns the fact.** Shift-click, rubber band,
   type-select, the anchor, and native Select All are the toolkit's. The adapter reports the
   result positionally as `SelectionEdited` against `shown.generation()`; the store applies
   it verbatim, synchronously, and does not echo it back.
2. Where the toolkit lets the model side own selection (a custom `GtkSelectionModel`;
   WinUI `ISelectionInfo`), the adapter answers `is_selected`-style questions **from the
   store**, with no second copy. Where the toolkit owns it (`QItemSelectionModel`,
   `NSTableView.selectedRowIndexes`), the adapter mirrors edits into the store and applies
   `selections_set_by_store` back to the toolkit.
3. **Across a transition the selection is projected by the worker** that derived the new
   snapshot and arrives with it (`DerivedSnapshot { snapshot, change, selection, from_revision }`).
   Entries absent from the new snapshot leave the selection: what cannot be seen is not
   selected, so a destructive action never applies to rows a filter is hiding.
4. If the user edited the selection while the derivation was in flight
   (`from_revision` is stale): with at most `SYNC_PROJECTION_LIMIT` = 4096 selected rows the
   store re-projects inline through `locate`; otherwise it keeps the old snapshot shown,
   holds the new one, issues `Effect::Derive(ProjectSelection)` and installs both when that
   returns current. A snapshot is never installed with a selection from another revision.
5. A `SelectionEdited` whose generation is not the store's current one (possible only for a
   queued re-entrant intent) is dropped, recorded in the diagnostic log, and the collection
   is added to `selections_set_by_store` so the toolkit is resynchronised.
6. While an adapter is applying a transition it does not report the selection and expansion
   changes its own toolkit emits as a side effect.
7. **Expansion is a set of `EntryId` in the store**, changed by `ExpansionChanged`. It is
   not an input to derivation. Adapters re-assert it whenever their toolkit loses it.
8. **Keyboard focus and scroll anchor are the adapter's**, carried across a transition by
   converting to `EntryId` on `shown` before and to a row on `to` after. They are not store
   state.

### D7. Small state, derivations, I/O

1. **Small state is both pushed and pulled, and the axis is not size.** Each datum is an
   `Observable<T>` key declared by the central definition. Toolkits that are *told*
   (`QAction::setEnabled`, `g_simple_action_set_enabled`, `IsEnabled`) are served by
   `StoreTurn::changed`; toolkits that *ask* (`validateMenuItem(_:)`) are served by
   `StoreHandle::read`. There is no general reactive graph.
2. **Sort and filter**: `SortRequested`/`FilterEdited` record the spec (the sort indicator
   flips in this turn), bump the collection's `DerivationEpoch` and return `Effect::Derive`.
   The old snapshot keeps answering pulls. A result whose epoch is stale is dropped. A sort
   arrives as `Permuted`; a filter as `Spliced` or `Rebuilt`.
3. Derivations run on a derivation executor separate from job I/O workers, at most one in
   flight per collection; a newer request cancels the older through a flag the worker polls.
4. A streamed listing arrives as `JobEvent::Entries` batches from a `List` job (0008: at
   most 4096 entries or 50 ms each); the deriver emits at most one transition per
   `LISTING_CADENCE` = 250 ms, as `Spliced` (covering splices where the sort order
   interleaves new rows with old).
5. **No blocking call on the UI thread**, `stat` on a network mount included. Anything that
   touches an archive or a destination is a job (0008 §1.4; device probes happen in its
   `Planning` state). A blocking question that is not a job becomes a new `Effect` variant
   answered by a `Message`; it is never called.

### D8. Reads and requests from other threads (automation, tests)

1. On every install the store publishes
   `DocumentPublication { document, revision, entries: Arc<EntryTable>, browser: Arc<CollectionSnapshot>, selection: SelectionRef }`,
   readable from any thread through `StoreInbox::publication` (a lock held only to clone an
   `Arc`). **Bulk reads from a D-Bus, COM or scripting thread use the publication and never
   reach the UI thread.**
2. A verb from another thread is `StoreInbox::request(intent)`. It enters `update` as
   `StoreInput::Remote`; `update` completes the `ReplySlot` at once for a state change and on
   `Message::JobEnded` for a verb that starts a job (started with
   `JobPromptRoute::Unattended`, per 0008). `PendingOutcome::wait` blocks the *calling*
   thread and asserts that it is not the UI thread.
3. An automation endpoint that its platform delivers *on* the UI thread calls the
   `StoreHandle` directly and uses the platform's deferred-reply facility for anything that
   awaits a job. Nothing waits on the UI thread, ever.

### D9. The per-platform primitive set

Each realiser supplies exactly: (1) a `UiThreadWaker`; (2) a `ChangeSink`; (3) one collection
adapter per item-view family it uses, named with the platform prefix as the canonical
declaration (`GnomeCollectionAdapter`, `KdeCollectionAdapter`, `MacosCollectionAdapter`,
`WindowsCollectionAdapter`); (4) optionally a `TextCollation` (see Deferred), for which the
core has a portable default.

Starting choreography (the realiser motions own the detail; each row must be verified by
running, and the macOS and Windows rows are unverified):

| Change | KDE `QAbstractItemModel` | GNOME custom `GListModel` + `GtkSelectionModel` | macOS data source | Windows `ListView` source |
|---|---|---|---|---|
| `CellsChanged` | `dataChanged` per span | notify the cached row objects' properties | `reloadData(forRowIndexes:columnIndexes:)` | property change on the row object |
| `Spliced` | per parent: `beginRemoveRows`/`end…`, `beginInsertRows`/`end…`, switching that parent from `shown` to `to` between begin and end | per parent model: `items-changed(at, removed, inserted)` | `removeItems`/`insertItems` (outline) or `removeRows`/`insertRows` (table) inside `beginUpdates`/`endUpdates` | collection `Remove`/`Add` |
| `Permuted` | `layoutAboutToBeChanged(…, VerticalSortHint)`; `changePersistentIndexList` through `locate`; `layoutChanged` | `items-changed(0, n, n)` per parent model; re-expand from the store | `reloadData()`; reselect from the store | collection `Reset` |
| `Rebuilt` | `beginResetModel`/`endResetModel`; re-expand and reselect from the store | as `Permuted` | as `Permuted`, re-expanding where items are new | collection `Reset` |

## Why

**The principle.** State belongs on the thread where it must be consistent with something
else *synchronously*. For document-sized data that is no thread in particular, which is why
it is immutable and shared. For view state (selection, expansion, enablement, prompts) it
is the UI thread, because all four toolkits ask about it or edit it there, at input rate,
and want the answer before they return: `validateMenuItem(_:)` returns a `Bool` now;
a custom `GtkSelectionModel` must answer `is_selected` inside the call that changed it;
`ISelectionInfo`, `QItemSelectionModel` and `NSTableView` are the same.

**Why the writer is not off-thread.** The *against* brief is right that a UI-thread reducer
turns "never freeze a window" into something a contributor can break. But its remedy moves
the writer away from the state the toolkits edit synchronously, and the brief itself prices
that: "No read-your-writes on the UI thread … real, permanent care in every realiser",
with an `applied_through` sequence number to stop a stale echo stomping a widget the user
just changed. That is an optimistic mirror of view state plus reconciliation, written four
times, in the four places that differ most, and two of the four (macOS, Windows) cannot be
run by the agents who build them. Done properly it is a UI-thread store for view state in
each realiser. This ruling has exactly one such store, in the platform-neutral crate, where
a headless test in the Linux sandbox exercises the logic all four frontends share. That is
the larger share of shared code and the smaller share of unverifiable code, which is what
VISION.md asks for.

**Why that is safe enough.** The hazard the *against* brief measured is real and I
reproduced it: naive O(n) steps over 1.1 × 10⁶ entries cost 47–195 ms each. Every one of
them needs document-sized data. D2 removes that data from the reducer's reach by API
(the same device the *against* brief uses on its own snapshot: "there is no O(n) call to
make"), keeps selection as ranges so Select All is one range, and makes the remainder a
failing test instead of a comment. With prefix columns, the summary of a 500 000-row
selection held as 1000 ranges took 0.017 ms. What is left for `update` is state-machine
work that does not grow with the archive. This is weaker than a guarantee by construction
and is recorded as such below.

**What an off-thread writer would not have fixed.** The O(n) costs most likely to reach the
UI thread sit in the toolkits and adapters, under either design: stock `GtkMultiSelection`
fetches an object per toggled row and re-finds parked selections by pointer after
`items-changed`; `QItemSelectionModel` keeps one persistent index per selected row across a
sort unless the whole table is selected (both verified in source). The remedy for those is
the collection contract (D5, D6), which both briefs converge on.

**Why snapshots-plus-transition and not a mutable model with deltas.** Qt's bracket protocol
needs the old state before `begin…` and the new one after; GTK needs the model already in
its new state when `items-changed` is emitted; AppKit and WinUI reload. One `Arc` per state
and one statement of how they relate lets each adapter speak its own protocol. `Permuted` is
its own claim because Qt can carry selection, current item and expansion across a
`layoutChanged` but loses all three on a reset (`QTreeView::reset()` clears
`expandedIndexes`). One splice per parent, because every toolkit can state one splice per
list without presenting intermediate states, and any change under one parent has a covering
splice.

**Why not the others.** Crux's serialised view model exists to cross a language boundary
this project does not have, and costs seconds per render at 10⁶ rows; its pure
`update → effects` is adopted. Xi's retrospective is evidence about asynchrony between a UI
and the state it displays ("adding async made everything more complicated"; "if we just had
the text available as an in-process data structure for the UI to query"), and both briefs
honour it for collections; only the UI-thread store honours it for small state too. Native
MVVM is four reflective projections in four object systems, which is platform-language glue
VISION.md says must be justified each time, and it does nothing for large collections. An
async core needs the waker anyway and hides the intermediate states that messages name.

## What was checked

All on 2026-12-24. Experiments ran in a 4-vCPU Linux sandbox, rustc 1.97.0 `-O`, single run.

- **`GtkMultiSelection` re-finds by pointer and fetches per row** (*against*, confirmed).
  `gtk_multi_selection_items_changed_cb` parks selected items in a hash table and calls
  `g_list_model_get_item` for each added position until all are re-found;
  `gtk_multi_selection_toggle_selection` calls `g_list_model_get_item` once per changed
  position. GTK `main`, <https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkmultiselection.c>.
- **`GtkTreeListModel` loses expansion across a child-model replace** (*for* flagged this as
  unverified; now settled by source). `gtk_tree_list_model_items_changed_cb` removes the
  nodes in the removed range and inserts fresh nodes, expanded only under `autoexpand`.
  <https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtktreelistmodel.c>. Hence D6.7.
- **GListModel**: "may create objects lazily, but must take care to return the same object
  for a given position until all references to it are gone"; "intended only to be used from
  a single thread". <https://docs.gtk.org/gio/iface.ListModel.html>. `GtkSelectionModel` is
  implementable "if you want detailed control about how selections should be handled".
  <https://docs.gtk.org/gtk4/iface.SelectionModel.html>. `GtkColumnViewSorter:primary-sort-column`
  is since 4.10. <https://docs.gtk.org/gtk4/property.ColumnViewSorter.primary-sort-column.html>.
- **Qt reset and layout change** (both briefs, confirmed): "the current item and any selected
  items will become invalid"; `VerticalSortHint` exists.
  <https://doc.qt.io/qt-6/qabstractitemmodel.html>. `QTreeView::reset()` begins
  `d->expandedIndexes.clear()`. qtbase `dev`, `src/widgets/itemviews/qtreeview.cpp`.
- **Qt selection across a sort is O(selected rows) on the UI thread** (neither brief; found
  while checking). `QItemSelectionModelPrivate::layoutAboutToBeChanged` keeps one
  `QPersistentModelIndex` per selected row under `VerticalSortHint`, except when a single
  range covers the whole table. qtbase `dev`, `src/corelib/itemmodels/qitemselectionmodel.cpp`.
- **AppKit**: "you must always return the same object for an item"
  (<https://developer.apple.com/documentation/appkit/nsoutlineviewdatasource>); "The data
  source typically sorts and reloads the data, and adjusts the selections accordingly"
  (<https://developer.apple.com/documentation/appkit/nstableviewdatasource/tableview(_:sortdescriptorsdidchange:)>).
- **Windows**: index ranges "avoid item pointers, which may not be correct or stable";
  `ISelectionInfo` and `IItemsRangeInfo` are optional interfaces of a `ListView` source
  (<https://learn.microsoft.com/en-us/windows/apps/develop/performance/listview-and-gridview-data-optimization>).
  An STA call "is received as a window message"
  (<https://learn.microsoft.com/en-us/windows/win32/com/single-threaded-apartments>).
  Not responding = no `PeekMessage` "within the internal timeout period of 5 seconds"
  (<https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-ishungappwindow>).
- **Xi and Crux quotations** in both briefs match the sources
  (<https://raphlinus.github.io/xi/2020/06/27/xi-retrospective.html>,
  <https://github.com/redbadger/crux/blob/master/README.md>). **Ark**: `Archive::Entry` is a
  `QObject` with `Q_PROPERTY`s and `ArchiveSortFilterModel` is a `QSortFilterProxyModel`
  (<https://invent.kde.org/utilities/ark>, `kerfuffle/archiveentry.h`,
  `part/archivesortfiltermodel.h`).
- **Magnitudes** (verified by experiment:
  `/tmp/claude-0/s/696068242576/scratchpad/litigation/m03judge/exp/bench.rs`, 1.1 × 10⁶
  synthetic entries; the scratch directory may not survive). Naive UI-thread steps:
  select-all identity `HashSet` 47 ms, sum of sizes over it 188 ms, count of directories in
  it 195 ms. Worker steps: sort by size 155 ms, by name (bytewise) 452 ms, prefix sums 31 ms,
  inverse map plus projection of a 500 000-row selection 27 ms. UI-thread steps under this
  ruling: summary of 1000 ranges 0.017 ms; inline projection of 4096 rows 0.047 ms. Both
  briefs' own figures are of the same order.
- **Selection ranges fragment under a sort**: the 500 000 rows above, held as 1000 ranges
  before the sort, became 272 569 ranges after it. Ranges are compact for gestures, not for
  projections.

**Corrections to the briefs.**

- *For*, §4 table: `g_main_context_invoke` is not a valid waker. "If context is owned by the
  current thread, function is called directly"
  (<https://docs.gtk.org/glib/method.MainContext.invoke.html>), so a wake requested from the
  UI thread would re-enter the store inside `dispatch`. Use an idle or default-priority
  source. Likewise `QMetaObject::invokeMethod(context, fn)` defaults to `Qt::AutoConnection`:
  "invoked synchronously if obj lives in the same thread as the caller"
  (<https://doc.qt.io/qt-6/qmetaobject.html>); the KDE waker must pass
  `Qt::QueuedConnection`.
- *For*, §4 table: `ISelectionInfo` and `IKeyIndexMapping` are listed together as Windows
  identity hooks. They belong to different controls: `IKeyIndexMapping` is honoured by
  `ItemsRepeater`, while `ISelectionInfo` and `IItemsRangeInfo` "currently have no effect on
  an ItemsRepeater". The same page says a `Reset` rebuilds "from the beginning at scroll
  position 0" unless the key mapping is present
  (<https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/items-repeater>).
- *Both*: "selection as ranges" was presented as compact. It is not after a permutation
  (above).
- No misstatement was found in the *against* brief's citations.

**Not verified:** anything on a real macOS or Windows machine; `NSOutlineView`'s eagerness
with a very large parent; GTK scroll and focus behaviour across `items-changed(0, n, n)`;
whether WinUI 3 honours `ISelectionInfo` for a source implemented from Rust.

## What the losing side got right

*Against* lost the threading question. Its strongest points, to revisit first if this goes
badly:

- **By construction beats by discipline.** Under this ruling a slow `update` freezes every
  window; under an off-thread writer it would delay a label. D2 narrows the hazard and tests
  for it but does not remove it, and a reducer can still be written badly.
- **"An actor in everything but thread."** Once every document-sized derivation is on a
  worker with epochs to drop stale results, the UI-thread store mostly relays. If that
  relay grows its own reconciliation logic, the argument for keeping it on the UI thread
  weakens.
- **Per-document isolation.** One busy document's messages share a turn budget with every
  other window.
- **Automation as a peer, not a guest.** D8 answers the read path fully and the write path
  adequately; a transaction of several reads that must be mutually consistent with
  *small* state is still only available on the UI thread.
- Adopted outright from *against*: identity as the key; snapshots plus a stated relation in
  place of a mutable model with deltas; the adapter holding `shown`; core-held selection and
  expansion; positional intents pinned to a generation; no O(n) method on the snapshot; "by
  size" being the wrong axis for push versus pull.

*For* lost the notification shape (`Inserted`/`Removed`/`Changed` on a store-owned model
became transitions between adapter-held snapshots) and two of its waker choices. Its point
that fine-grained diffs for small collections can be added later without changing the
contract still holds: they are more precise `Spliced` values.

## Consequences for other areas

- **Motion 01 / 02 (definition and vocabulary).** Observable keys, columns and enablement
  predicates are declared centrally. A predicate may read small state and
  `SelectionSummary` only; it cannot iterate entries. Columns declare a value type, a sort
  key, and whether they are summable. Prompts are store state answered by an intent.
- **Motion 07 (backends).** A listing is delivered as `JobEntryBatch`es to a derivation
  worker that builds the `EntryTable` and assigns `EntryId`s, stable for the document's
  life. The `EntryTable` must map an `EntryId` to whatever entry reference a `JobSpec`
  carries. More than 2³² − 1 entries is refused with a message that says so.
- **Decision 0008 (jobs).** No change asked of it. The store is one more `JobObserver`;
  `JobSpec`s are built off the UI thread from `JobRequest`s (D1.3); derivation is in-process
  CPU work on its own executor and is not a job.
- **Motions 04 / 05 / 06 (frontends).** Each supplies D9's set. The waker must never run
  inline. The main collection may not be routed through `QSortFilterProxyModel`,
  `GtkSortListModel`/`GtkFilterListModel`, stock `GtkMultiSelection`, Cocoa bindings or an
  `ObservableCollection` of per-row objects: sort, filter and selection are the core's.
  On Windows, wanting `ISelectionInfo` means `ListView`, not `ItemsRepeater`.
- **Automation.** Off-UI-thread endpoints read `DocumentPublication`; verbs go through
  `StoreInbox::request`; UI-thread endpoints use deferred replies.
- **Motion 09 (layout).** The store crate is platform-free, carries the clippy deny-list,
  and its scale test is part of the default test run.
- **Research.** This record was not permitted to write elsewhere. The facts under "What was
  checked" belong in `docs/research/` (item views; main-loop wakers), dated and sourced.

## Deferred / open

Each with what settles it and what to do until then.

1. **Platform collation.** Name order should be each platform's own. A comparator called
   through FFI ~2 × 10⁷ times per sort is too slow, so the contract is a sort *key*:
   `TextCollation: Send + Sync + Debug { fn sort_key(&self, text: &str, key: &mut Vec<u8>); }`,
   computed on workers. Open: whether each platform can supply true keys matching its file
   manager. Settled by a per-platform experiment comparing key order against that file
   manager on a fixed name corpus. Until then: a portable natural-order key in the core.
2. **`NSOutlineView` with a very large parent.** Settled by a run on a Mac counting
   `outlineView(_:child:ofItem:)` calls after `reloadData()` with 10⁶ root children. Until
   then: flat presentations on macOS use `NSTableView`; `NSOutlineView` only where the
   presentation is hierarchical.
3. **GNOME `Permuted` as `items-changed(0, n, n)`**: scroll position, focus and re-expansion
   cost at 10⁶. Settled in the sandbox (screenshot plus accessibility-tree dump before and
   after a sort). Until then: implement as in D9 and restore focus and scroll by `EntryId`.
4. **KDE sort with a large partial selection.** Settled in the sandbox by timing
   `layoutChanged` with 5 × 10⁵ selected rows. If it exceeds 100 ms: clear Qt's selection
   before the layout change and re-apply the store's projected ranges after; measure that
   too. Until then: the plain protocol in D9.
5. **WinUI 3 `ISelectionInfo`/`IItemsRangeInfo` from a Rust-implemented source, and a
   hierarchical presentation on Windows.** Needs a Windows run; Motion 05 owns it. Until
   then: Windows presents folder-at-a-time in a `ListView`.
6. **Prefix columns.** `summarise` needs per-parent prefix sums (about 12 MB per snapshot at
   10⁶ for `bytes` and `directories`). If memory matters more than the O(1) summary, derive
   `SelectionSummary` on a worker and show the previous one until it arrives. Start with
   prefix columns.

## Revisit if

- The scale test, or diagnostics from real use, show `update` over budget from a third
  distinct cause that cannot be fixed by moving data behind a snapshot. Then move the writer
  off the UI thread. The door is kept open on purpose: realisers touch only `StoreHandle`,
  `StoreTurn`, snapshots and transitions, and `update` is already a pure function.
- A turn regularly exhausts `TURN_BUDGET` on *message volume* with two or more documents
  open (one document delaying another).
- The store grows reconciliation logic of its own (sequence numbers, echo suppression
  beyond D6.5–6.6): that is the cost this ruling was meant to avoid.
- An automation surface needs consistent multi-read transactions over small state from a
  non-UI thread.
- Two adapters cannot express `Spliced` or `Permuted` without flicker or lost scroll
  position after experiments 3–5: reconsider the change vocabulary (finer splices, or a
  per-parent permutation span) before reconsidering the threading.
- Two adapters independently grow the same `EntryId → toolkit object` cache or the same
  focus-carrying code: hoist it into shared code.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. Each item says what changed and names the ruling
and section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **D3, `Intent` gains five variants.**
   `LocationRequested { collection: CollectionId, parent: Option<EntryId> }` (0002 D5.6);
   `OperationRequested { operation: OperationId, document: Option<DocumentId>, arguments: Vec<(ParamId, ParamValue)> }`
   (0002 D7.5: what an automation endpoint sends through `StoreInbox::request`; it raises
   neither `Gather` nor `Consequence`);
   `OpenRequested { location, origin: OpenOrigin }`, `CloseRequested { document }` and
   `QuitRequested` (0006 D1.3).
2. **D3, `Message` gains one variant.**
   `DocumentFile { document: DocumentId, event: DocumentFileEvent }` (0006 D1.3). `update`
   treats the event as a hint and verifies by job (0006 "Consequences").
3. **D3, the prompt types.** `PromptQuestion` and `PromptAnswer` are defined by 0002 D7
   and live in this crate, with `ParamValue`.
4. **D1.2 and D3, what happens to `ActionInvoked`.** Store *library* code looks up the
   declaration, raises `Gather` if the action asks, raises `Consequence` if the operation
   is `Destructive` and a person invoked it, then calls the app's operation handler
   (0002 D7.2). This plumbing falls under `UPDATE_BUDGET`; resolving `CurrentSelection`
   to data stays off the UI thread, per D1.3 (0002 "Consequences").
5. **D5, `CollectionSnapshot` gains a prefix search**: (parent, start row, wrap) → row,
   for `LVN_ODFINDITEM` and for GNOME's and KDE's type-ahead (0005 "Consequences", (e)).
   0005 gives no complexity; D2.3 still binds it (no O(n) method). How that is met when
   the sort order is not by name is open; see `ARCHITECTURE.md`, "Known unknowns".
6. **D5.5, cell values.** `CellValue`'s variants are the ones `CellValueType` names
   (0002 D1). Fact values are small state (0002 D1).
7. **D6.2, Windows changes branch.** Windows moves from the first branch (the model side
   owns selection) to the second (the toolkit owns it; mirror edits into the store and
   apply `selections_set_by_store` back), as for Qt and AppKit (0005 "Consequences", (b)).
8. **D9, the Windows column of the choreography table is replaced** by the table in
   0005 D4 (0005 "Consequences", (a)). The adapter is over comctl32's virtual list-view,
   behind `WindowsCollectionSurface`. "On Windows, wanting `ISelectionInfo` means
   `ListView`" stands and matters only under 0005's F1 or graduation ((d)).
9. **Deferred 5 is superseded.** There is no WinUI collection source in v1; Windows
   presents folder-at-a-time (0005 "Consequences", (c)).
10. **"Corrections to the briefs", the KDE waker.** "The KDE waker must pass
    `Qt::QueuedConnection`" is replaced: that functor overload is not in the generated
    ABI, and `QCoreApplication::postEvent` to a plain `QObject` with an overridden
    `event()` is ruled to satisfy D4 (0004 D5.3). The requirement itself (never inline,
    from any thread) is unchanged.
11. **D9, the wakers and adapters as ruled by the frontends.** KDE: `internalId()` is
    `EntryId + 1`; selection edits are read as ranges through supplement entry S2
    (0004 D5.2, D4). Windows: the waker is `PostMessageW` to a message-only window, a
    *window* message so that it survives modal loops (0005 D2). macOS: file-presenter
    callbacks post from other threads through `StoreInbox` only (0006 D3).
12. **Deferred 4 (KDE sort with a large partial selection).** To be run with a real
    fragmented `QItemSelectionModel` selection; about 0.8 µs per persistent index is
    inside Qt whatever the binding, so the remedy (clear, permute, re-apply) is likely to
    be needed (0004 "Consequences", 0003).
13. **D8 and start-up.** The store exposes a synchronous "document for this location"
    read, and the `StoreInbox` exists before the platform run loop starts
    (0006 "Consequences"; 0006 D4, row 1; D6.3).
14. **From backends (0007 "Consequences", 0003; 0007 D5).** `EntryTable` maps
    `EntryId → EntryRef`. `JobEntryBatch` is `Vec<EntryRecord>`. The store keeps
    `ArchiveSessionFacts`, the listing seal and the last `BackendResolution` per document
    as small state that enablement predicates read. It owns the *use* of the health
    ledger (building exclusions; re-requesting a `List` after a worker death). Contiguous
    selections become `EntrySelection::OrdinalRanges`; anything that may be handed off
    must be `Refs`. Hiding companion entries is a derived presentation, per platform.
15. **Names and layout (0009 D4, "Consequences", 0003).** The crate is `diogenes-store`,
    layer `store`, in `default-members`; the scale test runs in a bare `cargo test`. This
    app's state, `update` and effect wiring are in `archiver-core`. The dependency
    `diogenes-store → diogenes-job-proto` is on `layout --check`'s allow-list with its
    reason. (0009 cites the source of that edge as "0003 D5"; it is D4.5 and D3.)

### Provisional, pending a ruling

- **C4.** D4.5 has this crate provide the one `JobObserver`; 0008 §3 declares that trait
  in `diogenes-job-host`; 0009 D4.4 allows this crate to depend only on
  `diogenes-job-proto`. The trait declaration is treated as living in
  `diogenes-job-proto`.
- **C5.** Through `diogenes-job-proto` this crate, and so every realiser, depends on
  archive vocabulary (0009 "Consequences", 0003). Kept, on the allow-list, until the KDE
  gallery's job view shows whether a split is needed.
- **C6.** The signature by which this crate calls the app's `update` is not ruled.
- **C7.** `OpenRequested` and `OperationRequested` overlap for an automation "open".
- **C8.** 0008 §6 has realisers attach job facilities to a `JobHandle`; D1.3 routes
  commands through `Effect::CommandJob` and 0009 D4.4 keeps realisers off
  `diogenes-job-host`. An intent carrying a `JobCommand` is added provisionally.
- **G3, G4.** `DocumentId`, `PromptId`, `ActionContext`, `JobRequest`,
  `DerivationRequest`, `ReplySlot` and `PendingOutcome` are named here without a shape.
  0006 D1.2's `DocumentLocation`, `OpenDisposition`, `OpenOrigin` and `DocumentFileEvent`
  are placed in this crate (they name `EntryId`, `DocumentId` and `PathBuf`);
  `DocumentCommitPolicy` is placed in `diogenes-ui-model` (0002 D1 uses it in const data).

### Owed to research

The facts under "What was checked" have not yet been written into `docs/research/`
(item views; main-loop wakers), as this record asked.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

16. **D3, `Intent`.** Twelve variants. Added: `JobControlRequested { job: JobId, control:
    JobControl }` (0012 C8). `OperationRequested` (item 1) gains `origin: RequestOrigin`, and
    `OpenRequested`'s `origin` is a `RequestOrigin`: `OpenOrigin` renamed, variants unchanged
    (0012 C7). This settles **C7** and **C8**.
17. **D8.2, "started with `JobPromptRoute::Unattended`".** A job started by a remote request
    takes its prompt route from the origin on the intent, not from having arrived as
    `StoreInput::Remote` (0012 C7.3, "Consequences").
18. **D1.2, `update` and `AppState`.** The signature stands verbatim. `AppState` gets a body,
    `AppState<A: ?Sized = dyn StoreApplication> { store: StoreState, application: A }`, and
    `update` is public library code (0011 D1). This settles **C6**.
19. **Item 15, "this app's state, `update` and effect wiring are in `archiver-core`".** Read
    "this app's state, its `StoreApplication`, and effect wiring" (0011 D1). The allow-list
    has three edges from this crate: to `diogenes-job-model`, `diogenes-job-proto` and
    `diogenes-archive-model` (0012 E3). This settles **C5** as far as this record goes.
20. **D2.5, the scale test** is `testing::run_scale_session(definition, application,
    tuning)`, run here with `RecordingApplication` and in `archiver-core` with
    `ArchiverApplication`. The one budget covers the application's share and the diagnostic
    attributes it (0011 D8).
21. **D4.5, `JobObserver`** is declared in `diogenes-job-proto` and not re-exported
    (0012 C4). This settles **C4**.
22. **D8.2, `ReplySlot`s** are parked and completed by library code only (0011 D4.3–D4.4,
    "Consequences", 0003).
23. **D2.1, what the store keeps per job** is `StoreJobState`, whose `ending` is a
    `StoreJobEnding`; both contain job-model, ui-model and store types only (0012 C8, E5).

### 2026-12-25: by 0013

Appended after 0013 (the seam reconciliation) was decided. Numbering continues.

24. **D8.2, what a request completes with** is `OperationCompletion`, whose `JobEnded`
    carries a `StoreJobEnding`, never a `JobEnd` (0013 C11).
25. **D2.1, item 23.** `StoreJobEnding::Completed` counts the entries left out (0013 C11).
26. **D2.5, item 20.** The session with `ArchiverApplication` runs in a plain `cargo test`.
    A debug build that misses the budget is optimised, not excused (0013 Deferred 5).

### 2026-12-25: by 0014

Appended after 0014 (gaps in the archive and job data) was decided. Numbering continues.

27. **Item 14, the listing seal** reaches the store in `Message::JobEnded`, as
    `JobCommitReport.listing` of a completed `List` job. A listing that did not complete has
    none, and no job can address its entries (0014 item 5).
28. **Item 14, backends.** The store has the one conversion from `Platform` to
    `BackendRulePlatform` (0014 item 6).

### 2026-12-25: by 0015

Appended after 0015 (gaps in the vocabulary) was decided. Numbering continues.

29. **D5.5, `CellValue`** also has `Count(u64)`, `Ratio { part: u64, whole: u64 }` and
    `Flag(bool)`. A ratio is carried as its two integers, compared by cross-multiplying, and
    is `Absent` when `whole` is 0 (0015 D4).

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

30. **D9, the GNOME column, `Permuted` and `Rebuilt`,** is replaced by two signals: switch
    the model to empty and emit `items_changed(0, old, 0)`; install the new snapshot with its
    projected selection and emit `items_changed(0, 0, new)`. Between the two the model is
    empty, and the adapter reports neither selection nor focus to the store (D6.6). The
    adapter then restores scroll and, if the list had it, focus (0010 D4.4, D4.5).
31. **D9, the GNOME column, "per parent model" and "re-expand from the store".** There is one
    model, which shows one folder at a time, so a model position is a `SnapshotRow` and
    nothing is expanded (0010 D4.2).
32. **Deferred 3 (GNOME `Permuted`).** Its cost is answered by item 30. What a screen reader
    says when a sort empties and refills the list is open (0010 Deferred 3).
33. **D8.2, `PendingOutcome` (G3)** must be `Send`, and must reveal the `JobId` once a job
    has started, so that a drag that dies can cancel its job. An endpoint never calls `wait`
    on the thread that serves its other callers (0010 D3.5, "Consequences").
34. **D3, `Message`** gains `DocumentReach { document: DocumentId, reach: DocumentReach }`.
    The type `DocumentReach` is this crate's: `FolderReachable` or `SingleFileGrant` (0010
    D7.3, "Consequences").

### 2026-12-25: by 0017

Appended after 0017 (gaps in the store's contract) was decided. Numbering continues.

35. **D3, D4, D5, what names a collection** also names its document: `SortRequested`,
    `FilterEdited`, `SelectionEdited`, `ExpansionChanged`, `LocationRequested`,
    `SnapshotDerived`, `CollectionTransition`, and each element of
    `StoreTurn::selections_set_by_store` (0017 item 1).
36. **D4, `StoreTurn`** gains `platform_requests` (0017 item 4).
37. **D7.1, observables.** One value for each key, provisionally; which document one is about
    waits for a motion (0017 item 2).
38. **D3, "moves the batch into `Ingest { document, batch }`".** `Ingest` carries a
    `DerivationBasis` and the listing job; so, but for the job, do the other requests
    (0017 item 6).
39. **D2.5, "naming the input (its `Debug`)"** is the input's name (0017 item 8).
40. **D8.2, when a remote caller is answered:** after the input's effects and publications
    (0017 item 8).

### 2026-12-25: by 0020

Appended after 0020 (gaps found by the first realiser) was decided. Nothing above was changed.

41. **D6.3, "what cannot be seen is not selected"** holds for a folder one has left too:
    `LocationRequested` for another folder clears the selection (0020 item 3).
42. **D5, `CollectionSnapshot`** gains `kind(entry)`: every row has a kind, declared column or not
    (0020 item 2).
43. **D9, the GNOME column, `Spliced`:** two signals above 100 000 inserted rows, if any are
    removed (0020 item 4).
44. **D5.5, text** that came from outside is shown as `legible_text` makes it (0020 item 6).

### 2026-12-25: by the review of the KDE frontend

45. **Deferred 4 and item 12 (KDE, a sort with a large partial selection).** Run with a real
    `QItemSelectionModel` over 10⁶ rows. The remedy expected there, to clear, permute and apply
    again, is needed and applied, except where everything is selected or no more than 1,000 rows are:
    those Qt carries as fast or faster. Half of the rows in one range: 0.11 s against 1.1 s. What
    the engineer had measured the other way round was for everything selected, and for fragments
    while another cost hid the difference (`docs/research/kde-collections-at-scale.md`, "Review").

### 2026-12-25: how the budget is measured

By experiment and not by a ruling; the evidence is in `docs/research/store-collections-at-scale.md`,
"The 4 ms on the hosted runner".

46. **D2.5, "fails if any `update` exceeds `UPDATE_BUDGET`".** The budget stays 2 ms, for every
    input, by the clock on the wall. The scale test subtracts the time in which the thread was ready
    and the machine did not let it run, where the system can say how long that was (Linux). A wait
    for a lock, a disk or a thread counts in full. The running store's diagnostic subtracts nothing.
47. **D2.3, D7.3, who allocates.** What is as large as the document is allocated on a derivation
    thread as well as freed off the UI thread: an allocator may hold a lock over the place the
    memory came from while it gives it back. The scale test does the same.
48. **D6, `RowRanges`.** An edit costs what it changes, not the ranges there are: it copied them
    all, up to 2 MB after a sort.

### 2026-12-25: by 0021

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

49. **D3, `Intent::OpenRequested`** is `{ locations: Vec<DocumentLocation>, origin, beside: Option<DocumentId> }`,
    and **`Intent::CloseRequested`** is `{ documents: Vec<DocumentId> }`: one gesture is one intent
    (0021 item 3).
50. **D4, `ChangeSink::apply`.** New documents are placed first, one at a time and before anything
    closes; the windows that took them are raised after the rest (0021 item 4). A view made in a turn
    shows what that turn's transition says already, and is not given it.

### 2026-12-25: by 0025

Appended after 0025 (state about a document) was decided. Nothing above was changed.

51. **D4, D7.1 and item 37.** An observable has one value for each key and scope: the app's one, or one for each open document.
    `ChangeSet::contains` takes the document, and what changed of a document goes with it. A window that comes to show another
    document reads everything again.
52. **D8.1.** The publication gains the location and the session's facts, with M3.A.

### 2026-12-25: by 0026

Appended after 0026 (gaps in the store and the application core) was decided. Nothing above was changed.

53. **D2.5, the turn.** Its budget holds for samples of progress as well as for messages (0026 item 4).
54. **D2.5, item 46, the scale session** measures publishing too, by itself, and counts all of the time where the system does
    not say what it took away, over budget being what more than half of the like inputs are. Until now it recorded nothing there and could not fail (0026 item 5).
55. **D7.4.** An `Ingest` without records says that a listing found nothing. The epoch does not tell one listing from another;
    the store does, and hears only the latest (0026 item 2).
56. **Item 48** holds for the ranges under one folder. The map over folders is still copied whole (0026 "Deferred").

### 2026-12-26: by M2.H

57. **D1.3, `StartJob`.** The archiver's executor builds the specification of *every* job on another thread, and calls the host there: one thread for all whose entries
    need not be looked up, in order, and one for each selection. Two things follow that the text does not mention. A command may come before there is a
    host to tell, and waits for it; a job cancelled by then is never started. And a preparation that fails must itself tell the store of the job's end.

### 2026-12-26: by 0040

Appended after 0040 (the store side of M2, reviewed) was decided.

58. **D2.5, the scale session.** It measures optimised code, for which the budget is stated: three crates are optimised in every profile. An `update` is over budget if it was over at the same place in each of five sessions, or, on Linux, if it
    stopped to wait once. This replaces item 54's "more than half of the like inputs" (0040 item 1). Item 46 stands.
59. **D2.1, "bounded by the definition and by the user's gestures".** A caller who has given up is let go of, and what is said of an argument that does not fit is cut to 200 characters (0040 item 5).

### 2026-12-26: by 0045, as built by M3.B

60. **D8.2, "answered … at once for a state change".** Not of a setting: whoever asks for one to be changed is answered when the storage has said that it has it, or at once if it had it already (0045 section 2). In force it is at once, as D4.2 has it.
61. **D3 and D4.** `Intent::SettingsChangeRequested`, `Message::SettingsKept` and `SettingsObserved`; `StoreTurn::settings_changed`. A store is made with a `SettingStorage`, which is asked what it holds before the first input.

### 2026-12-26: by M3.A, the derivations

Each fills a gap, but for 64, which changes the default order for names that are not ASCII. Numbers: `docs/research/store-collections-at-scale.md`, "What somebody waits for".

62. **D7.2, "a filter as `Spliced` or `Rebuilt`".** What the worker claims is the least that is true. Same order: covering splices. Another order over the same filter: `Permuted`. **Both new at once: `Rebuilt`,** since neither is true then; a splice after a sort in two steps would
    keep the toolkit's own state and take twice as long, and the adapter restores what a `Rebuilt` loses. The same rows as before: `CellsChanged` with no span, so that a list has nothing to do for a letter that changes nothing.
63. **D3, what a filter finds.** An entry is found if its *path* contains the text, with `/` as one of its letters, and what is on the way to it is shown too. So the same entries are found in folders and side by side; a folder that is found has everything that is in it; one on the way holds nothing else,
    and whoever selects it selects what they see (D6.3). No character is special, and nothing is trimmed. `FilterSpec::ignoring_case` is `false` by default (0035 section 4). **A surface where people expect that case does not count, which is all four, has to ask for it:** M3.D, E and F say so in their plans.
64. **Deferred 1, the portable order.** Accents, and other marks, count only if nothing else differs, so `é` stands with `e` and not after `z`, however the archive writes it; in Cyrillic a letter with a mark is a letter of its own, but for `ё`. Case goes by full folding (`ß` with `ss`). The owner confirmed the
    order as "digit runs by value, case-insensitive, no folders-first" (0019 D12), and that is as it was. The experiment that Deferred 1 asks for was run for the two Linux desktops (`docs/research/order-of-names.md`): GLib has a key, Qt lets nobody see its, and the two file managers differ from each other in more
    pairs than ours from either. So ours stays the default on both. Whoever puts an app together can still supply a platform's own. macOS and Windows are open.
65. **D6, the folder that is shown.** A filter that hides it does not leave it. It is empty until something in it is found again; else a letter that nothing there has would throw a person out, and taking the letter back would not bring them back. `LocationRequested` goes to a folder that is hidden, for the way up, and `CollectionSnapshot::folder_of` names it.
66. **D6, `CollectionSelection::by_parent`** is a `SelectedRows`, which reads as the map did and shares its blocks: an edit costs the block it changes and not the folders there are. This settles what item 56 left.
67. **D7.3, "a flag the worker polls".** Also in the middle of a sort, which is done in runs of 32,768.
68. **D5, a comparison of a million headers** (0037 item 4.7) makes a snapshot four times in a second in which nothing but some rows' marks differ. It shares the rows of the last one, and nothing is sorted.
    There is at most one covering span for each parent, also where D5.3 composes two steps: an archive with a doubt in each of 100,000 folders had the interface compare every span of the one with every span of the other.
69. **D2.5, the scale session** filters, letter by letter and with everything selected, as the ruling lists; and it runs a second time with the entries in 20,000 folders, something selected in each.

### 2026-12-26: by 0047, the second reading of these

70. **Amendment 63** holds but for parts of a path that say nothing: `./` is found in a list of whole paths and not in folders. Whether case counts is a field of the filter's node in each plan (0047 item 9).
71. **Amendment 64** is confirmed for letters with accents. **Changed:** a mark counts last only if it is of combining class 7, 8, 10 to 36, 107, 122, or 200 and more. The others are vowels, or join consonants (*u* and *uu* in Thai and Lao), and are letters in their place. Not built: M3.P.
    Its last conclusion, that ours stays the default on GNOME and KDE because their file managers differ from each other, does not follow, since they are two platforms. Ours stays meanwhile because the owner approved it (0019 D12). Motion 36.

### 2026-12-27: by M3.P, as built

72. **Amendment 71 is built** (`is_an_accent` in `order.rs`). By its letter a stroke or a slash *through* a character (class 1, as in `≠`) is a letter in its place too, so `≠` comes after `=` and all that begins with it. No letter that people write is composed so in Unicode, and nothing else was found that it moves.
73. **D8.1.** A publication has `archive_file` (0025 no. 26).

### 2026-12-27: by 0061 (not built: roadmap M3.AF)

74. **Amendment 63** holds, except where a search is shown in one list. There (`FoundRowsLayout::InOneList`, for GNOME, and Windows when it is built) only what was found itself has a row, and a folder there is whole: selecting it selects everything in it in the table. D6.3 stands. The old text stands as history.
75. **Amendment 65** holds, except that going to a folder (`Intent::LocationRequested`) ends a search in one list, also when it is the folder one is in (0061 section 5). The old text stands as history.

### 2026-12-31: by the owner (0019 D22, 0061 "Amendments"; not built: roadmap M3.AK)

76. **D6.3, "what cannot be seen is not selected",** gives way on KDE for one case: a folder that a search shows because a find is in it stands for the whole folder, as in Ark (`FolderOnTheWay::IsTheWholeFolder`). Its row says how much of it is shown. Everywhere else D6.3 stands: a row that the search hides is not selected by "Select All", and macOS's tree keeps `IsWhatIsShownOfIt` until M8. Amendments 63 and 74 stand with that exception. The old text stands as history.

### 2026-12-31: by M3.AE

77. **D9, `Spliced` on KDE.** Many splices at once are shown as `Rebuilt` is: if their number times the persistent indexes that views hold is over 50,000 (`MOST_INDEXES_CARRIED_THROUGH_SPLICES`). Qt goes through all of those for every run of rows that comes or goes, and `expandAll` makes one for each row, so that closing a search among 100,000 files held the window up for 5 s, and among a million for 14 s. What a view remembers comes back from the store either way (62). So KDE's cell in the row `Spliced` holds up to that size, which the table did not consider. What the store claims is as it was. It departs from no reason given there: the smaller signals are for keeping what the toolkit has, and here that is what costs.
