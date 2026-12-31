# Decision 0053: An end that nobody has read is written down when it comes, so a quit can close what tells of it and the next window says it

## Status

Decided 2026-12-27; litigated (motion 41; briefs `briefs/41-for.md`, `briefs/41-against.md`). A synthesis, nearer to the brief against.
The place for unread words (the disk), and that every quit then closes, are the brief against's. That an end which could *not* be written down keeps its window is the brief for's rule, used where it is the only thing that works. The line in the log is the brief for's.
Replaces `0033` amendment 47, second and third sentence. Amends `0027` amendments 11, 17 and 23. Not built, but for what "Now" in section 8 names.

| Asked by the motion | Ruling |
|---|---|
| 1. What survives a quit | a failure and a report: their words, not their window, on all four. What a cancelled job left behind: the sweep has it already. A refusal: goes |
| 2. Person or program | not told apart |
| 3. A second quit | does what the first did, for what is on the screen by then |
| 4. The end of the session | never held up by words. They were on the disk before it began |
| 5. A lasting notification, Plasma's list | welcome, and never relied on. The end is written down there too |
| 6. The log | one line for each end that left something out; one for each end that could not be written down; one for each telling that a quit closed |
| 7. Plan and C15 | `untold_ends` in three plans, not in macOS'. No check |
| 8. KDE's refusals | the realiser is mended; the test asks as from outside |
| 9. macOS and Windows | `ProgressWindow` and `ProgressFrame` go with Quit and Exit. macOS asks nothing new |

## Decision

### 1. The rule

> **When a job's end needs attention and no window is its own, it is written to the disk at that moment, and struck out when a person has put it away.
> A quit closes every window that tells of such an end, once the end is written down. If it could not be, that one window stays until it is closed.**

### 2. Which ends are written down

All three must hold, when the store has handled `Message::JobEnded` and the app has heard of it:

1. The job serves the person (`0027` item 1.3: also one without a document).
2. It failed, or it completed with `JobAccountCounts::standing() == NeedsAttention`.
3. Its document is `None` or has closed.

Not written down:

- **`Cancelled { left_behind }`.** Its journal stays while anything is left, and the sweep at the next start removes that or tells of it as a `StoreLeftover` (`0033` section 6). A second record could be untrue by then. For section 5 it counts as written down.
- An end that is only as somebody chose (`0033` amendment 38), a listing that served its document, a refusal, a leftover.
- An end whose document has a window. That goes by its close button or with its window, as `0033` section 5 has it.

It does not matter whether notifications last, who began the job, or whether anything of ours is on the screen.

### 3. The record

One file for each: `<state-dir>/untold/<job-id in hexadecimal>.json`, beside the journals' `jobs/`, in a folder made with mode 0700 as theirs is.

```rust
// diogenes-job-model/src/untold.rs. Names no archive type and no operation type.
/// How a job ended that had something to tell and no window to tell it in.
/// Read by whichever build runs next: JSON, and a field that is not known is passed over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobUntoldEnd {
    pub job: JobId,
    /// The operation's id, as text: the next build may not have it.
    pub operation: String,
    /// What the surfaces call the archive. Never a path.
    pub archive_name: String,
    pub ended_at_unix: u64,
    pub what: JobUntoldEndWhat,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobUntoldEndWhat { Failed(JobFailure), NotAllAsAsked(JobAccount) }
```

`diogenes-job-host/src/untold.rs` writes, strikes out and reads them, in the journal's way: written under another name, synced, locked (shared) by the process that wrote it, then renamed. A process that starts takes the exclusive lock of each before it tells it, and holds it. One that is locked is another instance's, and is passed over.

- **Age and number.** One older than 60 days is removed unread at a start. There are at most 100; whoever writes one more removes the oldest. Both write a warning that names the archive.
- **One that cannot be understood** (a cause that a later build added) stays where it is, with a warning, until its age is up.
- **Off the UI thread, in order, by one thread.** Every request is answered within 5 s: if the disk has not answered by then, the answer is that it was not kept.

### 4. The store

```rust
// effect.rs
Effect::KeepUntoldEnd(Box<JobUntoldEnd>)
Effect::ForgetUntoldEnd { job: JobId }

// input.rs
Message::UntoldEndKept { job: JobId, kept: Result<(), String> }     // one for each KeepUntoldEnd, always
Message::EarlierEndUntold { end: Box<JobUntoldEnd> }                // at a start, for each that was found

// job_view.rs
/// Of an earlier run of the app, and not put away yet.
pub struct StoreEarlierEnd {
    pub job: JobId,
    /// `None`: this build has no such operation.
    pub operation: Option<OperationId>,
    pub archive_name: String,
    pub ended_at: SystemTime,
    pub ending: StoreJobEnding,
}
/// Whether the words of an end would outlive this process.
pub enum StoreEndKept { BeingWritten, Yes, No }

impl<'a> StoreView<'a> {
    pub fn earlier_ends(&self) -> &'a [StoreEarlierEnd];
    /// `None`: section 2 does not ask for it, and nothing waits for it. `Yes` for a cancelled job that left something behind.
    pub fn end_kept(&self, job: JobId) -> Option<StoreEndKept>;
    /// Also answers for the job of an earlier end.
    pub fn job_account(&self, job: JobId) -> Option<&'a JobAccount>;
}

// diagnostic.rs
StoreDiagnostic::JobNotAllAsAsked { job: JobId, counts: JobAccountCounts }   // for every NeedsAttention, with a window or without; level of JobFailed; no names
StoreDiagnostic::UntoldEndNotKept { job: JobId, archive_name: String, because: String }   // warning
```

1. `Intent::EndedJobPutAway { job }` is **the only thing that strikes a record out**. It takes the job of an earlier end too. While the record is being written, the striking out follows it.
2. An executor without a state directory answers `Err` at once. An app that wants no names on a disk gives it none, and section 5.3 then holds for it.
3. **macOS:** `QuitDecided { ends: true }` also waits for every answer that is owed. That is at most 5 s. `Err` does not stop it.
4. `apps/archiver/core` gets `untold_ends_into(inbox, config)` beside `sweep_into`, called once by each `main`.

### 5. A quit

1. **Every quit from outside closes** all windows; reports and refusals, with a window or without; and each window or box that only tells of ended jobs, as soon as `end_kept` of each of its jobs is `Yes`. That closing is **not** `EndedJobPutAway`. The realiser logs for each: "“letters.zip”: how this ended was not read before the app was told to quit. It will be told when the app next opens a window."
2. `BeingWritten`: the realiser remembers which jobs were ended when the quit came, and closes theirs when the answer has come. It remembers nothing else of the quit.
3. `No`: that window stays, and with it the process, until somebody closes it. Another quit changes nothing. The log: "Told to quit. This stays open until the message about “letters.zip” has been closed, because it could not be written down."
4. **A job that still runs** goes on (`0027` item 5). If it then ends badly, its box or small window comes as today and stays. A second quit closes it by the same rule. On GNOME the small window stays while a job runs in it, with all its rows.
5. **What holds the process** besides: an answer that is owed. Where notifications last on GNOME nothing else would, and the app would end before the record is there.
6. **The end of a session** waits for none of this and is held up by none of it. `WM_QUERYENDSESSION` gets `TRUE` as far as words go.

| | Closed by a quit | How |
|---|---|---|
| **GNOME** | `JobsWindow` with ended jobs only | `close_window` destroys it. The handler for a person's close, which dispatches `EndedJobPutAway` for each row, does not run then |
| **KDE** | the boxes of `job/ending.rs`; `KdeToldRefusals` | by `quit_from_outside` |
| **Windows** | `ProgressFrame` with ended jobs only | with Exit, and at `WM_ENDSESSION` |
| **macOS** | `ProgressWindow` | the process ends. `0027` item 5.1 stands as written: no job runs, so nothing is asked |

### 6. What counts as read

| | Puts it away | Does not |
|---|---|---|
| a row or message in a window, on all four | its close button | "Details"; closing the report; closing the window |
| GNOME `JobsWindow`, macOS `ProgressWindow` | a person closes it: all its rows | a quit; the end of the session |
| Windows `ProgressFrame` | its "Close" and the caption's | Exit; `WM_ENDSESSION` |
| KDE's box | "OK" | the title bar's ×, Escape, KWin at a logout, a quit |

KDE's box cannot tell a person's × from KWin's close, but `KMessageDialog` finishes with another number for "OK". `new_notice_dialog` hands on how it finished (`KdeNoticeClosed::{ Confirmed, Otherwise }`). Who uses × or Escape reads it once more at the next start. That is the smaller fault.

### 7. Where the next window says it

1. **In the place of a leftover** (`0033` section 6): the first window there is; if that closes, the next; it opens no window, keeps no process and is no alert. Several stand newest first. On KDE one is shown at a time and closing it shows the next.
2. **It looks as the row or message of an ended job does**: the same heading, sentences, colour, "Details" with the names and reasons, and close button. One sentence more says when. If the operation is `None`, the archive's name alone is the heading.
3. **In the same run** as well: an end that is written down and has no surface of its own at that moment gets this row in the next window, and keeps it until it is put away. `0027` amendment 23's "once a window has shown it, no later one does" ends. While KDE's box stands, no window says it too.
4. Putting it away withdraws the notification of that end, where the platform still has one.

```rust
// diogenes-plan. Shared by three plans; required, no default in the type.
/// What a quit does with a window that only tells how jobs have ended.
pub enum PlanUntoldEnds {
    /// It closes as soon as what it says is written down; the next window says it.
    GoOnceWrittenDown,
    /// It stays, and the process with it, until somebody closes it.
    StayUntilRead,
}
// GnomeJobsWindowPlan, KdeQuitFromOutsidePlan, WindowsProgressFramePlan:
pub untold_ends: PlanUntoldEnds,        // GoOnceWrittenDown; rule <p>.quit.untold-ends-are-told-later
// the four plans, beside the words for how a job ended:
pub ended_earlier: PlanMessage,         // "This was on {date}."  The date as the platform's lists show one
```

`StayUntilRead` is a real choice for an override and must work: section 5.3 needs the same code. macOS has no such field, since a Quit there that leaves the app running would be false (`0027`). C15 gets nothing: both values are sound, and the type sees to it that the question is answered.

### 8. What is built when

| When | What |
|---|---|
| **Now** | *KDE:* `quit_from_outside` closes the boxes of `KdeToldRefusals`, also those without a parent. `a_quit_does_not_wait_for_it` uses `KdeApplication::ask_to_quit_as_from_outside`. *GNOME:* `close_every_window` no longer calls `jobs.close_window()`. Nothing is written down yet, so by section 1 the small window stays; its report closes. `JobNotAllAsAsked` is written |
| **One package, before M8.Mac-d and M8.Win-f** (size M) | sections 2 to 7 in the model, host, store, archiver core, four plans, and the realisers of GNOME and KDE |
| **M8** | the same on macOS and Windows |

**Done when** these pass, on GNOME (without lasting notifications, and with) and KDE:

- an extraction leaves two files out with its window closed; `quit`; the process ends with status 0; the app starts again; its first window has the row, and "Details" names both; its close button; a third start says nothing;
- the same with `SIGKILL` in place of `quit`, once the record is there;
- the state directory cannot be written to: after `quit` the window stands, and closing it ends the process;
- KDE's box closed by "OK" leaves no record, and closed by × leaves one;
- a second process does not tell what the first still shows;
- an executor that never answers: the process ends its wait after 5 s.

## Why

**The process is the wrong place to keep words.** The proposition's promise, "a missing file is always told", does not hold under the proposition: it lets the box die at a logout, and both briefs say so. Somebody who starts a long extraction, closes the window and logs out in the evening is more usual than somebody whose script runs `kquitapp6`. A crash and a power cut end a box as well. One file written at the end covers all of them, and the quit is then only one case more.

**With the words safe, nothing speaks for staying.** The brief for's best argument is that nobody can know on which side of a second they were, so that failure-then-quit and quit-then-failure must be alike. They are now, in what matters: neither loses a word. A window differs, and that is what a quit is about.

**It gives names where they are lost today without any quit.** On GNOME proper the notification says how many, the process ends, and the click starts an app that no longer knows the job. The motion concedes this. It is the usual way to use the app there, and the record mends it; the proposition cannot.

**On macOS it needs no new question.** The brief for's alert would ask "quit?" in order to say something else, at every logout until M8 can tell a logout from a quit. `0027` item 5.1 rules that a Quit without running jobs ends the app.

**Why a window that could not be written down stays.** The brief against would log a warning and go. But the very disk that made the extraction fail may be the one that the state directory is on, so the record is missing just when there is most to tell. Then the brief for is right: a box or nothing. It is rare, it is bounded, and the code is that of the override.

**Why not (b).** Neither brief defends it. A log says why, to somebody who already suspects that.

**Why not wait for the first complaint, since it is more code.** Two more realisers are about to copy whichever rule there is, and the parts exist: an account that can be stored, a private folder with locks and an age, a pass at the start that posts to the store, a row in four plans. M5.A adds failures that say where somebody's *original archive* now is (`ReplaceLeftOriginal`); the host then drops the journal on purpose, and those words are the only trace.

## What was checked

2026-12-27.

**Run by the judge**, on a copy of the tree, Qt and KF6 of the dev shell, `tools/headless-run --desktop kde`:

| Done | Seen |
|---|---|
| `a_quit_does_not_wait_for_it` with `ask_to_quit_as_from_outside` in place of `QuitRequested` | **fails**: the app has to be killed after 60 s. So the motion's reading was right, KDE's plan is not true today, and `docs/milestones/m2/kde.md` rests on a path that nobody takes |
| the same, with `quit_from_outside` closing the refusals' boxes too | passes, as do all others in `refusals` and `jobs` |
| what KDE's box finishes with | 1 by "OK", 2 by `close()` |
| a `JobUntoldEnd` as in section 3, to a file, synced and read back | 235 bytes for a failure, 472 for two named files, 1 to 3 ms. The largest tried (seven causes with 500 long names each) 2 MB and 87 ms in a debug build. An unknown cause is an error and not a wrong answer |

**Read in the tree:** GNOME's `close_every_window`, `close_window` and the handler that empties `untold`; KDE's `quit_from_outside` and `job/ending.rs`; `clean_up_after`, which forgets a journal only if nothing is left; `is_told_to_be_kept`; `write_journal`, without which no job that writes begins; `keep_account`, which logs nothing of what was left out.

**Read at the source:**
- `kquitapp6` returns 0 after a `quit` that was answered, whatever the app does ([kquitapp.cpp](https://invent.kde.org/frameworks/kdbusaddons/-/blob/v6.33.0/src/tools/kquitapp/kquitapp.cpp)).
- `KMessageDialog`: rejecting it, "e.g. by pressing Esc", is `done(Cancel)`; its button is `done(Ok)` ([kmessagedialog.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/master/src/kmessagedialog.cpp)).
- Whether Plasma shows jobs is a setting, and most jobs are shown after 500 ms only ([jobsmodel_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/jobsmodel_p.cpp)).
- GTK calls `g_application_quit` when the session's state is `ENDING` ([gtkapplication-dbus.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkapplication-dbus.c)).
- The Shell saves notifications ([notificationDaemon.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/notificationDaemon.js)), and keeps ten for a source ([messageTray.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/messageTray.js)).
- `ENDSESSION_CLOSEAPP`: "the application must shut down. Any data should be saved automatically without prompting the user"; and "save the data to a temporary location and restore it the next time the application starts" ([WM_ENDSESSION](https://learn.microsoft.com/en-us/windows/win32/shutdown/wm-endsession), [Restart Manager](https://learn.microsoft.com/en-us/windows/win32/rstmgr/guidelines-for-applications)).

**Not checked:** a real GNOME or Plasma session, a logout, anything on macOS or Windows, Apple's page on termination (taken from the brief against and `0027`). The store's and the realisers' part of this ruling is a design and was not compiled.

**Statements found wrong or too strong:**
- *Against:* that after an update "archives do not open, because of an unread box". `BuildMismatch` refuses a job only under `JobWorkerUnavailablePolicy::Refuse`; the default runs it inside the app and says so (`config.rs`, `hosting.rs`). What is left of the example is that the old version stays in use, without the worker's protection.
- *Against:* that a record is needed for what a cancelled job left behind. The journal has it.
- *Against:* that its record is always there. It can fail together with the job.
- *For:* that a new question before Quit on macOS follows from `0027`. Item 5.1 rules the opposite where no job runs.
- *For:* that a logout "clears it always", as a bound on the cost. It clears the words too, which is the loss that the brief is about.

## What the losing side got right

- **The box is there now, and the next window may never come.** Somebody who only uses "Extract Here" from the file manager may not open a window of ours for weeks. Under this ruling a quit moves the words to a place that they do not visit. This is its strongest point and the first to look at. `StayUntilRead` is one value away.
- **A quit is not simply a quit here:** a running job and its question outlive it. True, and kept.
- **A missing file is the one thing that a person cannot see for themselves,** and a log cannot tell *that*. Adopted; it is why the words are kept at all.
- **Losing a refusal costs a second try; losing a report costs a file.** Adopted as the line between the two.
- **Every platform's surface for "told elsewhere" has a hole.** So none of them is relied on.
- **It is much less code.** One condition and one call, against a record, two effects, two messages and a row on four platforms.

## Consequences for other areas

- **`0033`** amendment 47: its first sentence stands (a report over a window goes with that). The rest is replaced by section 5.
- **`0027`** amendments 11 and 17: "the process ends when it is closed" gains "or when the app is told to quit, once the end is written down". Amendment 23: section 7.3. Items 5 and 6 are unchanged, but for section 4.3 on when `QuitDecided` comes.
- **`0030`** is unchanged. KDE now does what its plan says.
- **`0040` item 13, `job_accounts_kept_bytes`:** the accounts of earlier ends count too, and the oldest names go first, as before.
- **`0045`, or whoever writes about privacy:** names of entries that failed lie in the person's private state directory until they are read, at most 60 days. The journals already hold where somebody extracted.
- **M4:** a script may read `earlier_ends`; whether it can put one away is M4.B's to say. **M5.A:** its failures need no more than this.
- **`docs/milestones/m2/kde.md`** and **`m3/gnome.md`** ("quitting with a report open … over the small one", status 0) have to be corrected with "Now".

## Deferred / open

1. **Whether words reach somebody who never opens a window.** *Settled by* binding `KNotification` (`0033` Deferred 2) and looking at whether Plasma keeps it, and by the owner's use on Plasma. *Until then:* the next window.
2. **KDE: ×, Escape and KWin's close.** *Settled by* `isShuttingDown` in a real Plasma session (`0027` Deferred 1): if it answers in time, × and Escape are a person's and put the end away. *Until then:* "OK" alone.
3. **Whether file locks on Windows let the process that holds one strike it out,** and two processes at once. *Settled by* the tests of section 8 on the hosted runner. *Until then:* as the journals do it.
4. **60 days and 100 records.** Not measured. *Settled by* the first warning that one was removed unread.

## Revisit if

- Somebody finds files missing, and the record was there and had not been shown: then the box should stay, or a notification has to be sent at the next start.
- People close the same message again and again on KDE because they use Escape.
- Diogenes "will not quit" and section 5.3 turns out to be the cause on a machine that works: then writing fails for a reason we did not think of.
- The first window after a start is often full of old ends.
- A platform gets a surface that surely outlives the process and can hold names.

## Amendments

Nothing above this heading was changed.

### 2026-12-27: "Now" of section 8, as built (M3.AA)

1. **KDE:** as ruled. With the test asking as from outside and nothing else changed, it had to be killed after 60 s, as the judge had seen.
2. **GNOME:** as ruled. The row that stays can be read again: its "Details" opens the report that the quit has closed.
3. **`JobNotAllAsAsked`** is written after the app has heard of the end, beside `JobFailed`. It counts what somebody chose too, for whoever reads the log; that alone does not bring it about.

### 2026-12-27: by 0060 (not built: roadmap M8.Both-f)

4. **Section 3:** the `JobFailure` in a record is the one of 0060 section 2, the English text and its values. The record keeps its shape. `ToldText` and `ToldValue` are a file format from the first record on, so M8.Both-b waits for that package.

### 2026-12-31: by 0070 (not built: roadmap M8.Both-b)

5. **Section 2, condition 2, "It failed, or it completed with `JobAccountCounts::standing() == NeedsAttention`":** or it was cancelled and its `in_place` is not nothing (0070 sections 2 and 5).
6. **Section 2, "Not written down: `Cancelled { left_behind }`",** is true only of what is unfinished: that stays out of the record, since the journal has it. What was finished is written down. The old text stands as history.
7. **Section 3, `JobUntoldEndWhat`** has a third variant, `CancelledLeaving(JobInPlace)`, from the first record on.
8. **Section 7** holds for it: the next window says the sentence, with "This was on {date}.", and without "Open Folder", since a record holds no path.
