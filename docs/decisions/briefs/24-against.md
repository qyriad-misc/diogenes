# Motion 24, brief against: the engine keeps an exact account, by cause; the row tells it, and "which" is answered in the archive's own list

**Position.** The proposition makes a person's report out of the log's diagnostics, and those are capped across all kinds, silent about skips by choice, and not always about something that went wrong; so its counts and its list are wrong in exactly the cases it is for.
I propose that the engine keep a **typed account of what became of the entries**: by cause, with an exact count and the exact *set* of entries, however many there are; that the plan hold the words for each cause; and that "Show Items" in the ended row narrow **the document's own collection** to that set, where the person can see the entries and extract them again.
No report surface is built on any platform, warnings about guarantees stay in the log, and a plain success is said in front only on GNOME, in a toast that leads to the files.

## What the proposition gets right

- The number alone is not enough, and "see the log" is no answer for a person.
- A skip by choice is not damage and must not be told in the same words.
- An ended row needs a close button on every platform.
- The words are not the realiser's.
- A toast on GNOME after a success (its item 6) is right there; I adopt it, with a button.

## What is wrong with it

### 1. Diagnostics cannot yield the counts or the list

I read the code that sends them (`crates/diogenes-job-engine/src/pipeline/extract/`).

| The proposition needs | What there is |
|---|---|
| a count for each kind (item 2) | **one** budget of 1000 notes, or 4 MiB of names, shared by all kinds, first come first served; the rest is one number, `MoreEntriesNotNamed { count }`, without a kind (`notes.rs`) |
| `Skipped` (by choice) | nothing is sent. `skip` in `entry.rs` notes `ConflictSkipped` only if `nobody_was_asked()`; a person's "Skip" raises the ledger's number and says no more |
| `LeftOut` as distinct from `Skipped` | the ledger has one counter, `left_out` |
| `Renamed` means "the app renamed it" | `DestinationNameChanged` is sent whenever the given name differs from the wanted one (`is_called`), so also after **the person** pressed "Keep Both" or typed a name |
| `Renamed` means that the name differs | on Linux the diagnostic is also sent with `StoredBytesUsedVerbatim`: the file has *exactly* the archive's bytes |

So `in_words(&self)` cannot be the source: neither the kind of a skip nor who chose a name is in `self`, and the counts need the ledger. Once the ledger has to count by kind, the diagnostic is no longer what the report is made of. That is the start of my design.

### 2. It breaks a binding seam

`JobRemark { about: Option<EntryPath>, … }` is to reach a realiser through the store. `EntryPath` is `diogenes-archive-model`'s. `0012` E5: what a realiser is handed about a job is "made of job-model, ui-model and store types only". A label (`JobItemLabel`) would mend that, but a label is for showing and is "never parsed, never fed back": the list could be read and nothing could be done with it.

### 3. Finished prose cannot be grouped

`what: String` is made once per entry. A row that says "4 are damaged, 1 needs a password" needs the *cause* as data; from strings it can only compare sentences. A thousand entries with one cause are a thousand times the same sentence.

### 4. A list that leads nowhere

The person's next step is to try those entries again: elsewhere, with the password, after making room. The proposed report has names, and the person then has to find each by hand in an archive that may have 100,000 entries, in a window that already has a virtualised, sortable, accessible list of them. And it is a new surface on four platforms, two of them without a realiser.

### 5. Guarantees are no news about the result

The texts of `GuaranteeDegraded` that exist are of the kind "files are written under their final names …: *if* the job is ended by force, one can be left incomplete" (`mod.rs`). The job has ended when the row says it; the condition can no longer come true. Another is "3 threads work where 4 were planned". With `Weakened` as a remark, *every* successful extraction to a destination that cannot stage ends with something to tell, and people learn to close the row unread. One of these texts is about the result: "“x” is incomplete and could not be removed". That is an outcome, and gets a cause of its own below.

## The alternative

### The account

```rust
// diogenes-job-model/src/account.rs: neither proto nor archive data, so E5 holds.

/// What became of the entries that did not simply end up under their own names. Exact,
/// however many: made by the ledger where each is decided, and not from diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccount { pub parts: Vec<JobAccountPart> }    // at most one for each cause

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccountPart {
    pub cause: JobAccountCause,
    pub entries: JobItemSet,
    /// The first few, for a sentence. Never the list.
    pub examples: Vec<JobAccountExample>,                   // at most 3
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccountExample { pub item: JobItemLabel, pub now_called: Option<JobWireOsString> }

/// Positions in the listing that the job was pinned to. Ranges or a bitmap, whichever is smaller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobItemSet { /* private; len(), contains(), iter() */ }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobAccountCause {
    // left out; `entries_left_out` is the sum of these
    SkippedByChoice, SkippedNobodyToAsk,
    Damaged, NeedsPassword, NotSupported, UnsafePlace, NoSuchName, DestinationRefused,
    // done, and not quite as the archive has it
    RenamedByRule, RenamedBecauseTaken, FoldersMerged,
    // there, and should not be
    IncompleteFileLeft,
}
impl JobAccountCause {
    /// Pure, exhaustive, with a table test. The only place that decides it.
    pub const fn hearing(self) -> JobAccountHearing;
}
pub enum JobAccountHearing { NeedsAttention, WorthKnowing, ChosenByThePerson }
```

A million entries as a bitmap are 125 KB, against a frame of 16 MiB (`shared/frame.rs`). **The set has no cap**, so the worst case is as complete as any other. `JobCommitReport` gains `account`; its total stays, so a script's number does not change (`0029`). M4's paged query "which entries" pages over this same set: one mechanism, not a second.

A name that the person chose ("Keep Both", or typed) is not in the account. The diagnostics stay as they are, with their cap, for the log.

### The words

They are the plan's, as "{count} items were left out." is today: a required field with a phrase for each cause, singular and plural, filled by an exhaustive `match`, so that a new cause without words does not compile. The toy app says "specimens" there, which a sentence made in `job-proto` could not. The full sentence for one entry stays `JobFailure::what`, for the question and the log.

### Which, and what now

```rust
// diogenes-store: StoreJobEnding::Completed { entries_left_out: u64, account: JobAccount }
Intent::JobItemsShown { job: JobId, hearing: JobAccountHearing }
Intent::EndedJobDismissed { job: JobId }

// FilterSpec: "No ruling fixes this shape"; M3.A owns it.
pub struct FilterSpec { pub text: String, pub among: Option<Arc<JobItemSet>> }
```

"Show Items" narrows the document's collection to the set. Above it stands a notice, of the kind that `NoticePart` already is (`0002` D5: a message and a remedy): "These items were not extracted", with "Show All". Selecting them and extracting again is then the app's ordinary verb. The entry table already keeps each row's ordinal (`collection/table.rs`), so the worker can filter by it.

- **No window** (a file manager's verb): the same button opens the archive, and narrows it when it is listed.
- **The archive has changed since** (another seal): it is not narrowed, and the notice says why. The row still has its causes and examples.

### By platform

| | Something needs attention | Goes away |
|---|---|---|
| **GNOME** | the row: "4 items are damaged, 1 needs a password", three names, "Show Items" | a close button in the row; the window's close |
| **KDE** | a `KMessageWidget` in the document's window, which has actions and a close button; without a window, `KMessageBox::informationList` with a line for each cause | its close button; OK |
| **macOS** | the row, as planned. No alert | a close button in the row |
| **Windows** | the row; without a frame, the progress frame that stays, as planned | a close button in the row; Close |

- `WorthKnowing` is a second, dimmed line in the same place ("3 have another name here: “a:b” is “a_b”"). Alone, it also keeps the row, since a renamed file is looked for under its old name.
- `ChosenByThePerson` alone is one line, "Extracted, but for 2 that you skipped". So `0013` C11 holds, and nothing is called missing.
- KDE calls its message widget "a less intrusive alternative to 'OK Only' message boxes" ([kmessagewidget.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagewidget.h)), and what stands today is such a box. Its list box is made for this: its documentation gives "The following bookmarks have been rearranged:" as the example ([kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h)).
- Apple: "Avoid using an alert merely to provide information … prefer finding an alternative way to communicate it within the relevant context" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). The archive's own list *is* that context.
- Microsoft, where the result is not apparent by itself: "use feedback only to report problems", in the progress dialog, with Cancel changed to Close; detailed feedback goes to an informational dialog ([dialog boxes](https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box)). That page would allow the proposition's report too. It does not require it.

**A plain success in front.** GNOME: a toast "Extracted “backup.zip”" with "Show in Files", from `StoreJobState::destination`. The HIG has toasts "in response to a user action", with a button only if it is "directly relevant" and "generally useful" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)); File Roller offers "Show the Files" after "Extraction completed successfully" ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/master/src/fr-window.c)). macOS, Windows and KDE: nothing. Apple: people "only need to know when it doesn't" succeed ([feedback](https://developer.apple.com/design/human-interface-guidelines/feedback)); Ark says nothing, and opens the folder if its setting says so ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp), `slotExtractionDone`). The proposition's item 6 asks for a sentence on KDE without Plasma and names no KDE means for it.

**The sweep.** It has no entries, so it is not in an account, and "a remark without a job" would be a special case in every reader of remarks. `CouldNotRemove` and `GivenUp` are told as `StoreState::leftovers: Vec<StoreLeftover>` (paths, and what the person can do), one row in the place for jobs without a window, dismissed like any other. The rest goes to the log.

## Where the proposition fails and this does not

**1. Windows: a mail folder from Linux.** A zip of a Maildir with 1,400 messages, whose names contain `:` (`…:2,S`), and two damaged entries at its end. Windows takes no `:`, so each message is renamed and each rename is a note. The first thousand use up the budget. The two failures arrive after it and become part of `MoreEntriesNotNamed { count: 402 }`. The proposition's "Details…" lists a thousand renames and **not the two files that are missing**; and no count by kind can be made from what was sent. Here: "2 items are damaged", with both names, and "Show Items" shows exactly those two.

**2. GNOME and KDE: "Keep Both", and "Skip" for all.** Somebody extracts over last week's copy, answers "Keep Both" three times, then "Skip" for all the rest. The proposition says "3 were renamed" among "the counts that need attention", as if the app had done it; it has no diagnostic for a single one of the skips; and with those alone it does not say what the row shows, though C11 forbids a plain success. Here: "Extracted, but for 212 that you skipped". On KDE that is a line in the window, and no box to press away.

**3. KDE: 40 locked entries among 100,000.** The person dismissed the password and finds it an hour later. The proposition's report lists 40 names that have to be found again in the tree one by one. Here: "Show Items", Ctrl+A, Extract, the password.

## What it costs, and what is weak in it

- **The engine must say the cause and the ordinal** where it calls `give_up` and `skip`: seven calls of the first today and one shortcut (`leave_out_at_once`), whose failures are already made by named constructors (`needs_a_password`, `refused_name`, …). It is work in M2's code, which the proposition believes it avoids. It does not: section 1.
- **It leans on M3.A's filter.** If that is late, the row with causes and examples stands by itself, and is already more than today's.
- **The new names of thousands of renamed files are not all shown**, only three; the rest is in the log, up to its cap. The set says *which* entries. The proposition's list shows up to a thousand, and is better there.
- **The full sentence for each entry is not in the narrowed list**, only its cause.
- I ran none of this. The findings about today's code are from reading it. What Finder and Explorer say after files were skipped I did not establish. For Files I read only that it notifies "All file operations have been completed" when no window of its own is active, without a word on skipped files ([source](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-progress-persistence-handler.c)).

## What to rule

1. **Heard:** the causes above, by `hearing()`. **Log alone:** `RanInProcess`, `GuaranteeDegraded`, all `Backend…`, `DelegateTerms`, `MoreEntriesNotNamed`, and `StoredBytesUsedVerbatim`. `ApplierResult` waits for M6.G, which has the first appliers whose failure matters to a person (a missing quarantine marker does).
2. **A skip by choice** is told as one, never as missing. A script's number is unchanged.
3. **Surface:** the ended row (KDE: the message in the window), and the archive's own list. No report.
4. **Going away:** by its button or with the window. By itself only if it has nothing to tell.
5. **Plain success in front:** GNOME's toast; elsewhere nothing.
6. **Words:** the plan, by cause.
7. **Sweep:** a row of its own.
8. **When:** a new package **M3.L "Account of a job"** before M3.G and M3.H: job-model, ledger, store, the phrases in the four plans. `FilterSpec::among` with M3.A; the row, the toast and the message widget with M3.G and M3.H. Merged folders (`0032` item 2) are counted there too. The script's paged query stays M4's.
