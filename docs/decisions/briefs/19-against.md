# Brief against motion 19: a refusal is told where a failure of the same work is told

**Position.** The proposition is right that a refusal must be an answer and that the store must route it, but it then builds a second channel to the person, with its own words and its own surfaces, for something that the person cannot tell from a failed job.
That channel is silent unless the author remembered to declare a message, cannot say which file or why, contradicts the KDE and Windows plans as checked in, and leaves out refusals whose input has no `RequestOrigin`.
I champion one alternative: `notice` answers with the item outcome that `0029` already requires; the store hears every refusal in one function; and an attended refusal without a caller is shown **in the place, form and grouping that the plan already gives to a failed job of the same operation**, in the refusal's own words.

## What the proposition gets right

- **An answer, not a scope method.** `0011` uses a call where an answer is wanted. `scope.refuse(…)` could be forgotten, or called beside a job that was started.
- **The store decides who hears it**, and the log always does.
- **`refused_open` goes.**
- **On macOS its alert has Apple behind it:** "Use an alert — not a notification — to display an error message" ([HIG, Notifications](https://developer.apple.com/design/human-interface-guidelines/notifications)). Our macOS plan has a failed job in the progress window instead. If the judge prefers an alert there, both kinds of bad news should get it, by one change to the plan.

## What is wrong with it

### 1. To the person there is only one event

Someone presses "Extract Here" and gets no files. `update` does no I/O (`0003`), so a missing file, a damaged archive or a read-only folder is found by a **job** and arrives as `StoreJobEnding::Failed`. Only what the app knows from its own state arrives as a refusal. Which of the two it was is a fact about our threads.

The motion says that "a message with no window is a new place for each plan". Since `0027` and the M2 plan packages, that is no longer so. All four plans say where the bad end of work without a window is told:

| | A failed job without a window, in `crates/diogenes-plan/src` today | The proposition, for a refusal |
|---|---|---|
| GNOME | a notification with sentence and reason; if notifications do not last, `JobsWindow`, which "stays with that row" (`gnome.rs`) | a notification; no provision for a session where it does not last |
| KDE | `KMessageBox::error` with `what` and `remedy`, "because KDE's own window closes without a word" (`KdeJobEndingsPlan`) | a notification |
| macOS | the row stays in `ProgressWindow`, which can then be closed; besides, a notification if the app is not active | an alert |
| Windows | the row stays in `ProgressFrame`, with a red taskbar button. An `AppNotification` **only** for an end with nothing more to tell; one with more "is not said twice" (`windows.rs`) | a toast |

So on Windows the proposition uses for bad news the one surface that our plan reserves for good news. Microsoft's test for an "action failure notification" is a problem "not related to the current user activity", which users can "freely ignore" ([Error Messages](https://learn.microsoft.com/en-us/windows/win32/uxguide/mess-error), an older guide). A verb pressed a moment ago is neither.

First-party practice points the same way. Ark, which serves Dolphin's "Extract here", registers a job with `KIO::getJobTracker()` and reports a failure with a parentless `KMessageBox::error` ([batchextract.cpp](https://github.com/KDE/ark/blob/master/app/batchextract.cpp)). GNOME Files, when there is not enough space to extract, calls `run_dialog` and aborts the job ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c)). I did not establish what Finder or Explorer show for a failed third-party verb.

### 2. The message cannot be chosen, and cannot say what happened

The proposition shows a message "where … the definition declares a message for it".

- **For what?** `OperationRefusal` has an operation, a reason and a string. It has no `MessageKey` and no arguments. In the archiver nearly every refusal is `NotNow`: a nested archive, a folder that was not shared, a listing still under way. A message looked up by operation and reason would have to be true of all of them, so it could only say "This could not be done."
- **The real sentence may not go inside it.** `0015` D2.5: "An argument in a message is a value, never a sentence."
- **If it is not declared, nothing is shown.** The motion's own complaint, that a refused "Extract Here" "leaves no trace", becomes a log line that this person will not read. The careless case is the silent one. `0027` kept a principle from its losing side that applies here: "The careless answer should be the safe one."

### 3. `RequestOrigin` is the wrong key, and `Refused` too small an answer

- `StoreNotice::QuestionChosen` and `JobEnded` have no `RequestOrigin`. The store knows an *attendance* for every notice (`0013` C9's table), and that is the fact wanted here.
- The proposition's list (a file manager's verb, a drop, a launch argument) leaves out Recents, the platform's open panel and the clipboard, which `RequestOrigin::attendance` calls `Attended`.
- `0029` binds this motion: for `OpenResolved` "the store must get one `OperationItemOutcome` for each location". `NoticeOutcome { Heard, Refused }` cannot carry `AwaitsJob` or the document, so a caller of `OpenRequested` would still be told `Done` too early. The strawman predates that ruling; its signature cannot stand.

## The alternative

### The seam

```rust
// crates/diogenes-store/src/application.rs
fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer;

/// What the app did about it.
#[must_use]
pub enum NoticeAnswer {
    /// The notice asked for nothing that could be refused.
    Nothing,
    /// It asked for something, and this came of it. Always so for `OpenResolved`; also for a
    /// `QuestionChosen` or `JobEnded` on which the app carries a request on.
    Item(OperationItemOutcome),            // 0029: { document, step: Done | AwaitsJob | Refused }
}

pub struct OperationRefusal {
    pub operation: OperationId,            // whose work it would have been: `extract`, not `open`
    pub reason: OperationRefusalReason,
    /// What it was to be done to. The title names it; `message` says the rest.
    pub about: Option<DocumentLocation>,
    pub message: String,
}
```

`Nothing` in answer to `OpenResolved` is a bug in the app. As in `0029` item 4.5, that item becomes `Refused(AnswerLost)`, with a diagnostic. The archiver's `opened` already serves both `perform` and `notice`; its arm becomes `NoticeAnswer::Item(opened(…))`.

### One place where the store hears a refusal

```rust
// Every refusal passes here: from `perform`, from `notice`, and the library's own.
fn hear(&mut self, refusal: OperationRefusal, attendance: RequestAttendance, has_caller: bool) {
    self.diagnostics.write(StoreDiagnostic::OperationRefused(refusal.clone()));
    if !has_caller && attendance == RequestAttendance::Attended {
        self.refused.push(StoreRefusedRequest { request: self.request, refusal });
    }
}

// job_view.rs: what a view is handed
pub struct StoreRefusedRequest { pub request: OpenRequestNumber, pub refusal: OperationRefusal }

impl<'a> StoreView<'a> {
    /// Requests of a person that came to nothing and that no caller was told of. Kept as ended
    /// jobs with something to tell are: until a sink has seen them, then the latest
    /// `StoreTuning::ended_jobs_kept`.
    pub fn refused_requests(&self) -> impl Iterator<Item = &'a StoreRefusedRequest>;
}
```

It is **not** a job: it has no `JobId`, no progress and no Cancel, keeps no process alive and holds up no logout. It shares only the way its end is told.

### Who hears it

| Request | A caller waits | None waits |
|---|---|---|
| `FileManager`, `OpenPanel`, `Recents`, `Restoration`, `DragAndDrop`, `Clipboard` | the caller, by `0029`; log | **the person**; log |
| `Automation` | the caller; log | log |
| `QuestionChosen` | – | **the person**; log |
| `JobEnded` | the parked caller; log | by the attendance that the job inherited; log |

This is `attendance()` and nothing else, so an origin added later has its answer already. An `Invoked` action is attended too, so the same line would settle `0011` Deferred 1. A judge who wants to keep that apart can exclude it here.

### What the person sees

**One rule for all four plans, and no new node:** a refused request is told as a failed job of `refusal.operation` is told.

- The title is the plan's `ended.failed`, which exists where the plan has such a title: GNOME's is "{activity} “{archive}” Has Failed". The text below it is `refusal.message`, through `legible_text` (`0020` item 6).
- If a window of the `about` document is open, that window shows it (`with_window`). Otherwise `without_window` / `without_frame`, with GNOME's condition for notifications that do not last.
- **Refusals with one `request` number are told together**: one notification or box with a line for each, or rows in one window.

The words are the refusal's own. A declared message is not involved, just as `JobFailure`'s words are not declared. They must then meet `0026` item 6: written for whoever pressed the verb, with a remedy they can carry out. **Today's do not:** `opened` says "roadmap package M5.B". That is a cost of this design, and the sentences must be rewritten before anybody sees them.

## Where the proposition fails and this does not

These can happen once M5.B offers the extracting opens; under `OpenDispositionPolicy::STANDARD` a file manager's open only browses.

**A. GNOME in a Flatpak: one cause, two stories.** The document portal gave us `report.zip` alone, and "Extract Here" is asked for.
- *It is not open.* No reach is known, so a job starts. The portal refuses `mkdir` with `EPERM` (`0010`), so the job cannot do its work and its end is told by a notification that names the archive and the reason.
- *It is open.* `beside()` knows of `SingleFileGrant` and refuses at once: "Only “report.zip” itself was shared with this app … Choose where to extract to."

Under the proposition the second person gets a generic declared sentence, or nothing if none was declared, although the app knew *more* here and had a remedy ready. Under mine both get the same title, and the second gets that sentence, in the window that is open. (Read from the code and from `0010`'s portal experiment; not run end to end.)

**B. KDE: the refusal after the question.** M5.B lets the policy say `Ask`. Someone double-clicks in Dolphin, is asked, and answers "Extract here". By `0013` C10.3 the app carries on in `QuestionChosen`, and `beside()` refuses. That input has no `RequestOrigin`, so the proposition's rule finds no person behind it and only logs. This is the person who has just clicked *twice*. Under mine the notice's attendance is `Attended`, and KDE shows the box that Ark would.

**C. macOS and Windows: forty archives.** `OpenResolved` comes once for each location. Forty selected archives that are all refused make forty messages. `NSAlert` offers a sheet or an app-modal dialog and nothing else (`docs/research/macos.md` §9.3), so without a window that is forty app-modal alerts in a row, each blocking the app's other windows, perhaps with an extraction's question waiting in one. On Windows it is forty toasts. Under mine it is one window with forty rows, not modal, which takes no focus.

## What was checked

- The plans, store and archiver as they stand on 2026-12-26, read; quotations are from the doc comments named above.
- The routing, as a sketch of one file (rustc, edition 2024; not the real store): forty refusals from one gesture share one request number; a caller's refusals go to the caller and are not shown; an unattended one is only logged; one that follows `QuestionChosen` reaches the person. All assertions pass.
- Upstream sources and guidelines at the links given, fetched 2026-12-26. GNOME also says: "Don't rely solely on notifications … as they might not always be seen" ([HIG](https://developer.gnome.org/hig/patterns/feedback/notifications.html)). That weighs on my GNOME row as well, where notifications last. But it is then one row to correct, for failures and refusals together.

## What this costs

- **`0027` must be read with care.** Its "Consequences" say of the surfaces for work without a window that "a refusal without a job has neither". I take that as a description handed to this motion, not a ruling against it. If it was meant as one, this proposal needs it amended.
- Each realiser's code for ended jobs must also take a refused request. In GNOME that is `hear_of_ends` and the rows; the plan does not change.
- A window meant for progress will sometimes show something that never ran. `0027` and the plans already let it stay for what has ended badly, and it can then be closed.

## What is built when

| When | What |
|---|---|
| **Now** | `NoticeAnswer`, `about`, `hear`, `refused_requests`; `refused_open` deleted; `OpenRequested` answered by `0029`'s `ForEach`; plain `update` tests for A, B and C |
| **Now, GNOME** | the row in the popover, the notification and `JobsWindow`, photographed under `headless-run` |
| **M2.M** | the `KMessageBox` for refusals, beside the one for failed jobs |
| **M5.B** | its refusals name `extract`, and their words follow `0026` item 6 |
| **M8** | macOS and Windows, with their progress windows |
