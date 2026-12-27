# Brief for motion 41: a quit closes the app's windows; it does not unsay how somebody's files came out

**Summary.** An end that came by itself, needs attention, and is told nowhere but in our own process stays until it has been read, also when the app is told to quit; a refusal, a report over a window, and everything at the end of a session go.
This is not a new exception to "a quit quits": by `0027` a quit already leaves a running job, its question and its later failure standing, and the only thing it takes away today is the failure that came a second *too early*, on GNOME alone.
I sharpen option (a) in five places, chiefly by giving macOS a different form, since a Quit there must end the process, and by writing to the log what (a) alone would lose at a logout.

## The proposition, sharpened

> **When the app is told to quit, every window of an archive closes, with all that stands over it. What came by itself, needs attention, and is told by nothing that outlives the process, stays until it is closed. macOS says it before it quits. The end of a session waits for none of it.**

| Strawman | Now | Why |
|---|---|---|
| "on all four platforms", the app stays | on macOS the Quit **asks**, and that alert is the telling | `0027`, "Why": "On macOS a Quit that leaves the app running would be false, so there it asks" |
| "nothing outside the process tells" | said for each surface, in the table below | otherwise each realiser decides what counts, which is how the two came apart |
| nothing about the log | a new diagnostic for a job that left something out, always written, and one line when a quit leaves something standing | taken from (b). A logout still ends unread words, and `CLAUDE.md` forbids losing them without a record |
| a refusal goes "with any quit" | the same, and KDE's test asks as from outside | `0030` item 4.3 and amendment 11 rule it: "nothing waits for an answer, and the log has it" |
| "an end that came by itself" | only `NeedsAttention`, a failure, or a cancelled job that left files behind | `0033` amendment 38: what somebody chose may go untold |

**What counts as told elsewhere**

| | Outside our process | So at a quit |
|---|---|---|
| GNOME, notifications last | the Shell holds and saves them ([notificationDaemon.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/notificationDaemon.js), `_saveNotifications`) | nothing of ours is there; the process ends |
| GNOME, they do not | nothing | the small window stays |
| KDE, things left out | nothing: we tell Plasma nothing of them | the box stays |
| KDE, a failure | Plasma's list, **not surely** | the box stays |
| Windows | nothing: an end with more to tell "is in the progress frame … and is not said twice" (`WindowsJobNotificationPlan`) | the frame stays |
| macOS | a notification, if permitted | asked first |

Why Plasma's list does not count for a failure (all read in `master`, not run):
- Whether Plasma shows jobs is a setting. Turned off, it hands jobs to another tracker ([jobsmodel_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/jobsmodel_p.cpp), `requiresJobTrackerChanged(!m_settings->jobsInNotifications())`).
- A job without the hint `immediate` is shown only after 500 ms (`delayedShow`, same file). One that fails sooner may never appear.
- The list is a vector in that process. I found nothing in the model's sources that saves it.

Our app is told none of this, so it cannot know that the words arrived. The cost of being wrong in this direction is a box too many.

## What it looks like

```rust
// diogenes-plan/src/lib.rs. Shared by three plans; stated, no default in the type.
/// What a quit does with an end that came by itself and that only this process tells.
pub enum PlanUntoldEnds {
    /// Its window stays, and the process with it, until somebody closes it. Another quit changes nothing.
    StayUntilRead,
    /// It closes. The log has what it said.
    GoWithTheQuit,
}

// gnome.rs     GnomeJobsWindowPlan     { …, pub untold_ends: PlanUntoldEnds }
// kde.rs       KdeQuitFromOutsidePlan  { …, pub untold_ends: PlanUntoldEnds }
// windows.rs   WindowsProgressFramePlan{ …, pub untold_ends: PlanUntoldEnds }
// macos.rs     its own noun, because the act is another one
pub struct MacosQuitUntoldPlan {
    /// "Show Details" stays, and puts the ProgressWindow in front. "Quit" quits.
    pub alert: MacosAlertPlan,
    pub because: Because,
}

// diogenes-store
PromptQuestion::EndsUntold { jobs: Vec<JobId> }       // Proceed: quit. Dismissed: stay.
StoreDiagnostic::JobNotAllAsAsked { job: JobId, counts: JobAccountCounts }   // beside JobFailed, same level
```

**Realisers.**
- *GNOME:* `close_every_window` calls `jobs.close_window()` only for `GoWithTheQuit`. With `StayUntilRead` that line is not reached, and the handler's words "Whoever closes it has read what it had to tell" become true.
- *KDE:* `quit_from_outside` closes the refusals' boxes, as the plan's sentence already says. The endings' boxes stay as built and tested.
- Both write one line: "Told to quit. It stays open until the message about “letters.zip” has been closed."

**Conformance.** C15 does not check the value: both are sound choices for an override, and both must work. The field is required, so no platform can leave it out. On macOS C15 asks for the alert, as it does for `quit_with_jobs`.

## Example 1: two damaged files

`letters.zip` is being extracted. Its window is closed. The job ends with two entries left out. Nobody has looked. Then the app is told to quit.

| | What happens |
|---|---|
| **GNOME proper** | the notification has said that two items were left out of “letters.zip”. The process ended with the job; there is nothing to quit |
| **GNOME parts under sway** | the small window has the row, "Details" and a close button. Quit closes every other window. The row stays; closing it ends the process, status 0 |
| **KDE** | `kquitapp6` returns. Every window closes. The box "Not everything in “letters.zip” is as you asked.", with both names and reasons, stays. "OK" ends the process. This is `a_quit_and_a_report_without_a_window`, which exists |
| **Windows** | Exit closes the frames. The `ProgressFrame` stays with its row, its button and its place in the taskbar |
| **macOS** | Quit shows an alert that says so. "Quit" ends the app; "Show Details" stays, with the `ProgressWindow` in front |

## Example 2: the disk is full, one second before or after

The same extraction fails. Compare a quit just *after* the failure with one just *before*.

| | Quit, then failure | Failure, then quit: today | With this |
|---|---|---|---|
| **GNOME parts, no lasting notifications** | the small window stays with the failure (`0027` amendment 11) | **thrown away unread** | stays |
| **KDE** | the box comes and stays | stays | stays |
| **Windows** | the frame stays with the failure (amendment 17) | not said | stays |
| **macOS** | the Quit asked about the running job | ends **without a word**, since the store counts running jobs only | asked, with the failure in the alert |

A person cannot know on which side of that second they were. Under (b) the left column stands, because `0027` rules it, and the middle one becomes law everywhere.

## Why

**1. "A quit is a quit" is not what this project has.** `0027` item 5 took Qt's quit event away from Qt so that "a script's quit loses no work". The quit closes windows and the process ends when nothing is left to do.
A question behaves so too: in `verify` on both desktops, after Quit "the question stands by itself", and answering it ends the app (`docs/milestones/m3/gnome.md`, `kde.md`). So an unattended quit already leaves a box and a process.
Under (b) a job's *question* would survive a quit and the *result* of the job would not, although the question can be put again and the result cannot.

**2. `0049` supports this.** It says "a question does not hold up a program". Nor does this: the bus call returns, and every window closes. What `0049` then does with the unanswered question is to put it up again without a parent. It does not discard it.

**3. A missing file is the one thing a person cannot see for themselves.** The folder is there and looks right. KDE's guidelines list "Silent failure" as "Never ever ever" ([status changes](https://develop.kde.org/hig/status_changes/)).
Ark's box for a failed batch goes with a quit (by reading), but nobody seems to have chosen that: it follows from Qt closing all windows. It is no rule to follow.

**4. A refusal is different in kind.** It answers a gesture just made. Nothing was done, so nothing on the disk differs from what the person believes. Losing it costs a second try. Losing the other costs a file, found out after the archive was deleted.

**5. The process is not hidden.** What `0027` fears is a process "and not its surface". Here the surface is the only reason for the process, and closing it is one click or Escape.

## The rulings asked for

1. **Survives:** a failure; a report; the message that a cancelled job left files behind. **Goes:** a refusal; whatever is over a window; a sweep's `StoreLeftover` (`0033` section 6: it "does not keep the process").
2. **Person or program:** not told apart, except on macOS by `0027` Deferred 3. GNOME's `app.quit` cannot say, and need not: a person at the dash sees the small window and closes it; a program gets its answer at once.
3. **A second quit** changes nothing. Counting quits would be a hidden state, and a script that retries would destroy what the first try kept.
4. **The session** ends regardless. Unread words never inhibit, on any platform. On KDE the box closes when KWin asks it to. On Windows `WM_QUERYENDSESSION` gets `TRUE`, as Microsoft wants ([docs](https://learn.microsoft.com/en-us/windows/win32/shutdown/wm-queryendsession)); the log has the rest.
5. **What counts as told:** the first table.
6. **The log:** `JobNotAllAsAsked`, at the level of `JobFailed`, with counts and without names.
7. **The field:** `untold_ends`; no check of its value.
8. **KDE's refusals:** the realiser is mended, and the test uses `ask_to_quit_as_from_outside`.
9. **macOS and Windows:** as above.

## What it costs

- **A process may stand for days** under a box on another virtual desktop. This is the real cost. It holds memory and keeps the old version running after an update. It is bounded: it needs an end that needs attention, no window, and nobody looking. An attended machine clears it with one click; a logout clears it always.
- **A program that needs the process gone** does not get that from `quit`. It does not today either while a job runs. After the session, `SIGTERM` is the order where `quit` is the request; it also stops a running job. On Windows an updater has its own channel, `ENDSESSION_CLOSEAPP`, which we honour ([Restart Manager](https://learn.microsoft.com/en-us/windows/win32/rstmgr/guidelines-for-applications)), so Windows does not have this cost for updaters that use it.
- **No first-party app was found that does this.** Files lets go of its process at an operation's end, seen or not.
- **GNOME and KDE are uneven in what is told:** GNOME's notification says how many, KDE's box says which. That is so without any quit, and comes from `0033` section 5. Nor is the Shell's list for ever: it keeps ten notifications for each app and drops the oldest ([messageTray.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/messageTray.js), `MAX_NOTIFICATIONS_PER_SOURCE`).
- **On macOS a logout is asked about too** until M8 can tell the reason for a quit. That breaks "the session waits for none of it" there for the time being. `0027` Deferred 3 already accepts it for running jobs.
- **Work:** one field in three plans, a condition in GNOME, one call in KDE, a diagnostic. On macOS one more question in the store and an alert.

## Objections

**"Nobody at a script reads a box."** True, and the script does not need to. The person whose files they are comes back to the screen. For them the choice is a box or nothing.

**"Write it to the log and go" (b).** `JobFailed` goes to `stderr` on KDE and to GLib's log on GNOME. Somebody must already suspect a missing file to look there. A log is for finding out *why*; it cannot tell anybody *that*. I add it for the logout, where nothing better is possible.

**"Hand it to something that lasts" (d).** The principle is right, and this ruling already contains it: where something that lasts has the words, we do not stay. What is missing is such a place on KDE and in a bare session.
Telling it at the next start needs a file with the names of somebody's entries, and comes after an unknown time. If `KNotification` is bound (`0033` Deferred 2) and shown to last, KDE's row in the first table changes and its value can become `GoWithTheQuit`. No type changes.

**"Leave each as built" (c).** Nobody has given a reason from either platform's idiom for the difference, and GNOME's half contradicts itself (example 2). Two more realisers will copy whichever they read first.

**"Then a refusal should stay as well, for consistency."** `0030` has ruled, for the reason in point 4.

## Not checked

Nothing was run for this brief. By reading only: that KDE's refusal box now survives a quit; all that is said of Plasma, KWin, GNOME Shell and Files. Whether KDE's box is noticed where it does not take the focus is unknown; if it is not, that is a fault of the box with or without a quit.

**Revisit if** people report that Diogenes "will not quit" and the thing in front turns out to be one of these; or if a place that surely lasts can be reached on KDE.
