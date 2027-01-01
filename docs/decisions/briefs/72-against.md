# Motion 72, against: the first find is selected, but the store has to know that the search did it

The proposition is right that GNOME should have Files' keys, and wrong about how Files gets them: Files does not ask "is nothing selected?", it remembers **who made the selection**, and goes on selecting the first row until a person selects something. Option (c) cannot tell its own selection from a person's, so after one letter taken back, or one more batch of a listing, it holds a row that is neither first nor chosen, and Return and Ctrl+Alt+O act on that one. I propose **(e)**: the selection carries its author, the search's own selection follows the first row, and Return or Ctrl+Alt+O pressed before the finds have come waits for them.

## What the proposition gets right

- **Files' keys should work here.** Ctrl+F, "b.txt", Ctrl+Alt+O doing nothing is a fault to anybody who knows Files. I do not defend (a).
- **Somebody's own selection is not replaced.** (b) would do that, and Files does not.
- **The rule is the plan's, and the store does the selecting.** I keep both.
- **KDE is not touched.** I read a little for it, since the motion has no source. Ark's `Part::searchEdited` sets the filter and expands the tree, and selects nothing ([part.cpp, 26.12.0](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1718)). In Dolphin's filter bar Return gives the keyboard to the view ([filterbar.cpp, 26.12.0](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/filterbar/filterbar.cpp#L204)). I did not run either, and did not follow Dolphin's selection through its model.

## What Files really does

Read in Files 51.2. The proposition says "as in Files"; this is the rule it would have to copy.

| | Where |
|---|---|
| A selection has a source: `MANUAL`, `AUTO`, `IN_SEARCH` ("Automatic selection of the first item during search"), `AFTER_SEARCH`, and three others | [`nautilus-enums.h`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-enums.h#L130) |
| With **every batch of files** in a search the first row is selected if `no_selection \|\| !selection_source_is_intentional (view->selection_source)`; once more when loading is done | [`nautilus-files-view.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c#L4386), lines 4386 and 3780 |
| Intentional are `MANUAL` and `AFTER_SEARCH`, and **not** `IN_SEARCH` | [`nautilus-file-utilities.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-utilities.c#L1192) |
| Return in the entry activates the selection | [`nautilus-window-slot.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-window-slot.c#L358), `query_editor_activated_callback` |
| Down in the entry goes to the list (`focus-view`) | [`nautilus-query-editor.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-query-editor.c#L477) |
| After Escape the selection stays, on purpose: "finding a file from current folder using search, then press [Esc], and have the selected search result still selected" | `nautilus-window-slot.c`, where the query is taken away |
| The source is used for another decision too: a file that was selected automatically does not overwrite the name suggested in a save dialog | [`nautilus-file-chooser.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-chooser.c#L509) |

So the motion's first "not looked at" is answered: **the first find is selected anew with every batch, as long as nobody has selected anything.** And question 4's "whether anything has to tell such a selection from a chosen one" has Files' answer: yes.

The proposition's own text needs it as well. "A selection that somebody made … is not replaced" speaks of an author. "None of them is selected" does not.

## Where (c) goes wrong

I put (c), word for word, over the store as it is (commit `ed421b8`, a scratch clone, `InOneList { nearest_first: true }`): when rows are there and none is selected, row 0 is. These are its outputs.

### 1. GNOME: one letter taken back

`backup.txt`, `big.txt`, `bin.txt` in an archive. Somebody types "bin" and takes two letters back.

```
"b":   rows [backup, big, bin]   selected [backup]
"bi":  rows [big, bin]           selected [big]
"bin": rows [bin]                selected [bin]
"bi":  rows [big, bin]           selected [bin]      <- not the first, and nobody chose it
"b":   rows [backup, big, bin]   selected [bin]
```

The same text, "b", has two answers, depending on the way to it. The store does what it should: it carries a selection over to the next snapshot. (c) then finds something selected and steps back.

In a large archive it is worse. `0061` has the view go to its top after each change of the text. The row that was left selected can be thousands of rows further down. Nothing in view is selected, and Ctrl+Alt+O leads to the folder of a file that nobody sees. Under (e) the first row is selected, and it is in view.

### 2. GNOME: a search while the archive is still being listed

The listing arrives in batches, and a search goes on over them. "txt" is typed when only `zeta.txt` has come; then `alpha.txt` comes.

```
"txt":                 rows [zeta]          selected [zeta]
after another batch:   rows [alpha, zeta]   selected [zeta]
```

What Return opens then depends on how fast the disk was. This is the very case for which Files has its condition at the end of each batch.

**Windows** gets both faults too. `0061` has M8.Win-c begin with the same one list, over the same store. If its plan ever turns the rule on, it has whatever the store does.

### 3. GNOME: Return before the finds are there

(c) has Return act on the selected row, and does not say of which snapshot. An archive has the folders `data` and `docs`. "d" has selected `data`; then "ocs" and Return.

```
asked for "docs"; shown until then: rows [data, docs]   selected [data]
```

Return goes into `data`, and by `0061` section 5 that also ends the search. At 10⁶ entries this window is 257 to 282 ms after the first letter and 59 to 91 after later ones (`docs/research/gnome.md`, section 26). At 10⁵ it is 5 to 11 ms after a later letter, and hardly anybody meets it there. Ctrl+Alt+O has the same gap: `the_find_selected` in `window.rs` asks whether the filter asked for and the one shown are *both* searches, not whether they are the *same* one. Today that is harmless, since a person selected the row that they saw. A selection made by the search makes a wrong target of it.

I do not claim that Files is free of this one. I did not test it.

### 4. GNOME, until M5: Return stops doing anything for a file

"Return does what Return on the selected row does." For a file that is `open-entry`, and `application.rs` sets `ENTRY_CAN_BE_OPENED` to `false` "Whatever is selected: nothing can open it before roadmap package M5.C". Today Return takes the keyboard to the list. The proposition takes that away and gives nothing for it, for the commonest find there is.

## The alternative (e): a selection knows who made it

### Store

```rust
// diogenes-store/src/collection/selection.rs
/// Whose act a selection is. What a command does with it does not depend on this; whether the store may move it does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionMadeBy {
    /// Every `Intent::SelectionEdited`; and what a search leaves selected when it ends.
    #[default] Person,
    /// The first find, selected so that the keys act on it. It goes where the first row goes.
    Search,
}
pub struct CollectionSelection { /* as now */ pub made_by: SelectionMadeBy }

// snapshot.rs: in the one layout that has a first find. A tree cannot ask for it.
InOneList { nearest_first: bool, first_find: FirstFind }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FirstFind {
    #[default] IsLeftAlone,
    /// Until a person selects something.
    IsSelected,
}
```

The whole rule is in `CollectionState::install`, after the selection has been carried over:

```rust
let other_text = was.filter() != self.snapshot.filter();
let is_the_searchs = self.selection.made_by == SelectionMadeBy::Search
    || (other_text && self.selection.summary.rows == 0);
if self.snapshot.selects_first_find() && is_the_searchs {
    self.select_first_row();              // made_by = Search, also if there is no row yet
    // the transition's `is_selection_set` is true if this changed anything
}
```

- `is_selection_set` exists, and means just this: "not simply what was, but what the store made of it".
- `edit_selection` sets `Person`. So a click, an arrow key or Ctrl+A ends the following, as in Files.
- **Somebody who deselects everything is believed until the next letter.** Files selects the first row again with the next batch. While an archive is being listed, that would undo a gesture within moments.
- **When the search ends,** what is kept by `0061` section 5 becomes `Person`. Files does the same, with `AFTER_SEARCH`. Nothing else in section 5 changes.
- If the first row is the same one as before, nothing is changed and nothing is announced. "so", "som", "some" over the same rows are silent.

### Return and Ctrl+Alt+O

```rust
// input.rs
Intent::FindTaken { document, collection, to: FindTakenTo }

pub enum FindTakenTo {
    /// Return in the search entry: into a folder; a file is opened.
    Open,
    /// Ctrl+Alt+O.
    ShowInItsFolder,
}
```

The store already has a `pending` place that waits for a snapshot and is dropped by another letter (`0061` section 5). It becomes an enum with a second case: *what to do with the find once the finds of this text are there.* So "docs", Return goes into `docs`, however fast it was typed. Ctrl+Alt+O is enabled while exactly one row is selected **or** finds are awaited. If it turns out that there is not exactly one, nothing happens and the search stays.

| Return in the entry, one row selected | |
|---|---|
| a folder | ends the search and goes in (`0061` section 5) |
| a file, and `open-entry` is available | opens it |
| a file, and it is not (until M5.C) | the keyboard goes to that row, as today |
| several selected by a person, or nothing found | the keyboard goes to the list, as today |

Down in the entry goes to the list, as in Files. Once Return opens, it is the way there by key. Whether GTK does that by itself in our entry I did not check; the builder should, before binding it.

### Plan

```rust
// diogenes-plan/src/gnome.rs, in GnomeFoundRowsPlan
pub first_find: GnomeFirstFind,   // IsSelected; the other value is IsLeftAlone
pub first_find_because: Because,  // gnome.filter.first-find-selected
```

The `Because` cites the condition in `nautilus-files-view.c` of 51.2, and for the reason the [commit of 2022](https://mail.gnome.org/archives/commits-list/2022-September/msg05824.html) that the motion quotes. Somebody who knows better overrides it as any other value of a plan.

## Extraction needs no special case

The motion fears that who types "txt" and picks "Extract Here" gets one file. I read the plan and the code, and on GNOME as it is built that does not happen unseen:

- "Extract Here" and "Extract To…" stand **only in the menu of a row** (`plans/gnome/outline.txt`, `gnome.context-menu.by-relevance`), and have no shortcut. A menu opened on a row that is not selected selects that row first (`context_menu/mod.rs`, line 76).
- The header's button is `extract-all`, bound to `ParamConstant::Everything` (`actions.rs`). It neither reads the selection nor changes with it.
- The side pane is not shown at first (`shown_at_first: false`).

So their words stay. This speaks for (c) as much as for (e), and against holding on to (a) out of caution. If a command that destroys is added later, `made_by` is there for its question to read; under (c) nothing could be.

## Why not the others

- **(a)** keeps the fault that was reported.
- **(b)** takes a person's selection away with the next letter. Files does not.
- **(d)** acts on a row that is not shown as the target, and still wants Return first.

## What (e) costs

- One field on the selection, one more case of `pending`, one intent. (c) is less code, by that much.
- A selection that moves while somebody types. A screen reader may hear of each move. Nobody has heard it, under (c) or (e). (e) says it somewhat oftener, because it corrects what (c) leaves wrong.
- Ctrl+click on two other finds leaves the first one selected too, so three are. (c) has this as well, and I expect it of Files too, but did not try it. All three are seen to be selected.

**To be held by tests:** the three runs above with (e)'s answers; a person's selection surviving letters and batches; everything deselected during a listing; Return and Ctrl+Alt+O before the first snapshot of a text; Escape, then a letter typed in a new search.

**Package:** a small one of its own after M3.AF, in the store's `collection/`, GNOME's plan, idiom crate and realiser. It touches `FoundRowsLayout`, as M3.AK does, so not at the same time. `0061` gets an amendment: to section 1 (the field), section 5 (who made what stays) and section 6 (Return, and when Ctrl+Alt+O is enabled).

## How this was checked

Files 51.2, Ark and Dolphin 26.12.0: source read at the tags linked, nothing run. Our store: three throwaway tests against `ed421b8`, in which (c) is a function called after each snapshot; (e) was **not** built. Our GNOME app was not run, and no screen reader was heard.
