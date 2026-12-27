# Motion 60 — Who says how a value reads in a cell?

Due before: M8.Mac-b and M8.Win-c, which each write a third and a fourth answer

(Raised by the review at the end of M3, `docs/research/m3-rules-and-seams-read.md`, finding R1; the reviewer read and ran nothing. Ruled by nobody as a whole. Facts read on 2026-12-27.)

## Question
*An encrypted file is "Yes" on GNOME and "✓" on KDE. A device or a pipe is "Special File" on GNOME and nothing at all on KDE. Who decided that, and where does somebody look who wants to change it?*

Today a realiser did, in a `match`. It needs lasting shape: two more realisers are about to write the same function, and what a person reads there is in no plan, no `--explain` and no check.

## What the code does today (read)

| Value | GNOME, `crates/diogenes-realise-gnome/src/collection/format.rs` | KDE, `crates/diogenes-realise-kde/src/collection/cells.rs` |
|---|---|---|
| `Flag(true)` | "Yes" (97) | "✓" (53) |
| `Flag(false)`, `Absent` | empty | empty: **"no" and "not known" look the same**, on both |
| `Kind(Special)` | "Special File" (92) | empty (`type_of` gives `None`, 49) |
| `Kind` of all else | GIO's description, translated | the MIME database's comment, translated |
| `Timestamp` | the locale's date and the time by the desktop's 12 or 24 hours; not relative, though Files' default is | Qt's short form; not relative, though Dolphin's default is |
| `Timestamp` no calendar has | "@" and the seconds | the same |
| `Ratio` | what `ShareReading::of` says, with `PERCENT_PATTERN` (`0055`) | the same |
| `ByteCount`, `Count` | GLib, `printf` | `KFormat`, `QLocale` |

- Both modules give their reasons at the top, with sources, as good as any `Because`. **Nobody who reads a plan sees them.** Both say of the flag that no list of the platform's with one was found.
- The same function fills the panel, Properties and the questions, so one answer serves all.
- **An app decides part of it already:** the archiver's core drops a flag that is false from its facts, "“No” is what everybody expects, and is not said" (`apps/archiver/core/src/facts.rs:131`).
- `CellValueType::Flag` is documented as "Yes or no, in the platform's own words or as the mark it uses for them" (`crates/diogenes-ui-model/src/collection.rs:133`).
- "Yes" also has a width in GNOME's plan, by `WidestOfFormat`, which asks the realiser for samples (`0043` section 3).

## What has been ruled
- **`0003` D5.5**: "The realiser formats them with its platform's formatters … The core never preformats."
- **`0015` D4.3**: a flag is "yes or no, in the platform's words or its mark … the alternative is the core writing “yes”". D4.5: a type of value "must name something platforms present differently". So it says *whose* the words are, and not *where* they are written.
- **`0001` D4.4**: "A realiser cannot make an idiom decision". `0018` item 6: what a node's documentation says of all of its kind is part of the plan.
- **`0055`**: one such reading, of a share, was taken out of the realisers into `diogenes-store`, because *no* platform differs in it: "It is no idiom, so it is in no plan." The record says of the rest: "For dates, sizes and flags, where platforms do differ, it is not answered here."
- **`0041`, "What was checked"** has "No string that a person reads is a realiser's own but “@”". "Yes", "✓" and "Special File" are three more.
- **`0025`** ruled how a value about a document is *read* from the store, not how it reads.
- The owner has said nothing of it.

## What the platforms do
In `docs/research/how-values-read.md`, with links to the lines. In short:

| | A yes-or-no | A value that is not there |
|---|---|---|
| **Ark, Dolphin** 26.12.0 | no such column. An encrypted entry is in *italics* in Ark; Ark's Properties say "yes" and "no" | empty |
| **Files** 50.5, **File Roller** 44.8 | no such column. File Roller puts an emblem on an encrypted entry; Files' "starred" is a button | "—" for a size or a date, empty for some, "Unknown" for others |
| **Explorer** | "Yes" and "No", by default for every yes-or-no property ([Microsoft](https://learn.microsoft.com/windows/win32/properties/propdesc-schema-booleanformat)); "Yes" under "Password protected" in a zip, by a [walkthrough](https://www.askdavetaylor.com/?p=36855) | not verified |
| **Finder** | not verified | "--" for a folder's size, by [MacRumors](https://www.macrumors.com/how-to/reveal-finder-folder-sizes-macos/) |

- **KDE's "✓" has no source among what was read**, and Ark, the nearest app, writes the word where it writes anything.
- **The platforms do differ**, where they can be read: Files has a dash where Dolphin has nothing, and Explorer says "No" where we say nothing.
- For a special file the type database that both Linux realisers already ask has four translated words. It cannot be asked, for our readers do not say *which* kind it is (`CellKind::Special`).

## The options
**(a) The plan's.** One node for each platform, say `value_words: <P>ValueWordsPlan`, with a `Because`:

```rust
pub struct KdeValueWordsPlan {
    pub flag: PlanFlagWords,               // yes: PlanLabel, no: Option<PlanLabel>
    pub special_file: Option<PlanLabel>,
    pub nothing_known: Option<PlanLabel>,  // None: an empty cell
    pub because: Because,
}
```
The numbers, sizes and dates stay with the toolkit's formatters; that a date is written out and not "3 days ago" is a second field, or a sentence of the node's documentation.
*Gives* what every other word on the screen has: a reason, `--explain`, an override, a place for a translator, and `verify` can compare cells. *Costs* four plan types, four rule tables, `text` taking the node. *Against:* it is a node for four words, and one of those (✓) would get a `Because` that says "no source found".

**(b) The library's, one for all four**, as `0055` did: `CellValueType` says that a flag reads "Yes" or nothing.
*Gives* one place and the least code. *Against:* `0055` rested on no platform differing, and here they do; it is "the core writing “yes”" that `0015` refused.

**(c) The definition's.** A column of type `Flag` declares its words: "Encrypted" under the title "Protection", or "Yes". `ColumnDeclaration` and `FactDeclaration` gain a pair of phrases.
*Gives* a cell that can say something better than "Yes", and the author does know what it means. *Against:* it hands an author the question that each platform has an answer to, four times over in one app; and a special file is no app's to word. An override of (a) could give this where it is wanted.

**(d) The realiser's, and written down.** `CellValueType`'s documentation says that how a value is written is the toolkit's and the realiser's, with a pointer to each module.
*Gives* no new noun. *Against:* it is an exception to "realisers hold no rules" made for the most-read text in the app, and M8 adds two more.

## Proposition (a strawman, written to be attacked)
**Option (a), for the words and marks alone.** Every word or sign that a realiser puts into a cell of its own accord — for yes, for no, for a special file, for nothing known — is in the platform's plan, in one node with a `Because` for each. How numbers, sizes and dates are written stays the toolkit's formatter's, and the choice *between* two forms that the toolkit has (a date written out, not relative) is a field too. A realiser's `text` then has no string literal in it.

## What a ruling must decide
1. (a) to (d), and if (a), which of the choices are fields: the words only, or also the form of a date and the pattern of a percentage (`0055` section 4 leaves that to the catalogue).
2. **What KDE says for "yes"**: the mark, "Yes", or Ark's italics; and whether its special file goes on saying nothing.
3. **Whether "no" and "not known" may look alike.** If not, which of them is said: Files writes a dash for what is not known, Explorer a "No".
4. Whether a cell and a fact follow the same words. The core's dropping of a false flag is an app's choice about a *fact* and may stand.
5. What a screen reader is given where a mark is shown: "check mark", or "yes".
6. What macOS and Windows start with, given that Finder was not seen.
7. Whether `verify` compares cells against this node, or takes the words out of the realiser as now.

## Things the advocates should weigh
- The column "Encrypted" is off until somebody asks for it. The rule is for every `Flag` of every app; is one hidden column enough to judge it by?
- `0043`'s `WidestOfFormat` makes the format decide a width. If the words move into the plan, the samples come from there.
- A mark needs no translation. How much is that worth, with no catalogue designed?
- `0055`'s losing side called this "the noun the plan is missing".

## Meanwhile
As built. M8 waits for the ruling before it writes its `text`, or takes "Yes" and empty.

## Not checked
Nothing was run. What Orca says for "✓" was not heard. Explorer's text for a flag that is false *in a zip* was not seen; the page describes the property system in general. Whether Finder has any yes-or-no column was not found out.

*2026-12-27:* **read `0061` section 7 and `0062` section 3 first.** The first gives KDE's plan words for a cell, "{files} of {total} files" in the "Size" of a folder that a search shows in part. The second gives KDE the widths by format that GNOME has, with samples "written by `text` itself"; so where the words of a cell move, the samples move too.

*2026-12-27, later:* **read `0065` sections 2 and 3 as well.** If the words of a cell go into the plan, C21 covers them: a word without an argument needs nothing, and one with an argument needs a slot, as "{files} of {total} files" does. Under option (c) they would be the app's own words, which C21 does not check.
`0064` "Consequences" narrows `0018` item 6, which is cited above: what holds for every node of a kind may still be documentation, but a *number* that an app might want otherwise is a field. It says nothing of words.
