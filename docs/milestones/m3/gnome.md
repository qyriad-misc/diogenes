# M3 on GNOME, run and looked at

GTK 4.24.1, libadwaita 1.10.0, sway 1.12, a debug build staged by `cargo xtask verify gnome`, under `tools/headless-run --desktop gnome`. Every picture named here was opened and looked at.
"In `verify`" is done by that command every time, "by hand" was done once. What M2 has is in `../m2/gnome.md` and not repeated.

**A slow job** is a real extraction whose worker is stopped with `SIGSTOP` once it has begun to write (`xtask/src/verify/jobs.py hold`). To the host such a job is at work.

## Jobs that wait, and an archive beside them (M3.L; 0034)

2026-12-26. Which limit an extraction meets depends on what its disk says of itself (`docs/research/device-facts.md`), and that differs between machines: `/tmp` here does not say whether it seeks, and that of a CI runner said on the same day that
it does not. So where one is to wait for another's disk, `verify` runs an example that takes every disk for one that seeks (`apps/archiver/gnome/examples/seeking_gnome.rs`, `JobHostConfig::believe_fast_devices`). Four at work are the staged app in
`/dev/shm`, which says everywhere that it does not seek. What was done by hand was the staged app on this machine's disk.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| an extraction behind another on the same disk | in `verify` | its row has "Waiting for another task on the same disk" under an empty bar, though there is no progress yet | `waits-for-the-disk.png` |
| when the one in front is done | in `verify` | it begins, and asks about a name that is taken now | – |
| an extraction behind four at work | in `verify` | "Waiting for other tasks" | `waits-for-others.png` |
| an archive opened beside those five | in `verify` | its window lists what is in it, while the four are held | `opened-beside.png` |
| eight extractions with a question each, on one disk | by hand | with nobody answering, one more worker about every 30 s: the first after 0 s, the eighth after 213 s, and no ninth in the minute after | – |
| the ninth | by hand | "Waiting for tasks that are paused or need attention", in one line; an archive opened beside them lists at once | `waits-for-those-that-stand-still.png` |
| the first question answered, minutes late | by hand | a second later the next one is asked, with seven others open | – |

Nobody can pause a job on GNOME, so the four beside which an archive opens are at work, and the eight that stand still wait for answers. Paused ones are in `kde.md`, and under both hosts in
`crates/diogenes-job-host/tests/places.rs`.

**Not checked:** the lines in "Operations", the window for jobs without one, which has the same rows; a disk that spins.

## The folder dialogs have the operation's verb (M3.T; 0042)

2026-12-26. "By hand" is the staged app with a copy of `tests/corpus/zip/plain.zip`, driven with `tools/headless/keyboard.py`. The dialog is the desktop portal's.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| Ctrl+E | by hand | titled "Extract All"; its blue button says "Extract"; it begins in the archive's folder | `extract-all-dialog.png` |
| "Extract To…" from the list's menu, with the first row selected | by hand | titled "Extract To"; the same button and folder | `extract-to-dialog.png` |
| Alt+E in that dialog | by hand | it is accepted, and the selected file alone is beside the archive | – |
| "Extract Here" where only the file itself was shared with the app | in `verify` (`refusing_gnome`) | "Only “photos-01.zip” itself was shared with this app, and not the folder it is in. Choose where to extract to." | `no-folder-beside.png` |

`cargo xtask verify gnome`: 97 pass.

## Still one list, and what else is new (M3.C)

2026-12-26, by hand with the staged app. The definition has folders, and the plan shows one at a time. The realiser goes into a folder by a double click and by Return, **and nothing leads out of it or says where one is**: the path bar is M3.G's. This was
tried, and is worse than a list of paths. So on GNOME the archiver has every entry in one list as before (`arrangement_on` in `archiver-core`), and the app says as it starts that the part `location` is not written.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| an archive with folders | in `verify`, by hand | one list of whole paths, as in M2 | `column-on-request.png` |
| a right click on a column's title | by hand | a menu with "Packed Size", "Packed To", "Created", "Encrypted" and "Comment", none of them checked | – |
| "Packed Size" in it | by hand | the column is there, at the end | `column-on-request.png` |
| a file that is no archive | by hand | the page as before; "Extract All" is gone from the header bar, which is what the plan has for it while it is disabled, and Ctrl+E asks for nothing | `refused-nothing-to-extract.png` |

`cargo xtask verify gnome`: 97 pass. New in it is only that it knows the line about the location.

## Whether to go ahead, and folders as they are made (M3.R; 0036 sections 1 to 4)

2026-12-26. `many` is 500 empty files, each below 300 folders of its own that the archive does not list; `claims` says of 2000 files that each is of 4 GB. Both are made by `verify`, in `/dev/shm`. By hand the staged app was on a disk made for it: a tmpfs called `Backup`,
once with `size=4m` and three files of 2 MB, once with `nr_inodes=200` and 300 small files; the app was driven through D-Bus, AT-SPI and `keyboard.py`, and the disk was looked at with `os.statvfs` before and after. The session's locale groups no digits.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| "Extract Here" of `many` | in `verify` | "Make 150000 Folders?", with the numbers and the archive's name; "Cancel", which has the focus, and "Extract Anyway"; beside the archive there is nothing yet, not even a staging folder | `asks-about-folders.png` |
| Escape, and once more "Cancel" | in `verify` | the question goes, the job too, and nothing is there | – |
| "Extract Anyway", and its worker stopped in the middle | in `verify` | the row: "Making folders: 35939 of 150000", with a bar that shows the same; then all 500 files are there | `making-folders.png` |
| "Extract Here" of `claims`, Escape | in `verify` | "Extract Without Enough Space?", 8.6 TB against 16.9 GB; nothing is made | – |
| the same, and then Quit | in `verify` | the window goes, the question stands by itself over "Operations"; "Cancel" there ends the job, and with it the app, with status 0 | `asks-without-a-window.png` |
| three files of 2 MB onto the disk of 4 MB | by hand | "Extracting from “photos.zip” takes 6.0 MB, and “Backup” has 4.2 MB free". Escape: as before to the byte | `asks-about-bytes.png` |
| the same, "Extract Anyway" | by hand | two files fit, then "Problem With “album/…”", "No space left on device"; "Stop" gives everything back | – |
| 300 files onto the disk that takes 198 | by hand | "… makes 301 files and folders, and “Backup” has room for 198 more", with 67 MB free. "Cancel": as before | `asks-about-files.png` |
| the same, "Extract Anyway" | by hand | 0 files free, then "Problem With “album/198.txt”"; "Stop" gives everything back | – |

`cargo xtask verify gnome`: 105 pass, 8 of them new.

**Found:** the window's own close command, while the question lies over it, closes the question and so stops the job, as with a taken name (0028 amendments 17, 23). That is libadwaita's.

**Not checked:** "Make More Than 10,000 Folders?" in the app, since no backend that is shipped reads an archive without an index: tested with a dialog of its own (`whether_to_go_ahead_is_asked_with_the_numbers`), and in the engine.

## A narrow window (M3.D; 0043)

2026-12-27, by hand with the staged app, before and after the change, in a session as wide as the window (`tools/headless-run --size 460x480`). The archive is 24 files called "Quarterly report 0000 for the board.txt" and one `.tar.gz`. Text at 100 %.

| What | Seen | Capture `gnome-…` |
|---|---|---|
| 460 wide, before | names of one letter, "Q… t", beside 87 empty pixels in "Size" and as many after the date | `narrow-460-before.png` |
| 460 wide, after | "Quarterly repo… the board.txt", with every size and date whole, and nothing to scroll sideways | `narrow-460-after.png` |
| 360 wide, before | the same one letter | `narrow-360-before.png` |
| 360 wide, after | "Quarterly… board.txt" and the size whole; the date is cut off by the window's edge after its hour. Nothing else says that there is more to the right | `narrow-360-after.png` |
| 890 wide, after | the name has 660 pixels where it had 490 | – |

It is what 0043 expected of its replica, to the character. `cargo xtask verify gnome` passes. Finding the widest size and date takes 16 ms for a window in a debug build, once, and again when the size of text changes.

**Not checked:** 150 %, a pointer that drags an edge (tests set what GTK sets then), a locale with long dates, the pane beside the list, which is not there yet. 0043 leaves the first and the last to M3.G.

## Finding one's way in a list (M3.G, the first of its slices)

2026-12-27, a debug build. "In `verify`" is `cargo xtask verify gnome` (`gnome_list.rs`), which passes with 118 comparisons. The pointer and the keys are `tools/headless`'s.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| Return on a folder; Alt+Up | in `verify` | the rows of the folder, and the path "papers.zip / Work" in place of the title; out again, onto the folder one was in | `in-a-folder.png` |
| the first button of the path, two folders down | in `verify` | the top, and Return leads back into the folder that is on the way | – |
| a folder, and an archive, with nothing in it | in `verify` | "Folder is Empty", "Archive is Empty"; Alt+Up leads out | `empty-folder.png` |
| Shift+D, R, A in the list | in `verify` | the search bar opens with them, and "DRA" finds the two drafts | `search.png` |
| a letter too many; Escape | in `verify` | "No Results Found", and typing still goes into the entry; the whole list, which has the keyboard | `nothing-found.png` |
| a click on "Name" while it is narrowed | in `verify` | what is left is turned round | – |
| "Modified" put away through its action | in `verify` | it goes and comes back | – |
| a notice that comes while the pointer rests on a row | in `verify` | the same row is under it, to the pixel; the worker was stopped until the rows had been looked at | `late-notice-before.png`, `late-notice-after.png` |
| three files whose own headers have another name | by hand | the notice, and a warning sign on the icon of each | `row-in-doubt.png` |
| two files packed by a method that is not known | by hand | "This app cannot extract some of the files in this archive, …", in two lines at 890 | `notice-not-all.png` |
| 360 wide, three folders down | by hand | the path shows its end, "ano… me"; the button for the search is gone, and Ctrl+F and typing open it; the date is cut as before | `path-360.png` |

**By keys alone:** Return, Alt+Up, Ctrl+F or typing, Return from the entry into the list, Escape.

**Found and mended:** the app ended with a segmentation fault when a filter that had hidden the folder one was in was taken away (`docs/research/gnome.md` §14); a list that nobody had touched went down while its rows arrived, and stood two pixels off its beginning after some sorts;
from two folders down the path led to the top and to the first row; at 360 the path stopped short of its last folder.

**Not checked:** the menu of the header by a pointer; 150 % text; a right-to-left language; the notice in a list that is being dragged over; a filter typed while a million rows arrive.

## Settings (M3.G, the second of its slices)

2026-12-27, a debug build. "In `verify`" is `cargo xtask verify gnome` (`gnome_settings.rs`): four runs of one session, whose directory is reused, so each is a restart. The archive has `nothing/`, `readme.txt` and `Work/` with "draft 2.txt" and "draft 10.txt".

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| Ctrl+comma | in `verify` | "Preferences" with the plan's three rows, each what the plan says it is at first | `settings.png` |
| Space on the first row | in `verify` | the switch is on, and behind the dialog "Work" stands before "readme.txt" at once | – |
| Down, Space, Down, Return | in `verify` | the second row opens and says "10 Before 2" | – |
| `gsettings set` from another process, with the dialog open | in `verify` | the switch turns, and the list | – |
| Escape; Down, Return in the list | in `verify` | the dialog goes, the list has the keyboard, and in "Work" 10 stands before 2 | – |
| quitting with the dialog open | in `verify` | status 0 | – |
| **the app started again** | in `verify` | the list is in the order that was set, and the dialog shows it | – |
| a disk that takes nothing | in `verify` | "Settings Not Saved" over the dialog: "“Group folders first” is on until you close this app. …"; Escape leaves the dialog open and the switch on; the log has it once more at the end | `settings-not-saved.png` |
| no schema; a schema of another version | in `verify` | a banner, every row at its default and insensitive, Escape leads out; the log names the file and where it was looked for | `settings-without-schema.png` |
| dconf with an administrator's default and lock | by hand | their default holds and can be changed; the locked row says "The administrator of this computer has set this" | `settings-locked.png` |
| a number stored in dconf for a yes-or-no | by hand | the administrator's default, and nothing said | – |
| the settings folder gone while the dialog is open | by hand | every row is locked in place, and free again when it is back | – |
| `dconf-service` stopped, a change, Quit | by hand | the window goes on meanwhile; after 25 s the process ends and the log says what was not saved | – |
| "Extract It to Its Folder", and the app started with an archive | by hand | it extracts and shows no window | – |
| two windows | by hand | the dialog goes to the one in which it is asked for again; there is one | – |
| 360 wide | by hand | a sheet from the bottom, all three rows; the value of the third is cut to "Sho…" | `settings-360.png` |

**By keys alone:** Ctrl+comma, the arrow keys, Space, Return, the access keys (Alt+F, O, A), Escape.

**Found and mended:** after Escape the first button of the window had the keyboard and not the list, if the list had been arranged anew behind the dialog; with every row locked, Escape closed nothing; the arrow keys stopped at a locked row.

**Not checked:** a lock that dconf tells of while the app runs; 150 % text; a right-to-left language; inside a Flatpak.

## What is known of an archive (M3.G, the third of its slices)

2026-12-27, a debug build. "In `verify`" is `cargo xtask verify gnome` (`gnome_facts.rs`): two runs of one session, the second of them a restart. The archive is that of the settings.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| Alt+Return | in `verify` | "Properties" over the window: format, the archive's own size and date, what is in it added up, how it is packed; Escape closes it | `properties.png` |
| F9 | in `verify` | a pane at the right with the archive's name and the same; its command has a tick | `pane.png` |
| one file selected; a folder; all | in `verify`; the folder by hand | what is known of that; of the folder what is in it; "3 Items Selected" and what they come to | `pane-several.png` |
| Return with the pane there | in `verify` | into the folder, and the pane tells of the archive again, since nothing is selected | – |
| the app started again | in `verify` | the pane is there; F9 takes it away | – |
| the archive closed under its properties | in `verify` | window and dialog go, and the app ends with status 0 | – |
| 360 and 460 wide | by hand | F9 has the pane slide over the list, and Escape takes it away; nothing of that is remembered. Properties are a sheet from the bottom | `pane-360.png` |
| 682 and 900 wide | by hand | the pane stands beside the list. At 682 names, sizes and dates are whole | `pane-682.png` |
| F9 six times while a million rows arrive | by hand | the list goes on; the pane is as the last press left it | – |
| a million selected, then one | by hand | "1000000 Items Selected" and the sums in the picture that was taken at once; the one selected last is what it shows | – |

**By keys alone:** Alt+Return, F9, Tab into the values, which can be selected and copied, Escape.

**Not checked:** a swipe; an archive that is read anew while its properties are open; 150 % text; a right-to-left language, where the pane is to be at the left.
