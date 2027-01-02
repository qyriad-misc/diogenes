# KDE: a "KDE-assed" frontend in Rust, D-Bus automation, and KDE archive facilities

**As of 2026-12-24.** Researched from an Ubuntu 24.04 sandbox with Nix. Unlike
most of the platform research, **part of this file was verified by running the
real, current KDE stack** (Ark 26.12.0, KDE Frameworks 6.33.0, Qt 6.12.1,
KWin 6.8.4, substituted from the nixpkgs-unstable binary cache) headlessly.
Those entries are marked **[ran]**, and §9 lists exactly what was run so the
next reader can repeat or falsify it. Nothing was run inside a real Plasma
session, and no Rust code was built against Qt.

Versions this was checked against:

| Thing | Version | Date | Source |
|---|---|---|---|
| KDE Frameworks | 6.33.0 | 2026-12-11 | <https://kde.org/announcements/frameworks/6/6.33.0/> |
| Plasma | 6.8 (6.8.4 in nixpkgs); Wayland-only session | 2026-10-14 | <https://phoronix.com/news/KDE-Plasma-6.8-Released> (press; kde.org page not fetched) |
| KDE Gear (Ark, Dolphin, kio-extras) | 26.12.0 | 2026-12-10 | <https://phoronix.com/news/KDE-Gear-26.12> (press), nixpkgs `kdePackages.ark.version` |
| Qt | 6.12 LTS (6.12.1 in nixpkgs) | 2026-09-30 | <https://www.qt.io/blog/all> listing; nixpkgs eval |
| nixpkgs used for experiments | `27.05pre1143916.23bf3288d87f` (nixos-unstable) | 2026-12-24 | `https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz` |
| `cxx-qt`, `cxx-qt-lib`, `cxx-qt-build`, `cxx-qt-gen`, `cxx-qt-lib-extras`, `qt-build-utils` | 0.10.0 | 2026-08-24 | crates.io API |
| `cxx` | 1.0.206 | 2026-12-10 | crates.io API |
| `qtbridge` (Qt Group's "Qt Bridge for Rust") | 0.4.1 | 2026-10-29 | crates.io API |
| `cxx-kde-frameworks` | 0.1.0, **git only, not on crates.io** | last commit 2026-11-29 | <https://invent.kde.org/libraries/cxx-kde-frameworks> |
| `cmake-package` | 0.3.1 | 2026-11-14 | crates.io API |
| `qmetaobject` | 0.2.10 | 2023-11-03 | crates.io API |
| `qt_widgets` (ritual) | 0.5.0 | 2020-03-21 | crates.io API |
| `rust_qt_binding_generator` | 0.3.6 | 2021-04-04 | crates.io API |
| MIQT (Go bindings with a C ABI layer) | master `54a952d` | 2026-12-12 | <https://github.com/mappu/miqt> |
| libqt6c (C bindings for Qt 6 **and KDE Frameworks**, derived from MIQT) | 6.8.2 rev96 | 2026-12-18 | <https://github.com/rcalixte/libqt6c> |
| selenium-webdriver-at-spi | master `7048cac` | 2026-12-08 | <https://invent.kde.org/sdk/selenium-webdriver-at-spi> |
| `zbus` | 6.8.0 | 2026-12-19 | crates.io API |
| `atspi` (pure-Rust AT-SPI client) | 0.30.0 | 2026-05-06 | crates.io API |

Source trees read (shallow clones of `master` on 2026-12-24; short commit ids):
ark `b13fe14`, kxmlgui `6fd10a5`, kio `11e71c7`, dolphin `ca0bbaa`,
kdbusaddons `ac20a7f`, kjobwidgets `90b3e13`, kconfigwidgets `eedc5f2`,
kiconthemes `8b9a4b6`, plasma-integration `a5184d3`, karchive `5fe6943`,
kio-extras `21309c7`, cxx-qt `9cfa8ab`, cxx-kde-frameworks `092cf13`,
qmetaobject-rs `1f4d09a`, ritual `51b38ca`.

Confidence tags: **[ran]** verified by experiment today (see §9); **[high]**
primary source (code, API docs, release page) read today; **[medium]** primary
source partly read, or a good secondary source, or strong prior knowledge with
a URL not re-fetched; **[low]** press, search snippet, or inference;
**[unknown]** could not determine. "By inspection" means I read the file in
the clone named above. File paths below are relative to
`https://invent.kde.org/<group>/<repo>/-/blob/master/`.

---

## 0. The things to know before reading the rest

1. **The KDE apps the owner named (Ark, Dolphin) are QtWidgets + KXmlGui**, and
   so is nearly every KDE file-management/utility app in Gear 26.12. Their
   menus, toolbars and context menu are not built in code: they are an XML
   `.rc` document naming actions, which KXMLGUI turns into widgets and lets the
   user re-arrange. That document is a natural *output format* for a central
   UI definition. [high, by inspection; [ran] for Ark]
2. **KDE's stated recommendation for *new* apps is the opposite: QtQuick +
   Kirigami.** The HIG says so in one sentence. KDE's own tracking issue lists
   what QML desktop apps still lack compared to KXmlGui: customizable toolbars,
   dockable panels, the standard file view, recent files. [high]
3. **No maintained Rust crate binds QtWidgets, and neither first-party-ish
   project intends to.** cxx-qt (KDAB) says QWidgets is "limited" and that its
   plan is models in Rust, widgets in C++; Qt Group's new Qt Bridge for Rust is
   QML-only by design. `cxx-kde-frameworks` covers six frameworks, none of them
   KXmlGui or KIO. [high]
4. **A machine-generated C ABI for all of QtWidgets *and most of KDE
   Frameworks* exists and is actively maintained: libqt6c** (MIT, derived from
   MIQT's generator). It includes `KXmlGuiWindow`, `KActionCollection`,
   `KStandardAction`, `KHamburgerMenu`, `KConfigDialog`, `KJob`, the KIO jobs,
   `KArchive`, and subclassing of `QAbstractItemModel` through C callbacks,
   with **no moc**. Nobody has published Rust bindings over it. Its supported
   build system is Zig. [high for existence and coverage; [unknown] for how
   well it works from Rust]
5. **A KDE app gets a real D-Bus surface for free, but a shallow one.** Ark
   26.12 exposes window, toolbar and 18 housekeeping actions, plus two bespoke
   interfaces for drag-and-drop/clipboard extraction. Its actual verbs
   (extract, add, delete) are *not* callable over D-Bus. [ran]
6. **Dolphin and Plasma have Ark's drag-out protocol hard-coded in KIO.**
   Any app that offers the two `application/x-kde-ark-dndextract-*` MIME types
   and implements `org.kde.ark.DndExtract` gets lazy drag-to-extract into
   Dolphin and the desktop. [high, by inspection]
7. **Headless verification works, with one trap:** `QT_QPA_PLATFORM=offscreen`
   gives D-Bus but **no accessibility tree**; Xvfb (xcb) and
   `kwin_wayland --virtual` give both. With `XDG_CURRENT_DESKTOP=KDE` and
   plasma-integration + Breeze on the plugin path, an Xvfb screenshot is
   visibly real Breeze. [ran]
8. **KDE's platform archive facilities are read-mostly.** The KIO archive
   workers (`zip:`, `tar:`, `sevenz:`, `ar:`) are read-only; KArchive can write
   ZIP/TAR/7z but is a synchronous C++ API; Ark's own backend library
   (kerfuffle) is private. [high; KIO read-only is [ran]]

---

## 1. What makes an app KDE-assed in late 2026

### 1.1 The idioms and the frameworks that provide them

"By inspection" rows were confirmed in Ark's or Dolphin's source today; the
rest are from framework headers read today unless tagged otherwise.

| Idiom a Plasma user expects | Framework / class | How Ark or Dolphin does it | Conf. |
|---|---|---|---|
| Main window whose menubar, toolbars and context menus come from an XML `.rc` file; state (size, toolbar positions, statusbar) auto-saved | KXmlGui: `KXmlGuiWindow`, `KXMLGUIClient`, `setupGUI()` | Ark: `KParts::MainWindow` (a `KXmlGuiWindow`), `setupGUI(ToolBar \| Keys \| Save)`, `app/arkui.rc` + `part/ark_part.rc`. Dolphin: `class DolphinMainWindow : public KXmlGuiWindow`. After a run, `~/.config/arkrc` contains a `[MainWindow]` group written by the framework. | [high]/[ran] |
| Named actions as the unit of UI; standard actions with standard names, icons, shortcuts | `KActionCollection`, `KStandardAction` (QtWidgets) / `KStandardActions` (KConfigGui, used inside KXmlGui itself) | `KStandardAction::openNew/open/quit/preferences/showMenubar/hamburgerMenu` in `app/mainwindow.cpp` | [high]; which library hosts the newer `KStandardActions` namespace is [medium] |
| **Settings ▸ Configure Keyboard Shortcuts…** (with schemes) and **Configure Toolbars…** | KXmlGui `KShortcutsDialog`, `KEditToolBar`; free with `setupGUI(Keys \| ToolBar)` | Both present in Ark's action list (`options_configure_keybinding`, `options_configure_toolbars`); the shortcuts dialog opened and rendered in the Xvfb run | [ran] |
| Command bar (Ctrl+Alt+I) listing every action | `KCommandBar` (KConfigWidgets); `KXmlGuiWindow` creates one by default (`kxmlguiwindow.cpp` sets `Qt::CTRL \| Qt::ALT \| Qt::Key_I`) | Ark action `open_kcommand_bar` | [high]/[ran] |
| Hamburger menu that appears only when the menubar is hidden | `KHamburgerMenu` (KConfigWidgets): "The added menu button will only be visible when the QMenuBar is hidden" | Ark: `<Action name="hamburger_menu"/>` at the end of `mainToolBar`, menubar **visible by default**. Dolphin: same mechanism, `if (firstRun) { menuBar()->setVisible(false); …` (`dolphinmainwindow.cpp:229`) | [high]/[ran] |
| Help menu: Handbook, What's This, Report Bug, Switch Application Language, About App, About KDE, Donate | `KHelpMenu`, `KAboutData`, `KAboutApplicationDialog`, `KBugReport`, `KSwitchLanguageDialog` — all automatic from `KAboutData` | Ark actions `help_contents … help_donate` | [ran] |
| Settings dialog with pages, Apply/Defaults, bound to config keys | `KConfigDialog` + `KConfigSkeleton` (usually generated by `kconfig_compiler` from `.kcfg`/`.kcfgc`: "KConfigXT") | `kerfuffle/ark.kcfg`, `settings.kcfgc`, `KConfigDialog::showDialog("settings")` | [high] |
| Network-transparent URLs; open/save dialogs that are the KDE file dialog | KIO; the dialog comes from the **platform theme** (`plasma-integration`: `kdeplatformfiledialoghelper.cpp`), so plain `QFileDialog` is already correct | Ark uses plain `QFileDialog` (`app/mainwindow.cpp:372`) | [high] |
| "Open With…", open in default app, "Open Containing Folder"/highlight in file manager, move to Trash | `KIO::ApplicationLauncherJob`, `KIO::OpenUrlJob`, `KOpenWithDialog`, `KIO::highlightInFileManager`, `KIO::trash` | all used in Ark (`part/arkviewer.cpp`, `app/batchextract.cpp`, `app/extractfileitemaction.cpp`) | [high] |
| Long jobs show in Plasma's notification area with progress, pause, cancel; system does not sleep mid-job | `KJob` registered with `KIO::getJobTracker()`, which fans out to `KUiServerV2JobTracker`, `KWidgetJobTracker` (fallback window) and `KInhibitionJobTracker` | `KIO::getJobTracker()->registerJob(job)` in `part/part.cpp` and `app/batchextract.cpp` | [high] |
| Crash handler (DrKonqi) | `KCrash::initialize()` | `app/main.cpp:109` | [high] |
| Single-instance / D-Bus activation / `org.freedesktop.Application` | `KDBusService` | Ark: `KDBusService(Multiple \| NoExitOnFailure)` (one process per window) | [high]/[ran] |
| Translations | KI18n (gettext catalogs; `KLocalizedString::setApplicationDomain`). KXMLGUI translates `<text>` in the `.rc` at runtime with `i18nd(translationDomain, …)` (`kxmlguibuilder.cpp`) | `setApplicationDomain("ark")` | [high] |
| Colours, style, icons follow System Settings | Platform theme `plasma-integration` (Qt plugin key `"kde"`), Breeze widget style, Breeze icons through `QIcon::fromTheme`. Outside Plasma: `KStyleManager::initStyle()` and `KIconTheme::initTheme()` (both since KF 6.3) force Breeze | Ark does neither call; it relies on the platform theme | [high]/[ran] |
| Session restore | `KMainWindow::restore()` / `canBeRestored()`; on Wayland this depends on the new session-management protocol (KWin gained it in spring 2026; app-side coverage is still uneven) | `app/main.cpp:166` | [high] for API; [low] for Wayland state (<https://blogs.kde.org/2026/04/18/this-week-in-plasma-per-screen-virtual-desktops-and-wayland-session-restore/>) |
| Inline, dismissible messages instead of modal boxes | `KMessageWidget` (KWidgetsAddons) | `part/part.cpp:134` | [high] |
| Recent files | `KRecentFilesMenu` / `KRecentFilesAction` | `app/mainwindow.cpp:279` | [high] |
| Notifications | KNotifications (`KNotification`, a `.notifyrc` file) | Dolphin depends on it; Ark does not | [high] |
| Tray icon | `KStatusNotifierItem` | not used by Ark or Dolphin; not an archive-manager idiom | [medium] |
| Share menu, KRunner, Baloo | Purpose, KRunner, Baloo | none used by Ark (Gwenview uses Purpose; Dolphin uses Baloo). Not part of the Ark/Dolphin feel for this app | [high] for Ark's deps |

Sources: Ark `CMakeLists.txt` (KF6 components: Config, Crash, DBusAddons,
FileMetaData, I18n, KIO, Service, Parts, WidgetsAddons, WindowSystem,
IconThemes, Pty; Qt6: Concurrent, Core, Gui, Widgets; required LibArchive ≥
3.3.3, optional LibZip ≥ 1.3.0); `frameworks/kxmlgui/src/*`;
`frameworks/kconfigwidgets/src/khamburgermenu.h`, `kstylemanager.h`,
`kcommandbar.h`; `frameworks/kiconthemes/src/kicontheme.h`;
`frameworks/kio/src/widgets/kdynamicjobtracker.cpp`;
`plasma/plasma-integration/qt6/src/platformtheme/`.

### 1.2 What the `.rc` file is, and one trap in generating it

Ark's whole menu/toolbar/context-menu structure is 16 named actions in
`part/ark_part.rc` merged into `app/arkui.rc`, on top of KXmlGui's
`ui_standards.rc` (which defines where `file_open`, `edit_copy`,
`options_configure` etc. go so that every KDE app agrees). Example, verbatim:

```xml
<ToolBar name="mainToolBar">
	<text>Main Toolbar</text>
	<Action name="extract"/>
	<Action name="add"/>
	<Action name="edit_find"/>
	<Separator/>
	<Action name="preview"/>
	<Action name="openfile"/>
	<Action name="deletefile"/>
        <Spacer/>
        <Action name="hamburger_menu" />
</ToolBar>
<Menu name="context_menu"> … </Menu>
<ActionProperties scheme="Default">
	<Action priority="0" name="show-infopanel"/>
</ActionProperties>
```

Facts that matter for generating this from a central definition:

- The file is found by name under the Qt resource path
  `:/kxmlgui5/<component>/<file>.rc` or on disk under
  `<datadir>/kxmlgui5/<component>/` (`kxmlguiclient.h`, `setXMLFile` docs;
  note the directory is still `kxmlgui5` in KF6). The disk route needs no
  `rcc`. [high]
- The user's toolbar edits are written to
  `~/.local/share/kxmlgui5/<component>/<file>.rc` and win when their
  `version=` attribute is not older than the shipped one. [high for the path:
  `kxmlguiclient.cpp:160`; [medium] for the version rule]
- **Trap:** `KXMLGUIClient::setXML(QString)` and `setDOMDocument()` exist, so
  the XML *can* be handed over at runtime, but the header warns: "Many code
  paths lead to reloading from the XML file on disk. And editing toolbars
  requires that the result is written to disk anyway, and loaded from there
  the next time." A generated `.rc` should therefore be a real file (or
  resource) with a stable name and a bumped `version`, not a string built at
  startup. [high: `kxmlguiclient.h` lines ~395–420]
- `<Action priority="0">` is KXMLGUI's "show icon only when the toolbar is
  'text beside icons'" knob: a per-platform importance hint that already
  exists in the format. [medium]

### 1.3 What Ark itself is

Layout of <https://invent.kde.org/utilities/ark> (by inspection; line counts
are `.cpp`+`.h`):

| Directory | What | Size |
|---|---|---|
| `app/` | `main.cpp` (CLI, `KAboutData`, `KCrash`, `KDBusService`), `MainWindow` (hosts the part), `BatchExtract`, welcome view, and **three plugins loaded by other processes** (below) | 2,303 lines |
| `part/` | `Part : KParts::ReadWritePart` (the actual UI: `ArchiveModel : QAbstractItemModel`, `ArchiveView : QTreeView`, `ArchiveSortFilterModel`, info panel, viewer window, job tracker widget, D-Bus adaptors) | 4,435 lines |
| `kerfuffle/` | backend library: `Archive`, `ReadOnlyArchiveInterface`, jobs (`KJob` subclasses), `CliInterface`, plugin manager, dialogs, settings pages | 9,749 lines |
| `plugins/` | backends: `libarchive` (read-write and read-only variants), `libzipplugin`, `clizipplugin`, `cli7zplugin`, `clirarplugin`, `cliunarchiverplugin`, `cliarjplugin` | 5,628 lines |

So the *UI* of KDE's archive manager is roughly 6,700 lines of C++ plus four
`.ui` files; that is the scale the frontend replaces.

Things Ark does that reach outside its own window:

- **Dolphin context-menu entries** ("Compress ▸", "Extract ▸") are C++ Qt
  plugins, `compressfileitemaction` and `extractfileitemaction`, subclasses of
  `KAbstractFileItemActionPlugin` installed to `kf6/kfileitemaction`. They are
  loaded into *Dolphin's process* and run Ark's own `BatchExtract` /
  `AddToArchive` jobs there (`extractfileitemaction.cpp:115`,
  `compressfileitemaction.cpp:129`), linking the private kerfuffle library;
  they do not launch `ark`. [high]
  The no-code alternative is a `.desktop` service menu
  (`Type=Service`, `MimeType=`, `Actions=`, `Exec=app --flag %U`) in
  `<datadir>/kio/servicemenus/`; static, but needs no C++ in someone else's
  process. <https://develop.kde.org/docs/apps/dolphin/service-menus/> [high]
- **"Extract here" when an archive file is dropped onto a folder**:
  `extracthere`, a `KIO::DndPopupMenuPlugin` installed to `kf6/kio_dnd`. [high]
- **Dragging entries out of Ark into Dolphin or the desktop.** Ark does *not*
  extract to a temp dir and offer URLs. `ArchiveModel::mimeData()` offers
  `application/x-kde-ark-dndextract-service` (Ark's unique bus name) and
  `application/x-kde-ark-dndextract-path` (an object path,
  `/DndExtract/<n>`). The drop target calls
  `org.kde.ark.DndExtract.extractSelectedFilesTo(path)` on that object and
  Ark extracts straight to the destination. Both MIME type strings and the
  call are hard-coded in **KIO** (`src/widgets/dropjob.cpp`) and Dolphin
  (`src/views/draganddrophelper.cpp`). [high]
- **Copy in Ark, paste in Dolphin**: same pattern, new in 2026:
  `application/x-kde-ark-clipboardextract-{service,path}` and
  `org.kde.ark.ClipboardExtract.pasteFilesTo(destination_path, a{sv})`
  (`part/clipboarddbusinterface.xml`, dated 2026; consumer in KIO
  `src/widgets/pastejob.cpp`, which passes an `activation_token`). [high]
- **Batch mode from the command line**: `ark --batch --autodestination
  --autosubfolder <files>` ("Archive contents will be read, and if detected to
  not be a single-folder archive, a subfolder … will be created": this is
  Ark's "smart extract"), `--add`, `--add-to`, `--dialog`, `--mimetypes`
  (23 MIME types listed in the test environment). [ran]
- **Opening an entry**: preview in an embedded viewer KPart
  (`KParts::PartLoader`), or `ApplicationLauncherJob` on a temp file with
  `DeleteTemporaryFiles`; the temp file is watched and a change leads to a
  message box about updating the archive (`Part::slotWatchedFileModified` in
  `part/part.cpp`). This is Ark's "open in place". [high for the mechanism;
  [medium] for the exact prompt, which I did not read to the end]

### 1.4 What needs a C++ plugin and what does not

A point that bears directly on "mostly Rust": several KDE integration points
are *Qt plugins loaded into another process* (Dolphin, the file dialog,
Plasma). Those are shared objects exporting Qt plugin metadata and
subclassing a C++ interface:

| Integration | Mechanism | Needs a C++-ABI plugin? |
|---|---|---|
| Dolphin context menu, static entries | `.desktop` in `kio/servicemenus` | no |
| Dolphin context menu, dynamic entries | `KAbstractFileItemActionPlugin` | yes |
| "Extract here" on drop | `KIO::DndPopupMenuPlugin` | yes |
| Embeddable viewer (Ark part inside Konqueror etc.) | KPart | yes |
| KIO worker (`myproto:`) | `KIO::WorkerBase` plugin | yes |
| Drag-out / clipboard extraction | MIME types + a D-Bus interface | no (pure D-Bus) |
| Job progress in Plasma | D-Bus `org.kde.JobViewServerV2` (see §4.4) | no (pure D-Bus possible) |
| Activation, "Open" from launcher | `org.freedesktop.Application` on D-Bus | no |

[high for the mechanisms; the "pure D-Bus possible" entries are my reading of
the XML interfaces, not something I ran]

---

## 2. QtWidgets + KXmlGui versus QML + Kirigami

### 2.1 What KDE's own apps use (Gear 26.12 / Plasma 6.8 `master`, by inspection of each `CMakeLists.txt` on 2026-12-24)

| QtWidgets (+ KXmlGui or KParts) | QtQuick + Kirigami | Hybrid |
|---|---|---|
| **Dolphin**, **Ark**, Konsole, Gwenview, KCalc, KFind, KDE Partition Manager, KSystemLog, KolourPaint, KCharSelect, KRDC, KTorrent, KWalletManager, KHelpCenter, Sweeper, KBackup, KTeaTime, ISO Image Writer; Kate [medium: not confirmed from its top-level CMake] | **Filelight** (Qt Quick + `org.kde.kirigami`), Discover, Elisa, Plasma System Monitor, KDE Connect app, Haruna, **Dragon Player** (now `Quick` + `Kirigami`), KClock, NeoChat, Keysmith, KWeather, Francis, Kongress, KJournald browser, KRecorder, Koko, Kamoso | System Settings (Widgets shell, `QuickWidgets` pages); Okular (KXmlGui/KParts desktop UI and a separate Kirigami UI); Spectacle; Kdenlive (KXmlGui with Qt Quick panels) |

[high for the listed dependencies; the classification into columns is mine]

The pattern: file management, archives, terminals, document/image viewers
with dense toolbars are QtWidgets/KXmlGui. Newer, simpler, or
mobile-convergent apps are Kirigami. Two former widget utilities, Filelight
and Dragon Player, have been ported to QML.

### 2.2 What KDE says about direction: both sides

**For QML/Kirigami:**

- HIG, "What makes a KDE app a KDE app?": "KDE recommends using QtQuick with
  Kirigami when writing a new application." QtWidgets is described as "the
  original way", QtQuick + Kirigami as "the modern way".
  <https://develop.kde.org/hig/kde_app_design/> [high]
- KDE's Rust documentation and tutorial are entirely Kirigami/QML via cxx-qt;
  QtWidgets is not mentioned.
  <https://develop.kde.org/docs/getting-started/rust/> [high]
- KDE goal issue "Close the gap between QtWidgets and QML" (N. Fella,
  2024-10-05): "Realistically neither is going to go away any time soon, but
  it's clear that there is more momentum behind QML, for good reasons."
  <https://invent.kde.org/teams/goals/streamlined-application-development-experience/-/issues/12> [high]
- Work to close the gap is active: Kirigami Addons "StatefulApp"
  (`AbstractKirigamiApplication`, `KirigamiActionCollection`: shortcut editor
  and command bar for QML apps, since Kirigami Addons 1.4, 2024), and in May
  2026 a new `kirigami-app-components` library with a QML-declared
  `ActionCollection`, intended for Frameworks.
  <https://planet.kde.org/marco-martin-2026-05-20-kirigami-app-components/> [high for existence; maturity is "standalone release … for testing purposes"]
- Union, the CSS-based style engine meant to style QtQuick and QtWidgets from
  one source, first shipped in Plasma 6.7 as a tech preview; as of August 2026
  "for widgets, we forward the styling to the Breeze style still".
  <https://planet.kde.org/arjen-hiemstra-2026-08-05-union-summer-2026-update/> [medium: search summary of the post]

**For QtWidgets/KXmlGui (for this kind of app):**

- The same goal issue: "We will continue using both where suitable, and I'm
  wary about 'Port app xy to QML' ports." [high]
- Kirigami issue #81, "Missing functionality for writing powerful QtQuick
  apps": "we haven't really seen much adoption for the biggest and most
  powerful apps". Still **unchecked** on 2026-12-24: customizable toolbars
  (the KXmlGui feature), dockable panels, a standard file view (KDirOperator),
  recent files, named pixel metrics. Checked: configurable shortcuts, standard
  shortcuts and actions in QML, window size/position restore.
  <https://invent.kde.org/frameworks/kirigami/-/issues/81> [high]
- The HIG itself, for layout: "In a QtWidgets app, KDE's basic GUI layout
  library in KXmlGui is recommended", "Sidebars can be implemented using
  QDockWidget", and "In a QtWidgets app, use KHamburgerMenu to give a
  medium-to-large app both a menu bar and a hamburger menu."
  <https://develop.kde.org/hig/layout_and_nav/> [high]
- The owner's stated reference points for "KDE-assed" are Ark and Dolphin
  (`docs/decisions/motions/04-kde-frontend.md`), both KXmlGui.

### 2.3 What the HIG says about menubar, hamburger menu, toolbar

From <https://develop.kde.org/hig/layout_and_nav/> [high]:

| Item | Desktop/widescreen | Mobile/narrow |
|---|---|---|
| Toolbar | Above the content area | Below the content area |
| Sidebar | Leading the content area | On demand, or first page of a page stack |
| Contextual preview/tool view | Trailing the content area | On demand, trailing |
| Menubar | Above the toolbar | Hamburger menu button on the toolbar |
| Status bar | Below the content area | Omitted |

- "the menubar shows all possible actions in the app, so users can access any
  of them at any time."
- "Small or focused apps often need no menu structures at all"; "In small- and
  medium-sized apps, it's common for a curated set of globally-scoped actions
  to be visible in a 'hamburger menu.'"
- "Only show a hamburger menu by default if its contents can be kept to about
  15 items or fewer. If you are tempted to add more than this, a hamburger
  menu is the wrong UI element for your app; instead place a real menubar
  between the titlebar and toolbar." "Don't put standard app and window
  management actions like 'Quit' and 'Minimize' in a hamburger menu."
- Both menus are static: "contextually irrelevant items disabled rather than
  being hidden."
- For QtWidgets: "Choose a curated list of the most important actions for the
  hamburger menu, which will appear when the menubar is hidden."
- The older HIG's dedicated menubar page (no more than nine top-level menus;
  do not hide the menubar by default) is gone:
  `develop.kde.org/hig/components/navigation/menubar/` returns 404 today, and
  the current HIG has no such rule. Treat those two rules as historical. [high
  for the 404; [low] for the old wording, seen only through a search summary]

These quotations were checked verbatim against the live page with `curl`.

Observed practice differs between the two reference apps: Ark 26.12 starts
with the menubar **shown** (Archive, File, Settings, Help) [ran]; Dolphin
starts with it **hidden** and a hamburger button [high, by inspection]. Both
are within the HIG because `KHamburgerMenu` makes the choice the user's.

---

## 3. Driving Qt 6 / KF6 from Rust, as of December 2026

### 3.1 Summary table

| Project | Version / last release | Alive? | QtWidgets API from Rust | KXmlGuiWindow | Rust-backed `QAbstractItemModel` | Hand-written C++ needed | Cargo-only build | Conf. |
|---|---|---|---|---|---|---|---|---|
| **cxx-qt** (KDAB) | 0.10.0, 2026-08-24; repo commit 2026-12-18 | yes | **not bound.** You declare each class and method yourself in `extern "C++Qt"` blocks; the book's example is `QPushButton` | declare it yourself | **yes**: `#[base = QAbstractItemModel]`, `#[cxx_override]`, `#[inherit]` for `beginInsertRows` etc. | small: cxx cannot call constructors or pass most Qt value types by value, so each widget class needs a few lines of C++ factory/helper; plus the Rust-side declarations | yes (`cxx-qt-build` runs moc and `cc`; finds Qt by running `qmake`, env `QMAKE`/`QT_VERSION_MAJOR`) | [high] |
| **cxx-kde-frameworks** (KDE) | 0.1.0, git-only; commit 2026-11-29 | slowly ("(very) slowly", its author) | n/a | **no** | n/a | none for what it covers | yes, with `cmake` installed (uses the `cmake-package` crate to find `KF6*`) | [high] |
| **Qt Bridge for Rust** (Qt Group) | 0.4.1, 2026-10-29; "technology preview" | yes | **out of scope by design** | no | hand-designed `QListModel` trait (`len`/`get`/`push`); no `QModelIndex` exposed | none | yes (uses cxx-qt's build utilities; needs Qt ≥ 6.10) | [high] |
| **qmetaobject-rs** (Woboq) | 0.2.10, 2023-11-03; repo commit 2026-04-12 | barely | no (QML only) | no | yes (`QAbstractListModel`/`ItemModel` traits) | none (`cpp!` macro inline) | yes | [high] for dates; [medium] for rest |
| **ritual** `qt_widgets` | 0.5.0, 2020-03-21; repo last commit 2021-05-18 | **dead** (Qt 5 only) | yes, all `unsafe` | no | awkward (no virtual overrides without extra C++) | — | — | [high] |
| `qt_widgets_5` 0.6.0 | 2026-05-22, 75 downloads, repository field points at the dead ritual repo | [unknown] provenance | — | — | — | — | — | [low] |
| **rust-qt-binding-generator** (KDE) | 0.3.6, 2021-04-04; repo activity 2024-09 | unmaintained | no (generates model/object glue; UI stays C++/QML) | no | yes (its purpose) | the whole UI | no (CMake) | [high] |
| **MIQT** (Go) | master 2026-12-12 | yes | complete, via a generated C ABI consumed by cgo | not in MIQT itself | yes (subclassing support) | none | Go toolchain | [high] |
| **libqt6c** (C; MIQT-derived) | 6.8.2 rev96, 2026-12-18; regenerated for Qt 6.12 on 2026-10-02 | yes (one maintainer; ~monthly revisions, several marked **BREAKING**) | complete: `q_widget_show(void*)`, `q_pushbutton_set_text(void*, const char*)` | **yes**: `k_xmlguiwindow_new`, `k_xmlguiwindow_setup_g_u_i*`, `k_xmlguiclient_set_x_m_l` | **yes**: `q_abstractitemmodel_on_data(self, QVariant* (*)(const void*, const void*, int))` etc. | **none** | **Zig** is the supported build; "In theory, any build system that supports both C and C++ should work. However, this has only been lightly tested" | [high] |
| seaqt (Nim + C; MIQT-derived) | repo shows a single 2025-03-04 commit in a depth-1 clone | [unknown] | — | — | — | — | — | [low] |
| Slint | n/a | — | not a Qt binding: renders its own widgets (optionally through a Qt *style*). Excluded by VISION ("no custom-drawn lookalike widgets") | — | — | — | — | [medium] |

Third-party hand-written QtWidgets wrappers on crates.io exist but are small,
new and not KDE-aware: `qtrs` 0.5.9 (2026-10-04, first release 2026-07-04, 926
downloads, cxx-based builder API), `yse-ui` 0.1.0 (2026-08-11). [high for the
metadata; I did not evaluate them]

One real, large Rust + QtWidgets application exists: RPFM (Rusted PackFile
Manager). Its `rpfm_ui` still depends on ritual's `qt_core`/`qt_widgets`,
carries a vendored copy of ritual under `3rdparty/src/ritual`, and a C++
library `qt_rpfm_extensions` for everything ritual cannot express (item
delegates, custom widgets). It is evidence that the approach scales and that
it ended up maintaining its own binding generator fork.
<https://github.com/Frodo45127/rpfm> (commit 2026-12-06) [high, by inspection of the tree]

### 3.2 cxx-qt in detail

- README comparison table, verbatim row: `CXX-Qt | ✔ | ✔ | ✔ | limited² | ✔`
  under the columns "Integrate into C++ codebase | Safe Rust | QML | QWidgets
  | Maintained", with footnote 2: "CXX-Qt and Rust Qt Binding Generator can be
  used to implement custom QObjects subclasses in Rust. C++ bindings for these
  QObject subclasses can be used in QWidgets applications, but these projects
  do not provide Rust bindings for QWidgets APIs."
  <https://github.com/KDAB/cxx-qt/blob/main/README.md> [high]
- Maintainers on widgets (issue #143): "we don't plan to bind those numerous
  QWidget APIs. Our plan for how CXX-Qt could be used with QWidgets would be
  implementing models in Rust, but leaving the rest to C++."
  <https://github.com/KDAB/cxx-qt/issues/143> [medium: read through a search
  summary; the discussion dates from about 2022]
- What *is* provided: `cxx-qt-lib` binds QtCore value types (`QString`,
  `QUrl`, `QVariant`, `QModelIndex`, `QPersistentModelIndex`, `QHash`,
  `QList`, `QDateTime`, JSON types, …), QtGui (`QColor`, `QImage`, `QFont`,
  `QPainter`, `QGuiApplication`), QML engine types; `cxx-qt-lib-extras` adds
  `QApplication`, `QCommandLineParser`, `QEventLoop`. No `QWidget`, `QAction`,
  `QIcon`, `QMenu`, `QTreeView`. [high, by listing `crates/cxx-qt-lib/src`]
- Subclassing any C++ QObject class from Rust: `#[base = …]` with the class
  declared in `extern "C++Qt"`; overriding virtuals with `#[cxx_override]`;
  calling protected base methods with `#[inherit]`. The worked example is a
  `QAbstractListModel`; nothing restricts it to list models.
  `book/src/concepts/inheritance.md` [high]
- Threading: `impl cxx_qt::Threading for T {}` gives `qt_thread()`, a
  `Send` handle whose `.queue(|pinned_self| …)` runs a closure on the Qt
  thread. `examples/qml_features/rust/src/custom_base_class.rs` [high]
- Build: `CxxQtBuilder` in `build.rs` generates C++, runs moc, compiles with
  `cc`; `.qt_module("Widgets")` links extra Qt modules; `.cpp_file()` adds
  hand-written C++. Unreleased `main` additionally defines `QT_NO_DEBUG`
  properly in release builds and fixes reproducibility. An optional
  "Qt Minimal" feature downloads a Qt build at compile time but "does not
  provide all Qt features or modules and is primarily designed for Qt QML
  usage". `CHANGELOG.md`, `book/src/getting-started/6-cargo-qt-minimal.md` [high]
- Stability: 0.8.0 (2025-12-18) → 0.9.0 (2026-06-23) → 0.10.0 (2026-08-24):
  three minor (breaking-capable) releases in a year; README still says early
  development. [high for dates]

### 3.3 Qt Bridge for Rust (new in 2026; changes the landscape for QML only)

- Public beta 2026-07-01; 0.3 on 2026-09-23 moved onto cxx-qt's types
  internally; 0.4 is called a technology preview. Licensed
  `LicenseRef-Qt-Commercial OR LGPL-3.0-only` (crates.io metadata), unlike
  cxx-qt's MIT/Apache-2.0.
  <https://www.qt.io/blog/qt-bridges-public-beta-for-rust>,
  <https://www.qt.io/blog/qt-bridge-for-rust-0.3-cxx-qt-compatibility-and-soundness> [high]
- Qt's own positioning (2026-11-24): "Qt Bridge favors simplicity and
  productivity over C++ interoperability"; use CXX-Qt when you need "every C++
  Qt class" or Qt Widgets; "Qt Bridge doesn't generate any C++ code, so it
  isn't yet compatible with" qmlls/qmlcachegen.
  <https://www.qt.io/blog/rust-bindings-cxx-qt-vs-qt-bridge> [high]
- KDE's reading (D. Phaldesai, 2026-01-18): "The focus is purely on QML.
  QWidgets is out of scope and is not available in any form", and because the
  bridge exposes few Qt core classes, "the strategy of `cxx-kde-frameworks`
  won't work here."
  <https://invent.kde.org/teams/goals/streamlined-application-development-experience/-/issues/33> [high]
- Feature list includes "Build and interact with the QML object tree from
  Rust", i.e. QML objects without `.qml` files. I did not test what that
  covers. [low]

### 3.4 cxx-kde-frameworks

Whole repository: about 2,300 lines of `.rs`/`.cpp`/`.h` including two
examples. Bound today (`cxx-kde-frameworks/build_files.rs`): KCoreAddons
(`KAboutData`, `KFormat`, `KPluginMetaData`), KI18n (`KLocalizedString`,
QML context setup), KCrash, KIconThemes (`KIconTheme`), KConfigWidgets
(`KStyleManager` only), KCMUtils (`KQuickConfigModule`). **Not bound:**
KXmlGui, KIO, KConfig, KJobWidgets, KNotifications, KDBusAddons, KArchive.
Its workspace already depends on `qtbridge = "0.4.1"` next to
`cxx-qt = "0.10.0"`; KDE's tutorial warns the bindings may change
significantly because of Qt Bridges. Examples: `simplemdviewer` and
`kontrast` (a Rust port of KDE's Kontrast, Kirigami UI, uses `zbus`). [high]

How it finds KF6 is the reusable part:

```rust
match cmake_package::find_package(*name).find() {       // e.g. "KF6CoreAddons"
    Ok(package) => { let t = package.target("KF6::CoreAddons").unwrap();
                     t.link(); include_dirs.extend(t.include_directories); }
```

`cmake-package` (by KDE developer Dan Vrátil, MIT, 301,752 downloads) shells
out to CMake to resolve an installed package's imported targets. This matters
because **KF6 modules ship CMake config files and, mostly, no pkg-config
files**: in nixpkgs' KF 6.33 `-dev` outputs, KXmlGui, KIO and KConfig have
only `lib/cmake/KF6*`; KArchive additionally has `KF6Archive.pc`; Qt 6 ships
`Qt6*.pc`. [ran: `find … -name '*.pc'` on the store paths]

### 3.5 MIQT and libqt6c: a generated C ABI

- MIQT (MIT) generates, from Qt headers, per-class C++ translation units that
  export plain `extern "C"` functions, plus `Virtual*` subclasses so virtual
  methods can be overridden by callbacks. Signals are connected with
  functor-based `QObject::connect` in the generated C++. **No moc is
  involved**: the generated subclasses carry no `Q_OBJECT`. [high: read
  `src/libqpushbutton.cpp`, `src/libqabstractbutton.cpp` in libqt6c]
- libqt6c re-targets that generator at C and adds libraries. Present under
  `src/` today: all of QtCore/Gui/Widgets, QtDBus (`posix-extras-dbus`), and
  KDE Frameworks as `extras-*`: karchive, kbookmarks, kcodecs, kcolorscheme,
  kcompletion, kconfig, kconfigwidgets, kcoreaddons, kcrash, kfilemetadata,
  kguiaddons, ki18n, kiconthemes, kio, kirigami, kitemmodels, kitemviews,
  kjobwidgets, knewstuff, knotifications, kparts, kservice,
  kstatusnotifieritem, ksyntaxhighlighting, ktexteditor, ktextwidgets,
  kwidgetsaddons, kxmlgui, solid, sonnet; plus `foss-extras-kglobalaccel`,
  `-kwindowsystem`. **Absent: KDBusAddons** (`KDBusService`). [high]
- Spot checks of the declarations a KDE frontend needs (all found):
  `k_job_new`, `k_job_on_start`, `k_job_on_do_kill`, `k_job_set_percent`,
  `k_job_emit_result`; `k_actioncollection_add_action(self, name, action)`,
  `k_actioncollection_set_default_shortcut`;
  `k_standardaction_hamburger_menu`, `…_preferences`, `…_key_bindings`;
  `kuiserverv2jobtracker`, `kconfigdialog`, `kcommandbar`, `kfilewidget`,
  `openurljob`, `applicationlauncherjob`, `openfilemanagerwindowjob`,
  `kzip`, `k7zip`, `ktar`; `q_abstractitemmodel_begin_insert_rows`,
  `…_create_index`, `…_on_fetch_more`, `…_on_mime_data`. [high]
- Shape of the API, which a Rust layer would have to live with [high]:
  - objects are `void*`; strings are UTF-8 `char*` converted with
    `QString::fromUtf8` per call; lists are `libqt_list`;
  - value types returned by value are heap-allocated and owned by the caller;
  - **override callbacks receive `self` but no user-data pointer**, so
    per-instance Rust state needs a side table keyed by object address (or a
    dynamic property);
  - "For certain methods, even with the override set, the base class
    implementation can still be called by Qt internally";
  - "Some C++ idioms that were difficult to project were omitted".
- Scale and churn: 1,672 `.cpp` files under `src/`; the header for
  `KXmlGuiWindow` alone is 7,401 lines because inherited methods are
  re-projected per class. README: first full build "should take less than 30
  minutes", a hello-world linking only what it needs "under 30 seconds".
  Changelog for Q4 2026 has three **BREAKING** entries (Qt 6.12 update, Zig
  0.17, string projections). [high]
- Build: `build.zig` finds Qt via pkg-config dirs and hard-coded prefixes such
  as `/usr/include/KF6`. Using it from Cargo means compiling the needed
  subset of its `.cpp` files with the `cc` crate and running `bindgen` on the
  headers. No crate on crates.io does this (searches for `miqt`, `libqt6c`,
  `seaqt` return nothing). [high for the facts; whether it works is [unknown]]

### 3.6 KDE's own Rust, for calibration

- Rust inside shipped KDE software today is library-level: Angelfish's ad
  blocker (<https://community.kde.org/Rust>), and Union's CSS parsing through
  `libraries/cxx-rust-cssparser` (repo activity 2026-12-22). [high]/[medium]
- KDE goal "Streamlined Application Development Experience" has open tasks
  "Rust support in KDE", "Creating KIO workers using Rust", "Creating KCM
  using Rust", "Creating thumbnailers in Rust", and since January 2026
  "Bridging KDE Libraries to other languages (Qt Bridges)", which says it
  "supersedes the existing Python and Rust goals in a way". [high]
- I found **no shipped KDE application whose UI logic is Rust.** [medium: an
  absence, from the project search on invent.kde.org and the wiki]

### 3.7 Can Rust serve 100k+ rows to a `QTreeView`?

Nothing here was measured. What the sources establish:

- All three viable bindings (cxx-qt, libqt6c, a hand-written shim) can put a
  Rust implementation behind `QAbstractItemModel`'s virtuals. [high]
- Qt item views are virtualised by design: `data()` is called for visible
  cells. Ark itself is a plain `QTreeView` over a `QAbstractItemModel` with a
  `QSortFilterProxyModel` in front (`part/archivemodel.h`,
  `archivesortfiltermodel.h`). [high]
- Costs to design around [inference, to be measured]: every `data()` call
  crosses FFI and, in libqt6c, heap-allocates a `QVariant` and converts a
  string; a proxy model sorting 100k rows calls back into Rust O(n log n)
  times, so sorting in Rust and emitting `layoutChanged` is likely better
  than `QSortFilterProxyModel`; `QTreeView::setUniformRowHeights(true)` is the
  documented switch that keeps layout from querying every row.
- Accessibility cost [ran]: Qt's AT-SPI bridge exposed every cell of Ark's
  tree as a `table cell` child of the `tree` object; a client that walks the
  whole tree will force all rows.

---

## 4. Automation and inspection on KDE

### 4.1 What a KXmlGui app exposes for free [ran, Ark 26.12.0, `QT_QPA_PLATFORM=offscreen`]

`qdbus` (Qt 6.12.1; packaged as `qdbus6` on some distros) on a private
session bus, Ark started with one zip file:

```
org.kde.ark-13926                 ← bus name: reversed organizationDomain + app name + "-<pid>"
/MainApplication                  ← QApplication: org.qtproject.Qt.QCoreApplication.quit(), …
/org/kde/ark                      ← org.freedesktop.Application {Activate, Open, ActivateAction}
                                    org.kde.KDBusService.CommandLine(as, s, a{sv}) → i
/ark/MainWindow_1                 ← the window
/ark/MainWindow_1/actions/<name>  ← one QAction per window-level action
/DndExtract/1                     ← org.kde.ark.DndExtract.extractSelectedFilesTo(s)
```

- Name and paths come from `KDBusService` (`kdbusservice.cpp`: reversed
  `organizationDomain()` + `applicationName()`; `Multiple` appends `-<pid>`,
  or `.kdbus-<unique>` inside Flatpak) and `KMainWindow`
  (`"/" + applicationName + "/" + objectName`, registered with
  `ExportScriptableSlots | ExportScriptableProperties |
  ExportNonScriptableSlots | ExportNonScriptableProperties | ExportAdaptors`;
  `KXmlGuiWindow` then registers `…/actions` with `ExportChildObjects`). [high]
- `/ark/MainWindow_1` carries `org.kde.KMainWindow` =
  `{actions() → as, activateAction(s) → b, enableAction, disableAction,
  actionIsEnabled, actionToolTip, winId, grabWindowToClipBoard}`, plus every
  slot/property of the class chain under generated interface names
  (`org.kde.ark.MainWindow.*`, `org.kde.ark.KXmlGuiWindow.setToolBarVisible`,
  `org.kde.ark.KMainWindow.setCaption`, 67 `org.qtproject.Qt.QWidget.*`
  members such as `show`, `close`, `setWindowTitle`). [ran]
- Each `…/actions/<name>` object is a `QAction`: properties `enabled`,
  `checked`, `text`, `shortcut`, `visible` (read-write) and methods
  `trigger()`, `toggle()`, `setEnabled(b)`, `setChecked(b)`. Calling
  `org.qtproject.Qt.QAction.trigger` on `options_show_menubar` flipped its
  `checked` from `true` to `false`. `/MainApplication
  org.qtproject.Qt.QCoreApplication.quit` made Ark exit. [ran]
- The `qdbus` CLI cannot construct an `a{sv}` argument ("Sorry, can't pass
  arg of type 'QVariantMap'"), so `org.freedesktop.Application.Open` has to
  be exercised with `gdbus`, `busctl` or a real client. [ran]
- **Limits observed:**
  - `actions()` returned 18 names: `open_kcommand_bar`, `ark_file_new`,
    `ark_file_open`, `ark_quit`, `ark_file_open_recent`, `options_configure`,
    `help_welcome_page`, `options_show_menubar`, `ark_lock_sidebar`,
    `options_configure_keybinding`, `options_configure_toolbars`, and the
    seven help actions. **`extract`, `add`, `deletefile`, `preview` are
    absent**: they live in the KPart's action collection, which is not the
    one exported. Ark's real verbs are reachable only through the CLI and the
    two extract interfaces.
  - `activateAction("options_configure_keybinding")` opened the dialog (seen
    in a screenshot) and the D-Bus call then failed with
    `org.freedesktop.DBus.Error.NoReply`: an action that opens a modal dialog
    blocks its caller until the dialog closes.
  - This surface is Qt meta-object reflection, not a designed API: names
    follow C++ class names and change when the class hierarchy does.

### 4.2 Conventions

- Well-known name: reverse-DNS of `organizationDomain` + application name
  (`org.kde.<app>` for KDE's own); the same string is the desktop file id
  (`org.kde.ark.desktop`), the AppStream id and the Wayland app id.
  `KAboutData::setDesktopFileName` / `QGuiApplication::desktopFileName` ties
  them; `KUiServerV2JobTracker` refuses to register a job without it
  ("Cannot register a job with KUiServerV2JobTracker without
  QGuiApplication::desktopFileName"). [high]
- `KDBusService::Unique` makes a second launch call
  `org.kde.KDBusService.CommandLine` on the first instance and exit;
  `activateRequested(arguments, workingDirectory)` is emitted there, with the
  XDG activation token placed in `XDG_ACTIVATION_TOKEN`. [high]
- D-Bus activation: `DBusActivatable=true` in the desktop file plus a
  `<datadir>/dbus-1/services/<name>.service` file; the launcher then calls
  `org.freedesktop.Application.Activate/Open/ActivateAction`. For
  multi-instance apps (Ark's model) `KDBusService` gains an `Activatable`
  flag "since 6.34", i.e. the *next* Frameworks release. [high]
- Custom interfaces: Ark writes introspection XML
  (`part/dnddbusinterface.xml`), generates a `QDBusAbstractAdaptor` with
  `qt_add_dbus_adaptor`, and registers an object path per window. From Rust
  the same interface can be served without QtDBus by `zbus` on its own
  connection; whether to share Qt's connection or open a second one is a
  design choice with a consequence: Ark puts **its unique bus name** in the
  drag MIME data, so the object must live on a connection whose unique name
  is what the app advertises. [high for Ark; the zbus remark is inference]
- Sandboxing: inside Flatpak the platform theme switches the file dialog and
  "Open With" to xdg-desktop-portal (`qxdgdesktopportalfiledialog.cpp`,
  `kioopenwithxdp.cpp` in plasma-integration), and `KDBusService` changes its
  naming. A D-Bus surface beyond the app's own name needs
  `--talk-name`/`--own-name` permissions. [medium]
- Not relevant here: KWin scripting (window management, not app automation);
  `kdialog` (shell-script dialogs).

### 4.3 Accessibility (AT-SPI) and what it gives for testing [ran]

- Qt's AT-SPI bridge is part of Qt on Linux; there is no separate
  `qt-at-spi` package for Qt 6. Qt documents that it activates when
  `org.a11y.Status` reports a screen reader, or when
  `QT_LINUX_ACCESSIBILITY_ALWAYS_ON` is set.
  <https://doc.qt.io/qt-6/qaccessible.html> [medium: via search summary]
- **Under `QT_QPA_PLATFORM=offscreen` Ark did not register on the
  accessibility bus at all** (empty desktop in `pyatspi`). Under `xcb` (Xvfb)
  and under `wayland` (`kwin_wayland --virtual`) it registered as
  `toolkit=Qt 6.12.1`. The bridge is evidently created by the xcb and wayland
  platform plugins, not by QtGui generally. [ran; mechanism is inference]
- The tree is rich and has **stable ids derived from object names**. Excerpt:

  ```
  [frame | test.zip — Ark] id='QApplication.MainWindow#1'
    [tree | ] actions=[Set Focus] id='….QSplitter.QSplitter.ArchiveView'
      [table column header | Name] … [table cell | f1.txt] actions=[Toggle]
    [menu bar | ] id='QApplication.MainWindow#1.QMenuBar'
      [menu item | Archive] actions=[Show Menu] id='….QMenuBar.archive'
        [menu item | Open…] actions=[Press] id='….QMenuBar.archive.archive.ark_file_open'
        [menu item | Add Files…] actions=[Press] id='….archive.archive.add'
  ```

  KXMLGUI sets each menu item's object name to the **action name**, so the
  action names of the central definition become accessibility ids for free.
  Widgets without an object name fall back to their class name
  (`QStackedWidget`, `QSplitter`), which is why naming widgets matters.
- Tools: `accerciser` (GNOME's AT-SPI inspector, recommended by KDE's own
  docs), `pyatspi`, and the Rust crate `atspi` 0.30.0 for a client without
  Python.

### 4.4 Job progress is a small D-Bus protocol

`KUiServerV2JobTracker` talks to service `org.kde.JobViewServer`, object
`/JobViewServer`:
`org.kde.JobViewServerV2.requestView(desktopEntry: s, capabilities: i,
hints: a{sv}) → o`, then on the returned object `org.kde.JobViewV3.update(a{sv})`
and `terminate(errorCode: u, errorMessage: s, hints: a{sv})`, with signals
`suspendRequested`, `resumeRequested`, `cancelRequested`
(`kjobwidgets/src/dbus/*.xml`). Capabilities: `0x1` cancel, `0x2`
suspend/resume. [high] The property names inside `update` are in
`kuiserverv2jobtracker.cpp`; I did not transcribe them.

Two ways to appear in Plasma's job list therefore exist: wrap the Rust job
in a `KJob` (the idiom; also gets the fallback progress window and sleep
inhibition through `KIO::getJobTracker()`), or speak the protocol directly.

### 4.5 selenium-webdriver-at-spi

- What it is: a WebDriver (Appium/Selenium protocol) server implemented as a
  Flask app over `pyatspi`, by Harald Sitter, used for KDE's GUI tests.
  README: it lets tests "manipulate the UI through the accessibility API …
  while also not relying on pixmap comparision like openqa".
  <https://invent.kde.org/sdk/selenium-webdriver-at-spi>,
  <https://community.kde.org/Selenium>,
  <https://develop.kde.org/docs/apps/tests/appium/> [high]
- **It is used on QtWidgets apps in KDE CI.** Dolphin has `appiumtests/`
  (`locationbartest.py`, `columnsviewtest.py`, `searchbartest.py`,
  `filterbartest.py`) and lists `sdk/selenium-webdriver-at-spi` as a runtime
  dependency in `.kde-ci.yml`; the project's own example drives KCalc. Ark has
  none. [high]
- How a run is assembled (`run.rb`, installed as
  `selenium-webdriver-at-spi-run <test.py>`):
  1. re-exec inside `dbus-run-session` unless an a11y bus already exists
     (`USE_CUSTOM_BUS`);
  2. start `at-spi-bus-launcher --launch-immediately` and `at-spi2-registryd`;
  3. re-exec inside a nested compositor:
     `kwin_wayland --no-lockscreen [--virtual] [--width=… --height=…]
     [--xwayland] --no-global-shortcuts --exit-with-session "<self>"`,
     with `KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1`,
     `KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`, `QT_QPA_PLATFORM=wayland`.
     `--virtual` is added when `LIBGL_ALWAYS_SOFTWARE` is set (CI);
     `TEST_WITH_KWIN_WAYLAND=0` skips the compositor;
  4. start the Flask server on `127.0.0.1:4723`, optionally a PipeWire video
     recorder, then run the test.
- The app under test is launched by desktop file id or command line through
  `Gio.AppLaunchContext` with `QT_ACCESSIBILITY=1` and
  `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`.
- Locators: `name`, `description`, `accessibility id` (suffix match on the
  id shown in §4.3), `class name` (the pyatspi string `"[role | name]"`),
  `xpath` over a generated XML dump. Operations: click (AT-SPI action),
  text, value, clear, `enabled`/`displayed`/`selected`, key and pointer
  input through a helper (`inputsynth`) using KWin's fake-input, clipboard,
  screenshot (helper `screenshotter` over KWin's ScreenShot2), and Appium
  image comparison (`compare_images`; needs numpy/OpenCV-style deps).
- Costs: Python (`Appium-Python-Client==4.5.1`, `selenium==4.29.0`, Flask,
  PyGObject, lxml, numpy), Ruby for the launcher, and a C++ build needing
  KWayland, KPipeWire, PlasmaWaylandProtocols. KDE's recommended install is
  `kde-builder selenium-webdriver-at-spi`. Whether it is packaged in nixpkgs
  I did not check. [high for the dependency list; packaging [unknown]]
- Assessment for this project [inference]: it is the KDE-endorsed way to
  drive a KDE app headlessly and would make our KDE tests look like KDE's.
  The same accessibility tree can be reached with far fewer moving parts
  from Rust (`atspi` crate) or `pyatspi`, as §9 did; what the driver adds is
  the nested-KWin harness, input synthesis and the Selenium API.

---

## 5. KDE archive facilities usable as a backend

### 5.1 KArchive (KDE Frameworks, tier 1: depends only on QtCore)

- Classes: `KZip`, `KTar`, `K7Zip`, `KAr`, `KRcc` (all `KArchive`), and
  `KCompressionDevice`, a `QIODevice` filter for GZip, BZip2, Xz, Zstd (since
  5.82) and Lz (since 6.15). Build options `WITH_BZIP2`, `WITH_LIBLZMA`,
  `WITH_OPENSSL`, `WITH_LIBZSTD`. <https://invent.kde.org/frameworks/karchive> [high]
- Model: opening an archive read-only builds a full in-memory directory tree
  (`KArchiveDirectory` / `KArchiveFile`); `KArchiveFile::createDevice()`
  gives a `QIODevice` positioned on one entry, which for ZIP is random access
  by entry. TAR and 7z-solid are inherently sequential. [medium]
- Writing: `KZip` supports `WriteOnly` and `ReadWrite`; in `ReadWrite`,
  appending a file whose name already exists leaves the old data in place and
  repoints the directory ("just read the contents of the appended zip file
  and write it to a new one in QIODevice::WriteOnly mode" is the documented
  way to reclaim space). There is no delete-entry API. [high: `kzip.h`]
- ZIP64 read and write are implemented (`kzip.cpp`). Passwords: `K7Zip` has
  `setPassword`/`passwordNeeded`; I found no password API on `KZip`. [high]
- The API is synchronous and blocking; there is no progress or cancellation.
  A caller wanting a responsive UI runs it on its own thread. [high]
- From Rust: it is a small, Qt-Core-only C++ API, so a shim is modest, and
  libqt6c already projects it (`extras-karchive`: `k7zip kar karchive
  karchivedirectory karchiveentry karchivefile kcompressiondevice kfilterbase
  krcc ktar kzip kzipfileentry`). KArchive is the one framework checked that
  also ships a pkg-config file. [high]
- What it offers over a native Rust ZIP/TAR crate: agreement with what the
  rest of KDE reads and writes, and nothing a user would notice. It is a
  *probe-able alternative*, not a capability gain. [inference]

### 5.2 KIO archive workers (kio-extras 26.12)

`archive/archive.json` declares four protocols, all backed by KArchive:

| Protocol | MIME types | reading | writing | deleting | makedir |
|---|---|---|---|---|---|
| `zip` | `application/zip` | true | **false** | false | false |
| `tar` | tar, +gz, +bz2, +lzma, +xz, +zstd, `x-webarchive` | true | **false** | false | false |
| `sevenz` | `application/x-7z-compressed` | true | **false** | false | false |
| `ar` | `application/x-archive` | true | **false** | false | false |

[high] Note the scheme is **`sevenz:`**, not `7z:`.

Run against a test zip with `kioclient` (kde-cli-tools 6.8.4,
`QT_QPA_PLATFORM=offscreen`) [ran]:

```
$ kioclient ls   'zip:/abs/path/test.zip/dir/'          →  f1.txt f2.txt f3.txt
$ kioclient cat  'zip:/abs/path/test.zip/dir/f2.txt'    →  file 2
$ kioclient stat 'zip:/abs/path/test.zip/dir/f2.txt'    →  NAME, SIZE 7, FILE_TYPE 0100000, MIME_TYPE text/plain, ACCESS 0644, MODIFICATION_TIME …
$ kioclient --noninteractive copy 'zip:/…/test.zip/dir' 'file:///…/out/'   →  extracted 3 files
$ kioclient --noninteractive copy 'file:///…/new.txt' 'zip:/…/test.zip/new.txt'
kioclient: Writing to zip is not supported.
$ kioclient ls 'tar:/…/t.tar.gz/dir/'                    →  works
```

So KIO-over-archives gives listing, stat, read and recursive copy-out with
KIO's own progress and conflict dialogs, as real `KIO::Job`s, and nothing
else. Each `get` re-opens through the worker process; I did not measure
behaviour on large archives. [ran]/[unknown]

### 5.3 Ark's kerfuffle and its plugins

- `libkerfuffle` is installed with `NAMELINK_SKIP` and no headers
  (`kerfuffle/CMakeLists.txt`): a private library, not an API. [high]
- Its plugin metadata is nonetheless a worked design for *runtime backend
  discovery*: each plugin declares MIME types, a priority, whether it is
  read-write, and the executables it needs.

  | Plugin | Priority | MIME types (abridged) | Read-only needs | Read-write needs |
  |---|---|---|---|---|
  | `cli7z` | 180 | 7z, zip | `7z` | `7z` |
  | `clizip` | 160 | zip, jar | `zipinfo`, `unzip` | `zip` |
  | `clirar` | 120 | rar | `unrar` | `rar` |
  | `libarchive` | 100 | tar.* (gz, bz2, xz, zstd, lz4, lzip, lrzip, lzo), 7z | — | — |
  | `cliunarchiver` | 100 | rar | `lsar`, `unar` | (read-only) |
  | `cliarj` | 100 | arj | `arj` | `arj` |
  | `libzip` | (not parsed) | zip | — | — |

  [high; from the `kerfuffle_*.json.cmake` files] `README.packagers` states
  libarchive is the only required backend and lists which CLI tools are
  "RECOMMENDED". Ark's settings have a page to enable/disable and re-order
  plugins (`pluginsettingspage.*`): precedent for "heuristic, but
  overridable".
- `ark --mimetypes` prints what the installed combination supports (23 types
  in the test environment, where `7z`, `unrar` etc. were not installed). [ran]

### 5.4 Probing at runtime

| Facility | Probe | Conf. |
|---|---|---|
| KIO worker for a MIME type | `KProtocolManager::protocolForArchiveMimetype(mime)` (returns e.g. `"zip"`), `KProtocolInfo::isKnownProtocol(scheme)`, `KProtocolInfo::archiveMimetypes(scheme)`; capability flags via `KProtocolManager::supportsWriting(url)` etc. Then a real `KIO::stat` on the root to confirm it *works* on this file | [high] for the API names (`kio/src/core/kprotocolmanager.h`, `kprotocolinfo.h`); the capability-flag functions are [medium] |
| KArchive | link-time: it is a library; presence is a build decision. Working-ness per file: `open(QIODevice::ReadOnly)` and `errorString()` | [high] |
| Ark | `ark --mimetypes`, exit status; `ark --batch` as an external extractor | [ran] |
| CLI tools | `QStandardPaths::findExecutable`, as kerfuffle does | [high] |

### 5.5 KArchive via a shim, or KIO via its job API?

They answer different needs [inference from the above]:

- **KIO** is the facility a KDE user *sees*: URLs in the location bar, jobs in
  the notification area, the standard overwrite/skip dialogs. It is the right
  backend for "copy these entries out to this (possibly remote) URL" and for
  reading an archive that itself lives on `sftp:` or `smb:`. It cannot
  create, add, delete or test.
- **KArchive** is a plain library. It can create and append, but offers
  nothing over a Rust ZIP/TAR implementation except shared behaviour with
  KDE, and it blocks.
- Extraction *destinations* are where KIO earns its place regardless of who
  decodes the archive: writing through `KIO::put`/`KIO::copy` makes
  network destinations work the way they do in Ark and Dolphin.

---

## 6. Headless testing and cross-compiling

### 6.1 Three ways to run headless, compared [ran unless tagged]

| Mode | D-Bus surface | AT-SPI tree | Screenshot | Looks like Plasma | Notes |
|---|---|---|---|---|---|
| `QT_QPA_PLATFORM=offscreen` | yes | **no** | only from inside the process (`QWidget::grab()`; not tried) | style/theme load [not verified visually] | cheapest; good for D-Bus-driven tests |
| Xvfb + `QT_QPA_PLATFORM=xcb` | yes | yes | yes: `magick import -display :N -window root out.png` | **yes** with the env below; no window decorations (no WM) | X11 is no longer a Plasma *session* (6.8) but Qt's xcb plugin still works for apps |
| `kwin_wayland --virtual --width W --height H --no-lockscreen --no-global-shortcuts --exit-with-session "<cmd>"` | yes | yes | via `org.kde.KWin.ScreenShot2` (KWin ≥ 6.8 needs a render device: a DRM node or `/dev/udmabuf`; see the correction below) | yes, with real KWin decorations [not seen: see below] | what KDE's CI uses; flags confirmed by `kwin_wayland --help` on 6.8.4 |

In the sandbox, KWin 6.8.4 started in `--virtual` mode, served Ark as a
Wayland client (`platformName` = `wayland`), and the AT-SPI tree was
readable; but KWin reported "Compositing is not active" and **segfaulted
when `ScreenShot2.CaptureWorkspace` was called**. [ran]

> **Correction, 2026-12-24.** This paragraph originally went on: "I attribute
> this to the missing GL stack for Nix-built Mesa on a non-NixOS host and did
> not diagnose further. A screenshot under nested KWin is therefore not
> verified here." Both halves are superseded by
> `linux-dev-environment.md` §6.3, which diagnosed it from KWin's source at
> v6.8.4 and a gdb backtrace:
>
> - **The cause is not Mesa.** KWin 6.8 composites with OpenGL only (the
>   QPainter backends were removed at v6.8.0), and it creates a render device
>   only from a DRM render node or, for software rendering, from
>   `/dev/udmabuf`. The sandbox kernel has neither (`# CONFIG_UDMABUF is not
>   set`, no `/dev/dri`, no module loading), so no KWin ≥ 6.8 can composite
>   there whatever Mesa is installed. The segfault is `ScreenShot2`
>   dereferencing the missing render device without a null check.
> - **A screenshot under nested KWin is now verified**, with an older KWin:
>   KWin 6.6.6 (which still has the QPainter backend, `KWIN_COMPOSE=Q`) nested
>   in sway gives the application a real Breeze title bar, and
>   `tools/headless-run --desktop kde` does exactly that. What is borrowed
>   from the older release is the decoration's look and KWin's behaviour, not
>   the application's Qt or Frameworks.
> - Still unverified anywhere: KWin ≥ 6.8 on a machine with a GPU or udmabuf,
>   and the `ScreenShot2` route.
>
> Where the two files disagree about the headless session,
> `linux-dev-environment.md` is the later and better-evidenced one.

### 6.2 Getting a Plasma-looking window without a Plasma session [ran]

With these on `QT_PLUGIN_PATH` / `XDG_DATA_DIRS`: plasma-integration 6.8.4
(platform theme plugin, key `"kde"`), Breeze 6.8.4 (widget style), Breeze
icons 6.33.0, qtsvg (Breeze icons are SVG), and

```
XDG_CURRENT_DESKTOP=KDE  KDE_FULL_SESSION=true  KDE_SESSION_VERSION=6
```

Ark under Xvfb rendered with the Breeze style, Breeze metrics, Breeze icons
and no mnemonic underlines. Unsetting those three variables, same plugin
path, produced the Fusion style (smaller rows, underlined mnemonics,
different header and toolbar). I set all three together and did not isolate
which one Qt keys on; `QT_QPA_PLATFORMTHEME=kde` is the explicit override
and was set in the offscreen run. Fonts and colours come from `kdeglobals`
in `XDG_CONFIG_HOME`; an empty config gave Breeze Light defaults.

What the platform theme reads (`khintssettings.cpp`): `kdeglobals` group
`KDE` key `widgetStyle` (default `breeze`, then `oxygen`, `fusion`,
`windows`), group `Icons` key `Theme` (default `breeze`), colour scheme,
toolbar button style, fonts. [high] A test can therefore pin the look by
writing a `kdeglobals` into a scratch `XDG_CONFIG_HOME`.

Where the platform theme is unavailable (other desktops, Windows, macOS),
KDE apps call `KIconTheme::initTheme()` before creating the application and
`KStyleManager::initStyle()` after; both are documented no-ops when the KDE
platform theme is active. [high]

Practical requirements that bit during the experiments [ran]:
`dbus-run-session` needs a session config file (Nix's dbus does not find
`/etc/dbus-1/session.conf` on Ubuntu: pass `--config-file`); a private
`XDG_RUNTIME_DIR` with mode 0700; `HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME`
pointed at a scratch dir so runs do not share state.

### 6.3 Cross-compiling a Qt 6 / KF6 app for Linux from macOS or Windows

Stated frankly: **nobody in KDE does this, there is no supported path, and
every option that puts C++ in the build inherits Qt's cross-compilation
requirements.** What those are:

- Qt's rule: build-time tools (`moc`, `rcc`, `uic`, and for KDE
  `kconfig_compiler`, `qdbusxml2cpp`) must run on the *host* and match the
  *target* Qt version; CMake needs `QT_HOST_PATH` pointing at a host Qt, a
  toolchain file, and a target sysroot containing Qt and KF6 headers and
  libraries. <https://doc.qt.io/qt-6/cross-compiling-qt.html>,
  <https://doc.qt.io/qt-6/cmake-variable-qt-host-path.html> [high]
- So from macOS you need: a macOS build of Qt's host tools at the target's
  exact Qt version; a Linux sysroot (a distro's `-dev` packages unpacked, or a
  Nix closure) for each target architecture; a cross C++ compiler and linker
  (clang + lld with `--target` and `--sysroot`, or `zig c++`); and the
  discovery step (`qmake -query`, CMake config files) made to answer for the
  target rather than the host. [inference from Qt's rule]
- How each binding copes:
  - cxx-qt finds Qt by running `qmake`; its source comments describe the
    Yocto pattern (a host-runnable `qmake` configured for the target sysroot).
    Workable, but you must manufacture that `qmake`. It always needs `moc`.
    [high for the mechanism: `crates/qt-build-utils/src/installation/qmake.rs`]
  - `cmake-package` (KF6 discovery) runs CMake; whether it honours a
    toolchain file/sysroot is [unknown].
  - A MIQT-style or hand-written shim that avoids `Q_OBJECT` needs **no moc
    and no rcc**: only a cross C++ compiler and the sysroot. That is the
    smallest host-tool footprint of the C++ options. [high that no moc is
    needed: libqt6c's generated code; the rest is inference]
- Nix: `pkgsCross` for Qt 6 / kdePackages is not something to rely on. A
  nixpkgs KDE maintainer's commit message says CMake cross-compilation
  "continues to be very scuffed"; cross builds wire `QT_HOST_PATH` by hand.
  [low: undated commit messages seen through a search]. From macOS, Nix's
  practical answer is a Linux builder VM, which is native compilation in a VM.
- Containers: a Linux container on macOS (Apple silicon → `aarch64-linux`
  natively, `x86_64-linux` under emulation) or Windows (WSL2) builds the KDE
  frontend natively. This is what works today. It is not cross-compilation in
  the sense the brief hopes for, and should be reported as such.
- A structural mitigation worth litigating [design observation, not a
  finding]: if every line of C++ lives in one separately built shared library
  with a pure C ABI, the Rust crate graph has no C++ in it and cross-compiles
  to `*-unknown-linux-gnu` like any Rust program; only the shim needs a real
  Qt toolchain, and it can be built once per architecture in a container (Qt
  6 and KF6 promise backward binary compatibility within the major version
  [medium]). The KDE frontend then *links* against a `.so` it does not
  build. Cost: a second artifact and a version contract between the two.
- The KDE direction of travel is the reverse (build KDE apps *for* Windows,
  macOS, Android with Craft, natively on those hosts). [medium]

Also relevant to "is it a citizen": the things a KDE app *installs* besides
its binary are `org.<domain>.<app>.desktop`, AppStream metainfo, icons,
`.rc` under `kxmlgui5/<app>/` (or in a Qt resource), gettext `.mo`
catalogs, optional `kio/servicemenus/*.desktop`, optional D-Bus `.service`,
optional `.notifyrc`, and any plugins of §1.4. KDE projects get these from
ECM's CMake modules (`KDEInstallDirs`, `ki18n_install`, `ecm_install_icons`).
A Cargo-driven build has to reproduce the install layout itself. [high for
the list (Ark's `app/CMakeLists.txt`); the last sentence is inference]

---

## 7. Options for the KDE frontend

No winner is picked here; `docs/decisions/motions/04-kde-frontend.md` is the
place. Estimates of C++/QML volume are **my estimates**, given with their
basis, and should be treated as [low] until someone builds a spike.

Common to A, B, C: QtWidgets + KXmlGui, the `.rc` generated from the central
definition as a file, actions as `QAction`s in a `KActionCollection`, a
Rust-backed `QAbstractItemModel` under a `QTreeView`, Rust jobs wrapped as
`KJob`s, D-Bus either through QtDBus or `zbus`. These are what Ark and
Dolphin are.

### Option A: hand-written, generic C++ shim with a C ABI

A small C++ library exposing *semantic* entry points (create a KXmlGui
window from an rc path; register an action with name/text/icon/shortcut and
a callback; a model class whose virtuals forward to a Rust vtable; start a
`KJob` proxy; run a `KConfigDialog` from a schema).

- **C++ volume:** estimate 1,500–4,000 lines. Basis: Ark's whole UI is about
  6,700 lines; libqt6c's generated wrapper for `QAbstractItemModel` alone is
  4,104 lines but projects every method, where a semantic shim projects a
  dozen. No QML.
- **Build:** `cc` crate from `build.rs`, or CMake. If the shim avoids
  `Q_OBJECT` (functor connects, plain virtual overrides, as MIQT proves is
  sufficient) it needs no moc. KF6 discovery needs CMake config files:
  `cmake-package`, a CMake-built shim, or hard-coded
  `include/KF6/<Module>` + library names.
- **For:** smallest FFI surface; each crossing can be shaped for Rust
  (user-data pointers, bulk row fetches, UTF-16 without re-encoding); no
  dependency on a binding project's churn; makes the "one prebuilt `.so`"
  cross-compilation mitigation of §6.3 natural; nothing forces a C++ type
  into Rust signatures.
- **Against:** it is hand-written platform-language code, the thing VISION
  says must be "justified each time and kept generic"; the line between a
  generic shim and UI logic in C++ will be under constant pressure (dialogs
  are where it will leak: extraction dialog, properties, settings pages);
  every new widget the realiser wants is a shim change; memory-ownership
  rules across the boundary are ours to get right and nobody else tests them.
- **Risks:** shim growth; Qt object lifetime (parent ownership vs Rust
  ownership) bugs that only show at teardown.

### Option B: machine-generated C ABI (libqt6c, or MIQT's generator run by us) + `bindgen`

Rust calls the generated C functions for Qt and KF6 directly; the "shim" is
generated, not written.

- **C++ volume:** zero hand-written for everything libqt6c covers (which
  includes KXmlGui, KConfigWidgets, KIO, KJobWidgets, KArchive, QtDBus). A
  gap list is small today: `KDBusService` (replaceable by a few D-Bus calls
  from Rust). Generated C++ compiled: only the classes used.
- **Build:** not Cargo-native today. Vendoring a pinned libqt6c revision and
  compiling a selected subset of its `.cpp` files with `cc`, plus `bindgen`
  over the matching headers, is plausible and untested. Its own build is Zig.
- **For:** the closest thing to "AppKit from Rust via the Objective-C
  runtime" that Qt has: the full toolkit, no platform-language code written
  by us, no moc, and the realiser can use any widget without a shim change;
  MIT; actively maintained and tracking Qt 6.12; the upstream generator
  (`cmd/genbindings`) can be pointed at additional libraries.
- **Against:** the API is C-shaped and low-level (`void*` everywhere,
  per-call UTF-8↔`QString` conversion, heap-allocated return values, no
  user-data in override callbacks); a safe Rust layer over it is real work
  and is, in effect, writing the missing `qt_widgets` crate for the subset we
  use; one maintainer; three breaking revisions in the last quarter;
  compile time and binary size of generated wrappers; "even with the
  override set, the base class implementation can still be called by Qt
  internally" and "some C++ idioms … were omitted" are unquantified.
- **Risks:** bus factor; a needed method turns out to be among the omitted
  ones (mitigation: a tiny hand-written supplement, converging on A); FFI
  chattiness in the item model hot path; whether generated code builds
  cleanly against the KF 6.33/Qt 6.12 a given distro ships is [unknown].
- **Variant B′:** fork/run the MIQT generator ourselves to emit exactly the
  classes we want with a Rust-friendlier projection (user-data pointers,
  UTF-16). More control, more to own.

### Option C: cxx-qt for QtWidgets + KXmlGui

Use cxx-qt's `extern "C++Qt"` to declare the widget and KDE classes we need,
`#[base = QAbstractItemModel]` for the model, `cxx-kde-frameworks` for
`KAboutData`/`KCrash`/`KI18n`.

- **C++ volume:** estimate 300–1,000 lines of helper headers (constructors
  and by-value Qt types that cxx cannot express, e.g. `QIcon`,
  `QKeySequence`, `QAction` creation, `QList<QAction*>`), plus Rust bridge
  declarations for every method used, which are not C++ but are per-method
  boilerplate. No QML.
- **Build:** Cargo-only, well trodden (`cxx-qt-build` handles moc, linking,
  Qt discovery through `qmake`); KF6 via `cmake-package` as
  `cxx-kde-frameworks` already does.
- **For:** type-safe bridge checked at compile time on both sides; signals,
  properties, QObject subclassing and cross-thread queuing are solved and
  maintained by KDAB; it is what KDE's own Rust documentation and
  `cxx-kde-frameworks` use, so KDE-side work (if it grows KXmlGui/KIO
  bindings) would be directly usable; the model story is exactly its
  maintainers' stated use case.
- **Against:** its maintainers explicitly do not want to bind widgets, so
  that half is ours and off the project's tested path; cxx's restrictions
  (no constructors, opaque types behind `Pin`/`UniquePtr`) make widget-heavy
  code verbose; pre-1.0 with three breaking releases in twelve months; moc
  is always in the build (host-tool requirement for cross-compiling); KDE
  itself notes the Rust/KDE binding strategy may be reshaped by Qt Bridges.
- **Risks:** API churn; accumulating a private widgets binding that
  duplicates what Option B gets generated.

### Option D: QML + Kirigami, QML generated from the central definition

Rust exposes models and actions as QObjects (cxx-qt, or Qt Bridge for Rust);
the realiser emits QML text (Kirigami `ApplicationWindow`, pages, actions).

- **C++/QML volume:** C++ near zero; QML is generated, but generated QML is
  still UI definition in the platform's language, and hand-written QML
  delegates for the entry list are likely (estimate: a few hundred lines).
- **Build:** Cargo-only is the documented path for both cxx-qt and Qt Bridge.
- **For:** it is what KDE recommends for new apps and where KDE's Rust effort
  is pointed; least C++; both binding projects treat it as their primary use
  case; a QML realiser has the least friction with a declarative central
  definition; convergent/mobile comes along.
- **Against:** it is **not what Ark and Dolphin are**, which is the owner's
  stated reference. As of today a Kirigami app lacks, by KDE's own tracking
  issue, user-customizable toolbars, dockable panels, the standard file view
  and recent files; the command bar and shortcut editor exist only via
  Kirigami Addons/`kirigami-app-components`, which are new. Kirigami desktop
  apps do not present the traditional menubar structure, so "feels like
  Dolphin" is at risk in exactly the corners a long-time user pokes at. The
  free D-Bus surface of §4.1 (KMainWindow, action objects) and the
  action-name accessibility ids come from KXmlGui and would not exist.
  Whether Qt Quick's `TreeView`/`TableView` matches `QTreeView` for a
  100k-row multi-column tree with keyboard navigation, column resizing and
  type-ahead is [unknown] and would need a spike.
- **Risks:** building on Kirigami pieces that are explicitly experimental;
  ending up Kirigami-assed rather than Dolphin-assed.

### Cross-cutting observations (not a recommendation)

- The `.rc` format, `KStandardAction` names and `ui_standards.rc` are a
  ready-made *target vocabulary* for the abstract definition on this
  platform, whichever of A/B/C is chosen.
- A, B and C are not exclusive along the boundary: e.g. cxx-qt for the model
  only, a C-ABI for the rest; or B with a few hand-written supplements.
- Several KDE integrations need no Qt at all and can be pure Rust over
  D-Bus (`zbus`): `org.freedesktop.Application`, the Ark drag/clipboard
  extract interfaces, the job view protocol.

---

## 8. Unknowns and things to falsify

- Whether libqt6c's generated C++ compiles and links against KF 6.33 / Qt
  6.12 as distros ship them, from a Cargo `build.rs`, and what a
  hello-`KXmlGuiWindow` costs in build time and binary size. **The single
  most decision-relevant spike.**
- Real cost of `QAbstractItemModel::data()` across each FFI style at 100k and
  1M rows, with and without a proxy model.
- Whether `QT_QPA_PLATFORM=offscreen` + `QT_QPA_PLATFORMTHEME=kde` actually
  applies Breeze (I confirmed the app runs and answers D-Bus, not what it
  drew). `QWidget::grab()` from inside our app would settle it.
- ~~A working nested-KWin screenshot (failed here for GL reasons).~~ Settled
  2026-12-24, and the stated reason was wrong: see the correction in §6.1
  and `linux-dev-environment.md` §6.3 (KWin ≥ 6.8 needs a DRM node or
  `/dev/udmabuf`; KWin 6.6 nested in sway works and is what
  `tools/headless-run --desktop kde` uses).
- Which env var makes Qt select the `kde` platform theme (I set three).
- `Q_MOC_OUTPUT_REVISION` stability across Qt 6 minors, i.e. whether
  checked-in moc output is viable. Not researched.
- Whether `cmake-package` supports cross builds.
- The property keys of `org.kde.JobViewV3.update`.
- Wayland session restore for a KXmlGui app on Plasma 6.8: what, if
  anything, the app must do beyond `KMainWindow::restore()`.
- The current HIG text on menubar visibility defaults (seen only second-hand).
- nixpkgs packaging status of selenium-webdriver-at-spi.
- Qt Quick `TreeView` behaviour at scale, and what Kirigami Addons' table
  components offer.
- I did not verify cxx-qt issue #143's wording first-hand (GitHub's web UI was
  reachable only through a search summary; the README footnote, which says the
  same thing, was read directly).

---

## 9. What was run (so it can be repeated)

Environment: Ubuntu 24.04 container, root, no display, no GPU. Packages
substituted (not built) from the nixpkgs-unstable cache at the revision in
the table: `kdePackages.{ark,kcalc,kwin,breeze,breeze-icons,
plasma-integration,qttools,kio,kio-extras,kde-cli-tools,qtwayland,qtsvg,
karchive,kiconthemes,qtbase}`, `at-spi2-core`, `dbus`, `xorg.xvfb`,
`imagemagick`, `python3Packages.{pyatspi,pygobject3}`, `mesa`. `PATH`,
`XDG_DATA_DIRS` and `QT_PLUGIN_PATH` were assembled by hand from the store
paths (local Nix *builds* fail in this sandbox, so no `buildEnv`).

Common prelude for every run:

```sh
export HOME=$PWD/home XDG_RUNTIME_DIR=$PWD/run            # run/ is mode 0700
export XDG_CONFIG_HOME=$HOME/.config XDG_CACHE_HOME=$HOME/.cache
dbus-run-session --config-file=<dbus>/share/dbus-1/session.conf -- bash script.sh
```

1. **D-Bus surface (§4.1).** `QT_QPA_PLATFORM=offscreen XDG_CURRENT_DESKTOP=KDE
   KDE_FULL_SESSION=true KDE_SESSION_VERSION=6 QT_QPA_PLATFORMTHEME=kde
   ark data/test.zip &` then `qdbus`, `qdbus org.kde.ark-$PID`,
   `qdbus org.kde.ark-$PID /ark/MainWindow_1`, `… org.kde.KMainWindow.actions`,
   `qdbus org.kde.ark-$PID /org/kde/ark`, `… /DndExtract/1`,
   `… /ark/MainWindow_1/actions/options_configure_toolbars`.
2. **Screenshots (§6.2).** `Xvfb :77 -screen 0 1280x800x24 &`,
   `DISPLAY=:77 QT_QPA_PLATFORM=xcb` + the three KDE variables, `ark
   data/test.zip &`, `magick import -display :77 -window root a.png`; then
   `qdbus … org.kde.KMainWindow.activateAction options_configure_keybinding`
   (timed out with `NoReply`; second screenshot shows the shortcuts dialog).
   Repeated with the three KDE variables unset: Fusion style.
3. **AT-SPI (§4.3).** `<at-spi2-core>/libexec/at-spi-bus-launcher
   --launch-immediately &`, app started with
   `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`, then a 25-line `pyatspi` script
   walking `pyatspi.Registry.getDesktop(0)` printing role, name, action
   names and `accessibleId`. Offscreen: 0 applications. xcb: 197 lines to
   depth 9. Wayland under KWin: application present.
4. **Nested KWin (§6.1).** `KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1
   KWIN_WAYLAND_NO_PERMISSION_CHECKS=1 LIBGL_ALWAYS_SOFTWARE=1 kwin_wayland
   --virtual --width 1280 --height 800 --no-lockscreen --no-global-shortcuts
   --exit-with-session "bash inner.sh"`; inner script ran Ark with
   `QT_QPA_PLATFORM=wayland`, read `platformName` and
   `org.kde.KWin /KWin supportInformation`, and (in a separate run) called
   `org.kde.KWin.ScreenShot2.CaptureWorkspace` with a pipe fd from Python/Gio,
   at which point KWin segfaulted (with and without `KWIN_COMPOSE=Q`, with and
   without Nix Mesa's EGL vendor file exported).
5. **KIO archive workers (§5.2)** and **Ark CLI (§1.3)**: the `kioclient`
   commands quoted there; `ark --help`, `ark --mimetypes`.
6. **pkg-config vs CMake (§3.4).** `find <kxmlgui|kio|karchive|kconfig -dev
   outputs> -name '*.pc'`.
7. **Registry metadata.** `curl https://crates.io/api/v1/crates/<name>` for
   every crate version and date quoted; `https://invent.kde.org/api/v4/…` for
   project and issue metadata; `kwin_wayland --help`.

## Instances, windows and what Quit ends: is there a KDE guideline?

As of 2026-12-25. Asked by the owner after decision 0021 ruled that Quit on KDE
ends every window.

**There is no current guideline.** [high] The KDE HIG pages read (home,
`kde_app_design`, `simple_by_default`, `powerful_when_needed`, `layout_and_nav`,
`displaying_content`; not read: `getting_input`, `status_changes`,
`text_and_labels`, icons, accessibility) say nothing about one instance or
several, a second window, or what Quit ends as against Close. The nearest
sentences: "Don't put standard app and window management actions like "Quit"
and "Minimize" in a hamburger menu" (<https://develop.kde.org/hig/layout_and_nav/>);
"Don't keep running in the background as a System Tray icon when closed"
(<https://develop.kde.org/hig/simple_by_default/>); mutable tabs are "used for
documents or editable views", and "tab views scale poorly beyond 4 or 5 tabs"
(<https://develop.kde.org/hig/displaying_content/>).

**The one KDE text that defines the terms is an archived proposal** and it
declines the question. The Visual Design Group's NWI page (last edited
2020-07-02, under "Archive";
<https://community.kde.org/KDE_Visual_Design_Group/Archive/NWI>) defines an
application instance as a window: "For this page, an instance is **not** the
same as a process", and "application instances need not belong to the same
process". Its shortcut table gives Ctrl+Q as "quit current application
instance", and it says outright that it "does not address the question whether
"quit application" should exit only the active window".

**What the applications and the framework do instead** [high unless marked]:

- `KDBusService`'s default is `Multiple`: each launch is a process of its own
  unless the application asks for `Unique`
  (<https://lxr.kde.org/source/frameworks/kdbusaddons/src/kdbusservice.h>, read
  through a search engine's copy; the page itself returned nothing when fetched).
- Dolphin: "Keep a single Dolphin window, opening new folders in tabs" is off
  by default, and "If not enabled, the new folders will be opened in new
  instances of Dolphin"
  (<https://docs.kde.org/trunk_kf6/en/dolphin/dolphin/configuring-dolphin.html>).
- Ark is one process for each window (above, "Single-instance"). Okular keeps
  several windows in one process and its Quit still closes one; Dolphin's Quit
  closes one; Gwenview's closes all (decision 0021, "What was checked").
- Plasma's task manager offers to start another instance of an application
  unless its desktop file says it has a single main window
  (`SingleMainWindow`, formerly `X-GNOME-SingleWindow`;
  <https://gitlab.freedesktop.org/xdg/xdg-specs/-/merge_requests/53>,
  <https://bugs.kde.org/show_bug.cgi?id=429428>). [medium: from the bug and the
  merge request, not from reading libtaskmanager]

So on KDE "a window is an instance to its user, whatever the processes are" is
a convention of the file and document applications and not a rule anyone wrote
down. For comparison, GNOME did write its answer down: Ctrl+W "Closes the
current tab or window", Ctrl+Q "Closes the app, including all its windows"
(<https://developer.gnome.org/hig/reference/keyboard.html>).

To falsify: find a HIG page, or a KDE policy on community.kde.org newer than
2020, that says what Quit ends.

## Extracting on KDE: the button, the folder, the job, its questions

As of 2026-12-26, for roadmap package M2.J. Read, not run, but where it says so: Ark 26.12.0, KIO, KJobWidgets,
KWidgetsAddons and KConfigWidgets 6.33.0. The rules drawn from it are in `crates/diogenes-idiom-kde/src/standard.rs`.

**One button for one icon.** [high] Ark's toolbar has one action to extract, `extract`
([ark_part.rc](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/ark_part.rc)), and a menu drops from it: "Extract To…",
then the folders used lately (`Part::updateQuickExtractMenu`,
[part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp)). "Extract All" has the same icon and is in the menu bar alone. Ark
gives the `QAction` a menu with `setMenu`, and so its entry in the menu *bar* is a submenu too.

`KToolBarPopupAction` does without that. "menu() is null on this action by default and using setMenu() will effectively turn this action into
a regular action with a submenu"
([ktoolbarpopupaction.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/ktoolbarpopupaction.h)): its `popupMenu()` is on the button
only, and its default mode, `MenuButtonPopup`, is a button with an arrow beside it. No `.rc` can write such a menu.

Our three share an icon by the definition. The rule: what would be on the toolbar as an icon alone, and whose icon another button in the
same section has with its text, drops down from that one. So "Extract Here" has "Extract To…" under its arrow, and "Extract All…", which acts on
something else, keeps a button with words.

**The folder dialog.** [high] Ark's is its own: a `KFileWidget` in a `QDialog` with its options beside it, titled "Extract", its button
"Extract" ([extractiondialog.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/extractiondialog.cpp)). We have no options yet and
use `QFileDialog`, titled "Extract To" or "Extract All". **A gap:** its button has KDE's word for choosing a folder. `QFileDialog::setLabelText` could change
that, but there is nothing to write: the definition has "Extract All", "Extract Here" and "Extract To", and no bare "Extract". What is
wanted is a word for the verb by itself, on the action or the operation, and then a field for it in `KdeFileDialogPlan`. When M3 adds
options, the dialog is `FileWidgetWithOptions`, which has the same gap. **Closed on 2026-12-26** (0042): an operation has a `verb`, and the button says "Extract", as Ark's does. The title is "Extract Selection" or "Extract All".

**A job.** [high] Ark registers each job with two trackers, `KIO::getJobTracker()` and its own strip in the status bar (`Part::registerJob`). It
describes it with a title and two labelled values, "Archive" and "Destination"
([jobs.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/jobs.cpp), line 558). `KDynamicJobTracker::registerJob` decides *for each job as it is registered*
whether Plasma's job view or `KWidgetJobTracker`'s window shows it
([source](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/kdynamicjobtracker.cpp)). Both wait 500 ms before
they show anything. The job's property `immediateProgressReporting` ends that wait for Plasma's; the window's has no such way out.

**`KJob::infoMessage` in that window.** [high] It is not seen, as of 2026-12-26 with KDE Frameworks 6.33: `ProgressWidget::infoMessage` writes it into the label for the speed, which is hidden until somebody
presses the window's arrow (`setDetailsVisible`; [kwidgetjobtracker.cpp](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kwidgetjobtracker.cpp)). Run: an extraction that waits, without a job-view
server; the accessibility tree has the label with our words as `not-showing`. So without Plasma only the row in our own window says that a job waits, for an answer or for others. Plasma's job view is sent the message; what it does with it was not looked at.

**How it ended.** [high] `KWidgetJobTracker`'s window closes when the job is done, failed or not, unless the user ticked "keep open" (`ProgressWidget::deref`,
[source](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kwidgetjobtracker.cpp)). So without Plasma a failure would leave no trace. Ark shows a
`KMessageBox::error` (`slotExtractionDone`), beside what Plasma says; so does the plan. KDE has no way to say that a job was
done but for some things, and nothing was found that does. The sentence and the box for that are ours.

### Ctrl+E in Ark

As of 2026-12-26, for 0019 D16. Ark 26.12.0, tag `v26.12.0` (commit `5ff6bfcc`), read; and run, headless as in `ui-side-looked-at.md`, on a zip of three files and a folder. "part" is `part/part.cpp`
([source](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp)), "dialog" is `kerfuffle/extractiondialog.cpp`.

**Two commands, and neither changes its name.**

| | `extract` | `extract_all` |
|---|---|---|
| Called | "&Extract" (part 396) | "E&xtract All" (part 389) |
| Keys | **Ctrl+E** (part 398) | **Ctrl+Shift+E** (part 392) |
| Does | opens the extraction dialog (part 400, 1136) | clears the selection, then the same (part 1127–1134) |
| Where (`ark_part.rc` 9, 22, 35, 52) | File, toolbar, context menu; and the hamburger menu (`app/mainwindow.cpp` 345) | Archive |

- **What the dialog says of the selection.** With a selected row there is a group "Extract" with "Selected files only", which is checked, and "All files" (part 1146–1148; dialog 207–221). Without one there is neither, and it is headed "Extract All Files" (dialog 73–75). So Ctrl+E asks first, and
  the selection is what it *offers*. **[ran]**: with nothing selected, "Extract All Files"; with one row and with two, "Selected files only" checked. Accepted with the folder and `a.txt` selected, those two came out, the folder with what is in it, and no others.
  Ctrl+Shift+E with these two selected: "Extract All Files", and nothing is selected any more.
- **It also asks** for the folder, beginning with the archive's (part 1154), for a subfolder, checked if the archive has several things at its top (part 1150; dialog 158–161), and three options. Its title and its button say "Extract" either way (dialog 40, 57).
- **"The selection"** is `selectionModel()->selectedRows()`: rows that are selected, and not the row that only has the keyboard. A folder stands for what is in it (`addChildren`, part 1188). No files at all means everything (`kerfuffle/jobs.cpp` 550).
- **While the archive is being read** both are disabled, so the keys do nothing (part 477–478, `m_busy` from part 929), the list is disabled too (part 935) and gets its rows at the end (`DoNotNotifyViews`, `part/archivemodel.cpp` 426). Nothing can be selected then.
- **What drops down** from either, on the toolbar and as a submenu in the menus: "Extract To…", which opens the same dialog as its parent, and the folders used last, to which it extracts at once what is selected, or everything (part 618–696). None of these has keys.
- A text that follows the state is no stranger to Ark: "Add Comment" is "Edit Comment" where there is one (part 505).

**Ours, beside it** (rule `kde.action.selection-else-everything`): "Extract…" in Edit with Ctrl+E, "Extract All…" in Archive with Ctrl+Shift+E. Where it differs:

| Ark | Ours | Why |
|---|---|---|
| The dialog offers "Selected files only" and "All files" | no choice: with a selection it is that. The folder dialog's title says "Extract Selection", or "Extract All", and its button "Extract" | the plan's file dialog has a title and a button and no options that change what is worked on. Everything is Ctrl+Shift+E |
| "Extract All" clears the selection | it stays, and is not looked at | Ark's dialog reads the selection whoever opens it. Ours is a command whose parameter is "everything" |
| Neither name has "…" | both do | the guidelines: whatever always needs an answer (`kde.wording.ellipsis`) |
| Nothing while the archive is being read | with nothing selected, everything, as "Extract All…" does then. With rows selected nothing, as in Ark | our list fills while it is read, and a job for everything needs no list (0025 no. 10, for the selection) |
| The toolbar's button is "Extract" | "Extract All" and "Extract Here", from which "Extract…" drops down | 0019 D16 is about the keys and the menus |
| A subfolder is offered | none | roadmap package M5.B |

To falsify: select a row in a newer Ark, press Ctrl+E, and look for "Selected files only".

### The questions of a job

KIO has a dialog for two of the three, and they fit nearly:

| | The dialog | What fits | What does not |
|---|---|---|---|
| a name is taken | [`KIO::RenameDialog`](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp), as Ark's `OverwriteQuery` | Skip, Overwrite, and "Apply to All" for either; Rename, which gives the name typed (`newDestUrl()`), and with "Apply to All" lets one be found (`Result_AutoRename`) | it has no place to say why a name would not do. **"Overwrite older files"** (`Result_OverwriteWhenOlder`) is there whenever two modification times are given |
| a password | `KPasswordDialog`, as Ark's `PasswordNeededQuery` | the prompt, and `showErrorMessage` after a wrong one | |
| an entry failed | [`KIO::SkipDialog`](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/skipdialog.cpp) | Retry, Skip, Skip All | it is documented as `\internal`, though exported and with a header; no "Retry All" |
| whether to go ahead (0036) | `KMessageDialog`, a warning, as before something is destroyed | Return and Escape both on "Cancel"; the text is plain | KDE has nothing for it: Ark refuses |

So the plan gives the first no times (nor just one: given only the source's, the dialog says "The source is **more recent**", whatever it
is; seen 2026-12-26, KIO 6.33.0). Until 2026-12-26 it also had `RenameDialog_NoRename`, since a job could not be told a name; now it can (0028 item 6). A name that is refused is explained in a message box
before the dialog comes again. `newDestUrl()` turns a typed `/` into U+2044 (`KIO::encodeFileName`), so on KDE `a/b` is one name with a look-alike in it, and is not refused.

*Cancel.* All three have it, and both of KIO's have it beside "Skip". There it stops the whole copy: `cancelPressed()` is `done(Result_Cancel)`, and 0 is also what
`QDialog::reject()` returns, so Escape and Cancel cannot be told apart from outside. The plan has Cancel stop the job in those two, and in the password dialog skip
what is locked, because there it is the only way to say "I do not know it" (0018 amendment 1).

*What is shown as the source.* The dialog writes the path of `src` over the preview. For a file that is staged, that is its place in the staging folder and not in the
archive. Ark passes a URL of the KIO worker `ark` for this reason, and then has no size and no date. Looked at on 2026-12-26: a URL `ark:<archive>/<entry>` and a size
can be given together, and so the plan has it. The dialog then prints "Unknown protocol 'ark'" where that worker is not installed, and shows the icon of the type for a preview.

*Which entry failed* `SkipDialog` does not say by itself: it shows the text it is given, under the title "Information". So the text begins with the entry's name.

*Trust.* `SkipDialog` and the paths of `RenameDialog` are `Qt::PlainText`. The prompt of `KPasswordDialog` is `Qt::RichText`
([kpassworddialog.ui](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kpassworddialog.ui)), and an archive names its entries as it likes: escape what goes in.

### What Plasma receives for a job

As of 2026-12-26, KDE Frameworks 6.33.0 and 6.26.0, by experiment: the app under `tools/headless-run --desktop kde` with `tools/headless/job-view-server.py`, which owns
`org.kde.kuiserver` and `org.kde.JobViewServer` and writes down what it is sent. `cargo xtask verify kde` repeats it (scenarios `job-in-plasma-s-list` and
`job-cancelled-in-plasma-s-list`); one log is `docs/milestones/m2/kde-job-with-plasma.jsonl`. **What Plasma makes of it is read from its source and was not seen.**

- `requestView("me.qyriad.Diogenes", 3, …)`, half a second after the job began: `title`, `descriptionLabel1`/`Value1` (the archive), `descriptionLabel2`/`Value2` (the folder),
  `destUrl`, `immediate`. 3 is `Killable | Suspendable`.
- `update` about ten times a second: `percent`, `processedBytes`, `totalBytes`, `processedItems`, `totalItems`, `elapsedTime`, each only when it has changed.
- `terminate(0, "")` at the end of a job that is done, and `terminate(1, "")` (`KJob::KilledJobError`) of one that was cancelled, whoever did it.
- The app closing its windows, or being asked to quit over the bus, changes none of this.
- KIO's tracker also asks for the computer to stay awake: it prints `Failed to inhibit suspend` where `org.freedesktop.PowerManagement.Inhibit` is not there (seen; 0004 Deferred 2).

Without that server `KDynamicJobTracker` shows a window of its own, also half a second in (seen). It has no parent, and can cover a question that was asked before it came.

### Cancel

What `KJob::doKill` should return for a job that needs a while to stop. Run with `crates/diogenes-kde-toolkit/examples/kde-job.rs` on 2026-12-26, KF 6.33.0:

| Cancelled by | `true` | `false` |
|---|---|---|
| the server's `cancelRequested` | `terminate(1, "")` at once | nothing at all; updates go on, and `terminate(0, "")` at the end. Plasma itself drops the entry after 2 s with "failed to respond" ([job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/v6.6.0/libnotificationmanager/job_p.cpp)) |
| Cancel in KDE's window | the window goes, the job is over for KDE | the window goes, the job runs on, and nothing shows it |
| closing KDE's window by its title bar | the same as Cancel | **the app crashes** at the next word about the job (status 139): the tracker keeps a pointer to the widget |

So it is `true`. As the `KJob` is over at once then, and its `QEventLoopLocker` with it, the process would end before the worker had cleaned up. A second `KJob`, registered with no
tracker, takes its place until the real job has ended.

To falsify: run the example with `false`, close the window by its title bar, and wait for the next update.

### The context menu

Ark's begins with the hamburger menu (`Part::slotShowContextMenu`: `insertIntoMenuBefore`), "only … visible in the menu if both the menu bar and all of
this QWidgetAction's createdWidgets() are invisible"
([khamburgermenu.h](https://invent.kde.org/frameworks/kconfigwidgets/-/blob/v6.33.0/src/khamburgermenu.h)). It is the way back for somebody who has hidden both.

To falsify: open an encrypted zip in Ark and press Escape in each dialog; extract twice into one folder; and hide Ark's toolbar and menu bar and right-click.

### Telling somebody that what they asked for was not done

As of 2026-12-26, KDE Frameworks 6.33.0, Qt 6.12.1. What Diogenes makes of it: `refusals` in `plans/kde/outline.txt`.

- **Ark** says of a batch that failed: `KMessageBox::error(nullptr, …)`, one after another as each fails, "There was an error while extracting *file*: *why*"
  ([batchextract.cpp](https://github.com/KDE/ark/blob/master/app/batchextract.cpp), read). The guidelines speak of an inline message for what "should get the user's attention but not interrupt their current task", and of no
  message box ([status changes](https://develop.kde.org/hig/status_changes/)); without a window there is no page to put one in.
- `KMessageBox::errorList` is a `KMessageDialog` with `setListWidgetItems`, run with `exec()`; ours is the same class, shown with `open()`. The list is a `QListWidget`: its items are plain text and are not wrapped. The box grows with the
  longest, to 85 % of the screen, and scrolls sideways beyond that ([kmessagedialog.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagedialog.cpp)). Forty of them with long paths: `docs/milestones/m2/kde-refused-forty-at-once.png`.
- Without a title the error kind has KDE's own, "Error". Return and Escape both press "OK". It plays a sound, and says "Failed to play sound" where there is no sound card.
- **A box without a parent keeps the process**, and its closing ends it if it was the last window (`WA_QuitOnClose`). Verified by experiment: `crates/diogenes-realise-kde/tests/refusals.rs`.

## Tabs: what Dolphin and Konsole do, and what ours do

As of 2026-12-26. Read at v26.12.0 (Dolphin, Konsole) and v6.33.0 (Frameworks); not run. Ours was run on Qt 6.12.1 with KF
6.33.0 under nested KWin 6.6.6, and its tests on Qt 6.11.3 with KF 6.26.0 too.

**The question before several tabs close** [high]:

| | Dolphin | Konsole |
|---|---|---|
| where | `closeEvent` ([dolphinmainwindow.cpp 631](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp#L631)) | `queryClose` ([MainWindow.cpp 824](https://invent.kde.org/utilities/konsole/-/blob/v26.12.0/src/MainWindow.cpp#L824)) |
| not asked | at the end of the session (`isSavingSession`); if tabs are remembered | at the end of the session |
| title | "Confirmation" | "Confirm Close" |
| text | "You have multiple tabs open in this window, are you sure you want to quit?" | "There are %1 open terminals in this window. Do you still want to quit?" |
| buttons | "Quit Dolphin" (the default), "Close Current Tab", Cancel | "Close Window", "Close Current Tab", Cancel |
| "Do not ask again" is kept in | its own setting `ConfirmClosingMultipleTabs` | `KMessageBox`'s, as `CloseAllEmptyTabs`, and `CloseAllTabs` where a process runs |
| and what then happens | the window closes, whichever button it was checked with, Cancel included | what was answered: checked with "Close Current Tab", the window's button closes one tab from then on; not kept with Cancel |

Ours has Konsole's title and buttons, and Dolphin's text with "quit" put right. It keeps the check mark where Konsole does, in
`[Notification Messages]` of `diogenesrc`. What then happens is Dolphin's, except that Cancel keeps nothing.

**Return** in a `KMessageDialog` with two actions and Cancel presses the first button only as long as that has the focus. Once
the check box has been clicked it was the *second* (seen: "Do not ask again", Return, and one tab was closed). The toolkit makes the first the default.

**Other things**: Konsole has Detach in View and in the tab's menu; Dolphin has the next and the previous tab in no menu,
with KDE's standard keys and Ctrl+Tab. An action in no menu is not among `org.kde.KMainWindow.actions` either. Ours has them in View.
An entry with `append="new_merge"` stands above Open in KDE's File menu (read: `KXMLGUIClientPrivate::mergeXML`; seen).

**Seen of ours**, with a pointer and a keyboard:

| Done | Seen |
|---|---|
| Started with three archives | [three tabs of one window](../milestones/m2/kde-three-tabs.png), in the order of the files, the last one shown ([tree](../milestones/m2/kde-three-tabs-a11y.txt)) |
| The list of 5,000 scrolled to `IMG_0180`, `IMG_0186` selected; [the menu of its tab](../milestones/m2/kde-tab-menu.png), Detach Tab, while another tab was shown | [a window of its own](../milestones/m2/kde-detached-tab.png), with the same row at the top and the same one selected |
| The same with a file that could not be read; then its old window closed; then "Open" in the message | [the message](../milestones/m2/kde-detached-failed-open.png) went along, and the archive chosen took the place of the failed one |
| The window's button, with several tabs | [the question](../milestones/m2/kde-close-question.png). Escape: nothing. The box checked, and Return: the window closed, and as the last one ended the app with status 0. `diogenesrc` has `CloseWindowWithSeveralTabs=true` |
| Ctrl+O in a window with two tabs, a path typed | a third tab |
| Ctrl+N; then a second start with two archives | an empty window, which took both |
| `merge_all_windows` over D-Bus | the tabs of the other window after its own; an empty window stayed |
| Ctrl+Tab, Ctrl+W, Ctrl+Q | the next tab; the tab closed; the question |
| `quit` on `/MainApplication` over D-Bus, with two tabs | the question, and nothing closed until it is answered |

**Not looked at:** the end of a session, a drag of a tab, more tabs than fit, Plasma's task bar, a right-to-left language.

To falsify: check "Do not ask again" in Konsole, choose "Close Current Tab", and close the window again.

## What a job is to KDE's libraries, and what the dialog about a taken name shows as its source

As of 2026-12-27, KDE Frameworks 6.33.0 and Ark's `master`; for motion 40. **Read, and nothing run.**

- **`KJob` knows of no file.** It is in KCoreAddons, and has amounts in four units (`Bytes`, `Files`, `Directories`, `Items`), a description of a title and two pairs of a label and a value, an `infoMessage`, a `warning`, an error number and an error text
  ([kjob.h](https://invent.kde.org/frameworks/kcoreaddons/-/blob/v6.33.0/src/lib/jobs/kjob.h#L122)). What a copy or a listing has besides is in KIO's classes.
- **`KIO::RenameDialog` takes any URL as its source** and shows `src.toDisplayString(QUrl::PreferLocalFile)` under "Source", as plain text ([renamedialog.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp#L435)).
- **Of a source that is a `file:` address `KIO::RenameDialog` drops the size that it is given** (2026-12-27, KF 6.33.0; read in [renamedialog.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/renamedialog.cpp#L353), and seen with the gallery). It makes a `KFileItem` of
  the address and uses `sizeSrc` for addresses that are not local alone. So of a path where there is nothing it shows neither size nor date. If the size that it finds, 0, is the destination's too, it "compares" the two, cannot open the first, and says "The files are **different**." That
  is so of an empty destination, and of one that is not there, as in the gallery. To falsify: give `file:/nowhere/a` as the source, with a size, and an existing file of some bytes as the destination: no size on the left, and no sentence.
- **Ark's scheme, if KIO has no worker for the archive's type, is its own name**, `ark` ([queries.cpp](https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/queries.cpp), `OverwriteQuery::execute`). Ours is `archive` (0041 item 1).

To falsify: extract a type for which KIO has no worker twice into one folder with Ark, and read what stands under "Source".

## Told to quit from outside

As of 2026-12-27, Qt 6.12, KDE Frameworks 6.33.0, Ark's and Plasma's `master`. For motion 41. **Read, and nothing run**; what our own app does with Qt's event is under "Extracting on KDE" and in 0027.

- **`kquitapp6`** calls `quit` on `/MainApplication` and says nothing if the app then stays ([kquitapp.cpp](https://invent.kde.org/frameworks/kdbusaddons/-/blob/v6.33.0/src/tools/kquitapp/kquitapp.cpp)).
- **Qt by itself closes every window at that**, message boxes without a parent among them, and quits unless a window refuses ([qapplication.cpp](https://github.com/qt/qtbase/blob/6.12/src/widgets/kernel/qapplication.cpp#L1679), `handleQuitEvent`, `tryCloseAllWidgetWindows`).
  So a box that tells why something failed goes with it unread. Inferred for Ark, whose box for a batch is a `KMessageBox::error` without a parent ([batchextract.cpp](https://invent.kde.org/utilities/ark/-/blob/master/app/batchextract.cpp)).
- **Closing Ark's main window closes every other visible window of its process** ([mainwindow.cpp](https://invent.kde.org/utilities/ark/-/blob/master/app/mainwindow.cpp#L408), `closeEvent`).
- **Plasma keeps a job that ended with an error**, and shows its `errorText` for its text; one that somebody cancelled, or a transient one that went well, it removes ([job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/job_p.cpp), `finish`, `text`).

To falsify: have Ark fail on two archives from Dolphin's menu, and run `kquitapp6 ark` while its box is there.

## Closing a search in a large archive

As of 2026-12-27, Qt 6.12.1, KDE Frameworks 6.33.0, KWin nested in sway, four cores that other builds shared (load 9 to 14). Release builds, `cargo xtask stage kde --profile release`, before and after the mend; the archives are 100,000 empty files in 100 folders and a million in 1000, by Python's `zipfile`.
A script asked the app for its `applicationName` over the bus every 5 ms, which Qt answers on the UI thread, and wrote down the longest time without an answer, while `tools/headless/keyboard.py` pressed the keys.

| Archive | What was done | Before | After |
|---|---|---|---|
| 100,000 | Ctrl+F, "9" (40,951 found, all folders open) | 0.04 s | 0.04 to 0.08 s |
| | then Escape | **5.3 s** | **0.02 s** |
| | "9", and then "7" after it | 3.7 s | 0.03 s |
| | "9", Return, Ctrl+A, Escape | 5.7 s | 0.08 s |
| 1,000,000 | "7", "7", ".", "t", three seconds apart | **81 s** | 0.09 s |
| | then Escape | **13.6 s** | 0.02 s |
| 1,000,000, still being read | "77", then Escape | **50 s** | 0.03 s |

**Why.** `QTreeView::expandAll` notes *every* row as open, files too (`QTreeViewPrivate::layout` calls `storeExpanded` for each; [qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L3417)), by a persistent index for each. For every run of rows that comes or goes a model's persistent indexes are gone through, by Qt and once more by our toolkit, which checks that each is
where it should be. So a search that is narrowed or closed cost folders × open rows: 100 × 41,000, twice, at some 0.6 µs. The table in `kde-collections-at-scale.md` has 200 folders cost what 20,000 do, because `expandAll` alone was measured there.

**The mend.** If the splices of one change times the indexes that views hold is more than 50,000, the list is shown anew (`beginResetModel`), and what is open, selected, current and at the top is put back from the store, as after any `Rebuilt`. A reset costs the same however many folders there are. A listing brings rows into a few folders at a time, and stays as it was.

**Other ways into the same slowness, measured once, before and after alike:** opening the search 0.04 to 0.08 s; sorting by another column, or the other way round, with 41,000 rows found and open, 0.03 to 0.13 s; one folder with a thousand files opened by `*`, 0.08 s. A sort tells Qt once for all folders.

**What would notice it:** `many_splices_cost_no_more_than_a_list_made_anew` in `crates/diogenes-realise-kde/tests/collection.rs` counts the indexes that were gone through, and no time: 180,060 without the mend and 0 with it, on any machine. The example `kde-collection-at-scale` prints times.

To falsify: such an archive, Ctrl+F, 9, Escape.

## What Dolphin and Ark do at the edges that the review of M3 looked at

Read on 2026-12-27 and 2026-12-31 at Dolphin and Ark v26.12.0, KDE Frameworks v6.33.0, Qt 6.12.1 and Breeze 6.8.4; not run, except what "seen" says, which is of our app on Qt 6.12.1. [high] unless it says otherwise.

| | What the source has | Ours |
|---|---|---|
| **A long name on a tab** | Dolphin cuts it to 40 characters (`KStringHandler::rsqueeze`, [dolphintabwidget.cpp 651](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp#L651)) and has Qt cut the end off where there is less room (`ElideRight`, [47](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp#L47)). Breeze by itself cuts nothing, and the tab is as wide as the name | the same |
| **Alt and a letter for a tab** | `KAcceleratorManager` gives every tab a letter unless told not to; Dolphin tells it so ([31](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphintabwidget.cpp#L31), `setNoAccel`) | the same |
| **A click on "Sort By" on a toolbar** | a `KActionMenu` opens its menu only while its button is held (`DelayedPopup` is the default). Dolphin sets `InstantPopup` for "Sort By" and "Show Additional Information" ([dolphinviewactionhandler.cpp 302 and 340](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/views/dolphinviewactionhandler.cpp#L302)) | the same |
| **Down in the search line** | leads to the list ([search/bar.cpp 295](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/search/bar.cpp#L295), `keyReleaseEvent`) | the same |
| **Escape while a toolbar has the keyboard** | nothing, in both: Dolphin's bar hears it within the bar, and Ark's action within the part's own widget (`part.cpp` 154 and 1694) | the same: in the line and in the list. The review asked for more; it would be ours alone, so it was left |
| **"Configure Toolbars…" with commands of one name** | the dialog shows an action's text, and its tool tip when the pointer is on it (`kedittoolbar.cpp` 1301 to 1321); a tool tip that nobody sets is the text. Dolphin's "Size" to sort by and its "Size" to show have the same text, no tool tip and no icon (`createFileItemRolesActionGroup`), so **Dolphin lists them twice too, with nothing to tell them apart** | the same, and nothing was changed. A tool tip such as "Sort By: Size" would tell them apart for whoever waits with the pointer; no app of KDE's that was read does it |
| **How many lines a value of the panel has** | Dolphin's panel is of baloo-widgets, whose labels break their lines ([widgetfactory.cpp 199](https://invent.kde.org/libraries/baloo-widgets/-/blob/v26.12.0/src/widgetfactory.cpp#L199)). Ark's cuts the name to one line (`KSqueezedTextLabel`, `infopanel.ui` 37) | names as in Ark, the rest as in Dolphin |

**A `QFormLayout` loses lines** of a label whose lines break, in two ways. In Breeze a field gets no more width than it asks for (`ExpandingFieldsGrow`), and such a label asks for about a third of its window. And Qt 6.12.1 keeps the form's height for two widths, but the heights of its rows for one ([qformlayout.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/kernel/qformlayout.cpp#L175), `haveHfwCached` and `hfwLayouts`): if the form is laid out before what it is in, that asks for its size at the width it would like, `setGeometry` then finds the height for the real width known, and gives the rows the heights of the other. The second line of "12/27/26 10:54 PM" was missing in the panel in 3 of 8 starts, by which of two events came first (seen; with the order forced, always). Widening the fields does not help with that. Dolphin's panel has a `QGridLayout` (`filemetadatawidget.cpp` 116), which has one width for both; so have ours since then, and the line was there in 10 starts of 10. Whether Qt's authors know was not looked up.

**Where the keyboard is, in a `QScrollArea`:** Qt has Tab stop at every one, whether or not there is anything to scroll. Breeze draws no frame for one in a dock (`pixelMetric`, `PM_DefaultFrameWidth`: 0 in a `QDockWidgetLayout`) and shows the keyboard on the handle of its scroll bar (`drawScrollBarSliderControl`), which is blue then. (Seen.) So one without a scroll bar shows nothing. Another style may show nothing in either case.

To falsify: put "Sort By" on Dolphin's toolbar and click; then look for "Size" in its "Configure Toolbars…".

## What a tree tells the accessibility tree when a folder closes

As of 2026-12-31. Qt 6.12.1, its sources and headless.

**Nothing.** `QTreeViewPrivate::collapse` takes the rows away without an event ([qtreeview.cpp 3221](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L3221)), where expanding goes through `layout`, which has the accessible cells forgotten (`pendingAccessibilityUpdate`, 3431, and `updateAccessibility`, 3392). A `QAccessibleTree` keeps the cell that it gave out for each position (`childToId`, [itemviews.cpp 839](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/accessible/itemviews.cpp#L839)). So once something has read the tree, the rows behind a closed folder have the names, and no place, of what was in it. Seen with `cargo xtask verify kde`: "nothing", "Work" (closed) and "readme.txt" are on the screen, and the third row is told as "Letters", `not-showing`, `0x0`. How many rows there are is right, and opening a folder mends it.

Every `QTreeView` should have it, Dolphin's details excepted, which are no `QTreeView`. What a screen reader then says of the next row was not tried, and whether Qt's authors know was not looked up.

**Ours sends the event itself** since later on 2026-12-31: a `QAccessibleTableModelChangeEvent` with `ModelReset` through `updateAccessibility` on `collapsed`, which is what `layout` sends when a folder is opened (`KdeTreeViewMethods::say_that_the_rows_are_others`). `verify kde` reads the three rows after closing "Work", in `[list-in-folders] folders by keys`. Without the event it finds "Letters" where "readme.txt" is.

To falsify: read the tree of any app with a `QTreeView` (Ark's) with a folder open that is not its last, close it, and read it again.

## Qt 6.11.3 can crash when a file dialog is accepted

As of 2027-01-01. Seen in the gallery's test "each stock dialog asks, and what is said reaches the app", run in `tools/headless-run --desktop kde` on the floor (`nix develop .#kde-floor`, Qt 6.11.3, KDE Frameworks 6.26.0): a SIGSEGV in 4 of 60 runs at `1d837ac9`, and in 10 of 60 with M3.AI's commits, each time in the same place. On Qt 6.12.1 in the same session: 0 of 60. CI runs these tests on the floor without a session, and has not seen it.

The stack, from the core files: our slot of `QDialog::finished` calls `QFileDialog::selectedFiles()`, which goes through `QFileDialogPrivate::userSelectedFiles` and `addDefaultSuffixToUrls` and dies in `libQt6Gui`, in a function without a symbol. The test accepts the dialog by itself, right after it has opened. Whether a person who chooses a file can meet it was not tried, and the cause was not looked for.

To falsify: that test, 60 times, in that shell and session.

## What a `QTextEdit` to be read does with a U+00A0, and with Ctrl and the wheel

As of 2027-01-01, Qt 6.12.1. For a text that is shown to be read and copied exactly (0075).

- **Copying turns every U+00A0 into a space.** `QTextEdit::createMimeDataFromSelection` gives what `QTextDocumentFragment::toPlainText` makes, and so does `QTextDocument::toPlainText` ([qtextdocument.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/gui/text/qtextdocument.cpp)); a `QLabel` does the same. `QTextCursor::selectedText` keeps it, and has U+2029 where a paragraph ends. With that in an override of `createMimeDataFromSelection`, Ctrl+C in our app gave `61 c2 a0 62 e2 9f a8 55 2b 32 30 32 45 e2 9f a9 63` for `a<U+00A0>b<U+202E>c` spelled out, read by `wl-paste --no-newline`.
- **Ctrl and the wheel change the size of its letters when it is read-only,** and of nothing around it. An override of `wheelEvent` that ignores the event stops it.
- **A `KSqueezedTextLabel` copies what it shows** by Ctrl+C, "…" and all (KDE Frameworks 6.33.0, tried in our app). "Copy Full Text" is in its context menu only. What the mouse copies is another thing: the next section.
- **U+FDD0 in a text ends a line,** in a `QTextEdit` and in a `KSqueezedTextLabel`: Qt marks the beginning of a frame with it. An archive can have it in a name, and `spelled_text` did not give it by number, since it is a noncharacter and in none of the sets of 0071 section 2. Seen in our app with `x<U+FDD0>y<U+200B>z`: "x" and "y⟨U+200B⟩z" on two lines in the panel, and a box in the list. Mended since (0071, amendment 9); U+FDD1 does the same, and the whole class is in `names-that-cannot-be-seen.md`, section 10.
- **Laying out the lines of a long text takes long:** 147,447 characters with breaks anywhere, at 194 pixels, 0.7 to 1.7 seconds in the app.

To falsify: the three tests of texts in lines in `toolkit_against_qt`, each without the override that it is about; and a click, Ctrl+A and Ctrl+C in a name that is cut in the panel.

### What a `KSqueezedTextLabel` copies

As of 2027-01-01, KDE Frameworks 6.33.0 on Qt 6.12.1. *Read:* [ksqueezedtextlabel.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/ksqueezedtextlabel.cpp). *Run:* a label of that class alone, with `TextSelectableByMouse | TextSelectableByKeyboard`, 160 pixels wide, that showed `photograph_of_the_harbour_in_the_last_light_of_the_year.jpg` as `photograph_…he_year.jpg`, in a headless KDE session on Wayland with events made by QtTest; the context menu in the same program offscreen, since a menu there wants input from the compositor.

| What somebody does | The primary selection (the middle button pastes it) | The clipboard |
|---|---|---|
| drags the mouse over all of it | **the whole name** | – |
| drags it over a part with the "…" in it | what is between the two ends in the whole name: `tograph_of_the_harbour_in_the_last_light_of_the_year.j` for `tograph_…he_year.j` | – |
| drags it over a part without | that part | – |
| clicks twice | the cut text, `photograph_…he_year` | – |
| Ctrl+A | the cut text | – |
| Ctrl+C, whatever was selected, and however | – | **the cut text** |
| "Copy Full Text" in the context menu | – | the whole name |

- The class widens the "…" itself when the mouse is let go (`mouseReleaseEvent`, lines 220 to 252: "Expand "..." when selecting with the mouse"), and for the primary selection only. It has no handler for keys, so Ctrl+A and Ctrl+C are `QLabel`'s, which knows nothing but the text that it shows.
- "Copy Full Text" is there only while the text is cut (`contextMenuEvent`, lines 193 to 218). Else the menu is `QLabel`'s own.
- So two people who select the same name get two different texts, by whether they paste with the middle button or with Ctrl+V. KDE evidently means a selection to have all of it. That is a fault of the class's; nobody was told.

To falsify: such a label in a session with a primary selection, and `wl-paste --primary` beside `wl-paste`.

## A window that a test makes narrower can get its old width back

As of 2027-01-02, Qt 6.12.1 on Wayland, in KWin (`tools/headless-run --desktop kde`). A widget of 300 pixels' width is shown as a window of its own, events are processed, and it is given 150 by `QWidget::resize`. Now and then it has 300 again after the next round of events, **and keeps it:** it had it for the whole second in which it was looked at 40 times. With one program at a time in 3 of 100 runs, with 16 at once on four cores in 17 of 200; in some others the width of 150 stayed when 300 was asked for again. Offscreen never, in 60.

That the compositor's answer to an earlier size comes late and is obeyed is inferred, and the protocol was not recorded. What fits it: a widget of a fixed width *inside* a window was never touched, in 500 runs in the same session.

So a test that is about a width sets that of a widget in a window, and not the window's. `toolkit_against_qt` did the other thing for the lines of a text, and went red in CI twice on 2027-01-02. Waiting does not help, since nothing more comes.

To falsify: that test at `074e409a`, 200 times, 16 at once, in such a session.
