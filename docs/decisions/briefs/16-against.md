# Motion 16, brief against the proposition

**Position.** The proposition is right that a person's extraction outlives its window, but it treats every
job alike, writes a second node for something the plans already say, and falls back to a question where the
platform (or our own plan) already has a window. I champion a synthesis: **each job operation declares whom it
serves**, so that a job which serves only a document is stopped with it and any other outlives every window;
**a job without a window always has a face, taken from the existing `without_window` nodes**; and **Quit asks
only on macOS**. Nothing then asks when a document's window closes, no process works unseen, and "quit when done"
disappears together with the state it would have needed.

Upstream sources were read on 2026-12-26, on each project's main branch. What was not run is marked.

## What the proposition gets right

- Losing forty minutes of extraction to a close button is the worst outcome. Extract, Add and Delete must
  outlive the window, on every platform.
- A job that *writes* the archive needs no different answer. `WholeArchive` stages, then renames (0008 §5).
- Closing should not ask because of a job. (0006 D1.3 row 6 says "running jobs raise a prompt". Both sides
  need that row amended, and the ruling should say so.)
- `announced_by` asks the right question: what tells the person that the process is there?
- Abort-and-clean plus the journal sweep is the answer when the session ends anyway.

## The faults

### 1. "Closing a document never stops a job" keeps listings alive

0008 §1.4: "Everything that reads archive bytes or touches a destination is a job: `List`, `Extract`, …".
`StoreView::jobs()` holds them all, and the proposition derives "is any job running" from it. Today the
archiver does the opposite, rightly: `DocumentClosing` calls `stop_listing`, which cancels the listing
(`apps/archiver/core/src/application.rs`). The proposition repeals that without saying so.

**Failure A: GNOME and Windows, an archive on a dead network mount.** The person opens `backup.zip` from an
NFS share. The listing sits in `JobState::Stalled`, for which "the engine invents no timeout of its own" (0008
§3). They give up and close the window. Under the proposition:

- *GNOME:* the application is held "until the last job ends", which may be never, and a notification announces
  the reading of an archive nobody is looking at.
- *Windows:* the last window will not close without a question about work that has no result.

The one job certain to be running in every fresh window is the one that should die with it.

### 2. `<P>WithoutWindowsPlan` duplicates `without_window`, and contradicts it on Windows

Every job plan already says where a job shows without a window. From the checked-in `plans/*/outline.txt`:

| Plan | without a window | rule |
|---|---|---|
| GNOME | `[Notification]` | `gnome.job.popover-else-notification` |
| KDE | `[KioJobTracker]` | `kde.job.both-trackers` |
| macOS | `[ProgressWindow, UserNotification]` | `macos.job.window-else-progress-window` |
| Windows | `[ProgressFrame, AppNotification]` | `windows.job.status-else-progress-frame` |

`announced_by` is a second copy of this column, per app instead of per operation. On Windows the copies
disagree. The strawman gives Windows `AsksBeforeTheLast` because "there is no surface outside a window …
until its plan has a progress window of its own". **The plan has one.** What is missing is the realiser's code,
and a plan should not record a wrong idiom because a frontend is unbuilt.

### 3. The run-time fallback replaces a window KDE already provides with a question

The proposition: with no `org.kde.JobViewServer`, behave as `AsksBeforeTheLast`. But 0004 D5.4 rules that each
of our jobs is a `KJob` registered with `KIO::getJobTracker()`, "which includes … KDE's fallback window and
sleep inhibition". The source agrees: if `kuiserver` is absent or asks for a tracker, `KDynamicJobTracker`
creates a `KWidgetJobTracker`, a progress window
(<https://invent.kde.org/frameworks/kio/-/blob/master/src/widgets/kdynamicjobtracker.cpp>). The job is
visible, and we would ask as if it were not.

The "`QEventLoopLocker` for each job" is redundant too. `KJobPrivate` has one, which "prevents QCoreApplication
from exiting when the last window is closed until the job has finished running"
(<https://github.com/KDE/kcoreaddons/blob/master/src/lib/jobs/kjob_p.h>).

The fallback is also tested once, at the close. A windowless process can lose its surface later, and by then
there is no last window left to ask in.

### 4. "Quit when they are done" contradicts "nothing here adds state"

After that answer, something must remember it. On macOS the plan is `Stays`: the app lives on without windows,
so nothing about having no windows ends it. If the person opens another archive meanwhile, is the quit still
armed? That is store state with rules of its own. On GNOME, KDE and Windows the answer duplicates closing the
windows, which already means "leave when done".

It also changes 0006 D1.3 row 7, where confirming "aborts and cleans", without naming that as an amendment.

### 5. On GNOME, Quit should not ask: Files does not

Files' `action_quit` closes each window and does nothing else
(<https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-application.c>). Each operation calls
`g_application_hold`: "hold GApplication so we never quit while there's an operation pending"
(<https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-progress-persistence-handler.c>). So Ctrl+Q
in Files during a copy closes the windows and finishes the copy, with no question. The motion says that what
Files does "counts for more than symmetry between our four plans". One prompt for all platforms is that
symmetry.

(File Roller refuses to close while busy: `if (private->activity_ref > 0) return;` in `fr_window_close`,
<https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c>. The window ignores its close
button, which nobody should copy.)

### 6. Session end on KDE names a signal that does not arrive on Wayland

The proposition uses `QGuiApplication::commitDataRequest`. In qtbase the signal is emitted from
`QPlatformSessionManager::appCommitData`. The XCB plugin's session manager calls it
([qxcbsessionmanager.cpp](https://github.com/qt/qtbase/blob/dev/src/plugins/platforms/xcb/qxcbsessionmanager.cpp));
the Wayland plugin's contains no such call
([qwaylandsessionmanager.cpp](https://github.com/qt/qtbase/blob/dev/src/plugins/platforms/wayland/qwaylandsessionmanager.cpp)).

On Wayland, Plasma's logout has KWin close each toplevel. If any stays open for ten seconds, KWin shows a
notification that names those apps, with "Cancel Logout" and "Log Out Anyway", and logs out by itself two
minutes later (`closeWaylandWindows`, <https://invent.kde.org/plasma/kwin/-/blob/master/src/sm.cpp>).

**Failure B: KDE Plasma on Wayland, logout during a 40 GB extraction.** KWin asks our window to close. To us
this is an ordinary close, and the proposition closes silently because the job is the app's. KWin sees no
window left and proceeds. The session ends and the extraction is aborted. Nobody was asked, though Plasma has
a dialogue for exactly this. (From the sources; not run.)

### 7. It never says where a question goes

The motion's item 5 asks. The proposition is silent.

**Failure C: GNOME, overnight.** The person starts an extraction into a folder that has files in it and closes
the window. A conflict is raised. Once staged data passes `max_staged_uncommitted` (256 MiB) the job parks in
`AwaitingDecision` (0008 §3). There is no window to ask in, and the notification says that work is under way.
In the morning nothing has moved.

## The alternative

### A. The operation says whom its job serves

```rust
// diogenes-ui-model/src/operation.rs
pub enum OperationRuns {
    InUpdate,
    AsJob { activity: PhraseKey, serves: OperationJobServes },
}

/// Who still wants the job once its document is closed. Intent, so the definition states it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationJobServes {
    /// Only whoever is looking at the document: listing it, opening an entry of it.
    /// Closing the document cancels the job.
    TheDocument,
    /// The person, wherever they are looking: Extract, Add, Delete.
    /// It outlives every window and ends by itself, or by being cancelled.
    ThePerson,
}

// diogenes-store
impl<'a> StoreView<'a> {
    /// Not ended, and serving the person. The only list a realiser may hold the process for.
    pub fn jobs_that_outlive_windows(&self) -> impl Iterator<Item = (JobId, &'a StoreJobState)>;
}
```

On `CloseRequested` the *library* cancels the document's `TheDocument` jobs, replacing the archiver's
hand-written `stop_listing`. **Because of a job, `CloseRequested` never asks.** M2.G's "asks at most once"
remains for whatever would really be lost. KDE's tab question is then never followed by a second one.

### B. A job without a window has a face, by the nodes that exist

No new top-level node. The process is held while `jobs_that_outlive_windows()` is not empty, by the toolkit's
own means: `g_application_hold`; the `KJob`'s locker; the `ProgressFrame`'s being a window; nothing on macOS.

One gap needs filling. GNOME has only `Notification`, and Files sends none when the server lacks the
`persistence` capability (`server_has_persistence`), so its operations then run unseen. The HIG says "Don't rely
solely on notifications … they might not always be seen"
(<https://developer.gnome.org/hig/patterns/feedback/notifications.html>). So:

```rust
// diogenes-plan/src/gnome.rs
pub enum GnomeJobSurface {
    JobsPopover, HeaderBarProgress, Notification,
    /// The popover's list in a small window of its own.
    JobsWindow { shown: GnomeJobsWindowShown },
}
/// A run-time fact the plan waits for, closed like `GnomePlanCondition` (0001 D4.2).
pub enum GnomeJobsWindowShown { WhileNotificationsDoNotPersist }
```

GNOME's row becomes `[Notification, JobsWindow { shown: WhileNotificationsDoNotPersist }]`. The plan states the
condition and the realiser only evaluates it, again whenever the owner of `org.freedesktop.Notifications`
changes. This answers "is that a rule in disguise?": here it is data, in the form 0001 already accepts.
The HIG does discourage progress windows, because "the consequence of closing the window can be unclear"
(`docs/research/gnome.md` §1.3). This is a visible departure under 0019 D1, only where the alternative is an
invisible process. Its close button asks "Stop extracting?".

A conformance check beside C11 holds it: **every `without_window` list of a `ThePerson` operation contains a
surface that is a window, or that the toolkit replaces with one.** `KioJobTracker` passes, by its fallback.

**Questions.** A job prompt with no document window gets a parentless window of its own on all four platforms,
and the surface's text changes to "Needs an answer". It never takes the focus. An unanswered one waits, and is
visible while it does.

### C. Quit: the store raises, the plan may answer

This is the mechanism destructive operations already have: the store raises the question everywhere, and the
plan says whether and how to put it (`OperationDeclaration::is_destructive`, its documentation).

```rust
pub enum QuitWithJobsAnswer { LeaveThemRunning, StopThem, DoNotQuit }

// one node on each plan, with its Because
pub enum MacosQuitWithJobsPlan   { Asks { stop: PlanLabel, stay: PlanLabel } }     // 0006 row 7, unchanged
pub enum GnomeQuitWithJobsPlan   { AnswersWithoutAsking(QuitWithJobsAnswer) }      // LeaveThemRunning, as Files
pub enum WindowsQuitWithJobsPlan { AnswersWithoutAsking(QuitWithJobsAnswer) }      // LeaveThemRunning: Exit = close all
```

KDE has no node, because no command there sends `QuitRequested` (0019 D15). A caller who disagrees overrides
the node.

### D. The table

"Job" below means one that serves the person. A `TheDocument` job is cancelled in the first three rows.

| | GNOME | KDE | macOS | Windows |
|---|---|---|---|---|
| **Document closes** | job goes on; not asked | same | same | same |
| **Last window closes** | held; `Notification`, else `JobsWindow` | held by `KJob`; Plasma's view, else KDE's window | app stays; `ProgressWindow` | `ProgressFrame` stays, then the app ends |
| **Quit** | windows close, job goes on; not asked | is Close (D15); D-Bus `quit` aborts and cleans | asks: stop and quit, or stay | windows close, `ProgressFrame` stays; not asked |
| **Session ends** | `gtk_application_inhibit`, logout | X11: `commitDataRequest`. Wayland: see below | `NSTerminateLater`, same question | `ShutdownBlockReasonCreate` on the `ProgressFrame` or main frame |

- **KDE on Wayland.** When a window is asked to close while a job runs, the realiser asks `org.kde.ksmserver`
  whether `isShuttingDown` (it is in that interface). If so it keeps that window open, and KWin's notification
  names Diogenes and lets the person choose. This is inferred from source and must be tried in a real session.
  A job already windowless when logout begins is aborted cleanly: KWin waits only for windows. I accept that.
- **Windows.** The API wants "a handle to the main window of the application"
  (<https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-shutdownblockreasoncreate>), and Windows
  "does not allow … applications without a visible window to cancel shutdown"
  (<https://learn.microsoft.com/windows/win32/shutdown/shutdown-changes-for-windows-vista>). A `ProgressFrame`
  satisfies both.
- **Unattended.** A script that closes the last document gets success, and its job runs on. A scripted quit
  gets the plan's answer where there is one, and on macOS a refusal that names the jobs.
- **A worker that dies** ends its job, which leaves the list, and the hold goes. **The app killed outright** is
  0008 G2.

### E. The three failures again

- **A.** The listing is `TheDocument`. It is cancelled, the window closes, the process ends.
- **B.** The window stays, and Plasma asks the person in its own words.
- **C.** A window with the conflict is waiting, and the notification says so.

### F. What to build in M2

| Package | What |
|---|---|
| M2.G | `serves`; cancel on close; `jobs_that_outlive_windows`; the quit question |
| M2.H | the archiver's declarations; `stop_listing` goes |
| M2.I–K | the quit nodes, `JobsWindow`, the conformance check |
| M2.L | hold, notification, `JobsWindow`, the parentless prompt |
| M2.M | the parentless prompt, `isShuttingDown`; no locker and no fallback of our own |

`tools/headless-run` has neither shell. That is the condition under which `JobsWindow` and KDE's own tracker
window must appear, so **the path without a shell can be seen and screenshotted here**. Under the proposition a
headless run could show only the fallback question, never the windowless state. The Plasma and GNOME Shell
paths need the test doubles M2.M already plans, then a real session.

## What my side costs

- One more field in the definition for each job operation. It is a fact only the app's author knows.
- One GNOME surface the HIG discourages, seen only without a persistent notification server.
- On GNOME and Windows, Quit leaves a process behind for a while. It has a face with a way to its Cancel, and
  Files does the same. A person who meant "stop" needs one more click; under the opposite mistake they lose
  the extraction.
- If the judge keeps the question on Windows' Exit, only `WindowsQuitWithJobsPlan` changes. I have no
  first-party source for what an Exit command should do there, since Explorer has none.
