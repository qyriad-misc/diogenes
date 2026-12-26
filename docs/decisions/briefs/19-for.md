# Motion 19, brief FOR: a refusal is an outcome, and every outcome has exactly one addressee

**Position.** `notice` should return what the application decided, as `perform` does, and the store alone should decide who hears a refusal: the caller if there is one, else the person who made the gesture, and the log always. A person hears it as one alert for each gesture, in the window the gesture was made in or in a window of its own; a notification, as the strawman has it, is the wrong form on at least two platforms by their own guidelines. The words are both kinds: a declared heading that says what was not done, and beside it the refusal's own sentence that says why.

Sources were read on 2026-12-26. The routing in the sketch was compiled and run with toy types; no platform dialog was run.

## What happens today

`ArchiverApplication::notice` puts the refusal into `refused_open`; only two tests read it. The store discards nothing by mistake: it is never told.

- **A person** sees nothing. On GNOME the shell holds the process until the request's turn and then releases it (`opening.take()` at the end of `GnomeChangeSink::apply`). As I read the code, an "Extract Here" that starts the app and is refused starts a process that ends without a word.
- **The log** has nothing, though a refusal from `perform` is logged (`0011` D4.3).
- **A caller** hears `Done`. `0029` found this and binds this motion: "the store must get one `OperationItemOutcome` for each location from the app's one function for opens".

That last sentence nearly settles the mechanism. The answer has to come back for each location, for accepted and refused ones alike.

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| `NoticeOutcome { Heard, Refused }` | adds `Opened(OperationItemOutcome)` | `0029` needs the answer for every location, not only the refused ones |
| parked reply, *and* the person | the caller **or** the person | telling both says one thing twice; File Roller chooses in the same way (below) |
| notification, notification, alert, toast | an alert on all four | the refusal is the immediate answer to a gesture, and an error |
| shown only if the definition declares a message | the heading is a required field | an optional one lets an author bring the silence back by forgetting |
| the declared message replaces the refusal's text | shown together | the declared text cannot know the reason (`0015` D2.5 puts run-time words beside, not inside) |
| one message for each refusal | one for each gesture | forty files must not give forty alerts |

The core stays: an outcome returned, the store routing it, `refused_open` deleted, nothing added to `StoreUpdateScope`.

## The types

```rust
// diogenes-store/src/application.rs
fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum NoticeOutcome {
    /// There is nothing to answer. Not an answer to `OpenResolved`.
    Heard,
    /// The answer to `OpenResolved`, and to nothing else: what came of that one location (0029).
    Opened(OperationItemOutcome),
    /// What should have followed was not done. For `QuestionChosen`: "Extract" was chosen and cannot be.
    Refused(OperationRefusal),
}

// diogenes-store/src/open.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalHearer { Caller, Person, LogAlone }
impl RefusalHearer {
    /// The only place that decides it. Pure, and a table test.
    pub const fn of(has_caller: bool, origin: RequestOrigin) -> Self;
}

// diogenes-store/src/store.rs, in StoreTurn
/// Refusals that a person is to be told of in this turn: at most one report for each gesture.
pub refusals: Vec<StoreRefusalReport>,

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreRefusalReport {
    /// The window the gesture was made in: `OpenRequested::beside`. `None`: it came from outside.
    pub beside: Option<DocumentId>,
    /// In the order asked. Never empty.
    pub refusals: Vec<OperationRefusal>,
}

// diogenes-ui-model/src/operation.rs, in OperationDeclaration. Required; `new` leaves it unstated.
/// The heading over a refusal: "Extraction Not Performed".
pub not_done: PhraseKey,

// each plan, with that platform's existing alert noun
pub refusals: Cow<'static, [GnomeRefusalPlan]>,        // one for each operation offered
pub struct GnomeRefusalPlan { pub operation: OperationId, pub alert: GnomeAlertDialogPlan, pub because: Because }
```

- **A wrong pairing** (`Heard` for `OpenResolved`, or `Opened` for anything else) is a mistake in the app. As in `0029` item 4.5, the item becomes `AnswerLost` and a diagnostic says so.
- **The log** uses the existing `StoreDiagnostic::OperationRefused`. A second variant for "from a notice" would tell a reader nothing they can use.
- **`refused_open` goes.** Its two tests assert on the diagnostics and on `StoreTurn::refusals`.
- **The report is an event and not state.** Nothing waits for an answer, so there is no `PromptId`. `0015` Deferred 1 rightly forbids a question with one answer.

### Why not `scope.refuse(OperationRefusal)`

It is the smaller change, and it logs. But it is a call that can be left out: an arm that forgets it compiles, and silence is the defect we are repairing. It cannot carry the accepted locations, so `0029` would still need a second channel. And `perform` returns its refusal, so one function, `opened`, would report the same thing in two ways depending on who called it.

`0011` reasoned that a notice "has no answer". For `OpenResolved` that was wrong, and `0029` has shown it. The trait keeps its four methods.

## Who hears it

| Origin | A caller waits | Nobody waits |
|---|---|---|
| `FileManager`, `DragAndDrop`, `Clipboard`, `OpenPanel`, `Recents` | the caller | **the person** |
| `Automation` | the caller | the log |
| `Restoration` | the caller | the log |

The log has every one. The rows follow `RequestOrigin::attendance`, with one exception: `Restoration` counts as attended, presumably because a restored archive may ask for its password, but nobody has just made a gesture. GNOME says dialogs should "only ever be displayed in immediate response to a deliberate user action" ([dialogs](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/dialogs.rst)), and Apple says to avoid an alert when the app starts ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)).

`0012` C8 is untouched: an unattended origin raises nothing on the screen.

## Why an alert and not a notification

**The guidelines, where they speak:**

- **Apple** is explicit: "Use an alert — not a notification — to display an error message" ([notifications](https://developer.apple.com/design/human-interface-guidelines/notifications)). The same page requires consent before any notification, so the first refusal would meet a permission question.
- **Microsoft** asks whether the information is "the immediate, direct result of users' interaction with your application", and if so wants a dialog, message box, balloon or in-place UI: "Notifications are for asynchronous information only" ([notifications](https://learn.microsoft.com/windows/win32/uxguide/mess-notif)). That page dates from Windows 7; I found no current one that says otherwise. Our refusal is found inside one `update`, so it is synchronous in this sense.
- **GNOME**: "Don't rely solely on notifications for communicating something, as they might not always be seen" ([notifications](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/notifications.rst)). `0027` item 3 already met sessions where they do not last. A refusal without a job has no `JobsWindow` to fall back on.

**The archive managers that set the expectation:**

- **Ark**, from Dolphin's menu or `--batch`, says that an extraction failed (unless it was cancelled) with `KMessageBox::error(nullptr, …)`, a dialog without a parent ([batchextract.cpp](https://github.com/KDE/ark/blob/master/app/batchextract.cpp)). Its plugin also emits `error` ([extractfileitemaction.cpp](https://github.com/KDE/ark/blob/master/app/extractfileitemaction.cpp)), which Dolphin connects to its own `showErrorMessage` ([dolphinmainwindow.cpp](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp)). We run in another process and cannot use that way.
- **GNOME Files** says "Failed to Extract “%s”" in an `AdwAlertDialog` ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file-operations.c)).
- **File Roller** has this proposition's routing. In `fr_window_show_error_dialog`, a batch run without a progress dialog gives the error to its caller and shows nothing; otherwise it shows the dialog ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c)). It has a heading "Extraction not performed" over the reason, as proposed here.

What Finder and Explorer show when another app's verb fails I did not find, and I claim nothing about it.

## Worked example 1: "Extract Here" on three archives, no window

The policy says `ExtractBeside`. `a.zip` and `c.zip` are fine. `b.zip` is already open and was shared as a single file, so `beside()` refuses: "Only b.zip itself was shared with this app, and not the folder it is in. Choose where to extract to." That grant is a matter of sandboxes; elsewhere the same path serves any other refusal the app can foresee.

In one `update`, `notice` returns `Opened` three times, with the steps `AwaitsJob`, `Refused`, `AwaitsJob`. Two jobs start and are shown as `0027` rules. The log gets one line, and the turn one report. The heading is "Extraction Not Performed", which fits one file or forty, and the body is the sentence above.

| | The person sees |
|---|---|
| **GNOME** | `AdwAlertDialog`, `adw_dialog_present(dialog, None)`: a window of its own, as `0027` item 4.5 has it for a question. The shell holds the application until it closes |
| **KDE** | a `KMessageBox` of the error kind without a parent, as Ark; shown and not `exec()`ed, as the plan has it for a job's questions |
| **macOS** | an `NSAlert`. It has no sheet to be, so it is app-modal, and is run after the turn and never inside `apply` |
| **Windows** | our prompt frame (`WindowsPromptPlan`), without an owner; no toast |

It is not attached to some other Diogenes window that happens to be open: the gesture was not made there. The same request sent by a caller that waits shows nothing, and answers `0029`'s list with `refused` in the second place.

If forty are refused, the body has the first three sentences and "and 37 more", as `0027` amendment 8 does for jobs. All forty are in the log.

## Worked example 2: an archive inside an archive, dropped onto a window

M5.C will let an entry be opened as a document. Until then `opened` closes the new document again and refuses: "An archive inside another archive cannot be opened yet…". Only a test sends this location today.

The drop has `origin: DragAndDrop` and `beside: Some(document)`, so the report names the window:

| | The person sees |
|---|---|
| **GNOME** | the alert dialog in that window |
| **KDE** | the message box with that window as its parent |
| **macOS** | a sheet on that window |
| **Windows** | the prompt frame, owned by that frame |

If that document has closed in the same turn, it is example 1's form. `0021` item 3.4 holds: a refused open gives up no document. Without this ruling the person drops a file and the window does not react, which looks like a drop that missed.

## What it costs, and why that is worth paying

1. **An alert interrupts.** GNOME says that error dialogs "should be avoided where possible", and that dialogs "should always have a parent window". Without a window we depart from the second, as `0027` item 4.5 already does. The person has just asked for something and is waiting to see a folder appear; an answer they can miss is the defect again. A plan can override the row, for instance with a toast where there is a window.
2. **Every operation needs a heading**: four phrases in the archiver now, and one in every toy. `0027` accepted the same price for `serves`.
3. **The refusals' texts must become fit to be read.** Four of them in `opened` and `extract` name "roadmap package M5.B" or "M5.C". That is for maintainers. They go before anything shows them; `0026` item 6.1 is the standard.
4. **The reason is not translatable** until `0002` Deferred 3. So is every `JobFailure` today. The declared heading is.
5. **macOS stops the app while the alert is up.** `NSAlert` offers a sheet or that. It is the same open point as `0027` amendment 22, and gets the same answer.

## Objections

**"Log it: that is not swallowing."** For the maintainer it is not. CLAUDE.md also says that an error must say "what the user can do". The refusal contains that sentence ("Choose where to extract to"), and only the person can act on it. A log is the wrong addressee.

**"Hardly anything is refused; most failures come from jobs."** True, and it should be said plainly. A damaged archive, a full disk or a folder without permission ends as `JobEnded`, and `0027` item 4.6 tells of it. This ruling covers only what the app knows in `update`. But M5.B adds the first such refusals that a file manager's verb can meet, and the price is one return type and one node in each plan.

**"Let the app raise a declared question."** Then the app decides whether someone is there, in each arm, and can ask a script. `0015` forbids a question with one answer.

**"Set an observable that a `NoticePart` shows."** A notice is a lasting condition in a window. This is an event, and there may be no window.

**"A script's opens will pop up alerts."** `Automation` never does. An entry point that states the wrong origin would, but `0012` C7.2 makes stating it that entry point's duty.

## What is built when

| When | What |
|---|---|
| **Now**, with `0029`'s "Now" items | `NoticeOutcome`; `OpenRequested` answers with `ForEach`; the log; `RefusalHearer` and its table test; `StoreTurn::refusals`; `refused_open` deleted; tests that each origin reaches its one hearer and that forty refusals make one report |
| **M5.B**, before its first refusing verb | `not_done`; the node in all four plans and its conformance check; the texts cleaned; GNOME and KDE show it, seen in a headless session with and without a window |
| **M8** | the macOS and Windows realisers |

**Left open, on purpose.** `perform` refusals from our own actions go the same way and reach the same silence (`0011` Deferred 1). `RefusalHearer` would serve them unchanged, with the action's document as `beside`, and I recommend ruling so; but the motion asks about what reaches `notice`, and nothing above depends on it. Success messages, and the words for a failed transfer, remain `0015` Deferred 1. A refusal while the app is quitting names no operation; the store should fill in the one that the Open role performs, so that it has a heading.
