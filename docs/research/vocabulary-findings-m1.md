# What the four platforms' rules needed and a definition cannot say

As of 2026-12-25. Written by the review of roadmap packages M1.B, C, D and E, from the
tables the four rule authors left (`gnome-`, `kde-`, `macos-` and
`windows-idiom-rules.md`), checked against the rule crates and against
`plans/*/outline.txt` as of that day, with what the review itself met. Versions and
sources are in those notes; a claim that is new here has its own.

**This is input to a decision and decides nothing.** "Looks like" in the last column is
a guess at how much is at stake, for whoever plans the next motions:

- *small*: a field or a variant with one obvious shape, that nothing else leans on;
- *motion*: a question whose answer other rulings, stored data or every definition will
  lean on, so it deserves a litigated motion.

"Today" says what the platform's rules do for want of the fact. A dash: that platform's
rules did not ask.

| # | The fact | The visible decision it is wanted for | GNOME today | KDE today | macOS today | Windows today | Looks like |
|---|---|---|---|---|---|---|---|
| 1 | **Opening is the way *into* the app**, and not work done in it | Whether Open has a button in every window, and whether it comes first | A button at the start of the header bar (`gnome.header.primary-at-start`). File Roller, Image Viewer, Document Viewer and Audio Player have none; Text Editor has one | `ui_standards.rc` puts `file_open` on the toolbar, whatever the rules think. Ark avoids it by another name | Left out, because `macos.toolbar.about-the-window` leaves out everything relevant to the whole app: right here, and wrong for an app-wide command that is work | The first and only button of the command bar (`windows.command-bar.in-view-is-primary`) | motion: it is a hint beside prominence, and overlaps a placeholder's `way_out`, the empty start and the role Open |
| 2 | **What a window is to its user**: one document each, several in tabs, or an app of its own; and whether an empty one can be asked for | What Close closes; what Quit ends; "New Window" and "New Tab"; whether windows join in tabs | Close Window closes the window; Quit ends all; no "New Window", which Image Viewer has first in its menu | Close closes the window, since no plan has tabs (0019 D2); Quit ends every window, where Ark's, Dolphin's and Okular's end one | Close and Quit are different things and right; AppKit offers window tabs by itself, and nothing says whether that is wanted | Exit ends all frames; Ctrl+W is declared by nobody | **required** (0019 D7): on KDE, open archives can be tabs in a window, and a tab and a window can be turned into each other. Whether an application's documents may share a window has to be sayable. motion: 0003's store, 0008's jobs and four realisers lean on how |
| 3 | **Whether several documents may be opened at once** | The file dialog: one file, or several with a window each | One | One | One. Mac panels take several | One | with 2. A parameter can say "many" already; that "many" means one document each cannot be said |
| 4 | **Where the documentation is**, or that there is none | Help, F1, ⌘? | A declared Help is a diagnostic; undeclared, no item | KDE makes "Diogenes Handbook" in every app: F1 leads nowhere, and no rule can know to take it away | "Diogenes Help" is always there and says that help isn't available | A declared Help is a diagnostic; undeclared, no item | **required** (0019 D10): every platform's Help points at one manual for now. small: one address in the identity. Each platform's own help system is a stretch goal, and is not small |
| 5 | **What a scene is called** | The title of a dialog or of an auxiliary window | The words of the action that presents it, else the document's noun | The same; the guidelines want it so (`kde.window.dialog-echoes-its-command`) | The same: "Get Info" where the Finder has "*name* Info" (remembered) | The same | small |
| 6 | **Which files a parameter takes** | What a file dialog lists, and what it calls them | Documents if the action has the role Open, else anything (`gnome.gather.open-lists-documents`) | The same | The same | The same | small, and wanted by M2 (Add takes any file; a parameter that wants a password file does not). It replaces four rules that infer it from a role |
| 7 | **That something can be undone**, and by what | An "Undo" toast in place of a question; Edit > Undo with a name | What goes to the trash is not asked about, and nothing offers it back (`gnome.consequence.no-question-if-recoverable`) | The same, by `kde.consequence.no-question-before-trash` | "Undo" and "Redo" are there for text and never name anything | The same as GNOME; "a simple undo command is usually enough" | motion: 0002 Deferred 5, with 0006 Deferred 1 |
| 8 | **That something deleted from *inside* a document has no trash to go to** | KDE: whether Delete has the plain key and says "Remove from Archive" | — | It is `Irreversible`, so KDE's "Delete" with Shift+Del. Ark has its own words and the plain key | — | — | with 7: a third case of reversal |
| 9 | **What an item is called where the platform has "File" already** | The menu a file's actions are in | No menu bar; the shortcuts dialog has a section "File" | Its menu would be a second "File", so they are in Edit (`kde.menu.own-title-is-taken`, 0019 D1.3) | They join the standard File menu, "Open" beside "Open…" | The same, in the classic menu bar | motion, with 10 and 11: whether, and how, a *wording* may differ by platform. A phrase has one text and two casings (0002 D8), and translation (0002 Deferred 3) will lean on the answer |
| 10 | **What a well-known column is** | Its title: "Modified" in Dolphin, Files and File Roller; "Date Modified" in the Finder; "Date modified" in File Explorer (the last remembered) | "Modified", right | "Modified", right | "Modified", wrong | "Modified", wrong | with 9; or small, if a column may have a standard role as an action has. *Found by the review* |
| 11 | **How a noun is written by itself in sentence style** | "Archives" in a list of file types; a menu's title | — (title style) | — (title style) | — (title style) | The title-style spelling (`windows.wording.nouns-begin-with-a-capital`): wrong for a noun of two words | with 9; small by itself (capitalise the first letter of `sentence_style`), if one accepts that this is done by code |
| 12 | **A job whose progress is the filling of the list** | Whether opening an archive shows a progress popover, bar or band | "Show Operations" in the header bar while the entries arrive (`gnome.job.popover-else-notification`). The guidelines want progress inline | A notification of Plasma's and the bottom of the window, neither at once | A bar under the title bar, and the Dock tile | "Opening…" in the status band, and the taskbar | small: a third kind of `OperationRuns`, or a mark on the job. It is likely to touch 0008's surfaces |
| 13 | **That a placeholder is the app's first impression**, and which picture is the app's own | A colourful illustration or the app's logo in place of a small symbol | The grey symbol of an intent. The guidelines want the illustration style in an app's empty main view | The intent's icon. Ark shows its logo | Not realised here | The intent's glyph | small |
| 14 | **What a placeholder stands for**: no document, or an empty one | macOS: whether it can be seen at all | — | — | Inferred: one whose `way_out` is what an empty start does stands for "no document" (`macos.part.no-window-without-a-document`) | — | small, with 13: both say what kind of emptiness it is. **Settled**: `PlaceholderCondition::NoDocument` (0025) |
| 15 | **Whether the app can change a kind of document** | macOS: whether the Finder lists it as an editor or a viewer. In 0004's and 0010's desktop files and in Windows' registration nothing yet says it either | — | — | `Viewer`, always (`macos.document-type.viewer-until-known`) | — | small in the vocabulary. That it is *true* depends on which backend is there (0007), which is not a definition's to know |
| 16 | **That an item can be previewed** | macOS: the space bar and Quick Look | — | — | Nothing happens. "Space bar: Use Quick Look to preview the selected item" (<https://support.apple.com/en-us/102650>) | — (Explorer has a preview pane) | small as a mark; what it promises (getting one entry out, quickly, without asking) belongs to M5's design |
| 17 | **What an operation is called where no action performs it** | Its name in Shortcuts | — | — | The label of an action that performs it; without one, a diagnostic | — | small |
| 18 | **How grave a notice is** | Windows: the colour and symbol of an info bar; KDE: of a message | The banner has one look | `Information`, always | One look | `Informational`, always | small |
| 19 | **A verb's DISPID** | None that is seen. Callers compile it in, so a changed one breaks them | — | — | — (Apple event codes *are* declared) | Numbered in the definition's order: **moving or removing an operation renumbers the rest** (`windows.automation.dispids-in-order`) | small, and the only one here with a deadline: before anybody can have compiled against it |
| 20 | **That the user may choose the order of a list**: another sort order than the definition's, and folders grouped first | A setting for each, and where the list's own menus offer it | The declared `default_sort`, folders not first | The same | The same | The same | **required** (0019 D12), with the settings of M3, and the store has to honour both. No rule asked for it. small, unless the choice is to be remembered for each archive |

20 facts. Wanted on all four platforms: 1 to 6. **Required by the owner's directions of
2026-12-25** (0019, "Further directions"): 2, 4 and 20. The review looks at 1; 2 with 3; 7
with 8; and 9 with 10 and 11 as four motions, and at the other twelve as additions that
could be settled together. 2 with 3 comes first: KDE's Close is planned already for a
window with tabs that no plan can describe.

## What looked like a missing fact and is not one

**A rule is missing.** The definition says what is needed:

- *What opens an item is not in its context menu* on GNOME, KDE and macOS, because the
  menu is made of `selection_actions` alone and the archiver declares its activation
  beside them. So a right click does nothing, where File Roller, Ark and (remembered) the Finder begin
  their menus with it. Windows' `windows.flyout.everything-that-can-be-done` takes the
  activation in.
- *Recent documents on KDE.* `file_open_recent` could be supplied unasked, as Close now
  is, and as macOS' rules supply Open Recent. The vocabulary has a role for it
  (`OpenRecent`) for an app that wants to say so itself. What the *first page* shows of
  them has no plan noun.

**A plan noun is missing.** The rules know what they want and the plan cannot carry it.
For whoever changes the plan types:

- a header item, or a command, that is there only while an observable is false
  (`GnomePlanCondition` knows widths): Open need not be in the header bar while the page
  has its own button;
- a standard action of KDE's with other words, icon or key than KDE's (`KdeActionMaker`):
  Ark's "Remove from Archive", Dolphin's "Close Tab";
- a list of recent documents on a first page;
- how a value of each type is written (a date, a ratio, a flag) and which picture a link has: all
  in the realisers' code (*found by the review of the KDE window*, as the two below);
- what a program answers to `--help` and `--version` (KDE; Ark and Dolphin answer both);
- what the user is told when an item is opened that cannot be;
- GNOME's secondary menu;
- which entry of a file dialog's list of types is selected at first (Windows wants "All
  files" first and the archives selected).

## Decisions that are not rows

0001 D3.1 wants a rule to be data. The resolvers keep to that well: no code branches on
a wire id or a phrase of the archiver, and the toy definition goes through the same rows.
What the review found decided in code, and so invisible to `--report` and to a caller who
wants it otherwise:

**Made into rows by the review:** that a hierarchical list shows one folder at a time
(GNOME, Windows; KDE had the row); the ellipsis of "Opening…" (Windows); that a dialog is
called what its command is called (KDE).

**Left, and listed here:**

| Where | What the code decides |
|---|---|
| all four | an auxiliary window or a file dialog is titled after the action that opens it (a row on KDE only) |
| all four | the first browser scene is what an empty start shows |
| GNOME, KDE, Windows | in the question before something is destroyed, which button is first, and that Cancel is the default; the `choices` tables order the buttons of *declared* questions only |
| GNOME, Windows | "Search *items*" in an empty search field; "All Files" and "All Supported Files" |
| GNOME | that "General" comes before the other sections of the shortcuts dialog; that a standard role's icon is always known without its words |
| macOS | that Open's item sends `openDocument:` (a fact of AppKit, `macos-spikes.md`); that a hierarchy is an outline, for which there is a rule and no value to change; that a question is a sheet |
| Windows | that the caption is the document and then the app; that a page's `way_out` is in the overflow if it is nowhere else |

**Names of the archiver's in a crate that is for any app:** the runtime classes of
`diogenes-idiom-macos` include `DiogenesMacosArchiveWindowController`. The others are the
library's and not the archiver's. 0006 D4 pins the name, so it is left, and noted.

**A comparison of labels.** Three crates ask whether an app's own menu would have the
*title* of a standard one ("File"). That is not a heuristic, since two menus of one title
are the very problem. But it compares English with English when the plan is made. In a
language where the two words differ, or where two others are the same, the answer would be
another one. Whoever decides 0002 Deferred 3 (translation) meets this first.
