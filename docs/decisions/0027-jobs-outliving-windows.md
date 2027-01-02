# Decision 0027: A job outlives its window if somebody still wants what it makes; it always has a visible place; only a Quit that must end the process asks

## Status

Decided 2026-12-26; litigated (motion 16; briefs `briefs/16-for.md`, `briefs/16-against.md`). A synthesis,
nearer to the brief against. It settles `0010` Deferred 5, `0008` amendment 27 and what `0021` item 6 left
open, and amends `0006` D4 rows 6 and 7.

| Point | Outcome | From |
|---|---|---|
| Does closing stop a job? | not one that serves the person; one that serves only the document is cancelled with it | both, declared as the opposition has it |
| Does closing ever ask because of a job? | no, on no platform | against |
| `<P>WithoutWindowsPlan`, `announced_by` | not added: `without_window` / `without_frame` say it already | both |
| GNOME without a lasting notification | a small window, said in the plan | against |
| Quit | asks on macOS. On GNOME and Windows it closes every window, as KDE's closes one | against, by a simpler mechanism |
| "Quit when finished" | not offered | against |
| A job's question outlives the document | yes | for |
| D-Bus `quit` on KDE | intercepted; the job goes on | the judge's, by experiment |

## Decision

### 1. Whose a job is

The operation says it, in the definition. It is intent, and only the author knows it.

```rust
// diogenes-ui-model/src/operation.rs
pub enum OperationRuns {
    InUpdate,
    AsJob { activity: PhraseKey, serves: OperationJobServes },
}
/// Who still wants the job once its document is closed.
pub enum OperationJobServes {
    /// Only whoever is looking at the document. Closing the document cancels it.
    TheDocument,
    /// The person, wherever they look. It outlives every window, and ends by itself or by being cancelled.
    ThePerson,
}

// diogenes-store
impl<'a> StoreView<'a> {
    /// Those that have not ended and that closing windows does not stop. The only
    /// list for which a realiser may keep the process alive or hold up a logout.
    pub fn jobs_that_outlive_windows(&self) -> impl Iterator<Item = (JobId, &'a StoreJobState)>;
}
```

1. The store reads `serves` by `JobWork::operation`, which names what the job *does* (`0013` C12). A listing is
   therefore always `open`'s, whatever caused it.
2. The archiver: `open`, `open-anyway` and `open-entry` serve `TheDocument`; `extract`, and later add and
   delete, serve `ThePerson`. M5.C may change `open-entry`.
3. A job without a document, or whose operation is not declared `AsJob` (already a diagnostic), counts as
   serving the person: the mistake that loses nothing.
4. A job that **writes** the archive changes nothing here. It stages and replaces in one step (`0008` §5), so
   closing the view loses nothing.

### 2. Closing

1. **`CloseRequested` never asks because of a job.** The store cancels the `TheDocument` jobs of each document it
   closes; `stop_listing` leaves the archiver. `0021` item 3.5 ("at most once, all or none") stands for whatever
   may one day really be lost by closing. Until something is, there is no question, and M2.G builds none.
2. An unattended close is the same: it succeeds, and the job runs on.
3. **A job's question outlives the document.** `drop_document` may not remove a `PromptQuestion::Job` whose job
   goes on. A cancelled job's prompts go. A window that closes with such a question in it does **not**
   answer it; the realiser puts it again as item 4 says.

### 3. No window

The process is kept while `jobs_that_outlive_windows()` is not empty, and then ends (macOS: stays regardless). Where
the job shows is the plan's `without_window` / `without_frame`, as checked in, with one addition for GNOME.

| | Kept alive by | Shown by |
|---|---|---|
| GNOME | `g_application_hold`, for that list and not for every job | `Notification`; `JobsWindow` where notifications do not last |
| KDE | the `KJob`'s own `QEventLoopLocker`. We add none | `KIO::getJobTracker()`: Plasma's job view, else KDE's own progress window. We add no fallback |
| macOS | nothing needed | `ProgressWindow` |
| Windows | the `ProgressFrame` is a window | `ProgressFrame`, `AppNotification` |

```rust
// diogenes-plan/src/gnome.rs
pub enum GnomeJobSurface {
    JobsPopover, HeaderBarProgress, Notification,
    /// The popover's list in a small window of its own.
    JobsWindow { shown: GnomeJobsWindowShown },
}
/// A fact of the session that the plan waits for, as `GnomePlanCondition` waits for a width.
pub enum GnomeJobsWindowShown { WhileNotificationsDoNotPersist }
```

1. GNOME's row becomes `[Notification, JobsWindow { shown: WhileNotificationsDoNotPersist }]`, rule
   `gnome.job.popover-else-notification-else-window`. Its `Because` says that it departs from the
   guidelines' advice against progress windows (`0019` D1), only where the alternative is a process nobody can see.
2. **The condition** is true if `org.freedesktop.Notifications` has no owner, or its `GetCapabilities` lacks
   `persistence`. Ask asynchronously, and again when the owner changes. If the question cannot be asked (a
   sandbox), it is false, with a diagnostic.
3. This keeps `0001`: the plan states the condition and both outcomes, and the realiser evaluates it.
4. **Check C15**, on each platform: the `without_window` of an operation that serves `ThePerson` contains a
   window, or a surface that the toolkit replaces with one (`KioJobTracker`), or a conditional window.
5. **On KDE**, when a document closes, end the `KJob` of each of its `TheDocument` jobs at once, without waiting for
   the worker, or its locker keeps the process for a listing on a dead mount.

### 4. What a process without a window owes the person

1. **That it is there.** The surface appears in the turn in which the last window goes. It names the
   activity and the archive.
2. **How to stop it.** Every surface leads to Cancel, which dispatches `JobControlRequested`. GNOME's
   notification has the button "Show Details", which leads there; Plasma's, KDE's window and ours have it themselves.
3. **A window again.** GNOME's notification opens an empty main window with the jobs popover open. Starting the
   app again gives a window on every platform.
4. **Closing the progress window:**
   - *GNOME's `JobsWindow` and macOS' `ProgressWindow`* have **no close button**, so its
     meaning cannot be unclear. A close request that comes anyway stops nothing and leaves the window.
   - *Windows' `ProgressFrame`*: the title bar's Close does what Cancel does, by Microsoft's rule.
   - *KDE's own window* cancels the job when closed. That is KDE's behaviour and stays.
5. **A question** is put in a window of the job's document while there is one. Otherwise it is a window without a
   parent, on all four platforms, shown at once and not asking for the focus
   (`adw_dialog_present(dialog, None)` makes one). The surface's text becomes "Waiting for an answer". If nobody
   answers, the rest of the job goes on until it must wait (`0008` §3), visible and cancellable.
6. **When it ends** and no window is in front: GNOME withdraws the notification and sends one that says how it
   ended. A failure says so. The others do what their surface does.

### 5. Quit

**GNOME and Windows.** Quit and Exit close every window, by plan, as `0019` D15 did it for KDE:

```rust
GnomeActionEffect::CloseEveryWindow   // rule gnome.action.quit-closes-every-window
WindowsActionEffect::CloseEveryFrame  // rule windows.action.exit-closes-every-frame
```

The realiser dispatches one `CloseRequested` with all open documents (none if there is none), and closes the windows
without a document. `GtkApplication::quit` is not called: it ignores the hold. Nothing asks; the job goes on as in
item 3.

**macOS.** Quit must end the process, so it is the one that asks. In the store:

```rust
Intent::QuitRequested { attendance: RequestAttendance }

PromptQuestion::JobsUnfinished { jobs: Vec<JobId> }   // PromptAnswer::Proceed: stop them and quit. Dismissed: stay.

StorePlatformRequest::QuitDecided { ends: bool }      // once for each QuitRequested that was not refused

// each plan. macOS: required. The other three: Option, `None` by the standard rules.
pub quit_with_jobs: MacosAlertPlan                    // that platform's own alert noun
```

1. No job that outlives windows: every document closes, `QuitDecided { ends: true }`.
2. Otherwise, `Attended`: one `JobsUnfinished`. A second `QuitRequested` meanwhile raises no second one.
3. `Proceed`: the jobs are cancelled and the documents close. `QuitDecided { ends: true }` comes when each job has
   **ended**, so that cleaning up is not cut off. Until then opens are refused (`NotNow`).
4. `Dismissed`: nothing changes, `QuitDecided { ends: false }`.
5. If the jobs end while the question is open, it is withdrawn and the app quits: that was asked, and nothing
   stands against it any more.
6. `Unattended`: refused, with a message that names the jobs.
7. AppKit gets `NSTerminateLater`, and `replyToApplicationShouldTerminate:` with `ends`. While it waits, the run
   loop is in the modal-panel mode, so the store's waker must run in that mode too.
8. Words: "Diogenes is still extracting “backup.zip”." Buttons: "Stop and Quit" in the destructive style, and
   "Cancel". Neither is the default button.

**Override.** `QuitApplication` / `Quit` stay in the vocabulary of the other three for a caller who wants Quit to
end the process. C15 also requires `quit_with_jobs` to be `Some` where an action has that effect.

**KDE.** No command sends `QuitRequested`. `org.qtproject.Qt.QCoreApplication.quit` arrives as a *spontaneous*
`QEvent::Quit`; the quit that Qt posts itself after the last job is not spontaneous. An event filter on the
application consumes the first, dispatches one `CloseRequested` for all documents without `before_closing_several`
(nobody is there to ask), and closes the empty windows. The second passes. So a script's quit loses no work.

### 6. The session ends

Only for `jobs_that_outlive_windows()`. The reason is a sentence with the activity and the archive.

| | What the realiser does |
|---|---|
| GNOME | one `gtk_application_inhibit` with `LOGOUT` (and `SUSPEND`, by `0008` §6) while the list is not empty |
| macOS | nothing of its own: a logout asks the app to quit, and item 5 answers. *No* stops the logout |
| Windows | `ShutdownBlockReasonCreate` on the visible frame, and `FALSE` to `WM_QUERYENDSESSION`. The person can go on anyway |
| KDE | nothing promised. See Deferred 1 |

If it ends all the same: abort and clean, and the journal sweep reports (`0008` G2).

### 7. The table

For a job that serves the person. Nothing asks unless it says so.

| | GNOME | KDE | macOS | Windows |
|---|---|---|---|---|
| **Document closes** | goes on | goes on; `before_closing_several` stays the only question | goes on | goes on |
| **Last window closes** | kept; notification, else `JobsWindow` | kept; Plasma's view, else KDE's window | app stays; `ProgressWindow` | `ProgressFrame`, then the app ends |
| **Quit** | every window closes; as above | this window closes; as above | **asks**: stop and quit, or stay | every frame closes; as above |
| **Unattended quit** | as Quit | D-Bus `quit`: every window closes, the job goes on | refused, naming the jobs | as Exit |
| **Session ends** | inhibited | aborted and cleaned, until Deferred 1 | asks, as Quit | blocked, with a reason |
| **Worker dies** | the job has ended: it leaves the list, and the process may end | same | same | same |
| **App killed** | abort and clean; sweep | same | same | same |

### 8. What is built when

| Package | What |
|---|---|
| **M2.G** | `serves` in the model and its use in the store; cancelling on close; `jobs_that_outlive_windows`; item 2.3; `QuitRequested`, `JobsUnfinished`, `QuitDecided`. All plain `update` tests |
| **M2.H** | the archiver's `serves`; `stop_listing` goes |
| **M2.I, J, K** | the two effects; `JobsWindow`; `quit_with_jobs`; C15 |
| **M2.L** | hold, notification, `JobsWindow`, the question without a parent, inhibit. Three runs under `headless-run`: no notification server (the window is screenshotted), a stand-in with `persistence`, one without |
| **M2.M** | the question without a parent; the event filter; item 3.5. Runs: without a job-view server KDE's window must be in the screenshot, and the process ends after the job and not before; with the double M2.M already owes, the double receives it; D-Bus `quit` in both |
| **M2.N** | nothing new |
| **M8** | `ProgressFrame` and `ProgressWindow` are **required**; the shutdown reason; the macOS question; whether a script's quit can be told from a person's |

Nothing on Plasma or in GNOME Shell itself can be shown here. Say so in the packages' reports.

## Why

**Declared, and not left to each app's `notice`.** Both sides agree that a listing dies with its document, and
the archiver does that by hand. But the *store* needs the distinction as well: it must know which jobs Quit asks about
and for which a realiser may stay. An app that forgot would keep a process alive for a listing on a dead
network mount, which may never end. One field makes forgetting impossible.

**A window and not a question, where GNOME cannot notify.** A question at the close is put once, about a surface that may
also go away later, and makes the person choose between a window they want gone and work they want done. It also needs a
fact about the session in an intent. The window tells the truth for as long as it is true, gives a job's question
a neighbour, and is the one state that this sandbox can photograph. The guidelines' objection is that closing such a
window is unclear, so it has no close button.

**Quit asks only where it must end the process.** What justifies a question is a loss. On GNOME and Windows Quit
need not lose anything, and Files, the app that sets the norm, closes its windows and finishes. With KDE already ruled the
same way, three platforms need no question, no answer to remember and no new mechanism, only another effect in the plan. On
macOS a Quit that leaves the app running would be false, so there it asks.

**No "quit when finished".** On three platforms it is what happens. On macOS it would be a promise the app must
remember while the person goes on using it, with rules for what cancels it. Cancel and Quit again later costs one gesture, and item 5.5
covers whoever simply leaves the question open.

## What was checked

2026-12-26; upstream main branches, read unless it says **run**.

- **KDE, run** here (Qt and KF6 of our dev shell, `headless-run --desktop kde`, no job-view server; a 12 s `KJob`
  registered with `KIO::getJobTracker()`, its window closed after 2 s):
  - KDE's own progress window appears, with Cancel (screenshotted), and the process ends when the job does.
  - D-Bus `quit` without a filter **closes that window, which kills the job**, and ends the process at once.
  - With a filter that consumes spontaneous `QEvent::Quit`, the job finishes; then Qt's own, non-spontaneous one ends
    the process.
- **KDE, read.** The locker in [kjob_p.h](https://github.com/KDE/kcoreaddons/blob/master/src/lib/jobs/kjob_p.h); the fallback
  in [kdynamicjobtracker.cpp](https://github.com/KDE/kio/blob/master/src/widgets/kdynamicjobtracker.cpp). Dolphin's
  `closeEvent` asks about tabs and its terminal, not about file operations
  ([source](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp)). Ark's asks nothing
  ([source](https://github.com/KDE/ark/blob/master/app/mainwindow.cpp)); whether its job survives was not run.
- **KDE's logout.** KWin closes the Wayland windows, after 10 s names those still open with "Cancel Logout", and logs out
  after 2 min ([sm.cpp](https://github.com/KDE/kwin/blob/master/src/sm.cpp)). `isShuttingDown` is still true then: the
  state is `Killing` until `resetLogout` ([logout.cpp](https://github.com/KDE/plasma-workspace/blob/master/ksmserver/logout.cpp),
  [shutdown.cpp](https://github.com/KDE/plasma-workspace/blob/master/startkde/plasma-shutdown/shutdown.cpp)). Qt's
  `appCommitData` is called by the X11 plugin only, and Plasma 6.8 has no X11 session
  ([KDE](https://blogs.kde.org/2025/11/26/going-all-in-on-a-wayland-future/)), so `commitDataRequest` is not used.
- **GNOME Files** holds the application, notifies on `last-window-closed`, and does so in silence without `persistence`
  ([source](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-progress-persistence-handler.c)); its Quit only closes
  the windows ([source](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-application.c)). File Roller ignores
  its close button while busy ([source](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c)).
  GNOME Shell claims `persistence`
  ([source](https://gitlab.gnome.org/GNOME/gnome-shell/-/raw/main/js/ui/notificationDaemon.js)). `g_application_quit`: "The hold count is ignored"
  ([source](https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gapplication.c)). Progress windows "are not recommended"
  ([HIG](https://developer.gnome.org/hig/patterns/feedback/progress-bars.html)). A dialog without a parent is a window
  ([adw-dialog.c](https://gitlab.gnome.org/GNOME/libadwaita/-/raw/main/src/adw-dialog.c)).
- **Windows.** "Implement modeless progress dialogs so that they continue to run even if the owner window is closed"; the title bar's
  Close "should have the same effect as the Cancel or Close button"
  ([Dialog Boxes](https://learn.microsoft.com/en-us/windows/win32/uxguide/win-dialog-box), old, not replaced as far as was found).
  An app without a visible window cannot hold up a shutdown, and none can rely on it
  ([Shutdown Changes](https://learn.microsoft.com/en-us/windows/win32/shutdown/shutdown-changes-for-windows-vista)).
- **macOS.** `NSTerminateLater` runs the loop in the modal-panel mode
  ([Apple](https://developer.apple.com/documentation/appkit/nsapplication/terminatereply/terminatelater)); a destructive action needs a
  Cancel button, and no default button is advised where people should read
  ([HIG](https://developer.apple.com/design/human-interface-guidelines/alerts)).
- **Our code.** All four plans have `without_window` / `without_frame` as the briefs quote them. `drop_document` removes every prompt
  whose `about` is the document. The GNOME shell holds for *every* job, listings included, and its Quit calls
  `app.quit()`, which would drop the hold.

**Statements found wrong.** The motion: that Windows has no surface outside a window, though its plan has `ProgressFrame`; that
`commitDataRequest` is KDE's announcement; that the job-view service is `org.kde.JobViewServer` (the
tracker asks `org.kde.kuiserver`). The brief against: that D-Bus `quit` can only abort (it can be intercepted). It
also cites `0006`'s lifecycle rows as D1.3; they are D4. The brief for was candid about what it had not shown, and the
experiment settled that point.

## What the losing side got right

- **The careless answer should be the safe one.** "Quit when finished" as macOS' default would never lose work, and
  a person who really wants to leave has to come back under this ruling. This is its strongest point.
- **Quitting without a word can surprise.** On Windows no first-party app shows what Exit does with a job running. We
  reason from the dialog guidance and from Files.
- **A dialog is one more thing to read; a small window is one more thing on the screen**, in a form that GNOME advises
  against. A caller may prefer Files' silence, and can override the row.
- **A job's prompt must be the job's**, or closing deletes a question the worker waits for. Adopted.
- The strawman was right that the job is the app's and not the window's.

## Consequences for other areas

- **0006 D4 row 6**: strike "(running jobs raise a prompt)". **Row 7**: the reply follows `QuitDecided`, and
  `QuitRequested` has an attendance.
- **0010** Deferred 5 and **0008** amendment 27: settled. "Quit asks first" no longer holds on GNOME.
- **0021** item 5, row "Quit, Exit": still every window on GNOME and Windows, now by `CloseRequested`. Item 6: settled.
- **0002** D2: `AsJob` has `serves`. Every definition and toy changes; there is no default.
- **0012** C7: `QuitRequested` joins the intents that say whether anybody is there.
- **Nested archives (M5):** closing a nested document may not delete its temporary file while a job that outlives it
  still reads it.
- **Re-listing (M2.G, `0007` D4.6)** and every `JobEnded` notice must cope with a document that has closed.
- **Motion 19** (refusals nobody waits for): a process without a window has the surfaces of item 3, and a question may open a
  window of its own. A refusal without a job has neither.

## Deferred / open

1. **Holding up a logout on KDE.** *Settled by* a real Plasma session on Wayland: when a window is asked to close while such a job runs, ask
   `org.kde.KSMServerInterface.isShuttingDown` (asynchronously, with a time limit). If true, keep that window, so that KWin names Diogenes
   and lets the person choose. Try the portal's logout flag too: xdg-desktop-portal-kde answers `queryCanShutDown`
   by it, and who calls that was not found. *Until then:* a recorded limitation.
2. **Notifications from inside Flatpak.** *Settled by* the first Flatpak build: can persistence be learned there, and does the
   notification last? *Until then:* item 3.2, assumed to last, with a diagnostic.
3. **A script's quit against a person's on macOS**, and against a logout. *Settled by* M8 on the hosted runner, from the
   current Apple event. *Until then:* every quit is `Attended`.
4. **Exit on Windows.** *Settled by* the owner's word, or a first-party app seen to do otherwise. *Until then:* as ruled; asking instead is
   one effect and one alert in the plan.

## Revisit if

- Somebody loses work to "Stop and Quit", or asks for "quit when finished": add it as a third answer on macOS, with the brief for's
  rules (opening something clears it).
- People report that Diogenes "will not quit" on GNOME or Windows, or find the process and not its surface.
- KDE's tracker stops falling back to a window, or `KJob` loses its locker. M2.M's run without a server would show it.
- An app has an operation whose job serves the document or the person depending on how it was started. Then `serves` belongs on
  `JobWork`, with the declaration as its default.
- Something appears that closing really would lose. Then `CloseRequested` gets its one question.
- GNOME's guidelines, or Files, gain a surface for work without a window.

## Amendments

### 2026-12-26: by M2.G

Appended by the package that wrote the store's share. Each fills a gap; none changes what was ruled.

1. **Item 1.3, a job for whoever looks at a document that is not open.** An app can start one, in answer to an end that came after the
   closing. It is started and told to stop in the same `update`, with a diagnostic: whoever waits for its end then hears of one.
2. **Item 2.3, `StoreView::prompt_document`** answers `None` for a question whose document has closed. It can change to that while the question is on
   the screen, which is when the realiser puts it again (item 4.5).
3. **Item 4.1, the name of the archive** is `StoreJobState::archive`: when its document has gone, nothing else in the store knew it.
4. **Item 5.3, "the jobs"** whose ends are waited for are those that outlive windows. A job that serves a document is told to stop and not waited for, as
   item 5.1 already has it for a listing: it may be one of a dead drive.
5. **Item 5.3, "opens are refused"** is so for every request that would begin something: an open, an operation, an action that performs one. An app that
   starts a job all the same, in a `notice`, gets one that is told to stop at once, and it is waited for like the others. Every question goes with `Proceed`, also one about no document.
6. **Item 5, several requests.** Each that was not refused is owed one `QuitDecided`, and all get the same. One that comes while the jobs stop is
   not refused, attended or not: it is decided already. One that nobody attends, while a person is being asked, is refused as item 5.6 has it.
7. **Item 5.2, `JobsUnfinished { jobs }`** follows what runs while it is open: a job that ends leaves the list and one that starts joins it, since `Proceed` stops them all.
8. **Item 5.6, the words:** "This app was not closed, because it is still at work: Extracting “backup.zip”, … and 2 more. Wait until that is done, or
   cancel it, and ask again." At most three are named. The sentence is in the store, as every refusal of a request is; `diogenes-job-proto` has those about how a job ended (0026 item 6.4).
9. **Until M2.L and M2.M** the shells of GNOME and KDE dismiss `JobsUnfinished`, as they do every question they cannot put, so their Quit does nothing
   while such a job runs. They end the app on `QuitDecided` and no longer when the last document has gone.

### 2026-12-26: by M2.I, for GNOME

Appended by the package that wrote GNOME's plan. Each fills a gap; none changes what was ruled.

10. **Item 3, a job whose window has closed while others are open.** "Without a window" is the app's, by item 4.1. In between, the job is in the popover of
    *every* window, as Files lists all operations everywhere: its own window is gone, and no notification is due.
11. **Item 4.4, a job that ends badly in the `JobsWindow`.** Where notifications do not last, or there is no server at all, the notification of item 4.6 may reach
    nobody, and the window would go with the failure in it. So if the end of a job has something to tell (it failed, left entries out, or left something
    behind), the window stays with that row, and gets a close button once no job runs. The reason against that button, that its meaning is unclear, is
    gone by then. The process ends when it is closed. In the popover such a row stays until the window closes, which 0013 C11 wants of an end that left something out.
12. **Item 4.1, several jobs** have one notification, as in Files, titled with their number and with a line for each. When one ends it has a
    notification of its own, so that a success does not take the place of a failure.
13. **Item 4.2, where the notification leads** has to be an action of the application's, since the shell reaches no other. It is a catalog action,
    `app.show-operations`, in no menu, there if the job of any operation serves the person.
14. **Item 5, the rule's name.** `gnome.action.quit-closes-every-window` takes the place of `gnome.action.role-quit`, as on KDE: it is the row of the role, with the keys.
    `quit_with_jobs` is `None` by the standard rules, and C15 fails if an action has the effect `QuitApplication` without it.
15. **C15** is in each platform's `conformance.rs`, where the others are. On macOS and Windows it has the half about a visible place; the half about
    `quit_with_jobs` comes with that field, in M2.K.

### 2026-12-26: by M2.K, for macOS and Windows

Appended by the package that wrote those two plans. 16 to 21 fill gaps; 22 is a question. None changes what was ruled.

16. **Item 3, a job whose window has closed while others are open.** On these two it goes to the `ProgressWindow` or `ProgressFrame` in that turn, whatever else is open: "without a window"
    there means without one of the *job's document*. GNOME differs (amendment 10) because its popover lists every job in every window, and these windows show only their own.
17. **Item 4.4, an end that has something to tell** stays in the progress window, as in GNOME's (amendment 11), and on Windows with a button "Close" in place of the bar. Once no job runs, macOS'
    window can be closed too. The same row stays in a document's window until that closes.
18. **Item 4.4, several jobs on Windows** are in one frame, as in Explorer's. So its title bar's Close cancels all of them, as if each row's Cancel had been pressed.
19. **Item 3, the `AppNotification`** comes when a job is done and its frame has gone without a word, and not while it runs, as the plan's documentation had it. Microsoft wants the end told by the
    progress dialog or by a notification, "but not both", and the frame shows the progress. On macOS the notification says every end while the app is not in front.
20. **Item 5, Exit** is one field of one row: `WindowsRoleRule::effect` of the role Quit, rule `windows.action.exit-closes-every-frame` in place of `windows.action.role-exit`. The question for the
    other answer to Deferred 4 is written, and is in the plan as soon as an action has the effect `Quit`, and only then.
21. **Item 5, `quit_with_jobs`** has its alert or prompt and, beside it, the reason and the words for several jobs. On macOS it is no option, so C15's second half asks there whether it can be
    answered both ways. The words of item 5.8 are as ruled; an informative text says what the buttons do not: "What is not finished is lost if it quits now."
22. **Item 4.5 on macOS, a question without a parent.** `NSAlert` is a sheet or stops the whole app, and Apple documents no third way (`docs/research/macos.md` §9.3). The plan says what was ruled.
    A sheet on the `ProgressWindow`, which is there whenever the job has no other window, would be the platform's own form. *Settled by* a ruling, or by M8 on the hosted runner showing that an
    alert's window can be shown by itself.

### 2026-12-26: by M2.L, for GNOME

Appended by the package that built GNOME's surfaces. Each fills a gap; none changes what was ruled. Amendments 10 to 13 were built as they stand.

23. **Item 4.6 and amendment 11, an end that no window has shown.** If a job ended with something to tell while there was no window, the next window has the row in its popover, whether it takes the place of the
    `JobsWindow` or comes after a notification. Else opening a window would make the failure disappear. Once a window has shown it, no later one does.
24. **Item 4.6, whose end is notified of:** that of a job that serves the person, as the rest of item 4. A listing that is done while another app is in front says nothing.
25. **Item 2.3, "a window that closes".** Where the platform closes the dialog and leaves the window, as libadwaita does for a close request, no window has closed: it is Escape, and answers what Escape does. Quit closes the documents and leaves the question unanswered.
26. **Item 2.3, the other questions.** One that is about no document and was put in a window that goes is dismissed, by Quit too, as 0021 item 5.4 has it of an empty window. Otherwise Quit would leave a file dialog without a window.
27. **Item 3.2, in a sandbox** the bus answers that nobody has the name, so whether it can be asked is told by `/.flatpak-info`.
28. **A notification of an earlier run** that did not end well is withdrawn when the app starts: what it says runs, does not.

### 2026-12-26: by M2.M

Appended by the package that built KDE's job surface and dialogs. Each fills a gap; none changes what was ruled.

29. **Item 3, a job that was told to stop** keeps the process until its worker has cleaned up. For KDE its `KJob` is over at once (0012 amendment 15), so one that is shown nowhere takes its place. That is no
    keeper of our own beside KDE's: it is the same one, and only for that while.
30. **Item 5, KDE.** Besides Qt's `quit` over the bus nothing sends a spontaneous `QEvent::Quit` in the runs made. No window asks about its tabs then (0021).
31. **Item 2.3.** A job's question goes along when its tab is detached or merged into another window, as the job's row does.

### 2026-12-26: by 0028

Appended after 0028 (answers to a job's question) was decided.

32. **Item 4.** A job's row says "Waiting for an answer" while a question of it is open, also one that somebody has left, and has the button "Answer…" beside its Cancel while there is such a one (0028 item 3).
33. **Item 4.5** applies to a question that was left as to any other: when its document closes it is put again, in a window without a parent.

### 2026-12-26: by 0040

Confirms amendment 5, which changes what was ruled and is right.

34. **Item 5.3 and amendment 5, "until then".** Also after `QuitDecided { ends: true }`: nothing is begun until the process has gone, and whoever asks for a quit then gets the same answer (0040 item 2).
35. **Item 5.5, the jobs end while the question is open.** One that the app begins because everything closes then is waited for, as amendment 5 has it.
36. **Item 2.3, the app's own questions.** One that is asked about a document that has closed is about none.

### 2026-12-26: by 0041

37. **Item 4, the row** of a job that is `CleaningUp` says so, "Cleaning up…", and its Cancel cannot be pressed (`cleaning_up`, on GNOME, macOS and Windows; 0041 item 13). KDE shows a cancelled job nowhere, as amendment 29 has it.

### 2026-12-26: by 0033 and 0039

Appended after both were decided. Not built: roadmap M3.M and M3.D to M3.H; M8.Mac-g and M8.Mac-d.

38. **Amendment 11, how long a row of an ended job stays.** One that needs attention has a close button, and goes by it or with its window. One of which only choices are to be told goes when another job of the document begins, too (0033 section 5).
39. **Amendment 22** is closed, and **item 4.5** stands for all four platforms: on macOS the question is an `NSWindow` of ours, titled, not modal, without a parent, which does not take the keyboard (0039 items 1 to 3).
40. **Items 5 and 6 on macOS.** The window of every sheet of a job's question, and of a refusal, has `preventsApplicationTerminationWhenModal = false`. Else a Quit ends there and nobody is asked (0039 item 5).

### 2026-12-27: by M3.G, on GNOME

41. **Amendment 25 no longer holds for a question of a job.** The window closes with the first request, and item 2.3 applies (0028, amendment 24, with its reason; it wants a second reading). It does hold for every other dialog. How it is done: `crates/diogenes-realise-gnome/src/closing.rs`.
42. **Item 4.6 and amendment 24, "no window is in front":** no window *of an archive or an empty one*. The small window for jobs, or a question by itself, has no place for a toast, so that a job that ends while one of these is in front is notified of.

### 2026-12-27: by 0049

Built with roadmap M3.U.

43. **Item 2.3** is unchanged and common to all four. To be read with it: "This holds for whatever closes the window. Whether a window can be closed while a question is in it is the platform's to say."
44. **Amendment 41 is replaced by 0049:** on GNOME a person's request closes neither the window nor the question, and a program's closes the window. `closing.rs` is gone. **Amendment 25** holds for dialogs that are no job's; for a job's question the dialog is not closed either.

### 2026-12-27: by 0051

Built with roadmap M3.W, in the plans; neither platform has a realiser yet.

45. **Item 5.8, the words, and amendment 21 with them:** "Diogenes still has an operation in progress." (on Windows without the full stop), above the text the job as its row has it, "Extracting “backup.zip”", and then as before what is lost. Of several jobs the words are as they were. "Is still extracting" needed a small letter that nobody had declared.

### 2026-12-27: by the second reading of M3

46. **Amendment 32, "beside its Cancel",** is not so on GNOME: there "Answer…" stands below the text of the row (0033 amendment 42, and 0028 amendment 27).

### 2026-12-27: by 0054, as built by M8.Both-a

47. **Amendment 37, KDE.** Its plan has "Cleaning up…" too (`KdePlan::cleaning_up`), for a job that has *done* everything and takes back what came to nothing. It went on saying "Extracting". One that was cancelled is shown nowhere, as before.

### 2026-12-27: by 0058 (built on 2026-12-31: roadmap M3.AG)

48. **Item 4.6 and amendment 24, on GNOME:** the end of a job that is told in 0058's alert is notified of also when that alert is over a window of ours that is not the active one, and the notification is withdrawn when the alert closes. The old text stands as history.

### 2026-12-31: by 0070 (built on 2027-01-01: roadmap M3.AN; the record on the disk is M8.Both-b's and not built)

49. **Amendment 11, "if the end of a job has something to tell (it failed, left entries out, or left something behind)":** a cancelled job that left finished things in place, or of which nobody can know, has something to tell as well. So its row waits for the next window (amendment 23), stays until it is closed (amendment 38), and is in the small window for jobs where notifications do not last.
50. **Item 4.6, on GNOME:** the notification of such an end has the sentence of 0070 section 3 as its body.

### 2027-01-02: by 0066 amendment 20 (third reading at the end of M3)

51. **Item 5, "The realiser dispatches one `CloseRequested` with all open documents" (departs in the means, not in what is ruled):** on GNOME, on KDE for a `quit` from outside, and on Windows it dispatches `CloseEverythingRequested`. That closes the same documents, and refuses what still waits for its place besides. Nothing asks, and the jobs go on, as before.
