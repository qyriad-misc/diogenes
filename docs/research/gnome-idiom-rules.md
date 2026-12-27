# The GNOME rules: what was read for them, and what they make of the archive manager

As of 2026-12-25. Written by roadmap package M1.B. The rules are the rows of
`crates/diogenes-idiom-gnome/src/standard.rs`, and each has its own citation;
this file is about what no single row can say.

**Read:** the source of the Human Interface Guidelines
(<https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig>, commit
`97028eac`, last changed 2026-06-20; served at
<https://developer.gnome.org/hig/>), and on their main branches File Roller, Files,
Image Viewer (Loupe), Document Viewer (Papers) and Audio Player (Decibels).
**Not run:** anything. No window has been built from this plan yet (M1.K), so
everything below is a judgement of a description.

## The archive manager on GNOME

The whole plan is `plans/gnome/outline.txt` (`plan.rs` beside it has the citations), with the
reason on every node. In short, labels as they are shown (`_` marks the access key):

```text
window "browser"           AdwApplicationWindow, 890 × 550; also what an empty start shows
  header bar
    title                  the archive's name; "Diogenes" while none is open
    start                  [document-open-symbolic]  tooltip "Open"            app.open
    end, outermost first   [open-menu-symbolic]      tooltip "Main Menu"
                           [content-loading-symbolic] tooltip "Show Operations", only while a job runs
  primary menu
    _Open…                 app.open       Ctrl+O
    ----
    _Keyboard Shortcuts    app.shortcuts  Ctrl+?     supplied by the platform
    _About Diogenes        app.about
  entry-list               GtkColumnView, all entries, extended selection, no context menu
    Name                   with the icon, takes the width that is left
    Size                   150 px
    Modified               250 px
    double click, Return   win.open-entry (disabled until M5)
  nothing-open             AdwStatusPage while `nothing-open`
    [package-x-generic-symbolic]
    No Archive Open
    Open an archive to see what is in it
    ( _Open… )             pill, suggested-action                              app.open
shortcuts dialog
  General                  Open…, Quit (Ctrl+Q), Keyboard Shortcuts, Close Window (Ctrl+W)
"Open" asks with           GtkFileDialog, open one; filters "Archives" and "All Files"
jobs                       a popover in the header bar; a notification if there is no window
D-Bus                      io.github.qyriad.Diogenes1, method Open
```

No override was needed or wanted.

### What it gets right

File Roller is GNOME's own archive manager. Its window code was read only once the
tables had a first version (its context menus before that; the column widths and the
side for search were then taken from it). The plan agrees with it on the title (the archive's name, else
the app's), the empty page ("No Archive Opened", a description, a pill button
"Open"), the menu's shape (opening first; Keyboard Shortcuts and About last; no
Quit), and `app.open`.
(<https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c>,
lines 4862–4970; `src/ui/gears-menu.ui`.)

The fuller sketch of `crates/diogenes-ui-model/tests/archive_manager_sketch.rs`,
resolved once with the same rules, gives a header bar of Open, New, "Extract Here",
"Extract To" and Add at the start, Search and the main menu at the end. File
Roller's is "Extract…" and Add, Search and the main menu. The Extract button has an
icon *and* its label in both.

### What it gets wrong, or may

1. **Open in the header bar.** The guidelines name "open" among the buttons for the
   start of a header bar, and the definition says that a user would be surprised not
   to see it. But *none* of the four first-party apps that open a document has it
   there: File Roller, Image Viewer, Document Viewer and Audio Player all have
   "Open…" in the primary menu and on the empty page. The rule follows the
   guidelines. A GNOME maintainer might well ask for the button to go.
   (File Roller as above; Loupe `src/widgets/image_window.ui`; Papers
   `shell/resources/pps-window.blp`; Decibels `data/header.blp`, `data/empty.blp`.)
2. **Open three times on the first screen**: header bar, menu, page. The header
   bar's could go while the page shows its own, and a plan cannot say so: a header
   item's condition is a width, not an observable.
3. **"Show Operations" while an archive opens.** The entries arriving in the list
   *are* the progress. The guidelines want it "inline", in "a close visual
   relationship with the content". A popover is right for extracting.
4. **The picture on the empty page is a small grey icon.** The guidelines want an
   illustration on the page an app starts with, "rich and colourful". File Roller
   uses its own app icon.
5. **The column widths** are File Roller's, whose list is an older widget. To be
   looked at in M1.L. (Since 2026-12-27 they are not: 0043.)

## What the guidelines need and a definition cannot say

Each was met while writing a rule. None is worked around with a rule about the
archiver.

| Fact | Where it is wanted | What happens now |
|---|---|---|
| A job whose progress is the filling of a list | 3 above | every job shows in the popover |
| Opening is how one gets *into* this app, and not what one does in it | 1 above | prominence says the same of both |
| Whether several windows can be open, and an empty one asked for | "New Window" is the first item of Image Viewer's and Audio Player's menus | not offered |
| An illustration for the first page | 4 above | the icon of its intent |
| What a scene is called | the title of a dialog | the words of the action that presents it, else the document's noun |
| Where the documentation is | the role Help, F1 | a diagnostic; the role's effect is fixed and has nothing to show |
| That something can be undone | "undo is typically a better option than a confirmation dialog" | 0002 Deferred 5. Irreversible things are asked about; what goes to the trash is not, and there is no toast |
| Which files a parameter takes | the filter of a file dialog | inferred from the role Open (`plan-vocabulary.md`) |

Not a gap: that every window closes on Ctrl+W. The archiver declares no Close, and
the plan has one all the same, as a catalog node (0001 D4.6). Other platforms
will want theirs.

## What the guidelines do not say

18 of the 76 rules have no source and begin their citation with "no source found".
They follow a named app, or say that the choice is ours. The silences behind them:

- whether a menu hides or disables what cannot be used;
- the order of a context menu, and whether what destroys something stands apart;
- which side of the header bar search is on;
- any width at which something should leave the header bar;
- which gesture opens an item: they say to avoid double clicks
  (`guidelines/pointer-touch`), and Files opens on one by default;
- keys for Delete and Rename;
- what a list's columns are like, beyond how sorting is shown;
- which icon conveys what.

Two places where the guidelines and the toolkit's documentation disagree:

- "Each view should only ever include a single button using either the suggested or
  destructive styles" (`patterns/controls/buttons`), while the example of
  `AdwAlertDialog` has one of each. The rule follows the example.
- The guidelines allow twelve items in a menu. The sketch of the full archive
  manager comes to sixteen in the primary menu. Document Viewer solves that with a
  second menu for the document ("Document Menu", `view-more-symbolic`), which the
  guidelines call a secondary menu. There is no rule and no plan noun for one yet;
  M2 or M3 will want it.

## The words "Find" and "Search"

The guidelines keep them apart: search narrows a list, find goes from match to match
(`patterns/nav/search`). The role `Find` is defined as revealing the *filter* part,
so on GNOME it is called "Search", with Find's key, Ctrl+F.

**Since then** (2026-12-26, M2.I): New Window is offered, a context menu begins with "Open" whether or not the
definition lists it, and the rules about jobs and their questions were added. What was read for those is in
`gnome.md` §9. The window above is that of M1.

## 2026-12-25: independently reviewed

By somebody who did not write the rules. Every cited page was fetched; every link is
alive. Some 40 of the rows were held against what their page says. **Not run:** anything.

**One citation did not say what its rule claims**, and now begins with "no source
found": `gnome.collection.extended-selection`. The page it cited describes selection
*mode*, with a check box on each item, and is silent about a list without that mode.
The rule follows Files (`nautilus-view-model.c` makes a `gtk_multi_selection_new`).

**Two things in the notes above to read more exactly:**

- "None of the four first-party apps that open a document has Open in the header bar"
  is right for the four (File Roller, Image Viewer, Document Viewer, Audio Player). A
  fifth was not looked at: **Text Editor has it, at the start of the header bar**, as
  the *word* "Open" with an arrow, which drops down the recent documents
  (`editor-window.ui`, `open_menu_button`). So the place has a precedent, and what is
  foreign is the picture: a bare `document-open-symbolic` was found in none of the five,
  and the guidelines want an icon alone only if it "will be recognized by your users",
  naming search, menu, forward, back and share.
- `gnome.icon.by-intent` marks which *declared* icons are known by themselves. For a
  standard role the resolver takes it for granted (`icon_is_known`), so nothing in a
  table says that Open's is.

### What a GNOME user would notice first in the M1 window

| | What they see | What it is |
|---|---|---|
| 1 | A folder icon without a word at the start of the header bar, over a page whose big button says "Open…" | The icon alone: **a rule that is wrong** (`gnome.header.recognised-icons` does not ask about roles). The button at all: **a fact the definition cannot state**, that opening is the way into the app |
| 2 | A right click on a file does nothing. File Roller's first item there is "Open" | **A rule that is missing.** The context menu has only the declared selection actions, and the archiver declares none. Opening an item is something one does to it, and Windows' rule adds it |
| 3 | A small grey package on the first page | **A fact the definition cannot state**: that the page is the app's first impression. The guidelines want the illustration style "in the main view of an app, when it is empty", and the symbolic one "in other spaces" |

Confirmed of the author's own doubts, after those: Open three times on the first screen;
"Show Operations" for a listing, whose progress is the list (the guidelines say "inline,
… a close visual relationship with the content items"); no "New Window", which Image
Viewer's menu begins with. Not noticed by anybody on GNOME: the column "Modified", which
Files and File Roller word the same.

Two rows were added for decisions that were in the resolver's code and in no table:
`gnome.collection.one-folder-at-a-time`, and see "Decisions that are not rows" in
`vocabulary-findings-m1.md`.

## 2026-12-27: settings, the end of a job, searching (M3.D)

**Read**, on their main branches, and the guidelines at <https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig>. **Run:** GLib 2.90.1 and 2.80.0, for the settings schema only. No window shows any of this yet but the columns.

### What Files does

| | Where |
|---|---|
| Folders stand first by GTK's key `sort-directories-first`, `true` by default. Files has a switch for it, "Sort Folders Before Files", first in its Preferences | [schema of GTK 4.22.0](https://gitlab.gnome.org/GNOME/gtk/-/raw/4.22.0/gtk/org.gtk.gtk4.Settings.FileChooser.gschema.xml), [nautilus-preferences-dialog.blp](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/resources/ui/nautilus-preferences-dialog.blp) |
| Preferences: one page, four groups, each change at once, `search-enabled`. A yes or no is an `AdwSwitchRow`, two short choices a pair of toggles in an `AdwActionRow`, three an `AdwComboRow`. **Titles and choices are in header capitals throughout** ("Show Thumbnails", "On This Device Only"), where the guidelines want sentence capitals for a combo box | the same; `nautilus-preferences-dialog.c` |
| Case does not count in a search: both texts are made small first | [nautilus-query.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-query.c), `prepare_string_for_compare` |
| A search that finds nothing: a page "No Results Found", with "No matches in “…”" under it and a button that searches everywhere. An empty folder: "Folder is Empty" | [nautilus-files-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-files-view.c), `nautilus_files_view_update_status_overlay` |
| When an operation ends and the window is active, a toast with "Open Folder"; none if that folder is the one shown and the operation was quick. Its text is no markup, and its priority is high | [nautilus-window.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-window.c), `nautilus_window_show_operation_notification` |
| Several selected: "%d items selected", and of folders "%d folders selected" | `nautilus-files-view.c` |
| Emblems stand after the name, dimmed, and not on the icon | [nautilus-name-cell.blp](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/resources/ui/nautilus-name-cell.blp) |

File Roller puts folders first in every order, without a choice: its comparisons ask `fr_file_data_is_dir` before anything else
([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c)).

### What the guidelines say

- **Toasts:** "Toast titles should use the informal heading style", that is, a sentence; and a button only if it is "directly relevant" (`patterns/feedback/toasts`).
- **Headings leave out auxiliary verbs:** "“Three Documents Updated”, as opposed to “Three Documents Have Been Updated”" (`guidelines/writing-style`). **Our headings do not:** "Extracting “a.zip” Has Failed", "… Was Cancelled", "… Has Finished", in notifications, rows and alerts since M2. By the guidelines they would be "Extracting “a.zip” Failed".
  Not changed here: 0030 ties one of them to the heading of a refusal, and the words were ruled.
- **Utility panes** "can be permanent or transient", with F9 if a person can toggle them; nothing on whether one is there at first.
- **A page for what is empty** has the symbolic style for "empty folders, albums or search results views".

### libadwaita and GLib

- An `AdwPreferencesDialog` with one page shows its own title and no switcher (`update_view_switcher` in
  [adw-preferences-dialog.c](https://gitlab.gnome.org/GNOME/libadwaita/-/raw/main/src/adw-preferences-dialog.c)). An `AdwPreferencesPage` can have an `AdwBanner` since 1.7.
- **`gsettings set` of a value that is not among the `<choices>`** says "The provided value is outside of the valid range" and ends with 1. Verified by experiment: the staged schema, `gsettings --schemadir … set me.qyriad.Diogenes order-of-names nonsense`.
- `glib-compile-schemas` without `--strict` leaves out a file with a mistake in it and succeeds; with it, it ends with 1. Verified by experiment, with a default of `maybe` for a yes or no (GLib 2.80.0).
- In a schema, `<range>` and `<choices>` may stand before `<default>`, and `\u0001` is how a text says a character that XML has no way to write. Verified by experiment, with `--strict`.

### Columns

- GTK gives what is left over to a column that expands, also where a person has set its `fixed-width`. So dragging the name narrower does nothing in a window with room to spare. Verified by experiment: GTK 4.24.1, the test `a_width_that_a_person_gave_a_column_is_kept_until_they_give_it_back`.
- A label's `width-request` is a least width only. A longer text raises the column's natural width, and the column moves; `max-width-chars` keeps it still (`get_static_size` in
  [gtklabel.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtklabel.c)). Verified by experiment, with and without.

## 2026-12-27: Emblems, and where a row says that something is the matter with it

For motion 38. **Run:** Files 51.1, list and grid, at 100 % and 200 %, and at 360 pixels; our staged app; and a sketch in Python with the mark over the icon, after the name and in a column. GTK 4.24.1, libadwaita 1.10.0, under `tools/headless-run`. The rest was read.

- **Files, list:** after the name, 6 pixels from it, 16 pixels large, dimmed (a filled square with the sign left out). At 360 pixels the name is cut and the emblem stays whole. The icon is 16, 32 or 64 pixels large (`nautilus-enums.h`), and the place stays the same.
- **Files, grid:** in a margin of 18 pixels beside the icon, from its top downwards, and not on it (`EMBLEMS_BOX_WIDTH` in [nautilus-grid-cell.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-grid-cell.c)).
- **Which:** a link, a file that cannot be read, one that cannot be written, what a mount is, and those of extensions (`nautilus_file_get_emblem_icons`); a star in the grid. **They have no accessible name and no tooltip** (`gtk_image_new_from_gicon`, and nothing after it). By source; the tree could not be dumped, since Files does not run as root and another user does not
  get onto the session's buses.
- **File Roller** has an emblem for an encrypted item, at the far end of the name's column (`gtk_tree_view_column_pack_end`, [fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c)).
- **Builder** has "added" and "changed" after the name ([ide-tree.c](https://gitlab.gnome.org/GNOME/gnome-builder/-/blob/main/src/libide/tree/ide-tree.c), `flags_to_icon`). **Music** has `dialog-error-symbolic` in the place before the title where the song that plays has its sign, and dims the title
  ([songwidget.py](https://gitlab.gnome.org/GNOME/gnome-music/-/blob/main/gnomemusic/widgets/songwidget.py)).
- **The guidelines say nothing of emblems or badges on items** (commit `97028eac`). Of symbolic icons: "drawn as 16×16px SVGs and can be used at 32×32px, 64×64px and 128×128px. Avoid other sizes to prevent fuzzy rendering" ([UI icons](https://developer.gnome.org/hig/guidelines/ui-icons.html)).
- **`dialog-warning-symbolic` at 10 pixels:** at 100 % the triangle can be told and the "!" in it hardly; at 200 % both. At 16 pixels both at 100 %.
- **The room for a long name at 360 pixels,** in the sketch: 144 pixels with the mark over the icon, 122 with it after the name, 115 with a column of its own, which takes it from every row.
- **An image with an accessible name, before the label in a cell, is said before the name:** our first cell was called "This archive says two different things about this item photo.jpg" (the sentence is another since 0051) on the accessibility bus. The row has its own name and the sentence as its description, wherever the mark is.

- **The style class `warning`** (libadwaita 1.10.0; sign against its row, measured in captures of our app on 2026-12-27, but the second selected one, which is 0050's): 6.1 to 1 in light and 10.6 in dark; in a selected row 4.2 and 7.6. In libadwaita's high-contrast style (`high-contrast` of
  `org.gnome.desktop.a11y.interface`) it is the same colour. In GTK's own high-contrast theme, without libadwaita's style sheet, the class gives no colour: black, and white in a selected row.
- **A name that is cut has the whole of it as a tooltip in Files** (`on_label_query_tooltip` in [nautilus-name-cell.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-name-cell.c), read).
- **A label that is as wide as its text can be followed by something**, and the column holds still, if the *box* around both asks for the least width and the label asks for none. If the label asks, the column is 188 pixels wide in place of 166 as soon as a mark comes into view. By experiment: `crates/diogenes-realise-gnome/tests/row_in_doubt.rs`.

Not known: what a screen reader says aloud; 125 %.

To falsify: a folder with a link, a file at mode 000 and one at 444, in Files; an archive in which an entry's own header has another name than the directory, in ours (`--a11y-dump`, `--scale 2`, `--size 360x600`).

## 2026-12-27: whose words an operation has (motion 39)

Read on the main branches of the guidelines, of Files and of File Roller (`master`). Nothing was run.

- **Files writes a whole sentence for each operation**, and one for each form of a number: "Copying “%s” to “%s”", "Moving “%s” to “%s”", "Duplicating “%s”", `ngettext ("Copying %'d file to “%s”", "Copying %'d files to “%s”")`. No verb is put into a shared one
  ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c), 3040–3176; 7265 for "Extracting “%s”").
- **Its dialog for a full disk** (2909–2920): "Failed to Copy Files to “%s”", "There is not enough space on the destination. Try to remove files to make space.", "%s more space is required to copy to the destination." It offers to go on all the same (`RESPONSE_COPY_FORCE`) and to
  try again. What the button for going on says was not found.
- **File Roller** too has a sentence for each: "An error occurred while extracting files.", "… while adding files to the archive.", "… while testing archive."; and "Extraction not performed" ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c), 2746–2781, 5924).
- **The verb on a button** is wanted of *action* dialogs: "Label the affirmative button with a specific imperative verb, for example: Save or Print." Of alert dialogs the page says nothing about words
  ([dialogs](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/patterns/feedback/dialogs.rst)).
- **A heading leaves out "have" and "is"**: "“Three Documents Updated”, as opposed to “Three Documents Have Been Updated”" ([writing style](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/guidelines/writing-style.rst), "Heading Style").
  Ours say "Extracting “a.zip” Has Finished", "… Was Cancelled", "… Has Failed" (`gnome.job.says-what-and-of-what`). The page allows a regular sentence "in some cases", and wants it written as one then. Not changed.
- **Translation:** "Avoid constructing sentences from text in several controls" (same page). It says nothing of a word put into a sentence.
