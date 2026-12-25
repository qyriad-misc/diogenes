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
  Find Action…, Report Bug…, Donate, About Empty Window, About KDE), then an
  empty central area and an empty status bar.
- On the bus as `org.example.kde-empty-window`, with
  `/kde_empty_window/MainWindow_1`; hyphens in the component name become
  underscores in the object path. `org.kde.KMainWindow.actions` lists eleven
  actions that nobody registered: `open_kcommand_bar`,
  `options_configure_keybinding`, `options_show_statusbar`,
  `options_configure_toolbars`, `help_contents`, `help_whats_this`,
  `help_report_bug`, `switch_application_language`, `help_about_app`,
  `help_about_kde`, `help_donate`. **A comparison of that list with a plan has
  to allow for them.**
- A second start printed nothing, ended with status 0, and the first printed
  its arguments and working directory (`KDBusService::Unique`, S1).
  `org.qtproject.Qt.QWidget.close` over D-Bus closed the window and the
  process ended with status 0.

## Traps

1. **`setupGUI` ignores its file name without `Create`.** Read:
   `KXmlGuiWindow::setupGUI` (kxmlgui `6fd10a5a`, `src/kxmlguiwindow.cpp`,
   lines 329–366) uses `xmlfile` in one place, `if (options & Create)
   createGUI(xmlfile);`. 0004 "Consequences" gives the options as Ark's
   `ToolBar | Keys | Save`. Ark may leave `Create` out because it calls
   `setXMLFile` before and `createGUI(m_part)` after (`app/mainwindow.cpp`,
   211–219), for its KPart. A window with no part, which 0004 D1.2 rules,
   needs `ToolBar | Keys | Save | Create`; otherwise it has no menus at all,
   and nothing is printed.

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
   the name a field one cannot leave out.

4. **`KMainWindow` sets `Qt::WA_DeleteOnClose`** (read: `kmainwindow.cpp`,
   `KMainWindowPrivate::init`). A window with no parent is nevertheless not
   Rust's to delete.

5. **`KDBusService` ends the process by itself** in two cases (read:
   `kdbusservice.cpp`): when registration fails, unless `NoExitOnFailure` is
   given (the toolkit gives it), and when `Unique` finds a first instance, with
   the status that one replies, whatever is given. The second is what a user
   wants; it does mean that `register_on_bus` may not return.

6. **The generated callbacks take over what they are given back.** Read: in
   `libqabstractitemmodel.hxx`, `index` and `data` do `auto value =
   std::move(*returned); delete returned;`. A callback returning a pointer to
   a value must return a new object, never null and never one it keeps.

7. **`qtlibc.h` defines unused static functions**, which `-Wall -Werror`
   rejects in the supplement; its directory is given with `-isystem`. Naming
   `/usr/include` that way instead breaks the C++ library's `#include_next`,
   so the build script leaves that one out.

8. **Nix's compiler wrapper defines `_FORTIFY_SOURCE`**, about which glibc
   warns when nothing is optimised. With `-Werror` that is an error in a debug
   build, so the supplement is always compiled with at least `-O1`.

## Discovery

**The `cmake-package` crate finds Qt and KF6 in the dev shell** (0004
Deferred 7, which failed for both advocates with a prefix assembled by hand).
Run: 0.3.1 against eight packages, all found, two to four seconds each, nearly
all of it CMake starting. The build script asks for the libraries side by side
and needs about 8 s. It does so whenever it runs; a `DIOGENES_KDE_SDK`
manifest saves that. Its include directories are transitive, so
`Qt6::Widgets` and `KF6::XmlGui` alone cover all that a unit includes.

`KF6ConfigCore` is in the package `KF6Config`, and `KF6KIOCore` in `KF6KIO`;
for every other library so far the package has the library's name.

## `qt_version_tag`

Run: `readelf -V` on the example, built by rustc with default flags, shows
`Qt_6.12` needed from `libQt6Core.so.6` in debug and in release, with the
reference that 0009 "What was checked" describes
(`runtime_versions::demand_the_qt_we_were_built_against`).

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
fails. CI's bare job uses it.
