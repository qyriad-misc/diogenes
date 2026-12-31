# Motion 50, against: the setting says "folders first", so they are first

**Summary.** The proposition would have a switch labelled "Group folders first", on, over a list whose folders are last; it rejects exactly that for the owner's "no", and the switch is on the page just the same after the owner's "yes". I champion **(a), first in either direction on all four, written down as the meaning of the setting and not as a side effect of the code**, with Explorer's difference recorded in Windows' rule and a stated finding that would reopen it. Windows is not the lone holdout that the motion's table suggests: three file managers for Windows whose source can be read, 7-Zip among them, all keep folders first both ways.

*Checked 2026-12-31. Our code and the sources linked below were read; Dolphin was run. Explorer, Finder, Ark and Files were not. WinHelpOnline and elevenforum refused my requests (403), so for Explorer I have Windhawk's page and search summaries.*

## What the proposition gets right

- **Explorer very probably does put them last.** I found no account that disagrees. [Windhawk](https://windhawk.net/mods/mix-files-and-folders-sorting): "all folders before (or after, when sorting descending) all files". My case does not rest on doubting it.
- **It would be the idiom of the platform's own file manager,** and `VISION.md` asks that a long-time user be unable to tell. This is the best argument against me.
- **It gives "newest first" a real answer.** With folders last, the newest file is in the first row. With (a) it is below the folders of that level.
- **A condition before copying folklore, and a `Because` for each platform,** are right.
- **GNOME, KDE and macOS come out as I would have them.** We differ on Windows, and on whether a plan needs a field for this.

I ran Dolphin 26.12.0 (`tools/headless-run --desktop kde`, two folders and two files with set dates, sorted by modification time). Ascending: `alpha beta old new`. Descending: `beta alpha new old`. The folders are first in both, and are themselves turned round. That confirms the motion's reading.

## 1. The label is the promise

The proposition's reason for (a) on "no" is that "the setting's own words are then all that promises anything". Those words do not go away on "yes". `plans/windows/outline.txt` has a `ToggleSwitch` with the header "Group folders first"; the owner's answer only changes what it starts as.

Explorer can put folders last without contradicting itself, because by the account above it has no such setting: it is "hardcoded shell behavior, not a UI setting". We have one, because the owner asked for it: "allow a user preference … to group folders first" (`0019` D12). The owner's words name a place.

The type says the same. `StandardSettingRole::FoldersBeforeFiles` is documented as "Folders stand before files **in every list**" (`crates/diogenes-ui-hints/src/setting.rs`). Windows' rule sums itself up as "Folders stand before files, **whichever column sorts**". Under the proposition a flag called `folders_first`, set to `true`, means last whenever a list is turned round, on one platform. `CLAUDE.md`: "Intent over correctness", and names "that say why".

Relabelling it ("Keep folders together") would mend the words. It would also need a second label, or a vaguer one, for all four platforms, to describe a behaviour wanted on one.

## 2. A direction belongs to a column, and being a folder is not a column

Our order was never a mirror of itself. In `present.rs`, equal values stay by name *ascending* "whichever the direction", and what is absent comes last in both: "that nothing is known of a size does not make it a small one". Turning round reverses the values of the column that was clicked. Grouping is another question, asked in another place, by another control.

Dolphin and Files treat it so on purpose; the motion quotes both. Where folders go last because one comparison is negated whole, as in Ark, nothing says that anybody chose it. Whether Explorer's is a choice is unknown.

## 3. The evidence from Windows is wider than Explorer

The motion's table has no archive manager for Windows. The owner's brief names one: "an archive manager, like 7-zip, KDE Ark".

| For Windows | Order turned round | Source, read 2026-12-31 |
|---|---|---|
| **7-Zip** File Manager | **first.** `if (isDir1 != isDir2) return isDir1 ? -1 : 1;` stands before the only line that looks at the direction, `return panel->_ascending ? res: -res;` | [PanelSort.cpp](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/FileManager/PanelSort.cpp#L180), `CompareItems` |
| **Files** (files-community, WinUI) | **first**, unless told otherwise. `OrderBy(PrioritizeFilesOrFolders).ThenByDescending(…)`: the group is ascending while the column descends. It has separate options for mixing and for files first | [SortingHelper.cs](https://github.com/files-community/Files/blob/main/src/Files.App/Utils/Storage/Collection/SortingHelper.cs) |
| **File Manager** (`winfile`, Microsoft's own, old) | **first** for newest first (`IDD_DATE`) and for oldest first (`IDD_FDATE`): directories are decided before the date is looked at | [wfdir.c](https://github.com/microsoft/winfile/blob/master/src/wfdir.c#L2519), `CompareDTA` |

In 7-Zip the *first* click on Modified already sorts newest first (`SortItemsWithPropID` sets `_ascending = false` for times and sizes). So its users see newest first with the folders on top every time.

This does not outrank Explorer as "the platform". It does show that (a) is no foreign habit on Windows, least of all in an archive manager.

And Explorer's users ask for (a). A volunteer moderator on [Microsoft's forum](https://learn.microsoft.com/en-us/answers/a/6881094) tells somebody: "Shift-Click the **Name** column heading. That will lock the folders to the top of the list." The motion admits that its second account is a recipe for getting round the behaviour too. We would be copying the part that people work around, without the way round it.

## 4. Where it goes wrong

### Windows: the switch that does the opposite

An archive is open, sorted by Modified, newest first. Somebody has turned grouping off earlier and wants the folders together at the top again. They open Settings and turn on "Group folders first". It is taken at once (`taken: AtOnce`), and every folder goes to the **bottom**.

Nothing on the page explains it. The likely conclusions are that the switch is broken or that it is inverted. Under (a) the folders go to the top, as it says.

### Windows: the way in is under five thousand rows

A source release has four folders and 5,000 loose files at its root. Somebody clicks Size until the largest is first, to see what makes the archive big, and then wants to go into `src`. Windows' list shows **one folder at a time** (`0061`), so a folder's row is the way into it.

Under the proposition `src` is after row 5,000. Our folders have no size (`table.rs`: "An archive gives a folder a size of 0, which says nothing about it"), so the order tells nobody where they went. Under (a) the four doors are the first four rows and the largest file is the fifth.

The loss under (a) is as many rows as the level has folders. Under the proposition it is as many rows as the level has files. Neither is always the smaller, and an archive of many folders and few files favours the proposition for "newest first". But there is a remedy for that on (a): switch grouping off, and the newest of everything is in row one. The proposition offers none for its case: off mixes the folders in, on puts them last, and no setting gives folders on top of a descending list.

### Every platform: a second app has to know

`CollectionArrangement` is made by the *application* from its setting (`apps/archiver/core/src/application.rs`; the KDE gallery does the same with `DRAWERS_FIRST`). A field in the plan has to reach it. Either each app passes it on, and one that forgets is silently wrong on Windows alone, or the store merges a value from the plan into what the application returned. That, a node, its conformance and an override serve one platform's unconfirmed behaviour.

## 5. The condition does not do what it is meant to

The proposition waits until "somebody has seen Explorer do it", and suggests the hosted runner.

- `other-hosts.yml` uses `windows-latest`, which is [Windows Server 2025](https://github.com/actions/runner-images/blob/main/README.md). The target is Windows 11. There is a `windows-11-arm` runner, which would be the one to use.
- By Windhawk the rule lives in the shell's `CFSFolder`, and other views "use different, independent shell folder implementations". A look at a folder on the disk therefore says nothing certain of a **ZIP opened in Explorer**, which is the view nearest to our app.
- Seeing it settles what Explorer does. It does not answer section 1: the label is just as untrue once the behaviour is confirmed.

## The alternative, concretely

No new type, node or conformance check. The meaning is written where it is declared:

```rust
// diogenes-ui-hints/src/setting.rs
pub enum StandardSettingRole {
    /// Folders stand before files in every list, by whichever column it is sorted and in either
    /// direction. A direction turns the values of a column round, and being a folder is none.
    /// A platform says whether this is on at first. It does not say what it means.
    FoldersBeforeFiles,
}

// diogenes-store/src/collection/order.rs
pub struct CollectionArrangement {
    /// Folders before everything else, in either direction of the sort: what the setting promises
    /// (motion 50). Dolphin, Files, File Roller and 7-Zip do the same. Ark does not, nor, by
    /// accounts, Explorer. Only where entries are in folders: side by side it does nothing.
    pub folders_first: bool,
    pub names: NameOrder,
}

// diogenes-idiom-windows/src/standard.rs, the row that is there
rule: WindowsRule::new(
    "windows.setting.folders-before-files",
    "Folders stand before files, whichever column sorts and in either direction. Explorer, by \
     users' accounts, has them last where the order is turned round; it has no setting that \
     says \"first\", and this app has.",
    /* the sources that are there, and 7-Zip's CompareItems */
),
```

So `xtask plan --explain windows group-folders-first` tells whoever asks that the difference is known and why it stands. The behaviour already has its test: `folders_come_first_whichever_way_it_is_sorted_…` in `crates/diogenes-store/tests/derivation.rs`, "at the top of a list that is turned around, too".

**If the ruling wants Explorer's order all the same,** it should be a choice that says so, not a hidden second meaning of "first": `FolderPlacement { AmongFiles, First, FirstThenLastWhenReversed }`, with a label for each. Then the switch is not untrue. I do not propose it now, since nobody has asked for it.

## What the ruling must decide

1. **(a) for all four.** It confirms `0045` no. 9 and gives it the reason that it lacked.
2. **What counts as seen:** Windows 11, not Server; a folder on the disk *and* a ZIP opened in Explorer; Name, Size and Modified, both ways. Worth doing for `docs/research/windows-idiom-rules.md`. Nothing waits for it.
3. **No node.** An app that wants another order declares another setting.
4. **macOS: every column,** by the same label. Apple's option is for one order only ("When sorting by name", [Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac)). If D17's package does start our setting from Finder's preference, a person who agreed to the narrower thing gets the wider one. That package should say so; `0019` D17 already lists the question as open.

**What would change my mind:** people on Windows who, using the app, report folders on top of a descending list as wrong. That Explorer does it is not enough, since I assume that already.

## The cost, plainly

Somebody who lives in Explorer turns a list round and sees the folders stay. It is a difference they may notice, on a platform that must not be second. I hold that a visible switch that means what it says, and that they can turn off, is better than a faithful copy that makes our own words false.
