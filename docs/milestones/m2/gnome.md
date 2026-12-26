# M2 on GNOME, run and looked at

Roadmap package M2.L, 2026-12-26. GTK 4.24.1, libadwaita 1.10.0, sway 1.12, a debug build staged by `cargo xtask verify gnome`, under
`tools/headless-run --desktop gnome`. Every picture named here was opened and looked at. "In `verify`" is done by that command every time,
"by hand" was done once, with `tools/headless/pointer.py`, a virtual keyboard, and the actions over the bus.

**A slow job** is a real extraction whose worker process is stopped with `SIGSTOP` once it has begun to write, and let go on later
(`xtask/src/verify/jobs.py hold`). The app does not know the difference, and the picture can take its time.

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

| Answer | On the disk |
|---|---|
| Skip | the old file |
| Keep Both | the old file, and `two (2).bin` with the new contents |
| Replace | the new file |
| Replace with "Apply to everything" | all four new, and nothing more was asked (`replaced-all.png`) |
| Keep Both with it | four old and four `(2)` |
| Escape | the old file; the next name is asked about |
| Return, with nothing touched | as Skip, which has the focus |
| Quit while it asks | nothing changes; the question is a window of its own (`question-without-a-window.png`), and is answered there |

An entry that failed, for want of space on a full `tmpfs`: `question-entry-failed.png`. "Skip" asks about the next, "Stop" ends the job and leaves nothing.

## The rest

- The menu by a secondary click (`context-menu.png`), the Menu key and Shift+F10. "Open" is grey: nothing can be opened from an archive before M5.
- "Extract All…": GTK's folder dialog, beginning in the archive's folder, with "Extract All" as its button (`extract-all-dialog.png`); a click on that extracted there.
- "Size" clicked twice in a list nobody has touched: the largest, at the top (`sorted-twice-untouched.png`). In M1 it was the other end.

## Findings

1. After a job in which a person has skipped something, the button for jobs stays in the header bar until the window closes, as planned (0013 C11). There is no way to put the row away.
2. "No space left on device (os error 28)" is still Rust's (M1's finding 3).
3. The app's keys do nothing while a dialog is open in the window: libadwaita stops them. So Ctrl+Q and Ctrl+W wait for the answer.
