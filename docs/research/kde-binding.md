# The KDE binding: what building it taught

As of 2026-12-25. Qt 6.12.1, KDE Frameworks 6.33.0, GCC 16.2, KWin 6.6.6 (the
Nix dev shell of `linux-dev-environment.md`), Rust 1.97.0, libqt6c at
`08f963ecdfe31729283c4bb1b340212706f5fac3`, 4 cores. Written by roadmap
package M1.M. "Run" means run on that day in that shell; "read" means read in
the source named, at the version named. What was decided is in
`docs/decisions/0004-kde-frontend.md`; this file is what its engineer found.

## An empty `KXmlGuiWindow`

`docs/milestones/m1/kde-empty-window.png` is
`crates/diogenes-kde-toolkit/examples/kde-empty-window.rs` under
`tools/headless-run --desktop kde`, with the accessibility and D-Bus dumps
beside it. All of it is KDE's own; the program names no menu and has no `.rc`
file. Run and seen:

- A Breeze window, 800×500, under KWin's title bar: the title centred, three
  buttons at the right, and at the left the generic Wayland icon, because no
  `.desktop` file of that name is installed.
- A menu bar with Settings (Show Statusbar, Configure Language…, Configure
  Keyboard Shortcuts…, Configure Toolbars…) and Help (Handbook, What's This?,
  Find Action…, Report Bug…, About Empty Window, About KDE), then an
  empty central area and an empty status bar.
- On the bus as `org.example.kde-empty-window`, with
  `/kde_empty_window/MainWindow_1`; hyphens in the component name become
  underscores in the object path. `org.kde.KMainWindow.actions` lists ten
  actions that nobody registered: `open_kcommand_bar`,
  `options_configure_keybinding`, `options_show_statusbar`,
  `options_configure_toolbars`, `help_contents`, `help_whats_this`,
  `help_report_bug`, `switch_application_language`, `help_about_app`,
  `help_about_kde`. An eleventh, `help_donate`, appears while the bug address
  is KDE's own. **A comparison of that list with a plan has
  to allow for them.**
- A second start opened no window and ended with status 0, and the first
  printed its arguments and working directory (`KDBusService::Unique`, S1).
  `org.qtproject.Qt.QWidget.close` over D-Bus closed the window and the
  process ended with status 0.

## Actions and rows

`docs/milestones/m1/kde-window-with-rows.png` is the toolkit's second example:
three standard actions, a `QTreeView` over 100,000 rows answered by Rust, one
row selected, no `.rc` file. Run and seen: `KStandardAction` alone put Open
and Quit under File, Select All under Edit, and an Open button on a toolbar,
all from `ui_standards.rc`; rows with themed icons, right-aligned sizes, and
Breeze's rounded selection.

`cargo test -p diogenes-kde-toolkit` tries the toolkit's promises on the real
Qt, on the `offscreen` platform. Run: under valgrind 3.27.1 the same test
program reports 0 errors (a window closed with its actions and widgets, a
model dropped before its view, sorts, insertions and removals under a
selection, 1,000 wakes from four threads). Leaks and AddressSanitizer: see
"What an independent review found".

A window's collection holds `open_kcommand_bar` from birth, before `setupGUI`.

## What an independent review found

As of 2026-12-25, same versions; everything here was run.

**Three ways to corrupt memory from safe Rust**, all fixed. Each is a hazard
in `tests/hazards_of_safe_code.rs`, which does it in a process of its own.

1. *Deleting an object inside its own callback.* Removing a selected row runs
   the selection callback; if that dropped the view, or `data()` dropped the
   model, the process died of SIGSEGV on return into Qt. A `KdeQtOwned`
   QObject dropped while any callback runs now goes through `deleteLater`.
2. *Untrue or unfinished changes of a model.* Qt keeps persistent indexes in a
   hash by row, column and id. A row moved without telling the model can have
   two; `changePersistentIndexList` then maps both to one key, one entry is
   lost, and that index still points at the model after it is deleted
   (valgrind: invalid read of 8 in `~QPersistentModelIndex`, freed by
   `QAbstractItemModel_Delete`). Every persistent index is now compared with
   the source around each change. A `switch` that panicked left
   `beginInsertRows` without its end; a selection callback could start a
   change inside a change.
3. *A source that uses the toolkit.* `QTreeView::drawTree` loops over a vector
   that `setModel` clears. A read out of bounds was not seen, only the call
   being let through; the toolkit now refuses to be used from a source.

**A replaced action is not deleted.** `KActionCollection::addAction` under a
name in use takes the old action out and leaves it alive as a child.

**`destroyed` comes early for widgets.** `~QWidget` emits it before deleting
the children, so a handler's `Drop` that runs during a window's destruction
already finds the window gone. No code reaching a half-destroyed object could
be written against the safe API; the handle's class check at each use is a
precaution.

**`openRequested` works**: `org.freedesktop.Application.Open` over `gdbus`
delivered three URLs, percent-encoded and one empty, and an empty list.

**AddressSanitizer** (0004 Deferred 4; the C++ units, the supplement and the
allocator, not Qt's libraries): both test programs and `kde-rows-at-scale`
(200,000 rows, 20 windows) report no error. LeakSanitizer reports 320 bytes,
fontconfig's own (`FcPatternObjectInsertElt`). **valgrind** sees no invalid
access in any hazard. Its definite leaks are 5 blocks, the same after 5
windows and after 25: fontconfig, `QFontCache`, `QFreetypeFace` and two of
`KSharedConfig`'s, all caches that `~QApplication` or the thread's end would
clear. Resident memory after 50 windows of 10⁶ rows is what it was after 10
(75 MB).

To repeat the first: `CXXFLAGS=-fsanitize=address`,
`RUSTFLAGS="-Clink-arg=-fsanitize=address -Clink-arg=-lasan"`, an explicit
`--target` so that build scripts are spared, and `libasan.so` in `LD_PRELOAD`
of the program alone. For the second, valgrind with `--trace-children=yes`.

## The two budgets of 0004 D5.2

`cargo run --release -p diogenes-kde-toolkit --example kde-rows-at-scale`:
10⁶ computed flat rows, four columns, icons, a window of 1000×700, Breeze.
Three runs on `offscreen`, one under `tools/headless-run --desktop kde`; 4
cores that other work shared.

| | budget | offscreen | KWin |
|---|---|---|---|
| shown and first painted | 250 ms | 82–95 ms | 86 ms |
| one far scroll and its repaint, median of 200 | 16 ms | 5.5–5.6 ms | 4.6 ms |
| the slowest of the 200 | 16 ms | 11.5–12.7 ms | 9.3 ms |

Both are met. Under callgrind the model's `data()` is 0.6 % of all
instructions and `QTreeView::paintEvent` 69 %, so the crossing is not what
painting costs. These are computed rows; the ruling's budgets are for the real
snapshot, which M1.O measures. A view asks for the first row's texts to
measure them before it paints anything; a stopwatch that stops at the first
`data()` reads far too low.

Not budgeted, and worth knowing: `selectAll()` on 10⁶ rows takes 280–650 ms,
almost all of it Qt walking them one by one, and 29 ms on 10⁵; a sort takes
210–230 ms with all selected and 115–120 ms with 2,000 separate rows.

## Size and time

| | units | lines of `.cpp`, `.hpp`, `.hxx` | `cargo build` of the `-sys` crate from nothing, debug |
|---|---|---|---|
| for the empty window | 11 | 15,462 | 34 s |
| with actions, model and view | 22 | 36,734 | 45 s |
| of those, `core` | 9 | | 23 s |
| with the shell of M1.N: menus, pages, dialogs | 47 | | 44 s for the 17 units added last |
| with tabs, message dialogs and standard keys (2026-12-26) | 55 | | 67 s for all of it, the C++ side by side |

Each time includes compiling the build script's own dependencies and about
8 s of CMake. With the 22 units, the vendored directory is 3.0 MB. Adding a
unit compiles that unit only.

Run: each archive, linked whole with `-Wl,-z,defs` against exactly the
libraries `wrappers.toml` names for the feature, has no undefined and no
doubly defined symbol, and `ldd` on the `core` one finds no QtGui and no
QtWidgets.

## Traps

1. **`setupGUI` ignores its file name without `Create`.** Read:
   `KXmlGuiWindow::setupGUI` (kxmlgui `6fd10a5a`, `src/kxmlguiwindow.cpp`,
   lines 329–366) uses `xmlfile` in one place, `if (options & Create)
   createGUI(xmlfile);`. 0004 "Consequences" gives the options as Ark's
   `ToolBar | Keys | Save`. Ark may leave `Create` out because it calls
   `setXMLFile` before and `createGUI(m_part)` after (`app/mainwindow.cpp`,
   211–219), for its KPart. A window with no part, which 0004 D1.2 rules,
   needs `ToolBar | Keys | Save | Create`; otherwise it has no menus at all,
   and nothing is printed. 0018 has since ruled so (0004, amendment 13).

2. **Two vendored units define one symbol.** `kaboutdata.h` names
   `KCrash::defaultCrashHandler` as a friend, and the generator projects it:
   `libkaboutdata.cpp` and `libkcrash.cpp` both define
   `KCrash_DefaultCrashHandler`. Neither advocate nor the judge of 0004
   compiled the two together. It also makes the KAboutData unit refer to
   libKF6Crash, which links QtGui, so that unit cannot be `core`.
   `wrappers.toml` has a key for it, `duplicates`: the unit's copy is renamed
   by the preprocessor, and the vendored file stays unedited.

3. **`KAboutData` invents `org.kde.<component>` as the `.desktop` file's
   name**, and `setOrganizationDomain` does not change it. Run: with the
   domain `example.org` the portal was asked for `org.kde.kde-empty-window`.
   `setDesktopFileName` has to be called too; `KdeApplicationIdentity` makes
   the name a field one cannot leave out. The same holds for the bug address
   (0004, amendment 14).

4. **`KMainWindow` sets `Qt::WA_DeleteOnClose`** (read: `kmainwindow.cpp`,
   `KMainWindowPrivate::init`). A window with no parent is nevertheless not
   Rust's to delete.

5. **`KDBusService` ends the process by itself** in two cases (read:
   `kdbusservice.cpp`): when registration fails, unless `NoExitOnFailure` is
   given (the toolkit gives it), and when `Unique` finds a first instance, with
   the status that one replies, whatever is given. The second is what a user
   wants; it does mean that `register_on_bus` may not return.

6. **Handles must not cost anything that stays.** `selectionModel()` is asked
   for at every selection change; a handle that connected `destroyed` each
   time it was made would grow without end. All handles to one object share one
   connection (`lifetime.rs`).

7. **The generated callbacks take over what they are given back.** Read: in
   `libqabstractitemmodel.hxx`, `index` and `data` do `auto value =
   std::move(*returned); delete returned;`. A callback returning a pointer to
   a value must return a new object, never null and never one it keeps.

8. **`qtlibc.h` defines unused static functions**, which `-Wall -Werror`
   rejects in the supplement; its directory is given with `-isystem`. Naming
   `/usr/include` that way instead breaks the C++ library's `#include_next`,
   so the build script leaves that one out.

9. **Nix's compiler wrapper defines `_FORTIFY_SOURCE`**, about which glibc
   warns when nothing is optimised. With `-Werror` that is an error in a debug
   build, so the supplement is always compiled with at least `-O1`.

10. **Nothing is deleted "later" once the event loop has ended.** `~QCoreApplication` would do it,
   and there is none here. What waited then went with the static destructors, and Breeze's
   animations crashed (`kde-first-window.md`). `KdeApplication::run` sends the deferred deletions
   itself, several rounds of them.

11. **`QItemSelectionModel::select` with `Rows` is quadratic in the number of ranges**
   (`kde-collections-at-scale.md`).

12. **`QAction::setMenu` is a template since Qt 6**, and the generator projects none: supplement S3.
   Look for others among what "does not exist" in the generated ABI.

13. **Overrides known to be called** (0004 D3.6), besides those listed there:
   `QTreeView::resizeEvent` and `KXmlGuiWindow::queryClose`, each counted by
   `tests/toolkit_against_qt.rs`.

14. **`cargo xtask kde-bindings` spent its minutes in an unoptimised `regex`.** One to two of them with 47 units, where it took
   seconds with 22: bindgen's allow-list is one set of regular expressions, and past some size the
   `regex` crate falls back to its slow engine (seen in a debugger, in a debug build). With 68 units, on
   2026-12-26 and 4 cores with little else to do: `kde-bindings --check` took 4 min 0 s, and takes 26 s since the
   root `Cargo.toml` has `opt-level = 3` for `regex`, `regex-automata`, `regex-syntax`, `aho-corasick` and
   `memchr` (0038 item 6). On GitHub's runner: 2 min 50 s and 4 min 3 s in the two runs before, 32 s after.

15. **`KMessageBox` asks in an event loop of its own; `KMessageDialog` does not.** No loop may be begun
   in a callback here, and closing a window is one. `KMessageDialog` (KWidgetsAddons, since 5.77) is the
   same box, shown with `open()`. What it lacks is the memory of "Do not ask again"; that is
   `KMessageBox::shouldBeShownTwoActions` and `saveDontShowAgainTwoActions`, which are functions of
   their own. Run: the answer is in `<component>rc` under `[Notification Messages]`. The plugin
   `FrameworkIntegrationPlugin` writes it there; without one KDE keeps it until the process ends (read:
   `kmessagebox.cpp`, v6.33.0).

16. **Escape finishes a `KMessageDialog` twice**: it answers `rejected` with `done(Cancel)`, and then Qt
   says `finished` of the first `done` (read: `kmessagedialog.cpp`; run). The toolkit answers once.

17. **`QTabWidget` shows a page's title with access keys and its tool tip as markup if it looks like any.**
   A file named `a & b.zip` loses its `&`, and one named `<b>` its whole name. The toolkit doubles the
   one and escapes the other.

18. **A page goes from one `QTabWidget` to another as it is** (2026-12-26, Qt 6.12.1; 0021, "Revisit if").
   `removeTab` deletes nothing, and `addTab` elsewhere makes the page a child there. Run, in
   `tests/toolkit_against_qt.rs`: a `QTreeView` of 100,000 rows, scrolled to one far down, with two
   ranges selected and a current row, has all three after it has gone to a second window, after the
   first window was closed, and after going on to a third.

19. **KIO's headers include each other without their folder** (2026-12-26). `kio/renamedialog.h` needs `<include>/KF6/KIOWidgets/kio` on the path as well. The build script adds
   each `kio` folder behind all others, as its files have names that others have too.

20. **KIO looks at a file in a thread of this process, and ending the process does not wait for it** (2026-12-26, KF 6.33.0 and 6.26.0). `KIO::RenameDialog` starts a `stat` of the
   source and of the destination; the worker `file` runs as a thread, and asks `KNetworkMounts`, a static object. If the process ends within some tens of milliseconds of the
   dialog, the thread can use what has been destroyed: SIGSEGV after `main`, in about one of eight runs of a test that quit at once. With 700 ms between them, none of 75. Whoever can answer a
   dialog cannot be so quick, so only the tests wait.

21. **`QCoreApplication::quit` looks the same from inside as over D-Bus, but for one thing.** Qt's own, when the last window has closed or the last
   `QEventLoopLocker` has gone, is a posted `QEvent::Quit`, for which `QEvent::spontaneous()` is false; the slot called over D-Bus sends one for which it is true (Qt 6.12.1 and
   6.11.3; `docs/decisions/0027`, "What was checked"). An event filter on the application tells them apart. The toolkit's own `quit` therefore calls `exit`.

22. **A protected function is projected for each class, and only the one of the class that was constructed works** (2026-12-27). `KPageDialog_ButtonBox` on a `KConfigDialog` ends the process with "stack smashing" or a fatal message: it casts to `VirtualKPageDialog`. `KConfigDialog_ButtonBox` is right. The cast table
   allows the wrong one, since the classes are related; nothing but running it shows it.

23. **`KConfigDialog` takes the height of a page from what is on it as `addPage` is called**, and its scroll area keeps that. Fill the page first. A `QLabel` that breaks its lines has no width of its own in a `QFormLayout` that is aligned to the middle, and becomes a column of words.

24. **KConfig must be done before the process ends** (2026-12-27, KF 6.33.0). A thread that is in `reparseConfiguration` while `exit` runs the destructors of static objects crashes there (seen, SIGSEGV).

25. **`KAcceleratorManager` changes the title of a `QDockWidget`, and Qt then the text of its `toggleViewAction`** (2026-12-27, KF 6.33.0, Qt 6.12.1). So a text that was given to that action is lost once the window is shown; not offscreen, where nothing is. `KAcceleratorManager::setNoAccel(dock)` keeps it from that.

26. **Two actions with one shortcut stop `setupGUI` for good** where nobody can answer: `KXmlGuiWindow::checkAmbiguousShortcuts` shows a `KMessageBox` with a loop of its own (2026-12-27). F1 is KDE's. A test that hangs without using the processor may be this.

27. **`KMessageWidget` has no signal that somebody pressed its close button** (KF 6.33.0). `hideAnimationFinished` comes when it is out of sight; `isHideAnimationRunning` says that it is on the way. Showing another message in between has that one closed.
28. **A dialog over a window that closes says that it was cancelled, but only where there is a window system** (2026-12-27, Qt 6.12.1, KWin nested in sway; verified by experiment: `a_job_outlives_its_window` in `crates/diogenes-kde-gallery/tests/gallery.rs`, with and without a session).
    `QDialog::finished` comes when its window has gone, which can be after the code that closed the window has put the same question elsewhere. With the `offscreen` platform it does not come. Close the dialog first, while nobody waits for what it says.

29. **What `QAction::iconText` makes of an ellipsis depends on Qt** (2026-12-27, read in `qt_strippedText` of `qaction.cpp`). From 6.11 on it takes off "…" (U+2026) and three full stops ([6.11](https://github.com/qt/qtbase/blob/6.11/src/gui/kernel/qaction.cpp), [6.12](https://github.com/qt/qtbase/blob/6.12/src/gui/kernel/qaction.cpp));
    6.10 takes off three full stops alone ([6.10](https://github.com/qt/qtbase/blob/6.10/src/gui/kernel/qaction.cpp)). A `QToolButton`, and so the button of a `KMessageWidget`, shows that text. Our floor is 6.11, so "Details…" is read as "Details"; on 6.10 it would keep its dots. A label is to be right in the plan and not by this (0033, amendments 50 and 51).
30. **A `QTabWidget` with a hidden bar stops the Tab key** (2026-12-27, Qt 6.12.1, by experiment: the chain of `nextInFocusChain` was printed). The widget has `Qt::TabFocus` and its bar for a focus proxy. With `setTabBarAutoHide(true)` and one tab, Tab gives the keyboard to the widget, that to the bar, which is hidden and cannot have it, and so it stays where it was: nothing behind the tabs is reached.
    `setFocusProxy(nullptr)` and then `setFocusPolicy(Qt::NoFocus)` on the widget mend it; in the other order the bar loses its policy as well. A bar that is shown is a stop as before (`KdeTabWidgetMethods::let_tab_go_past_a_hidden_bar`).

## Faults of the generated ABI's conventions

As of 2026-12-26, libqt6c `08f963ec`. 0004 reopens the choice of this binding when "more than two memory-safety defects are traced to the generated ABI's
conventions (ownership of returned objects, casts, callback signatures)"; this is where they are counted (0038 item 4). **Only those that reached `main` count: 0.**
Each new *kind* gets a check, or a sentence here saying why it cannot have one.

| Found | Function | Convention | How it was found | Reached `main`? | What catches it now |
|---|---|---|---|---|---|
| 2026-12-26 | `KCoreConfigSkeleton_AddItemString`, `…AddItemPath`, `…AddItemPassword` | A C++ `QString&` is a `libqt_string` without `const`, and C++ is given a local variable of the generated code. KConfig keeps the reference and writes to it at each `load()` | building a settings dialog with it for 0038: AddressSanitizer, `stack-use-after-return` in `reference_QString`. `load()` itself said nothing | no; the unit is not vendored yet | `kde-check`: 67 functions of the vendored units have such a parameter, and the toolkit may name one only with a reason under `not_kept` |
| 2026-12-24 | every `…_On<Virtual>` and `…_Connect_<Signal>` | A callback is an `intptr_t`, cast back unseen: a wrong type is undefined behaviour that no compiler reports | reading the generated code for 0004 | no | `callback_signatures.rs` has the types from the casts, `kde-bindings --check` compares it, and the untyped declarations do not exist in Rust |
| 2026-12-24 | every method of a class's second or virtual base | A pointer is passed as it is, and is the wrong address for any base but the first | reading, for 0004 | no | the cast table: `kde-bindings --check` against upstream's INHERITANCE.md, and `qt_metacast` at each use |
| 2026-12-25 | `QAbstractItemModel_OnIndex`, `…_OnData` and other overrides that return an object | What a callback returns by pointer is moved from and deleted (trap 7), so null, or an object that is kept, corrupts memory | reading the `.hxx` before the first override was written | no | nothing mechanical: the pointer's type is the same for an object that is new and for one that is kept. The `SAFETY` comment of the callback says that it is new; valgrind over the toolkit's tests would show a mistake |
| 2026-12-25 | `KCrash_DefaultCrashHandler` | A `friend` is projected with each class that names it, so two units define one symbol (trap 2). Not a memory fault | linking the two | no | the linker; `duplicates` in `wrappers.toml` |

**What did reach `main`, and why it is not in the count.** Six ways to make Qt touch freed memory or crash were on `main` for between twenty minutes and five hours, found by reviews and mended (`git log
-- crates/diogenes-kde-toolkit`): the three under "What an independent review found" (`fd4d850`), an event loop begun inside a callback and the same by way of a dialog's own loop (`0516d88`, `92828cc`), and
deletions still waiting when the process ended (`ea0ba88`). In each it was *Qt's* rule that our safe functions did not keep: what may be deleted or changed while Qt is in the middle of something. A shim in
C++ with safe Rust above it would have had to keep the same rules, and no function of the generated ABI did anything with an argument or a result that Qt's own does not. They say that the toolkit needs its
hazard tests, one for each of these but the last; they say nothing about generated against hand-written, which is what the count is for. Whoever reads 0004 more widely, as "any memory fault in the
toolkit", has to count six.

To falsify: find in that history a fault whose cause is in the vendored `.cpp` or `.hxx`, and not in what we asked of it.

## Discovery

**The `cmake-package` crate finds Qt and KF6 in the dev shell** (0004
Deferred 7, which failed for both advocates with a prefix assembled by hand).
Run: 0.3.1 against eight packages, all found, two to four seconds each, nearly
all of it CMake starting. The build script asks for the libraries side by side
and needs about 8 s. It does so whenever it runs; a `DIOGENES_KDE_SDK`
manifest saves that. Its include directories are transitive, so
`Qt6::Widgets` and `KF6::XmlGui` alone cover all that a unit includes.

The other three probes were run too: the manifest and the environment lists
with the dev shell's directories, and pkg-config with a distribution's layout
assembled from links. Each compiled all units. A clean clone built with no
network, and the build changed no file of the tree.
A probe that fails is passed over with a warning, also a manifest that was named
on purpose (0004 D6).

`KF6ConfigCore` is in the package `KF6Config`, and `KF6KIOCore` in `KF6KIO`;
for every other library so far the package has the library's name.

## `qt_version_tag`

Run: `readelf -V` on the example, built by rustc with default flags, shows
`Qt_6.12` needed from `libQt6Core.so.6` in debug and in release, with the
reference that 0009 "What was checked" describes
(`runtime_versions::demand_the_qt_we_were_built_against`).

Built in `nix develop .#kde-floor` it is `Qt_6.11`, and the same binary runs on
6.11 and on 6.12 (`platform-floors.md`, "Result").

## Generating the declarations

- The vendored `.hpp` files, read as C, need from the system `size_t`, the
  integer types, `bool`, and five functions of the C library. `kde-bindings`
  supplies those itself (`-nostdinc` and ten lines of stand-ins), so its
  output does not depend on the machine. Run: libclang 18 (Ubuntu) and 21
  (Nix) give the same bytes.
- **Callback types can be recovered mechanically** (0004 Deferred 1: yes).
  An override's registration casts its slot to an alias defined in the
  `.hxx`; a signal's casts to the type itself. `callback_signatures.rs` is
  written from those casts, and declares each registration with the real
  function type in place of `intptr_t`. No code of ours casts a function to
  an integer, and the untyped declarations do not exist in Rust.

## Checking without Qt

With `DIOGENES_KDE_DECLARATIONS_ONLY=1` the build script leaves out the C++.
`cargo clippy --workspace` then checks every crate that uses Qt on a host that
has none, because the Rust declarations are checked in. Linking such a build
fails, also of a shared library, which could otherwise do without the symbols
until it is loaded: the linker is asked for a library whose name is the reason.
CI's bare job uses it.
