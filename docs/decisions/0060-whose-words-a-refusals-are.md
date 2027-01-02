# Decision 0060: Whoever fails keeps the words, and hands them on as a text with its values still typed; what a platform says its own way is the plan's

## Status

Decided 2026-12-27; litigated (motion 63; briefs `briefs/63-for.md`, `briefs/63-against.md`). A synthesis.
From the brief against: the sentence stays beside its cause, the record on the disk holds the sentence, `told!`, and `OperationRefusalWords`. From the brief for: values cross typed and are put into words where they are shown, whole sentences only, the system's error number, and doing it before `0053` writes a file. That the *text itself* travels with its values, in place of a finished string or a key, is the judge's.
Amends `0030` section 5 item 1 and `0015` D2.5's example, and the shape of `JobFailure`. Settles `0012` Deferred 2 but for the catalogue. Not built.

| Asked by the motion | Ruling |
|---|---|
| 1. Which option | neither (a) nor (c). (d) for three reasons about settings; for all others the words stay where they are, as `ToldText` |
| 2. `0030` section 5 | holds, except for those three |
| 3. When | in two packages, section 6: `JobFailure` before M8.Both-b, the store's before M8.Mac-d and M8.Win-e |
| 4. The disk | the English text and its values. No key, no finished string |
| 5. The locked setting, the clause | the plan's text, the same on the page and in the alert. No clause crosses a crate |
| 6. A script | the same sentence with plain numbers; for the three, one written for it; for a mistake in the call, that one |
| 7. `verify` | the texts in `told!`, the plan and the definition. No other string |
| 8. A translation | the plans, the definition, and the list that `cargo xtask told` prints |

## Decision

### 1. The rule

> **Whoever knows what happened writes the sentence, beside the type that it explains. What leaves that place is the text with its values still typed. Whoever shows it puts the values into words.
> What a platform has its own way of saying is said by its plan, and what was refused then says only which of these it is.**

### 2. The type

```rust
// diogenes-job-model/src/told.rs. serde only; no table, no language.

/// One thing that a person may be told: a whole sentence, or several that always stand together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToldText {
    /// Ours. Made by `told!` alone. `template` is English, and is also what a translation is looked up by.
    Ours { template: Cow<'static, str>, values: Vec<(Cow<'static, str>, ToldValue)> },
    /// The operating system's. `code` is what `io::Error::raw_os_error` had.
    System { code: Option<i32>, text: String },
    /// Finished words of somebody else: a plan, a person, another program.
    Words(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToldValue {
    /// A name, a path, a version. Never words of ours.
    Text(String),
    Count(u64),
    Bytes(u64),
    /// Each in quotation marks, with commas between them.
    Names(Vec<String>),
}

pub trait ToldValueWriter {
    fn count(&self, count: u64) -> String;
    fn bytes(&self, bytes: u64) -> String;
}
/// For the log, the command line and scripts: today's `grouped` and `size_in_words`, moved here.
#[derive(Debug, Clone, Copy)]
pub struct ToldPlainly;

impl ToldText {
    /// Fills in one pass. `System` and `Words` get the full stop that they may lack (today's `closed`).
    pub fn say(&self, values: &dyn ToldValueWriter) -> String;
}
/// One after the other, with a space between.
pub fn say_all(texts: &[ToldText], values: &dyn ToldValueWriter) -> String;

told!("Extracting this takes {needed}, and “{destination}” has {free} free.",
      needed = Bytes(needed), destination = Text(name), free = Bytes(free))
```

`told!` takes a string *literal*, and checks in a `const` block that the names in the text and the names given are the same. A wrong one does not compile. `Ours` is `#[doc(hidden)]`; the macro is the only place that writes it.

```rust
pub struct JobFailure {
    pub what: Vec<ToldText>,             // never empty
    pub to: Option<JobItemLabel>,
    pub remedy: Vec<ToldText>,           // empty: we know of nothing
    pub way_past: Option<JobFailureWayPast>,
}
/// What the system said. In place of `error: String` in `JobError::{Io, ReplaceLeftOriginal, ReplaceLeftNameVacant}`,
/// `ArchiveError::Io`, the archive crate's other `Io`, and `JobStartError`'s four.
pub struct JobSystemError { pub code: Option<i32>, pub text: String }
```

**How the sentences are rewritten.** Their meaning was litigated and does not change.

1. **No phrase of ours is a value.** Where a `match` gives a clause today (`what_failed`, `trait_in_words`, `site_in_words`, `items`, the core's `name_of` and `name_to_begin_with` for an archive inside another), each arm has its whole text. One item and several are two texts, chosen by the number.
2. **The words of the system, or of whoever excluded a backend, stand beside ours and not after a colon** (`0015` D2.5): `[told!("A file could not be opened."), System { code: Some(24), text: "Too many open files" }]` is read as "A file could not be opened. Too many open files." `without_its_number` stays, applied where `JobSystemError` is made.
3. What is open in number is several texts: "One description has {count} items.", "Another has {count} items."
4. `JobEnd::failure` pushes what was left behind, and glues nothing.
5. `diagnosis_of_end` and everything else for the log stays a `String`, made with `ToldPlainly`.

**Who shows it.** Each realiser has a `ToldValueWriter` out of the formatter that its lists use: `g_format_size` on GNOME, `KFormat` on KDE, the system's on macOS and Windows with M8. `legible_text` goes over the finished text, as now.
`System` is shown as `text`, for as long as nothing of ours is translated. The `code` is there for the log, for a better remedy (`failure.rs` says itself that it cannot tell a full disk, "`error` is only words"), and for the translation design.

### 3. A refusal

```rust
// diogenes-store/src/application.rs
pub struct OperationRefusal {
    pub operation: OperationId,
    pub reason: OperationRefusalReason,
    pub words: OperationRefusalWords,       // was `message: String`
}

/// Who has the words of it.
pub enum OperationRefusalWords {
    /// Whoever refused. A person and a script are told the same.
    Told(Vec<ToldText>),
    /// Each platform says this its own way. A script has no plan, and reads `for_a_caller`.
    ThePlans { what: OperationRefusalByPlan, for_a_caller: String },
    /// A mistake in the call. A person is told the plan's `mistake`; a script reads this.
    ForTheCaller(String),
}

/// Match without a wildcard: one more does not compile until each realiser has asked its plan for it.
pub enum OperationRefusalByPlan {
    SettingLocked,
    SettingNotStored { because: ToldText },
    /// `changed_since`: something else is in force by now, which somebody asked for later.
    SettingNotKept { because: ToldText, changed_since: bool },
}
impl OperationRefusal {
    /// What a script, the command line and the log read.
    pub fn for_a_caller(&self) -> String;
}
```

| Reason | Words |
|---|---|
| `Undeclared`, `BadArgument`, `BadSubject`, `Setting { Undeclared }` | `ForTheCaller`. These are the reasons in the two realisers' lists today (`refusal.rs`), and **those lists go** |
| `Setting { LockedByAdministrator, NoStorage, NotKept }` | `ThePlans`. `for_a_caller` is today's sentence, `is_now` included |
| everything else, `Setting { DoesNotFit }` and `AnswerLost` included | `Told` |

`reason` stays `Copy` and stays what a program matches on. The sentence at `invocation.rs:310` is `ForTheCaller`: "These are selected in something that is open. Name that, or describe the files."

### 4. The three that are the plan's

```rust
// GnomeRefusalsPlan, KdeRefusalsPlan, MacosRefusalsPlan, WindowsRefusalsPlan
/// Of one setting, wherever it is said: on its row, and when a change is refused.
pub setting_locked: PlanMessage,
/// Nothing can store settings: over the page, and when a change is refused.
pub settings_not_stored: PlanMessage,
/// It is in force and was not saved. The reason follows as a sentence of its own.
pub setting_not_kept: PlanMessage,
/// The same, if it has been changed again since.
pub setting_not_kept_since: PlanMessage,
```

1. `setting_locked` and `settings_not_stored` **replace** `locked` and `no_storage` of the four settings plans, and the page reads them from here. They are not in `plan.settings`, because that is an `Option`, and an action can change a setting in an app without a page.

| | `setting_locked` | `settings_not_stored` |
|---|---|---|
| GNOME | "The administrator of this computer has set this." | "Settings cannot be changed." and then `because`, joined with a space, in the banner and in the alert |
| KDE | "The administrator of this system has set this." | as today; it names the reason itself, and `because` is only logged |
| macOS | "This setting has been configured by a profile." | as today; likewise |
| Windows | "This setting is managed by your organization." | as today; likewise |

   `setting_not_kept` on all four: "This holds until you close this app, because it could not be saved." `setting_not_kept_since`: "This could not be saved. It has been changed again since." After either comes `because`, joined with a space.
2. **The setting is named by the plan's `line`**, whose `{archive}` is renamed `{name}`: "“Group folders first”: The administrator of this system has set this." The name is the setting's label where the reason is `Setting`. A refusal about a setting uses `line` even if it is the only one, on all four, because no heading names it.
3. **`because` is a whole sentence.** The type of it in `SettingNotKept::Failed`, `SettingChangeable::NoStorage` and `SettingKeeping::NotKept` becomes `ToldText`. A realiser gives `Words` with its plan's text; the store's own ("It is not known whether it was saved.", "There is no place to remember it in.") are `told!`. GNOME's four and KDE's ten texts get their capital and full stop, and their documentation loses "a clause that follows".
4. The string in GNOME's `setting_storage.rs:473` ("the administrator of this computer has set it") becomes `setting_locked`.

### 5. The disk, `verify`, and the list

1. **`0053`'s record keeps its shape**; what is in its `JobFailure` is as above. An example, as run: `{"Ours":{"template":"Extracting this takes {needed}, and “{destination}” has {free} free.","values":[["needed",{"Bytes":1600000000}],…]}}`. Any later build can say it, whether or not it still has that sentence. Texts may be reworded and removed freely. **`ToldText` and `ToldValue` are a file format:** a variant can be added, never renamed or taken away. A test reads a stored sample of each.
2. **`verify`** collects the first literal of every `told!` in the crates without widgets, and no other string from them. The definition's words come from `ARCHIVER`, not from its source. `System` and `Words` are not found this way: a run that provokes one says which it expects. This closes R22.
3. **`cargo xtask told`** prints each text with its file and line, sorted by crate, from the same collector. It is what a translator, or somebody who reviews the words on one page, is given.
4. **A translation**, if there is one, looks `template` up in a catalogue where `say` is called, and shows the English if it is not there. Nothing here builds that.

### 6. What is built when

| Package | What | Size |
|---|---|---|
| **Before M8.Both-b writes its first record** | section 2, `JobSystemError`, the rows of `failure.rs`, `words.rs`, `ending.rs`, the engine's `trouble.rs` and `typed_name.rs`; the writers of GNOME and KDE; the account's byte count (`account.rs:163`) | M |
| **Before M8.Mac-d and M8.Win-e** | sections 3 and 4, the core's fifteen, four plans and idiom crates, GNOME's and KDE's `refusal.rs` and settings; section 5 items 2 and 3 | M |

**Done when:**
- a test makes every variant of `JobError` and `JobStartError`, sends it through JSON and postcard, and says it with `ToldPlainly`; no `{` is left over;
- on KDE an extraction that lacks room says one and the same size in the question and in the failure; on GNOME likewise;
- on GNOME and KDE a locked setting that is changed all the same says the page's text, with the setting's label; one that cannot be saved says the plan's sentences and the reason;
- `verify` fails when a string of the log is put on the screen.

## Why

**The motion's fault is real and is wider than the locked setting.** The failure path formats numbers itself. KDE's question about missing room goes through `KFormat`, whose default is powers of 1024, and the failure about the same shortage through our own function in powers of ten. `0002` D8.1 says that arguments are typed values that the realiser formats. A `String` cannot obey that, so (b), (d) alone, and the brief against's `ToldText(String)` leave it broken. No second language is needed to see it.

**A key would mend that, and break something worse.** Under (c) a record means nothing without the table of the build that reads it. `0053` keeps these records because for some of them "those words are the only trace" of where somebody's original archive is. To be safe, the brief for has to keep every key ever shipped, with its values, for ever, and falls back to a general sentence where that fails: exactly the words that mattered are lost. With the text in the record nothing has to be kept.

**The text is as good a key as a key.** GNOME's and KDE's translations are looked up by the English text (`gettext`, `ki18n("…")`). Apple has a type for just this case, `LocalizedStringResource`: "A reference to a localizable string, accessible from another process", which can be encoded and is resolved by whoever receives it. So the type is right with a translation and without one, and nothing is built for a translation that nobody has asked for.

**The words stay by the cause.** These sentences were corrected many times, over *when* they are true. That is checked by reading the condition and the sentence together. It also keeps "this archive" out of the library, which `0052` had just achieved, and `0026` item 6 as it stands. KDE draws the same line: generic errors are a number with KIO's words, and its archive worker sends its own finished sentences (`ERR_WORKER_DEFINED`).

**Why the plan has three and not all.** On the locked setting the four platforms say four different things today, and the store overrules three of them in the alert. That is idiom, and idiom is the plan's. For the other hundred no case was shown where a platform says it otherwise, and an override with nothing to override is noise (`0055`). One that turns up becomes a variant of `OperationRefusalByPlan`.

**Why values are checked by the compiler.** The brief for concedes that its keys are "weaker than `format!`". With the text at the call, a `const` block compares the names. The cost is that a text must be a literal, which `verify` needs anyway.

## What was checked

2026-12-27.

**Run by the judge** (a toy of 95 lines, rustc 1.97.0, edition 2024, serde_json, postcard): `ToldText` as in section 2 goes through JSON and through postcard, which the workers' wire uses, and is equal afterwards. One value was then written "1.6 GB" and "1.5 GiB" by two writers. A disk called "a {free} disk" was not filled twice. `told!` with a wrong name, and with a name too many, do not compile. Nothing of the app was run.

**Read in the tree:** `failure.rs`, `words.rs`, `ending.rs`, `trouble.rs`, `setting/flow.rs`, both `refusal.rs`, KDE's `prompt/job.rs:149-154` (`KdeCellFormat`), the four `standard.rs`, `against_plan.rs`. `JobUntoldEnd` does not exist yet, so no file has the old shape. No Rust source of ours sets the locale.

**Read at the source:**
- KDE's default for sizes is `IECBinaryDialect` ([kformatprivate.cpp, 6.33.0](https://github.com/KDE/kcoreaddons/blob/v6.33.0/src/lib/util/kformatprivate.cpp#L176)).
- `buildErrorString` makes KIO's sentences from a number and a text, and returns the text as it came for `ERR_WORKER_DEFINED` ([job_error.cpp, 6.33.0](https://github.com/KDE/kio/blob/v6.33.0/src/core/job_error.cpp#L225)). The archive worker uses that with whole translated sentences at lines 255, 335, 426 and 465 ([kio_archivebase.cpp, 26.12.0](https://github.com/KDE/kio-extras/blob/v26.12.0/archive/kio_archivebase.cpp#L255)).
- `ki18n(const char *text)` is keyed by the text, and is turned into words later by `toString()` ([klocalizedstring.h, 6.33.0](https://github.com/KDE/ki18n/blob/v6.33.0/src/i18n/klocalizedstring.h)).
- `LocalizedStringResource` "allows you to provide localizable strings to an entirely separate process, which may use a different locale" ([Apple](https://developer.apple.com/documentation/foundation/localizedstringresource)).
- `NSError`'s provider fetches texts "on-demand when asked for", from the domain's owner ([NSError.h, 11.3 SDK, a mirror](https://github.com/phracker/MacOSX-SDKs/blob/master/MacOSX11.3.sdk/System/Library/Frameworks/Foundation.framework/Versions/C/Headers/NSError.h)).
- Rust's standard library asks `FormatMessageW` with language 0 ([windows.rs](https://github.com/rust-lang/rust/blob/master/library/std/src/sys/io/error/windows.rs)), and `strerror_r` on Unix ([unix.rs](https://github.com/rust-lang/rust/blob/master/library/std/src/sys/io/error/unix.rs)).

**Not checked:** the two sizes on a real KDE screen; macOS' and Windows' formatters; a system error in another language; how the new sentences look in an alert. The number of sentences is the motion's.

**Statements found wrong or too strong:**
- *Motion:* that text of the operating system arrives "already in the person's language". True on Windows only. On Linux the worker has the "C" locale. Both briefs found this.
- *Motion:* that in KDE "the reason crosses and the sentence is made where it is read". Only for generic errors.
- *For:* that data on the disk is read "in the wording of the build that shows it" as a pure gain. It is a loss where that build has no such key.
- *Against:* "the same JSON as today", as a merit. No file exists that has today's shape.
- *Against:* that nothing beyond its section 1 has to change without a translation. It does not mention the sizes at all.

## What the losing side got right

**For the proposition (a key and one table):**
- **A corrected sentence does not reach an old record.** Here it is told in the words of the day it failed, for at most 60 days. This is the price of being readable at all.
- **One page with all the words** is easier to keep in one voice than six crates. The printed list is a view of them and not a place to edit.
- **A platform can reword any line by its key.** Here it needs a variant and a field in four plans. If that happens often, the proposition was right.
- **A script could match on a key.** Here it has `reason`, which is coarse for `NotNow`.
- **A text that changes loses its translations,** as with every gettext catalogue. Keys do not have that.

**Against it:**
- A finished string is simpler still, and any program can read it out of the JSON. That was given up for the numbers alone.
- Two texts where there was one with a phrase in it (`name_of`) are work that English does not need. Kept small: about a dozen.

## Consequences for other areas

- **`0053`**: section 3's `JobFailure` is this one. M8.Both-b waits for the first package.
- **`0030`** section 5 item 1: "The sentence is the refusal's `words`. Three reasons about settings have theirs in the plan." Items 2 and 3 stand. Amendment 21's lists are gone.
- **`0015`** D2.5 stands, and now holds inside a failure too. Its example `JobFailure` is a list of texts.
- **`0012`** C5.2 (composed once) stands, but for the values. Deferred 2 is settled except for the catalogue, which is `0002` Deferred 3. **`0051`** Deferred 3 is untouched.
- **`0045`**: the four settings plans lose two fields. Conformance checks C16 ask for the four new messages, and that `{name}` is in `line`.
- **M8.Mac and M8.Win**: a `ToldValueWriter` each, and `refusal.rs` copied from the new shape.
- **M4**: every endpoint says `for_a_caller()`, never a platform's text.
- **M5.A**: its two failures use `Text` for the paths.

## Deferred / open

1. **Whether the system's words are asked for anew from `code` in the app's process**, where the toolkit has set the locale. *Settled by* the translation design, with one look at a failure under a German locale on Linux and Windows. *Until then:* `text`, as it came.
2. **More than two plural forms.** *Settled by* the first language that has them. *Until then:* two texts, chosen by the number being 1.
3. **Finer reasons than `NotNow` for a script.** *Settled by* the first script that parses a sentence. *Until then:* `reason`.
4. **Whether macOS wants curly apostrophes in the shared texts**, as its plan writes them ("can’t"). Seen in passing: some of our texts have straight ones ("The app's helper program"). *Settled by* a look at the first failure on macOS. *Until then:* as they are.

## Revisit if

- A third or fourth sentence of the engine's or the core's has to be said differently on one platform: then take the brief for's table.
- A translator cannot work from the printed list, or templates change so often that translations are always missing.
- A record is found that a later build could not read because of a new `ToldValue`.
- Somebody reads an old message whose wording had been corrected in between, and is misled by it.
- Failures read as chopped, now that the system's words are a sentence of their own.

## Amendments

Nothing above this heading was changed.

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

1. **Section 4 item 2,** the renaming of `{archive}` to `{name}` in the `line` of the four refusals plans, is built by M3.AL and not by M8.Both-g. It amends 0051 section 6, last bullet, which 0065 supersedes.

### 2026-12-31: by 0068 (not built: roadmap M3.AL)

2. **"Consequences", `0045`,** "Conformance checks C16 ask for the four new messages, and that `{name}` is in `line`": that `{name}` is in `line` is asked by C21 since 0065, as what its slot needs. C16 goes on asking for the four messages and for what they say. No plan is judged differently (0068 section 4).
