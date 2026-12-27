# The store's rows in a `QTreeView`: what they cost

As of 2026-12-25. Qt 6.12.1, KDE Frameworks 6.33.0, KWin 6.6.6 (the Nix dev shell of
`linux-dev-environment.md`), Rust 1.97.0, a virtual machine with 4 cores that other work
shared (load 4 to 8). Written by roadmap package M1.O. All of it was run; nothing is from a
real Plasma session or a real screen.

*Run:* `cargo run --release -p diogenes-realise-kde --example kde-collection-at-scale`, three
times with `QT_QPA_PLATFORM=offscreen` and once under `tools/headless-run --desktop kde`. It
shows the store's own `CollectionSnapshot` of 10⁶ synthetic rows through
`KdeCollectionAdapter`, in a window of 1000×700 with four columns and icons. The snapshot is
made before the clock starts. A time ends when the event queue is empty, so painting is in it.

## The budgets of 0004 D5.2

| | budget | offscreen | KWin |
|---|---|---|---|
| 10⁶ rows shown and painted | 250 ms | 80–82 ms | 88 ms |
| one far scroll and its repaint, median of 200 | 16 ms | 6.5–6.6 ms | 6.0 ms |
| the slowest of the 200 | 16 ms | 12.0–14.1 ms | **50 ms** |

The first is met. The second is met offscreen, and under KWin by 199 of the 200. In every one of
some ten runs there **one** scroll took 50 to 160 ms, never the first few, and none of the others
over 16 ms. Not explained. Qt's Wayland plugin waits up to 100 ms for the compositor to say
that a frame has been shown, which would look like this; nobody has checked that it is this. The
binding's own figure (`kde-binding.md`) stops when the model has been asked for text, and so
does not see it. The snapshot costs no more than computed rows do.

## What a change costs, painted

| | offscreen | KWin |
|---|---|---|
| a sort, nothing selected | 82–86 ms | 104 ms |
| a sort, everything selected | 88–100 ms | 294 ms |
| 4096 rows put in, at the front or the end | 91–93 ms | 96–100 ms |
| Ctrl+A, with the store told | 329–338 ms | 814 ms |

About 80 ms of each is `QTreeView` making its layout of all 10⁶ rows anew, whatever was changed. The
store's listing brings a transition every 250 ms at the most, so a long listing keeps a third of
the UI thread busy. Ctrl+A is Qt's (`kde-binding.md`).

## A selection of very many ranges (0017 Deferred 3; 0003 Deferred 4)

272,000 ranges of two rows, which is what sorting leaves of half a million selected rows:

| | offscreen | KWin |
|---|---|---|
| the store replaces its selection by them | **1.5–2.0 ms** | 2.0 ms |
| Qt's selection is set to them, and the store told | 0.59–0.63 s | 1.3 s |
| painted | 1.9–2.0 s | 0.6 s |
| one more row selected with Ctrl, and the store told | 0.17–0.18 s | 0.19 s |
| a sort, painted | 2.2 s | 3.6 s |
| a far scroll, painted | 2.2–2.5 s | 1.4 s |

- **The store is not the problem.** Its 2 ms budget is reached and hardly passed. The adapter does
  tell it of the whole selection at each edit; that is 1 % of what the edit costs in Qt.
- **Qt is.** `QItemSelectionModel::isSelected` goes through all ranges for every cell that is
  painted. With such a selection the window stands still for two seconds at every scroll. It takes
  somebody who selects half of a million files and then sorts. Not solved here. A way out would be a
  subclass of `QItemSelectionModel` that asks the store, whose answer is O(log n); but
  `isSelected` is not virtual, so it would have to be the view's painting that is replaced.
- **Taking the selection off before a sort and putting it back after is slower**, although 0003
  Deferred 4 and 0004 "Consequences" expected it to be needed. Side by side, offscreen: with
  everything selected 310–324 ms against 78 ms; with the 272,000 ranges 2.6–2.7 s against
  2.1 s. Qt has a quick way for a selection that is the whole table, and making ranges costs it
  more than moving them. So the adapter leaves the selection to Qt and compares it with the store's
  afterwards.
- **`select` with `Rows` compares each range with every other.** 272,000 had not ended after
  eight minutes (`expandSelection` calling `merge`, seen in a debugger). The toolkit gives Qt whole
  rows and leaves the flag out.

## Memory

valgrind 3.27.1 with `QT_ENABLE_REGEXP_JIT=0`; with the JIT it reports hundreds of uninitialised
reads in code without a name, which is the regular expressions of the MIME database.

- The adapter's test program (`tests/collection.rs`), and windows opened, sorted, spliced, selected and closed:
  no invalid access. 480 bytes are lost in 5 blocks after 4 windows and after 16, the caches that
  `kde-binding.md` lists.
- The whole app under KWin: three archives, one of them not one and one with hostile names, the
  file dialog, the menu bar, the hamburger menu, About, one window closed, Quit: no invalid
  access; 11,760 bytes lost, in KDE's file dialog, About box, Solid and fontconfig.

Not run: AddressSanitizer, for this package.

## Review, 2026-12-25: the slow scroll, and the two seconds

Same versions and machine, the same example; three runs each. Where this disagrees with what
is above, this is newer.

### The one slow scroll was ours

It was always the **fourth** of the 200, and also with `--no-kwin`, so it was no compositor's
doing. `strace` showed what the time went on: some 9,500 different paths tried with `access`, all
for the picture `inode-symlink`. The fourth scroll shows the first link, and we asked for its
picture by the MIME type's name first. Breeze has none of that name, and `KIconLoader` looks in every
directory and size of the theme and of hicolor, with four endings, before it says so. Offscreen the
KDE platform theme is not loaded, which is why it was fast there. The emblem that Breeze does have is
asked for first now.

| slowest of 200 scrolls | before | after |
|---|---|---|
| offscreen | 11–13 ms | 14–17 ms |
| KWin | 42–67 ms, once 160 ms | 14–21 ms |

**A type without any picture (2026-12-27, M3.AB).** Breeze 6.33.0 has none for `application-vnd.efi.img`, the type of a raw disk image by shared-mime-info 2.5.1; it has one under the type's old name, `application-x-raw-disk-image`. The generic name is `application-x-generic`, and it has none of that either. Seen: the row was blank there and its name stood to the left of the others.
Dolphin ends in "unknown" ([kstandarditemlistwidget.cpp, 26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kstandarditemlistwidget.cpp#L1760)), and so do we (`crates/diogenes-kde-toolkit/src/theme_icon.rs`), which remembers what was not found, by the reason above. To falsify: a zip with a file `a.img` under `tools/headless-run --desktop kde`.

What is left over 16 ms is the very first scroll, or one that comes when other work has the
machine. **Any picture that a theme lacks costs those 40 ms, once**, or again after five seconds
(`KIconLoader` then checks anew: `shouldCheckForUnknownIcons`, 5000 ms; read, not measured). A file whose type has no
picture of its own in Breeze meets the same; so it does in Dolphin.

### The parent of a cell

The two seconds of a repaint under 272,000 ranges were for the most part the crossing into Rust.
`QItemSelectionModel::isSelected` calls `range.contains(index)` for each range, and that is
`contains(index.row(), index.column(), index.parent())`: **the parent is asked for each range, before
the rows are compared** (`qitemselectionmodel.h`, 6.12.1). 272,000 ranges and some hundred cells are 27
million calls of the model's `parent()`, at 70 ns.

| `parent()` answered by | painted |
|---|---|
| Rust, from the snapshot (as it was) | 1.8 s |
| Rust, "none" without looking | 0.79 s |
| C++, "none": S4, `KdeItemModel::new_flat` | **0.34 s** |

A flat list uses the last. This is the measurement that 0004 D4 wants of a shaped function of the
supplement: in proportion, at 10,000 ranges the generated way needs some 66 ms for a repaint and
this one some 13, and D5.2's budget is 16. A tree still asks Rust.

### A sort with a selection

0003 Deferred 4 expected that taking the selection off before a sort and putting it back after would
be needed. What is said against it above holds for everything selected, which Qt has a quick way for.
For any other large selection it does not: Qt carries a selection by one persistent index for each
selected **row**, however few ranges those are in. So the adapter leaves everything, and up to 1,000 rows, to
Qt, and does the rest itself.

| sorted and painted, 10⁶ rows | Qt carries it | off and on again |
|---|---|---|
| all selected | 0.09 s | (0.31 s, above) |
| half of them, in one range | 1.1 s | **0.11 s** |
| 544,000 in 272,000 ranges | 2.1 s | **1.2–1.5 s** |

### What it costs now

| 272,000 ranges of two rows | offscreen | KWin |
|---|---|---|
| Qt's selection is set to them, and the store told | 0.40–0.56 s | 0.74–1.2 s |
| painted | 0.38–0.49 s | 0.27–0.40 s |
| one more row with Ctrl | 0.10–0.11 s | 0.10–0.15 s |
| a sort, painted | 1.2–1.5 s | 1.7–1.9 s |
| a far scroll, painted | **0.27–0.39 s** (was 2.1–2.5) | **0.20–0.21 s** (was 1.4) |

**A known limit, with a number:** a repaint costs about 1.2 ms for every 1,000 ranges on top of the 6 that
it takes anyway, so past some 8,000 ranges scrolling is over its budget. To get there one selects
tens of thousands of rows and sorts them by something else. What is left is Qt's own loop, and
`isSelected` is not virtual. The way out would be to give Qt only the ranges near what is
visible, which gives up that the view has the whole selection (0003 D6.2), and is not worth it now.

Not explained: a sort with everything selected takes 0.09 s offscreen and 0.3 s in a Wayland session, with
accessibility off as well.

## All folders open, as a search has them (2026-12-27, M3.H)

Same example, same machine at a load of about 1, offscreen, Qt 6.12.1: 10⁶ rows of a tree, all folders open. Verified by experiment: `cargo run --release -p diogenes-realise-kde --example kde-collection-at-scale`.

| | 20,000 folders | 200 folders |
|---|---|---|
| `expandAll` | 1.6 s | 1.5 s |
| once more, as after another letter that finds everything | 887 ms | 847 ms |
| 4096 rows put in at the front, and painted | 2.2 s | 2.0 s |
| sorted and painted | 2.2 s | 2.1 s |
| `collapseAll`, and painted | 1.8 s | 1.6 s |

With 20,000 rows in 400 folders `expandAll` takes 30 ms. So it is about 1.6 µs a row, twenty times what a flat list costs: for each row Qt asks the model whether it has children, which is two calls through the binding.

**What follows.** A search opens the folders only while there are at most 50,000 rows (`KdePartRealisation::FilterBar::opens_folders_up_to`), which is some 80 ms. Of more, the folders stay closed until another letter leaves fewer. With a listing still underway the limit matters more: each batch lays everything out again, up to four times
a second. Nothing keeps a person from opening a folder with a million files by hand, and then each change costs these two seconds.

**Not tried:** an override of `hasChildren`, which would make one call of two. **To falsify:** the example.

**What this table did not have** (2026-12-27, M3.AE): what a change of many folders costs while all are open. It was folders × open rows, 5 s for 100 folders with 41,000 rows open between them, and is mended: `kde.md`, "Closing a search in a large archive".
