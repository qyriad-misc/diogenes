# Decision 0058: On GNOME a job that failed is told in an alert over its archive's window, and its row stays

## Status

Decided 2026-12-27; litigated (motion 56; briefs `briefs/56-for.md`, `briefs/56-against.md`). The brief against wins: option (c). The judge's own: which ends are told together, the notification when the archive's window is not the one in front, its withdrawal, and what happens to the search somebody was typing.
Amends `0033` section 5, for GNOME alone. Not built yet.

| Point of the motion | Ruling |
|---|---|
| 1. Which option? | (c), an alert, with the guard of `0028` section 5 |
| 2. Words | none new: `ended.failed`, `ended.cancelled`, and `GnomeRefusalsPlan` for several |
| 3. Which window? | that of the job's archive, active or not; if there is none, the one in front |
| 4. A cancelled job | something left behind: the same alert. Nothing left behind: nothing |
| 5. Several at once | failures of one operation that wait in one window are told in one alert |
| 6. Node and test | `GnomeJobNotDonePlan`; section 5 |

## Decision

### 1. How each end is told, on GNOME

| `StoreJobEnding` | In a window | Row |
|---|---|---|
| `Completed`, all three standings | a toast, as `0033` has it | as `0033` has it |
| `Failed` | **the alert** | stays until closed, as now |
| `Cancelled { left_behind: Some }` | **the alert** | stays until closed, as now |
| `Cancelled { left_behind: None }` | nothing: whoever cancelled it knows | none |

This is for the ends that `tell_ends` hears of. A listing that failed for its document is told by the page (`0020` item 5), and that stays.

### 2. The alert

An `AdwAlertDialog` made like that of a refusal:

- **Heading:** `ended.failed` or `ended.cancelled`. **Body:** `GnomeJobEnded::more`, that is, the failure's `what` and `remedy`, or what was left behind. Neither is markup.
- **One response,** `GnomeRefusalsPlan::close`, which Escape presses too. Closing it tells the store nothing. The row stays, so an Escape too many loses nothing.
- **For its first second it takes no answer:** the response is disabled and `can-close` is false. This holds always, not only after a long job.
- **It does not move the focus to its button,** then or later. The focus stays where libadwaita puts it, on the text. So letters, Space and Return that were meant for the search do not close it.
- **When it has closed, whoever was typing in the search goes on where they were:** the cursor is at the end of the text and nothing is selected. Left to GTK, the text comes back selected and the next letter replaces it.

### 3. Where and when

1. **Where:** over the window of the job's document, whether or not that is active. It does not present the window. If the job has no window of its own, over the active window of a scene. If there is none, there is no alert: the notification, the untold row and the `JobsWindow` do it, as `0027` and `0053` have it.
2. **The notification** is sent when no window of a scene is active, as now, **and also** when the alert is over a window that is not the active one. It is withdrawn when the alert that told of its job closes.
3. **Not over another dialog.** While the window has a `visible-dialog`, the end waits, in the order of the ends. When the window has none any more, the next alert comes, from an idle callback and not inside the signal.
4. **What waits in one window is told together** if it is `Failed` and of one operation.
   - Equal ones (same heading, same body) count once.
   - If one is left, it has the form of section 2.
   - If several are left: heading `GnomeRefusalsPlan::same_operation`; a `line` for each, up to `lines`; then `more`.
   - Failures of another operation, and each cancelled job, have an alert of their own, one after the other.
5. **The window closes:** what waits for it is dropped with its rows. **A quit** closes the alert as it closes those of refusals (`close_all`).
6. In a turn, this comes after `prompts.show`. A question that the turn withdraws has then gone, and a new question comes first.

### 4. Types

```rust
// diogenes-plan/src/gnome.rs; GnomeJobPresentationPlan gains `pub not_done: GnomeJobNotDonePlan`

/// The `AdwAlertDialog` that says that a job failed, or was cancelled and left something behind (0058).
/// Its heading is of `GnomeJobEndingWords`. Its button, and the words for several, are of `GnomeRefusalsPlan`: one cause has one form.
pub struct GnomeJobNotDonePlan {
    /// As `GnomeNameTakenPlan::unanswerable_for_ms`, and for the same reason: 1000.
    pub unanswerable_for_ms: u32,
    pub because: Because,            // rule gnome.job.not-done-is-an-alert
}

// diogenes-realise-gnome/src/job/words.rs; replaces `toast() -> Option<String>`

/// How the end of a job comes to somebody who has a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GnomeJobEndTold {
    InAToast { title: String },
    InAnAlert { heading: String, body: String },
    /// It was cancelled and left nothing. Nothing else may be this.
    KnownToWhoeverDidIt,
}
impl GnomeJobWords {
    /// `None` while it runs. No wildcard over `StoreJobEnding`.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub(super) fn told(&self, job: &StoreJobState) -> Option<GnomeJobEndTold>;
}

// diogenes-realise-gnome/src/job/not_done.rs: `GnomeJobsNotDone`, the alerts that are shown and the ends that wait, by window.
// It has `tell`, `leave(window)` and `close_all`, as `GnomeToldRefusals`.
```

The guard is taken out of `GnomeAlert::guarded` into a function that both use. The rule:

- **says** "A job that failed, or left something behind when it was cancelled, is told in an alert over its document's window, and its row stays."
- **cites** this decision; `0028` section 5; <https://developer.gnome.org/hig/patterns/feedback/dialogs.html>, **as a departure**: "should be avoided where possible" and "never … unexpectedly", because nothing of what was asked for was done, and the reason and the remedy do not fit in a toast; Files, Disks and Pika Backup, which do the same.

The documentation of `GnomeJobToastPlan` loses its sentence "One that failed or was cancelled has its row, and no toast" and names `GnomeJobNotDonePlan`.

### 5. Done when

- **A table test** over every `StoreJobEnding`: `KnownToWhoeverDidIt` is the answer to `Cancelled { left_behind: None }` alone, and whatever `has_a_row` is told by a toast or an alert. It replaces the rows of `only_a_plain_success_has_nothing_to_tell` that assert the fault today.
- **Tests with GTK:** waiting behind a dialog; three failures behind one; two equal ones told once; a window that closes with one waiting; the guard.
- **`xtask verify gnome`:** delete the open archive, "Extract Here", and the accessibility tree has the reason **without a press**.
- **Seen and driven by keys** (`tools/headless/keyboard.py`): the alert at 890 and at 360 pixels; one that comes while somebody types in the search, where letters, Space and Return do not close it, Escape does, and the next letters continue the old text; one over a window that is not in front, with its notification sent and then withdrawn.

It is a silent failure, so it is built now, with the review's mends, and not in M4. The builder also puts the facts about Disks, Pika Backup and the focus (below) into `docs/research/gnome.md`.

## Why

**What a failure has to say is a reason and a remedy.** `0030` refused a toast for the same command, refused a moment earlier, on that ground. "Details" does not answer it: it concedes that the toast does not carry the news. The owner's rule for errors is "what happened, to what, and what the user can do". The alert has all three on the screen, and a toast has the first two at best.

**The case for a toast rests on the late failure, and ours hardly come late.** Both briefs argue with a disk that fills after ten minutes. In our engine that job does not fail. An error from the system on one entry is *asked about* (`EntryFailed`, "Skip", "Try Again"), in an alert over that same window. Damaged and taken entries do not fail a job either. What does is mostly found out at the start: the archive has gone or was changed, nobody can read it, the folder cannot be written to. There the alert *is* the "immediate response to a deliberate user action" that the guidelines allow. What is left for later is a worker that dies, or an archive that changes under it. That is rare and grave.

**So the interruption is no new thing.** If "one file could not be extracted" may come over the window in mid-word, "none of it was" may too.

**GNOME's own apps do it, for just this case.** The brief for says that the dialogs of Files and Archive Manager come in another situation, and there it is largely right. It missed two others. *Disks*, a core app, closes its dialog as copying begins, shows the job in its window, and tells a failure whenever it comes in an `AdwAlertDialog` over that window. *Pika Backup*, in GNOME Circle, has our rule nearly word for word: if a window is active, an `AdwAlertDialog`; else a notification. Papers has the toast with "View Details", so a toast is not foreign. But for long jobs that fail, the alert is the idiom.

**A toast that waits is at odds with itself.** At five seconds it is missed. With `timeout` 0 it is no longer what the guidelines call a toast ("always transient"), and `0033` has already ruled that a missing file "cannot be left to one". It would also need new priorities for every other toast, a way to dismiss toasts by row, a popover in another window, and one more word from every author. And a failure that has been put right since would come back after the toast of the success.

**The strongest objection is met in its worse half.** The brief for feared that a Space or Return in the word being typed presses "Close" on the only text that said why. With the guard it does not (measured). What remains is that the letters typed until Escape are lost. That is the price, and the `Because` says so.

**Why the archive's own window though it is not in front.** That is where the person comes back to, and today they find three dots there. A toast "in the window in front, or else a notification" leaves that hole. The notification beside it is for whoever is looking at another window.

**Why another window may have it when the archive's has closed,** though `0030` says of a refusal that it is never put on some other window. A refusal can stand by itself, because it answers a gesture made just now. An end that comes late would then be a new window out of nowhere. `0033` already tells such ends in the window in front, and the heading names the archive.

## What was checked

2026-12-27.

| Claim | Found |
|---|---|
| The guidelines | as quoted by both ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html), [toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html), [notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)). "Always transient" is there, and the motion left it out |
| Files' dialog | yes: an alert, insensitive at first after a long job; its job waits for the answer (`run_dialog`, `extract_job_on_error`, [51.2](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c)). The brief for is right that it is technically a question |
| Archive Manager | the progress dialog is modal and the alert follows it, as the brief for says ([fr-window.c, 44.8](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c)) |
| **"Neither dialog comes over a window that somebody is freely using because a job there has ended"** | true of those two and **not of GNOME.** Disks: `on_create_disk_image_job_completed` calls `gdu_utils_show_error`, an `AdwAlertDialog`; the dialog that began the job was closed when it began ([gdu-create-disk-image-dialog.c](https://gitlab.gnome.org/GNOME/gnome-disk-utility/-/blob/main/src/disks/gdu-create-disk-image-dialog.c), `gduutils.c`, at `18547fba`). Pika Backup: `Message::show_transient_for` ("Only display as dialog if focus and visible", else a notification), which its backup's errors go through (`src/error.rs` in the crate `pika-backup`, at `0f48289e`, [repository](https://gitlab.gnome.org/World/pika-backup)) |
| Papers, Disk Usage Analyzer | toasts, as the brief for says. Papers' has 20 s and "View Details", which opens an alert |
| **"The disk fills after ten minutes" and the job fails** (both briefs) | **not so in our engine.** `ArchiveError::Io` of an entry is `worth_retrying` (`trouble.rs`), and such an entry is asked about (`questions.rs`, `ask_about_failures`). Read, not run |
| libadwaita's queue | as both say, in the source and by experiment. The mixture that the brief for did not run (failure high, success normal): the success is not shown |
| A unit test asserts the fault | yes: `(StoreJobEnding::Failed(failure), true, false)` in `words.rs` |
| Heading, reason and remedy fit in a narrow window | yes: heading of 50 characters, reason and remedy at 360 pixels, with nothing cut |

**By experiment** (Python, GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome`; a sketch and not our app). An alert with the guard came while real keys typed "holiday photo", Return, "zz", Escape into a search entry:

- `close()` during the guard did nothing. After it, the focus was on the alert's text (a `GtkScrolledWindow`), and not on "Close".
- Space, letters and Return after the guard did not close it, with a default response and without one. Escape did.
- The entry had the focus again afterwards. Its text "holi" was replaced by the next letter.

The brief for's "that button has the keyboard" is true only of an alert without the guard.

**Not checked:** our own app; a screen reader; a real GNOME Shell. That the shell shows our notification while another window of ours is active was not seen.

## What the losing side got right

- **The guidelines, read plainly, are on its side** for a late failure: "should be avoided where possible", "never pop up a dialog window unexpectedly". This ruling departs from them knowingly.
- **An alert costs whoever is typing some letters,** and a toast costs nobody anything. For somebody who works on during a long job and does not care that it failed, the toast is better.
- **A failed job has a place for its reason, the row,** and a refusal has none. So `0030`'s argument does not carry over word for word.
- **What the toast would have to be, if it is ever wanted:** "Could not extract “{archive}”" as a whole sentence declared by the operation, `timeout` 0, *every* toast of high priority, "Details" to the row in the window that has it, and dismissed when the popover opens. The strawman without this hides later successes.
- Its rule "what has a row has something in front of it" is the right one to test, and section 5 tests it.

## Consequences for other areas

- **`0033`:** an amendment to section 5: its last bullet, for GNOME, is replaced by section 1 here. Toasts and rows of completed jobs stay.
- **`0030`:** nothing changes for refusals. Its words for several are now used by a second surface; whoever changes them looks at both.
- **`0027` item 4.6 and its amendment 24:** on GNOME the end of such a job is notified of also when another window of ours is in front (section 3.2).
- **`0057` Deferred 1** (sentence style for toasts) stays deferred. No operation declares another word.
- **M5.A, M5.D:** new operations that are jobs get this without doing anything.
- **M5.C:** `open-entry` serves the document, so `tell_ends` does not hear of its end (`serves_the_person`). Its failure would again be a row behind the dots. That package must have it told by this alert.
- **M4:** a job that a program starts on an open archive is no gesture of the person who sits there. M4.B says whether its failure raises this alert.
- **KDE, macOS, Windows:** unchanged.

## Deferred / open

1. **The row after the alert was read.** The dots stay until somebody closes the row. *Settled by* use: if people are seen closing both, closing the alert could put the row away. *Until then:* it stays, since a hasty Escape must lose nothing.
2. **A mark on the "•••" button** while it has an ended job to show, as Files has for two seconds. *Settled by* looking at it with several rows. *Until then:* none; the alert does not need it.
3. **The other questions of a running job have no guard** ("Skip", "Try Again", passwords), and they come in mid-word as this does. *Settled by* the key experiment above, on `entry_failed` in our app. *Until then:* as built.
4. **An archive whose window has closed fails while no window of ours is active, and the notification is not seen.** The next window has the row behind the dots. *Settled by* building the rest of `0053`, which is about just such ends. *Until then:* as `0027` has it.

## Revisit if

- Jobs begin to *fail* late and often, for instance once adding or testing exists, or if a full disk becomes a failure and is no longer asked about. Then the toast above is the first thing to try.
- Somebody complains of an alert that came while they were typing, or closes one unread and misses the reason.
- Files, Disks or Pika Backup move their failures to toasts, or the guidelines say how a long operation's failure is to be told.
- libadwaita gives a guarded alert's button the focus, so that Space or Return closes it.

## Amendments

Nothing above this heading was changed.

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

1. `{archive}` in this record is `{worked_on}` since 0065. The old text stands as history.

### 2026-12-31: by 0070 (built on 2027-01-01: roadmap M3.AN)

M3.AG is built as this record has it; what follows comes after it.

2. **Section 1, the row of `Cancelled { left_behind: None }`,** "nothing: whoever cancelled it knows", holds only if the job left nothing finished either. One that did, or of which nobody can know, is told in a toast with "Open Folder", and its row stays until it is closed. No alert. The old text stands as history.
3. **Sections 1 and 2, a cancelled job that left something unfinished:** the alert and the row stay. The sentence about what was finished, if there is one, comes before that about the unfinished files; and a failure has it after its remedy.
4. **Section 4, `KnownToWhoeverDidIt`,** "It was cancelled and left nothing. Nothing else may be this", reads: "It was cancelled and left nothing, finished or not." It is the answer to `Cancelled` with the standing `Plain`, and to nothing else.
5. **Section 5, the table test,** "`KnownToWhoeverDidIt` is the answer to `Cancelled { left_behind: None }` alone", goes by 4. That whatever `has_a_row` is told by a toast or an alert stands.

### 2026-12-31: as built by M3.AG

6. **It is built,** as section 4 has it, and everything in section 5 is there. "Not built yet" in the Status is history. Amendments 2 to 5, which 0070 brought while this was being built, are not in it: they are M3.AN's. Section 3.4 needed one thing more, the job's name and its operation beside heading and body: `GnomeRefusalsPlan::line` begins with the name.
7. **Section 3.3, a gap filled: an end waits for more than a `visible-dialog`.** The desktop's file dialog, which asks where to extract to, is a window of its own, and libadwaita knows nothing of it. An alert over the window behind it would be read by nobody. So it waits while the shell asks anything in that window (`GnomePrompts::is_asking_in`), as a refusal waits.
8. **Section 3.6, with M3.AD's refusals:** in a turn it comes after `refusals.tell` too. What answers a gesture made just now is shown first, and an end waits behind it as behind any dialog. So the two never lie on each other, whichever comes first.
9. **Section 2, a gap filled: the alert names no default response.** libadwaita gives Return to a default response only where the focus is not on something else, and paints it as suggested. Without one there is nothing that could be pressed by mistake.
10. **Section 3.2, how it was read.** The notification is withdrawn whenever the alert that told of its job goes: by "Close", by Escape, with its window, and by a quit. An end that waited and never had an alert keeps its notification, for nobody has read it.
11. **What ends behind a dialog and is dropped with its window** (section 3.5) is told by nothing but the log and, where it was sent, the notification. And a closed alert tells the store nothing (section 2), so once `0053` writes down what nobody has read, such an end would count as unread and be told a second time by the next window. Both are as ruled here, and M8.Both-b is where they meet.
