# Brief 63, against: the sentence belongs beside its type, and the plan gets the few that its platform says its own way

**Summary.** Option (c) moves every reason of every layer into one table and takes the sentence out of the wire and the disk. That puts the archiver's domain into the library's words, makes a record on the disk unreadable where it matters most, and does not deliver the "no language below" that it promises. I propose **(d) with a type**: whoever owns the typed reason keeps the sentence beside it; the plan says those reasons that a platform has its own words for (the locked setting, the setting that was not kept); and what a person may be told is a type of its own, so that `verify` and a later translation find each sentence by its constructor and not by searching files. The disk keeps the sentence.

"Read" below means read in the tree on 2026-12-27. I ran one toy (section 2); nothing else was run.

## 1. What the proposition gets right

- **The locked setting is a real fault, and worse than the motion says.** The store's one sentence contradicts the plan's on two platforms. The rule tables (`crates/diogenes-idiom-*/src/standard.rs`) have:

  | | The page, from the plan | The alert, from the store (on macOS and Windows: once M8 builds it) |
  |---|---|---|
  | GNOME | "The administrator of this computer has set this." | "“…” is set by the administrator of this computer, and cannot be changed here." |
  | KDE | "The administrator of this system has set this." | the same |
  | macOS | "This setting has been configured by a profile." | the same |
  | Windows | "This setting is managed by your organization." | the same |

- **A clause that two crates agree on by a comment** ("could not be saved: ") is composition of the kind that `0051` ended for questions.
- **Reasons should be typed.** Most are already: `SettingRefusalReason`, `DestinationNameRefusal`, `JobError`. A whole job's `JobError` even crosses to the app, beside its words, in `ArchiveJobReport::error`.
- **A record on the disk stays in the language of the day it was written.** True under my proposal, and a cost.

None of this needs the other hundred sentences to move.

## 2. The alternative

### 2.1 Three kinds of words, told apart by type

```rust
// diogenes-job-model/src/told.rs   (every crate that speaks to a person depends on it already)

/// What a person may be told, as it is: whole sentences.
/// Made by `told!` alone, so that whatever can reach a screen is found by its constructor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToldText(String);

told!("Extracting this takes {needed}, and “{destination}” has {free} free. Nothing was extracted.",
      needed = size_in_words(needed), destination = name, free = size_in_words(free))

pub struct JobFailure {                 // the same four fields; the same JSON as today
    pub what: ToldText,
    pub to: Option<JobItemLabel>,
    pub remedy: Option<ToldText>,
    pub way_past: Option<JobFailureWayPast>,
}
```

```rust
// diogenes-store/src/application.rs
pub struct OperationRefusal {
    pub operation: OperationId,
    pub reason: OperationRefusalReason,
    pub words: OperationRefusalWords,   // was: message: String
}

/// Who has the words of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationRefusalWords {
    /// Whoever refused knows what happened. A person and a script read the same.
    Told(ToldText),
    /// Every platform has its own way to say this reason, and its plan has the words.
    /// A script has no plan, and reads this.
    ThePlans { for_a_caller: String },
    /// A mistake in the call. A person gets the plan's `mistake`, and a script reads this.
    ForTheCaller(String),
}
```

`told!` takes a string literal and named values. As a toy of 25 lines it compiles (rustc 1.97.0, edition 2024) and fills in one pass, so a disk called "a {free} disk" is shown as it is called. A remedy and what was left behind are two whole texts joined by a space today; `ToldText` gets a method for that, and none for joining clauses.

The third variant removes a duplicate that M8 is about to copy twice more. Today GNOME's and KDE's `refusal.rs` each list by hand which reasons get `mistake` (`:127` and `:130`), and `0030` amendment 21 had to add one. With the enum the refuser says it once.

### 2.2 The two reasons that go to the plan

```rust
// Gnome-, Kde-, Macos-, WindowsRefusalsPlan
/// A paragraph with the setting's label, above either text.
pub about_setting: PlanLabel,       // "“{setting}”"
/// "This is so until you close this app. It could not be saved."
pub setting_not_kept: PlanMessage,
/// Why, a paragraph of its own. Was a clause.
pub setting_not_written: PlanMessage,
```

- **Locked:** the alert says the *same field* as the page, `locked`. One state, one text, and no new sentence. The field moves out of `plan.settings`, which is an `Option`: a setting can also be changed from an action, in an app without a page.
- **Not kept:** paragraphs beside each other, which is `0051`'s way with `about` ("Joining two finished paragraphs composes no sentence"). The store's `is_now` clauses leave the alert; the page shows the value. What a script reads stays as it is.
- **No storage** goes the same way: each plan already has `settings.no_storage`. GNOME's takes a `{because}`, whose three clauses are in GNOME's plan too (`GnomeNoStorageWords`), so both halves then have one author.

### 2.3 The rest

| Point of the motion | Answer |
|---|---|
| 1. Which option | (d), typed. Store: the settings' three reasons are the plan's, the others `Told` or `ForTheCaller`. Core and engine: `Told` |
| 2. `0030` section 5 | holds, but for the reasons in 2.2 |
| 3. When | now, small, before M8 copies `refusal.rs` |
| 4. The disk | the sentence. A typed reason may be *added* later: `0053` reads JSON in which "a field that is not known is passed over" |
| 5. The locked setting | the page's text in both places |
| 6. A script | `Told`, or a text written for it. The sentence at `invocation.rs:310` is `ForTheCaller`, and is worded for any app |
| 7. `verify` | the templates inside `told!`, and no other string of those crates. This is the review's own remedy for R22: "take the sentences by constructor, not by file" |
| 8. What a translation covers | the plans, the definition, and every `told!`: a list that a tool prints |

**If a translation comes,** `told!` looks its template up instead of using it, and each sentence stays where it is. The job gets one more field, the person's language. For the failure of a whole job the app can even make the words anew, since the typed `JobError` is there. The same change leaves today's code correct if no translation ever comes, and the owner has asked for none.

## 3. Where the proposition goes wrong

### 3.1 An update between the failure and the telling (Windows, macOS, Flatpak)

M5.A brings failures that say where somebody's archive now is. The words exist today: "Replacing the archive failed half way, and there is now no file of its name … The original is now “…” and the changed archive is “…”. Rename the one you want to keep." `0053` says of this family that "the host then drops the journal on purpose, and those words are the only trace". It gives a record 60 days, and it is "read by whichever build runs next".

*Proposition:* the record holds a reason and values, and no sentence. An update runs in between. If a build has renamed that reason or split it, the new one cannot understand the record. `0053` says what happens then: it "stays where it is, with a warning, until its age is up". The person is never told where their original is. To prevent it, every reason ever released, its fields and its line in the table must be kept as a file format. For some hundred reasons, in an app that has not shipped yet and still changes them, that is a heavy promise.

*Mine:* the sentence was finished when it was true. Any build can show it. In the worst case it is in last month's language, and it still names the file.

The asymmetry settles point 4. A record with the sentence can gain a reason later. A record without one can never gain the sentence. (An unknown `JobAccountCause` or `way_past` can still spoil a record under either proposal. I do not add a hundred more.)

### 3.2 The library learns what an archive is (all four, in the second app)

Some eighty of the sentences are the engine's side's. "This archive is damaged, or was cut short." "The archive gives this entry a place outside the folder it is being extracted to". The proposition puts them into "one table of the library's … that all four platforms share".

- `0052` moved every archive's fact *out* of the shared end of a job: "no field here has a meaning for archives alone" (`ending.rs`). `JobFailure` lives in that same crate, `diogenes-job-model`. A typed reason in it must either name the archive's reasons, which undoes `0052`, or be an erased key with a list of values, and then it is not typed.
- `JobUntoldEnd` "names no archive type and no operation type" (`0053` section 3). The same choice again.
- A plan is to override a line by its key. `0051` section 6 has a test that no text of a *platform's* contains "archive" or "extract". A platform rule that overrides a line which says "this archive" fails it.

The gallery, which lends shells, would carry the table and have it translated. Under my proposal the archive's words stay in `diogenes-job-proto` and the engine, as `0026` item 6 ruled.

### 3.3 "No language in the worker or on the disk" is not true of these types (Windows)

`JobError::Io` has `error: String`, the system's own text. So have `ReplaceLeftOriginal`, `ReplaceLeftNameVacant` and four variants of `JobStartError`. `DelegateResultDiffers` has `difference: String`. An excluded backend has `because`, "words of whoever forbade it, a person among them".

On Windows, Rust gets that text from `FormatMessageW` with language 0 ([std](https://github.com/rust-lang/rust/blob/master/library/std/src/sys/io/error/windows.rs)), which looks among others for the user's default language ([Microsoft](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-formatmessagew#parameters)). A German's worker would thus send, and `0053` would write, a German text inside the reason. The record has a language after all. It has only lost the sentence that went with it.

On Linux the motion's "already in the person's language" is probably wrong for the worker: a program starts in the "C" locale until it calls `setlocale(LC_ALL, "")` ([setlocale(3)](https://man7.org/linux/man-pages/man3/setlocale.3.html)), and no Rust source of ours, the worker's included, makes that call. (Read, not run.) A half-translated sentence therefore comes under (c) as it does under (b). The remedy is the system's error *number* in `JobError::Io`, and that can be had without moving a sentence.

Such texts are also arguments that a declared text may not have. `0015` D2.5: "An argument in a message is a value, never a sentence … Words that arrive at run time (`JobFailure`) are shown beside a message, not inside one."

### 3.4 The core's sentences are not a template and a value (all four)

`name_of` in the archiver's core gives “photos.zip”, or, for an archive inside another, "an archive inside another archive"; `name_to_begin_with` gives "This archive". These are phrases with a case and an article. As declared messages chosen by key, each such sentence becomes two. That is worth doing when somebody translates them, and `told!` finds them then. Today it would be work without a reader.

## 4. KDE is evidence for the split and not for the table

The motion says that in KDE "the reason crosses and the sentence is made where it is read". That is true of KIO's *generic* errors. It is not true of what a worker alone knows. `buildErrorString` has a case for that, which returns the text as it came:

```cpp
case KIO::ERR_WORKER_DEFINED:
    Q_FALLTHROUGH();
case KJob::UserDefinedError:
    result = errorText;
```

([job_error.cpp, 6.33.0, line 225](https://github.com/KDE/kio/blob/v6.33.0/src/core/job_error.cpp#L225))

And the worker that uses it is **KDE's own archive worker**, with a whole sentence that is translated in the worker:

```cpp
return KIO::WorkerResult::fail(KIO::ERR_WORKER_DEFINED,
    i18n("Could not open the file, probably due to an unsupported file format.\n%1", url.toDisplayString()));
```

([kio_archivebase.cpp, 26.12.0, line 255](https://github.com/KDE/kio-extras/blob/v26.12.0/archive/kio_archivebase.cpp#L255); also 335, 426 and 465.)

So KDE, over the same process boundary and for the same subject, does what I propose: what is general is a code with the library's words, and what the domain knows is a sentence from whoever knows it. By the motion's own table GLib does it for everything, and an `NSError` carries its words with it.

## 5. What my proposal costs

- **An old record, or the log, keeps its old language.** Real, bounded by 60 days, and only once there is a second language.
- **The worker must know the person's language** when there is a translation. One field of the job.
- **The words stay in several crates.** A translator does not mind, since the list is made by a tool. A reviewer who wants them on one page gets it from that tool too, and next to each sentence finds the condition under which it is said. These sentences were corrected again and again over what they *mean*; that is easier where the reason is.
- **No platform can reword an engine's sentence.** The motion says that nearly none differs by platform. For a refusal, its reason then becomes `ThePlans`. For a failure of a job it needs a ruling, and there will be a real case to rule on.
- **A script gets the sentence and the reason as they are now.** Finer reasons can be added to `OperationRefusalReason` where somebody needs to match on one.

## 6. What the judge is asked to rule

1. A sentence stays beside the type that it explains. `0026` item 6, and `0030` section 5 but for the settings, stand. `0012` Deferred 2 is settled: whoever fails composes, by `told!`.
2. `OperationRefusalWords` as above, now. The two lists of reasons in the realisers go.
3. The locked setting, the setting not kept and the missing storage are said by the plan, in whole paragraphs. No clause crosses a crate.
4. `0053` writes the sentence. A typed reason may be added beside it, and never in its place.
5. `verify` accepts what stands in `told!`, and no other string of the crates without widgets.

**Revisit if** a second language is planned and its first translator cannot work from the list; if a sentence of the engine's is found that one platform must say otherwise; or if a script is found that parses a sentence because no reason tells it enough.
