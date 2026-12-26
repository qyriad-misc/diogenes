# What M2 shows, used for a while: both apps, beside Ark

As of 2026-12-26. GTK 4.24.1, libadwaita 1.10.0, Qt 6.12.1, KDE Frameworks 6.33.0, Ark 26.12.0, kio-extras 26.12.0; debug builds under `tools/headless-run`, sway 1.12, KWin nested for KDE. Done by the second reader of M2.I to M2.N;
the rulings are 0041. Everything here was run and looked at, unless it says that it was read.

## How

By `tools/headless/keyboard.py` for nearly everything, `pointer.py` where a click was the question, one screenshot after each step. Archives: photos, letters, a source tree, four small files; one whose entries are called `<b>bold</b> &amp; <img …>`, `two⏎lines`, an
override that turns "txt.exe" round, `{archive} {entry} %1 %s.txt`, `&File && _Under_score.txt`, 210 characters, blanks, Arabic, a tab, and nothing at all; archives that are called like that themselves; one that is no archive; and one of 200 entries, each
1900 folders deep.

**Ark can be run beside ours**: `BIN` in its place under the same `headless-run`. It was in the Nix store (`ark-26.12.0`). With `kio-extras`' plugins on `QT_PLUGIN_PATH` it is what a Plasma user has.

## What was wrong

| Seen | Why | Now |
|---|---|---|
| GNOME: after the menu of a list no key did anything there, until a click. So "Extract Here" by keyboard worked once | GTK gives the keyboard to the popover's parent, here the `GtkScrolledWindow` (`cascade_popdown` in `gtkpopover.c`) | `verify`, `job-by-keyboard` |
| GNOME: in an archive that had just been opened the Menu key put the menu below the window | the list was given the keyboard when it was empty, and then the list has it and no row: the place was that of all rows | `a_list_that_had_the_keyboard_before_its_rows_has_it_at_the_first` |
| GNOME: Return in the field for a name did nothing | ruled so | `return_in_the_entry_keeps_both`, and `verify` |
| GNOME: a job that cleans up looked like one at work, with a Cancel | the row went by what was asked and not confirmed | `the_line_says_what_matters_most` |
| GNOME: "0 bytes of 0 bytes" for a job of empty files | | the same test |
| GNOME: `<b>R&D<b>.zip` in the body of a notification, to a server that says `body-markup` | GLib does not escape it | `a_name_is_shown_and_not_obeyed_by_a_server_that_reads_markup` |
| KDE: two clicks on "Size" in a new window showed the smallest files, scrolled to the end | the list followed the row on which Qt had put the keyboard | `a list that nobody has touched stays at its beginning`, in `tests/collection.rs` |
| KDE: after "Stop" in the window no key did anything, Tab neither | the button had the keyboard, and was deleted | `verify`, `job-stopped-by-keyboard` |
| KDE: "ark:/…/small.zip/one.txt" as the source of a conflict | Ark's last resort, taken for its way | `verify`, `job-asks` |
| KDE: "This does not look like an archive." with nothing to say which | | `verify`, `job-leaves-out` |

What was wrong with the plans' own tools: `plan --explain kde extract-to` said "not in the toolbar" of what drops down from a button there.

## What Ark does (run)

- **A name is taken**, `zip:/tmp/…/small.zip/one.txt` on the left. KDE finds the entry's date itself, by its worker (`ark-name-taken.png`). Without the worker it is `ark:/…` (read).
- **Without Plasma** KDE's own window for the job lies over the question and has the keyboard, as in ours. `ark-name-taken.png` shows it. With `job-view-server.py` in Plasma's place it does not appear.
- **Sorted by size, the largest first**, it stays at the top.
- **Extract** (Ctrl+E) asks with "Extraction into subfolder", which is checked, and "Selected files only" if something is selected. Its button says "Extract".
- **Icons of selected rows** are Breeze's own colours on the blue of the selection, hard to see in both: the small icons of file types in Breeze have fixed colours.

## Names that mean harm

Each reached the list, tabs, titles, the conflict dialog of both, GNOME's "Operations", tool tips and notifications, and was shown and not obeyed: a break is ⏎, an override �. KDE's dialog writes `<` as `%3C` in the *source*, since that is an address; the destination has it as it is. The entry without a name is left out, and that is said; not
which it was (0033). The names on the disk are the archive's own, overrides included.

## Sizes, and dark

- GNOME at 460×480: the name column has 60 pixels, "$… t" (0041 "Referred", 1; `gnome-narrow.png`). The question fits; with "Keep Both" open its buttons go below each other and the field is scrolled out of sight, though it has the keyboard (`gnome-small-window.png`). At the window's own size it does not happen.
- KDE at 520×480: names are cut at their end, everything can be reached.
- Dark on both: nothing that could not be read (`kde-dark.png`, `gnome-dark.png`).

## A long clean-up

380,000 folders in memory, cancelled after some 100,000 (KDE) and after about a second (GNOME). GNOME: "Cleaning up…" for two seconds, then the button for jobs goes (`gnome-cleaning-up.png`). KDE: the row and KDE's window go at once, and after some seconds the folders. Nothing is left in either.

## Broken on purpose

One change at a time, and put back.

| Broken | Noticed by |
|---|---|
| KDE: "Skip" overwrites | `tests/jobs.rs`, "each result of KDE's dialogs reaches the job" |
| KDE: closing a window answers its job's question | "a window that closes with a job's question in it does not answer it" |
| KDE: a job's question goes over the window in front | "a name that was refused …", "a job's question outlives its window …" |
| KDE: `quit` over the bus asks about tabs | "a quit from outside closes every tab unasked …" |
| KDE: a cancelled job does not keep the app | "a job that was told to stop keeps the app until it has" |
| GNOME: "Skip" replaces | `every_response_of_the_plan_is_an_answer_to_its_question` and one more |
| GNOME: leaving a question stops the job | the same, and `closing_is_no_choice_and_taking_it_down_no_answer` |
| GNOME: a job's question goes over the window in front | **nothing**, as no run had two windows. `verify gnome` has one now, "a question while another window is in front", and it was red with this |

Of the faults above, those that a unit test holds were seen red with the old code, but for the row that cleans up and the notification, whose old code cannot pass by what the tests say. Those that only `verify` holds were seen by hand before they were mended, by the same steps; the runs were written after.
