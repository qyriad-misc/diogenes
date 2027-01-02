# M3 on GNOME, run and looked at

GTK 4.24.1, libadwaita 1.10.0, sway 1.12, a debug build staged by `cargo xtask verify gnome`, under `tools/headless-run --desktop gnome`. Every picture named here was opened and looked at.
"In `verify`" is done by that command every time, "by hand" was done once. What M2 has is in `../m2/gnome.md` and not repeated.

**A slow job** is a real extraction whose worker is stopped with `SIGSTOP` once it has begun to write (`xtask/src/verify/jobs.py hold`). To the host such a job is at work.

**What the app says otherwise since.** A picture and a line here are what was seen on their day, and are not made again when a word changes (0057 section 5). Written on 2026-12-27:
the question about room and about folders has other words, and says which job asks (0051): `asks-about-bytes`, `-files`, `-folders` and `asks-without-a-window` have the old ones, the `doubt-…` pictures those of today. "Extracting “…” Has Failed" is "Failed to Extract “…”", and "… Has Finished" is "Finished Extracting “…”" (0057): `no-folder-beside`, `job-of-two-archives`, `job-row`, `job-row-360`.
"Size" in the pane is "Unpacked Size", and Properties say of which archive they are (0025, amendments 53 and 54): `all-parts`, `pane`, `pane-360`, `pane-682`, `pane-several`, `properties`. In the settings the explanation of a choice has a title over it (0045, amendment 62): `settings`, `settings-360`, `settings-folder-closed-360`; `settings-locked` and `settings-not-saved` are from before a choice had its value under its title.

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

**Found:** the window's own close command, while the question lies over it, closes the question and so stops the job, as with a taken name (0028 amendments 17, 23). That is libadwaita's. Since M3.U it does not: a program closes the window without an answer, and a person closes nothing.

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
| three files whose own headers have another name | by hand | the notice, and a warning sign for each; since M3.V it stands after the name, below | – |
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
| no schema; a schema of another version | in `verify` | a banner with the reason, every row at its default and insensitive, Escape leads out; the log names the file and where it was looked for | `settings-without-schema.png` |
| dconf with an administrator's default and lock | by hand | their default holds and can be changed; the locked row says "The administrator of this computer has set this" | `settings-locked.png` |
| a number stored in dconf for a yes-or-no | by hand | the administrator's default, and nothing said | – |
| the settings folder gone while the dialog is open | by hand; since M3.AA in the tests | every row is grey in place, and free again when it is back. Until M3.AA it said that an administrator had done it | – |
| `dconf-service` stopped, a change, Quit | by hand | the window goes on meanwhile; after 25 s the process ends and the log says what was not saved | – |
| "Extract It to Its Folder", and the app started with an archive | by hand | it extracts and shows no window | – |
| two windows | by hand | the dialog goes to the one in which it is asked for again; there is one | – |
| 360 wide | by hand; again by M3.AA | a sheet from the bottom, all three rows, each choice with its value under its title. Before M3.AA the value of the third was cut to "Sho…" | `settings-360.png` |
| the settings folder replaced by a file while the dialog is open, at 360 | by hand (M3.AA) | every row grey, and "Settings cannot be changed: the folder that they are kept in is not there, or cannot be written to: “…”": a banner has three lines, and cut the end of a path of 80 letters | `settings-folder-closed-360.png` |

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

## The end of a job (M3.G, the fourth of its slices; 0033)

2026-12-27, a debug build. "In `verify`" is `gnome_ends.rs`. No window is active in a session without a keyboard, and only an active one shows a toast, so these runs have one. "By hand" is the staged app with two archives, one of which has two damaged files, `tools/headless/notification-server.py`,
and a stand-in for a file manager that writes down which folder it is given.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| two files of three are damaged | in `verify` | a toast, "2 items were left out", with "Details"; it goes after five seconds, and the row stays | `job-ended.png` |
| the row; Return, Down, Down, Ctrl+C, Escape; then Tab, Return | in `verify` | "Details" opens the report: the sentence, and below it each file, why it is not there and what can be done; one is called `a <b>torn<b> one.bin`, and reads so. What was copied can be pasted. Closed, the row is gone, its button too, and the list has the keyboard | `job-report.png` |
| the same again, and "Skip" for the file that is there now | in `verify` | "2 items were left out. One item that was there already was kept, as you chose.", in the toast and in the row | `job-row.png` |
| all went well | in `verify` | "Extracting “torn.zip” has finished", with "Open Folder"; no row | `job-done.png` |
| what was there was kept, and nothing else | in `verify` | "One item that was there already was kept, as you chose", with "Open Folder"; no row | `job-as-chosen.png` |
| "Open Folder" | by hand | the stand-in is started with the folder of the archive | – |
| a file that nothing here can read is extracted with the rest | in `verify` | "One item was left out", and the other file is there | – |
| the window is closed while the job runs, and there are no notifications | in `verify` | the small window for jobs has the row; its "Details" opens the report as a window of its own; when the row is closed the app ends with status 0 | `job-report-by-itself.png` |
| **a program closes the window while a taken name is asked about** (`win.close` over the bus) | in `verify` | the window goes and the question stays, by itself; "Replace" does so, and the app ends | `question-without-its-window.png` |
| **a person does** (sway's `kill`, twice) | in `verify` since M3.U, below | neither goes | `question-keeps-its-window.png` |
| a job's window is closed while it runs, and another is open | by hand | the toast and the row are in the other, and the report names the archive | – |
| two jobs that were held are let go in the same moment | by hand | two toasts, one after the other | – |
| the worker is killed | by hand | "Extracting “b.zip” Has Failed", why, and a close button; no "Details" and no toast | `job-of-two-archives.png` |
| quitting with a report open, over a window | in `verify` | status 0 | – |
| the same over the small window | in `verify` since M3.AA | the report goes, the row and its window stay until somebody closes them, and then status 0. Before M3.AA the app ended there and then, and nobody had read what was left out (0053) | `told-to-quit-unread.png` |
| an earlier run left something on a disk that is gone, one half a year ago and one yesterday (M3.AA) | in `verify` | "Unfinished Files Left Behind" for each, where, and what becomes of it, in the first window; neither offers a folder; closed, they are gone. If the first window closes, the next has them | `leftover.png` |
| "Open Folder" of a leftover that is there (M3.AA) | by hand, with a disk mounted at the place, so that it cannot be removed | the stand-in is started with the folder around the place | – |
| "Open Folder" for a folder that is gone (M3.AA): the job's, deleted after its end; a leftover's, moved away after the start | in `verify`; both by hand at 360 | "Could not open “…”. It may have been moved, or its disk disconnected", in a toast of the window. At 360 it is cut after the name. Before M3.AA nothing was seen | `folder-gone.png`, `folder-gone-360.png` |
| 360 wide | by hand | the toast, the row and the report, a sheet from the bottom, are whole | `job-row-360.png` |

**Found and mended:** the popover of the jobs did not have the keyboard when it opened after a row had been closed; at 360 pixels it cut off its last line, which is how many were left out; in the report no arrow key did anything; Properties said "Compared 0 of 1 items so far".

**Not checked:** a leftover that the app will try again (on KDE it was made with `chattr +i`: `kde.md`); "One more is not named here", which takes more than 500 of a kind, but in a test; what GNOME Shell makes of the notifications; a toast while a dialog is open, which lies over it and dims it;
a screen reader; 150 % text; a right-to-left language. The small window for jobs is 400 pixels wide by plan, and on a screen of 360 its close button is off the edge.

**Not built:** "Show Items" (0033 Deferred 1), which wants something of the engine and the store.

## A window that is told to close under a question (M3.U; 0049)

2026-12-27, a debug build. A person's request comes from the compositor, and sway's `kill` stands in for Alt+F4 and for the × in the overview. "In `verify`" is `its_question_keeps_its_window` and `its_question_outlives_the_window` in `gnome_ends.rs`.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| a taken name, "Keep Both", a name typed, `kill` twice | in `verify` | archive, question and typed name are there, and the job waits; "Skip"; `kill` once more, and the window goes and the app ends with status 0 | `question-keeps-its-window.png` |
| the same with `win.close` | in `verify` | the window goes, the question stands by itself, and with its answer the job is done | `question-without-its-window.png` |
| a file that cannot be opened, `kill` | by hand | window and question stay | – |
| then Escape, and `kill` | by hand | Escape sets the question aside and the window stays; the first `kill` closes the window, and the question is there again by itself, over "Operations" (0028 item 3) | – |
| Escape on a taken name | in `verify` (`job-asks`) | the job is stopped | – |

**For the owner's session on a real GNOME**, since nothing here can settle them (0049, Deferred 1 to 3):

1. While a taken name is asked about: Alt+F4, and then the × in the overview. Wanted: the question stays, GNOME does not say that the app does not respond, and a bell is noticed. Under sway the bell was asked for and reaches nobody.
2. With IBus, composing in the entry of "Keep Both", Escape. Wanted: the composition goes and the question stays. In the tests a key controller in the entry stands in for the input method.
3. Whether the bell is enough in the overview, where the question is small.

## The mark on a row in doubt (M3.V; 0050)

2026-12-27, a debug build. "In `verify`" is `row-in-doubt` in `gnome_facts.rs`. "By hand" is the staged app with an archive in which three files and a folder have another name in their own headers. All pictures at 100 %, one pixel of the picture for one of the screen.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| one doubtful file of three | in `verify` | the sign 6 pixels after the name and 16 wide; on the accessibility bus the row is described by the sentence, and the name comes before it; the other rows have neither | – |
| 890 wide | by hand | the sign stands right behind the last letter of each doubtful name; `scans` still looks like a folder and `LICENSE` like a file. **The "!" in the triangle can be read**, without looking closely | `row-in-doubt.png` |
| 360 wide | by hand | "a photo…ning.jpg" and "IMG_20… 412.jpg", each with the sign whole; `LICENSE` and `scans` are not cut. The columns stand where they stand without a doubt. The "!" can be read | `row-in-doubt-360.png` |
| 460 wide | by hand | "IMG_20260412.jpg" is whole with its sign, the long name is cut | `row-in-doubt-460.png` |
| dark | by hand | light yellow, and easier to see than in the light style | `row-in-doubt-dark.png` |
| high contrast, light and dark | by hand | the values beside it are darker, the sign has the colour that it always has | `row-in-doubt-high-contrast.png` |
| a selected row | by hand | the sign keeps its colour on the blue, 4.2 to 1, and can be read | – |
| the pointer on a name that is cut | by hand | the whole name | `row-in-doubt-tooltip-of-a-cut-name.png` |
| the pointer on the sign | by hand | the sentence. On a screen of 360 its first letters are off the edge | – |
| text at 150 % | by hand | the least room is measured again. The sign stays 16 pixels large, which is small beside such letters | – |

That no column moves at 360, 460 and 890 pixels, when a doubt comes and when a doubtful row is scrolled to, is a test (`no_column_moves_when_a_doubt_comes_or_a_doubtful_row_is_scrolled_to`), as is each of the others in 0050 section 5.

**For the owner's session on a real GNOME** (0050, "Deferred"):

1. Whether one finds the marks while scrolling through a long list, whose left edge they do not follow. `InPlaceOfTypeIcon` in `row_in_doubt` is the other place, one word in the rule, and is built.
2. With Orca: whether the sentence is said twice, for the row and for the sign. If so the sign gets the role `Presentation`.

**Not checked:** 125 %; a right-to-left language in our app (0050 has it for the replica).

## Whose words a job speaks (M3.W; 0051)

2026-12-27, a debug build of the staged app. "By hand" is as in the section of M3.R, on disks called `Backup`: a tmpfs with `size=4m` and three files of 2 MB, one with `nr_inodes=200` and 300 small files, and the archive with 150,000 folders. Each was asked in a window, then Quit was chosen, and the question stood by itself; Escape ended the job there, and the disk was as before.

**No backend that is shipped reads an archive without an index,** so the fourth doubt cannot come about by itself. For it a small program stood between the app and its worker (`DIOGENES_JOB_WORKER`) and turned the one byte on the wire that says that all folders are counted. What asks, and all after it, is the app's own.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| too few bytes, in a window | by hand | "Not Enough Space"; "Extracting “photos.zip”", an empty line, "This takes 6.0 MB, and “Backup” has 4.2 MB free"; "Extract Anyway" above "Cancel", which has the focus | `doubt-bytes.png` |
| too few files | by hand | "Too Many Files for the Disk"; "This makes 301 files and folders, and “Backup” has room for 198 more" | `doubt-files.png` |
| many folders | by hand, and in `verify` | "Make 150000 Folders?"; "500 items from “many.zip” make 150000 folders that it does not list. …" | `doubt-folders.png` |
| no end in sight | by hand, with that program | "Make More Than 150000 Folders?"; "The first 500 items of “many.zip” alone make more than …". The dialog is wider, and its buttons stand side by side | `doubt-folders-so-far.png` |
| each of the four without a window | by hand; bytes in `verify` too | the same words, over the small window "Operations" | `doubts-without-a-window.png` |
| an archive called `<b>a&b.zip` | by hand | its name as it is, in the title of the window and in the question | – |

**It reads as intended:** the line above the text says which job it is, and "This" is taken for that. The pictures of M3.R above show the words as they were before.

`cargo xtask verify gnome` ran whole at the end of this package: 193 pass, none differs, none is unchecked.

**Not checked:** a screen reader. One that reads only the heading and the buttons says "Not Enough Space, Extract Anyway" (0051, "What the losing side got right").

## What the second reading had mended (M3.AA; 0053 "Now", motion 46, 0045 and 0043)

2026-12-27, GTK 4.24.1, libadwaita 1.10.0, a debug build. What changed in a run that is above already is told there: "The end of a job" (a quit over the small window, "Open Folder", leftovers) and "Settings" (360 wide, the settings folder closed, the banner). What is left:

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| 24 files at 360 wide | by hand | the date is cut as before, and at that edge there is a grey line with a short gradient. It is faint | `date-cut-360.png` |
| the same, scrolled to the end | by hand | the line is at the left edge, and gone from the right | `date-cut-360-scrolled.png` |
| 890 wide | by hand | no line anywhere | `date-whole-890.png` |

**Seen and not mended:** at 360 the popover of the jobs cuts off the last ten pixels of a leftover whose path takes five lines, and scrolls to them; the button in them can be pressed (GTK measures a popover before it is made narrower). **Mended by M3.AB,** below.

**Not checked:** a real GNOME session; a Flatpak, where the settings are in a file and their folder can be closed; the high contrast style and the dark one.

## How a job ended, said first (M3.Z; 0057)

2026-12-27, a build without debug information of the staged app. "By hand" is an archive with two files of 200 and 50 MB; its worker is stopped in the middle, and then let go on, cancelled with the row's button, or killed. The long name is `family-photos-2026-summer-in-portugal-original.zip`, 50 characters. The notifications are what a stand-in for the server was sent (`tools/headless/notification-server.py --persistence`), and no real shell showed one.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| a job that failed, in its row | by hand, long and short name | "Failed to Extract “family-photos-…”" in two lines, below it the reason and what can be done, "×" | `heading-failed.png` |
| the three endings with no window, long name | by hand | titles "Failed to Extract “family-…”", "Finished Extracting “family-…”" and "Cancelled Extracting “family-…”", after "Extracting “family-…”" while it ran. **Of the last two the body is empty,** so the title is all there is | – |
| a finished job in a window | by hand, long name | the toast "Extracting “family-photos-2026-summer-in-portugal-original.zip” has finished", whole at 890 pixels. Not looked at in a narrow window (0057, Deferred 1) | – |
| a refusal over its window, by itself, and of forty | in `verify` | "Failed to Extract “…”" and "Failed to Extract" | `refused-heading.png` |
| Properties, over a list (a word mend of the same day) | in `verify` | "Properties", and under it "papers.zip" | `properties-of-which.png` |

## A share that is not 0 % or 100 % (M3.X; 0055)

2026-12-27, the staged app, by hand. The motion's three files: 288 MiB that take 1.3 MiB. The other archive has a file for each case; `locked.bin` is stored and encrypted, and so 12 bytes larger than its file.

| What | Seen | Capture `gnome-…` |
|---|---|---|
| the motion's files: the column, the pane, Properties | "0.5%" in all three | `share-in-properties.png` |
| 0.45 %, nothing at all, exactly the whole, 100.001 %, 0.097 %, 99.64 %, 32 % | "0.4%", an empty cell, "100%", ">100%", "0.1%", "99.6%", "32%"; whichever is selected, the pane says the same. No text is cut, and the title of the column is wider than all of them | `shares.png` |
| an archive with that encrypted file alone | ">100%" in the column, the pane and Properties | – |
| one that claims 4.3 GB for 2 bytes | "<0.1%" in Properties | – |

Both pictures, and `told-to-quit-unread.png` above, were taken again on the evening of that day (M3.AB), for the words that had changed since the afternoon: the pane says "Unpacked Size", and Properties say of which archive.

What Orca makes of the signs is in `docs/research/shares-that-round.md`.

`cargo xtask verify gnome` ran whole at the end of both packages, of the word mends that went with them and of M3.Y: 207 pass, none differs. Four were not checked, GNOME's own file dialogs: the check looked for them in the plan under a name that they no longer had. With that mended those four pass.

## Sorting and columns by keys, and what is kept (M3.Y; 0056)

2026-12-27, windows of 890 × 550 and 360 × 550. In `verify` it is the runs `columns-by-keys`, `columns-found-again` and `columns-as-planned-again`, three starts of the app over one set of settings.

| What | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| F10, T, and a letter | in `verify` | the list is sorted by that column, in the direction that is in force; by the same column again nothing happens. A and D turn the order round | `columns-sort.png` |
| F10, V | in `verify` | "Visible Columns": a row for each column but the first, those that are not there too, each with a switch and two buttons that move it. The first cannot go up, nor the last down | `columns-chosen.png` |
| Tab, Return and Space in it | in `verify` | "Size" goes one down and away, "Type" comes, and the list behind has them at once. It was sorted by size and is sorted by name again; since M3.AJ it stays sorted by size, below | the same |
| both at 360 | by hand | the menu has eleven items and fits; the dialog comes from below and fills the window; "Reset Columns" is in sight without scrolling | `columns-360.png` |
| the app is closed, sorted by name backwards, and started again | in `verify` | the columns and their order are as they were left. The sort is as an archive begins | – |
| Shift+Tab, Return in the dialog: "Reset Columns" | in `verify` | the plan's columns; at the next start too, and the key is no longer in the settings | – |

**What still needs a pointer:** how wide a column is. A width ends with its window.

**Seen, and not ours to mend:** the items of a menu have no name for a screen reader (`docs/research/plan-against-accessibility.md`, 1).

`cargo xtask verify gnome` ran whole at `6ae070a`: 211 pass, none differs, none is unchecked.

**Not checked:** a screen reader; a session with GNOME Shell; a font of another size in the dialog.

## What the short second reading had mended (M3.AB)

2026-12-27, a debug build without debug information, by hand with the staged app. The locks are in a file of the system's folder for GLib's file backend.

| What | Seen | Capture `gnome-…` |
|---|---|---|
| a leftover on a path of five lines, at 360 | all of the row, "Open Folder" included; before, 18 pixels of it were cut off | `leftover-360.png` |
| the settings at 890, and at 360 | the explanation of the third setting under a title, which is the setting's name | `settings-titled.png` |
| two settings locked, at 360 | "Order of Names", under it "2 Before 10" and under that "The administrator of this computer has set this", whole; of the third the sentence is over the row and its value in it | `settings-locked-360.png` |

## A job that failed (M3.AG; 0058)

2026-12-31, `tools/headless-run --desktop gnome`, driven with `tools/headless/keyboard.py`. The archive is deleted while it is open, and then "Extract Here". "In `verify`" is `job-fails` and `job-fails-behind-another-window`.

| What was done | Where | Seen | Capture |
|---|---|---|---|
| "sma" in the search, and the job fails | in `verify` | "Failed to Extract “backup.zip”", the reason and what to do, and "Close", over the list that the search had left. "l", Space and Return leave it there. Escape closes it, and "ll" makes "small" of the search. The row behind "•••" has the same words still | `gnome-job-failed.png` |
| the same at 360 | in `verify` | all of it is within the window: the heading in two lines, the text in six | `gnome-job-failed-360.png` |
| the same while another window is in front | in `verify` | the archive's window has the alert when one comes back to it. The notification server was sent one notification with the same words, and its withdrawal once the alert was closed | `gnome-job-failed-come-back-to.png` |
| four fail behind "About Diogenes", the first two for one reason | by hand | nothing changes until the dialog is closed. Then one alert, "Failed to Extract", has three texts, each with the archive's name before it. It is as high as the window lets it be and scrolls; the last line that is in sight is cut through, which says so | `gnome-jobs-failed-together.png` |
| a name with `<b>`, `&`, U+202E and 160 letters without a space, at 360 | by hand | nothing is markup, the mark that would turn the text round is U+FFFD, and the name breaks within the alert | `gnome-job-failed-odd-name-360.png` |
| Quit while the alert is there, and while an end waits behind a dialog | by hand | the app ends at once, with status 0 | – |

## What a search shows (M3.AF; 0061)

2026-12-31, `tools/headless-run --desktop gnome`, by hand with `tools/headless/keyboard.py`, but for what is "in `verify`" (`list-in-folders`, `whole-plan-of-an-archive`). The archive has `readme.txt`, `docs/a.txt`, `docs/deep/b.txt` and `other/c.txt`; the large one has 100,000 files in 2000 folders.

| What was done | Seen | Capture |
|---|---|---|
| "txt" in `docs`, 900 wide | "In “docs”" over `a.txt` and `b.txt`, "Elsewhere in “motion.zip”" over `c.txt` and `readme.txt`; under each name where it is | `gnome-search-900.png` |
| the same at 360 | the same, in one list. The date is cut and scrolled to, as without a search | `gnome-search-360.png` |
| the same at 360, in an archive with a long name | the second heading begins with "Elsewhere in “Holiday phot…" and goes on beyond the edge; the place of `readme.txt` is the end of the name | `gnome-search-long-name-360.png` |
| "read" in `docs` | the first line is "Elsewhere in “motion.zip”", and then `readme.txt` | `gnome-search-nothing-near-360.png` |
| "b.txt", "docs" and "docs/" in `docs`, and at the top | `b.txt`; the folder `docs` alone, which from inside is elsewhere; `a.txt` and `deep` | – |
| the menu of a find | "Open Item Location", with Ctrl+Alt+O, under "Open". It leads to the folder, the file is selected there and the search is closed. With several selected, or without a search, it is not there (in `verify`) | `gnome-search-menu-360.png` |
| "note 00004" three folders down in the large archive, 900 and 360 wide | at 360 a place is cut at its start: "…ect/part 000/section 0/" | `gnome-search-of-100000-900.png`, `gnome-search-of-100000-360.png` |
| Return on a folder that was found, the last button of the path, Alt+Up | out of the search and there, the bar closed | in `verify` |

**On the disk,** each with "Select All" and "Extract Here", from the top of the archive:

| Typed | GNOME | KDE, the same day |
|---|---|---|
| "b.txt" | `docs/deep/b.txt` | the same. Since M3.AK, 2027-01-01: `docs/a.txt` too, as in Ark (`kde.md`, "A folder on the way to a find") |
| "docs" | `docs/a.txt`, `docs/deep/b.txt` | the same |
| "txt" | all four | the same |

**Rough, and left:** a heading begins 4 pixels to the left of the titles of the columns, which is how the theme has it. That Ctrl+Alt+O did nothing after Return in the entry, because the first find was not selected, is mended (M3.AQ).

## An order whose column is put away (M3.AJ; 0063)

2027-01-01, `tools/headless-run --desktop gnome`, 890 × 550, by keys with `tools/headless/keyboard.py`, and by clicks where it says so. An archive of five files whose orders by name and by size differ.

| What was done | Seen | Capture |
|---|---|---|
| F10, T, S, and F10, T, D: by size, the largest first | the order, and one arrow, on "Size". Before this package "Name" kept its own beside it | `gnome-sort-put-away-by-command.png` |
| F10, V, and "Size" switched off | the order stays. "Name" and "Modified" are there, and no title has an arrow | `gnome-sort-put-away-list.png` |
| F10, T | Name, **Size (marked)**, Modified; Ascending, **Descending (marked)** | `gnome-sort-put-away-menu.png` |
| "Size" switched on again | it is in its place, with its arrow, and the order is what it was | – |
| with "Size" away, a click on "Name" | by name, the arrow on "Name", and "Size" is gone from the menu | `gnome-sort-put-away-another.png` |
| "Packed Size" asked for, sorted by, and then "Reset Columns" | the plan's columns, still by the packed size, which the menu has and marks | – |

In `verify` it is in the run `columns-by-keys`: the order after the dialog, and what the menu has and marks with the column away, turned round, and by another column.

**For a screen reader** no title says that the list is sorted by it, whether its column is there or not: the arrow is a part without a name. The menu's items are `checked` and have no name, as before (`docs/research/gnome.md`, section 27).

**Rough, and left:** with the column away nothing in the window says by what the list is sorted until the menu is opened. That is the price that 0063 names, and the first thing to look at if it goes badly.

`cargo xtask verify gnome` ran whole at `fb3d641c`: 256 pass, none differs, none is unchecked.


## The first find is selected (M3.AQ; 0073)

2027-01-01, `tools/headless-run --desktop gnome`, by keys with `tools/headless/keyboard.py`, and by clicks where it says so.

| What was done | Seen | Capture |
|---|---|---|
| in `Work`, "board" typed, with finds there and elsewhere | the first row is selected, under its heading, and the keyboard stays in the entry | `gnome-first-find-900.png`, `gnome-first-find-360.png` |
| then Down | the same row, and the entry has lost its ring and its cursor. The row has no ring, so what it looks like is the same | `gnome-first-find-taken-900.png`, `gnome-first-find-taken-360.png` |
| Ctrl+F, "b.txt", Ctrl+Alt+O and nothing else | the folder `docs/deep`, `b.txt` selected in it, and the search closed | – |
| an archive with the folders `data` and `docs`: "d", and when `data` was selected "ocs" and Return in one go, without a pause between the keys | in `docs`, three times of three. With the wait taken out on purpose, in `data`, three times of three | – |
| "docs" and Return in one go, in a list whose search had never been opened | in `docs`, three times of three. Before, Return was lost | – |
| Return on a file | the keyboard is in the list, on the file: the next Down selects the one after it | – |
| an archive of 400,000 files listed a piece at a time, "note" typed in `docs`, the keyboard in the entry | three batches brought earlier rows. Each time the first row under "In “docs”" was the one selected, and the heading in view | – |
| then Return, two more batches, Down | the row stayed selected and had the keyboard, and Down went to the one after it. Before, a large batch took the keyboard to another row | – |
| Shift+click on the third of six finds, and Ctrl+click | the first three; the first and the third | – |
| a click on the third, and then another text | that one; and then the first of the new text | – |
| two selected by Ctrl+click, then a click on "Name" | the same two, in the other order | – |

In `verify` it is "the first find is selected", in the run `list-in-folders`: the first row, Down, Shift+Down, and Return and Ctrl+Alt+O in one go with a text of which the letter before it had found something else.

**In the accessibility tree** the rows and the entry are as before, and the first row has the state `selected`. When another letter leaves the first row as it is, nothing in the tree changes: between "do", "doc" and "docs" the dumps are the same to the letter; the text of the entry is not in them. What Orca says was not heard.

**Rough, and left:** nothing on the row tells a find that the search selected from one that somebody did, or says that the keyboard has come to it, and nothing says that Return waits. Only with very many entries could somebody notice: at 10⁶ the finds of the first letter take 0.3 s, and of the next 0.1 (`docs/research/gnome.md`, section 28).

`cargo xtask verify gnome` ran whole at `0410c9bd`: 257 pass, none differs, none is unchecked; `verify kde`, on the newest and on the oldest Qt, 258 each.

## A name in which something is hidden (M3.AO; 0071)

An archive with the 19 names of `docs/research/names-that-cannot-be-seen.md` and `report.pdf ` with a blank at its end. The list shows each as it did. What is hidden is in the pane, in the tooltip of the row's name, and in what a screen reader is told.

| Looked at | What is there | Picture |
|---|---|---|
| the list | nothing is spelled out. Two rows have an icon and no name, and "report.pdf", "mark", "first" and "softhyphen" look like names in which nothing is | `gnome-name-spelled-list.png` |
| the pane | "Name, Spelled Out" below "Name": `␣␣␣`, with an empty "Name" above it; `report.pdf␣`; `⟨U+FEFF⟩first`; `over⟨U+202E⟩txt.exe`. There is no such row for "café" | `gnome-name-spelled-pane-{blanks,report,feff,202e}.png` |
| a pointer at rest on the row, in the empty part of the cell beside the name too | the same in the tooltip | `gnome-name-spelled-tip-{blanks,report,feff,202e}.png` |
| 360 pixels wide | the same, and the pane is over the list | `gnome-name-spelled-pane-360.png`, `gnome-name-spelled-tip-blanks-360.png`, `gnome-name-spelled-tip-202e-360.png` |
| several beside ordinary ones | **what the list tells:** a row without a name, a "�" in "over�txt.exe", and that the icon of one "invoice.pdf" is not that of the other. **What it does not:** that two rows called "report.pdf" and two called "zerowidth.txt" have different names, and why | `gnome-name-spelled-beside-others.png` |
| a name of 65,532 bytes in which every second character is hidden | the tooltip has both ends of it. Before, the app ended there, and for 65,000 × "a" too (0071, amendment 3) | `gnome-name-spelled-tip-hostile.png` |
| the signs, six times as large | `␣` and `⟨⟩` are themselves | `gnome-name-spelled-signs-enlarged.png` |
| `invoice<U+FDD0>final.pdf`, looked at on 2027-01-01 after 0071 amendment 9 | "invoice�final.pdf" in the list and in "Name", and `invoice⟨U+FDD0⟩final.pdf` below it, in two lines, broken after the number | `gnome-name-spelled-noncharacter.png` |

**In the accessibility tree,** all of it in `gnome-name-spelled-a11y.txt`:

```
table row "3 spaces"
table row "report.pdf " desc='Spelled out: report.pdf, 1 space'
table row "report.pdf " desc='This item is described in two different ways. Spelled out: report.pdf, 1 space'
```

The last is in doubt too. In a search the place is before both. Orca says it so (`gnome-name-spelled-orca.txt`).

**What is rough.** In the list, rows with a letter from another font are 1 to 7 pixels higher, as before. The tooltip of the hostile name is higher than the screen. With the pane open, selecting a name of 65,000 characters holds the app for five seconds, with and without something hidden.

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| for each mark the rest of the name is searched for a right-to-left letter | the store's `spelling_a_long_name`, "linear" |
| a blank at the end counts as one between words; `␣` of the name's own is not given by number; Khmer's U+200B is hidden | the table of 0071 in `spelled.rs`, each; the second also the test that decodes |
| the fact is never there | the archiver core's `facts` |
| the doubt after the spelled form; the place last; three blanks are called three blanks; no spelled form in the tooltip | `collection::spelled` of the realiser, each |
| the tooltip is the label's again | `row_in_doubt`, over GTK: the cell of three blanks has none |
| a tooltip's label breaks lines at words alone; has as many as it takes; gets the whole text | `tooltip` of the realiser, each |

`cargo xtask verify gnome` ran whole at `334e5b7a`: 261 pass, none differs, none is unchecked. `[names-spelled-out]` looks at the rows as a screen reader gets them, and at the pane.

**Not checked:** a GNOME Shell session; a screen reader by ear; the tooltip with a finger, which has none.

## What a stopped job left in place (M3.AN; 0070)

2027-01-01, `tools/headless-run --desktop gnome`. A zip has two files of 1 MB and a large one. The worker is stopped when the two are in place (`jobs.py hold-with`), the job is cancelled, and the worker goes on. "In `verify`" is `job-is-cancelled-…`, which counts what is in the folder and compares that with what is said.

| What was done | Where | Seen | Capture `gnome-left-in-place-…` |
|---|---|---|---|
| cancelled | in `verify` | a toast: "2 items were finished before this stopped, and were not removed", with "Open Folder". It goes by itself; the row behind "•••" has the same under "Cancelled Extracting “backup.zip”", and stays until its × is pressed | `toast.png`, `row.png` |
| the same at 360 | in `verify` | **the toast is cut after "2 items were fini…".** The row has the whole sentence, in two lines. The row is closed, and the toast goes with it | `toast-360.png`, `row-360.png` |
| no window in front | in `verify` | the notification server is sent one with that sentence as its body, and the row is there | – |
| no window at all, and no notifications | in `verify` | the small window for jobs comes up with the row. The folder was moved, so "Open Folder" says "Could not open “a folder <b>that h…". **For five seconds that toast lies over the button and the lower line of the row** | `folder-moved.png` |
| somebody else writes `mid.bin` into the folder while the job runs, it asks, "Replace", and it is cancelled | by hand | "Some items were finished before this stopped, and were not removed": whose file it replaced nobody can know | `some.png`, `some-360.png`, `some-row-360.png` |
| the disk stands still (`fsfreeze`), and the job is given up on | by hand | some seconds later the alert of 0058: "Some items were finished …", and then the unfinished files, by their whole paths. The row has both too, and "Open Folder", which is not in the alert | `some-and-unfinished.png`, `some-and-unfinished-row-360.png` |
| failed | by hand | the alert: what is wrong, what to do, and then "2 items were finished before this stopped, and were not removed." The row has the same and no "Open Folder" | `failed.png`, `failed-360.png`, `failed-row-360.png` |
| the worker is killed while it takes things back | by hand | "The part of the app that does this stopped unexpectedly (signal 9)". **The two files that are there are not mentioned** (0070 Deferred 1) | – |
| the folder is deleted before the cancel | by hand | "2 items were finished …", although they are gone: it says what the job did. "Open Folder" says that it could not be opened | – |
| Quit right after the cancel | by hand | the window goes, the job ends, and the small window for jobs has the row: the app waits until it is closed | – |
| Cancel twice | by hand | the button is off after the first, and one end is told | – |
| Orca 51.1, without a voice | by hand | "A toast appeared: 2 items were finished before this stopped, and were not removed, has a button: Open Folder" | `orca.txt` |

**For the failed job the worker was made for the purpose.** With a ZIP the app asks about a full disk, a damaged file, a folder that has gone and an archive that was changed, each for its entry, and no way was found to have a whole job fail after it had finished something. So for these three pictures alone "this entry is damaged" was made to end the job.

**Does it say what to do?** Of a cancelled job "Open Folder" is the way there. At 360 the toast alone does not say what happened. Of a failed job the sentence has no button and no folder's name, so somebody has to remember where it went.

| The breakage | Caught by |
|---|---|
| in the engine: twelve, such as a file of the job's own counted again, a newer one counted for sure, a `StagedRoot` that counts its files, a test that says "may be" | the engine's `extract::tests::in_place` and `taken_back`, each |
| a cancelled job's finished things are as loud as nothing | the store's `how_loud_every_end_is` |
| the row has no "Open Folder" | `verify`: the row, at both widths, after the notification and in the small window |
| the toast has none | `verify`: the toast at both widths |
| the toast stays when the row is closed | `verify`, "its toast when the row is closed". **At first not:** the run looked six seconds after the end, when a toast has gone by itself. It looks within four now, and says "not checked" if it takes longer |
| a job without a destination, or one that failed, has the button | the realiser's `a_row_offers_the_folder_of_a_cancelled_job_that_may_have_left_something_there`, which was written because no other test saw it |

`cargo xtask verify gnome` ran whole with the code of `eba7260`: 277 pass, none differs, none is unchecked.

**Not checked:** a GNOME Shell session, so how long its notification stays and what it cuts; a screen reader by ear.

## Arguments by their names (M3.AL; 0065)

2027-01-02. No word that a person sees has changed; what has is what a plan calls the things that are filled in, and who notices when one is not.

**Before and after.** `cargo xtask verify gnome` ran whole at `12a363ab`, without the package, and with its two commits on top of that: 277 pass both times, none differs, none is unchecked. The texts of the 303 accessibility dumps that each run writes were laid side by side, numbers left out. 286 have the same. They differ only in what the machine's pace decides: which of six files is asked about first, whether an amount of bytes had come yet, and the name of a temporary folder. No dump has a name in braces that it did not have before. At `582a3d0f`, the second commit on top of what others had pushed meanwhile, it ran whole again: 277 pass, none differs, none is unchecked.

Each picture was opened, and laid beside the one from before:

| Window | What is filled in | Picture, `gnome-arguments-` |
|---|---|---|
| a job that failed, 360 pixels wide | "Failed to Extract “backup.zip”" | `failed.png` |
| a refusal without a window | "Failed to Extract “photos-01.zip”" | `refused.png` |
| a name that is taken | "Replace “one.bin”?", "Extracting “backup.zip”", the folder, two sizes and two dates | `name-taken.png` |
| a search from within a folder | "Elsewhere in “photos-and-papers.zip”" | `search.png` |

The search was driven by hand, with the program of before and that of after: the same dump, and the same picture but for the ring around the search field and its cursor.

**What is rough,** and was before: at 360 pixels the title over the alert is "b… ip".

**Broken on purpose,** each by itself, and what went red:

| The breakage | Caught by |
|---|---|
| the realiser does not put in `{act}` where a refusal is about several things | `whatever_the_words_of_a_refusal_take_is_filled`, and five older tests |
| it does not put in `{destination}` in a question | `whatever_the_words_of_a_question_take_is_filled`, and three older tests |
| the slot of the question about a taken name also lets `{document}` stand there, which nobody fills | `whatever_the_words_of_a_question_take_is_filled`, and nothing else |
| `{workedon}` in the rule for the title of a job that failed | `plan --write`: "the title of a job that failed says “Failed to {act} “{workedon}””: `{workedon}` is no argument: a person would see the braces; it has no `{worked_on}`, which is the name of what an operation works on, or was to; it may have `{worked_on}`, `{act}`, `{activity}`", and the files where it may be mended |

**Not checked:** a GNOME Shell session; a screen reader by ear.

## What M3 is to be run and looked at for

The clauses of the roadmap, and where each is above. `cargo xtask verify gnome` ran whole on 2026-12-27: 162 pass, none differs, none is unchecked.
Besides, one session went by keys alone through the notice, a folder, a search in it, the pane, Properties, Preferences and an extraction, on an archive with a folder and three files that nothing here can read; and another from the list with Tab to the jobs, their report and back. `gnome-all-parts.png` has the notice, what was found, the pane and what an extraction said, in one window.

| Clause | Where |
|---|---|
| the Properties window and the info panel, by one function | "What is known of an archive": `GnomeFactRows` in `crates/diogenes-realise-gnome/src/facts.rs` makes the rows of both |
| a settings dialog whose values survive a restart | "Settings", with the session's directory used again |
| an archive with files in it that cannot be extracted, showing its notice | in `verify` since the fourth slice (`job-leaves-out-what-it-cannot-read`); before that by hand, "Finding one's way in a list", `notice-not-all.png` |
| Find narrowing the list, and a column header sorting what is left | "Finding one's way in a list". The header takes a click: Tab goes round the window and past it, and since M3.Y the primary menu does the same by keys |
| folder navigation | the same, by keys and through the path |
| an extraction that left something out, and what it says of it | "The end of a job" |
| `cargo xtask verify` compares each dump with its plan | it does so for the header bar, the menu, the actions, the page without an archive, the list and its columns, the settings, the facts, and jobs. What it does not see it lists at its end |
| the schema is absent, or of another version (the package's own) | "Settings" |
| the KDE gallery with invented data | is KDE's |
