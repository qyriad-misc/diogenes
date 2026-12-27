# Motion 56, brief for: a job that failed says so in a toast that waits, and "Details" shows its row

**Summary.** On GNOME, every end of a job that has a row behind "•••" must be announced in front of it: for a failure, a toast that stays until it is dismissed, with "Details", which opens the popover at that row. This tells the person at once, interrupts nobody in mid-word, and keeps the reason and the remedy in the place that `0033` already gave them. It is option (a), sharpened in five places, one of which mends a fault that I found by running the strawman.

## The proposition, and what I changed in it

> On GNOME, **what has a row in the popover after it has ended has a toast**, if a window of the app is in front. A failed job's says "Could not extract “v.zip”", with "Details", and does not go by itself. "Details" opens the popover at that job's row, in the window that has the row. Every toast of the app has the high priority. Opening the popover, or putting the row away, dismisses the toasts of the rows in it. With no window in front, the notification says it, as now.

| | Strawman | Here | Why |
|---|---|---|---|
| 1 | "for a failure alone", with an exception for a cancelling | one rule: a row that stays has a toast | The exception becomes a consequence. A cancelling that left files behind has a row; a plain one has none |
| 2 | the failure's toast "comes before those that wait" | **every** toast of ours has `ADW_TOAST_PRIORITY_HIGH` | With only one lasting toast raised, a later success is never seen (below) |
| 3 | "opens the popover" | in the window that has the row, with the keyboard on that row | The toast may be in another window, whose popover does not list the job |
| 4 | goes when dismissed | also when the popover opens or the row goes | Three failures need one press, not three |
| 5 | words open | a whole sentence, declared by the operation | Section "The words" |

**The fault in the strawman.** I ran a sketch (Python, GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome`):

| Toast of the failure (`timeout` 0), then a success (5 s) | Shown after the second | 7.5 s later |
|---|---|---|
| both of normal priority | the failure | the failure; the success was never shown |
| both of high priority | the success | the failure again |

I did not run the strawman's exact mixture, a high failure and a normal success. [adw-toast-overlay.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-toast-overlay.c) settles it: `add_toast` puts a *normal* newcomer at the end of the queue whatever is shown, so it would wait as in the first line. A *high* one displaces what is shown, which goes back to the head of the queue. Files gives its operation toasts the high priority too ([nautilus-window.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-window.c#L963)).

## Why

### 1. `0030` has already said why a refusal and a failure differ

The motion asks why a refusal is an alert and a failure is not. `0030`, "Why", answers it:

> *It is a different moment.* A job may end when the person has long turned away … A refusal is decided inside the `update` of the gesture, while they are looking.

It then quotes GNOME's rule that dialogs are "only ever … displayed in immediate response to a deliberate user action" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). A refusal always meets that rule. The end of a job meets it only by luck. So this is not two answers to one question. Whether the app speaks *inside* the gesture is known by construction and needs no threshold, unlike option (d).

`0030`'s reason against a toast was that ours is "a reason and a remedy", which a title cannot hold. A refusal has no other place for them. **A failed job has: its row.** The toast need only say what happened and lead there.

### 2. An alert takes the keyboard; a toast does not

In the same sketch the search entry had the keyboard:

| Comes up | Who has the keyboard then |
|---|---|
| a toast | still the search entry |
| an `AdwAlertDialog` with one button | that button |

So with (c), somebody typing "holiday photos" when a ten-minute extraction fails loses the rest of the word, and the space or Return in it may press "Close" on the only text that said why.

### 3. The two apps that show a dialog are in another situation

I read both sources again. Neither dialog comes over a window that somebody is freely using because a job there has *ended*.

- **Files' dialog is a question of a job that has not ended.** `extract_job_on_error` calls `show_skip_dialog`. That goes to `run_dialog`, which pauses the progress, waits on a condition variable for the answer, and then aborts or goes on ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c#L7742)). With a single archive the only answer is "Cancel", but the mechanism is the one for "Skip". We have that too: it is a job's prompt (`0028`), and it stays a dialog.
- **Archive Manager's alert follows a modal dialog.** Outside batch mode its progress dialog is made with `GTK_DIALOG_MODAL` (`create_the_progress_dialog`, [fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L2248)). Once that is up, nobody can be typing into the window. We let people go on working, and that is what makes an alert an interruption.

**A GNOME app does what is proposed here.** Papers, the document viewer, tells an error in a toast with `timeout(20)` and the button "View Details", which presents the reason (`error_message`, [window.rs, 51.0](https://gitlab.gnome.org/GNOME/papers/-/blob/51.0/shell/src/window.rs#L453)). Its details are an alert, because it has no row to show. Disk Usage Analyzer says "Failed to trash file" and "Could not scan folder" in toasts ([baobab-window.vala](https://gitlab.gnome.org/GNOME/baobab/-/blob/main/src/baobab-window.vala)). All of this was read, not run.

### 4. The guidelines point here, with one honest strain

"Error dialogs should be avoided where possible, since they are disruptive. For simple non-critical errors, toasts can be a good alternative." Are ours simple and not critical?

- *Not critical:* there is nothing to decide, and waiting makes nothing worse. The archive is as it was, and the row does not go away by itself.
- *Not always simple:* a full disk has a reason and a remedy. That is what "Details" is for.

## The words

`{act}` cannot be used: the toast needs "extract", and a phrase has only "Extract" in either style. Lowering a letter by rule is what `phrase.rs` refuses to do. "Failed: Extracting “v.zip”" is no sentence, and toast titles "should use the informal heading style" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)).

So the operation declares the whole sentence, "Could not extract “{archive}”." GNOME's plan takes the final full stop away, as it does for every message of one sentence.

- How it ended comes before the name, which is `0057`'s reason. **Seen** in the sketch: with a name of 51 characters, all of it fits at 890 pixels. At 360 pixels "Could not extract “fa…" is left, beside "Details". What is lost is the name, and "Details" gives it back.
- `0057` Deferred 2 expects that some languages will want whole phrases of each operation. This is one.

## What it is in Rust

```rust
// diogenes-ui-model/src/operation.rs: one more word of a job. Required, so no author can forget it.
OperationRuns::AsJob {
    activity: PhraseKey,
    act: PhraseKey,
    /// That it was not done, as a sentence with `{archive}`: "Could not extract “{archive}”.". For a platform that
    /// says so in passing. How it ended comes before the name, since a long name is cut.
    could_not: MessageKey,
    serves: OperationJobServes,
    doubts: OperationJobDoubts,
}

// diogenes-plan/src/gnome.rs
pub struct GnomeJobToastPlan {
    pub completed: PlanLabel,
    pub open_folder: PlanLabel,
    pub folder_not_shown: PlanMessage,
    /// A cancelled job that could not remove what it had made: "Could not remove unfinished files of “{archive}”".
    pub cancelled_and_left_behind: PlanMessage,
    /// How long one stays whose job failed or left something behind.
    pub of_what_went_wrong: GnomeToastStay,
    /// Why so.
    pub because: Because,
}
// GnomeJobPlan gains `could_not: PlanMessage`, beside `act`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeToastStay {
    /// `timeout` 0.
    UntilDismissed,
    Seconds(NonZeroU32),
}

// diogenes-realise-gnome/src/job/words.rs: `toast` answered `None` for three different things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GnomeJobEndTold {
    /// It has no row, and this is all that is said.
    InPassing { title: String },
    /// It has a row, and this leads there.
    LeadsToItsRow { title: String, stay: GnomeToastStay },
    /// Whoever cancelled it knows, and nothing was left behind.
    KnownToWhoeverDidIt,
}
```

`GnomeJobsButton` gains `open_at(JobId)` beside `open`, which today gives the keyboard to the first row. The list of toasts that `take_back` goes through exists already and is searched by `JobId`. It then holds these as well, and is also emptied of a popover's rows when that opens.

A listing that failed with nothing read is told by the page and has no row (`0020` item 5; `GnomeJobsButton::show` leaves it out). By the rule it gets no toast.

## Worked through

**1. The archive has gone.** `v.zip` is open and is deleted; "Extract Here".

| | What the person meets |
|---|---|
| **GNOME** | "Could not extract “v.zip”", "Details", "×". "Details" opens the popover, with the keyboard on "Failed to Extract “v.zip”", the reason and what can be done. "×" or Escape dismisses the toast; the row stays. *Before:* three dots |
| **KDE** | as now: `KMessageBox::error` over the document's window, from `tell_ending` |
| **macOS** (planned) | as planned: the row under the toolbar says it, and stays until it is closed. It is in the window itself, so nothing need lead to it |
| **Windows** (planned) | as planned: the row in the status band, likewise |

**2. The disk fills after ten minutes.** `backup.zip` is being extracted while somebody types into the search of the same window. A second job, `b.zip`, ends well just after.

| | What the person meets |
|---|---|
| **GNOME** | The toast comes and the typing goes on. The success of `b.zip` takes its place for five seconds, then the failure is there again. If another window of the app is in front, the toast is there; "Details" presents the window of `backup.zip` and opens its popover. If none is in front: the notification, as now |
| **KDE** | the box, as now |
| **macOS, Windows** (planned) | the row changes in place, and the typing goes on |

In the second example GNOME now does what the two planned platforms do: the text appears in the window and the keyboard stays where it was.

## What a ruling must decide

1. **(a)**, for the reason in `0030` that is quoted above.
2. **Words, stay, priority:** as above. `0033` amendment 40 ("one after the other") changes: the newest shows first, and one that it displaced comes back.
3. **Window:** the toast in the one in front, since that is where somebody looks. The row in its own.
4. **Cancelled:** plainly, nothing. With something left behind, a toast that leads to the row, because the person believes that all was taken back. Whether what was *done* stays is with the owner, and this does not prejudge it.
5. **Several failures:** a toast each, the newest in front; opening the popover shows all their rows and dismisses all their toasts.
6. **The node** is `GnomeJobToastPlan`, whose rule row then cites this decision and the page on dialogs.

**Why no test found it.** C16 looks at refusals. `gnome_every_end_of_a_job_is_told` looks at whether sentences contain `{archive}` and `{count}`, and never at whether an end has a surface. And the unit test `only_a_plain_success_has_nothing_to_tell` **asserts the fault**: its table expects `(true, false)`, a row and no toast, for a failure.

The new test goes through every `StoreJobEnding` and asserts that *`has_a_row` is true exactly when the end is told by `LeadsToItsRow`*. A second one, in the running app, deletes the archive, extracts, and looks for the toast.

## What it costs

- **One more word for every operation that is a job.** The archiver has four. It is the third such word after `activity` and `act`, and only GNOME uses it now. If the judge finds that too much, one sentence of the platform's, "Something went wrong with “{archive}”", needs no declaration and says less.
- **Something lies over the list until it is dismissed.** In the sketch it hid most of one row near the bottom. The list scrolls, and "×", Escape inside the overlay, "Details" and the popover all remove it.
- **The guidelines call toasts "always transient".** `timeout` 0 strains that word, though libadwaita documents it: "displayed indefinitely until manually dismissed" ([adw-toast.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-toast.c)). The rule row should say that this is a departure, and why: a window can be in front while its owner is getting coffee. After five seconds, or after Papers' twenty, they would come back to three dots, which is the fault we are here to mend.
- **The reason is one press away.** With an alert it is none.
- **A screen reader is told again** when a displaced toast comes back: the overlay announces each one that it shows (read, `gtk_accessible_announce`; not listened to).

## The strongest objections

**"One learns to overlook toasts, since every success has one."** One learns to overlook what goes by itself. This one does not go, begins with "Could not", and has "Details" where a success has "Open Folder". An alert is no surer to be read: the same guidelines say of confirmation dialogs that people "habitually click through" them.

**"The same command fails in two ways, a moment before the job begins or a moment after."** True, and visible. But making both alerts moves the seam and does not remove it: the failure after ten minutes would then come as a dialog nobody asked for. Both have the same heading and the same reason (`0057`); only how they arrive differs.

**"The failure is grave, so it deserves the gravest surface."** A dialog is for what cannot wait. This can: the row waits, and so does the toast. What the person needs is to *know* now and to *read* when they choose.

**"Then mark the button, as Files does."** It could be added, but it is no substitute. Files adds the mark *beside* a toast (`on_progress_info_finished`, [nautilus-progress-indicator.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-progress-indicator.c#L196)), and a coloured button still says neither what failed nor that anything did.

## What I did not check

Our own app was not changed or run for this; the sketch has a toast, a list and a search entry of its own. That "Details" can bring another window to the front was not tried under a Wayland compositor. If one refuses, the popover should open when that window next becomes active.
