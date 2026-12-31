# Brief for motion 50: folders go where the platform's own file manager puts them

**Position.** Whether folders stay on top in a reversed list is a habit of the platform, so each plan should state it with its reason: *first* on GNOME, KDE and macOS, *last* on Windows. The value *last* goes into Windows' plan only in the commit that records Explorer doing it, and Windows says *first*, with "not seen yet", until then. The cost is one enum, one plan node, one constructor argument and one Windows label; in return, a Windows user who clicks "Modified" for the newest file finds it in the first row, where I believe Explorer puts it.

## The proposition, sharpened

The strawman, on yes, is option (b) once somebody has seen Explorer do it. `0019` D17 is that yes. I keep its substance and change five things.

| Changed | Why |
|---|---|
| **The rule for choosing a witness is stated:** the platform's *file manager*, on all four | Otherwise "KDE follows Dolphin over Ark" and "Windows follows Explorer" look like two principles |
| **"Seen" is a program and its output,** and not a glance | It can be run again when Explorer changes |
| **The node is at the top of the plan,** beside `GnomePlan::name_order`, and not in the collection node | It is about every list and no declared thing (`0048` no. 10) |
| **It reaches the store as a program constant,** and not in `CollectionArrangement` | That struct holds what a *person* sets and is made by the *application*, which knows no plan. Every app would have to copy a platform fact through it |
| **Windows words the setting itself** | "Group folders first" is untrue there in a reversed list. This is the best objection to (b), and it has a direct answer |

## What was run and read today

The motion says that no file manager was run. Three have been now: one folder (or zip) with `Alpha/`, `Zulu/`, `mike.txt`, `november.txt`, under `tools/headless-run`.

| | Order turned round | Shown, top to bottom |
|---|---|---|
| **Ark** 26.12.0 | one click on "Name" | `november.txt`, `mike.txt`, `Zulu`, `Alpha`: **last** |
| **Dolphin** 26.12.0 | by name, `SortOrder=1` in its view properties | `Zulu`, `Alpha`, `november.txt`, `mike.txt`: **first** |
| **Files** 51.1 | by modified, `default-sort-in-reverse-order` | `Zulu`, `Alpha`, `november.txt`, `mike.txt`: **first** |

(Files refuses to run as root, so `getuid` was made to answer 1000 for it. Its order was read from a screenshot, the other two from accessibility dumps.)

**Explorer has still not been seen.** But the evidence is better than the motion has it. Three pieces fit together:

1. **Microsoft's Raymond Chen, 2005,** writes of "Explorer's comparison function" that "Explorer tries to keep all folders together", and that when it cannot tell a folder from a file "it ends up producing inconsistent comparison results" ([The Old New Thing](https://devblogs.microsoft.com/oldnewthing/20050125-00/?p=36603)). So the grouping is *in the comparison*.
2. **That comparison is not told the direction.** `IShellFolder::CompareIDs` gets two items and an `lParam` with a column and two documented flags ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellfolder-compareids)). The direction is the *view's*, in `SORTCOLUMN` ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/ns-shobjidl_core-sortcolumn)).
3. **A program that changes it confirms the place.** The Windhawk mod hooks `CFSFolder::CompareIDs`, answers for folder against file itself, and so mixes them. It describes the stock order as "all folders before (or after, when sorting descending) all files" ([source](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/mix-files-and-folders-sorting.wh.cpp)). It also says that the *Type* column is sorted elsewhere.

A comparison that includes folders and is reversed by its caller puts them last. That is the mechanism of Ark, whose result was seen above. It remains an **inference** for Explorer: a view could treat folders separately. Hence the condition.

## What it looks like in code

```rust
// diogenes-store/src/collection/order.rs
/// Where folders go in a list whose order is turned round, if they are grouped at all.
///
/// A habit of the platform and no choice of the person's: whether they are grouped is
/// [`CollectionArrangement::folders_first`], which is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldersWhenReversed {
    /// On top in either direction: the direction is about what is inside the two groups.
    StayFirst,
    /// Below the files: the direction turns the whole list round, groups included.
    GoLast,
}

// diogenes-store/src/collection/listing.rs
pub struct EntryPresentation { /* … */ pub folders_when_reversed: FoldersWhenReversed }

// diogenes-plan: one type in all four plans, as SettingDefaultPlan is
pub struct FoldersWhenReversedPlan { pub folders: PlannedFoldersWhenReversed, pub because: Because }
pub enum PlannedFoldersWhenReversed { StayFirst, GoLast }
// GnomePlan, KdePlan, MacosPlan, WindowsPlan { /* … */ pub folders_when_reversed: FoldersWhenReversedPlan }

// archiver-core: asked for, as `defaults` is, so that no main.rs forgets it
ArchiverComposition::new(platform, defaults, folders_when_reversed, waker, jobs, settings)
```

In `sorted` (`present.rs`), the partition that is there stays, and its two halves are joined by the rule:

```rust
if folders_first && table.folders_contain() {
    let (folders, others): (Vec<_>, Vec<_>) = children.into_iter().partition(/* as now */);
    let folders_lead = sort.direction == SortDirection::Ascending || self.folders_when_reversed == FoldersWhenReversed::StayFirst;
    let (mut leading, trailing) = if folders_lead { (folders, others) } else { (others, folders) };
    leading.extend(trailing);
    children = leading;
}
```

The work is the same O(n). A new direction is already `CollectionChange::Permuted`, so no adapter changes. Side by side nothing happens, as `0048` section 7 rules.

**Four rules, each `<platform>.collection.folders-when-reversed`:**

| | Value | `Because` cites |
|---|---|---|
| GNOME | `StayFirst` | Files' [comment](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-list-view.c#L265), "it would display directories last!"; File Roller |
| KDE | `StayFirst` | Dolphin's [`lessThan`](https://github.com/KDE/dolphin/blob/v26.12.0/src/kitemviews/kfileitemmodel.cpp#L2529); names Ark as the exception |
| macOS | `StayFirst` | "Finder was not seen, and has the option for sorting by name alone" |
| Windows | `StayFirst`, "Explorer not seen yet"; then `GoLast` | the probe below and its date |

**Conformance.** The node is not an `Option`, so each plan has exactly one; the compiler holds that. One store test for each variant, over both directions, by a column and by name, with the setting on and off. `xtask plan --explain` prints the reason.

**Overriding.** As with the order of names, the row in the idiom's table can be replaced, and a composition root may set `presentation.folders_when_reversed`. No `OverrideChange` arm is needed until an app wants one.

**The label.** The Windows row for the role `FoldersBeforeFiles` gains `label`: **"Keep folders together"**. It is true in both directions, and echoes Chen's phrase. This answers `0048` Deferred 3 for this one row. Refusals name a setting by its label (`0060`), so they must read the planned one. The setting's id and stored value do not change.

### What counts as having seen Explorer

A small program on a hosted Windows runner. In a folder like the one above, it takes the open window's `IFolderView2`, calls `SetSortColumns` for name and for `PKEY_DateModified` in both directions, and reads the items back with `SVGIO_ALLVIEW | SVGIO_FLAG_VIEWORDER` ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/ne-shobjidl_core-_svgio)). A screenshot goes with it. Three conditions:

- **It judges the direction by the order of the two files,** and not by the constant's name: Microsoft's page for `SORTCOLUMN` has the descriptions of `SORT_ASCENDING` and `SORT_DESCENDING` exchanged.
- **It records the build of Windows,** since `windows-latest` is Windows Server 2025. GitHub also offers `windows-11-arm` ([runner images](https://github.com/actions/runner-images)), which is the better witness if the probe runs there. The plan's reason names the one that was seen.
- **It opens a `.zip` in Explorer too.** That view is another shell folder and may differ. The ordinary folder decides, by the rule above; a difference goes into `docs/research/`.

If Explorer keeps folders first, the row stays as it is, only its reason changes, and nothing else is lost. This is due before M8.Win-c. There is no Windows frontend before then, so **waiting costs no user anything.**

## Two worked examples

**1. "Which file in this backup is newest?"** `site.zip` has 60 folders and 5 files at its root. Somebody sorts by "Modified", newest first. The folders are grouped by default on three platforms.

| | They see |
|---|---|
| GNOME | 60 folders, newest first, then the 5 files. As in Files |
| KDE | the same, as in Dolphin. In Ark the files would be on top |
| Windows | **the newest file in row 1**, then the other 4, then the folders, newest first. As in Explorer, by the evidence above |
| macOS | ungrouped by default: all 65 by date. With the setting on: folders, then files |

With option (a), the Windows user scrolls past 60 rows to what Explorer would have shown at once. Nothing looks broken; it only looks like somebody else's program.

**2. Names from Z to A, then the other way.** `photos.zip` has `2024/`, `2025/`, `index.html`, `readme.txt`.

| | Z to A | A to Z again |
|---|---|---|
| GNOME, KDE | `2025`, `2024`, `readme.txt`, `index.html` | `2024`, `2025`, `index.html`, `readme.txt` |
| Windows | `readme.txt`, `index.html`, `2025`, `2024` | the same as above |
| macOS, setting off | `readme.txt`, `index.html`, `2025`, `2024` | `2024`, `2025`, `index.html`, `readme.txt` |
| macOS, setting on | as GNOME | as GNOME |

On Windows, turning the list round turns the *list* round: the last row becomes the first. Whoever clears "Keep folders together" gets files and folders mixed. Where a search lists what it found without its folders, nothing is grouped on any platform (`0048` section 7, `0061`), and this rule has nothing to say.

## Why this is right for this project

**It is the experiment.** The vision's test is that a long-time user "should be unable to tell". The platforms differ here, in something everybody meets with one or two clicks. A constant in the store hides an idiom in shared code, and its comment gives file managers' habits as the reason. The plan is where such a claim gets a source that somebody can check.

**D17 has already chosen the principle.** The owner agreed that folders start as each platform has them. It would be odd to follow Explorer in the ascending half of a click and Dolphin in the descending half.

**Each habit has a sense of its own.** `StayFirst` reads folders as places and files as contents. `GoLast` reads the direction as being about the whole list, and gives "newest first" its plain meaning for files. Neither is a defect to be corrected on the platform's behalf.

## The costs

- **A concept in the store, a node and four rules** for one bit. Three of the four say the same thing.
- **A long folder list below the files** on Windows: the newest *folder* is out of sight. That is the price Explorer's users pay already.
- **One label differs by platform,** and documentation must follow.
- **A probe has to be written,** and Explorer's order is called an "implementation detail, subject to change at any time" ([Chen, 2008](https://devblogs.microsoft.com/oldnewthing/20080804-00/?p=21383)). The probe can be run again; a memory cannot.

## Objections

**"People ask how to get rid of this in Explorer."** Some do. That shows that Explorer does it, and that these people noticed. It does not show what the others expect. An app that corrects Explorer in one list is a second behaviour to learn, and not a cure. Whoever dislikes the grouping can turn it off with us, which Explorer does not offer.

**"7-Zip keeps folders first in both directions."** True, and it is the strongest fact against me: its comparison answers for folders before it applies the direction ([PanelSort.cpp](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/FileManager/PanelSort.cpp#L188)). But the vision's bar for Windows is "a current first-party Windows 11 app", and 7-Zip is not first-party. It shows that `StayFirst` would be *tolerated* on Windows, and not that it is the platform's habit.

**"Then KDE should follow Ark, the nearest app."** Ark's order falls out of `QSortFilterProxyModel`, and nothing there says that it is meant. Explorer's may be a by-product too, so intent is not my test. The test is the file manager: it is where a person learns how folders behave, and it is the one program that every platform has. By it KDE is `StayFirst` and Windows is `GoLast`. If both Linux platforms ever change, each has its own row.

**"The evidence for Explorer is hearsay."** It is an inference from two Microsoft sources and one program's code, and I ask for no more than that it be tested. The ruling can be made now, because its condition is precise and the fallback is today's behaviour.

**"Finder groups by name only, so macOS should too."** Not by this motion. Our setting promises no such limit, and whoever ticks it asked for folders first. If macOS comes to *read* Finder's own preference (D17), the value it reads means "when sorting by name", and a limit to that column belongs to the work that reads it. D17 already leaves that question open.

## What I ask to be ruled

1. (b), with `StayFirst` on GNOME, KDE and macOS, and `GoLast` on Windows from the commit that records the probe.
2. The node, the enum and the constructor argument as above, built now; the Windows row and its label change together, later.
3. macOS keeps folders on top for every column, until D17's reading of Finder's preference is designed.
4. This amends `0045` no. 9 ("holds in either direction") for Windows. The comment on `folders_first` in `order.rs` says that the plan decides.
