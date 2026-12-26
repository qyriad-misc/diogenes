# Motion 16 — Jobs that are still running when a document closes, when the last window closes, or when the app is asked to quit

(This is the ruling that `0008` "Consequences" left to the frontends, that
`0010` Deferred 5 answered provisionally for GNOME only, and that `0021`
item 6 handed on: "Whoever rules that has both facts in one place, the
realiser's turn: no windows, and `view.jobs()` with one that has not ended."
It is due before roadmap packages M2.G, which builds the store's one question
for a `CloseRequested`, and M2.L and M2.M, which build each desktop's job
surfaces. `0019` D15 has since made it KDE's question twice over: Quit there
closes the window it was invoked in.)

## Question
*A job is running. The person closes its document, or the last window, or
asks the app to quit, or the session ends. What happens on each platform,
who decides it, and where is that written?*

Four moments, which the rulings so far keep apart and which this motion must
answer separately:

1. **A document closes** whose archive a job is reading (Extract) or writing
   (compress in place, add, delete: M3 and M5). `0021` item 3.5: from M2.G a
   `CloseRequested` "asks at most once, and closes all or none". It does not
   say *when* there is anything to ask.
2. **The last window closes** and a job has not ended. `0021` item 6: that is
   not `QuitRequested`, and the store learns of no window.
3. **The app is asked to quit** (`QuitRequested`): Quit on macOS, GNOME and
   Windows; on KDE nothing a person can press (`0019` D15), but
   `org.qtproject.Qt.QCoreApplication.quit` over D-Bus still arrives.
4. **The session ends** (logout, shutdown), which each platform announces in
   its own way and lets an app delay or object to.

Fixed and not to be reargued: one worker process per job by default, and the
engine's answer to losing its supervisor is abort-and-clean
(`0008` §1, `JobOnSupervisorLoss::AbortAndClean`, "v1: the only implemented
value"; `FinishHeadless` is declared and unbuilt, and this motion may not
assume it exists); the store has no window (`0021`); idiom is resolved ahead
of time into the checked-in plans with a `Because` on every node, and
realisers hold no rules (`0001`); platform job facilities are *views* of the
store's jobs (`0008` §6); an unattended origin never raises a prompt
(`0012` C8, `0013`); `0019` D15.

## Facts in hand (verify them; some are from search results, not from sources read)

- **GNOME Files** holds its `GApplication` for the length of each file
  operation and posts a notification while operations run with no window
  (`docs/research/gnome.md` §1.3; nautilus
  `src/nautilus-progress-persistence-handler.c`, read only in an old copy:
  <https://git.stg.centos.org/source-git/nautilus/blob/4406fa577966acd14e07f14bfd3f6188fcb54d46/f/src/nautilus-progress-persistence-handler.c>).
  The current source was not read for this motion.
- **KDE.** A `KJob` holds a `QEventLoopLocker` while it lives, so an app with
  running `KJob`s does not end when its last window closes, and ends when the
  last job does (<https://bugs.kde.org/show_bug.cgi?id=471941>;
  <https://mail.kde.org/pipermail/kde-frameworks-devel/2013-September/004839.html>).
  In Qt 6 the quit lock is no longer switched off by
  `setQuitOnLastWindowClosed(false)` (<https://bugs.kde.org/show_bug.cgi?id=484405>).
  Diogenes' jobs are not `KJob`s by necessity: the job view in Plasma's
  notification area can be driven over D-Bus alone
  (`docs/research/kde.md` §4.4). What Ark and Dolphin do when their last
  window closes mid-job was **not** looked up for this motion, and the owner
  names those two as what KDE-assed means (`0019`).
- **macOS.** An `NSDocument` app does not end with its last window.
  `applicationShouldTerminate:` may answer `NSTerminateLater`; spike S-series
  ran "`NSTerminateLater`, then no; again, then yes" and it passed
  (`docs/research/macos-spikes.md`).
- **Windows.** Explorer has no Exit, and the last window's closing ends the
  app (`docs/research/windows-idiom-rules.md`); its copy progress is a
  top-level window of its own, which outlives the folder window it was
  started from.
- The headless sessions here have no Plasma and no GNOME Shell, so a
  notification's or a job view's presence cannot be assumed at run time.

## Proposition (a strawman, written to be attacked)
**A job belongs to the app, not to a document or a window; what the app does
with no window is a plan node; only ending the process asks.**

- **Closing a document never stops a job and never asks because of one.** A
  job holds its own handle on the archive (`0007` D4.3, pinning). The store
  asks before a `CloseRequested` only for what would be *lost* by closing,
  and a running job is not lost by it. (What a job that *writes* the archive
  means for a document that is reopened is `0026` item 2's.)
- **Each plan gains one node, `<P>WithoutWindowsPlan`**, resolved by a rule
  with its `Because`:
  - `Stays`: the app lives on without windows as a matter of course (macOS).
  - `StaysForJobs { announced_by }`: the process is held until the last job
    ends, then ends. `announced_by` names the platform's own surface that
    shows the jobs and leads back to a window: GNOME's notification
    (`0010` Deferred 5's interim, made the rule); KDE's job view in the
    notification area, and a `QEventLoopLocker` for each job, as `KJob` does.
  - `AsksBeforeTheLast`: there is no surface outside a window, so the last
    window does not close without a question while a job runs (Windows, until
    its plan has a progress window of its own; and the fallback named below).
- **The realiser may fall back, and only in one direction.** If the surface
  that `announced_by` names is not there at run time (no notification server,
  no `org.kde.JobViewServer`), the realiser behaves as `AsksBeforeTheLast`
  and records a diagnostic. That is a fact about the session, not a rule, so
  it does not break "realisers hold no rules"; the plan names the fallback.
- **`QuitRequested` with jobs running asks once**, through the store, as a
  declared prompt with three answers: stop the jobs and quit; quit when they
  are done (the app goes windowless as above, where the plan allows it); and
  cancel. An unattended origin gets a refusal, not a prompt. On macOS the
  realiser answers `NSTerminateLater` while the question is open.
- **Session end**: the realiser registers the platform's objection while a
  job runs (GTK's `gtk_application_inhibit` with logout; Qt's
  `QGuiApplication::commitDataRequest`; `NSTerminateLater` again;
  `ShutdownBlockReasonCreate`), with the job's `Consequence` words as the
  reason. If the session ends anyway, the engine's abort-and-clean is the
  answer, and the journal sweep at next launch reports the debris.
- **Nothing here adds state to the store** beyond what M2.G brings
  (`StoreJobState`): "is any job running" is derived from `view.jobs()`.

## What a ruling must decide
1. For each of the four moments, on each of the four platforms: what happens,
   and whether a person is asked. A table.
2. Whether a job is the app's, the document's or the window's, and what
   follows for `CloseRequested` in M2.G: when is there a question at all?
   Does a job that *writes* the archive change the answer?
3. Where the windowless behaviour is said: a plan node (its nouns, and the
   rule ids), the store, or the realiser. If a realiser may fall back at run
   time, how that squares with `0001`.
4. Whether quitting with jobs running offers "quit when done", and what
   `QuitRequested` means on KDE now that no command sends it.
5. What a windowless process owes the person: how they learn that it is
   there, how they stop it, how they get a window back, and what happens when
   a job in it needs an answer (a conflict prompt, `0008` §3) with no window
   to put the question in.
6. What an unattended caller (a script, a file manager's verb) gets when it
   asks for a quit or closes the last document while its own job runs.
7. What must be built in M2 (G, I/J/K, L, M, N) and what may wait; and what
   each desktop's realiser can be shown to do under `tools/headless-run`,
   where there is no shell to show a notification.

## Things the advocates should weigh
- The owner's test is "$platform-assed": what Files, Ark, Dolphin, Finder,
  Archive Utility and Explorer do counts for more than symmetry between our
  four plans. Look up what was not looked up, and cite it.
- The owner's idiom principle (`0019`): a convention may be broken where the
  use case makes it confusing, if its spirit is kept. A windowless process
  that is extracting 40 GB is exactly where a platform's habit and a person's
  expectation may part.
- A person who closes a window and loses forty minutes of extraction has been
  failed; so has one whose laptop will not log out because of an app they
  cannot see.
- Tabs on KDE (`0021`): a window's close button already asks about several
  tabs. Two questions in a row is a defect.
- The strawman's `AsksBeforeTheLast` fallback makes the realiser choose at
  run time. Is that a rule in disguise?
- Every answer must survive the worker dying, the prompt never being
  answered, and the session being killed outright.
