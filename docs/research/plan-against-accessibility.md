# Can a plan be compared with an accessibility dump?

As of **2026-12-25** (roadmap M1.P; the question is 0001 Deferred 1). GTK 4.24.1 and
libadwaita 1.10.0; Qt 6.12.1 and KDE Frameworks 6.33.0 under a nested KWin 6.6.6;
at-spi2-core 2.62.1; all in `tools/headless-run`. Verified by experiment, except where it
says "read": `cargo xtask verify gnome` and `cargo xtask verify kde` in the Nix dev shell,
and the two probes named below. How each comparison is made is in `xtask/src/verify/`.

## The answer

**What is there, what it is called and in which order: yes, on both. What it looks like:
no, on neither.** The words, order and grouping of nearly everything the M1 plan puts in
the window can be held against the running app without a person. Icons, emphasis, column widths and
the frame around a KDE window cannot, and need the screenshot.

The dump alone is not enough on either. GNOME's menu can only be told by a second thing
the bus says (keys), and KDE's words are KDE's, so they stand in a table in `verify`: the plan
does not have them. Neither platform needed a hook in the app or a special build.

**And a tree that agrees with the plan is not yet a window that works.** The review of the same
day broke the app on purpose and found seven ways in which every comparison still passed; see
"What it did not notice".

## Node by node

"Exact" means: a difference in it fails `verify`, and nothing else does.

| In the plan | GNOME | KDE |
|---|---|---|
| exported actions | exact, `org.gtk.Actions.DescribeAll`, at the application's path and the window's; one that is always possible may not be disabled | exact, `org.kde.KMainWindow.actions`, and `actionIsEnabled` for each |
| window title and first size | exact: name and extents of the `frame` | the same |
| header bar, toolbar | exact, with order: the buttons left and right of the title | exact for buttons, with order; a line and a space are both `filler` |
| the bar as such | **has no role.** It is found as the smallest thing that holds the title and the button described "Close the window" | role `tool bar`; `menu bar` |
| a menu's items | **built when opened**, and then **without names** (below). Number, lines, order and keys are exact | in the tree **before** it is opened, hidden ones too: words, lines and order are exact |
| the words | the plan's; the accessible name is the tooltip for an icon button | the plan's for the app's own actions; KDE's for the rest, from a table |
| an access key, an accelerator | in the menu: `keyshortcuts`, an attribute | not compared |
| the placeholder | exact: title, description, button | exact: heading, explanation, button |
| a column | exact: the cells of the first `table row` | exact: `table column header` |
| a row | exact: `table row`, named after the entry; its size below 1000 bytes, where the words are certain | **no accessible for a row.** The cells follow one another; the first of every three is the name; sizes below 1024 bytes |
| the file dialog of an action that asks | title, accepting button, both filters. It is the portal's window, in the portal's process | title, and that it is KDE's and not Qt's own |
| rows beyond the window | not tried: `verify` refuses more than the dump's 40 children | all of them are children; the dump shows the first 40, so 13 rows of three columns |
| a control that shows only sometimes | absent, so absence is allowed for (the jobs button) | hidden, and marked so |
| whether the menu bar shows at first | – | exact: `not-showing` |
| icon, emphasis, column width, priority on a toolbar | **nothing** | **nothing** |
| the window's frame | part of the window: the close button is in the tree | KWin's: **nothing** in the tree; that there is one shows in the picture being higher than the window |
| hamburger menu | – | **out of reach** (below) |
| gathering, jobs, consequences, effects of an action | not a matter of what is on the screen; not tried | the same |
| `because` | nothing, of course | the same |

## Four things that were in the way

1. **GTK gives the items of a popover menu no accessible name.** The dump has three
   `menu item`s without one. Each is `labelled-by` something that AT-SPI calls `invalid`.
   Read, GTK 4.24.1, `gtk/gtkmodelbutton.c` 1546: the item's label is made with the role
   `presentation`, and `gtk/gtkatcontext.c` 1261 prohibits a name to that role. I think that is the cause,
   and did not prove it. **It also means that Orca may have nothing to read there**; not
   tried, and worth trying and reporting to GTK. What does tell the items apart is the
   attribute `keyshortcuts` ("Control+O Alt+o"), which holds the access key; the plan
   gives each item of a menu one of its own. `xtask/src/verify/menu-items.py` reads it,
   because `tools/headless/a11y-dump.py` does not print attributes. If GTK names the items one
   day, `verify` compares the names.
2. **KDE's Help actions have no object on the bus**, though the collection lists them.
   `QAction::text` can be read for the other eight of KDE's (`…/actions/file_open`); for these six only
   `org.kde.KMainWindow.actionToolTip`, which is the text less its ellipsis. The table has
   what the menus of KDE Frameworks 6.33.0 say.
3. **"Show Toolbar"** is in KDE's Settings menu and in no collection. It is allowed for by
   name, and is the one such exception.
4. **Qt opens no menu without a click.** `activateAction hamburger_menu` answers `true`,
   and the log says "Failed to create grabbing popup … that parent window has received
   input". The button has the accessible action "Show Menu" only after that, and the menu
   never appears in the tree. The menu bar is not concerned. GTK opened its popover through the
   accessible action `click` and drew it.

Two smaller ones: the nested KWin is on the accessibility bus as an application of its own;
and names are not escaped in the dump, so an entry with a line break in its name cannot be read
from it. `verify` says which line and counts it as not checked.

## What it implies

- **0001 "Revisit if" counts special cases.** So far there are three: how a GTK header bar is
  recognised, the keys in place of names, and "Show Toolbar". Two tables repeat KDE's words
  (the titles of the standard menus, which no interface has, and the standard actions).
- **"The app matches its plan" is mechanical for structure and words, and not for looks.** A wrong
  icon passes on both platforms, so a person still has to open the screenshots. `verify`
  prints for what, every time it runs.
- **A comparison has to be able to say that it was not made.** Three of the four obstacles above first
  showed as an empty list, which would have compared equal to nothing. `NOT CHECKED` fails
  the command.
- **It does fail when it should.** With the realisers spoilt on purpose (every header button
  labelled "Unlock"; KDE's Close left out and its menu bar shown), both commands named each
  of these and exited 1. The unspoilt app disagreed with its plan nowhere.
- **A pass says little of behaviour.** `verify` opens GNOME's menu, activates what asks for a
  file, and quits. For M3.J: the dialogs that the actions present are ordinary windows once
  shown, and the bus can show them.

## What it did not notice

2026-12-25, a review. Each line is one change to the app or its surroundings, and a run of
`cargo xtask verify` before and after `verify` was mended. "Said" is a difference that names the
thing.

| Broken on purpose | Before | Now |
|---|---|---|
| an action not exported (GNOME `quit`, KDE `open-entry`) | said | said |
| a button's words; a button on the other side (GNOME) | said | said |
| the app exits before its window, or while it is looked at | said | said |
| the installed `.rc` lacks an action, or is not there (KDE) | not tried | said, and by the app itself |
| `plans/` edited by hand, the `.rc` too | said, before anything is built | said |
| **`grim` writes a white picture, or none** | **passed** | said |
| **Open does nothing when it is activated** (both) | **passed** | said |
| **Open is disabled** (KDE) | **passed** | said |
| **KDE's Open is called "Unlock"** | **passed**: the words were asked of the same app | said |
| **every size in the list is wrong** (KDE; GNOME) | not tried; no code compared it | said |
| **the toolkit prints a critical** (GNOME) | **passed** | said |
| **no nested KWin, so no title bar** | not tried; the wrapper only noted it | said |
| **`CARGO_BUILD_TARGET` is set**: Cargo builds elsewhere, and the last build is staged | **passed** | said |
| the app aborts when it is asked to quit (KDE) | not tried; nobody asked it to | said |
| **an item of GNOME's primary menu is called something else** | **passed** | **passes** |

The last one has no remedy here: GTK gives those items no name (1, above). The unit test
`a_menu_is_the_one_planned` in `diogenes-realise-gnome` holds the menu's model to a plan.

Two things about what the checks rest on. **A `GtkLabel`'s extents are some pixels off** ("@0,76
456x18" for words drawn from 85 to 100), which the comparison with the picture survives because it
asks only that something is drawn there. **What an app prints is a surface like the others**: KDE's
realiser says there that its `.rc` is of another version, and KXmlGui that it found none. Eight
kinds of line are known to come from the session (`session_noise` in `xtask/src/verify/kde.rs`),
one of them only until there is a `.desktop` file, and the store's note on a slow update from a
busy machine. GNOME's app prints nothing.

## On a hosted runner

Run 51815705985 of `.github/workflows/linux-desktops.yml`, on `ubuntu-latest`,
nothing cached. **The nested KWin starts there** and all 38 comparisons pass. The first try,
so nothing had to be worked around.

| | GNOME | KDE |
|---|---|---|
| install Nix | 4 s | 3 s |
| download the dev shell (`/nix/store` is then 6.4 GB) | 62 s | 64 s |
| download the Rust toolchain | 20 s | 17 s |
| `cargo xtask verify`, compiling everything | 110 s | 80 s |
| the whole job | 3 min 24 s | 2 min 52 s |
| `target/build/<target>`, `target/stage/<target>` (line tables only, not incremental) | 725 MB, 36 MB | 382 MB, 25 MB |

In the sandbox, with full debug information: 1.5 GB and 120 MB; 989 MB and 63 MB. When
nothing has to be compiled, one `verify` takes 13 to 21 s for GNOME and 16 s for KDE. (Some 10 s
more since it opens the file dialog.)

**The pictures differ in one thing, and it is the dev shell's.** KDE's window with an archive is the same
to the byte. In GNOME's, a `.txt` file has the icon of any file, and in the sandbox
that of a text. The dev shell has no `shared-mime-info`: its merged prefix has a `share/mime` without a
database, and in the sandbox GIO finds the one of the *host*, at the end of `XDG_DATA_DIRS`.
KDE is spared, I suppose because Qt carries a copy of its own. No comparison
could see this; it took the two screenshots. **Since then the dev shell has the package** (what an
installed app needs of it: `gnome.md` §8.3).

## What 0009 cannot express

Met while writing `resolve_build` and `targets/`:

- `resolve_build(host: BuildHostOs, …)` knows a host's system and not its processor, so
  the row "Linux x86_64 → Linux aarch64: Delegated" of its D10 cannot come out of it.
  `xtask stage` compares the processor itself.
- Evidence is of a (host, target, *deliverable*). What M1 runs is the staged tree, which is
  no deliverable. `targets/evidence.toml` leaves the field out for it.
- An answer that nobody has worked out yet had no word; `BuildRoute` and
  `BuildStepDisposition` have a variant `NotYetResolved` until the last row is written.

## Not checked

A real GNOME Shell or Plasma session; a screen reader; a right-to-left layout or another
language (`verify` compares English words); a window whose size the user has changed; two
windows at once.
