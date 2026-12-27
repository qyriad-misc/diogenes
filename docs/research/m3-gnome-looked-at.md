# The archiver on GNOME, used by somebody who wanted it to fail (the review at the end of M3)

As of 2026-12-27, at commit `4e49793`. GTK 4.24.1, libadwaita 1.10.0, sway 1.12, a debug build staged by `cargo xtask stage gnome` in a clone of its own, under `tools/headless-run --desktop gnome`.
Compared with the sources of Files 51.2 (`e77b8ee`) and Archive Manager 44.8 (`3883605`), and with the [Human Interface Guidelines](https://developer.gnome.org/hig/) as they were on that day. Neither of the two apps was run.

"Seen" is seen running, "read" is read in a source. No code, plan or decision was changed. Captures are in `docs/milestones/m3/review/`.
Commits after `4e49793` were not looked at; `603bb4f` has since put a title over the explanation in Preferences.

**5 wrong, 4 not of this desktop, 9 rough, 2 questions.**

## What was run

- About 70 sessions, driven by `keyboard.py`, `pointer.py`, D-Bus, and a small walker that presses a key and prints which accessible has the focus. Windows of 890 × 550, and of 360 × 550 on an output of 360 × 640.
- Archives made with Python's `zipfile`: 28 rows of hostile names (markup, `&`, `_`, 254 letters, line break, tab, U+0085, U+2028, an override, Hebrew, 60 combining marks, emoji joined by ZWJ, `é` in both normal forms, two cases, `..`, an absolute path, a drive letter, a file and a folder with one name, one name twice, blanks alone);
  archives *called* `<b>R&D<_b>_x.zip`, 230 letters long, and with an override; no entry; no archive; 0 bytes; 1000 folders deep; 10⁵ and 10⁶ entries; sizes of 2⁶³−1, 2⁶² and 2⁶⁴−2; a date that is none; an archive deleted, and one exchanged, while it is open.
- Dark, by `headless-run --dark`. High contrast, by `gsettings set org.gnome.desktop.a11y.interface high-contrast true`. Text at 200 %, by `text-scaling-factor`. Right to left, by a Hebrew locale made with `localedef` from the glibc in the Nix store, with `LOCPATH` and `LC_ALL=he_IL.UTF-8`; German the same way. `GTK_DEBUG` was not needed.

## Wrong

### W1. A folder that a search shows is extracted in part, and the app says that it has finished

*Seen* (`gnome-extracts-part-of-a-found-folder.png`). `plain.zip` has `docs/a.txt` and `docs/deep/b.txt`. Type "b.txt": the list shows one row, the folder `docs`. Select it, "Extract Here". On the disk is `docs/deep/b.txt` and no `a.txt`. The toast says "Extracting “plain.zip” has finished". The side pane says that `docs` has 1 file; it has 2.

*Why it is a fault.* 0003 no. 63 rules that a folder on the way "holds nothing else, and whoever selects it selects what they see". That is right for a tree, where one sees it, as on KDE. GNOME shows one folder at a time, so nobody sees what `docs` holds now, and nothing says that it is less than usual. Somebody gets an incomplete folder and is told that all went well.
In Files a folder among the results is the whole folder.

**Litigate**, with W2 and N1: they are one question.

### W2. "No Results Found", though the archive has the file

*Seen* (`gnome-search-in-a-folder-finds-nothing.png`). In the folder `docs`, type "read". `readme.txt` is at the top of the archive. The page says "No Results Found", "Try a different search". The entry says "Search Files".

The search covers the folder one is in, and nothing on screen says so. Files searches from the folder as well, and says so: "No matches in “docs”", with a button to search everywhere (`nautilus-files-view.c`, 3700 to 3716, read). Archive Manager goes through the whole archive (`fr_window_activate_filter`, `FR_WINDOW_LIST_MODE_FLAT`, read).
The guidelines: "Search should be global and return results from all views, as opposed to just returning results from the current view" ([search](https://developer.gnome.org/hig/patterns/nav/search.html)). The rule `gnome.part.filter` cites this very page.

### W3. "Replace" is offered for a folder, says that it deletes it, and does not

*Seen* (`gnome-replaces-a-folder.png`, `gnome-replaced-no-folder.png`). Beside the archive is a folder `both` with a person's file in it; the archive has a *file* `both`. The question: "Replace “both”? Something with this name is there already. Replacing it deletes what is there now." Nothing says that it is a folder; only its size is missing. "Replace" leaves it as it is, and the report says so: "Something of another kind has this name already … It was left as it is."

Nothing is lost, and that is the better part. But a red button threatens to delete what it will not touch, and whoever dares to press it does not get their file. The question comes from `make_file_in_place`, which asks for any name that is taken (`crates/diogenes-job-engine/src/pipeline/extract/entry.rs:520`); the refusal is `name_taken_for_good` (`trouble.rs:82`). `JobFileFacts` (`crates/diogenes-job-model/src/prompt.rs:179`) has no kind, so no desktop can say it.
Files says "Replace folder “…”?" and "Replacing it will remove all files in the folder", and refuses with a reason where it will not do it (`nautilus-operations-ui-manager.c`, 150 to 190, read).

**Mend now**, the smaller way: where the kinds differ, offer "Skip" and "Keep Both" and no "Replace", and say that it is a folder. It needs one field in `JobFileFacts` and concerns all four platforms. KDE was not looked at.

### W4. An extraction fails in the window in front, and nothing says so

*Seen* (`gnome-failed-and-nothing-says-so.png`, `gnome-two-failures.png`). The archive is deleted, or exchanged for another, while it is open. "Extract Here": nothing happens, but that "•••" appears in the header bar and stays. The same dots stood there for a moment for an extraction that went well. Who does not press them does not learn that nothing was extracted.

A success has a toast with a button. So has a job that left one file out. A failure has a row in a closed popover. 0033 itself says why that is not enough: "a row in a popover is not seen". But its section 5 has a failed job "told as today", and `GnomeJobWords::toast` (`crates/diogenes-realise-gnome/src/job/words.rs:72`) has nothing for one, whether or not somebody is looking.
Files shows a dialog with the reason (from memory; not looked up).

**Litigate**, briefly, since 0033 rules it: (a) a toast "Failed to Extract “v.zip”" with "Details", which opens the popover, and the row as now; (b) the popover opens by itself; (c) an alert. I would take (a).

### W5. Letters that are typed into the list of a large archive are lost

*Seen*, 20 times in 59 starts. An archive of 100,000 entries, all read, the list has the keyboard. Type `1234`. In the entry is `1`, or `14`, or `134`, and it stays so; the list is narrowed by that. With 40 ms from press to release and no pause, up to three letters are missing. With 100 ms more between the letters it was one letter in 2 of 6 starts. With the million it happened too ("folder0" became "f").
Not seen: after Ctrl+F, 6 of 6 whole; in an archive of eight entries, 3 of 3 whole; a second search in the same window, 6 of 6 whole.

*What was found out*, with a clone that prints the focus, each key and each change of the entry: at `1` the focus goes to the entry's `GtkText`. Then nothing happens for about 240 ms (up to 370). Then `2`, `3` and `4` reach the window within 0.1 ms, the `GtkText` still has the focus, and its text does not change. In the runs that went well the same three keys come after the same pause, and each changes the text.
With `GTK_IM_MODULE=gtk-im-context-simple` it was 4 of 16, so the input method of this session is not the cause. Why GTK drops them was **not** found out.

Two things to look at: why the window stands still for a quarter of a second at the first letter (a debug build; the store's own work is on another thread), and whether it goes away if that does. `gnome.md` lists "a filter typed while a million rows arrive" as not checked. **Mend now** if a release build has it too; that was not tried.

## Not of this desktop

### N1. A search shows folders and not what was found

*Seen* (`gnome-search-shows-the-folder-on-the-way.png`, `gnome-search-in-many-folders.png`). "b.txt" gives the row `docs`, and the file is two Returns further down. "1234" among 100,000 files gives three files and eight folders called `folder141` and the like, none of which has "1234" in its name; which files are meant one learns by going into each.
In the archive that is 1000 folders deep, "leaf" shows `d39` from `d38`, with 961 folders still to go.

Files and Archive Manager both show the found files themselves, in one list, and Archive Manager adds the column for the place (`fr-window.c`, 4480 to 4498, read). 0003 no. 63 says what a filter finds, and was written for a tree and a list of paths. That GNOME shows one folder came with M3.G, and **no record rules what a search looks like there**.

**Litigate:** *On GNOME, does a search show what was found, or the folder one is in, narrowed?*
(a) A flat list of all that was found below the folder one is in, with a place for each and a way to its folder, as Files; the empty page names the folder and offers the whole archive. (b) The same for the whole archive, as Archive Manager and as the guidelines want it. (c) As it is, but a folder on the way says what it holds ("1 of 2 items"), extracting it says so, and the empty page names the folder.
The store has `EntryArrangement::SideBySide` already, which makes (a) and (b) cheaper than they sound. W1, W2 and part of N2 go with it.

### N2. Escape in the narrowed list does nothing

*Seen.* Type, Return (the list has the keyboard, as intended), Escape: the search bar and the filter stay. The same from the page "No Results Found". One has to press Ctrl+F and then Escape, or go to the button.
In Files Escape ends the search wherever the focus is (`nautilus_window_slot_handle_event`, `nautilus-window-slot.c:576` to 590, read), and in Archive Manager too (`fr-window.c:3894`, read).
**Mend now:** `crates/diogenes-realise-gnome/src/search.rs`, beside `set_key_capture_widget` (line 64): a key controller on the same widget that closes the bar on Escape if it is open.

### N3. Tab goes through every row

*Seen* with the walker: `docs`, Tab `empty.txt`, Tab `file2.txt`, … and after the last row the header bar. In an archive of 100,000 entries the buttons are 100,000 presses of Tab away; F10 and Ctrl+F are what is left. `GtkColumnView` does so unless it is told otherwise (`GTK_LIST_TAB_ALL`, "Cycle through all focusable items of the list", [GtkListTabBehavior](https://docs.gtk.org/gtk4/enum.ListTabBehavior.html)).
Files tells it: `gtk_column_view_set_tab_behavior (…, GTK_LIST_TAB_ITEM)` (`nautilus-list-view.c:380`, read), and does so in its grid and its sidebar.
**Mend now:** `.tab_behavior(gtk::ListTabBehavior::Item)` at `crates/diogenes-realise-gnome/src/collection/adapter.rs:123`; and the plan's test for keys.

### N4. The question about a taken name does not say where

*Seen.* "Something with this name is there already", with no folder and no archive. After Quit the question stands alone on the screen, and then not even the window behind it tells which archive this is about. With two jobs nobody can tell whose question it is. The other question of a job has the line "Extracting “photos.zip”" (0051), and Files names the folder: "Another file with the same name already exists in “%s”" (`nautilus-operations-ui-manager.c:211`, read).
**Mend now**, with W3: the same line above the text, or the folder in the sentence. The words are the plan's (`gnome.job.asks-before-replacing`).

## Rough

| | Seen | Why, and where | Sorted |
|---|---|---|---|
| R1 | A file that is no archive has Search, Sort and "Visible Columns…"; one can type into the search over "Could Not Open Archive", and nothing answers (`gnome-searches-what-is-no-archive.png`). "Extract All" is hidden there, rightly | they ask whether there is a document and not whether there is a list; `column_commands.rs:47`, and the availability of `find` | mend now |
| R2 | The pane and Properties of the same file say "Not known: the archive was not read to its end". The page beside it says "This does not look like an archive". Size and date, which are known, are not told | `apps/archiver/definition/src/wording.rs:136` serves both cases | mend now, the words |
| R3 | Four files that claim 4.6, 9.2, 18.4 EB and 2 bytes: "Unpacked Size 18.4 EB", "Packed To 50%". The sum is over 32 EB; it stops at 2⁶⁴ and is told as if it were exact | `saturating_add` in `apps/archiver/core/src/facts.rs:105`, `:108`, and `crates/diogenes-store/src/collection/snapshot.rs:244`. Say "more than", or nothing | mend now, or leave: nobody has such an archive but an attacker |
| R4 | A window without an archive: "Sort" opens a submenu with "Ascending" and "Descending", both grey, and nothing else. All about it is grey, only its opener is not | a `GMenu` submenu has no action of its own; `header.rs:136`. A `submenu-action` that is disabled is one way (not tried) | mend now |
| R5 | "Failed to Extract “v.zip”. A file could not be opened: No such file or directory." The file is the archive, and that is not said. Two failures in the popover run into each other: the heading of the second comes right under the text of the first (`gnome-two-failures.png`) | `crates/diogenes-job-proto/src/failure.rs:342`; the spacing in `job/row.rs` | mend now |
| R6 | 360 wide, with the button for jobs: the title "many.zip" is "many.z", cut through without an "…" | the path bar scrolls what does not fit; `location.rs`, `LEAST_CHARACTERS` | mend now |
| R7 | "Side Pane" is a group of one in the middle of the main menu. "Place single-item groups at the top or bottom of the menu, or group them together with other single items" ([menus](https://developer.gnome.org/hig/patterns/controls/menus.html)), the page that `gnome.menu.by-group` cites | `plans/gnome`, the section of `gnome.catalog.side-pane`. It is a check box, which may not be mixed with commands, so there is a reason; the rule does not give it | say it in the rule |
| R8 | The shortcuts dialog says "Open…" and "Extract All…" with their ellipses, where Files' own has none, and leaves out Ctrl+A, Shift+F10 and that Return opens. Files lists all three (`shortcuts-dialog.blp`, read) | `gnome.shortcuts.by-group` | mend now |
| R9 | After Quit with a question open, GTK warns: "Widget reports min width of 148 for height of 80, but min height of 192 for width of 369" | the small window for jobs, probably its wrapped labels; nothing is wrong on the screen | later: with whoever is next in `job/window.rs` |

## Questions

- **A job that was cancelled while it made folders leaves what was done, and nothing says so.** 150,000 folders, cancelled at three quarters: "Cleaning up…", then the row goes, and 169 of 500 folders were there. That what is done stays is ruled (0028). Whether a person should be told is not. *Settled by* the owner, or with W4.
- **Two rows that look the same.** `café.txt` in both normal forms, and a name of three blanks, which shows as no name at all. Each is extracted as it is. A name of blanks could show them as the line break shows as "⏎". *Settled by* what Files shows, on a real session.

## The plan beside the screen

`plan.rs` has 133 `Because` of 82 rules. Ten drawn by chance (seed 20261227): the main menu at the end, the sort commands (twice), the file dialog, the primary commands at the start, the main menu, the pages for what is empty, "Making folders", columns on request, widths by value. All ten were found on the screen as planned.
The other way, ten things from the screen: "Extract All" with its label, the "•••" of a job, "Archive is Empty" with a small "is", the pane at the right, F9's tick, "Reset Columns", "2 Before 10", the toast's button, "Skip" with the focus, "Cancel" below "Extract Anyway". Each is in the plan with its rule.

All web pages of the guidelines and of libadwaita that the plan cites answer. Two reasons do not carry:

- `gnome.part.filter` cites the page on search, which says the opposite of what the search does (W2, N1).
- `gnome.menu.by-group` cites the page on menus, which has a sentence against the group of one (R7).

"Archive is Empty" breaks the guidelines' own capitals ("Is") and says why: the words are Files'. That holds; `nautilus-files-view.c:3748` has "Folder is Empty".

## What was attacked and stood

- **Names.** Nothing was taken for markup or for an access key: not in the list, the path, the title, the pane, Properties, the questions, the toast. A line break is "⏎", an override and a tab are "�". 254 letters are cut in the middle. Combining marks stay in their row. `..` is shown as a folder and nothing was written outside the destination.
- **Sizes and dates.** 0 bytes has no share; 2 bytes for 9.2 EB is "<0.1%"; a date that is none is an empty cell.
- **1000 folders deep:** 40 Returns in 7 seconds with the path right at each picture; Alt+Up leads back.
- **10⁶ entries:** searched, sorted, all selected, sorted the other way, the search closed, End, all while they arrived. No freeze was seen beyond W5, and no wrong row. "Still being read" while it was.
- **An archive exchanged while open:** "The archive has been changed by something else since it was opened, so nothing more was done with it", with what to do. Nothing of the other archive came out (but see W4).
- **The same command twice in 300 ms:** two jobs; the second asks about the names of the first.
- **The same archive opened twice:** one window. Two archives, one window closed under its job: the button and the toast come in the other.
- **Columns while a job runs;** the dialog by keys alone, with the focus on the button that moves the row; a new window has the same columns.
- **Quit with a question open:** the question stays by itself and can be answered.
- **Focus:** after Properties, Preferences, the menu and the questions it was where it had been. In each dialog Escape leads out. No letter is there twice in a menu or a question (read in the outline).
- **Ctrl+W and Ctrl+Q while a dialog is open do nothing.** That is libadwaita's: `AdwDialog` is a shortcut manager of its own (`adw-dialog.c`, 1.10.0, read), so the window's keys do not reach it in any such app. *Not a fault.*
- **A notification's button that repeats its click** is against the guidelines and as in Files, and is recorded (`gnome.md`). *Not a fault.*
- **360 wide:** menu, question, "Keep Both", pane and search fit; the date is cut as 0043 has it.
- **Dark, high contrast in both, text at 200 %:** all can be read, and nothing is cut in the list, the menu, Preferences or a question. At 200 % the search button leaves and the pane goes over the list, as the plan's `sp` want it.
- **Right to left** (`gnome-right-to-left.png`): header bar, columns, pane, path, menu and the buttons of a question are mirrored; Latin names keep their order; at 360 the path shows its end. Sizes were in Hebrew. Our own words are English there, since nothing is translated yet.
- **German:** dates and sizes in the list and the pane follow it, and no column is cut.

## Not checked

- A real GNOME session: the Shell's notifications, the overview, IBus, a touch screen. A screen reader.
- A release build, which W5 wants.
- Files and Archive Manager running; what is said of them is from their sources.
- What `verify` and `gnome.md` have already and I did not repeat: settings that cannot be stored, leftovers and "Open Folder", the small window's own rows, the mark of a row in doubt, damaged and encrypted files, "Open Anyway", three of the four doubts. `cargo xtask verify gnome` was not run.
- A quit during a question other than the one about a taken name. Properties open while its archive is closed.
- Dragging column edges, and the header's own menu.
- KDE, for W3 and for the page that says nothing was found.
