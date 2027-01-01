# The KDE rules: what was read and tried for them, and what they make of the archive manager

As of 2026-12-25. Written by roadmap package M1.C. The rules are the rows of
`crates/diogenes-idiom-kde/src/standard.rs`, and each has its own citation; this
file is about what no single row can say.

**Read:** the Human Interface Guidelines (<https://develop.kde.org/hig/>, from the
Markdown they are made of); KDE Frameworks 6.33.0 (KXmlGui, KConfig,
KConfigWidgets, KWidgetsAddons, KIO); Ark and Dolphin 26.12.0.
**Run:** Ark 26.12.0, and a window with the emitted `.rc` ("Tried", below), both
with KF 6.33.0 and Qt 6.12.1 under `tools/headless-run --desktop kde`. Not run:
Dolphin, and anything in a real Plasma session. No realiser exists yet (M1.N), so
what the plan says of the parts of the window has not been seen.

## The archive manager on KDE

The whole plan is `plans/kde/outline.txt` (`plan.rs` beside it has the citations), with the
reason on every node. In short (S: a `KStandardAction`; H: made by KDE's Help menu;
W: by the window; the rest is ours):

```text
window "browser"             KXmlGuiWindow, 846 × 558; also what an empty start shows
  menu bar                   hidden at first; Ctrl+M
    File      Open…          S file_open                      Ctrl+O
              ----
              Quit           S file_quit                      Ctrl+Q
    Edit      Open           open-entry   [document-preview]  no shortcut; disabled until M5
    Settings  Show Menubar   S options_show_menubar           Ctrl+M
              ----
              Configure Language…             H switch_application_language
              Configure Keyboard Shortcuts…   W               Ctrl+Alt+,
              Configure Toolbars…             W
    Help      Diogenes Handbook               H               F1
              What's This?                    H               Shift+F1
              Find Action…                    W open_kcommand_bar  Ctrl+Alt+I
              ----
              Report Bug…                     H
              ----
              About Diogenes                  H help_about_app
              About KDE                       H
  mainToolBar                Open | <- space -> hamburger button, while the menu bar is hidden
  hamburger menu             Open…, ----, Settings >     (KDE adds Help and "More")
  entry-list                 QTreeView, flat, no context menu
    Name                     with the icon, takes the width that is left
    Size                     100 px
    Modified                 150 px
    opens by                 single or double click, as System Settings has it
  nothing-open               a page while `nothing-open`
    [package-x-generic]
    No archive open
    Open an archive to see what is in it.
    ( Open… )                file_open
"Open" asks with             QFileDialog "Open Archive": one file; archives, or all files
jobs                         Plasma's notifications, and the bottom of the window
D-Bus                        io.github.qyriad.Diogenes, object /Diogenes, method open
```

The file, `plans/kde/diogenesui.rc`. It is short because
KDE's own file places everything but two things:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE gui SYSTEM "kpartgui.dtd">
<!-- Generated from the application's definition by `cargo xtask plan`. Do not edit. -->
<!-- plan-digest: c363a476583c397d -->
<gui name="diogenes" version="1">
	<MenuBar>
		<Menu name="edit">
			<Action name="open-entry"/>
		</Menu>
	</MenuBar>
	<ToolBar name="mainToolBar">
		<Spacer/>
		<Action name="hamburger_menu"/>
	</ToolBar>
	<ActionProperties scheme="Default">
		<Action name="hamburger_menu" priority="0"/>
	</ActionProperties>
</gui>
```

No override was needed. One is wanted and cannot be had: Ark's menu bar, next.

### Beside Ark: what is right and what is wrong

Somebody who has used KDE for years would recognise the window. The toolbar is
Breeze's, with text beside the icon; the hamburger button stands where Ark and
Dolphin have it, and goes when Ctrl+M brings the menu bar; Settings has shortcuts,
toolbars and language, Help has the command bar and About KDE, all worded, bound
and translated by KDE. Closest to home: a click opens or selects according to
System Settings, and what is put on the toolbar can be taken off it.

They would also see, in the order in which it would bother them:

1. **"Edit > Open" for a file in the archive.** Ark's menu bar is Archive, File,
   Settings, Help, where "File" is the file *in* the archive. The definition's
   groups say just that (a noun "Archive" for the document, "File" for the
   selection). But 0004 D1.2 has Open named `file_open`, so that KDE's file puts it
   in KDE's menu "File"; then there would be two menus called "File", and the rule
   `kde.menu.own-title-is-taken` moves the second one's actions to Edit, KDE's menu
   for what is selected. Nobody's archiver has it there. **A way out was tried and
   works** ("Tried", 4), and needs a ruling, because our file would then place
   `file_open` and `file_quit`, which 0004 "Consequences" forbids.
2. **Two commands called "Open"**: one in File, one in Edit, and both in the
   command bar, told apart by an ellipsis. Ark's are "Open…" and "Open in External
   Application". It is the definition's wording: on GNOME the second is never
   written anywhere.
3. **Open on the toolbar**, alone. `ui_standards.rc` puts it there. Ark does not
   have it, because it hides its Open from that file under another name; its
   toolbar begins with Extract. When ours has Extract, Open will still be first.
4. **No recent files**, in the menu or on the first page, where Ark's welcome page
   is mostly that. The definition does not declare them yet.
5. **A handbook that does not exist**, on F1. KDE makes that item in every app.
6. **Quit** ends every window, and there is no Close ("What KDE needs", below).

## Tried

A C++ program of a hundred lines: a `KXmlGuiWindow` with stand-in actions of exactly
the names, texts, icons and keys in the plan, the emitted file in
`$XDG_DATA_DIRS/kxmlgui5/<component>/`, and `setupGUI(ToolBar | Keys | Save |
Create, "<component>ui.rc")`. It printed its menus and its collection, and was
photographed; the accessibility tree says the same.

1. **The archiver.** `docs/milestones/m1/kde-xmlgui-rc.png` is what a new user would
   see: a toolbar with "Open", a line, and the hamburger button at the far right; no
   menu bar. `kde-xmlgui-rc-menu-bar.png` is the same with the menu bar: File, Edit,
   Settings, Help, and no hamburger button. The menus held what the plan says, in
   that order, with the same lines between, and one thing more:

   - **"Show Toolbar"** in Settings, after Show Menubar. `setupGUI(ToolBar)` adds it
     from a collection of its own, so it is not among the window's actions.

   `actionCollection()` had the 14 names of the plan's actions and catalog actions,
   and no other, and so had `org.kde.KMainWindow.actions` over D-Bus. The tree is `kde-xmlgui-rc-a11y.txt`.
2. **The toy definition**, whose menu bar is File, Edit, View, Herbarium, Specimen,
   Settings, Help: also as planned, the context menu and the toolbar's priorities
   included. An app's own menus stand after Go and before Bookmarks and Settings,
   where `ui_standards.rc` has its unnamed `<MergeLocal/>`.
3. **The hamburger menu**, printed and not photographed: a popup cannot be opened in
   the headless session without real input. Its content was read off the button
   after sending it a press. KDE left out Open, which is on the toolbar; added Help;
   and added "More", with Show Menubar and everything that was nowhere else: File >
   Quit, and Edit > Open. So nothing is lost while the menu bar is hidden.
4. **Ark's menu bar.** A `<text>` of ours for the menu `file` is **ignored**: it is
   still called "File". (Read: `KXMLGUIClientPrivate::mergeXML` skips it.) But
   `noMerge="1"` makes our container replace KDE's:

   ```xml
   <Menu name="file" noMerge="1"><text>&amp;Archive</text>
     <Action name="file_open"/><Separator/><Action name="file_quit"/></Menu>
   <Menu name="entry"><text>&amp;File</text><Action name="open-entry"/></Menu>
   ```

   gave Archive (Open…, Quit), File (Open), Settings, Help, each action once, Open
   still the standard action and still on the toolbar:
   `kde-xmlgui-rc-ark-shape.png`. Dolphin does this to its toolbar. The price is
   that a later KDE Frameworks which puts something new into File does not reach us.
5. **Ark 26.12.0**, for comparison: it starts *with* its menu bar. That is a mistake.
   Its code hides the menu bar ("hide menubar by default in code",
   <https://invent.kde.org/utilities/ark/-/commit/3451b145e>, 2026-09-28) one line
   before `setupGUI(… | Save)`, which reads the configuration and shows it again.
   Our program did the same with the calls in that order. Ark 26.08 still
   shipped a configuration file with `MenuBar=Disabled` in its place (read: `app/arkrc`;
   not run). So both of the
   owner's reference apps mean the menu bar to be hidden, and `kde.md` §1.1, which
   has Ark's "visible by default", describes the mistake.

The table of what `ui_standards.rc` places is in `standard.rs`, and was compared with
the file: `cargo test -p diogenes-idiom-kde --test ui_standards -- --ignored`, with
the file's path in `DIOGENES_UI_STANDARDS_RC`.

## For the realiser (M1.N)

- **Hide the menu bar after `setupGUI`, and on the first start only.** To know that it
  is the first, write something down, as Dolphin does. The absence of KDE's own
  entry `MenuBar` does not show it: `KMainWindow::saveMainWindowSettings` *removes*
  the entry when the menu bar is visible, unless a system-wide default exists (read:
  `kmainwindow.cpp` 6.33.0, lines 623–631). An app that hid it whenever there was no
  entry would hide it from everyone who wants it, at every start.
- **`KHamburgerMenu` needs `setMenuBar`, `setShowMenuBarAction` and `setMenu`**, and
  the binding has none of the three (`crates/diogenes-kde-qt6c-sys/vendor/` has no
  `KHamburgerMenu` unit). Until it has, `menu_bar_initially_visible` cannot be
  followed: a hidden menu bar without that button leaves only Ctrl+M.
- `options_show_menubar` does nothing by itself; the realiser connects it to
  `QMenuBar::setVisible`, and sets its check mark at the start (bug 171080, in Ark's
  and Dolphin's code).
- The window's collection equals the plan's `actions` and `catalog_actions`.
  "Show Toolbar" is in the menu and not in the collection.
- There was no status bar with these options, so none has to be hidden.

## What KDE needs and a definition cannot say

Each was met while writing a rule. None is worked around with a rule about the
archiver.

| Fact | Where it is wanted | What happens now |
|---|---|---|
| Whether each window is an app to its user, or one of several of an app | KDE's Quit (Ctrl+Q). Ark is one process for each window (`KDBusService::Multiple`), so Quit closes the one in front; ours is one process, and Quit closes all. An app with several windows wants Close (Ctrl+W) as well | no Close, as in Ark (`kde.catalog.close-only-if-declared`); Quit is the declared one |
| Whether there is a handbook | Help, F1 | KDE's item is there and leads nowhere. An app can remove the action; no rule can know to |
| What a file in the archive is called where KDE has "File" already | the menu bar | the wording clashes, see 1 above. "Entry" would not |
| That the picture on the first page is the app's own | Ark shows its logo there | the icon of its intent |
| That something deleted from inside a document has no trash to go to | KDE's "Delete" is Shift+Delete, because Delete is "Move to Trash". Ark gives its "Remove from Archive" the plain key | the plan has KDE's key. An override cannot change it: `KdePlan` has no noun for a standard action with other words or keys, and M2 will want one |
| What a scene is called | the title of a dialog | the words of the action that presents it, else the document's noun |

Not a gap: that the archiver declares no Close. KDE's File menu has a place for one,
and Ark leaves it empty.

## What the guidelines do not say

6 of the 73 rules have no source, and begin their citation with "no source found".
They are the way out of the clash of titles, the order of a context menu, which icon
conveys what, and three about columns. The number is low for a reason to be aware of:
**what Ark or Dolphin does counts as a source here**, since the owner named them as
what "KDE" means. The guidelines themselves are written for Kirigami and phones, and
for a window like this one they decide little beyond menus, wording and dialogs.

Where the guidelines and the two apps disagree:

- "Only show a hamburger menu by default if its contents can be kept to about 15
  items" (layout_and_nav). Dolphin has many more in its menu bar and hides it. The
  rule follows the apps, and keeps the hamburger's *own* list short.
- "Don't end with an ellipsis" (text_and_labels, "Placeholders"). Ark's search says
  "Type to search…". The rule follows the guidelines.
- The guidelines give "Are you sure you want to permanently delete all items from the
  Trash?" as a bad example and "Permanently delete all items from the Trash?" as a good
  one (text_and_labels, "Mood and tone"). Ark asks whether one is sure before deleting.
  The rule follows the guidelines: "Delete specimens? This cannot be undone."

## 2026-12-25, later: Close, and the menu bar's shape (0019 D1, D2)

The owner decided two things that the text above leaves open or has otherwise. It is
kept as it was written; where it differs, this section is what holds.

**There is a Close.** `kde.catalog.close-only-if-declared` is gone, and
`kde.catalog.close-tab-else-window` is in its place: every window with menus has
KDE's `file_close`, whoever declared one. The owner named Dolphin, Gwenview and
Okular from memory and asked for a check. What they do (26.12.0, read, not run):

| | Its Close | Where it stands | Keys | What it closes |
|---|---|---|---|---|
| Dolphin | `KStandardAction::close`, reworded "Close Tab", icon `tab-close` (`dolphinmainwindow.cpp` 1865–1867) | in Dolphin's own first section of File, after New Tab, not above Quit (`dolphinui.rc` 9) | the standard ones | the tab; with the last tab, the window (`dolphintabwidget.cpp` 397–406); a pinned tab not at all |
| Okular | `KStandardAction::close`, worded and drawn by KDE (`shell/shell.cpp` 573) | where `ui_standards.rc` puts it, above Quit; `shell.rc` does not mention it | the standard ones | the tab; with the last tab, only the document: the window stays and shows the welcome page (`shell/shell.cpp` 921–954). Disabled while nothing is open |
| Gwenview | **none.** No `KStandardAction::Close` and no Ctrl+W anywhere in its source; its `Quit` closes every window (`app/mainwindow.cpp` 389) | | | |
| Ark | none (above) | | | |

So the owner's memory is right about Dolphin, half right about Okular, and wrong
about Gwenview; the decision is theirs all the same, and Dolphin's behaviour is what
the rule follows. KDE's own words, place and keys were read in KDE Frameworks 6.33.0:
"Close", `document-close`, "Close document" (`kstandardactions_p.h`); above Quit,
between two lines (`ui_standards.rc` 27–32); **Ctrl+W and Ctrl+Esc**
(`kstandardshortcut.cpp` 80–86; the second was missing from our table of taken keys).

What the plan says: `file_close`, made by the realiser with `KStandardAction::create`,
`effect: CloseWindow`. `KdeCatalogActionPlan` gained `effect` for this, because a
catalog action was until now one that dispatches nothing, and this one has to dispatch
`Intent::CloseRequested`. No `KdeWindowFrame` has tabs, so there is no "close the tab"
to say yet; when there is one, the resolver chooses between the two and the realiser is
told. The File menu is Open…, a line, Close, a line, Quit. The `.rc` did not change, and
kept its version, because KDE's file places it.

Not settled by this: Okular's way, which on an empty window has nothing to close, and
for an app with one document in a window would make Close go back to "No archive open".
With one window for each archive, closing the window is the nearer meaning.

**The standard File and Edit stay.** The way out tried above ("Tried", 4: File renamed
to Archive, as in Ark) is not taken, so 0004's constraint on our file stands. The rule
`kde.menu.own-title-is-taken` now rests on that direction, with macOS and Windows as
what KDE's menu bar descends from, and no longer counts as unsourced: 5 of 73 have no
source. That "Open" under Edit reads oddly beside "Open…" under File is known and is
for M5 to resolve by wording.

In the table "What KDE needs and a definition cannot say", the first row loses "no
Close"; that Quit ends every window is still so, and still wants the fact. "Not a gap:
that the archiver declares no Close" still holds: the platform supplies it.

**Tried** the same day, as in "Tried" 1: a `KXmlGuiWindow` with the plan's actions (KF
6.33.0, Qt 6.12.1, `tools/headless-run --desktop kde`) and the checked-in
`diogenesui.rc`. File held Open… `file_open` (Ctrl+O), a line, Close `file_close`
(Ctrl+W; Ctrl+Esc), a line, Quit `file_quit` (Ctrl+Q), in that order; the accessibility
tree is `docs/milestones/m1/kde-xmlgui-rc-close-a11y.txt`. Triggering Close closed the
window. No picture of the open menu: a popup cannot be opened there without real input.

## 2026-12-25: independently reviewed

By somebody who did not write the rules. Every cited page and source file was fetched;
every link is alive, and the fragments are there. 30 of the rows were held against what
they cite, and **none claimed something its source does not say**. Two of them were run
(Close, above).

### What a KDE user would notice first in the M1 window

| | What they see | What it is |
|---|---|---|
| 1 | No recent files: not in File, not on the first page | **A rule that is missing.** `file_open_recent` is as standard as Close: Okular and Gwenview make it, `ui_standards.rc` has its place, and the guidelines want the first page to "show a list or grid of recently-accessed content" if privacy allows. macOS' rules supply it unasked. `KdeCatalogActionPlan` can carry it since it has an effect. The first page's list needs a plan noun |
| 2 | A right click on a file does nothing. Ark's menu begins with Preview and Open | **A rule that is missing**, as on GNOME: what opens an item is not in its context menu unless it is also declared as a selection action |
| 3 | Edit > Open, beside File > Open… | The clash of two menus called File is **a fact the definition cannot state** (a word for an item that is free on this platform); where the action goes is settled by 0019 D1.3; the words are the definition's, and wait for M5 |

Next after those: **Quit ends every window.** The apps differ, which the notes above do
not say: Dolphin's Quit and Okular's close *this* window (`DolphinMainWindow::quit` is
`close()`, and its What's This says "This closes this window"), Gwenview's closes all
(`closeAllWindows`), and an Ark is one process for each window. So with Close beside it,
Quit is the only one of the two whose reach a user has to guess.

A row was added for a decision that was in the resolver's code and in no table:
`kde.window.dialog-echoes-its-command`.

## What Quit closes (0019 D15)

As of 2026-12-25. Read, not run: the tags 26.12.0 and KDE Frameworks 6.33.0, and `master` of the same day
(Dolphin `622e62d4`, Okular `b011525f`), where the lines quoted say the same, some of them further down.

| | What its Quit is connected to | Several windows in one process? |
|---|---|---|
| Dolphin | `KStandardAction::quit(this, &DolphinMainWindow::quit, …)` ([dolphinmainwindow.cpp 1874](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp#L1874)), and [`DolphinMainWindow::quit()` is `close();`](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/dolphinmainwindow.cpp#L861) and nothing else, since before 2007 (`4908c5e60c`) | not looked at |
| Okular | `KStandardAction::quit(this, SLOT(close()), …)` ([shell.cpp 575](https://invent.kde.org/graphics/okular/-/blob/v26.12.0/shell/shell.cpp#L575)): `this` is the `Shell`, which is the window | yes: its Open makes a `new Shell` ([474](https://invent.kde.org/graphics/okular/-/blob/v26.12.0/shell/shell.cpp#L474)) |
| Gwenview | `qApp, &QApplication::closeAllWindows` ([mainwindow.cpp 389](https://invent.kde.org/graphics/gwenview/-/blob/v26.12.0/app/mainwindow.cpp#L389)) | |

Because Dolphin's Quit is `close()`, it goes through the same `closeEvent` as the title bar's button, and its question
before several tabs close is asked there, for both (lines 640–684). That is what M2.N has to do too. Dolphin's button for
yes is "Quit Dolphin", over "You have multiple tabs open in this window, are you sure you want to quit?": it
says "quit" of a window throughout.

**The standard action's own words are untrue for such an app.** KDE's table gives Quit the tool tip **"Quit application"**
([kstandardactions_p.h 74](https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/gui/kstandardactions_p.h#L74);
`KStandardAction::create` sets it) and no "What's This?" text. It is seen: `KMainWindow` installs a `KToolTipHelper`,
which shows an action's tool tip over the *menu* as well, wherever it says more than the action's text
([ktooltiphelper.cpp](https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/ktooltiphelper.cpp),
`handleMenuToolTipEvent`). Dolphin sets a "What's This?" on the action it gets back, "This closes this window."
(line 1875, since `bd788a3ff4`, 2019), and leaves the tool tip. So Dolphin says "Quit application", and with Shift "This closes this
window." Okular changes neither.

Ours sets both to "Close this window", by the plan's `description`. With both alike KDE shows the one, without "Press Shift
for more". The words are our own and not translated, as KDE's would be; that ends when the idiom's words have
catalogues. Close keeps KDE's "Close document", which is true as long as a window has one.

This replaces what is said of Quit above: 6 under "Beside Ark", the first row of "What KDE needs and a definition cannot
say" (that fact is not wanted any more: KDE's rule is one for all apps, until an app shows that it needs another) and
"Quit ends every window" in the review.

To falsify: connect to the action named in a newer tag; or open two Okular windows from one, and quit one.

## 2026-12-26: with Extract (M2.J)

As of 2026-12-26. What the definition's `extract` came to, beside what stands above. What was read for it is in `kde.md`, "Extracting on KDE".

```text
mainToolBar      Open | Extract All… | Extract Here v    <- space ->  hamburger button
                                       Extract To…
context menu     Extract Here, Extract To…               in the definition's order; the hamburger menu first, if nothing else shows it
could not open   [Open…], or if there is a way past: [Open Anyway]
Extract To, All  QFileDialog for a folder, titled like the command
a job            Plasma's notifications or KDE's window; and the bottom of its window
its questions    KIO::RenameDialog, KPasswordDialog, KIO::SkipDialog
```

What opens an item is still not in the context menu, because the archiver does not name it among the selection's actions; Ark's begins with Preview and Open. It
can do nothing until M5, and a dead entry at the head of the menu would be no gain. **Whoever builds M5 should name it there**; the rule `kde.context-menu.activation-first` puts it first.

## 2026-12-26, later: Ctrl+E (0019 D16)

As of 2026-12-26. What was read and run for it is in `kde.md`, "Ctrl+E in Ark". It changes this of what stands above:

```text
Edit             ..., Extract Here, Extract…             Ctrl+E: the selection, or else everything
Archive          Extract All…                            Ctrl+Shift+E
mainToolBar      Open | Extract All… | Extract Here v    <- space ->  hamburger button
                                       Extract…
context menu     Extract Here, Extract…
Extract…         QFileDialog, titled "Extract Selection"; with nothing selected, "Extract All". Its button says "Extract"
```

The rule: where the same operation is done to everything and to what is selected, and the author gave the first some keys and the second none, the second has them and does the first while nothing is selected; the first has them with Shift. "Everything" is the constant `ParamConstant::Everything`, bound or by default, and no other default is taken for it (0042 section 6). The names are
the archiver's own, in `apps/archiver/idiom/src/kde.rs`: the definition's "Extract To" is every platform's.

## 2026-12-27: the search, the panel, Properties, settings, rows in doubt and the ends of jobs (M3.E)

As of 2026-12-27. **Read, not run:** Ark and Dolphin at the tag v26.12.0; KConfigWidgets, KWidgetsAddons, KGuiAddons, KCoreAddons and Breeze's icons at v6.33.0; the guidelines from their
source, `content/hig/` of [develop-kde-org](https://invent.kde.org/documentation/develop-kde-org), of the same day. "Part" is Ark's `part/part.cpp`. No window shows any of this before M3.H.

### What the two apps do

| | Ark | Dolphin | Ours |
|---|---|---|---|
| **Folders first** | always, and nobody is asked (`archivesortfiltermodel.cpp` 70). It is in `lessThan`, so with the order turned round they are *last* | `SortFoldersFirst`, on (`dolphin_directoryviewpropertysettings.kcfg` 67); first in either direction | the rule says on; in either direction. Off until the owner has answered (0048 section 6) |
| **Search: case** | never counts (part 332) | does not, until a button is pressed (`kfileitemmodelfilter.cpp` 17, `filterbar.cpp` 56) | does not; no button |
| **Search: where** | a line above the view, closed by its button, or by Escape, which empties it too | at the bottom, with a lock that keeps the text from folder to folder | as Ark. We have no folder to change to |
| **Search in a tree** | `expandAll` while there is text, `collapseAll` when there is none (part 1718) | no tree but in its details view | folders with something in them open, and only those that were opened for it close again |
| **Nothing found** | an empty list | "No items matching the filter", or "… the search" (`dolphinview.cpp` 3043), a label in the middle, 1.3 times as large and dimmed | "No items matching the search", since our line says "Search" |
| **Nothing in it** | a warning: "The archive is empty or Ark could not open its content." (part 868) | "Folder is empty", the same label | "Archive is empty": when it could not be read we say that |
| **A long name** | the end is cut off, by Qt's default | cut in the middle, by its own default (`ElidingMode`, `dolphin_contentdisplaysettings.kcfg` 41) | in the middle |
| **Panel: there at first** | **yes** (`app/mainwindow.cpp` 228) | **no** (`dolphinmainwindow.cpp` 2538) | yes: Ark is the nearer app |
| **Panel: where, what heads it** | a dock at the right; an icon of 48 pixels and the name; of several "%1 files selected" | a dock at the right; a preview and the name; of several "%1 items selected" and `dialog-information` | a dock at the right, 48 pixels, Dolphin's words for several, since folders may be among them |
| **Panel: its command** | "Show Information Panel", in Settings, no key (part 355) | `show_information_panel`, `documentinfo`, F11, in View > Show Panels (2403, 2623) | Dolphin's name, icon, key and menu, with Ark's words |
| **Properties** | "Properties for *file*", modal, a form (`propertiesdialog.cpp`) | KIO's | "Properties for *archive*", not modal |
| **Settings: the dialog** | `KConfigDialog`, modal, `KPageDialog::Auto`: "Hide the icons list if only one page has been added" (`app/mainwindow.cpp` 438) | a `KPageDialog` with "OK", "Apply", "Cancel" and "Defaults", not modal, and without "Help" (`dolphinsettingsdialog.cpp`); asks "You have unsaved changes" if it is closed by its frame | `KConfigDialog`, `Auto`, not modal, no "Help", since there is no handbook. It asks nothing when it closes: that is Dolphin's own, and `KConfigDialog` has nothing of it |
| **Settings: a few choices** | radio buttons in a flat group box (`generalsettingspage.ui`) | radio buttons in a `QFormLayout`, the label in front of the first (`contentdisplaytab.cpp` 39) | radio buttons, as Dolphin |
| **An emblem on a row** | none | drawn over the icon's lower right corner (`kstandarditemlistwidget.cpp` 1603, "similar to KIconUtils::addOverlays") | the same, by `KIconUtils::addOverlays` |
| **Logging** | the categories `ark.part` and others | `org.kde.dolphin` (`src/CMakeLists.txt` 188) | `me.qyriad.Diogenes` |

### What the guidelines say of it

- [Getting input](https://develop.kde.org/hig/getting_input/): "Use a Switch for “instant apply” controls that take effect immediately. Use a CheckBox for everything else". "For 3 or fewer options with short text where vertical space is plentiful, use RadioButtons. For up to
  10 items, or where vertical space is limited, use a ComboBox. For more than 10 options, use a scrollable list view." So the same three settings are a switch and two lists on GNOME, and a check box and two pairs of radio buttons here. No row for more than ten was written: nothing has so many.
- [Capitals](https://develop.kde.org/hig/text_and_labels/#capitalization-and-punctuation): "sentence case when … The text is used as a label for a radio button, checkbox, combobox item, or placed in front of a control".
- [Inline help](https://develop.kde.org/hig/displaying_content/#inline-help-and-tooltips): "If the text is important for the user to understand and can be kept to the length of a brief sentence, place it inline below the control it affects."
- [Emblems](https://develop.kde.org/hig/icons/monochrome/emblem/): "used to indicate state", "typically overlaid on icons", in 8, 16 and 22 pixels. `KIconUtils` draws one of 8 on an icon of less than 32 (`kiconutils.cpp` 157), and Breeze has `emblem-warning` made for that size. So an emblem on an icon of 16 pixels, which GNOME's Files never has, is what
  KDE does.
- [Accessibility](https://develop.kde.org/hig/accessibility/): "say “system” instead of “computer”".
- [Ellipses](https://develop.kde.org/hig/text_and_labels/#ellipses): "if it always requires additional user input before it completes". **"Details…", which 0033 section 5 rules for KDE, has one and asks nothing.** It is built as ruled; by the guidelines, and by our own rule `kde.wording.ellipsis`, it is "Details". So it is to be, since 0033 amendment 50.

### For M3.H, from the sources

- `KConfigDialogManager` finds a widget by its name, `kcfg_` and the entry's. A `QGroupBox` whose buttons are all auto-exclusive and its own children is kept as the *index* of the one that is checked, if the entry is an `Int` (`kconfigdialogmanager.cpp` 151).
- It only ever disables what cannot be changed, and disables the buddy with it (`updateWidgets`).
- `KConfigDialog` makes "Help" by itself (`kconfigdialog.cpp` 42), so it has to be taken away: `setStandardButtons` after the constructor makes the buttons anew, and the constructor's connections are gone (that is Qt's way with them, and was not tried). Take that one button away: `buttonBox()->removeButton`.
- `KMessageDialog::setListWidgetItems` sets `NoSelection`, wraps nothing, and grows to 85 % of the screen: its text **cannot be copied**. 0033 section 5 wants that "where the platform's list allows it"; KDE's does not.
- `KJob::setProgressUnit` only stores the unit. The percentage changes with the next `setProcessedAmount` *in that unit* whose number differs, and not while the total is 0 (`kjob.cpp`, `emitPercent`).
- `KStandardAction::Find` while Ark's line is there selects what is in it (part 1710).
- `QDockWidget::toggleViewAction()` is put into the collection under our name, given an icon and enabled (`DolphinMainWindow::createPanelAction`); its text is the dock's title until it is given another.

To falsify: start Ark and Dolphin with an empty configuration and see which has its panel; open Ark's settings with every page but one taken away; mark a file in Dolphin with an overlay plugin at an icon size of 16.

### 2026-12-27, from building the list (M3.H)

- **Ark's list scrolls by rows** (Qt's own; no call in `part/archiveview.cpp`, v26.12.0), Dolphin's by pixels (`kitemlistcontainer.cpp`). Breeze does not change it: a `QTreeView` under Breeze 6.8.4 moved forty rows when it was told to go on by forty. Ours goes by pixels.
- **Dolphin leaves its filter line with Return, and with an arrow or a page key** (`filterbar.cpp`, `keyPressEvent`), and its Escape empties the line first and closes it the second time. Ark's Escape does both at once, and there Return does nothing. Ours: Ark's Escape, Dolphin's Return.
- **Ark opens a folder that is alone** at the top of an archive as it is listed, and again when a search ends (`expandIfSingleFolder`, `archiveview.cpp` 46). Ours does since then (`kde.collection.opens-a-lone-folder`), and leaves it closed if somebody has closed it.
- **Dolphin offers its columns by keys too,** in View, "Show Additional Information". Ours are only in the menu of the header, which no key opens.

## 2026-12-27: names that Qt takes for markup, and what the two apps remember (a follow-up to M3.H)

As of 2026-12-27. Run with Qt 6.12.1 and KDE Frameworks 6.33.0 where it says so; else read, at the tags v6.33.0, Plasma v6.8.4, Ark and Dolphin v26.12.0, Qt v6.12.1.

### Where a file's name is read as something else

Tried with an archive called `a <h1>torn[*] &lt;.zip` that has `a <img src=x>one.bin` in it, and read in the sources of each.

| Where | What it does | Ours |
|---|---|---|
| **A window's title** | no markup, but `[*]` is the place of the mark for unsaved changes, and vanishes ([`windowTitle`](https://doc.qt.io/qt-6/qwidget.html#windowTitle-prop)). Run | doubled, which Qt shows as one |
| **A `QLabel`** nobody has told otherwise | guesses (`Qt::mightBeRichText`): the first `<` of the first line that a known tag follows, or a `&lt;` before that | every label of ours is told that it is plain |
| **`KMessageWidget`** | as its `textFormat` says | plain, or our own markup with the names escaped |
| **`KMessageDialog`**, its text | guesses, and is not to be told | our own markup if it looks like any |
| the same, its list | a `QListWidget`: never | – |
| **A tool tip** | guesses, and has no format to set (`QToolTip`) | escaped if it looks like markup |
| **`KSqueezedTextLabel`** | sets its whole text for its tool tip each time it is cut (`squeezeTextToLabel`), whatever format the label has. Run: the panel, and both places in `KIO::RenameDialog`, whose labels are plain | an event filter on `ToolTipChange` puts it right |
| **KDE's own window of a job** (`KWidgetJobTracker`) | the two values of `description` are in labels that guess, and nobody can have these. Run: the tag was gone from the name | a U+2060 after each `<`, which shows nothing and makes it no tag |
| **Plasma's list of jobs**, the same values | plain (`JobDetails.qml`) | the same; the U+2060 is not seen there either |
| **the same, `infoMessage` and `errorText`** | **always markup** (`Job::text`, `Body.qml`: a `<style>` and then the text, in a `SelectableLabel`). Not run | the reason is escaped; the info messages quote no name |

Qt Quick loads a picture that such a text names, and "This functionality includes loading images remotely over the network" ([`Text`](https://doc.qt.io/qt-6/qml-qtquick-text.html#textFormat-prop)). So an entry's name in the reason of a failure could have made Plasma ask somebody's server for one. Read, not tried.

*To falsify:* `cargo xtask verify kde --only job-among`; for Plasma, let a job of any app fail with `<h1>x` in its `errorText`.

### Seen in passing

- **`QCoreApplication::quit()` does nothing before the event loop runs.** So a test of a quit needs `app.run()`.
- **A `QLoggingCategory` writes to the journal, and not to `stderr`, if that is no terminal** and Qt was built for the journal, as Nixpkgs' is. `QT_FORCE_STDERR_LOGGING=1` changes that. Whoever asks a user for our log has to say `journalctl --user`, or that.
- **`kwriteconfig6 --notify` is not always heard.** It ends without waiting until the bus has its message. `dbus-monitor` on `org.kde.kconfig.notify` in a `headless-run` session heard 199 of 200 on an idle machine, and 256 and 259 of 300 with four cores and eight busy loops; every one was in the file. A program that stays, as System Settings does, has
  the time. So a script that sets something of a running app may have to say it twice, and `verify kde` does. The same value again is no change, and nobody is told.
- **KIO writes an address that is no file of this machine with its escapes:** the source of a taken name reads "archive:/…/a %3Cimg src=x%3Eone.bin" (`toDisplayString`).

### What is not there, and what the two apps do. Three questions

| | Ark | Dolphin | Ours |
|---|---|---|---|
| **A report's text can be copied** | it has no such report; an error is a `KMessageWidget`, whose text can be selected | no such report; errors likewise | the sentence above the list can be selected, and the list cannot: `setListWidgetItems` sets `NoSelection` (`kmessagedialog.cpp` 307) |
| **Columns: chosen, remembered** | nobody chooses: a column is there if the archive has anything for it (`archivemodel.cpp` 438 to 510) | for each folder, or for all, with the view's other properties (`viewproperties.cpp`) | chosen, and not remembered |
| **Columns: by keys** | – | View > "Show Additional Information", a check mark for each (`dolphinviewactionhandler.cpp` 334 to 345) | no way: Qt gives a header no focus |
| **The settings dialog remembers its size** | no: `KConfigDialog`, as it comes (`app/mainwindow.cpp` 440 to 461) | yes: `KWindowConfig`, in the *state* file, group `SettingsDialog` (`dolphinsettingsdialog.cpp` 118 to 125) | no |

1. **Is a report to be copied?** 0033 section 5 wants it "where the platform's list allows it", and KDE's does not. `KMessageDialog::setDetails` would show the same text in a `QTextBrowser`, which can be copied from and is folded away at first; or the box gets a "Copy" of its own, which no KDE box has. Which failed is what somebody would send to whoever made the archive.
2. **Where are chosen columns remembered, if at all, and is there a command for them?** Ark's answer needs none of it. Dolphin's needs a place by document or by app that no plan has, and a submenu that is made of the list's columns, for which the plan has no noun. Without the submenu nobody can choose by keys, and [the guidelines](https://develop.kde.org/hig/accessibility/) say: "attempt to interact with every UI element solely with the keyboard".
3. **Does the size of the settings dialog matter?** It has one page that fits. Dolphin has up to five. Nothing was done.

### "Packed to: 0 %"

1.3 MiB of 288.0 is 0.45 %. Rounded to a whole number that is nothing, and nothing is what it is not.

- **Ark** has a column "Rate" with the part that was *saved*, cut off and not rounded: here "99 %", and for a file that grew "--" (`archivemodel.cpp` 90 to 104). Its Properties have the other way round, with one decimal: "Compression ratio: 221.5" (`propertiesdialog.cpp` 55).
- **Our plan has no rule for it.** The value is `Ratio { part, whole }`, "shown as a percentage" (0015 D4), and both realisers round to whole ones by themselves (`crates/diogenes-realise-kde/src/collection/cells.rs`, `crates/diogenes-realise-gnome/src/collection/format.rs`). Likewise 99.6 % reads "100 %", as if nothing had been packed.

**Question 4:** what does a share read as that is not 0 and rounds to it, or not 100 and rounds to that? "Less than 1 %" and "0.5 %" are both possible; the column is 100 pixels wide, and every platform is concerned.

## 2026-12-27: whose words an operation has (motion 39)

Read in KDE Frameworks 6.33.0 and Ark 26.12.0, and in the guidelines as served that day. Nothing was run.

- **`KMessageBox::warningContinueCancel` says "Continue"** unless it is told otherwise (`KStandardGuiItem::cont()`). Its documentation wants the caller's verb: "To be used for questions like "You are about to Print. Are you sure?" the continueButton
  should then be labeled "Print"." The box adds the app's name to the title ([kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h#L337)).
- **A `KJob` describes itself by a title and labelled values, not by a sentence:** "Copying", with "Source" and "Destination"; also "Moving", "Renaming", "Deleting", "Examining", "Transferring", "Creating directory"
  ([job.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job.cpp#L99)). Each title is a string of its own, with the context `@title job`.
- **A full disk has one sentence for every operation of KIO:** "There is not enough space on the disk to write %1." ([job_error.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job_error.cpp#L220)). A copy that will not fit ends with that error before
  it begins, and offers no way to go on (`copyjob.cpp` 1302). Ark refuses too: "No space available on device %1" (`kerfuffle/jobs.cpp` 409).
- **The guidelines:** labels of buttons begin "with an action verb": "Bad: Yes. Good: Apply" ([text and labels](https://develop.kde.org/hig/text_and_labels/)). A dialog's title begins with a verb too, and echoes the label of the button that opened it.
- **Translation:** "keep sentences together and clearly structured (or "no word puzzles"), even at the cost of some repetition". A single word given to a sentence as an argument ("This contact is now %1.") is among the bad examples
  ([ki18n, programmer's guide](https://invent.kde.org/frameworks/ki18n/-/blob/master/docs/programmers-guide.md), `master`).

To falsify: search `src/core` of KIO for a sentence into which the name of an operation is put.

## 2026-12-27: what Ark extracts of a folder that a search shows (motion 55)

Ark 26.12.0, **read and not run**. Its search keeps the folders on the way to a match (`setRecursiveFilteringEnabled(true)`, [archivesortfiltermodel.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivesortfiltermodel.cpp)) and opens everything.
**A selected folder is extracted whole, with what the search hides:** `Part::getSelectedIndexes` maps the selection to the model behind the filter, and `Part::addChildren` walks that model ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1188)). Extracting by the button, by the dialog and by dragging all go through it. Ours takes only what was found (0003, amendment 63).

*To falsify:* in Ark, a ZIP with `docs/a.txt` and `docs/deep/b.txt`; Ctrl+F, "b.txt", select `docs`, Extract; look whether `a.txt` is there.

## 2026-12-27: how wide a column is in Ark and Dolphin, and what Qt looks at for it (motion 57)

Ark and Dolphin 26.12.0, Qt 6.12.1. **Read;** Ark was seen by the review at the end of M3 (`docs/milestones/m3/review/kde-deep-names-in-ark.png`).

- **`ResizeToContents` does not look at every row**, against what `kde.column.width-by-value` (until M3.AI) and `m3-kde-looked-at.md` W2 say. `resizeContentsPrecision` is 1000 rows by default, beginning with those in view; 0 is the visible ones, −1 all ([qheaderview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview.cpp#L1323), `QTreeView::sizeHintForColumn`).
  The indentation is part of the hint (`QTreeViewPrivate::widthHintForIndex`). A section in this mode cannot be dragged.
- **Dolphin** measures titles and texts in the font, for 200 ms at the most, and gives the first column what is left. If that is too little it shrinks the first column down to `iconSize * 2 + 200` pixels, whatever the depth, and scrolls beyond that (`preferredColumnWidths`, `applyAutomaticColumnWidths` in [kitemlistview.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kitemlistview.cpp#L2673)).
  Widths that somebody has dragged are kept in pixels, for the folder.
- **`QTreeView::scrollTo` brings the beginning of the column into view** if the cell is wider than the viewport, and not the text of a deep row.

*To falsify:* `kde-deep-names` in Dolphin (the folder unpacked, folders opened in the details view, window 616 wide); in Ark an archive of 40 levels, and the arrow keys down to the last.

## 2026-12-27: what KDE titles a box about a job (motion 58)

KJobWidgets and KWidgetsAddons 6.33.0, Ark 26.12.0. **Read, nothing run.**

- **No title, and so "Error" or "Information".** `KDialogJobUiDelegate`, which is KIO's too, calls `KMessageBox::error(widget, message)`; so does Ark when an extraction fails (`Part::slotExtractionDone`), against `docs/milestones/m3/kde.md`, which has it in a `KMessageWidget`. That one is for an archive that could not be loaded.
  An empty text given to `KMessageDialog::setCaption` stands for the kind's own title.
- **Ark has a list of what was left out,** of archives and not of entries: `BatchExtract::showFailedFiles`, a `KMessageBox::informationList`.
- **The guidelines on dialog titles:** "If the dialog was opened from a button or menu item, echo its label in the dialog title", with "Properties for [file name]" as an example ([text and labels](https://develop.kde.org/hig/text_and_labels/)).

- **Breeze cuts a title in its middle** (`Qt::ElideMiddle`), so what comes first survives. As of 2026-12-31, Qt 6.12.1, KWin nested in sway, seen: a box 418 pixels wide with a title of 79 characters shows the first 25 and the last 25, "Could Not Extract photogr…er 2025-26.zip — Diogenes" (`docs/milestones/m3/kde-title-long-name.png`).

*To falsify:* extract with Ark into a folder that may not be written to, and look at the title.

## Run on 2026-12-27: Ark's search, deep trees in Dolphin and Ark, and Dolphin's hidden sort (motions 55, 57, 59)

As of 2026-12-27. Ark 26.12.0, Dolphin 26.12.0 (`--version`), Qt 6.12.1, KIO 6.33.0, from the nixpkgs that `flake.lock` names, all from the binary cache. `tools/headless-run --desktop kde` (KWin nested in sway), keys and clicks by `keyboard.py` and `pointer.py`, a fresh `XDG_CONFIG_HOME` for each, as root.
**Everything in this section was seen running**, unless it says otherwise. Widths are of the header's sections, in pixels: Ark's from the accessibility tree, Dolphin's from the lines between the titles in the captures. Captures are in `docs/research/captures/`.

### What Ark extracts of a folder that a search shows

A ZIP with `docs/a.txt` (1500 bytes), `docs/deep/b.txt` (2) and `other/c.txt` (80), and no entries for the folders. Ctrl+F, "b.txt".

- **The tree shows the folders on the way, opened:** `docs`, `deep`, `b.txt`. `other` and `a.txt` are gone. `docs` still says "1.5 KiB", the size of all of it, and its panel "1 Folder, 1 File (1.5 KiB)", though no file but `b.txt` is to be seen (`ark-search-folder-selected.png`).
- Each time: a click on the row, the toolbar's "Extract", and in the dialog the defaults: "Extraction into subfolder" and "Preserve paths when extracting" ticked, "Selected files only" chosen; only the subfolder's name was typed (`ark-search-extract-dialog.png`).

| Selected | What was on the disk afterwards |
|---|---|
| `docs` | `docs/a.txt` **and** `docs/deep/b.txt` |
| `b.txt` (`ark-search-match-selected.png`) | `docs/deep/b.txt` |
| Ctrl+A: the three rows, "3 files selected, 1.5 KiB" | `docs/a.txt` and `docs/deep/b.txt`; not `other/c.txt` |

So Ark takes the whole folder, as was read. Nothing in its window says that more came out than the list showed, except those sizes. "Quick Extract To…" and dragging were not tried.

### A tree twelve levels deep

`project-root/source-tree/main-module/…/deepest-folder`, twelve folders with names of 11 to 15 characters, each with a file `file-at-level-NN.txt` beside the next folder; as a folder for Dolphin, as a ZIP for Ark. The window was set to 850 × 800 by a KWin script (`workspace.activeWindow.frameGeometry = …`). Opened with Right and Down.

**Dolphin.** `[DetailsMode] ExpandableFolders=true` written into `dolphinrc` before the start (a second session without a `dolphinrc` drew the lines of a tree as well, but had no folder in it to open), Ctrl+3 for the details, F11 for the Information panel, which is not there at first; "Places" is, 140 wide. Columns: Name, Size, Modified.

| | Name's width | What can be read |
|---|---|---|
| As it comes, with large icons (`dolphin-deep-tree-as-it-comes.png`) | 318, then 297 once there is a scroll bar at the right; **it did not change with the levels.** Each level takes 52 | `main-module`, the third, is "main-…odule", the fourth "j…s", **from the fifth on no name at all.** The icons go on to the right, over the sizes and dates, and out of the view |
| Smallest icons, Ctrl+- (`dolphin-deep-tree-small-icons.png`) | 318; each level takes 22 | the ninth folder is shortened, the twelfth is "d…r", the file in it has no name |
| The same without "Places", F9 (`dolphin-deep-tree-small-icons-no-places.png`) | 459 | everything |
| Smallest icons, "Places" again, the window 760 and 640 wide (`dolphin-deep-tree-640-wide.png`) | **232 at both** | no name from the ninth folder on |

- **There is no scroll bar for the deep names.** At 850 there was none at all. One came at 760 and below, when the *columns* with the name at 232 no longer fitted. 232 is the `iconSize * 2 + 200` that was read, for icons of 16. Scrolling with it does not widen the name.
- The status bar and the panel have the name of the row with the keyboard, and that is the only place where it can be read. Whether a tooltip has it was not looked at.

**Ark**, the same tree and window (`ark-deep-tree-12-levels.png`): every name whole, down to `file-at-level-12.txt`. The column was 180 with one folder open and **grew by 20 with every level, to 400**; closing `project-root` made it 127 at once. The other columns are scrolled to.

### What Ark's column is measured by

- **Not by what is in view, and not by all rows.** Two ZIPs of 3000 files called `row-NNNN.txt`, in one of which row 500 has a name of 80 characters, in the other row 2500. Neither row was in view at the start. With the long name at 500 the column was 583 wide from the start; at 2500 it was 131. That fits Qt's 1000 rows from the first one in view.
- **Scrolling did not measure it again.** The widths stayed at 583 and 131 after the wheel, End, two Page Ups, and typing "row-2500" to get to that row. There the long name is **cut, "row-2500-a-…"** (`ark-long-name-in-row-2500.png`). So Ark's columns hold still while one scrolls, and the price is a cut name after the first thousand.
- **With 40 levels the keyboard does lose the names.** Down and Right to the bottom of a chain of 40 folders, the window 850 wide, the column 953: the list stands at the column's beginning, the names are cut from the 28th folder on and gone from the 32nd, and the current row, a file, is an empty stripe (`ark-deep-tree-40-levels-by-keys.png`). Up and Down change nothing. Right on that file, which has nothing to open, scrolled the list sideways by a step.

### Dolphin: the column that is sorted by is put away

Six files whose orders by name, size and date differ. A click on "Size" (largest first), then a right click on the header and "Size" un-ticked (the same list as "Show Additional Information", which was not used itself).

- **The order stays**, largest first. No title has an arrow (`dolphin-sorted-column-hidden.png`).
- View > Sort By has every role, "Size" is still chosen, and "Largest First" (`dolphin-sorted-column-hidden-menu.png`).
- Ticked again, "Size" is back with its arrow and the same order, but as the *last* column, after "Modified" (`dolphin-sorted-column-back.png`).

*To falsify any of it:* the steps above; the archives are a few lines of Python's `zipfile`.

## Run on 2026-12-31: what Qt measures, and what it leaves out (M3.AI)

Qt 6.12.1. "Seen" is our own app or its tests, with the store's own model; the captures are KWin's with Breeze (`docs/milestones/m3/kde.md`, "How wide the names are"). The rest is read.

**How many rows, and what that does** (from 0067, "What was checked": PySide6, Fusion, 9 pt, one name of 70 characters in row 600, 420 pixels left over):

| `resizeContentsPrecision` | Width of the name | Time with 100,000 rows, Python's model |
|---|---|---|
| 0, 200, 500 | 420, the name cut | 200: 1.0 ms |
| 1000, the default | 436, whole | 5.0 ms |
| all | 436, whole | 506 ms |

- **What it costs with our model:** 15 to 19 ms for the thousand rows, in a release build, and two thirds of that is to find each file's icon in `QMimeDatabase`. With one icon for all, 10 to 11 ms (median; 0062, amendment 6). The delegate asks for the icon to know its size.
- **The last row is left out** of a list that is longer than the precision and stands at its end. `sizeHintForColumn` goes back `maximumProcessRows` rows from the last one, begins there and stops after that many, which is one short ([qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2947)). Seen: after End the name of the last row was "a…t".
  It depends on the window's height, since `firstVisibleItem` gives the height that is out of sight as a negative number for rows of one height, and `lastVisibleItem` takes it as a positive one, so that the last row in view can be missed by one.
- **`scrollTo` leaves one pixel of a row below the view:** it goes up by `rect.bottom() - area.height()` (line 1230), and `QRect::bottom()` is the last pixel and not the one after it. Nothing of a text is lost by it.
- **A scroll bar that comes at the bottom covers the last row,** and Qt does not scroll for it, though the keyboard is on that row. Seen.
- **By keys:** Qt scrolls to the beginning of a column that is wider than the view, so names in a deep tree are left out of sight. **Left closes an open folder only while the list is not scrolled sideways;** otherwise it goes to the folder that this one is in (`moveCursor`, line 2307). So deep in a tree, where our list now follows the name, Left at an open folder leads out of it and closes nothing. Seen: 40 levels, Left at the open "level-38" led to "level-37", and both stayed open. By the keys Ark's list stays at its beginning (the run of 2026-12-27 above), so by the same line it should close there; not tried. (Ours closes it since 2027-01-01, `0072`; the run of that day is at the end of this file.)
- **`QFontMetrics` rounds** what `QFontMetricsF` says, so a column made for a text by it can be a part of a pixel short, and then the text has a "…".
- **Another font reaches a running app** by the signal `refreshFonts` of `org.kde.KDEPlatformTheme`, sent by hand here. The older `org.kde.KGlobalSettings.notifyChange` did nothing here. Seen: the columns and the panel follow. No such signal was found for another locale.

Whether Qt's authors know of the two that are off by one was not looked up.

*To falsify:* `cargo test -p diogenes-realise-kde --test names`; `cargo run --release -p diogenes-realise-kde --example kde-names-at-scale`, with `QT_QPA_PLATFORM=offscreen`; for the last row, any `QTreeView` of more than 1000 rows whose last one has the longest name: End, then a double click on the edge of its column.

## Run on 2026-12-31: what Ark and Dolphin say after a job that was cancelled (motion 67)

Ark 26.12.0, Dolphin 26.12.0, KIO 6.33.0, KWin nested in sway, `tools/headless-run --desktop kde`, as root. `tools/headless/job-view-server.py` stood in for Plasma's list of jobs, and "cancel" was pressed there, 1.5 to 2 seconds after the job had shown itself.
A ZIP of 120,000 files of 200 bytes in 200 folders; for Dolphin the same, unpacked.

| | Left on the disk | Said |
|---|---|---|
| **Ark**, "Extract" into the folder of the archive | 34,787 files in 58 folders, each whole | **nothing**: the window is as before (`ark-cancelled-extraction.png`). The job ends with `error: 1` and an empty message |
| **Dolphin**, a folder pasted into another | 7,168 files, whole, and all 200 folders, most of them empty | **nothing**. The same `error: 1` |

*Read:*
- 1 is `KJob::KilledJobError`, and `KIO::ERR_USER_CANCELED`. Plasma takes such a job off its list without a notice: "When user canceled job …, remove it without notice" (`JobPrivate::finish`, [job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/job_p.cpp), `master`).
- KDE's delegate shows no error for it (`KDialogJobUiDelegate::showErrorMessage`, [kdialogjobuidelegate.cpp](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kdialogjobuidelegate.cpp#L159)), and Ark leaves it out by hand in `Part::slotExtractionDone` and `BatchExtract::slotResult`
  ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1254)). If "Open destination folder after extraction" is ticked, Ark opens that folder after a cancelled extraction too: the branch for success takes both. (Read, not tried.)
- **So a `KJob` that ends as killed cannot tell anything in Plasma,** also not by an `infoMessage` sent before.

*To falsify:* the steps above.

## Run on 2027-01-01: the arrows, minus, and what Qt shows while a folder closes (M3.AP)

Qt 6.12.1. "Seen" is our own app in KWin with Breeze (`tools/headless-run --desktop kde`), photographed by `grim` in a loop, which gave about one picture for each 16 ms; or our tests. Line numbers are of [qtreeview.cpp 6.12.1](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp).

- **Left** closes an open row only while the horizontal scroll bar is at its minimum (`moveCursor`, line 2309), and otherwise goes to the row around it. From right to left the two arrows change places first. Right opens, and has no such condition. This is [QTBUG-118515](https://qt-project.atlassian.net/browse/QTBUG-118515), reported on 2023-10-17, without a fix version on 2027-01-01. The documentation ("Key Bindings") names no condition.
- **Minus** closes the current row wherever the list stands (`keyPressEvent`, line 2115), and scrolls nothing.
- **An arrow that changed no current row is offered to the window,** unless Qt's private `moveCursorUpdatedView` is set (`QAbstractItemView::keyPressEvent`). Whoever overrides `moveCursor` and closes a row there has to accept the event.
- **`expandAll` marks files as open,** and everything else without children. `isExpanded` is true of them. So from the beginning of the list the first Left on a file "closes" it, which nobody sees, and the second leads out. Seen in our search, before it was mended.
- **While a row closes, everything below it is two pictures.** `collapse` paints the rows that go away and those that come up at that moment (`prepareAnimatedOperation`, `beginAnimatedOperation`), and `paintEvent` shows them until the animation ends; the rows above, and the row itself, are painted live. Whatever scrolls or changes a column meanwhile moves only what is above. Seen both ways: sideways, when our column got narrower in the next turn, and upwards, when the vertical scroll bar was cut to the new height.
- **Qt's own Left does the second of these:** after `collapse` it calls `updateGeometries()` (line 2339). Near the end of a list the rows above go up at once and the row that closes is hidden by the picture. Found with a breakpoint in the running app. `collapse(index)` by itself, and so minus and a click on the branch, does it only when the animation ends.
- **The animation lasts 250 ms,** what a `QVariantAnimation` has unless told otherwise, and nothing tells it, whatever the style says. `SH_Widget_Animation_Duration` only says whether there is one. In a headless session without any settings Breeze's is on.
- **A view does not end it when the keyboard goes on.** `setState(NoState)` does, and the rows are then painted live.

Whether Qt's authors know of `updateGeometries` in that place was not looked up. Older versions than 6.11.3 were not tried.

*To falsify:* `cargo test -p diogenes-realise-kde --test names` ("a plan can leave the outward arrow to Qt" pins the first point; "while Qt shows how a folder closes nothing moves" the pictures); for Qt's own jump, any `QTreeView` with Breeze, a folder open that fills the list, the list at its beginning sideways and the folder at the top of the view: Left.

## Why Breeze cuts a text that has room

As of 2027-01-01, Breeze 6.8.4, Qt 6.12.1. Read, and then run with our own view in the dev shell.

`QCommonStyle` leaves `PM_FocusFrameHMargin + 1` free at both sides of a text in a cell. Breeze wants more: 2 pixels of padding at each side, and up to 2
of margin, by which place among the columns the cell has (`Helper::itemViewItemMargins`; one less at each side in a view with a frame). In a cell that is
as wide as `sizeFromContents(CT_ItemViewItem)` says there is room for all of it.

In a narrower one Breeze takes from its own part first, "so the inset itself cannot cause elision", as the source says
([`Style::subElementRect`, `SE_ItemViewItemText`](https://invent.kde.org/plasma/breeze/-/blob/v6.8.4/kstyle/breezestyle.cpp#L1060)). How much the text can
spare it asks `QFontMetrics::horizontalAdvance`, which is an `int` and rounds to the nearest pixel. Then `QCommonStyle` cuts a text whose
`naturalTextWidth`, which is not rounded, is more than what is left
([`calculateElidedText`](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/styles/qcommonstyle.cpp#L838)). So a text of 60.3 pixels is left 60, and is
cut, until the cell is so wide that Breeze has its whole part. A text of 59.8 is left 60 and is whole with any part of it.

- That is why a text needs up to 5 pixels more than it takes, and why it goes by fractions of a pixel which one does: "1,023.9 KiB" was cut in a column
  measured for "1,023.9 MiB", with 6 pixels beside it.
- It is a fault of Breeze's: `QFontMetricsF` and rounding up would do what the comment says. Nothing was sent to KDE.
- A view that gives a cell what the style asks for never meets it. `QAbstractItemView::sizeHintForIndex` does, so a column that is as wide as its contents
  is right in every KDE program; a width that is worked out from `horizontalAdvance` and the margins of `QCommonStyle` is not.
- **Whether a text is whole has to be seen from its ink.** Before Breeze cuts a right-aligned text it moves it, by as much of its part as the cell lacks.
  A picture of the cell that changes does not say yet that something is missing.

**To falsify:** have `width_of_widest_text` (`crates/diogenes-kde-toolkit/src/tree_columns.rs`) answer the greatest `QFontMetricsF::horizontalAdvance`,
rounded up, and 6. `cargo test -p diogenes-realise-kde --test names` then names 657 cells at 10 and 14 points that are not painted as with room to spare.

## "+N" for what is not shown

As of 2027-01-01. Two programs of KDE's write the number of things that are there and not shown as an addition (found by 0074, read again here):

- **Klipper**, in a row with pictures of copied files: `i18ndc("klipper", "Indicator that there are more urls in the clipboard than previews shown", "+%1", additionalItems)`
  ([`UrlItemDelegate.qml`, v6.8.4](https://invent.kde.org/plasma/plasma-workspace/-/blob/v6.8.4/klipper/declarative/qml/UrlItemDelegate.qml#L99)).
- **Merkuro**, in a day without room for all its events: a button "+%1", and "Show %1 more entries" for a screen reader. On its main branch on that day
  ([`DayGridViewForeground.qml`](https://invent.kde.org/pim/merkuro/-/blob/master/src/calendar/qml/MainViews/DayGridViewForeground.qml), commit 3916fe8), not in
  v26.12.0. This one was not read again.

Neither is a cell of a list. Both write the "+" themselves. `QLocale::positiveSign()` has more than that in some locales (run, Qt 6.12.1, and held by a test of
`diogenes-kde-toolkit`), and the mark decides where the sign stands (seen in KWin, by `LC_ALL`, in windows of either direction):

| Locale | 12,356 added | Code points before the digits | The sign stands |
|---|---|---|---|
| `en_US`, `de_DE` | +12,356, +12.356 | U+002B | left of the number; right of it in a line from right to left |
| `he_IL` | ‎+12,356 | U+200E U+002B | left |
| `fa_IR` | ‎+۱۲٬۳۵۶ | U+200E U+002B | left |
| `ar_EG` | ؜+١٢٬٣٥٦ | U+061C U+002B | **right** |

**`ar_EG` is not "Arabic".** *Run on 2027-01-01,* `QLocale::positiveSign()` and `zeroDigit()` of every locale that Qt 6.12.1 has, which are those of CLDR 48.2 ([qt_attribution.json](https://github.com/qt/qtbase/blob/v6.12.1/src/corelib/text/qt_attribution.json)). These have a mark:

| The sign | The digits | Locales |
|---|---|---|
| U+061C U+002B | Arabic-Indic, U+0660 | `ar_` with BH, DJ, EG, ER, IL, IQ, JO, KM, KW, LB, MR, OM, PS, QA, SA, SD, SO, SS, SY, TD, YE; `sd_PK`, `sdh_IQ`, `sdh_IR` |
| U+200F U+002B | Arabic-Indic | `ckb_IQ`, `ckb_IR` |
| U+200E U+002B | **Latin** | `ar_001`, `ar_AE`, `ar_DZ`, `ar_EH`, `ar_LY`, `ar_MA`, `ar_TN`; `he_IL`, `ur_PK` |
| U+200E U+002B | U+06F0 | `fa_IR`, `fa_AF` |
| U+200E U+002B U+200E | U+06F0 | `az`, `bgn`, `lrc`, `mzn`, `ps` wherever they are written in Arabic letters; `ks_IN`, `pa_PK`, `ur_IN`, `uz_AF` |

`QLocale("ar")` is `ar_EG` in Qt, where CLDR's own `ar` is that of the world, `ar_001`, with Latin digits.
On which side the sign stands was laid out with `QTextLayout` in lines of either direction, for ten locales: right of the number in `ar_EG`, `ar_SA` and `ckb_IQ`, left of it in `ar_MA`, `ar_AE`, `ar_001`, `he_IL`, `fa_IR` and `ur_IN`, and in `en_US` by the line's direction. Those with U+061C or U+200F have it to the right, and those with U+200E to the left.

A program in which Qt finds its own translation into such a language is from right to left by itself, and `-reverse` then turns it the other way.
