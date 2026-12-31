# Decision 0069: Folders stay on top of a list that is turned round on GNOME, KDE and macOS, and go below the files on Windows, where the setting says so

## Status

Decided 2026-12-31; litigated (motion 50; briefs `briefs/50-for.md`, `briefs/50-against.md`). A synthesis.
From the brief for: the platform's file manager decides, the plan says it, and the shape of the types. From the brief against: a switch that says "first" must not mean "last", so the words change in the same commit as the order. The rule for what happens if Explorer cannot be looked at, and that nothing is built before then, are the judge's.
Amends `0045` amendment 9 ("holds in either direction") for Windows, the meaning of `StandardSettingRole::FoldersBeforeFiles` (`0048` section 1), and closes "One difference stays" of `0048` amendment 15. Answers `0048` Deferred 3 for one row on one platform. Not built.

| The motion asks | Ruling |
|---|---|
| 1. (a), (b) or (c) | (b): first on GNOME, KDE and macOS, last on Windows |
| 2. What counts as having seen Explorer | a program that reads the order back from the shell's view, or a person's look with a screenshot and the build number. Due before M8.Win-c shows a list. If neither can be had, the accounts decide, and the reason says so |
| 3. The node | one type in all four plans, one rule each; an app may override it |
| 4. macOS | on top for every column, by our setting. Whether Finder's narrower preference may start it is the business of `0019` D17's package |

## Decision

### 1. The rule

**Where the folders go when the order is turned round is what the platform's own file manager does.** Files, Dolphin and Finder are the witnesses for GNOME, KDE and macOS; Explorer is the one for Windows. Ark and 7-Zip are nearer to our app and are not the witness: people learn from the file manager how folders behave.

This applies only where folders are grouped at all: the setting is on, and entries are in folders. Side by side, and in a search that lists what it found in one list, nothing is grouped (`0048` section 7, `0061`).

| | Ascending | Descending |
|---|---|---|
| GNOME, KDE, macOS (setting on) | folders, files | folders, files |
| Windows (setting on) | folders, files | **files, folders** |
| any (setting off) | by the column alone | by the column alone |

Inside each of the two groups the order is as today: turned round with the direction, equal values by name ascending, absent values last.

### 2. The types

```rust
// diogenes-store/src/collection/order.rs
/// Where folders go in a list whose order is turned round, if they are grouped at all (0069).
///
/// A habit of the platform, and nothing that a person sets. Whether they are grouped is, and is
/// `CollectionArrangement::folders_first`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldersWhenReversed {
    /// Above the files in either direction: a direction is about what is inside the two groups.
    StayFirst,
    /// Below the files: a direction turns the whole list round, the two groups included.
    GoLast,
}

// diogenes-store/src/collection/listing.rs. `EntryPresentation::new` sets `StayFirst`.
pub struct EntryPresentation { /* … */ pub folders_when_reversed: FoldersWhenReversed }

// diogenes-plan: shared by the four, as `SettingDefaultPlan` is. The crate does not know the store, hence its own enum.
pub struct FoldersWhenReversedPlan { pub folders: PlannedFoldersWhenReversed, pub because: Because }
pub enum PlannedFoldersWhenReversed { StayFirst, GoLast }
// In each of GnomePlan, KdePlan, MacosPlan, WindowsPlan, at the top level:
pub folders_when_reversed: FoldersWhenReversedPlan,

// archiver-core: asked for, as `defaults` is, so that no program forgets it
ArchiverComposition::new(platform, defaults, folders_when_reversed, waker, jobs, settings)
```

- **It is not in `CollectionArrangement`.** That holds what a person has set and is made by the application, which knows no plan.
- In `present.rs`, `sorted` partitions as now, and puts the files before the folders if the direction is `Descending` *and* the value is `GoLast`. Nothing else in the store changes; a new direction is `CollectionChange::Permuted` already.
- Each `main.rs` translates its plan's value into the store's. The KDE gallery sets the field of its `EntryPresentation` from its own plan.

### 3. The four rules

Each is `<platform>.collection.folders-when-reversed`, one row in the idiom's table.

| | Value | What the reason cites |
|---|---|---|
| GNOME | `StayFirst` | Files' comment in `nautilus_list_view_sort`: "it would display directories last!" |
| KDE | `StayFirst` | Dolphin's `lessThan`. Names Ark as the exception |
| macOS | `StayFirst` | that Finder was not seen, and that its option is for sorting by name alone |
| Windows | `GoLast` | what section 5 finds, with the build of Windows and the date. Names 7-Zip as the exception |

An app that knows better replaces the row, or sets `presentation.folders_when_reversed`. No arm of `OverrideChange` is added until an app wants one.

### 4. The words on Windows, in the same commit as the value

`WindowsSettingRoleRule` gains `header: Option<&'static str>` and `description: Option<&'static str>`; `None` is what the definition says. The row for `FoldersBeforeFiles` has:

- header: **"Keep folders together"**
- description: **"Folders are above the files, or below them when a list is sorted in descending order."**

`GoLast` with the header "Group folders first" is a fault. The Windows idiom crate has a test that holds the two together: if the value is `GoLast`, the row has a header and a description of its own.

A refusal that names the setting on Windows uses the planned header (`0060`). The id `group-folders-first`, what is stored under it, and the labels on the other three platforms stay.

The documentation of `StandardSettingRole::FoldersBeforeFiles` becomes: "Folders stand together, apart from the files, and before them in a list in ascending order. Where they go when the order is turned round is each platform's (0069)." The note in `wording.rs` ("folders stand before files in every list") follows, as does the summary of `windows.setting.folders-before-files`.

### 5. Looking at Explorer

Before M8.Win-c shows a list, one of these:

1. **A small program on a hosted runner**, `windows-11-arm` if it can show a shell view there, else `windows-latest`, which is Windows Server. In a folder with `Alpha/`, `Zulu/`, `mike.txt`, `november.txt` and set dates it takes the view's `IFolderView2`, sorts by name, date modified and size in both directions (`SetSortColumns`, one column at a time), and reads the items with `SVGIO_ALLVIEW | SVGIO_FLAG_VIEWORDER`. If no Explorer window can be had there, `IExplorerBrowser` hosts a shell view in the program itself. The direction is judged by the order of the two *files*, since Microsoft's page has the two constants described the wrong way round. A `.zip` is opened too; what it does is recorded and decides nothing.
2. **Or a person's look** on Windows 11: the same folder, sorted by "Date modified" and by "Name" both ways, with a screenshot of each and the build number. Nobody may have pressed Shift and clicked "Name" there before, which changes it.

The result goes into `docs/research/windows-idiom-rules.md`.

| What is found | Then |
|---|---|
| last for name and for date | `GoLast` and section 4, as ruled |
| first for both | `StayFirst` on Windows, its reason says what was seen, and section 4 is not built |
| the two differ | `StayFirst`, and this record is reopened with the finding |
| neither way could be had when M8.Win-c is otherwise done | `GoLast` and section 4, with the reason "by users' accounts; not seen". The same accounts are what `0048` has the Windows default on |

### 6. When

**One package, before M8.Win-c, and nothing now.** There is no list on Windows yet, and the other three do already what is ruled for them; a node with one value on all four would say nothing. Until then the code stays as it is.

Its tests:
- in the store, both values, both directions, by name and by another column, with the setting on and off;
- side by side, nothing moves with either value;
- the pair of value and words of section 4;
- `cargo xtask plan --explain windows group-folders-first` prints the header and the reason.

The test `folders_come_first_whichever_way_it_is_sorted_…` stays for `StayFirst`.

## Why

- **It is what the experiment is about.** The vision asks that a long-time user "should be unable to tell". Everybody on Windows meets this with a click or two on "Modified", now that the owner has the folders grouped there from the start (`0019` D17). The bar for Windows in `VISION.md` is "a current first-party Windows 11 app"; the first-party program with such a list is Explorer.
- **The two halves of one habit have one source.** `0048` starts the setting on for Windows because of a sentence that says "before (or after, when sorting descending)". To take the first half of it and call the second hearsay is not consistent.
- **The best argument against is about words, and words can be mended.** A switch "Group folders first" that sends the folders to the bottom is a defect, and the proposition as the motion had it would have shipped it. A header and a description that say what happens cost one row of a table. That it is wanted on one platform alone is no objection: a plan is where one platform differs.
- **Neither order is simply better for the task.** With folders on top, "newest first" can put the newest file under sixty folders; with folders below, the way into a folder can be under five thousand files. Where the task does not decide, habit does.
- **7-Zip, Files (the community's) and the old File Manager show that people on Windows tolerate the other order,** and not that they expect it. None of the three is the current first-party app.

## What was checked

Read by the judge on 2026-12-31 unless it says otherwise. **No file manager was run by the judge, and nobody has seen Explorer or Finder.**

- **Ark 26.12.0**: folders are decided inside `lessThan`, without regard to the direction ([source](https://github.com/KDE/ark/blob/v26.12.0/part/archivesortfiltermodel.cpp#L70)). The brief for ran it and saw them last.
- **Dolphin 26.12.0**: both briefs ran it, independently, and saw folders first in both directions.
- **Files**: the comment is as quoted ([50.5](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-list-view.c#L267)). The brief for ran 51.1 and saw them first.
- **7-Zip**: `CompareItems` answers for folders before it looks at `_ascending`, and the first click on a time or a size sorts descending ([PanelSort.cpp](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/FileManager/PanelSort.cpp)). As the brief against has it.
- **Files (files-community)**: `OrderBy(PrioritizeFilesOrFolders).ThenByDescending(…)`; folders first unless told otherwise ([SortingHelper.cs](https://github.com/files-community/Files/blob/main/src/Files.App/Utils/Storage/Collection/SortingHelper.cs)). **`winfile`**: directories are decided before the date ([wfdir.c](https://github.com/microsoft/winfile/blob/master/src/wfdir.c)). Both as claimed.
- **Explorer, the mechanism.** `CompareIDs` gets a column and two documented flags, and no direction ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellfolder-compareids)). Raymond Chen, 2005: "Explorer tries to keep all folders together" ([source](https://devblogs.microsoft.com/oldnewthing/20050125-00/?p=36603)). The Windhawk mod mixes the two by hooking `CFSFolder::CompareIDs` alone, and says of the stock order "before (or after, when sorting descending)" ([source](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/mix-files-and-folders-sorting.wh.cpp)). So the grouping is in a comparison that does not know the direction, and whoever reverses it reverses the grouping. An inference, and a good one.
- **Explorer, accounts.** A search's summary of a thread on [ElevenForum](https://www.elevenforum.com/t/explorer-make-folders-stick-to-the-top-when-sorted-by-date.35234/) has them at the top when sorted by date ascending and at the bottom when descending; the page itself refused the request (403), as did WinHelpOnline. No account was found that says otherwise.
- **Explorer has a way to keep them on top**: a volunteer moderator's "Shift-Click the Name column heading. That will lock the folders to the top of the list" ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/6881094), 2023). It is not a visible setting.
- **`SORTCOLUMN`**: Microsoft's page has `SORT_DESCENDING` as "sorted in ascending order" and the reverse ([page](https://learn.microsoft.com/windows/win32/api/shobjidl_core/ns-shobjidl_core-sortcolumn)). As the brief for says.
- **`windows-11-arm`** exists beside `windows-latest` ([runner images](https://github.com/actions/runner-images)). Whether a shell view can be shown there was not tried.
- **Our code**: `sorted` is as the motion says. `diogenes-store` and `diogenes-plan` do not depend on each other, so two enums are needed. `ArchiverComposition::new` takes `defaults` for the reason given above. Windows' header comes from the definition's phrase today, "Group folders first".

**Of the briefs' claims that the outcome turns on, none was found false.** Two of the brief against need a gloss. It has Windhawk's "not a UI setting" beside the moderator's Shift+click: Explorer has no *visible* setting, but a person can have (a) there. And its reading of the owner's "group folders first" (`0019` D12) as naming a place in every direction goes further than the words: the direction was not spoken of there, nor in D17.

## What the losing side got right

- **The label is the promise.** Without section 4 this ruling would be wrong. If the words turn out not to work, (a) is the way back, not a cleverer switch.
- **The way in is under five thousand rows.** Windows' list shows one folder at a time (`0061`), so a folder at the end of a long list is a door that is out of sight, and with us no setting gives folders on top of a descending list. Explorer's Shift+click does.
- **In an archive manager on Windows, folders on top is no foreign habit:** 7-Zip does it both ways, and sorts by date descending on the first click.
- **People ask how to get rid of Explorer's order.** (Others ask for the files on top: a thread is called ["how to have files at top?"](https://www.elevenforum.com/t/file-explorer-how-to-have-files-at-top.48625/latest). Only its title was seen.)
- **A value of the plan has to be carried by each program.** An app that builds its own `EntryPresentation` and forgets it is wrong on Windows alone, silently.
- **Its fallback is the better design if a choice is ever offered:** a `FolderPlacement` with a name for each of among, first, and first-then-last, instead of a second meaning of "first".

## Consequences for other areas

- **Roadmap:** a small package before M8.Win-c, with section 5 as its first step. M8.Win-c names it as a requirement.
- **M8.Win-c** and whoever writes Windows' settings page take header and description from the plan, and never from the definition's phrase. The same for a refusal (`0060`).
- **`0019` D17's package (macOS)** decides what starting from Finder's preference means, since Finder's holds for sorting by name alone and ours for every column. Until then ours holds for every column in both directions.
- **M3.AF, M3.AK and the searches of `0061`** are not touched: nothing is grouped in one list. In a tree that a search has narrowed the rule holds as without a search.
- **A second app** with a collection in folders passes its plan's value into `EntryPresentation`. The documentation of the field says so.

## Deferred / open

1. **What Explorer does:** section 5 settles it. Until then the code is as it is, and no Windows list exists.
2. **A way to keep folders on top of a descending list on Windows**, like Explorer's Shift+click on "Name". Settled by somebody asking for it; M8.Win-c may look at what Shift+click does in Explorer while it is there. If built, it is the `FolderPlacement` of the brief against.
3. **Finder in a descending list by name**, with its option on. One look on a Mac, in D17's package.
4. **Whether a ZIP opened in Explorer differs** from a folder on the disk. The probe records it.

## Revisit if

- section 5 finds folders first, or finds that columns differ;
- people on Windows report that they cannot find their folders in a list that is turned round, or that they read the switch as broken;
- Microsoft changes Explorer's order or gives it a setting: then its words are ours;
- a setting for the place of folders is wanted on any platform;
- Files or Dolphin changes its order.
