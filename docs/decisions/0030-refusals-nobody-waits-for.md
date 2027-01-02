# Decision 0030: A refusal is an answer; the store hears every one in one place, and whoever made the gesture is told at once, in an alert

## Status

Decided 2026-12-26; litigated (motion `motions/19-refusals-nobody-waits-for.md`, briefs `briefs/19-for.md`, `briefs/19-against.md`).
A synthesis: the opposing brief's seam and its single place of hearing, the proposing brief's event and its alert. It settles `0026`
"Referred" 3 and `0011` Deferred 1 as far as refusals go, does what `0029` left to this motion, and amends `0011` D2, D3 and D4.3.

| Point | Outcome | From |
|---|---|---|
| Mechanism | `notice` returns an answer that can carry `0029`'s item outcome | both; the shape is against's |
| Which refusals | **all**: from `notice`, from `perform` and the library's own | against; the reason is the judge's |
| Who hears | the caller, *or* the person who made a gesture, *or* the log alone; the log always | for |
| `Restoration` | the log alone | for |
| Where a person sees it | an alert on all four, over the window of the gesture or by itself. Never a notification | for |
| Refusals of one gesture | told together | both |
| Words | the refusal's own sentence, under the heading that a failed job of that operation has. Nothing new is declared | against |
| How the realiser gets it | an event in `StoreTurn`, not state | for |
| `refused_open` | deleted | all |

## Decision

### 1. The seam

```rust
// diogenes-store/src/application.rs — still four methods
fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer;

/// What the application did about it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum NoticeAnswer {
    /// It asked for nothing that could be refused.
    Nothing,
    /// It asked for something, and this came of it. Always the answer to `OpenResolved`. Also to a
    /// `QuestionChosen` or `JobEnded` on which the app carries a request on.
    Item(OperationItemOutcome),      // 0029: { document, step: Done | AwaitsJob | Refused }
}
```

1. `opened` returns an `OperationItemOutcome` (`0029` item 2), so the archiver's arm is `NoticeAnswer::Item(opened(…))`.
2. **`OpenRequested` with a caller** is answered by `0029`'s `OperationCompletion::ForEach`, one item for each location. The library builds
   it from the intent's locations and the answers; no parameter is involved, and the caller waits for the jobs as `0029` item 4 says. If the app is quitting, the whole
   call is `Refused`.
3. `Nothing` in answer to `OpenResolved` is a mistake in the app: that item becomes `Refused(AnswerLost)`, with a diagnostic (`0029` item 4.5).
4. What the store takes from an `Item` that answers another notice is its refusal, and nothing else.
5. `StoreUpdateScope` gains nothing. `ArchiverApplication::refused_open` and its field go.

### 2. One place hears every refusal

```rust
// diogenes-store/src/refusal.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalHearer { Caller, Person, LogAlone }

impl RefusalHearer {
    /// The only place that decides it. Pure, with a table test.
    pub const fn of(has_caller: bool, is_a_gesture: bool, reason: OperationRefusalReason) -> Self;
}

/// What a person is to be told of one gesture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreRefusalReport {
    /// The document in whose window the gesture was made. `None`: it came from outside.
    pub beside: Option<DocumentId>,
    /// In the order asked. Never empty.
    pub refused: Vec<StoreRefusedThing>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreRefusedThing {
    /// What it was to be done to. Filled in by the library, never by the app.
    pub about: Option<DocumentLocation>,
    pub refusal: OperationRefusal,
}

// store.rs
pub struct StoreTurn { /* … */ pub refusals: Vec<StoreRefusalReport> }

// open.rs, application.rs
impl RequestOrigin   { pub const fn is_a_gesture(self) -> bool; }
impl OperationOrigin { pub const fn is_a_gesture(self) -> bool; }   // Invoked: true
```

1. In `Flow`, one function `hear` is the only one that writes `StoreDiagnostic::OperationRefused`. It is called for every refusal that `intent`, `answer`,
   `perform` (each refused item of a `ForEach` too) and `notice` yield. It logs, asks `RefusalHearer::of`, and for `Person` adds to the report of this `update`. At the
   end of `update` a report that is not empty goes to the outbox. So **one gesture gives at most one report**, because one gesture is one `update`.
2. `about` is the location of the `OpenResolved`, the value of the `ForEach` item, or the location of the document that the operation was for.
3. `beside` is `OpenRequested::beside`, `ActionContext::document`, or the document of the invocation, as `asked_beside` finds it already; else the `document` of an
   `OperationRequested`. For a verb from outside it is `None`, *also if the archive happens to be open*: the gesture was not made there.
4. It is an event. It is in one turn, has no `PromptId`, is no job, and keeps nothing in the state. The realiser owns the alert from then on.
5. A dropped input (`StoreDiagnostic::ActionNotEnabled` and its like) is not a refusal and stays in the log.

### 3. Who hears it

"A caller" is a `ReplySlot`. The log has every row.

| What asked | A caller waits | Nobody waits |
|---|---|---|
| `FileManager`, `OpenPanel`, `Recents`, `DragAndDrop`, `Clipboard` | the caller | **the person** |
| `Automation`, `Restoration` | the caller | log |
| An action of ours (`Invoked`), its gathering or consequence answered | – | **the person** |
| `QuestionChosen`, answered by a person | – | **the person** |
| `QuestionChosen` for a question that was asked of nobody (`0013` amendment 8) | – | log |
| `JobEnded`, the job's attendance `Attended` | log; the caller hears the job's end, as now | **the person** |
| `JobEnded`, `Unattended` | as above | log |
| `DocumentClosing`, `DocumentFile` | – | log: the platform said something, and nobody asked for anything |
| `QuitRequested` that is refused (always unattended) | the caller | log |

`is_a_gesture` is true for exactly the rows that say "the person". For an origin it is the method above; for a notice the store passes it.

By reason, where the row says "the person":

| `OperationRefusalReason` | They are told |
|---|---|
| `NotNow`, `NoComputedValue` | the refusal's `message` |
| `Undeclared`, `BadArgument` | the plan's `mistake` in its place: that message was written for whoever wrote the call |
| `AnswerLost` | nothing. It is not known that anything went wrong; the log has it |

**Who may wait.** A caller hears it *instead of* the person. So an entry point that states a person's origin may wait for the answer only if it can show it to that person itself. One
that cannot (a verb that Explorer or Dolphin starts, with no terminal) must not wait. On the UI thread that is `StoreHandle::dispatch`. For other threads `StoreInbox`
gains `pub fn dispatch(&self, intent: Intent)`, which has no reply. A dropped `PendingOutcome` still counts as a caller.

### 4. What the person sees

One alert for each report, on every platform. Its place is the window of `beside`, or, if that is `None` or has closed by then, none. It is never put on some other window of ours
that happens to be open.

| | Over a window | By itself |
|---|---|---|
| **GNOME** | `AdwAlertDialog`, presented on it | the same, `adw_dialog_present(dialog, None)`. The shell holds the application until it closes |
| **KDE** | a `KMessageBox` of the error kind with that parent; several: with a list, as `KMessageBox::errorList` | the same without a parent, as Ark. Shown, never `exec()`ed |
| **macOS** | `NSAlert` as a sheet | `NSAlert`, app-modal: run from the run loop after the turn, never inside `apply`; one at a time, others wait. If `0027` amendment 22 finds a better form for a question without a parent, this takes it too |
| **Windows** | a prompt frame owned by that frame | the same without an owner. No `AppNotification` |

1. It has one button, which tells the store nothing. Escape presses it.
2. It is shown in step 4 of `ChangeSink::apply`, with the prompts. By itself it is a window that this gesture opened, and asks for the focus as such a window does.
3. No empty main window is opened for it. When it closes and nothing else holds the process, the process ends. It never delays a `QuitDecided { ends: true }`.
4. Every text from outside goes through `legible_text`; on KDE it is escaped as in `KdeJobQuestionsPlan`.

**The plan** states it once, not for each operation. The field is required, so no conformance check is needed.

```rust
// diogenes-plan/src/gnome.rs; GnomePlan gains `pub refusals: GnomeRefusalsPlan`
pub struct GnomeRefusalsPlan {
    /// The heading, if one thing with an `about` was refused to an operation that has an `activity`. The words of
    /// `GnomeJobEndingWords::failed`: "{activity} “{archive}” Has Failed".
    pub one: PlanLabel,
    /// If there are several, or no `about`, and they are all of one operation with an `activity`: "{activity} Has Failed".
    pub same_operation: PlanLabel,
    /// Otherwise: "This Was Not Done".
    pub other: PlanLabel,
    /// The body, if there are several: a line for each. "“{archive}”: {message}". Without an `about`, the message alone.
    pub line: PlanLabel,
    /// So many lines at most: 3.
    pub lines: u32,
    /// The line after them: "And {count} more."
    pub more: PlanMessage,
    /// In place of the message, for `Undeclared` and `BadArgument`.
    pub mistake: PlanMessage,
    /// "Close".
    pub close: PlanLabel,
    pub because: Because,            // rule gnome.refusal.alert
}
```

`MacosRefusalsPlan` (`macos.refusal.alert`, button "OK") and `WindowsRefusalsPlan` (`windows.refusal.prompt-frame`, "Close", sentence case) have the same fields. `KdeRefusalsPlan`
(`kde.refusal.message-box`) has `title` (the operation's activity; without one, KDE's own "Error"), `line`, used for a single one too since the title names no archive,
`several` ("These were not done:"), `mistake` and `because`. Its list shows all, so it needs no `lines` and no `more`, and KDE names the button.

`mistake` reads: "This app was asked for something that it cannot do. That is a mistake in the app and not in what you did. Its log says more."

### 5. The words

1. The sentence is the refusal's `message`. A `MessageDeclaration` has no part in it: `0015` D2.5 forbids a sentence as its argument, and no declared text could know the reason.
2. **A `message` with `NotNow` or `NoComputedValue` is written for whoever made the gesture**, by `0026` items 6.1 and 6.2: what is so, and what they can do now. It never names a roadmap package,
   an id or a parameter. It need not name the archive, since `about` does.
3. To be rewritten before anything shows them: the five in `apps/archiver/core/src/application.rs` that name M5.B or M5.C, and in the store's `invocation.rs` "`{document:?}` is not open…", "It is done to an open
   document, and the request names none." and "It is done to what is selected, and was invoked…".
4. **`0011` Deferred 1's interim is withdrawn.** An app does not ask a question or set a notice *and* refuse: it would be told twice. What can be known before the gesture belongs in the action's `enabled`.

### 6. Worked through

*"Extract Here" on `a.zip`, `b.zip`, `c.zip`, no window; `b.zip` is refused.* Two jobs run and show as `0027` has it. One log line, one report. GNOME: a dialog by itself, "Extracting “b.zip” Has Failed", and under it "Only this
file was shared with this app, and not the folder it is in. Choose where to extract to." All forty refused: "Extracting Has Failed", three lines, "And 37 more."; on KDE a list of forty.

*An archive in an archive, dropped on a window.* The same dialog over that window, and no document is left.

*The same three, asked for by a script.* Nothing on the screen. The script's list has `refused` in second place.

### 7. What is built when

| When | What |
|---|---|
| **With `0029`'s "Now"** (one package: both change `opened` and the answers) | sections 1 to 3; `refused_open` deleted, its two tests now read `StoreTurn::refusals`. Tests through `update`: the table of section 3, row by row; an `extract` with origin `FileManager` that `perform` refuses reaches the person; forty refusals are one report; a caller's are in its `ForEach` and in no report; `Nothing` for `OpenResolved` |
| **Before M5.B lands**, as its first part | the plan node in all four plans; the texts of item 5.3; GNOME and KDE show it. Run and look, with a window and without: screenshot, accessibility tree, and that the process ends when the alert closes and not before |
| **M8.Mac-d; M8.Win-e, f** | the macOS and Windows realisers |
| **M4 and M8.Win-g** | entry points obey "Who may wait" |

## Why

**The motion's own example does not go through `notice`.** `0013` rules that a file manager's verb that means "extract" "is not an open at all: it is the extract operation or an action", so it arrives as `OperationRequested { origin: FileManager }`
and is refused by `perform`. Neither brief says so. The proposing brief leaves refusals from `perform` open "on purpose", and its ruling would leave "Extract Here" as silent as it is. The opposing brief's single `hear` covers it, for another
reason. An action in a window has the same silence, and with one function there is no cause to keep a second rule for it.

**Why an answer and not `scope.refuse(…)`.** A call can be forgotten, and then nothing says so. It also cannot carry what was *not* refused, which `0029` requires.

**Why an alert, though a failed job on GNOME gets a notification.** This was the real dispute. The opposing brief is right that the person cannot tell a refusal from a failed job, and its rule is the more economical one. It loses on what is seen:

- *In a window on GNOME it is nearly the silence we started from.* A failed job's row is in a popover behind a button. Somebody who has started a job has seen that button. Somebody whose drop was refused has not, and the window would not react.
- *It is a different moment.* A job may end when the person has long turned away, which is what notifications are for. A refusal is decided inside the `update` of the gesture, while they are looking. GNOME allows dialogs exactly "in immediate response to a deliberate user
  action"; Microsoft wants "the immediate, direct result of users' interaction" in a dialog and not a notification; Apple wants an alert for any error.
- *A notification can be missed*, and a refusal has no `JobsWindow` to fall back on without pretending to be a job.

**Why the words of a failed job all the same.** There the opposing argument holds in full: one cause should not have two names. It also costs no declaration. The proposing brief's required phrase for each operation ("Extraction Not Performed") reads
better, but its purpose, that a careless author cannot bring back the silence, is met by a heading that is always there.

**Why not `attendance()` for the table.** It says whether somebody can be *asked*. A restored archive may ask for its password, but nobody has just made a gesture; and `DocumentFile` is `Attended` in `0013` C9's table though it comes from a file watcher. Going by attendance would
raise alerts at login and out of nowhere.

**Why an event.** State would need a rule for when it is forgotten, and a sink would have to remember what it has shown. Nothing is asked, so nothing has to stay.

## What was checked

2026-12-26. Sources read on their main branches.

- **Our code.** `update` logs a refusal of `OperationRequested` without a reply and does nothing else (`state.rs`). `Flow::notice` drops what the app decides. `StoreInbox::request` is the only way in for an intent from another thread and always makes a reply; its documentation says to
  drop the result if it does not matter, which would have silenced the person here. All four operations of the archiver are `AsJob`, so each has an `activity`. `ended.failed` exists in the GNOME, macOS and Windows plans and not in KDE's. GNOME's prompts already present a dialog without a
  parent. The code of `0029` is not written yet.
- **By experiment:** the routing of sections 1 to 3 as a toy in one file (rustc, edition 2024), not the real store. Forty refusals give forty log entries and one report; a caller's give none; `Automation` and `Restoration` only log; the other five origins reach the person; `Nothing` only logs.
- **Ark** reports with a parentless `KMessageBox::error`, unless the job was killed, and lists several failed files in one `informationList`
  ([batchextract.cpp](https://github.com/KDE/ark/blob/master/app/batchextract.cpp)). `KMessageBox::errorList` exists, and the default title of an error is "Error"
  ([kmessagebox.h](https://github.com/KDE/kwidgetsaddons/blob/master/src/kmessagebox.h)).
- **GNOME Files** says "Failed to Extract “%s”" and "Not Enough Free Space to Extract “%s”" in dialogs
  ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file-operations.c)). **File Roller** gives a batch error to its caller *or* shows the dialog "Extraction not performed", as section 3 does
  ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c)).
- **GNOME's guidelines:** the sentence quoted above; also that error dialogs "should be avoided where possible", with toasts "for simple non-critical errors", and that dialogs "should always have a parent window"
  ([dialogs](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/dialogs.rst)). A toast wants "a short and simple title"
  ([toasts](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/toasts.rst)), and ours is a reason and a remedy. "Don't rely solely on notifications"
  ([notifications](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/notifications.rst)). Without a parent we depart from one rule, as `0027` item 4.5 does.
- **Apple:** "Use an alert — not a notification — to display an error message"
  ([notifications](https://developer.apple.com/design/human-interface-guidelines/notifications)); "OK" is for informational alerts; "Avoid showing an alert when your app starts"
  ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)).
- **Microsoft:** the sentence quoted above, and "Notifications are for asynchronous information only"
  ([notifications](https://learn.microsoft.com/en-us/windows/win32/uxguide/mess-notif)). The page says of itself that it has not been updated for newer versions of Windows.

**Not established:** what Finder and Explorer show when another app's verb fails. Neither brief found it. No alert was run on any platform for this ruling.

**Statements found wrong.** The motion and the proposing brief cite `0012` C8 for "an unattended origin never raises a prompt"; that is C7.3. Both briefs take "Extract Here" for an open that `notice` answers (above). The opposing brief says its rule needs "no new node", but KDE's plan has no such title,
which it concedes in passing, and its table does not say that GNOME's row is behind a button.

## What the losing side got right

- **To the person there is one event.** The same cause can now be a dialog (we knew at once) or a notification (a job found out a moment later). The words are the same and the form is not. This is the first thing to revisit, and the remedy would then be to give *both* the alert, not both the notification.
- **An app-modal alert on macOS stops the app's other windows**, perhaps with an extraction's question waiting in one. Told together there is one alert and not forty, but one is enough to block. A row in the `ProgressWindow` would not.
- **A mixed request has two places**: two rows in a progress window, and an alert beside it.
- **Silence must not be what a careless author gets.** Adopted: nothing has to be declared.
- From the proposing brief, where it lost: **a heading made for the case reads better** than one put together from "{activity} … Has Failed", and will translate better. See Deferred 1.

## Consequences for other areas

- **`0011`.** D2: the signature. D3: `NoticeAnswer`. D4.3, "The library shows a person nothing for a refusal": no longer so. Deferred 1: settled for refusals.
- **`0029`.** Its item 4.6 and its obligation for `OpenRequested` are met here. Its "Now" and this one's are one package.
- **`0027`.** Nothing changes for jobs. "A refusal without a job has neither" is answered by section 4. Amendment 22 now decides the form of two things.
- **`0015` Deferred 1** stays open for what is *not* a refusal: success, and a transfer that failed.
- **Every `StoreApplication`** (the gallery, `RecordingApplication`, the toys) changes its `notice`. `RecordedTurn` records `refusals`.
- **M5.B.** Its extracting verbs name `extract` in their refusals, never `open`. Its `QuestionChosen` returns `Item(opened(…))`.
- **M8.Win-g, KDE service menus, command line.** A verb started by a file manager states `FileManager` and does not wait.
- **`ARCHITECTURE.md`, roadmap.** The open row "How an app says that it refused what nobody waits for" is closed.

## Deferred / open

1. **A heading for an operation without an `activity`.** *Settled by* the first `InUpdate` operation that refuses a person something in earnest: then `OperationDeclaration` gains the proposing brief's `not_done: PhraseKey`, for all operations. *Until then:* "This Was Not Done".
2. **A restored window that does not come back** is only in the log. *Settled by* the package that builds restoration, by looking at what a person sees then. A quiet place in a window that did come back is the expected answer; an alert at startup is not.
3. **A verb whose second job is refused while a caller waits** (`JobEnded` with a caller): the caller hears that the first job ended, and the refusal is only in the log. *Settled with* `0011` Deferred 2, which is about such chains. No app has one.
4. **Focus of an alert without a parent on Wayland.** *Settled by* a real GNOME and Plasma session: whether the file manager's activation token reaches it. *Until then:* it is presented as any window of ours is, and what happened is recorded.

## Revisit if

- People are seen to be puzzled that one failure is a dialog and the next a notification, or a refusal and a job that fails at once turn out to be equally common from a file manager.
- An alert blocks a question of a running job on macOS in practice.
- Refusals from our own actions become frequent. That means actions are enabled which should not be, and the remedy is there and not in a quieter alert.
- An entry point is found that states a person's origin, waits, and shows nothing. Then a caller must say that it will tell the person, and the default must be that the store does.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: as built (section 7, first row)

Each fills a gap, alone and without advocates.

1. **Item 2.3, `beside`, where the text names none.** Of a declared question that was answered: the document it is about, in whose window it was asked. Of a `JobEnded`: the document in whose window the
   gesture was made that began the job, which the store keeps with the job as it keeps the attendance, and which a listing that takes another's place inherits. Not `StoreJobState::document`: that is
   also set where a file manager's verb was about an archive that happens to be open.
2. **Item 2.2, `about`.** Of an `Item` that answers another notice: where its `document` is; else what the job worked on, or what the question was about. Of an open that is refused as a whole: `None`.
3. **Section 3, `QuestionChosen`, "–" for a caller.** `StoreInbox::request` can carry a `PromptAnswered`. The refusal is then its answer, by the rule for every caller, and no person hears it twice.
4. **Item 5.3, a ninth text.** A value that `compute_param` got wrong was told with its parameter's id and its `Debug` form, as `NoComputedValue`, which a person reads. What was wrong is now a diagnostic of its own
   (`ComputedValueDoesNotFit`), and so is an answer of another form (`AnswerOfAnotherForm`) and an open that the app said nothing of (`OpenNotAnswered`). The archiver's own `NoComputedValue` for a parameter it
   does not know named that too, and does not any more.
5. **Section 7, until the plans have their node.** GNOME's sink writes each to the log as a warning, with its words. So does KDE's to standard error.

### 2026-12-26: as built (section 7, second row)

6 changes what was ruled. The others fill gaps, alone and without advocates.

6. **Section 4, "so no conformance check is needed".** There is one, C16 (0002 D10.4). The type sees to it that the node is there and has one button. It cannot see a rule's words: a question mark, "Cancel" on the one button, no
   button text, a line without the archive or the reason, no line at all, or a heading other than `ended.failed`, by which one cause would have two names.
7. **`one`, "one thing with an `about`".** An archive inside another has an `about` and no name that may be shown (0006 D1.2). Then the heading is `same_operation`, and on KDE the message stands alone.
8. **`line` on GNOME.** Between the lines is an empty one: each is two or three sentences and runs over several lines of the dialog.
9. **Item 4.3, "It never delays a `QuitDecided { ends: true }`".** On GNOME neither does it delay Quit, which there closes every window and ends nothing: the alerts are closed with them.
10. **Item 4.3 on KDE.** The first turn opens the empty window that every start has. It does not if that turn has something to tell. No hold is needed: Qt counts a box without a parent as a window, and the app ends when the
    last one closes. "Merge All Windows" leaves a window alone that has a box over it, as it does with a question.
11. **The window of `beside` closes while the alert is over it.** The alert goes with it and is not put again, unlike a job's question (0027 item 4.5): nothing waits for an answer, and the log has it. A tab that is detached takes
    nothing along: the alert stays over the window in which the gesture was made.
12. **Nothing in the shipped app can bring the alert up today.** Nothing refuses what a person can do there: "Extract Here" waits for a listed selection, nothing yet says that only one file was granted, no window takes a drop, nothing in
    an archive can be opened, and no Quit of GNOME or KDE goes through `QuitRequested`. So it was looked at in two examples, `refusing_gnome` and `refusing_kde`, which put the same app together with one input
    changed (`apps/archiver/gnome/examples/refusing_gnome/arranged.rs`); `cargo xtask verify gnome|kde` runs them. M5.B is still the first to need it.
13. **Deferred 1, seen.** Every operation of the archiver has an `activity`. What gets "This Was Not Done" is the library's own refusal of an *open while the app is quitting*, which names no operation (`refused_while_quitting`), so that a
    person who opened a file does not read "Opening". A phrase for each operation would not help there.
14. **Deferred 4, not settled.** Under the headless sway and KWin the alert without a parent had the keyboard. No file manager was there to give a token.

### 2026-12-26: by 0039

15. **Section 4, macOS, "By itself".** Not an app-modal `NSAlert` but a window of ours, titled, not modal, without a parent, and with the keyboard: `MacosRefusalsPlan::without_window` (rule `macos.refusal.is-a-window`). "One at a
    time, others wait" no longer applies. `sheet_prevents_termination` has the flag of 0039 item 5 for the sheet on a document's window; 0039 leaves it to the realiser, and here it is in the plan, where a reviewer sees it. What 0039
    adds to C16, and all that it says of a job's questions, is left to the package that it names.

### 2026-12-26: by 0040

Both correct section 3, from its own argument ("Why not `attendance()`") and from what 0029 made of who waits.

16. **Section 3, `JobEnded`.** Not "attended" and "a caller waits", but how the job began: the person hears if a gesture led to it, unless the request that began it had a caller. A script that waits for a job that somebody else began is no such
    caller. After a job of a session that is put back, or of a file that was seen to change, the log alone hears (0040 item 3).
17. **Item 2.3, `beside`,** of a gesture made in the window of a document that was given up for a new one (0021 item 3.4): the new one.

### 2026-12-26: by 0045, as built by M3.B

18. **Item 2.1, `RefusalHearer::of`** knows `Setting { .. }`: the caller, or the person. Both alerts show its message, which is written for a person, but for `Undeclared`, which gets the plan's `mistake`.
19. **Section 4, "This Was Not Done",** is false over a setting that is in force and could not be saved. It needs a heading of its own in GNOME's plan before M3.G has a page of settings (0045 amendment 12).

### 2026-12-26: by 0047, the second reading of these

20. **Section 4 and amendment 19.** The heading is false in the plans of GNOME, macOS and Windows, and on KDE so is "These were not done:", where one Apply changes several settings. Each plan gains `settings_not_saved`: "Settings Not Saved", "Settings not saved", and on KDE "These settings could not be saved:". It is used when all that is reported is about settings
    and at least one is `NotKept` (0047 item 3). M3.D, E and F.

### 2026-12-27: by 0044, as built by M4.J

21. **Section 3, the second table.** `BadSubject` is told as `BadArgument` is: by the plan's `mistake`.

### 2026-12-27: by 0057, as built by M3.Z

22. **Section 4, GNOME's words.** `one` is "Failed to {act} “{archive}”", `same_operation` "Failed to {act}", and `other` "Action Not Performed". `{act}` is what the operation does as a bare verb, which it declares beside its `activity`. The
    principle stands: one cause has one name, and `one` is `GnomeJobEndingWords::failed`. The examples with "Has Failed" in section 4 are read with these words on GNOME. macOS and Windows keep theirs.

### 2026-12-27: by 0059 (built by M3.AH)

23. **Section 4, `KdeRefusalsPlan`'s `title`** is no longer the operation's activity. If all that was refused is of one operation that is a job, it is "Could Not {act} {archive}", or "Could Not {act}" for several, from the plan's `not_done`; otherwise KDE's own "Error". The old text stands as history.

### 2026-12-27: by 0060 (not built: roadmap M8.Both-g)

24. **Section 5 item 1** reads: "The sentence is the refusal's `words`. Three reasons about settings have theirs in the plan." Those are a locked setting, one that nothing can store, and one that is in force and was not saved; a mistake in the call is told by `ForTheCaller`, so the lists of reasons of amendment 21 go. Items 2 and 3 stand. The old text stands as history.

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

25. Since 0065 `{archive}` in this record is `{worked_on}` in a heading and `{name}` in `line`. No word that a person sees changes. The old text stands as history.

### 2026-12-31: by M3.AD, on what never reaches the store

26. **A file or folder without a path is told of too.** This record begins with what the store refuses, and the store knows everything by its path. What is on a server that is not mounted as a folder never gets so far, and on GNOME it was said in the log alone. It is now told in the alert of section 4, by GNOME's plan (`GnomeRefusalsPlan::not_in_a_folder` and `no_such_destination`): over the window that asked, or by itself.
    What has a path goes ahead. **This fills a gap, and changes nothing that was ruled.** KDE is not looked at here.
27. **An alert by itself waits for the window that came with it,** or it would be behind that. And a quit closes it, also if it is the last thing there is.
