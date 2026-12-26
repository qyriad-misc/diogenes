# Brief for: a job belongs to the app; the plan says where it shows without a window; only ending the process asks

**Summary.** A job whose product is a file outlives the document and the window it was started from, so closing either asks nothing on its account; the process stays until the job ends and shows it on the surface that the plan *already* names for "no window". Only `QuitRequested` asks, once, through the store, with "quit when finished" as the default answer. This is what Files does and what Microsoft's guidance asks for, and KDE's job class is built for it; where the strawman went beyond the evidence, I have cut or corrected it.

## 1. What I changed in the strawman

| Strawman | Here | Why |
|---|---|---|
| Closing never stops a job | Closing never stops a job **that writes somewhere**. A listing goes with its document | A listing's only product is the document. The archiver already does this: `stop_listing` on `StoreNotice::DocumentClosing` (`apps/archiver/core/src/application.rs`) |
| A job "holds its own handle (`0007` D4.3, pinning)" | The worker is another process and opens the archive itself (`0008` §1) | D4.3 pins the *backend and seal*, not a handle. The conclusion stands, for another reason |
| `StaysForJobs { announced_by }` | no `announced_by` | Every `<P>JobPlan` already has `without_window` (`without_frame` on Windows). A second statement could contradict it |
| Windows is `AsksBeforeTheLast` | Windows is `StaysForJobs` | Its checked-in plan already says `without_frame: [ProgressFrame, AppNotification]` |
| Any realiser may fall back | Only GNOME's plan has a fallback, and the plan states both branches | KDE's tracker brings its own (§3). macOS and Windows show a window of ours |
| KDE: a `QEventLoopLocker` for each job | nothing to add | `KdeJobView` *is* a `KJob` (`0004` D5.4), and a `KJob` contains one |
| "Quit when done" under `NSTerminateLater` | answer *no* to AppKit, and terminate when the last job ends | `NSTerminateLater` runs the run loop in the modal-panel mode until answered ([Apple](https://developer.apple.com/documentation/appkit/nsapplication/terminatereply/terminatelater)). That suits a question, not forty minutes |
| No new store state | one field, `quit_when_idle` | macOS does not end by itself, so somebody must remember the answer |
| Quit's question is "declared" | a stock kind of prompt | Every app with jobs needs it. An app should not have to declare it |
| KDE objects to logout with `commitDataRequest` | not promised on Wayland | see §5 |

## 2. The shape

```rust
// diogenes-plan: one node per platform, resolved by a rule. Gnome's in full:
pub struct GnomeWithoutWindowsPlan { pub then: GnomeWithoutWindows, pub because: Because }
pub enum GnomeWithoutWindows {
    /// Hold the application until the last job ends. Jobs show as each
    /// `GnomeJobPlan::without_window` says.
    StaysForJobs { if_unannounced: GnomeUnannouncedJobs },
}
/// The notification server is absent, or cannot keep a notification.
pub enum GnomeUnannouncedJobs { AskBeforeTheLastWindow, StayUnannounced }

pub enum KdeWithoutWindows     { StaysForJobs }   // KIO's tracker falls back by itself
pub enum WindowsWithoutWindows { StaysForJobs }
pub enum MacosWithoutWindows   { Stays }

// diogenes-store
Intent::CloseRequested { documents: Vec<DocumentId>, jobs_left: JobsLeftByClose }
/// A fact about the session, reported by the realiser. The store still knows no window.
pub enum JobsLeftByClose { Shown, Unannounced }

Intent::QuitRequested { attendance: RequestAttendance }

PromptQuestion::JobsUnfinished { jobs: Vec<JobId>, leaving: JobsUnfinishedLeaving } // Quit | LastWindow
PromptAnswer::JobsUnfinished(JobsUnfinishedAnswer)   // StopThem | LetThemFinish | (Dismissed = stay)
```

`update` decides all of it, so `cargo test` reaches it on Linux:

- **`CloseRequested`**: with `Shown`, close at once. With `Unannounced` and an unfinished job, raise one `JobsUnfinished` for the whole intent, and close all or none (`0021` item 3.5).
- **`QuitRequested`**: no unfinished job, end. `Attended`, ask. `Unattended`, refuse, and name the jobs in the refusal.
- **`LetThemFinish`** closes every document and sets `quit_when_idle`. Opening something clears it.
- **`StopThem`** cancels each job, and the app ends when each has *ended*, so clean-up is reported and not cut off.

**One defect must be fixed with this ruling, whoever wins.** `StoreState::drop_document` removes every prompt whose `about` is the closed document. If M2.G files a job's conflict prompt under its document, closing that document deletes the question while the worker waits for the answer. A job's prompts must be about the job.

## 3. The evidence, by platform

**GNOME.** I read the current source, which the motion had not. Files calls `g_application_hold` when an operation starts, with the comment "hold GApplication so we never quit while there's an operation pending", and releases it on `finished`. On `last-window-closed` it sends a notification with "Show Details" ([nautilus-progress-persistence-handler.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-progress-persistence-handler.c)). Its Quit only closes the windows ([nautilus-application.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-application.c)), so with the hold in place, *Quit in Files means "quit when finished"*. The HIG advises against progress windows "since the consequence of closing the window can be unclear" ([HIG](https://developer.gnome.org/hig/patterns/feedback/progress-bars.html)). Our GNOME shell already holds the application this way (`shell.rs`, `keep_alive`).

**KDE.** `KJobPrivate` has a `QEventLoopLocker` commented "prevents QCoreApplication from exiting when the last window is closed until the job has finished running" ([kjob_p.h](https://github.com/KDE/kcoreaddons/blob/master/src/lib/jobs/kjob_p.h)). Qt honours it for the last window's closing ([qguiapplication.cpp](https://github.com/qt/qtbase/blob/dev/src/gui/kernel/qguiapplication.cpp), `canQuitAutomatically`). Without a job-view server, KIO's tracker shows the job in a `KWidgetJobTracker` window ([kdynamicjobtracker.cpp](https://github.com/KDE/kio/blob/master/src/widgets/kdynamicjobtracker.cpp)). Dolphin's `closeEvent` asks about several tabs and about a program running in its terminal panel, and about no file operation ([dolphinmainwindow.cpp](https://github.com/KDE/dolphin/blob/master/src/dolphinmainwindow.cpp)). Ark's asks nothing at all ([mainwindow.cpp](https://github.com/KDE/ark/blob/master/app/mainwindow.cpp)). I did not run Ark, so I do not claim that its extraction survives the destruction of its part.

**Windows.** Microsoft's dialog guidance says it outright: "Implement modeless progress dialogs so that they continue to run even if the owner window is closed", under a picture of a file copy ([Dialog Boxes, "Progress dialogs"](https://learn.microsoft.com/en-us/windows/win32/uxguide/win-dialog-box)). That page dates from Windows 7, and I found no newer page that replaces it. A second fact settles the *kind* of surface: Windows "does not allow … applications without a visible window to cancel shutdown" ([Shutdown Changes](https://learn.microsoft.com/en-us/windows/win32/shutdown/shutdown-changes-for-windows-vista)). A notification alone would leave the job unprotected, so `ProgressFrame` is the necessary half of `without_frame`.

**macOS.** The app stays when its last window closes unless its delegate says otherwise ([Apple](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminateafterlastwindowclosed(_:))). The checked-in plan gives a windowless job a `ProgressWindow`, "as Finder's for copying".

## 4. The table

"Asks" means one question for the whole gesture. All rows assume an unfinished job that writes somewhere.

| | GNOME | KDE | Windows | macOS |
|---|---|---|---|---|
| **Document closes** | no question | no question; `before_closing_several` stays the only one | no question | no question |
| **Last window closes** | stays; notification. Asks only if unannounced | stays; Plasma's job view, or KDE's own window | stays; `ProgressFrame` | stays, as always; `ProgressWindow` |
| **Quit** | asks | Quit closes a window (`0019` D15), so see above | asks | asks; `NSTerminateLater` only while the question is open |
| **Unattended quit** | refused | refused, *if* Qt's own `quit` can be intercepted (§5) | refused | refused, *if* the realiser can tell a script's quit from a person's (M8 to show) |
| **Session ends** | `gtk_application_inhibit` | §5 | `ShutdownBlockReasonCreate` on the visible frame | Quit's question |
| **Killed outright** | abort and clean; the journal sweep reports | same | same | same |

**A job that writes the archive** changes nothing at close. It works on a staged file and replaces the archive in one step (`0008` §5), so closing the view loses nothing.

## 5. Two worked examples

**A. Extracting 40 GB; the person closes the only window.** The realiser dispatches `CloseRequested { [d], Shown }`, and the document and its window go.

- *GNOME:* the hold keeps the process. The notification reads "Extracting “backup.zip”" with "Show Details", which presents a window whose jobs popover has the row. When the job ends, the notification is replaced by one that says so, and the process ends.
- *KDE:* Plasma's job view goes on with its Cancel, which arrives as `JobControlRequested`. When the `KJob` goes, so does its locker, and Qt quits.
- *Windows:* `ProgressFrame` appears with the bar and Cancel, and has a taskbar button. When it closes, the app ends.
- *macOS:* `ProgressWindow` appears; the app stays afterwards.

*Then a conflict arises.* The prompt belongs to the job, so it survived the document. Nothing takes the focus. The surface changes to "Waiting for an answer", and activating it puts the question: on the progress window on Windows and macOS; in a message box without a parent on KDE; and on GNOME in the window that the notification opens (`adw_dialog_present` also takes no parent and then makes [a window of its own](https://gitlab.gnome.org/GNOME/libadwaita/-/raw/main/src/adw-dialog.c)). If nobody answers, the other entries still commit (`0008` §3), and the job waits, visible and cancellable.

**B. Adding files to `photos.zip`; the person chooses Quit.**

- *macOS:* AppKit asks, the realiser dispatches and returns `NSTerminateLater`, and the store raises `JobsUnfinished`: "Diogenes is still adding files to “photos.zip”." The buttons are **Quit When Finished**, **Stop and Quit** and **Cancel**. The first replies *no* and sets `quit_when_idle`; the progress window stays, and the app ends after the commit. If it was a logout that asked, *no* also stops the logout, which the person has just chosen.
- *GNOME, Windows:* the same question. The first answer leads to the windowless state of example A.
- *KDE:* Ctrl+Q closes the window. No question; Plasma shows the job.

In each case "Stop" leaves the old archive whole, because nothing is replaced before the commit.

**Session end on KDE is weaker than the strawman says.** At logout Plasma has KWin close the Wayland windows. After 10 seconds KWin offers "Cancel Logout" for those still open, and it logs out anyway after 2 minutes ([sm.cpp](https://github.com/KDE/kwin/blob/master/src/sm.cpp)). Qt's Wayland session manager restores windows and has no commit-data step ([qwaylandsessionmanager.cpp](https://github.com/qt/qtbase/blob/dev/src/plugins/platforms/wayland/qwaylandsessionmanager.cpp)). So our window closes, the job has no say, and abort-and-clean follows. KDE's portal accepts a "block logout" flag ([inhibit.cpp](https://github.com/KDE/xdg-desktop-portal-kde/blob/master/src/inhibit.cpp)), but I did not find what consults it. M2.M should try it. Until then this is a recorded limitation. Likewise unproven: that the realiser can intercept `org.qtproject.Qt.QCoreApplication.quit`. If it cannot, that call is abort-and-clean.

## 6. What it costs

1. **A process can live without a main window.** That is the point, and it is bounded: it ends with its last job, and every platform shows it.
2. **`0006` D4 row 6 must be amended.** It says of a close request "running jobs raise a prompt". `0008` left quitting to the frontends, and `0006` settled closing in a parenthesis, without argument. Row 7's "confirming it aborts and cleans" becomes one of three answers. I ask for this openly.
3. **`ProgressFrame` and `ProgressWindow` become required, not optional**, in M8. Both were already in the plans, because a job started from Explorer or Finder never had a window.
4. **On Plasma, logging out can kill a job without a question** (§5).

## 7. Objections

**"The fallback is a rule in disguise."** The rule is in the plan, with its `Because`: *if unannounced, ask*. The realiser contributes one Boolean fact, as `0008` §1 already has it: `on_worker_unavailable` is policy as data, and the host reports the fact and records a diagnostic. Files probes the same fact (`server_has_persistence`), and where it is false holds on in silence. We do better, and a caller who prefers Files' way sets `StayUnannounced`.

**"Closing a window should stop what it was doing; ask."** File Roller goes further: while it is busy, its close handler simply returns ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c), `fr_window_close`). That is the nearest app to ours, and the strongest evidence against me. But it is a dead button, which nobody should copy, and a question at every close is the same refusal made polite. It would interrupt the common, harmless case, and on KDE it would follow the question about tabs, which the motion calls a defect.

**"People will not know that it is still running."** They are shown it in the place where that desktop shows file operations. Where no such place exists, they are asked.

**"The three-way question is too much."** Two answers would force a choice between losing the work and not leaving. The third is what Files' Quit does without asking. As the default, it makes the careless answer the safe one.

## 8. What to build, and how to show it

- **M2.G:** the two intents, `JobsUnfinished`, `quit_when_idle`, and job prompts that outlive a document. All of it is plain `update` tests.
- **M2.L:** the notification; the probe; the fallback. Under `headless-run`, use a stand-in for `org.freedesktop.Notifications` that does or does not claim `persistence`, and none at all: three runs, three outcomes. GNOME Shell does claim it ([notificationDaemon.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/raw/main/js/ui/notificationDaemon.js)). How to probe from inside Flatpak is open.
- **M2.M:** the job-view double it already owes, and a run *without* one, where KDE's own window must appear in the screenshot. Close the last window in both, and assert that the process ends after the job and not before.
- **M8:** the two progress windows, and the shutdown reason. Until Windows has its frame there is no Windows realiser to misbehave, so no interim rule is needed.
