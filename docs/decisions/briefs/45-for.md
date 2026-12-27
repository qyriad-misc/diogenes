# Motion 45, brief for: a GNOME heading leaves the auxiliary out

**Summary.** On GNOME, "Extracting “a.zip” Has Failed" should become "Extracting “a.zip” Failed", and its four siblings should lose "Has" and "Was" too, because GNOME's guidelines give exactly this change as their example and leave a notification's title no other form. GNOME's own apps write it: Software's notifications say "Software Updates Failed" and "Software Updates Installed", and eight weeks ago Files rewrote its operation dialogs, extraction's among them, in a commit called "Follow HIG writing style in dialog headings". The change is six strings and one rule row in one platform's table; it touches no type, no other platform and no principle of `0030` or `0051`.

## The proposition, and what I changed in it

> On GNOME a composed heading leaves out the auxiliary verb: "Extracting “a.zip” Failed", "… Cancelled", "… Finished", and "Extracting Failed". The heading for what has no activity is **"Request Not Completed"**. Notification, row and alert keep one text. The toast stays a sentence. The rule cites the page. Only GNOME's table changes. **No conformance check is added.**

| Changed | Why |
|---|---|
| "Not Done" → "Request Not Completed" | "Not Done" follows one line of the guidelines and breaks another on the same page: "do not shorten text to the point of losing meaning". Without a subject it can also be read as "not finished yet". The new words have the form of "Three Documents Updated", a thing and a participle. They fit all that lands there: an open refused because the app is quitting, a mixture of refusals (true also if part was done), and the `mistake` text, which begins "This app was asked for something…" |
| No check, said outright | Question 6; see below |

If the judge prefers "Not Done", nothing else here depends on it.

## Why

### 1. The guideline decides this case

> Headings follow a standard form and do not form complete sentences. In this form, auxillary verbs (such as “have” and “is”) and articles … are omitted. For example, a heading would typically be written as “Three Documents Updated”, as opposed to “Three Documents Have Been Updated”. ([writing style](https://developer.gnome.org/hig/guidelines/writing-style.html), "Heading Style")

Our words are the right-hand example. The page has a second form, a whole sentence, but that one is to "use sentence capitalization". A notification's title is "written in header capitalization" ([notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)), so there the second form is closed. "Has Failed" in capitals is neither of the two.

"Typically" allows exceptions. An exception needs a reason, and `0019` D1 says that a departure is made "individually and visibly", never as "a silent one". `gnome.job.says-what-and-of-what` cites only `0027` and mentions no departure. **So even (c) cannot stand as built**: whoever wins, that row changes. The question is whether it records a reason to depart or complies, and nobody has offered a reason that is about GNOME.

### 2. GNOME's file manager has just made this correction

This is not in the motion, and it corrects what the motion quotes. The motion gives Files' dialog as "There was an error while extracting “%s”." That is Files 51.1. On `main` it is gone.

| | Files 51.1 | `main`, since 2026-10-30 |
|---|---|---|
| extraction failed | "There was an error while extracting “%s”." | "Failed to Extract “%s”" |
| no room | "Not enough free space to extract “%s”" | "Not Enough Free Space to Extract “%s”" |
| copying failed | "Error while copying." | "Failed to Copy Files" |

The commit is [ef962e0e](https://gitlab.gnome.org/GNOME/nautilus/-/commit/ef962e0e5f362d730e56137418f662ab7a4b953e), "file-operations: Follow HIG writing style in dialog headings", merged as [!2195](https://gitlab.gnome.org/GNOME/nautilus/-/merge_requests/2195), whose description links the guidelines' page. So the platform's file manager had sentences for headings, in the very place where we have one, and its maintainers accepted a change whose stated purpose was to follow that page. I did not find it in a release: 51.1 has the old words.

Two things in it do not help me, and I say so:

- **Files chose "Failed to Extract", the form of option (d), and not ours.** See "Objections".
- **It kept an auxiliary where the sense needs it**: "Folder Cannot Be Moved Into Itself", like the guidelines' "Document Cannot Be Found". "Cannot be" carries the meaning. In "Has Failed" and "Was Cancelled" the auxiliary carries only the tense, and a report of an ending is in the past anyway.

### 3. For an ending, the omitted form is what a user meets

In the source of Software's notifications ([gs-update-monitor.c](https://gitlab.gnome.org/GNOME/gnome-software/-/blob/main/src/gs-update-monitor.c), read 2026-12-27), these are arguments of `g_notification_new` or the title passed to it:

- "Software Updates **Failed**"
- "System Upgrade Complete"
- "Software Updates **Installed**", with the body "Important operating system updates **have been** installed."

The last pair is the whole rule in one notification: no auxiliary in the title, the auxiliary in the sentence below. Our design already has that shape, a heading and then `failure_in_words`. Only the heading is in the wrong form.

Settings has "Security Checks Failed" and "Operation Cancelled" in its catalogue (where the second is shown I did not trace). The research found "… Has Failed", "… Was Cancelled" and "… Has Finished" in capitals in none of the catalogues that it read. The two real examples of the mixture, "File Has Changed on Disk" and "System Has Reached End of Life", are not reports of how an operation ended.

`VISION.md`'s test is whether a long-time user can tell. A form that such a user has not met for this purpose is a small tell, and it appears at the moment when they read most closely.

### 4. Our own table already does it

The same file has "Settings Not Saved", "Unfinished Files Left Behind" and "Not Enough Space". The first is a sibling field of "This Was Not Done" in the same struct. Two alerts of one app, from one function in `refusal.rs`, follow opposite rules today, and nothing says that this is meant.

## What it implies in code

No type changes. In `crates/diogenes-idiom-gnome/src/standard.rs`:

```rust
words: GnomeJobWordsRule {
    // …
    rule: GnomeRule::new(
        "gnome.job.says-what-and-of-what",
        "A job is called by what it does and what it does it to, wherever it shows. How it ended is a heading, without an auxiliary verb.",
        "docs/decisions/0027-jobs-outliving-windows.md item 4; \
         https://developer.gnome.org/hig/guidelines/writing-style.html (\"Heading Style\"); \
         https://developer.gnome.org/hig/patterns/feedback/notifications.html (a title has header capitals)",
    ),
},
ended: GnomeJobEndingWords {
    completed: PlanLabel::platform("{activity} “{archive}” Finished"),
    cancelled: PlanLabel::platform("{activity} “{archive}” Cancelled"),
    failed:    PlanLabel::platform("{activity} “{archive}” Failed"),
    // the sentences in between: unchanged
},
// GnomeJobToastPlan::completed: unchanged, "{activity} “{archive}” has finished"
refusals: GnomeRefusalsPlan {
    one:            PlanLabel::platform("{activity} “{archive}” Failed"),   // C16: equal to ended.failed
    same_operation: PlanLabel::platform("{activity} Failed"),
    other:          PlanLabel::platform("Request Not Completed"),
    // …
}
```

Besides that: `REFUSAL`'s citation gets the same page, `plans/gnome/` and the baked plans are written again, and the tests that quote the words change (`refusal.rs`, `resolve_toy.rs`, `against_plan.rs`). C16 stays as it is and does its work: it refuses the change if only one of the pair is made.

An app that disagrees passes `resolve_gnome` a changed `GnomeIdiomRules`, as `0051` section 7 has it.

## Worked examples

### A. "Extract Here" on `holiday.zip`; the disk returns an error halfway

| Platform | Words | Changed? |
|---|---|---|
| **GNOME**, no window active | notification: **Extracting “holiday.zip” Failed**, and the reason as its body | yes |
| **GNOME**, row in the popover | the same title, the reason on the line below, and a close button that a screen reader describes by that title | yes, from the same field |
| **KDE** | no composed ending in its plan; the job's title and KDE's own error | no |
| **macOS** | "Extracting “holiday.zip” Has Failed" | no |
| **Windows** | "Extracting “holiday.zip” has failed" | no |

Had it succeeded with a window active, GNOME's toast would say "Extracting “holiday.zip” has finished", as now. Toasts "should use the informal heading style" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)). Heading and toast then differ in exactly the way in which the guidelines' two forms differ. Today they differ in capitals only.

### B. Forty archives dropped, all refused; and a file opened while the app is quitting

| Platform | Forty refused | Opened while quitting (`refused_while_quitting`, no operation) |
|---|---|---|
| **GNOME** | alert **Extracting Failed**; three lines; "And 37 more." | alert **Request Not Completed**; "This app is quitting. Open it again when it has, and ask once more." |
| **KDE** | message box titled "Extracting", "These were not done:", a list of all | box with KDE's own "Error" |
| **macOS** | "Extracting Has Failed" | "This Was Not Done" |
| **Windows** | "Extracting has failed" | "This was not done" |

Only the GNOME row changes. One cause still has one name there, since the alert of B and the notification of A are the same words.

## The earlier rulings

- **`0030` section 4** ruled a relation: the heading of a refusal is "the words of `GnomeJobEndingWords::failed`". The relation holds and C16 enforces it. The quoted string was the value that the field had then. The record gets an amendment with GNOME's new words.
- **`0051` point 5** ruled that the endings stay composed and stay the platform's, because the sentence "is true of every operation, needs no small letter", and because "Nothing in this motion shows it to be false". All of that is as true of "Extracting “a.zip” Failed". The guideline on auxiliaries was not before that judge, so this is new evidence and not a second hearing. The amendment: "on GNOME without the auxiliary, by 0052" (or whatever number this gets).

## What it costs

1. **"Extracting “a.zip” Cancelled" reads less smoothly than with "Was".** This is the real cost. It is small in practice, by what the code does (read, not run): a cancelled job gets no toast, and it has a row only if it left something behind, with the line that says so beneath. It is told without that only in a notification when no window of ours is active, to somebody who cancelled it themselves.
2. **GNOME and macOS stop sharing these strings.** They were never shared in code: each platform has its own table, which is the point of having four.
3. **An amendment to two records, and rewritten plans.** After a release translators would have to redo the strings as well, so now is the cheapest time.

## Objections

**"The subject is an act, not a thing, so 'has' is needed to find the verb."** The quotation marks close the object and "Failed" is the only word after them. A gerund as the subject of a bare "failed" is ordinary English, and GNOME Web has our very sentence: "Installing the web application ‘%s’ (%s) failed: %s" (an error's text, not a heading). Nobody proposes "has" there. For "Cancelled" the objection is fair, and is cost 1.

**"Then write what Files writes: 'Failed to Extract “a.zip”'."** It is better GNOME, and I do not claim otherwise. But it needs the bare verb of every operation that is a job, a participle for success and a third form for cancelling. `0051` has just decided that no sentence is composed from a verb and deferred the composed endings to the ruling on translation. (a) takes what the guideline asks for and can be had today, and makes (d) neither harder nor less likely. Waiting for (d) would keep a known fault until then.

**"Informal sentences read best (b)."** They cannot be a notification's title, so (b) needs a second text for one cause. That gives up the principle of `0030` to improve its wording. It would also put "Extracting “a.zip” has failed" beside "Not Enough Space" in one app.

**"Text Editor, a core app, has 'File Has Changed on Disk'."** Yes, and the guidelines print that sentence as "File has changed on disk". It is one string against the page's own spelling of it. Files was in a comparable position until October and moved.

**"It is too small for a ruling."** It is small, and it is here because two records quote the words, and `CLAUDE.md` forbids routing around them. The ruling can be as short as the change.

## Answers to "What a ruling must decide"

1. (a).
2. No. `0051` settled who composes and from what, not GNOME's grammar.
3. One text for notification, row and alert. The form that suits the strictest of the three suits all.
4. "Request Not Completed".
5. GNOME's table alone. `0030` section 4 and `0051` point 5 get a line each.
6. **No check.** "Document Cannot Be Found" and "Disable While a Mouse Is Connected" are GNOME's own strings in header capitals, and a word list would have to excuse them, and `0042` section 5 says that "a planner does not inspect English". The citation in the row tells the next author, and the tests that quote the words hold them.

**A finding for another motion.** Apple does have a rule of the kind: "If the title is a complete sentence, use sentence-style capitalization and appropriate ending punctuation. If the title is a sentence fragment, use title-style capitalization, and don't add ending punctuation" ([Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). "Extracting “a.zip” Has Failed" as an alert's title on macOS is a complete sentence in title-style capitals. I ask for nothing about it here. It does mean that "the same as macOS" is no argument for (c).

## What was checked, and what not

2026-12-27. **Fetched and read:** the four pages of GNOME's guidelines that are quoted or used here (writing style, notifications, toasts, dialogs); `nautilus-file-operations.c` at `main` and at 51.1, and the commit between them; `gs-update-monitor.c`; the German catalogues of Software, Settings, Text Editor and Web for the strings named; Apple's page on alerts. **From the motion's research, not checked again:** "Disable While a Mouse Is Connected", and that no catalogue has "… Has Failed" and its like. **In our code:** the strings, C16, `refusal.rs`, and in `job/` when each ending is shown.

**Not done:** the change was not compiled, nothing was run or looked at on any platform, no screen reader was listened to, and no reader was asked how the forms strike them.
