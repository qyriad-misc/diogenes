# Brief 25, for: a small glob language, strict where it is written, and never silent

**Position.** A selection should take globs of `*`, `?`, `[...]` and a whole-component `**`, parsed where they are written, with everything ambiguous refused instead of taken literally. A glob that matches a folder takes what is in it, as a selected folder already does in the store, and names are compared in one normalisation form on all four platforms. A glob that matches nothing fails the job, because today that slip is reported as `Completed`, and automation that says "done" about nothing is worse than automation that has no globs.

## What I changed in the proposition, and why

| Point | Strawman | Here | Why |
|---|---|---|---|
| 1 | `\` is not mentioned as a mistake | a bare `\` is **refused**; `[\]` is one | `docs\*.txt` (a Windows habit) and `a\*b` (a Unix habit) are the two likeliest slips. Taken literally, both match nothing or the wrong thing |
| 1 | ranges of anything | ranges only within `a-z`, `A-Z`, `0-9` | what lies between `a` and `é` is a fact about code points that nobody means |
| 1 | `literal` returns an escaped glob | exact names travel as **names** | no escaping, so nothing to forget. It also covers a hostile name such as `/x`, which no glob here can spell |
| 2 | `**` is zero or more folders | the same, but a trailing `**` needs at least one component | `docs/**` means "what is in `docs`". gitignore and `globset` say so too |
| 5 | one unmatched glob of several is a diagnostic | **any** unmatched glob or name is the error | 0033 item 2 sends every `JobDiagnostic` to the log and none to a person, and `StoreJobEnding::Completed` has no field for one. The strawman's remark would be silence again |
| 6 | `{a,b}` is an error | an error only if a comma stands between the braces | `{0A1B}.dat` is an ordinary name on Windows |
| new | – | empty globs, a leading `/`, and `.`, `..` or empty components are refused | today they match nothing and "succeed" |

## The design

```rust
// diogenes-archive-model (stays serde + std, 0009)
pub struct EntryPredicate {
    pub names: Vec<String>,        // exact `EntryPath::decoded`; no character is special
    pub globs: Vec<EntryGlob>,
    pub case:  EntryGlobCase,      // Exact (default) | Ignored
}
/// Holds the text as written. Deserialising parses it again, so no unparsed glob reaches a worker.
pub struct EntryGlob(/* private */);
impl EntryGlob { pub fn parse(text: &str) -> Result<Self, EntryGlobError>; }

pub struct EntryGlobError { pub glob: String, pub at: usize, pub problem: EntryGlobProblem }
pub enum EntryGlobProblem {
    Empty, StartsAtRoot, DotComponent, EmptyComponent,
    Backslash,            // "write / between folders; a \ in a name is written [\]"
    StarsInsideName,      // "** stands alone between slashes: write **/*.txt"
    Braces,               // "give {a,b} as two globs; a { in a name is written [{]"
    UnclosedBracket, BadRange,
}

// diogenes-job-proto
JobError::NothingMatched { archive: JobWirePath, unmatched: Vec<String> }

// diogenes-store: plain strings, since a realiser is handed no archive-model type
JobWorkEntries::Matching { names: Vec<String>, globs: Vec<String>, ignoring_case: bool }
```

**One matching rule:** *a glob takes an entry if it matches the entry's path or the path of a folder the entry lies in.* This works whether or not the archive has an entry for that folder; many zips have none.

**Where each step happens.** The archiver parses in `update`, so a bad glob is an `OperationRefusal` and no job starts. The worker matches, as 0007 D5 fixed. It normalises there too, in the engine, which already depends on `unicode-normalization`. Unmatched globs are checked in `ExtractionSelection::finish`, next to the existing check that every `Refs` entry was seen. For an archive with an index, which every zip is, `gather` calls that **before** `places.begin`, so nothing has been staged or written.

### Run as an experiment

I wrote a throwaway matcher and ran it over the motion's archive, plus `implied/z.o` (whose folder has no entry) and `{0A1B}.dat`. It normalised the whole glob text before parsing; the design normalises after parsing. It did not implement `names`, `Ignored` or the narrowed ranges.

| Glob | Today (from the motion) | Here |
|---|---|---|
| `**.txt` | any depth | refused, and told to write `**/*.txt` |
| `**/readme.txt` | nothing, "success" | `readme.txt` |
| `docs/**/*.txt` | misses `docs/a.txt` | `docs/a.txt`, `docs/sub/c.txt` |
| `docs`, `docs/` | an empty folder; nothing | the folder and all three files in it |
| `a[*]b` | nothing | `a*b` alone |
| `a\*b`, `docs\*.txt`, `{x,y}`, `/readme.txt`, `./readme.txt`, empty | nothing, "success" | refused |
| `café` composed, against a decomposed name | nothing | the entry |
| `implied` | nothing (no such entry) | `implied/z.o` |

Patterns built to be slow stayed cheap: 200 stars against 5,000 characters took 0.14 ms, and 200 `**/` against 2,000 folders took 2.6 ms. Two globs over a million names took 1.4 s on one thread, with no fast path for ASCII. That is a real cost, and it is paid in the worker.

## Two worked examples

### 1. "Extract every text file below `docs`"

The glob is `docs/**/*.txt` everywhere. Only the way it is handed over is the platform's own. The signatures below are sketches; the D-Bus interface is not ruled yet.

| Platform | The call | What happens |
|---|---|---|
| macOS | `extract document 1 to dest matching {"docs/**/*.txt"}` | A verb with a parameter. `every entry whose …` still works for scripts that want objects |
| Windows | `$doc.Extract($dest, @('docs/**/*.txt'))` over `IDispatch` | If the author writes `docs\**\*.txt`, the call fails at once with a sentence that says to use `/` |
| KDE | a D-Bus method with `matching` as `as` | the job runs in the worker; the reply is deferred |
| GNOME | the same parameter, served on the endpoint's thread | the same |

All four take `docs/a.txt` and `docs/sub/c.txt`. Today all four would lose `docs/a.txt` and be told `done`.

**Does macOS need it?** `whose` is the better idiom for *asking about* entries, and I would keep it. But spike S2 measured it: over 100,000 entries a `whose` takes 1.1 to 1.7 s with the main thread busy throughout, the same filter as a verb of ours about 0.1 s, "so a filtering verb is worth offering" (`docs/research/macos-spikes.md`). The two are complementary.

### 2. "Extract `café` from a zip made on another machine"

`docs/research/macos.md` records (medium confidence, not verified there) that older Mac tools wrote decomposed names into zips where other platforms expect composed ones. A script types `café` composed.

- **Today**, on every platform: no match, `Completed`, an empty destination folder.
- **Here**, on every platform: glob and name are both compared in NFC, and the entry is taken. Its *stored* name is untouched; only the comparison is normalised.

Following the platform would be wrong. APFS ignores normalisation, while Windows treats names as opaque WCHARs (`docs/research/destination-names.md`), so one script would select different entries on two machines from identical bytes. What is matched is a name *in the archive*, and the archive does not change with the machine. NFC rather than NFD keeps `?` meaning one visible character here: `caf?` matches. I checked every code point (Unicode 15.1): NFC never turns another character into `* ? [ ] { } ! - / \ ,`, and none of those composes with a combining mark, so normalising cannot create or destroy syntax.

If the script asks for `cafe`, the job ends as `NothingMatched { unmatched: ["cafe"] }`, `failed` by 0029's words, with the text that was wrong.

## Why this, from principle

**Refuse now, accept later.** The motion says it: what automation accepts it can never take back. Every refusal above can be relaxed without changing what a working script does. The reverse is not so: if `{x,y}` is a name today, giving braces a meaning tomorrow silently changes a script.

**A folder means its contents, because it already does here.** `DerivationWorkers::resolve` documents that "a selected folder stands for everything in it that is in the snapshot". A person who selects `docs` and extracts gets its files. A script that says `docs` gets an empty folder. That is one app giving two answers to one question.

**The rules are ones people can look up.**
- gitignore: `/**/` "matches zero or more directories", and a trailing `/**` "matches everything inside" (<https://git-scm.com/docs/gitignore>).
- `globset`, Rust's common matcher, documents `[*]` as an escape, `foo/**` as not matching `foo`, and `**` elsewhere as illegal (<https://docs.rs/globset/latest/globset/>). In fairness: its `InvalidRecursive` error is now marked deprecated because git accepts such patterns and treats them as ordinary stars (<https://docs.rs/globset/latest/globset/enum.ErrorKind.html>). I still refuse them. `docs/**.txt` reaches any depth for `unzip -W`, whose `**` crosses `/`, and only files directly in `docs` for git, where such stars are "regular asterisks". A spelling with two established meanings is what an error is for.
- `unzip` has a separate exit status, 11, for "no matching files were found" (<https://linux.die.net/man/1/unzip>).

**Names and patterns are different channels.** PowerShell offers `-LiteralPath` beside `-Path`; its value "is used exactly as it's typed" (<https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.management/copy-item>). Archive names are hostile and may hold any character. A caller passing on a name it was given should not have to know there is a language.

## Costs

1. **`docs/*` cannot mean "only the files directly in `docs`".** If `sub` matches `*`, its contents come too, and `*` alone is everything. This is what Select All followed by Extract does. A caller who wants direct files alone must name them. I think consistency is worth more, but this is the design's largest loss of expressiveness.
2. **Strictness hurts loops.** A script passing `*.txt` and `*.md` over a hundred archives fails on each that lacks one of them. It must catch the error, which names the glob, or make two calls. An "either will do" flag can be added later; a script that relied on silence cannot be rescued later.
3. **An archive that can only be read from start to end** learns what was unmatched at its end, when files may already have their places. The job still says `failed`, but it is not "nothing happened". No zip is affected; formats read only in order would be.
4. **Case can still lose entries quietly.** `*.txt` takes `readme.txt` and leaves `LOUD.TXT`, and nothing is unmatched, so nothing is said. `Ignored` is one word away.
5. **A matcher and parser of our own** to maintain and fuzz: about 60 dense lines in the experiment, without messages, against about 45 today.

## Objections

**"Use prefixes, suffixes and names, and invent no language."** This is the best alternative. But "every `.txt` below `docs`" is a prefix *and* a suffix, so the list needs a conjunction. "Numbered scans, `IMG_0*.raw`" needs a middle. The structure ends up as a query language that no one has seen before, spelt out four times in D-Bus, COM, sdef and Shortcuts types. A glob is one string on each.

**"Use `globset`."** It brings alternation, and a backslash escape that by its own documentation is on by default only on Unix, so its default differs by platform. Most of what I propose is refusal and messages, which would be ours anyway. Whoever builds this may use it underneath, provided the grammar and errors stay as ruled.

**"Case should follow the platform."** Then a script tested on one platform takes different entries on another, from the same archive. An archive can hold `Makefile` and `makefile`; `Exact` is the only default that can tell them apart. `Ignored` should map one character to one, as the engine's `capital_one_for_one` does, so that `?` stays one character.

**"A leading dot should be special, as in the shell."** POSIX does require an explicit period there (<https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html>, 2.14.3). But that protects a directory listing from clutter. Here it would drop `.gitignore` from an extraction with no word said, and a dot hides nothing on Windows.

**"The Find filter is a second language."** It should stay one. A filter is typed live, half-finished at every keystroke, and "nothing matches" is an ordinary sight there. A glob is written once and run unattended. They should share the normalisation, so that a name found by one is found by the other, and not the syntax.

## Answers to the seven points

1. A language: `*`, `?`, `[...]` with `!` and ASCII ranges, and `**` as a whole component. Everything ambiguous is refused at parse.
2. The bracket escapes. A bare `\` is refused with an explanation. Exact names go in `names`.
3. Zero or more folders; `docs/**/*.txt` takes `docs/a.txt`.
4. NFC everywhere; case exact by default, ignored on request; neither follows the platform.
5. A failure, for the whole predicate and for each glob or name in it, before anything is written wherever the archive has an index.
6. As two lists of strings and a flag on the operation, on every surface. macOS keeps `whose` besides.
7. Exclusions later, as a field of their own (`except`), never as a leading `!`: `!readme.txt` is a legitimate name and stays one.

**No conflict with a ruling is forced.** 0007 amendment 47 is replaced, as 0032 "Referred" 5 invites. 0033 is why item 5 is stricter than the strawman.
