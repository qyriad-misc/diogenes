# M2 on GNOME, run and looked at

Roadmap package M2.L, 2026-12-26; what is asked and how it is left, anew after decision 0028 on the same day. GTK 4.24.1, libadwaita 1.10.0, sway 1.12, a debug build staged by `cargo xtask verify gnome`, under
`tools/headless-run --desktop gnome`. Every picture named here was opened and looked at. "In `verify`" is done by that command every time,
"by hand" was done once, with `tools/headless/pointer.py`, a virtual keyboard, and the actions over the bus.

**A slow job** is a real extraction whose worker process is stopped with `SIGSTOP` once it has begun to write, and let go on later
(`xtask/src/verify/jobs.py hold`). The app does not know the difference, and the picture can take its time. **A file that fails**, and then does not, is one that a worker may not open:
its limit of open files is lowered while it is stopped, and raised later (`jobs.py starve`, `feed`).

**Not checked:** GNOME Shell, and so what a notification looks like; Mutter; a Flatpak; a screen reader; the question for a password in the
running app, since no backend asks for one yet (its dialog is in the unit tests); a logout.

## The roadmap's script, clause by clause

| Clause | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| Select All, then Extract Here: progress where the plan puts it | in `verify`; Select All by the list's own action, as there is none in `org.gtk.Actions` | the button with three dots appears; its popover has the row, a bar and Cancel | `job-in-its-window.png` |
| the files are on disk; no `.diogenes-staging-*` remains | in `verify` | both files, with their sizes; nothing else | — |
| extracting again shows the conflict | in `verify` | the question, with both files | `question-name-taken.png`, `-a11y.txt` |
| killing `diogenes-job` leaves the app running, and it says so | by hand | the app stays; the row says that it failed, why, and what to do | `worker-killed.png` |

## The last window closed during a job

| Notifications | How it closed | Seen | The app ended |
|---|---|---|---|
| no server | Close | "Operations", without a close button: `job-without-notifications.png`, `-a11y.txt` | after the job, status 0 |
| a server without `persistence` | **Quit** | the same window: `job-fleeting-notifications.png`; and what the server was sent: `job-fleeting-notifications.jsonl` | after the job, status 0 |
| a server with `persistence` | Close | no window (`job-lasting-notifications.png` is the empty screen); "Extracting “backup.zip”" with "Show Details" was sent (`.jsonl`). That button opened an empty window with the popover open: `job-show-details.png`. Then Quit | after the job, status 0 |
| none, and the job is a listing that never answers (a pipe for an archive) | Close | — | at once |

Also by hand:

- Quit with two windows and a job: both go, the job finishes, then the process ends.
- A job whose window has closed is in the popover of the other window: `job-of-a-closed-window.png`.
- The worker killed without a window: "Operations" stays with the failure and gets a close button, `failed-without-a-window.png`. Entries left out: `left-out-without-a-window.png`.
  Closing it ends the process. With New Window instead, the failure moves to that window's popover.
- Cancel in "Operations": `cancelling.png`; then nothing is left on the disk and the process ends.
- `org.freedesktop.portal.Inhibit` got flags 5 (logout, suspend) and the reason "Extracting “backup.zip”", and its request was closed when the job ended. No session manager was there to act on it.

## Each answer to "Replace “…”?", and what was on the disk after it

The dialog: `question-name-taken.png`, `-a11y.txt`. "Keep Both" was a button until 0028; now it opens, and "Replace" is "Keep Both" meanwhile, and not red.

| Answer | Run | On the disk |
|---|---|---|
| Skip | in `verify` | the old file |
| Escape within the first second (pressed some 600 ms after the answer before, with a new dialog there) | in `verify` | nothing changes, and it is still asked |
| Escape later | in `verify` | the job stops, as with "Cancel"; what was done stays, and nothing unfinished is left |
| Replace | in `verify` | the new file |
| Keep Both, without a name | in `verify` | the old file, and `four (2).bin` with the new contents |
| Keep Both, "a/b" | in `verify` | nothing; it is asked again, with the reason and what was typed (`question-name-refused.png`) |
| then "typed.txt" in its place (`question-keep-both.png`, with "mine.txt") | in `verify` | the old file, and `typed.txt` with the new contents |
| Keep Both, with a name that is taken too | by hand | nothing; it is asked about that name, and "Replace" then replaces that file and not the first |
| Keep Both with "Apply to everything" | by hand, by its access keys alone | five old and five `(2)` |
| Replace with "Apply to everything" | by hand, before 0028 | all four new, and nothing more was asked (`replaced-all.png`) |
| Return, with nothing touched | by hand | as Skip, which has the focus |
| Quit while it asks | by hand | nothing changes; the question is a window of its own (`question-without-a-window.png`), and is answered there |
| the close button of the window that asks | by hand | as Escape: libadwaita closes the dialog and not the window, so the job stops |

## An entry that failed, and Escape

| | Run | Seen |
|---|---|---|
| Escape on "Problem With “…”" | in `verify` | the dialog goes and no other comes, though many more files fail; the job's row says "Waiting for an answer" and has "Answer…" (`question-left.png`) |
| "Answer…" | in `verify` | the same question again |
| "Try Again" for all, with the trouble over | in `verify` | every file |
| Escape, and then the window closes | by hand | the question comes back as a window of its own |
| Escape there | by hand | "Operations" stays, with "Answer…" (`question-left-without-a-window.png`), which brings it back |
| "Stop" | by hand | the job ends; the files that were done stay (Extract Here) |

For want of space on a full `tmpfs`, before 0028: `question-entry-failed.png`. "Skip" asks about the next.

## An archive that contradicts itself, or is called damaged (0031)

`cargo xtask verify gnome` does this every time for `two-ends`, `two-ends-last-piled-up`, `two-ends-both-piled-up` and a last one; by hand its same steps were run on 2026-12-26 for the
other five disputed archives of the corpus. In all seven that have a reading that opens, "Open Anyway" ended in the files of the preferred one.

| Archive | Seen | Capture `gnome-…` |
|---|---|---|
| two descriptions, of which the preferred one is a trick and the other sound (`two-ends-last-piled-up`) | "Could Not Open Archive", with "Open Anyway"; until 0031 that ended in "This archive is damaged" | `disputed-with-one-sound-reading.png` |
| then a click on "Open Anyway", by `tools/headless/pointer.py` | the three files of the sound one, under "This archive describes its contents in more than one way. …" | `disputed-opened-anyway.png` |
| two descriptions, both that trick (`two-ends-both-piled-up`) | the same page without "Open Anyway", and its text does not speak of it | `disputed-with-no-way-past.png` |
| one that a backend had called damaged and another opened | the files, under "This archive appears to be damaged. …" | `opened-though-damaged.png` |

No two backends of today do the last, so there the app's jobs run in a worker for tests (`crates/diogenes-job-host/tests/scripted/`), which lists `plain.zip` and says that another had
called it damaged. What a real one makes of a real malformed zip is M6.B's to see.

## Something that is refused (0030)

2026-12-26, later. **No gesture that a person can make in the shipped app is refused today** (0030 amendment 12), so the app is an example that puts the same parts together and changes one thing that it is given: `refusing_gnome`, with
`apps/archiver/gnome/examples/refusing_gnome/arranged.rs`. The operations, their words, the plan and the realiser are the shipped ones. All of it is in `verify`.

| How it is refused | Seen | How it went | Capture `gnome-…` |
|---|---|---|---|
| the archive alone was shared with the app; Select All, Extract Here | "Extracting “photos-01.zip” Has Failed" in its window, and why | Escape; asked again, "Close"; each time the window is there as before | `refused-over-its-window.png`, `-a11y.txt` |
| an archive inside the open one is dropped on its window | "Opening Has Failed" in its window: that one has no name that may be shown | Return | `refused-from-a-drop.png` |
| one file from outside, and no window | the same as a window of its own, and no other | "Close"; only then the process ended, with status 0 | `refused-by-itself.png` |
| forty files from outside | "Extracting Has Failed", three of them, "And 37 more." | Escape; likewise | `refused-forty-at-once.png` |
| the second, asked for by a script and by a window that is put back | the archive's window and nothing else; the log has both | — | — |

In each: one alert with one button; nothing on the disk but the archives; what was refused is in the log once for each thing.

The texts named the archive by its whole path until 0040 item 14; the captures are of after it. A line for one of several has the name twice, once from the plan and once in the app's sentence.

## The rest

- The menu by a secondary click (`context-menu.png`), the Menu key and Shift+F10, and through it by the arrow keys, which did nothing until the closing pass (`context-menu-by-keys.png`; `docs/research/gnome.md` §13). "Open" is grey: nothing can be opened from an archive before M5.
- "Extract All…": GTK's folder dialog, beginning in the archive's folder, with "Extract All" as its button (`extract-all-dialog.png`); a click on that extracted there.
- "Size" clicked twice in a list nobody has touched: the largest, at the top (`sorted-twice-untouched.png`). In M1 it was the other end.

## Findings

1. After a job in which a person has skipped something, the button for jobs stays in the header bar until the window closes, as planned (0013 C11). There is no way to put the row away.
2. "No space left on device (os error 28)" is still Rust's (M1's finding 3).
3. The app's keys do nothing while a dialog is open in the window: libadwaita stops them. So Ctrl+Q and Ctrl+W wait for the answer.
4. Return in the field for a name did nothing until 0041 item 3. It keeps both now, as in Files.

## Used for a while (0041)

2026-12-26, by the second reader. What was wrong and is mended: `docs/research/ui-side-looked-at.md`.

| | Run | Seen | Capture `gnome-…` |
|---|---|---|---|
| Select, the Menu key, Extract Here, twice, with keys alone | in `verify` | the file; then the question | — |
| a question while an empty window is in front | in `verify` | over the archive's window | — |
| a job that is cancelled after a hundred thousand folders | by hand | "Cleaning up…", and a Cancel that cannot be pressed | `cleaning-up.png` |
| a small window, 460×480 | by hand | names of one letter; and with "Keep Both" open the field is out of sight | `narrow.png`, `small-window.png` |
| dark | by hand | everything can be read | `dark.png` |

## Once more, for the closing

2026-12-26, last. What was run is in `README.md`. New captures, of the code as it is then, stand under the names above: `question-*`, `refused-*`, `worker-killed`, `cleaning-up`, `job-in-its-window`. And
`name-in-a-notification.jsonl`: two jobs, one of an archive called `<b>R&D<b>.zip`, told to a server that reads markup; the body has it escaped, the titles are not, since they are plain text everywhere (0041 item 4).
