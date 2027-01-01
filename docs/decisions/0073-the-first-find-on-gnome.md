# Decision 0073: On GNOME the first find is selected with every new text, until somebody chooses among what that text found

## Status

Decided 2027-01-01; litigated (motion 72; briefs `briefs/72-for.md`, `briefs/72-against.md`). A synthesis. The two briefs, written apart, agree that the selection has to remember who made it. What another letter does to a selection made by hand is the judge's ruling and departs from both, because Files was run and does not do what both say.
Amends `0061` sections 1, 5 and 6 (see "Consequences"). Built on 2027-01-01 (roadmap M3.AQ); see "Amendments".

| Question of the motion | Ruling | From |
|---|---|---|
| 1. (a) to (d) | none as written: Files' rule, which is (b) from text to text and (c) within one | judge |
| 2. When | with the first rows of every new text. After that it stays on the first row through batches and sorting, until somebody selects or deselects | both; the first half judge |
| 3. Return | waits for the finds of the text typed; then goes into a folder, opens a file, or takes the keyboard to the row | against, for |
| 4. "Extract Here", the button, telling the two apart | nothing changes; `SelectionMadeBy` tells them apart | both |
| 5. Where | value and `Because` in GNOME's plan, act in the store, the wait in the realiser | both; the wait judge |
| 6. Who | a small package, **M3.AQ** | both |

## Decision

### 1. The rule

In a search laid out in one list, with the rule switched on:

| What happens | What is selected |
|---|---|
| the finds of a **new text** are shown (the first letter, one more, one less) | the first row, alone, **whatever was selected before and whoever chose it** |
| same text, more of the listing or another order | if the search made the selection: the first row as it is now. If somebody did: what they chose |
| somebody selects, by whatever way | that. It is theirs until the next text |
| somebody deselects everything | nothing, until the next text |
| what somebody chose is not in the document any more (it was read again) | the first row |
| nothing is found | nothing; the first row as soon as there is one |
| the search ends | as `0061` section 5 and its amendment 10. What stays is somebody's from then on |

If the first row is the one selected already, nothing is changed, no revision is made, and nobody is told.

### 2. The store

```rust
// diogenes-store/src/collection/selection.rs
/// Who chose what is selected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionMadeBy {
    /// Somebody, or the store because of where they asked to go.
    #[default] Somebody,
    /// A search, so that keys have something to act on. It follows the first row.
    TheSearch,
}
pub struct CollectionSelection { /* as now */ pub made_by: SelectionMadeBy }

// snapshot.rs
InOneList { nearest_first: bool, first_find: FirstFind }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FirstFind {
    #[default] IsNotSelected,
    /// With each new text, and until somebody chooses among what it found.
    IsSelectedUntilSomebodyChooses,
}

// state.rs, `install`. The first two before the new selection and snapshot take their places:
let is_another_question = self.snapshot.filter() != snapshot.filter();
let has_gone = self.selection.summary.rows > 0 && selection.summary.rows == 0;
// … and after the two branches that leave a search, as the last but one:
} else if self.snapshot.filter().selects_the_first_find()   // is_one_list(), and the value above
    && (is_another_question || has_gone || self.selection.made_by == SelectionMadeBy::TheSearch)
{
    self.select_the_first_find()    // whether it changed anything: `is_selection_set`
}
```

- `select_the_first_find` sets `TheSearch` also when there is no row yet.
- `CollectionSelection::edit` sets `Somebody`, `projected` carries `made_by` over. Where `install` takes the worker's selection because the revision is the same, **`made_by` is taken from the store's own**, as the revision is: it can change without an edit, and the worker's copy is then old.
- `present.rs` compares `found_rows == InOneList { nearest_first: true }`. With a second field that is silently false: it becomes a `matches!` that asks for `nearest_first` alone.
- **New:** `StoreView::shows_what_was_asked_for(document, collection) -> bool`: the filter asked for is the one of the snapshot. `window.rs` writes that comparison out today for the empty page; it uses this one, and so do the two below.

### 3. The plan

```rust
// diogenes-plan/src/gnome.rs, in GnomeFoundRowsPlan
pub first_find: GnomeFirstFind,      // the two values of `FirstFind`; here IsSelectedUntilSomebodyChooses
pub first_find_because: Because,     // gnome.filter.first-find-selected
```

The `Because` cites Files 51.2 (`nautilus-files-view.c`, lines 4386 and 3780) and the reason given in commit 0e704e21. Whoever resolves a plan can set `IsNotSelected`, which is what is built today. The realiser translates the value as it does `nearest_first`, and holds no rule.

### 4. Return, Ctrl+Alt+O and Down in the search entry

**Return and Ctrl+Alt+O act on the finds of the text that is typed, never on those of an earlier one.** If `shows_what_was_asked_for` is false, the realiser remembers what was asked and does it in the turn that makes it true, after the adapter has been brought up to date. Another change of the text, the end of the search, another document, and the keyboard leaving the entry each drop it. Only one thing waits; the later takes the place of the earlier.

| Return, once the finds are there | |
|---|---|
| one folder is selected | go into it, which ends the search (`0061` section 5) |
| else something is selected and the list's planned `activation` is available | invoke it, on the selection |
| else, which is every file until M5.C | the keyboard goes to the list, as today |

- **Ctrl+Alt+O** works *from the entry too*. Its condition stays `0061`'s, exactly one row selected. Its action is also enabled while finds are awaited; if there is not exactly one then, nothing happens and the search stays.
- **Down** takes the keyboard to the list at once, without waiting, and has a binding of its own on the entry.
- **Who goes to the list by Return or Down has taken the find:** if the selection is `TheSearch`'s and the finds are current, the realiser selects that same row once more through the model (`select_item(row, true)`), which makes it `Somebody`'s. A batch then no longer moves the row under the keyboard.

### 5. What the adapter on GNOME must change with it

- **`has_a_place` must not count a selection of the search's.** It says "a person has a place" as soon as any row is selected. Left as it is, each search would have one, and a batch or a sort would follow the old first row instead of showing the new beginning. It asks for rows *and* `SelectionMadeBy::Somebody`.
- **The row that the keyboard goes on from is the first row too,** whenever the search has selected it anew. `show_the_top` does that today with a new text; the same holds after a batch or a sort.
- **Shift+click extends from the first find, as in Files.** GTK keeps its own anchor and sets it in `gtk_list_base_select_item`, whether or not the model took the edit. `scroll_to (0, FOCUS | SELECT)` while the model is replaying (it then refuses edits) should set it without making the selection somebody's. Read and not run: if it does not work, a Shift+click selects its row alone, and that is written down.
- **Ctrl+click adds to the first find.** That is GTK's rule and stays.

### 6. Commands

"Extract All…", its button and its words do not read the selection. "Extract Here" and "Extract To…" stand only in the menu of a row, and that menu selects its row if it is not selected. Nothing changes, in words or in function.

### 7. Who builds it

**M3.AQ**, after AJ (same directory of GNOME's realiser) and not beside AK (which also changes `FoundRowsLayout`). Store `collection/`, `application.rs`; `crates/diogenes-plan/src/gnome.rs`; `crates/diogenes-idiom-gnome`, `plans/gnome/` and the baked test plans; `search.rs`, `window.rs` and `collection/adapter.rs` of GNOME's realiser.

**Tests of the store:** "b", "bi", "bin", "bi", "b" over `backup`, `big`, `bin`; two rows chosen, then a letter; `zeta`, then a batch with `alpha`, then one that leaves the first row alone (same revision); everything deselected, a batch, a letter; nothing found, then a batch; a sort; the archive read again; Escape.
**Done** when it was seen on GNOME: Ctrl+F, "b.txt", Ctrl+Alt+O and nothing else; "d", then "ocs" and Return at once, with the folders `data` and `docs`, ends in `docs`; Return on a file leaves the keyboard on its row; a batch while the keyboard is in the entry, with the headings; Ctrl+click and Shift+click after a search; the accessibility tree dumped while typing.

## Why

- **Files is what a GNOME user's fingers know,** and its maintainers strengthened this in July 2026. Nobody argued for (a) in the end.
- **A text is a question, and another text is another one.** The adapter says so already: with each text the view goes to its top and the keyboard to the first row, "whoever has a place in this one". A selection that stayed behind would be the only thing that did not follow. In a long list it is out of sight, and Return would act on a row that nobody sees. That is the fault the brief against finds in (c), and its own (e) keeps it for a row that was clicked, or that was selected *before* the search.
- **It costs little.** What another letter hides is deselected today in any case (D6.3). What is newly lost is a choice that the next text would still have shown. Files loses it too.
- **Within one text a person's choice is final,** also the choice of nothing. Files selects again with the next batch after somebody deselected; while an archive is listed, that undoes a gesture at once.
- **Who made it has to be known.** "Is nothing selected?" cannot tell the search's last guess from a choice; Files had that test until 50.x and mended it.
- **The wait is a departure from Files, on purpose.** Files has this fault: it went into `data` when "docs" and Return were typed quickly. At 10⁶ entries our window for it is 260 ms. To open the wrong thing is worse than to open the right one a little later.
- **The wait is in the realiser,** and not in the store's `pending` (the brief against). What follows may be to move the keyboard, which the store knows nothing of, and to run an action of the application while a snapshot is installed. The store gives the one fact that matters, and Windows can use it.

## What was checked

| Claim | How | Found |
|---|---|---|
| Files selects the first row if nothing is, or if what is was not intentional | [source, 51.2](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c#L4386), lines 4386 and 3780; `selection_source_is_intentional` in [`nautilus-file-utilities.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-utilities.c#L1192) | true, both briefs |
| It was `no_selection` alone before | [commit 7e689168](https://gitlab.gnome.org/GNOME/nautilus/-/commit/7e6891689e7b227b13e27b4eba1139f54ecb1c00), and the source of 50.0 | true |
| **Files leaves a selection made by hand alone** (both briefs) | **run**, Files 51.1, `tools/headless-run`, `bina`, `binb`, `binc.txt`: `binc` selected, Ctrl+F, "b"; then Down twice to `binb`, Ctrl+F, "i" | **false from text to text.** Each time `bina` was selected. Source: every query calls `load_directory`, which empties the model. True only within one query |
| **"In Files the same keys go there"** (the motion, and both briefs) | **run**: Ctrl+F, "bb", Ctrl+Alt+O | **false.** With the keyboard in the entry nothing happens, twice. After Down it goes there. The key is bound on the class of the files view (line 9472) |
| Return before the finds are there | **run**: `data` and `docs`; "d", then "ocs" and Return without a pause | Files goes into **`data`**. The brief against had not tested it |
| Return activates the selection, Down goes to the view, the selection outlives Escape | source, `nautilus-window-slot.c` lines 358 and 394, `nautilus-query-editor.c` line 477; Down and Escape also run | true |
| Archive Manager selects nothing | [source, 44.8](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L4789) | its entry connects only `search-changed` and `stop-search`; true |
| KDE: Ark's `searchEdited`, Dolphin's Return | source, 26.12.0 ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1718), [filterbar.cpp](https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/filterbar/filterbar.cpp#L203)) | neither of these selects anything; true |
| What each extraction takes, and where it stands | `actions.rs`, `plans/gnome/outline.txt`, `context_menu/mod.rs` | as both briefs say |
| A click on the first find, selected already, makes it somebody's | `model.rs`: `select_only` dispatches always, and `edit` raises the revision always | true |
| The rule of section 2 | built in a scratch clone of `ed421b8` for every `InOneList` search, without the plan's switch | all unit and integration tests of `diogenes-store` passed with it, before `has_gone` was added (its documentation tests were not looked at); with that, `one_list`, `filtering` and `turns`. The cases listed in section 7 gave what the table in section 1 says |

**Misstatements in the briefs**

- **Both:** a person's selection "is left alone" by Files. See above.
- **For:** "This is what Files 51 does today, condition included." Not with another letter. And its selection after everything was deselected is chosen anew with the next batch, against its own title, "the moment a person selects something, the search never touches the selection again" (deselecting counts for it as no choice; it does not say so).
- **Against:** "(b) takes a person's selection away with the next letter. Files does not." It does.
- **Against:** its `made_by` is set "also if there is no row yet", without an edit. `install` then takes the worker's older copy, and the mark is lost. Section 2 mends it.
- **Neither** saw `has_a_place`.

**Not checked:** sections 4 and 5 were not built, and our GNOME app was not run; Files with Ctrl+click, Shift+click and a sort in a search; Explorer; a screen reader.

## What the losing side got right

- **A selection should be somebody's act** (for (a)), and with this ruling a letter typed takes one away. Who has picked three finds and types on loses them without a word. If that is reported, both briefs have the answer ready: keep what is `Somebody`'s and still shown. It is one condition in `install`, and then a selection from before the search has to be told from one made in it.
- **The wait belongs in the store** (against): there it can be tested without a toolkit, and Windows would have it for nothing.
- **(d) touches no selection,** and no screen reader hears of one that nobody made.
- **GNOME's own archive app does (a),** and nobody is known to have complained.
- **Ctrl+click takes the first find along** (both). It is the one way to act on something that nobody chose.

## Consequences for other areas

- **`0061` gets an amendment:** section 1, the field `first_find`; section 5, what stays after a search is `Somebody`'s, also if the search selected it; section 6, Return, Down, and that "Open Item Location" is also enabled while finds are awaited. Its amendment 16 holds.
- **`0003` D6.3** holds: what is not shown is not selected. With this rule on, less is.
- **M3.AK** changes the other variant of `FoundRowsLayout`. KDE and macOS, in folders, have no `first_find`, and nothing of theirs changes.
- **M8.Win-c** begins with `IsNotSelected`, until somebody has looked at what Explorer does. The wait is its to have whatever the value is, if Return acts on a find there.
- **M5.C:** with `ENTRY_CAN_BE_OPENED` the second row of the table in section 4 comes alive by itself. It looks at Return in the entry once more then.
- **Actions that destroy (later)** may read `made_by`, and should not act on `TheSearch`'s selection without naming what it is.
- **`docs/research/gnome.md`,** section 22, should be given the three runs above.

## Deferred / open

1. **What a screen reader says while somebody types.** *Settled by* Orca in M3's reading. Until then as ruled; an unchanged first row is silent.
2. **Whether `scroll_to` with `SELECT` sets GTK's anchor in our model.** *Settled by* the builder, with a Shift+click. Until then section 5's fallback.
3. **What Explorer does with the first result.** *Settled by* M8.Win-c on a real desktop. Until then `IsNotSelected`.

## Revisit if

- Somebody loses finds they had picked by typing on, and minds.
- Somebody acts on a first find without having meant it, by Ctrl+click above all.
- Files keeps a selection from text to text, or stops selecting.
- A screen reader reads the first find so often that typing is hard to follow.
- Return seems to do nothing for a moment in a large archive: then the wait has to be shown.

## Amendments

Nothing above this heading was changed but the line of the status that says that it is built.

### 2027-01-01: by M3.AQ, which built it

How it looks is in `docs/milestones/m3/gnome.md`, "The first find is selected"; what was run of Files and found out about GTK, in `docs/research/gnome.md`, section 28. All of these fill gaps; none departs.

1. **Deferred 2 is settled, as the ruling hoped.** `scroll_to (0, FOCUS | SELECT)` while the model is replaying sets GTK's anchor, and the selection stays the search's. Shift+click on the third find selects the first three, and Ctrl+click the first and the third, with a pointer in our app and in Files 51.1 alike. Section 5's fallback is not needed.
2. **Section 4, an entry with nothing in it.** Without a text there is no search and nothing to wait for. Return takes the keyboard to the list, as it did, and goes into nothing, whatever is selected there.
3. **Section 4, Return while the entry has not been drawn yet.** Somebody who types in the list opens the search, and letters that come before the entry is drawn are put into it. Return is now too: it was lost, and "docs" and Return typed at once in a list did nothing. Ctrl+Alt+O is the window's and needs nothing for it.
4. **Section 4, "its action is also enabled while finds are awaited":** from the letter on, and not from the turn after it. The next key may come before that turn, and GTK drops the key of a disabled action.
5. **Section 4 holds whatever `first_find` is.** With `IsNotSelected` the same keys wait for the finds, find nothing selected, and Return goes to the list.
6. **Section 5, a batch for somebody who has scrolled.** They look at rows further down, and the keyboard is in the entry. The selection follows the first row, as section 1 has it, and the view stays where it is: GTK cannot move its place for the arrow keys to a row out of sight without scrolling to it. That is made up for when the keyboard goes into the list.
7. **Section 5, a place without a selection.** Somebody who has gone to a row by the keyboard and selected nothing has a place there, as before. `has_a_place` leaves out only what the search has selected.
8. **Beside the ruling: the row with the keyboard was lost to a large batch.** After Return or Down in the entry GTK no longer says, by `focus-child`, which row of the list has the keyboard, and a batch that replaces the rows took it to another. The window says it, and is asked first now. The fault was there before this package, and the ruling's "a batch then no longer moves the row under the keyboard" was not true with it.
9. **`outline.txt` has the rule of a `Because` that is a field by itself,** `first_find_because`, in brackets like the others.
