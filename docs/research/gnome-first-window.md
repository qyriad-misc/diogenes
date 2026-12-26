# The first GNOME window, looked at

As of **2026-12-25** (roadmap M1.K). GTK 4.24.1, libadwaita 1.10.0, under
`tools/headless-run --desktop gnome` (sway, software rendering, 1280×800). Verified by
experiment; what was run is at the end. The judgements are one engineer's, made by
looking at the captures, and nobody who uses GNOME every day has seen them.

![No archive open](../milestones/m1/gnome-empty-window.png)
![An archive](../milestones/m1/gnome-archive.png)

## Is it the plan?

`plans/gnome/outline.txt` against the captures in `docs/milestones/m1/` (`gnome-*`):

| Planned | Seen |
|---|---|
| 890 × 550 | 890 × 550 |
| title: the document, else the app | "Diogenes"; "plain.zip" |
| start: Open, icon, "Open" | the same |
| end, outermost first: main menu, jobs | the same; the jobs button is absent until there is a job |
| menu: Open… / Keyboard Shortcuts, About Diogenes | the same, with their keys ([capture](../milestones/m1/gnome-primary-menu.png)) |
| placeholder: icon, title, description, suggested button | the same; the description without its full stop |
| columns Name (icon, expands), Size 150, Modified 250 | the same; sorted by name |
| shortcuts: Open…, Quit, Keyboard Shortcuts, Close Window | the same ([capture](../milestones/m1/gnome-shortcuts.png)) |
| actions `app.` open, about, quit, shortcuts; `win.` open-entry, close | exactly these ([dump](../milestones/m1/gnome-exported-actions.txt)); `open-entry` disabled |
| Open asks with a file dialog, "Archives" / "All Files" | the portal's dialog, titled "Open", on "Archives" ([capture](../milestones/m1/gnome-file-dialog.png)) |

## Is it a GNOME app?

**The empty window: yes.** It has the shape File Roller's source describes (File Roller itself
was not run). What gives it away is the large grey symbolic icon, where File Roller names its
own.

**The window with an archive: nearly.** It is plain, but plain as GNOME is. What is wrong with it:

- **A folder has the icon of a file.** The list is flat until M5, and "folder" and
  "folder/stored.txt" stand beside each other as if both were files.
- **The heading "Size" is at the left of its column and the sizes at the right.** They read
  as belonging to different columns.
- **Modified is far too wide** at 250 px for "12/25/26 12:34", and the row ends in nothing.
- **There is little to do in it.** That is M1, and not the design.

The three doubts of `gnome-idiom-rules.md`:

1. **Open in the header bar.** It looks at home there. But with an archive open it is the *only*
   thing at the start of the bar, the place for what one does with what one is looking at,
   and it says "leave this for another". When Extract arrives, Open should go to the menu, as in
   the four first-party apps.
2. **Open three times on the empty screen.** Two are visible at once, and that is one too many: a
   faint icon in the corner beside a large blue button that does the same. It is untidy
   and does no harm.
3. **A popover for a listing.** Wrong, and worse than expected. For an ordinary archive the button
   was gone by the first capture, two seconds in; it can only flash. For 400 000 entries it was
   there while the list was still empty, and says of the work no more than the list will. And the icon, `content-loading-symbolic`, is three dots:
   it looks like a second menu and not like progress.

## A failed open looks like an empty archive

> **Not any more** (the same day, 0020 item 1): it has a page of its own in the list's place, folders
> and links have their icons, and the list has the keyboard focus when it appears. What follows is what
> was found first.
>
> ![Could not open](../milestones/m1/gnome-unreadable.png)
>
> The picture was taken again after the words lost the names of our parts (0024 item 3), and again after they were read
> as whoever opened the file (0026 item 6). A file that is not there says "A file could not be opened: No such file or
> directory (os error 2)." and what to check: seen on both desktops, 2026-12-26.

![Not an archive](../milestones/m1/gnome-failed-open.png)

This is the most important thing learnt. The plan has one place for a job: the popover. So the
words of a failure are there ([capture](../milestones/m1/gnome-failed-open-popover.png)), good words
with a remedy, behind three dots that nobody will press, above a list that says "nothing in
here". **The realiser cannot put it right without deciding something.** What is missing:

- a noun in the plan for a document whose listing failed (on GNOME surely an `AdwStatusPage` in
  place of the list, titled in the app's words, with the job's `what` and `remedy` under it and
  a way out). A `GnomeStatusPagePlan` cannot say it: its description is a declared message, not
  the job's words, and its condition is an observable with one value for the whole app
  (0017 item 2);
- a rule for how long a job's row stays. The plan's `JobsButton` is "shown only while there are"
  running jobs. The realiser keeps a failed one while its document is open, since the
  alternative is to lose it. That is a decision, and it should be the plan's.

The words themselves say "rust-zip: says it is not a format it reads", which names a
part of ours to a person who has never heard of it.

## Other things the plan does not say

| Fact | What the realiser does now |
|---|---|
| How small a window may become | nothing. `AdwBreakpoint` needs it, so a condition on width is logged and not executed |
| What has the keyboard focus when an archive opens | GTK's own choice |
| What a job's row holds besides its activity; how to cancel it | words and a bar; no cancel button, for it would need a name |
| What a notification says | not written. In M1 no job is without a window |
| Where an error of the file dialog itself, or a file with no path here, is told | the log |
| What starting the app again does while it runs | its window comes to the front |
| Which window a document takes | ruled since: `place_document`, by the plan's housing node (0021). See "Several archives" below |
| Which *kind* of document opened | the store does not say; with two kinds the realiser could not choose a scene |
| Who the developer is, for the About dialog; the full text of the licence | left out; the SPDX expression alone |

## What the toolkit does

- **A NUL in an entry's name ended the process** (`tests/corpus/zip/name-hazards.zip`): `glib`
  0.22.11 panics on one (`GStrInteriorNulError`), and a panic in a callback from GTK aborts. **Fixed
  the same day**: every string an archive had a hand in goes through
  `diogenes_store::legible_text`, and `apps/archiver/gnome/tests/corpus.rs` opens the whole
  corpus. What a label does with such names: `gnome.md` §8.4.
- `AdwStatusPage:description` is Pango markup and `:title` is not. The first is escaped.
- GTK has no licence constant for the EUPL.
- The file dialog under `headless-run` is `xdg-desktop-portal-gtk`'s, a GTK 3 window. In GNOME it would
  be Files'. The app logs `Failed to load …/gtk-3.0/bookmarks` four times where that file does not
  exist: GTK's, and harmless.
- The About dialog shows a broken image until the app's icon is installed.

## What was run

`archiver-gnome`, a debug build, with nothing; with `plain`, `dup`, `name-encodings`, `links`, `zip64`
and `methods` from the corpus (the names of the rows in the accessibility tree are those of
`tests/corpus/expected/rust-zip.txt`, without the final `/` of a folder); with `not-a-zip.zip` and
with a file that does not exist; with a zip of 400 000 entries, left to finish, and closed while
it was listing. Over `org.gtk.Actions`: `open`, `about`, `shortcuts`, `quit`, `close`. The portal's dialog
was cancelled, and then answered with a path (typed with `wtype`, its button pressed through
AT-SPI): the empty window took the archive. A second process with another file gave a second window
in the first process; with the same file, no third. Closing one window left the other; closing
the last, and Quit, ended the process with status 0. There was no critical from GLib in any but the
one that aborted.

**Not run:** Mutter or a GNOME session; a Flatpak; a screen reader; a real pointer on any of it;
the window at other sizes.

## Several archives (0021), looked at

As of 2026-12-25; GTK 4.24.1, libadwaita 1.10.0, sway, no Mutter. The staged debug build, with files of
the corpus copied to one directory. "From outside" is a second start of the program with files as its
arguments, which GApplication hands over as one `open`. In the window: Ctrl+O from `wtype`, the
path typed into the portal's dialog, its Open pressed through AT-SPI (Return in its location field did
nothing). Windows were moved apart with `swaymsg` for the pictures.

| Done | Seen |
|---|---|
| Started with nothing; `plain`, `times` and `methods` from outside in one request | [three windows](../milestones/m1/gnome-three-from-outside.png): the empty one took `plain`, the others got one each. In front is `times`, the second, and not the last |
| Open `links` from the window of `plain` | [a window of its own](../milestones/m1/gnome-open-from-occupied.png), in front; `plain` stays |
| Open `times` from the window of `not-a-zip` | [that window](../milestones/m1/gnome-open-from-failed.png), at the same place and size, now has `times`. The page is gone and nothing of it is left |
| Open `plain`, which is open, from the window of `links`; and again from outside | [no other window](../milestones/m1/gnome-open-again.png). It is **not** raised here: see below |
| An empty window has its file dialog open; `plain` from outside; then `links` chosen in the dialog | `plain` has [a window of its own](../milestones/m1/gnome-outside-while-asking.png), and `links` came into the window that had asked |
| The same, and the dialog cancelled | the empty window stays, with "No Archive Open" |

**What looks wrong, or is not known:**

- **Which of several new windows is in front.** They are presented in the order of the files, and GTK 4.24
  maps them in the reverse order: in five runs with three files and two with four the first of the
  *new* windows was in front. In File Roller it would be the same function (`gtk_window_present` for
  each). Not looked at under Mutter.
- **An archive that is open already is not raised in this session.** The app asks: `WAYLAND_DEBUG` shows
  `get_activation_token`, `set_serial(0, …)` and `activate`. Sway declines, with
  `focus_on_window_activation focus` too, as a compositor may for a request without an input event.
  From a file manager in GNOME the request comes with a token of the click. Not seen there.
- **The empty window went blank** when a document opened beside it, because "nothing is open" was said of the
  app. Settled the same day (0025): see the next section.
- Three windows for three files is the ruling, after File Roller. Under sway all three come up at the same
  place, one over the other, and nothing shows that there are three. Mutter places them itself.

## Each window by its own document, and an archive in doubt (0025, 0024), looked at

As of 2026-12-25; the versions and the staged debug build of the section above, on an output of 1400 × 900. The states are from
`org.gtk.Actions.Describe` on each window's object; buttons were pressed through AT-SPI; what is shown is from the
accessibility tree and the captures. `nothing-whole.zip` is `two-directories.zip` with byte 29 of each directory record set to
0xff, so that none of its contents is whole.

| Done | Seen |
|---|---|
| `plain.zip` and `two-ends.zip` opened together | [two windows](../milestones/m1/gnome-commands-by-window.png). `win.open-anyway` is disabled in the first and enabled in the second. The second has the [page of a refusal](../milestones/m1/gnome-disputed.png), with "Open…" in blue and "Open Anyway" under it |
| "Open Anyway" pressed | [the list](../milestones/m1/gnome-opened-anyway.png) of the reading that is preferred, one file, under a banner without a button. The action is disabled in both windows; the first window did not change |
| The same file opened again from outside | nothing is read again; the banner stays |
| Its window closed, and the file opened | the page of a refusal again, with both buttons |
| `count-too-small.zip` | [its files at once, under the same banner](../milestones/m1/gnome-in-doubt.png) |
| `nothing-whole.zip` | the page, "Open…" alone, no word of opening it anyway, and the action disabled |
| Started with nothing; its file dialog opened; `plain.zip` from outside; the dialog cancelled | [the empty window](../milestones/m1/gnome-empty-beside.png) says "No Archive Open" beside the full one |

- **Found on the way.** After "Open Anyway" the header bar kept the three dots, and behind them the refusal that was no longer so.
  Mended (`StoreView::is_overtaken_listing`), and looked at again.
- **The banner is bold and grey**, which is libadwaita's. It is as wide as the window and does not look like a warning. That is what
  a banner is for, "persistent states"; whether anybody reads it is not known.
- On the page of a refusal the button in blue leads to *another* file. For somebody who wants this one, the plain button is the
  one they need. That is the ruling, and it reads as meant.
- **Not looked at:** a dark style, Mutter, a screen reader. No key was pressed: that Tab reaches the second button is GTK's.
