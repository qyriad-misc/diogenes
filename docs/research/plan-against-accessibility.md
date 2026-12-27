# Can a plan be compared with an accessibility dump?

**The whole plan is, since 2026-12-27: "The whole plan, by one matcher", at the end, which has the special cases that it takes and the verdict that 0001 "Revisit if" asks for.** What
comes before it is the first form, of single comparisons written one by one, and is still run.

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
   gives each item of a menu one of its own. `xtask/src/verify/menu-items.py` reads it, and
   since 2026-12-27 `tools/headless/a11y-dump.py` prints it (`keys=`). If GTK names the items one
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

# The whole plan, by one matcher

As of **2026-12-27** (roadmap M3.J). GTK 4.24.1 and libadwaita 1.10.0 under sway 1.12; Qt 6.12.1 with KDE Frameworks 6.33.0, and Qt 6.11.3 with 6.26.0, under a nested KWin; at-spi2-core
2.62.1. Verified by experiment: `cargo xtask verify gnome` and `cargo xtask verify kde`, whole, and what is under "Where it goes red".

## How it works

`xtask/src/verify/against_plan.rs` does not know the plan's types. It reads a plan as the tree that `databake` writes (as `plan --explain` does), and so finds every label and
every message in it, with where it is, which action it invokes and what the plan has it wait for (`shown_when`, `when_disabled: Hidden`, `initially_visible`). Two questions:

1. **Is what is planned there?** A *surface* is a piece of the plan and the accessible that is to be it: the window, a menu, a dialog. Each thing of the piece with words has to be in the
   accessible: with that name, in a role that the toolkit gives such a thing, in the plan's order, with its keys where the toolkit tells them, and enabled exactly if its action is by
   what the bus says at that moment. A control there that nothing in the piece accounts for is a difference too. Two runs on each desktop go through the window without an archive and
   with one, one row selected and several, searching, with nothing found, and through each menu and each dialog that an action presents or asks with. Dialogs that come by
   themselves (a job's questions, refusals, toasts) are found by their headings in the captures of *all* runs, and compared as wholes.
2. **Is what is there planned?** Every name and every description in every capture of every run, hidden or not, has to be something that the plan says, or a special case. What the engine
   says of a failure is not in the plan, and has to be a text in the sources of a crate without widgets: so "the engine said it" is no excuse for a realiser.

And Tab is pressed until it comes round, which shows what no key leads to.

A label that somebody adds to a plan type tomorrow is found by itself, and then `verify` and a unit test say that it wants a row in `SHOWN_AS`. Nobody can add one unnoticed.

## What it takes beside the plan

Printed by each run, with how often each was needed; one reason is one special case, for however many kinds of thing. The tables are in `against_plan_gnome.rs` and
`against_plan_kde.rs`.

| | GNOME | KDE |
|---|---|---|
| kinds of thing with words in the plan, each with its role in the tree | 124 | 106 |
| **the toolkit tells it otherwise** than it was told it | 5 | 6 |
| the toolkit's own words | 6 | 16 |
| what comes at run time | 6 | 7 |
| **when it shows is said in prose**, in the documentation of the plan's type, and not in the plan | 34 | 24 |
| what still needs a pointer | 1 | 1 |
| known faults | 0 | 0 |
| **special cases** | **52** | **54** |

The table of roles is the toolkit's vocabulary and no special case: a `GtkButton` is a `button` wherever it stands. The special cases, whole:

### GNOME

| | Special case | Why |
|---|---|---|
| Toolkit changes it | rows and cells are named by what is in them | GTK computes the name of a container from its content, one after the other |
| | the button for jobs is described by its rows | GTK describes a button by the popover it opens, whose rows have one text on the label and on the bar |
| | items of menus have no name | GTK gives them none, so each is known by its access key (docs/research/plan-against-accessibility.md, 1) |
| | Tab passes the titles of the columns by | `GtkColumnView` lets its header have no focus (gtkcolumnview.c). What a click there does, the menu "Sort" and the dialog "Visible Columns" do by keys (0056) |
| | GnomeKeepBothPlan.placeholder | GTK tells of an entry's placeholder only if the entry has no name |
| Toolkit's words | keys | the dialog of shortcuts has the plan's keys in GTK's words, whole and one by one. That they are the plan's is compared |
| | the search in the dialog of shortcuts | libadwaita brings it |
| | the About dialog | libadwaita words the ways to its pages |
| | the desktop portal's file dialog | it is another process, to which the app gives a title, a button and filters |
| | a toast's close button | libadwaita words it |
| | the window's own close button | libadwaita words it, and gives it its description |
| Run time | the app's identity | its name, and in the About dialog who made it, are the definition's, to which the plan refers (AppIdentityDeclaration) |
| | the document's name | a window and the first button of its path are titled with the document, and a job's report and the properties have the archive under their title (GnomeWindowTitle::DocumentElseApplication, GnomePartRealisation::PathBar, GnomeJobReportPlan::subtitle) |
| | cells | what the entries of the archive are called, their sizes and times |
| | values of facts | a fact's value stands under its title, and comes from the archive |
| | a folder on the disk | a leftover is told with the places it is in (GnomeLeftoverRowPlan) |
| | what the engine says | why something failed, and what can be done about it, is written where it fails. The plan says where it stands, and the text has to be in the sources of a crate without widgets |
| Only in prose | the rows of the dialog for columns | there is a row for each column but the first, with a switch called as the column and the same two buttons on each (GnomeColumnChooserPlan). `columns-by-keys` compares which they are |
| | several texts in one label | a row of a taken name has a line for each fact, an end a sentence for each class, and a doubt which job it is above what it says: the documentation of GnomeNameTakenPlan and GnomeJobEndingWords says so |
| | [JobsButton] | the button for jobs is there only while there is a row (GnomeHeaderControl::JobsButton) |
| | GnomePartRealisation::UtilityPane.several_selected | the heading of the pane is for several selected things |
| | GnomeFactRowPlan.title | a fact without a value has no row (GnomePartRealisation::PropertyRows). `facts` compares which they are |
| | GnomeEmptyListPlan.document (and 1 more) | the page of a list with nothing in it has one title for the archive and one for a folder (GnomeEmptyListPlan) |
| | GnomeUnreadablePlan.incomplete | the banner over an archive that was read in part is not there with the page for one of which nothing was (GnomeUnreadablePlan) |
| | GnomeFileFilter::Documents.all_files_label | the second filter is in a list that is closed |
| | GnomeSettingChoicePlan.label | a row shows the choice that holds, and the others in a list that is closed. `settings` compares which one it is |
| | GnomeSettingsPlan.locked | a row says that an administrator has set it only if one has (GnomeSettingsPlan::locked) |
| | GnomeSettingsPlan.no_storage | the banner over the settings is there while nothing can be stored (GnomeSettingsPlan::no_storage) |
| | job_questions.name_taken.dialog.body | after a name that cannot be, the body is what the engine says of it (GnomeNameTakenPlan) |
| | GnomeKeepBothPlan.name | the field for a new name is in an expander that is closed at first (GnomeKeepBothPlan) |
| | GnomeKeepBothPlan.response | while the expander is open, the response that replaces has these words (GnomeKeepBothPlan) |
| | GnomeJobPasswordPlan.body_after_a_wrong_one | a password was tried |
| | GnomeGoAheadPlan.body_of_one (and 3 more) | which of the texts for going ahead is put follows from the job's doubt and its numbers (GnomeGoAheadPlan) |
| | GnomeJobPresentationPlan.one (and 14 more) | which line a job's row has is the job's state, field by field in the documentation of GnomeJobRowPlan |
| | GnomeJobEndingWords.completed (and 20 more) | an end is told by a sentence for each class of things that there was one of (GnomeJobEndingWords) |
| | GnomeJobToastPlan.folder_not_shown | a folder could not be shown, which GTK says after somebody has asked for it (GnomeJobToastPlan) |
| | GnomeRefusalsPlan.one (and 7 more) | which heading and which lines an alert has follows from what was refused (GnomeRefusalsPlan) |
| | GnomeNoStorageWords.app_is_incomplete (and 2 more) | it is in the banner over the settings while nothing can be stored, by the reason (GnomeNoStorageWords) |
| | parts[entry-list] | a list is there while there is a document to list |
| | realised_as.columns[ | a page “in place of the rows” is in place of the titles of the columns too (GnomeNothingFoundPlan, GnomeEmptyListPlan): not said there |
| | ].sections[ | what is in a submenu is there once that has been opened, in place of the menu it is in (GnomeSubmenuPlan) |
| | realised_as.chooser (and 1 more) | the dialog for the columns is there when somebody has asked for it (GnomeColumnChooserPlan) |
| | parts[location] | the path stands in place of the title while a document is open (GnomePartRealisation::PathBar) |
| | parts[filter] | the search bar is there once its action or typing has revealed it (GnomePartRealisation::SearchBar) |
| | realised_as.nothing_found | its page is for a filter that finds nothing (GnomeNothingFoundPlan) |
| | parts[details] | the pane is there once somebody has asked for it, and only its toggle's state has that |
| | parts[unreadable] | its page is for an archive that could not be read, which the store says (GnomeUnreadablePlan) |
| | parts[in-doubt] | its banner is for an archive that contradicts itself, which the store says (GnomeInDoubtPlan) |
| | GnomeAlertResponse.label | while the expander is open, the response that replaces has the words of GnomeKeepBothPlan |
| | GnomeAlertDialogPlan.heading | the question whether to go ahead has other words for each doubt (GnomeGoAheadPlan) |
| | GnomeAlertDialogPlan.body | a question has another body for each doubt, for one thing, and after a wrong answer |
| Needs a pointer | how wide a column is | its edge is dragged, and no key does that in any app that was read (0056 Deferred 3) |

### KDE

| | Special case | Why |
|---|---|---|
| Toolkit changes it | titles end in the app's name | KDE puts it after whatever a window is titled (KMainWindow::setCaption; QGuiApplication::applicationDisplayName) |
| | no ellipsis on a tool bar | Qt takes it off what a tool button says (QAction::iconText) |
| | one way to invoke something | Qt tells of an item's shortcut if it has one, and else of its access key, so the other of the two is not compared |
| | Tab passes the titles of the columns by | `QHeaderView` has no focus of its own (`setFocusPolicy(Qt::NoFocus)` in qheaderview.cpp). What a click there does, and its menu, the View menu's “Sort By” and “Show Additional Information” do by keys (0056) |
| | .context_menu. | a menu that opens by itself is on the screen and not in Qt's tree: only one that belongs to a menu bar or a button is |
| | KdeHamburgerMenuItem::Action | KHamburgerMenu fills its menu when it is shown, and Wayland shows no menu to an app that has had no click |
| Toolkit's words | a file dialog | KIO's, to which the app gives a title, a button and types of file |
| | the dialog for a taken name | KIO::RenameDialog has all of its own words, and the plan names it |
| | KDE's window for a job | KWidgetJobTracker shows a job where Plasma does not, in its own words but for the job's |
| | the job under the list | KStatusBarJobTracker has a button of its own, and says so of a job that stands still |
| | buttons of KDE's dialogs | the plan names a standard button or a class that has it, and KDE words it |
| | the group in a message box with a list | KMessageDialog titles its list |
| | the title of a box about an error | KMessageBox has one for a box without (KdeRefusalsPlan says so) |
| | the dialog for shortcuts | KShortcutsDialog is KDE's. What it has of the commands for columns, `columns-by-keys` compares |
| | the dialog of the settings | KConfigDialog has its title, and a search among its pages |
| | a message in a window | KMessageWidget says of what type it is, and has a button that closes it |
| | the buttons of a dock | QDockWidget has two of its own |
| | the buttons of a row of tabs | QTabBar has them for more tabs than fit, and hides them |
| | titles of KDE's menus and tool bars | the plan leaves them to ui_standards.rc by naming the menu (STANDARD_MENU_TITLES in `kde`) |
| | “Show Toolbar” | KXmlGuiWindow puts it into the menu for a window with a tool bar, in no collection, so no plan can name it |
| | hints of KDE's own actions | KStandardAction describes what it makes, and the plan names those |
| | KDE's dialogs about the app and itself | KAboutApplicationDialog and KAboutKdeDialog, which the plan names by their actions |
| Run time | the app's identity | its name, and in the About dialog who made it, are the definition's, to which the plan refers (AppIdentityDeclaration) |
| | the document's name | a window and its tab are titled with the document, and the tab's hint is where it is (KdeWindowFrame::XmlGuiWindow, KdeHousing::Tabs) |
| | cells | what the entries of the archive are called, their sizes and times |
| | values of facts | a fact's value stands beside its name, and comes from the archive |
| | what a job works on | the archive's name stands beside what the job does |
| | what the archive calls a thing | an item of a report has it in its first line (KdeJobReportPlan) |
| | what the engine says | why something failed, and what can be done about it, is written where it fails. The plan says where it stands, and the text has to be in the sources of a crate without widgets |
| Only in prose | a colon after what stands in front of something | the realiser adds it, says the documentation of KdeFactPlan; of a job's labels it is KDE's window that does, and of a setting's nothing says so |
| | the directions of a sort are worded by its column | while there is a list they have the words of the column that it is sorted by (KdeColumnPlan::sort_words). `columns-by-keys` compares those of two |
| | several texts in one label | a message has its heading, what happened and what can be done in one label, and an item of a report the thing and why: the documentation of KdeUnreadablePlan and KdeJobReportPlan says so |
| | KdeToolBarMenuPlan.actions | the menu of a tool button is in the tree of the button, and shown when that is opened |
| | realised_as.empty.text | what is said in an empty view is there if the archive has nothing in it (KdeTreeViewPlan::empty) |
| | realised_as.nothing_found.text | what is said in an empty view is there if the filter finds nothing (KdePartRealisation::FilterBar) |
| | KdePartRealisation::InfoPanel.several_selected | the heading of the panel is for several selected things |
| | KdeFactPlan.label | a fact without a value has no row (KdeFactPlan). `facts` compares which they are |
| | KdeUnreadablePlan.heading (and 2 more) | what is said of an archive that could not be read is there if it could not, which the store says (KdeUnreadablePlan) |
| | KdeUnreadablePlan.incomplete | the message over an archive that was read in part is not there with the one for an archive of which nothing was (KdeUnreadablePlan) |
| | KdeTabMenuItem.label | the menu of a tab is there once somebody has opened it |
| | KdeSettingsPlan.locked | a row says that an administrator has set it only if one has (KdeSettingsPlan::locked) |
| | KdeSettingsPlan.no_storage | the message over the settings is there while nothing can be stored (KdeSettingsPlan::no_storage) |
| | KdeNameTakenPlan.title (and 1 more) | a name is refused in a box of its own, before this dialog (KdeNameTakenPlan) |
| | KdeJobPasswordPlan.prompt_for_entry (and 2 more) | an entry is locked, or the whole archive, or the last password was wrong (KdeJobPasswordPlan) |
| | KdeGoAheadPlan.text_of_one (and 3 more) | which of the texts for going ahead is put follows from the job's doubt and its numbers (KdeGoAheadPlan) |
| | KdeJobPlan.activity (and 8 more) | what KDE's window for a job says is the job's state (KdeJobPlan, KdeJobQueuedWords) |
| | KdeJobEndingsPlan.left_out_one (and 17 more) | an end is told by a sentence for each class of things that there was one of (KdeJobEndingsPlan) |
| | KdeRefusalsPlan.line (and 13 more) | which text a box has follows from what was refused (KdeRefusalsPlan) |
| | parts[entry-list] | a view is there while there is a document to list |
| | parts[filter] | the line for a search is there once its action has shown it (KdePartRealisation::FilterBar) |
| | parts[details] | the panel is there beside a document, until somebody puts it away (KdePartRealisation::InfoPanel) |
| | parts[in-doubt] | its message is for an archive that contradicts itself, which the store says (KdeInDoubtPlan) |
| | KdeMessageBoxPlan.title (and 1 more) | the question whether to go ahead has other words for each doubt, and for one thing (KdeGoAheadPlan) |
| Needs a pointer | how wide a column is, and which stands before which | an edge or a title is dragged, and no key does that in any app that was read (0056 Deferred 3) |

## The verdict on 0001 "Revisit if"

> The accessibility-dump comparison of open item 1 needs per-control special cases on two platforms. The "oracle" argument for this ruling is then weaker than claimed and the cost
> comparison with run-time resolution should be redone.

**It does need them, on both platforms, and few are of the kind that was feared.** What 0001 claims for the plan is that it can be held against the app by a machine. For *what is there, what it
is called, in which order, under which keys and whether it can be used* that holds, without a rule for a single control: no special case names an action, a column, a fact, a setting or a menu item of the
archiver. (A few know a place by its title: "Location" and "Details" on GNOME, "Information" and "Properties for …" on KDE. If the plan changes one of those, the comparison fails until the table follows.) What is
special goes by kinds of thing:

- **What toolkits do** (the first two rows) is what any comparison with a running app would need, however its plan was made. Resolving at run time would not spare one of them.
- **When things show** is the weak place. The plan has "the first of these pages whose condition holds" as data, and most other conditions as sentences in the documentation of a type:
  that the pane has a heading for several things, that an end has a sentence for each class, that a page takes the place of the rows. 0001 D3.2 (amendment 29) counts those sentences as part of the plan. A machine cannot
  read them, so each had to be said again in `verify`, and **where the row says "perhaps" the matcher does not notice that a thing is missing**, only that it is wrong. That is 55 kinds of thing of 110 on GNOME and 42 of
  88 on KDE, nearly all of them the lines of a job. The hand-written scenarios cover those, one by one.

So the oracle is real for structure and words, and for state it is as good as what the plan has as data. That speaks for moving conditions into the plan (a closed set of facts about a job
or a selection, as `GnomePlanCondition` is for widths), and not for resolving at run time, which would have the same sentences. **My answer to the question: the ruling need not be reopened. If it is, then for
the prose, and not for the oracle.**

## What it found

| | Where | |
|---|---|---|
| **KDE's realiser has seven sentences of its own** for why a setting could not be saved: "“…/diogenesrc” cannot be changed", "there is no room left on the disk", … | `why_not` and `finish` in `crates/diogenes-realise-kde/src/settings/storage.rs` | GNOME's plan has a text for it (`GnomeRefusalsPlan::setting_not_written`), KDE's has none. The reasons differ at run time, so it wants a noun in the plan. Not mended |
| **On KDE no key leads to the button of the page without an archive.** Tab, Space: nothing. Nothing in that window has the keyboard at all | `new_action_button`, used in `crates/diogenes-realise-kde/src/page.rs` | Mended by M3.AA, and it was more than that: `QTabWidget` has its bar for a focus proxy, and while that is hidden Tab stops in front of it (`docs/research/kde-binding.md`, "Traps"). So the list was not reached from the toolbar either, and "Tab comes to no button of a QToolBar", which stood in the table above, was wrong |
| "Details…" is "Details" on KDE's message for a job's end | the plan: `job_endings.message.details`; Qt takes the dots off what a `QToolButton` says | known before; found by itself |
| no key leads to the titles of the columns, on both | – | known before; found by itself, by Tab |
| "nothing found" and "Folder is Empty" take the titles of the columns away too on GNOME; the documentation of the plan says "in place of the rows" | `GnomeNothingFoundPlan`, `GnomeEmptyListPlan` | the sentence or the window should change. KDE's says that the view keeps its header, and it does. **Mended on 2026-12-27 (M8.Both-a):** the sentence says so now |
| `KAcceleratorManager` puts an access key into a title | – | not there any more; "&Information" would be a name that nobody planned |

Two things about the toolkits, found on the way:

- **Qt does not put a menu into the tree that opens by itself.** The list's menu is on the screen (`menu-of-a-row.png`) and nowhere in the dump, with both Qt versions. A menu of a menu bar or of a button is there. I
  suppose that a screen reader hears of it by its events; not tried.
- **GTK 4.24.1 prints `gtk_at_context_set_accessible_role: assertion '!self->realized' failed`** when a widget that has a `GtkPopoverMenu` goes back into a window, if that menu was open before while somebody read
  it through the accessibility bus. The backtrace is GTK's own (`gtk_popover_menu_root` → `gtk_viewport_root` → `gtk_widget_root_at_context`), with `adw_overlay_split_view_set_content` at its root. Nothing
  was seen to be wrong after it. Open the list's menu, dump, Escape, go into an empty folder and out again.

## Where it goes red

| Broken on purpose | How | Said |
|---|---|---|
| KDE's realiser calls the page without an archive "Nothing here yet" | in the realiser, built and run | the plan's heading is missing there; and "Nothing here yet" is a label that nobody planned, in each capture |
| KDE's realiser gives the search no placeholder | the same | missing, while searching and with nothing found |
| a label is changed in a copy of GNOME's plan | unit test, on a real dump | the plan's words are missing, and the button that is there is one too many |
| a control has gone from the dump; a node has gone from the plan | unit test | either |
| a label, or a hint, that the plan does not have | unit test | "which neither the plan nor a special case has" |
| a control is insensitive and its action enabled; the other way round; an action is disabled whose button should then go | unit test | each |
| two buttons change places | unit test | "the other way round" |
| captures of an older build, in which KDE's "Extract…" was "Extract To…" | by chance | a menu item that nobody planned |

One special case hid a difference until a test found it: GTK's way of naming a container after its content also excused a button too many. It now needs two texts to be one.

## What it does not see

- Everything that no run has on a screen: `verify` lists those words of the plan at its end, by kind. Among them are a password's question, a job that waits behind others that are paused, and what stands beside a setting that an administrator has locked.
- What a cell, a fact's value or an archive's name says, which is the data's: a special case allows anything there. `facts`, `corpus` and `gnome_list` compare some of it.
- The items of the header's menu on GNOME, which have neither names nor keys; the hamburger menu and the list's menu on KDE.
- What a dump leaves out: more than 40 children of one thing. **Since M3.AB (2026-12-27) it says so:** a comparison that has gone through such a tree or list to its end is "not checked", for what it did not find may be a row that was not printed (`take_what_was_passed_over` in `accessibility.rs`). Seven comparisons that look for no row are named in `ROWS_DO_NOT_MATTER`, each with its reason;
  the dialog for shortcuts on KDE is dumped with all its cells. It was found by one of them: 42 cells, of which two were missing.
- Icons, emphasis and all looks, as before. KDE's gallery, whose plan `xtask` does not have.
- Whether a dialog that came by itself should have come. That is what the scenarios are for.

## Faults of `verify` itself

- **KDE's file dialog complains of files that a linker makes in `/tmp`.** The sessions of both desktops are in `/var/tmp/diogenes-verify` unless `TMPDIR` says a folder outside `/tmp`, the app is given the same, and the first
  line of the output says so. `nix develop` sets a `TMPDIR` inside `/tmp`, which does not help: the dialog watches every folder on the way.
- **"this is build X, and the app … build Y".** The app, its worker and the programs that stand in for them are now all built before the first run, so an edit during the runs changes nothing. If a source that
  the id is made of was written while they were built, `verify` says which and builds again, three times at most. If the line comes all the same, `verify` says beside it what it means.
- **Should the id leave out test sources?** `crates/*/tests/` is not in it already. What is left is test modules inside `src/`, and they stay in it. Most are `#[cfg(test)]` inside a file with other code, which could only be told
  apart by parsing it in a build script; those that are files of their own could be left out by name, and then a module that is called `tests` and is none would let an app and a worker of different code take each
  other for the same. The two mistakes are not alike: a wrong "different" costs one more build, and a wrong "same" a job that is misread. And with the runs kept apart from the builds there is little left to gain.

## Conditions as data elsewhere

As of 2026-12-27, for motion 44, which asks whether the sentences of "Only in prose" become data. **Read, and nothing run.**

**What the sentences are about**, by the reasons in the two tables: 21 of GNOME's 29 and 17 of KDE's 23 are about facts that the store has (8 and 6 of these about the document, its listing and the filter; 3 and 2 about a job; 5 and 4 about its question; the rest about the selection, settings, refusals and facts without a value).
7 and 4 are about what somebody has opened, which only the toolkit knows. 1 and 2 are about how texts are put together, which never varies. Of the kinds of thing with "perhaps", GNOME's 55 are 15 of a job's line, 20 of its end, 4 of its doubt, 8 of refusals and 8 others; KDE's 42 are 9, 17, 4, 4 and 8.

**Four toolkits that have such conditions in a file:**

- **XAML** has named states in groups. "The set of visual states within each VisualStateGroup should be mutually exclusive in the group"; what can hold together belongs in different groups ([VisualStateGroup](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstategroup)). Code names the state with `GoToState`
  ([VisualStateManager](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstatemanager)).
- **KXMLGUI** has `<State name="…">` with actions to enable and to disable, entered by `KXMLGUIClient::stateChanged` ([kxmlgui.xsd](https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlgui.xsd#L407), 6.33.0). It cannot show or hide anything else.
- **GTK's menus** have `hidden-when`, with three values ([gtkpopovermenu.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkpopovermenu.c#L107), `main`).
- **Visual Studio Code's `when` clauses** have logical, equality, comparison and matching operators, with a table of precedence ([when clause contexts](https://code.visualstudio.com/api/references/when-clause-contexts)): what 0001 calls a rule language.

AppKit was not looked up.

## What became of them: a job's line and a list without rows

As of 2026-12-27, built by M8.Both-a (0054). GTK 4.24.1 with libadwaita 1.10, Qt 6.12.1 with KDE Frameworks 6.33.

**These are no special cases any more:** the texts of a job's line (10 kinds on GNOME, 7 on KDE), which were "perhaps", and the pages of a list without rows. The scenario writes down what it has done to the job, and the matcher reads the expected line out of the steps in the printed plan. A line that is missing is an error now, and so is one that comes
later in the order. What of a job's row is still "perhaps" is its buttons and its name.

**What a scenario can bring about, and what not:**

- **A job that cleans up is seen for certain only with folders in bulk.** 500 damaged files, each 300 unlisted folders deep, in `/dev/shm`: the job makes 150,000 folders and takes them back, and its worker is stopped as soon as there is one fewer at the top. An ordinary extraction is `CleaningUp` too, for a moment at its end: KDE's list of jobs is
  told "Cleaning up…" then, and nobody can read it.
- **A job that was told to stop and has not yet** is there for two seconds at most, since the host ends a worker that does not hear it. That is as long as two captures take, so no run looks at it.
- **A held worker may have said nothing yet.** It is stopped with its first byte, and its first sample of progress can come later. Whoever expects an amount in its row lets it go on for 30 ms at a time until there is one.
