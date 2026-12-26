# Brief 17, against: answer item by item, and wait for the answer

**Position.** The proposition gives a name to files that are *refused*, but the two bad files in the motion's own example are not
refused by anything: they are found out by their listing jobs, after `perform` has returned, so `PartlyDone` would report all
five as done and the atomic check would pass all five. The better design is that an operation over a list **always answers with
one outcome per item, in the order asked, and the answer waits for every item's job**; `Refused` then means only "nothing was
tried". There is no atomic default, because the store cannot keep that promise, and entries inside one job stay in
that job's own ending, where 0013 C11 already put them.

## 1. What the code does with the motion's example

I ran the archiver headless (real store, real workers, scratch crate, 2026-12-26) and sent the `open` operation with
`RequestOrigin::Automation`, through `StoreInbox::request`, for three corpus zips, a text file and `/nowhere/gone.zip`:

```
designed verb:         answer = Some(Ok(Done))
   deflate.zip, dup.zip, empty.zip -> Complete
   notes.txt         -> Failed { … "This does not look like an archive." … }
   /nowhere/gone.zip -> Failed { … "A file could not be opened: No such file or directory …" … }
again:                 answer = Some(Ok(Done))
Intent::OpenRequested: answer = Some(Ok(Done))
```

So the motion's "Today … the outcome is `Refused`" does not hold for its own example. The script is told **`Done`**. The refusal of 0021
amendment 7 is reached only when `opened()` refuses synchronously: a policy that wants smart extract or a question, or a nested archive
(`apps/archiver/core/src/application.rs`). The standard policy sends an automation's file to `Browse`, which is not refused.

This is by design. `update` does "No I/O", and the store crate denies `std::fs` (0003 D1, D2). Whether a
file exists or is an archive is known only to a job. Two things follow:

- **`PartlyDone { done, not_done }` cannot be filled in when `perform` returns it.** `not_done` holds `OperationRefusal`s,
  and here there are none. The two failures are `JobEnd`s that have not happened yet.
- **"The store checks every item before it does any" is not implementable for `open`** as the store is ruled. A checking job
  first would have to read each archive, then list it again, and the file can change in between.

The last line of the output matters too. `Intent::OpenRequested`, which 0006 amendment 11 assigns to AppleScript's standard `open`,
returns `Completed` whatever became of the files (unless the app is quitting): the loop in `state.rs` discards what the app said, because `notice` returns nothing. A new
variant of `perform`'s result does not reach it.

## 2. The alternative

**One sentence: an operation that takes a list answers with a list.**

```rust
// diogenes-ui-model/src/operation.rs
pub enum OperationAnswer {
    /// One answer for the call. The default.
    Whole,
    /// One answer for each element of this parameter, in its order.
    /// Well-formed only for `ExistingFiles { many: true }`.
    ItemByItem { param: ParamId },
}
// OperationDeclaration gains `pub answer: OperationAnswer`

// diogenes-store/src/application.rs: what the app returns from `perform`
pub enum OperationOutcome {
    Completed,
    AwaitsJob(JobId),
    /// Nothing was done and no item was tried: undeclared, a bad argument, the app is quitting.
    Refused(OperationRefusal),
    /// Exactly one for each element of the declared parameter. The store checks the length.
    ItemByItem(Vec<OperationItemOutcome>),
}
pub struct OperationItemOutcome { pub subject: OperationItemSubject, pub step: OperationItemStep }
pub enum OperationItemSubject {
    /// This call made it.
    NewDocument(DocumentId),
    /// It was open before this call.
    KnownDocument(DocumentId),
    NoDocument,
}
pub enum OperationItemStep { Completed, AwaitsJob(JobId), Refused(OperationRefusal) }

// diogenes-store/src/job_view.rs: what the caller gets
pub enum OperationCompletion {
    Done,
    JobEnded(StoreJobEnding),
    ItemByItem(Vec<OperationItemCompletion>),
}
pub struct OperationItemCompletion { pub subject: OperationItemSubject, pub end: OperationItemEnd }
pub enum OperationItemEnd { Done, JobEnded(StoreJobEnding), Refused(OperationRefusal) }
impl OperationCompletion {
    /// Every item is `Done`, or `Completed { entries_left_out: 0 }`. The one definition of
    /// "all went well"; no endpoint works it out for itself.
    pub fn is_unqualified(&self) -> bool;
}
```

**The store** parks the reply until the last awaited job ends. Today `parked` is `BTreeMap<JobId, ReplySlot>`, one reply for
one job; it becomes a reply with the set of jobs it still needs, and a job can be awaited by more than one reply. The existing
re-listing with another backend (`reply.awaits(instead)`) carries over for each item. This settles 0021
Deferred 3: a scripted `open` of several waits for all the listings, exactly as `open` of one waits for its one.

**Both routes give the same answer.** The app's one function for opens (0013 C10.3) returns an `OperationItemOutcome`.
`OpenResolved` becomes a method that returns it, instead of a notice that cannot, and `OpenRequested` collects the results.
This amends 0013 C10 and overlaps with 0026's third referral. I name the conflict because any honest answer for AppleScript's
`open` has to cross it, the proposition's included.

**In the archiver** the change makes `open` shorter:

```rust
fn open(call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> Result<OperationOutcome, OperationRefusal> {
    let archives = call.arguments.files(PARAM_ARCHIVE)?;
    Ok(OperationOutcome::ItemByItem(archives.iter().map(|archive| {
        let location = DocumentLocation::File(archive.clone());
        let resolution = scope.open_document(location.clone(), call.origin, None);
        opened(&location, call.origin, resolution, scope)
    }).collect()))
}
```

No `reduce` that glues sentences together, and no special case for one file.

**A retry** needs no new rule. `open_document` already finds what is open. The second call answers `KnownDocument` + `Done` for the
three and tries the two again. "Is it open?" and "did I open it?" are separate fields because they are separate facts. (An
archive still being listed for somebody else should answer `AwaitsJob` with that job; today it answers `Completed`.)

**Entries within a job are not items.** `extract` of a selection, and later Compress, are one job and one result. Their partial success
is `StoreJobEnding::Completed { entries_left_out }`, already documented as "0 is an unqualified success; anything else must
not be shown or reported as a plain one". They stay `Whole`. If a script needs to know *which* entries, that is a paged query about the job,
as 0010 D3.4 requires of any reply that lists entries. It should be put to M4.

## 3. Four failure scenarios

**A. GNOME and KDE, five paths over D-Bus.** *Proposition:* the check passes, and the caller gets a plain completion, or `done`
with five entries. Two windows show an error page. *Alternative:* five answers; the fourth and fifth are `JobEnded(Failed(…))` with
the messages printed above.

**B. Windows, PowerShell through COM.** *Proposition:* `S_FALSE` with an out collection. `S_FALSE` is a success code
([Microsoft](https://learn.microsoft.com/windows/win32/learnwin32/error-handling-in-com)), and .NET's interop hides it: "because
the CLR disregards this value there is no way to get to that value via this method"
([J. Parsons, Microsoft](https://learn.microsoft.com/en-us/archive/blogs/jaredpar/getting-hresults-back-from-com-interop-calls)).
The signal is lost for the callers a scripting surface is for. *Alternative:* the method's ordinary return value is a collection with
`AllDone`, so nothing depends on the HRESULT.

**C. macOS, AppleScript.** *Proposition:* an error with `partial result`. The parameter is real, and so is the constant:
`kOSAErrorPartialResult = 'ptlr'`
([OSA.h](https://github.com/phracker/MacOSX-SDKs/blob/master/MacOSX11.3.sdk/System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/OpenScripting.framework/Versions/A/Headers/OSA.h)).
But Apple says twice that it "is rarely supported by applications"
([Language Guide](https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_control_statements.html)),
and 0006 D5.3 puts us on `NSScriptCommand`, whose documented error properties are the number, the string, the offending object and the
expected type ([Apple](https://developer.apple.com/documentation/foundation/nsscriptcommand)). There is none for a partial result.
Whether one can be put into the reply some other way I do not know; it would need a spike. *Alternative:* does not
depend on it (section 4).

**D. Any platform, extracting 100,000 selected entries, 3 of them unreadable.** *Proposition:* `PartlyDone` is "typed by the
operation's list parameter", which here is the selection, so `done` has 99,997 elements. The store passes a selection on as ranges
because extracting "costs the same whatever is selected" (`application.rs`, for 0003 D1.3), and per-entry results are deliberately kept
out of it. It would also be a second report of what `entries_left_out: 3` says. *Alternative:* one job, one ending, one number.

## 4. How each surface says it

What was done is decided centrally, by the types above. The *encoding* is each idiom crate's: an emitter reads
`OperationAnswer::ItemByItem` and writes the signature into the plan, with its `because`. This works because the
shape is **static**. D-Bus introspection, a type library and an sdef declare a method's result once. An outcome that is
sometimes nothing and sometimes two lists has to be declared as the two lists anyway, so the proposition's `Completed` and
`PartlyDone` would share one wire form. The alternative says so in the type.

| Surface | Answer | Ground |
|---|---|---|
| D-Bus (GNOME, KDE) | a normal reply `aa{sv}`: one dictionary per item (path, status, document, message). An error reply only for `Refused` | An error reply means that "an 'exception' has been thrown" ([spec](https://dbus.freedesktop.org/doc/dbus-specification.html)). The [API guidelines](https://dbus.freedesktop.org/doc/dbus-api-design.html) want calls that take many items in one round trip, and `a{sv}` for extensibility |
| COM | `S_OK` and a returned collection: `Count`, `Item(i)`, `AllDone` | MAPI property methods "report partial success by returning S_OK and placing error information in" an array ([Microsoft](https://learn.microsoft.com/office/client-developer/outlook/mapi/handling-mapi-property-errors)) |
| AppleScript | everything is tried; if `is_unqualified()` is false, then a script error whose text names each file that failed and why, with the first as offending object. What opened is in `documents` | the setters `NSScriptCommand` has; an unhandled error is how a script learns anything |
| Command line | everything is tried; one line on stderr for each failure; non-zero at the end | `gio open` does exactly this: it launches every argument, prints each error and ends with `return success ? 0 : 2` ([source](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gio-tool-open.c)). `gio trash` goes on in the same way |

`org.freedesktop.Application.Open` has no out-arguments at all
([spec](https://specifications.freedesktop.org/desktop-entry-spec/latest/dbus.html)), so only our designed verb can say any of this.
`xdg-open` documents exit code 4, "At least one file or URL could not be opened". `open(1)`'s
[manual](https://keith.github.io/xcode-man-pages/open.1.html) says nothing of exit status. I did not establish what the scripting of
Finder, Dolphin or Explorer does.

## 5. Why not atomic by default, even where it could be had

- **The precedents I found go on.** `gio open` and `gio trash` do. MAPI tells implementers to "perform the operation as
  completely as possible" and not to "stop the operation prematurely"
  ([Microsoft](https://learn.microsoft.com/office/client-developer/outlook/mapi/imapifolder-deletefolder)).
- **It ties the meaning of a verb to who asks.** The same `open` with the same five files would open three windows for a person
  and none for a script. Origin may rightly decide whether anyone is *asked* (0012 C7); here it would decide what is *done*.
- **A promise that is sometimes kept is worse than none.** Callers would write no recovery for "nothing was done" and be wrong
  whenever a job fails in the middle.

A real all-or-nothing belongs to an operation that can deliver it, such as an extraction that commits as one `StagedRoot`
(0008 §4). It would be declared there, as a parameter with that meaning.

## 6. What the proposition gets right, and what mine costs

**Conceded.** `Refused` for a call that opened things states the wrong intent. The outcome must be typed, not a sentence.
The capability belongs in the declaration, checked for a list parameter. The plan should own the mapping. And refusing the whole call
before anything is done is right for what the store *can* check, which is what `Refused` keeps.

**Costs.**
- A caller of a D-Bus or COM verb who ignores the reply does not learn of a failure. The D-Bus guidelines also prefer an
  error reply to an error code in a reply, so that "a reply always indicates success". I read that as a rule for the call as a
  whole: an error reply would tell the caller that three open windows are a failure. The proposition's two lists in a reply have the same cost.
- Waiting for all the listings makes a long call longer, and D-Bus callers give up after 25 s by default (0010). `open` of one
  large archive already has that problem; the interface ruling before M4.C must solve it with a job handle. Items that
  each name their job fit that; `AwaitsJob(first)` does not.
- `open` of one file from a script answers with a list of one.

## 7. What to rule

1. `ItemByItem` is a third thing, neither a completion nor a refusal. `Refused` means that nothing was tried.
2. No atomic default, and no `on_refusal` parameter.
3. Items carry `NewDocument` or `KnownDocument`; the reply waits for every item's job.
4. The encodings of section 4, owned by the idiom crates. A spike in M8.Mac-e may add `partial result` if it can be had.
5. **Now:** the types, the parking, the archiver's `open`, and `OpenRequested` returning what the app said. The present answer is `Done`
   for two files that failed, so it should not wait. **M4.A–C:** the endpoints and emitters. **Waits:** which entries a job left out,
   as a paged query.

The test that decides between the designs is the motion's first sentence: three archives, a text file, a missing path.
