# Motion 63 — Whose words are a refusal's, and a failure's?

Due before: whatever decides on translation (`0002` Deferred 3), and before M8.Mac-d and M8.Win-e show their first refusal

(Raised by the review at the end of M3, `docs/research/m3-rules-and-seams-read.md`, question Q3 and finding R10; the reviewer read and ran nothing. **Ruled before, twice**, each time "until translation": see below. Facts read on 2026-12-27.)

## Question
*An administrator has locked a setting. On its page the platform's plan says so: "The administrator of this computer has set this." If a change is refused all the same, an alert says "“…” is set by the administrator of this computer, and cannot be changed here.", and that is the store's. Which of a person's sentences may come from below the plans, and who would translate them?*

It needs lasting shape: whether a refusal is *data* or a *sentence* decides the types of `OperationRefusal` and `JobFailure`, one of which crosses to another process and to the disk.

## What the code does today (read)
A refusal is `OperationRefusal { operation, reason, message: String }`; a failure is `JobFailure { what: String, to, remedy: Option<String>, way_past }`. The plans have what stands *around* them: headings, "“{archive}”: {message}", "And {count} more.", and `mistake`.

### What a person reads that is in no plan

| Who writes it | Where | About how many | Examples |
|---|---|---|---|
| **The store**, refusing | `crates/diogenes-store/src/invocation.rs:379,386,473,496` | 4 | "This is done to what is selected, and there is nothing to select from here. Open something first." |
| **The store**, of settings | `setting/flow.rs:73,80,86,186,191`, with clauses from `is_now` (102-116), `setting/judge.rs:80-96`, `setting/state.rs:53` | 5, put together from about 15 clauses | "“Group folders first” is on until you close this app. It could not be saved: {because}." |
| **The app's core**, not its definition | `apps/archiver/core/src/application.rs` | 15 | "{} is still being read. Wait until all of its files are listed, or extract everything." |
| **The engine's side**, of a job that failed | `crates/diogenes-job-proto/src/failure.rs` | some 45, and clauses | "This archive is damaged, or was cut short." |
| **The engine**, of one entry | `crates/diogenes-job-engine/src/pipeline/extract/trouble.rs`, `typed_name.rs` | 19 and 13 | "A file name in this folder cannot end with {called} (“{last}”)." |
| **The job model**, of a job that never began, or left something | `crates/diogenes-job-model/src/words.rs`, `ending.rs` | 14 | "The app's helper program could not be started: {}" |

So about **110 sentences**, beside those of the archiver's definition (`apps/archiver/definition/src/wording.rs`) and of each plan. They are the same on all four platforms, in English, in sentence case.

### What only a script or the log reads
- **Whatever is refused as `Undeclared`, `BadArgument` or `BadSubject`**: a person is shown the plan's `mistake` in its place (`crates/diogenes-realise-gnome/src/refusal.rs:125-131`; KDE's `refusal.rs:129-134`). **The sentence that R10 names is one of these**: "These are from an archive that is open. Name that archive, or describe the files." (`invocation.rs:310`) goes through `bad_argument`, so no alert shows it. It still knows what the app is about, and a script's author reads it.
- `invocation.rs:332` ("does not say from where it is meant") likewise, `answering.rs:43` (`AnswerLost`: the log alone), and `job_flow/quitting.rs:79`, whose asker is always a caller.
- `job_view.rs:194-196`, "One item was left out.", which every endpoint of a script says. **The plans have the same sentence in their report**, so it is written five times.

### Where two crates agree without saying so
- GNOME and KDE hand the store a clause of *their plan* as `because`, and the store puts it after "could not be saved: ". That it is a clause, with a small letter and no full stop, stands in the plan's documentation (`gnome.rs:1908`, `kde.rs:2063`).
- `verify` lets every string that is written in the engine, the store, the core and the definition pass as "said without widgets" (`xtask/src/verify/against_plan.rs:277`), so it cannot see a sentence that nobody meant for a screen (the review's R22).

## What has been ruled
- **`0026` item 6**: "Whoever reads it opened an archive." A remedy is something that can be done. **"The words stay in `diogenes-job-proto`"**.
- **`0030` section 5**: "The sentence is the refusal's `message`. A `MessageDeclaration` has no part in it: `0015` D2.5 forbids a sentence as its argument, and **no declared text could know the reason**." The plan's node `refusals` has the heading, the line and `mistake`. So it is *not* so that the plans have a refusal's words today; they have its frame.
- **`0012` Deferred 2**: "`JobFailure` is English strings from shared engine-side code. *Settled by* the translation design". Its judge kept the losing side's shape.
- **`0051`** moved a *question's* words into the rule tables, and left failures: "The errors that a script gets (“Extracting this takes…”) stay, under `0012`". Its Deferred 3 has headings wait for translation.
- **`0024` item 3**: no sentence names a backend or an offset. **`0031`** gives sentences for two doubts to the *definition*, chosen by a typed reason that the store gives: that is the shape "data below, words above", for a notice. It says nothing of refusals.
- **`0053`**: an end that nobody has read is written to the disk, as `JobUntoldEndWhat::Failed(JobFailure)`: **the sentence, not the reason.**
- **`0002` Deferred 3**: how a platform's own wording is translated is open.
- The owner has said nothing of it. `CLAUDE.md`: "Error and diagnostic messages are a feature. Say what happened, to what, and what the user can do."

## What the platforms do

| | Who has the words of a failure |
|---|---|
| **KDE** | the library, in one function from a number and a text to a translated sentence: `KIO::buildErrorString(int errorCode, const QString &errorText)`, "Could not read %1." ([job_error.cpp, 6.33.0](https://github.com/KDE/kio/blob/v6.33.0/src/core/job_error.cpp#L31)). What crosses from the worker is the number and the text; every app shows the same sentence |
| **GNOME** | whoever fails, translated on the spot: `_("Error opening file %s: %s")` ([glocalfile.c, GLib 2.88.0](https://github.com/GNOME/glib/blob/2.88.0/gio/glocalfile.c#L1421)). Files puts headings of its own over it (motion 39) |
| **macOS** | the error itself: `NSError` has a `localizedDescription` and a `localizedRecoverySuggestion`, "A string containing the localized recovery suggestion for the error." ([Apple](https://developer.apple.com/documentation/foundation/nserror/localizedrecoverysuggestion)) |
| **Windows** | "Whenever possible, replace the generic messages from the system message-table resources with a detailed message that is specific to the problem" ([Microsoft](https://learn.microsoft.com/windows/win32/debug/error-message-guidelines)) |

On all four a library may own a failure's sentence. On none was a table of them *for each platform's idiom* found; and in KDE, where a worker is a process as ours is, the reason crosses and the sentence is made where it is read.

## The options
**(a) All through the plans.** `OperationRefusal` and `JobFailure` carry a typed reason and values; each plan has a text for each.
*Gives* one place for words, each platform's own ("this computer", "this system"), and `--explain`. *A translation covers* plans and definition. *Against:* 110 sentences four times over, of which nearly none differs by platform; `0055` keeps such things out of plans. An app's own refusals have no node in a platform's rules.

**(b) As now, said as a principle: who fails says what happened; the plan says only where it stands.** The store's and the core's sentences stay strings.
*Gives* no work, and new reasons cost one line. *A translation covers* six crates by a search for strings, and the engine's worker needs the person's language. *Against:* what is on the disk (`0053`) stays in the language of the day it failed; two crates go on agreeing by a comment.

**(c) Data below, and one table of the library's above it.** What fails gives a typed reason with its values, as `JobError` already does inside the engine. One function in one crate, on the app's side, makes the sentence for all four platforms, out of a table with keys. The app's own reasons are messages of its definition, chosen by key with values as arguments. A plan may replace a text by its key where a platform says it otherwise.
*Gives* one table to translate, reasons that a script can match, no language in the worker or on the disk. *Against:* `JobFailure` and what `0053` writes change shape; the engine's sentences are made from parts that are hard to type (`{because}` of a backend).

**(d) Only what doubles.** The locked setting is said by the plan in both places, "could not be saved" becomes a text of the plan with `{because}`, and the sentence at 310 is worded for any app. The rest as (b). *Gives* what is wrong today, mended in a day. *Against:* the question comes back with the first translation.

## Proposition (a strawman, written to be attacked)
**Option (c).** A refusal and a failure are data as far as the last step: a typed reason and its values. The sentence is made once, on the app's side, from one table of the library's that all four platforms share, and a plan overrides a line of it only where its platform says the thing another way. What the archiver's own core refuses is a declared message of its definition. The worker, the wire and what is written to the disk carry no sentence. A script gets the reason and the same sentence.

## What a ruling must decide
1. (a) to (d), and separately for the store's, the core's and the engine's sentences if they differ.
2. Whether `0030` section 5 ("no declared text could know the reason") still holds if the reason has a type and values.
3. When: now, before M8 copies `refusal.rs` twice, or with the translation design, as `0012` and `0026` have it.
4. **What `0053` writes to the disk**, since that cannot be changed later without reading old files.
5. The locked setting, which has two sentences today, and the clause that follows "could not be saved: ".
6. Whether a script reads the person's sentence or one of its own ("Name that archive, or describe the files").
7. What `verify` may let pass as said without a widget.
8. What a translation has to cover, as a list of places.

## Things the advocates should weigh
- The sentences were litigated several times over what they *mean*, and never over where they are.
- Text of the operating system is passed on inside ours ("A file could not be opened: Too many open files."), already in the person's language. A half-translated sentence is the likely first result of (b).
- Is there to be a translation at all? The owner has asked for none so far. If not, (d) is enough.

## Meanwhile
As built. The one sentence that speaks of an archive in the store may be mended without the ruling (the review's own proposal).

## Not checked
Nothing was run. The counts are of strings with three words or more, by a script and by eye, and are not exact. Which reasons reach a person was read from the two `refusal.rs` and `RefusalHearer::of`; no alert was raised. Finder's and Explorer's own use of these texts was not looked at.
