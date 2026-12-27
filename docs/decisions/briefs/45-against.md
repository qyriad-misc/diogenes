# Brief against motion 45's proposition (a)

**Summary.** The proposition is right that "Has" must go, but it mends the grammar and keeps the wrong sentence: "Extracting “a.zip” Failed" is a heading that no GNOME app of those read writes, puts the news last, and is harder to parse than what it replaces.
On 2026-10-30 Files mended this same heading, for this same guideline, and what it chose is "Failed to Extract “%s”".
I champion **(e): a failure is told by the verb, "Failed to {verb} “{archive}”"; the two endings that are no failure take the proposition's form; and `other` says "Action Not Performed"**. It needs one word for each job, a word that `0042` already has a field and a condition for.

## What the proposition gets right

- As built is wrong on GNOME. The guidelines say that headings "do not form complete sentences" and leave auxiliaries out ([writing style](https://developer.gnome.org/hig/guidelines/writing-style.html)), and a notification's title is in header capitalization ([notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)). I do not defend (c), nor (b), which would need a second spelling for the notification.
- `0051` point 5 does not settle this. It weighed who composes the words, and says that "nothing *in this motion*" shows them false. GNOME's grammar was not before it.
- The toast stays, and only GNOME's rule table changes.
- `0030`'s principle, one name for one cause, stands. (e) keeps it, and C16 with it.

## New evidence: Files has made this very repair

The motion quotes Files' dialog as "There was an error while extracting “%s”." That is true of the releases: I found it in the tags 50.0, 51.1 and 51.2. It is no longer true of `main` (52.alpha). Commit
[`ef962e0e`](https://gitlab.gnome.org/GNOME/nautilus/-/commit/ef962e0e5f362d730e56137418f662ab7a4b953e), 2026-10-30, has the title **"file-operations: Follow HIG writing style in dialog headings"**. From its diff:

| Before | After |
|---|---|
| "There was an error while extracting “%s”." | **"Failed to Extract “%s”"** |
| "Error while copying." | "Failed to Copy Files" |
| "Error while moving “%s”." | "Failed to Move “%s”" |
| "There was an error while compressing files." | "Failed to Compress Files" |
| "Not enough free space to extract “%s”" | "Not Enough Free Space to Extract “%s”" |
| "You cannot move a folder into itself." | "Folder Cannot Be Moved Into Itself" |

This is not in a release yet. But it is GNOME's own file manager, on extracting an archive, applying the page that the proposition cites, and it did not arrive at the proposition's form. It had the gerund at hand: "Extracting “%s”" is its running status in the same file
([`nautilus-file-operations.c`](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c), 7265 and 7402).

It is not alone. The motion's research has "Failed to Edit Image" and "Failed to Save Image" (Loupe), "Failed to Print Document" and "Unable to Open Document" (Papers), and "Could Not Open File" (Text Editor).

**What the proposition's own examples show.** "Software Updates Failed", "Security Checks Failed", "Operation Cancelled", "System Upgrade Complete": each has a *thing* before the participle, as "Three Documents Updated" has. None has a gerund with a quoted object. The one string of that build that was found is Web's "Installing the web application ‘%s’ (%s) failed: %s", which the research calls "an error's text and no heading".
So "what Software and Settings write" supports leaving out "has". It does not support "Extracting “a.zip” Failed".

## Where the proposition goes wrong

### 1. GNOME Shell: a long name eats the failure

The archiver has no window left, and extracting `family-photos-2026-summer-in-portugal-originals.zip` fails. `say_ended` (`job/notification.rs`) sends a notification whose title is the whole of `ended.failed`.

GNOME Shell shows that title in a plain `St.Label` ([`messageList.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/messageList.js), 530), and an `St.Label` cuts at the **end** ([`st-label.c`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/st/st-label.c), 331: `PANGO_ELLIPSIZE_END`). Expanding the message animates its body and its buttons, not its title. A banner is 34 em wide
([`_notifications.scss`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/data/theme/gnome-shell-sass/widgets/_notifications.scss)), which at 11 pt I reckon to leave about 425 pixels beside the icon. In Inter Bold at that size, (a)'s title measures 532.

| | What the person sees, about |
|---|---|
| (a) | **Extracting “family-photos-2026-summer-in-portugal…** |
| the notification of the *running* job, which this one replaces | **Extracting “family-photos-2026-summer-in-portugal…** |
| (e) | **Failed to Extract “family-photos-2026-summer-in-por…** |

The guideline asks that a notification be "understandable from the title alone". Under (a) the title of a failure is then the title of a job that is going well. As built has this fault too, so (a) does not bring it in; it is asked to rule on these very words and leaves it there.
*(Widths by calculation, with Inter for the shell's font. Not seen in a running shell.)*

### 2. GNOME, the jobs popover and the alert: the news comes last

`GnomeJobRow::show` sets the row's name to "Extracting “a.zip”" while the job runs and to the ending afterwards. Under (a) the two differ by one word at the far end, after a name that wraps in a row of 360 pixels. A screen reader says "Extracting", then the whole file name, and only then that it failed.
As built has at least "Has" to mark where the name ends and the verb begins. (a) takes that away and puts nothing in its place, which is the motion's own strongest objection to it.
In (e) the first word is the news, and it differs from the running row at once. "Failed to" cannot be misread as something still going on.

### 3. GNOME, the settings page: "Not Done"

An administrator has locked `folders-first`; the person changes it all the same. The report has no `activity` and is not `NotKept`, so its heading is `refusals.other` (`refusal.rs`, the test `of_a_setting_that_holds_…`). Under (a) the alert is headed **"Not Done"**.
In English that is also what one says of something still under way: "not done yet". Leaving out "This Was" removed the subject along with the auxiliary. The guideline omits auxiliaries and articles, and never the thing spoken of: "Three Documents Updated", our own "Settings Not Saved".
"Action Not Performed" has a subject, is true of every refusal that reaches this arm, and has File Roller's "Extraction not performed" as its nearest relative.

### 4. Side by side with Files

The same broken archive is opened from Files' "Extract" and from ours. From GNOME 52, if `main` ships as it is, Files says "Failed to Extract “a.zip”" and we say "Extracting “a.zip” Failed". `VISION.md` asks whether a long-time user could tell. Here they could, on the operation that this app exists for.

## The alternative

### The words

| Field | (e) | For comparison, (a) |
|---|---|---|
| `ended.failed`, `refusals.one` | "Failed to {verb} “{archive}”" | "{activity} “{archive}” Failed" |
| `refusals.same_operation` | "Failed to {verb}" | "{activity} Failed" |
| `refusals.other` | "Action Not Performed" | "Not Done" |
| `ended.cancelled` | "{activity} “{archive}” Cancelled" | the same |
| `ended.completed` | "{activity} “{archive}” Finished" | the same |
| `toast.completed` | as built | the same |

**Why the last two are left to (a).** Files says "Extracted “%s”", which needs a participle that no operation declares, and the verb cannot give it. For these two the price is small: whoever cancelled knows it, and "Finished" is good news that may be read late. The cut title of point 1 remains for them, and I concede it. A failure is the one ending that must be understood at first sight.

### The types

`0042` made `verb` optional because only a gathering dialog read it, and wrote the condition under which that ends: "Something other than a gathering dialog needs the bare verb. Then it is required." This is that case, and only for jobs:

```rust
// diogenes-ui-model/src/operation.rs
pub struct OperationDeclaration {
    /// The bare verb, "Extract": for the button that finishes what an action began by asking,
    /// and where a platform says what could not be done: "Failed to Extract “a.zip”" (motion 45).
    ///
    /// An operation that runs as a job does not compile without it.
    pub verb: Option<PhraseKey>,
    // …as it is
}

// diogenes-ui-model/src/problem.rs, beside `VerbMissing`
/// It runs as a job, may fail, and has no word for what it then failed to do.
JobVerbMissing { operation: OperationId },

// diogenes-plan/src/gnome.rs
pub struct GnomeJobPlan {
    /// What it is called while it runs: "Extracting".
    pub activity: PlanLabel,
    /// What it failed to do, if it fails: "Extract". Without an access key, since it stands in a heading.
    pub verb: PlanLabel,
    // …as it is
}

// diogenes-idiom-gnome/src/standard.rs
failed: PlanLabel::platform("Failed to {verb} “{archive}”"),       // GnomeJobEndingWords
one: PlanLabel::platform("Failed to {verb} “{archive}”"),          // GnomeRefusalsPlan; C16 holds them equal, as today
same_operation: PlanLabel::platform("Failed to {verb}"),
other: PlanLabel::platform("Action Not Performed"),
```

- `GnomeJobWords::of` and `GnomeRefusalWords::of` pass `verb` to `fill` as they pass `activity`. C16 asks these three texts for `{verb}` where it now asks for `{activity}`.
- **The archiver:** `extract` has its verb already. `open`, `open-entry` and `open-anyway` share one new phrase, "Open". That is all an author writes.
- **The capital is right without computing anything.** The heading is in header capitalization and the verb is planned in title style, which `0002` D8.1 has written out. Nobody makes a small letter, which is what `0051` forbids.
- **KDE, macOS and Windows** keep their words. Their plans do not carry `verb` for this until a rule of theirs wants it.
- The rule `gnome.job.says-what-and-of-what` cites the writing-style page and Files' commit.

### The objections

**"`0051` has just decided that nothing is composed from a verb."** It decided that no *sentence* of the question about room is composed, because a sentence about a disk belongs to no operation. In the same table it let the composed endings stand until the ruling on translation. (e) composes exactly as many texts as today, in the same places, from the same two kinds of argument, with another declared word in the slot. I do ask that `0051` point 5 and `0030` section 4 be amended in their example, as (a) must ask too, and `0042`'s "for nothing else" with them.

**"It will translate badly."** Yes, and so does what it replaces: a language that must inflect the verb after "failed to" must also inflect the gerund before a name. The motion says that all its forms are equally bad here. (e) makes the later ruling no harder: once each operation has whole translated phrases (`0030` Deferred 1, `not_done`), "Failed to Extract “{archive}”" is the English one would write there, and (a)'s is not.

**"It costs more than (a)."** One required phrase for each kind of job, one field in one plan, one diagnostic. (a) is only strings. But both change the same tests and baked plans, and doing (a) now and (e) afterwards changes them twice. Before a release no translator pays for either.

**"The row's name changes when it fails."** It does today, by its ending. (e) puts the change where it is seen.

## What a ruling would say

1. (e), for the failure; the form of (a) for the other two endings.
2. `0051` point 5 does not answer the motion. Its example is no longer the spelling on GNOME.
3. Notification, row and alert keep one text.
4. `refusals.other`: "Action Not Performed".
5. It binds GNOME's table. The model's requirement that a job has a verb binds every definition.
6. No conformance check for "Has" and "Was". It would inspect English, and it would call the guidelines' own "Document Cannot **Be** Found" into doubt the day somebody added "Be".

If the judge will not touch the model for this, the least that should be taken from this brief is the word for `other`, and a line under "Deferred" that names Files' commit, so that (a) is not recorded as what GNOME's apps do.

## Not checked

The types were not compiled and no dialog or notification was looked at. Files' new words were read in the source of `main`, not in a release, and may change before one. Whether each of Loupe's and Papers' strings is shown as a heading is taken from the motion's research, which takes it from their capitals. Neither (a) nor (e) mends that a failed `open-entry` would name the archive and not the file in it; that is for M5.
