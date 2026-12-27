# The first KDE window: a frank look

As of 2026-12-25. Qt 6.12.1, KDE Frameworks 6.33.0, Breeze 6.8.4, KWin 6.6.6 under
`tools/headless-run --desktop kde`; written by roadmap package M1.N about its own work, beside
Ark 26.12.0, which was run in the same session. The menus were photographed on Xvfb, because
KWin opens no popup without a real click (one can be had since: `linux-dev-environment.md` §12). Nobody has used this on a real Plasma desktop.

![Started with nothing](../milestones/m1/kde-start-window.png)
![An archive](../milestones/m1/kde-archive.png)
![The menus](../milestones/m1/kde-menus.png)

## Against the plan

`plans/kde/outline.txt`, item by item, from the accessibility tree
(`../milestones/m1/kde-start-window-a11y.txt`) and the pictures:

| Plan | Seen |
|---|---|
| File: Open… \| Close \| Quit | the same; Ctrl+O, Ctrl+W, Ctrl+Q |
| Edit: Open, disabled | the same |
| Settings: Show Menubar \| Configure Language…, Configure Keyboard Shortcuts…, Configure Toolbars… | the same, **and "Show Toolbar"** after the first: KDE's own, from a collection of its own, as `kde-idiom-rules.md` found |
| Help: Handbook, What's This?, Find Action… \| Report Bug… \| About Diogenes, About KDE | the same |
| toolbar: Open, line, space, hamburger button while the menu bar is hidden | the same; the button goes when Ctrl+M brings the menu bar |
| hamburger menu: Open…, line, Settings | Settings, Help, line, More. KDE leaves out Open, which is on the toolbar, and adds the others, as the plan says it will |
| no menu bar on the first start | the same; and whoever shows it has it at every start after |
| 846×558; page with picture, heading, text, button | the same; the button says "Open", as buttons lose the ellipsis in KDE |
| columns Name (what is left), Size 100, Modified 150 | the same |
| 15 actions on D-Bus | exactly those 15 |
| "Open Archive" asks for one file, archives or all files | KDE's dialog, filter "Zip archive"; an archive chosen in it opened in the window |

## Do KDE's own things work?

![Configure Keyboard Shortcuts](../milestones/m1/kde-configure-shortcuts.png)
![Configure Toolbars](../milestones/m1/kde-configure-toolbars.png)
![The command bar](../milestones/m1/kde-command-bar.png)

- **Configure Keyboard Shortcuts** opens and lists every action with its keys, ours among them.
  **Configure Toolbars** opens, has our toolbar as its current one and all our actions to choose
  from. Both were opened and cancelled; no change was made and kept.
- **The command bar** (Ctrl+Alt+I) opens and has our actions, but **not "Open…"**. That is KDE's
  doing: in Frameworks 6.33 the standard Open is an action with a popup for recent files, and the
  command bar takes it for a menu, finds it empty and drops it (read: `kxmlguiwindow.cpp`,
  `actionCollectionToActionGroup`). The toolkit's example, which has nothing of ours, lacks it
  too. It should come right with recent files, as a list of those.
- **About** has the name, version, homepage, copyright and author.
  ![About](../milestones/m1/kde-about.png) It says "License: Custom", with "EUPL-1.2" behind
  the link: `KAboutLicense` does not know the EUPL.
- **Report Bug…** goes to our issue tracker, and there is no "Donate" to KDE.

## What is right

Someone from Ark or Dolphin would take it for one of theirs. The toolbar, the hamburger button, the
menus, the dialogs are KDE's and not lookalikes. Dates are written as Ark writes them, on the same
machine. The list is Ark's: alternating rows, a header that sorts, one click or two as System
Settings has it. Name takes the room that is left until one drags a column, as in Dolphin. A dark
colour scheme needs nothing.

## What is wrong, in the order a Plasma user would notice

1. **The window has no icon of its own**: KWin shows Wayland's yellow W, and so would the task
   bar. There is no `.desktop` file and no icon yet (M4.H; 0019 D8). Until there is, everything
   else about it looks less finished than it is.
2. **Files side by side with whole paths.** "folder" and then "folder/stored.txt", where Ark has a
   tree. It is the definition's, until M3.C.
3. **There is nothing to do.** One button, one enabled command of the app's own. "Edit > Open",
   always grey, is the only thing in its menu, and beside "File > Open…" reads oddly, as the owner
   knows (0019 D1). The hamburger menu holds three submenus and no command.
4. **Double-clicking a file does nothing**, and nothing says so. The action is disabled, and the
   store drops it with a line on stderr.
5. **An archive that cannot be read** says why, over an empty list
   ([capture](../milestones/m1/kde-failed-open.png)). 0020 item 1 rules a heading and a way out
   beside it, which wait for a node in KDE's plan. The words name our parts ("rust-zip: says …").
6. **No recent files**, in the menu or on the first page. Ark's first page is mostly that.
7. **The handbook** (F1) does not exist.
8. **Sizes and what they are of.** Ours are right-aligned, as in Dolphin; Ark's are left-aligned.
   Nobody will mind either.
9. **Each archive has a window**, where the owner wants tabs (0019 D7).

## What was found on the way

- **Quitting crashed** when a widget was fading, seven times in eight: hide the menu bar, then quit.
  Breeze deletes its animation data *later*; with an application object that is never destroyed,
  "later" was the process's static destructors, by when Qt's animation timer is gone
  (`QAnimationTimer::unregisterAnimation`). `KdeApplication::run` now deletes what waits before it
  returns. It was 24 of 24 good after that.
- **The bus name is `me.qyriad.diogenes`**, with a small d, while the app's id and the planned
  interface have `me.qyriad.Diogenes`. `KDBusService` makes the name of the domain and the
  *component*, and the component also names the `.rc`'s directory and the settings file. Bus
  names are case-sensitive, and D-Bus activation wants the `.desktop` file to be called what the
  bus name is. So before M4.H one of the two has to give: the plan has no noun for the bus name.
- **Qt's paths are `QString`s.** A file whose name is not UTF-8 opens from the command line of a
  first start and from a file manager (`Open` over D-Bus carries percent-encoded bytes). From the
  file dialog, and from the arguments of a second start, its name arrives with `�` in it, and the
  archive cannot be found. So it is in every Qt program.
- **`kf.kio.core: KFileFilter::fromMimeType() called with empty input`** is printed by KDE's file
  dialog when it opens. It comes also with a filter selected; not ours.
- `qt.qpa.services: Failed to register with host portal … App info not found` is item 1 above.
- **A hamburger menu that is opened twice over**, by D-Bus and then by its button, leaves the title
  "Help" in the menu bar as an icon. KDE's; no click does it.

## Tried, and how

All 34 archives of `tests/corpus/zip/`, one start each, closed over D-Bus: every one ends with
status 0; 12 say why they cannot be read; the names in the accessibility tree are those of
`tests/corpus/expected/rust-zip.txt`, as far as rows were on the screen. With one start for each: a
second start with a relative path opens a second window in the first process and ends with 0; with
a file that is open, brings its window forward; with nothing, opens nothing.
`org.freedesktop.Application.Open` opens a window. Close closes one window of three; Quit all (then: see the last section).

**Not tried:** a mouse or a keyboard (there is none in the session), so the sort by a click, a drag of
a header and Ctrl+M are known from the signals they send; editing a shortcut or a toolbar and
finding it again; two monitors, scaling, a right-to-left language; the end of a session; a screen
reader; a remote file; an archive that fails half way, which would show the warning.

## Review, 2026-12-25

By someone else than the author above, whose text is left as it was. Same versions. "Read" is of the
tags v6.33.0 (Frameworks), v26.12.0 (Ark, Dolphin) and v6.12.1 (Qt).

![Ark 26.12.0 with the same archive, in the same session](../milestones/m1/ark-same-archive.png)

### What looked odd, and why

- **"25 12 2026 12:34" is Qt's date for the locale "C"**, `dd MM yyyy` (read: `qlocale_data_p.h`), and
  the session ran in `C.UTF-8`. The column asks for `QLocale().toString(time, ShortFormat)`: what
  Ark does (`archivemodel.cpp` 110) and what Dolphin does unless it is set to relative dates
  (`kfileitemlistwidget.cpp` 55–62). Run: "12/25/26 12:34 PM" in en_US, "25/12/2026 12:34" in en_GB,
  "25.12.26 12:34" in de_DE. The app was right, and `tools/headless-run` gives KDE en_US now.
- **Sizes** are `KFormat::formatByteSize`, which is Dolphin's own call and all of Ark's `KIO::convertSize`; it
  reads the user's units from `kdeglobals` (seen: it looks for the file at each call).
- **The bus name** is `me.qyriad.Diogenes` now. `KDBusService::generateServiceName` is the reversed
  `organizationDomain` and `applicationName`, which `KAboutData::setApplicationData` sets to the
  component; no setter. `org.kde.ark` and `org.kde.dolphin` agree only because KDE writes all of it in
  lower case. The toolkit lends the application the id's last label while the service is made. Bus name,
  the staged icon and the desktop file name asked for agree; the settings file and the `.rc` stay
  `diogenes`. **Left for M4.H:** `me.qyriad.Diogenes.desktop` with `Icon=me.qyriad.Diogenes` and
  `DBusActivatable=true`, and `me.qyriad.Diogenes.service` with that `Name=`.
- **The icon** needed `setWindowIcon(QIcon::fromTheme(id, …))`, as in Ark's and Dolphin's `main`. It is in
  About and in the title bar, without a desktop file: Qt sends it by `xdg-toplevel-icon`. Its edge has
  wrong colours there on a light title bar. Qt draws it into an `ARGB32` buffer (read:
  `qwaylandxdgtopleveliconv1.cpp` 35), and Wayland's format of that name is premultiplied. It would be
  so for any app with a soft edge; not ours, and not reported to Qt yet.
- **"Open…" is not in the command bar of any app that uses KDE's standard Open.** It is a
  `KToolBarPopupAction`, which `actionCollectionToActionGroup` takes for a menu: it lists what is in it,
  the recent files, and never the action (read: `kxmlguiwindow.cpp` 62–104, `kopenaction.cpp`). With
  recent files those will be there, and "Open…" still not. This corrects what is said above. Dolphin
  has no Open and so nothing to lose.
- **The hamburger menu leaves out what is on the toolbar by design**: "Actions which are already visible on
  QToolBars, etc. will not show up in the hamburgerMenu" (`khamburgermenu.h`).

### Memory

Two ways for safe code to have Qt use what was deleted, and one to send it round in a circle. All
three are refused or impossible now, and are hazards in `tests/hazards_of_safe_code.rs`.

1. `KdeApplication::run` called in a callback. What the callback had dropped was deleted by the loop that
   it began, with Qt still at work on it (valgrind: invalid read of 8 in
   `QWidgetPrivate::updateWidgetTransform`, freed by the inner loop).
2. The same before `run`, by an action that opens a dialog with a loop of its own (Configure Keyboard
   Shortcuts).
3. A widget put into a column or a stack that is inside it.

**Run without a finding, AddressSanitizer** (the C++ units, the supplement, the allocator; not Qt) **and
valgrind 3.22**: the app opened on hostile names, rows selected, a file that is no archive and a relative
path from second starts, a start with nothing, the archive that failed opened again, the menu bar
shown and hidden, the hamburger menu, the file dialog, both Configure dialogs, About, the command bar, a
window closed, `Open` over D-Bus with a URL that is no file's, and Quit with a dialog open. Under
AddressSanitizer also the hazards, both crates' tests, and six windows of 9,000 rows sorted, spliced,
selected and closed. In some runs valgrind reports a read of 16 bytes in `aeshash128`: that is how Qt's
hash reads to the end of a string.

**No callback was found that can panic on what an archive, a file name or a D-Bus client says.** Looked at one
by one: the conversions that `expect` are of ids that this program made.

**The crash on quitting could not be brought back.** With `delete_what_waits` taken out, 36 quits during a fade
ended with 0, and valgrind saw nothing. The remedy is right all the same: it is what `exec` does as it
ends (`sendPostedEvents(nullptr, DeferredDelete)`), done again for what the first round leaves,
and it runs before any static destructor. It orders the teardown and hides nothing. That this
was the whole cause rests on its author's stack.

**KDE's shortcut editor does not survive its window.** If the window is deleted while the dialog is open, the
dialog reads actions that are gone (valgrind: `QAction::icon` from `KShortcutsEditorItem::data`). The
dialog is modal, so a person cannot do it; a D-Bus client that closes the window can, in every KDE app
with that dialog. Seen in a test of the toolkit; Quit with the dialog open was clean in the app.

### What the realiser decides by itself

No text, shortcut, order or role is decided there. What is, and what it wants:

| In the code | Verdict |
|---|---|
| How a date, a size, a ratio and a flag are written; which emblem a link has | **a missing noun**: Ark's way, chosen in `collection/cells.rs`. No rule can be asked about it or altered |
| `--help` and `--version` are reported as unknown, and a window opens | **a missing noun**: Ark and Dolphin answer both (`QCommandLineParser`, `KAboutData::setupCommandLine`) |
| Opening a file that cannot be opened does nothing | **a missing noun**: a plan cannot say what the user is told |
| The empty window takes the first document | ruled since: `place_document`, by the plan's housing node (0021) |
| 128 pixels for the picture; all widths fixed once one is dragged; "All files" in the dialog; which widget has the focus | said in the documentation of the plan's nodes |
| A start with nothing raises the front window; the mark of the first start in `diogenesrc` | mechanics |

### Hostile names, looked at

![name-hazards.zip](../milestones/m1/kde-hostile-names.png)

`line⏎break`, `nul�hidden.exe`, `right-to-left-�txt.exe` with a program's icon, `flag-lies-�ber.txt` for a byte that
is not UTF-8: what the GNOME window shows, by the same `legible_text`. Two files called `café`
and two called `thing` are two rows each. The entry without a name is an icon and an empty row
(0020 Deferred), and a space at the end of a name cannot be seen. All 34 archives open and quit with 0;
12 say "Could not open archive" and why.

### The five things most wrong beside Ark and Dolphin

1. **Paths instead of folders.** "folder/stored.txt" is a row beside "folder"; Ark shows a tree with folders
   first. *Not built yet* (M3.C); that folders come first is the user's to ask for (0019 D12).
2. **It can do nothing with what it lists.** Ark's toolbar has Extract, Add Files, Find, Preview and Remove; ours has
   "Open" and a line with nothing after it. *Not built yet* (M2, M3).
3. **Double-click and right-click are dead.** Neither says why, and Dolphin answers both everywhere. *Not
   built yet*, and *a missing plan noun* for the first.
4. **Two commands called "Open"**: one in File, one always grey in Edit, and both side by side in Configure
   Toolbars and the shortcut editor, where only the icon tells them apart. *A missing rule*; the
   wording is 9 in `vocabulary-findings-m1.md`.
5. **No recent files**, in File > Open Recent, behind the toolbar's Open or on the first page, which is mostly that
   in Ark. *A missing rule* (listed there already).

After them: the first page has the picture of a package and not the app's own; "License: Custom"; F1 finds
no handbook.

## Several archives (0021), looked at

As of 2026-12-25; Qt 6.12.1, KDE Frameworks 6.33, KWin nested in sway. The staged debug build, with files of
the corpus copied to one directory. "From outside" is a second start of the program, which
`KDBusService` hands over. In a window: `actions/file_open` of *that* `MainWindow_N` triggered over D-Bus, the
path put into the dialog's name field and its Open pressed through AT-SPI. `wtype` is of no use
here: the nested KWin reads its key codes with a keyboard map of its own.

| Done | Seen |
|---|---|
| Started with nothing; `plain`, `times` and `methods` from outside in one request | [three windows](../milestones/m1/kde-three-from-outside.png) in a cascade, in the order of the files, the last in front |
| Open `links` from the window of `plain` | [a window of its own](../milestones/m1/kde-open-from-occupied.png), in front |
| Open `plain`, which is open, from the window of `links`; `links` again from outside | [no other window](../milestones/m1/kde-open-again.png); the one that has it is raised and active, both times |
| Open `times` and `methods` together from the window of `not-a-zip` | [that window](../milestones/m1/kde-open-from-failed.png) has `times`, without the message, and `methods` has a new one |
| An empty window has its file dialog open; `plain` from outside; then `links` chosen in the dialog | `plain` has [a window of its own](../milestones/m1/kde-outside-while-asking.png), and `links` came into the window that had asked |
| The same, and the dialog cancelled | the empty window stays, with its first page |

**What looks wrong for KDE:**

- **A window for each archive.** Asked for three, Dolphin would give one window with three tabs, and that is what
  is ruled (0021). Until the tabs package the plan says that it is a limitation:
  `cargo xtask plan --explain kde kde.window.one-document-for-now`. *Since 2026-12-26 they are tabs:* `kde.md`, "Tabs".
- With four archives the task bar has four entries of one app. Not looked at: there is no Plasma here.

Closing a window with several documents, and Quit, were not touched.

## Each window by its own document, and an archive in doubt (0025, 0024), looked at

As of 2026-12-25; as in the section above, on an output of 1400 × 900. The states are from `actionIsEnabled` of
`org.kde.KMainWindow` on each `MainWindow_N`; buttons were pressed through AT-SPI. `nothing-whole.zip` is as in
`gnome-first-window.md`.

| Done | Seen |
|---|---|
| `plain.zip` and `two-ends.zip` opened together | [two windows](../milestones/m1/kde-commands-by-window.png). `open-anyway` is disabled in the first and enabled in the second, which has [the red message](../milestones/m1/kde-disputed.png) with the buttons "Open" and "Open Anyway" |
| "Open Anyway" pressed | [the list](../milestones/m1/kde-opened-anyway.png), one file, under an orange message that has no button and cannot be closed. The action is disabled in both |
| `open-anyway` activated over D-Bus in the window of `plain.zip` | nothing happens |
| The window closed over D-Bus, and the file opened again | the red message again, with both buttons |
| `count-too-small.zip` | [its files at once, under the orange message](../milestones/m1/kde-in-doubt.png) |
| `nothing-whole.zip` | the red message with "Open" alone, no word of opening it anyway, and the action disabled |
| Started with nothing; its file dialog opened; `plain.zip` from outside; the dialog cancelled | [the empty window](../milestones/m1/kde-empty-beside.png) keeps "No archive open" beside the full one; it is mostly hidden in the picture, and the accessibility tree has it |

- **The first line of the message does not stand out** from the two under it: "Could not open archive" is as plain as the rest. With
  three sentences under it that is noticed more than before. `KMessageWidget` takes rich text, which the realiser does
  not use, because the words may quote a file's name.
- "Open" beside "Open Anyway" reads for a moment as if it were the same file. GNOME's "Open…" has the dots; KDE's standard action
  has none here.
- `kde-failed-open.png` was taken again, because its words named our parts, and once more on 2026-12-26 (0026 item 6).
- **Not looked at:** Plasma, a dark scheme, "Configure Toolbars" and "Configure Keyboard Shortcuts", which must list the new action too.

## Quit with two windows (0019 D15), looked at

As of 2026-12-25; Qt 6.12.1, KDE Frameworks 6.33, KWin nested in sway, an output of 1400 × 900; the staged debug build.
Quit is `activateAction file_quit` of `org.kde.KMainWindow` on one `/diogenes/MainWindow_N`.

| Done | Seen |
|---|---|
| Started with `plain.zip` and `methods.zip` | [two windows](../milestones/m1/kde-two-before-quit.png), `methods` in front |
| Quit in the window of `plain`, which is behind | [that one is gone](../milestones/m1/kde-quit-one-of-two.png) and `methods` stays, active, with its list; the bus has `MainWindow_2` alone, and the [accessibility tree](../milestones/m1/kde-quit-one-of-two-a11y.txt) one frame |
| Quit in the window of `methods` | the process ended by itself with status 0 |
| Started with nothing, its file dialog opened, `plain.zip` from outside; Quit in the *empty* window, which is behind and is asking | the empty window and its dialog are gone, and `plain` stays; Quit there ended the process with status 0 |
| `actionToolTip file_quit` | "Close this window"; Close has KDE's "Close document" |

**Not looked at:** the tool tip itself over the open menu, and Ctrl+Q from a keyboard (KWin opens no popup without a real
click, and `wtype` is of no use here, as above); Quit with a job running, of which there is none before M2.

## A size that the compositor takes back

As of 2026-12-26; Qt 6.12.1, KDE Frameworks 6.33.0, under `tools/headless-run --desktop kde` (KWin inside sway) and with
`--no-kwin` (sway alone). Verified by experiment: `crates/diogenes-realise-kde/tests/collection.rs` with `WAYLAND_DEBUG=1`.

`QWidget::resize` on a window that is shown is a request that can be lost, though it takes effect at once. The events, in
the order in which Qt's log has them:

1. The window is shown with 1000 × 700, and drawn.
2. The app resizes it. `width()` is 700 now, the layout follows, and Qt sends `set_window_geometry(0, 0, 700, 500)`.
3. A `configure(1000, 700, [activated])` arrives. The compositor sent it because the window became the active one, and
   put in the size that it knew when it did.
4. Qt acknowledges it and makes the window 1000 × 700 again, as the protocol has it.

So a program, or a test, that reads the size after one round of events reads the old one, and nothing in Qt is wrong. It is
not that the resizing has not been delivered yet; it was, and was undone. Waiting for the window to be active is a cure under
KWin and not under sway, which also sends each size back that a client took (`configure(700, 500)` after the resizing to 700),
and this one crosses with the *next* resizing. What helps is to ask again when the size is not the one asked for.

| `tests/collection.rs`, one after another | with one resizing | asked until it holds |
|---|---|---|
| `--desktop kde` | 0 of 6 passed | 20 of 20 |
| `--desktop kde --no-kwin` | 1 of 5 | 20 of 20 |
| Qt's `offscreen` platform, which `cargo test` takes in a shell without a display | 20 of 20 | 20 of 20 |

The app is not concerned: it gives a window its size before it shows it, and never after. A user's own dragging is the compositor's
to decide, and has nothing to cross with. Anything in it that will resize a window that is shown (a pane that opens and wants
room) has to reckon with this.

**To falsify:** put one `window.resize` and one `settle` in `Stage::resize`, and run the test under both.

## A hidden column is there for a screen reader

As of 2026-12-26; Qt 6.12.1, under `tools/headless-run --desktop kde`. Verified by experiment: the archiver with five more columns, each hidden by
`QTreeView::setColumnHidden` as its list was made; `cargo xtask verify kde`, whose dump of the accessibility tree is `target/verify/kde-nix-x86_64/archive/accessibility.txt`.

The picture has the columns that are shown and no others. The accessibility tree has all: a "table column header" for each hidden one, among the others, and a cell for it in each row.
Whoever hears the list hears a packed size that nobody sees. Whether Orca passes over them, for want of a size or a place, was not tried.

So the archiver offers those columns on KDE only once its list has a menu to choose them by (`WHERE_COLUMNS_CAN_BE_CHOSEN` in its definition; roadmap package M3.H), which then has this to settle. A model that has
only the columns that are shown would.

*Settled 2026-12-27 by M3.H:* so it is. The model has only the columns that are there, and gets one more or one fewer by `beginInsertColumns` and `beginRemoveColumns`. Qt splits a selection across a column that is put into it, and keeps the column of an index below any row but the root, so nothing is selected meanwhile
and the current row is in its first column (`KdeItemModel::insert_column`). `verify kde` reads the header of the accessibility tree before and after.

**To falsify:** `setColumnHidden(1, true)` on any `QTreeView` with a model of two columns, and `tools/headless-run --a11y-dump`.
