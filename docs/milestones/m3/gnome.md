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
