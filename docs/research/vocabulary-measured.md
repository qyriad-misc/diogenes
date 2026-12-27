# Two measurements of the vocabulary: shared fact sheets, and overrides

As of 2026-12-27, commit `f61108c`. Written by roadmap package M3.K, for 0002 Deferred 1 and Deferred 2. Everything here was
read or counted on Linux; no app was run for it. What the panes and Properties look like was seen by M3.G and M3.H
(`docs/milestones/m3/gnome.md`, `kde.md`). The macOS and Windows plans are complete, and nothing shows them yet.

| Question | Measured | Verdict |
|---|---|---|
| Deferred 1: is it the same function that shows a fact sheet in both places? | yes, on GNOME and on KDE. It is 13 % and 25 % of the lines of `facts.rs`; the rest is about the places | **settled**: parts are the unit of reuse |
| Deferred 2: how many overrides are about an action on a prominence-ranked surface? | two, both on KDE and about one action of 11. Both change words; none changes where anything is | **settled** for this app: three levels and order stay. The line under "Revisit if" stays too |

## 1. Fact sheets

**What was asked.** "Measure how much of each realiser's fact-sheet code is shared between the info panel and the properties
window. If it is not the same function on both platforms, parts are not the unit of reuse this ruling says they are."
So the threshold is *the same function*, and not a percentage.

### What is shared

| | GNOME | KDE |
|---|---|---|
| makes the rows from the plan's | `GnomeFactRows::new` | `KdeFactRows::new`, with `KdeFactValue::add` |
| puts the values in, and hides a row without one | `GnomeFactRows::show` | `KdeFactRows::show`, with `KdeFactValue::show` |
| tells the store what is in view | `watch`, called by each place | `KdeShell::watch_facts`, once for all places |
| called for the pane at | `facts.rs:107`, `:164` | `facts.rs:181`, `:231` |
| called for Properties at | `facts.rs:259`, `:291` | `facts.rs:299`, `:315` |

No second piece of code in either realiser turns a planned fact into a row. The resolvers have one function for both
places as well: `fact_rows` (`crates/diogenes-idiom-gnome/src/resolve/window.rs:484`) and `facts` (`crates/diogenes-idiom-kde/src/resolve/window.rs:662`).

### How much

Lines of code in each `facts.rs`, without blank lines, comments, `use` and tests. Lines here are up to 200 characters long, so
the characters that are not blank were counted as well.

| | serves | functions | lines | | characters | |
|---|---|---|---|---|---|---|
| GNOME | both | 3 | 30 | 13 % | 1002 | 13 % |
| | the pane | 9 | 130 | 58 % | 4533 | 57 % |
| | Properties | 3 | 63 | 28 % | 2440 | 31 % |
| KDE | both | 6 | 77 | 25 % | 2577 | 22 % |
| | the panel | 8 | 138 | 45 % | 5785 | 48 % |
| | Properties | 6 | 89 | 29 % | 3606 | 30 % |

"The pane" has `GnomeFactRows::is_headed`, a method of the shared type that only the pane calls, and on KDE the arm for the panel in
each of `KdeFactValue`'s two functions; "Properties" has the other arms. Not counted: the calls from `window.rs`, `shell.rs`, `actions.rs` and
`lib.rs`, and what `diogenes-kde-toolkit` wraps.

**The shares are small, and that is no argument against parts.** What serves one place only is not about facts: a
command and its check mark, whether the pane is wanted and where that is remembered, room beside the list, a heading and an icon for the
selection; a dialog, its title, over which window it is, when it goes. A new kind of value or another look for a row is
one edit on each platform. A new fact is none.

### What differs between the places, and who decided it

| | Pane | Properties | Decided by |
|---|---|---|---|
| Which facts, their order, their names | 14 | 16, of which 9 are also in the pane | the definition: two sheets (0002 amendment 46). The plans carry both lists |
| GNOME: the look of a row | `AdwActionRow`, style `property` | the same | the plan's documentation ("Its rows are those of `PropertyRows`") |
| GNOME: what is around the rows | a scrolled window with margins of 12 | an `AdwPreferencesPage` | the realiser. The plan has nothing of either |
| KDE: a long value | in one line, cut in its middle | its lines break | the plan's **documentation** (`KdeFactPlan`, `crates/diogenes-plan/src/kde.rs`), and no field of it. The realiser has `KdeFactsPlace` for it |
| the heading that counts | yes | no | the plan (`several_selected`) |
| KDE: an icon above | yes | no | the plan (`icon_size`, `icon_of_several`); which icon for one thing, its documentation |
| KDE: whether the part is about the selection, and of which list | asked | – | the realiser reads the **definition** (`declared_part`, `facts.rs:324`), because the plan does not say it |

### The two platforms, and names

`GnomeFactRowPlan { fact, title }` and `KdeFactPlan { fact, label }` are the same thing with another word for the label. Both plans have
the same facts in the same order in both places, and the same words but for capitals ("Archive Size", "Archive size"). The realiser of KDE adds the colon.

**One fact has two names, on both platforms: `size` is "Size" in the pane and "Unpacked Size" ("Unpacked size" on KDE) in Properties.**
The plans mean it, and have it from the definition: `apps/archiver/definition/src/content.rs:108` has `PHRASE_SIZE`, and line 79 `PHRASE_UNPACKED_SIZE`,
whose note is "how large everything in the archive is once it is out" (`wording.rs:23`). No realiser and no rule chose it. There is a reason for
both: the pane is as often about one file, which has a size. But with nothing selected the pane is about the archive, and then the same number
(`apps/archiver/core/src/facts.rs:205`, for both sheets) has two names, and stands as "Size" in one list with "Archive size". A `FactDeclaration` has one label
and cannot say "of an archive, call it this". Nothing here decides whether it should.

`modified` stands fourth in Properties and eleventh in the pane. That is the definition's too. The other eight have one order.

**The plans of macOS and Windows have no rows at all.** `MacosPartRealisation::{Inspector, FactGrid}` and `WindowsPartRealisation::{DetailsPane, FactRows}` say
where rows are and not which. It is the gap that M3.G and M3.H each filled on their platform (0025 amendments 38 and 41), because the realiser would have chosen
the capitals. M8 meets it again.

### Verdict

**Settled, by the threshold that Deferred 1 names.** On both platforms one function shows a fact sheet, in two shapes of scene. What would overturn it:
a platform on which `new` or `show` needs more than one `match` on the place, or a third place for facts that cannot use it. macOS and Windows have not been asked.

### To count again

Save as `count.py` and run `python3 -I count.py` in the repository. The line ranges are of the commit it names; for another, find them anew. It fails
if a line is in two ranges, and prints what is in none, which should be the `use` lines.

```python
import subprocess, collections, re
C = "f61108c"
GNOME = [("both",23,52),("both",56,64),("pane",53,55),("pane",66,222),("properties",224,301)]
KDE = [("both",27,65),("pane",66,71),("properties",72,78),("both",79,84),("pane",85,88),("properties",89,92),("both",93,127),
       ("pane",129,271),("properties",273,321),("pane",323,333),("both",335,335),("properties",336,376),("both",378,394)]
for name, table in (("gnome", GNOME), ("kde", KDE)):
    text = subprocess.check_output(["git","show",f"{C}:crates/diogenes-realise-{name}/src/facts.rs"], text=True).splitlines()
    lines, signs, functions, seen = collections.Counter(), collections.Counter(), collections.Counter(), set()
    for place, first, last in table:
        for number in range(first, last + 1):
            assert number not in seen; seen.add(number)
            code = text[number-1].strip()
            if not code or code.startswith("//"): continue
            lines[place] += 1
            signs[place] += len(re.sub(r"\s", "", code))
            functions[place] += bool(re.match(r"(pub(\(crate\))? )?fn ", code))
    end = next((i for i, l in enumerate(text, 1) if l.startswith("#[cfg(test)]")), len(text) + 1)
    rest = [i for i in range(1, end) if i not in seen and text[i-1].strip() and not text[i-1].strip().startswith("//")]
    print(name, "not counted:", rest)
    for place in ("both","pane","properties"):
        print(f"  {place:<11}{functions[place]:>3} functions {lines[place]:>4} lines {100*lines[place]/lines.total():>4.0f}% {signs[place]:>6} characters {100*signs[place]/signs.total():>4.0f}%")
```

For the rows, `grep -nE 'part: (details|properties-facts),' plans/{gnome,kde}/outline.txt` has all four lists.

## 2. Overrides

**What was asked.** "Count overrides whose subject is an action on a prominence-ranked surface." A prominence-ranked surface is a toolbar, a header bar,
a command bar or a context menu (0002 D4.4). The threshold is in "Revisit if": relevance lists ordered for one platform's toolbar "and then overridden on the
others (Deferred 2's count is more than a quarter of the actions on any platform)". 0001 "Revisit if" has a wider one: overrides plus authored fragments,
of any kind, more than a quarter of the actions offered.

### What the report gives

`cargo xtask plan --report` counts the overrides of each platform and prints for each the rule it supersedes, its subject and its reason. It prints neither what the
override *changes* nor whether its subject is on a ranked surface. Both had to be looked up, which is easy with two of them:
the kind in `apps/archiver/idiom/src/<platform>.rs`, the places in the report's "where they are".

| | macOS | Windows | KDE Plasma | GNOME |
|---|---|---|---|---|
| actions offered | 11 | 11 | 11 | 11 |
| nodes with a `Because` | 134 | 86 | 136 | 96 |
| of these, `Because::Override` | 0 | 0 | **2** | 0 |
| of these, `Because::Authored` | 0 | 0 | 0 | 0 |
| overrides about an action on a ranked surface | 0 | 0 | **2** (18 % of 11) | 0 |
| actions they are about | 0 | 0 | 1 (9 %) | 0 |
| overrides that place, order or withhold an action | 0 | 0 | **0** | 0 |

Both are about `extract-to`, which on KDE is in the context menu and in what drops down from "Extract Here" on the toolbar:

| Supersedes | Kind | Its reason |
|---|---|---|
| `kde.action.selection-else-everything` | `Relabel`: "Extract…" | "It extracts the selection or else everything, as Ark's "Extract" does, and has that one's name." |
| `kde.gather.destination-named-after-action` | `RelabelDialog`: "Extract Selection" | "The command's name does not say whether the selection is extracted or everything, and here it is the selection. Ark's dialog says so beside the folders, where ours has nothing." |

They follow from one direction of the owner's (0019 D16). Their cause is one of words and not of prominence: a definition cannot say what a command is called where it
does something to the selection or else to everything (`apps/archiver/idiom/src/lib.rs`), and a phrase has one text for all platforms (`vocabulary-findings-m1.md`, row 9).

### What the count does not show

- **A rule can hide what an override would have shown.** Three rules settle that several commands have one picture:
  `kde.toolbar.one-icon-once`, `macos.toolbar.one-symbol-once` and `windows.command-bar.one-glyph-once-without-words`. They cite sources and name no action of ours,
  so they are rules rightly. But the rules were written with this app in view, and only a second app can show how much of it is in them.
- **One gap is known and has no override:** prominence says the same of Open, which is the way into the app, as of work done in it
  (`vocabulary-findings-m1.md`, row 1). That is a missing hint and not a missing level.
- **The definition is small.** At 11 actions a quarter is 2.75, so by 0001's count of every override one more on KDE is over the line (3 of 11, 27 %).
  That one would be judged by what it is about, not by the number alone.
- **Nobody has seen the toolbars of macOS and Windows.** Their zeros say that nobody has yet found anything wrong.

### Verdict

**Settled for this app, by the threshold that 0002 names.** The most on any platform is 18 % where more than 25 % would reopen the question, and of the
overrides that prominence could be blamed for there are none. *Our own reading, not in the decision:* only overrides that place, order or withhold an action are evidence
against prominence; by that the count is 0 of 11 four times. Count again when M5.D adds its actions, and when M8 has shown the other two toolbars to somebody.

### To count again

```
cargo xtask plan --report                                    # "overrides", and "where the app knows better"
grep -c 'because: Because::' plans/*/plan.rs                  # nodes with a reason
grep -c 'because: Because::Override' plans/*/plan.rs
grep -c 'because: Because::Authored' plans/*/plan.rs
grep -n 'change: ' apps/archiver/idiom/src/*.rs               # the kinds
```

`cargo xtask plan --check` passed on the same commit, so `plans/` is what the resolvers give.

## Faults met on the way

None was mended here.

1. **GNOME's resolver ignores where a fact is offered.** `fact_rows` (`crates/diogenes-idiom-gnome/src/resolve/window.rs:484`) takes every fact of a sheet; KDE's takes those
   that are offered on KDE (`crates/diogenes-idiom-kde/src/resolve/window.rs:663`). A fact withheld from GNOME would have a row there. No fact is withheld today.
2. **The comment above it is not true:** "so that one thing has one name". `size` has two; see above.
3. **GNOME's pane counts the selection whatever it is about.** `GnomeFactsPane::show` (`facts.rs:166`) heads the rows "3 Items Selected" without asking whether the
   part describes the selection; KDE asks. A pane that `describes: Document` would have a heading about something else. The archiver's describes both.
   The cause is that neither plan says what the part describes, which is why KDE's realiser reads the definition.
4. **The report puts three buttons too many on macOS's toolbar.** Under "the toolbar" it lists `properties`, `extract-here` and `extract-to`, which are in `allowed_items`, to be put there by the user;
   `default_items` has only `extract-all` of the four. `xtask/src/plan/surfaces.rs` goes through the whole `toolbar` field.
5. **The translator's note of `PHRASE_SIZE`** (`apps/archiver/definition/src/wording.rs:18`) says "Column title". It is a label in the pane too, as its neighbours' notes say of themselves.
