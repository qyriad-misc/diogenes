# Motion 03 — How do state, events and large collections flow between core and UI?

## Question
Four toolkits, four main loops (NSRunLoop/GCD main queue, GLib main context,
Qt event loop, DispatcherQueue), four item-view contracts
(NSOutlineView data source, GListModel, QAbstractItemModel, WinUI
ItemsSource/ItemsRepeater virtualisation). What is the single contract the
shared core offers them?

## Proposition
- **One owner of application state, on the UI thread.** A platform-neutral
  store holds document/session state. User gestures arrive as *intents*
  (action invoked with a context; prompt answered); background work reports
  back as *messages*. Both are applied on the UI thread; nothing else mutates
  state. Each realiser supplies one primitive: "run this closure on the UI
  thread soon" (a waker).
- **Two channels to the toolkit, chosen by size:**
  - *Small state is pushed*: titles, enablement, check states, job progress
    are observable values; the store marks what changed and realisers update
    exactly those widgets. Updates are coalesced per UI-loop turn.
  - *Large collections are pulled*: the core exposes a data-source contract
    (row count, stable row identity, cell value by (row, column), children
    for hierarchical views, current sort) plus change notifications (reset,
    range inserted/removed/changed). Each realiser adapts it to its toolkit's
    model contract. Rows are never materialised as widgets or per-row objects
    by the core.
- **Expensive derivations happen off the UI thread** (sorting or filtering a
  million entries, building the directory tree of a huge archive) and are
  swapped in as a new immutable snapshot with a reset/diff notification.
- **Blocking I/O never happens on the UI thread**, including "cheap" calls
  like stat on a network mount.

## Alternatives the opposition may champion
- **Elm/Crux-style pure core**: `update(event, model) -> effects`, view state
  as a serialisable snapshot, effects as data executed by the shell. Maximum
  testability; the question is whether it survives 10⁶-row collections.
- **Property-binding MVVM**: observable properties and commands bound by each
  platform's native binding machinery (KVO/Cocoa bindings, GObject property
  bindings, Qt properties, x:Bind/INotifyPropertyChanged).
- **Async core** (futures on a runtime, with the UI thread as a spawn target)
  rather than an explicit store + messages.
- **Core off the UI thread entirely** (actor owning state on its own thread;
  UI gets snapshots), so that no core bug can ever hitch the UI.

## The judge must decide
Ownership and threading of state; the collection contract (including whether
it is row-index- or identity-based, and how sorting, filtering, hierarchical
expansion and selection interact with it); and the minimal per-platform
primitive set.
