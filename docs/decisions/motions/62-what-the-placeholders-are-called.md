# Motion 62 — What are `{archive}` and its relatives called in a framework?

Due before: M8.Mac-a and M8.Win-a (two more realisers that fill them), and before the first catalogue of translations (`0002` Deferred 3), whichever is first

(Raised by the review at the end of M3, `docs/research/m3-rules-and-seams-read.md`, question Q2; the reviewer read and ran nothing. **Ruled once, in passing**: `0051` section 6, see below. Facts read on 2026-12-27.)

## Question
*A rule says "Failed to {act} “{archive}”". In the archiver `{archive}` is filled with "photos.zip", in the gallery with "north shore.csv", which is a cabinet of shells. Is `{archive}` a name, that only authors of rules see, or a meaning, that is wrong?*

It needs lasting shape: the word is in four rule tables, four plans, conformance and `verify`, and whoever copies a table to change a sentence (`0051` section 7) writes it too.

## What the code does today (read)
### All placeholders in the four rule tables (`crates/diogenes-idiom-<p>/src/standard.rs`)

| Placeholder | What it is filled with | In the rules of | Filled in, GNOME (`crates/diogenes-realise-gnome/src`) | Filled in, KDE (`crates/diogenes-realise-kde/src`) |
|---|---|---|---|---|
| **`{archive}`** | the name of what a job works on, of what a refusal is about; on GNOME also of the open document | all: 14, 10, 13, 13 times | `job/words.rs:116`, `job/report.rs:57`, `prompt/job.rs:221`, `refusal.rs:123,134`, `facts.rs:267` | `wording.rs:40`, `prompt/job.rs:162,180`, `job/ending.rs:65` |
| **`{document}`** | **the name of the open document**: "{document} Info", "{document} Properties", "Properties for {document}" | macOS 215, Windows 243; KDE composes it in `resolve/window.rs:646` | – | `facts.rs:290` |
| **`{entry}`** | the one item that a question is about | all | `prompt/job.rs:198` | `prompt/job.rs:179` |
| **`{entries}`** | how many items | all | `prompt/job.rs:210` | `prompt/job.rs:152` |
| `{activity}`, `{act}` (GNOME alone), `{go_on}` | the operation's declared phrases | all | `job/words.rs:115`, `refusal.rs:123` | `prompt/job.rs:161` |
| `{folders}`, `{done}`, `{total}`, `{count}`, `{needed}`, `{free}`, `{size}`, `{modified}`, `{percent}`, `{seconds}` | amounts | some or all | | |
| `{name}`, `{locked}`, `{destination}`, `{folder}`, `{file}` | a file, a folder, or the thing that a password is for | some or all | | |
| `{app}`, `{job}`, `{jobs}`, `{message}`, `{error}` | what they say | some | | |

So **one value has two names already**: on GNOME the line under "Properties" is `{archive}` (252), on the three others it is `{document}`. And three names suppose an archive; the rest fit any app.

A name that nobody fills stays in the text with its braces (`fill`, both realisers), so whoever renames it in one place only shows a person "{archive}". The archiver's own definition has none of the three; the gallery has none either.

### Beside them, in Rust

| Name | What it holds |
|---|---|
| `JobWork::archive`, `StoreJobState::archive` (`crates/diogenes-store/src/application.rs:555`, `job_view.rs:34`) | a **`DocumentLocation`**: "What it works on". `document: Option<DocumentId>` stands beside it, so it cannot simply be called that |
| `about_an_archive` (KDE, `wording.rs:35`) | puts a name before a message |
| `GnomeDragOutPolicy::ExtractAfterDrop`, `ExtractOnFirstRequest`, `GnomeCopyOutPolicy::ExtractOnPaste` (`crates/diogenes-plan/src/gnome.rs:899-912`) | when what is dragged or copied out begins to be made |
| `DiogenesMacosArchiveWindowController` (idiom-macos, 1825) | an Objective-C class, in the plan |
| statements of rules: "its archive was not read to its end", "makes folders … that its archive does not list" | what `--explain` prints, for any app |

### What renaming touches
`{archive}` alone is 414 times in 54 files outside `docs/`: the four `standard.rs` and `conformance.rs`, their tests and baked toy plans, the documentation of the four plan types, the checked-in `plans/`, both realisers, and in `xtask/src/verify/` seven files. All of it in this repository. No setting, no wire format, no D-Bus name and no file of the user's has the word.

## What has been ruled
- **`0051` section 6: "The placeholders keep their names. Only authors of rules see `{archive}`."** This motion asks for that to be looked at again. The same section takes "archive" out of every *word* that a rule says, and its test leaves out what is in braces on purpose.
- **`0052`**: the generic end of a job names no archive; "`ARCHITECTURE.md` calls the store what it is: the library's, for an app whose collection is the listing of an archive." Splitting the store waits for a second app that ships (Deferred 1 and 2).
- **`0057`** has "Failed to {act} “{archive}”" in its ruled words, and `0030` "{archive}" in a refusal's line.
- **`0044`**: a job may work on an archive that is not open. So what a job works on need not be "the document" of any window.
- The owner has said nothing of it. `CLAUDE.md`: "Intent over correctness", and "Prefer names … that say why."

**What an amendment would be:** a dated line under `0051`, `0057`, `0052` and `0030`: "`{archive}` in this record is `{…}` since …; the words are unchanged." Records are not rewritten (`CLAUDE.md`: amendments are appended), so a reader of `0051` goes on meeting the old name.

## What the platforms do
This is no platform's idiom, and no person sees it. What bears on it is translation:

- **Microsoft**: "If the string is a format string containing placeholders, it's important to document the part of speech and meaning of each placeholder" ([externalize resources](https://learn.microsoft.com/globalization/internationalization/externalize-resources#provide-context-for-localizable-resources)). A translator who reads `{archive}` in the gallery's catalogue is told something untrue.
- **Microsoft** also warns that changing an *identifier* after strings are sent out means that they are translated again ([resource files](https://learn.microsoft.com/windows/apps/windows-app-sdk/mrtcore/localize-strings#store-strings-in-a-resources-file)). In catalogues that are keyed by the English text, as gettext's are, a changed placeholder does the same. There is no catalogue yet.
- GNOME's page on [localization practices](https://developer.gnome.org/documentation/guidelines/localization/practices.html) says nothing of names for placeholders.

**What the gallery's sentences need:** the name of what is worked on, its items, and how many. "2 items from “north shore.csv” make 380 folders that it does not list" is written with `{entries}` and `{archive}` and reads right. So its *sentences* need nothing; what is wrong is only what the author reads.

## The options
**(a) Neutral names now, everywhere, without an alias.** `{archive}` becomes `{document}`, which the plans have already; `{entry}`, `{entries}` become `{item}`, `{items}`, as `CollectionDeclaration::item` calls them. The fields become `works_on: DocumentLocation`; `ExtractAfterDrop` becomes `MakeAfterDrop`.
*Gives* one name for one value while there are two realisers and no catalogue. *Against:* about 60 files for nothing that a person sees; `{document}` is not quite true either (`0044`), and beside `document: Option<DocumentId>` it may mislead.

**(b) The placeholders now, the Rust names with the split of the store.** *Gives* the part that rule authors and translators see. *Against:* for a time `{document}` is filled from `job.archive`.

**(c) An alias period**: realisers fill both names, new rules use the new one. *Against:* aliases serve those who cannot be changed at the same time. There is nobody like that: a plan is baked from the rules in the same build, and all of both is in one commit. What stays is two names for one value, and no day on which one goes.

**(d) Never**, and the documentation of the plan types says that `{archive}` is "what the job works on, whatever the app calls it". *Gives* no change; `0051` stands. *Against:* each reader has to be told that a word does not mean what it says.

## Proposition (a strawman, written to be attacked)
**Option (b), before M8, in one commit and without an alias.** `{archive}` becomes `{document}` in all four rule tables, `{entry}` and `{entries}` become `{item}` and `{items}`, and the list of what may stand in braces, with what each is filled with, is one table in `diogenes-plan` that conformance reads. No word that a person sees changes. The names in the store stay until its split, each with a line that says so. `0051` section 6 is amended in its last bullet, and `0057`, `0052` and `0030` get one dated line each.

## What a ruling must decide
1. (a) to (d). If a rename: whether now, with the split of the store, or before the first catalogue.
2. The names. `{document}` against a word for "what the job works on"; note that `about` is taken, by the paragraph "{activity} “{archive}”" of `0051` section 2.
3. Whether `{entry}` and `{entries}` go too.
4. The Rust names, `Extract…` of the two policies and the Objective-C class among them.
5. Whether the *statements* of rules may say "archive". `0051`'s test reads a plan's words, and not its reasons.
6. **Whether there is one list of placeholders** that conformance holds each rule to. Today a misspelt one is found by whoever sees the braces on a screen, except where C12 demands it by name.
7. The wording of the amendments.

## Things the advocates should weigh
- `0051` ruled this on the same day with the same second app in view. What is new? The review found `{document}` beside it, and M8 is nearer.
- Is a renamed word worth 54 files while other agents have some of them open?
- If the store's split never comes, (b) leaves its half for ever.

## Meanwhile
As built. A new rule text uses the names that are there.

## Not checked
Nothing was run. The count of files is ripgrep's at `eb05abd`, tests and baked plans included. That gettext's catalogues are keyed by the text was not looked up again.

*2026-12-27:* **read `0060` section 4 first,** item 2. It renames `{archive}` to `{name}` in one label of each plan, the `line` of a refusal, since what is named there may be a setting. It does not mention `0051` section 6, "The placeholders keep their names", which this motion asks to have looked at again; so whether that one label is renamed before this is ruled is open.
`0059` adds labels with `{archive}` to KDE's plan ("Could Not {act} {archive}", "Unfinished Files from {archive}", "Details for {archive}"), which "are renamed with them". What `0060` puts into a failure's texts are names of values, checked by the compiler, and no placeholders of a plan.
