# Decision 0010: GNOME frontend — GTK objects built in Rust from the plan, one collection object over the store, gio automation off the UI thread, and drag-out that extracts after the drop

## Status

Decided 2026-12-25; litigated (briefs: `briefs/10-for.md`, `briefs/10-against.md`).
Outcome: **synthesis**. Widgets, actions, collection, settings and floor are the
proposition's, which the opposition conceded. Drag-out is offered, as the opposition
asked, with a later starting point than it proposed. The D-Bus threading is common to
both briefs. The portal analysis is the opposition's.

This settles gap G1 of `ARCHITECTURE.md`. It asks for small amendments to 0003, 0008,
0012 and 0013, listed under "Consequences". It contradicts none of them.

## Decision

### D1. Widgets

1. `diogenes-realise-gnome` uses the crates `gtk4` and `libadwaita` and constructs every
   widget in Rust from `GnomePlan`. No `.ui`, no Blueprint, no composite templates, no
   `GtkBuilder`, no relm4. List cells use `GtkSignalListItemFactory`.
2. **The rule for artifacts: a file is emitted only if something other than our own process
   reads it.** D8 is the resulting list.
3. `GnomePlanCondition::WindowNarrowerThan` is realised as an `AdwBreakpoint`; the shortcuts
   window is an `AdwShortcutsDialog`. Both are built from plan nodes.
4. The budget for hand-written non-Rust source on GNOME is zero.

### D2. Actions and menus

1. Every action offered on GNOME is a `GSimpleAction` whose name is its wire id, in `app.`
   or `win.`; the plan says which (`GnomeActionName { group: GnomeActionGroup, id: ActionId }`).
   Widgets and menus refer to it by detailed name. The realiser never sets a button's
   sensitivity by hand: `StoreTurn::changed` drives `set_enabled`, and GTK does the rest.
2. Menus are `GMenu` objects built from the plan. Accelerators are set with
   `set_accels_for_action` from the plan.
3. `activate` dispatches `Intent::ActionInvoked`. This holds for a remote
   `org.gtk.Actions.Activate` too: it is a click by another route and may open a dialog. It
   is UI scripting and a test surface (`xtask verify gnome` compares `org.gtk.Actions` with
   the plan). It is **not** the automation interface.

### D3. The designed D-Bus interface

1. It is exported with gio, on the connection `GApplication` owns, under the application's
   one bus name. No `zbus`, no second connection. `org.gnome.ArchiveManager1` is not claimed.
2. It is served by a thread of its own:

   ```rust
   // diogenes-realise-gnome/src/automation/endpoint.rs
   /// Owns a thread with its own `GMainContext`. Holds a `StoreInbox` and never a
   /// `StoreHandle`, so a handler has nothing of the UI thread's to touch.
   #[derive(Debug)]
   pub struct GnomeAutomationEndpoint { /* join handle, main loop, registration ids */ }
   impl GnomeAutomationEndpoint {
       /// Returns only once the objects are registered.
       pub fn export(connection: &gio::DBusConnection, object_path: &str,
                     introspection_xml: &'static str, inbox: StoreInbox)
           -> Result<Self, GnomeAutomationExportError>;
   }
   ```

3. It is called from `ApplicationImpl::dbus_register`, which GApplication runs *before* it
   requests the bus name. Returning after registration means a caller that activated us by
   name finds the interface there. `dbus_register` also runs in a second instance that then
   fails to get the name, so `dbus_unregister` must stop the thread, and `export` may have no
   side effect other than registering.
4. **Queries** read `StoreInbox::publication` on that thread. Any reply that lists entries is
   paged. **Verbs** send `Intent::OperationRequested { origin: Automation, .. }` through
   `StoreInbox::request`.
5. **`PendingOutcome::wait` is never called on the endpoint's thread**, where it would stop
   every other caller for the length of a job. Use
   `DBusMethodInvocation::return_future_local` around `gio::spawn_blocking(|| pending.wait())`
   (the invocation is not `Send`; the pending outcome must be).

### D4. The collection

1. One GObject, `GnomeCollectionModel`, implements both `GListModel` and
   `GtkSelectionModel` over the shown `CollectionSnapshot`. It holds a weak map
   `EntryId → GnomeRowObject` (0003 D5.6). `GnomeCollectionAdapter` owns it and is the only
   caller of `items_changed` and `selection_changed`.
2. **The list shows one folder at a time**, so a model position *is* a `SnapshotRow`. The view
   is a `GtkColumnView`. The stock sort, filter, tree-list and multi-selection models are not
   used (0003).
3. `is_selected` and `selection_in_range` answer from the store. `set_selection` dispatches
   `Intent::SelectionEdited` synchronously, then emits `selection_changed`. `select_all` and
   `unselect_all` are overridden to edit one range, not to walk bits.
4. Choreography, replacing the GNOME column of 0003 D9 for two rows:

   | Change | Signals |
   |---|---|
   | `CellsChanged` | notify the cached row objects |
   | `Spliced` | `items_changed(at, removed, inserted)` per span |
   | `Permuted`, `Rebuilt` | **two** signals: switch the model to empty, `items_changed(0, old, 0)`; install the new snapshot and its projected selection, `items_changed(0, 0, new)` |

   Between the two, `n_items()` is 0 and nothing is selected; the adapter reports neither
   selection nor focus to the store in that window (0003 D6.6).
5. Focus does not survive the first signal. If the list had focus before the change, the
   adapter afterwards calls `scroll_to(row, FOCUS)` **and then** `grab_focus()` for the row of
   the focused `EntryId`. `scroll_to` alone leaves the focus outside the list. If the list did
   not have focus, it only scrolls.
6. Sorting: each sortable column carries a token sorter that makes its header clickable; the
   adapter turns the `GtkColumnViewSorter`'s change into `Intent::SortRequested` and no GTK
   sort runs.

### D5. Taking entries out: drag and clipboard

`DragOutDeclaration` (0002 D5) is realised twice, with one provider.

```rust
// diogenes-plan, module gnome
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeDragOutPolicy {
    /// Accept requests at any time, but start extracting only at `GdkDrag::drop-performed`.
    ExtractAfterDrop,
    /// Start on the first request, which Files makes on hover. For a destination that will not
    /// accept a drop before it has the data. Not the default.
    ExtractOnFirstRequest,
    NotOffered,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeCopyOutPolicy { ExtractOnPaste, NotOffered }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeEntryTransferPlan {
    pub performs: OperationId, pub destination: ParamId, pub entries: ParamId,
    pub drag: GnomeDragOutPolicy,
    pub copy: GnomeCopyOutPolicy,
    pub because: Because,
}
```

The shipped rule yields `ExtractAfterDrop` and `ExtractOnPaste`.

1. **Provider.** `GnomeStagedFilesProvider`, a `GdkContentProvider` subclass, one per drag or
   copy. It captures the `SelectionRef` at creation. Its `write_mime_type_future` awaits
   permission to start (the drop, or for the clipboard the request itself), then starts or
   joins **one** job, then serialises a `GdkFileList` of the *top-level* results with
   `gdk::content_serialize_future`. Files makes two requests per hover, so joining is required.
2. **Formats are MIME types only, from an allow-list**: `text/uri-list`,
   `application/vnd.portal.filetransfer`, `application/vnd.portal.files`, the last two only when
   GDK has a serializer for them. **Never advertise the GType `GdkFileList`**: GDK expands it to
   include `text/plain;charset=utf-8`, which Mutter's clipboard manager reads as soon as the
   clipboard changes, so copying would extract at once. Never advertise
   `x-special/gnome-copied-files`: Files reads it eagerly.
3. **The drag offers `COPY` only.** Files prefers a move when the source is deletable and on the
   same filesystem.
4. **The job** is an ordinary `Intent::OperationRequested` for `performs`, visible in the job
   view and cancellable there. Its origin is `RequestOrigin::DragAndDrop` or the new
   `RequestOrigin::Clipboard`; both are `Attended`, so a password or conflict is asked in our
   window. Since nothing starts before the drop, no prompt can appear during a drag.
5. **Destination**: `$XDG_CACHE_HOME/<app-id>/transfers/<random-128-bit-hex>/`, mode 0700.
   Not `/tmp`: under Flatpak the cache is a real host path that other apps can open.
6. **Ending.**

   | Event | Effect |
   |---|---|
   | `cancel` before `drop-performed` | waiting requests return an error; no job was started |
   | `cancel` after `drop-performed` and before `dnd-finished` | cancel the job |
   | `cancel` after `dnd-finished` | ignored (GDK can emit it) |
   | the job fails or is cancelled | requests return an error; the destination receives nothing; our window shows why |
   | a request ends in a broken pipe | logged at debug; another request may still be waiting |

7. **Cleaning.** Files copies *after* it has the list and never says when it is done, so nothing
   is deleted at `dnd-finished` or **at quit**. A worker thread deletes transfers whose last
   delivery is more than `TRANSFER_RETENTION` = 24 h old, at start-up and when a new transfer
   begins.
8. **There is no size limit.** The job starts only after the person has let go of the mouse or
   pasted, which is as deliberate as "Extract To…". The cost of a large transfer is a second
   write; the job view shows it. "Extract To…" remains the prominent action, and the only one
   that writes once.
9. The clipboard side appears in the plan as a catalog node (0001 D4.6) derived from
   `drag_out`: "Copy", Ctrl+C, in the collection's context menu. The app still declares no `Copy`
   action (0015 Deferred 5). When the clipboard gets its ruling, that ruling replaces this item.

### D6. Settings

1. `GSettings`, with the schema emitted from the plan. The realiser looks the schema up with
   `SettingsSchemaSource::lookup` before it constructs `gio::Settings`, which aborts the process
   on a missing schema. If it is missing: run on the definition's defaults, refuse writes, and say
   which file is absent, where it was looked for and what to reinstall.
2. **The plan digest is a key in the schema** (`plan-digest`, type `s`, the digest as its
   default), read back with `default_value`. An XML comment does not survive
   `glib-compile-schemas`, and the compiled file is what is installed.
3. How values move between `GSettings` and the store, `changed` signals included, belongs to the
   settings-values ruling due before M3.B. This record fixes only the backing store.

### D7. Floor and sandbox

1. **Floor: the GNOME 51 runtime**: GTK 4.24, libadwaita 1.10. No feature gates, no fallback to
   deprecated widgets. Features today: `gtk4` with `gnome_50` + `v4_24`, `libadwaita` with
   `v1_10`. Policy: move to each new stable runtime once the bindings expose it, and in the same
   change remove what it deprecated.
2. **Flatpak permissions**: `--share=ipc --socket=wayland --socket=fallback-x11 --device=dri
   --filesystem=host`, and no more. No `--talk-name`, no `--own-name`, no
   `flatpak-spawn --host`. The worker of 0008 is spawned in the same sandbox. `home` is the
   retreat if a reviewer refuses `host`; listing anywhere is the owner's decision (0009 D9.1).
3. **The app must be correct without that permission**, because `host` excludes `/tmp`, `/root`
   and other apps' `~/.var/app`, and because a user may revoke it. File and folder choosers are
   `GtkFileDialog` only. When a document opens, the realiser reports one platform-free fact:

   ```rust
   // diogenes-store
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DocumentReach {
       /// The archive's own folder is usable: extract beside it, find sibling volumes.
       FolderReachable,
       /// We were given one file. It can be replaced; nothing beside it can be seen or made.
       SingleFileGrant,
   }
   ```

   On GNOME this is a pure function of the path: `SingleFileGrant` when the archive's parent is
   itself a document directory of the document portal (`$XDG_RUNTIME_DIR/doc/<id>` or
   `/run/flatpak/doc/<id>`). The definition exposes it as an `Observable<bool>` (0001 D4.3).
   Under `SingleFileGrant`, extracting beside the archive is disabled and "Extract To…" stays; a
   missing volume is reported as "not shared with this app", never as "missing".
4. **`gnome-autoar` is `absent_by_decision`** in `gnome-flatpak-*`. Reason: it is not in the
   GNOME runtime, it only works on whole archives, and no shipped rule of 0007 prefers it. It
   remains a selectable delegate where the host has it.

### D8. Static artifacts of `diogenes-idiom-gnome`

Under `plans/gnome/`: `plan.rs`; the `.desktop` file; the D-Bus activation `.service`; the
AppStream metainfo; the `.gschema.xml`; the introspection XML of the designed interface. Nothing
else. The Flatpak manifest is packaging (0009 D9), not a plan artifact.

## Why

**The plan is already the description.** A generated `.ui` file would hold the plan's facts a
second time, with its own installation, digest and string-id joins, and nobody could edit it: the
next `plan --write` overwrites it. What templates give GNOME apps is a place to *write* the
interface, and ours is written in the definition. The realiser would still need widget-building
code for prompts, job rows, facts and cells.

**The drag.** The proposition's case was that Files asks on hover, so a lazy drag extracts for a
drop that may never come. The opposition showed that the drop nevertheless works, and offered to
bound the waste with a cap and cancellation. Neither noticed that the two facts combine:
if the destination will wait 44 seconds after the drop, it will also wait *until* the drop. GDK
tells the source when that happens. I ran it: with extraction held until `drop-performed`, a hover
over Files and back extracted nothing, and a real drop landed. That removes the objection the
proposition rested on, and with it the need for a size limit, which the proposition rightly
called a gesture that fails for reasons the user cannot see. Withholding the drag would now be a
missing feature with no reason behind it.

What remains true is that GNOME cannot do what Finder and Explorer do: the source never learns
where the drop landed, so large transfers are written twice.

**One object for the list.** Every O(n) cost here is in the stock models or in one GTK search.
The numbers reproduce, and the fix for the search is a choice of signals rather than more code.

**Threads.** 0003 D8.1 already forbids bulk reads on the UI thread. gio delivers callbacks to the
context that registered the object, so obeying the rule is a matter of *where* one registers. The
obvious place is wrong, which is why D3 spells it out.

**Floor.** 0009 D5.3 makes the floor the Flatpak runtime. A lower one would need a second widget
path to interfaces GNOME itself has deprecated, to serve users the Flatpak already reaches.

## What was checked

Run on 2026-12-25 with GTK 4.24.1, libadwaita 1.10.0 and Nautilus 51.1 under
`tools/headless-run --desktop gnome` (sway, software rendering, uid mapped to 1000). Probes:
`/tmp/claude-0/s/696068242576/scratchpad/litigation/10-judge/dnd/` (may not survive), built from
the opposition's.

| Run | Result |
|---|---|
| Drag to Files, extraction from first request, 20 s job | both files landed, 19 s after release. Confirms *against* |
| Drag to Files, extraction held until `drop-performed`, 20 s job | requests at 13.8 s, drop 14.66 s, job started 14.66 s, both files landed |
| Same, instant job | landed; GDK emitted `cancel` *after* `dnd-finished` (hence D5.6) |
| Same, hover over Files for 2.5 s, return, release | both requests abandoned; **nothing extracted** |
| Drag whose job fails after the drop | nothing dropped, `cancel` with reason `Error`; no harm seen |
| Copy, focus Files for 6 s, paste, 40 s job | **no request before the paste**; files landed after the job; Files' window looked normal in a screenshot taken during the wait. The *for* brief had marked this path untested |
| Clipboard formats for the GType `GdkFileList` | `text/plain;charset=utf-8` is among them; with an explicit MIME list it is not |
| *For*'s model benchmark, rerun once (10⁶ rows) | select all 2.3 ms custom, 793 ms stock; reorder with 5 × 10⁵ rows selected 1023 ms with one signal, 94 ms with two; stock re-sort 664 ms |
| Focus after a reorder | lost; `scroll_to` + `grab_focus` restored it on the right entry |
| D-Bus call to an object registered from a worker thread, UI thread asleep 1.5 s | answered in 18 ms; `org.gtk.Actions.List` took 1511 ms |
| A schema with a digest in a comment and in a key, compiled | only the key survives |

Read in source:

- Files sets `preload` on both its drop targets, and with no value yet chooses `COPY` for an
  editable folder, which is why it accepts a drop before the data exists
  (`nautilus-list-base.c`, `nautilus-dnd.c`,
  <https://gitlab.gnome.org/GNOME/nautilus/-/tree/main/src>). `GtkDropTarget` completes a drop
  when loading finishes (<https://gitlab.gnome.org/GNOME/gtk/-/raw/4.24.1/gtk/gtkdroptarget.c>).
- Mutter sends `dnd_drop_performed` at release if the target accepted an action, and I found no
  timeout in its data-device, data-source or data-offer code
  (<https://gitlab.gnome.org/GNOME/mutter/-/raw/main/src/wayland/meta-wayland-data-device.c>).
  Its clipboard manager saves `text/plain` and images whenever the owner changes
  (<https://gitlab.gnome.org/GNOME/mutter/-/raw/main/src/core/meta-clipboard-manager.c>).
- `gdk_clipboard_set_content` and the Wayland drag both apply
  `gdk_content_formats_union_serialize_mime_types`
  (<https://gitlab.gnome.org/GNOME/gtk/-/raw/4.24.1/gdk/gdkclipboard.c>).
- `GtkListItemManager` fetches every added position while it looks for a tracked row
  (<https://gitlab.gnome.org/GNOME/gtk/-/raw/4.24.1/gtk/gtklistitemmanager.c>).
- `dbus_register` runs before `RequestName`
  (<https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gapplicationimpl-dbus.c>). A D-Bus call
  with the default timeout gives up after 25 s
  (<https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gdbusconnection.c>).
- The document portal refuses `mkdir` on a single-file document (`EPERM`), and allows creating a
  sibling temporary file and renaming it over the document. Renaming in from another directory is
  refused
  (<https://github.com/flatpak/xdg-desktop-portal/blob/main/document-portal/document-portal-fuse.c>).
- What `--filesystem=host` leaves out:
  <https://docs.flatpak.org/en/latest/sandbox-permissions.html>.
- Runtime 51 is used by 598 x86_64 apps on Flathub, 50 by 417
  (<https://flathub.org/api/v2/runtimes>). File Roller declares `home`
  (<https://flathub.org/api/v2/summary/org.gnome.FileRoller>).
- `gnome-autoar` is not among the SDK's elements in `sdk-platform.bst`, branch `gnome-51`
  (<https://gitlab.gnome.org/GNOME/gnome-build-meta>).

**Not run:** Mutter, a GNOME session, anything inside Flatpak, the FileTransfer portal, the
document portal, Orca, a destination other than Files.

**Corrections to the briefs and the motion.**

- Motion: "lazy drag-out cannot be done correctly there". It can, with a second write.
- *For*: "The usual destination defeats it" is false of the drop, as above. The schema digest "in
  an XML comment" would never reach the installed file. Holding the invocation until the
  `ReplySlot` completes needs the care of D3.5.
- *Against*: its provider advertises the GType, so on its clipboard path Mutter would trigger the
  extraction at Ctrl+C. Its clean-up "on quit" could delete files that Files is still copying.
- `gnome.md` §0 says 59 Flathub apps use runtime 51. Both briefs caught this; it is 598.

## What the losing side got right

*Of the proposition's refusal to offer the drag:*

- **The gesture is not the one other platforms have.** Files shows nothing between the drop and
  the job's end; only our window does. If users read that as failure, `NotOffered` is one word in
  the plan.
- **The evidence is from sway.** If Mutter or the portal behaves differently, the refusal was
  right in practice.
- **Paste is the better-behaved gesture.** It has no hover, and it is offered as the proposition
  designed it.
- **A size cap is a bad rule**; dropped for its reason.

*Of the opposition's staging design:*

- **Start on first request** can finish sooner and works with destinations that insist on data
  before accepting. It is kept as a policy value.
- **A cap protects the cache disk.** First thing to add if transfers fill disks.

*Of the unchampioned alternatives:* a GNOME contributor cannot open a Blueprint file and see our
window, and distributions with older GTK cannot build us. Both costs are real and accepted.

## Consequences for other areas

- **0003 D9**, GNOME column, `Permuted` and `Rebuilt`: replaced by D4.4. This answers the cost
  half of its Deferred 3; screen-reader behaviour stays open (Deferred 3 below).
- **0003 D8.2 / G3**, `PendingOutcome`: must be `Send`, and must reveal the `JobId` once a job has
  started, so that a dead drag can cancel its job.
- **0003 D3**: `Message` gains `DocumentReach { document: DocumentId, reach: DocumentReach }`.
  macOS's sandbox grants single files too and may use the same type; nothing requires it to.
- **0008 §5**: `WholeArchive` may stage as a **sibling file** where a sibling directory is refused.
  The host journals both names before start (`.diogenes-staging-<job-id-hex>` as a directory, and
  the same name with `.part` as a file). The worker tries the directory; on `EPERM` or `EACCES`,
  and only for `WholeArchive`, it uses the file and emits a `JobDiagnostic`. G1 then holds.
  `InPlaceBestEffort` is not to be used where this works.
- **0012 C7, 0013**: `RequestOrigin` gains `Clipboard`, `Attended`, in the same row as
  `DragAndDrop` in 0013's table. It is separate because a paste may come long after the copy, and
  a diagnostic should say which it was.
- **0002 / the definition**: the operation a drag performs must place entries relative to the
  folder shown, so that dragging `a/b/c.txt` out of `a/b` yields `c.txt`. This is needed on every
  platform that offers a drag.
- **0007 / 0009**: `gnome-flatpak-*` lists `gnome-autoar` under `absent_by_decision`. Every other
  facility 0007 names for GNOME must be checked against the runtime when that target is written.
- **The designed-interface ruling (M4.B)**: with a 25 s default timeout, a verb that answers only
  when its job ends will look like a failure to ordinary callers. That ruling must say how a
  caller gets a job handle, and must page entry listings.
- **0015 Deferred 1**: a failed transfer is an event with no declared words yet; until ruled, the
  job view is where it is shown.
- **Roadmap**: M1.K and M1.L proceed as planned. D5 is M5.F; D3 is M4.E; D7's manifest and
  `DocumentReach` are M9.E and M5.
- **`xtask verify gnome`** gains: exported actions equal the plan; a designed-interface query is
  answered while the UI thread is blocked by a test hook; a drag to Files with a slow job, and a
  hover that must extract nothing.
- **Research**: `gnome.md` §1.5 ("the dominant drop target defeats it", and its "Unknown") and §0
  (59) need correcting, and the table above belongs there. This record was not permitted to edit
  other files.

## Deferred / open

1. **Drag and paste under Mutter.** Settled by the drag, hover and paste runs above in a real or
   headless GNOME session. Until then: offered. If the drop fails there, the plan says
   `NotOffered` with that run as its citation, and the clipboard is judged separately.
2. **Transfers from inside Flatpak**, to Files and to a sandboxed app through FileTransfer.
   Settled with 0009 Deferred 1's first Flatpak. Until then: the same plan; claimed, not promised.
3. **What Orca says when a sort empties and refills the list.** Settled by an AT-SPI event log
   around a sort. Until then: D4.4. If it is disruptive, use the single `items_changed(0, n, n)`
   below a measured row count, where its search is cheap and focus may be kept.
4. **The sibling-file commit on a real document portal.** Settled by adding a file to
   `/tmp/x.zip` from the Flatpak and killing the worker midway. Until then: implemented as above
   and marked unverified. A temporary file there has a different name on the host, so the journal
   may not find it after the portal restarts; the run should look for that.
5. **Closing the last window while jobs run.** 0008 leaves this to the frontend and neither side
   argued it. Until ruled: hold the `GApplication` until the jobs end and send a `GNotification`
   that reopens the window (Files sends one, `gnome.md` §1.3); Quit asks first.

## Revisit if

- A drop onto Files fails, or the drag appears frozen, under Mutter or from Flatpak.
- A common destination other than Files refuses drops until it has the data: reconsider
  `ExtractOnFirstRequest`, with a cap.
- Files stops preloading, or Wayland gains a successor to XDS
  (<https://gitlab.freedesktop.org/wayland/wayland-protocols/-/issues/89>): write straight to the
  destination.
- Transfers are reported to fill the cache disk.
- GTK's list-item search stops fetching every row: return to one signal.
- The realiser grows widget code that repeats fixed structure not found in the plan: that
  structure belongs in the plan, or the argument for templates has returned.
- Users outside Flatpak on an LTS distribution ask for a native build in numbers: re-argue the
  floor.
- A Flathub reviewer refuses `host`, and `home` as well: `SingleFileGrant` becomes the normal
  case, and extracting beside the archive needs a folder-grant design.

## Amendments

### 2026-12-25: by 0018

Appended after 0018 (gaps in the plan types) was decided. Nothing above was changed.

1. **D6.2, D8, "the plan digest".** The schema's key `plan-digest` holds the digest of the
   schema's own text, taken with the key's default blank. What it is compared with is the
   constant `GNOME_GSETTINGS_SCHEMA_DIGEST` (0018 item 5).
2. **D2.1, D5.9.** Catalog actions ("Keyboard Shortcuts", "Copy") are `GAction`s too, and
   their plan node states group and name (0018 item 6).

### 2026-12-25: by 0020

Appended after 0020 (gaps found by the first realiser) was decided. Nothing above was changed.

3. **D4.4, `Spliced`, "per span".** As two signals if `removed > 0` and more than 100 000 rows are
    inserted (0020 item 4).
4. **D1.3, `AdwBreakpoint`** needs a smallest size, and an `AdwApplicationWindow` has one of its own,
    360×200: no plan noun (0020 item 5).

### 2026-12-26: by 0027

Appended after 0027 (jobs that outlive their windows) was decided. Nothing above was changed.

5. **Deferred 5** is settled. The application is held for the jobs that serve the person and not for listings; a
    notification shows them, or a small window where notifications do not last; and **Quit does not ask**: it closes every
    window and is no longer `g_application_quit`, which ignores the hold (0027 items 3–5).

### 2026-12-26: by M2.C

Appended by the package that wrote the commit of a whole archive. Nothing above was changed.

6. **Deferred 4, the sibling-file commit,** works on a real document portal (xdg-desktop-portal 1.22.1): `mkdir` beside the document is refused with `EPERM`, the file beside it is made, and renaming it over the document replaces the
   file on the host. Run outside Flatpak, on the portal's own mount. And what that item feared is so: on the host the unfinished file is called `.xdp-.diogenes-staging-<id>.part-XXXXXX`, and stays when the portal ends. The journal then names a path that is not there,
   and nobody finds the file. Still owed: the run from the Flatpak, with the worker killed midway, and what to do about such a file.

### 2026-12-26: by M2.L, on a list that nobody has touched

Appended by the package that found what Files does. It narrows D4.5; nothing else above was changed.

7. **D4.5, "the row of the focused `EntryId`",** is followed only if a person has chosen it. The list has the focus as soon as it is shown, and GTK then puts that on the
    first row by itself. So a list is *untouched* while nothing in it is selected and the place of the keyboard is its first row. After `Permuted` or `Rebuilt` such a list
    shows its new beginning, with the focus there if it had it. A row that was selected, or that the arrow keys went to, is followed as before.
    - **Why.** Whoever clicks "Size" twice asks for the largest. D4.5 took them to the smallest, at the far end, after a row that they never saw marked.
    - **What Files does.** The same as D4.5 did: 51.1 was run, and goes to the far end. That is no idiom to follow. Its own tracker has it as a bug and a regression, open since 2023
      ([nautilus#2804](https://gitlab.gnome.org/GNOME/nautilus/-/issues/2804), "Scrollbar jumps on sorting without user-selected items"), and nothing in its source asks for it: GTK follows
      the rows that it keeps track of (`docs/research/gnome.md` §8.5).
    - **Where this differs from what that report asks for:** a list that was scrolled, with nothing chosen, goes to its beginning too, and does not keep the position of its scroll bar.
      What is at that position after a sort has nothing to do with what was there.
    - **Not a rule in the plan.** It says what the realiser does so that a toolkit's bookkeeping does not show, as D4.4 and D4.5 do, and there is no second outcome for anybody to choose.
      KDE's adapter keeps a list at its top as well, by the scroll position and not by the choice (`KdeListPlace::top`).

### 2026-12-26: by 0041

8. **Amendment 7** holds on KDE as well. What it says there of KDE's adapter was not so: the list followed the first row, where Qt had put the keyboard's place, to wherever a sort took it.

### 2026-12-27: by 0048, as built by M3.D

9. **D6.1**, "run on the definition's defaults", is: on the plan's (`archiver-gnome`'s `main.rs`). So is **0001** no. 24.
10. **D6.1 and D6.2**, the schema is emitted, checked in and staged; its key `plan-digest` holds its digest. Looking for it, and comparing the two, is M3.G's.

### 2026-12-27: by M3.G, on D4.2

11. **D4.2, the way out of a folder.** Beside the path bar GNOME's plan has a command for it, `GnomeCatalogAction::GoUp`, on Alt+Up as in Files and in no menu: from an empty folder there would else be no way out by keys but through the header bar.
12. **D4.2, a path of any length.** The bar names the document and the last 32 folders. An archive can have ten thousand inside each other, and each would be widgets.

### 2026-12-27: by the second reading of M3

Items 8 to 12 had no numbers until then. They have them in the order in which they were written, and nothing else of them was changed.

13. **Amendment 10, its last sentence,** is done: M3.G built the look-up of the schema and the comparison of the digests (0045, amendments 42 to 48).

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

14. **D5, the policies' names:** `ExtractAfterDrop` and `ExtractOnFirstRequest` are `MakeAfterDrop` and `MakeOnFirstRequest`, and `ExtractOnPaste` is `MakeOnPaste`. What they do does not change. The old text stands as history.

### 2026-12-31: by M3.AD, on D1.3 and D4

15. **D1.3, the `AdwShortcutsDialog`,** also tells the keys that a list has by itself: Return, Ctrl+A and Shift+F10, each under the condition that the list has it (`gnome.shortcuts.keys-of-a-list`). They are no actions and have no accelerators in the plan. Nothing in that dialog has a "…", as in Files.
16. **D4, the list and its search.** Tab leads out of the list and not to its next row, and Escape ends a search from anywhere in the window. Both are fields of the plan with their reasons (`gnome.collection.tab-leaves-the-list`, `gnome.filter.escape-ends-it`). What a search shows, and where one is after it, is 0061's.
