# The archiver on KDE, used by somebody who wanted it to fail (the review at the end of M3)

As of 2026-12-27, at commit `4e49793`. Qt 6.12.1, KDE Frameworks 6.33.0, Breeze 6.8.4, KWin 6.6.6 nested in sway, a debug build staged in a clone of its own, under `tools/headless-run --desktop kde`.
Beside it Ark 26.12.0, run, and the sources of Ark and Dolphin at v26.12.0, KIO, KWidgetsAddons and KXmlGui at v6.33.0 and Qt at v6.12.1, read. "Seen" is seen running, "read" is read in a source. Captures are `docs/milestones/m3/review/kde-*.png`.
No code, plan or decision was changed. Commits after `4e49793` were not looked at.

**5 wrong, 5 not of this desktop, 10 rough, 3 questions.** W2 and W5 are what a KDE user would meet first.

## What was run

- About 45 sessions by `keyboard.py` and `pointer.py`, with a screenshot after most steps, and the accessibility tree for who has the keyboard. `job-view-server.py` stood in for Plasma's list of jobs in most of those with a job.
- ZIPs from Python's `zipfile`: 32 files whose names are markup, `&File`, `&amp;`, `%1 {entry}`, `[*]`, a line break, a tab, U+0085, an override, Hebrew, Arabic, 60 combining marks, joined emoji, a zero width space, 230 letters, blanks alone, `..`, an absolute path, both normal forms of "é", three cases of one name, a file and a folder of one name;
  archives *called* `<b>arc&amp;h<b> &File %1.zip` and with 200 letters; 1000 folders deep; 10⁵ and 10⁶ entries; sizes of 2⁶², 2⁶³−1, 2⁶³ and 2⁶⁴−1; an empty one; none; 0 bytes; one with damaged entries; one in doubt; one deleted, exchanged or cut short while it was open; and an ordinary Java project.
- A release build (`xtask stage kde --profile release`) for W1. The floor (`nix develop .#kde-floor`, Qt 6.11.3): W2, W3 and R1 are the same there; nothing else was looked at on it.
- `verify kde` was not run whole, only `--only list`.

## Wrong

### W1. Closing a search in a large archive freezes the window, for seconds to more than half a minute

*Seen* (`kde-search-closed-and-still-there.png`: the search line has gone, the found rows are still there, and nothing answers). How long the app left a D-Bus call unanswered:

| Archive | Build | What was done | Held |
|---|---|---|---|
| 100,000 files in 100 folders | debug | Ctrl+F, "9" (40,951 files) | 0.17 s |
| | debug | then Escape | **20.7 s**; 17.2 s with everything selected |
| | release | the same Escape | **3.3 s** |
| 1,000,000 files in 1000 folders | release | "77.t", letter by letter, and Escape 5 s later | **38 s** in one piece; not found out how much of it is the letters |
| the same, still being read | debug | "12", Escape | the found rows stay for more than 9 s |

Other builds ran on the machine. With "12" in the million, all read, more than 50,000 rows are found, the folders are not opened, and closing it is quick.

*Why.* Taking the search away is a `Spliced` change, one splice for each folder. `replay` (`crates/diogenes-realise-kde/src/collection/adapter.rs`, the `Spliced` arm) puts them in while every folder is still open, and closes the folders afterwards, in `open_folders`. In four samples with gdb the thread was in `KdeItemModel::remove_rows` or `insert_rows`, going through all of Qt's persistent indexes,
once in `rows_of` and once in `QAbstractItemModelPrivate::rowsAboutToBe…`. So it costs folders × open rows. The limit of 50,000 rows was measured with `expandAll` alone (`kde-collections-at-scale.md`), where 200 folders and 20,000 cost the same.

*Expected:* the budget of 0003, and Escape that is answered. **Mend now:** close what was opened for the search before the splices, or show such a change as `Rebuilt`; and measure narrowing by one more letter, which takes the same way.

### W2. In a folder some eight levels down the names cannot be read at all

*Seen* (`kde-deep-names.png`), with the window and the panel as they come: `project/src/main/java/org/example/inventory/service/internal/` has three files, and the list shows three icons without a name. "service" is "s…e" one level up. In the archive with 1000 folders the rows from the tenth on are empty.
Ark shows every name and a scroll bar below (`kde-deep-names-in-ark.png`): its header is `ResizeToContents` (`part/archiveview.cpp`, 32).

"Name" gets what the others leave (`kde.column.identifying-takes-the-rest`): 194 to 214 of 846 pixels, beside 100, 150 and 150 for the others and 230 for the panel. Each level takes 20 of them. Its `Because` says that the name takes the rest "because it is the longest and the one that says which row this is". What comes of it is that the name is the first thing to go.
Somebody can drag the edge, and then there is a scroll bar. No key does it, and nothing on screen says that there is a name.

**Mended on 2026-12-31** (0062, M3.AI), R2 with it: `docs/milestones/m3/kde.md`, "How wide the names are".

**Litigate:** *What does the name's column do when the tree is deeper than it is wide?* (a) It grows with what is in view (`sizeHintForColumn` of the visible rows; not Ark's way, which reads every row) and the list scrolls sideways. (b) It has a least width that a level adds to, and the list scrolls sideways. (c) It stays, and there is more room from the start: "Type" on request, or no panel at first, as in Dolphin. (c) alone only moves the depth.

### W3. Properties of a file that could not be read say "Contents: Not known: the"

*Seen* (`kde-properties-cut.png`), in the ordinary font. The value is "Not known: the archive was not read to its end". The label breaks its line, and the form gives it one line and a third of the dialog's width. With a font of 14 two of its three lines are there. Every value of Properties that is a sentence is exposed to it; this is the one that was found.
`KdeFactValueLines::AsManyAsItTakes`, `KdeFactValue::add` in `crates/diogenes-realise-kde/src/facts.rs`, and `lay_out_as_form` in `crates/diogenes-kde-toolkit/src/settings_form.rs:256`, which sets no `fieldGrowthPolicy`, so that the style's holds. That this is the cause was read and not tried.

**Mend now.** The panel cuts the same sentence to "Not known:…to its end" (N3).

### W4. "Overwrite" is offered for a folder, and does not

*Seen* (`kde-overwrite-a-folder.png`). The archive has a file `notes`, and beside it is a folder `notes` with somebody's file in it. The dialog is "File Already Exists", with "Overwrite". Alt+O: the folder stays, which is right, and "One item was left out."; its details say "Something of another kind has this name already … It was left as it is."
It is W3 of `m3-gnome-looked-at.md`, seen here on KDE. KIO itself does not offer it: "We can't overwrite a dir with a file" (`copyjob.cpp`, 3179), and where the source is a folder the title is "Already Exists as Folder" (1984). We always pass `RenameDialog_Overwrite` (`crates/diogenes-kde-toolkit/src/job_questions.rs:86`).

**Mend now**, together with GNOME's: `JobFileFacts` has to say what kind the existing one is.

### W5. "Sort By" and "Show Additional Information" do nothing when they are clicked on a toolbar

*Seen* (`kde-toolbar-sort-by-clicked.png`, `…-held.png`). "Configure Toolbars…", "Sort By" to the right, OK. The button is there, and a click on it does nothing. If the button is *held* for more than half a second its menu comes.
`KActionMenu` begins as `DelayedPopup` (`kactionmenu.cpp`, 32), which is for a button that also does something itself. Dolphin sets `InstantPopup` on both (`dolphinviewactionhandler.cpp`, 302 and 340), the very lines that our two rules cite as "as in Dolphin".

**Mend now:** `add_action_menu`, `crates/diogenes-kde-toolkit/src/action.rs:58`.

## Not of this desktop

**N1. Tabs are not as Dolphin's.** An archive with a name of 200 letters has a tab wider than the window, its close button out of sight (`kde-long-name-in-a-tab.png`). Dolphin cuts the name to 40 letters and lets the bar cut what does not fit (`dolphintabwidget.cpp`, 47 and 651).
And KDE gives each tab an access key made of the archive's name: with "deep.zip" and "empty.zip" open, Alt+D and Alt+E change the tab, other letters each time, and with the menu bar hidden they are those of the menus. Dolphin turns that off (`KAcceleratorManager::setNoAccel(this)`, 31). With the menu bar shown nothing clashes. **Mend now:** `new_tab_widget`, `crates/diogenes-kde-toolkit/src/tabs.rs:16`.

**N2. The tab of an archive that could not be opened puts the keyboard into the sentence.** Ctrl+PgUp to it, and a text cursor blinks behind "…get it again." (`kde-keyboard-in-the-error.png`). It is the first thing on that page that takes the focus. The one button there, "Open", is where it belongs, as on the page without an archive. **Mend now:** `KdePage::focus_content`, when the tab changes.

**N3. The panel cuts what anybody would want to read.** As wide as it comes it shows "Plain t…ocument" and "Markdo…cument", and "12/20/2…2:00 AM" for a file of midnight (`kde-date-cut-in-the-panel.png`): a date fits only if its hour has one digit. An entry's comment is "A comme… pixels" and can be read in a tool tip alone.
One line was chosen because names have no place for a break (`KdeFactValueLines`); for a type, a date or a comment that is no reason. Ark's names there break (`infopanel.ui`, `wordWrap`). **Mend now**, a change of the plan: one line for the name, and as many as it takes for the rest; after W3.

**N4. No recent files**, in File or on the first page. Known since M1 (`kde-idiom-rules.md`, "What a KDE user would notice first"), and **in no row of the roadmap**. Ark has "Open Recent" and a first page that is mostly that (`app/mainwindow.cpp`, 279); `ui_standards.rc` has the place. **Later package**, to be named: M5.

**N5. The archive's own comment is shown nowhere.** Ark shows it below the list, and can change it (`part/part.cpp`, 108 to 125). We have the fact for an entry alone. No record says that it was left out on purpose. **Later package:** a fact of Properties; M5.

## Rough

| | What | Where, and what to do |
|---|---|---|
| R1 | In the first archive of a window **Tab leads from the search line to the toolbar**, through "Open", "Find", "Extract All" and the menu button, and only then to the list. In a second tab it goes to the list. `docs/milestones/m3/kde.md` says that it always does. And with the keyboard on the toolbar **Escape does not close the search** (`kde-escape-from-the-toolbar.png`) | the first page is made before its list and the toolbar: `setTabOrder(line, list)` in `KdeSearchBar::take_document`. **Mend now** |
| R2 | **A font of 14** (`kde-font-of-14.png`): every date is "12/20/…:05 PM", and the panel says "sm…ip" and "12…PM". `kde.column.width-by-value` has the widths as "enough for such values in Breeze's font", in pixels, and so has the panel its 230. The settings dialog scrolls sideways from about 16 | widths in characters, as 0043 has GNOME's. **Litigate** with W2 |
| R3 | **"Unpacked size: 16.0 EiB"** for files that say 4 + 8 + 8 + 16. The sum stops at 2⁶⁴ and is told as if it were right | `saturating_add` in `crates/diogenes-store/src/collection/`: "more than", or nothing. **Mend now**, small |
| R4 | Tab stops twice in the panel, and nothing shows where the keyboard is | the scroll area and what is in it. **Mend now** |
| R5 | "Configure Toolbars…" lists "Size", "Comment" and the others twice, and "A-Z", with nothing to say which sorts and which shows. The dialog for shortcuts has headings for it (0056) | `KEditToolBar` shows an action's tool tip below the lists: give them one. Whether Dolphin's do is not known. **Mend now** |
| R6 | A report about a job that has ended is titled "Extracting", and is wider than the window for a single item | GNOME says "Finished …" since 0057. **Litigate**, small |
| R7 | A tab whose archive has markup in its name is described to a screen reader as `<p style="white-space:pre-wrap">/tmp/…&lt;b&gt;…` | Qt gives a tab's tool tip as its description, and ours is escaped. **Mend now** if the tab can be given a description of its own |
| R8 | A name that is cut begins three pixels further left than one that is not | seen in the list; whether it is Qt's or Breeze's was not found out. **Not a fault of ours**, probably |
| R9 | Down in the search line does nothing. In Dolphin's it leads to the list, as Return does in both | `search.rs`; the notes of M3.E name it and give no reason for leaving it out. **Mend now** |
| R10 | With `-reverse` ".hidden" reads "hidden." and "&File" "File&", and "50 B" is "B 50" | a name takes the direction of the window. Qt's way with every list; for a name out of an archive it matters more. **Later package:** M7 |

## Questions

1. **"Waiting for an answer … 100%"**, at the first name that is taken and with nothing in its place yet: everything is unpacked, and then the questions come. True of the bytes. Would somebody think that Cancel comes too late? The owner, on a real session.
2. **Two clicks on "Extract Here"** make two jobs, and the second asks about the files that the first has just made. A KDE user who is used to double clicks will meet it. Ark's first click opens a dialog, so it has not the same trouble.
3. **A folder has no size in the list**, though the panel knows it. Ark shows it in the column ("7.8 KiB"), Dolphin a number of items or a size. No ruling was found that says why ours is empty.

## The plan against the screen

**Ten nodes of `plans/kde/plan.rs`, drawn by a random number:** Next Tab, the command bar, "Sort By", its "Name", File > Open, the first line in Edit, the place of "Sort By" in View, the second line in Help, the spacer of the toolbar, and what is asked about too many folders. Nine were seen as planned; the tenth is `verify`'s and was not made again.

**Ten things on the screen:** "Stop" and the percentage in a job's row, "Show Toolbar", "More" and "Show Menubar with All Actions", "Configure" as a title, and "Close" in Properties are KDE's own. "Information", the arrow beside "Extract Here", "Hide Search Bar" and "4 items were left out." are in the plan, each with its `Because`.

**The citations of all 84 rules in the plan were read.** None is empty. Two say something that does not come true, `kde.column.identifying-takes-the-rest` (W2) and `kde.column.width-by-value` (R2). Two cite Dolphin for something that was then built otherwise, `kde.collection.sort-by-command` and `…columns-by-command` (W5).

## What was tried, and held

- **Every hostile name** in list, tab, title, panel, KDE's question, message, report and KDE's own window: shown and not obeyed. A `[*]` stays, `&` is no access key, an override is �.
- **The hamburger menu**, which nobody had looked at (`kde-hamburger-menu.png`): Archive, Settings, Help and "More", with File, Edit and View behind that. What is on the toolbar is not said twice. It is right after a toolbar has been edited too. "Archive" and "Settings" have no icon where "Help" and "More" have one; that is KDE's.
- **An edited toolbar** is written, and the window's menus stay whole. The command bar finds what it should.
- **`quit` over the bus** with each of these open: the question about tabs, settings with a change, both file dialogs, a refusal, a report over its window, Properties, the shortcuts, an open menu, About. The app ends with status 0 each time. A job's question stands by itself, as ruled.
- An archive that is **deleted, exchanged or cut short** while it is open: a box that says which, what and what to do.
- **A job among tabs:** paused, its tab detached, merged back and closed, the window closed, the job resumed: it ends, and the app after it. A tab with a search in it can be detached and merged, and keeps it.
- Ctrl+E twice, Alt+Return three times, settings twice: one dialog each. Escape and closing a dialog give the list the keyboard back. A tab closed under Properties takes that along.
- A folder that a search shows is extracted with what is found in it, and the panel says how much that is. The tree shows it, so it is as 0003 no. 63 means it (GNOME's W1 is no fault here).
- **Breeze Dark** (`headless-run --dark`, which copies the scheme into `kdeglobals`; `kde-dark.png`), **`QT_SCALE_FACTOR=1.5`**, and **right to left** by `-reverse` on the command line, which Qt 6 has (`qguiapplication.cpp`, 1704; `kde-right-to-left.png`): nothing broken but R10. `QT_LAYOUT_DIRECTION` is no variable of the environment: it is a string that a translation sets (line 220).
- Access keys: no two alike within a menu, and those that were used did the same in every session.

## Not checked

- A real Plasma session: its list of jobs, the real position of windows, session restore, touchpad, and anything about dragging tabs (not built).
- A screen reader. Drag and drop, in or out (M5). A real right-to-left locale, and any language but English.
- The settings that cannot be stored, leftovers and "Open Folder", a password, the doubts of 0051 and 0055's shares: seen on the captures of their packages, not made again. A column was not dragged while a job ran, and a tab with a question open cannot be reached, since the question holds the window.
- Why a cut name moves (R8), what each letter costs in the million of W1, and the mends proposed here: none was tried.

*To falsify:* W1, a ZIP of 100 folders with 1000 files each, Ctrl+F, 9, Escape. W2, any Java project. W3, a text file called `x.zip`, Alt+Return. W5, "Sort By" on the toolbar, one click.
