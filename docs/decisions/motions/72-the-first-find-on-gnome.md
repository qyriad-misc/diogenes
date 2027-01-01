# Motion 72 — On GNOME, is the first thing a search finds selected?

(Raised by the builder of M3.AF on 2026-12-31, in its report: "After Return in the search entry the keyboard is on the first find, but nothing is selected. Ctrl+Alt+O then does nothing until Home or an arrow key selects the row." Facts read on 2027-01-01.)

## Question
*Somebody presses Ctrl+F, types "b.txt", sees the one row they were after, and presses Ctrl+Alt+O to go where it is. Nothing happens. In Files the same keys go there. Should ours?*

It has lasting shape: whether a search changes the selection by itself, and so what every command that acts on the selection does while somebody is still typing.

## What happens today

| | | How it is known |
|---|---|---|
| a search finds rows | nothing is selected by it; what was selected before and is still shown stays selected | `0061` section 5 and amendment 10; built by M3.AF |
| Return in the search entry | the keyboard goes to the first find; it is not selected | **seen running** by M3.AF's builder |
| "Open Item Location", Ctrl+Alt+O | "works only in a search with exactly one row selected. Otherwise it is hidden" | `0061` section 6, as ruled |
| so, by keys alone | Ctrl+F, the text, Return, then an arrow key or Home, then Ctrl+Alt+O | the builder's report |

`0061` did not rule on it. Its research had the fact ("Files selects the first result by itself", `docs/research/gnome.md`, the section on what a search shows), and neither brief took it up.

## What Files does, and why

Files selects the first result as soon as it arrives. The commit that made it so again after the move to GTK 4 gives the reason:

> We used to select the first search result as soon as it arives, in order to allow keyboard shortcuts to take effect on it. This makes search more efficient to use with keyboard. […] As a matter of fact, the *only* time that select_first is used is during a search

([nautilus commit 0e704e21](https://mail.gnome.org/archives/commits-list/2022-September/msg05824.html), 2022-09-17, "list-base: Select first search result as soon as possible", fixing nautilus issue 2481; `real_select_first` calls `gtk_selection_model_select_item (…, 0, TRUE)`, which selects that row alone.)

**Seen running** in Files 51.1 on 2026-12-27 (`docs/research/gnome.md`, "A search"): "Files selects the first result by itself."

Not looked at: what Return in Files' search entry does (by memory it opens what is selected; to be read in Files' source at the version the research names); whether the first result is selected again with every letter, or only while nothing found is selected; what Archive Manager does.

## What it would change in ours

A selection is what the commands act on. With a first find selected by the search:

- **Ctrl+Alt+O** works at once, which is the case that raised this.
- **Return** in the entry could open the first find, or go into it if it is a folder, as Return on that row does (`0061` section 5: Return on a found folder ends the search and goes in).
- **The info pane and the status line** show the first find while somebody types.
- **The commands on a selection.** GNOME's plan has "Extract All…" (Ctrl+E, the header's button) beside "Extract Here" and "Extract To…" (`plans/gnome/outline.txt`). If the latter two take what is selected, they would take the first find alone while somebody is still typing: who types "txt" to see what there is and then picks "Extract Here" gets one file. What each of the three takes and when it is offered was not read for this motion; the advocates should read it in the plan and the store. The header's button says "Extract All" in a search today (`docs/milestones/m3/gnome-search-900.png`).
- **A selection made before the search** and still shown: replaced by the first find, or kept?
- **With every letter** the rows change (`0061` amendment 15 keeps the first heading in view): is the first find selected anew each time?
- **A screen reader** is told of a selection that nobody made.

## The options

**(a) As built.** A search selects nothing.
*Gives* a selection that is only ever somebody's own act. *Against:* the keys of Files do not work here; one key more for every search by keyboard.

**(b) As Files: the first find is selected as soon as it is there.** With every change of what is found, the first row of the list is selected, alone.
*Gives* Files' keys. *Against:* everything under "What it would change", and above all that a command on the selection then never means "what I chose".

**(c) The first find is selected only for the keyboard's sake, and only when nothing of what is found is selected:** when the first rows of a search arrive and nothing shown is selected, the first is selected; a selection of somebody's own that is still shown is left alone.
*Gives* Files' keys without taking a selection away. *Against:* a rule with a condition, which Files does not have.

**(d) The selection is left alone; the commands that need "exactly one row" take the row the keyboard is on, if nothing is selected.**
*Gives* Ctrl+Alt+O after Return. *Against:* GTK has no such notion for commands, and no GNOME app does it; it still takes Return first.

## Proposition (a strawman, written to be attacked)
**Option (c).** On GNOME, when a search's rows arrive and none of them is selected, the first row is selected, as in Files. Return in the search entry does what Return on the selected row does. A selection that somebody made and that the search still shows is not replaced. The rule is in GNOME's plan with its `Because` (Files, and the reason its commit gives), and a caller can switch it off; the store does the selecting, so that the realiser holds no rule. KDE is not touched: Ark and Dolphin select nothing when a filter narrows.

## What a ruling must decide
1. (a), (b), (c) or (d).
2. When exactly: on the first rows of a search, on every change of what is found, after Return only.
3. What Return in the entry does, and whether that differs for a folder.
4. What "Extract Here" and the header's button do and say while the search has selected a row that nobody chose; whether anything has to tell such a selection from a chosen one.
5. Where the rule is (plan, store), its values, and who may switch it off.
6. Which package builds it, and the amendment to `0061`.

## Things the advocates should weigh
- Read what Files does in its source before arguing from it: `select_first`'s caller, and the search entry's Return.
- The claim about KDE in the proposition is the drafter's memory and is not sourced.
- `0061` section 5 and amendments 10 and 16 say what is selected, and where one stands, after a search ends. A first find selected by the search is then "what is selected there".
- At 10⁶ entries the first letter's rows arrive in 260 to 280 ms and later ones at once (`docs/milestones/m3/gnome.md`): a selection that follows every letter is announced as often.
- The owner's D16 (two commands, one for the selection and one for all, "Extract…" and "Extract All…") was decided for KDE. GNOME's three are its plan's own.

## Meanwhile
As built: a search selects nothing.

## Not checked
Files was not run again for this motion, and its source beyond the one commit was not read. Archive Manager's selection in a search was not looked at. No screen reader was heard.
