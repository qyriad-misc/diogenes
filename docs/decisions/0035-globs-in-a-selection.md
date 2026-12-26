# Decision 0035: A script names things in one list and describes files in another; a small pattern language serves the second, and whatever finds nothing fails the job

## Status

Decided 2026-12-26; litigated (motion `25-globs-in-a-selection.md`, briefs `25-for.md` and `25-against.md`).

A synthesis. The two channels, and what each takes, are the opposing brief's. The pattern language, its strictness and the failure are the proposing brief's, with the language made
smaller still. It settles `0032` "Referred" 5, replaces `0007` amendment 47, and gives `EntrySelection::Predicate` its shape. No other ruling changes.

| Point | Outcome | From |
|---|---|---|
| 1. A language? | yes, for describing files: `*`, `?`, and `**` as a whole component. Names go in a list of their own, where nothing is special | both |
| 1. `[` `]` `{` `}` `\`, a leading `!` | refused in a pattern. They may get a meaning later | neither (stricter than both) |
| 2. Escape | none, and none is needed: a name is given as a name | against |
| 3. `**` | zero or more folders. `docs/**/*.txt` takes `docs/a.txt` | for |
| 3. A folder | *named*: with everything in it. *Described*: never taken, a pattern takes files only | against |
| 4. Case, normalisation | exact unless asked; NFC on both sides; the same on every platform | both |
| 5. Nothing matched | the job fails, for the whole and for **each** name or pattern, before anything is written if the archive has an index | for |
| 6. Surfaces | two lists of strings and a flag; macOS keeps `whose` beside them | for |
| 7. Exclusions | later, as a field `except`, never as `!` | both |

## Decision

### 1. The types

```rust
// diogenes-archive-model/src/predicate.rs (serde + std, as 0009 has it)

/// Entries by rule: an entry is taken if any item or any pattern takes it.
/// At least one of the two lists has something in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "…", into = "…")]                 // through `new`, so that a worker is never handed an unchecked one
pub struct EntryPredicate { items: Vec<EntryPlace>, patterns: Vec<EntryPattern>, case: EntryNameCase }
impl EntryPredicate {
    pub fn new(items: Vec<EntryPlace>, patterns: Vec<EntryPattern>, case: EntryNameCase) -> Result<Self, EntryPredicateEmpty>;
    // and a getter for each
}

/// A thing in the archive, named. If it is a folder: with everything in it.
/// No character is special but `/`, which separates.
pub struct EntryPlace(/* the text as given */);
impl EntryPlace   { pub fn parse(text: &str) -> Result<Self, EntryPlaceEmpty>; pub fn as_str(&self) -> &str; }

/// Files, described. Never a folder.
pub struct EntryPattern(/* the text as given */);
impl EntryPattern { pub fn parse(text: &str) -> Result<Self, EntryPatternError>; pub fn as_str(&self) -> &str; }

pub enum EntryNameCase { Exact /* Default */, Ignored }

pub struct EntryPatternError { pub pattern: String, /* in characters, from 0 */ pub at: usize, pub problem: EntryPatternProblem }
pub enum EntryPatternProblem { Empty, NoWildcard, EndsInSlash, StarsInsideName, Backslash, Bracket, Brace, LeadingExclamation }

/// The parts of a path that say something: not "" and not ".". `..` is a name like any other.
/// The one place that cuts a path; the store's `components` (`collection/listing.rs`) becomes this.
pub fn entry_path_components(path: &str) -> impl Iterator<Item = &str>;

// diogenes-job-proto
JobError::NothingMatched { archive: JobWirePath, unmatched: Vec<EntryRuleUnmatched> }
pub struct EntryRuleUnmatched { pub rule: EntryRule, /* a pattern that fits folders and no file */ pub fits_only_folders: bool }
pub enum EntryRule { Item(EntryPlace), Pattern(EntryPattern) }

// diogenes-store: plain strings, since a realiser is handed no archive-model type (0012)
JobWorkEntries::Matching { items: Vec<String>, patterns: Vec<String>, ignoring_case: bool }
```

`EntryPlace` and `EntryPattern` are strings on the wire and are parsed again when read. All types derive as the first does; the errors implement `Error`.
`EntryGlob`, the strawman's `literal` and the bare `globs: Vec<String>` do not exist.

### 2. What an item takes

An item and an entry's `EntryPath::decoded` are cut by `entry_path_components`. The entry is taken if the item's components are the first of its own, or all of them.

- So `docs`, `docs/`, `./docs` and `/docs` are one place, the one the browser shows, whether or not the archive has an entry for the folder.
- `*`, `[`, `\` and all others are letters. `file[1].txt` is that file.
- An item with no component left (`""`, `/`, `.`) is refused. An unset variable must not mean "everything".
- If several entries have that place, all are taken. Telling them apart is what `Refs` is for.

### 3. What a pattern takes

It is cut in the same way, and **all** components have to match. It takes any entry whose `kind_of` is not `Directory`: links too. Special files are taken and then left out, as in any extraction.

| In a pattern | Means |
|---|---|
| `*` | any number of characters within one component |
| `?` | one character within a component: one Unicode scalar value, after NFC |
| `**`, alone between slashes | zero or more folders; at the end, `docs/**` is `docs/**/*`: every file below `docs`, at any depth |
| any other character | itself. A leading dot is nothing special |

Refused when parsed, with these messages (the text and the place in it go in front of each):

| Problem | Example | Message |
|---|---|---|
| `Empty` | `""`, `/` | "This pattern is empty." |
| `NoWildcard` | `docs`, `readme.txt` | "There is no * or ? in this. To name one file or folder, give it as an item." |
| `EndsInSlash` | `docs*/` | "A pattern describes files, not folders. For the files below these folders write “docs*/**”." |
| `StarsInsideName` | `**.txt` | "** has to stand alone between slashes. For every depth write “**/*.txt”." |
| `Backslash` | `docs\*.txt` | "Folders are separated by / here, also on Windows. A name with a \ in it can be given as an item." |
| `Bracket`, `Brace` | `[ab].c`, `{x,y}*` | "[ and ] have no meaning in a pattern. Give several patterns, or name the file as an item." (likewise for `{` and `}`) |
| `LeadingExclamation` | `!*.o` | "A pattern cannot leave files out. A name that begins with ! can be given as an item." |

The matcher tries only the last star of each kind again, so its time is bounded by the product of the lengths. Today's test for that stays, over both levels.

### 4. How names are compared

1. Both sides in **NFC**, each component by itself, after parsing. In the engine, which has `unicode-normalization` already. A name that is ASCII, or that `is_nfc_quick` says is NFC, is not copied.
2. `Exact` compares that. `Ignored` also maps each character to one other: `case_folded` of `same_name.rs` if that gives one character, else its small letter if that is one, else itself. **Not** `capital_one_for_one`: that is Windows'
   table, in which `ς` is not `Σ`, so that `λογος.*` misses `ΛΟΓΟΣ.md`. `ß` and `SS` stay different.
3. Neither ever follows the platform, the destination or the locale. What an entry is *called* when extracted is not touched.

### 5. When something matches nothing

- **The job fails with `NothingMatched`, naming every item and pattern that took no entry**, also if others took some. There is no partial success and no diagnostic for it. `Completed`, `all_done()` and the account of `0033` do not change.
- With an index (every zip): checked in `gather`, so before `places.begin`. Nothing is staged, and no destination folder is made. It is checked *after* `is_as_listed`: that the archive was replaced is the better reason if both are true.
- Read in order: checked at the end, where `Refs` are. What was committed by then stays, as with any job that fails half way.
- "Took" means that the rule fits, whatever becomes of the entry. A rule also counts as used if it fitted an entry that was locked (`ExtractionSelection::wants`) or is left out afterwards.
- It holds for each job that takes an `EntrySelection`, also one that writes nothing.

Words, in `failure.rs`, with the archive as `to`: "Nothing in the archive matches “{text}”." / "Nothing in the archive matches “{first}”, nor {count} others." Every text is in the error. The remedy is the first of these that applies:

| If | Remedy |
|---|---|
| `fits_only_folders` | "Only folders match. For what is in them, add /** at the end." |
| an item with a `*` or `?` | "An item is one name, letter by letter. To describe files, give it as a pattern." |
| an item with a `\` | "Folders are separated by / in an archive." |
| otherwise | "Look at how the names are written, small and capital letters too." |

### 6. How a caller says it

`ParamType::Entries` has one more value, `Matching`. The definition gains nothing, and each idiom crate derives the form from the type:

- **items**: a list of text. **matching**: a list of text (the patterns). **ignoring case**: yes or no, no by default.
- None given: everything, as today. A list that is given and *empty* is refused: a computed list that came out empty must not mean "everything".
- Together with a selection, or with entries handed over: refused.
- A bad text is an `OperationRefusal` of the reason `BadArgument`, with the message of section 3. The archiver parses in `update`, before a job starts.
- `OperationArguments::entries` refuses `Matching`, as it does `All`. `amounts_to` answers the default: nobody has looked yet.

| Surface | Form (meanings are fixed here; signatures are the interface ruling's) |
|---|---|
| D-Bus, GNOME and KDE | `items` `as`, `matching` `as`, `ignore-case` `b`, in the verb's options. An unknown key is an error that names it |
| COM | optional arguments `Items`, `Matching`, `IgnoreCase`; the lists as arrays of strings |
| AppleScript | `matching {"docs/**/*.txt"}` on the verb. An item is an entry's own specifier (`entry "docs" of document 1`), or `every entry whose …`; both arrive as entries, so as `Refs` |
| Command line | repeatable options for item and pattern, and a flag. The spelling is G6's. Its help says to quote a pattern |

A caller who needs more than this lists the entries, chooses in its own language, and hands them back.

### 7. The motion's table, as ruled

| Text | As an item | As a pattern |
|---|---|---|
| `*.txt` | fails, unless a file is called that | `readme.txt`, `.hidden.txt` |
| `**/*.txt` | – | those, `docs/a.txt`, `docs/sub/c.txt` |
| `**.txt` | – | refused |
| `**/readme.txt` | – | `readme.txt` |
| `docs/**/*.txt` | – | `docs/a.txt`, `docs/sub/c.txt` |
| `docs/*` | – | `docs/a.txt`, `docs/b.md`; **not** `docs/sub/c.txt` |
| `docs/**` | – | the three files |
| `docs`, `docs/` | the folder, with all in it | refused |
| `a*b` | `a*b` alone | `a*b` and `axb` |
| `a\*b`, `[ab].c`, `{x,y}` | that very name, else fails | refused |
| `café`, composed | the entry | refused (no wildcard); `caf?` takes it |
| `./readme.txt`, `/readme.txt` | `readme.txt` | refused (no wildcard) |
| an empty text | refused | refused |

### 8. Who builds it

One small package, before **M4.B**: sections 1 to 5, `JobWorkEntries::Matching`, and the archiver's parsing. M4.C to F, M8.Win-g and M8.Mac-e do section 6. Its tests:

- section 7 as whole jobs; `file[1].txt` beside `file1.txt`; an implied folder;
- one pattern of two unmatched: `NothingMatched`, and the destination folder does not exist;
- the same on the toy format that is read in order;
- the archive replaced since it was listed: `ArchiveChangedSinceListed`;
- a predicate with an unparsable pattern does not deserialise;
- the wire sample `docs/**/*.txt`, which keeps its text;
- `tools/fuzz`: `parse` and the matcher.

Items are looked up by hash, one probe for each ancestor of an entry, and not one after another: a script may pass ten thousand of them.

## Why

**One string cannot say both "this" and "such as this".** Every trap in the motion comes from there. `file[1].txt` means a name to one caller and a set to another. `docs` has to bring its contents and `docs/*` must not, and any one rule for both is wrong for one of them.
CLAUDE.md asks not to collapse channels that carry meaning, and PowerShell, which did, had to add `-LiteralPath` afterwards.

**Why a pattern without a wildcard is refused.** The likeliest bug is a program that puts a *name* where a pattern goes. If plain names worked there, it would pass every test and fail on the first `file[1].txt`. Refused, it fails on the first name of all.
That is what makes two lists safe, and not merely available. `literal` could not do it: it is a Rust function, and those who write patterns are scripts.

**Why no brackets.** The opposing brief's case is decisive: with character sets, `file[1].txt` extracts `file1.txt` and says that all went well. Without an escape they buy little (`[ab]` is two patterns), and brackets are ordinary in names. As errors they keep both doors
open. For the same reason braces, `\` and `!` are errors: each has a meaning elsewhere that somebody will expect.

**Why a language, and not typed tests.** `BeginsWith`, `EndsWith` and `Contains` over a place and a reach is honest and free of traps, but it is a query language too, spelt four ways, and it cannot say `IMG_0*.raw` or `*.app/**`. With brackets, escapes and folders gone,
what is left of the glob is three signs that everybody reads the same way, and one string on each surface. The opposing brief asked for `*` and `?` as the smaller harm, if there had to be a glob; `**` as a whole component is added because "at any depth" is the motion's first
example, and because gitignore and `globset` agree on it exactly.

**Why one unmatched pattern fails everything.** Three reasons.

- Nothing has been done yet, so failing costs the caller one more call, and the error names what to leave out.
- The alternative is a success with a remark. It needs a new field in `Completed`, in `all_done()`, and words on four platforms, to say what an error says already.
- It can be relaxed by an option. Silence, or half of it, could never be taken back.

`0029` item 5 ("answer it for that item and go on") does not stand against this. It is about things that are each answered, and the same ruling says that a selection of entries never is. A pattern that finds nothing is a mistake in the call that can only be seen from inside the archive.

**Why nothing follows the platform.** What is matched is a name in the archive, whose bytes are the same everywhere. A script that is carried from one machine to another has to take the same entries.

## What was checked

2026-12-26.

**In the tree.** `gather` calls `intake.finish()` before `places.begin` for an archive with an index, as the proposing brief says; for one that is read in order `finish` comes at the end. But `gather` calls it *before* `is_as_listed`, hence the order in section 5.
`components` in `listing.rs` drops `""` and `"."` and keeps `..`. `resolve` documents that a selected folder stands for everything in it. `kind_of` knows a folder by its slash if the backend does not say. `0012` bars archive-model types from realisers. `capital_one_for_one` says of itself that `ς` is a letter of its own.

**By experiment** (Python 3, Unicode 15.1; UnZip on this machine):

- The rules of sections 2 to 4, run over the motion's archive and nine more names (an implied folder, `file[1].txt` beside `file1.txt`, `App.app/`, `app/[id]/page.tsx`, `ΛΟΓΟΣ.md` and others). Section 7 is that output. 200 stars against 5000 characters ended at once.
  It was a sketch in another language: the Rust matcher is not written, and its speed not measured. The proposing brief's 1.4 s for two patterns over a million names was not run again.
- No character turns into one of `* ? [ ] { } ! - / \ , .` by NFC, and none of these composes with a combining mark. Confirmed as the proposing brief has it, so normalising cannot make or break syntax. (NFKC would: 75 characters.)
- The folding of section 4 gives the same as Unicode's for every character whose folding is one character, but for 172 Cherokee letters, where the small letter stands for the pair instead of the capital.
- `unzip t.zip 'file[1].txt'` extracted `file1.txt` and exited 0; `unzip t.zip readme.txt '*.nope'` extracted the one, warned, and exited 11. Both as the opposing brief says.
- `q` with a tilde is two characters in NFC, as the opposing brief says. `?` does not take it. Accepted, and written down in section 3.

**Read:**

- gitignore: `/**/` "matches zero or more directories", trailing `/**` "matches everything inside", other runs are "regular asterisks" (<https://git-scm.com/docs/gitignore>).
- `globset`: `foo/**` does not match `foo`; the backslash escape is on by default only on Unix (<https://docs.rs/globset/latest/globset/>). `InvalidRecursive` is deprecated and no longer produced (<https://docs.rs/globset/latest/globset/enum.ErrorKind.html>).
- PowerShell's page does use `file[1].txt` as its example, with `-LiteralPath` as one of three ways round (<https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_wildcards>).
- Next.js names folders `[slug]` (<https://nextjs.org/docs/app/api-reference/file-conventions/dynamic-routes>).
- `unzip`: exit status 11, `-W`, `[[]` (<https://linux.die.net/man/1/unzip>).

**Misstated by the advocates.** The proposing brief wants `Ignored` done by `capital_one_for_one`, as if that were neutral: it is Windows' table, which the same brief says must not be followed. The opposing brief says that the proposition needs an amendment to `0029`
and `0033`: true of the strawman, not of the proposing brief, which fails the job.

**Not verified.** Apple's list of comparison operators: the page gave no text here. Spike S2 ran `ends with` on a real Mac, which is all that this ruling needs. AppleScript's grammar for `matching` was not compiled.

## What the losing side got right

Neither lost outright. First what the *opposing* brief had for typed rules, which were not taken:

- Rules can grow into a pattern, and a pattern cannot shrink into rules. This is the best argument against this ruling. The refusals of section 3 blunt it and do not remove it: `*`, `?` and `**` are now for good.
- A pattern on a command line has to be quoted, or the shell expands it against the current folder. `--ending .txt` would not.
- A pattern in a string is nobody's idiom. On macOS the platform's own way is `whose`, and stays the first one there.
- A backup that lacks one of two folders may be worth more than none. Here the caller has to ask again.

From the *proposing* brief:

- A pattern that takes folders with their contents is what Select All does, and is shorter: `*` for everything. Here `*` means the files at the top, and somebody will be surprised by that. If all of the top is folders the job fails and says so; if some of it is, nothing is said.
- Character sets and an escape are in every glob that people know. `IMG_[0-4]*.raw` cannot be said, and neither can a pattern for a name that has both a bracket and a varying part, but with `?` in the bracket's place.

## Consequences for other areas

- **`0007`** amendment 47 is replaced by sections 2 to 4. Whoever builds this appends that to `0007`.
- **M3.A, the Find filter** stays a language of its own, with no special characters: it is typed live, and "nothing" is an ordinary answer there. It has to compare as section 4 does, so that what is found by one is found by the other. The folding function therefore must not be private to the engine.
- **The D-Bus interface ruling** takes section 6's keys, and pages entry listings (`0010`), since enumerating is the way to everything finer.
- **M4.B** describes the parameter with the words of section 6: an item is a name, a pattern describes files.
- **M8.Mac-e:** the filtering verb that spike S2 found "worth offering" is `matching`. Entry specifiers have to resolve to `Refs` without the whole array being rebuilt, as S2 found.
- **G6:** `NothingMatched` deserves an exit status of its own, as `unzip` has 11.
- **M6.A, M6.B:** a format that is read in order hears of an unmatched rule only at its end.

## Deferred / open

1. **"Do what you can."** An option by which an unmatched rule does not fail the job. *Settled by* a script that has to catch `NothingMatched` in a loop and call again. It then needs the opposing brief's field in `Completed`, and `all_done()` has to be false. Until then: catch, leave out what is named, call again.
2. **Exclusions**, as `except: { items, matching }`, a plain set difference. *Settled by* the first real script that enumerates only to leave something out.
3. **Character sets, alternatives, an escape.** *Settled by* two real scripts that cannot be written with several patterns. An escape comes first, or with them, and not after.
4. **Empty folders below a pattern.** `docs/**` does not make them, `docs` as an item does. *Settled by* a complaint; till then it is in the parameter's description.

## Revisit if

- Scripts keep putting names in `matching` *in spite of* the refusal, for instance by adding a `*` to every name.
- A platform's own convention for passing file patterns to an application appears (an App Intents type, a portal), and it is not this.
- An archive that can be read only in order becomes a usual case, and "failed" after most of it was extracted misleads people.
- Matching takes more than about a second for each million entries in the Rust matcher.
- `*` leaving folders out is reported as lost files more than once.

## Amendments

### 2026-12-26: by M3.A

1. **Section 4, where the folding is.** `letter_ignoring_case` in `diogenes-archive-model` is item 2, with `case_folded` beside it, which the engine's `destination_name` uses for its other question. Normal form C stays with whoever compares: the data crates have serde and std only (0012 E2), so the engine and the store each name `unicode-normalization`. A test in the store's filter has
   the cases of item 2 (`λογος` finds `ΛΟΓΟΣ`, `ß` is not `ss`); M4.I uses the same function for its matcher.

### 2026-12-26: by 0047, the second reading of these

2. **"Consequences", the Find filter.** That case does not count there is said by each plan, in the filter's node, and not by the store's default (0047 item 9).
