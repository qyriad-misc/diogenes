# Motion 50 — Do folders stay first when the order is turned round?

Due before: whatever the owner's answer to `0048` section 6 (question 1) sets going; not to be litigated before that answer. If the answer has not come, before M8.Win-c.

(Raised by readers A and B of the second reading of M3; noted in `0048`, amendments 13 and 15. Ruled for one platform's sake by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*Folders stand first, and somebody clicks "Modified" twice to have the newest on top. Are the folders above the files, or below them?*

**Whether folders are first at all, before anybody has set anything, is with the owner and is not asked here.** Their answer decides who meets this: everybody on three platforms, or only whoever turns "Group Folders First" on.

## What the code does today (read)
- **First in either direction.** `sorted` in `crates/diogenes-store/src/collection/present.rs:242` sorts the children, reversed or not, and then moves the folders to the front. No plan says so.
- The documentation of `CollectionArrangement::folders_first` (`order.rs:17`) has it "in either direction of the sort, as file managers have it that put them first at all". **By the table below that is not so** of Ark, and by accounts not of Explorer.
- Side by side (every row with its whole path) it does nothing (`0048` section 7).

## What has been ruled
- **`0045` no. 9**: "folders first, holds in either direction of the sort". An amendment that filled a gap; nobody argued it.
- **`0048` amendment 13**: Dolphin does as we do, Ark does not. **Amendment 15**: by an account, Explorer has folders last then; "One difference stays".
- **`0048` section 6**: the default waits for the owner. The owner's words so far (`0019` D12), on an order described to them as having "no folders-first": "Perfect, but also allow a user preference to override the sort order or to group folders first". They do not speak of the direction.

## What the platforms do

| | Folders, when the order is turned round | Source |
|---|---|---|
| **Dolphin** 26.12.0 | **first.** The comparison answers for folders before it looks at the direction; for hidden files and for groups likewise ("always in ascending order regardless of the sort order setting") | [kfileitemmodel.cpp](https://github.com/KDE/dolphin/blob/v26.12.0/src/kitemviews/kfileitemmodel.cpp#L2529), `lessThan` |
| **Ark** 26.12.0 | **last.** Folders are part of `lessThan`, and Qt asks it with the two exchanged for a descending order | [archivesortfiltermodel.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/archivesortfiltermodel.cpp#L70), [qsortfilterproxymodel.cpp](https://github.com/qt/qtbase/blob/6.11/src/corelib/itemmodels/qsortfilterproxymodel.cpp#L57) |
| **Files** 50.5 | **first, on purpose.** A sorter of its own stands before the column's: "we don't want the columnview sorter to reverse it (it would display directories last!)" | [nautilus-list-view.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-list-view.c#L265) |
| **File Roller** | **first, on purpose**: the result for folders is negated when the order is descending | [fr-window.c](https://github.com/GNOME/file-roller/blob/master/src/fr-window.c#L4247), `master` |
| **Finder** | **not verified.** Apple has the option for one order alone: "When sorting by name, you can keep folders (in alphabetical order) at the top" | [Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac), Tahoe 26 |
| **Explorer** | **not verified by any page of Microsoft's.** Accounts agree on *last*: "(or after, when sorting descending)" ([Windhawk](https://windhawk.net/mods/mix-files-and-folders-sorting)), "folders move to the bottom" ([WinHelpOnline](https://www.winhelponline.com/blog/sort-by-date-modified-folders-on-top/)). The Microsoft developer whom our rule cites says that folders are a bucket of their own, "implementation detail", and nothing of the direction ([2008](https://devblogs.microsoft.com/oldnewthing/20080804-00/?p=21383)) |

Three of the four that can be read keep them first, two of these with a comment or a line of code for just that. Ark's looks like what falls out of the class it is built on (inferred: nothing there says that it is meant).

## The options
**(a) First everywhere, as now.** *Costs* a corrected comment. *Against:* on Windows, by all accounts, people see them last every day.

**(b) The plan says it, and Windows says last.** `folders_when_reversed: First | Last` in each platform's collection node with its `Because`, passed to the store in `CollectionArrangement`. *Gives* Explorer's order. *Against:* it copies what people ask how to get round: the second account above is a recipe for it.

**(c) The same, and KDE says last too, after Ark.** *Gives* the nearest app's habit. *Against:* Dolphin is as good a witness, and the owner named both.

| | If the owner says **yes** (first by default on KDE, GNOME and Windows) | If the owner says **no** (off everywhere until set) |
|---|---|---|
| (a) | everybody on Windows sees another order than Explorer's as soon as they turn a list round | only who turned the setting on, and "Group Folders First" then means what it says |
| (b) | the idiom is whole on Windows | a field, a node and a check for a few people; the label of the setting is untrue when reversed |
| (c) | KDE's two apps differ, and we follow the lesser one in this | as (b) |

## Proposition (a strawman, written to be attacked)
**On yes: option (b), on condition that somebody has seen Explorer do it.** Windows' plan says that folders go last when the order is turned round; GNOME's cites Files, KDE's cites Dolphin and names Ark as the exception, and macOS' says first and that Finder was not seen. **On no: option (a)**, since the setting's own words are then all that promises anything. In both cases the comment in `order.rs` is put right now.

## What a ruling must decide
1. With the owner's answer in hand: (a), (b) or (c), for each platform.
2. What counts as having seen Explorer (one look on the hosted runner), and what stands until then.
3. If a plan says it: the node, its conformance, and whether an app may override it.
4. Whether macOS keeps folders on top for *every* column, or as Finder's option has it, by name only.

## Things the advocates should weigh
- "Newest first" is why people turn a list round. With the folders above, the newest file is below them all; with the folders below, the newest folder is out of sight. Which of the two is looked for in an archive?

## Meanwhile
First in either direction, on all four.

## Not checked
No file manager was run. The owner's answer was not known, and nothing here supposes it.

## 2026-12-31: the owner has answered, and this is no longer held

`0019` D17, to the question whether folders are first by default on KDE, GNOME and Windows and not on macOS: "For Finder, can you initialize from the Finder `defaults` preference for it? No strong opinion though — those sound fine". So the column **yes** of the table above is the one that holds: everybody on three platforms meets this question as soon as they turn a list round, and on macOS whoever has folders on top (by the setting, or, once it can be read, by Finder's own preference). The owner did not speak of the direction.

Nothing else above was looked at again on this day. The advocates do that: "No file manager was run" still stands, Explorer is still known by accounts only, and Ark, Dolphin and Files are installed here and can be run (`tools/headless-run`).

