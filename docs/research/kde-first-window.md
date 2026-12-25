# The first KDE window: a frank look

As of 2026-12-25. Qt 6.12.1, KDE Frameworks 6.33.0, Breeze 6.8.4, KWin 6.6.6 under
`tools/headless-run --desktop kde`; written by roadmap package M1.N about its own work, beside
Ark 26.12.0, which was run in the same session. The menus were photographed on Xvfb, because
KWin opens no popup without a real click. Nobody has used this on a real Plasma desktop.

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
   tree. It is the definition's, until M5.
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
`org.freedesktop.Application.Open` opens a window. Close closes one window of three; Quit all.

**Not tried:** a mouse or a keyboard (there is none in the session), so the sort by a click, a drag of
a header and Ctrl+M are known from the signals they send; editing a shortcut or a toolbar and
finding it again; two monitors, scaling, a right-to-left language; the end of a session; a screen
reader; a remote file; an archive that fails half way, which would show the warning.
