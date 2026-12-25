# Motion 10, brief FOR: the plan is executed, not translated

`GnomePlan` is already a complete, checked-in, reviewed description of the GNOME interface, so the realiser should build GTK objects from it directly, let `GAction` and `GMenuModel` carry it to buttons, menus and the bus, and answer the list view from the store's snapshots.
Every alternative adds a second description, connection, copy of the selection, or widget path that must then be kept equal to the first.
I ran the parts most likely to fail, at 10⁶ rows on GTK 4.24.1 and libadwaita 1.10.0: they work, the stock models are what stall, and one provisional line of 0003's choreography needs correcting.

## What I changed in the proposition, and why

| | Motion's text | Sharpened | Why |
|---|---|---|---|
| S1 | custom list and selection models | **one** GObject implements both `GListModel` and `GtkSelectionModel`; the list is folder-at-a-time | rows equal `SnapshotRow`, so there is no position translation. Files is flat by default (`use-tree-view` is `false`, [schema][nsch]) |
| S2 | (silent) | `Permuted`/`Rebuilt` are *remove all, then insert all*, not `items-changed(0, n, n)` | measured below; amends 0003 D9's "starting choreography" |
| S3 | D-Bus on the app's connection | the same, but the designed interface is registered **from a worker thread's `GMainContext`** | 0003 D8.1 forbids bulk reads from reaching the UI thread |
| S4 | drag-out not offered; "copy/paste of extracted files" | drag-out is `NotRealisedHere`; the same `DragOutDeclaration` is realised as a **lazy clipboard** | paste is the gesture where GNOME asks at the right moment |
| S5 | GSettings | with a schema lookup before construction | `g_settings_new` aborts the process on a missing schema (0001, "What was checked") |
| S6 | "host access as a declared permission" | `--filesystem=host` in our manifest; the app stays correct without it | below |

Everything else stands as moved.

## 1. Widgets are built in Rust from the plan

0001 D4 says a realiser executes a plan and decides nothing. A `.ui` file generated from the plan holds the same facts in a second format. It must be emitted, checked in, installed, digest-compared at startup (0001 D4.5) and joined back to Rust by string id. What it buys is an authoring format, and nobody here may author it: a hand edit is overwritten by the next `xtask plan --write`.

Nor would it remove the Rust path. Prompts, job rows, facts, notices and list cells are run-time data, so the realiser needs widget-building code for them anyway. Templates would be a second mechanism beside it.

```rust
// diogenes-plan::gnome (sketch)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeWindowPlan {
    pub header: GnomeHeaderBarPlan,              // start, end: [GnomeHeaderItem]
    pub primary_menu: GnomeMenuPlan,
    pub collection: GnomeCollectionPlan,
    pub breakpoints: Cow<'static, [GnomeBreakpointPlan]>, // WindowNarrowerThan → setters
    pub job_surface: GnomeJobSurfacePlan,
    pub because: Because,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeHeaderItem {
    pub action: GnomeActionName,                 // group App | Win, plus the wire id
    pub icon: GnomeIconName, pub tooltip: Cow<'static, str>,
    pub shown_when: GnomePlanCondition, pub because: Because,
}

// diogenes-realise-gnome
fn realise_header_item(item: &GnomeHeaderItem) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(item.icon.as_str())
        .tooltip_text(&*item.tooltip)            // GNOME's criteria: "Image buttons have a tooltip"
        .action_name(item.action.detailed())     // "win.extract"
        .build()
}
```

The button names its action and GTK does the rest: sensitivity, activation, accelerator. `AdwBreakpoint` setters and `AdwShortcutsDialog` sections have ordinary constructors in `libadwaita` 0.9.2, so the adaptive and shortcut surfaces need no XML either.

**What this costs.** A GNOME contributor cannot open a Blueprint file and see the window; they read `plans/gnome/plan.rs` or a screenshot. Blueprint is mainstream, and Nautilus uses it throughout (`gnome.md` §2.2). GTK Inspector is unaffected, since it inspects live widgets. Translators lose nothing yet, because translation is undecided for every platform (0002 Deferred 3) and the phrases live in the definition, not in markup.

**Not relm4.** It owns application state and an update loop. 0003 already has one of each.

## 2. Actions, and the interface built for scripts

Kebab-case wire ids are legal `GAction` names. Each action becomes a `GSimpleAction` in `app.` or `win.`; `StoreTurn::changed` drives `set_enabled`. `GtkApplication` then exports name, enabled state, parameter type and state over `org.gtk.Actions` with no code of ours (`gnome.md` §3.1). `xtask verify gnome` can compare that list with the plan mechanically.

The two surfaces mean different things and stay separate:

- **`org.gtk.Actions` presses the button.** It enters as `Intent::ActionInvoked`, so it gathers and confirms as a click does.
- **The designed interface performs the verb.** It enters as `Intent::OperationRequested` with `RequestOrigin::Automation`. Nothing is asked, and there is a result.

The second goes on the connection `GApplication` already owns, from `ApplicationImpl::dbus_register`. `zbus` would open its own connection, needing a second well-known name. 0004 D5.5 made the same choice for KDE: "No second connection (`zbus`)".

The best argument for `zbus` is independence from the UI's main loop. gio offers that too: a registered object's callbacks run in the thread-default main context of the registering thread ([source][gdbus]).

> **Verified by experiment.** An object registered from a worker thread on the application's connection, with the UI thread asleep for 1500 ms, answered `gdbus call` in **7.6–7.8 ms**. `org.gtk.Actions.List` on the same connection had to wait 1504–1507 ms.

So queries read `DocumentPublication` on that thread, verbs go through `StoreInbox::request`, and the `GDBusMethodInvocation` is held until the `ReplySlot` completes.

**What this costs.** gio's registration builder is lower-level than `#[interface]`. The introspection XML is emitted from the plan anyway, so the macro's main benefit, deriving the interface from Rust, would be a second source here.

We do not claim `org.gnome.ArchiveManager1`: that name is File Roller's, and its contract reports neither completion nor errors (`gnome.md` §3.4).

## 3. The collection

0003 forbids the stock models for the main collection. Here is what the custom one costs and what it buys.

```rust
/// Rows of one folder of one snapshot. Both interfaces on one object: GTK asks one thing.
#[derive(Debug, Default)]
pub struct GnomeCollectionModelImp {
    shown: RefCell<Option<Arc<CollectionSnapshot>>>,
    parent: Cell<Option<EntryId>>,
    row_objects: RefCell<HashMap<EntryId, glib::WeakRef<GnomeRowObject>>>, // 0003 D5.6
    store: OnceCell<StoreHandle>,
}
impl SelectionModelImpl for GnomeCollectionModelImp {
    fn is_selected(&self, row: u32) -> bool { /* RowRanges in the store; no second copy */ }
    fn set_selection(&self, selected: &gtk::Bitset, mask: &gtk::Bitset) -> bool {
        /* → Intent::SelectionEdited, synchronously; then selection_changed(..) */
    }
    // select_all is one range
}
```

Measured in `tools/headless-run --desktop gnome`: 10⁶ rows, five columns, release build, Cairo renderer. Times are for the blocking call on the UI thread, as ranges over three runs (custom object) and two (stock).

| Step | Custom object | `GtkMultiSelection` over a lazy model |
|---|---|---|
| Show in `GtkColumnView` | 43–56 ms, 205 items fetched | 45–63 ms |
| Select All | **3–4 ms**, 0 items fetched | **679–742 ms**, 10⁶ fetched |
| Unselect all | 3 ms | 1266–1305 ms |
| Reorder, 5 × 10⁵ scattered rows selected, `items-changed(0, n, n)` | **835–1078 ms**, 10⁶ fetched | 1929–2234 ms, 2 × 10⁶ fetched |
| Same reorder as *remove all, insert all* | **59–72 ms**, 205 fetched | not measured |

The full stock stack (`GListStore`, `GtkSortListModel`, `GtkMultiSelection`) took 294–316 ms to fill and 630–647 ms to re-sort by a bare `u32` key, on the UI thread. I did not try its `incremental` mode.

**The fourth row is against us, and I report it because the fix matters.** A custom model alone does not make sorting cheap. When a tracked row (focus, anchor) lies in the changed range, GTK 4.24.1's `GtkListItemManager` walks every added position looking for it. Its own comment asks "can we avoid temporarily allocating items on failure?" ([source][lim]). Two signals, `(0, n, 0)` then `(0, 0, n)`, skip that search. Hence S2.

The price of S2 is that focus leaves the list during the swap. 0003 D6.8 already makes the adapter carry focus by `EntryId`. In my test `scroll_to(row, FOCUS)` followed by `grab_focus()` put focus back on the right entry at row 700 000. `scroll_to` alone did not. What Orca says during that swap is untested.

Header clicks need no sort model. Each column gets a token sorter, and the view's `GtkColumnViewSorter` reports column and direction, which becomes `Intent::SortRequested`. That worked and fetched no items.

## 4. Settings, floor, artifacts

**Settings.** The schema is emitted from the plan, with the plan digest in an XML comment. The realiser calls `SettingsSchemaSource::lookup` before constructing `gio::Settings`. If the schema is missing it uses the definition's defaults and says which file is absent and what to reinstall.

**Floor: GNOME 51.** 0009 D5.3 defines a Linux platform's floor as its Flatpak target's `[runtime]`, and D5.1 checks in `org.gnome.Sdk//51`. A lower floor would contradict that. Below libadwaita 1.8 it would also mean a second widget path to `GtkShortcutsWindow`, deprecated since GTK 4.18: a fallback that is by definition not the current idiom. A floor of 1.9 (Ubuntu 26.04) costs less, but still means testing two toolkit versions to serve users the Flatpak already reaches.

- **It is not exotic.** [Flathub's runtime list][fhrt], queried for this brief, shows 598 x86_64 apps on 51, 417 on 50 and 94 on 49. `gnome.md` records 59 for 51, so that entry needs re-checking.
- **The cost.** Debian 13 and Ubuntu 24.04 and 26.04 cannot build it from distribution packages. Their users get the Flatpak.
- **Bindings.** `gtk4` 0.11.5 with `gnome_50` + `v4_24` and `libadwaita` 0.9.2 with `v1_10` compile and ran here. There is no `gnome_51` feature yet.
- **Policy.** Raise the floor to each new stable runtime once the bindings expose it, and delete what it deprecated in the same change.

**Emitted under `plans/gnome/`:** `plan.rs`, `.desktop`, D-Bus `.service`, AppStream metainfo, `.gschema.xml`, D-Bus introspection XML. **Not emitted:** `.ui`, Blueprint, `GMenu` XML, shortcuts XML. The rule: emit a file only if something *other than our process* reads it.

## 5. Dragging out: why no, and what instead

A lazy provider is possible in GTK. The usual destination defeats it: Files calls `gtk_drop_target_set_preload (drop_target, TRUE)` in two places ([source][nlb]), so data is requested when the pointer *enters* a Files window. Extracting "on demand" would start on hover, for a drop that may never come. No Wayland protocol tells a source where the drop landed ([issue 89][xds], open). File Roller's own [drag-out issue][fr4] is still open.

Extracting eagerly at drag start is the opposition's answer. For ten small files it would work. For a 40 GB selection it writes 40 GB because someone moved a mouse, and a size threshold makes the same gesture work or fail for reasons the user cannot see.

Clipboard paste does not have this problem, by source reading. Files' paste handler reads a file list **only when the user pastes** ([source][nfv]). There are two traps:

- `x-special/gnome-copied-files` must not be advertised. Files reads that type eagerly to update its cut state and its Create Link action.
- `text/plain` must not be advertised. Mutter's clipboard manager saves it ([source][mcm]).

```rust
/// How this platform realises the collection's DragOutDeclaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GnomeTakeOutPlan {
    /// Ctrl+C offers files; the extract job runs when a destination asks.
    LazyClipboard { performs: OperationId, destination: ParamId, entries: ParamId, because: Because },
    NotRealisedHere { because: Because },
}
```

On request, the provider starts the job into a private cache directory and then delegates to GTK's own `GdkFileList` provider, which handles the FileTransfer portal.

**What this costs.** Someone who drags will find nothing happens. Quitting the app before pasting loses the offer. Files copies after receiving the list and never says when it has finished, so the cache is cleaned by age, not at once. The paste path is **not tested end to end**: whether Files waits out a slow job needs a run against Files 51 before M5. If it fails, the plan says `NotRealisedHere` and "Extract To…" remains.

## 6. Sandbox

Smart extract writes beside the archive, and multi-volume archives need their siblings. The document portal grants the chosen file, not its directory (`gnome.md` §1.6, medium confidence). Portal-only would therefore turn the app's best verb into a folder prompt.

File Roller declares `--filesystem=home` ([Flathub][frp]). We declare `host`, because removable drives are where archives often are. `host` still excludes `/tmp` and other reserved paths ([Flatpak][fps]), so the portal path must work regardless. A declared `Observable<bool>`, "the archive's folder is reachable", disables extract-beside and leaves "Extract To…". A user who revokes the permission gets that behaviour, not a crash.

The worker of 0008 is spawned in the same sandbox, so portal paths resolve for it too. No `flatpak-spawn --host` is needed or allowed.

**What this costs.** Flathub wants static permissions "kept to an absolute minimum" ([requirements][fhr]). A reviewer may refuse `host`; `home` is the retreat. Listing there is the owner's decision anyway (0009 D9.1).

## Worked example 1: "Extract To…" on a selection

One `OperationDeclaration`, one `ActionDeclaration` with `destination: Ask`. Placements are illustrative; the idiom rules decide them.

| | What the plan says | What the user meets |
|---|---|---|
| **GNOME** | `win.extract-to` in the header bar and the context menu; `GtkFileDialog` folder chooser; inline progress; `GNotification` if the window is away | a header button that greys out by itself when nothing is selected; the portal's chooser |
| **KDE** | `QAction` in `KActionCollection`, placed by the emitted `.rc`; job in Plasma's tracker (0004 D5) | a toolbar they can rearrange; progress in the notification area |
| **macOS** | menu item with key equivalent, toolbar item validated through `StoreHandle::read` (0003 D7.1) | a menu that validates as it opens |
| **Windows** | placement and accelerator from `WINDOWS_PLAN`; progress through `ITaskbarList3` (0008 §6) | progress on the taskbar button |

On GNOME, a script calling the designed interface skips the chooser because it supplies `destination`. A script calling `org.gtk.Actions.Activate "extract-to"` opens it.

## Worked example 2: taking three files out by hand

One `DragOutDeclaration { performs, destination, entries }`.

| | Realisation |
|---|---|
| **Windows** | `SHDoDragDrop` with virtual file contents; nothing extracted until a target asks (0005 D4) |
| **KDE** | Ark's `application/x-kde-ark-dndextract-service` MIME data, naming our bus name (0004 D5.5) |
| **macOS** | AppKit's own drag machinery; the detail is 0006's to settle, and nothing here constrains it |
| **GNOME** | Ctrl+C, then Ctrl+V in Files; the job runs at the paste |

The definition states one fact: entries can be taken out by performing *extract*. Each platform does what its own desktop can honour. An eager copy on drag start would give GNOME the other platforms' gesture without the laziness that makes it safe there.

## Strongest objections, answered

- **"Real GNOME apps use templates."** They do, because people write their interface by hand. Ours is written in the definition and resolved. The user sees the same widgets either way.
- **"Nautilus uses the stock models."** It does. The table shows their cost at the size VISION.md asks for, and our sort, filter and selection already exist in the store for all four platforms.
- **"A custom model is risky."** Fair: a wrong `items-changed` is a GTK critical. The adapter is one file, driven by one closed `CollectionChange` enum, and testable headlessly.
- **"No drag-out is a missing feature."** It is, and it should appear in the plan diff as one, with its reason. Revisit if Files stops preloading or Wayland gains an XDS successor.

## What was and was not run

Run: `/tmp/claude-0/s/696068242576/scratchpad/litigation/m10for/exp` (may not survive), four runs on 2026-12-25, not all printing every section, so each row rests on two or three. The reorder is a full reversal; the search loop has no early exit, so any reorder pays it. It covers the model timings, focus restoration, the header sorter and the D-Bus thread. Not run: Mutter, a real GNOME session, Files, Orca, or any Flatpak.

[nsch]: https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/data/org.gnome.nautilus.gschema.xml
[gdbus]: https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gdbusconnection.c
[lim]: https://gitlab.gnome.org/GNOME/gtk/-/raw/4.24.1/gtk/gtklistitemmanager.c
[fhrt]: https://flathub.org/api/v2/runtimes
[nlb]: https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-list-base.c
[nfv]: https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-files-view.c
[mcm]: https://gitlab.gnome.org/GNOME/mutter/-/raw/main/src/core/meta-clipboard-manager.c
[xds]: https://gitlab.freedesktop.org/wayland/wayland-protocols/-/issues/89
[fr4]: https://gitlab.gnome.org/GNOME/file-roller/-/issues/4
[frp]: https://flathub.org/api/v2/summary/org.gnome.FileRoller
[fps]: https://docs.flatpak.org/en/latest/sandbox-permissions.html
[fhr]: https://docs.flathub.org/docs/for-app-authors/requirements
