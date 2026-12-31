# The Windows rules: what was read for them, and what they make of the archive manager

As of 2026-12-25. Written by roadmap package M1.D. The rules are the rows of
`crates/diogenes-idiom-windows/src/standard.rs`, and each has its own citation; this
file is about what no single row can say.

**Read,** all on Microsoft Learn that day:

- the current design guidance (`/windows/apps/`): command bar, command bar flyout,
  menus, commanding, collection commanding, access keys, keyboard accelerators,
  dialogs, InfoBar, settings, writing style, the list of Segoe Fluent Icons;
- the "Windows User Experience Guidelines" (`/windows/win32/uxguide/`): menus,
  keyboard, status bars, list views, confirmations, common dialogs, window
  management, text. **They were written for Windows 7 and say so.** They are the only
  place that states words, letters, ellipses and the order of menus, so many
  rules rest on them;
- <https://support.microsoft.com/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec>.

**Since then** (2026-12-26, M2.K): Exit closes every frame, "Extract to" has its words, and the rules about jobs and their questions were
added. What was read for those is in `windows.md` §7. The frame below is that of M1.

**Not run:** anything, and no Windows app was looked at. What is said below of File
Explorer, Photos, Edge and 7-Zip is from memory.

## The archive manager on Windows

The whole plan is `plans/windows/outline.txt` (`plan.rs` beside it has the citations), with the
reason on every node. In short (`&` marks the access key):

```text
frame "browser"              960 × 600 epx; also what an empty start shows
  caption                    "<archive> - Diogenes"; "Diogenes" while none is open
  command band               a CommandBar, labels to the right of the glyphs
    primary                  [E8E5] &Open…                      Ctrl+O
    overflow "…"             &About Diogenes
                             ----
                             E&xit                              no keys
  entry-list                 list-view, details, all entries
    Name                     340 epx, with the icon
    Size                     100 epx
    Modified                 150 epx
    double click, Enter      open-entry (disabled until M5)
    context menu             icon row: empty.  List: &Open  (left out while disabled)
  status band                "3 items"  "1 item selected"  <size of the selection>   <jobs>
  nothing-open               over the list while `nothing-open`
    [E7B8]
    No archive open
    Open an archive to see what is in it.
    ( Open… )                accented
classic menu bar             only with --windows-chrome=classic
  &File                      &Open…  Ctrl+O, ----, Ope&n, ----, E&xit
  &Help                      &About Diogenes
"Open…" asks with            IFileOpenDialog "Open": one file; "Archives", "All files"; button "Open"
jobs                         "Opening…" in the status band, and the taskbar button;
                             a progress frame and a notification if there is no frame
COM                          Diogenes.Application, method Open (DISPID 1)
```

No override was needed.

### What the status band says (0018 left the words to the rules)

"3 items", then "1 item selected", then the size of the selection: the words of the
Windows shell. Its own string for exactly this is documented as "3 items, 1 item
selected"
(<https://learn.microsoft.com/windows/win32/winauto/uiauto-howto-query-a-virtualized-item-in-itemsview>),
and `System.StatusBarSelectedItemCount` is "the count of selected items in the view and
the estimated total size". So it is "items" and not the definition's "files". What
does not apply is not there: "remove non-modal status that doesn't apply"
(`ctrl-status-bars`). A running job is named by a gerund with an ellipsis, by the same
page. The size is the sum of the column the definition calls summable.

### What a Windows user would find right

The shape is File Explorer's: a command bar with words beside the glyphs, a details
list, a status bar that counts. Alt shows the letters, F10 and Shift+F10 work,
letters are the ones Microsoft's table gives. Sentence style throughout. The document
comes first in the caption, so the taskbar can be read. An item has a
context menu although the definition thought of none: "make all commands for an item
available in the item's context menu".

### And wrong, in the order in which it would bother them

1. **A right click does nothing** until M5: the only thing in the menu is Open, and a
   command that does not apply is left out of a context menu. In a list of files that
   feels broken.
2. **A command bar with one button.** Beside Explorer's it looks unfinished.
   When there is Extract, Open will still be first; Explorer has nothing like it, and
   Photos, as remembered, keeps opening a file in its overflow.
3. **"Open…" and "Open" in one classic menu**, as on macOS and by the same two rules.
   7-Zip's File menu is about the selected file too, so the place is right and the
   words are not. Only classic chrome shows it.
4. **Exit in the overflow.** Explorer has none, and closing the last window ends the
   app. The definition declares Quit, and every action must be in reach without the
   classic menu bar (C2). Edge has "Close Microsoft Edge" in that very place. A caller
   who disagrees has `WindowsOverrideChange::Place`.
5. **The Open button twice on the first screen**: in the bar, and accented on the page.
   GNOME's note has the same.
6. **No recent files** on the first page, in the overflow or in the jump list.
   They are not declared.
7. **The caption is the system's** and not one with the app's content in it, as
   Windows 11's own apps have (0005 Deferred 6).

## For the realiser

- Placements are on the action and the order is in the bands. The conformance check
  holds the two together.
- The primary commands and the overflow count as one surface for access keys, because
  commands move between them when the frame gets narrow. WinUI would allow the same
  letter in each, being two scopes.
- `dynamic_overflow_order` is given to every primary command, the last one lowest.
- `{count}` in the status band's labels is an argument like any other: format the
  number, then replace it.
- A flyout none of whose commands apply does not open.
- Labels in the bar have their ellipsis: "indicate a command that needs additional
  information … by adding an ellipsis at the end of the button label"
  (`ctrl-command-buttons`).

## What Windows needs and a definition cannot say

None is worked around with a rule about the archiver. **Shared** says whose notes have
the same.

| Fact | Where it is wanted | What happens now | Shared |
|---|---|---|---|
| Opening is how one gets *into* this app, and not what one does in it | the command bar, 2 above | prominence says the same of both, and Open is first | GNOME, macOS |
| Where the documentation is | Help, F1 | a diagnostic if Help is declared; the archiver does not | GNOME, KDE, macOS |
| What a scene is called | the caption of an auxiliary frame | the words of the action that presents it, else the document's noun | GNOME, KDE, macOS |
| What an item is called where the platform has "File" already | the classic menu bar | it joins the standard menu | KDE, macOS |
| Whether several may be opened at once | the open dialog | one | macOS; GNOME and KDE of windows |
| Which files a parameter takes | the file dialog | inferred from the role Open | GNOME, macOS |
| That something can be undone | "offering a simple undo command is usually enough" | 0002 Deferred 5 | GNOME, macOS |
| How grave a notice is | `InfoBar.Severity` | Informational, always. "Locked" is that; "damaged" would not be | |
| A verb's DISPID | early-bound callers compile it in, so it must never change | numbered in the definition's order: **moving or removing an operation renumbers the rest**. Apple's codes are stated in the definition for this reason | |
| A noun by itself in sentence style | "Archives" in a list of file types, a menu's title | the title-style spelling, since `sentence_style` is "archives", for the middle of a sentence. Wrong for a noun of two words | |

## What the guidelines do not say

5 of the 74 rules have no source: which glyph conveys what, the words "Open recent",
what an app shows when started with nothing to open, when the details pane has room,
and the accent on the page's button. Seven more cite our own ruling 0005 and no page of
Microsoft's.

Where they contradict each other or themselves:

- **"Settings".** The old guidelines: "Don't use as a menu label. Use Options instead."
  The new ones speak of nothing but Settings. The rule follows the new ones.
- **Ellipses.** Both agree that Settings and About have none. The old pages write three
  full stops; the plan has U+2026, which Windows 11's own menus have, as remembered.
- **Order of columns.** "Long, variable length-data is placed in the last columns", and
  "the leftmost column contains both the item's optional icon and label". Explorer has
  the name first.
- **The default of a risky confirmation** is not to proceed (`mess-confirm`), which is
  also 0001 D3.6. WinUI's dialog has no default unless told.

## 2026-12-25: independently reviewed

By somebody who did not write the rules. Every cited page was fetched; every link is
alive. 35 of the rows were held against what their page says. **Nobody has looked at
Windows for this either.**

**One citation did not say what its rule claims, and it is a visible one:**
`windows.command-bar.standard-commands-last`. The page on app settings says "place the
settings entry point as one of the last items in the 'More' overflow menu", and that is
all. In the M1 window there are no settings, and what the rule puts there is **About and
Exit**. The same page wants About to be "a section at the bottom of your settings page",
and no page has a place for Exit outside a File menu. The row now begins with "no source
found".

One detail differs from its page: "For Open File, include an 'All files' entry as the
*first* item if users can open any file type" (`win-common-dlg`). The plan's file types
put the archives first and "All files" last. The same page wants the type a user most
likely chooses to be the *selected* one, which is a different thing from the first; the
plan cannot say which is selected.

### What rests on the Windows 7 guidelines alone

Of what M1 shows, these are decided by pages under `/windows/win32/uxguide/` and by no
current one:

- the **words** "Open…", "Exit" and "About Diogenes", the ellipsis and the absence of
  one, sentence style in commands (the current page on writing asks only for a capital
  at the start), and the key Ctrl+O;
- the **letters** O, X and A, as wishes (that everything has one is current guidance);
- the ellipsis of "Opening…" in the status band;
- the **whole classic menu bar**, which only `--windows-chrome=classic` shows;
- in the list: the icon in the first column, which columns are there at first, and that
  widths fit the longest value;
- that an empty list is replaced by instructions;
- the **Open dialog**: its title, its button's word, its list of types;
- the frame's size at first (1024 by 768 is the 2009 page's idea of a screen).

Decided by current guidance: the command bar, its glyphs, labels and overflow; the
context menu and what is in it; dialogs, info bars, access keys as such. By our own
rulings (0005): the bands, the details list, where jobs show. By nothing: the first
page's accent, the start with an empty frame, and About and Exit in the overflow.

### What a Windows user would notice first in the M1 window

| | What they see | What it is |
|---|---|---|
| 1 | "…" opens to About and Exit | **A rule that is wrong**: its source does not cover either. What is right is not known. The conformance property that every action be in reach (C2) wants them somewhere |
| 2 | A right click on a file does nothing until M5 | **A rule that is right and looks wrong**: the only command does not apply, and both sets of guidelines remove what does not apply. The old one has an exception the rule does not know: "disable menu items that don't apply if there is a reasonable expectation for them to be available" |
| 3 | A command bar with one button, "Open…" | **A fact the definition cannot state**: that opening is the way in. The rule follows its page |

Next after those: the two Opens in the classic File menu, confirmed; no recent files,
confirmed, and the 2009 File menu lists them; and one the author did not list: **the
column "Modified"**, which File Explorer calls "Date modified" (remembered, not looked
at).

Rows were added for two decisions that were in the resolver's code and in no table:
`windows.collection.one-folder-at-a-time` and `windows.wording.activity-ends-in-an-ellipsis`.

## 2026-12-27: the rest of the plan (M3.F), and what is to be looked at on a real machine

**Nobody has run any of this.** The sources were Microsoft's pages as published that day, and people's accounts; no Windows was at hand. What the spikes ran is in `windows-spikes.md` and says nothing about these.

| What the plan says | What it rests on |
|---|---|
| Settings are cards in one column, taken at once, with a switch or a drop-down list | Microsoft's guidelines for settings |
| Ctrl+N and Alt+Shift+P | Microsoft's list of File Explorer's keys |
| "letters.zip Properties" | the guidelines written for Windows 7 |
| The search ignores case | Microsoft on the query syntax of Windows Search, which ignores accents too. The store ignores case only |
| "No items match your search.", "This folder is empty." | accounts, for the words; `LVN_GETEMPTYMARKUP` for the place |
| Folders before files | accounts, and a Microsoft developer's blog (0048, amendment 15) |
| The glyphs E78B, E90D, E8BB, E7BA | Microsoft's list of Segoe Fluent Icons |

To be looked at on a real machine:

1. Explorer with the order turned round: are folders last? By an account they are, and ours are not.
2. "New window" first in the overflow of a command bar: Explorer has it in a menu of its own, Notepad in File. Where would people look?
3. The button "Details": Explorer 11's, its word, its place and whether the pane is hidden at first.
4. The words of an empty folder and of a search without a result, in the current Explorer. Then `LVN_GETEMPTYMARKUP` in dark mode, and whether Narrator reads it.
5. The warning sign as an overlay on an icon of 16 pixels, on a shortcut too, whose arrow is an overlay at the lower left as well ([Microsoft](https://learn.microsoft.com/windows/win32/api/shlobj_core/nn-shlobj_core-ishelliconoverlay)); an item has one, so which does a link in doubt show? UI Automation gives a list item no description by itself: how are the words told?
6. The settings frame: a card is a control of the Community Toolkit and none of WinUI's, so it has to be made of stock ones. Is a drop-down list right for a choice of two, as in Notepad's settings?
7. A row for an ended job with "Details" and a cross, and the report over it.
8. An `InfoBar` with one button, "Open anyway": is "Open…" missed there? It is on the bar above.
9. What Settings says where an organization manages something, in which words.
10. Columns: ours are "Modified" and "Type"; Explorer's first is "Date modified", as remembered.

## 2026-12-27: whose words an operation has (motion 39)

Read on Microsoft Learn that day; no Windows app was looked at.

- **Buttons:** "Use specific responses to the main instruction or content as button text", and the title "relates directly to the button choices" ([dialogs](https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs), current).
- **"Anyway" is Microsoft's own word for our case:** ""anyway" is added to the commit button label to indicate that the confirmation gives a reason not to continue", with "Uninstall anyway" as the picture has it. Otherwise Yes and No; "Never use OK and Cancel for confirmations"
  ([confirmations](https://learn.microsoft.com/windows/win32/uxguide/mess-confirm), written for Windows 7, as the page says).
- **Which job asks:** "if the confirmation is from a long-running task and may display well after the task started, always use the command or feature to clearly identify the context", in the title (same page).
- **Progress:** "Start the label with a verb (for example, Copying) and end with an ellipsis" ([progress bars](https://learn.microsoft.com/windows/win32/uxguide/progress-bars), of the same age).
- **Putting sentences together:** "Don't compose strings from substrings at run time. Instead, use complete sentences" ([user interface text](https://learn.microsoft.com/windows/win32/uxguide/text-ui), of the same age). The current page has "The {0} could not be synchronized.", which German cannot say, since
  "der", "die" or "das" follows the noun ([make your app localizable](https://learn.microsoft.com/windows/apps/design/globalizing/prepare-your-app-for-localization)). A way out is a label and a value: "Items in the shopping cart: {0}"
  ([string concatenation](https://learn.microsoft.com/globalization/internationalization/concatenation)).
- **In our plan:** `quit_with_jobs` is "{app} is still {activity} “{archive}”", for which the realiser has to make a small letter, as on macOS. Not built, not decided.

To be looked at on a real machine: what Explorer says and offers when a copy does not fit.

## 2026-12-27: how a share is written (0055, for M8)

`CellValue::Ratio` is written in one place, for the column, the panel and Properties alike: what `ShareReading::of` in `diogenes-store` makes of it, with "<" or ">" directly before the whole percentage. No arithmetic on a `Ratio` in the realiser. The formatter is `PercentFormatter` with `FractionDigits` the decimals of the reading, `IsGrouped` on, and an `IncrementNumberRounder` of 1/100 or 1/1000 as its `NumberRounder`, since `FractionDigits` is only a minimum; fed the number divided by 100. **Nothing of this was run.**

To be looked at on a real machine:
- whether ">99.9%" and "100.4%" fit into the column's 80 pixels in the platform's font;
- what Narrator says for "<0.1%" and ">100%" at its default setting. If it leaves the sign out, the cell gets "less than" or "more than" as its accessible text. Orca does not (`docs/research/shares-that-round.md`).

## 2026-12-31: a job that was cancelled (motion 67)

**Read; no Windows was used.**

- Microsoft tells it *on the button, beforehand*: "Label the button Cancel if canceling returns the environment to its previous state (leaving no side effects), otherwise label the button Stop to indicate that it leaves the partially completed operation intact." Its example is a copy: "halting the copy leaves any copied files, so the command button is labeled Stop"
  ([progress bars](https://learn.microsoft.com/en-us/windows/win32/uxguide/progress-bars), "created for Windows 7"). Nothing there about telling it afterwards. Motion 32 is about that button.
- **What File Explorer says after a copy or an "Extract all" that was cancelled: not verified.** Searches found no page of Microsoft's on it.

To be looked at on a real machine: both, with thousands of files; what is there, what is said, and what the button is called.

## 2026-12-31: how a list's program knows that a person resized a column (motion 69)

**Read in Microsoft's documentation; no Windows was used.**

- [`HDN_ENDTRACK`](https://learn.microsoft.com/en-us/windows/win32/controls/hdn-endtrack): "the user has finished dragging a divider". It is about the user alone.
- [`HDN_ITEMCHANGED`](https://learn.microsoft.com/en-us/windows/win32/controls/hdn-itemchanged): "the attributes of a header item have changed", by whomever.
- [`HDN_DIVIDERDBLCLICK`](https://learn.microsoft.com/en-us/windows/win32/controls/hdn-dividerdblclick): "the user double-clicked the divider area".
- [`LVM_SETCOLUMNWIDTH`](https://learn.microsoft.com/en-us/windows/win32/controls/lvm-setcolumnwidth) takes pixels. Nothing was found that says the control scales its columns when the DPI changes.

Not checked: whether these reach the parent of the list or only the list; whether a key can resize a column, and what is sent then.
