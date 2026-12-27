# Motion 41 — The app is told to quit, and there is something that nobody has been told yet

(Raised by `0033` amendment 47, which wrote down what KDE's realiser does after it had been built, and by the second reading of M3, which finds that GNOME's does the opposite and that KDE's plan says of refusals what its realiser does not do.
Due before M8 builds the same place on macOS and Windows, whose plans leave it open.)

## Question
*An extraction ended after its window had closed, and two files are missing. A small window or a box says so. Nobody has read it yet, and the app is told to quit from outside: over the bus, from GNOME's dash, by the end of the session.
Does the app stay until it has been read, or does it go, and what of what it had to say?*

It needs lasting shape. It is one promise ("nothing is lost without a word") against another ("a quit quits"), two realisers have answered it differently without a ruling, and two more will be built on the answer.

**What is not in question.** What is said *in a window that somebody closes* goes with it: `0033` section 5, "by its close button, or with its window". A job that still *runs* goes on: `0027` item 5. This is about ends, and refusals, that have no window of an archive to be in.

## What the code does (read, at commit `ece0cca`; "run" where a milestone has it)

| | GNOME | KDE |
|---|---|---|
| **What tells an end without a window** | a notification. Only where the session's notifications do not last (`WhileNotificationsDoNotPersist`), also the small window for jobs, with a close button once no job runs | a box: the report, or the failure. For a failure Plasma's list has it as well (`errorText`) |
| **Quit from outside** | `app.quit` → `close_every_window` (`shell.rs:283`) → `jobs.close_window()` (`job/mod.rs:171`): the small window closes if nothing runs, **read or not**. Quitting with a report open over it was run: status 0 (`docs/milestones/m3/gnome.md`) | `quit_from_outside` (`shell.rs:204`) closes the app's windows and nothing else. A box without a parent stays, and keeps the process. In a test on the real Qt: `a_quit_and_a_report_without_a_window` (`tests/jobs.rs`) |
| **what its code thinks of that** | the handler of that close empties `untold` with the words "Whoever closes it has read what it had to tell" (`job/mod.rs`, `show_window`). After a quit that is not so | "It came by itself, and is all that anybody is told of the job" (the test's own words) |
| **A refusal without a window** | closed with the quit: `refusals.close_all()` (`refusal.rs:80`) | **stays, and keeps the process**, by reading: nothing in `quit_from_outside` touches it |
| **what the plan says of that** | "an app that was told to quit does not wait for it" (`gnome.rs:1690`): so it is | the same sentence (`kde.rs:1884`): **so it is not** |

Three more things:

1. **KDE's test does not test that.** `a_quit_does_not_wait_for_it` (`tests/refusals.rs`) dispatches `Intent::QuitRequested`. By `0027` item 5 "No command sends `QuitRequested`" on KDE. The only quit from outside goes another way. So `docs/milestones/m2/kde.md` ("an app that is told to quit does not wait") rests on a path that nobody takes.
2. **GNOME is not of one mind.** If the job still *runs* at the quit, it goes on, and when it then fails, the small window opens and stays until it is closed (`show_window`; `0027` amendment 11). If it failed a second *before* the quit, the same window is thrown away.
3. **The log does not have it all.** A failed job is `StoreDiagnostic::JobFailed`, which goes to GNOME's log and to KDE's stderr. Of a job that *left something out* the store writes nothing (`keep_account`); what the engine says of single entries is `g_info` on GNOME and a category that is off by default on KDE.

## What has been ruled
- **`0027`** item 2.2: "An unattended close is the same: it succeeds, and the job runs on." Item 4.1 to 4.6: what a process without a window owes the person; 4.6: "A failure says so." Item 5: on GNOME and Windows Quit closes every window; on KDE "a script's quit loses no work". Item 6: a logout is held up "only for `jobs_that_outlive_windows()`".
  Amendment 11: where a notification may reach nobody "the window stays with that row … The process ends when it is closed." It does not speak of a quit. Amendment 17 has the same for macOS and Windows.
- **`0033`** section 5: KDE's report comes by itself where there is no window. Amendment 47: "One without a window came by itself and is all that anybody is told, so the app waits until it has been read, also after a `quit` from outside." Written by whoever found it built; ruled by nobody. It says nothing of a *failure's* box, which goes the same way (`put`, `job/ending.rs`).
  Amendment 38: an end that is only as somebody chose may go untold.
- **`0030`** section 4, item 3: an alert "never delays a `QuitDecided { ends: true }`". Amendment 9: on GNOME neither does it delay Quit, "the alerts are closed with them". Amendment 11: "nothing waits for an answer, and the log has it".
- **`0049`** item 4: "a question does not hold up a program"; "Nobody at a bus call can see a bell or answer a question."
- **The owner, `0019` D15:** "I guess for now we'll say quit on KDE should close just the current window". So on KDE a person's Ctrl+Q is no quit from outside and never meets this. On GNOME Ctrl+Q, the bus and the dash are one action.

## What the platforms do
Looked up on 2026-12-27; with more in `docs/research/gnome.md` section 19 and `docs/research/kde.md`, "Told to quit from outside". All read, none run.

| | |
|---|---|
| **Who quits a GNOME app from outside?** Often a **person** | the dash's and the overview's "Quit" is `shell_app_request_quit`, which activates `app.quit` if the app exports it ([shell-app.c](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/shell-app.c#L1243), [appMenu.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/appMenu.js)). The list of background apps does the same, and if the *call* fails, `flatpak kill` ([backgroundApps.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/status/backgroundApps.js)). It cannot be told from a script |
| **Files** | its Quit closes each window ([nautilus-application.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-application.c#L691)). It holds the application while an operation *runs* and lets go at its `finished`, unseen or not. The notification of the end says "All file operations have been completed", and is sent only if notifications last ([persistence handler](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-progress-persistence-handler.c)). **So nothing unseen keeps Files** |
| **`g_application_quit`** | "The hold count is ignored" ([gapplication.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gapplication.c#L2984)). Ours does not call it |
| **What outlives a GNOME app** | the Shell keeps the notifications of `org.gtk.Notifications` itself and saves them, so that they are there after its own restart ([notificationDaemon.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/notificationDaemon.js), `_saveNotifications`). The guidelines: "Don't rely solely on notifications … they might not always be seen" ([notifications](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/patterns/feedback/notifications.rst)) |
| **Who quits a KDE app from outside?** Mostly a program | `kquitapp6` calls `quit` on `/MainApplication` ([kquitapp.cpp](https://invent.kde.org/frameworks/kdbusaddons/-/blob/v6.33.0/src/tools/kquitapp/kquitapp.cpp)) |
| **Qt by itself** | `QApplicationPrivate::handleQuitEvent` closes all windows, a message box among them, and quits unless one refuses ([qapplication.cpp](https://github.com/qt/qtbase/blob/6.12/src/widgets/kernel/qapplication.cpp#L1679)). **So Ark's box about a failed extraction goes with a `quit`, read or not** (inferred). We take that event away from Qt (`0027`) |
| **Ark** | a failure without a window is a `KMessageBox::error` without a parent ([batchextract.cpp](https://invent.kde.org/utilities/ark/-/blob/master/app/batchextract.cpp#L131)). Closing its main window closes every other window of the process ([mainwindow.cpp](https://invent.kde.org/utilities/ark/-/blob/master/app/mainwindow.cpp#L408)) |
| **What outlives a KDE app** | Plasma keeps a job that ended with an error and shows its text ([job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/job_p.cpp), `finish`, `text`). Of one that ended well with things left out we tell it nothing |
| **The end of a GNOME session** | an app may hold it up with `gtk_application_inhibit`, meant for "an operation that should not be interrupted", and "should not expect that they will always be able to block the action" ([gtkapplication.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkapplication.c#L1067)). At the portal's `Ending` GTK itself calls `g_application_quit` ([gtkapplication-dbus.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkapplication-dbus.c#L136)), and the session gives its clients ten seconds ([gsm-manager.c](https://gitlab.gnome.org/GNOME/gnome-session/-/blob/main/gnome-session/gsm-manager.c#L412)) |
| **The end of a Plasma session** | KWin closes the windows, and after 10 s names those that are left (`0027`, "What was checked"). `QSessionManager` could cancel it, but Qt sends `commitDataRequest` in its X11 plugin only, and Plasma 6.8 has no X11 session (the same). A box closes when it is told to |

macOS and Windows: what Finder or Explorer do is not verified. Our plans: `MacosProgressWindowPlan` and `WindowsProgressFramePlan` stay with a row that has something to tell, and neither says what Quit or Exit does then. The store's question before a Quit on macOS counts jobs that *run*, so an unread row would go without a word.

**The small window hardly exists on GNOME itself.** There notifications last, so the end is in the Shell's list and the process is not kept at all. It is there in sessions without a lasting server: sway, a bare compositor, and our own runs. On KDE the box is always there.

## The options

### (a) What came by itself is waited for; a refusal is not
On all platforms an end that nothing outside the process tells keeps the process until it is read, through any quit but the session's. A refusal, and whatever stands over a window, goes with the quit.

- **Costs:** GNOME: `close_every_window` leaves the small window alone. KDE: `quit_from_outside` closes the boxes of `KdeToldRefusals`, and the test asks as from outside. Plan: a field on `GnomeJobsWindowPlan` and `KdeQuitFromOutsidePlan` (and the two others), `untold_ends: PlanUntoldEnds::{ StayUntilRead, GoWithTheQuit }`, so that the realisers hold no rule.
- **Gives:** a missing file is always told. A failure a second before the quit and a second after are treated alike. The plan's sentence on refusals becomes true.
- **Strongest objection:** a quit that does not quit. Nobody at a script reads a box; `kquitapp6` before an update leaves a process for days. It is what no first-party app does, and `0049` has just said that a question does not hold up a program.

### (b) A quit ends everything
Boxes, reports and the small window close on both. What had something to tell is written to the log first.

- **Costs:** KDE closes what `jobs` keeps in its list of boxes. The store writes a new `StoreDiagnostic` for a job that left something out and was not read, since today none exists. `0033` amendment 47 is overturned.
- **Gives:** what Files, Qt and Ark do. A quit is a quit.
- **Strongest objection:** the person who finds two files missing next week was told nothing, and a log on stderr of an app that a dash started is read by nobody. KDE's own page: "Silent failure: Never ever ever" (quoted in `0033`). And a job that still runs is *not* ended by the quit, so "a quit is a quit" is not even true.

### (c) As built, each written down
GNOME throws away, KDE waits.

- **At its strongest:** the two are not alike. GNOME's small window is a stopgap outside GNOME; KDE's box is the main place. **Strongest objection:** no reason of either platform's idiom has been given for the difference, and Qt's own default is the opposite of what we do on KDE. KDE's plan has to be corrected in any case.

### (d) It goes, and is told where the app is not needed
At a quit, whatever nobody has read is handed to something that outlives the process: on GNOME the notification that is there already; on KDE Plasma's list (a job that left things out ends with its sentence, as `AsChosen` does now), or a `KNotification`; where neither lasts, the app writes it down and tells it **when it next starts**, as it does with a leftover (`StoreLeftover`, `0033` section 6).

- **Costs:** a small file, an entry of `StoreLeftover`'s kind with a class and a count, one row in two plans. `KNotification` is not bound (`0033` Deferred 2).
- **Gives:** both promises.
- **Strongest objection:** the most to build, for a coincidence: an end, no window, no lasting notification, and a quit before anybody looked. Told a week later "2 items were left out of “a.zip”" helps little, and names of files stay on a disk.

## Proposition (a strawman, written to be attacked)

**Option (a), on all four platforms, by one field in each plan.** An end that came by itself, and that nothing outside the process tells, is the last word on somebody's files, and a quit from outside does not take it away: the app stays, with that one small window or box, until it is closed, and a second quit does not change that. This holds for a job that failed as for one that left something out.
A refusal answers a gesture that somebody has just made, and goes with any quit; KDE's realiser is mended to do what its plan says. The end of a session is held up for neither: only running work inhibits a logout, as `0027` item 6 has it.

The advocate against champions (b), or (d), and says who reads the log.

## What a ruling must decide
1. For each of: a failure, a report of things left out, a leftover's message, a refusal: does it survive a quit from outside? On each platform, and where they differ, why.
2. Whether a quit by a *person* (GNOME's dash and Ctrl+Q) and one by a *program* are to be told apart, given that `app.quit` cannot tell them.
3. What a **second** quit does while something is unread.
4. What the end of a session does. Whether unread words may ever inhibit it.
5. Whether a lasting notification counts as "told", so that GNOME proper need do nothing, and whether Plasma's list does for a failure on KDE, so that its box need not hold the process.
6. If anything goes untold: what the log gets, and at which level.
7. Which field of which plan says it, and whether C15 checks it.
8. KDE's refusals: the realiser is mended, or the plan's sentence is. The test uses the real way in either case.
9. What macOS' Quit and Windows' Exit do with a `ProgressWindow` or `ProgressFrame` that only tells.

## Things the advocates should weigh
- `0027` says that a process without a window owes the person a visible place and a way to stop it. A box that waits is both. Is it also a process that "will not quit", which its "Revisit if" names?
- How long is an app kept that nobody looks at? A box on another virtual desktop may stand there for weeks, with a whole app under it.
- With notifications that last, the names are gone all the same: nothing holds the process after the end, and a click on the notification starts an app that no longer knows the job (by reading). So on GNOME proper *how many* is told, and *which* is not. Whoever argues for (a) with the names should say whether that is good enough, and why it is not for KDE.
- Ctrl+Q on KDE closes one window by the owner's word, and the box stands without one. Would a person expect the box to go when their last window does?

## Meanwhile
As built on both. **Mend without waiting**, since any ruling needs it: KDE's test of a refusal asks as from outside (`KdeApplication::ask_to_quit_as_from_outside`), so that it shows what is so. By reading it will fail, and then it shows that plan and realiser differ.

## Not checked
Nothing was run for this motion: not KDE's refusal under a real `quit`, not Ark's box under one, not GNOME Shell's "Quit". Whether KDE's box is seen at all on a desktop where it does not take the focus is not known. A logout was tried on neither desktop. The sources are of the `main` and `master` branches unless a version is named.
