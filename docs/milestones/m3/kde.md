# M3 on KDE, run and looked at

Qt 6.12.1, KDE Frameworks 6.33.0, KWin nested in sway, a debug build staged by `cargo xtask verify kde`, under `tools/headless-run --desktop kde`. Every picture named here was opened and looked at.
"In `verify`" is done by that command every time, "by hand" was done once. What M2 has is in `../m2/kde.md` and not repeated.

## Jobs that wait, and an archive beside them (M3.L; 0034)

2026-12-26. `gnome.md` says what a slow job is here and what the disk has to do with it. In `verify` it is `apps/archiver/kde/examples/seeking_kde.rs`, by hand the staged app. `tools/headless/job-view-server.py` stands in for Plasma's list of jobs, and its buttons were pressed over the bus.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| an extraction behind another on the same disk | in `verify` | its row says "Waiting for another task on the same disk" in place of "Extracting", and Plasma is sent the same as `infoMessage` | `waits-for-the-disk.png` |
| cancelling that one | in `verify` | it goes at once, while the one in front of it is held | – |
| another, and the one in front is done | in `verify` | it begins, and Plasma is sent an empty `infoMessage` | – |
| eight paused extractions on one disk | in `verify` | each begins, though the one before it has not ended | – |
| the ninth | in `verify` | "Waiting for tasks that are paused or need attention". The bar keeps as many pixels as the words take | `waits-for-those-that-are-paused.png`, by hand on a higher screen |
| an archive opened beside them | in `verify` | its window lists what is in it | `opened-beside.png` |
| the first is resumed | in `verify` | it runs to its end, and then the ninth begins | – |
| the same as the first line, without Plasma | by hand | the row says it. KDE's own window does not, unless its arrow is pressed: that is where it puts a job's message | `waits-without-plasma.png` |

**Found, and not of this package:** each row makes the window higher. With nine jobs and a screen of 800 pixels the last row is below its edge.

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
