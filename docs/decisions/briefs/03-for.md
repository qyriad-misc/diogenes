# Brief 03 — FOR the proposition (state, events and large collections)

**Summary.** All four toolkits are single-thread-affine and all four item views *pull* cells
by position from a model on that thread, so the one contract that fits them without
translation loss is: one store that lives on the UI thread, small state pushed as dirty keys,
large collections pulled from immutable snapshots that workers build and the UI thread merely
swaps. Sharpened so that rows are addressed by **position inside one snapshot and by identity
across snapshots**, this is what each platform's own model contract already asks for
(`QPersistentModelIndex`, NSOutlineView's item identity, `IKeyIndexMapping`, GListModel's
same-object rule), expressed once in Rust. Its costs are real (four non-trivial collection
adapters, a visible delay on re-sort, UI-thread discipline enforced by lint and
instrumentation and not by construction), and each alternative pays more for less.

State of the record on 2026-12-24: `docs/research/abstract-ui-prior-art.md` did not exist yet
and no rulings existed, so nothing binds or conflicts. Every platform claim below is cited;
measurements are from a throwaway program, described under "Evidence".

## 1. What I changed in the proposition, and why

1. **Index *and* identity, with separate types.** The motion leaves "row-index- or
   identity-based" open. Answer: `SnapshotRow` is meaningful in exactly one snapshot;
   `EntryId` lasts for the document. Toolkits speak position; sorting, filtering, selection,
   expansion and scripting speak identity. Two types, because they say different things.
2. **`Permuted` is a notification of its own.** A sort is not a reset. Qt says of a reset that
   "the current item and any selected items will become invalid" [Q1], and offers
   `layoutChanged` with `VerticalSortHint` for exactly the same-rows-new-order case. A contract
   with only reset and range edits throws that away on every platform.
3. **Selection belongs to the collection contract, stored as ranges, carried by identity.**
   The toolkit owns the *gestures* (shift-click, rubber band, type-select); the store owns the
   *fact*. GTK and WinUI let the model side own selection outright [G3][W2]; Qt carries it
   by persistent index [Q1]; AppKit's documentation tells the data source to adjust it [A3].
4. **The primitive is `wake()`, not "run this closure".** The store keeps a typed inbox;
   the platform only promises to call back on the UI thread soon. N messages cost at most one
   pending wake, every message is `Debug` data that can be logged and replayed, and
   "run a closure on the UI thread" remains available as a convenience built on top.
5. **`update` returns effects as data.** I take the Elm/Crux side's best idea (a pure,
   toolkit-free transition function) and decline only its worst fit (the view as one
   serialised value).

## 2. The principle

A toolkit widget can be touched only from its loop's thread, and GListModel's own
documentation says the interface "is intended only to be used from a single thread" [G1].
Every state change that matters therefore *ends* on the UI thread. If state is owned there,
"what the store says" and "what the toolkit shows" are made consistent inside one loop turn.
If it is owned anywhere else there are two truths with a lag between them, and code to
reconcile them in four frontends.

The lag is not hypothetical. AppKit asks for enablement *synchronously*:
`validateMenuItem(_:)` returns a `Bool` now [A5]. GTK, Qt and WinUI are told
(`g_simple_action_set_enabled`, `QAction::setEnabled`, `IsEnabled`). A UI-thread store serves
both directions with one mechanism: push is "flush dirty keys", pull is "read the store".

## 3. The contract, in types

```rust
// crates/diogenes-store: no platform dependencies. std::fs and friends are denied in this
// crate through clippy.toml `disallowed-methods` [R1], so "no blocking I/O here" is checked.

/// Who an entry *is*, for the life of the document. Survives sort, filter, expansion, swaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(u32);

/// Where a row *sits* among its parent's children, in exactly one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SnapshotRow(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SnapshotGeneration(u64);

/// Immutable. Built on a worker, handed over in an `Arc`, read on the UI thread without locks.
#[derive(Debug)]
pub struct CollectionSnapshot { /* generation, Arc<EntryTable>, per-parent order, inverse map */ }

impl CollectionSnapshot {
    pub fn generation(&self) -> SnapshotGeneration;
    pub fn sort(&self) -> &SortSpec;
    pub fn child_count(&self, parent: Option<EntryId>) -> u32;
    pub fn child_at(&self, parent: Option<EntryId>, row: SnapshotRow) -> EntryId;
    pub fn locate(&self, entry: EntryId) -> Option<(Option<EntryId>, SnapshotRow)>; // O(1)
    pub fn is_expandable(&self, entry: EntryId) -> bool;
    pub fn cell(&self, entry: EntryId, column: ColumnId) -> CellValue<'_>;
}

/// A value, not a string: each realiser formats with its platform's own formatter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellValue<'snapshot> {
    Text(&'snapshot str), ByteCount(u64), Timestamp(UnixNanos), Kind(EntryKind), Absent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectionChange {
    /// A different set of rows. Nothing positional carries over.
    Reset,
    /// The same rows in a new order. Selection, expansion and focus carry over by `EntryId`.
    Permuted,
    Inserted { parent: Option<EntryId>, rows: Range<SnapshotRow> },
    Removed  { parent: Option<EntryId>, rows: Range<SnapshotRow> },
    Changed  { parent: Option<EntryId>, rows: Range<SnapshotRow>, columns: ColumnSet },
}
```

```rust
#[derive(Debug)]
pub enum Intent {                       // from the user, via a realiser, on the UI thread
    ActionInvoked    { action: ActionId, context: ActionContext },
    PromptAnswered   { prompt: PromptId, answer: PromptAnswer },
    SortRequested    { collection: CollectionId, sort: SortSpec },
    SelectionChanged { collection: CollectionId, generation: SnapshotGeneration, selected: RowRanges },
}

#[derive(Debug)]
pub enum Message {                      // from workers, via the inbox
    EntriesListed   { document: DocumentId, batch: Arc<EntryBatch> },
    SnapshotDerived { collection: CollectionId, epoch: DerivationEpoch,
                      snapshot: Arc<CollectionSnapshot>, change: CollectionChange, selected: RowRanges },
    JobProgressed   { job: JobId, progress: JobProgress },
    JobNeedsAnswer  { job: JobId, prompt: PromptRequest },
    JobFinished     { job: JobId, outcome: JobOutcome },
}

#[derive(Debug)]
pub enum Effect { StartJob(JobSpec), AnswerJob(JobId, PromptAnswer), Derive(DerivationRequest), Probe(ProbeRequest) }

/// The only code that mutates `AppState`. No I/O, no toolkit, no threads: a plain function to test.
fn update(state: &mut AppState, input: StoreInput, changed: &mut ChangeSet) -> Vec<Effect>;

/// The one thing a platform must supply. Idempotent; callable from any thread.
pub trait UiThreadWaker: Send + Sync + Debug { fn wake(&self); }

/// `!Send`. Constructed on the UI thread, it cannot leave it: the compiler holds the rule
/// "nothing else mutates state", not a comment.
#[derive(Debug)]
pub struct Store { /* AppState, ChangeSet, inbox receiver, effect executor, Arc<dyn UiThreadWaker> */ }

impl Store {
    pub fn dispatch(&mut self, intent: Intent);            // marks dirty keys, schedules one flush
    pub fn inbox(&self) -> StoreInbox;                     // Send + Clone: post(Message) then wake
    pub fn drain(&mut self, sink: &mut dyn ChangeSink);    // the wake callback: apply inbox, flush once
    pub fn read<T>(&self, key: Observable<T>) -> T;        // synchronous pull of small state
    pub fn collection(&self, id: CollectionId) -> &Arc<CollectionSnapshot>;
}
```

`Observable<T>` keys come from the central definition (Motion 01/02): there is no general
reactive graph, only a bitset of declared keys plus a per-collection list of
`CollectionChange`, flushed once per turn.

## 4. The per-platform primitive set

Three things per realiser: a waker, a `ChangeSink` for small state, and one collection adapter.

| | Waker | Model contract the adapter implements | Identity hook the toolkit already has |
|---|---|---|---|
| macOS | block on `DispatchQueue.main` [A6] | `NSOutlineViewDataSource`: "retrieves data values as needed"; "retrieves only the data that needs to be displayed" [A1] | "you must always return the same object for an item" [A2] |
| GNOME | `g_main_context_invoke` [G5] | custom `GListModel`: "may create objects lazily"; consumer holds only "user visible" items [G1] | same object per position [G1]; own `GtkSelectionModel` [G3] |
| KDE | `QMetaObject::invokeMethod(context, fn)`: "thread-safe" [Q3] | `QAbstractItemModel`; `createIndex(row, column, id)` carries `EntryId` [Q1] | `QPersistentModelIndex` + `changePersistentIndex` [Q1] |
| Windows | `DispatcherQueue.TryEnqueue` [W4] | `IList` + `INotifyCollectionChanged` (+ `IItemsRangeInfo`) [W1] | `ISelectionInfo` [W2], `IKeyIndexMapping` [W3] |

Microsoft's stated reason for index ranges is my reason for `SnapshotRow`: "This avoids item
pointers, which may not be correct or stable" [W1]. GTK's advice for scale is my reason for
the adapter: "you should make a custom GListModel implementation" [G2].

## 5. Worked example A: sort a 1 000 000-entry archive by Size, three rows selected

1. The user clicks the Size header. macOS: `tableView(_:sortDescriptorsDidChange:)`, whose
   documentation says "The data source typically sorts and reloads the data, and adjusts the
   selections accordingly" [A3]. GNOME: `GtkSorter::changed` on the column view's sorter;
   read `primary-sort-column` (GTK 4.10+) [G4]. KDE: the view calls the model's virtual
   `sort(column, order)`, whose base implementation "does nothing" [Q1]. Windows: the header
   control the realiser built. All four become `Intent::SortRequested`.
2. `update` records the new `SortSpec` (dirty key: sort indicator, which flips this turn),
   bumps the epoch, returns `Effect::Derive`. UI-thread cost: microseconds. The old snapshot
   keeps answering pulls; scrolling does not stop.
3. A worker sorts (172 ms measured), re-expresses the selection as ranges in the new order
   (4.5 ms for 500 000 selected rows), posts `SnapshotDerived`, calls `wake()`.
4. `drain` drops the message if its epoch is stale (the user clicked again), else swaps one
   `Arc` (about 0.1 ms) and emits `Permuted`.
5. Each adapter says it in its toolkit's words:
   - **macOS**: `reloadData()` ("reload the data for visible cells" [A4]), then
     `selectRowIndexes` from the ranges. Expansion survives because the item objects are the
     same ones.
   - **KDE**: `layoutAboutToBeChanged(…, VerticalSortHint)`; for each of
     `persistentIndexList()`, `changePersistentIndex(old, locate(id))`; `layoutChanged`.
     QTreeView keeps selection, current item and expansion because we kept identity [Q1].
   - **GNOME**: `items-changed(0, n, n)`; the adapter is also the `GtkSelectionModel`, so
     `is_selected(position)` is answered from the store and nothing is lost.
   - **Windows**: a collection reset; `ISelectionInfo::GetSelectedRanges` is answered from the
     store [W2].

Streaming a listing in (tar.gz) is the same path with `Inserted` ranges: `insertRows`,
`items-changed(pos, 0, k)`, `beginInsertRows`, a collection `Add`.

## 6. Worked example B: extract 500 000 small files to a slow network share, with a conflict

1. "Extract" arrives as `ActionInvoked` with the selection as context. `update` returns
   `Effect::Probe` (free space, writability) and `Effect::StartJob`. The probe runs on a
   worker; if the mount hangs, the window shows "Checking destination…", not a beachball,
   because the UI thread never made the call.
2. Workers finish files far faster than a screen refreshes. The job engine samples
   (Motion 08); each sample is `post` + `wake()`, and `wake()` is idempotent, so a flood costs
   at most one callback per turn. `drain` applies them all and flushes
   `Observable::JobProgress(job)` once.
3. The `ChangeSink` updates exactly the views of that key, whichever facilities Motion 08
   settles on for each platform (its list: NSProgress, KJob/KUiServerV2JobTracker, taskbar
   progress, GNotification). Small state, pushed, coalesced.
4. A name collides. The worker parks and posts `JobNeedsAnswer`; `update` records a pending
   prompt; each realiser presents it in its idiom (Motion 02's "prompts as questions"). The
   answer returns as `Intent::PromptAnswered`; `update` returns `Effect::AnswerJob`. Other
   jobs never stopped, and the whole episode is a sequence of printable values, replayable
   in a test with no toolkit.

## 7. Costs, and why they are worth paying

- **Four collection adapters are the hardest code in each frontend**, and GTK's tree case is
  the least comfortable: `GtkTreeListModel` owns flattening and expansion. Whether expansion
  survives a child model's `items-changed(0, n, n)` I have not verified; if not, the adapter
  re-expands from the store's expanded set. This needs an experiment and a research entry.
- **Realisers still materialise some per-row objects** (a GObject per visible row; an item
  object per NSOutlineView node it asks about). The promise is that the *core* does not.
- **Re-sort is visibly asynchronous**: the indicator flips at once, rows follow a few hundred
  milliseconds later at 10⁶. That beats a frozen window. Qt's documentation of the proxy
  model's filter shows the other side of the trade: the pattern "is matched against every row
  in the source model, so a complex or malformed pattern can slow down or freeze the entire
  application, especially when used with large models" [Q2].
- **We forgo toolkit conveniences** (`QSortFilterProxyModel`, `GtkSortListModel`, Cocoa
  bindings) and must feed each platform's collation into core sort keys. In exchange, sort
  and filter are written once, run off-thread, and are testable.
- **A slow `update` hitches the UI.** Mitigations are a lint and a per-input time budget that
  logs the offending input. That is discipline, not proof.
- Coarse `Reset`/`Permuted` at scale gives up row animations. Fine diffs for small
  collections can be added later without changing the contract.

## 8. The alternatives

**Elm/Crux core.** Keep `update → effects`; I have. Reject the view-as-value: Crux exists to
drive a shell "built in the platform native language" [C1], which is why "all messages are
serialized, sent across the boundary, then deserialized using Bincode" [C2]. Our realisers are
Rust in the same process; that boundary buys nothing here. Measured at 10⁶ rows: building a
formatted view model 895 ms, bincode 80 ms and 69 MB, per render, against 47 ns per pulled
cell. A *windowed* view model is the pull contract plus an asynchronous round trip, which is
the next objection.

**Core off the UI thread.** Xi tried precisely this. Levien: "I now firmly believe that the
process separation between front-end and core was not a good idea"; fetching visible lines
asynchronously "took months to get it right. By contrast, if we just had the text available as
an in-process data structure for the UI to query, it would have been quite straightforward";
and "in an interactive system, it's generally possible to observe internal states" [X1]. (Xi
split *processes*; an in-process actor avoids the JSON but not the asynchrony.) The actor's
real virtue, heavy work off the UI thread, is already in the proposition as snapshots.

**Native-binding MVVM.** Four binding systems means four reflective projections of every
view-model, each in the platform's object system. `{x:Bind}` "generates source code at compile
time" into the code-behind language, and `{Binding}` from non-.NET code needs
`BindableAttribute` or `ICustomPropertyProvider` [W5]. That is per-platform glue of exactly the
kind VISION.md calls "a cost to be justified each time", and it does nothing for 10⁶ rows. KDE's
own Ark shows what the per-row-object route looks like: every `Archive::Entry` is a `QObject`
with `Q_PROPERTY`s, and sorting is a `QSortFilterProxyModel` subclass [K1]. (I have not
measured Ark at 10⁶ entries.) A realiser may still use a native binding internally where that
is the idiom.

**Async core.** It needs an executor on each of four loops, and the primitive under any such
executor is the waker we already require. Mutation across `await` points hides the
intermediate states that messages name. A `spawn_local` can be layered on later; the rule
that only `update` mutates should not move.

## 9. What I ask the judge to rule

One `!Send` store on the UI thread; `update(state, input) -> effects`; `wake()` as the sole
loop primitive; declared-key push for small state; `CollectionSnapshot` pull with
`SnapshotRow` inside a generation and `EntryId` across; `Reset | Permuted | Inserted | Removed
| Changed`; selection in the store as ranges; derivations and all I/O on workers.

## Evidence

**Measurement (verified by experiment, 2026-12-24).** A single-threaded Rust program (rustc
1.97, `--release`, 4-vCPU Xeon 2.1 GHz VM) over 10⁶ synthetic entries in 20 000 directories.
Flat sort by lowercased name 425 ms (+56 ms to build keys); by size 172 ms; sorting every
directory's children 184 ms; substring filter 223 ms; 10⁶ random `cell` pulls 47 ns each;
`order` vector 4 MB; snapshot swap 0.11 ms; selection remap 4.5 ms; materialise `Vec<RowVm>`
895 ms; bincode 1.3 serialise 80 ms / 69 MB. Byte-wise comparison only: real platform
collation will be slower, which is unmeasured. Source, in a scratch directory that may not
survive: `/tmp/claude-0/s/696068242576/scratchpad/litigation/m03for/exp/src/main.rs`.

**Not verified:** NSOutlineView's eagerness in requesting children of expanded items; GTK
tree expansion across child-model changes; any behaviour on a real macOS or Windows machine.

**Sources (all fetched 2026-12-24).**

- [A1] NSOutlineView — https://developer.apple.com/documentation/appkit/nsoutlineview
- [A2] NSOutlineViewDataSource — https://developer.apple.com/documentation/appkit/nsoutlineviewdatasource
- [A3] `tableView(_:sortDescriptorsDidChange:)` — https://developer.apple.com/documentation/appkit/nstableviewdatasource/tableview(_:sortdescriptorsdidchange:)
- [A4] `NSTableView.reloadData()` — https://developer.apple.com/documentation/appkit/nstableview/reloaddata()
- [A5] `validateMenuItem(_:)` — https://developer.apple.com/documentation/appkit/nsmenuitemvalidation/validatemenuitem(_:)
- [A6] `DispatchQueue.main` — https://developer.apple.com/documentation/dispatch/dispatchqueue/main
- [G1] GListModel — https://docs.gtk.org/gio/iface.ListModel.html
- [G2] GTK 4 list widget overview — https://docs.gtk.org/gtk4/section-list-widget.html
- [G3] GtkSelectionModel — https://docs.gtk.org/gtk4/iface.SelectionModel.html
- [G4] GtkColumnViewSorter — https://docs.gtk.org/gtk4/class.ColumnViewSorter.html
- [G5] `g_main_context_invoke` — https://docs.gtk.org/glib/method.MainContext.invoke.html
- [Q1] QAbstractItemModel (Qt 6) — https://doc.qt.io/qt-6/qabstractitemmodel.html
- [Q2] QSortFilterProxyModel, `filterRegularExpression` — https://doc.qt.io/qt-6/qsortfilterproxymodel.html
- [Q3] `QMetaObject::invokeMethod` — https://doc.qt.io/qt-6/qmetaobject.html
- [W1] ListView and GridView data virtualization — https://learn.microsoft.com/en-us/windows/apps/develop/performance/listview-and-gridview-data-optimization
- [W2] ISelectionInfo — https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.data.iselectioninfo
- [W3] IKeyIndexMapping — https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.ikeyindexmapping
- [W4] `DispatcherQueue.TryEnqueue` — https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.dispatching.dispatcherqueue.tryenqueue
- [W5] Windows data binding in depth — https://learn.microsoft.com/en-us/windows/apps/develop/data-binding/data-binding-in-depth
- [C1] Crux book, overview — https://redbadger.github.io/crux/
- [C2] Crux README — https://github.com/redbadger/crux/blob/master/README.md
- [X1] Raph Levien, "xi-editor retrospective" (2020) — https://raphlinus.github.io/xi/2020/06/27/xi-retrospective.html
- [K1] Ark `kerfuffle/archiveentry.h`, `part/archivemodel.h`, `part/archivesortfiltermodel.h` (master) — https://invent.kde.org/utilities/ark
- [R1] Clippy `disallowed_methods` — https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods
