# M1, run and looked at

Roadmap package M1.Q. Run on **2026-12-26** by one agent, on a clean clone of commit **`ccb908a`**; every picture named here
was opened and compared with what the roadmap says ("M1. A walking skeleton on GNOME and KDE").

| | GNOME | KDE, `nix develop` | KDE, `nix develop .#kde-floor` |
|---|---|---|---|
| Toolkit | GTK 4.24.1, libadwaita 1.10.0 | Qt 6.12.1, KDE Frameworks 6.33.0 | Qt 6.11.3, KDE Frameworks 6.26.0 |
| Compositor | sway 1.12 | KWin 6.6.6 inside sway | the same |
| `cargo xtask verify` | 23 pass, 0 differ, 0 not checked | 29 pass, 0 differ, 0 not checked | 29 pass, 0 differ, 0 not checked |

Debug builds, staged by `verify`. What it stages and says is in the CI artifacts `captures-*` of every commit too.

**Not checked, here or anywhere so far:** Mutter and GNOME Shell; a Plasma session; a Flatpak; a screen reader; a keyboard on
KDE; a person who uses either desktop every day.

## The roadmap's script, clause by clause

"Pass" is as written. "By decision" differs from the paragraph, which is older than the decision named.

| Clause | Run | Seen | Capture | |
|---|---|---|---|---|
| `verify gnome` stages, starts and leaves three captures | `cargo xtask verify gnome` | window, accessibility tree and bus, for an empty start and for `plain.zip` | `gnome-empty-window*`, `gnome-archive*` | pass |
| `verify kde`, the same | `cargo xtask verify kde`, in both shells | the same | `kde-start-window*`, `kde-archive*`, `kde-archive-on-qt-6.11.png` | pass |
| GNOME: a libadwaita window, Open and About where the rules put them | as above | Open at the start of the header bar and in the primary menu; Keyboard Shortcuts and About Diogenes under it | `gnome-archive.png`, `gnome-primary-menu.png` | pass |
| GNOME: the zip's entries in a column view | as above | `deflated.txt`, `folder`, `folder/stored.txt` with size and time; the tree has the same | `gnome-archive.png` | pass |
| KDE: a `KXmlGuiWindow` under a Breeze title bar | as above | title bar with the app's icon and three buttons; `org.kde.KMainWindow` on the bus | `kde-archive.png` | pass |
| KDE: a menu bar and toolbar merged from `ui_standards.rc` and our `.rc` | as above; the menu bar shown by `options_show_menubar`, its menus opened with a click | the toolbar. The menu bar is **hidden at first**, behind the hamburger button | `kde-archive.png`, `kde-hamburger-menu.png` | by rule: `kde-idiom-rules.md`, "So both of the owner's reference apps mean the menu bar to be hidden" |
| KDE: Open and Quit under File, About under Help | the same | File: Open…, **Close**, Quit. Help: Handbook, What's This?, Find Action…, Report Bug…, About Diogenes, About KDE | `kde-menu-file.png`, `kde-menu-help.png` | pass; Close by 0019 D2 |
| KDE: the same entries in a tree view | as above | the same three, in Ark's look | `kde-archive.png` | pass |
| Both from `plans/`, for all four platforms what the definition gives | `cargo xtask plan --check` | "all four plans are sound, and `plans/` is what the definition, the rules and the overrides give" | — | pass |
| Without an argument, the placeholder with its way out | in `verify`, and by hand | "No Archive Open" with a blue "Open…"; "No archive open" with "Open" | `gnome-empty-window.png`, `kde-start-window.png` | pass |
| Open over the free D-Bus surface shows the file dialog | in `verify`: `org.gtk.Actions`, `org.kde.KMainWindow` | the portal's dialog on "Archives"; KDE's "Open Archive — Diogenes" on "Zip archive" | `gnome-file-dialog.png`, `kde-file-dialog.png` | pass |
| `plan --explain kde open` says why | as written | seven places, each with its rule and a source; then the operation `open` | — | pass |

What the paragraph does not have, and is there by a decision: Quit on KDE closes its window and not the app (0019 D15); several archives
are several windows (0021; on KDE until M2.N); a page or a message for what could not be opened (0020 item 1); "Open Anyway" and
the notice (0024).

## Beyond the script

On both desktops, with `tools/headless-run --size 1400x900 --keep-running`. Clicks are `tools/headless/pointer.py`.

| Run | Seen on GNOME | Seen on KDE | Captures |
|---|---|---|---|
| `plain`, `times` and `methods` at once | three windows, by the tree; one on top of the other, `plain` in front (GTK's order: `gnome-first-window.md`) | three windows in a cascade, the last in front | `kde-three-at-once.png` |
| Quit with three windows | all gone, status 0 | in the second: that one is gone, the others stay. Close in the third, Quit in the first: status 0 | — |
| `not-a-zip.zip` | the page: "This does not look like an archive." and what to check; "Open…" | the red message with the same words; "Open" | `gnome-unreadable.png`, `kde-failed-open.png` |
| a file that is not there | "A file could not be opened: No such file or directory (os error 2)." | the same | `gnome-no-such-file.png`, `kde-no-such-file.png` |
| `two-ends.zip`, then "Open Anyway" | the page with both buttons; then one file under the notice | the message with both buttons; then the same | `*-disputed.png`, `*-opened-anyway.png` |
| `count-too-small.zip` | its three files at once, under the notice | the same | `*-in-doubt.png` |
| `name-hazards.zip`, to its end | every name in one line; `line⏎break`, `nul�hidden.exe`, `right-to-left-�txt.exe` | the same | `gnome-hostile-names.png`, `gnome-hostile-names-end.png`, `kde-hostile-names.png` |
| a zip of 10⁶ entries, 176 MB | empty with three dots for 4 to 7 s, then rows; the wheel and two sorts answered | rows after 3 to 4 s; the same | `gnome-large-still-empty.png`, `kde-large-scrolled.png` |
| 10⁵ entries, "Size" clicked twice | **finding 1** | the largest on top | `*-large-sorted-by-size.png` |
| Open clicked, a file chosen in the dialog and opened | it is in the empty window | the same | `*-opened-from-dialog.png` |
| a row double-clicked, and right-clicked | selected, and nothing else; a line in the log. No menu | the same; a right click selects the row | — |
| About; keyboard shortcuts | both dialogs, from the menu, with icon and version; four shortcuts | About; Configure Keyboard Shortcuts not opened again (`kde-configure-shortcuts.png` is of the 25th) | `gnome-about.png`, `gnome-shortcuts.png`, `kde-about.png` |

The large archives were written by Python's `zipfile`: `folder-NN/file-NNNNNNN.txt`, `i % 97` bytes in the `i`th.

## Findings

1. **On GNOME, sorting from largest to smallest shows the smallest.** Open an archive, touch nothing, click "Size" twice: the list is at its
   very end. The list is given the keyboard focus when it appears, GTK puts that on the first row, and 0010 D4.5 has the view follow the
   row with the focus. Nobody chose that row. KDE's adapter has an exception for a list at its top, which no decision
   mentions. *A question for whoever rules D4.5*; details in `docs/research/gnome.md` §8.5.
2. **A KDE test failed on Wayland** and was in no CI job there: `kde-first-window.md`, "A size that the compositor takes back". Mended.
3. **"(os error 2)"** is Rust's, and says nothing to who opened a file. The sentence is
   `diogenes-job-proto`'s, by 0026 item 6; M2.A is the next to work on that crate.

What was noted before, looked at again:

| | | Whose |
|---|---|---|
| KDE: "Open" beside "Open Anyway" reads as if it were the same file | confirmed, `kde-disputed.png` | M2.J: a label in the plan |
| KDE: the message's first line does not stand out | confirmed, `kde-failed-open.png` | M2.M, which builds messages; the words may quote a name, so they must be escaped |
| The entry without a name is an empty row | confirmed, on **both** desktops | M3.C: it needs a phrase in the definition (0020 "Deferred") |
| GNOME: "Size" stands left over numbers at the right | confirmed, `gnome-archive.png`. KDE has the same, and so has KDE's own file dialog, so there it is right | M3.G |

## The other files here

They are of 2026-12-25 and were taken by the packages that built what they show; the research files that use them say how. Pictures of
a failed open as an empty list, which 0020 did away with, were removed on the 26th and are in the history.
`gnome-*-a11y.txt`, `kde-xmlgui-rc-close-a11y.txt` and `kde-empty-window-dbus.txt` are read by the tests of `xtask verify`.
