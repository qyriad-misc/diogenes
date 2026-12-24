# Motion 03 — brief AGAINST the proposition

*As of 2026-12-24. No rulings exist yet in `docs/decisions/`, and
`docs/research/abstract-ui-prior-art.md` was absent when this was written, so
every platform claim below is sourced directly (§8).*

**Summary.** The proposition puts the one writer of application state on the
UI thread and offers the toolkits a mutable, row-indexed model with
`reset`/range notifications; both halves turn "never freeze a window" into a
convention each contributor must remember, and the second half has no way to
say "reordered", so on KDE a sort destroys selection and tree expansion.
I champion **published snapshots**: one writer per document *off* the UI
thread, publishing immutable, versioned, identity-keyed snapshots that any
thread may read synchronously, with each realiser choosing its toolkit's
native transition between the snapshot it is showing and the newest one.
This keeps everything the proposition gets right (single writer, synchronous
pull, off-thread derivation) while making the UI thread's work
O(visible rows) by construction and making automation a peer of the UI rather
than a guest on its thread.

## 1. What the proposition gets right

- **One writer.** State changed in one place, by intents and messages. Kept.
- **Synchronous pull for collections.** All four item views ask for row
  counts and cell values synchronously on the UI thread; an answer that is
  not already in memory is a hitch. Kept: the realiser pulls from an
  in-process immutable snapshot.
- **No widgets and no per-row core objects; derivations off-thread; no
  blocking I/O on the UI thread; one "wake the UI loop" primitive.** Kept.

The disagreement is about *which thread holds the writer*, and about *what
shape the collection contract has*.

## 2. The alternative, concretely

```rust
// crate: diogenes-core (no platform dependencies)

/// Identity of an entry for the life of a session. Never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(u32);

/// A position in ONE `CollectionSnapshot`. It means nothing in any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row(u32);

/// The write side and the read side of one open archive.
/// `Clone + Send + Sync`: the UI thread, a D-Bus thread, a COM RPC thread
/// and a test all hold the same thing.
#[derive(Debug, Clone)]
pub struct SessionHandle { /* intent sender + Arc<Published> */ }

impl SessionHandle {
    /// A gesture. Returns at once; the effect arrives as a newer snapshot.
    pub fn send(&self, intent: SessionIntent) -> IntentSeq;
    /// An automation verb: same intent, but the caller wants the outcome.
    pub fn request(&self, intent: SessionIntent) -> PendingOutcome;
    /// Wait-free read of the newest snapshot. Any thread.
    pub fn latest(&self) -> Arc<SessionSnapshot>;
    /// "A newer snapshot exists." No payload, so wake-ups coalesce for free.
    pub fn subscribe(&self, waker: Arc<dyn SnapshotWaker>) -> Subscription;
}

/// The whole per-platform primitive set: get `wake` onto the UI loop.
/// (GCD main queue / GLib main context / queued Qt invocation /
/// DispatcherQueue.)
pub trait SnapshotWaker: Send + Sync + std::fmt::Debug { fn wake(&self); }

#[derive(Debug)]
pub struct SessionSnapshot {
    pub version: Version,
    /// Every intent up to here is reflected; lets a realiser tell its own
    /// echo from news.
    pub applied_through: IntentSeq,
    /// Title, action enablement and check states, job progress, open
    /// prompts. Plain values; a realiser diffs two of these to push, or
    /// reads one to answer a pull.
    pub small: SmallState,
    pub browser: Arc<CollectionSnapshot>,
}

impl CollectionSnapshot {
    // Every method is O(1) or O(log n). There is no O(n) call to make.
    pub fn len(&self, parent: Option<EntryId>) -> u32;
    pub fn id_at(&self, parent: Option<EntryId>, row: Row) -> EntryId;
    pub fn row_of(&self, id: EntryId) -> Option<(Option<EntryId>, Row)>;
    pub fn cell(&self, id: EntryId, column: ColumnId) -> CellValue<'_>;
    pub fn sort(&self) -> &SortSpec;

    // View state is held by identity in the core and arrives already
    // projected onto this snapshot's rows (projection done off-thread).
    pub fn selected(&self, parent: Option<EntryId>) -> &RowRanges;
    pub fn focused(&self) -> Option<EntryId>;
    pub fn is_expanded(&self, id: EntryId) -> bool;

    /// How the snapshot a realiser is still showing relates to this one.
    pub fn relation_from(&self, shown: &CollectionSnapshot) -> CollectionRelation;
}

#[derive(Debug)]
pub enum CollectionRelation {
    Identical,
    CellsChanged(EntryIdSet),
    /// Same members, new order. The case `reset`/range cannot say.
    Reordered,
    /// A few contiguous inserts/removes (streamed listing, delete, add).
    Spliced(SmallVec<[Splice; 4]>),
    /// Anything else. Identities still translate through `row_of`.
    Rebuilt,
}

#[derive(Debug)]
pub enum SessionIntent {
    Invoke { action: ActionId, on: EntryIdSet },
    /// Positional, compact, and pinned to the snapshot it was made against;
    /// the core translates rows to identities, off-thread.
    SelectionEdited { against: Arc<CollectionSnapshot>, parent: Option<EntryId>,
                      selected: RowRanges, focus: Option<Row> },
    SortRequested(SortSpec), FilterEdited(String),
    Expanded(EntryId), Collapsed(EntryId),
    PromptAnswered { prompt: PromptId, answer: PromptAnswer },
}

// The only `&mut Session` in the program. One of these per open archive,
// plus one for application-wide state.
fn run_session(mut session: Session, inbox: Receiver<Envelope>, out: Publisher) {
    for envelope in inbox {                      // intents and worker messages
        let effects = session.apply(envelope);   // plain function; unit-testable
        effects.dispatch();                      // jobs, derivations → inbox
        if session.is_dirty() { out.publish(session.snapshot()); } // swap + wake
    }
}
```

`Session::apply` is the Elm/Crux idea (effects as data, tested without a
toolkit or a thread); the snapshot is *not* serialised across a boundary,
which is where the motion rightly doubts Crux at 10⁶ rows. Each realiser's
loop is: on `wake`, take `latest()`, ask `relation_from(shown)`, perform the
toolkit's own choreography, replace `shown`.

## 3. Argument: a core mistake should cost freshness, not responsiveness

The proposition contains two *rules* — "expensive derivations happen off the
UI thread" and "blocking I/O never happens on the UI thread" — and one
*structure* that makes both easy to break: the reducer runs on the UI thread,
and Rust has no effect system to stop it calling `Path::exists` or looping
over entries. Whether a derivation is "expensive" depends on the user's
archive, not on the code.

I measured ordinary-looking reducer steps over a synthetic archive (throwaway
`bench.rs`, `rustc -O` 1.97, 4-vCPU Linux sandbox; naive `HashSet<u64>`
selection and `HashMap` identity lookups, i.e. what a first implementation
looks like):

| Step                                              | 163 k entries | 1.1 M entries |
|---------------------------------------------------|--------------:|--------------:|
| Materialise a select-all identity set             |        6.2 ms |        161 ms |
| "N items, X GB" status text (sum over selection)  |       12.7 ms |        228 ms |
| Enablement predicate "any directory selected?"    |       12.2 ms |        287 ms |

The frame budget is 16.7 ms at 60 Hz and 8.3 ms at 120 Hz. None of these is
on the motion's list of expensive things (sort, filter, tree build), and all
of them can be made fast with a better data structure (the same sum over a
dense column took 0.7 ms). That is the point: under the proposition, picking
the slow structure **freezes every window in the process**; under published
snapshots it delays a status label while scrolling continues. On Windows the stakes are explicit:
a window that has not pumped messages for 5 s is "not responding" and gets
ghosted [W1].

Once every per-entry and per-selection derivation has been moved off-thread
by hand, with generation counters to discard stale results, the UI-thread
store holds leftovers and relays messages between workers. It has become an
actor in everything but thread, and it kept the catastrophic failure mode.
This repository is built by many agents with partial context (CLAUDE.md,
"Use subagents liberally"); a property the type system gives you — realiser
crates never see `&mut Session`, and the snapshot API has no O(n) method —
is worth more here than a rule in a document.

## 4. Argument: the toolkits want identity and snapshot pairs, not rows and deltas

The proposition's contract is `QAbstractItemModel`'s shape generalised: cell
by (row, column), with `reset` and range inserted/removed/changed. Look at
what each toolkit actually keys on:

| Toolkit | Row currency it depends on | Source |
|---|---|---|
| AppKit `NSOutlineView` | The item *object*: "requires that each item in the outline view be unique. In order for the collapsed state … to remain consistent between reloads you must always return the same object for an item." | [A1] |
| GTK `GListModel` + `GtkMultiSelection` | A `GObject` per item; selection is re-found across `items-changed` by **pointer identity** of those objects. | [G1][G2] |
| Qt `QAbstractItemModel` | (row, parent) plus persistent indexes that *the model* must remap on a layout change. | [Q1] |
| WinUI `ListView` | Index plus item object; the data source may own selection as index ranges via `ISelectionInfo`. | [W2][W3] |

AppKit and GTK key on the identity of a per-item object outright. Qt demands
an old-position → new-position mapping, which only identity can supply. WinUI
offers index ranges because, under virtualisation, "item pointers … may not
be correct or stable" [W2] — so there the data source must own the mapping
from index to entry. In none of the four is the row index the durable key;
it is the per-snapshot projection of one. And Qt's bracket
protocol (`beginInsertRows` *before* the store changes, `endInsertRows`
after [Q1]) presumes the model can answer for the old state and then the new
one — i.e. two snapshots. A core that emits deltas is choosing one toolkit's
notification vocabulary for all four; a core that publishes snapshots plus
their relation lets each realiser use its own.

"Chosen by size" is also the wrong axis for the two channels. What decides
push versus pull is whether the toolkit *asks* or *is told*, and that varies
by platform for the same datum: AppKit pulls enablement through
`validateUserInterfaceItem:` [A2] where GTK and Qt are pushed it. A snapshot
serves both — read one to answer a pull, diff two to push — with one
mechanism instead of two.

## 5. Failure scenarios

**KDE Plasma — sort with state.** A 480 k-entry tarball in tree mode, three
folders expanded, 200 rows selected; the user clicks the *Size* header. The
proposition sorts off-thread and swaps the result in "with a reset/diff
notification". No set of range inserts/removes describes a permutation short
of removing and re-adding everything, so it is a reset. Qt: "When a model is
reset … the current item and any selected items will become invalid" [Q1],
and `QTreeView::reset()` begins with `d->expandedIndexes.clear()` [Q2].
Selection gone, tree collapsed. Qt's own answer for a sort
is `layoutAboutToBeChanged` → `changePersistentIndex` → `layoutChanged` [Q1],
which needs each persistent index's new row. *Alternative:* the realiser sees
`Reordered`, maps each persistent index's `internalId` through
`row_of(EntryId)` on the new snapshot, and emits the layout change.

**GNOME — reset while something is selected.** A flat 1.1 M-row view, three
rows selected; the user types in the filter and one selected row drops out.
The proposition's realiser emits `items-changed(0, n_old, n_new)`.
`GtkMultiSelection` parks the selected objects and then calls
`g_list_model_get_item()` for each added position until it has re-found all
of them by pointer [G2]; the filtered-out row is never found, so it walks all
`n_new` positions on the UI thread, materialising a per-row `GObject` for
each. The surviving selections are kept only if the realiser returns the
*same* `GObject` for the same entry — an identity→object cache the
row-indexed contract gives it no reason to have. *Alternative:* selection is
core-held by identity and arrives as `selected()` ranges, so the realiser
can implement `GtkSelectionModel` itself — GTK documents it as the interface
to implement "if you want detailed control about how selections should be
handled" [G3] — answering `is_selected` from those ranges. Nothing is parked
and nothing is walked. This matters beyond the reset: stock
`GtkMultiSelection` fetches and stores a `GObject` for every row it selects
[G2], so Select All on this view is itself O(rows) on the UI thread unless
selection lives outside it. WinUI's `ISelectionInfo` [W3] is the same idea,
offered by the platform.

**Windows — automation.** PowerShell opens `D:\big.zip` through the COM
object model, enumerates `Entries`, then calls a synchronous `ExtractAll`.
Under the proposition all state, reads included, is behind the UI thread. If
the automation objects live in the UI thread's single-threaded apartment,
then "A call to an object is received as a window message" there [W4]: a
million-entry enumeration is a million messages through the UI queue, and
`ExtractAll` cannot wait for completion without blocking or re-entrantly
pumping that loop (the same page warns that blocking an STA thread's message
loop stops cross-apartment calls from completing). If they live in the
multithreaded apartment, every call must post a closure to the UI thread and
block on it: the same traffic. *Alternative:* the
objects are free-threaded; a property read is `handle.latest()` on the RPC
thread and `ExtractAll` is `handle.request(..)` waited on there, which the
MTA permits ("threads need not retrieve and dispatch messages" [W5]). The UI
thread sees only ordinary snapshot wake-ups. The same holds for any D-Bus
connection serviced off the GLib or Qt loop.

**macOS — two documents, one process.** `huge.zip` (1.1 M entries) and
`small.zip` are open; the user presses ⌘A in the first while the second is
mid-scroll. Under the proposition the steps in §3's table run on the one main
thread; on the machine measured they total several hundred milliseconds, in
which *both* windows are dead. *Alternative:* each document has its own
writer; `small.zip` is untouched and `huge.zip` keeps scrolling its current
snapshot until the status text arrives.

A proposition-side realiser could patch the first two scenarios if the
contract were amended with a permutation notice, `row_of`, and core-owned
selection. Those amendments *are* the identity-keyed snapshot contract; the
judge should adopt it by name rather than by accretion.

## 6. What this alternative costs

- **No read-your-writes on the UI thread.** After `send`, the realiser's
  snapshot is briefly older than the widget the user just toggled. Native
  toggles flip themselves, so the realiser must not stomp them with a stale
  echo; `applied_through` exists for exactly that. This is real, permanent
  care in every realiser.
- **The xi-editor lesson.** Its author concluded that "adding async made
  everything more complicated" and wished for "the text available as an
  in-process data structure for the UI to query" [X1]. I take that seriously
  and claim the distinction honestly: xi had a process boundary and
  serialisation, and the UI could not query synchronously. Here the snapshot
  *is* that in-process structure; only writes are asynchronous.
- **Intents can race the world.** An `Invoke` may name an entry a running job
  has since deleted. But identity-addressed commands arriving at arbitrary
  times are what automation requires anyway; the core needs that answer
  either way, and here the UI uses the same path.
- **Two snapshots are alive during a transition** (about 4 MB of row order
  per million rows at `u32`; cell data is shared).
- **A slow reducer still shows.** As stale state rather than a frozen
  window — better, not free. Heavy derivations still go to workers.

## 7. What the judge should rule

1. **Ownership and threading.** One writer per document (and one for the
   application), off the UI thread, hosting a plain `apply` function. Reads
   are pure functions over immutable versioned snapshots, on any thread.
2. **Collection contract.** Identity is the key; `Row` is a per-snapshot
   projection. Snapshots plus `CollectionRelation`, not a mutable model plus
   deltas. Selection, focus and expansion are core state held by identity and
   delivered projected; the toolkit owns them only for the duration of a
   gesture and reports edits positionally against a named snapshot.
3. **Per-platform primitive.** One: deliver a payload-free `wake` to the UI
   loop.

## 8. Sources

- [Q1] Qt 6 `QAbstractItemModel` — reset, layout change, begin/end brackets.
  <https://doc.qt.io/qt-6/qabstractitemmodel.html>
- [Q2] qtbase `dev`, `src/widgets/itemviews/qtreeview.cpp`,
  `QTreeView::reset()`; `qtreeview_p.h`, `QSet<QPersistentModelIndex>
  expandedIndexes`. Read 2026-12-24.
  <https://raw.githubusercontent.com/qt/qtbase/dev/src/widgets/itemviews/qtreeview.cpp>
- [G1] GIO `GListModel` — items are objects of one type; "intended only to
  be used from a single thread".
  <https://docs.gtk.org/gio/iface.ListModel.html>
- [G2] GTK `main`, `gtk/gtkmultiselection.c`,
  `gtk_multi_selection_items_changed_cb` (re-finding by pointer) and
  `gtk_multi_selection_toggle_selection` (one `g_list_model_get_item` per
  changed position). Read 2026-12-24.
  <https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkmultiselection.c>
- [G3] `GtkSelectionModel` interface, "Implementing".
  <https://docs.gtk.org/gtk4/iface.SelectionModel.html>
- [A1] AppKit `NSOutlineViewDataSource`, Overview.
  <https://developer.apple.com/documentation/appkit/nsoutlineviewdatasource>
- [A2] AppKit `NSUserInterfaceValidations`.
  <https://developer.apple.com/documentation/appkit/nsuserinterfacevalidations>
- [W1] `IsHungAppWindow` — "has not called PeekMessage within the internal
  timeout period of 5 seconds".
  <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-ishungappwindow>
- [W2] ListView and GridView data virtualization (Windows App SDK).
  <https://learn.microsoft.com/en-us/windows/apps/develop/performance/listview-and-gridview-data-optimization>
- [W3] `Microsoft.UI.Xaml.Data.ISelectionInfo`.
  <https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.data.iselectioninfo>
- [W4] COM single-threaded apartments.
  <https://learn.microsoft.com/en-us/windows/win32/com/single-threaded-apartments>
- [W5] COM multithreaded apartments.
  <https://learn.microsoft.com/en-us/windows/win32/com/multithreaded-apartments>
- [X1] Raph Levien, "xi-editor retrospective" (2020), "Async is a complexity
  multiplier". <https://raphlinus.github.io/xi/2020/06/27/xi-retrospective.html>
- Crux (pure core, effects as data): <https://redbadger.github.io/crux/>
- Measurements: verified by experiment, 2026-12-24 — a throwaway Rust
  program building a synthetic archive of 10⁵ and 10⁶ file paths (163 510 and
  1 100 195 entries including directories) and timing each step once;
  single run, not a rigorous benchmark. Not verified on macOS, Windows, or
  under a real toolkit: the four scenarios are derived from the cited
  documentation and source, not from running the app.
