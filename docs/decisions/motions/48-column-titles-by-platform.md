# Motion 48 — Is a well-known column called what the platform calls it?

Due before: M8.Mac-b and M8.Win-c

(Raised by reader A of the second reading of M3; also `docs/research/windows-idiom-rules.md`, list of 2026-12-27, no. 10. Ruled by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*Our list has "Modified" and "Type" over its columns on four platforms. Somebody on a Mac looks for "Date Modified" and "Kind". By what does a column get its platform's word?*

It needs lasting shape: it is a noun of the vocabulary, and the next app with a list of files has the same columns.

## What the code does today (read)
- One phrase for all: `PHRASE_MODIFIED` "Modified", `PHRASE_KIND` "Type" (`apps/archiver/definition/src/wording.rs:19`), in `ColumnDeclaration::title` (`crates/diogenes-ui-model/src/collection.rs:57`). All four `plans/*/outline.txt` have the two titles.
- **The same phrases are the labels of facts** in the details pane and in Properties (`apps/archiver/definition/src/content.rs:49`, `:54`, `:76`, `:102`, `:111`).
- An override cannot even name a column or a fact: `DeclaredRef` (`crates/diogenes-ui-model/src/ids.rs:204`) has no member for either, and so `relabel` (`crates/diogenes-idiom-macos/src/supersede.rs:133`) no arm.

## What has been ruled
- **`0048` sections 1 and 2**: `StandardSettingRole`, a closed list whose members each idiom crate answers by an exhaustive match, with a rule. Its Deferred 3 asks whether a role gives a *setting* its words too, and is still open.
- **`0001` D1.3**: the definition names a platform in one place only, `offered_on`. So no "title on macOS" in the definition.
- **`0002` D8.1**: both casings are written out. "Date Modified" and "Date modified" are one phrase.
- The owner has said nothing of it.

## What the platforms do

| | The list | The info panel |
|---|---|---|
| **KDE, Dolphin** 26.12.0 | "Modified", "Type", "Size", "Created", "Comment" ([kfileitemmodel.cpp](https://github.com/KDE/dolphin/blob/v26.12.0/src/kitemviews/kfileitemmodel.cpp#L3265)) | the same words ([filemetadataprovider.cpp](https://github.com/KDE/baloo-widgets/blob/v26.12.0/src/filemetadataprovider.cpp#L439)) |
| **KDE, Ark** 26.12.0 | **"Date"**, "Original Size", "Compressed Size", "Rate"; no column for the type ([archivemodel.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/archivemodel.cpp#L158)) | – |
| **GNOME, Files** 50.5 | "Modified", "Type", "Size", "Created" ([nautilus-column-utilities.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-column-utilities.c#L69)) | "Modified", "Created" ([the .blp](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-properties-widget.blp#L446)); the type and the size have no label |
| **GNOME, File Roller** | "Size", "Type", "Modified", "Location" ([fr-window.c](https://github.com/GNOME/file-roller/blob/master/src/fr-window.c#L4122)) | not looked at |
| **macOS, Finder** | no page of Apple's lists the titles. Apple's [guide](https://support.apple.com/guide/mac-help/mchlp1745/mac) (Tahoe 26) calls the *orders* "Date Modified", "Date Created" and "Kind". That the columns have these words is by accounts, all of which agree | Get Info says "Kind" and **"Modified"**, not "Date Modified" ([Eclectic Light, 2026-06-09](https://eclecticlight.co/2026/06/09/reading-the-finders-get-info-dialog/)) |
| **Windows, Explorer** | no page of Microsoft's found. "Name, Date Modified, Type and Size" is "the standard File Explorer selection" by [an account of 2022](https://learn.microsoft.com/en-us/answers/questions/4272573/file-explorer-details-display-columns); the small m is not certain | **not verified** |

**What this changes in the question:** GNOME and Dolphin have our words already. The mismatch is on macOS (two words) and on Windows (one). And on macOS the title and the label differ for one thing, so one word for each fact is not enough there.

## The options
**(a) A role.** `StandardAttributeRole { ModifiedTime, KindOfFile, … }` in `diogenes-ui-hints`, optional on `ColumnDeclaration` and on `FactDeclaration`. Each `standard.rs` has a row: a title for a list, a label for a sheet, or `None`, with its citation. The declared phrase holds where the row says `None`.
*Gives* the next app its words for nothing, and a reviewable reason. *Against:* a hint, four tables and two optional fields, for three words on two platforms.

**(b) An override.** `DeclaredRef` gains a column and a fact (each with its collection or sheet), `relabel` an arm for both, and `archiver-idiom` says three things.
*Gives* the smallest change, by a means that exists; an override that names no column is a gap in any case. *Against:* the fact belongs to the platform and not to this app, so each app has to find it again, and forgets.

**(c) One title for all.** As now.
*Gives* one manual and one translation. *Against:* everybody sees the titles, all the time, beside a Finder window that has others.

## Proposition (a strawman, written to be attacked)
**Option (a), for two roles.** `ModifiedTime` and `KindOfFile`, on columns and facts, answered with a title and a label. macOS says "Date Modified" and "Kind" over a list, "Modified" and "Kind" in a sheet; Windows says "Date modified" and "Type"; GNOME and KDE say "Modified" and "Type" and cite Files and Dolphin. Size, names and everything about packing stay the app's own phrases. The members of `DeclaredRef` and the arms of `relabel` are added too, so that an app that knows better can say so.

## What a ruling must decide
1. (a), (b) or (c), and for which columns. Is "Created" one ("Date Created", "Date created")?
2. Whether a title and a label may differ for one fact, as on macOS.
3. Which of Dolphin and Ark is KDE's witness: "Modified" or "Date"; and whether Ark's "Original Size" and "Compressed Size" say anything about ours.
4. What scripts see: the wire ids stay `modified` and `kind` whatever is shown.
5. Whether this also answers `0048` Deferred 3, or leaves it.

## Things the advocates should weigh
- `0048` says when its machinery was not worth it: "If no second role turns up by the end of M6". Is this the second role, or another thing that looks like it?
- "Date Modified" of an entry is the date *in the archive*. Does the longer word promise more?

## Meanwhile
"Modified" and "Type" on all four: right on two platforms, and understood on the others.

## Not checked
No Mac and no Windows was looked at, and nothing was run. Both titles should be read off the hosted runners before the ruling: it is one look at each, and the evidence above is accounts. Explorer's details pane is unknown.

*2026-12-27:* **read `0063` first.** The menu for sorting has the column that the list is sorted by, whether it is there or not, and marks it. So a column's title is also read where no column stands under it: on GNOME, macOS and Windows for the one in force, on KDE for every one.
