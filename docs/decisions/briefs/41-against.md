# Brief against motion 41: a quit takes the window away and leaves the words

**Summary.** Keeping a process alive until its box is closed defends the promise "nothing is lost without a word" only against the politest way in which a process ends: by the proposition's own terms a logout still destroys the words, and so does a crash.
It also breaks the other promise, "a quit quits", and on macOS it contradicts `0027` item 5.1, which is ruled.
I champion option (d) in a small form: when an end that needs attention has no window of its own, it is **written down at that moment**, beside the journals we already keep, and struck out when somebody has read it; then every quit may close every window, and the next window says what was not read, with names and reasons.

## What the proposition gets right

- A missing file must be told. `0033` rules that such an end needs attention. An unread box is not a told box.
- GNOME's comment "Whoever closes it has read what it had to tell" is false when `close_window()` did the closing.
- A refusal goes with any quit. I adopt that, and KDE's realiser is to be mended.
- The rule belongs in the plans and not in two realisers.
- Plain (b) is not good enough. **Who reads the log? Nobody, unless they already suspect something.** A log is evidence for whoever investigates. I do not offer it as a way of telling.

So the dispute is about *where unread words live*. The proposition's answer is "in a process that refuses to die". Mine is "on the disk".

## Why the process is the wrong place

**1. It fails where words are most plainly lost.** The proposition says that the end of a session is held up for neither. That is right, since only running work inhibits (`0027` item 6). But then the box dies at logout, unread. On GNOME, GTK itself calls `g_application_quit` when the session state is `ENDING`
([gtkapplication-dbus.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkapplication-dbus.c)); on Plasma, KWin closes the windows (`0027`, "What was checked").
Somebody who starts a long extraction, closes the window and logs out in the evening is a more ordinary person than one who runs `kquitapp6`. "A missing file is always told", which the motion lists as what (a) gives, is therefore not true of (a).

**2. On macOS it contradicts a ruling.** `0027` item 5.1: "No job that outlives windows: every document closes, `QuitDecided { ends: true }`." A job that has *ended* is not in `jobs_that_outlive_windows()`. To stay for its row, the app would have to answer `ends: false`, which is AppKit's `terminateCancel`, "The app should not be terminated"
([Apple](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminate(_:))). The same record says "On macOS a Quit that leaves the app running would be false".
It gets worse: a logout reaches a Mac app *as* a quit, a *No* stops the logout (`0027` item 6), and we cannot yet tell the two apart (`0027` Deferred 3). So "all four platforms" and "the end of a session is held up for neither" cannot both be built there today.

**3. On Windows a program's quit is meant to be obeyed.** For `WM_ENDSESSION` with `ENDSESSION_CLOSEAPP`, Microsoft says "the application must shut down. Any data should be saved automatically without prompting the user"
([WM_ENDSESSION](https://learn.microsoft.com/windows/win32/shutdown/wm-endsession)). The Restart Manager's guidelines want an app "saving any user data and state information that is needed after a restart"
([guidelines](https://learn.microsoft.com/windows/win32/rstmgr/guidelines-for-applications)). Save and go is what the platform asks for, and it is what I propose.

**4. Whoever asked cannot learn why.** `kquitapp6` calls `quit`, looks only for a D-Bus error, and returns 0 ([kquitapp.cpp](https://invent.kde.org/frameworks/kdbusaddons/-/blob/v6.33.0/src/tools/kquitapp/kquitapp.cpp)). The script hears success and the process stays.
`0049` item 4 ruled that "a question does not hold up a program". Words that ask nothing have a weaker claim than a question.

**A running job is no counterexample.** It too outlives the quit, but it ends by itself. An unread box ends only when a person acts, perhaps on a virtual desktop they left last week. `0027`'s "Revisit if" names "will not quit" as the complaint to watch for.

## The alternative: written when it ends, struck out when it is read

Most of it exists:

| Needed | There already |
|---|---|
| A form of the account that can be stored | `JobAccount` derives `Serialize` and `Deserialize`, with at most 500 names for each cause |
| A private place, locks, an age limit | the journals: `<state-dir>/jobs`, mode 0700, locked by whoever lives, `KEPT_FOR` 60 days (`diogenes-job-host/src/journal.rs`) |
| A pass at the next start that posts to the store | `sweep_into` → `Message::EarlierRunSwept` |
| A place to show it that opens no window and keeps no process | `StoreLeftover`'s row or message, in all four plans (`0033` section 6) |
| "Somebody has read this" | `Intent::EndedJobPutAway` |

```rust
// diogenes-job-host: beside the journal, `<state-dir>/untold/<job-id>.json`.
// JSON, for the same reason: whichever build runs next reads it.
#[derive(Debug, Serialize, Deserialize)]
struct UntoldEndRecord {
    job: String,
    operation: String,
    archive_shown: String,
    ended_at_unix: u64,
    what: UntoldEndWhat,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UntoldEndWhat {
    Failed(JobFailure),
    NotAsAsked(JobAccount),        // NeedsAttention only; AsChosen may go untold (0027 am. 38)
    LeftBehind(String),
}

// diogenes-store
pub enum StorePlatformRequest { /* … */
    KeepUntoldEnd { job: JobId },    // the end came, and no window is its own
    ForgetUntoldEnd { job: JobId },  // EndedJobPutAway, or its words were read
}
pub enum Message { /* … */ EarlierEndUntold { end: StoreEarlierEnd } }
impl<'a> StoreView<'a> { pub fn earlier_ends(&self) -> &'a [StoreEarlierEnd]; }

// diogenes-plan, one field in each platform's plan for quitting
pub enum PlanUntoldEnds {
    /// Every window goes. The record stays, and the next window says it.
    GoWithTheQuitAndAreToldLater,
    /// For a caller who knows better: the process waits.
    StayUntilRead,
}
```

1. **It is written at the end, not at the quit.** That is what covers logout, `SIGKILL`, a compositor that dies and a power cut in one mechanism. It is written off the UI thread. A quit waits for a pending write, with a time limit; if the write fails, that is a warning in the log that says what was not told.
2. **It is locked while its process lives**, as a journal is, so that a second process does not tell it too.
3. **A quit closes** boxes, reports, the small window and refusals, and does not strike the record. The realiser knows that it is quitting, so its handlers must not call that "read".
4. **The next window** shows a row where leftovers are shown: "2 items were left out of “letters.zip”", with the date and "Details". Its close button strikes the record. It never opens a window or keeps a process.
5. **While the app runs nothing changes.** KDE's box and GNOME's small window appear as today.

**Names on the disk.** The motion counts this against (d). The journal already accepts it: its folder is private because "Whoever reads these learns what somebody extracted, and where". This record lives until it is read, and 60 days at most.

**"Told a week later helps little."** A bare count would help little. The record has which files and why. "`thesis.odt`: its data is damaged" is useful for as long as the original archive exists, and waiting for a person at a box they do not see tells them no sooner.

**It repairs something the motion concedes.** On GNOME proper the process ends, the notification says *how many*, and a click starts an app that "no longer knows the job". With the record, that click leads to a window with the row and its names. `0027` amendment 23 wants just this ("the next window has the row"), but holds only within one process.

## Where the two come apart

**KDE Plasma: an upgrade.** An extraction from Dolphin leaves two files out; the box opens without taking the focus, on another desktop. An update script runs `kquitapp6` and replaces the package.
*Proposition:* the call returns 0 and the old process stays. We register with `KdeInstancePolicy::Unique`, so the next archive opened from Dolphin goes to that old process. It looks for its worker beside its own path, finds the *new* `diogenes-job`, and if any job, archive or backend crate changed, the build ids differ and the job is refused with `BuildMismatch`.
Archives do not open, because of an unread box. (By reading `config.rs`, `worker_process.rs` and `started.rs`; not run. Where old versions keep their own path, as on NixOS, the old version simply goes on being used.)
*Alternative:* the process ends, the new version starts, and its first window names the two files.

**GNOME app on sway: the evening.** Notifications do not last, so the small window has the failure. The person leaves sway.
*Proposition:* the display connection goes, the window with it, and nothing is ever said.
*Alternative:* the record was written when the job failed. Tomorrow's first window has the row.

**macOS: ⌘Q, or a restart.** An extraction left something out and its row stands in the `ProgressWindow`.
*Proposition:* ⌘Q does nothing visible except leave that window, and a restart is stopped by an app with no work to do.
*Alternative:* the app quits, as `0027` item 5.1 says, and tells it at the next launch.

## Answers to what a ruling must decide

1. **What survives a quit.** Failure, report and what a cancelled job left behind: the window goes, the words stay, on all four. A leftover of an earlier run: as today, the sweep finds it again. A refusal: goes.
2. **Person or program.** No need to tell them apart.
3. **A second quit.** Nothing is left for it to do, unless a job was still running at the first. If that job ends badly later, its box or small window appears, as `0027` amendment 11 has it; a second quit closes it. The rule is uniform: a quit closes what is on the screen.
4. **The session's end.** Never inhibited by words.
5. **Does a lasting notification count as told?** The question loses its weight, since nothing holds the process. The record is kept there too, for the names. Plasma's list keeps a failed job's `errorText` after the app has gone ([job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/libnotificationmanager/job_p.cpp)); that is a welcome second place and not the one we rely on.
6. **The log.** At the quit, one *warning* for each end that nobody read: archive, counts, and that it will be told at the next start. A new `StoreDiagnostic`, because today a job that left something out writes none.
7. **Plan and C15.** The field above, by default `GoWithTheQuitAndAreToldLater`. C15 checks that a plan with that value has a place for earlier ends.
8. **KDE's refusals.** Mend the realiser; test through `ask_to_quit_as_from_outside`.
9. **macOS and Windows.** `ProgressWindow` and `ProgressFrame` go with Quit and Exit. `0027` stands as written.

`0033` amendment 47 is replaced. It records what was built and says so.

## What this costs, honestly

- It is more code than (a): a record, two requests, a message, one row's words in four plans. M8 needs the row's place in any case, for leftovers.
- **KDE cannot tell a person's × from KWin's closing at logout.** So on KDE only the box's "OK" strikes the record; whoever uses × or Escape sees the row once more. A repeated sentence is a smaller fault than a lost one. `0027` Deferred 1 (`isShuttingDown`) may remove it.
- Somebody who never starts the app again is never told. Under (a) they might have found the box, if they had not logged out first.
- Nothing here was run. The sources were read on 2026-12-27.

If the judge finds the record too much for now, the order of retreat matters: rule that a quit closes everything and logs a warning, and put the record on the roadmap before M8. Do not rule that the process waits. That would build a promise into four realisers that a logout breaks, and that macOS cannot keep under `0027`.
