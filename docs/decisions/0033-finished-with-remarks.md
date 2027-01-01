# Decision 0033: The engine keeps an account of what did not come out as asked; the end says how many, and one gesture says which and why

## Status

Decided 2026-12-26; litigated (motion 24; briefs `briefs/24-for.md`, `briefs/24-against.md`). A synthesis: the *source* of what is
told is the opposing brief's (a typed account, not the diagnostics), the *surface* is the proposing brief's (a report). It settles `0032` "Referred" 4 and
gives its items 2 and 7 their place. It amends `0013` C11 and `0029` (one more field of `StoreJobEnding::Completed`; no number changes), `0027` amendment 11
(an ended row can be put away), and the plans' "or another job of the document takes its place".

| Point | Outcome | From |
|---|---|---|
| 1. What a person hears | an account made by the ledger, by cause; no diagnostic is ever put into words | against |
| 2. A skip by choice | is told as one, never as missing; a script's number stays | both |
| 3. Surface | the ended job says how many; "Details" opens a report with names and reasons | for |
| 3. "Show Items" in the archive's own list | deferred, with what would settle it | against, not now |
| 4. Going away | a close button everywhere; else with its window; never because of another job | both |
| 5. Plain success in front | GNOME: a toast. Elsewhere: nothing | both |
| 5. KDE without Plasma | nothing yet | against |
| 5. KDE, something to tell | a message in the window, not a box over it | against |
| 6. Words | sentences with numbers: the plan. Why one entry is missing: the engine, as when it asks | both |
| 7. The sweep | a row of its own, not a remark | against |
| 8. Who | new package **M3.L**, then M3.D to M3.H | both |

## Decision

### 1. The account

```rust
// diogenes-job-model/src/account.rs. No proto and no archive type, so 0012 E5 holds.

/// What became of the entries that did not simply end up under their own names.
/// The counts are exact, however many there are. The names are the first of each cause.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccount { parts: Vec<JobAccountPart> }        // one for each cause that occurred, in the causes' order
impl JobAccount { pub fn parts(&self) -> &[JobAccountPart]; pub fn counts(&self) -> JobAccountCounts; }

pub struct JobAccountPart { pub cause: JobAccountCause, pub count: u64, pub named: Vec<JobAccountItem> }
pub struct JobAccountItem { pub item: JobItemLabel, pub fate: JobAccountFate }
pub enum JobAccountFate {
    /// Why, in the words in which a question would have said it. Its `to` is `None`: `item` says that.
    NotThere(JobFailure),
    /// Where it is, relative to the destination.
    NowAt(JobWireOsString),
}

pub enum JobAccountCause {
    Damaged, NeedsPassword, NotSupported, NoPlaceForIt, NothingToLinkTo, SystemRefused, TakenAndNobodyAsked,
    IncompleteFileLeft,
    RenamedByRule, RenamedBecauseTaken, FoldersMerged,
    KeptExistingAsChosen,
}
/// What the causes amount to for a person. The sentences with numbers are made of these.
pub enum JobAccountClass { LeftOut, LeftIncomplete, CalledOtherwise, KeptAsChosen }
impl JobAccountCause { pub const fn class(self) -> JobAccountClass; }   // exhaustive; the lines above, in order

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JobAccountCounts { pub left_out: u64, pub left_incomplete: u64, pub called_otherwise: u64, pub kept_as_chosen: u64 }
/// The only place that decides how loud an end is.
pub enum JobEndStanding { Plain, AsChosen, NeedsAttention }
impl JobAccountCounts { pub const fn standing(self) -> JobEndStanding; }
// NeedsAttention if any of the first three is not 0; else AsChosen if the last is not; else Plain

// diogenes-job-proto
JobOutcome::Completed { committed: JobCommitReport, account: JobAccount, diagnostics: Vec<JobDiagnostic> }
```

All derive as the first does. The ledger makes the account, at the place where each thing is decided:

| Where, in `pipeline/extract` | Cause |
|---|---|
| `give_up`, `leave_out_at_once` | from the constructor of the `EntryFailure`, which gains `cause`: `Damaged`; `needs_a_password`; `Unsupported` and `special_file` → `NotSupported`; `refused_name`, `no_such_name`, `name_taken_for_good` → `NoPlaceForIt`; `link_to_nothing` → `NothingToLinkTo`; `Io` and `FacilityFailed` → `SystemRefused` |
| `skip`, if `nobody_was_asked()` | `TakenAndNobodyAsked` |
| `skip`, otherwise | `KeptExistingAsChosen`: by an answer, by "for all", by a dismissed question, or by the caller's policy. **Counted, never named** |
| `discard` that fails in the destination | `IncompleteFileLeft`. This is no `GuaranteeDegraded` any more |
| an entry **has its place** (`has_its_place`, the links' `is_called`, `make_folder`) | see the next rule |

**When a name is told.** Only once the thing is there, and with the name it has then. Never at `intake.take`, which notes the change before anything is extracted.

- An entry that is then left out has no other name, and is told only as left out.
- One item for each file or folder whose *own* last component differs. What lies in a renamed or merged folder is not told again.
- `RenamedByRule`: `destination_name` changed that component, other than by `LongPathPrefixed` or `StoredBytesUsedVerbatim`.
- `RenamedBecauseTaken`: the job chose another name by itself (`settle_or_number`, `commit_the_root`).
- `FoldersMerged`: `0032` item 2, once for each folder. The diagnostic that item asks for goes to the log as well.
- A name that a person or the caller's policy chose ("Keep Both", or typed) is not told. If a rule had changed it before that, it is `RenamedByRule`, with the final name.

**Names kept:** for each cause at most 500 items and 256 KiB of text, all strings of an item counted. No cause can use up another's.

**Invariant, asserted in the ledger's tests:** `entries_left_out == left_out + kept_as_chosen`. `entries_left_out` keeps its meaning and number, and `all_done()`,
`shortfall()` and `status_word()` do not change. Only `Completed` carries an account; of a job that failed or was cancelled the log has the rest.

### 2. What a person hears, and what the log keeps

| | A person | Log |
|---|---|---|
| the account | all of it | – |
| every `JobDiagnostic`, `EntryFailed` and `DestinationNameChanged` included | – | all, capped as today |
| `CouldNotRemove`, `GivenUp` of the sweep | section 6 | too |
| `Cleaned`, `InUse`, `NotUnderstood` | – | all |

`JobDiagnostic::in_words` is not written.

**Weaker guarantees.** The rule: a person hears of one if it is about *what lies there now*, and not about what might have happened while the job ran. None that an extraction sends today passes, but for the incomplete file above.
Two will, and whoever builds them adds a cause of a new class `LessProtected` (needs attention): **M5.A**, "its old owner and permissions could not be kept"; **M6.G**, a security marker or attribute that
could not be applied, unless its entry fails for it.

**The log must exist.** KDE writes `StoreDiagnostic::Job` nowhere today. M3.H writes it behind a switch that is off by default, as GNOME's `G_MESSAGES_DEBUG=diogenes` does.

### 3. The store

```rust
// job_view.rs
StoreJobEnding::Completed { entries_left_out: u64, account: JobAccountCounts }
pub struct StoreJobState { /* … */ pub put_away: bool }      // no view shows such a job; a script can still ask about it

impl StoreView<'_> {
    /// `None` if there is nothing to name, or the names had to go. Then there is no "Details".
    pub fn job_account(&self, job: JobId) -> Option<&JobAccount>;
    pub fn leftovers(&self) -> &[StoreLeftover];
}
Intent::EndedJobPutAway { job: JobId }          // of any ended job, also one that failed; a job that runs: a diagnostic
Intent::LeftoverPutAway { leftover: StoreLeftoverId }

StoreTuning::job_accounts_kept_bytes: usize     // 8 MiB for the whole store; the oldest accounts go first, their counts stay
```

"Has something to tell", by which ended jobs are kept, is for `Completed` now `standing() == NeedsAttention`.

### 4. The words

- **In each plan**, a message for each of the four classes, singular and plural, each a whole sentence, so that they can stand one after the other:

  | Class | English |
  |---|---|
  | `LeftOut` | "One item was left out." / "{count} items were left out." (as today) |
  | `LeftIncomplete` | "One unfinished file could not be removed." / "{count} unfinished files could not be removed." |
  | `CalledOtherwise` | "One item has another name here." / "{count} items have another name here." |
  | `KeptAsChosen` | "One item that was there already was kept, as you chose." / "{count} items that were there already were kept, as you chose." |

  Also: "Details", "Close", the report's title, "It is now “{name}”.", and "{count} more are not named here." The realiser matches on `JobAccountClass` without a wildcard, so a class without words does not compile.
- **In the engine**, why one entry is not there: the `JobFailure` that `trouble.rs` makes, the same as in the question about it. It gains one for `TakenAndNobodyAsked`: "Something has this name already, and
  nobody was there to ask, so it was left as it is." / "Extract it again, and choose what to do."

### 5. The surfaces

**The report.** One list, sections in the order of the classes with the class' sentence as heading, `KeptAsChosen` as a heading alone. A row is the item's name, and under it why it is not there and what can be done, or where it is now. A section
of which not all is named ends with "{count} more are not named here." Read-only, and its text can be copied where the platform's list allows it.

| | `Plain` | `AsChosen` | `NeedsAttention` | The report |
|---|---|---|---|---|
| **GNOME**, a window active | toast: the plan's `completed` sentence, button "Open Folder" | toast: the class' sentence | toast: the sentences, button "Details"; **and** the row stays, with "Details" and a close button | `AdwDialog` with a `GtkListView` |
| **GNOME**, none active | notification, as now | the same, with the sentence as body | the same; the row waits for the next window (`0027` amendment 23), or is in the `JobsWindow` | over that window |
| **KDE**, the document has a window | nothing | a `KMessageWidget`, `Information`, with a close button | a `KMessageWidget` in the header position, `Warning` (`Information` if only names differ), with "Details…" and a close button | `KMessageDialog` with `setListWidgetItems`, shown and not `exec`ed |
| **KDE**, it has none | Plasma's own | Plasma's own, with the sentence as the job's `infoMessage` before it ends | the report itself, whose text **names the archive**: "Not everything in “letters.zip” is as you asked." | the same |
| **macOS** | nothing; notification if not in front | the row says it | the row stays, with "Details…" and a close button. No alert | a sheet with an `NSTableView`; on the `ProgressWindow` if that has the row |
| **Windows** | nothing; as `0027` amendment 19 | the row says it | the row stays, likewise; in the `ProgressFrame` Cancel becomes Close | an owned dialog with a list |

- The toast comes in the window of the job's document if that is active, else in the active one. It comes for quick jobs too: our window never shows the destination. "Open Folder" opens `StoreJobState::destination`; without one there is no button.
- KDE has one `KMessageWidget` in a page for this, beside that of a failed listing. It shows the newest ended job; closing it shows the next.
- A job that failed or was cancelled is told as today, and its row has the close button too.

**Going away.** `NeedsAttention`: by its close button, or with its window. Not when another job of the document begins. `AsChosen`, on the three platforms where it stays: likewise, *and* when another job of the document begins. `Plain`: by itself.

### 6. What a sweep found

```rust
pub struct StoreLeftover { pub id: StoreLeftoverId, pub places: Vec<JobWirePath>, pub standing: StoreLeftoverStanding }
pub enum StoreLeftoverStanding { WillTryAgain, GivenUp }     // of CouldNotRemove, GivenUp
```

The composition root posts every `JobSweepFinding` to the store, which logs it and makes a `StoreLeftover` of these two. It is a row (KDE: a `KMessageWidget`, `Information`) in the place for jobs of the first window there is, with the places,
"The app will try again when it next starts." or "If these folders come back, remove what is in them yourself.", "Open Folder", and a close button. It never opens a window, is never an alert, and does not keep the process.

### 7. Who builds what

| Package | What |
|---|---|
| **M3.L "The account of a job"** (new, M; needs M2; before M3.D–F) | sections 1, 3, 6 without surfaces: `account.rs`, the ledger, `JobOutcome`, the store, the sweep into the store, merged folders. Done when the tests of the next paragraph pass |
| **M3.D, E, F** | section 4 and the nodes of section 5 in the four plans, each with its `Because` |
| **M3.G**, **M3.H** | GNOME: toast, row, report, close button. KDE: message widget, report, box, `infoMessage`, the log's switch. Looked at under `headless-run`, with a window and without |
| **M3.I** | the gallery shows an end of each standing and one report, with no edge to `diogenes-archive-model` |
| **M8.Win-f, M8.Mac-d** | the same on Windows and macOS |

M3.L's tests: Windows' rules and 1400 names with a `:` beside two damaged entries give `LeftOut: 2`, both named; twenty files in `aux/` give one `RenamedByRule`; `ab:c` that is skipped because `ab_c` is there gives no rename; the same with "Keep Both" gives one, `ab_c (2)`;
a table over every cause; the invariant; a million entries left out with exact counts.

If M3 must shrink: M3.L, the sentences, the close buttons and KDE's list stay; GNOME's report follows.

## Why

**Why not from the diagnostics.** They are a log: capped across all kinds, sent when something is *planned*, silent about choices. Tried, they are wrong in the cases that a report is for. The two missing files among 1400 renamed ones are not
named at all, not even if they come first in the archive, since all renames are noted before the first file is read. And a file that was *skipped* is reported as having a new name, under which the person's own old file lies. No `in_words` can mend that: what it needs is not
in the value. The proposing brief saw half of it and added counters to the ledger; then two sources have to agree. One that is right is less.

**Why a report and not the archive's own list.** "Show Items" is the better *next step*, and the only one that lets a person try forty locked entries again. As the only answer to "which?" it has holes:

- A number stands for an entry only under its listing's seal. The usual job without a window, a file manager's "Extract Here", is on an archive that nobody listed: it has no seal to compare. `gather` keeps only the fingerprint of what `list` returned, and an archive that is read in order makes no listing at all.
- An archive that was deleted, replaced or on a stick that is gone has no list. The names in the account are still there.
- It says which, and not why, nor what a renamed file is called now. For names that is the whole question.
- For somebody who only used the file manager it opens an application window in answer to "Details".

A read-only list needs none of that, and each platform has the part ready. The report does not stand in the way of the other: see Deferred 1.

**Why both cause and class.** The cause is for budgets, order and later for scripts. Four sentences are what a row can hold and four plans can translate; twelve in two numbers on four platforms are not worth it when the reason is one gesture away.

**Why KDE's box goes, where there is a window.** The page that the proposing brief quotes for silence after success goes on: "For messages that should get the user's attention but not interrupt their current task, add a Kirigami.InlineMessage", in the header position if it is about
the whole page. `KMessageWidget` is that in Qt Widgets, says so of itself, and our toolkit crate has it already. Without a window there is no such place, and Ark's box with a list is KDE's form.

**Why GNOME gets a toast and a row.** Toasts are "always transient", so a missing file cannot be left to one; a row in a popover is not seen. Files does the same with its toast and its button.

**Why a rename needs attention.** A file that is missing is at least counted today. A renamed one looks like a loss, and only we know that it is none.

**Why warnings stay in the log.** They speak of a danger that is over when they are read. Told after each extraction to a disk where nothing can be staged, they teach people to close the row unread.

## What was checked

2026-12-26.

**By experiment:** a copy of the tree with a test added to `diogenes-job-engine` (its toy archive and destination, the rules for Windows' names, rustc 1.97.0, Linux):

| Case | Result today |
|---|---|
| 1400 names with `:`, two damaged entries last | left out: 2. Named: 1000 renames, **0 failures**, `MoreEntriesNotNamed { count: 402 }` |
| the same, the damaged ones **first** | the same |
| 20 files in a folder `aux` | 20 × `DestinationNameChanged` |
| `ab:c`, where `ab_c` exists; Skip | left out, and `DestinationNameChanged` says it is called `ab_c` |
| the same; Keep Both | two notes for one file, `ab_c` and `ab_c (2)`; the first is false |

The types of section 1 were compiled as a sketch. No surface was built.

**Read in the tree:** `skip` notes only if nobody was asked; one budget for all kinds (`notes.rs`); the texts of `GuaranteeDegraded`; `KdeShell::report_diagnostics` leaves out `StoreDiagnostic::Job`, and GNOME's goes to `g_info`; `diagnostics_kept` is 256; `gather` drops the seal; the toolkit crate has `KMessageWidget`, and the bindings
`KMessageDialog_SetListWidgetItems`. A message longer than 16 MiB goes on in the next frame, so the frame is no hard limit.

**Read at the source, main branches:**

- Files' toast: only if the window is active, "Open Folder" unless that folder is on view, nothing for a quick operation into it
  ([nautilus-window.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-window.c), [nautilus-progress-indicator.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-progress-indicator.c)). GNOME on [toasts](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/toasts.rst).
- KDE on [status changes](https://develop.kde.org/hig/status_changes/): both quotations, the one exception for forgotten tasks, and "Silent failure: Never ever ever". [Ark's box](https://invent.kde.org/utilities/ark/-/raw/master/app/batchextract.cpp), which lists archives and not entries.
  [kmessagewidget.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/raw/master/src/kmessagewidget.h), [kmessagedialog.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/raw/master/src/kmessagedialog.h).
- Plasma takes a job's `infoMessage` as its text ([job_p.cpp](https://invent.kde.org/plasma/plasma-workspace/-/raw/master/libnotificationmanager/job_p.cpp)), and KDE's tracker sends it ([kuiserverv2jobtracker.cpp](https://invent.kde.org/frameworks/kjobwidgets/-/raw/master/src/kuiserverv2jobtracker.cpp)). That it is still shown after the end was not seen.
- Apple: no alert "merely to provide information", none "when your app starts" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)); people "only need to know when it doesn't" succeed ([feedback](https://developer.apple.com/design/human-interface-guidelines/feedback)).
- Microsoft: "use feedback only to report problems"; simple feedback in the progress dialog with Cancel changed to Close, detailed in "an informational dialog" ([dialog boxes](https://learn.microsoft.com/en-us/windows/win32/uxguide/win-dialog-box), written for Windows 7, as the page says).

**Corrections to the briefs.**

- *For* takes KDE's page as support for a message box, and leaves out its sentence on messages in the window.
- *For* takes its `Renamed` remarks from `DestinationNameChanged`, and would tell of names that no file got.
- *Against* says that its set can be compared by seal for a job without a window. Such a job has none.
- *Against* puts the lost failures down to their coming after the renames. The order in the archive does not matter.
- *Against*'s example "“a:b” is “a_b”" cannot happen: on Windows one letter and a colon is a drive, and is refused.

**Not established:** what Finder and Explorer say after a copy in which files were skipped. Nothing rests on it.

## What the losing side got right

*Of the brief against, not adopted:*

- **A list that leads nowhere is half an answer.** After "which?" comes "again, with the password". If people are seen to look up names from the report one by one, "Show Items" was the right design.
- **A set of entries has no worst case.** Ours names 500 of each cause. A bitmap of a million is 125 KB.
- **The row could say the cause**: "1 needs a password" tells somebody what to do without a gesture.

*Of the brief for, not adopted:*

- **KDE without Plasma stays silent after a long job**, though KDE's page allows just that message. It is a silence and not a falsehood.
- **One function that puts typed facts into words**, in one crate, is less work than four plans. If the plans' sentences drift apart, it was right.

## Consequences for other areas

- **Roadmap:** M3.L is new; the row "What a person is told of a job that was done with remarks" is closed; M3.D to M3.I and M8.Win-f, M8.Mac-d gain what section 7 says.
- **`0029`.** `StoreJobEnding::Completed` has a second field. What a script is told is the same until M4.
- **M4.** The query "which entries were left out" (`0029` Deferred 3) starts from `job_account`. If it must be complete, the ledger gains the ordinals, and the job must say under which seal.
- **M5.A, M6.G.** The class `LessProtected`, by the rule of section 2. New ways to leave something out need a cause; `EntryFailure` cannot be made without one.
- **`0030`.** GNOME's toast overlay is built in M3.G for this. A refusal is still not a toast.
- **`0020`'s table** ("GNOME's answer will be a toast"): it is, for ends of jobs.
- **Plans:** the documentation of `KdeJobEndingsPlan` (a box for what was left out), of GNOME's row ("neither bar nor button") and of macOS' and Windows' rows ("or another job … takes its place") changes with M3.D–F.

## Deferred / open

1. **"Show Items": the document's list narrowed to what was left out.** *Settled by* a prototype in M3.G or M3.H once M3.A's filter works, for a job of an open document alone, whose seal is known: forty locked entries among 100 000, extracted again. It needs ordinals in `JobAccountPart`, `FilterSpec::among`, and a notice with "Show All".
   If it takes fewer steps than the report and a search, it becomes a second button in the report. Until then: the report.
2. **KDE without Plasma's job view, after a long job.** *Settled by* whether `KNotification` can be bound at low cost and is shown by the desktops where people run KDE apps without Plasma; to be looked at in M9. Until then nothing is said of a plain success.
3. **Whether Plasma still shows `infoMessage` after the end.** *Settled by* looking, in M3.H. If not, nothing is said there of what was kept by choice: no surface of ours calls it a plain success.
4. **500 names and 256 KiB.** Not measured. *Settled by* the first real report that ends in "more are not named" and whose missing names mattered.

## Revisit if

- Somebody reports a missing file that our app had left out, and had not noticed that it said so.
- The toast on GNOME after every extraction is felt as noise: then Files' rule for quick jobs.
- A leftover that cannot be removed is told at every launch for weeks. Then it is told once, and the journal remembers that.
- Most ends turn out to need attention, on any platform: then something is told that is not news.
- `CalledOtherwise` is found to be closed unread, as for a mail folder on Windows where every name changes by one rule: then one sentence for the rule in place of the list.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: the roadmap's letter

1. **"M3.L" in this record is roadmap package M3.M**, "The account of a job". 0034 took the same letter for another package on the same day, and 0037 uses it in 0034's sense, so that one kept it. In section 7's "M3.D to M3.I" nothing changes.

### 2026-12-26: as built by M3.M (sections 1, 3 and 6, without surfaces)

Each fills a gap; none changes what was ruled. What it costs: `docs/research/store-collections-at-scale.md`, "The end of a job that has much to tell".

2. **§1, who holds the limits.** `diogenes-job-model` has the account as data (`JobAccount::of`), and the engine makes it (`pipeline/accounting.rs`), with the 500 names and 256 KiB. The first that does not fit is the last that was looked at: a shorter one after it
   would leave a hole in what is called the first. With several threads "the first" is by when it came about, and not by the archive's order.
3. **§1, the invariant.** The ledger has no counter of its own for what was left out: `entries_left_out` is read off the account (`JobAccountCounts::entries_left_out`). The store holds to it as well. If a worker's two numbers differ, the larger is told, as `left_out`, and
   `StoreDiagnostic::AccountDoesNotAddUp` says so.
4. **§1, what is told goes and moves with the thing.** If something else takes the place of a file that was told of (a second entry of the name under "Replace", an unfinished file that is replaced when its entry is tried again), it is taken back. If the one new folder of a
   `StagedRoot` job gets another name, every place in it is told anew. An implied folder is told when the first thing has its place in it, so one that is taken back at the end (0036 section 5.4) is never told.
5. **§1, two causes for one name.** What a rule changed is `RenamedByRule`, also if the name was then numbered by the job, or the folder is merged with another. One item each, with the final place.
6. **§1, `FoldersMerged`** goes by the destination's naming rules and is between folders *of the archive*. The folder that is told is spelled as it was made: with an index that is the first in the order of names, since they are made in that order; in an archive that is
   read in order, the first that comes by. So that this does not depend on which writer is faster, the thread that reads makes each new folder itself, where names that differ can be one. **A folder that was in the destination before and differs from the archive's by case alone is not noticed:** no disk is asked what each folder is really called.
7. **§1, `IncompleteFileLeft`** has its place as `NowAt`. In the log it is `JobDiagnostic::IncompleteFileLeft`, with the system's reason: the row took it out of `GuaranteeDegraded`, and nothing else would have said why, nor that it is there if the job is then cancelled.
8. **§1, "by itself".** Where nothing is staged, a name that was gone when it was to be asked about and is taken again when it is used was numbered as if somebody had said "Keep Both". It is the job's choice now (`NameDecision::WhateverIsFree`) and is told.
9. **§3, when the names are there.** They are moved out of the end after the app has heard of it (0040 item 13), so in `StoreNotice::JobEnded` they are in `end` and `job_account` is still `None`. `StoreJobObserver` no longer posts `JobEvent::Finished`, a second copy that nobody read.
10. **§3, `EndedJobPutAway`** of a job that has been forgotten meanwhile does nothing, and that is no error. Of one that runs: `StoreDiagnostic::JobStillRuns`. **No realiser looks at `put_away` yet, and none dispatches it:** M3.G and M3.H do both.
11. **§6, `JobSweepFinding`** is in `diogenes-job-model`, since host and store both name it. `archiver_core::sweep_into` posts all of them as `Message::EarlierRunSwept`. `is_worth_telling` is gone: the log has every one, also that another instance's job is in use.
12. **§1, a name that lost something in decoding** (`InvalidUtf8Replaced`: macOS and Windows) is `RenamedByRule`, by the letter of the rule. Its item and its place read the same, since both have the U+FFFD. Whether that is worth a person's attention is a question for whoever sees the report first.
13. **§1, two entries of one name where nothing can be staged,** in an archive that is read in order, were written side by side, so that under "Replace" the first could end up in the place of the second. The account named whichever it was, and could have named the wrong one. The second
    waits now until everything before it has its place, which is what `pipeline/extract/mod.rs` ("The order things are made in") had promised for every archive. Found on the hosted Windows runner, and the same on any system: with the first writer held up it failed on Linux each time.

### 2026-12-26: by 0047, the second reading of these

14. **Amendment 12 is overturned.** `RenamedByRule` is told only if the name that a person read in the list is not the one they will read on the disk. A name that lost something in decoding reads the same in both, and is in the log alone (0047 item 6). Not built: M3.P.
15. **Amendment 3:** with one count the ruled invariant holds by itself and shows nothing. In its place the engine's tests hold, for a job over an archive with an index that runs to its end, that `entries + entries_left_out` is `JobMakes::entries`. Not built: M3.P.

### 2026-12-27: by M3.P, as built

16. **Amendment 14 is built.** Two things that it leaves open. A name that lost something and *also* did not get the name the rules made of it (it had to make way, or somebody chose "Keep Both") is told, as before and as `RenamedByRule`: it reads otherwise than in the list. And two folders that become one that way are not told, since the list shows them as one too.
    0047 speaks of a test that held the old rule. There was none; there is one now for the new.
17. **Amendment 15 is built,** in the helper that every test of an extraction in the engine goes through, and in the fuzz target `extract`, which ran 65,657 jobs on damaged zips with it. The comparison of the two numbers that are one is gone from there; `ledger.rs` has it for the ledger.

### 2026-12-27: sections 4 and 5 on GNOME, in the plan (M3.D)

Items 18 to 21 fill gaps. No surface shows any of it before M3.G.

18. **Section 4, a full stop.** The guidelines leave it out after one sentence, and these can stand one after the other. So the plan says that each has its full stop where there are several.
19. **Section 5, what a toast says of a plain success** is a text of its own, "Extracting “letters.zip” has finished". The plan's `completed` sentence, which the row above names, is written as a heading for the notification, and "Toast titles should use the informal heading style", a sentence.
20. **Section 5, the report's title** is "Details", as its button, with the archive's name under it, since it may be over another window than that archive's. "One more is not named here." is there too. Ctrl+C copies a row: a `GtkListView` offers nothing by itself.
21. **Section 6, a leftover's row** has a name, "Unfinished Files Left Behind"; the record has only what follows.

### 2026-12-27: sections 4 to 6 on KDE, in the plan (M3.E)

All fill gaps but the last, which is a doubt about ruled words, which are built as ruled. Until M3.H only one thing is seen of it: a job that left something out says "One item was left out." in its box, or how many.

22. **Section 5, the types of the message:** `Warning` where something is missing or is there that should not be, `Information` where only names differ, and where all was as chosen. `KMessageWidget` has an icon for each type, so the colour is not alone.
23. **Section 5, the report** is flat, since the list of a `KMessageDialog` is: a class' sentence is an item, and each thing is one, with its reason in lines below it. That list lets nobody select or copy ("where the platform's list allows it": KDE's does not).
24. **Section 5, a box** is titled with the job's activity, as before. The report's text names the archive also over a window.
25. **Section 6, a leftover** is a message above the tabs, because it is about none of the archives in them, with a first line of its own: "Unfinished files were left behind".
26. **Section 2, the switch of the log** is KDE's own: a logging category, `KdeLogPlan`, with the app's id for its name as Dolphin has it, off until `QT_LOGGING_RULES` or KDebugSettings turns it on.
27. **Section 5, "Details…" on KDE.** The guidelines give a command an ellipsis "if it always requires additional user input before it completes". This one shows a list and asks nothing; section 4 of this record writes it without. By KDE's rule it is "Details". **For whoever confirms these.**

### 2026-12-27: sections 4 and 5 on macOS and Windows, in the plans (M3.F)

28. **Section 4:** both have a sentence for each of the four classes, for one thing and for several, and a job's row has a button to close it.
29. **Section 5, "Details…".** On Windows it is "Details": Microsoft's guidelines keep the ellipsis for a command that needs more input, as KDE's do (item 27). On macOS it stays "Details…", as ruled. ~~Apple's rule, too, is about input that is needed, so item 27 is a question there as well.~~ **Wrong: amendment 48.** **For whoever confirms these.**
30. **Section 5, the report** is a sheet on macOS and a dialog over the frame on Windows. Its heading on Windows names the archive, "Not everything in “letters.zip” is as you asked", where GNOME's says "Details" with the name below.
31. **Section 6, a leftover** is a row among the jobs on both. Its button is "Show in Finder" and "Show in folder".

### 2026-12-27: sections 2, 4, 5 and 6 on KDE, as built (M3.H)

32. **Section 5, "Details…" on KDE** is ruled with its ellipsis and read without: `QToolButton` shows a `QAction::iconText`, which Qt makes by leaving the dots out. So on the screen it is what item 27 asks for.
33. **Section 5, which end is told:** the newest that needs attention, or the very last job's if that is as somebody chose. If a newer job makes that one go, an older one that needs attention comes back.
34. **Section 5, a message that is just being closed** belongs to its job until KDE has moved it out of sight. A job that ends in that quarter of a second is told after it; else the close button would have put away the wrong one.
35. **Section 6, a leftover** is told in one window. If that closes, it goes to another.
36. **Section 2, the log:** a `QLoggingCategory` that is made in the usual way writes debug messages unless a rule forbids them, so it is made with `QtInfoMsg` as its least (S9 of the supplement). A `.categories` file is installed for KDebugSettings.

### 2026-12-27: sections 4 to 6 on GNOME, as built (M3.G)

All fill gaps.

37. **Section 5, a job that ends in the turn in which its window closes** is told by what is there after that: a toast in another window that is active, else a notification. A toast in a window that goes says nothing to anybody.
38. **Section 5, `AsChosen` without a window:** it is in the notification, and has no row anywhere, also not in the small window for jobs. If there is no server for notifications nobody hears of it. It is what somebody chose.
39. **Section 5, a toast that offers "Details"** is taken back when the row is put away, or the names had to go.
40. **Section 5, several ends at once** are several toasts, one after the other, five seconds each. Rows of those that need attention are there at once.
41. **Section 5, the report** says what was so when the job ended. So it stays open if the row is put away meanwhile, in another window. Over the small window for jobs, which cannot be resized, libadwaita makes it a window of its own.
42. **Section 5, the row:** "Details" stands below the text and not beside it, and so do "Answer…" and "Open Folder". Beside it there is no room for the text at 360 pixels: the popover cut off how many were left out.
43. **Section 6, a leftover** is told in one window, and goes to the next if that closes, as on KDE (35). "Open Folder" opens the first of its places itself.
44. **Deferred 1 is still open.** Nobody has made the prototype: it needs the numbers of the entries in `JobAccountPart` and `FilterSpec::among`, which are the engine's and the store's.

### 2026-12-27: section 7, the gallery (M3.I)

45. **An end of each standing, and one report,** are shown by an app without archives, each twice, and nothing of sections 4 and 5 had to change for it on KDE. What else in KDE's words is about archives is in `docs/milestones/m3/kde.md`, "The gallery".

### 2026-12-27: section 5 on KDE, looked at once more (a follow-up to M3.H)

All fill gaps.

46. **Section 5, a failure's `errorText`** is escaped, for Plasma reads it as markup always, and an entry's name may be in it. Read in Plasma's sources and not run (`docs/research/kde-idiom-rules.md`, "Where a file's name is read as something else"). An `infoMessage` goes there likewise, and quotes no name.
47. **Section 5, a report and the end of the app.** One that somebody opened over a window goes with that, also when the app is told to quit. ~~One without a window came by itself and is all that anybody is told, so the app waits until it has been read, also after a `quit` from outside. `KdeRefusalsPlan` has it otherwise for a refusal, which
    answers a gesture.~~ **Replaced by 0053: amendment 54.** It was built like this, and is written down here for the first time.

### 2026-12-27: by the second reading of M3

Items 48 and 49 confirm amendments that change what was ruled. Nothing here is built.

48. **Amendment 29 is confirmed for Windows: "Details".** The table of section 5 has "Details…" for macOS and "likewise" for Windows, so this departs from it. The table was mistaken: "Don't use an ellipsis when the successful completion of the action is simply to display another window"
    ([command buttons](https://learn.microsoft.com/en-us/windows/win32/uxguide/ctrl-command-buttons)). **Its sentence on Apple is wrong.** That is the rule for a *menu item*. For a push button Apple has: "Append a trailing ellipsis to the title when a push button opens another window, view, or app"
    ([buttons](https://developer.apple.com/design/human-interface-guidelines/buttons)). The sentence after it explains this by additional input, so the page is not of one mind; but the rule fits our button, and macOS keeps "Details…". (Reader C; both pages read again 2026-12-27.)
49. **Amendment 31 is confirmed, and departs from section 6,** which it does not say: that rules the button "Open Folder" for all. "Show in Finder" and "Show in folder" are other words and another act, for the thing is shown *in* its folder, and for a folder that cannot be removed that is the better act.
    Both rule tables have the words "as remembered", from Safari's and Edge's lists of downloads. Nobody has verified them; M8 does.
50. **"Details" on each platform. Sections 4 and 5 contradicted each other:** 4 lists the word as "Details", and the table of 5 has "Details…" for KDE and macOS. Amendment 27's doubt was right. From now on:

    | | Reads | Because |
    |---|---|---|
    | GNOME | "Details" | an ellipsis "if further input or confirmation is required from the user before the action can be carried out", and none on "labels such as Properties or Preferences" ([writing style](https://developer.gnome.org/hig/guidelines/writing-style.html)) |
    | KDE | "Details" | an ellipsis "if it always requires additional user input before it completes" ([text and labels](https://develop.kde.org/hig/text_and_labels/#ellipses)); a report asks nothing |
    | Windows | "Details" | amendment 48 |
    | macOS | "Details…" | amendment 48 |

    KDE's plan said "Details…". It says "Details" since M3.Z, and `verify` has lost that known fault.
51. **Amendment 32** is true from Qt 6.11 on, which is our floor: Qt 6.10 takes three full stops off and not the character "…" (`docs/research/kde-binding.md`, "Traps"). One reason more to have the plan right and not to lean on Qt.
52. **Amendment 43, "opens the first of its places itself",** is what both realisers do and not what their plans say: "the button that shows the folder *with* the first of the places", which is the folder around it. The plan's reading is the better one: the place can be a file from M5.A on, and some application would then open it. The realisers are to be mended (motion 46). Not done yet.
53. **Section 6, a button that cannot work.** `GivenUp` is said only where the folder around the place is missing, so "Open Folder" beside "If these folders come back" fails by definition. A leftover that is `WillTryAgain` because its disk is not connected has it too, and the store drops the reason that would tell (`earlier_run_was_swept`).
    Such a leftover is to have no such button. The mends are listed in motion 46, which wants no litigation; whoever makes them amends section 6. Until then as built.
54. **Amendment 47: its first sentence stands,** and 0053 replaces the rest. An end that needs attention and has no window is written to the disk when it comes; a quit from outside then closes what tells of it, and the next window tells it. Only if it could not be written does its window keep the app. A refusal goes with any quit.
    What amendment 47 did not see: on KDE a refusal without a window keeps the process as well, against the plan; GNOME did the opposite and closed its small window with an unread failure in it; and the same holds for the box of a job that *failed*. 0053 section 8 says what is mended first. Not built yet.
55. **Deferred 3 is still open.** Whether Plasma shows `infoMessage` after the end was to be seen in M3.H, and there was no Plasma. It waits for the owner's session.
56. **Deferred 1, "Show Items", has an owner:** the numbers of the entries come with M4.A, and the prototype is made with M6.Q, where the locked ones are extracted again.

### 2026-12-27: "Open Folder", as built by M3.AA (motion 46, "The mend")

Items 57 and 58 change what section 6 says, 59 fills a gap. They carry out amendments 52 and 53.

57. **Section 6, which folder.** "Open Folder" shows the folder *around* the first place that has one there, as the four plans have it, and never the place itself. Amendment 43's second sentence is withdrawn. The store works the folder out (`StoreLeftover::folder_to_show`), so that no realiser can take the place for it.
    *2026-12-27, by the short second reading (M3.AB):* "as the four plans have it" is true of two. The plans of macOS and Windows show the *place*, selected in its folder (`activateFileViewerSelectingURLs:`, `SHOpenFolderAndSelectItems`), and say "the first of the places". If that one is on the disk that is away and the second is there, it is the wrong one, and the store tells the folder and not which place it belongs to.
    So the store has still to say that, before M8.Mac-d and M8.Win-f. It goes to M8.Both-b.
58. **Section 6, where there is no button and what is said.** The sweep says of each place whether the folder around it was missing or something there could not be removed (`JobLeftBecause`), as data; it used to be a text, which the store dropped. If all of a leftover's folders were missing, there is no button, whatever becomes of it.
    If it is not given up, it has a third sentence of its own: "The disk may not be connected. The app will try again when it next starts." (`StoreLeftoverStanding::FolderNotThere`, `folder_not_there` in the four plans.) If only some were missing, the first of the others is shown, and the sentence is that of `WillTryAgain`.
    The answer is of the moment when the app looked. A disk that is connected since has no button until the next start; one that was pulled out since still has it, and then 59 holds.
59. **Sections 5 and 6, a folder that cannot be shown.** On GNOME a toast says so in the window where the button was pressed: "Could not open “{folder}”. It may have been moved, or its disk disconnected" (`GnomeJobToastPlan::folder_not_shown`), for GTK tells only its caller. The reason is in the log. Motion 46's sentence was longer, and a toast is one line: at 890 pixels its end was cut off.
    So what happened comes first, and at 360 pixels that alone is left. The popover closes when a leftover's button is pressed, or it would lie over the toast. No alert is needed over the small window for jobs, since no row in there has the button.
60. **On KDE** the folder is shown by `KIO::OpenUrlJob` with KDE's own delegate over our window, in place of `QDesktopServices::openUrl`. It looks for the folder before it starts anything, so KDE's box comes from our own process, over the window, whether or not `kde-open` is installed: "The file or folder … does not exist." No word of ours is added.
    The box that motion 46 had read of was seen before the change: `kde-open` 6.8.4 shows it, titled "KIO Client", over no window. Without `xdg-open` nothing was seen, and Qt handed the folder to a web browser. **All in the headless KDE session; a Plasma session is still to be looked at,** and a Flatpak, where KIO leaves it to `openUrl` and nobody may hear of it.

### 2026-12-27: by the short second reading at the end of M3

Item 61 confirms an amendment that changes what was ruled.

61. **Amendment 58 changes the ruling, and is confirmed.** Section 6 rules two standings, two sentences and "“Open Folder”, and a close button" for every leftover; 58 has a third standing with a sentence of its own, and no button where no folder was there.
    **The ruling was mistaken on a fact:** a leftover is given up *only* if the folder around its places is missing (`sweep_one` in `crates/diogenes-job-host/src/journal.rs`), so its button could not work. And "The app will try again when it next starts" is true of a disk that is away, but leaves out what the person can do about it.
    *Against it,* and kept: the disk may be back by the time somebody looks, and if the person deleted the folder themself, "may not be connected" is a guess. The next start puts the first right, and the second is worded as a guess. (Reader D.)
62. **Amendment 57 holds** for GNOME and KDE; for macOS and Windows it lacks which place is meant (the line under it). 50, which was changed in place by `b1e7771`, hides nothing that matters: the old state is still told, and only `git log -p` says that it was changed. 59 and 60 hold.

### 2026-12-27: by 0058 (built on 2026-12-31: roadmap M3.AG)

63. **Section 5, its last bullet, on GNOME:** "A job that failed or was cancelled is told as today" is replaced there by 0058 section 1: a failure, and a cancelled job that left something behind, come in an alert over the archive's window, and the row stays. Toasts and rows of completed jobs, and the other platforms, stay as they are. The old text stands as history.

### 2026-12-27: by 0059 (built by M3.AH)

64. **Amendment 24, "titled with the job's activity",** is replaced by 0059 section 1: on KDE a failure is "Could Not {act} {archive}", what a cancelled job left "Unfinished Files from {archive}", and the report "Details for {archive}". That the report's text names the archive also over a window stands. The old text stands as history.

### 2026-12-31: by 0070 (built on 2027-01-01: roadmap M3.AN)

65. **Section 1, "of a job that failed or was cancelled the log has the rest":** there is still no account of such a job, but how many finished things it left in place is told (`JobInPlace`, 0070 section 2). The old text stands as history.
66. **Section 5, its last bullet, "A job that failed or was cancelled is told as today",** is replaced for finished things by 0070 section 4, on all four platforms: a toast and a row on GNOME, the page's message on KDE, and a row on macOS and Windows, each with the button that shows the folder. A failure has the sentence after its remedy. What is unfinished stays as amendments 63 and 64 have it. The old text stands as history.
67. **Section 5, "Going away":** such an end is `NeedsAttention` and goes by its close button or with its window, and not when another job of the document begins. How loud an end is, is asked of `StoreJobEnding::standing()` for every ending, and no realiser has a `match` of its own.
68. **Amendment 39** holds for GNOME's toast of such an end, which offers "Open Folder": it is taken back when the row is put away.

### 2027-01-01: as built by M3.AN

69. **Amendment 59, "the small window needs nothing", no longer holds.** A cancelled job's row there can have "Open Folder" (0070 section 4), so that window has a toast for a folder that cannot be shown, in the same words (0070, amendment 1). The old text stands as history.
