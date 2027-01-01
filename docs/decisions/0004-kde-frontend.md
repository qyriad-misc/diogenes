# Decision 0004: KDE frontend — QtWidgets + KXmlGui, reached from Rust through a vendored machine-generated C ABI; hand-written C++ is a counted supplement, not a shim

## Status

Decided 2026-12-24; litigated.
Motion: `motions/04-kde-frontend.md`. Briefs: `briefs/04-for.md`, `briefs/04-against.md`.
Outcome: **against the proposition, with amendments taken from the *for* brief.**

The two briefs agree on the toolkit (QtWidgets + KXmlGui, the `.rc` as a generated file, a C
ABI, no moc, no QML). They dispute one clause: who writes the C++. The *against* side wins
that: the binding is a pinned subset of libqt6c's generated C ABI compiled by `cc`, and the
whole KDE realiser is Rust. From the *for* side this record keeps: every action in the
window's own `KActionCollection`; the designed automation interface on Qt's own bus
connection; a second, non-archiver client as the genericity test; stock KDE dialogs for
prompts; `KIO::getJobTracker()` for jobs; and its ABI-by-crossing design as the named
fallback for any class the generated ABI fails.

Rulings 0001, 0002, 0003, 0005, 0006, 0007 and 0008 bind. 0001 and 0002 landed after both
briefs were written and correct each brief in one place (see "What was checked"). One point
of contact with 0003 is ruled in D5.3. Crate and file names are provisional on Motion 09;
the dependency rules, the type shapes and the checks are not.

## Decision

### D1. Toolkit

1. **QtWidgets + KDE Frameworks 6, with KXmlGui owning menus, toolbars, shortcuts and the
   command bar.** The main window is a `KXmlGuiWindow`. No QML, no Kirigami, no Qt Quick
   anywhere in the KDE closure.
2. **Every action lives in the window's own `KActionCollection`.** No KPart and no second
   `KXMLGUIClient`: Ark's verbs are missing from its D-Bus surface because they sit in a
   part's collection (`kde.md` §4.1), and nothing obliges us to copy that.
   An action's name in the collection is: the `KStandardAction` name for a standard-role
   action (`file_open`, `options_configure`, …, so that `ui_standards.rc` places it), and
   the wire id (`ActionId`, 0001 D2) for everything else. `KdePlan` carries that name for
   each action; the realiser does not derive it.
3. **The window keeps `KMainWindow`'s default object name** (`MainWindow_1`, D-Bus path
   `/<component>/MainWindow_1`, as Ark), and calls
   `setupGUI(<options from KdePlan>, "<component>ui.rc")` with a **relative** file name, so
   KXmlGui finds the shipped file under `kxmlgui5/<component>/` and keeps the user's edited
   copy under `~/.local/share/kxmlgui5/<component>/`. The file is 0001 D6.4's
   `plans/kde/<component>ui.rc`, emitted by `diogenes-idiom-kde`; it is installed to
   `share/kxmlgui5/<component>/`. For development and tests `xtask stage kde` copies it to
   `target/kde-stage/share/kxmlgui5/<component>/` and the runner prepends
   `target/kde-stage/share` to `XDG_DATA_DIRS`. Never an absolute path, never `setXML`.
4. **Startup order**, as Ark's `main.cpp`: `QApplication` → `KLocalizedString::setApplicationDomain`
   → `KAboutData::setApplicationData` → `KCrash::initialize` → `KDBusService` → windows.
   `KIconTheme::initTheme`/`KStyleManager::initStyle` are not called in v1 (Ark does not;
   the target is a Plasma session).
5. **Stock facilities, not rebuilt ones**, wherever KDE has one. The realiser can
   instantiate at least: `QFileDialog` (the platform theme makes it the KDE dialog),
   `KFileWidget`, `KIO::RenameDialog`, `KPasswordDialog`, `KMessageBox`, `KMessageWidget`,
   `KConfigDialog` over a `KConfigSkeleton` built at run time, `KRecentFilesAction`,
   `KHamburgerMenu`, `KIO::OpenUrlJob`/`ApplicationLauncherJob`,
   `KIO::highlightInFileManager`. *Which* of them a prompt or a part becomes is plan
   content (0001 D3–D4, 0002); this record only guarantees the realiser can reach them.

### D2. Binding: a vendored, pinned subset of libqt6c's generated C ABI

1. The KDE realiser calls Qt and KF6 through **libqt6c's MIQT-derived `.hpp`/`.cpp` layer**
   (typed opaque pointers, `libqt_string { len, data }`, plain `extern "C"` functions, no
   `Q_OBJECT`). Not the `void*` C layer, not cxx-qt, not a hand-written shim.
2. **No Qt host tool runs in the build**: no moc, rcc, uic, qmake, `kconfig_compiler`,
   `qdbusxml2cpp`; no Zig; no CMake unless the discovery probe of D6 needs it. Consequences:
   no `.ui` files, no `.kcfg`/`.kcfgc`, no `Q_OBJECT` anywhere (supplement included), no
   Qt resources. The `.rc` is a file on disk.
3. Layout:

   ```
   crates/
     diogenes-kde-qt6c-sys/          # raw FFI. No safe API, no app or plan knowledge.
       vendor/libqt6c/               # ONLY the units named in wrappers.toml, unedited,
                                     #   plus qtlibc.h and LICENSE (MIT)
       vendor/VENDOR.toml            # upstream URL, commit, sha256 of every vendored file
       wrappers.toml                 # one entry per generated unit: path, links, feature, because
       supplement/                   # hand-written C++ (D4)
         dio_kde_supplement.h        #   its C ABI, declared once
         dio_kde_supplement.cpp
         SUPPLEMENT.md               #   every exported function, the symbol it projects, the reason
       src/bindings.rs               # generated by xtask (bindgen), checked in
       src/supplement.rs             # likewise, from dio_kde_supplement.h
       src/callback_signatures.rs    # generated or checked by xtask (D2.6)
       build.rs                      # D6 probe -> cc over wrappers.toml + supplement
     diogenes-kde-toolkit/           # D3. Ownership, strings, signals, overrides, UI-thread proof.
                                     #   deps: the -sys crate only.
     diogenes-realise-kde/           # 0001's realiser: executes KdePlan. D5.
                                     #   deps: ui-model, plan, store, diogenes-kde-toolkit.
     diogenes-kde-gallery/           # D7. Second client; not an archive manager.
     diogenes-kde/                   # binary: composition root (0001 D7)
   ```

   ```toml
   # wrappers.toml
   [[wrapper]]
   unit    = "extras-kxmlgui/libkxmlguiwindow"     # .cpp + .hpp + .hxx are vendored
   links   = ["KF6XmlGui"]
   feature = "gui"                                 # "core" or "gui" (D2.8)
   because = "the main window (D1.1)"
   ```

4. **Pin.** The first pin is upstream commit `08f963ecdfe31729283c4bb1b340212706f5fac3`
   ("6.8.2 rev96", 2026-12-18), the revision both this record and the *against* brief
   compiled. `xtask kde-vendor --from <checkout>` copies the listed units and rewrites
   `VENDOR.toml`; `xtask kde-vendor --check` verifies every hash. Vendored files are never
   edited; a needed fix is a supplement entry or an upstream change. Moving the pin is its
   own commit, and its message lists every binding whose signature changed.
5. **Rust declarations are generated and checked in.** `xtask kde-bindings --write` runs
   bindgen over the vendored `.hpp` files and `dio_kde_supplement.h` **as C** (`-x c`; they
   need no Qt headers, see "What was checked"), with an allowlist built from
   `wrappers.toml`; `--check` fails when the checked-in file differs. A normal build needs
   no libclang. Enum constants (`KStandardAction::StandardAction`, `KJob::Capability`,
   `Qt::ItemDataRole`, …) come from the same run over the vendored C-layer `.h`
   declarations (which are not compiled); **no integer standing for a Qt or KF enum is
   typed by hand in Rust.** bindgen's union inside `libqt_list` gets a hand-written `Debug`.
6. **Callback signatures are checked, because the generated ABI erases them.** Every
   `…_On<Virtual>` and `…_Connect_<Signal>` takes `intptr_t slot` and
   `reinterpret_cast`s it to a function pointer. `callback_signatures.rs` declares, for each
   registration function the toolkit uses, a typed alias
   (`pub type KJob_DoKill_Callback = unsafe extern "C" fn(*mut KJob) -> bool;`) together
   with the C signature text it was read from; `xtask kde-bindings --check` fails unless
   that text appears verbatim in the vendored unit (the `using …_Callback = …;` alias in
   `.hxx`, or the `reinterpret_cast<…>` in `.cpp`). The toolkit passes a slot only through
   a function taking the typed alias. Nothing else in the tree casts a function to `isize`.
7. **Build.** `build.rs` compiles each listed unit as its own object with `-std=c++17`,
   warnings off for vendored units and `-Wall -Wextra -Werror` for the supplement, and
   skips a unit whose object is newer than a stamp of (file hash, flags, SDK versions), so
   that adding one class costs one compile (3.6–5.3 s each, measured), not all of them.
   Link libraries are the union of `links` over the enabled wrappers; nothing else is
   linked.
8. **Two cargo features, `core` and `gui`.** `core` units may link only QtCore, QtDBus and
   non-GUI KF6 libraries (KCoreAddons, KConfigCore, KIOCore, …). 0007's `kde-kio-archive`
   backend and 0008's worker process enable `core` only, so no GUI toolkit is linked there.

### D3. `diogenes-kde-toolkit`: the rules that make the raw ABI usable

App-independent and plan-independent, enforced from `cargo metadata`: it depends on the
`-sys` crate and nothing of ours.

```rust
/// Proof of being on the Qt GUI thread. `!Send + !Sync`. Created once, by `KdeApplication::new`.
#[derive(Debug, Clone, Copy)]
pub struct KdeUiThread(PhantomData<*const ()>);

/// # Safety: `Raw` is the bindgen opaque type of the C++ class named `CLASS_NAME`.
pub unsafe trait KdeQtClass: Debug { type Raw; const CLASS_NAME: &'static str; }

/// `Self` has `Base` as its FIRST, non-virtual base at every step (so the pointer value is
/// unchanged). Implemented only from a table checked against libqt6c's INHERITANCE.md.
pub unsafe trait KdeUpcastsTo<Base: KdeQtClass>: KdeQtClass {}

/// A C++ object we own: a parentless QObject, or a value type the ABI returned on the heap.
/// Drop calls the class's `_Delete`.
#[derive(Debug)]
pub struct KdeQtOwned<T: KdeQtClass>(NonNull<T::Raw>);

/// A QObject owned by Qt's parent tree. Cleared through `QObject::destroyed`.
#[derive(Debug)]
pub struct KdeQtParented<T: KdeQtClass>(Rc<Cell<*mut T::Raw>>);

/// "The <class> this handle referred to has been deleted by Qt."
#[derive(Debug)]
pub struct KdeQtObjectGone { pub class: &'static str }

/// Per-instance Rust state for generated callbacks, which receive `self` and no user data.
/// Keyed by object address; the entry is removed on `destroyed`. UI-thread-confined.
#[derive(Debug)]
pub struct KdeCallbackTable<S: Debug> { by_object: RefCell<HashMap<usize, Rc<S>>> }

/// A `libqt_string` or `libqt_list` the ABI returned: malloc'd, ours to free.
#[derive(Debug)] pub struct KdeReturnedString(/* … */);
#[derive(Debug)] pub struct KdeReturnedList<T: KdeQtClass>(/* … */);
```

Rules (each is a review item and, where marked, a check):

1. Every toolkit call takes a `KdeUiThread`, except `KdeUiThreadWaker::wake`.
2. **No pointer cast between classes** except through `KdeUpcastsTo`. A method inherited
   from a secondary or virtual base (`KXmlGuiWindow` → `KXMLGUIClient`, `QWidget` →
   `QPaintDevice`) is called through the *derived* class's own re-projected function
   (`KXmlGuiWindow_ActionCollection`), never by casting the pointer. *(check: `xtask
   kde-bindings --check` rejects a `KdeUpcastsTo` impl not in the table)*
3. Every `extern "C"` callback body runs inside one helper that catches a panic, prints
   what was running, and aborts. Unwinding into C++ is undefined.
4. No `RefCell` borrow of realiser state is held across a call into Qt. Qt re-enters
   (`endInsertRows` calls `rowCount` before it returns).
5. A function of the generated ABI is wrapped **once**; overload suffixes (`_New2`,
   `SetupGUI22`) are positional and may renumber on a pin bump, so each wrapper's doc
   comment names the C++ overload it means.
6. An override is used only if it is on the verified list in `docs/research/kde.md`
   (README: "even with the override set, the base class implementation can still be called
   by Qt internally"). Verified today: `QAbstractItemModel::{index, parent, rowCount,
   columnCount, data, headerData}`, `QObject::event`, `KJob::{start, doKill, doSuspend,
   doResume}`. Adding one means a gallery test that counts the callback.
7. Strings cross as UTF-8 with a length; no `strlen`-terminated variant is used where a
   `libqt_string` one exists.

### D4. How much C++, and what keeps it generic

| Kind | Rule |
|---|---|
| QML, `.ui`, `.kcfg` | none |
| Generated C++ (`vendor/`) | any amount; unedited; hash-checked; listed with a reason in `wrappers.toml` |
| Hand-written C++ (`supplement/`) | **≤ 300 counted lines** (non-blank, non-comment, `.h` + `.cpp`); passing it needs an amendment to this record |

A supplement function is admitted only if it **(a)** projects one named Qt/KF symbol, or
one inherited interface, that the pinned generated ABI lacks; **(b)** has no branch that
is not part of that projection; **(c)** contains no string literal (`xtask kde-check`
greps for one outside `#include`); **(d)** has a row in `SUPPLEMENT.md` naming the symbol
and the generator limitation. Day-one entries, both found by this litigation:

- **S1 `KDBusService`**: KDBusAddons is absent from libqt6c. Constructor with options,
  and `activateRequested`/`openRequested` as callbacks with a user-data pointer.
- **S2 `QItemSelection` ranges**: `QItemSelection` is a `QList<QItemSelectionRange>` and
  the generated ABI does not project the inherited list, so the only way to read a
  selection is `QItemSelection_Indexes`, one heap `QModelIndex` per selected cell. S2
  writes `(parent internalId, top, bottom)` triples into a caller-supplied sink. 0003 D6
  needs ranges; Select All on 10⁶ rows must not be 10⁶ allocations.

A **shaped** entry point (one that does more than (a), in the manner of the *for* brief's
§3.2: bulk fetches, user-data pointers, role filtering in C++) is admitted only with a
measurement, recorded in `docs/research/kde.md`, showing the generated path over one of
D5.2's budgets and the shaped one under it. It counts against the same 300 lines.

What keeps the KDE closure generic is therefore structural: generated code cannot know the
app; the supplement cannot contain a string; the toolkit crate cannot name a plan or an
app type; 0001 D4.4 already keeps the realiser from making idiom decisions; and D7's
gallery proves a second client.

### D5. `diogenes-realise-kde`

Entry point, per 0001 D4.1:

```rust
pub fn realise_kde(
    plan: &'static KdePlan,
    definition: &'static AppDefinition,
    store: StoreHandle,
) -> KdeRealisedApp;
```

1. **Actions.** For each plan action: a standard one is created with
   `KStandardAction::create(id, nullptr, nullptr, collection)`; any other with `QAction` +
   `KActionCollection::addAction(name)` + `setDefaultShortcut`. `triggered` goes through
   one callback that looks the `QAction` up in a `KdeCallbackTable` and submits
   `Intent::ActionInvoked`. Enablement is `QAction::setEnabled` from `StoreTurn::changed`
   (0003 D7.1).
2. **`KdeCollectionAdapter`** (0003 D9) is Rust over the generated `QAbstractItemModel`
   overrides. `QModelIndex::internalId()` is `EntryId + 1`; `0` is the root. Callbacks
   answer from the adapter's `shown` snapshot. `QTreeView::setUniformRowHeights(true)`
   always. No `QSortFilterProxyModel`. Choreography as 0003 D9's table; `Permuted` uses
   `persistentIndexList` → `changePersistentIndexList` through the generated ABI.
   Selection edits are read with S2. Budgets, measured in the sandbox configuration of
   `kde.md` §6.2 on the real `CollectionSnapshot`: show + first paint of 10⁶ flat rows
   ≤ 250 ms; one scroll repaint ≤ 16 ms. Today's arithmetic stand-in measures 95–112 ms.
3. **`KdeUiThreadWaker`** posts a `QEvent::User`-range event with
   `QCoreApplication::postEvent` to a plain `QObject` whose `event()` is overridden. *This
   is the one contact with 0003*, whose corrections section says the KDE waker "must pass
   `Qt::QueuedConnection`" to `QMetaObject::invokeMethod(context, fn)`. That functor
   overload is not in the generated ABI. `postEvent` is documented thread-safe, "returns
   immediately", and delivers from the event loop, so it gives what 0003 D4 requires (never
   inline, any thread). I rule that it satisfies 0003; no supplement is spent on it.
4. **Jobs (0008 §6).** A `KdeJobView` is a generated-ABI `KJob` whose `start` is empty and
   whose `doKill`/`doSuspend`/`doResume` forward `JobCommand`s; it is registered with
   `KIO::getJobTracker()->registerJob`, as Ark does, which includes 0008's
   `KUiServerV2JobTracker` plus KDE's fallback window and sleep inhibition. The realiser
   sets the dynamic property `destUrl` (as Ark's `kerfuffle/jobs.cpp:545`); the tracker
   reads it, and `immediateProgressReporting` (skip the tracker's delay before a view is
   requested), from the job object, and neither is in a header. Whether a job sets the
   second is plan content. The realiser takes **no second sleep inhibitor** on KDE unless Deferred 2
   shows KIO's tracker does not inhibit.
5. **Automation.** The designed interface is served on **Qt's session connection** (the
   one `KDBusService` named) through a generated-ABI `QDBusVirtualObject` returning the
   introspection XML that `diogenes-idiom-kde` emits, beside KXmlGui's free
   `…/MainWindow_1/actions/<name>` objects. One bus name for the app; it is also the name
   put in Ark's `application/x-kde-ark-dndextract-service` MIME data for drag-out. No
   second connection (`zbus`) in the GUI process.
6. **Settings** are stored in KConfig (`<component>rc`) through a `KConfigSkeleton`
   populated at run time from the definition's settings table; the settings window is a
   `KConfigDialog` whose pages the realiser builds from `KdePlan`.

### D6. Discovery of Qt and KF6

With no host tools, discovery is *include directories, library directories, two versions*.
It lives in the `-sys` crate's build script:

```rust
#[derive(Debug)]
pub struct KdeSdkLocation {
    pub qt: Version, pub kf: Version,
    pub include_dirs: Vec<PathBuf>, pub lib_dirs: Vec<PathBuf>,
    pub found_by: KdeSdkProbe,
}
#[derive(Debug)]
pub enum KdeSdkProbe { Manifest { path: PathBuf }, Environment, CMakePackage, PkgConfigAndLayout }
#[derive(Debug)]
pub struct KdeSdkProbeFailure { pub probe: &'static str, pub reason: String }
```

Probes, in order; the first that succeeds wins; **every failure is printed with its
reason** (`cargo:warning=`), and if all fail the error lists all four:

1. `Manifest`: `DIOGENES_KDE_SDK=<file.toml>` with `qt`, `kf`, `include_dirs`, `lib_dirs`.
   The Nix dev shell writes this file; a cross sysroot is described by one.
2. `Environment`: `DIOGENES_KDE_INCLUDE_DIRS` and `DIOGENES_KDE_LIB_DIRS` (path lists);
   versions read from `qtcoreversion.h`/`kxmlgui_version.h` under them.
3. `CMakePackage`: the `cmake-package` crate for `Qt6Widgets`, `Qt6DBus` and each `KF6*`
   named in `wrappers.toml`. On failure the probe re-runs CMake verbosely and prints
   CMake's own message (the crate's `VersionIncompatible`/`PackageNotFound` hid a missing
   transitive dependency for both advocates).
4. `PkgConfigAndLayout`: Qt 6 by pkg-config; KF6 as `<prefix>/include/KF6/<Module>` and
   `<prefix>/lib*` under the Qt prefix and `/usr`.

Library *names* are never discovered; they are `wrappers.toml`'s `links`. Supported floor
until Deferred 6 is run: Qt 6.12, KF 6.33. Compiling against something older than that
prints the versions found and the floor before the compiler's errors.

### D7. The gallery, and verification

`diogenes-kde-gallery` is a small non-archiver app (its own `AppDefinition` and `KdePlan`
with invented actions, one collection, one prompt of each stock kind, one job view, one
settings page). It is the default headless test of the toolkit and the realiser: Xvfb +
`QT_QPA_PLATFORM=xcb` with `XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true
KDE_SESSION_VERSION=6` (`kde.md` §6.2), a screenshot, an AT-SPI dump (action names are the
accessible ids) and the `org.kde.KMainWindow.actions` list compared with the plan. A
realiser feature the gallery cannot exercise with invented data is not app-independent.

## Why

**Widgets, not QML.** Undisputed between the briefs and right. The owner's reference is Ark
and Dolphin; both are `KXmlGuiWindow`s. KDE's own tracking issue still lists customizable
toolbars, dockable panels, the standard file view and recent files as missing from QtQuick
apps, and says of Kirigami "we haven't really seen much adoption for the biggest and most
powerful apps". The HIG recommends Kirigami "when writing a new application"; that is a
statement about new KDE apps, not a description of the ones this app sits beside. And the
`.rc` is the one place where a platform's own UI definition format is *data naming
actions*, which is what 0001's plan already is.

**A shim is the remedy for a missing binding, and the binding is not missing.** CLAUDE.md:
"If the native route is hard (a binding is missing, a toolkit wants its own language), the
answer is a small generic shim or a recorded limitation." VISION: platform-language code
"is a cost to be justified each time". The research file called the generated route
"plausible and untested". It has now been built twice independently (the *against* brief
and this record), unmodified, against the Qt 6.12.1 / KF 6.33.0 that nixpkgs ships, by the
`cc` crate, and it carried a `KXmlGuiWindow`, a Rust model, D-Bus-triggered actions, the
waker and a `KJob` proxy with no C++ of ours. With that established, 2,500 hand-written
lines are no longer justified by necessity, only by taste.

**0001 makes the realiser wide, and a wide realiser cannot sit behind a narrow shim.**
0001 put idiom in `KdePlan`, "the platform's UI structure written in that platform's own
nouns", and 0002 made scenes typed shapes built from shared parts. So the realiser must be
able to instantiate whatever noun a plan names: `KFileWidget` beside checkboxes, a
`KConfigDialog` page, a `KMessageWidget`, header and splitter configuration, drag and
drop. Behind a hand shim each of those is either a class projected by hand (three texts
per call, ownership nobody else tests) or a "semantic" entry point such as the *for*
brief's "schema-driven form", which is the plan interpreter written in C++. The *for*
spike shows the pressure at 188 lines: `dio_kde_window_set_tree` already decides in C++
that the tree is the central widget, that rows are uniform and that selection is extended.
Under the generated ABI those are three lines of Rust in the realiser, executing the plan.

**Genericity by structure, as in 0001.** 0001 preferred "a mechanical check, not a review
convention" for keeping realisers out of idiom. The same reasoning applies one layer down:
the *for* brief's admission rule and tripwire are discipline that every deadline tests; a
generator cannot know the app, and a 300-line supplement that may not contain a string
cannot either.

**Peers.** AppKit is reached through generated framework crates, WinUI through
`windows-bindgen` output with "nothing hand-written" (0005), GTK through `gir` output.
0006's invariant is "every non-Rust file is on a list with its reason". This record gives
KDE the same shape: generated bindings, plus a short listed supplement.

**The shaped-crossing advantage is real and small.** This was the *for* side's best
technical argument, so I measured it (below). Opening 10⁶ rows costs 1.4× more through the
generated model than through the *for* shim (about 100 ms against 70 ms); a `Permuted`
with 5 × 10⁵ persistent indexes costs 480 ms against 420–430 ms, and about 400 ms of both
is inside Qt's own `changePersistentIndexList`. Neither difference changes what the user
sees, and the second shows the cost 0003 Deferred 4 worries about is Qt's, not the
binding's. Hence D4's rule: shaping is bought with a measurement, not in advance.

**Why vendored and pinned.** One maintainer and 39 `BREAKING` changelog entries make
tracking upstream unwise; a pinned, hash-checked subset makes upstream's pace irrelevant
until we choose to move. The whole of `src/` is 239 MB, so only listed units are vendored
(17 units are 1.4 MB).

## What was checked

Experiments are throwaway, under
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m04judge/`. Environment: Ubuntu 24.04
container, 4 cores, no GPU; Qt 6.12.1, KF 6.33.0, GCC 16.2 from the Nix store; Rust 1.97;
Xvfb with the three KDE variables; `dbus-run-session`.

**Run by me.**

- *The generated route builds from Cargo.* 17 unmodified libqt6c units (the *against*
  spike's 15 plus `libkjob` and `libkuiserverv2jobtracker`) and one hand-written
  comparison file, compiled by `cc` from `build.rs`: first attempt, **25.9 s wall, 70.9 s
  CPU**. Confirms the *against* brief's 26 s.
- *Both advocates' spikes are real.* I read both sources and looked at both screenshots:
  Breeze-styled `KXmlGuiWindow`s with merged menus. I re-ran the *for* binary: show +
  first paint 20–27 ms at 10⁵ root rows and 63–78 ms at 10⁶ (brief: 24.6 and 69.8).
- *Model cost, generated ABI* (flat rows, `internalId` set through `CreateIndex2`, two
  columns, 900×600 window): **30–39 ms at 10⁵, 95–112 ms at 10⁶**; `index` and `rowCount`
  callbacks ≈ one per row (QTreeView visits every root row under either binding), 352
  `data` callbacks. Ratio to the hand shim ≈ 1.4.
- *`Permuted`, both ways*, 10⁶ rows, order reversed, persistent indexes remapped:

  | persistent indexes | generated ABI | hand-shaped (one `locate_many`) |
  |---|---|---|
  | 10⁵ | 90–128 ms | 57–101 ms |
  | 5 × 10⁵ | 479–488 ms (list 55, map 16, **change 393–399**, free 16) | 418–431 ms |

  Both remapped correctly (row 2 → 999,997).
- *A `KJob` proxy with no C++ of ours*: overrides of `start`, `doKill`, `doSuspend`,
  `doResume` ran once each; protected `setCapabilities`/`setPercent` worked (3, 40);
  `suspend()` and `kill()` returned true; one `finished`; a dynamic `destUrl` property read
  back; `KUiServerV2JobTracker::registerJob` accepted it. No job-view server was running,
  so nothing is known about what Plasma would show.
- *bindgen reads the `.hpp` layer as plain C*: bindgen 0.72 + libclang 18, `-x c`, six
  headers, no Qt include path (only `xcb/xproto.h`, which `qtlibc.h` includes on Linux):
  819 functions, typed opaque structs, by-value `libqt_string`.

**Read by me** (libqt6c at `08f963e`; other clones at the commits in `kde.md`).

- libqt6c: MIT; README sentences "this has only been lightly tested and is therefore
  unsupported", "even with the override set, the base class implementation can still be
  called by Qt internally", "Some C++ idioms that were difficult to project were omitted";
  39 `BREAKING` in `CHANGELOG.md`; <https://github.com/rcalixte/libqt6c> shows 338 commits.
- Callbacks: `QAction_Connect_Triggered(QAction*, intptr_t slot)` does
  `reinterpret_cast<void (*)(QAction*)>(slot)` (`src/libqaction.cpp:406`); typed aliases
  exist only in `.hxx` (`using KJob_DoKill_Callback = bool (*)(KJob*);`). No user data.
- **A gap neither brief reported**: `libqitemselectionmodel.hpp` has no function that
  returns or enumerates the `QItemSelectionRange`s of a `QItemSelection` (grep for
  `of QItemSelectionRange` across all `.hpp`: nothing). Hence S2.
- `QMetaObject_InvokeMethod*` are the string-member overloads only
  (`src/libqobjectdefs.hpp:118–134`). `QCoreApplication::postEvent`: "This function is
  thread-safe", "returns immediately" (<https://doc.qt.io/qt-6/qcoreapplication.html>).
- `kjobwidgets/src/kuiserverv2jobtracker.cpp:139, 226, 301` read `destUrl`,
  `desktopFileName`, `immediateProgressReporting` as dynamic properties; Ark sets
  `destUrl` at `kerfuffle/jobs.cpp:545` and `app/batchextract.cpp:225`; Ark's extraction
  dialog embeds a `KFileWidget` in `Saving` mode (`kerfuffle/extractiondialog.cpp:47–55`);
  the 124-header count reproduces.
- Kirigami issue 81 through the GitLab API today
  (<https://invent.kde.org/frameworks/kirigami/-/issues/81>, updated 2026-12-04):
  customizable toolbars, dockable panels, standard file view, recent files unticked.
- cxx-qt README: "limited²", "do not provide Rust bindings for QWidgets APIs"
  (<https://github.com/KDAB/cxx-qt/blob/main/README.md>).
- HIG sentences: from the research's copies fetched today (`kde_app_design.md`,
  `layout_and_nav.md`), not re-fetched by me.

**Corrections to the briefs.**

- *Against*, §3: binding the `.hpp` layer "so bindgen yields distinct Rust types" is true
  of objects and silent about callbacks: every one is an untyped `intptr_t`. D2.6 exists
  because of this.
- *Against*, §4: the coverage statement ("apart from `KDBusService`") missed
  `QItemSelection`'s ranges, which is on the interactive path of a very large list.
- *Against*, §3 and §5: "Every KDE idiom rule lives here" (in the realiser) and
  `KdeExtractDialogIdiom` contradict 0001 D4.4, which landed as the brief was filed. Those
  rules belong in `diogenes-idiom-kde` and reach the realiser as `KdePlan` nouns. The
  argument survives the move: the *executor* of those nouns is still Rust or C++.
- *Against*, §4: its spike casts `KXmlGuiWindow*` to `QMainWindow*`/`QWidget*` by pointer
  cast. That is sound only along first, non-virtual bases; the brief does not say so.
  `KXmlGuiWindow` also has a virtual `KXMLGUIClient` base. D3.2 exists because of this.
- *For*, §7.3: "remapping persistent indexes after a sort becomes a loop across FFI
  instead of one `locate_many`" is true and worth about 12 % at 5 × 10⁵ indexes; the rest
  is Qt. "Zig as the only supported build" is upstream's wording, but the `cc` build
  works. "`void*` everywhere" describes the C layer, not the `.hpp` layer.
- *For*, §3.1 and §3.2: `rc.rs` in the realiser crate and "`version` … declared in the
  central definition" contradict 0001 D6.1 and D6.4 (emitter in `diogenes-idiom-kde`;
  version only in the checked-in file).
- *For*, §3.3: "contains no … layout decision" is not true of its own spike
  (`dio_kde_window_set_tree`). A spike is allowed shortcuts; it is still the evidence.

## What the losing side got right

1. **The table of what KXmlGui gives for free** (§2) is the best statement in either brief
   of why this platform's idiom is a framework's input format. It is why D1 is not in
   dispute.
2. **Unsafe FFI over a raw binding is ours to get right and nobody upstream tests it.**
   The generated ABI makes this worse in three specific ways the *for* brief anticipated or
   this record found: untyped callbacks, pointer casts across bases, positional overload
   names. D2.6 and D3 are the price. If they prove insufficient, this is the first thing
   to revisit.
3. **"Writing the missing `qt_widgets` crate for the subset we use" is real work.** The
   toolkit crate is that crate. Its size is a "Revisit if" trigger.
4. **A hand-shaped crossing is faster and tidier**: 1.4× on open, user-data pointers
   instead of an address-keyed table, role filtering before the crossing (the generated
   model is asked for every role of every visible cell: 352 `data` calls for one paint of
   about two dozen rows). D4 keeps the door open, with a measurement.
5. **Upstream risk**: one maintainer, an "unsupported" non-Zig build, frequent breaking
   revisions. Pinning contains it; it does not remove the day we need a class or a Qt
   version the pin lacks.
6. **Build weight**: 5 s to rebuild the *for* shim against 26 s for 17 generated units,
   and minutes for a hundred. D2.7's per-unit stamps mitigate; they do not equalise.
7. **Its ABI, organised by 0003/0008's crossings rather than by Qt's class list** (§3.2),
   is the right design for any class that has to be written by hand, and is the named
   fallback (see "Revisit if").
8. **The gallery, own-collection actions, one bus name, stock dialogs, the `.rc` as an
   installed file**: all adopted.

## Consequences for other areas

- **0001 / `KdePlan` (`diogenes-plan::kde`, `diogenes-idiom-kde`).** The plan must carry,
  resolved: each action's collection name and whether it is a `KStandardAction` (which
  one) or custom (icon name, default shortcut); `setupGUI` options (the standard rule
  cites Ark: `ToolBar | Keys | Save`); for each prompt and part, the KDE class that
  realises it and its composition (the Extract dialog as "`KFileWidget` in saving mode
  beside option rows" is a plan noun, not realiser judgement); 0002's "group as its own
  titled top-level menu". The `.rc` emitter must not place actions that
  `ui_standards.rc` already places. The introspection XML for D5.5 is an emitted artifact.
- **0002.** Settings need, per setting, what a `KConfigSkeleton` item needs (group, key,
  type, default), since `kconfig_compiler` is not available. No `.ui` forms: every dialog
  is built from plan data.
- **0003.** D5.3 is the KDE waker. Selection ranges come from S2. `Permuted` with many
  persistent indexes costs about 0.8 µs each inside Qt regardless of binding; Deferred 4
  of 0003 should be run with a real fragmented `QItemSelectionModel` selection, and its
  remedy (clear, permute, re-apply) is likely to be needed.
- **0007.** `kde-kio-archive` links the `-sys` crate with the `core` feature only.
- **0008.** D5.4. The `destUrl` property requires that a job's destination be available
  to the realiser as a URL when the job is attached.
- **Motion 09.** The KDE build needs a C++17 compiler and the Qt/KF6 development files,
  and nothing else from Qt's toolchain. New xtask subcommands: `kde-vendor`,
  `kde-bindings`, `kde-check` (supplement line count, no string literals,
  `SUPPLEMENT.md` coverage, toolkit dependency rule), `stage kde`. The Nix dev shell
  writes the D6 manifest. Cross-compiling the KDE frontend is: a cross C++ compiler, a
  sysroot described by a manifest, checked-in bindings; whether to go further and ship
  the C++ as one prebuilt `.so` per architecture (`kde.md` §6.3) is Motion 09's. Install
  layout (`.rc`, `.desktop`, metainfo, icons, `.mo`) is reproduced by xtask, since ECM is
  not used.
- **Research.** This record was not permitted to write elsewhere. For
  `docs/research/kde.md`: §8's first unknown is settled (yes; 26 s for 17 units); §3.5
  should gain the `.hpp` layer's shape (typed objects, untyped `intptr_t` callbacks), the
  `QItemSelection` gap, the pointer-cast hazard and the measurements above; §3.7 the model
  and permute numbers. `docs/research/linux-dev-environment.md` still does not exist; the
  D6 probe order should be re-examined when it does.

## Deferred / open

1. **Typed callbacks, mechanically.** Experiment: have `xtask kde-bindings` parse the
   `.hxx` `using` aliases and the `.cpp` `reinterpret_cast`s and *emit*
   `callback_signatures.rs`. Until then: written by hand, verified by the verbatim-text
   check of D2.6.
2. **What Plasma receives for a job.** Experiment (sandbox): a test double claiming
   `org.kde.kuiserver` / `JobViewServerV2` on the session bus, asserting the hints and
   updates a `KdeJobView` produces, including `destUrl`, and whether an inhibition request
   is made. Then once in a real Plasma 6.8 session by the owner. Until then D5.4 as
   written.
3. **D-Bus marshalling through the generated ABI** (`a{sv}`, `as`, object paths, delayed
   replies via `QDBusMessage`). Experiment: the gallery serves and calls an interface with
   each. If it cannot be done soundly: a supplement entry projecting `QDBusArgument`
   streaming. Until then the designed interface uses only `s`, `as`, `u`, `b`, `o`.
4. **Teardown.** Experiment: gallery run that opens and closes two windows and quits,
   with the generated units and supplement built under AddressSanitizer. Until then:
   `KdeQtParented` everywhere a Qt parent exists, and the process exits through
   `QCoreApplication::quit`, never by dropping the application first.
5. **Which overrides are honoured.** D3.6's list grows only by gallery tests.
6. **The version floor.** Experiment: compile the vendored subset in containers of the
   distributions the owner cares about (at least current Fedora KDE and KDE neon). Until
   then the floor is Qt 6.12 / KF 6.33.
7. **CMake discovery on a Nix-assembled prefix** failed for both advocates and was not
   diagnosed. Until it is, the Nix shell uses the manifest probe.
8. **A real Plasma session and a nested-KWin screenshot** remain unverified (`kde.md`
   §6.1); verification here is Xvfb.

## Revisit if

- The supplement reaches 300 lines, or a second shaped entry point is proposed: re-argue
  hand-written against generated for *that class*, starting from the *for* brief's §3.2.
- A D5.2 budget is missed on the real snapshot with a profile putting more than half the
  time in the crossing: admit the shaped item model (the *for* brief's
  `DioKdeItemModelVTable`) under D4.
- More than two memory-safety defects are traced to the generated ABI's conventions
  (ownership of returned objects, casts, callback signatures) after D2.6 and D3 are in
  place: the *for* side's "nobody upstream tests them" was right; move the affected
  classes to hand-written entries or to our own run of `cmd/genbindings`.
- The pinned revision does not compile against a Qt/KF release the project must support,
  or upstream has been silent for twelve months when a pin move is needed: evaluate
  running the generator ourselves (research Option B′) before anything else.
- `diogenes-kde-toolkit` passes 6,000 lines or `wrappers.toml` passes 150 units: the
  "private Qt binding" cost has arrived; compare honestly with a 2,500-line shim.
- A clean build of the `-sys` crate exceeds five minutes on four cores.
- Dolphin or Ark ports to QtQuick, or Kirigami issue 81's toolbar and recent-files boxes
  are ticked: reopen D1.
- KDE or Qt ships maintained Rust bindings that cover KXmlGui and QtWidgets: reopen D2.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. Each item says what changed and names the ruling
and section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **D2.3, the binary crate is respelled.** `crates/diogenes-kde/` ("binary: composition
   root") is `archiver-kde`, in `apps/archiver/kde/`. Its Cargo bin target is named
   `archiver-kde` and `xtask stage` installs it as `bin/diogenes` (0009 D4.1–D4.2). The
   other four names in D2.3 (`diogenes-kde-qt6c-sys`, `diogenes-kde-toolkit`,
   `diogenes-realise-kde`, `diogenes-kde-gallery`) are final and stay under `crates/`.
2. **D1.3, the staging path is respelled.** `target/kde-stage/share/kxmlgui5/<component>/`
   is `target/stage/<target>/share/kxmlgui5/<component>/` (0009 D7.1). `cargo xtask stage
   kde`, with a platform where a target is expected, means this host's development target
   for KDE: `kde-nix-<arch>` inside the dev shell, otherwise a synthesised host target;
   the command prints which (0009 D5.2).
3. **D6, discovery when `xtask` drives.** `xtask` writes the `DIOGENES_KDE_SDK` manifest
   from the target description (the Nix shell may also); the probe order is unchanged, and
   a bare `cargo build` still probes, loudly, and is stamped a host build
   (0009 D2, "Consequences", 0004).
4. **D3, two additions to `diogenes-kde-toolkit`.** It must reference `qt_version_tag` on
   its initialisation path (rustc's `--gc-sections` otherwise drops Qt's version
   requirement from the binary), and at start-up it must compare the Qt and KF versions it
   was built against (from `BuildProvenance`) with the running ones and report a mismatch
   in words before any other Qt call (0009 "Consequences", 0004; 0009 "What was checked").
5. **D6 and Deferred 6, the floor.** The experiment must include `org.kde.Sdk//6.11`
   (Qt 6.11, KF 6.33): the provisional floor of Qt 6.12 excludes every KDE runtime on
   Flathub today. Under 0009 D5.3 the floor of a Linux platform is the `[runtime]` of its
   `-flatpak` target, "subject to 0004 Deferred 6"; until 0009 Deferred 2 has run, this
   record's provisional floor (Qt 6.12, KF 6.33) stands and the `kde-flatpak-x86_64`
   target is `Claimed`.
6. **"Consequences", Motion 09: a prebuilt `.so` per architecture.** No (0009 D12.3).
7. **D2.8, who enables `core` alone.** The worker `diogenes-job` has exactly one Cargo
   feature, `kde-kio-archive`; it pulls in `diogenes-backend-kde-kio-archive`, which links
   this `-sys` crate with `core` only. One Cargo invocation per product binary keeps `gui`
   out of the worker, and the linked closure is checked on the artefact
   (0009 D4.3, D7.2, D7.4).
8. **The new `xtask` subcommands** (`kde-vendor --check`, `kde-bindings --check`,
   `kde-check`) are part of `cargo xtask check` (0009 D8).
9. **D5.4 refines 0008 §6** (the sleep inhibitor on KDE); recorded in 0008's amendments.
   **D5.3 replaces a sentence of 0003**; recorded in 0003's amendments.

### Notes from later evidence (not rulings)

- **D7 and Deferred 8, the headless rig.** `docs/research/linux-dev-environment.md` now
  exists. The session `xtask verify` drives (0009 D1.4) is `tools/headless-run --desktop
  kde`: sway's headless backend with KWin 6.6 nested in it, so a KDE window gets a real
  Breeze decoration, with AT-SPI and D-Bus dumps. That supersedes "Xvfb +
  `QT_QPA_PLATFORM=xcb`" as the default and settles the nested-KWin half of Deferred 8
  (with an older KWin; the cause of the earlier failure is corrected in `kde.md` §6.1).
  A real Plasma session remains unverified.
- **D6, "the probe order should be re-examined when it does [exist]".** Re-examined:
  §7 of that file found pkg-config insufficient for KF6 (four `KF6*.pc` files; none for
  KXmlGui or KIO) and CMake's own resolution reliable under Nix. Nothing contradicts D6's
  order: the manifest probe is first, and the `PkgConfigAndLayout` probe already finds
  KF6 by directory layout, not by pkg-config. No change.

### Provisional, pending a ruling

- **C8.** D5.4's `KdeJobView` forwards `JobCommand`s. It does so by dispatching an intent,
  not by holding a `JobHandle`.
- **G7.** D7's gallery has "its own `AppDefinition` and `KdePlan`"; `xtask plan` is
  app-specific (0001 D7, 0009 D4), so who resolves the gallery's plan is not ruled.
- **C5.** The gallery's one job view is the test of whether job vocabulary must be split
  from archive vocabulary (0009 "Consequences", 0003).

### Owed to research

`docs/research/kde.md` §8, §3.5 and §3.7 have not yet been given this record's findings;
nor the `qt_version_tag` finding and Flathub runtime counts from 0009.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

10. **D5.4, "`doKill`/`doSuspend`/`doResume` forward `JobCommand`s".** They dispatch
    `Intent::JobControlRequested` and forward no `JobCommand` (0012 C8, "Consequences").
    What `doKill` returns is 0012 Deferred 3; until settled, true. This settles **C8**.
11. **D7, the gallery.** Its edges are the store, its KDE crates, and, allow-listed,
    `diogenes-job-model` and `diogenes-job-proto`; it has none to `diogenes-archive-model`.
    0012 C5.5 lists the states, controls, prompts and ends its job view must be driven
    through. If that needs an archive type, the remedy is 0012 Deferred 1, not the edge. The
    split this test was to decide is made already; the test now guards it. This settles
    **C5**.
12. **D7, the gallery's behaviour.** It writes its own `impl StoreApplication`, the second
    implementor, and does not reuse `RecordingApplication` (0011 D7.4, "Consequences",
    0004 D7).

### 2026-12-25: by 0018

Appended after 0018 (gaps in the plan types) was decided. Numbering continues.

13. **"Consequences", `setupGUI` options.** `ToolBar | Keys | Save | Create`, not Ark's three.
    Without `Create` the file name is ignored and the window has no menu bar, toolbar or About;
    Ark can leave it out because it is a `KParts::MainWindow` (0018 item 2).
14. **D1.3, D1.4.** `KAboutData` must be told the app's own bug address, or the Help menu
    offers to report bugs to KDE and to donate to it (0018, "What was checked").
15. **D5.5, "KXmlGui's free `…/MainWindow_1/actions/<name>` objects".** Only actions whose name
    has no `-` have one, so none that is named by its wire id. `org.kde.KMainWindow.actions` and
    `activateAction` reach all of them (0018, "What was checked").

### 2026-12-25: by the independent review of M1.M

What the binding, now built, establishes. Each was run that day on Qt 6.12.1 and KF 6.33.0;
how is in `docs/research/kde-binding.md`. Nothing here is a new ruling. Numbering continues.

16. **D2.8, KAboutData belongs to `gui`.** `kaboutdata.h` names `KCrash::defaultCrashHandler` as
    a friend and the generator projects it, so `libkaboutdata.cpp` and `libkcrash.cpp` both
    define `KCrash_DefaultCrashHandler`. Compiled as upstream publishes them, the two do not
    link ("multiple definition"). The unit therefore refers to libKF6Crash, whose own `NEEDED`
    entries include libQt6Gui. The copy is renamed by the preprocessor (`duplicates` in
    `wrappers.toml`), so no vendored file is edited. A program built with `core` alone has no
    GUI library in its `ldd` closure, nor has the archive linked whole.
17. **D6 and Deferred 7: settled.** CMake discovery works in the dev shell, and all four probes
    have been seen to succeed and to fail. The Nix shell needs no manifest; one saves about 8 s.
18. **D2.6 and Deferred 1: settled, yes.** `callback_signatures.rs` is generated from the casts in
    the vendored `.cpp` and the aliases in the `.hxx`. `bindings.rs` declares no registration at
    all, so an untyped one does not exist in Rust. `kde-bindings --check` was seen to fail on an
    exchanged pair of parameters.
19. **D3.2, the cast table is checked in every build.** Each use of a Qt-owned object asks it for
    its class with `qt_metacast` and compares addresses; that covers the single-base rows, which
    upstream's INHERITANCE.md does not list, for every class whose objects are ever used.
20. **D3.4 is enforced at run time, not by types.** A model's source may not use the toolkit, a
    model may not be changed inside a change, and a change must be what was announced. Breaking
    one ends the process with a sentence.
21. **D5.2, the budgets are met on computed rows**: 82–95 ms of 250, and 12.7 ms of 16 for the
    slowest of 200 scrolls. On the real snapshot they are M1.O's to measure.
22. **Deferred 4, in part.** Windows opened, closed and quit under AddressSanitizer and valgrind
    show no fault and no leak that grows. The gallery's own run remains.

### 2026-12-25: by 0019 D14 and the experiment it asked for

Numbering continues. How it was run is in `docs/research/platform-floors.md`, "Result".

23. **D6, Deferred 6 and amendment 5: the floor is Qt 6.11, KF 6.33**, the pair of the KDE
    runtime on Flathub. It replaces the provisional Qt 6.12. Evidence: the vendored units, the
    supplement, the toolkit, the realiser and the app build against Qt 6.11.3 with KF 6.26.0
    untouched, their tests pass and the app shows an archive; the units also compile against
    the headers of Qt 6.11.3 with KF 6.33.0; a binary so built needs no symbol version above
    `Qt_6.11` and runs on Qt 6.12.1 with KF 6.33.0 as well. The checked-in declarations serve both. The build script
    warns below Qt 6.11 and KF 6.26, the oldest it has been seen to compile against.
24. **What is not shown.** Nothing was built in `org.kde.Sdk//6.11` itself, nor linked with
    KF 6.33 on Qt 6.11; 0009 Deferred 2 is therefore answered by its "cheaper first signal"
    only, and M9.E builds the real thing. No Fedora or KDE neon container was tried.
25. **A deliverable for the floor is built against the floor.** The default dev shell stays on
    Qt 6.12, and what it builds demands `Qt_6.12`. `nix develop .#kde-floor` has Qt 6.11, and a
    wrapper added to `wrappers.toml` must compile there too; a CI job checks it.

### 2026-12-25: by the review of the first window

26. **D4, the supplement has S4**, `dio_kde_flat_item_model_new`: a model whose `parent()` is C++'s
    answer for a table. It is the first *shaped* function, admitted on a measurement. `QItemSelectionRange`
    asks for a cell's parent once for each selected range, so with 10,000 ranges a repaint takes 66 ms
    through the generated ABI and 13 ms with this (in proportion to 272,000 measured). 122 of 300 lines are used.
27. **"Consequences", the sort with a large selection:** see 0003, amendment 45. Up to some 8,000
    selected ranges a far scroll keeps to D5.2's 16 ms, and beyond it does not; that is Qt's own loop.
28. **D1.4 and D5.5, "one bus name for the app"** is the app's id. `KDBusService` ends its name with
    `applicationName`, which `KAboutData` sets to the component; the toolkit has it be the id's last label
    while the service is made. The component goes on naming the settings file, the `.rc`'s
    directory and the windows' object paths, in lower case.
29. **D3, two more rules are kept at run time:** no event loop may be begun in a callback, and a widget may not be
    put into what is inside it. Breaking one is a panic.

### 2026-12-26: by M2.N

30. **D2.3 and "Revisit if".** Tabs, message dialogs and KDE's keys for tabs took nine more generated units, 57 of the 150 now, and
    no line of the supplement. The toolkit has 4,900 of its 6,000 lines. M2.M and M3.H each need more of it, so that limit will be met.

### 2026-12-26: by M2.M

Appended by the package that built KDE's job surface and dialogs. Each fills a gap.

31. **"Revisit if", the toolkit's size.** It has 5,631 of its 6,000 lines (`wc -l crates/diogenes-kde-toolkit/src/*.rs`), of which this package added some 770. What it wraps now: `KJob`, KIO's tracker, the
    three dialogs of a job, a button with a menu, and one way in which every dialog finishes. M3.H (settings, `KFileWidget` with options) cannot fit in the 370 that are left, so the trigger will be
    met there and should be argued before it, not after.
32. **D2.3.** 11 more generated units, 68 now. **D4, the supplement has S5**, `dio_kde_job_describe`: `KJob::description` is a signal whose arguments are `QPair`s, which the
    generator leaves out. 132 of 300 lines by `kde-check`'s count.
33. **Deferred 2: settled, but for a real Plasma.** What is received, `destUrl` included, is in `docs/research/kde.md`, "What Plasma receives for a job". KIO's tracker does ask for the computer to
    stay awake, so D5.4's "no second inhibitor" stands.

### 2026-12-26: by the package that built the realisers' half of 0028

34. **"Revisit if", the toolkit's size.** 5,652 of its 6,000 lines now, by the same count as amendment 31: two more results of KIO's rename dialog, the name that was typed in it, and that a notice says when it was read.
    No new generated unit, and nothing in the supplement. What amendment 31 says of M3.H stands.

### 2026-12-26: by the package that shows refusals (0030 section 4)

35. **"Revisit if", the toolkit's size.** 5,660 of its 6,000 lines now, by the same count: the box that tells something can have a list (`KMessageDialog::setListWidgetItems`). No new generated unit, and nothing in the
    supplement. What amendment 31 says of M3.H stands.

### 2026-12-26: by 0041

36. **D4, the supplement has S6**, `dio_kde_archive_scheme`: libqt6c has no `KProtocolManager`. 137 of 300 lines by `kde-check`'s count; `KF6KIOCore` is linked for it, which the units had already.

### 2026-12-26: by 0038

Appended after 0038 (the size of the KDE binding) was decided. None of it is built: roadmap M3.S.

37. **"Revisit if", "passes 6,000 lines or `wrappers.toml` passes 150 units",** is replaced. The 6,000 lines are withdrawn, and amendments 30, 31, 34 and 35 on them are history. In their place: "`wrappers.toml` passes 150 units. `kde-check` fails
    there. Compare for the class that passed it, and record the result with a new number or a new route." And: "The generated ABI has no sound way to do what a class needs: every function that would do it is refused by `0038` item 3 and no true
    reason can be written for an exception. Compare for that class." Everything else in that list stays (0038 item 1).
38. **D3 gains rule 8:** the toolkit may not name a generated function that takes a `libqt_string`, `libqt_list` or `libqt_map` without `const`, unless `wrappers.toml` says under `not_kept` why that is sound (0038 item 3).
39. **"More than two memory-safety defects"** is counted in `docs/research/kde-binding.md`, "Faults of the generated ABI's conventions". Only those that reached `main` count: none so far (0038 item 4).

### 2026-12-26: by M3.S

40. **Amendments 37 to 39 are built.** `kde-check` fails above 150 units and for a function of rule 8 without a reason, and prints: 376 crossings, 68 units, 3,494 lines of code, 1,593 of comments, 283 `unsafe` blocks.
    No row of `not_kept` was needed. The count of amendment 39 was checked against the history: 0, with six faults of another kind beside it (`docs/research/kde-binding.md`).

### 2026-12-26: by 0045

41. **D5.6, "stored … through a `KConfigSkeleton`".** The storage uses `KConfigGroup`, on a thread of its own, because a skeleton does not write what equals the clamped value that it loaded. The dialog is a `KConfigDialog` over a skeleton all the same, one that is in memory
    (0045 sections 4 and 5). Not built: M3.H.

### 2026-12-27: by M3.I, the gallery

42. **D7, "its own `AppDefinition` and `KdePlan`": who resolves it (G7).** The gallery's build script does, by `resolve_kde` with the standard rules and no override, and writes the plan as a `static` into `OUT_DIR`, with the `.rc` beside it as an installed app has it. Fills a gap; 0001 D3
    is about the app that people ship. A plan is checked in there so that what a change does to a product is reviewed, and a build script then only verifies it. Nobody ships the gallery or reviews its menus, and it is to show what the rules make of a definition *today*: checked in, every change of a rule for KDE would want
    `--write` for it as well, and say nothing that the archiver's diff has not said. The rest of 0001 holds: it is resolved before the program is compiled, the program has no edge to an idiom crate, and a plan with a diagnostic or without a conformance property does not build.

### 2026-12-27: by the second reading of M3

Appended because 0038 item 2 wants the figures here from every package that adds a unit, and M3.H's were only in 0038 (its amendments 7 to 9), two of them nowhere.

43. **The figures after M3.H,** as `kde-check` printed them in CI at `5713150`: 514 functions of the C interface, 96 generated units (a comparison is due above 150), 4,627 lines of code, 1,945 of comments, 386 `unsafe` blocks. The supplement has 177 of its 300 lines.
    At `ece0cca`, after the follow-up to M3.H and the gallery: 521, 96, 4,826, 2,015 and 402; the supplement is the same.

### 2026-12-27: by M3.AA

44. **D1.5 names `KIO::OpenUrlJob`, and it is in the binding now,** with KDE's default delegate for a job of KIO's; `libqdesktopservices` is out. After M3.Y's three units and these, `kde-check` prints 544 functions, 101 units, 4,984 lines of code, 2,072 of comments and 417 `unsafe` blocks. The supplement is unchanged, 177 of 300 lines.

### 2026-12-27: by M3.Y

45. **Three units more, for 0056 section 3:** `KActionMenu`, `KActionCategory` and `QActionGroup`; of `QHeaderView`, which was there, `moveSection`, `visualIndex`, `logicalIndex` and `sectionMoved`. The figures of 0038 item 2, as `kde-check` printed them at `abbdbb8`, before those of amendment 44: 536 functions of the C interface, 99 generated units (a comparison is due above 150), 4,931 lines of code, 2,057 of comments, 415 `unsafe` blocks. The supplement is the same.

### 2026-12-27: by M3.AC

46. **D1.5, three things of the plan that the realiser did not read** (`docs/research/m3-rules-and-seams-read.md` W6, R13). `KdeMessageBoxPlan::dangerous` decides now which button Return presses, and the kind is the picture and the sound; `KdeSettingsPlan::face` is given to `KPageDialog`; `KdePartRealisation::InfoPanel` has no `host` any more, since nobody could make a
    splitter of it. `cargo xtask plan --check` fails for a field that no realiser reads (`xtask/src/plan/fields_read.rs`, which says what it cannot see).

### 2026-12-31: by M3.AE

47. **For the mends that the review of M3 asked for:** `KAcceleratorManager::setNoAccel`, `QTabWidget::setElideMode`, `KActionMenu::setPopupMode`, `QWidget::setTabOrder`, `focusWidget` and `hasFocus`, the signal `QAbstractSlider::rangeChanged`, and the enum of `QToolButton`'s ways to open a menu; all of units that were there. One unit is new, `QGridLayout`: a `QFormLayout` loses lines of a value (`docs/research/kde.md`, "What Dolphin and Ark do at the edges"). `kde-check` prints 562 functions of the C interface, 102 generated units (a comparison is due above 150), 5,226 lines of code, 2,159 of comments, 430 `unsafe` blocks. The supplement is the same, 177 lines of 300.

### 2027-01-01: by M3.AS

48. **Seven units more, for 0075 section 3:** `QTextEdit`, `QTextDocument`, `QAbstractTextDocumentLayout`, `QTextCursor` and `QMimeData`, and for one enum each `QTextOption` and `QSizePolicy`. `kde-check` prints 668 functions of the C interface, where it printed 639, 113 generated units, where there were 106 (a comparison is due above 150), 5,879 lines of code (5,752), 2,390 of comments (2,351) and 485 `unsafe` blocks (477). The supplement is the same, 177 lines of 300.
    *2027-01-01 (third reading):* units 103 to 106 were recorded here by nobody, though `0038` item 2 wants it. 102 is the last figure above, in no. 47. `libqfontmetrics` and `libqstyle` came for `0062` (its amendment 14), `libqevent` for `0072` (its amendment 6), and `libqstyleoption` for `0074` (its amendment 1).
