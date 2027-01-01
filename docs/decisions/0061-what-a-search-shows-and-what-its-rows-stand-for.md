# Decision 0061: On GNOME a search lists what was found in the whole archive, nearest first, and a folder in that list is the whole folder; in a tree the row says that it is a part

## Status

Decided 2026-12-27; litigated (motion 55; briefs `briefs/55-for.md`, `briefs/55-against.md`). A synthesis. The two briefs, written apart, agree on most of it. Sections 1 to 6 are built on GNOME (M3.AF, amendments 8 to 18), and section 7 on KDE with amendments 1 to 7 (M3.AK, amendments 22 to 27); on macOS it is planned.
Answers W1, W2 and N1 of `docs/research/m3-gnome-looked-at.md`. Amends `0003` amendments 63 and 65 (sections 2 and 5 here). `0003` D6.3 stands.

| Question of the motion | Ruling | From |
|---|---|---|
| 1. (A), (B), (C) | (C), and what is below the folder one is in comes first. Windows: cover and "no row stands for a part" are fixed, the look is M8.Win-c's | both; against on Windows |
| 2. What may differ | what is shown, never what is covered | both |
| 3. What a row stands for | one list: a folder is whole. Tree: (i), and the row says so beforehand. Nothing is said at the end of the job | against |
| 4. What is found | the text ends in the entry's own part of the path, the "/" before it included | against |
| 5. The place | under the name, cut at its *start* | both; the cut is Files' |
| 6. Path bar, Escape, Return | the bar stays; Escape goes back; Return on a folder ends the search and goes in | against |
| 7. Words | "No Results Found" stays, and is now true | both |
| 8. Order | near, then elsewhere; in each as the list is sorted; a heading over each | for |
| 9. Types | a field of `FilterSpec`; `EntryArrangement::SideBySide` is untouched | neither |

## Decision

### 1. Cover and layout

**A search covers the whole document on all four platforms.** How the finds are laid out is the platform's, in its plan, with a `Because`.

**A platform that shows one folder at a time must not show a folder on the way to a find.** There nobody sees what it holds. So GNOME, and Windows when it is built, use `InOneList`; KDE and macOS, whose lists are trees, use `InTheirFolders`.

```rust
// diogenes-store/src/collection/snapshot.rs
pub struct FilterSpec {
    pub text: String,
    pub ignoring_case: bool,
    /// How what is found is laid out. Does nothing while `text` is empty. From the plan, as `ignoring_case` is.
    pub found_rows: FoundRowsLayout,
}
impl FilterSpec { pub fn narrows(&self) -> bool { !self.text.is_empty() } }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FoundRowsLayout {
    /// Where they are, with the folders on the way to them. For trees.
    #[default] InTheirFolders,
    /// Every entry that was found itself, side by side under the root. No folder on the way.
    InOneList {
        /// What is below the folder one is in stands before the rest. At the top of the document it does nothing.
        nearest_first: bool,
    },
}
```

`DerivationBasis` gains `folder: Option<EntryId>`, the folder one is in, which the store fills in. It is not in `CollectionArrangement`, which holds for every open document.
Where the store compares a filter with `FilterSpec::default()` to learn whether there is one (`can_be_in`), it asks `narrows()`.

### 2. What is found

**An entry is found itself if a match ends in its own part of its path; the "/" before its name belongs to that part.**

| Typed | Rows in the one list |
|---|---|
| "b.txt" | `docs/deep/b.txt` |
| "docs" | the folder `docs`; not `docs/a.txt`, but `docs/docs-old.txt`, since it has the text in its own name |
| "docs/" | what stands directly in `docs`: `a.txt`, `deep` |
| "deep/b" | `docs/deep/b.txt` |

What is found itself, with everything in it, is exactly the set of `0003` amendment 63. The tree does not change by one row. In `FilterPattern`, a second state goes on after a complete match by falling back, where today's stops.

### 3. The snapshot of one list

- **The root's children are the finds, and nothing else is in the snapshot.** `locate` answers `(None, row)` for a find and `None` for everything else, what is in a found folder included. `child_count(Some(folder))` is 0. `is_expandable` stays true of a folder, so that one can go into it.
- **Order.** Near before elsewhere; in each part as the list is sorted. Folders do not come first (`0048` section 7: as side by side). Names that are the same go in the archive's order, as everywhere.
- **Near** is what is in `basis.folder` at any depth. The folder itself is not in itself.
- **`CollectionSnapshot::nearest_rows(&self) -> Option<u32>`**, O(1): how many rows are near. `None` if the list is not divided: no search, another layout, `nearest_first: false`, or at the top.
- **What it claims.** From or to `InOneList`: `Rebuilt`. From letter to letter within it: as now.
- **Sorting.** All names across folders are sorted once and kept only if a search finds more than a quarter of the entries; else what was found is sorted. On the worker, and given up for a newer letter.

### 4. What a row stands for

`everything_selected` asks the layout of the snapshot:

- **`InTheirFolders`:** as today. A folder stands for what the snapshot shows in it (D6.3).
- **`InOneList`:** a folder stands for itself and everything in it **in the table**. This is **one pass over the table for all selected folders together**, parents before children. It is not `EntryTable::everything_in` for each, which is O(n) every time: "Select All" with 20,000 found folders would never end. Where `passes_folders_over`, `is_led_through` does it, without the question to `locate`.
- Each entry comes out once, also if a found folder and something in it are both selected.

D6.3 holds: a found folder hides nothing that its row does not say. "Select All" takes both parts of the list. Paths on the disk are as they are in an extraction without a search.

### 5. Leaving the search

- **Escape, or closing the bar:** back to the folder one was in, which was never left (amendment 65). Of the selection, what is directly in that folder stays; the rest is no longer selected, since it cannot be seen.
- **`Intent::LocationRequested` while an `InOneList` search narrows:** ends the search *and* goes there, also to the folder one is in already. This is Return on a found folder, a button of the path bar, and Go Up. Nobody ever stands in a folder that is secretly narrowed.
- **New:** `Intent::FoundEntryShownInFolder { document, collection, entry }`. Ends the search, goes to the entry's folder, and selects the entry alone.
- **Both are shown in one step.** The store empties the filter, keeps the place as pending, and applies it when it installs the first snapshot of the new epoch. Until then the finds stay. Another letter, or another place, drops what is pending.
- The realiser closes its bar when the store's filter has become empty and its entry has not.

### 6. GNOME

```rust
// diogenes-plan/src/gnome.rs
GnomePartRealisation::SearchBar { /* as now */ found: GnomeFoundRowsPlan }

pub struct GnomeFoundRowsPlan {
    /// `true`. The realiser makes `FoundRowsLayout::InOneList { nearest_first }` of it: the plan crate does not know the store's.
    pub nearest_first: bool,
    pub place: GnomeFoundPlace,           // UnderTheName
    pub headings: GnomeFoundHeadings,     // shown only while the list is divided
    pub because: Because,                 // gnome.filter.whole-archive-nearest-first
}
pub struct GnomeFoundHeadings {
    pub near: PlanMessage,                // “In “{folder}””
    pub elsewhere: PlanMessage,           // “Elsewhere in “{document}””
}
GnomeCatalogAction::OpenItemLocation      // “Open Item Location”, Ctrl+Alt+O
```

- **The place** is a second line in the name's cell, in the style classes `caption` and `dim-label`, cut at its start, so that the nearest folder stays. It is the whole way from the top ("docs/deep/"), in both parts of the list. For an entry at the top it is the document's name, so that all rows are equally high. It is part of what a screen reader says of the row. Without a search the line is not there.
- **Headings** are GTK's: `GtkColumnView:header-factory`, set only while `nearest_rows()` is `Some`. `GnomeCollectionModel` implements `GtkSectionModel`; `section` answers from `nearest_rows()`. A part without rows has no heading. If nothing near is found, the first line is "Elsewhere in “plain.zip”", which is what the second person of the motion should have been told.
- **When the border moves.** If a row that stays becomes the first of its part, or is no longer, and the splice does not cover it, `items-changed` is made one row longer. GTK demands it of the model (below).
- **The view goes to its top** after each change of the text. GTK otherwise scrolls the first heading out of sight.
- **The path bar stays.** It says where one is, and is the way out.
- **Open Item Location** is in the row's menu and works only in a search with exactly one row selected. Otherwise it is hidden.
- **The empty page** keeps its words. `gnome.part.filter` keeps its source, and its text no longer says that the question is open.

### 7. KDE and macOS: the row says that it is a part

```rust
impl CollectionSnapshot {
    /// Of a folder that is on the way to what was found: the files shown in it, and all of them. `None`: nothing in it is
    /// hidden, or there is no search in folders.
    pub fn shown_part_of(&self, folder: EntryId) -> Option<ShownPart>;
}
pub struct ShownPart { pub files: u32, pub of: u32 }

// diogenes-plan/src/kde.rs, in FilterBar
partly_shown: KdePartlyShownPlan { column: ColumnId /* size */, words: PlanMessage /* “{files} of {total} files” */, because: Because }
```

- The words stand in the "Size" cell of the folder, which is empty today and in which Dolphin counts a folder's items. They are in the row's tool tip and in its accessible description too, so they are not lost if the column is hidden or the cell is cut. They make no column wider (`0062`).
- The counts are made once for each filter, on the worker, from the last entry to the first. Where the table `passes_folders_over`, the answer is `None`, and the information panel's count is what remains.
- They do not take part in sorting.
- **No remark at the end of a job, and no new cause in the account of `0033`.**
- macOS gets the same field in its plan; column and words are M8's to confirm against AppKit's habits.

### 8. In which order it is built

1. **Store and GNOME with `nearest_first: false`:** sections 1 to 5, the place, the command. This mends W1, W2 and N1 by itself.
2. **Near and elsewhere:** `folder`, `nearest_rows`, the headings.
3. **KDE's row** (section 7), which depends on neither.

1 and 2 may be one package. **Done** means: run on GNOME at 360 and 900 pixels with the motion's archive, and with one of 100,000 entries; "b.txt", "docs", "docs/" and "read" from inside `docs`; "Select All" and "Extract Here" in a search, compared with KDE's on the disk; a screen reader's tree dumped. The scale session runs with `InOneList` and 10⁶ entries, and once with 20,000 found folders selected. The interface is held no longer than a `Rebuilt` holds it today (75 to 82 ms).

## Why

- **A row that means less than it says is best not there.** (A) would explain it on the row, on the empty page and after the job, and again for every later verb.
- **Whole archive.** GNOME's guidelines ask for it, GNOME's own archive app does it, and the store has the answer already. Files begins at a folder because a disk is slow to search. That reason is not ours.
- **Nearest first,** because the same page of the guidelines asks for the most relevant first, and the folder somebody walked to is the only sign of relevance there is. Without it, "mo" typed in `crates/diogenes-store/src` puts that folder's nine finds at row 72 and after. Both briefs propose it; no GNOME app does it, and that is said below.
- **Two headings and not one.** The brief against leaves the first out, because the path bar names the folder. Run, GTK keeps an empty gap of some 24 pixels there. A name is better than a gap, and a screen reader then hears both.
- **The end of the match, and not names alone,** so that one letter more ("docs/") leads into the folder, "deep/b" works, and all platforms find the same.
- **"/" before the name, and not after it** (the brief for): only so are the two sets equal. After it, an empty folder `docs` is found by "docs/" in the list and not in the tree.
- **Flat, and resolved through the table,** and not with the children of found folders laid down in the snapshot (the brief for). That needs a rule against laying a folder down twice, and gives an entry two places where `places` holds one.
- **A field of `FilterSpec`,** because the realiser already takes `ignoring_case` from the plan and passes it there. Neither brief said how the store learns the layout.
- **On the row, not after the job.** Beforehand somebody can still decide. Afterwards the folder is on the disk; and on KDE "Select All" in a search always has folders on the way in it, so the remark would come after the most ordinary gesture, which did just what was asked. A warning that is mostly wrong is not read when it is right.
- **(i) and not Ark's (ii).** D6.3 binds, and neither brief asks to change it. Ark is the owner's reference on KDE, so this is a known departure; it is under "Deferred".

## What was checked

| Claim | How | Found |
|---|---|---|
| The guidelines: global, live, most relevant first | [read](https://developer.gnome.org/hig/patterns/nav/search.html) | as quoted by both |
| Archive Manager lists flat and hides its location bar | [source, 44.8](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c), lines 4488, 1606, 5009 | true |
| Files: "Open Item Location", Ctrl+Alt+O | [source, 51.2](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c), lines 6919, 9472 | true |
| Files: how the place is cut | `nautilus-name-cell` in the same tag | at its **start** (`ellipsize: start`), in `caption` and `dim-label`. The brief for has it cut in the middle |
| Set equality of section 2 | the experiment of the brief against, compiled and run again | 1,509,120 entries agree |
| How the finds are buried | counted again with a script of our own, 2,704 entries | "m" from row 367, "mo" 72, "mod" 65, "sel" 20. "diogenes": 41 names, 2,704 paths. The brief's numbers, but for files added since |
| Headings in a column view | [`set_header_factory`](https://docs.gtk.org/gtk4/method.ColumnView.set_header_factory.html), since 4.12; `SectionModelImpl` in `gtk4` 0.11.5, in the cargo registry | true; one method, `section` |
| A border that moves | [`sections_changed`](https://docs.gtk.org/gtk4/method.SectionModel.sections_changed.html): it "must cover all positions that used to be a section start or that are now a section start"; a larger `items-changed` is preferred to two signals | **neither brief has it.** Section 6 does |
| The headings, run | GTK 4.24.1, 360 pixels, a Python stand-in and not our adapter; 99,996 rows added | painted after 108 ms, 203 rows asked for; the view scrolled by 24 pixels; an empty first heading leaves a gap |
| Dolphin counts a folder's items in a cell | [source, 26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kfileitemlistwidget.cpp), line 74 | true ("%1 items") |
| `everything_selected`, `everything_in`, `locate`, `LocationRequested`, `can_be_in` | read | as the briefs say; `everything_in` is O(n) for *each* folder |
| Explorer | [Microsoft](https://support.microsoft.com/en-us/help/4026289) | advises to search from a folder. How it shows a found folder is still not known |

**Misstatements in the briefs**

- **For:** the rows of the list with what is in them "are the finds of the tree". Not with its "docs/" and an empty folder. Its 1500 cases compared files only, and it says so.
- **Against:** resolving through `EntryTable::everything_in` is given as ready. For one folder it is; for many it is O(folders × entries).
- **Against:** the proposition "says nothing of files". True of the strawman; the brief for settles it by the same rule.
- **Against:** the first heading can be left out. It can, and leaves a gap.

**Not checked:** our app with any of this; the brief for's times of the store (90 ms at 10⁵ and 905 ms at 10⁶ entries for the first search), which were not run again; Finder and Explorer; Apple's page, which could not be read without a browser; a screen reader on headings.

## What the losing side got right

- **The end of a job is where W1 was noticed** (for). Somebody who does not look at the "Size" cell gets part of a folder on KDE and hears "finished". If that is reported, the class it proposes, known and not alarming, is the first thing to try, and only where a folder on the way was selected *without* its finds being selected too.
- **Neither GNOME app has these headings** (both say so of themselves). Whoever knows Files sees something new. `nearest_first: false` is one word in the plan.
- **Files is what every GNOME user knows** (the motion's B). Whoever is in `src` often means `src`, and "Select All" takes what is elsewhere too.
- **(A) is one meaning of a filter on four platforms** and the least work.
- **The strawman's (ii), Ark's:** a folder is a folder, and nobody is ever left with half of one.
- **A path bar over rows from elsewhere** (for) names a folder that most of them are not in.

## Consequences for other areas

- **`0003`:** amendment 63 gets "in one list, only what was found itself has a row, and a folder there is whole"; 65 gets "except that going to a folder ends a search in one list". The documentation of `FilterSpec` and of `DerivationWorkers::resolve` says both.
- **`0033`** is untouched. Its Deferred 1, "Show Items", can use `InOneList` with another source of the finds.
- **Windows (M8.Win-c)** begins with `InOneList { nearest_first: true }`, because Microsoft's own advice makes the folder matter. Its words, its headings and where the place stands need a source or a look at Explorer. The cover and "no folder on the way" are not its to change without a new motion.
- **macOS (M8, the collection):** section 7, confirmed on the runner.
- **Actions that destroy (later):** on a found folder they reach what the list does not show. Their question has to give the number of everything that `everything_selected` returns.
- **Motion 49 (accents)** changes what a letter matches and nothing here.
- **`docs/research/gnome.md`** should be given the two facts on sections: the cover that GTK demands, and the scroll with its gap.

## Deferred / open

1. **Ark's (ii) on KDE.** The owner thinks of Ark there, and D6.3 was written without knowing what Ark does. *Settled by* asking the owner, with both results on the disk before them. Until then (i).
2. **What Explorer and Finder do** with folders among the results. *Settled by* M8, on a real desktop. Until then as under "Consequences".
3. **The first search at 10⁶ entries,** near a second on the worker by the brief for, and more with accents. *Settled by* the scale session with the rule of section 3. Until then the last rows stay while it runs.
4. **Whether two headings read as one search** at 360 pixels, and to a screen reader. *Settled by* looking, before step 2 is called done. If not: `nearest_first: false`.

## Revisit if

- Somebody extracts what is "elsewhere" by "Select All" without having meant it.
- Somebody on KDE is surprised by a part of a folder although the row said so.
- "1 of 2 files" is taken for a size, or is cut in most languages.
- Files or Archive Manager divide their results, or Files begins to search everywhere.
- The guidelines on search change.
- M8 finds that Windows' users expect the folder alone.

## Amendments

Nothing above this heading was changed.

### 2026-12-31: by the owner (0019 D22; built by M3.AK)

Deferred 1 is settled. The owner was shown both results and chose "Whole folder like Ark" for KDE.

1. **Section 4, `InTheirFolders`, "A folder stands for what the snapshot shows in it (D6.3)"** is no longer the one rule of a tree. What a folder on the way to a find stands for is a choice of the plan:

   ```rust
   // diogenes-store: FilterSpec::found_rows
   pub enum FoundRowsLayout {
       InTheirFolders { a_folder_on_the_way: FolderOnTheWay },
       InOneList { nearest_first: bool },
   }
   /// What is acted on when a folder is selected that a search shows only because a find is in it.
   pub enum FolderOnTheWay {
       /// The folder and everything in it in the table, shown or not. Ark's way.
       IsTheWholeFolder,
       /// What the snapshot shows in it. D6.3 of 0003 as it was written.
       IsWhatIsShownOfIt,
   }
   ```

   KDE's plan says `IsTheWholeFolder`, and its `Because` names D22 and the run of Ark. macOS's says `IsWhatIsShownOfIt` until M8 has looked at Finder (Deferred 2); nobody has decided that for good. The names are the builder's to better; the two meanings are not.
2. **`IsTheWholeFolder` is resolved as `InOneList` resolves a found folder:** one pass over the table for all selected folders together, each entry once. A file that the search hides and whose folder is not selected is not taken: Ark's "Select All" left `other/c.txt` where it was.
3. **Section 4, "D6.3 holds: a found folder hides nothing that its row does not say"** is true on KDE only through section 7. A folder on the way now hides files that will be extracted, and the "Size" cell, the tool tip and the accessible description ("1 of 2 files") are what says so. Section 7 is therefore not an ornament on KDE: M3.AK builds the rule and the words together, never the rule alone.
4. **Section 7, "No remark at the end of a job"** stands. The count at the end of a job is of what was extracted, which is now all of the folder.
5. **"What the losing side got right", first bullet,** was about getting a part and hearing "finished". On KDE that cannot happen any more. The opposite can: more comes out than the list showed. "Revisit if", second bullet, reads for KDE: somebody is surprised by files they did not see.
6. **"Consequences", actions that destroy:** holds on KDE for a folder on the way as for a found folder: the question gives the number of everything that `everything_selected` returns.
7. **Deferred 2** now carries macOS's half of this question too: whether a folder on the way is whole there.

### 2026-12-31: while sections 1 to 6 were built (roadmap M3.AF)

Built: steps 1 and 2 of section 8, with `nearest_first: true`. Section 7 and amendments 1 to 7 are M3.AK's; where `FolderOnTheWay` goes is said above `FoundRowsLayout`. Each of these **fills a gap**, unless it says that it departs.

8. **`CollectionSnapshot::parent_shown(folder)`** says whose children a view of one folder at a time shows: nobody's, the root, while the finds are in one list, and otherwise `folder`. Every place that had the current folder for a parent asks it.
9. **`FoundEntryShownInFolder` works without a search and out of a tree too:** it goes to the entry's folder and selects it. An entry that the listing does not have is `StoreDiagnostic::NoSuchEntry`, and nothing else happens.
10. **What is selected after a search that ended by going somewhere:** in the folder that one was in, what stays after Escape (section 5); in any other, nothing. To ask for the filter that is already asked for is no "other letter" and does not drop where one is going.
11. **The last button of the path bar**, the folder one is in, does something now: it ends the search, which section 5 asks of "a button of the path bar". Without a search the store ignores it.
12. **`OpenItemLocation` is planned for an occasion of its own**, `GnomeCatalogOccasion::WhereFoldersAreSearched`: a list side by side has no folders to go to. It stands after "Open" in the row's menu, where Files has it (`nautilus-files-view-context-menus.ui`, 51.2).
13. **A new check of a plan, `gnome_what_a_search_found_says_where_it_is`:** the near heading names the folder and the other one the document, and whoever has the list in folders has the way to a find.
14. **The place of an entry in ten thousand folders** is cut after some 1,000 letters from its near end, before it is cut on the screen. Each row in view would else go up all of them. A document that is in another archive has no name of its own yet (`M4.L`), and is "/" for a place.
15. **The first heading is kept in view by the realiser.** `gtk_column_view_scroll_to` brings the row to the edge and leaves its heading above it (`docs/research/gnome.md`, section 26). So after each change of the text the list is held at 0 until it has been laid out. The first row is where the keyboard goes on from.
16. **Where one stands after a search:** at what is selected there, which is what one went to; after Escape at the row one was at, if it is in this folder.
17. **"The scale session with `InOneList`" also holds how long the job takes to know what 20,000 found folders have in them:** a second at most, and it is some milliseconds. That is no `update`, and nothing noticed it when it was done for each folder.
18. **Deferred 4 is settled: the two headings read as one search at 360 pixels**, so `nearest_first` stays `true`. They stand in one list under one entry, both fit, and the second begins with "Elsewhere". Looked at in `docs/milestones/m3/gnome-search-360.png`, and with a long name for the archive in `gnome-search-long-name-360.png`. In the accessibility tree a heading is a `row header` between the rows. Nobody has *heard* it.
    *2027-01-01 (third reading):* this settles the half of Deferred 4 that is for the eye. The other half, whether the two headings read as one search to a screen reader, is open: nobody has heard them. What Orca would say can be read without a voice (`docs/research/names-that-cannot-be-seen.md`, section 8).
19. **When the window changes its height the first heading stays whole.** GTK keeps the first row at the same part of the height and pushes some of the heading out; the realiser puts it back.
20. **Deferred 3 is settled for now:** at 10⁶ entries the first letter waits 260 ms on the worker and each one after it 60 to 100 ms (`docs/research/gnome.md`, section 26). Accents are not in that (motion 49).

### 2027-01-01: by 0073 (litigated, motion 72; built by M3.AQ)

21. **Sections 1, 5 and 6, on GNOME.** Section 1: `FoundRowsLayout::InOneList` has one more field, `first_find: FirstFind`, and with `IsSelectedUntilSomebodyChooses` a search selects its first row with every new text (`0073` sections 1 and 2). Section 5: what stays selected after a search is somebody's from then on, also if the search had selected it. Section 6: Return and "Open Item Location" work from the search entry and wait for the finds of the text that is typed, Down goes to the list at once, and "Open Item Location" is also enabled while finds are awaited (`0073` section 4). Amendment 16 holds. KDE and macOS, in folders, have no `first_find`.

### 2027-01-01: while section 7 and amendments 1 to 7 were built (roadmap M3.AK)

On the disk KDE now has what Ark left there, for each of the three selections (`docs/milestones/m3/kde.md`, "A folder on the way to a find"). Each of these fills a gap, but where it says that it departs.

22. **Section 7, the field of the plan, departs in the letter.** `KdePartlyShownPlan` has the rule and the words together, as amendment 3 asks: `stands_for: KdeFolderOnTheWay` beside them, of which the realiser makes the store's `FolderOnTheWay`. `words` is called `text`, as in the other plans of a message. `column` is an `Option`: an app may offer no column of sizes, and then the tool tip and the description say it alone. The field itself is `None` where no folder has anything in it, in a list side by side. macOS has the same with `IsWhatIsShownOfIt`.
    *2027-01-01 (third reading):* **confirmed.** Amendment 3 asks for the rule and the words together, and the owner's order left the names to the builder; the two meanings are as ordered. What is said here of `column` is replaced by no. 28: KDE's plan has `text`, `text_of_one` and `in_a_cell`.
23. **What is counted:** everything in the folder that is not a folder, at any depth. So a folder of which a search hides nothing but empty folders says nothing, and `shown_part_of` is `None`. Without a word of the plan the store has `IsWhatIsShownOfIt`.
24. **The tool tip is that of every cell of the row,** since the cell that says it may be cut; the doubt's stays on the name alone. The accessible description is that of the cell with the name alone, or a screen reader says it once for each column. Of a folder that is also in doubt both are said, the doubt first: it is about the thing, and the other goes with the search.
25. **A `Spliced` change claims nothing about how much is shown of a folder that stays.** Rows that come into `docs` change what `docs` says. In the splices it would be taken out with everything in it. So whoever shows it asks again, and KDE paints its rows again after a `Spliced`, for which Qt by itself paints nothing if the folder is closed. Where no row moves, as when a hidden file is listed, `CellsChanged` names the folder.
26. **A check of KDE's and of macOS's plan:** the text has both "{files}" and "{total}", and the column is one that a list of the plan has. Else a folder would stand for more than is shown and say so nowhere.
    *2027-01-01 (third reading):* for KDE replaced by no. 28: its check is of the sentence, and the cell has one of its own. For macOS it stands.
27. **Seen, and not changed: "Revisit if", third bullet, holds in English.** At 10 points "Size" is 77 pixels wide, and "1 of 9 files" is the longest that fits. From ten files on the cell is cut in its middle, "1 of …files", and that leaves out the one number that matters. The tool tip and the description have it whole. The words and the width are both ruled, so neither was touched.
    *2027-01-01 (third reading):* answered by no. 28: the cell has "+10", and the words are beside it.

### 2027-01-01: by 0074 (litigated, motion 73; built the same day, M3.AR)

28. **Section 7, on KDE, and amendments 22, 26 and 27.** "The words stand in the "Size" cell" becomes: "The cell has the files that are not shown, as an addition; the words are in the tool tip, the accessible description, and what a screen reader is told of the cell (`0074`)." `KdePartlyShownPlan` has `text`, `text_of_one` and `in_a_cell` in place of `column` (amendment 22); KDE's check of amendment 26 stays for the sentence and the cell gets its own (`0074` section 2); what amendment 27 saw is what `0074` answers. "Revisit if", third bullet, is answered for KDE. macOS keeps its plan and its check.
