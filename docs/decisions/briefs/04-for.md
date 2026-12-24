# Brief 04 — FOR the proposition (KDE frontend: QtWidgets + KXmlGui behind a generic C-ABI shim)

**Summary.** The owner's target is Ark and Dolphin, and what makes those apps feel the way
they do is not drawn by them: it is KXmlGui turning a *data file that names actions* into
menus, toolbars the user can rearrange, a shortcut editor, a command bar, a D-Bus surface and
accessibility ids, so the honest way to be that kind of app is to hand KXmlGui the same kind
of file, generated from the central definition. Driving it takes a small C++ shim; I sharpen
the proposition so that the shim is **moc-free** (a C++ compiler is the only Qt build tool),
**shaped by Decisions 0003 and 0008** rather than by Qt's class list, and fenced by a written
admission rule and a second client. I built that shim's skeleton today (250 lines, Rust
driving a real `KXmlGuiWindow` over a 10⁶-row Rust model, Breeze-themed, reachable over D-Bus
and AT-SPI); the costs are real C++ to own and a bet on the widget stack, and both are
bounded, where the alternatives either imitate KXmlGui in QML or re-write a Qt binding in
unsafe Rust.

Record on 2026-12-24: Decisions 0003 and 0008 bind and **nothing here conflicts with them**;
0008 §6 already presupposes "a shim `KJob` registered with `KUiServerV2JobTracker`". I lean
on the propositions of motions 01 (build-time generator), 02 (actions, prompts, settings
schema) and 09 (C++ from `build.rs`); if they fall the mechanism moves, not the shape.
`docs/research/linux-dev-environment.md` does not exist yet. **[K§n]** cites
`docs/research/kde.md`; **[ran]** is the spike in §5.

## 1. What I changed in the proposition, and why

1. **No `Q_OBJECT` in the shim, as a rule.** Functor `connect`, plain virtual overrides,
   `QDBusVirtualObject`. Why: moc is the host tool that makes Qt cross-compilation painful
   [K§6.3], and cxx-qt always needs it. MIQT/libqt6c prove the technique at scale [K§3.5];
   [ran] proves it for the classes we need.
2. **The ABI is shaped by 0003/0008, not by Qt.** The motion lists Qt classes. I list
   *crossings*: one call per `CollectionChange`, selection as ranges, one waker, one job
   view. Why: that is where a hand-written shim beats a generated one (§7.3).
3. **An admission rule for shim entry points** (§3.3), because "contains no knowledge of the
   archive manager" is a hope until something checks it.
4. **Every window-level action lives in the window's own `KActionCollection`.** Ark's verbs
   are missing from its D-Bus surface because they sit in a KPart's collection [K§4.1]. We
   have no reason to copy that accident.
5. **The designed automation interface is served on Qt's own bus connection**, beside the
   free KXmlGui surface, so the app has one bus name (Ark's drag protocol advertises the
   app's bus name [K§4.2]).
6. **The fallback is named now:** if the shim outgrows its fence, the next step is
   MIQT-generated C ABI *for the class that outgrew it*, never QML.

## 2. The principle

VISION.md sorts platform-language code into two kinds: "a shim that exposes a toolkit to
Rust is acceptable; app logic or UI definition written in the platform language is what the
experiment is trying to avoid." It also says each adapter "owns the *idiom*".

On KDE the idiom is owned by a framework, and the framework's input is not code. Ark's whole
menu, toolbar and context-menu structure is 16 action names in an XML file merged over
KXmlGui's `ui_standards.rc`, which is what makes every KDE app put Open, Quit and Configure
Shortcuts in the same place [K§1.2]. That file is the same kind of object as our central
definition: it names actions and lets the platform place them. So this proposition is the
one option in which **the realiser's output format is the platform's own UI definition
format, and that format is data**. VISION's cost list names C++ and QML alike; what separates
them is the clause quoted above. A generic C++ shim is the first kind of code. Generated QML
is the second: a program in the platform's language (bindings, delegates, JavaScript
expressions), whoever typed it.

What KXmlGui then supplies without a line from us. All rows are in Ark [K§1.1]; rows 1–3
and 6 are also present on the spike's window [ran] (the actions exist and sit in the
menus; I did not open the dialogs):

| A Plasma user pokes at… | KXmlGui app | Kirigami app today |
|---|---|---|
| Settings ▸ Configure Toolbars… | free (`setupGUI`) | **unchecked** in KDE's own gap list [1] |
| Configure Keyboard Shortcuts…, schemes | free | via the new `kirigami-app-components`, "for testing purposes" [K§2.2] |
| Ctrl+Alt+I command bar over every action | free | Kirigami Addons |
| Menubar that the user can swap for a hamburger | `KHamburgerMenu` [2] | no traditional menubar structure [K§7 D] |
| Recent files | `KRecentFilesAction` | **unchecked** [1] |
| `…/actions/<name>` on D-Bus; action names as AT-SPI ids | free [ran] | not provided [K§7 D] |

[1] is KDE's tracking issue, fetched today through the GitLab API: "we haven't really seen
much adoption for the biggest and most powerful apps", with customizable toolbars, dockable
panels, the standard file view and recent files still unticked. The HIG sentence the
opposition will quote is real ("KDE recommends using QtQuick with Kirigami when writing a
new application" [3]), and the same HIG says "In a QtWidgets app, KDE's basic GUI layout
library in KXmlGui is recommended" [2]. A recommendation for new apps is not a description
of Dolphin. VISION's test is the long-time user poking at corners; on Plasma the corners are
the rows of this table.

## 3. The design

### 3.1 Layout (names are motion 09's to fix)

```
crates/
  diogenes-kde-shim/        # ALL the C++ in the KDE closure; knows Qt/KF6, not the app
    cpp/dio_kde_shim.h      #   the C ABI, declared once; Rust side generated by bindgen
    cpp/dio_kde_{application,window,item_model,job_view,forms,dbus}.cpp
    build.rs                #   cc crate; discovery in §3.4
  diogenes-realise-kde/     # app-independent realiser, safe Rust over the shim
    src/rc.rs               #   central definition -> KXMLGUI .rc. Pure Rust, no Qt: xtask links it
    src/{kde_waker,kde_actions,kde_collection_adapter,kde_job_view,kde_prompts,kde_automation}.rs
  diogenes-kde/             # thin binary: the definition + the realiser
```

### 3.2 The ABI, by crossing

```c
/* 0 is the root; otherwise EntryId + 1. Stored in QModelIndex::internalId(). */
typedef uint64_t DioKdeNode;

/* Answers come from the adapter's `shown` snapshot (0003 D5.2). Every callback carries `user`. */
typedef struct DioKdeItemModelVTable {
    void      *user;
    uint32_t   column_count;
    uint32_t   (*child_count)(void *user, DioKdeNode parent);
    DioKdeNode (*child_at)(void *user, DioKdeNode parent, uint32_t row);
    void       (*locate_many)(void *user, const DioKdeNode *nodes, size_t n,
                              DioKdeNode *parents, uint32_t *rows, uint8_t *present);
    int        (*is_expandable)(void *user, DioKdeNode node);
    void       (*cell)(void *user, DioKdeNode node, uint32_t column, int role, DioKdeValueSink *out);
    void       (*mime_data)(void *user, const DioKdeRowRange *selected, size_t n, DioKdeMimeSink *out);
} DioKdeItemModelVTable;

/* One call per CollectionChange (0003 D9). The callback runs between Qt's begin/end bracket;
   for splices it runs once per parent and phase, so the adapter switches that parent only. */
void dio_kde_item_model_cells_changed(DioKdeItemModel *, const DioKdeCellSpan *, size_t n);
void dio_kde_item_model_splice(DioKdeItemModel *, const DioKdeSplice *, size_t n,
                               DioKdeSpliceStep switch_parent, void *user);
void dio_kde_item_model_permute(DioKdeItemModel *, DioKdeCallback swap_shown, void *user); /* layoutAboutToBeChanged;
     swap; changePersistentIndexList via ONE locate_many; layoutChanged */
void dio_kde_item_model_rebuild(DioKdeItemModel *, DioKdeCallback swap_shown, void *user);

/* QItemSelectionModel owns gestures (0003 D6.2); its ranges are already (parent, first..last). */
typedef void (*DioKdeSelectionEdited)(void *user, const DioKdeRowRange *added, size_t n_added,
                                      const DioKdeRowRange *removed, size_t n_removed);

void dio_kde_window_add_action(DioKdeWindow *, const DioKdeActionSpec *, DioKdeCallback triggered, void *user);
void dio_kde_window_add_standard_action(DioKdeWindow *, int kstandardaction_id, DioKdeCallback, void *user);
void dio_kde_window_setup_gui(DioKdeWindow *, const char *rc_file);   /* found under kxmlgui5/<component>/ */

void dio_kde_wake(DioKdeCallback run_turn, void *user);  /* QMetaObject::invokeMethod(app, f, Qt::QueuedConnection) */

/* 0008 §6: a view of a job. Executes nothing; forwards Plasma's buttons as JobCommands.
   A KJob proxy registered as Ark does, with KIO::getJobTracker(), which includes 0008's
   KUiServerV2JobTracker plus a fallback window and sleep inhibition [K§1.1]. */
DioKdeJobView *dio_kde_job_view_new(const DioKdeJobViewCallbacks *);
```

```rust
/// 0003 D9's KDE primitive. Holds the snapshot it is answering Qt from.
#[derive(Debug)]
pub struct KdeCollectionAdapter {
    collection: CollectionId,
    shown: Arc<CollectionSnapshot>,
    model: KdeItemModelHandle,      // owns the DioKdeItemModel; Drop deletes it
    applying_transition: bool,      // 0003 D6.6: do not echo Qt's own side effects
}
impl KdeCollectionAdapter {
    pub fn apply(&mut self, transition: &CollectionTransition) { /* match on CollectionChange -> one shim call */ }
}

/// 0003 D4: never runs the callback inline. Qt documents invokeMethod as thread-safe [4].
#[derive(Debug)]
pub struct KdeUiThreadWaker { /* … */ }
impl UiThreadWaker for KdeUiThreadWaker { fn wake(&self) { /* dio_kde_wake */ } }
```

The generated file, installed as `share/kxmlgui5/diogenes/diogenesui.rc` (the spike used a
hand-written file of this shape):

```xml
<gui name="diogenes" version="7">   <!-- integer, declared in the central definition -->
<MenuBar><Menu name="archive"><text>&amp;Archive</text>
    <Action name="extract"/> <Action name="add"/> <Action name="deletefile"/></Menu></MenuBar>
<ToolBar name="mainToolBar"><text>Main Toolbar</text>
    <Action name="extract"/> <Action name="add"/> <Separator/> <Action name="deletefile"/>
    <Spacer/> <Action name="hamburger_menu"/></ToolBar>
</gui>
```

It must be a real file: KXmlGui's header warns that handing XML over at run time "is not
recommended. Many code paths lead to reloading from the XML file on disk" [5]. `version` is
compared as an unsigned integer, and on a bump KXmlGui carries the user's shortcuts and
toolbars into the new document [6]; so the number is declared centrally and an xtask test
fails when the generated `.rc` differs from the checked-in golden copy without a bump.

### 3.3 What keeps the shim generic

A shim entry point is admitted only if: (a) it is named for a Qt/KDE concept and takes
everything else as data; (b) it contains no user-visible string, action name, icon name,
MIME type or layout decision; (c) the **shim gallery**, a second client that is not an
archive manager (the spike, grown up), exercises it headlessly in the default test run. An
entry point the gallery cannot use with invented data is not generic. Dialogs are where a
shim leaks [K§7 A], so prompts map to **stock KDE dialogs**, which is also what Ark does:
destination → `QFileDialog` (the platform theme makes it the KDE dialog [K§1.1]); conflict
→ `KIO::RenameDialog`; password → `KPasswordDialog`; inline notice → `KMessageWidget` (the
middle two in Ark's `kerfuffle/queries.cpp`, the last in `part/part.cpp`). Settings and the
remaining prompts are a schema-driven form (a `KConfigDialog` page of typed rows), not
bespoke `.ui` files.
Tripwire, a default and not a ceiling: past 2,500 lines of C++ the next addition must argue
why it is not a generated class instead.

### 3.4 Discovery

Qt 6 ships `.pc` files; KF6 mostly ships only CMake config [K§3.4]. So: (1) explicit
`DIOGENES_KF6_INCLUDE_DIRS` / `_LIB_DIRS` win when set (the caller who knows better; the Nix
shell); (2) else Qt by pkg-config and KF6 by asking CMake's package registry
(`cmake-package`, as KDE's own `cxx-kde-frameworks` does). A scar from today: with part of
Qt6Gui's dependency closure absent from the prefix path (OpenGL development files),
`cmake-package` 0.3.1 reported `KF6XmlGui` as `VersionIncompatible`, which is not what was wrong (plain CMake
named the missing dependency); the pkg-config route compiled and linked the same shim
without those files. With the closure completed it resolved `KF6::XmlGui` and
`KF6::DBusAddons`; `KF6KIO` still failed in my hand-assembled prefix and I did not find out
why [ran]. Our `build.rs` must therefore re-run a failed probe verbosely and print the real
reason.

## 4. Worked examples

### A. "Extract the selection"

Central: one action (identity `extract`, scope selection, importance primary, opens a
prompt, enabled by a predicate over `SelectionSummary`), one prompt ("choose a
destination"), one job kind.

- **KDE.** Build time: `rc.rs` writes `<Action name="extract"/>` into the `archive` menu,
  `mainToolBar` and `context_menu`. Standard-role actions are *not placed by us at all*: in
  the spike, Open… appeared in File and on the toolbar although our `.rc` mentions neither
  [ran]. Run time: `dio_kde_window_add_action` (icon `archive-extract`, as Ark);
  `StoreTurn::changed` → `QAction::setEnabled` (0003 D7.1). Click → `Intent::ActionInvoked`
  → prompt → `QFileDialog` → `PromptAnswered` → `Effect::StartJob` → `KdeJobView` puts it in
  Plasma's notification area, whose Pause/Cancel become `JobCommand`s. The user can remove
  the button in Configure Toolbars, rebind it, or find it with Ctrl+Alt+I; a script calls
  `…/MainWindow/actions/extract trigger` [ran]; a test finds
  `…QMenuBar.archive.archive.extract` in AT-SPI [ran].
- **GNOME.** A `win.extract` `GAction`; a header-bar button, the rest in the primary menu,
  no menubar; progress inline in the window, since "progress windows are not recommended"
  (`gnome.md` §1.2–1.3).
- **macOS.** A toolbar item *and* a menu command (the research's reading of the HIG: every
  toolbar item also exists as a menu command), the destination panel as a sheet, `NSProgress`
  plus the Dock tile (`macos.md` §1.3; 0008 §6).
- **Windows.** A `CommandBar` primary command, a `CommandBarFlyout` entry on right-click,
  taskbar progress through `ITaskbarList3` (`windows.md` §1.2; 0008 §6).

Four placements, one declaration; on KDE the placement rules are literally
`ui_standards.rc` plus one generated file.

### B. Open a 100,000-entry archive, sort by size, shift-click a range

- **KDE.** `List` job batches build snapshots on a worker; each arrives as `Spliced` → one
  `dio_kde_item_model_splice`. `QTreeView` with `setUniformRowHeights(true)` [7] asks for
  visible cells only. Measured [ran], 10⁵ flat rows: show plus first full paint **24.6 ms**,
  16 `cell` callbacks, about 2×10⁵ `child_count`/`child_at` callbacks (the counts show
  QTreeView visiting every row of an expanded parent); 10⁶ rows: **69.8 ms**, still 16
  `cell` callbacks; jump to the bottom and repaint: about 10 ms, 12 `cell` callbacks.
  Header click → `SortRequested` → worker → `Permuted` → *one* crossing, with persistent indexes remapped
  by one `locate_many`. No `QSortFilterProxyModel` exists in the shim, as 0003 requires.
  Shift-click: `selectionChanged` hands over `QItemSelectionRange`s, each a parent with a
  first and last row: the shape of `SelectionEdit::Add { parent, rows }`.
- **GNOME / macOS / Windows.** 0003 D9's table: custom `GListModel` + `GtkSelectionModel`;
  `NSTableView`/`NSOutlineView` data source; `ListView` over a source with `ISelectionInfo`.

The same contract, and on KDE the shim's job is to make each row of that table one call.

### C. Drag entries into Dolphin (briefly)

Dolphin and KIO hard-code Ark's protocol: two `application/x-kde-ark-dndextract-*` MIME
types naming a bus name and object path, then a D-Bus call [K§1.3; verified in
`kio/src/widgets/dropjob.cpp`]. With us: the generic `mime_data` callback returns those two
entries from Rust; the object is registered through the generic
`dio_kde_dbus_register_object` [ran]. The shim learns nothing about archives. The protocol
is KDE-only; the other three platforms' drag-out answers live in their own realisers.

## 5. What was run

`/tmp/claude-0/s/696068242576/scratchpad/litigation/m04for/spike/` (throwaway). Qt 6.12.1, KF
6.33.0, g++ 16.2 from the Nix store; Rust from rustup; Xvfb + xcb with the KDE environment
of [K§6.2]; no GPU.

- `shim/`: 188 lines of C++ and a 62-line header. No `Q_OBJECT`; no moc, rcc, uic or CMake
  ran. Compiled by the `cc` crate from `build.rs`; Qt from pkg-config; KF6 directories from
  the environment. Rebuilding the shim and the Rust client: about 5 s. Binary: 517 KB.
- A `KXmlGuiWindow` with `setupGUI()` from an `.rc` file found on `XDG_DATA_DIRS`;
  screenshot is Breeze, with File / Archive / Settings / Help.
- `qdbus`: `org.kde.KMainWindow.actions` returned 16 names **including `extract`, `add`,
  `deletefile`**; `QAction.trigger` on `…/actions/extract` reached a Rust callback; a
  `QDBusVirtualObject` serving hand-written introspection XML answered a call from Rust (one
  string in, one string out; no general argument marshalling yet).
- AT-SPI dump: ids as quoted in §4A; the tree is `QApplication.MainWindow.EntryBrowser`.
- Model numbers as in §4B. Also: `expandAll()` over 1,000 folders × 1,000 files took 1.06 s
  and 2×10⁶ callbacks. That is QTreeView's own O(n) expansion; it bounds what "expand all"
  may mean at this size under any binding.

**Not run:** the `KJob` proxy, KIO, `KConfigDialog`, selection mirroring, `Spliced` and
`Permuted`, the waker, a real `CollectionSnapshot` (callbacks were arithmetic), a Plasma
session.

## 6. Costs, and why they are worth paying

- **C++ we own**: my estimate is 1,500–2,500 lines (the research says 1,500–4,000 [K§7 A]),
  against the roughly 6,700 lines of UI that Ark itself is [K§1.3].
- **Each new widget kind is a shim change.** Accepted on purpose: it is the review point
  where "is this generic?" gets asked.
- **Unsafe FFI and Qt ownership are ours to get right**, and nobody upstream tests them.
  Rule: Qt's parent tree owns widgets; Rust owns one handle per top-level object; every
  callback carries `user`.
- **A bet on the stack KDE does not recommend for new apps.** Bounded by the architecture:
  the realiser is the unit of replacement and the central definition does not change.
- **A C++ toolchain and the Qt/KF6 development closure** in the KDE build, and CMake for
  discovery unless overridden.

They are worth paying because each is a *binding* cost with a visible size. The alternative
on the QML side is an *imitation* cost with no end: every unticked box in [1] is something
we would rebuild and Dolphin's users would compare against the original.

## 7. Objections

1. **"Kirigami is where KDE is going."** The author of KDE's "close the gap between
   QtWidgets and QML" goal issue wrote that neither is "going to go away any time soon" and
   "I'm wary about 'Port app xy to QML' ports" [K§2.2; the issue returned 403 to me today,
   so these quotations are the research's, not re-checked by me]. Revisit when Dolphin or
   Ark ports, or when [1]'s toolbar and recent-files boxes are ticked.
2. **"Generated QML is zero C++."** It trades a toolkit shim, which VISION accepts, for UI
   definition in the platform language, which VISION is trying to avoid; hand-written
   delegates for the entry list are likely [K§7 D]; and it loses the table in §2.
3. **"Use libqt6c: zero hand-written C++."** The strongest alternative, and my named
   fallback. As the primary it moves the work rather than removing it: `void*` everywhere,
   override callbacks with no user-data pointer, a heap-allocated `QVariant` per `data()`
   call, Zig as the only supported build, one maintainer, three breaking revisions last
   quarter [K§3.5; the README's build and override caveats re-fetched today, 9]. The safe
   layer over that is the missing `qt_widgets` crate, written by us in unsafe Rust. And a raw binding cannot be
   *shaped*: remapping persistent indexes after a sort becomes a loop across FFI instead of
   one `locate_many`.
4. **"Use cxx-qt."** Its maintainers do not bind widgets ("limited", README [8]); each
   widget class still needs C++ helpers (300–1,000 lines by the research's estimate); moc is
   always in the build; three breaking-capable releases in twelve months [K§3.2]. We would
   own a private widgets binding *and* a C++ helper layer.
5. **"The shim will rot into an app."** §3.3: rule, gallery, tripwire, stock dialogs.
6. **Cross-compiling.** No supported path exists for any option [K§6.3]. This one adds the
   least: a cross C++ compiler and a sysroot, no host Qt tools.

## 8. What I ask the judge to rule

1. **Widgets + KXmlGui**, with the `.rc` generated as an installed file and an
   integer `version` declared centrally.
2. **Binding: a hand-written C-ABI shim, moc-free by rule**, its ABI organised by the
   crossings of 0003/0008 (§3.2), declared once with the other side generated.
3. **Tolerated C++: the shim only**, under the admission rule and gallery of §3.3; no QML;
   fallback for an outgrown class is generated C ABI.
4. **Discovery: explicit overrides, then pkg-config for Qt and CMake's registry for KF6**,
   with failures re-probed and explained.
5. **Spikes before building on it:** `KJob` proxy visible in a Plasma job list; `Permuted`
   with 5×10⁵ selected rows (0003 Deferred 4); the model numbers repeated over a real
   `CollectionSnapshot`.

## Sources

Fetched or read today unless noted.

1. Kirigami issue 81, "Missing functionality for writing powerful QtQuick apps" (N. Graham,
   opened 2024-06-09, updated 2026-12-04):
   <https://invent.kde.org/frameworks/kirigami/-/issues/81> (via
   `invent.kde.org/api/v4/projects/frameworks%2Fkirigami/issues/81`).
2. KDE HIG, layout and navigation: <https://develop.kde.org/hig/layout_and_nav/> (the
   research's copy of today, `scratchpad/kde/layout_and_nav.md`).
3. KDE HIG, "What makes a KDE app a KDE app?": <https://develop.kde.org/hig/kde_app_design/>.
4. `QMetaObject::invokeMethod`, "This function is thread-safe":
   <https://doc.qt.io/qt-6/qmetaobject.html>.
5. `kxmlgui/src/kxmlguiclient.h`, `setXML` warning (clone `6fd10a5`):
   <https://invent.kde.org/frameworks/kxmlgui/-/blob/master/src/kxmlguiclient.h>.
6. `kxmlgui/src/kxmlguiversionhandler.cpp` (`toUInt`; `extractActionProperties`,
   `extractToolBars` re-inserted into the newer document), same clone.
7. `QTreeView::uniformRowHeights`, "This enables the view to do some optimizations":
   <https://doc.qt.io/qt-6/qtreeview.html>.
8. cxx-qt README comparison table: <https://github.com/KDAB/cxx-qt/blob/main/README.md>.
9. libqt6c README (Zig build; "this has only been lightly tested"; "the base class
   implementation can still be called by Qt internally"):
   <https://github.com/rcalixte/libqt6c/blob/master/README.md>.
10. Ark, KIO, Dolphin sources at the commits listed in `docs/research/kde.md`.
