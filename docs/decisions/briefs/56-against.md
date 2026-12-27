# Brief against motion 56's proposition (a)

**Summary.** The proposition is right that a failure may not be silent, but it puts "nothing was extracted" on the surface that is made to be missed, and then makes that surface permanent, which GNOME's guidelines say a toast never is and which holds back every later toast in the window.
I champion **(c), with rules: a failed job is told in the alert that `0030` already gives a refusal, over the window of the job's own document; it takes no key for its first second, waits while another dialog is open there, and tells several failures together; the row stays behind it.**
It gives the reason and the remedy at once, uses words, dialog and guard that exist, and makes the same failed "Extract Here" look the same whether it fails just before or just after a job begins.

## What the proposition gets right

- The gap is real: `GnomeJobWords::toast` answers `None` for a failure, and `tell_ends` never falls back to anything else while a window is active. The last line of `0033` section 5 has to be amended.
- The row stays until somebody closes it. I keep that.
- The guidelines do say that error dialogs "should be avoided where possible, since they are disruptive", and offer toasts "for simple non-critical errors" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). That is the best argument for (a), and I answer it below.
- A plain cancelling needs nothing. (b) and (d) are worse than either (a) or (c).

## 1. A toast that does not go is no toast

The proposition sees that five seconds are too few for this news, and sets `timeout` to 0. The page on toasts says: "They are **always transient** and user dismissible", and "best suited to communicating individual events, as opposed to ongoing states" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)). The motion quotes the second sentence and not the first.
`0033` read it as I do, in its "Why": "Toasts are “always transient”, so a missing file cannot be left to one". If one missing file cannot, all of them cannot.
libadwaita allows 0, so this is no misuse of the API. But the proposition cannot take its authority from the guidelines ("the page's own words") and then use the pattern in a way that the page rules out.

It also breaks the toasts we have. An `AdwToastOverlay` shows one at a time. While one is shown, a new one of normal priority goes to the tail of a queue (`g_queue_push_tail` in `adw_toast_overlay_add_toast`), and the next is taken out only when the shown one is dismissed (`dismissed_cb`) ([adw-toast-overlay.c, 1.10.0](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-toast-overlay.c)).
Ours are all of normal priority (`job/toast.rs`, `job/folder.rs`). So one unread failure holds back every success, every "2 items were left out", and "the folder could not be shown", for as long as it stands there.

Without `timeout` 0 it is a toast that goes after five seconds, in the place and shape of the one that every success has. Then the motion's own objection holds: it is what one learns to overlook. **The proposition has to choose between being missed and being in the way.**

## 2. These errors are not "simple" and "non-critical"

The guidelines' offer has two conditions. The failures that a job has are in `crates/diogenes-job-proto/src/failure.rs`: the archive was changed by something else, writing failed, a folder could not be created, no backend accepts the archive, the worker died. After each, what the person asked for was not done, or not all of it.

Nor are they simple. `JobFailure` has a `what` and mostly a `remedy`, as in "The archive has been changed by something else since it was opened, so nothing more was done with it.", with the advice to open it anew. `0030` had this guideline before it and ruled on exactly that: a toast wants "a short and simple title", "and ours is a reason and a remedy".
`0033` repeats: "A refusal is still not a toast". The proposition has to say why the same kind of sentence fits when it comes a second later.

"Details" does not answer it. It concedes that the toast does not carry the news, and puts it behind a press, in a popover. What is on the screen is one line, cut at its end if there is no room (`docs/research/gnome.md` §17). A screen reader is told "A toast appeared: %s, has a button: %s", the title and the button (`show_toast`, same file), and neither reason nor remedy.

## 3. "Unexpectedly" was already decided, by us and by Files

The serious objection to (c) is: "Never pop up a dialog window unexpectedly. They should only ever be displayed in immediate response to a deliberate user action."

1. **In the case that raised this motion it is immediate.** The archive is gone, somebody presses "Extract Here", and it fails at once. That *is* the response to what they did.
2. **For a late failure our jobs do this already.** A running job asks about a taken name or a damaged entry in an `AdwAlertDialog` over its document's window, minutes in, perhaps while somebody types. `0028` section 5 met that danger and mended it for the taken name: for its first second the dialog takes no answer, neither by a button nor by Escape, "since our questions always come while something else goes on".
   It cannot be that "one file could not be extracted, skip it?" may interrupt and "none of it was extracted" may not.
3. **Files came to the same end.** 51.2 puts a failed extraction in an `AdwAlertDialog` over the window, and makes it insensitive at first if the job was a long one (`extract_job_on_error`, `run_dialog`, [nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c#L7742)).
   This is no relic: on 2026-10-30 its heading was rewritten *to follow the guidelines*, as "Failed to Extract “%s”", and it stayed a dialog ([ef962e0e](https://gitlab.gnome.org/GNOME/nautilus/-/commit/ef962e0e5f362d730e56137418f662ab7a4b953e)). `0057` took our heading from that very dialog. Archive Manager shows a dialog too.
4. **It pops up over nobody else's work.** An `AdwAlertDialog` with a parent is drawn inside that window. Whoever is in another app sees nothing of it until they come back.

What is left is a real cost, and the `Because` should state it: letters that somebody types into the search when a job fails do not arrive until the alert is closed. A failure is rare, and is the one end after which going on as if nothing had happened is a mistake.

## 4. Where the proposition goes wrong

**A. GNOME: the disk is full, and the second try succeeds.** "photos.zip" fails for want of space; the remedy that we have for it is "Free some space, or choose another disk."
*Proposition:* a toast "Failed to extract “photos.zip”" stands until dismissed. The person sees it, does not think of dismissing it, makes room in Files, comes back and presses "Extract Here" again. It works. The new toast, with "Open Folder", is queued behind the old one. The window says "Failed to extract “photos.zip”" over an extraction that has just succeeded, and says nothing of the success.
*Alternative:* the alert was closed before anything else could be done in that window, and the success has its toast at once.

**B. GNOME: the person looks away for a moment.** A large archive on a USB disk is being extracted. The person switches to Files to see whether something has arrived, and the disk is pulled out.
*Proposition:* no window of ours is active, so "the notification says it, as now". With Do Not Disturb there is no banner. They come back to the archive's window, and it shows "•••" and nothing else: **the very picture that this motion was raised about**, `gnome-failed-and-nothing-says-so.png`. (a) mends it only for whoever happened to have the window active at that instant.
*Alternative:* the alert is in the archive's window whether or not that is active, so it is what they find. The notification is sent besides. This is also what the guidelines ask: "The app window should independently communicate all the information contained in notifications" ([notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)).

**C. GNOME, a 360-pixel window, a folder that may not be written to.** `family-photos-2026-summer-in-portugal-originals.zip`, "Extract Here".
*Proposition:* one line with a button beside it has room for "Failed to extract" and the beginning of the name. Why, and what to do, need a press and a popover.
*Alternative:* the heading wraps, and reason and remedy stand under it. Had the same command been refused before the job began, the person would have seen this same dialog (`gnome-refused-heading.png`).

## 5. The alternative

**Rules.** `0033` section 5, for GNOME:

| End | Told by |
|---|---|
| done, in all three standings | a toast, as ruled |
| failed | **the alert**, and the row |
| cancelled, something left behind | **the alert**, headed `ended.cancelled`, and the row |
| cancelled, nothing left behind | nothing |

- **Where:** over the window of the job's document, active or not. It does not present that window. If that window has closed and another of ours is in front, over that one; the heading names the archive. If there is neither, the notification and the untold row, as `0027` has it.
  So with a second archive in front, the alert waits in its own window: told late, but never in the wrong place and never lost. The dots are the hint until then.
- **Not over another dialog:** while the window has a visible dialog (a question, Properties, Preferences), it waits until that has closed.
- **Several:** those that fail while one waits or is shown in the same window wait too, and are told *together* in the next. `GnomeRefusalsPlan` has the form for it: `same_operation`, a `line` for each, three at most, "And {count} more." Three archives that fail at once in one window give one alert, or two if the first is already open.
- **The row stays,** so that a hasty Escape loses nothing.
- **A notification** is sent as now if no window is in front.

**Types.** No new phrase and no new form of a verb, so `0057` Deferred 1 stays deferred. (a) would need words in sentence style now, for every operation that is a job.

```rust
// diogenes-plan/src/gnome.rs; GnomeJobPresentationPlan gains `pub failure: GnomeJobFailurePlan`

/// The `AdwAlertDialog` that says that a job did not do what it was started for. Its heading is `GnomeJobEndingWords::failed`, its body the
/// failure's `what` and `remedy`. Of several: the words of `GnomeRefusalsPlan`, so that one cause does not have two forms.
pub struct GnomeJobFailurePlan {
    /// As `GnomeNameTakenPlan::unanswerable_for_ms`, for the same reason: 1000. It may come under the hands of somebody who types.
    pub unanswerable_for_ms: u32,
    /// Why an alert, against "should be avoided where possible"; and what it costs.
    pub because: Because,           // rule gnome.job.failure-is-an-alert
}
```

```rust
// diogenes-realise-gnome/src/job/words.rs

/// By which means the end of a job comes to a person who has a window open.
pub(super) enum GnomeJobEndTold { Toast { title: String }, Alert(GnomeJobFailed), NothingToTell }

impl GnomeJobWords {
    /// The only place that decides it. `NothingToTell` is for a cancelling that left nothing, and for nothing else.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub(super) fn told(&self, job: &StoreJobState, ending: &StoreJobEnding) -> GnomeJobEndTold {
        match ending {
            StoreJobEnding::Completed { .. } => /* the toast, as today */,
            StoreJobEnding::Failed(failure) => /* Alert */,
            StoreJobEnding::Cancelled { left_behind: Some(left) } => /* Alert */,
            StoreJobEnding::Cancelled { left_behind: None } => GnomeJobEndTold::NothingToTell,
        }
    }
}

// job/failed.rs: the failures that nobody has read yet, by window. Closing one, or another dialog going, shows what waits.
pub(super) struct GnomeFailedJobs { waiting: Rc<RefCell<Vec<(GnomeFailedOver, Vec<JobId>)>>> }
```

The dialog is built as `refusal.rs` builds one, and the guard is `GnomeAlert::guard` in `prompt/alert.rs`, which closes the way for buttons and Escape alike. Both exist and are tested.

**The test.** `gnome_every_end_of_a_job_is_told` did not find this because it checks *words*: that each heading names the archive, and does not begin like that of a running job. `ended.failed` has words, and the row uses them. Nothing asks whether they reach anybody.
Two things hold it now: `told` has an `Option`-free answer and no wildcard, and a table test over every `StoreJobEnding` says that `NothingToTell` is the answer to one row alone. In `xtask verify gnome`: delete the open archive, "Extract Here", and the accessibility tree must have the reason *without a press*.

## 6. The other platforms

KDE tells a failure in a `KMessageBox::error` over the document's window. With (c) GNOME follows its own two apps for this and is no quieter than its peer. macOS and Windows keep the row in the window itself, and are not touched.

## What would change my mind

If failures were common, or came in dozens over minutes, an alert would be worse than a toast. Neither holds: a damaged or taken *entry* is asked about or left out and does not fail the job. The one other case for (a) is a person who works on in the window during a long job and does not care that it failed. I do not think that it outweighs one who believes that their files were extracted and deletes the archive.

**Not checked:** Files, Archive Manager and libadwaita's queue were read and not run (tags 51.2, 44.8, 1.10.0). How the alert looks at 360 pixels with this heading was not tried.
