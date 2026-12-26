# M2, run and looked at

The closing of milestone M2 (roadmap package M2.W), run on **2026-12-26** by one agent. The clean clone was of commit **`7c33eed`**; one fault was found and mended on the way (`a99c957`), and what is about it was run again with that.
What each desktop shows, dialog by dialog and with the captures, is in [`gnome.md`](gnome.md) and [`kde.md`](kde.md), which the packages wrote and this pass went through again.

| | GNOME | KDE, `nix develop` | KDE, `nix develop .#kde-floor` |
|---|---|---|---|
| Toolkit | GTK 4.24.1, libadwaita 1.10.0 | Qt 6.12.1, KDE Frameworks 6.33.0 | Qt 6.11.3, KDE Frameworks 6.26.0 |
| `cargo xtask verify` | 89 pass, 0 differ, 0 not checked; 90 with `a99c957` | 112 pass, 0 differ, 0 not checked | 112 pass, 0 differ, 0 not checked |

On the bare host, in the clone:

| Command | Result |
|---|---|
| `cargo test --locked` (the default members) | 1158 passed, 0 failed, 12 ignored (they measure, or want a file) |
| `cargo test --locked -p archiver-plans -p diogenes-job` | 19 passed |
| `cargo clippy --locked --workspace --all-targets -- -D warnings`, with `DIOGENES_KDE_DECLARATIONS_ONLY=1 DOCS_RS=1` | clean |
| `cargo xtask layout --check`, `plan --check` | pass |
| `cargo xtask check` | 6 of its 9 checks pass, none fails, and **it exits 1**, because three are not written: `matrix --check`, `check-platform-sources`, and the targets against the backends |
| the realisers' and the apps' tests, in `headless-run` | both exit 0: `diogenes-realise-gnome`, `archiver-gnome`; `diogenes-kde-toolkit`, `diogenes-realise-kde`, `archiver-kde` |

`cargo test --workspace` cannot be linked on a bare host, with those variables or without: the tests of the GNOME and KDE crates need the toolkits. That is as `ci.yml` says.

`cargo xtask layout --report`: 48.8 % of the code outside the build layer is in crates for all platforms.

## The roadmap's script, clause by clause

"Run" is by `verify` on both desktops, and by hand where it says so.

| Clause | Seen | Capture | |
|---|---|---|---|
| Select All, then Extract Here, over the D-Bus action surface | Extract Here is activated there. Select All is not in it on GNOME, since it is the list's own; `verify` asks the list for it. By hand both were done with keys and with the pointer | – | differs: the definition has no Select All, and each toolkit's list has its own |
| mid-job, progress where each plan puts it | GNOME: a button in the header bar, whose popover has the row, a bar, "342.9 MB of 1.8 GB" and Cancel. KDE: a row under the list with Stop, and KDE's own window where there is no Plasma | `gnome-job-in-its-window.png`, `kde-job.png` | pass |
| the files are on disk; nothing of staging remains | three files of 600 MB, whole; no `.diogenes-staging-*`, on both | – | pass |
| again onto the result: each platform's conflict prompt | GNOME: "Replace “…”?" in Files' shape. KDE: `KIO::RenameDialog` | `gnome-question-name-taken.png`, `kde-name-taken-with-plasma.png` | pass |
| killing `diogenes-job` leaves the app running, and it says so | "The part of the app that does this stopped unexpectedly (signal 9). …" with what to do; the archive is still open, and extracting again worked | `gnome-worker-killed.png`, `kde-worker-killed.png` | pass. `WorkerDied` is the type's name; a person is not shown it (0024) |
| `diogenes-job --spec-json … --events json-lines` prints the same events as the in-process host | by tests and not by hand: one pinned transcript, `list-zip.txt`, is compared with the program's output, with the worker behind its host and with the in-process host; `tests/equivalence.rs` does the like for extractions, conflicts, passwords, deaths, and every archive of the corpus | – | pass |

## Beyond the script, by hand, on both

| Done | GNOME | KDE |
|---|---|---|
| Extract Here, To, All | "To" and "All" open the desktop's folder dialog in the archive's folder | the same |
| a name taken: refused, typed, Skip, Replace, Escape, in one job of four files | the reason in the dialog; the old file and `mine.txt`; the old; the new; stopped, and the fourth untouched | a box with the reason, then the dialog; the same four |
| what the two files are | the archive's date for the new one | the same, and `zip:/…` as its address with `kio-extras`, `archive:/…` without |
| a question left, and answered later | "Waiting for an answer", "Answer…", the same question (`verify`) | not offered: Cancel stops, by 0028 |
| the window closed during a job | "Operations" alone, then the end of the process with status 0 | KDE's window alone, then likewise |
| Quit during a job, and during a question | the job finishes; the question becomes a window of its own | the same |
| cancelled after some 70,000 folders | "Cleaning up…", a Cancel that cannot be pressed | not repeated; see `kde.md` |
| a disputed archive | the page, "Open Anyway", the files under a notice (`verify`) | the message, the same |
| something refused, by the `refusing_*` examples | names the archive by its file's name (`verify`) | the same |

**Fixes of the last hours that nobody had looked at in a window**, all right: the refusal without the path (4937047), a name escaped in a notification (b8f937c, by what the server was sent), "Cleaning up…" (d661884), `zip:/` in a conflict (4d85c0f), the box that names its archive (de7b483).

## What this pass found

1. **On GNOME the arrow keys did not go through the list's menu.** They moved about in the list behind it, and "Extract To…" could be reached by its access key and the pointer alone. Mended, `a99c957`; `verify` presses Down now, and was red before. `docs/research/gnome.md` §13.
2. **Files does not drop columns in a narrow window**, as 0041 has it. It was run: they stay, and are as narrow as what is in them. §12 there, and motion 30.
3. The roadmap, and eleven records, did not say what the rulings of the day had changed in them. They do now.

## What the three second readers found

Each of the fourteen packages had reported "done", with tests. Then one reader for each area broke the code on purpose and used it. Mended, each with a test that failed before or a run in `verify`:

| Area | What was wrong | Commits |
|---|---|---|
| The job side (0032; `docs/research/job-side-attacked.md`) | a staging folder swapped for a link was written through; a tree 1900 folders deep could not be removed by anybody; a job that failed cleaned up while its threads still wrote; "Replace" removed the old file before the new one was there (twice); a pause or cancel in the queue came too late; a relative destination was looked for elsewhere at the next start; a conflict showed the staged file's date; private files came out readable for everybody; the scheduler took every disk for slow; "(os error 2)" in a sentence | c3e2fa7, c6076f9, 4b53622, 1920f39, 86677e3, 92487ce, 32cae0a, 5581868, c84e921, 9d5ebdd |
| The store and the core (0040) | jobs could begin after the app had decided to end; a refusal at a job's end went to nobody, or to the wrong one; a question about a closed document was put in its window; a stopping job was told more; a worker's word could end the app; what scripts gave up was kept for ever; a doubt was told over a list that never came; a job that could not be prepared accused its backend; a refusal showed a whole path; a thread was started for each snapshot; the timing gates measured the compiler | 033d734, 6c3b0d6, 4c07543, 07876fb, 3d96fe7, 58d0cf3, 9e2868a, 0237ed3, 4937047, a308113, 3abb021 |
| What is seen (0041; `docs/research/ui-side-looked-at.md`) | GNOME: no key worked after the list's menu; the menu came up below the window; Return did nothing in the field for a name; a job that cleaned up looked like one at work; names were markup in notifications. KDE: sorting an untouched list showed its end; no key worked after "Stop"; "ark:" as an address; a box that did not say which archive. Both: a plan's node that a realiser cannot do was passed over in silence | c2248f9, dc7b405, d661884, b8f937c, 4af693b, 53b8bc3, 4d85c0f, de7b483, 6d40730 |

## Not right yet, and whose it is

| What | Whose |
|---|---|
| A file that was extracted has the time of the extraction, not the archive's, and no exact mode | M6.G |
| A paused extraction, or one that asks, keeps every later one to that disk waiting; a job that waits looks like one at work | 0034: M3.L |
| "Items left out: 3" does not say which, nor why | 0033: M3.M, then M3.D to M3.H |
| A large archive that is not in memory, or is on a share, is slow to open | 0037: M3.N |
| 1.5 MB of zip make 380,000 folders, and nobody asks | 0036: M3.R. A cancel takes them back |
| "Extract All" can be pressed over "Could not open archive", and then asks for a folder | M3.C |
| A folder dialog's button says "Extract To" | M3.C, motion 29 |
| "Extract Here" of loose files leaves them loose; nothing outside the window can ask for an extraction | M5.B; motion 28 |
| An archive's name can hardly be read in a GNOME window of 460 pixels | motion 30, M3.D |
| On GNOME the row of a job that left something out stays until its window closes | M3.G |
| An entry without a name is an empty row | M3.C, since M1 |
| Encrypted entries of a zip cannot be extracted | **nobody**: no package has them for `rust-zip`, and on Windows no other backend is planned that asks for a password. It is in the roadmap's "Provisional choices" now |
| Entries of method Deflate64 cannot be extracted | M6.N |
| Without Plasma, KDE's own window for a job covers the question | stays, as in Ark (0041 item 2) |
| Ctrl+E extracted everything on KDE, whatever was selected | mended after the runs above, by the owner's direction (0019 D16, package M2.X, commits 549f06e and 92f321d): "Extract…" on Ctrl+E takes the selection where there is one, "Extract All…" is on Ctrl+Shift+E, as in Ark 26.12, and the folder dialog says which (`kde-extract-selection-dialog.png`). `verify kde` has four runs for it |
| `headless-run` was once seen to leave a `sway` behind | nobody; not seen again in this pass |

## Not checked

**By nobody, anywhere:** GNOME Shell, and so how a notification looks; Mutter; a Plasma session, and so what its list makes of a job; anything inside a Flatpak; a screen reader; a right-to-left language; the end of a session with a job running; release builds of
the apps; a disk that seeks; a network share; FAT; a disk that is really full, but for a small `tmpfs`; Windows 10, or any Windows but the hosted runner's; a Mac but the hosted runner's; the dialog for a password in the running app; a person who uses either desktop every day.

**By reading alone:** the plans for macOS and Windows, of which nobody has seen a window; what Plasma does with what it is sent; that power loss keeps what is promised.

**By a stand-in:** Plasma's list of jobs and the notification server (`tools/headless/`); a slow job is one whose worker was stopped with a signal; a refusal is that of an example, as nothing in the shipped app refuses a person anything; an archive that one
backend calls damaged and another opens is that of a scripted worker.

**By hosted runners alone:** the engine, the worker, the store and the core on Windows Server and macOS (`other hosts`). See below.

## CI

On `02aa3a8`, the last commit that touches code:

| Workflow | Result |
|---|---|
| `ci` | success |
| `linux desktops` (GNOME, KDE, KDE on its oldest Qt) | success, all three |
| `other hosts`, Windows | success |
| `other hosts`, macOS | success, at the second try: at the first no runner came within 15 minutes, as on `7c33eed` |

The commits after it are documents, up to this record.
