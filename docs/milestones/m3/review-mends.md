# What the review at the end of M3 had mended

As of 2026-12-31. Three reviewers read or used M3 at commit `4e49793`: `docs/research/m3-rules-and-seams-read.md` (S), `m3-gnome-looked-at.md` (G) and `m3-kde-looked-at.md` (K). Their findings are named here as there: "G-W3" is W3 of the second.
Below is what became of those that needed no ruling, by the package that did it. What waited for a ruling is in the motions 47 and 55 to 64.

## The shared code (M3.AC)

| Finding | What was done | What fails without it |
|---|---|---|
| G-W3, K-W4, G-N4: "Replace" for a folder, and a question that does not say where | `JobFileFacts::kind`; a dialog for the case in each plan, without "Replace"; in the other the folder and, but on KDE, which job asks (0028, amendments 28 and 29) | the engine's `a_question_says_which_of_the_two_is_a_folder`; `nothing_offers_to_replace_a_folder` in three idiom crates; a test of GNOME's realiser and one of KDE's toolkit; the run `job-asks-about-a-folder` of `verify` on both |
| S-W9: failures of the journal | told by the job before it runs, or by the sweep (0008, amendment 104). A fourth beside the three: that the folder of the journals could not be brought to the disk | three tests in `journal.rs`. The fourth has none: no way was found to have it fail |
| S-R19: what a disk would not say | `JobDeviceReport::not_read` and `JobDiagnostic::DeviceNotKnown`, on all three systems (0008, amendment 103) | `what_a_disk_would_not_say_is_told`, and the tests of `device/` |
| S-R17: `Debug` | four types have it | nothing: rustc's lint sees public types alone |
| S-R14, S-R15 | `StoreView::serves_the_person`, `JobAccountClass::ALL` | two tests of the store; the compiler |
| S-R6: "?" for a number | the log says it, and whose mistake it is | nothing: nobody can bring it about |
| G-R3, K-R3: sums that stop at 2^64 | "More than any disk can hold", and no share; `None` in the store (0025, amendment 58) | a test in the store and one in `archiver-core` |
| G-R2: "not read to its end" of what is no archive | "this file could not be read as an archive" (0025, amendment 59) | two tests of `archiver-core` |
| G-R5, first half | "The archive could not be opened: …" | tests of `diogenes-job-proto` and of the engine's `list` |
| S-W4, S-W5, S-R7, S-R8, S-R9, G-R7, and the reason of `gnome.part.filter` | eleven reasons say what is so | nothing: a reason is prose |
| S-W7 | ARCHITECTURE.md says what is not built; both logs say that nothing serves the interface for scripts | `verify` would report the line, and has it as known until M4 |
| S-W8 | the documentation of `KdeJobEndingsPlan` | nothing. The titles are 0059's |
| S-W6, S-R13: fields that nobody reads | `cargo xtask plan --check` finds them; `dangerous` and `face` are read, `host` is gone (0004, amendment 46) | `every_field_of_a_plan_is_read_by_its_realiser_or_says_that_it_is_not` |
| S-W10, S-R20, S-R21, S-R23, S-R24: what `verify` passed over | each is NOT CHECKED or a difference now | a test for each in `xtask/src/verify/` |
| S-R18: short aliases | nine are written out | nothing |

The test of the first row found a fault that nobody had reported, on Windows, where files are written in place (a disk that cannot stage): a file that met a folder was not asked about at all. "Access is denied", it said, and to see to one's permissions. Windows says of a name that it "is a directory" where other systems say that it is taken; both are "taken" now.

The test of the button that Return presses found another, with the oldest Qt that is supported: "Return does nothing" was said to Qt alone, and KDE had given the first button the keyboard, so that Return went ahead. It showed only where the window is active at once, in CI's run without a session. The button has both now, as KDE does it.

Three tests that failed once each in CI were mended as well; none of them had found anything wrong with the code. `a_job_that_is_busy_cleaning_up_…` took it for granted that a call of 50 ms takes less than 400; a hosted Windows machine took 420.
`folders_that_come_by_are_counted_as_they_come` took it for granted that the first of two files in a folder is there if the second is; it failed here too, under load.
`an_archive_opens_beside_others_whose_headers_are_still_compared` told a job to resume while it was still listing. The job was right to take that for nothing, and then compared headers until somebody told it again, which nobody did. With the listing made slower the old test fails each time, with the same states as in CI.

### What was seen

- **GNOME**, `gnome-name-taken-by-a-folder.png`: "“one.bin” Is a Folder", below it "Extracting “backup.zip”" and that a folder of this name is already in "job-asks-about-a-folder" and stays as it is; both dates, and the size of the file alone; "Choose a Name", closed; "Cancel", "Skip", "Keep Both", none of them red. "Keep Both" put `one (2).bin` beside the folder, and what was in that was there.
- **KDE**, `kde-name-taken-by-a-folder.png`: KDE's own window, "Already Exists as Folder — Diogenes", with the path of the folder in its sentence, a line for another name, "Apply to All", "Skip", "Rename" and "Cancel". There is no "Overwrite". The sentence is KDE's: it calls the folder "a more recent item", and nothing says which job asks.
- **What `verify` had passed over.** On KDE no run had ever brought up the question before a window with several tabs closes, and the line about dialogs passed. There is a run for it now. On GNOME no run asks for a password (roadmap M6); that is in a table with its reason.

### How far the check of the plan's fields goes

It reads the sources of the two realisers. For the fields of an enum's variant it is exact. A struct's field is taken for read if `.name` stands behind something that this does not know, and another struct has a field of that name too: that is so of 94 of 316 fields on GNOME and 66 of 302 on KDE, and one of them may be read by nobody. `plan --check` prints the two numbers.
It found 31 fields beside the three that were known. Two were small and are read now (when a change of a setting is taken). The others say in their documentation why nobody reads them: 17 are of forms, folders and lists of choices that no action or setting asks for yet, of dragging, and of the interface for scripts; most others are what KXmlGui reads from the `.rc` file.

### Not mended here

- S-R22, that every string of a source file counts as a planned word, goes with `told!` (0060 section 7).
- S-D1, S-R4, S-R11, S-R16, K-N4, K-N5, K-R10 and G-R9 are in the rows of the roadmap: M8.Win-c, M8.Both-b, M8.Both-h, M5.D, M5.G and M7.C.

## GNOME (M3.AD)

2026-12-27 and 2026-12-31. GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome`, a debug build except where it says "release". Every picture named here was opened and looked at. "Broken" is what was taken out of the mend on purpose, and what then failed.

| Finding | Now | Seen | Broken, and caught by |
|---|---|---|---|
| **A file without a path** (S-W1, S-W2) was refused in the log alone; one such among several chosen files undid the whole choice. Both brought about first | What has a path goes ahead, and the rest is told in an alert: over the window that asked, or by itself. A quit closes that alert too, and it is not behind the window that came with it | `gnome-opened-from-nowhere.png`, `gnome-opened-from-nowhere-and-here-360.png`, `gnome-chosen-from-nowhere.png`, `gnome-extract-to-nowhere.png` | five things, one after another; `verify`, `opened-from-nowhere` (three runs) and `chosen-from-nowhere` |
| **Tab went through every row** (G-N3) | Tab leads out of the list to the header bar, and back to the same row; Shift+Tab the other way | by keys, all the way round | `GTK_LIST_TAB_ALL`; `tab_leads_out_of_the_list_and_not_to_its_next_row` |
| **Escape did not end a search from the list** (G-N2) | From anywhere in the window; a dialog closes first | in `verify` | the key; `escape_anywhere_in_the_window_ends_the_search_and_with_another_key_it_does_not` |
| **Letters lost while typing into a long list** (G-W5) | None: see below | `gnome-typed-at-once.png` | the call; `verify`, `list-in-folders`: "of “draftz”, typed at once, not every letter is in the entry" |
| **Search, Sort and Columns on what is no archive** (G-R1, G-R4) | Greyed out, "Sort" with them, and the button for the search is gone. The store says whether there is a list | `gnome-no-list-menu.png`, `gnome-no-list-menu-360.png` | the store's answer, and the action of the submenu; five tests in the store and `archiver-core`, two in `header.rs` |
| **Two failures ran together** (G-R5, second half) | 24 pixels between rows, more than the empty line within one | `gnome-two-failures.png` | 12 again; `two_rows_are_further_from_each_other_than_two_paragraphs_of_one` |
| **"many.z"** (G-R6) at 360 pixels with the button for jobs | "m… ip" | `gnome-path-cut-360.png` | the cutting; `the_name_of_where_one_is_fits_into_whatever_room_there_is` |
| **The shortcuts dialog** (G-R8) | No "…", and Return, Ctrl+A and Shift+F10 are in it under "File" | `gnome-shortcuts-of-a-list.png`, `gnome-shortcuts-of-a-list-360.png` | the keys; `the_shortcuts_dialog_tells_of_the_keys_of_a_list` |

**The lost letters** are GTK's doing: the entry has the keyboard from the first letter on, and gets no key before the next picture has been drawn. The release build has the fault too. In it, four letters 30 ms apart into a list of 100,000 lost some in 7 of 32 starts, and in none of 20 after. How it comes about is in `docs/research/gnome.md`, section 24.
What was tried first did not help, and is there as well.

"Search" waits for a list on all four platforms, because the definition says so.

**Not checked:** a real GNOME session, and in it a share that GVfs has mounted; a screen reader; Backspace and the arrows within that quarter of a second, which are still lost. Whether the alert about one of several chosen files can lie behind a window that opens for the others, if the asking window had an archive already.

## KDE (M3.AE, 2026-12-27 and 2026-12-31)

Looked at with Qt 6.12.1, KDE Frameworks 6.33.0 and Breeze, KWin nested in sway, by `tools/headless-run --desktop kde`; by keys, except where a pointer is named. "What would notice" was tried: the mend was undone on purpose, and that went red.

| Found | Now | What would notice | Capture `kde-…` |
|---|---|---|---|
| closing a search in a large archive holds the window up: 5.3 s with 100,000 files and 13.6 s with a million, in release (K-W1) | 0.02 s for both. The whole table, and what was run, is in `docs/research/kde.md`, "Closing a search in a large archive" | `many_splices_cost_no_more_than_a_list_made_anew` counts what Qt goes through | `large-search-closed.png`: the million after Escape, all folders closed again |
| Properties of a file that is no archive end in "Not known: the" (K-W3) | the sentence has the width of the window | `verify`, "Properties of a file that is no archive" | `properties-of-no-archive.png` |
| "Sort By" and "Show Additional Information" on an edited toolbar do nothing when clicked (K-W5) | the menu opens on a click | the test of the commands for columns | `toolbar-sort-by-a-click.png`: the menu open under the button, after one click with a pointer |
| a long name makes its tab wider than the window; tabs have keys, Alt and a letter (K-N1) | 40 characters and "…"; no keys. The plan says both | the test of tabs, and `verify`, "names on tabs" | `long-name-on-a-tab.png` |
| changing to the tab of a file that is no archive puts a text cursor into the message (K-N2) | "Open" beside the message has the keyboard | `verify`, "changing to a file that is no archive" | `tab-of-no-archive.png`: after Ctrl+PgUp |
| the panel cuts dates, types and comments (K-N3) | they take the lines they need; a name has one | the resolver's test and the panel's; and in the toolkit "a value has room for all of its lines", for the first mend lost the second line in one start of three | `panel-lines-and-scroll.png` |
| Tab from the search line leads to the toolbar in a window's first archive (K-R1) | to the list | `verify`, "a search by keys alone" | – |
| Tab stops in the panel where nothing shows it (K-R4) | it goes past, unless there is something to scroll; then the handle of the scroll bar is blue | `verify`, "the panel as a stop of the Tab key" | `panel-lines-and-scroll.png`: a long comment, and the panel has the keyboard |
| a tool tip is read out as markup if the name of the archive has some (K-R7) | as it is written | the test of three tabs | – |
| Down in the search line does nothing (K-R9) | leads to the list | `verify`, "a search by keys alone" | – |
| two reasons in the plan say that KDE's tracker tells of a pause and of a stall (S-W3) | they say that the row tells of neither yet, and that this is motion 47's | – (words; the ids are in `plans/kde/outline.txt`) | – |

**Not as found.** Tab stops *once* in the panel (K-R4): the script that walks through a window told of a cell twice, whose state was an old one.

**Left as it is, because KDE's apps have it so** (`docs/research/kde.md`, "What Dolphin and Ark do at the edges"): "Configure Toolbars…" lists "Size" and others twice (K-R5), and Dolphin's does too; Escape while the toolbar has the keyboard closes no search (K-R1, second half), nor does it in Dolphin or Ark.

**Seen and not mended:** if an archive cannot be read while its tab is already in front, the keyboard stays in the empty list, and Shift+Tab leads to "Open". If somebody has the keyboard in the panel and what is selected changes so that nothing is left to scroll, it stays there until the next Tab.

**Not looked at:** a screen reader (what it is told was read in the tree); a Plasma session; a right-to-left language; another style than Breeze.
`cargo xtask verify kde` ran whole with these mends, those of M3.AC and those of M3.AD: 255 pass on Qt 6.12.1 (`ecaf3e3`), and 255 on the floor, Qt 6.11.3 (`286f8cb`). None differs, none is unchecked.

`cargo xtask verify kde` ran whole with these mends and those of M3.AC beside them: 255 pass on Qt 6.12.1, none differs, none is unchecked.
