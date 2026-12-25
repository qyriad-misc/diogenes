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
