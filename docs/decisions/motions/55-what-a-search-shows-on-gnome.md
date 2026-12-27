# Motion 55 — On GNOME, what does a search show, and what does a row that it shows stand for?

(Raised by the review at the end of M3: `docs/research/m3-gnome-looked-at.md` W1, W2 and N1. No record rules what a search looks like where one folder is shown at a time; `0003` amendment 63 was written for a tree and for a list of paths.
Facts read on 2026-12-27.)

## Question
*An archive has `docs/a.txt` and `docs/deep/b.txt`. Somebody types "b.txt" and sees one row, the folder `docs`. They extract it, are told that it has finished, and have a `docs` without `a.txt`. Somebody else is in `docs`, types "read", and is told "No Results Found", though `readme.txt` is at the top.
What should the first have seen, what should they have got, and what should the second have been told?*

It needs lasting shape for three reasons: what a search *shows* is a rule of a platform, what a row *stands for* is the store's and shared by all four, and Windows is planned to show one folder at a time too (`shows: OneFolder`, `plans/windows/outline.txt`), so it will inherit whatever GNOME has.

## What happens today

| | | How it is known |
|---|---|---|
| GNOME: "b.txt" shows the folder `docs` alone; the file is two Returns further down | N1 | **seen running** by the reviewer, `docs/milestones/m3/review/gnome-search-shows-the-folder-on-the-way.png` |
| GNOME: "1234" among 100,000 files shows three files and eight folders whose names have no "1234" in them | N1 | **seen running**, `gnome-search-in-many-folders.png` |
| GNOME: extracting that `docs` makes `docs/deep/b.txt` and no `a.txt`; the toast says that it has finished; the pane says "1 file" | W1 | **seen running**, `gnome-extracts-part-of-a-found-folder.png` |
| GNOME: in `docs`, "read" gives "No Results Found", "Try a different search"; nothing says that one folder was searched | W2 | **seen running**, `gnome-search-in-a-folder-finds-nothing.png` |
| KDE: the same folder is extracted with what was found in it, and the panel says how much that is; the tree shows it. The reviewer called it no fault there | "What was tried, and held" | **seen running**, `docs/research/m3-kde-looked-at.md` |
| The store narrows the *whole* document in any case. GNOME shows of the result only the folder that one is in | | **read**: `crates/diogenes-store/src/collection/filter.rs`, `crates/diogenes-realise-gnome/src/collection/adapter.rs` |
| A selected folder stands for "everything in it that is in the snapshot"; what a filter hides is not in the snapshot | | **read**: `DerivationWorkers::resolve`, `everything_selected`, `crates/diogenes-store/src/collection/worker.rs` |

**`EntryArrangement::SideBySide` is less of a help than the reviewer thought** (read).

- It is a field of `EntryPresentation`, set when the app is put together, and decides whether the *table* has folders at all (`uses_folders`, `collection/listing.rs`). One cannot turn it on for a search and off again without a second table of the whole archive.
- In it "a folder's row is that entry and no more" (`worker.rs`): whoever selected a found folder there would get an empty one.
- A folder that the archive does not list has no row in it.

So a flat list of what was found has to be a new way to lay out a *snapshot* over the table with folders that is there.

## What has been ruled
- **`0003` amendment 63.** An entry is found if its *path* contains the text. "What is on the way to it is shown too. So the same entries are found in folders and side by side; a folder that is found has everything that is in it; one on the way holds nothing else, and whoever selects it selects what they see (D6.3)."
- **`0003` D6.3 and amendment 41**: "what cannot be seen is not selected", so that an action that destroys never reaches rows that a filter hides.
- **`0003` amendment 65**: a filter that hides the folder one is in does not throw one out of it.
- **`0035` section 4**: a filter and a selection by name compare letters alike. **`0047` item 9**: whether case counts is the plan's.
- **`0048` section 7**: side by side, folders are not put first. "Files does the same in search and in Recent."
- **`0033` Deferred 1**: "Show Items", a list narrowed to what a job left out, may come; it would be a list of just this kind.
- **`gnome.part.filter`** cites GNOME's page on search, which asks for the opposite of what is built (below). The mend list leaves its text until this is ruled.
- **The owner** has said nothing about what a search shows or covers. Of KDE: "For KDE, we think of Ark and Dolphin, primarily" (`0019` D6).

## What the platforms do
Read on 2026-12-27 in the sources of the tag that is named; none of these apps was run for this motion.

| | What a search covers | What it shows | A folder in it |
|---|---|---|---|
| **GNOME's guidelines** | "Search should be global and return results from all views, as opposed to just returning results from the current view. This makes search more predictable and minimizes user error" ([search](https://developer.gnome.org/hig/patterns/nav/search.html)) | nothing on folders; of an empty result "Often a simple “No results” label is sufficient" | – |
| **Files** 51.2 | the folder one is in and what is below it (what is below is a setting). Ctrl+Shift+F searches everywhere ([nautilus-window-slot.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-window-slot.c#L1351)). If nothing is found: "No Results Found", "No matches in “%s”", and a button "Search Everywhere" ([nautilus-files-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c#L3697)) | the found files, in one list; under each name its folder ([nautilus-name-cell.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-name-cell.c#L46)). "Open Item Location", Ctrl+Alt+O, leads there | only if its own *name* matches ([nautilus-search-engine-simple.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-search-engine-simple.c#L75)); it is then the folder itself, whole (inferred: a result is a file by its address) |
| **Archive Manager** 44.8 | the whole archive, wherever one is ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L4481), `fr_window_activate_filter`) | the found files in one list, and one more column for the path. A command leads to the folder of one (`navigate-to`, enabled only then) | **never**: `file_data_respects_filter` says no to every folder (line 1187) |
| **Ark** 26.12.0 | the whole archive | the tree, with the folders on the way, all opened ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1718), `searchEdited`; [archivesortfiltermodel.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivesortfiltermodel.cpp), "always enable recursive") | **extracted whole, with what the search hides.** `getSelectedIndexes` goes to the model behind the filter, and `addChildren` adds every child there (lines 703 and 1188) |
| **Dolphin** 26.12.0, filter bar | what is loaded: the folder, and folders that are open in it | the same list, narrowed; an open folder stays if something in it matches ([kfileitemmodel.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemmodel.cpp#L1168)) | the folder on the disk, so whole (inferred, as for Files) |
| **Apple's guidelines** | "Default to a broader scope and let people refine it as they need" ([search fields](https://developer.apple.com/design/human-interface-guidelines/search-fields)); "Clearly display the current scope of a search" ([searching](https://developer.apple.com/design/human-interface-guidelines/searching)) | – | – |
| **Finder** | **not verified**: the pages of Apple's guide that could be fetched say nothing of it | – | – |
| **File Explorer** | the folder that one chose: "To find files stored inside a folder, search from a folder like Downloads"; "To do a slow but in-depth search, search from This PC" ([Microsoft](https://support.microsoft.com/en-us/help/4026289)) | not verified | not verified |

Two things follow that the reviews do not have.

- **Both GNOME apps show what was found and no folder on the way to it.** A folder whose row stands for less than the folder exists in neither.
- **On KDE our app differs from Ark**, the nearest app of all, in what "Extract" on a folder on the way does. Both answers can be defended, but amendment 63 was written without knowing Ark's.

## The options
Two questions, which can be answered apart: what the list shows (A to C), and what a folder on the way stands for (i or ii).

### (A) Narrowed, as built, and honest about it
A folder on the way says what it holds ("1 of 2 items"), the end of its extraction says so, and the empty page names the folder and offers the whole archive.
- *Types:* a count in the row (the store has both numbers), a way for a job to know that it was asked for part of a folder, words in `GnomeNothingFoundPlan` with a `{folder}` and a button.
- *Gives* the least change, and one meaning of a filter on four platforms.
- *Strongest objection:* it explains an oddity in place of removing it. In the archive of 100,000 the person still sees eight folders called `folder141` and has to go into each. Neither GNOME app does it.

### (B) What was found below this folder, in one list, as Files
Each row with its place, a way to its folder, the empty page naming the folder with "Search Whole Archive".
- *Types:* a layout of the snapshot, for instance `CollectionArrangement::found: FoundRowsLayout { InTheirFolders, InOneList { below: Option<EntryId> } }`; a rule and a field of GNOME's collection node that say which; the place in the cell of the name or a column; one catalog action for the way to the folder.
- *Gives* the behaviour of the app that every GNOME user knows.
- *Strongest objection:* Files looks from where one is because a disk is endless and slow to search. An archive is one listing in memory, and the store has searched all of it already. We would be throwing the answer away in order to offer a button that brings it back.

### (C) What was found in the whole archive, in one list, as Archive Manager and the guidelines
As (B) with `below` always the root, and no button.
- *Gives* the guidelines' own rule, and the same *cover* on all four platforms: a tree on KDE and macOS shows the whole archive's finds in any case. W2 cannot happen.
- *Strongest objection:* somebody who went into `src/` and types "main" meant `src/`. With a hundred thousand entries the finds from elsewhere bury theirs, and nothing narrows a search to a folder except typing its path, which nobody is told.

### What a folder on the way stands for, in a tree
- **(i) What the list shows of it**, as ruled. D6.3 holds without an exception; what one sees is what one gets. *Against:* it is seen only while the folder is open. Closed, or with more than 50,000 finds, where KDE opens nothing, it is a folder like any other, and somebody gets part of it and hears "finished". Ark does otherwise.
- **(ii) The whole folder**, as in Ark. A folder is a folder. *Against:* somebody who searched for `*.txt`-like names, selected all and extracted gets the entire archive, since the top folder is on the way to everything. And for a later "Delete" it would reach rows that nobody sees, which is what D6.3 exists to prevent.

## Proposition (a strawman, written to be attacked)
**On GNOME (C), and in a tree (i).** While there is a search, GNOME's list shows what was found in the whole archive, in one list, each with the folder that it is in and a command that leads there. A folder has a row only if its own name was found, and such a row is the whole folder, with everything in it. So no row on GNOME stands for less than it says.
What a search *shows* is each platform's own, in its plan with a `Because`. What it *covers* is not: it is the whole document on all four, and Windows, which shows one folder at a time as well, gets GNOME's answer when it is built. In a tree, on KDE and macOS, a folder on the way goes on standing for what the search shows of it, and an extraction that took part of a folder says that it did.

## What a ruling must decide
1. (A), (B) or (C) for GNOME; and whether Windows gets the same, or its own by M8.Win-c.
2. **Whether a platform may differ in what a search covers**, or in what it shows alone.
3. **What extracting a row does on every platform:** a folder that was found; a folder on the way in a tree, (i) or (ii); and "Select All" in a search, then "Extract Here". If (i): whether anybody is told that it was part of a folder, where, and in whose words.
4. **What is found in one list.** By amendment 63 the *path* is compared, so "docs" would list every file under `docs/` beside `docs` itself, which Files and Archive Manager, comparing names, do not. Names alone, or the path as now, or the path only once there is a "/" in the text? If a found folder and a file in it both have rows and both are selected, each comes out once (`everything_selected` sees to that).
5. Where the place is shown: under the name, as in Files, or in a column, as in Archive Manager. At 360 pixels `0043` leaves the name sixteen characters.
6. What the path bar says during a search, where Escape and closing the search lead back to (`0003` amendment 65), and what Return on a found folder does: go into it and end the search, or go into it narrowed.
7. The words of the empty page, and what `gnome.part.filter` cites.
8. In which order the finds stand: as the list was sorted, or by how well they fit ("Results should be ordered in a way that ensures that the most relevant items are displayed first").
9. The types: whether the layout is a field of `CollectionArrangement`, and what becomes of `EntryArrangement::SideBySide`.

## Things the advocates should weigh
- A list of a million rows in one parent is what the adapter was measured with (`docs/research/gnome.md` §8). What each letter costs when all finds are in one list, and are sorted together and not by folder, was not measured.
- The first letter finds nearly everything. In (C) the list jumps from the four rows of a folder to a hundred thousand and back within two letters. Does that read as a search?
- Of the three faults only W1 costs somebody something. If (C) is too much for one package, what mends W1 alone, and does it survive (C)?
- "Select All" in a search and "Extract Here" is a likely gesture. What it makes under (i), under (ii), and in one list are three different things on the disk: with folders, with everything, with folders.
- Motion 49 (accents) and "Show Items" (`0033` Deferred 1) want the same list.

## Meanwhile
As built. `gnome.part.filter` is to say in its text that the question is open (mend list, A9). Escape in the narrowed list (N2) is mended without waiting for this.

## Not checked
Files, Archive Manager, Ark and Dolphin were read and not run, by the reviewer of GNOME and for this motion; the reviewer of KDE ran Ark, but did not extract a folder out of a search there, and somebody should before this is judged. Finder and File Explorer were not seen, and what Explorer does with a folder among its results is not known. No type here was compiled.

## Run on 2026-12-27, after this motion was written
Ark 26.12.0, Files 51.1 and Archive Manager 44.7 (the motion read 51.2 and 44.8), with `docs/a.txt`, `docs/deep/b.txt`, `other/c.txt`. How, and captures: `docs/research/kde-idiom-rules.md`, "Run on 2026-12-27", and `docs/research/gnome.md` section 22. Dolphin's filter bar was not run.

**Confirmed**, each of which was only read or inferred above:
- **Ark extracts a folder on the way whole.** "b.txt" shows `docs`, `deep`, `b.txt`; `docs` extracted by "Extract" with "Selected files only" gives `docs/a.txt` too. The match alone gives `docs/deep/b.txt` alone. Ctrl+A in that search gives `a.txt` as well, but not `other/c.txt`.
- **Files** lists the found file alone, with "docs/deep/" under its name, and searches from the folder one is in. From inside `other`: "No Results Found", "No matches in “other”", "Search Everywhere".
- **A found folder in Files is the whole folder:** "docs" lists `docs`, "containing 2 items", and none of the files in it, so names are compared and not paths. (That the row says so was seen; it was not copied.)
- **Archive Manager** searches the whole archive wherever one is, adds a column "Location", and never shows a folder: "docs" gives an empty list.

**Contradicted:** nothing.

**New:**
- Ark does say something of it: the row of `docs` keeps the size of the whole folder, and the panel says "1 Folder, 1 File (1.5 KiB)".
- Under (ii), "selected all and extracted gets the entire archive" holds only if all top folders are on the way to something. In this archive `other` stayed out.
- Archive Manager's "Location" is out of view at the width its window opens with, 600, which bears on item 5 (where the place is shown).
