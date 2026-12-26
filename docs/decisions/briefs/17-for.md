# Motion 17, brief FOR: a call over several things is checked whole, and then answered thing by thing

**Position.** When a call over several things did some of them, the caller gets a list with one answer for each thing, in the order asked, and `Refused` goes back to meaning only "nothing was done". A script's call is checked as a whole before its first effect and refused whole if the check finds anything wrong, unless the caller said to skip what cannot be done; nothing is ever rolled back. The central definition owns this meaning and each platform's plan owns its encoding, two of which the strawman had wrong or unproven.

Sources were read on 2026-12-26. No platform endpoint was run, and the sketches were not compiled.

## The defect is larger than the motion says

The motion says that the five-file script gets `Refused`. By the code it gets **`Completed`**. In `apps/archiver/core/src/application.rs`, `open` calls `opened` for each file, which answers `AwaitsJob` for every `DocumentLocation::File` it creates. That a file is missing, or is no archive, is learned by its `List` job later. `open` drops every `AwaitsJob`, finds no refusal, and returns `Completed`. This is what `0021` Deferred 3 prescribes for now.

So there are two wrong answers today:

| What went wrong | Known | Script hears | True? |
|---|---|---|---|
| missing, or not an archive | when the job reads it | `Completed` | no: two failed |
| the app refuses one (such as `ExtractSmart` today) | in `perform` | `Refused` | no: the others were done |

An outcome that only repairs the second leaves the motion's own example unanswered.

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| `PartlyDone { done, not_done }` returned by the app | the app returns `AwaitsEach`; the caller gets `EachEnded(Vec<…>)` | when `perform` returns, nobody knows yet whether it will be partly done. "Partly" is *read from* the answers |
| two lists | one list, in the order asked | two lists lose the order, and which of two equal arguments is meant |
| atomic by default | **checked whole** by default | a file's fitness is known only by reading it, and `update` does no I/O (`0003`). "Atomic" would promise what we cannot do |
| `on_refusal: Stop \| Continue` | `if_refused: RefuseCall \| SkipItem` | "Stop" suggests stopping in the middle |
| `may_end_partly: bool` | `answers: OperationAnswers::ForEach { param }` | says which list the answers are about |
| COM `S_FALSE` | `S_OK` and a result object | `S_FALSE` does not reach late-bound scripts (below) |

What stays is the proposition's core: a typed list, a script that is refused before anything happens, a caller who can choose otherwise, and a mapping stated in each plan.

## The types

```rust
// diogenes-ui-model: part of OperationDeclaration
pub enum OperationAnswers {
    /// One answer for the call.
    AsOne,
    /// One for each value of this parameter. Well-formedness: it is declared, and is
    /// `ExistingFiles { many: true }`.
    ForEach { param: ParamId },
}

// diogenes-store/src/application.rs: what the app returns
pub enum OperationOutcome {
    Completed,
    AwaitsJob(JobId),
    /// One for each thing asked for, in that order. The library waits for every job named.
    AwaitsEach(Vec<OperationItemStart>),
    /// **Nothing was done.**
    Refused(OperationRefusal),
}
pub enum OperationItemStart {
    Done { document: Option<DocumentId> },
    /// It was so before this call: the archive was open already.
    AlreadySo { document: Option<DocumentId> },
    Awaits { job: JobId, document: Option<DocumentId> },
    /// Only under `SkipItem`.
    Refused(OperationRefusal),
}

// diogenes-store/src/job_view.rs: what a caller is told
pub enum OperationCompletion {
    Done,
    JobEnded(StoreJobEnding),
    EachEnded(Vec<OperationItemAnswer>),
}
pub struct OperationItemAnswer {
    /// The place in the caller's list, so that two equal paths can be told apart.
    pub index: usize,
    pub item: PathBuf,
    pub document: Option<DocumentId>,
    pub ending: OperationItemEnding,
}
pub enum OperationItemEnding { Done, AlreadySo, JobEnded(StoreJobEnding), Refused(OperationRefusal) }

impl OperationCompletion {
    /// Was all of it done? `false` if an item was refused, or a job failed, was cancelled
    /// or left entries out. The one place that decides this, for all four endpoints.
    pub fn is_whole(&self) -> bool;
}

/// Supplied by the library to every `ForEach` operation that is scripted.
/// A script's default is `RefuseCall`. A person's gesture is always `SkipItem`.
pub enum OperationIfRefused { RefuseCall, SkipItem }
```

`OperationRefusal` gains `items: Vec<OperationItemRefusal>` (index, item, reason, message), so that a refusal of the call names every culprit as data and not in one joined `String`. `PendingOutcome::job()` becomes `jobs()`.

**The check needs no fifth method on `StoreApplication`.** `perform` works in two steps:

```rust
let planned = call.for_each(PARAM_ARCHIVE, |path| can_open(scope.view(), path, call.origin))?;
Ok(OperationOutcome::AwaitsEach(planned.start(|open| begin(open, scope))))
```

The first closure gets a `StoreView`, so it can change nothing. `for_each` returns `Err` for the whole call under `RefuseCall`, and keeps the refused items in their places under `SkipItem`. An app therefore has no way to begin the third before it has looked at the fifth. It needs one addition: `open_document` decides and creates in one call today, so the view needs a read-only form that only decides.

### Is it a third thing, a completion or a refusal?

**A completion.** The code already has the principle: "a job that failed is a completed *request*: read the ending" (`OperationCompletion::JobEnded`). `Refused` is documented as "It was not done", and that sentence becomes true again. If every item is refused, the answer is `Refused`, also under `SkipItem`, because nothing was done.

### Entries are not items

`extract` of 100,000 entries does not answer with 100,000 records. `0013` C11 already rules that a job says `entries_left_out: u64`, and the job's events say which. I keep that. `is_whole()` covers both forms, so an extraction that left three entries out and an open that lost two files take the same "not all of it" path on each surface.

## Worked example 1: the motion's five archives

`a`, `b`, `c` are good; `notes.txt` is no archive; `gone.zip` does not exist. The check passes, since no path is wrong by itself. Five listings start, and the reply waits for all five (this settles `0021` Deferred 3):

```
0 a.zip     JobEnded(Completed { entries_left_out: 0 })
1 b.zip     JobEnded(Completed { entries_left_out: 0 })
2 c.zip     JobEnded(Completed { entries_left_out: 0 })
3 notes.txt JobEnded(Failed("…is not an archive…"))
4 gone.zip  JobEnded(Failed("…does not exist…"))
```

| Surface | What the script sees |
|---|---|
| **macOS**, AppleScript | an `error` whose text names the two and whose `partial result` lists the three documents |
| **Windows**, `IDispatch` | `S_OK` and a result object: `$r.IsWhole` is false, `$r.Items` has five |
| **GNOME and KDE**, D-Bus | a normal method return: `(b whole, a(…) items)` |
| **Command line** | one line on standard error for each failure, and a non-zero status |

**The script tries again.** `a`, `b` and `c` are `AlreadySo`, with their documents. The other two are read afresh, because the archiver lists an open document again if its listing had failed (`0020` item 1, in `opened`). A retry is safe, repeats only what failed, and tells "already open" from "opened now".

**A person** who picks these five gets five documents. The two failures are told where `0020` puts them, in the document that could not be read.

## Worked example 2: extracting four archives beside themselves

A script asks for "extract here" on four archives, once M5.B lets a script say so. The fourth is open and was shared with the app as a single file, without its folder; `beside()` refuses that today (`DocumentReach::SingleFileGrant`).

- **Default.** The check finds it. `Refused`, with `items[3]`. **No folder was made.** The script gives a destination and calls again.
- **`SkipItem`.** Three jobs run, and the fourth answer is `Refused`.
- **Then one of the three has a damaged entry.** Its answer is `Completed { entries_left_out: 1 }`, so `is_whole()` is false. What was extracted stays.

macOS raises an error with the refusal's text; COM returns `DISP_E_EXCEPTION` with `EXCEPINFO`; D-Bus returns an error reply on both desktops. A refusal is an error everywhere, because nothing was done. The grant is a matter of sandboxed desktops; elsewhere the same path serves any refusal that `perform` can foresee.

This is where the default earns its place. Three unwanted windows can be closed. Three unwanted folders of files must be found first.

## Each surface's convention, checked

**AppleScript.** Apple documents the parameter for exactly this: "If results for some, but not all, of the objects specified in the command are available, you can include them in the partial result parameter. This is rarely supported by applications" ([control statements](https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_control_statements.html)). `kOSAErrorPartialResult` exists and is `'ptlr'` ([`OSA.h`, a mirror of the 11.3 SDK](https://raw.githubusercontent.com/phracker/MacOSX-SDKs/master/MacOSX11.3.sdk/System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/OpenScripting.framework/Versions/A/Headers/OSA.h)). An error is right here: a script without `try` stops instead of going on with three of five.
*A gap:* `NSScriptCommand` has properties for the error's number, text, offending object and expected type, and **none for a partial result** (`NSScriptCommand.h`, same mirror). It would have to be put into the reply event by hand, and our verbs are suspended when they answer. That needs a spike in M8.Mac-e. If it fails, the error's text still names the two, and `documents` shows the three.

**COM.** Microsoft does describe the strawman's use: "some methods might return the value `S_FALSE` when a method doesn't fail but only returns partial results" ([PreserveSig](https://learn.microsoft.com/dotnet/standard/native-interop/preserve-sig)). It is wrong for *us*. Our surface is `IDispatch` (`0005`), whose `Invoke` documents `S_OK` as its only success ([Invoke](https://learn.microsoft.com/windows/win32/api/oaidl/nf-oaidl-idispatch-invoke)), and .NET's translation of an `HRESULT` into an exception passes over every success code ([ThrowExceptionForHR](https://learn.microsoft.com/dotnet/api/system.runtime.interopservices.marshal.throwexceptionforhr)). A PowerShell author would see plain success. The shell has the same split: `IFileOperation::PerformOperations` can return success for an operation that was stopped, and `GetAnyOperationsAborted` has to be asked ([docs](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperation-getanyoperationsaborted)). We put that flag in the returned object, in plain sight.

**D-Bus.** There is no convention to follow. `org.freedesktop.Application.Open` takes a list and has no out-argument ([GLib](https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gapplicationimpl-dbus.c)); `org.freedesktop.FileManager1` is the same ([spec](https://www.freedesktop.org/wiki/Specifications/file-manager-interface/)). A normal return carries typed data that introspection describes, so `whole` comes first there.

**Command line.** `gio open` starts every location, prints one error for each that failed, and exits 2 if any did ([source](https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gio-tool-open.c)). `unzip` exits 1 when files were skipped but the rest was processed ([man page](https://linux.die.net/man/1/unzip)). `xdg-open` has codes for a missing file and a failed action ([man page](https://portland.freedesktop.org/doc/xdg-open.html)), and `Start-Process` returns nothing by default ([docs](https://learn.microsoft.com/powershell/module/microsoft.powershell.management/start-process)). Which number we use is G6's to say.

**Who owns the mapping.** The store owns what happened and `is_whole()`. Each plan has one node per `ForEach` operation that says how it is told. The endpoint copies and decides nothing.

I did not establish what the scripting surfaces of Finder and Explorer return when a multi-file verb partly fails, and nothing here rests on it.

## Objections

**"The two defaults disagree: one bad path refuses all five, but a missing file does not."** They differ by *when* a thing is known, and the answer says which it was: `Refused` means nothing happened, a list means look at it. The check costs a script nothing, because nothing had begun. Dropping it would throw away the one moment at which nothing needs undoing.

**"Then make `open` truly atomic, and close the three again."** A person may be working in one of those windows by then. For `extract` it would mean deleting files that the job had committed. And a retry is already safe.

**"The usual tools carry on. `gio open` does."** So do we, for what is learned by trying. For what is known beforehand, PowerShell's guidance is that an error about one input object should not end the rest ([cmdlet errors](https://learn.microsoft.com/powershell/scripting/developer/cmdlet/cmdlet-error-reporting)), and I grant that this is the strongest precedent against the default. But it has an error stream beside the results, and three of our four surfaces have one reply. `SkipItem` gives that behaviour in one word.

**"An unattended job already skips"** (`0008`: `Ask` resolves as `Skip`). Yes, in the middle of a job, where stopping would leave half of it done as well. That is reported by `entries_left_out`. The check comes before any job.

**"A script that ignores the list is still wrong."** On D-Bus and COM, yes. A D-Bus error "may have any arguments" ([spec](https://dbus.freedesktop.org/doc/dbus-specification.html)), so a list could ride in one, but introspection does not describe them, and an exception would say that the call failed when three archives are open. AppleScript and the command line do stop such a caller.

## What it costs

- One more variant for every endpoint to match, and a node in four plans.
- `open_document` has to be split into deciding and doing.
- A reply that waits for the slowest of five listings. Ordinary D-Bus callers give up after 25 s, which the roadmap already names for every job verb; the job handle it asks for must now carry several jobs.
- A parameter that every such verb has and few will use.
- A script may meet `EachEnded` without having asked for `SkipItem`. The dictionary's text must say so.

They are worth paying because each lands once, in the library, while today's cost lands in every script and cannot be seen from it.

## When

- **Now:** `OperationAnswers`, `AwaitsEach`, `EachEnded`, `for_each`, and the archiver's `open`. `0021` Deferred 3 and amendment 7 end.
- **M4.A:** the reply waits for all; `jobs()`; `if_refused` accepted on `OperationRequested`. Tests: the five files, then the same call again.
- **M4.C to M4.F, M8:** the four encodings, and the AppleScript spike.
- **Waits:** naming the entries that were left out. Compress is one job with one result, so it stays `AsOne`.

**I would concede** the default (`SkipItem` for scripts too) before I conceded the list, the order, the `AlreadySo`, or that `Refused` means nothing was done.
