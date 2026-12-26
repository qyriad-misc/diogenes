# Brief against motion 25: a selection by rule should be data, not a pattern language

**Position.** The proposition repairs amendment 47's language, but it should not be a language: its brackets give a second meaning to characters that ordinary file names contain, its rule 3 undoes its rule 1, and its remark about an unmatched glob goes where `0033` says nobody looks.
I propose that `EntryPredicate` be a short list of **typed rules**, "this item" and "files in this folder whose name begins with, ends with, contains or is this text", in which no character of any name is special and so nothing is ever escaped.
Whatever is finer than that is asked by enumerating the entries and handing them back as `Refs`, which `0007` D5 already calls the exact way, and a glob can still be added later as one more test if scripts turn out to need it.

## What the proposition gets right

- A predicate that matches nothing must not end as `Completed`. I adopt that.
- What is wrong must be refused before a job starts. Adopted, and stronger here: most of it cannot be written.
- `docs` and `docs/` are the same, and a folder means what is in it. Adopted, for an item that is *named*.
- Composed and decomposed `é` must be equal, and case must not follow the platform. Adopted.
- Its `**` is gitignore's, and `docs/**/*.txt` then takes `docs/a.txt`. If there must be a glob, that is the right `**`.

## The alternative

```rust
// diogenes-archive-model/src/identity.rs; EntrySelection::Predicate stays
/// An entry is taken if any rule takes it. Never empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryPredicate { rules: Vec<EntryRule>, case: EntryNameCase }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryRule {
    /// The thing at this place. If it is a folder, with everything in it.
    Item(EntryPlace),
    /// Files, by their own name. Never a folder, so what is taken is exactly what passed the test.
    Files { within: EntryPlace, reach: EntryReach, name: EntryNameTest },
}
pub enum EntryReach    { DirectlyIn, AnywhereBelow }
pub enum EntryNameTest { Any, Is(String), BeginsWith(String), EndsWith(String), Contains(String) }
pub enum EntryNameCase { Exact, Ignored }          // stated by the caller; default Exact; never the platform's

/// Where something is, as the browser shows it: the components of `EntryPath::decoded`,
/// without "" and ".". Only '/' separates. No other character means anything.
pub struct EntryPlace(Vec<String>);
impl EntryPlace {
    pub const fn top() -> Self;
    /// `Err` if nothing is left of it. An unset variable must not mean "everything".
    pub fn parse(text: &str) -> Result<Self, EntryPlaceError>;
}
```

(The enums derive as the first two do.) A `Files` rule takes anything that is not a folder, links included.

1. **Matching.** Components are cut as the store already cuts them for the tree (`components` in `collection/listing.rs`: "not `""` and not `"."`"), by one shared function. So a script's place is the place a person sees, whether or not the archive has an entry for the folder itself. Both sides are compared in NFC. `Ignored` uses Unicode's default case folding everywhere.
2. **`\` is a letter**, as it is in `decoded`. A name with one is flagged as a hazard already (`EntryPathHazard::Backslash`).
3. **Nothing matched** is `JobError::NothingSelected { predicate }`. No destination folder is made.
4. **One rule of several matched nothing.** The rest is done, as `0029` item 5 has it for items, and the end says so as *data*:

   ```rust
   StoreJobEnding::Completed { entries_left_out: u64, account: JobAccountCounts,
                               rules_without_a_match: Vec<u32> }   // places in the caller's list
   ```

   `all_done()` is false if it is not empty, and `shortfall()` names the rule. This amends `0029` and `0033` by a field; I say so openly, because the proposition needs the same amendment and does not mention it.
5. **Exclusions: not now.** Later it is one field, `except: Vec<EntryRule>`, a plain set difference. There is no order of lines to define, as gitignore's `!` needs.

### How each surface says it

| Surface | Form |
|---|---|
| AppleScript | `extract (entries of document 1 whose name ends with ".txt")`. Objects come back, so this is `Refs`. No predicate is needed |
| Shortcuts, if ever | Apple's own `HasPrefixComparator` and `HasSuffixComparator` over an entity's property |
| D-Bus, GNOME and KDE | `aa{sv}`: `[{'within': <'docs'>, 'reach': <'below'>, 'name-ends-with': <'.txt'>}]` or `[{'item': <'docs'>}]`. An unknown key is an error that names it |
| COM | an object: `sel.AddItem("docs")`, `sel.AddFiles("docs", reachBelow, nameEndsWith, ".txt")` |
| Command line | one option for each test, e.g. `--item docs`, `--ending .txt --within docs`. The spelling is G6's |

This is VISION's own method: the definition states the intent, each platform its idiom. A pattern in a string is a fifth idiom that belongs to none of the four.

**The vocabulary is not my invention.** Cocoa Scripting's comparison operators for text are equal, begins with, ends with and contains, besides the ordering ones (<https://developer.apple.com/documentation/foundation/nsspecifiertest/testcomparisonoperation>). App Intents has prefix and suffix comparators (<https://developer.apple.com/documentation/appintents/hasprefixcomparator>, <https://developer.apple.com/documentation/appintents/hassuffixcomparator>). Spike S2 ran exactly such a question on a real Mac (`docs/research/macos-spikes.md`): so macOS does not need a glob. S2 also found that a `whose` over 100,000 entries keeps the main thread busy for 1.1 to 1.7 s, while a filtering verb took about 0.1 s and "is worth offering". That verb would take these same rules, not a second language.

## Where the proposition goes wrong

I wrote both matchers in a scratch program, the proposition's from its six rules as they stand, and ran them over one list of names. The outputs below are from that run. (It did not test normalisation or case.)

### 1. Windows: `file[1].txt` extracts the wrong file and reports success

An archive holds `file1.txt` and `file[1].txt`. Names like the second are common enough that Microsoft's own page on wildcards uses `file[1].txt`, `file[2].txt` and `file[3].txt` as its example of files that cannot be got by name, and lists three ways round it, one of them a separate `-LiteralPath` (<https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_wildcards>).

A PowerShell script passes the name it wants over COM:

| | Takes |
|---|---|
| proposition, `file[1].txt` | **`file1.txt`** |
| `Item("file[1].txt")` | `file[1].txt` |

The job is `Completed`. Rule 5 does not help, because something *did* match. Info-ZIP does the same today: `unzip t.zip 'file[1].txt'` extracted `file1.txt` and exited 0 (UnZip 6.00, run). That is prior art for the bug, not for the design.

It is no oddity of one name. Next.js spells a route's parameter as a folder in square brackets, `app/blog/[slug]/page.js` (<https://nextjs.org/docs/app/api-reference/file-conventions/dynamic-routes>). Asked for `app/[id]/page.tsx`, the proposition took `app/d/page.tsx` and `app/i/page.tsx`, and not the file named.

The motion's remedy is `EntryGlob::literal`. But that is a **Rust** function, and by the motion's own account the app sends only `All` and `Refs`. The callers who will write globs are scripts in PowerShell, Python and shell, and none of them can call it. Each must write its own escaper, for a convention (`[[]`) that is not its own: a PowerShell author will reach for the backtick, a shell author for the backslash, and both are ordinary letters here. So the proposition makes a language whose one safety device is out of reach of all its users. In the alternative there is nothing to forget.

Amendment 47, for all its faults, takes `[` as itself. On this point the proposition is a step back.

### 2. GNOME and KDE: "the files in this folder" cannot be said

Rule 1 says that `*` does not match `/`. Rule 3 says that a glob that matches a folder takes what is in it. Together: `docs/*` matches the folder `docs/sub`, and so takes `docs/sub/c.txt`.

| | Takes, of `docs/a.txt`, `docs/b.md`, `docs/sub/c.txt` |
|---|---|
| proposition, `docs/*` | all three |
| `Files { within: docs, reach: DirectlyIn, name: Any }` | `docs/a.txt`, `docs/b.md` |

Likewise `*` alone takes the whole archive. A GNOME user's D-Bus script that wants the loose files at the top of a backup, and not its 40 GB of folders, asks for `*` and gets everything, as an unqualified success. The care taken over `*` and `**` is lost whenever a pattern's last part can match a folder.

The cause is that one string carries two intents: *this thing* (a folder means its contents) and *things like this* (a test on names). CLAUDE.md asks us not to collapse channels that carry meaning. `Item` and `Files` are those two channels.

Dropping rule 3 does not mend it: then `docs` takes an empty folder, which the motion rightly shows as a trap. A third rule, "only if the last component has no wildcard", would mend it, and would be one more thing that nobody already knows. "The smallest language that people already know" is by now not gitignore (no backslash, no bare name at any depth), not PowerShell (which ignores case and escapes with a backtick) and not `unzip` (whose `*` crosses `/` by default: <https://linux.die.net/man/1/unzip>). It looks like all three, and will be guessed at as each.

### 3. All four: the unmatched glob that nobody hears of

Rule 5 makes "one glob of several that matches nothing" a diagnostic. `0033` has ruled what a diagnostic is: "no diagnostic is ever put into words"; every `JobDiagnostic` goes to the log. And `0029`'s `all_done()` reads what a job left out, which an unmatched glob does not change. So a nightly script on Plasma that asks for `["db/*.sql", "conf/*.yml"]`, after somebody renamed `conf`, hears `done` every night, and its backup has no configuration in it. That is the very fault the motion opens with, kept for the case of two globs.

Info-ZIP does better: with `readme.txt` present and `*.nope` not, it extracted the one, said "filename not matched" and exited **11** (run). The field in item 4 above is that answer, typed.

## What automation can never take back

The motion's best argument is that what is refused today can be accepted tomorrow. It favours typed rules more than it favours its author:

- **From rules to a glob is an addition.** If scripts are seen to need `report-202?-*.csv`, `EntryNameTest::Like(EntryGlob)` is one variant and one D-Bus key. Existing scripts do not change, because their brackets were never anything but brackets. The place stays outside it, so even then `**` need not exist.
- **From a glob to rules is not.** Every string sent has a meaning for good, including the meanings nobody intended, such as `[1]`.

It is also less to define. There are no questions of unclosed brackets, of `[]a]`, of ranges in what order of letters, or of whether `?` is one code point of a decomposed letter. (NFC does not settle the last: `q` with a tilde is two code points in it. Run.)

A person's Find filter (M3.A) can then share the test. `FilterSpec` is a `text` whose matching is not ruled yet; plain narrowing is `Contains` with `Ignored`. With a glob underneath, either typing `[draft]` in Find means something surprising, or the two disagree.

## What this costs

- **Patterns in the middle of a name** (`IMG_*_final.jpg`, `docs/*/index.html`) cannot be said by rule. The caller enumerates, filters in its own language, which has regular expressions, and sends the entries. D-Bus listings are paged for that (`0010` D3.4). It means opening the document and more round trips. For a one-line shell call it is a real loss, and it is the reason the additive path is kept open.
- **A folder by its ending** (`*.app` with all that is in it) likewise. The proposition can say it.
- **More to type** than `docs/**/*.txt`. On a command line that string must also be quoted, or a POSIX shell may expand it against the *current folder* before we see it. `--ending .txt` needs no quotes.
- **Four shapes on four surfaces** instead of one string. `0001` and M4.C already generate each surface's form, but `ParamType::Entries` needs a form for rules that a string would not need.

## The ruling I ask for

| Motion's question | Answer |
|---|---|
| 1. Language or list | a list of typed rules; no grammar. An unknown key or an empty place is an error before the job |
| 2. Escape | none, because nothing is special. `\` is a letter |
| 3. `**` | does not exist. `AnywhereBelow` includes the folder itself, so `docs/a.txt` is taken |
| 4. Case, normalisation | exact unless the caller says `Ignored`; NFC on both sides; the same on every platform |
| 5. Nothing matched | the whole: a failure, and nothing made. One rule: the rest is done, and the end is not `all_done` |
| 6. Surfaces | `whose` and `Refs` on macOS; a dictionary on D-Bus; an object in COM; options on the command line |
| 7. Exclusions | later, as `except`, a set difference |

If the judge holds that a glob is needed now, I ask for the smaller harm: put it *inside* the typed rule, as a test on one name with `*` and `?` alone, no brackets and no `**`, beside `Item`, which stays literal. Then a name taken from an archive always has a way in that cannot be misread.
