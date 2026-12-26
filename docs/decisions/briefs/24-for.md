# Motion 24, brief FOR: the row says how many, one gesture says which

**Position.** A finished job should tell a person how many things did not come out as they asked, and one gesture from that sentence should name each of them, with its reason, in words written once beside `JobEnd::failure`. The cheap alternative, a number and "Show Log", fails on a fact: today neither GNOME nor KDE writes these remarks to any log a person would find. I defend the proposition in a sharpened form: counts come from the engine's ledger and not from the list, what the person chose is never reported back as a shortfall, and a plain success is announced only where that platform's own guidance or file manager does it.

Sources were read on 2026-12-26, on main branches. The word function and the counts were compiled and asserted as a toy (rustc 1.97.0); no surface was built or run.

## The premise to correct first: there is no log to show

The motion's table says "the log" for which entries, changed names and weaker guarantees. In the code:

- **KDE:** `KdeShell::report_diagnostics` skips every `StoreDiagnostic::Job` ("is left out"). It is written nowhere.
- **GNOME:** `log_diagnostics` sends them to `g_info`, which by its own comment "shows only when asked for (`G_MESSAGES_DEBUG=diogenes`)".
- **The store** keeps the latest 256 diagnostics of all kinds (`diagnostics_kept`), so one job with 1000 remarks pushes out most of its own.

So "4 items were left out" is today the *end* of what can be learnt. "Show Log" would first need a log, and it would hold the backend names and offsets that `0024` item 3 keeps from people.

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| Counts for each kind, source not said | Counted in `JobCommitReport` by the engine | The list stops at 1000, and `MoreEntriesNotNamed` mixes four kinds in one number. Counts from the ledger are right at a million |
| `Skipped` is a remark | A count only, and only for a *taken name* that the person chose to keep | The engine sends no diagnostic for that skip (`skip`, `entry.rs`). A damaged entry they skipped is still a loss, and stays `LeftOut` |
| `Merged` is a kind | A `Renamed` remark with its own sentence | To the person it is one fact: look under another name |
| `Weakened` from any `GuaranteeDegraded` | Only from those with a consequence that lasts | Its `because` is a bare string. "3 threads work where 4 were planned" is not for a person |
| A toast for every success; KDE "as well" | GNOME: toast. KDE: a notification, only without Plasma's job view and with no window of ours active. macOS, Windows: nothing in front | KDE's and Apple's guidance is against it (below) |
| KDE's box gets "Details…" | KDE's box *is* the report | `KMessageDialog` has a list already, and Ark uses one for this |
| The store keeps all remarks | One budget for the store, 8 MiB; the oldest lists go first, counts stay | 64 jobs of 4 MiB would be 256 MiB |

## The types

```rust
// diogenes-job-proto/src/remark.rs, beside failure.rs: "the one place a typed end becomes words"
pub enum JobRemarkKind { LeftOut, Renamed, Weakened }

pub struct JobRemark {
    pub kind: JobRemarkKind,
    pub about: Option<EntryPath>,     // None: the job as a whole, or a sweep
    pub what: String,
    pub remedy: Option<String>,
}
impl JobDiagnostic    { pub fn in_words(&self) -> Option<JobRemark>; }   // None: for the log
impl JobSweepFinding  { pub fn in_words(&self) -> Option<JobRemark>; }   // in diogenes-job-host

// What the diagnostics must carry so that in_words can decide by type and not by text:
//   DestinationNameChanged { .., chosen_by: JobNameChosenBy }        // TheJob | ThePerson
//   GuaranteeDegraded { what: JobWeakening, because: String }

// JobCommitReport gains `entries_skipped_by_choice`, `entries_renamed` and `weakenings`.
// `entries_left_out` keeps its meaning and its number.

// diogenes-store/src/job_view.rs
pub enum StoreJobEnding { Completed { entries_left_out: u64, remarks: JobRemarkCounts }, /* … */ }
pub struct JobRemarkCounts { pub left_out: u64, pub skipped_by_choice: u64, pub renamed: u64, pub weakened: u64 }

/// The only place that decides how loud an end is.
pub enum JobEndStanding { Plain, AsChosen, NeedsAttention }
impl JobRemarkCounts { pub const fn standing(self) -> JobEndStanding; }

impl StoreView<'_> { pub fn job_remarks(&self, job: JobId) -> Option<JobRemarksView<'_>>; }  // rows, and how many are not named
pub enum Intent { /* … */ EndedJobPutAway { job: JobId } }
```

The list is taken once, from `JobOutcome::Completed`, which already repeats every diagnostic; nothing accumulates while a job runs. Remarks of jobs that failed or were cancelled stay in the log, since those outcomes carry no list.

**The words.** Each remark is worded in `diogenes-job-proto`. The sentence with the numbers is a plan message, as `left_out_one` and `left_out_many` are today. Realisers hold none (`0001`).

## Ruling point 1: who hears what

| Diagnostic | A person hears |
|---|---|
| `EntryFailed`, also if they answered "Skip" | `LeftOut`: its `error`, never its `diagnosis` |
| `ConflictSkipped` (nobody was there to ask) | `LeftOut`: "“b.txt” was there already, and was kept." |
| `DestinationNameChanged`, by the job | `Renamed`: "It is now called “_aux.txt”." For a folder: "Its files are in “Docs/b”." |
| … by the person (Keep Both, a typed name) | log |
| … only `LongPathPrefixed` or `StoredBytesUsedVerbatim` | log: the name is what the archive says |
| `GuaranteeDegraded`: owner and permissions not kept; an incomplete file could not be removed; the disk did not confirm | `Weakened` |
| … fewer threads, nothing staged, no atomic rename | log: a risk that has passed by the time the job is complete |
| `ApplierResult::CouldNotApply` | `Weakened`, one for each `what` with its number, when M6.G has one |
| `MoreEntriesNotNamed` | the report's last line: "999,000 more are not named here." |
| `RanInProcess`, `Backend…`, `DelegateTerms` | log |
| Sweep: `CouldNotRemove`, `GivenUp` | a remark without a job, as `0032` item 7 rules |
| Sweep: the rest | log |

**Point 2.** A script's number does not change. `entries_left_out` is still everything that was asked for and not done, as `0013` C11 defines it, and `all_done()` still reads it. A person's sentence uses `left_out`, which excludes the taken names they chose to skip.

`0013` C11 also forbids showing such a job as a *plain* success, and `AsChosen` obeys that: it is said, quietly and in other words ("3 items were skipped, as you chose"), and raises no box and no notification of its own.

## Surfaces

| | GNOME | KDE | macOS | Windows |
|---|---|---|---|---|
| `Plain`, our window active | toast, "Open Folder" | nothing | nothing | nothing; the row goes |
| `Plain`, no window active | notification, as now | Plasma's; without its job view, a `KNotification` | notification, as now | as `0027` amendment 19 |
| `AsChosen` | the toast says so | the row stays and says so | the row stays | the row stays |
| `NeedsAttention` | toast with "Details", **and** the row stays | something left out or weakened: the message box with its list. Only names changed: the row, with "Details…" | the row, with "Details…" | the row, with "Details…" |
| The report | `AdwDialog` with a list view | `KMessageDialog::setListWidgetItems` | sheet with an `NSTableView`; without a document window, on the `ProgressWindow` | an owned prompt frame with a list |

**Going away (point 4).** Every ended row has a close button, which sends `EndedJobPutAway`. The row also goes with its window. It no longer goes because "another job of the document takes its place": what was missed must not vanish because somebody extracted again.

**A sweep's finding (point 7)** is a row of the same shape, titled "Files Left by an Earlier Extraction", in the job surface of the first window, with a close button. It is never an alert at launch: Apple says "Avoid showing an alert when your app starts" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)).

### Why these, by each platform's own sources

- **GNOME.** Files shows a toast when an operation ends, if its window is active and its operations popover is closed, with "Open Folder" when the destination is not what is shown. It stays silent for a quick operation into the folder on view (`nautilus_window_show_operation_notification`, [nautilus-window.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-window.c); the caller is [nautilus-progress-indicator.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-progress-indicator.c)). Toasts are "always transient" and suit "individual events, as opposed to ongoing states" ([toasts](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/toasts.rst)). So a toast alone cannot carry a missing file, and the row must stay behind it.
- **KDE.** "Indicate success by visually changing something on the screen …, not by sending a message saying “Task completed.” One exception is for long-running tasks that the user may have forgotten about." The same page puts "Silent failure" at "Never ever ever" ([HIG](https://develop.kde.org/hig/status_changes/)). That is why I dropped the strawman's in-window message and kept only the forgotten case. Ark's batch extraction ends with `KMessageBox::informationList(nullptr, i18n("The following files could not be extracted:"), m_failedFiles)` ([batchextract.cpp](https://github.com/KDE/ark/blob/master/app/batchextract.cpp)). Those are archives that were not found and not entries, but it is KDE's own form for exactly this sentence. [`KMessageDialog::setListWidgetItems`](https://github.com/KDE/kwidgetsaddons/blob/master/src/kmessagedialog.h) gives it without a nested event loop, and its C binding is already vendored.
- **macOS.** "because people typically expect their action or task to succeed, they only need to know when it doesn't" ([feedback](https://developer.apple.com/design/human-interface-guidelines/feedback)). "Avoid using an alert merely to provide information … For example, when a server connection is unavailable, Mail displays an indicator that people can choose to learn more" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). A row with "Details…" is that indicator.
- **Windows.** "If the results are clearly apparent to users, close the progress dialog automatically on successful completion. Otherwise, use feedback only to report problems": simple feedback goes "in the progress dialog, and change the Cancel button to Close"; for detailed feedback "display an informational dialog" ([dialog boxes](https://learn.microsoft.com/en-us/windows/win32/uxguide/win-dialog-box)). That is the row, its close button and the report. (The page was written for Windows 7, and says so.)

## Worked example 1: two damaged entries, and `aux.txt`

`letters.zip` has 200 files; `a.doc` and `b.doc` are damaged, and one file is called `aux.txt`. A person extracts it from the file manager's menu, is asked about `a.doc`, and answers "Skip" for all that fail. `b.doc` is therefore never named to them.

*On Windows* `aux` is a device name, so the engine writes `_aux.txt`. The counts are `left_out: 2, renamed: 1`. The row in the progress frame reads "Extracting “letters.zip” has finished. 2 items were left out, 1 has another name", with "Details…" and Close. The report:

| Item | What happened |
|---|---|
| a.doc | the sentence of its `EntryFailed::error`, and its remedy |
| b.doc | the same |
| aux.txt | It is now called “_aux.txt”. |

Today the last two lines are told to nobody. The person looks for `aux.txt`, does not find it, and concludes that we lost it.

*On GNOME, KDE and macOS* the name is legal and the counts are `left_out: 2`. **GNOME:** a notification if no window is active, and the row stays for the next window (`0027` amendment 23); its "Details" opens the dialog. **KDE:** one message box, which now names the archive: "Not everything in “letters.zip” was extracted. These were left out:", then the two names with their reasons. **macOS:** the row in the `ProgressWindow`; "Details…" opens the sheet on it.

## Worked example 2: extracting over last week's copy

A person extracts `photos.zip` over an older copy with the window in front, and at the first question chooses "Skip" for all. 300 are kept, 12 are new, nothing failed.

Today GNOME keeps a row that says "300 items were left out" and cannot be put away, and KDE opens a box: "Not everything was done. Items left out: 300." Both use a damaged file's words for something the person decided a minute earlier.

With the proposition the standing is `AsChosen`. **GNOME:** a toast, "“photos.zip” extracted, 300 items skipped", and no row. **KDE, macOS, Windows:** the row says the same until it is closed; no box, no notification. KIO draws the same line: in its copy job a file the user skipped "is one the job is done with", counted apart from those copied ([copyjob.cpp](https://github.com/KDE/kio/blob/master/src/core/copyjob.cpp)). A script that made the same call still gets `entries_left_out: 300`.

## What it costs, and why to pay

1. **A new surface on four platforms.** On KDE it is one call on a dialog we already show. On GNOME it is one dialog with one list. macOS and Windows are plan nodes until M8. It is read-only and has at most 1000 rows, so it needs none of the collection machinery.
2. **Wire changes:** two diagnostics gain a field and the report three numbers. Host and worker ship together, and no endpoint exists yet. After M4 the counts would be seen by scripts, so now is the cheap time.
3. **The report is incomplete in the worst case.** It says so in its last line, and the counts above it stay true. A thousand names with reasons still show the *pattern* (all under one folder, all one reason), which a number cannot.
4. **Up to 8 MiB held in the app.** When a list has been dropped, "Details…" goes with it and the sentence stays.
5. **A second notification path on KDE.** `KNotification` is new to our bindings. If the judge wants less, this is the first piece to defer: it is a silence and not a falsehood.

## Objections

**"A number and the log is enough."** There is no such log (above). If one were built, reading a log file is what a developer does. A person's next step after "2 items were left out" is always "which?", because the answer decides whether they need the archive again.

**"No file manager does this."** Largely true, and I looked: Files, KIO and Explorer ask *as each file fails*, and I found no list at the end in the source of the first two. For Finder and Explorer I found no primary source, so I claim nothing. But asking covers only what was asked. "Skip" for all, a dismissed password (which stands for all locked entries, `0008` amendment 53) and an unattended job each leave out entries that nobody was shown. And we rename without asking, by rule (`0007` D6: "Every change is a `JobDiagnostic`"). Whoever decides silently owes an account afterwards.

**"A rename is not worth keeping a row for."** It is the remark whose silence misleads most. A missing file at least has a count today. A renamed one looks like a loss, and only we know that it is not.

**"The toast and the row say it twice."** They do different work: the toast is seen now, the row is there later. `0030` found a row alone on GNOME to be "in a popover behind a button", and near to silence.

**"KDE's box interrupts."** It does so today, with less to say. I narrow it: not for what was chosen, and not for names alone.

## What is built, and by whom

| Package | What |
|---|---|
| **New, M3.L "What a job tells"**, before M3.D–F | the wire fields, the counts in the ledger, `remark.rs` with a table test over every variant, the store's side, `EndedJobPutAway`, the merged-folder diagnostic of `0032` item 2, the sweep's findings into the store |
| **M3.D, E, F** | the plan nodes and messages, each with its `Because` |
| **M3.G, M3.H** | toast, row, report and box; run and look, with a window and without |
| **M8.Win-f, M8.Mac-d** | the same on Windows and macOS |
| **M4** | the paged query for scripts (`0029` Deferred 3) reads the same `JobRemark`s |

If M3 must shrink, keep M3.L, the close button and KDE's list, and let the GNOME dialog follow.
