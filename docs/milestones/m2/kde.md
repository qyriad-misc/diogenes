# M2 on KDE, run and looked at

Roadmap package M2.M, 2026-12-26; another name for a file, anew after decision 0028 on the same day. Qt 6.12.1, KDE Frameworks 6.33.0, KWin nested in sway, a debug build staged by `cargo xtask stage kde`, under
`tools/headless-run --desktop kde`. Every picture named here was opened and looked at. "In `verify`" is done by `cargo xtask verify kde` every
time, and was done with Qt 6.11 and KF 6.26 (`nix develop .#kde-floor`) as well; "by hand" was done once.

**A slow job** is a real extraction whose worker process is stopped with `SIGSTOP` once it has begun to write, and let go on later
(`xtask/src/verify/jobs.py hold`).

**Not checked:** a Plasma session, and so what its list makes of a job; a Flatpak; a screen reader; the question for a password in the running app, since no
backend asks for one yet (its dialog is in the unit tests); a logout.

## The roadmap's script, clause by clause

| Clause | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| Select All, then Extract Here: progress where the plan puts it | in `verify` | a row below the list with Stop, and KDE's own window, as there is no Plasma | `job.png`, `job-a11y.txt` |
| the files are on disk; no `.diogenes-staging-*` remains | in `verify` | both files, with their sizes; nothing else | — |
| extracting again shows the conflict | in `verify` | KDE's dialog, whose source is the place in the archive; with Plasma's list and `kio-extras`, as at home, `name-taken-with-plasma.png` | `name-taken.png`, `-a11y.txt` |
| killing `diogenes-job` leaves the app running, and it says so | by hand | a message box says why, and what to do; the app stays | `worker-killed.png` |

## The last window closed during a job

| Plasma's list of jobs | How it closed | Seen | The app ended |
|---|---|---|---|
| not there | Close; and a `quit` over the bus with two tabs, which asked nothing | KDE's window alone: `job-without-its-window.png` | after the job, status 0 |
| a stand-in | the same two | no window; what it was sent is in `job-with-plasma.jsonl`, and the app before it in `job-with-plasma.png` | after the job, status 0 |
| not there, and the job is a listing that never answers | Close | — | at once |

Cancelled then, in KDE's window or in the list: it is shown nowhere any more, the app stays until the worker has cleaned up, and nothing is left on the disk (in `verify`).
A tab detached during the job takes the row along: `job-in-a-detached-tab.png` (by hand).

## Each answer, and what was on the disk after it

| Question | Answer | On the disk |
|---|---|---|
| a name is taken | Skip | the old file; at the end "Items left out" is said |
| | Overwrite | the new file |
| | Rename, with ".." typed | nothing; a box says why (`name-refused.png`), and with its OK the dialog is there again (in `verify`) |
| | then with "typed.txt" (`name-typed.png`) | the old file, and `typed.txt` with the new contents (in `verify`) |
| | Rename, with Apply to All | the old files, and `one (2).bin` and the like; asked once (in `verify`) |
| | Apply to All, with Skip or Overwrite | the same for all that are left; asked once |
| | Cancel, or Escape | the job stops; what was done stays |
| an entry failed (a full disk of 3 MB, by hand): `entry-failed.png` | Retry | asked again; with room made, the file |
| | Skip, Skip All | the others |

With its window closed, a question is put again by itself, `question-without-a-window.png`; answered there, what was left out is said by itself too, `left-out-without-a-window.png`,
and the app ends with the OK.

## An archive that contradicts itself, or is called damaged (0031)

`cargo xtask verify kde` does this every time for `two-ends`, `two-ends-last-piled-up`, `two-ends-both-piled-up` and a last one; by hand its same steps were run on 2026-12-26 for the
other five disputed archives of the corpus. In all seven that have a reading that opens, "Open Anyway" ended in the files of the preferred one.

| Archive | Seen | Capture `kde-…` |
|---|---|---|
| two descriptions, of which the preferred one is a trick and the other sound (`two-ends-last-piled-up`) | "Could not open archive", with "Open Anyway"; until 0031 that ended in "This archive is damaged" | `disputed-with-one-sound-reading.png` |
| then a click on "Open Anyway", by `tools/headless/pointer.py` | the three files of the sound one, under "This archive describes its contents in more than one way. …" | `disputed-opened-anyway.png` |
| two descriptions, both that trick (`two-ends-both-piled-up`) | the same page with "Open" in the place of "Open Anyway", and its text does not speak of it | `disputed-with-no-way-past.png` |
| one that a backend had called damaged and another opened | the files, under "This archive appears to be damaged. …" | `opened-though-damaged.png` |

No two backends of today do the last, so there the app's jobs run in a worker for tests (`crates/diogenes-job-host/tests/scripted/`), which lists `plain.zip` and says that another had
called it damaged. What a real one makes of a real malformed zip is M6.B's to see.

## Something that is refused (0030)

2026-12-26, later. **No gesture that a person can make in the shipped app is refused today** (0030 amendment 12), so the app is an example that puts the same parts together and changes one thing that it is given: `refusing_kde`, with
`apps/archiver/gnome/examples/refusing_gnome/arranged.rs`. The operations, their words, the plan and the realiser are the shipped ones. All of it is in `verify`.

| How it is refused | Seen | How it went | Capture `kde-…` |
|---|---|---|---|
| the archive alone was shared with the app; Select All, Extract Here | "Extracting" over its window: the archive and why | Escape; asked again, "OK"; each time the window is there as before | `refused-over-its-window.png` |
| an archive inside the open one is dropped on its window | "Opening" over its window, with the reason alone: that one has no name that may be shown | Return | `refused-from-a-drop.png` |
| one file from outside, and no window | the same by itself, without an empty window beside it | "OK"; only then the process ended, with status 0 | `refused-by-itself.png` |
| forty files from outside | "These were not done:" and a list of all forty | Escape; likewise | `refused-forty-at-once.png`, `-a11y.txt` |
| the second, asked for by a script and by a window that is put back | the archive's window and nothing else; the log has both | — | — |

In each: one box with one button; nothing on the disk but the archives; what was refused is in the log once for each thing.

The texts named the archive by its whole path until 0040 item 14; the captures are of after it. Each has the name twice, once from the plan and once in the app's sentence.

On the real Qt, in `crates/diogenes-realise-kde/tests/refusals.rs`: a tab that is detached leaves the box where the gesture was made; "Merge All Windows" leaves a window with one alone; an app that is told to quit does not wait.

**The last was not true when it was written,** and is since 2026-12-27 (0053). The test sent the store `Intent::QuitRequested`, which nothing on KDE does; `quit` over the bus goes another way, on which a refusal without a window stayed and kept the process. Asked as from
outside, the same test had to be killed after 60 s. A quit from outside now closes the refusals too, and the test takes that way.

## The rest

| | Capture |
|---|---|
| what drops down from "Extract Here" | `extract-here-menu.png` |
| the context menu, and with menu bar and toolbar hidden, headed by the hamburger menu | `context-menu.png`, `context-menu-with-everything.png` |
| an archive that contradicts itself: a first line that stands out, and one button | `refused-archive.png` |
| the folder dialog says "Extract All" | `extract-all-dialog.png` |

A name with a `/` in it is not refused on KDE: KIO puts U+2044 in its place. At first Return presses "Cancel" in KDE's dialog, and "Rename" once something is typed. Without Plasma KDE's
own window for the job opens over the question and takes the keyboard.

Without Plasma nothing says that an extraction is done, as with Ark: the row and the window go. Plasma's notification says it.

## Used for a while, beside Ark (0041)

2026-12-26, by the second reader. What was wrong and is mended: `docs/research/ui-side-looked-at.md`.

| | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| the same conflict in Ark 26.12 | by hand | `zip:/…` as the source, and KDE's own window over the question, as here | `ark-name-taken.png` |
| "Stop" in the window with keys alone | in `verify` | the row goes, and the list has the keyboard | — |
| sorted by size twice, before anything is touched | by hand, and in `tests/collection.rs` | the largest, at the top | — |
| a cancelled job of a hundred thousand folders | by hand | nothing shows it any more; some seconds later the folders have gone | — |
| a job that ended badly, or left something out | by hand; in `verify` | which archive it was | `worker-killed.png`, `left-out.png` |
| names that mean harm | by hand | shown, and not obeyed | `hostile-names.png` |
| dark | by hand | everything can be read | `dark.png` |

## Ctrl+E, as in Ark (0019 D16)

2026-12-26, M2.X. In a folder with nothing but the archive; the folder that the dialog begins in was accepted by its button. What Ark does is in `docs/research/kde.md`, "Ctrl+E in Ark".

| Selected | Keys | Run | The dialog | On the disk |
|---|---|---|---|---|
| nothing | Ctrl+E | in `verify` | "Extract All" | all three files |
| one row | Ctrl+E | in `verify` | "Extract Selection" | that file |
| two rows | Ctrl+E | in `verify` | "Extract Selection": `extract-selection-dialog.png`; Ark's, `ark-extract-with-a-selection.png` | these two |
| one row | Ctrl+Shift+E | in `verify` | "Extract All" | all three |
| one row in the second of two tabs | Ctrl+E, there | by hand | "Extract Selection" | that file, beside the second archive |
| the same, with the first tab shown | Ctrl+E | by hand | "Extract All" | all of the first archive, beside it |
| one row, and the keyboard on the bar of tabs | Ctrl+E | by hand | "Extract Selection" | (not accepted) |
| nothing, in an archive of 600,000 that is being read | Ctrl+E | by hand | "Extract All" | (not accepted) |
| two rows there | Ctrl+E | by hand | none, until it has been read; then "Extract Selection" | — |

The menus: `extract-menu.png`, `extract-all-menu.png`, `context-menu.png`, `extract-here-menu.png`; Ark's, `ark-extract-menu.png`. In each a command has the keys that do it.

## Once more, for the closing

2026-12-26, last. What was run is in `README.md`. New captures, of the code as it is then, stand under the names above: `name-*`, `refused-*`, `worker-killed`, `question-without-a-window`, `left-out-without-a-window`.
