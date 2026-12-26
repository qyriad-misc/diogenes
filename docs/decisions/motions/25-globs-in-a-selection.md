# Motion 25 — What may a glob in a selection say?

(Referred by `0032` "Referred to litigation" row 5, which calls `0007` amendment
47 the invention of a language. Due before roadmap package M4.B, where scripts
begin to be written against it.)

## Question
*A caller says "every `.txt` below `docs`" instead of naming entries. In what
language, matched against what, and what happens if nothing matches?*

`0007` D5 has `EntrySelection::Predicate(EntryPredicate)`, "glob set, evaluated in
the worker", and says no more. Amendment 47 filled the gap: "`?` is one character
and `*` any number of them, neither a `/`; `**` is any number of any characters.
Everything else is itself, letters in their own case, and the whole of
`EntryPath::decoded` has to match, without the `/` that ends a folder's name.
There is no way yet to write a `*` that is meant as one." The matcher is
`glob_matches` in `diogenes-job-engine/src/pipeline/extract/selection.rs`.

Nothing sends one. The app sends `All` or `Refs` (`0007` amendment 51), and an
operation's parameter of the type `Entries` holds a selection or everything
(`JobWorkEntries`), so there is no way yet for a script to hand a glob over.

Run as whole jobs, on an archive with `readme.txt`, `docs/`, `docs/a.txt`,
`docs/b.md`, `docs/sub/c.txt`, `a*b`, `axb`, `a.c`, `x`, `LOUD.TXT`,
`.hidden.txt` and `café` spelt with a combining accent:

| Glob | Takes | Note |
|---|---|---|
| `*.txt` | `readme.txt`, `.hidden.txt` | a leading dot is nothing special; `LOUD.TXT` is not taken |
| `**.txt` | those, `docs/a.txt`, `docs/sub/c.txt` | the way to say "at any depth" |
| `**/readme.txt` | **nothing** | in gitignore it "matches file or directory … anywhere" |
| `docs/**/*.txt` | `docs/sub/c.txt` and **not** `docs/a.txt` | in gitignore `/**/` is "zero or more directories". This very glob is the sample in `archive-model`'s tests |
| `docs` | the folder's entry alone, empty | |
| `docs/` | **nothing** | the entry's `/` is taken off before matching, the glob's is not |
| `docs/**` | all that is in it | |
| `a*b`, `a?b` | `a*b` and `axb` | so a `*` that is meant can be met, and never alone |
| `a\*b`, `[ab].c`, `{x,y}` | nothing | those characters are themselves |
| `café`, composed | nothing | names are compared as stored text, not normalised |
| `./readme.txt`, `/readme.txt`, an empty glob | nothing | |

**And each of those that takes nothing ends as an unqualified success**:
`Completed`, 0 entries, 0 left out, no diagnostic, and the destination folder is
made. By `0029` a script reads `done`. A slip in a pattern cannot be told from
work well done.

Others, from their documentation:

- Info-ZIP's `unzip` has `*`, `?` and `[...]`; its wildcards "normally match ('/')";
  with `-W` they do not, and `**` does, so that `**.c` "matches both "foo.c" and
  "mydir/foo.c"", as here. It is case-sensitive unless `-C`
  (<https://linux.die.net/man/1/unzip>).
- gitignore: "Two consecutive asterisks" mean something only beside slashes
  (<https://git-scm.com/docs/gitignore>).
- PowerShell has `*`, `?`, `[ ]`, a backtick to escape, ignores case, and gives
  cmdlets a separate `-LiteralPath`
  (<https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_wildcards>).

Fixed and not to be reargued: a predicate is evaluated in the worker, against the
archive as it finds it (`0007` D5); a selection by `Refs` is checked entry by
entry and stays the exact way; matching is on the decoded name, which is what
people see; a pattern cannot be made to take exponential time (there is a test).

## Proposition (a strawman, written to be attacked)
**The smallest language that people already know, one way to escape, and silence
is an error.**

```rust
pub struct EntryPredicate { pub globs: Vec<EntryGlob>, pub case: EntryGlobCase }   // Exact | Ignored
/// Parsed where it is written, so that a bad one is refused before a job starts.
pub struct EntryGlob(/* private */);
impl EntryGlob { pub fn parse(text: &str) -> Result<Self, EntryGlobError>; pub fn literal(name: &str) -> Self; }
```

1. `*`, `?`, and `[...]` with ranges and `!`. None matches `/`. A bracket is the
   escape: `[*]` is a star. There is no backslash, which a name may contain.
2. `**` means something only as a whole component, and is zero or more folders.
   Anywhere else it is an error, and the message says what to write.
3. A glob that matches a folder takes what is in it. `docs` and `docs/` are the same.
4. Glob and name are compared in one normalisation form.
5. A predicate that matches nothing ends the job as `JobError::NothingMatched {
   globs }`. One glob of several that matches nothing is a diagnostic.
6. `{a,b}` is an error, not a name: the set of globs says it already.

## What a ruling must decide
1. A language at all, or a list of prefixes, endings and names; and the grammar,
   with what is an error rather than itself.
2. The escape, given that `\` is in names of zips made on Windows and is a
   separator under Windows' naming rules.
3. What `**` means, and whether `docs/**/*.txt` takes `docs/a.txt`.
4. Case, normalisation, and whether either may follow the platform: a script is
   carried from one to another.
5. What matching nothing is: success, a remark, or a failure; for the whole
   predicate and for one of its globs.
6. How a glob reaches the operation from each automation surface, or whether
   some surfaces have their own way of asking and need none.
7. Whether exclusions ("all but `*.o`") are part of it now, later, or never.

## Things the advocates should weigh
- What automation accepts once it can never take back. What it refuses today it
  can accept tomorrow. That favours errors over characters that mean themselves.
- AppleScript has `whose` clauses, and spike S2 of `0006` ran `entries of document 1
  whose name ends with ".raw"` (`docs/research/macos-spikes.md`). Does macOS need a glob at all, and would the others envy it?
- A person's Find filter (M3.A) is a second language over the same names. Should
  they agree?
- Names from an archive are hostile and can hold any of these characters. Whoever
  builds a glob from a name without escaping has a bug that only `literal` prevents.
