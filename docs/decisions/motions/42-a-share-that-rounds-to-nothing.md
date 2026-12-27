# Motion 42 — What does a share say that rounds to 0 % or to 100 % and is neither?

(Raised by M3.H's look at KDE: question 4 in `docs/research/kde-idiom-rules.md`, "Packed to: 0 %"; and by the second reading of M3, reader B, proposal B. Ruled by nobody.)

## Question
*Three files of 288.0 MiB take 1.3 MiB in the archive. Under both numbers the panel says "Packed to: 0 %". They were not packed to nothing. What should it say, on each platform; is "packed to" the right fact to begin with, or is what was *saved* the platform's; and who decides it?*

It needs lasting shape for one reason: today two realisers decide it, each by itself, and M8 brings two more. Where the rule lives is a question about plans, whatever the words are. The words alone would be a mend.

## What the code does today
Read at `55dfc75`, unless marked.

- `CellValue::Ratio { part, whole }` goes to the platform as two integers (`crates/diogenes-store/src/value.rs`). Order and equality are exact, so a *sort* is right whatever is shown.
- **GNOME:** `format!("{}%", (part * 100 + whole / 2) / whole)`, to the nearest (`crates/diogenes-realise-gnome/src/collection/format.rs`). **KDE:** the same sum, `"{} %"` (`crates/diogenes-realise-kde/src/collection/cells.rs`).
- **Seen in a capture:** `docs/milestones/m3/kde-job-ended.png`: "Size: 288.0 MiB", "Packed size: 1.3 MiB", "Packed to: 0 %".
- **Three wrong readings, not two.** By the sum above:

  | Really | Shown | Which reads as |
  |---|---|---|
  | 0.45 % | 0 % | takes no room |
  | 99.6 % | 100 % | nothing was gained |
  | 100.001 % | 100 % | the same; it *grew* |

  The third is ordinary: an entry that is stored and has ZIP's own encryption is 12 bytes larger than its file ([APPNOTE 6.1.3](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)).
- **An exact 0 % and an exact 100 % exist too** and have to stay: a stored file is packed to 100 %, truly.
- **Where it is shown:** a column on request ("Packed To"), the panel or pane beside the list, and Properties, on both. The label's note to translators says "the packed size as a part of the size, so that less is better" (`apps/archiver/definition/src/wording.rs`).
- **How much room there is:** GNOME's column is as wide as "999%" (`widest_samples`); KDE's is 100 pixels, Windows' 80, macOS' 70 (`*_WIDTHS` in the four `standard.rs`).
- **No plan has a word on it,** and no rule. The sign and its space are in the code of each realiser, in every language.

## What has been ruled
- **`0015` D4.2:** a `Ratio` is "one quantity as a part of another, shown as a percentage. May exceed the whole. Which is divided by which is the label's to make plain, because archivers differ. … nothing central rounds." So the rounding was left to the platform on purpose; that it needs a rule was not foreseen.
  D4.5: a member of `CellValueType` "is not a formatting instruction". There is "deliberately none for … 'two decimals'" (its documentation in `diogenes-ui-model`).
- The same documentation: "**written as the user's locale writes one**". Neither realiser does; see "Things to weigh".
- **`0003` D5.5:** the value stays typed all the way to the platform, "which formats it as its own file manager would".
- **`0043` section 3:** GNOME measures the widest text of a format. A longer one is a longer column for everybody. No. 3: what is wider than every sample ends in "…".
- **`0025` no. 41:** plans have the rows of facts, label and all. They do not have how a value is written.
- **`0024` item 3, `0050`** and the like: words that are the platform's stand in the plan with a `Because`.
- **The owner:** nothing on this was found in `0019`.

## What the platforms do
In full, with lines and versions: `docs/research/shares-that-round.md`, new with this motion. Read, not run.

| | Which way round | How |
|---|---|---|
| **Ark's list**, "Rate" | what was **saved** | cut off to a whole number: "99 %" for ours. "--" for what grew |
| **Ark's Properties**, "Compression ratio:" | **how many times smaller** | one decimal, "221.5" |
| **File Roller's Properties**, "Compression Ratio" | how many times smaller | two decimals |
| **Files**, **File Roller's list** | – | not shown |
| **7-Zip's progress** (not first-party) | what is **left**, as ours | cut off |
| **Explorer's** "Ratio" and Properties | **not verified** | – |
| **Finder's Get Info, Archive Utility** | **not verified** | – |
| *A share that is no compression:* **Disk Usage Analyzer** (GNOME) | part of a folder | two decimals, always |
| **Filelight** (KDE) | part of all files | cut off; **left out where it would be 0 %** |

What follows:
1. **There is no platform's way.** The nearest app on KDE has two in one program, with opposite meanings, and the file managers have none. On neither Linux desktop does a first-party app say "packed to".
2. **Whole numbers are what a locale's own pattern gives** (CLDR: `#,##0%`). So taking the platform's formatter, as we should, does not answer the question: it says "0%" too.
3. **Nobody was found who says "Less than 1 %".** It is our idea, and has to stand on its reason.
4. **What was saved does not solve it.** Ark's 99 % for ours is a good answer, because it cuts off; the same cut makes "0 %" of a file that shrank by 0.4 %.

## The options

### (a) Words at the ends: "Less than 1 %", "More than 99 %", "More than 100 %"
Whole numbers in between. An exact 0 or 100 stays as it is.
- **Types.** A function beside `CellValue::Ratio` that says which case it is, in integers: `ShareReading { Whole(u128), JustAbove(..), JustBelow(..) }`, tested once. In each plan a node for the words, `<P>ShareWordsPlan { less_than, more_than, because }`, with `{share}` for the percentage that the realiser's formatter writes; a rule each.
- **Gives.** Never false. It is read aloud as it is meant. No digit that nobody needs. The words can be translated and overridden, and M8's realisers have nothing to decide.
- **Strongest objection.** It is long. "Less than 1 %" is thirteen characters in a column that was measured for four. On macOS (70) and perhaps Windows (80) it will not fit, and "Less th…" is worse than "0 %". On GNOME all rows pay for it. "<1 %" fits, and then it is a sign and not a word.

### (b) A decimal where a whole number would be false
"0.5 %", "99.6 %".
- **Types.** One field in each plan, or one rule for all: how many decimals at the ends.
- **Gives.** Short, a number among numbers, lines up, says more. GNOME's own Disk Usage Analyzer has decimals throughout.
- **Strongest objection.** It moves the fault and does not mend it: 0.04 % is "0.0 %", and 100.001 % is "100.0 %". A gigabyte of zeros packs to 0.1 %, and nested archives far below. It would need (a) below its last decimal all the same.

### (c) What was saved, as in Ark's list
The label is "Saved", on every platform or on KDE alone, and the number is cut off, never rounded up.
- **Types.** The definition's phrase, and either the core's fact (`EntryFact::PackedRatio` the other way round) or a field in KDE's plan that turns it. If KDE's alone, one fact has two labels by platform, and the definition has one phrase: an override.
- **Gives.** More is better, which is how people speak of compression. The nearest app on the platform. Ours reads "99 %".
- **Strongest objection.** What grew has a negative number or Ark's "--", which hides that it grew, and by how much; `0015` allowed for more than the whole so that this could be told. And the ends are false in the same way ("0 %").

### (d) In the panel and in Properties, how many times smaller
"Compression ratio: 221.5", as both archivers' Properties have it. The column stays a percentage.
- **Types.** A second type of value, or a second way to write `Ratio` chosen by place, in each plan.
- **Gives.** It says most where most was gained, and both first-party archivers have it in Properties.
- **Strongest objection.** One quantity with two names and two directions in one window. It is what makes Ark hard to read, and `0025` no. 39 and reader B's finding 6 are about mending just such a thing between our pane and our Properties.

### (e) Nothing, where it would be false
As Filelight does: no row and an empty cell. Cheap. *Objection:* the best-packed file in the archive is the one of which nothing is said, and an empty cell means "not known" (`CellValue::Absent`).

## Proposition (a strawman, written to be attacked)

**"Packed to" stays the fact, on all four platforms: it can say that something grew, no platform has a settled word against it, and beside "Size" and "Packed size" it needs no explaining. A share that is not a whole 0 % or 100 % never reads as one: it says "Less than 1 %", "More than 99 %" or "More than 100 %" (a).
Which case a share is, shared code says, once and in integers. The words are each plan's, with a `Because` that says that they are ours and no platform's; the percentage in them is written by the platform's formatter in the user's language. No realiser rounds by a rule of its own.**

## What a ruling must decide
1. Left, saved, or how many times smaller; and whether it is the same on all four and in all three places.
2. What 0.45 %, 99.6 % and 100.001 % read as. All three, since the last was not in the question as it was raised.
3. Whether the column may say it differently from the panel, for want of room ("<1 %" beside "Less than 1 %").
4. What the widths become: GNOME's sample, and the pixels of the other three.
5. Whether everything between is rounded or cut off. Rounded, 1.6 % is "2 %"; cut off, "1 %", and then only the *lower* end needs a word.
6. Where the rule lives: a node in each plan, one for all four, or a sentence in the documentation of `CellValueType::Ratio` (which would make it the vocabulary's and no idiom).
7. What a script gets. By `0015` two integers; this motion proposes no change.

## Things the advocates should weigh
- **The locale is a fault by itself, whatever is ruled.** The documentation wants the percentage "as the user's locale writes one"; GNOME writes "33%" and KDE "33 %" in every language. German wants a space on both, English none on either (CLDR). It can be mended with this and should not wait for it if this is deferred.
- **Whose words.** If "Less than" is the plan's, it is one more text without a catalogue until `0002` Deferred 3 is settled.
- **"Error and diagnostic messages are a feature: say what happened."** "0 %" beside "1.3 MiB" is a small lie that one can see through; in the column, without "Packed Size" beside it, one cannot.
- **How often.** Text packs to some 20 to 40 %; photographs to 98 to 100 %. So the *upper* end is what most people will meet, in every archive of pictures. (From general knowledge, not measured.) "More than 99 %" on every row of such a list is a lot of words to say "hardly".

## Meanwhile
As built. It is wrong by less than half a percent, and nothing has been released.

## Not checked
Nothing was run. Explorer and Finder were not seen, and no page of the vendors' was found: whoever has a Windows machine should look at "Ratio" before the Windows half is ruled, since if it means *saved*, "Packed to 30 %" stands on that platform beside "70 %". The width of "Less than 1 %" in each platform's font was not measured. How `PercentFormatter` and `NumberFormatter` round was not looked up.
