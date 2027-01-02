# M3 on KDE, run and looked at

Qt 6.12.1, KDE Frameworks 6.33.0, KWin nested in sway, a debug build staged by `cargo xtask verify kde`, under `tools/headless-run --desktop kde`. Every picture named here was opened and looked at.
"In `verify`" is done by that command every time, "by hand" was done once. What M2 has is in `../m2/kde.md` and not repeated.

**What the app says otherwise since.** A picture and a line here are what was seen on their day, and are not made again when a word changes (0057 section 5). Written on 2026-12-27:
the question about room and about folders has other words, and says which job asks (0051): `asks-about-bytes`, `-files`, `-folders` and `asks-without-a-window` have the old ones, the `doubt-…` pictures those of today. "Size:" in the panel is "Unpacked size:" (0025, amendment 53), and a share has no space before its sign and is "0%" only if it is nothing (0055):
`facts`, `facts-several`, `facts-long-name`, `facts-properties`, `found-and-sorted`, `job-ended`, `leftover`, `question-in-front`, `names-like-markup`, `tool-tip-like-markup`, `waits-for-those-that-are-paused`, `worker-gone`. `settings-not-stored` asks to make sure that a folder can be written to; the app says now that what stores the settings could not be started, and to open it again (0045, amendment 55).
Since 2026-12-31 a box about a job has another title (0059): `worker-gone` was "Error", `job-report`, `job-report-by-itself` and M2's `refused-…` "Extracting" or "Opening". The `title-…` pictures have those of today.
In `gallery-job-asks-name` the source of a file in a cabinet of shells begins with `archive:/`; since `c209887` only that of an archive does (0052, section 5).

## Jobs that wait, and an archive beside them (M3.L; 0034)

2026-12-26. `gnome.md` says what a slow job is here and what the disk has to do with it. In `verify` it is `apps/archiver/kde/examples/seeking_kde.rs`, by hand the staged app. `tools/headless/job-view-server.py` stands in for Plasma's list of jobs, and its buttons were pressed over the bus.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| an extraction behind another on the same disk | in `verify` | its row says "Waiting for another task on the same disk" in place of "Extracting", and Plasma is sent the same as `infoMessage` | `waits-for-the-disk.png` |
| cancelling that one | in `verify` | it goes at once, while the one in front of it is held | – |
| another, and the one in front is done | in `verify` | it begins, and Plasma is sent an empty `infoMessage` | – |
| eight paused extractions on one disk | in `verify` | each begins, though the one before it has not ended | – |
| the ninth | in `verify` | "Waiting for tasks that are paused or need attention". The bar keeps as many pixels as the words take | `waits-for-those-that-are-paused.png` |
| an archive opened beside them | in `verify` | its window lists what is in it | `opened-beside.png` |
| the first is resumed | in `verify` | it runs to its end, and then the ninth begins | – |
| the same as the first line, without Plasma | by hand | the row says it. KDE's own window does not, unless its arrow is pressed: that is where it puts a job's message | `waits-without-plasma.png` |

**Found, and mended by M3.H on 2026-12-27:** each row made the window higher, and with nine jobs and a screen of 800 pixels the last row was below its edge. The list gives way now, down to its header and two rows, and all nine are in the window as it was (in `verify`). Of still more jobs the window grows again.

**Not checked:** a Plasma session, and so what its list makes of the message; `nix develop .#kde-floor` by hand (CI runs `verify kde` there); a disk that spins.

## The folder dialogs have the operation's verb (M3.T; 0042)

2026-12-26. All of it in `verify`, which also accepts each dialog by its button and looks at the disk.

| Selected | Keys | Seen | Out came | Capture `kde-…` |
|---|---|---|---|---|
| nothing | Ctrl+E | titled "Extract All"; its button says "Extract" | all three files | `extract-all-dialog.png` |
| one row | Ctrl+E | titled "Extract Selection"; the same button | that file | `extract-selection-dialog.png` |
| two rows | Ctrl+E | the same | these two | – |
| one row | Ctrl+Shift+E | titled "Extract All"; the same button | all three | – |

"Extract Here" where only the file itself was shared with the app (`refusing_kde`): "Only “photos-01.zip” itself was shared with this app, and not the folder it is in. Choose where to extract to." (`no-folder-beside.png`)

`cargo xtask verify kde`: 132 pass on Qt 6.12, and 132 in `nix develop .#kde-floor` (Qt 6.11).

**Not checked:** a password dialog that is left empty. No action of the archiver asks for a password that may be absent, so what KDE's dialog answers then is tested without a window (`ParamValue::of_field`).

## An archive in its folders (M3.C; 0002 D5.3)

2026-12-26. By hand with the staged app, driven with `tools/headless/keyboard.py` and `pointer.py`, but where it says otherwise. `tree.zip` has folders three deep, one of them (`src/`) not listed by the archive.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| an archive is opened | in `verify` | what is in no folder, and each folder closed. A fourth column, "Type" | – |
| Right and Down, to `docs/images/icons/one.png` | by hand | each folder opens in its place, with Qt's lines and arrows; Left closes it. A double click opens one too | `tree.png` |
| "Extract Here" with that file selected | by hand | `docs/images/icons/one.png` beside the archive: that file alone, in its folders | – |
| Ctrl+E with it selected | by hand | the dialog "Extract Selection", and after Return the same | – |
| Ctrl+E with the closed folder `docs/images` selected | by hand | the three files in it, two of them a folder deeper, and nothing else of `docs` | – |
| Ctrl+A with `docs` open and `src` closed, then Ctrl+E | by hand | all eleven files, those in the closed folders too | – |
| a click on "Size" with a row selected in an open folder | by hand | each folder is sorted by itself, all stay open, and the row stays selected | – |
| 60 files, each 300 folders deep (0036 section 6) | by hand | 34 folders to go into, then files whose names are paths; the log says why. `*` opens the ten thousand folders, Ctrl+A selects them, and the next key is answered at once | `folder-limit.png` |
| `name-hazards.zip` | by hand | a folder called `..` and one called `/`, each a row like any other. Nothing leaves the list by them | – |
| a file that is no archive | by hand | "Extract All" is grey on the toolbar and in every menu, and neither Ctrl+E nor Ctrl+Shift+E asks for anything | `refused-nothing-to-extract.png` |

**What is missing**, and said by the app as it starts: the store does not hear which folders are open. So they are all closed after a list was made anew, as when an archive is read again. M3.H.

**Found, and not of this package:** a long name is cut at its end, so that the file's own cannot be read (the last rows of the limited archive).

`cargo xtask verify kde`: 132 pass on Qt 6.12. What has changed in it: the rows are compared with what is in no folder, and it knows the line about folders. `xtask/src/verify/seen/` is as it was, since the two files of KDE's there are of the empty window.

**Not checked:** `nix develop .#kde-floor` by hand (CI runs `verify kde` there); a screen reader in the tree.

## Whether to go ahead, and folders as they are made (M3.R; 0036 sections 1 to 4)

2026-12-26. The archives and the disks are those of `gnome.md`, driven in the same way. `tools/headless/job-view-server.py` stands in for Plasma's list of jobs.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| "Extract Here" of the archive with 150,000 folders | in `verify` | a warning, "Make 150,000 Folders?", with "Cancel" as what Return presses; the row says "Waiting for an answer"; nothing is made | `asks-about-folders.png` |
| Escape, and once more "Cancel" | in `verify` | the question goes, the job too, and nothing is there | – |
| "Extract Anyway", and its worker stopped in the middle | in `verify` | "Making folders: 28,034 of 150,000" in the row; then all 500 files are there | `making-folders.png` |
| "Extract Here" of 8 TB, Escape | in `verify` | "Extract Without Enough Space?", 7.8 TiB against 15.7 GiB; nothing is made | – |
| the same, and then Quit | in `verify` | the question stands by itself; "Cancel" ends the job, and with it the app, with status 0 | `asks-without-a-window.png` |
| three files of 2 MB onto a disk of 4 MB, Escape | by hand | "Extracting from “photos.zip” takes 5.7 MiB, and “Backup” has 4.0 MiB free."; as before to the byte | `asks-about-bytes.png` |
| 300 files onto a disk that takes 198, "Extract Anyway" | by hand | 0 files free, then KDE's dialog, "album/196.txt", "No space left on device"; "Cancel" gives everything back | `asks-about-files.png` |

`cargo xtask verify kde`: 140 pass on Qt 6.12, 8 of them new, and 140 in `nix develop .#kde-floor` (Qt 6.11).

**Without Plasma** KDE's own window for the job opens half a second after the question, over it, and has the keyboard, so Escape does not reach the question (seen; known of the others, `../m2/kde.md`). This question comes at the very beginning of a job, so there it is always so.

**Found, and mended:** each message box printed that KDE was asked for a check box it does not have. The toolkit asks that now only of a box that has one.

**Left as it is:** the bar beside "Making folders" stays at 0%, since it shows bytes. GNOME's shows the folders.

## Finding one's way in a list (M3.H, the first of its slices)

2026-12-27, a debug build on Qt 6.12.1 and KDE Frameworks 6.33.0. "In `verify`" is `cargo xtask verify kde` (`kde_list.rs`). The pointer and the keys are `tools/headless`'s.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| Ctrl+F, Shift+D, R, A | in `verify` | Ark's line above the list, with Dolphin's cross before it; "DRA" opens "Work" and finds the two drafts in it | `search.png` |
| two letters too many | in `verify` | "No items matching the search", dimmed in the middle under the header, as Dolphin has it; the list says the same to a screen reader | `nothing-found.png` |
| Escape | in `verify` | the line goes, the folders close, the list has the keyboard | – |
| "reply", Return, three times Down, Escape | in `verify` | the file that was found is selected in its folder, and the folders to it are open | – |
| Left and Right in the tree | in `verify` | folders close and open | – |
| an archive with nothing in it | in `verify` | "Archive is empty" | `empty-archive.png` |
| a right click on the header; "Packed Size" by Down and Return, and again | in `verify` | the menu has every column but "Name", with a check mark for those that are there; it comes and goes, and the accessibility tree has only what is there | `columns-menu.png` |
| a notice that comes while the pointer rests on a row | in `verify` | the same row is under it, at the same pixel; the row at the top is half out of sight | `late-notice-before.png`, `late-notice-after.png` |
| six entries whose own headers disagree | by hand | an emblem over the lower right of each icon, and "This archive says two different things about this item." as its tool tip and its accessible description | `row-in-doubt.png` |
| methods that are not known, and locked entries | by hand | the notice in blue, in one line | `notice-not-all.png` |
| a long name | by hand | "A very long name of a file that …third edition of the year.tar.gz" | `long-name.png` |

**Beside Ark and Dolphin.** Ark has the same line in the same place, and its button has no word for a screen reader; ours says "Hide Search Bar". Ark opens every folder however many there are; we do up to 50,000 rows, since `QTreeView` holds the window up for 1.6 µs a row (`docs/research/kde-collections-at-scale.md`).
When Ark's search is closed, what was found is in a closed folder again. Ark has no menu on its header; Dolphin's has more in it (automatic widths, side padding). Ark cuts a long name at its end, Dolphin in the middle.

**By keys alone:** Ctrl+F, Return from the line into the list, Escape from either, Tab from the line to the list, the arrows in the tree. **The columns cannot be chosen by keys**: Qt gives a header no focus. Dolphin has a submenu of View for it, "Show Additional Information", which our plan does not have. (Since M3.Y it has: "Sorting and columns by keys" below.) *2026-12-31:* Tab from the line to the list was not true of a window's first archive, where it led to the toolbar; since M3.AE it is, and Down does it too (`review-mends.md`).

**Found and mended:**

- a filter that is empty but still says "ignoring case" was taken for a search, so nothing closed when the line was emptied;
- a letter more that finds the same rows left a folder closed that somebody had closed meanwhile;
- Return on a file asked the store for an action that cannot be used, which it wrote to its log each time;
- the folders that were open closed when a list was made anew, for the store was never told of them.

**Not kept:** which columns somebody has chosen, and how wide they are. No plan says where. Dolphin keeps them for each folder, Ark none.

**Not checked:** the tool tip under a real pointer; a screen reader that speaks; a right-to-left language.

## Settings (M3.H, the second slice; 0045)

2026-12-27, a debug build on Qt 6.12.1 and KDE Frameworks 6.33.0. "In `verify`" is `kde_settings.rs`; "in the tests" is `crates/diogenes-realise-kde/tests/settings.rs`, each case an app of its own over a real `KConfig`.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| "Configure Diogenes…" | in `verify` | "Configure — Diogenes" over the window: a check box, two pairs of radio buttons, "Defaults", "OK", "Apply", "Cancel", and no "Help" | `settings.png` |
| "Group folders first", and then "Apply" | in `verify` | nothing before "Apply"; then the folder is first, and `group-folders-first=true` is in `diogenesrc`; Escape closes the dialog | – |
| `kwriteconfig6 --notify` while the app runs | in `verify` | the list is in the other order | – |
| Quit, and the app started again in the same session directory | in `verify` | both are as they were left | – |
| Two settings changed, "Apply", and nothing can be written (a folder where the file should be) | in `verify` | one box, "These settings could not be saved:", with a line for each that says what holds until the app closes, and why; and both hold | `settings-not-saved.png` |
| `order-of-names[$i]` in the file | by hand | the pair is grey, with its label, and "The administrator of this system has set this." under it | `settings-locked.png` |
| Alt+G, Alt+E, Alt+A, Alt+D | by hand | the check box, "Extract it to its folder", "Apply", "Defaults" | – |
| Another program holds the lock of the file | in the tests | the app goes on, and the longest pause of its loop in a second was under 200 ms (the test's limit); the setting is `Underway`, and kept once the lock is gone | – |
| A setting is locked while the dialog is open with edits | in the tests | "Apply" changes the others, and nobody is told that something was refused | – |
| A setting is changed elsewhere while the dialog is open | in the tests | without edits the dialog follows; with one it stays as it is, and "Apply" does not put the other back | – |
| 99 where 9 is the most | in the tests | what lies beneath is used, the log says so, and the file still has 99 after another setting was written | – |

**Beside Ark and Dolphin.** It is their class, with the same buttons and the same room around things. Dolphin remembers how large its dialog was, and ours does not. Both of theirs begin with the keyboard on "OK", as ours does.

**Found and mended:** the box of one page was so low that it had a scroll bar at once, because `KConfigDialog` takes its height from what is on a page as it is added.

**Not looked at:** a dialog that is open while its window's tabs are dragged about.

## Facts (M3.H, the third slice; 0025 items 4.4 and 5, 0033)

2026-12-27, as above. "In `verify`" is `kde_facts.rs`; "in the tests" is `crates/diogenes-realise-kde/tests/facts.rs`.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| Started for the first time with an archive | in `verify` | a panel "Information" at the right, 230 wide, with the archive's icon, and its name, format, sizes, how many files | `facts.png` |
| A file selected, and then everything | in `verify` | the file's icon, name, type, size and date; then "2 items selected" over what can be added up | `facts-several.png` |
| Alt+Return | by hand; in `verify` by its name | "Properties for papers.zip", with "Close"; asked for twice it is one window | `facts-properties.png` |
| F11, and the app started again in the same session directory | in `verify` | the panel is away, and stays so; the action in View has a check mark while it is there, and brings it back with its facts | – |
| A name with no place to end a line, longer than the panel | by hand | "a_nam…tar.gz" in one line, and all of it in the tool tip | `facts-long-name.png` |
| Another tab | in the tests | the panel is about that one, and only for that one facts are worked out | – |
| Properties of a tab that is closed, that gets a window of its own, and that is merged into another | in the tests | it goes; it stays, over the window that has the tab now | – |

**Beside Ark and Dolphin.** Icon, title, place, key and the words for several are Dolphin's; that it is there from the start and what is in it is Ark's. Dolphin's panel has no title bar while "Lock Panels" is on, as it is at first, and so no button that closes it; ours has both, and there is no
such lock. Neither of theirs has a heading over the facts of one file that ours has not: they show the name large and in the middle, and ours is the first row.

**Found and mended:** KDE gives the title of a dock an access key, and Qt then takes that title for the text of the dock's action: the menu said "Information" in place of "Show Information Panel". A long name made a scroll bar, pushed the icon out of sight and cut the type below it. "files: 6" had a small letter
on all platforms.

**Not looked at:** the panel moved to the left side with the pointer; how it is read by a screen reader. (The tool tip was: see "Looked at once more".)

## The end of a job, and its questions (M3.H, the fourth slice; 0033)

2026-12-27, as above. "In `verify`" is `kde_ends.rs` and `kde_jobs.rs`; "in the tests" is `crates/diogenes-realise-kde/tests/jobs.rs`.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| Two files of three are damaged | in `verify` | "2 items were left out." over the list, as a warning, with "Details" and a close button; no box | `job-ended.png` |
| "Details" | in `verify` | "Not everything in “torn.zip” is as you asked.", and under the sentence each file, why it is not there and what can be done; one is called `a <b>torn<b> one.bin`, and reads so | `job-report.png` |
| It is closed | in `verify`, in the tests | gone; and if an older job has something to tell, that comes | – |
| The window is closed while the job runs | in `verify` | the report comes by itself; once it is read, the app ends with status 0 | `job-report-by-itself.png` |
| Files that were there already are skipped | in `verify` | "3 items that were there already were kept, as you chose.", as information, without "Details" | – |
| Another job of the document begins | in the tests | what was as somebody chose goes, what needs attention stays | – |
| A job ends after its tab got a window of its own | in the tests | that window says it, and the other does not | – |
| A name is taken, without Plasma | in `verify` | KDE's own window of the job comes half a second later, and the question is in front of it again and has the keyboard | `question-in-front.png` |
| The app and its worker are killed in the middle, and what they had made cannot be removed (`chattr +i`) | by hand | at the next start: "Unfinished files were left behind", the folder, and that the app will try again; "Open Folder" and a close button | `leftover.png` |
| `QT_LOGGING_RULES="me.qyriad.Diogenes.debug=true"` | by hand | a line for each thing that a job reports; without it none | – |

**Beside Ark and Dolphin.** Ark says how a job failed in a `KMessageWidget` over its list, as ours says what is missing. Neither has a list of what was left out. Dolphin leaves the end of a copy to Plasma, and shows an error over the view.

**Found and mended:** the question lay under KDE's own window outside Plasma, so that its Escape stopped the job. A job that skipped a file that was there already said that it "was left out".

**Not looked at:** what Plasma makes of the last `infoMessage` of a job without a window whose end is as somebody chose. The list of a report cannot be copied: KDE's class does not let it (0033, no. 23).

**Not built:** dragging a tab out of its window or into another (0021 Deferred 2). "Detach Tab" and "Merge All Windows" are there.

*2026-12-31, corrected (M3.AE, read in Ark v26.12.0):* two things under "Beside Ark and Dolphin" are wrong of Ark. A failed extraction is told in a box, `KMessageBox::error` with the job's reason ([part.cpp 1257](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1257), `slotExtractionDone`); the `KMessageWidget` over the list tells of an archive that cannot be opened, and of a wrong name or place. And Ark has one list: when several archives are extracted at once, "The following files could not be extracted:" names those *archives* that were not there any more ([batchextract.cpp 114](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/batchextract.cpp#L114), `showFailedFiles`). Of the entries of an archive that were left out it has none.

## The gallery: an application that is no archiver (M3.I; 0004 D7, 0012 C5.5, 0033 section 7)

2026-12-27, Qt 6.12.1 and KDE Frameworks 6.33.0, and again on the floor, Qt 6.11.3. "Shell Cabinet" is a collector's cabinet of invented shells, with its own definition, `StoreApplication` and jobs that do nothing. "In `verify`" is `kde_gallery.rs`, which runs the program; "in the tests" is `crates/diogenes-kde-gallery/tests/gallery.rs`, in which a test plays what a job says.

| What | Run | Seen | Capture `kde-gallery-…` |
|---|---|---|---|
| started with a file | in `verify` | a window with its own menus, columns, order and panel; the 33 actions on the bus are those of its plan, and no other | `window.png` |
| Ctrl+F and "cowrie", and two letters too many | in `verify` | the drawer with cowries opens; "No items matching the search" | – |
| "Configure Shell Cabinet…" | in `verify` | its one page; "Apply" puts the drawers among the shells, "Defaults" puts them back | `settings.png` |
| open, new, a folder, a password, a question of the app's own, a warning before something is lost, a refusal | in `verify` | KDE's dialog for each. The folder, the password, the question and the warning are answered, and the app hears it | `password.png`, `question.png`, `consequence.png` |
| a job that goes through everything | in `verify`, in the tests | it waits, asks about room, a taken name, a password twice, and a photograph that failed; then it runs, and is gone | `job-asks-room.png`, `job-asks-name.png`, `job-asks-failed.png`, `job-runs.png` |
| every `JobState`, and pause, resume and cancel, the first two while it asks | in the tests, twice over | the store has each, and the job hears each once | – |
| an end of each standing, of each class, a failure and a cancel | in the tests, twice over | nothing of a plain end; else the message for it, or a box for the failure | `job-ended.png` |
| "Details" of an end with something of every class | in `verify` | the report; `<b>dog</b>` reads so | `job-report.png` |
| a setting where nothing can be written, and one where there is no storage | in the tests | the first holds and somebody is told, each time; the second cannot be changed | – |
| the window closes with a job's question, the settings, Properties and the app's own question open | in the tests | all go but the job's question, which stands by itself; when the job has ended the app does, with status 0 | – |

**What had to change in the toolkit for it:** nothing. **In the realiser:** nothing was made public. Two mistakes were mended that it found:

- the last archive of a window closed by `quit` over the bus while its job asked something: the old dialog said "Cancel" as it went, and that was taken for the answer to the new one, so the job was stopped. Seen only where there is a window manager;
- a list whose rows come from no listing never said that a search had found nothing.

**Where the library still speaks of archives,** as the pictures show, and what an application that has none cannot say otherwise. None was mended with the gallery; **the first three have been since** (M3.W, below), and the fourth and the last by M4.K (`../m4/job-end.md`; `gallery-job-asks-room.png` is of after it, as are those of the job that runs and of its report):

| Where | What the gallery shows |
|---|---|
| `diogenes-idiom-kde/src/standard.rs`, the rule `kde.job.asks-before-too-much` | "Extract Without Enough Space?", "Extracting from “north shore.csv” takes…", "Extract Anyway", with the icon `archive-extract` |
| the same file, the rule `kde.job.password` | for a whole document: "The archive “…” is password protected." (The gallery asks for one item, whose words fit.) |
| the same file, the emblem of a row in doubt | "This archive says two different things about this item." No row of the gallery is in doubt |
| `diogenes-realise-kde/src/prompt/job.rs`, `IN_AN_ARCHIVE` | the source of a taken name is "archive:/…/periwinkle 2.jpg" |
| `diogenes-store`, `JobWorkKind` and `EntryRecord` | a job is a `List`, which says how an archive is to be read, or an `Extract`; and rows are made of an archive's records alone. The gallery lends by `Extract`, and has its records made by `diogenes_store::testing` |
| `diogenes-ui-hints`, `SemanticIcon` | eight icons, chosen for an archiver. "Throw Away" has that of a package |
| `diogenes-realise-kde/src/wording.rs`, `report` | what goes to stderr begins with "diogenes:", whichever app it is |

**Also seen:** neither KDE's plan nor the realiser has words for a job that is `Stalled` (`waits_for` in `job/mod.rs`). **It was written here that such a job looks like one that runs. By the sources that is half right:** `KJob` announces a speed of 0 five seconds after the last it was told, and KDE's own window
and our row write "Stalled" for that, the row behind its bar until that is clicked. A job that is paused gets the same word. Not run with a real stall (`docs/research/held-questions.md`, motion 47). A form dialog, and a file dialog with options, are planned nowhere and not written, so the gallery has neither.

**Not checked:** a Plasma session; a drag; numbers, text and folders as settings, which the realiser has no controls for yet.

## Looked at once more (a follow-up to M3.H)

2026-12-27, a debug build on Qt 6.12.1 and KDE Frameworks 6.33.0. What the five slices above had said they did not check, and rules of theirs that no test had been seen to hold. "In `verify`" is `kde_ends.rs` and `kde_facts.rs`; "in the tests" is `crates/diogenes-realise-kde/tests/`.

**Sixty-six rules were broken on purpose, one at a time.** 38 of these no test of the realiser saw, and `verify kde` only some of them. All that change anything are seen now: the labels beside the values are read off Qt's own widgets, and not out of the realiser's books (`what_is_seen_in`).

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| An archive `a <h1>torn[*] &lt;.zip`, and in it `a <img src=x>one.bin`, whose name is taken, without Plasma | in `verify` | each is called so in the title, the row, the question and KDE's window of the job, and no tool tip is markup | `names-like-markup.png` |
| The pointer rests on a long name in the panel | by hand | a tool tip with all of it, `<h1>` and `<img src=x>` too | `tool-tip-like-markup.png` |
| A worker is killed in the middle | in `verify` | an error over the window: which archive, that the part that does this stopped, and to try again. The row goes, and nothing unfinished is left | `worker-gone.png` |
| Files that were there are skipped, and the window has gone | in `verify` | the last that Plasma hears before the end is "2 items that were there already were kept, as you chose." | – |
| Two jobs end in one turn | in the tests | the newer is told, and once that is closed the older; without a window each has a report | – |
| A job ends while the message about another is being closed | in the tests | the closed one is put away, and the other is told | – |
| A report is open and its archive is closed | in the tests | it stays, over the window that is left, and goes with that | – |
| `quit` over the bus with a report open | in the tests | one over a window goes with it; one without a window is read first, and then the app ends | – |
| Nothing can be stored (a build whose storage does not start) | by hand; in the tests | "Settings cannot be changed, because they cannot be stored. …" over controls that are grey; no scroll bar | `settings-not-stored.png` |
| Ctrl+F and "0071" while a million files are listed, with the stand-in for Plasma | by hand | what is found so far, in open folders, while the row says "Opening". See below | `search-while-listing.png` |
| Dates of an archive: 0, 1 January 1980, and one of 2026 | by hand | an empty cell, "1/1/80 12:00 AM", and the last | – |

**How long the UI thread was held** in that search: the app was asked for a property over the bus every 2 ms, for 40 s.

| Typed while rows arrive | Finds, once all is there | Longest answer |
|---|---|---|
| nothing | – | 17 ms |
| "0071" | few | 48 ms |
| "012" | 14,000 rows | 87 ms |
| "12" | 49,401 rows, just under the 50,000 whose folders are opened | **264 ms**, and mostly 100 to 200 ms each quarter of a second, for ten seconds |

So the limit does what it is for, and just below it a debug build is busy half of the time as long as the archive is read. A key was still answered within that. A release build was not measured.

**The dates of `job-ended.png`** are no fault. Its archive says 1 January 1980 (`0x0021`): Python's `zipfile` writes that where nobody gives a date. A date of 0 names no day, and `dos_time` in `crates/diogenes-backend-rust-zip/src/times.rs` takes it for none.

**Found and mended:**

- four places where a name was read as something else: the title, for Qt keeps `[*]` in it for the mark of unsaved changes; KDE's own window of a job, whose labels guess; the tool tips of the panel, and those of KIO's question;
- why a job failed, which Plasma reads as markup always, went there as it was. Read in Plasma's sources, not run;
- the message that nothing can be stored pushed the last choice out of the page.

**Without Plasma** the window that KDE opens for a listing of more than half a second has the keyboard, so Ctrl+F goes there and does nothing (seen; it is KDE's way with every job).

`cargo xtask verify kde`, whole, at commit `3d4ffb8`: 215 pass on Qt 6.12.1, none differs, none is unchecked. On the floor, Qt 6.11.3, CI's run of that commit passes whole. A run here, beside another agent's, had 210 pass and 5 differ, all in `job-cancelled-in-plasma-s-list`: KDE showed the job in its own window, though the stand-in for Plasma had its names by then. Three more runs of that scenario pass.
Not found out for certain. KIO keeps the answer to whether there is such a list until it hears that the name has a new owner (`kdynamicjobtracker.cpp`, KIO 6.33.0), and may not have heard yet.

**Not checked:** a Plasma session; a message whose job the store has forgotten meanwhile.

## Whose words a job speaks (M3.W; 0051)

2026-12-27, a debug build of the staged app. "By hand" is as in the section of M3.R, on disks called `Backup`: a tmpfs with `size=4m` and three files of 2 MB, one with `nr_inodes=200` and 300 small files, and the archive with 150,000 folders. Each was asked in a window, then Quit was chosen, and the question stood by itself; Escape ended the job there, and the disk was as before.

**No backend that is shipped reads an archive without an index,** so the fourth doubt cannot come about by itself. For it a small program stood between the app and its worker (`DIOGENES_JOB_WORKER`) and turned the one byte on the wire that says that all folders are counted. What asks, and all after it, is the app's own.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| too few bytes, in a window | by hand | "Not Enough Space" in the title; "Extracting “photos.zip”", an empty line, "This takes 5.7 MiB, and “Backup” has 4.0 MiB free."; "Extract Anyway" with the arrow of KDE's own "Continue", and "Cancel", which Return presses | `doubt-bytes.png` |
| too few files | by hand | "Too Many Files for the Disk"; "This makes 301 files and folders, and “Backup” has room for 198 more." | `doubt-files.png` |
| many folders | by hand, and in `verify` | "Make 150,000 Folders?"; "500 items from “many.zip” make 150,000 folders that it does not list. …", in two lines | `doubt-folders.png` |
| no end in sight | by hand, with that program | "Make More Than 150,000 Folders?"; "The first 500 items of “many.zip” alone make more than …" | `doubt-folders-so-far.png` |
| each of the four without a window | by hand; bytes in `verify` too | the same boxes, by themselves | `doubts-without-a-window.png` |
| an archive called `<b>a&b.zip` | by hand, in the tests | its name as it is, in the title of the window, in the row and in the question | – |
| the gallery, which extracts nothing | in `verify`, in the tests | "Not Enough Space", "Lending “north shore.csv”", "Lend Anyway"; nothing of extracting | `gallery-job-asks-room.png` |

The pictures of M3.R above show the words as they were before.

`cargo xtask verify kde` ran whole at the end of this package: 215 pass, none differs, none is unchecked.

**Not checked:** a screen reader; the build on the oldest Qt, which CI runs. That an archive as a whole is locked was not seen in the app; no backend that is shipped says so. Its sentence is in the plan.

## What the second reading had mended (M3.AA; 0053 "Now", motion 46)

2026-12-27, Qt 6.12.1, KDE Frameworks 6.33.0, a debug build of the staged app. "By hand" is with a disk mounted at the place that an earlier run is said to have left, so that it cannot be removed, and a stand-in for a file manager that writes down which folder it is given.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| `quit` as from outside with two refusals, one over a window and one by itself | in the tests | both go, and the app ends. Before, the second kept it for ever | – |
| "Open Folder" of a leftover that is there | by hand | the stand-in is started with the folder around the place | – |
| the same, the folder moved away meanwhile | by hand, in the tests | KDE's box over the window: "The file or folder … does not exist." | `folder-gone.png` |
| the same before this package, with KDE's `kde-open` installed; and without any opener | by hand | the same words in a box of another process; and nothing | `folder-gone-before.png` |
| a leftover whose disk is away, and one that is given up | in the tests | no button; the first says "The disk may not be connected. The app will try again when it next starts." | – |
| started with nothing; Space | by hand | "Open" has the keyboard, and Space opens the dialog | – |
| Tab, all the way round, without an archive and with one | in `verify` | every button that can be used of the toolbar and of the page, and the list. Before, Tab led to the toolbar at most and stayed there | – |

**Not checked:** a real Plasma session, where the box and the file manager are Plasma's; a Flatpak.

## A share that is not 0 % or 100 % (M3.X; 0055)

2026-12-27, the staged app, by hand, with the archives of the section of that name in `gnome.md`.

| What | Seen | Capture `kde-…` |
|---|---|---|
| the motion's three files, 288 MiB that take 1.3 MiB: the column, the panel, Properties | "0.5%" in all three, where the panel said "0 %" | `share-in-properties.png` |
| a file for each case | "0.4%", an empty cell, "100%", ">100%", "0.1%", "99.6%", "32%"; the panel says the same as the column. The column is 100 pixels wide and has room for all | `shares.png` |
| an archive with the encrypted file alone | ">100%" in all three | – |

A "Raw disk image" has no icon in Breeze, in the list and in the panel, and in the list its name moves to the left by the icon's width. That is not new, and was not mended here. **Mended by M3.AB the same evening:** a type without a picture has the theme's "unknown", as in Dolphin. Both pictures were taken again then, also for the words of the panel, which says "Unpacked size".

`cargo xtask verify kde` ran whole at the end of M3.X, M3.Z and the word mends that went with them: 215 pass, none differs, none is unchecked. With M3.Y's and M3.AA's work beside it (`ab10ee7`) it was 228 pass and 3 that differ, none of them about these words: what the check looks for in the dialog for shortcuts, and twice a question to KIO that came before the stand-in for Plasma answered. Both checks were changed after that run (`6ae070a`, `c8550b9`).

## Sorting and columns by keys, and what is kept (M3.Y; 0056)

2026-12-27. In `verify` it is the runs `columns-by-keys`, `columns-found-again` and `columns-as-planned-again`, three starts of the app over one set of settings. The menu bar is brought out with Ctrl+M first; what the menu button opens is not checked here, as before.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| Alt+V, B, and a letter | in `verify` | sorted by that column, in the direction that is in force; by the same column again nothing happens | `columns-sort-by.png` |
| Alt+V, B, Up, Return: the last item | in `verify` | the order is turned round. The two directions are "A-Z" and "Z-A" while it is sorted by name, and "Smallest First" and "Largest First" by size | the same |
| "Size" is dragged behind "Modified", then put away and asked for with Alt+V, A, S | in `verify`, and by hand | it comes back behind "Modified". Before this package it came back to the plan's place | `columns-moved.png` |
| an edge is dragged | in `verify`, and by hand | the column is as wide as the drag left it, and the others stay | the same, on the right |
| "Size" is put away while it is what the list is sorted by | in `verify` | the list stays as it is, and the mark in "Sort By" says by what | – |
| the dialog for shortcuts, "size" looked for; in `verify` "modified" | in `verify`, and by hand | "Size" and "Packed Size" twice each: under "Show Field" and under "Sorting" | `columns-shortcuts.png` |
| Ctrl+Alt+I, KDE's command bar, "size" typed | by hand | "Sort By: Size", "Sort By: Packed Size", "Show Additional Information: Size" and "…: Packed Size": each titled by the action whose menu it is in, which is why they are action menus | `columns-command-bar.png` |
| the app is closed and started again | in `verify` | columns, order and widths are as they were left, also the place of the one that was not there. The sort is as an archive begins | – |
| "Reset Columns" with Alt+V, A, R | in `verify` | the plan's columns, as wide as at first; at the next start too, and the entry has gone from `diogenesrc` | – |

**What still needs a pointer:** which column stands before which, and how wide each is.

**Found, and not mended:** a screen reader hears the columns in the plan's order whatever was dragged, because Qt reads a header that way (`docs/research/columns-by-keys.md`).

`cargo xtask verify kde` ran whole at `d342392`: 229 pass on Qt 6.12.1, none differs, none is unchecked; and in `nix develop .#kde-floor` (Qt 6.11.3) at `6ae070a`, 231 pass, none differs. There were two lines more then, about the stand-in for Plasma, which `c8550b9` says only where something differs.

**Not checked:** a screen reader; a Plasma session.

## What a box about a job is called (M3.AH; 0059)

2026-12-31, Qt 6.12.1 and KDE Frameworks 6.33.0, the titles as KWin draws them with Breeze. By hand it was the staged app, with a zip of 200 MB whose worker was stopped (`jobs.py hold`) and then killed or told to go on.

| What | Run | Title | Capture `kde-…` |
|---|---|---|---|
| a worker is killed during an extraction, over its window | in `verify` | "Could Not Extract backup.zip — Diogenes" | `title-failed.png` |
| the same, with the window closed before | by hand; in the tests | the same, and three that failed so are told apart by it | `title-failed-by-itself.png` |
| the same, of an archive whose name has 50 characters | by hand | Breeze cuts the middle: "Could Not Extract photogr…er 2025-26.zip — Diogenes". The text in the box has the whole name | `title-long-name.png` |
| "Extract Here" is refused | in `verify` | "Could Not Extract photos-01.zip — Diogenes" | `title-refused.png` |
| forty are refused at once | in `verify` | "Could Not Extract — Diogenes", over the list | `title-refused-several.png` |
| what is refused was dropped and has no name to show | in `verify` | "Could Not Open — Diogenes" | – |
| settings could not be saved | in `verify` | KDE's own, "Error — Diogenes" | – |
| the report, by "Details" | in `verify` | "Details for torn.zip — Diogenes" | `title-report.png` |
| the report by itself | in `verify` | the same | `title-report-by-itself.png` |
| an extraction is cancelled, and its folder of unfinished files cannot be removed (`chattr +i`) | by hand; in the tests | "Unfinished Files from backup.zip — Diogenes" | `title-left-behind.png` |

`verify` holds every dialog that comes in any run to a title that the plan or KDE has, and what a job is called while it runs is none of them any more.

`cargo xtask verify kde` ran whole with these titles: 255 pass on Qt 6.12.1, and 255 on the floor, Qt 6.11.3 (`0d7d4c4`). None differs, none is unchecked. With a failure titled "Extracting", the report without its archive and forty refusals with the name of the first, five of them differ.

**Not checked:** a task bar, since the session has none, and so how Plasma's cuts a long title; an archive inside another, which the app cannot open yet (M5.C): its titles are tested without a window.

## How wide the names are (M3.AI; 0062, 0067)

2026-12-31, Qt 6.12.1 and KDE Frameworks 6.33.0, KWin with Breeze, the window and the panel as they come, by keys. The font of 14 points was written into `kdeglobals` before the start.

| What | Run | Seen, at 10 points | At 14 | Captures `kde-name-column-…` |
|---|---|---|---|---|
| a Java project as it opens | by hand | nothing runs over; sizes and dates whole | the same; the panel is wider with its text | `java-10pt.png`, `java-14pt.png` |
| `project/src/main/java/org/example/inventory/service/internal/` | by hand | all names whole; about half of each date is off the edge, and there is a scroll bar | the names whole; the list has gone sideways to them, and size and date are off the edge | `java-deep-10pt.png`, `java-deep-14pt.png` |
| 40 levels, Right and Down to the file at the bottom | by hand; in the tests, also up again | each name in view as one comes to it | the same | `forty-levels-10pt.png`, `forty-levels-14pt.png` |
| the same, right to left (`-reverse`) | by hand; in the tests | the same from the other side | the same | `right-to-left-10pt.png`, `right-to-left-14pt.png` |
| 5000 rows, and 30 levels behind them, all open | by hand; in the tests | at the top nothing runs over; at the end the deep names are whole | the names whole. The branch was open when the folder at the top was, so the column stays wide there | `five-thousand-rows-10pt.png`, `behind-five-thousand-10pt.png`, `behind-five-thousand-14pt.png` |
| another font while the app runs | by hand (`refreshFonts` on the bus); in the tests | – | columns and panel follow | – |

**Rough:** a date stands close to the edge of its column, by the margin that Qt gives a cell. At 10 points the panel breaks a date into two lines, both whole. A long name goes on being shortened in the panel. Going up out of a deep folder, the name one is at stands at the right edge, since the list goes sideways by as little as it can, and those in it are cut there. Left on an open folder deep in a tree led out of it and did not close it; since M3.AP it closes it (below).

**With 100,000 entries** (99,000 files in 1000 folders), a release build, offscreen, 12 runs of the old and of the new code by turns, medians of the longest round of the event loop in ms (`kde-names-at-scale`):

| | Before | Now | Of that, the measurement |
|---|---|---|---|
| a folder is opened (five of them) | 6.4 to 8.8 | 14.6 to 20.0 | 7.0 to 13.2 |
| it is closed | 6.7 | 16.5 | 9.8 |
| "x", "xt", "xte" in the search | 19.6, 12.0, 12.8 | 31.6, 25.2, 26.1 | 11.8, 11.9, 12.2 |
| the search is emptied | 9.1 | 18.2 | 9.1 |
| "r", "re", which most have | 1.0, 6.5 | 10.1, 12.6 | 9.1, 9.3 |

One measurement: 144 of them, median 10.1, 95 of 100 within 16.4, the longest 20.9; 9 took more than 16. The old code scatters as much here. What a gesture costs more is one measurement, and up to 1.3 ms.

**Broken on purpose,** each by itself, and what went red: C22 that finds nothing (`resolve_toy`); a count with a widest text, and a flag without one; measuring for each folder, or when a search opens its folders and again at the end; measuring at every rest, or never then; writing every width; keys that reveal nothing; opening that narrows, and closing that does not; a font that is not heard; a double click that keeps the drag; a list that goes back to its beginning when rows come; a plan's number of rows that is not used; a dragged name without room for its depth; the last row under the scroll bar (all in `names.rs`). Two of these were not noticed at first, and the tests for them were made stricter.

`cargo xtask verify kde` ran whole at `657d966d`, and again with the tests of the last commit of code: 255 pass on Qt 6.12.1, and 255 on the floor, Qt 6.11.3. None differs, none is unchecked. With the event for a screen reader taken out (`docs/research/kde.md`, "What a tree tells the accessibility tree when a folder closes"), the row behind the closed "Work" is told as "Letters".

**Not checked:** a Plasma session, and a font changed in its settings; a screen reader; another style than Breeze and Fusion; whether something flickers between Qt's scroll and ours, which no capture shows (both come before the next painting).

## An order whose column is put away (M3.AJ; 0063)

2027-01-01, `tools/headless-run --desktop kde`, by keys with `tools/headless/keyboard.py`. An archive of five files whose orders by name and by size differ. What KDE does has not changed: it did this before because it read nothing in its plan, and does it now because the plan says so.

| What was done | Seen | Capture |
|---|---|---|
| Alt+V, B, S, and Alt+V, B, Up, Return: by size, the largest first | the order, and one arrow, on "Size" | `kde-sort-put-away-by-command.png` |
| Alt+V, A, S: "Size" put away | the order stays. "Name" and "Modified" are there, without an arrow, and the name has the room | `kde-sort-put-away-list.png` |
| Alt+V, B | every column that can be sorted by, "Size" marked, and "Largest First" | `kde-sort-put-away-menu.png` |

That the plan is read is seen only with a plan that says otherwise: in the tests, `ShownColumns` sorts the list anew and greys the item.

**For a screen reader** no header says that the list is sorted by it, whether its column is there or not. In the menu "Size" and "Largest First" are `checked`.

`cargo xtask verify kde` ran whole at `fb3d641c`: 255 pass on Qt 6.12.1, and 255 on the floor, Qt 6.11.3. None differs, none is unchecked.


## The arrow out of an open folder (M3.AP; 0072)

2027-01-01, Qt 6.12.1 and KDE Frameworks 6.33.0, `tools/headless-run --desktop kde`: KWin with Breeze, 10 points, the window and the panel as they come. An archive of 40 folders, one in the other, each with three files behind its folder, so that there are rows below whichever closes. Gone about in with `tools/headless/keyboard.py`, and scrolled by dragging the bar with `pointer.py`.

| What was done | Seen | Captures `kde-outward-arrow-…` |
|---|---|---|
| the keyboard on the open "level-29", its name at the edge: Left | it closes, stays chosen, and its name stays where it was; the files below come up | `deep-before.png`, `deep-during.png`, `deep-after.png` |
| the same from right to left (`-reverse`), on "level-30": Right | the same from the other side. Left on an open folder goes in | `right-to-left-before.png`, `-during.png`, `-after.png` |
| "level-06" open, the list scrolled by hand to the dates: Left | its name comes into view, and then it closes. Everything fits now, and the bar goes | `dates-before.png`, `dates-during.png`, `dates-after.png` |
| "tide-table-01" searched for, Down to the file: Left, Left | the first leads to "level-00", the second closes it | – |

**The animation was on:** the three pictures `…-during.png` are of it, the rows of the folder half gone. They come from three loops of `grim` on the output of the sway that KWin runs in, for a second from before the key. That gave about one picture for each 16 ms, 17 to 19 different ones for one closing. In none of them do rows stand displaced sideways: in "deep", "right-to-left", "dates", at "level-04" and "level-06" near the top, and with five Lefts as fast as the keyboard sends them.

**Found by looking, and mended** (0072, amendments 2 to 4; 0062, 16): a folder that held the widest rows gave the room back while Qt was still showing how it closes, and the rows above jumped sideways against the rest. And near the end of the list they jumped up.

**Rough:** the rows that go away are cut at the folder's lower edge, as Qt draws it. When the animation is over the column gets narrower and, near the end of a list, the list goes down to its new end, both in one step: in "dates" the names move by some 70 pixels then. In "deep" the names of the files that come up are cut at the edge, since only the folder's own is brought into view. Left at a name that is at the edge leaves it there.

**For a screen reader:** `verify kde` reads every row of a tree of 40 levels with one file in each. All open there are 80; after Left at the innermost 79, which are the 40 folders and the files behind the others, in their order. "level-39" is `selected` and has lost its `expanded`. After the next two Lefts "level-38" is the last folder, closed and selected. None of the rows that went away is told of.

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| Left in place of the outward arrow | `names`: "and for who reads from the right it is Right, and Left goes in" |
| files that are marked as open are closed; or a find is not led out of | `names`: "the outward arrow leads from a file that was found…" |
| the key is not taken as answered | `names`: four cases |
| the current cell is closed in place of its row's first; or the keyboard goes to the first column | `names`: "a folder that is closed by an arrow has its name in view…", and `toolkit_against_qt` |
| the name is revealed after the closing, or never | `names`, "while Qt shows how a folder closes nothing moves…" and "…has its name in view…" |
| closed twice, so that `collapsed` comes twice | `toolkit_against_qt` |
| Qt closes it where the list stands at its beginning | `names`, "while Qt shows how a folder closes…" |
| the names are measured at once, or never again after a closing; or the animation goes on when somebody does | the same |
| the plan's word is not read; or nothing is registered | `names`, "a plan can leave the outward arrow to Qt"; four cases |
| nothing is registered | also `verify kde`, `[list-forty-levels]` |
| a closing tells a screen reader nothing | `verify kde`, `[list-forty-levels]` and `[list-in-folders]` |

`cargo xtask verify kde` ran whole at `9fd42be7`: 258 pass on Qt 6.12.1, and 258 on the floor, Qt 6.11.3. None differs, none is unchecked. An earlier run on the floor at the same commit had 257 and one unchecked, in the gallery: the dump of the accessibility tree asked for a thing that had just gone.

**Not checked:** a Plasma session; a screen reader; another style than Breeze, and Fusion in the tests; a display with more than 60 pictures a second.

## A folder on the way to a find (M3.AK; 0061 section 7, 0019 D22)

(Since M3.AR the "Size" cell has "+1" where it had "1 of 2 files", and is 83 pixels wide: see "What a folder on the way brings along", below.)

2027-01-01, Qt 6.12.1 and KDE Frameworks 6.33.0, `tools/headless-run --desktop kde`, 10 points, the window as it comes. Each picture was opened. The motion's archive has `docs/a.txt` (1500 bytes), `docs/deep/b.txt` (2) and `other/c.txt` (80), and no entries for folders. Ctrl+F, "b.txt": the list has `docs`, `deep` and `b.txt`.

**On the disk** after a click on the row and on "Extract Here", in an empty folder each time, beside what Ark 26.12.0 left (`docs/research/kde-idiom-rules.md`, "What Ark extracts of a folder that a search shows"; Ark is not in the development shell and was not run again):

| Selected | Here | Ark |
|---|---|---|
| `docs` | `docs/a.txt`, `docs/deep/b.txt` | the same |
| `b.txt` | `docs/deep/b.txt` | the same |
| Ctrl+A, three rows | `docs/a.txt`, `docs/deep/b.txt`, each once; not `other/c.txt` | the same |

| Looked at | What is there | Picture |
|---|---|---|
| the cell | "1 of 2 files" under "Size" for `docs`; nothing for `deep`, of which nothing is hidden | `kde-folder-on-the-way-cell.png` |
| the pointer at rest on the row, beside the name | the same words in a tool tip | `kde-folder-on-the-way-tool-tip.png` |
| `docs` selected | the panel says "Files: 2", "Folders: 1", "1.5 KiB": all of the folder, while one file is to be seen | `kde-folder-on-the-way-panel.png` |
| twelve levels, and 12,345 files more in the first | "1 of 9 files" fits. **From ten files on it is cut, "1 of …files", without the number**, for the column is 77 pixels wide and is to stay so. The tool tip and the tree have it whole: "1 of 12,357 files" | `kde-folder-on-the-way-deep.png` |
| from right to left (`-reverse`) | the cell is on its side. English words in such a window stand as "of 3 files 1", as "2 B" stands as "B 2": the letters are from left to right and the line is not, which a translation mends | `kde-folder-on-the-way-right-to-left.png` |

**In the accessibility tree** the words are the description of the cell with the name, and the name of the one under "Size":

```
table cell "docs" desc='1 of 2 files' [expanded,focused,focusable,selectable]
table cell "1 of 2 files" [focusable,selectable]
table cell [focusable,selectable]
table cell "deep" [expanded,focusable,selectable]
```

With "a" in place of "ab" in the line, after the folder had been closed, both say "2 of 3 files" where they said "1 of 3 files".

**What tells somebody beforehand that more comes out than the list shows:** the cell, the tool tip, the description, and the panel's numbers, if one compares them with the list. "Extract Here" asks nothing. Nothing says it afterwards, as ruled.

**No column is wider.** "Size" is 77 pixels wide and "Name" 431 with the words and without them, and for "1 of 12,357 files" too (`search`, and the pictures).

**What the count costs,** at 100,000 entries in a release build, for each letter of a search: about half a millisecond more, on the worker, than the 5.5 to 8 before (`docs/research/store-collections-at-scale.md`, "How much of a folder a search shows").

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| a job gets only what is shown | `folders_on_the_way` of the store: "a whole folder is what Ark takes of it" |
| an entry is taken twice | the same, and two others of the store |
| macOS's rule takes the whole folder too | `derivation` and `facts` of the store |
| folders count as files | `folders_on_the_way`: three cases |
| it is counted where the table `passes_folders_over` | `folders_on_the_way`: "an archive with folders that get no row counts nothing…" |
| a change of the count is not told | `folders_on_the_way`: "a hidden file that is listed later…", and `whatever_is_asked_while_a_listing_arrives…` |
| the realiser does not take the plan's rule; no words in the cell; the tool tip on the name alone; no description, or one for each cell; the count before the doubt | `search` of the realiser, "a folder on the way says how many of its files are shown…", each of the six |
| the plan has no column, or the new check is not made | the tests of the resolver |
| the list is not painted again when rows come into a closed folder | **nothing.** That Qt does not do it by itself (offscreen), and that asking for it helps, is in `toolkit_against_qt`; that the realiser asks is not |

That the words are no part of the order has a test of the store, and no breakage was tried: the order is made before they are counted.

`cargo xtask verify kde` ran whole: 258 pass on Qt 6.12.1 at `9cf9d1a1`, and 258 on the floor, Qt 6.11.3, at `c5bc57a1`, which differs from it in a test alone. None differs, none is unchecked. It looks for "2 of 3 files" in the row of `Work` (`[list-in-folders]`).

**Not checked:** a Plasma session; a screen reader by ear; a translation, whose words may be longer.

## A name in which something is hidden (M3.AO; 0071)

An archive with the 19 names of `docs/research/names-that-cannot-be-seen.md` and `report.pdf ` with a blank at its end. The list shows each as it did. What is hidden is in the panel, in the tool tip of the cell with the name, and in what a screen reader is told.

| Looked at | What is there | Picture |
|---|---|---|
| the list | nothing is spelled out. Two rows have an icon and no name, and U+3164 is a box | `kde-name-spelled-list.png` |
| the panel | "Name, spelled out:" below "Name:": `␣␣␣` with an empty "Name:" above it; `report.pdf␣` | `kde-name-spelled-panel-blanks.png`, `-report.png` |
| the panel, for what is longer | **it is cut in its middle, as the name is. At the width that the panel has at first, "over....exe" stands in both rows for `over<U+202E>txt.exe`**, and "⟨U+F...irst" for `<U+FEFF>first`. Whole in the value's tool tip, and in a panel that was dragged wider (0071, amendment 2). *Not so since M3.AS, below* | `kde-name-spelled-panel-202e-tip.png`, `-202e-wide.png`, `-feff.png` |
| the hostile name, 21,845 × U+200F | "⟨U+2...845⟩" in the panel, "⟨U+200F×21845⟩" in the tool tip. The panel stays as wide as it is | `kde-name-spelled-panel-hostile.png` |
| one with 16,383 × "a" and U+200F | the same: one line, and the panel stays | `kde-name-spelled-panel-hostile-long.png` |
| `invoice<U+FDD0>final.pdf`, looked at on 2027-01-01 after 0071 amendment 9 | "invoice�final.pdf" in the list, and `invoice⟨U+FDD0⟩final.pdf` in the panel, where the name was broken into two lines before. In "Name:" the "�" is where the name is cut, "invoice…nal.pdf", so there only the row below tells of it | `kde-name-spelled-noncharacter.png` |
| a pointer at rest on the row | the spelled form in a tool tip; for a row in doubt below the sentence on that | `kde-name-spelled-tip-{blanks,report,202e,in-doubt}.png` |
| several beside ordinary ones | **what the list tells:** a row without a name, a "�" in "over�txt.exe", a box, and that the icon of one "invoice.pdf" is not that of the other. **What it does not:** that the three rows called "report.pdf" and the two called "zerowidth.txt" have different names; one "report.pdf" is at the very end, for no reason that can be seen | `kde-name-spelled-beside-others.png` |
| the signs, six times as large | `␣` and `⟨⟩` are themselves | `kde-name-spelled-signs-enlarged.png` |

**In the accessibility tree,** all of it in `kde-name-spelled-a11y.txt`:

```
table cell "3 spaces"
table cell "report.pdf " desc='Spelled out: report.pdf, 1 space'
table cell "report.pdf " desc='This item is described in two different ways. Spelled out: report.pdf, 1 space'
```

The last is in doubt too. A folder on the way to a find says how much of it is shown after both. Orca says it so (`kde-name-spelled-orca.txt`).

**What is rough.** "Name, spelled out:" is the longest label, so that the other values have less room while it is there, and a date takes two lines. The row with `␣` is 5 pixels higher than the others. The blanks' signs nearly touch each other. The tool tip of the *value* in the panel, which is `KSqueezedTextLabel`'s own, has no limit and covers the screen for a name of 65,532 bytes.

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| the spelled form before the doubt; the count before the spelled form; three blanks told twice; or called three blanks; a tool tip of any length | `search` of the realiser, "what is hidden in a name is in the tool tip, and a screen reader is told", each |
| the spelled form is another value of the panel, in lines | the resolver's test on the panel |
| a tool tip that looks like markup goes to Qt as it is | `toolkit_against_qt` |
| the spelled form is asked for in every cell of a row | **nothing:** the archiver's other columns have no text |

What of the store and the core went red is in `gnome.md`.

`cargo xtask verify kde` ran whole: 262 pass on Qt 6.12.1, on the tree that became `334e5b7a` but for two files of GNOME's checks, and 262 on the floor, Qt 6.11.3, at `196dd701`. None differs, none is unchecked. `[names-spelled-out]` looks at the cells as a screen reader gets them, and at the panel, with a name that is longer than it once it is spelled out.

**Not checked:** a Plasma session; a screen reader by ear.

## What a folder on the way brings along (M3.AR; 0074)

2027-01-01, Qt 6.12.1 and KDE Frameworks 6.33.0, `tools/headless-run --desktop kde`, KWin with Breeze. Each picture was opened. What the section on M3.AK says of the words in the "Size" cell, and of the 77 pixels, held until this package.

**First, columns that hold their widest text.** `sizes.zip` has files of 1,023.9 KiB and 1,023 B and dates in December, in the morning and in the evening.

| | 10 points, before and after | 14 points, before and after |
|---|---|---|
| "Size" | 77, **83** | 110, **116** |
| "Modified" | 119, **125** | 172, **178** |
| "Packed Size", if asked for | 102, 102: its title is wider | 136, 136 |
| what was cut | "1,02… KiB" | "12/28/2…0:58 AM" |
| pictures, `kde-size-whole-` | `before-10pt.png`, `after-10pt.png` | `before-14pt.png`, `after-14pt.png`, the window maximised |

The names have the 12 pixels less where they had room to spare. At 14 points, in the window as it comes, the columns ran over its edge before and do so by 12 pixels more.

**Then the cell.** `deep.zip` of M3.AK, Ctrl+F, "level-12":

| Looked at | What is there | Picture, `kde-brings-along-` |
|---|---|---|
| 10 points | `project-root` "+12,356", `source-tree` "+10", `migrations` "+1", `deepest-folder` nothing; all whole | `deep-10pt.png` |
| 14 points, maximised | the same | `deep-14pt.png` |
| 14 points, the window as it comes | **the cell is off the edge.** The names of twelve levels are whole, as 0062 wants, and of "Size" only the beginning is in view. The tool tip on the name says it | `deep-14pt-first-window.png` |
| `project-root` closed, by Left | "+12,356" | `closed.png` |
| a folder of a hundred files, of which ninety-nine are found, closed | "+1" | `one-of-a-hundred.png` |
| the pointer at rest on the cell, and on the name | "1 of 12,357 files" on both | `tool-tip.png` (the cell) |
| one file and an empty folder in `box`, "empty" | "+1", and "0 of 1 file" in the tool tip | `empty-folder.png` |
| English from right to left (`-reverse`) | **"12,356+"**, beside "KiB 11.7" and "AM 11:24" | `right-to-left.png` |
| `he_IL`, `fa_IR` | "+12,356" and "+۱۲٬۳۵۶", the sign to the left | `hebrew.png`, `persian.png` |
| `ar_EG` | the sign is to the right of the number, in a window of either direction: the locale's own mark puts it there (`docs/research/kde-idiom-rules.md`, ""+N" for what is not shown"). The columns are wider there than the window, by little, since its sizes and dates are longer | `arabic.png` |
| an ordinary archive, "bill" | `Flat` "+2", `Travel` "+39", `Norway` "+37", beside sizes | `ordinary.png`, **for the owner** (0074, Deferred 1) |

**In the accessibility tree** nothing changed: the cell under "Size" is called "1 of 12,357 files", and the one with the name has that for a description (`kde-brings-along-a11y.txt`). Orca 51.1 hands the voice, for each row, the name, and then the sentence **twice** (`kde-brings-along-orca.txt`).

**What is rough.** In a column of sizes the numbers stand in one line with them, at the right edge, and have no unit; whether the "+" alone keeps them apart is the owner's to say. A "+1" is small, and easy to pass over. Beside an open folder one may take "+2" for the rows below it that *are* shown.

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| the width of the widest text is its characters and the old six pixels | `names` of the realiser, "every widest text is painted whole…": 657 samples are painted otherwise |
| a column of so many characters gets no room around them | the same, **since a check was added for it**: at first nothing |
| "+" in our source for the locale's sign | `toolkit_against_qt`, "a count that is added has the sign of its locale, and its digits" |
| no accessible name for the cell, or the sentence as the name of every cell | `search` of the realiser, "a folder on the way says how many of its files are not shown…" |
| the cell has the files that are shown, all files, or the sentence; or each column has the count | the same |
| no form for one | `search`, "a folder with one file, of which none is shown, says so" |
| one of the three checks of the plan is not made, or passes over the form for one | `resolve_toy` of the KDE rules, "a folder that is only on the way says how much of it is shown" |

`cargo xtask verify kde` ran whole: 262 pass on Qt 6.12.1 at `9607577f`, and 262 on the floor, Qt 6.11.3, at `dcf19c18`, which adds one check to a test. None differs, none is unchecked. It finds the sentence in the row of `Work` in the tree (`[list-in-folders]`); **that the cell shows "+1" it does not see**, which `search` of the realiser holds. No window that it opens has another size for the wider columns: in each list "Size" and "Modified" begin 12 and 6 pixels further left, beside a captured run without this package (M4.L's, which has changes of its own).

**Not checked:** a Plasma session; a screen reader by ear; a real translation; a reader of Arabic, Hebrew or Persian; more than 9,999,999 files.

## A spelled-out name in the panel, whole (M3.AS; 0075)

The app in `tools/headless-run --desktop kde`, Breeze, Noto Sans, a window as large as at first, and the panel as wide as it is at first: 218 pixels at 10 points and 319 at 14. Every picture is `kde-name-whole-*.png`, at both sizes but for the one of the changed font.

| Looked at | What is there | Picture |
|---|---|---|
| `over<U+202E>txt.exe` **before** | "over....exe" in both rows at 10 points, `over⟨...t.exe` at 14; a date in two lines | `before-{10,14}pt` |
| the same now | `over⟨U+202E⟩txt.exe` in one line below its label, and "1/1/27 8:14 AM" in one line. "Name" has more room too and shows "over�txt.exe". **A longer date, "12/31/26 12:00 PM", still has two,** as in the panel of any other file (0075 amendment 5) | `over-{10,14}pt` |
| no place to break, a sign at the line's end | **the sign is parted:** `…wind⟨U+` / `202E⟩fdp.exe` at 10 points, `⟨U+2` / `02E⟩` at 14 | `parted-{10,14}pt` |
| that panel 60 pixels wider, by a pointer | the sign is whole. The height follows | `parted-wider-{10,14}pt` |
| and 60 narrower than at first | whole as well, by chance. At 10 points the panel scrolls sideways, as it did before this package with 23 pixels more | `parted-narrower-{10,14}pt` |
| 255 Latin letters and one U+200B | 11 lines at both sizes, no scroll bar in the field. At 14 points the panel scrolls | `255-letters-{10,14}pt` |
| 16,383 × "a" and U+200F | twelve lines and a scroll bar; the panel is no wider | `hostile-{10,14}pt` |
| the system's font changed from 10 to 14 points while it is open | the field is higher with its lines, 36 to 52 pixels | `font-changed-10-to-14pt` |
| `a<U+00A0>b<U+202E>c`, Ctrl+A, Ctrl+C | `61 c2 a0 62 e2 9f a8 55 2b 32 30 32 45 e2 9f a9 63` at both sizes, by `wl-paste --no-newline` in the session; plain text only | `copied-{10,14}pt` |
| Shift+Tab from the list, and Tab | the field has the keyboard, with Breeze's frame, and then the list again | `tab-{10,14}pt` |
| Ctrl and the wheel over it, then the wheel | not one pixel changes; then it scrolls | |

**How high the rows are,** in pixels, with `over<U+202E>txt.exe` selected:

| | 10 points, before | now | 14 points, before | now |
|---|---|---|---|---|
| the values' width | 73 | 96 | 121 | 155 |
| "Name", and each of one line | 18 | 18 | 26 | 26 |
| "Windows or DOS program" | 54 | 36 | 78 | 52 |
| "1/1/27 8:14 AM" | 36 | 18 | 52 | 26 |
| "12/31/26 12:00 PM" | 36 | 36 | 52 | 52 |

**In the accessibility tree** (`kde-name-whole-a11y.txt`) the field is `text "Name, spelled out:"`, read-only, focusable, with the text in the Text interface. While one file after another is selected, the list keeps the keyboard, whether the row comes or goes. What Orca 51.1 says is in `kde-name-whole-orca.txt`.

**The time for the worst name:** 0.72 to 1.35 seconds at 10 points in the field alone, 0.79 to 1.71 at 14. So a text of more than 2,048 characters loses its middle first (0075 amendment 1). From the key to the next answer of the app it is 0.42 to 0.77 seconds with that, and was 1.06 to 1.64 before this package, three times each at 10 points.

**What is rough.** In ten lines of letters one has to look for the sign. The panel's height jumps with the lines when one goes through a list.

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| what is copied, or the wheel, is left to Qt; lines end at whole words only; as many lines as there are; the limit reckoned with the spacing of one font; a width of its own | `toolkit_against_qt`, the three tests of a text in lines, each |
| a longer text keeps its middle; the value stands beside its label though the plan says below | `facts` of the realiser, "a long value that may not be cut is whole below its label, as wide as the panel", each |
| the resolver cuts it, or puts it beside | the resolver's tests on the panel, `resolve_toy` |
| the conformance check is not made, or passes over what the part says for all | `resolve_toy`, "another form of a fact that is cut is refused" |
| `setTabChangesFocus(false)` | **nothing, and nothing changes:** tried in the app, Tab goes on from a field in which nobody can write. The call stays, as ruled |

`cargo xtask verify kde` ran whole at `824fa147`: 269 pass on Qt 6.12.1, and 269 on the floor, Qt 6.11.3. None differs, none is unchecked. `[names-spelled-out]` reads the field's text for five names one after another, with its width and, for the long one, that it has more lines, and goes to it with Shift+Tab and away with Tab. **That a cut name would be told from a whole one** is by that text, which the old check read from a tool tip. At first the run differed, in a word that nobody had planned: the field is called "Name, spelled out:" as its label is, which is a case of its own now.

**Not checked:** a Plasma session; a screen reader by ear; a dark colour scheme; touch.

## What a stopped job left in place (M3.AN; 0070)

2027-01-01, Qt 6.12.1 and KDE Frameworks 6.33.0. The archive and the worker that is stopped are as in `gnome.md` under the same title. "In `verify`" is `job-is-cancelled-…`.

| What was done | Where | Seen | Capture `kde-left-in-place-…` |
|---|---|---|---|
| cancelled in Plasma's list, the two files taken away by hand, and "Extract Here" again *before the first has stopped* | in `verify` | when both have ended the page says "2 items were finished before this stopped, and were not removed.", with "Open Folder" and a ×, and nothing else has opened. Closed, it is gone. **It does not say which of the two it means,** and the second one is done | `message.png` |
| cancelled in Plasma's list, with the window closed | in `verify` | no box; the app ends, and the log has "was cancelled. Of what it had finished, 2 (files, links and new folders) are in place" | – |
| somebody else's file is replaced while the job runs, and it is cancelled | by hand | "Some items were finished before this stopped, and were not removed." | `some.png` |
| the disk stands still (`fsfreeze`), and the job is given up on | by hand | the box "Unfinished Files from backup.zip" has both sentences, the finished things first, and the page none. The box has no "Open Folder" | `some-and-unfinished.png` |
| failed | by hand, with the worker that was made for it | "Could Not Extract backup.zip": what is wrong, what to do, and then the sentence | `failed.png` |
| the folder is deleted before the cancel | by hand | the message, and after "Open Folder" KDE's own box: "The file or folder … does not exist." | – |
| the worker is killed while it takes things back | by hand | "stopped unexpectedly", and nothing of the two files (0070 Deferred 1) | – |
| Quit right after the cancel | by hand | the window goes, the job ends, and the log has the line: nobody is told (M8.Both-b) | – |

The message breaks no line at this width, and its buttons are below the text, as with the message about a completed job.

| The breakage | Caught by |
|---|---|
| such an end is told only until the next job begins | `tests/jobs.rs`, "… stays in its page, also if the next extraction has begun before", and four about completed jobs |
| the box has only what is unfinished | "… comes before what it left unfinished, in one box" |
| a box for finished things alone | four of `tests/jobs.rs` |
| the message has no button | two of `tests/jobs.rs` |
| the log's line has other words | `verify`, `job-is-cancelled-without-a-window` |

`cargo xtask verify kde` ran whole with the code of `eba7260`: 274 pass on Qt 6.12.1, and 274 on the floor, Qt 6.11.3. None differs, none is unchecked.

**Not checked:** a Plasma session, and so what its own list says of a cancelled job; a screen reader.

## Arguments by their names (M3.AL; 0065)

2027-01-02. No word that a person sees has changed; what has is what a plan calls the things that are filled in, and who notices when one is not.

**Before and after.** `cargo xtask verify kde` ran whole at `12a363ab`, without the package, and with its two commits on top of that: 274 pass both times on Qt 6.12.1, and 274 both times on the floor, Qt 6.11.3; none differs, none is unchecked. The texts of the 270 accessibility dumps that each run writes were laid side by side, numbers left out. 185 have the same. They differ only in what the machine's pace decides: which file is asked about first, and whether a label of the panel that is *not showing* still has "Still being read", which goes either way. No dump has a name in braces that it did not have before. At `582a3d0f`, the second commit on top of what others had pushed meanwhile, it ran whole again: 274 pass on either Qt, none differs, none is unchecked.

Each picture was opened, and laid beside the one from before:

| Window | What is filled in | Picture, `kde-arguments-` |
|---|---|---|
| a job that failed, in the gallery | "Could Not Lend north shore.csv", "“north shore.csv”: Nobody wants to borrow a shell." | `failed.png` |
| a refusal without a window | "Could Not Extract photos-01.zip" | `refused.png` |
| too little room | "Extracting “backup.zip”", "This takes 7.8 TiB, and “…” has 15.7 GiB free." | `no-room.png` |
| a folder on the way to a find, the pointer at rest on its cell | "+12,356", and "1 of 12,357 files" | `partly-shown.png` |

The last was driven by hand, with the program of before and that of after: the same dump, and the same picture but for the text cursor.

**What is rough,** and was before: a refusal names the archive in its title and twice in its one sentence.

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| the realiser does not put in `{more_files}` | `whatever_is_said_of_a_folder_shown_in_part_is_filled`, and `search` |
| it does not put in `{app}` in the question before quitting | `whatever_the_question_before_quitting_takes_is_filled`, and nothing else |
| the rule's sentence is "Some of {total} files" | `plan --write`: "the sentence about a folder that a search shows in part says “Some of {total} files”: it has no `{files}`, which is how many files of a folder are shown, a number" |
| the walk over the plan leaves out the sentence for a folder of one file | `no_text_of_the_platform_is_left_out`, and `resolve_toy` |
| `verify` takes "1" for `{more_files}`, without its plus | `a_hole_takes_what_it_is_for` in `xtask` |

**Not checked:** a Plasma session; a screen reader by ear; macOS and Windows, which have plans alone.

## What M3 is to be run and looked at for

The clauses of the roadmap, and where each is above. `verify kde` ran whole on 2026-12-27 with Qt 6.12.1: 172 pass, none differs, none is unchecked. After the last change, that of the list's height, it ran whole on the floor, `nix develop .#kde-floor` with Qt 6.11.3: 173 pass, none differs.

| Clause | Where |
|---|---|
| the Properties window and the info panel, by one function | "Facts": `KdeFactRows` in `crates/diogenes-realise-kde/src/facts.rs` makes the rows of both |
| a settings dialog whose values survive a restart | "Settings", with the session's directory used again |
| an archive with files in it that cannot be extracted, showing its notice | "Finding one's way in a list": the notice that comes late, and that of unknown methods |
| Find narrowing the list, and a column header sorting what is left | the first in `verify`; a click on "Size" with "note" in the line, by hand: the four that are found by size, the folder that one is in open and last (`kde-found-and-sorted.png`) |
| folder navigation | "An archive in its folders", and by keys in "Finding one's way in a list" |
| an extraction that left something out, and what it says of it | "The end of a job" |
| the KDE gallery with invented data | "The gallery" |
