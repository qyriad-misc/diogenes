# Decision 0029: A call over several things is answered thing by thing, when all of them are over; `Refused` means that nothing was done

## Status

Decided 2026-12-26; litigated (motion 17; briefs `briefs/17-for.md`, `briefs/17-against.md`). A synthesis,
nearer to the brief against. It settles `0026` "Referred" 1 and `0021` Deferred 3, replaces `0021` amendment 7,
and amends `0011` D3 (`OperationOutcome`), `0013` C10.3 (the third column, for one document that is being read) and
C11 (`OperationCompletion`).

| Point | Outcome | From |
|---|---|---|
| Shape | one answer for each thing, in the order asked; no lists of "done" and "not done" | both |
| When | after the last job that any of them started | both |
| A script's call is refused whole if one item would be | no; no `on_refusal` parameter either | against |
| "Open already" or "opened now" | a field beside the ending, not an ending | against |
| Every item refused | still the list, not `Refused` | against |
| Who guarantees one answer for each | the library: it walks the list, the app answers for one | for, simplified |
| Each answer names what it is about | yes, filled in by the library | for |
| Entries left out within a job | stay in the job's ending; one function covers both | both |
| COM `S_FALSE` | not used | both |

## Decision

### 1. The definition says what the answers are about

```rust
// diogenes-ui-model/src/operation.rs
pub struct OperationDeclaration { /* … */ pub answers: OperationAnswers }   // `new`: AsOne

/// What a caller is answered about. It is static, because a D-Bus signature, a type library
/// and an sdef state the form of an answer once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationAnswers {
    /// The call as a whole: it has one result.
    AsOne,
    /// Each value of this parameter by itself, in the order given. Also if one is given.
    ForEach { param: ParamId },
}
```

Well-formedness, two new problems:

1. `ForEach` names a parameter of this operation that is `ExistingFiles { many: true }` and is offered wherever the operation is.
2. An operation that an action of the role Open performs, and whose files are `many: true`, is `ForEach` that
   parameter. (`0021` item 1.3 has already made each a document of its own.)

The archiver: `open` is `ForEach { param: PARAM_ARCHIVE }`. `extract` is `AsOne`: one archive, one job. Compress will be
`AsOne`: many sources, one result. A selection of entries is never `ForEach`.

### 2. What the application returns

```rust
// diogenes-store/src/application.rs
pub enum OperationOutcome {
    Completed,
    AwaitsJob(JobId),
    /// Made by `OperationCall::for_each` and by nothing else.
    ForEach(OperationItemOutcomes),
    /// **Nothing was done**, and no item was looked at: the reason is in the call and not in
    /// one of the things it is about.
    Refused(OperationRefusal),
}
/// Its fields are private, so that there is always exactly one for each value given.
pub struct OperationItemOutcomes { param: ParamId, items: Vec<OperationItemOutcome> }

pub struct OperationItemOutcome {
    /// As `open_document` resolved it; `NotOpen` if no document has to do with this item, or it was closed again.
    pub document: OpenedDocument,
    pub step: OperationItemStep,
}
pub enum OperationItemStep { Done, AwaitsJob(JobId), Refused(OperationRefusal) }

impl OperationCall<'_> {
    /// Calls `each` once for every value of `param`, in order. `Err` only if the argument is not files.
    pub fn for_each(&self, param: ParamId, each: impl FnMut(&Path) -> OperationItemOutcome)
        -> Result<OperationOutcome, OperationRefusal>;
}
```

The archiver's `open` becomes one `call.for_each(PARAM_ARCHIVE, |archive| …)` around `opened`, which returns an
`OperationItemOutcome`. The special case for one file and the `reduce` over messages go.

**A document that is being read is not `Done`.** For `AlreadyOpen` with `DocumentListing::Underway { job }`, `opened`
returns `AwaitsJob(job)`. Today it returns `Completed`, and the caller hears `Done` of a file that then turns out to be
no archive.

### 3. What the caller is told

```rust
// diogenes-store/src/job_view.rs
pub enum OperationCompletion { Done, JobEnded(StoreJobEnding), ForEach(Vec<OperationItemCompletion>) }

pub struct OperationItemCompletion {
    /// What was asked for, as it was given. Filled in by the library. Its place in the list is its
    /// place in the call, which tells two equal paths apart.
    pub asked_for: DocumentLocation,
    /// `Created`: this item opened it. `AlreadyOpen`: it was open before this item was
    /// reached. It may have been closed since.
    pub document: OpenedDocument,
    pub end: OperationItemEnd,
}
pub enum OperationItemEnd { Done, JobEnded(StoreJobEnding), Refused(OperationRefusal) }

impl OperationCompletion {
    /// Was everything done that was asked for? `false` if any item was refused, or any job failed,
    /// was cancelled or left entries out. The only place that decides this.
    pub fn all_done(&self) -> bool;
}
impl OperationItemCompletion {
    /// What is missing, in words: the refusal's message; the failure and its remedy; that it was
    /// cancelled; how many entries were left out. `None` if nothing is. Every endpoint says this and not its own words.
    pub fn shortfall(&self) -> Option<String>;
    /// "done" | "incomplete" | "failed" | "cancelled" | "refused". The same word on every surface.
    pub fn status_word(&self) -> &'static str;
}
```

It is a **completion**. "Partly" is not a variant: it is read from the answers with `all_done()`. `ForEach` is returned
even if every item was refused, and for a list of one. So a caller reads one form, and `Refused` never has to be told apart from it.

### 4. The store

1. A reply waits for every job its items name. `parked` (one reply for one job) becomes parked replies, each with its
   answers so far and the number still open, and a map from a job to **all** the (reply, item) pairs that wait for it. Two callers,
   or two items of one call, can wait for one job. Ending a job touches only its own pairs (`0026` item 1).
2. What was a rule for one reply is a rule for each item: a job already over is answered at once; `listing_died_of` moves the
   item to the job that lists again; an item is filled in after `notice(JobEnded)`.
3. Closing a document cancels its listing (`0027`), so its item ends `Cancelled`. No caller is left waiting.
4. `PendingOutcome::job()` becomes `jobs() -> Vec<AwaitedJob>`, those still awaited, in the order of the items, each once.
   `AwaitedJob { job: JobId, begun_by_this_request: bool }`. A caller that loses interest cancels only those
   it began: the other listing is somebody else's.
5. **When it is not known what was done**, a new `OperationRefusalReason::AnswerLost` says so. It is the one exception to
   "nothing was done", and its documentation says that. It is used for a `ReplySlot` dropped after its operation was performed, whose
   message then ends "Look at what is open before you ask again."; and for an app whose outcome is not of the declared form
   (`ForEach` where `AsOne` is declared, or the reverse, or another parameter), which also
   writes a diagnostic. An item that names an unknown job gets this reason for itself alone. A `ReplySlot` dropped before that, still in the queue, says `NotNow` as today.
6. Without a caller (a person's gesture), each refused item is written to the diagnostics as `OperationRefused`, as a
   refusal is now. What a person sees does not change here: a failed listing is told in its document (`0020`), and a refusal
   that nobody waits for is motion 19.

### 5. No refusal of the whole call for the sake of one item

The rule for an application and for the library: **if the reason lies in the call, refuse it before anything is done; if it lies in one
item, answer it for that item and go on.** In the call: an unknown operation or parameter, a missing or mistyped argument, an empty list, a document
that is not open, the app quitting. All of these are found before `perform` already.

This holds for a script and for a person alike. The origin decides whether anyone is *asked*, never what is *done*. Nothing that was
done is undone because another item failed.

### 6. Trying again

The same call again is safe and has no rule of its own. What is open answers `AlreadyOpen` and `Done`. What had failed or was stopped is
read once more (`0020` item 1.2, `0026` item 3) and answers `AlreadyOpen` and that job's ending, since its
document is still there to say why. What had been refused is asked again.

### 7. The motion's example

`a`, `b`, `c` are archives, `notes.txt` is not, `gone.zip` does not exist. One answer, after the fifth listing:

| `asked_for` | `document` | `end` | `status_word` |
|---|---|---|---|
| `a.zip`, `b.zip`, `c.zip` | `Created` | `JobEnded(Completed { entries_left_out: 0 })` | done |
| `notes.txt` | `Created` | `JobEnded(Failed("This does not look like an archive." …))` | failed |
| `gone.zip` | `Created` | `JobEnded(Failed("A file could not be opened: …"))` | failed |

Asked again: the first three are `AlreadyOpen`, `Done`; the last two `AlreadyOpen`, `JobEnded(Failed(…))`.

### 8. How each surface says it

**The store owns what happened, `all_done`, the words and the status words. The idiom crate owns the form**: M4.C's emitter reads
`OperationDeclaration::answers`, and the plan's node for the verb says how it is told, with its reason. The endpoint copies. **No endpoint puts an
answer together out of job ends**: each gets it from `PendingOutcome`, on macOS too, by `StoreInbox::request` and a wait on
another thread, which then resumes the command on the main one.

| Surface | A `ForEach` answer | `Refused` |
|---|---|---|
| **D-Bus**, GNOME and KDE alike | a normal reply with two out-arguments: `b all_done`, `aa{sv} items`. Each item has location, status word, message, document, whether it was open before, entries left out | an error reply |
| **COM** | `S_OK` and a returned object: `AllDone`, `Count`, `Item(i)`, enumerable; each item has the same six facts. Never `S_FALSE` | `DISP_E_EXCEPTION` with `EXCEPINFO` |
| **AppleScript**, our verb | `all_done`: the result is the list of documents, in order. Otherwise a **script error**, after everything was tried: `scriptErrorString` says how many of how many were not done, then the `shortfall` of each with its file, then that the rest was done; `scriptErrorNumber` is one number of its own, from Apple's 500–10,000, stated once in the macOS rule table; the offending object is the first file that fell short | a script error with another number |
| **Command line** | everything is tried; one line on standard error for each `shortfall`; the exit status is not zero and differs from that of a refusal. The numbers are G6's | one line; its own status |

An `AsOne` answer that is not `all_done` is also an error in AppleScript and a non-zero status on the command line. How D-Bus and COM
tell of an `AsOne` job that failed is the interface ruling's.

### 9. What changes, and when

| When | What |
|---|---|
| **Now** | sections 1 to 6 for `OperationRequested`; the archiver's `open` and `opened`. Tests: the five files, and the same call again (`apps/archiver/core/tests/open.rs`); two callers for one bad file; one path twice; an item's listing done again by another backend; its document closed meanwhile; and that the 16-fold call costs no more for each file |
| **With motion 19, at the latest in M4.A** | the same answer for `Intent::OpenRequested` (see "Consequences") |
| **M4.A** | the endpoints' view of it from another thread |
| **M4.C–F** | the forms of section 8, on D-Bus and the command line |
| **M8.Win-g, M8.Mac-e** | COM; AppleScript, with the spike of Deferred 2 |

## Why

**The proposition answers a case that its own example is not.** Nothing refuses the two bad files. They are found out by jobs that end after
`perform` has returned. The store would find nothing to refuse, `PartlyDone` would list five as done, and the script would hear what it hears today:
`Done`. Both advocates found this independently, and it was run again for this ruling. What is missing is not a word for "partly" but an
answer that waits and is as fine as the question.

**Why no check of the whole call first.** This was the real dispute, for the proposing brief had sharpened "atomic" to an honest "checked whole". It
still loses:

- It cannot see what goes wrong in practice. `update` does no I/O (`0003`), so a missing file, a damaged one, a full disk and a denied
  folder all pass. A script author must handle the list in any case, and then the check adds a second way to hear the same thing.
- One operation is `ForEach` now, and its shipped policy refuses no item from a script. A parameter on every such verb, a second read-only
  form of `open_document` and a second default would be there for a case that nothing can bring about.
- It would make one call do different things for a script and a person. `0012` C7 lets the origin say who can be asked. This would extend it to
  what happens.

Its good case, four "extract here" of which one can be foreseen to fail, does not exist yet, and adding the parameter then breaks nobody. Taking
away a default would.

**Why the list even when all were refused.** Otherwise the caller of a verb has two forms to read, and which it gets depends on the *other*
items. With one rule, `Refused` says "the call was wrong" and the list says "look".

**Why the library walks the list.** The opposing brief had the store check the length of what the app returns, but by then things have been done, and there is
no true answer to give. With private fields the wrong length cannot be written.

**Why `OpenedDocument` and not a new type.** It already says exactly this (`NotOpen`, `AlreadyOpen`, `Created`), and `open_document` has just
returned it. The proposing brief's `AlreadySo` as an *ending* cannot say "it was open, was read again, and failed again", which is
what every retry of a bad file is.

**Why an AppleScript error though three are open.** An error is the only thing a script does not pass over unknowingly, and the language has it for
this very case. D-Bus and COM callers get a typed value with the flag first, because there an exception would lose the list.

## What was checked

2026-12-26.

**By experiment**, a scratch crate over the real store, the in-process host and the real zip backend, on Linux, in the tree of the day
(`RequestOrigin::Automation`, `StoreInbox::request`):

| Call | Answer today |
|---|---|
| `open` of three archives, a text file, a missing path | `Ok(Done)`; two documents then stand at `Failed` |
| the same again | `Ok(Done)` |
| the text file alone | `Ok(JobEnded(Failed("This does not look like an archive.")))` |
| the five by `Intent::OpenRequested` | `Ok(Done)` |
| **two callers in one turn, the text file** | the first: `JobEnded(Failed)`; **the second: `Done`**. In neither brief as a result; the opposing one names the cause |
| one path twice in one call | `Ok(Done)`, one document |
| an empty list | `Refused`, `BadArgument` |

So the motion's "Today … the outcome is `Refused`" is wrong for its example. That path exists only for what `opened` refuses at once.
The signatures of `for_each` and its result were compiled in a sketch with a closure that borrows the scope; the store's part was not built.

**Read at the source:**

- AppleScript has `partial result`, "a list of objects. Applies only to commands that return results for multiple objects … rarely
  supported by applications", and advises numbers from 500 to 10,000
  (<https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_control_statements.html>).
  `kOSAErrorPartialResult = 'ptlr'` is in `OSA.h`, and `NSScriptCommand.h` has setters for number, string, offending object and expected type
  and none for a partial result (both read in a mirror of the 11.3 SDK, <https://github.com/phracker/MacOSX-SDKs>).
- `S_FALSE` "when a method doesn't fail but only returns partial results" is a use Microsoft describes
  (<https://learn.microsoft.com/dotnet/standard/native-interop/preserve-sig>). .NET throws for no success code
  (<https://learn.microsoft.com/dotnet/api/system.runtime.interopservices.marshal.throwexceptionforhr>), and "there is no way to get to that
  value" through the default mapping
  (<https://learn.microsoft.com/en-us/archive/blogs/jaredpar/getting-hresults-back-from-com-interop-calls>). `IDispatch::Invoke` lists `S_OK` as its only success
  (<https://learn.microsoft.com/windows/win32/api/oaidl/nf-oaidl-idispatch-invoke>).
- MAPI is no clean precedent. Four of its property methods report partial success by `S_OK` and an array, but `GetProps` by a warning
  (<https://learn.microsoft.com/office/client-developer/outlook/mapi/handling-mapi-property-errors>), and `DeleteFolder` too. The latter does tell implementers
  to go on "as completely as possible" (<https://learn.microsoft.com/office/client-developer/outlook/mapi/imapifolder-deletefolder>).
- `gio open` starts every location, prints each error and returns 2 if there was one; `gio trash` goes on likewise and returns 1
  (<https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gio-tool-open.c>, `gio-tool-trash.c`). `unzip` exits 1 if files were skipped
  (<https://linux.die.net/man/1/unzip>).
- `org.freedesktop.Application.Open` has no out-argument
  (<https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gapplicationimpl-dbus.c>).
- D-Bus' API guidelines prefer an error reply to "a custom error code in the method's reply", so that "a reply always indicates success"; they recommend
  `a{sv}` for what may grow (<https://dbus.freedesktop.org/doc/dbus-api-design.html>). We depart from the first knowingly: an error would say that three open
  archives are a failure, and would carry the list where introspection does not describe it.
- PowerShell: an error about one of several input objects is non-terminating, and the rest go on
  (<https://learn.microsoft.com/powershell/scripting/developer/cmdlet/cmdlet-error-reporting>).

**Not established:** what the scripting of Finder, Files, Dolphin or Explorer returns when a verb for several files partly fails. Neither brief
found it, and nothing here rests on it. No COM or AppleScript endpoint was run.

**Corrections to the briefs.** *Against* quotes MAPI's `S_OK` without the warning that the same page describes first.

## What the losing side got right

- **The moment before the first effect is the only one at which nothing needs undoing.** For `open` it is worth little, since a window can be closed. For three
  unwanted folders of files it is worth something. If this goes badly, it will be there, and the design to take is the proposing brief's: a parameter
  that the library supplies to `ForEach` operations, and `for_each` in two steps, the first of which gets a `StoreView` and so can change nothing.
- **Its name for that parameter**, `if_refused: RefuseCall | SkipItem`, says what happens. "Stop" does not.
- **`Refused` must mean "nothing was done"**, and the capability belongs in the declaration, tied to a list parameter. Both adopted.
- **A script that ignores the list is still wrong**, on D-Bus and COM. True of every design here. `all_done` is put first so that it is hard to overlook.
- **A refusal should name its culprits as data.** Each does now, being one item's.

## Consequences for other areas

- **Motion 19.** This binds one point of it. `notice(OpenResolved)` drops what the app said, so `OpenRequested` answers `Done` whatever came of the files. The
  command line's bare paths come that way (`0012` C7). Whatever 19 rules about who *hears* a refusal, the store must get one `OperationItemOutcome` for each
  location from the app's one function for opens, and an `OpenRequested` with a caller is answered by the same `ForEach`. Until then its answer
  is known to be untrue, and no endpoint may rely on it.
- **The interface ruling (before M4.C).** An ordinary D-Bus caller gives up after 25 s, and the slowest of five listings decides. The job handle it
  designs must stand for a *call* with several jobs, and must yield the same items at the end.
- **`0010` D5.6** and whoever else uses `PendingOutcome::job()`: use `jobs()`, and cancel only what was begun by the request.
- **M5.B.** "Extract here" on several archives is `ForEach`, one job each. A refusal by `beside()` is one item's. It must answer Deferred 1 first.
- **M5.C.** An archive in an archive that is closed again at once answers `NotOpen`.
- **App Intents (M8.Mac-f).** `open` is not in Shortcuts. The first `ForEach` operation that is throws if not `all_done`, with AppleScript's text.
- **Roadmap and `ARCHITECTURE.md`:** the open row "What a script gets back…" is closed, and "Now" of section 9 needs a place before M4.A.

## Deferred / open

1. **A call that is refused whole if one item can be foreseen to fail.** *Settled by* M5.B, when extracting several archives becomes one call: count the reasons
   that `perform` can know beforehand and that a script can meet. If one is ordinary, add `if_refused`, with `SkipItem` as the default, so that no
   existing script changes. Until then: item by item.
2. **`partial result` in AppleScript.** *Settled by* a spike in M8.Mac-e on the hosted runner: put `'ptlr'` into the reply event of a suspended command,
   and read it with `on error … partial result r`. If it works, it carries the documents that did open. Until then the text names what fell short,
   and `documents` has the rest.
3. **Which entries a job left out.** *Settled by* M4, as a paged query about the job (`0010` D3.4), never as part of an answer. Until then: the number.
4. **A relative path in a script's `open`** is taken from *our* working folder, which is not the caller's (seen: `x.zip` becomes a document that fails). `extract` refuses a relative
   destination for that reason. *Settled by* M4.A or the interface ruling. Expected: that item is `Refused`, `BadArgument`.

## Revisit if

- A script does harm because items were done before one that could have been foreseen: Deferred 1 at once.
- Script authors are seen to ignore `all_done` on D-Bus or COM. Then an error reply for anything short of all, with the list to be asked for by the call's handle, is
  the next design.
- An operation needs an answer for each value of a parameter that is not files, or for very many values: the list is held whole in memory and sent in one reply.
- An operation is found that really can do all or nothing, such as one that commits a single `StagedRoot`. It declares a parameter with that meaning, and is `AsOne`.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: as built ("Now", and "With motion 19")

Each fills a gap, alone and without advocates.

1. **Item 2, `OperationItemOutcomes`** can still be of another call, if an app keeps one. The store compares the length with the call's, and answers `AnswerLost` as for another form.
2. **Item 4.5, an unknown job.** Said of an item there; an `AsOne` answer that names one is `AnswerLost` too. It was `NotNow`, which denies what `perform` may have done.
3. **Item 4.5, "dropped after its operation was performed".** From the moment the store begins with the request: whether the application was reached when something went wrong in between is not known either.
4. **Item 4.4, `begun_by_this_request`** stays as it is when another listing takes the place of one whose worker died. If one call names a file twice, it is `true` for the one job.
5. **Item 5, "an empty list".** An `OpenRequested` without locations asks for nothing: its answer is an empty `ForEach`, which is `all_done`. No parameter could be named as the bad one, and it was never refused.
6. **Item 3, the words.** "One item was left out.", "{n} items were left out.", as the plans have it; "This was cancelled.", followed by what was left behind, if anything.

### 2026-12-26: by 0033

7. **Item 3, `StoreJobEnding::Completed`** has a second field, the counts of the job's account. `all_done`, `shortfall` and `status_word` do not change, and a script is told the same as before until M4. **Deferred 3** starts from
   `StoreView::job_account` (0033 section 3 and "Consequences"). Not built: roadmap M3.M.

### 2026-12-27: by 0044, as built by M4.J

8. **Item 1.** A second way to a `ForEach` answer: an operation that is `AsOne` and is given files is answered for each of them. The store makes these items itself; `for_each` stays the only maker of `OperationItemOutcomes`.
9. **Deferred 4** is settled for `extract`: a relative path is that item's refusal, `BadSubject`. For `open` it is still M4.A's.

### 2026-12-27: by 0066 (built on 2027-01-01: M4.L)

10. **Deferred 4** is settled for `open` too: a relative path in an `OpenRequested`, from whomever, is that item's `BadSubject`, "Give the whole path", before anything is asked (0066 section 3). Amendment 9's last sentence is history.

### 2026-12-31: by 0070 (built on 2027-01-01: roadmap M3.AN)

11. **Amendment 6, "“This was cancelled.”, followed by what was left behind, if anything":** between the two stands what was finished and is still there, if there is any or if nobody can know: "3 items were finished before this stopped, and were not removed." A failure says it after its remedy. `status_word` and `all_done` do not change (0070 section 3).
