# The macOS rules: what was read for them, and what they make of the archive manager

As of 2026-12-25. Written by roadmap package M1.D. The rules are the rows of
`crates/diogenes-idiom-macos/src/standard.rs`, and each has its own citation; this
file is about what no single row can say.

**Read:** Apple's Human Interface Guidelines (the menu bar, menus, context menus,
toolbars, keyboards, alerts, windows, lists and tables, search fields, file
management, launching, buttons, icons), the AppKit reference, the release notes of
macOS 11.3 and of AppKit in 10.8, and Apple's list of keyboard shortcuts
(<https://support.apple.com/en-us/102650>), all as served that day; and
`macos-spikes.md`. (The pages are drawn by JavaScript; their text is at
`https://developer.apple.com/tutorials/data/<path>.json`.)
**Since then** (2026-12-26, M2.K): there is a toolbar with one button, a context menu begins with "Open" whether or not the definition
lists it, and the rules about jobs, their questions and Quit were added. What was read for those is in `macos.md` §9. The window below is that of M1.
**Not run:** anything, and no Mac app was looked at. What is said below of Finder,
Preview, Mail or TextEdit is from memory unless it has a source.

## The archive manager on macOS

The whole plan is `plans/macos/outline.txt` (`plan.rs` beside it has the citations), with the
reason on every node. In short, `[…]` being what AppKit adds by itself:

```text
menu bar
  Diogenes  About Diogenes
            ----
            Services >
            ----
            Hide Diogenes            ⌘H
            Hide Others              ⌥⌘H
            Show All
            ----
            Quit Diogenes            ⌘Q
  File      Open…                    ⌘O    sends openDocument:
            [Open Recent >]
            ----
            Close                    ⌘W
            Rename…                        the archive's file
            ----
            Open                           open-entry; disabled until M5
  Edit      Undo                     ⌘Z
            Redo                     ⇧⌘Z
            ----
            Cut                      ⌘X
            Copy                     ⌘C
            Paste                    ⌘V
            Delete
            Select All               ⌘A
            ----
            [Start Dictation]
            [Emoji & Symbols]
  View      Enter Full Screen        ⌃⌘F
  Window    Minimize                 ⌘M
            Zoom
            ----
            Bring All to Front
  Help      Diogenes Help            ⌘?
empty start                  the open panel, and no window
window "browser"             a document's, 860 × 540, no toolbar
  entry-list                 NSTableView, no context menu
    Name                     320 pt, with the icon, takes the width that is left
    Size                     90 pt
    Modified                 180 pt
    double click, ⌘↓         open-entry
  nothing-open               not realised: without an archive there is no window
"Open…" asks with            NSOpenPanel: one file; archives; button "Open"
jobs                         a bar under the title bar, and the Dock tile;
                             a progress window and a notification if there is no window
scripting                    Diogenes Suite: "open archive" (DgArOpen); class application
document types               public.zip-archive, Viewer, DiogenesMacosDocument
```

There is no Settings… because no setting is declared. No override was needed.

### What an empty start shows (0018, Deferred 1)

**The open panel, and nothing behind it.** Dismissed, it leaves the menu bar.
Clicking the Dock icon brings it back.

- Apple changed its own document apps to this in macOS 11.3: "DocumentGroup apps now
  show an Open panel on launch, even when iCloud isn't in use. (66446310)"
  (<https://developer.apple.com/documentation/macos-release-notes/macos-big-sur-11_3-release-notes>).
- AppKit has done it since 10.8 for apps with documents in iCloud: "when … first
  launched or re-activated and no windows are visible or being restored, instead of
  creating a new Untitled document, NSDocumentController will display a non-modal
  open panel"
  (<https://developer.apple.com/library/archive/releasenotes/AppKit/RN-AppKitOlderNotes/>,
  "NSDocument Support for iCloud").
- Apple's sample of a viewer returns `NO` from `applicationShouldOpenUntitledFile:`
  and calls `openDocument:` once active with nothing open
  (<https://developer.apple.com/library/archive/samplecode/AVGreenScreenPlayer/Listings/AVGreenScreenPlayer_GSApplicationDelegate_m.html>).
- An untitled document is what AppKit makes otherwise. An archive cannot be
  untitled yet: nothing makes one.
- A window that says "No Archive Open" would be a document window without a document.
  0006 D2.1 has windows without an `NSDocument`, but for documents without a file.

So the declared placeholder is `NotRealisedHere`. The rule knows that it stands for
"no document" from its way out, which is what the start does anyway. One with another
way out ("this archive is empty: add files") is drawn.

An app without an Open starts with its window.

### What a Mac user would find right

The menus and their order; that nothing in them is ours but four items; that ⌘W, ⌘H,
⌥⌘H and ⌃⌘F work; Open Recent once and not twice; a document's title, proxy icon and
Rename… without our doing; Quit and Close as different things. Launching the app to be asked
for a file is what Preview does.

### And wrong, in the order in which it would bother them

1. **"Open" and "Open…" in one menu.** The first is for the file selected in the
   archive. File is the right menu for it ("Open: can open the selected item or
   present an interface", says Apple's table, and Finder's is there), but Finder has
   only the one. This is the wording KDE's note complains of too. "Open With…",
   "Open Selected File" or "Quick Look" would not clash. It comes from two rules that
   are each sensible: the definition calls its things "File", and the menu
   called File is taken.
2. **No toolbar.** The only thing the definition thinks important is Open, which is
   about the app and not about the window, and a Mac window does not carry it. So the
   window is a title bar and a table until there is Extract. Right by the rules,
   bare to look at.
3. **"Diogenes Help" leads nowhere.** `showHelp:` says that help isn't available. The
   guidelines want a Help menu and nothing states whether there is documentation.
4. **No space bar.** Quick Look on the selection is what a Mac user tries first in
   any list of files (`macos.md` §1.3). It is not declared, and is not a menu item
   that AppKit supplies.
5. **The open panel takes one archive.** Mac panels take several, and open a window
   for each. The declared parameter is one file.
6. **Viewer** in the document types is true for M1 only. If it stays when archives can
   be changed, Finder will list the app wrongly.
7. **Copy and Delete do nothing in the list.** They are in the menu for text fields
   and stay dim. Select All works, because a table answers it.

## For the realiser

- Open's menu item must send `openDocument:`, or AppKit adds no Open Recent. The plan
  has a noun for that (`MacosActionSelector`); our document controller overrides
  the method and dispatches the action.
- An item with `made_by: AppKit` is made by nobody else. AppKit adds more than the
  plan lists: Close All, Share, Quit and Keep Windows, window tiling and tabs
  (`macos-spikes.md`). These were seen on 26.7 and may differ elsewhere, so they are not pinned.
- "Show Toolbar" and "Enter Full Screen" are retitled by AppKit as they toggle
  (remembered, not tried).
- `MoveDocument` is never planned: 0006 "Spike results", 8.

## What macOS needs and a definition cannot say

None is worked around with a rule about the archiver. **Shared** says whose notes have
the same.

| Fact | Where it is wanted | What happens now | Shared |
|---|---|---|---|
| Opening is how one gets *into* this app, and not what one does in it | the toolbar | the rule leaves out whatever is relevant to the whole app | GNOME |
| Whether there is documentation, and where | Help, ⌘? | the item is there and leads nowhere | GNOME, KDE |
| What a scene is called | the title of an auxiliary window: "Herbarium Info" | the words of the action that presents it: "Get Info" | GNOME, KDE |
| What a placeholder stands for: no document, or an empty one | whether it can be seen at all | inferred from its way out | |
| Whether several may be opened at once, each in its window | the open panel | one | GNOME (windows), KDE (windows) |
| Which files a parameter takes | the open panel | inferred from the role Open | GNOME |
| Whether the app can change a kind of document | `CFBundleTypeRole` | Viewer, always | |
| That a file in the document can be previewed | Space, Quick Look | nothing | |
| What a file in the archive is called where the platform has "File" already | the menu bar | it joins the standard menu | KDE |
| That something can be undone | Edit > Undo *names* what it undoes | 0002 Deferred 5 | GNOME |

An App Intent has no declared title either: it takes that of an action that performs
the operation, and one that no action performs is a diagnostic.

## What the guidelines do not say, or say twice

7 of the 105 rules have no source: which symbol conveys what (Apple's table has three
of our eight), what destroys something being last in a context menu, the columns'
widths and standing, and the shape of an information window. The number is low
because the menu bar, which is half the rules, is spelled out by Apple item by item.

- **Alert buttons.** The page on alerts says "as with all button titles, use
  sentence-style capitalization", and the page on buttons title-style. The rule
  follows the page on buttons, and Finder ("Empty Trash", which the alerts page
  itself writes so).
- **Return in an alert for something destructive.** Apple would let Return press
  Empty Trash, because it was chosen deliberately. 0001 D3.6 forbids it, so no button
  has Return. The page allows that, "if you want to encourage people to read".
- **⌘?** Apple's table gives ⌘? to the Help menu, and the template of Xcode to the
  item. The item has it here.
- **Menu symbols.** `macos.md` §1.2. The plan states a symbol for each action;
  whether a menu shows it is AppKit's default.

## 2026-12-25: independently reviewed

By somebody who did not write the rules. Every cited page was fetched; every link is
alive. 35 of the rows were held against what their page says, the menu bar's all.
**Nobody has looked at a Mac for this either.**

**Three citations did not say what their rules claim**, and now begin with "no source
found":

- `macos.start.window-if-nothing-can-be-opened`: the page on
  `applicationShouldHandleReopen` says that AppKit makes an untitled document. It does
  not say what an app shows that declines.
- `macos.part.notice`: the page documents a class. That a lasting condition belongs in
  it is ours.
- `macos.catalog.customize-toolbar`: Apple's table writes "Customize Toolbar" without an
  ellipsis, and "Settings…" and "Rename…" with one. The rule has an ellipsis from memory.
  It decides nothing in M1. To be looked at on a Mac.

**One quotation above is wrong.** "The page on alerts says 'as with all button titles, use
sentence-style capitalization'": it says "title-style capitalization". (In the JSON the
link's own title is "sentence-style", and the page overrides it.) So the pages on alerts
and on buttons agree, and `macos.wording.title-style` follows both.

### What a Mac user would notice first in the M1 app

| | What they see | What it is |
|---|---|---|
| 1 | "Open…" and "Open" in one menu | **A fact the definition cannot state**: a word for an item that is free where the platform has "File". `macos.menu.own-title-is-taken` is right about the place, by Apple's own table |
| 2 | A window with a title bar and a table and nothing else | **A fact the definition cannot state** (opening is the way in), answered by a rule that does well without it: `macos.toolbar.about-the-window`. It is bare and not wrong, and M2's Extract ends it |
| 3 | Neither the space bar nor a right click does anything to a file | The right click: **a rule that is missing**, as on GNOME and KDE. The space bar: **a fact the definition cannot state**, that an item can be previewed; Apple's list has "Space bar: Use Quick Look to preview the selected item" (<https://support.apple.com/en-us/102650>) |

Next after those: "Diogenes Help" that leads nowhere, confirmed; the open panel takes one
archive, confirmed; and one the author did not list: **the column "Modified"**, which
Finder calls "Date Modified"
(<https://support.apple.com/guide/mac-help/sort-and-arrange-items-in-the-finder-on-mac-mchlp1745/mac>).
The definition has one title for four platforms and no way to say that the column is
*the* modification date.

## 2026-12-27: the rest of the plan (M3.F), and what is to be looked at on a real machine

**Nobody has run any of this.** The sources were Apple's pages as published that day, and people's accounts; no Mac was at hand.

| What the plan says | What it rests on |
|---|---|
| Settings in a window with a toolbar of panes; checkbox, radio buttons up to about five, else a pop-up button | Apple's guidelines, "Settings" and "Toggles" |
| `toggleInspector` | Apple's documentation, macOS 14 and later |
| The filter ignores case, and accents | Apple's documentation of `localizedStandardContains`. The store ignores case only, so **"resume" does not find "résumé" here** |
| The Finder has "Keep folders on top" | Apple's page. **That it is off** is by accounts (0048, amendment 14), one of which tested up to Sonoma |
| A page for a search that finds nothing | Apple's documentation for its place, an account for its words |
| The window of facts is "letters.zip Info" | our own choice, after Finder's Get Info as remembered |

To be looked at on a real machine:

1. Finder on a new account: are folders among the files? And where the order is turned round, with the option on?
2. Finder's Get Info: its title, and the heading of its preview pane or inspector for several items.
3. A settings window of one pane: is its title "Diogenes Settings", and does a toolbar with a single item look right? Archive Utility's, for whether it has radio buttons or pop-ups.
4. The inspector's button: at the end of the toolbar, over the inspector? Is ⌥⌘I free in all that macOS adds?
5. The warning sign on an icon of 16 points, on an alias too, whose arrow is in a corner. If neither can be read, the end of the name's cell. Does VoiceOver say the words?
6. The alert for an archive that cannot be read: Return and Escape on "OK" (§9.4 of `macos.md`), and whether "Open Anyway" second is where it should be.
7. An archive with nothing in it: the outline is empty and says nothing. Finder says nothing either, as remembered. The other platforms say something.
8. A row for an ended job with "Details…" (with its dots by Apple's rule for push buttons: "when a push button opens another window, view, or app", [buttons](https://developer.apple.com/design/human-interface-guidelines/buttons), read 2026-12-27) and a cross: is there anything like it in Finder's or Safari's lists?
9. The report as a sheet on the progress window, when the archive's own window is gone.
10. A setting that a profile manages: what System Settings says there, in which words. Our sentence is called "Apple's own words" in the rule's comment and our own in 0045 amendment 34; one of the two is untrue.
11. Columns: ours are "Modified" and "Type", Finder's "Date Modified" and "Kind". The definition has one title for four platforms.
12. "Diogenes Help" leads nowhere.

## 2026-12-27: whose words an operation has (motion 39)

Read as served that day; no Mac app was looked at.

- **Buttons of an alert:** "Aim for a one- or two-word title that describes the result of selecting the button. Prefer verbs and verb phrases that relate directly to the alert text". "A specific button title like “Erase,” “Convert,” “Clear,” or “Delete” helps people understand the action
  they're taking"; "OK" only where the alert just informs ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). "Extract Anyway" has two words. The page has no example with "anyway" and none with "Continue".
- **Putting sentences together:** "Don't overload keys or compose phrases from multiple keys. Some languages have gender articles, adjective endings, and completely different word order. Instead, add a separate key-value pair … for all unique phrases." The bad example is `"Go to next %@"` with "page" or
  "chapter" ([Internationalizing Your Code](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPInternational/InternationalizingYourCode/InternationalizingYourCode.html), archived and no longer maintained). No current page that says it was found.
- **In our plan:** `quit_with_jobs` is "{app} is still {activity} “{archive}”.", and `activity` is planned in title case. Its documentation has the realiser make the first letter small. `0002` D8.1 lets nothing compute a casing. Not built, not decided.

To be looked at on a real machine: what Finder says and offers when a copy does not fit, and what Archive Utility does.

## 2026-12-27: how a share is written (0055, for M8)

`CellValue::Ratio` is written in one place, for the column, the panel and Properties alike: what `ShareReading::of` in `diogenes-store` makes of it, with "<" or ">" directly before the whole percentage. No arithmetic on a `Ratio` in the realiser. The formatter is `NumberFormatter`, style percent, with `minimumFractionDigits` and `maximumFractionDigits` both the decimals of the reading, and `usesGroupingSeparator` on; fed the number divided by 100. **Nothing of this was run.**

To be looked at on a real machine:
- whether ">99.9%" and "100.4%" fit into the column's 70 pixels in the platform's font;
- what VoiceOver says for "<0.1%" and ">100%" at its default setting. If it leaves the sign out, the cell gets "less than" or "more than" as its accessible text. Orca does not (`docs/research/shares-that-round.md`).

## 2026-12-31: a job that was cancelled (motion 67)

**Read; no Mac was used.**

- Apple: "If people can interrupt a process without causing negative side effects, include a Cancel button." "Let people know when halting a process has a negative consequence." "When canceling a process results in lost progress, it's helpful to provide an alert that includes an option to confirm the cancellation or resume the process." ([progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators)). It says nothing of what to tell *afterwards*.
- **Finder, since macOS 12:** if a copy is cancelled, "a ghosted version of the file or folder will remain in the destination location", and a click on it offers to finish copying or to keep the resumable copy ([MacRumors](https://www.macrumors.com/how-to/pause-copying-file-resume-it-later-monterey/); no page of Apple's was found). So Finder does tell what is unfinished, on the thing itself and not in a message.
- **Archive Utility: not verified.** Nothing was found of what it leaves or says.

To be looked at on a real machine: cancel the copy of a folder with thousands of files, and the expansion of a large ZIP; what is there, and what is said.

## 2026-12-31: what AppKit keeps of a table's columns, and who is known to have resized one (motion 69)

**Read in Apple's documentation; no Mac was used.**

- With [`autosaveTableColumns`](https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns) "the table saves the table column width, the table column order, any applied sort descriptors, and the table column hidden state". When it is turned on "the table tries to read in any saved information and sets the order and width of this table view's columns to match". **Nothing there tells a width that a person chose from one that the program set.**
- [`NSTableColumn.width`](https://developer.apple.com/documentation/appkit/nstablecolumn/width): "This property posts `columnDidResizeNotification`". So the program's own change is told in the same way as a drag.
- [`NSTableHeaderView.resizedColumn`](https://developer.apple.com/documentation/appkit/nstableheaderview/resizedcolumn): "If the user is resizing a column, this property contains the index of that column; otherwise, it contains -1." That tells them apart. Whether it still has the index in the last notification of a drag was not tried.
- A double click on a divider asks [`tableView(_:sizeToFitWidthOfColumn:)`](https://developer.apple.com/documentation/appkit/nstableviewdelegate/tableview(_:sizetofitwidthofcolumn:)) for the width.
- Setting [`autosaveName`](https://developer.apple.com/documentation/appkit/nstableview/autosavename-swift.property) "to nil removes any previously stored state from the user defaults".

*To falsify:* on a Mac, with autosave on, set a width from the program, drag another column, and look at the app's defaults: whether both widths are in them.
