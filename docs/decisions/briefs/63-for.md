# Brief for motion 63: a refusal and a failure are data until somebody is told

**Position.** What fails states *which* thing is to be said and with which values. The sentence is made once, where it is shown, from texts that all four platforms share and that a plan may override by key.
The strongest reason is not translation: sentences made below the plans already say things that the platform says otherwise, in units, in digit grouping and in the name for the computer.
It should be ruled now for the types, because `0053` is about to write `JobFailure` to people's disks, and that is the one part of this that gets dearer by waiting.

## What I changed in the proposition

| Strawman | Here | Why |
|---|---|---|
| "a typed reason" crosses | a **key with typed values** crosses, made from the typed error by an exhaustive `match` | `0052` keeps archive types out of `diogenes-job-model`, where `JobFailure` lives. A key and values name none |
| "one table of the library's" | one *form* of table and one function; the library's rows, and the app's own in its definition | an app's core has its own reasons |
| silent about `{because}` | **no sentence and no clause is ever a value.** `what` and `remedy` are lists of whole sentences | `0015` D2.5 already rules it: words that arrive at run time "are shown beside a message, not inside one" |
| "carry no sentence" | one named exception: words of the operating system, or of a person | they are not ours to key |
| silent about time | types and disk before M8.Both-b; no translation is built | below |

## The design

```rust
// diogenes-job-model/src/saying.rs — serde only, no table, no language
/// What is to be said, before anybody has said it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saying { pub key: SayingKey, pub values: Vec<(Cow<'static, str>, SaidValue)> }

/// A wire id. Never renamed and never used again for something else: it is on people's disks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SayingKey(pub Cow<'static, str>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaidValue {
    Name(String),
    Count(u64),
    Bytes(u64),
    Seconds(u64),
    /// The number where there is one: whoever shows it asks the system for its words.
    System { code: Option<i32>, text: String },
    /// Words of a person, or of something that has only words. Never ours.
    Foreign(String),
}

pub struct JobFailure {
    pub what: Vec<Saying>,              // whole sentences, in order
    pub to: Option<JobItemLabel>,
    pub remedy: Vec<Saying>,
    pub way_past: Option<JobFailureWayPast>,
}

// diogenes-store/src/application.rs
pub struct OperationRefusal { pub operation: OperationId, pub reason: OperationRefusalReason, pub said: Vec<Saying> }

// new crate diogenes-sayings, below the store: the library's texts and the only function that makes one
pub struct SayingDeclaration {
    pub key: &'static str,
    pub text: &'static str,             // "“{setting}” is set by the administrator of this computer, …"
    pub takes: &'static [&'static str],
    pub reader: SayingReader,           // Person | Caller
    pub note: &'static str,             // for translators
}
pub trait SaidValueWriter { fn write(&self, value: &SaidValue) -> String; }   // each realiser's formatter
impl Sayings<'_> { pub fn say(&self, saying: &Saying, values: &dyn SaidValueWriter) -> String; }

// each plan
pub sayings: Cow<'static, [PlanSayingOverride]>,   // { key, message: PlanMessage, because: Because }
```

- `JobError::failure()` stays the one exhaustive `match` it is today; its arms name keys in place of `format!`. A new variant still does not compile until somebody says what is said of it.
- **The app's core** uses keys of `AppDefinition::messages`, where text, translator's note and well-formedness exist already. A key that begins as the library's do is a definition problem.
- **The log and scripts.** A script gets `reason`, the keys and the sentence. `reader: Caller` marks the texts written for whoever wrote a call; `mistake` stands in for exactly those.
- `JobEnd::failure` today glues `"{remedy} {left_behind}"` together. It becomes a `push`.

I compiled and ran a small model of this (rustc, serde_json; not the repository's code). A failure went through JSON and back. The same value then read "1.6 GB" through one writer and "1.5 GiB" through another. An override replaced one text. A value that looked like a placeholder (`{free}`) was not filled again. An unknown key was an error, not a panic.

## Worked examples

### 1. Not enough room

A script extracts `photos.zip` with nobody to ask, or a person dismisses the question: the job ends with `JobError::NotEnoughRoom` (`0036` section 4).

**Today** `crates/diogenes-job-proto/src/failure.rs` makes the sentence in the worker's crate, with its own `size_in_words` ("in powers of ten … as two of the four platforms write it") and its own `grouped`, which always writes commas. On KDE the *question* about the same shortage formats the same number with `KFormat` (`realise-kde/src/prompt/job.rs:149-154`; `kde-toolkit/src/format.rs`). So with KDE's default units:

> Question: This takes **1.5 GiB**, and …
> Failure: Extracting this takes **1.6 GB**, and …

One number, two readings, one app. `0002` D8.1 says that arguments "are supplied as typed values that the realiser formats with its platform's formatters". The failure path cannot obey that while it is a `String`.

**Here** the worker sends `job.not-enough-room.bytes { needed: Bytes(1600000000), destination: Name("Backup"), free: Bytes(900000000) }`, and `job.remedy.free-some-space`.

| | The person reads | Whose |
|---|---|---|
| **GNOME** | "… takes 1.6 GB, and “Backup” has 900.0 MB free." | `g_format_size`, as in the list |
| **KDE** | "… takes 1.5 GiB, and “Backup” has 858.3 MiB free." | `KFormat`, in the units the person chose |
| **macOS** | the same text, sizes by the system's formatter | the realiser's, M8 |
| **Windows** | likewise | the realiser's, M8 |

The text is one row. No plan has an entry, since no platform says it another way.

**If the window was closed,** `0053` writes this end to disk and the next run tells it. As data it is read in the units, the language and the wording of the build that shows it. As a sentence it keeps those of the day it failed, *including a wording we have since corrected*. `0051` counts two corrections of these texts in one day.

### 2. The locked setting

**Today** KDE's page says "The administrator of this **system** has set this." (`plans/kde/outline.txt:221`; GNOME's says "computer"). A change refused all the same is told in the store's words: "… is set by the administrator of this **computer**, and cannot be changed here." (`setting/flow.rs`). The plan made a choice, and the store overrules it unseen. This is the narrow case of what `VISION.md` asks: "Each platform's adapter owns the *idiom*."

**Here** the store refuses with `Setting { setting, because: LockedByAdministrator }`, a reason that is *already typed*, and says `setting.locked { setting: Name(label) }`.

| | Text |
|---|---|
| **GNOME, macOS, Windows** | the shared row: "“Group folders first” is set by the administrator of this computer, and cannot be changed here." |
| **KDE** | its override: "… of this system, …", with a `Because` that `--explain` shows |

### 3. "Could not be saved: {because}"

The realisers hand the store a *clause* of their plan, and a comment says that it needs a small letter and no full stop. Here `SettingNotKept::Failed` carries a `Saying`, and the refusal has two whole sentences: "“Group folders first” is on until you close this app, because it could not be saved." and then the plan's own "The disk is full." Nobody has to know how the other's sentence ends.
It costs a few keys, because "is on", "is off" and "is “…”" become whole texts too. A clause that is put together is exactly what no translator can mend.

## The platforms do this

- **macOS has it as an API.** `NSError` is a domain, a code and `userInfo`; `setUserInfoValueProvider(forDomain:provider:)` names a block "to be executed synchronously at the time a corresponding property is accessed" ([Apple](https://developer.apple.com/documentation/foundation/nserror/setuserinfovalueprovider(fordomain:provider:))). The header gives the purpose: "It enables localization and formatting of error messages to be done lazily", and expects that "only the 'owner' of an NSError domain" provides it ([NSError.h, 11.3 SDK, a mirror](https://github.com/phracker/MacOSX-SDKs/blob/master/MacOSX11.3.sdk/System/Library/Frameworks/Foundation.framework/Versions/C/Headers/NSError.h)). That is this design: owner's table, made at display.
- **KDE does it across our very boundary.** A worker sends a number and a text ([slavebase.cpp](https://github.com/KDE/kio/blob/v6.33.0/src/core/slavebase.cpp#L517)); the app's side makes the sentence ([job_error.cpp](https://github.com/KDE/kio/blob/v6.33.0/src/core/job_error.cpp#L31)). Against me: KIO also has `ERR_WORKER_DEFINED`, whose text is passed through whole. That is my `Foreign`: an exception with a name, not the rule.
- **Windows does it for what is kept on disk.** Event Viewer finds the text by identifier, "all descriptions are localized", and an insertion string "should be treated as data, not text" ([Microsoft](https://learn.microsoft.com/windows/win32/eventlog/event-identifiers)).
- **GNOME does not.** GLib translates where it fails. That works in-process, where the locale has been set. Our worker is another process.

That last point corrects the motion, which says that system text arrives "already in the person's language". On Linux a program is in the "C" locale until it calls `setlocale`. I checked with a Rust program under `LC_ALL=C.utf8`: `setlocale(LC_ALL, NULL)` answers "C" as started. Nothing under `crates/` or `apps/` sets the locale for the worker. So its "Too many open files" is always English. With `System { code }` the app asks for the words in its own process, where the toolkit has set the locale. Option (b) would have to teach the worker the language.

## What a ruling must decide

1. **(c)**, for the store's, the core's and the engine's sentences alike.
2. **`0030` section 5 stands in its first half.** A sentence is still no argument. "No declared text could know the reason" was true of one text for all reasons; with one text for each reason it no longer applies. This amends `0030`, and it should be said openly.
3. **When.** *Before M8.Both-b:* the types, `JobFailure`, the engine's rows. *Before M8.Mac-d and M8.Win-e:* the store's and the core's, so that `refusal.rs` is copied in its final shape. *With the translation design:* catalogues and plural forms.
4. **The disk:** keys and values. A test holds the list of keys ever shipped; one can be retired, never removed. A record with an unknown key, after a downgrade, is still told: the heading, and one general sentence that the reason is in the log. That is better than `0053`'s silence for "one that cannot be understood", because this one *is* understood but for its text.
5. **The locked setting and the clause:** examples 2 and 3.
6. **A script reads the same sentence**, and gets the key to match on. Texts for callers are marked `Caller`. The sentence at `invocation.rs:310` is reworded without "archive" in any case.
7. **`verify`** accepts the plan, the definition and rows with `reader: Person`, by table. The scan of six groups of crates for any string of twelve letters goes, and with it R22.
8. **A translation covers three places:** the definition, the plans, the library's table. Not six crates by a search for quotation marks.

## Costs, and why they are worth paying

- **Around 110 sentences are moved.** Most are fixed strings or have one or two values. It is dull work, and the exhaustive matches keep it honest. No text need change except those built from clauses.
- **A sentence is a jump away from its cause.** This is real: `failure.rs` reads well today because words and case stand together. The library's rows keep the order of the matches, and keys are readable. It is the same price the definition and the plans already pay.
- **Values are checked by a test and not by the compiler.** A test makes every variant of `JobError`, `JobStartError` and each refusal, and renders it under all four plans; a missing key or value fails there. That is weaker than `format!`, and I do not hide it.
- **A few texts resist keys:** `DelegateResultDiffers::difference`, and `because` of an exclusion that a person wrote. They are `Foreign` and listed by a test, so the list can only grow on purpose.

## Objections

**"The owner has asked for no translation, so (d) is enough."** (d) mends the locked setting and leaves "1.6 GB" beside "1.5 GiB", commas in every locale, English system errors, the clause contract, R22 and sentences on the disk. None of those needs a second language to be wrong.

**"`0012` and `0026` said: with translation."** `0026` item 6.4 gave its reason: moving the sentences earlier "would only move them". Two things have changed since. `0053` will persist them, and this proposal changes what crosses, not only where strings live. `0026` itself calls the translator's argument "decisive once there are translations", and says that "the typed end would travel to where the messages are".

**"The wire breaks."** App and worker of different builds refuse each other already (`JobStartError::BuildMismatch`). `JobUntoldEnd` does not exist in the tree yet. Today the change of shape breaks no file; after M8.Both-b every shape we ever wrote must be read.

**"Then why not (a), all in the plans?"** Because an override with nothing to override is noise. `0055` kept out of the plans what does not vary by platform. (c) gives a platform the same power, and only a platform that uses it pays.

**"It hides the intent in keys."** The opposite. `CLAUDE.md` asks us not to collapse channels that carry meaning. A `String` collapses which thing failed, how much, and in whose words; once it is formatted, nobody downstream can get them back.

## If the judge will grant only part

Take `JobFailure` and the disk now, and leave the store's and the core's refusals to the package before M8.Mac-d. That is the half that cannot be undone later.

## Not checked

Nothing of the app was run. The two readings of one size are from the code and KFormat's documented default, not from a screenshot, and I did not establish which button or key on KDE sends `Dismissed`. The sizes in the table of example 1 are worked out by hand. macOS' and Windows' formatters were not run. The `NSError.h` comment was read in the 11.3 SDK, not a current one.
The small model and the downloaded sources are gone: I deleted the whole scratch directory `litigation/` when I had finished, without first looking whether another agent had files in it.
