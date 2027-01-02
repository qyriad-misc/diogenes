# Decision 0057: On GNOME a heading says first how a job ended, and leaves the auxiliary verb out

## Status

Decided 2026-12-27; litigated (motion 45; briefs `45-for.md`, `45-against.md`). A synthesis. The brief against's words for a failure and for `other` win; both briefs are followed in leaving out the auxiliary. The place of the word in the definition, and the form of the two other endings, are the judge's.
Amends the quoted words of `0030` section 4 and `0051` point 5, for GNOME alone. Built on 2026-12-27 with roadmap M3.Z.

| Point of the motion | Ruling |
|---|---|
| 1. Which form? | (d) for a failure, "Failed to Extract “a.zip”"; "Finished Extracting “a.zip”" and "Cancelled Extracting “a.zip”" for the others |
| 2. Does `0051` point 5 answer it? | no. It ruled who composes the words, not GNOME's grammar |
| 3. One text or two? | one, for notification, row and alert |
| 4. `refusals.other` | "Action Not Performed" |
| 5. Whom does it bind? | the words: GNOME's table alone. The new word of an operation: every definition |
| 6. A check? | none of English. One of structure (section 4) |

## Decision

### 1. The words

In `crates/diogenes-idiom-gnome/src/standard.rs`:

| Field | Was | Is |
|---|---|---|
| `ended.failed`, `refusals.one` | "{activity} “{archive}” Has Failed" | "Failed to {act} “{archive}”" |
| `refusals.same_operation` | "{activity} Has Failed" | "Failed to {act}" |
| `ended.completed` | "{activity} “{archive}” Has Finished" | "Finished {activity} “{archive}”" |
| `ended.cancelled` | "{activity} “{archive}” Was Cancelled" | "Cancelled {activity} “{archive}”" |
| `refusals.other` | "This Was Not Done" | "Action Not Performed" |
| `words.one` (while it runs), `toast.completed`, `settings_not_saved`, the sentences in `ended` | | unchanged |

The rule for these words, `gnome.job.says-what-and-of-what`:

- **says** "A job is called by what it does and what it does it to, wherever it shows. When it has ended, its heading says first how, without an auxiliary verb."
- **cites** `0027` item 4, this decision, and <https://developer.gnome.org/hig/guidelines/writing-style.html> ("Heading Style").

`REFUSAL`'s citation gains this decision.

### 2. What an operation declares

```rust
// diogenes-ui-model/src/operation.rs
OperationRuns::AsJob {
    activity: PhraseKey,      // as it is
    /// The same act as a bare verb: "Extract", where `activity` is "Extracting". For a platform that says what could
    /// not be done: "Failed to Extract “a.zip”". Like `activity` it takes the document's name as its object.
    ///
    /// Not `OperationDeclaration::verb`, which is a button's and need not fit the document: files are added to an
    /// archive by a button "Add", and what failed is not to add the archive.
    act: PhraseKey,
    serves: OperationJobServes,
    doubts: OperationJobDoubts,
}
```

- It is required by its type. No new `DefinitionProblem` is needed; `well_formed` resolves `act` as it does `activity`.
- `OperationDeclaration::verb`, its condition (`VerbMissing`) and `0042` stay as they are. One phrase may serve both.
- **The archiver:** `extract` has `PHRASE_EXTRACT`. Its note to the translator gains: "Also in a heading, after \"Failed to\" and before the archive's name."
  `open`, `open-entry` and `open-anyway` share a new phrase, "Open" / "Open", without an access key, with the note "Verb, in a heading after \"Failed to\" and before a file's name". It is not `PHRASE_OPEN_ENTRY`, which names a command.
- **The other definitions** (gallery, herbarium, the store's test definition, the sketch) say what is true of theirs, for example "Lend" beside "Lending".

### 3. The plan and the realiser

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomeJobPlan {
    pub operation: OperationId,
    pub activity: PlanLabel,
    /// What it failed to do, if it fails: "Extract". In a heading, so without an access key.
    pub act: PlanLabel,
    // …as it is
}
```

- The resolver makes `act` just as it makes `activity`: `PlanLabel { access_key: None, ..self.heading(act) }`. It is in title style, so nobody computes a capital or a small letter.
- `GnomeJobWords::of` and `GnomeRefusalWords::of` hand `fill` both `activity` and `act`. Which heading a refusal gets is chosen as today.
- `undeclared.rs`, `supersede.rs` and the outline treat `act` as they do `activity`. The matcher of `xtask/src/verify/against_plan.rs` learns `{act}`.
- The plans of KDE, macOS and Windows get no field and no other words. The word is in the definition for the day that a rule of theirs wants it.

### 4. What is checked

- **C16**, GNOME: `refusals.one` needs `{act}` and `{archive}`, `same_operation` needs `{act}`. That `one` equals `ended.failed` stays.
- **New, in `gnome_every_end_of_a_job_is_told`:** each of the three endings contains `{archive}`, and what stands before it differs from what stands before it in `job_presentation.one`. The message says why: *"the title of a job that has {ended} begins like that of one that runs, “…”: a long name would hide the difference"*. It compares two texts and reads no English. A test breaks it with "{activity} “{archive}” Failed".
- No check for "Has", "Was" or "Is". The guidelines' own "Document Cannot Be Found" would need an excuse, and a planner does not inspect English (`0042` section 5).

### 5. Who builds it

One small package, before M5.D adds operations that are jobs. Done when: the tests that quote the words are changed (`refusal.rs`, `resolve_toy.rs`, `against_plan.rs`), the plans and baked test plans are written again, the checks of section 4 pass, and on GNOME these were looked at: the alert of a refusal, the row of a failed job, and what the notification server receives for all three endings, one with a name of 50 characters.
The same package corrects `docs/research/gnome-headings-of-endings.md` from "What was checked" below. `docs/milestones/` record what was seen then and are not rewritten.

## Why

**The auxiliary goes; nobody defended it.** GNOME's page gives this very change as its example. The other form it allows, a whole sentence, wants sentence capitals, and a notification's title has header capitals. So (b) would need two texts for one cause, against `0030`.

**(a) mends the grammar and leaves the fault that costs somebody something.** GNOME Shell shows a notification's title on one line and cuts its end. With a name of some thirty characters or more, "Extracting “family-photos-2026-summer-in-portugal-ori…" is then the title of the job that runs, of the one that failed, of the one that finished and of the one that was cancelled. The page on notifications asks that one be "understandable from the title alone".

**That reaches further than the brief against took it.** It conceded the cut title for the other two, as news that can wait. But a failure has a body with the reason. A plain success, and a cancelling that left nothing, have **no body** (`GnomeJobWords::ended`, `more: None`), and the shell's expander opens the body and not the title. There the cut title is all there is, and the person cannot find out that the job is over. So all three put the ending first, and it costs no new word: "Finished" and "Cancelled" go before the `activity` that is there already.

**For a failure, GNOME's own words.** Files corrected this same heading, on extracting, for this same guideline, and wrote "Failed to Extract “%s”". Image Viewer, Document Viewer, Settings, Builder and Pika Backup write "Failed to …" as well. Our user may see Files' dialog and ours over one broken archive.

**`0051` is not contradicted.** It refused sentences put together from an operation's word, because a sentence about a disk belongs to no operation and because somebody would have to make a small letter. It left the headings of endings composed. Here as many texts are composed as before, in the same places, each from one whole declared word and a name, and no letter is changed.

**Why not `verb`, as the brief against has it.** It fits "Extract" and "Open" and fails on the next operation. The button that ends a gathering says what is done to the *files*, and the heading what was done to the *document*: "Add" is right on the button and "Failed to Add “a.zip”" is false. `activity` already has to take the document as its object (`0051` section 1), so its bare verb belongs beside it. Being required by the type it also needs no diagnostic, and `0042` need not be reopened.

**"Action Not Performed".** "Not Done" can be read as "not done yet", and leaves out what is spoken of, which the guideline never asks. "Request Not Completed" is sound, but somebody who flips a locked switch has made no request that they know of. The chosen words are true of every case that lands there: an open while the app quits, a locked setting, a mixture, a mistake of ours.

## What was checked

2026-12-27.

| Claim | Found |
|---|---|
| The guidelines on headings and titles | as both briefs quote them ([writing style](https://developer.gnome.org/hig/guidelines/writing-style.html), [notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)) |
| Files' commit | as both say: [ef962e0e](https://gitlab.gnome.org/GNOME/nautilus/-/commit/ef962e0e5f362d730e56137418f662ab7a4b953e), 2026-10-30, "Follow HIG writing style in dialog headings"; "Failed to Extract “%s”" is on `main` and is the heading of its dialog. In no release: 51.1 and 51.2 have the old sentence |
| Software's notifications | "Software Updates Failed", "System Upgrade Complete", "Software Updates Installed" are titles ([gs-update-monitor.c](https://gitlab.gnome.org/GNOME/gnome-software/-/blob/main/src/gs-update-monitor.c)). In each a *thing* comes first. The same file has "Failed To Update" as a title |
| No GNOME app writes gerund, object, "Failed" as a heading | **not so.** Pika Backup (GNOME Circle) has "Reclaiming Free Space Failed" as the main text of an error message ([execution.rs](https://gitlab.gnome.org/World/pika-backup/-/blob/main/src/widget/detail/backup/execution.rs)). Neither brief had it. It has no quoted name, and the same app has "Failed to Mount" and five more of that form |
| "Finished …ing" with a name | Web: "Finished downloading %s", in the notification that a download has ended (its body; the title is "Download finished") ([ephy-download.c](https://gitlab.gnome.org/GNOME/epiphany/-/blob/main/embed/ephy-download.c)). Software has "Stopped Receiving Updates" |
| "Cancelled …ing" | **found nowhere.** Settings' "Operation Cancelled" and "Action Cancelled" are texts for errors of mobile broadband |
| The shell cuts the title | yes, at 51.0 and `main`: a plain `St.Label` ([messageList.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/messageList.js)), which has `PANGO_ELLIPSIZE_END` ([st-label.c](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/st/st-label.c)). The expander looks at the body and the buttons only |
| The banner's width | 34 em ([_notifications.scss](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/data/theme/gnome-shell-sass/widgets/_notifications.scss)) at 11 pt. The 425 pixels for the title are the brief against's reckoning, and plausible from the paddings and the 48-pixel icon |
| The title of (a) is 532 pixels wide | yes, in Inter Bold; "Extracting “…”" alone is 486 |

**In the code** (read): `say_ended` sends the ending as the title and `more` as the body, for each planned job that ends while no window is active. `extract` is the only operation of the archiver with a `verb`. The refusal of an open while quitting has no operation, and so no `activity`.

**By experiment:** the running title and six endings, with "a.zip" and with a name of 50 characters, in a GTK 4.24.1 / libadwaita 1.10 window under `tools/headless-run --desktop gnome`, on one line of 425 pixels and wrapped in 320. **A replica: neither our app nor GNOME Shell.** With the long name the running title and the three of (a)'s form are the same to the last letter. With the ending first all differ at the first word, on one line and wrapped.

**Not checked:** the types were not compiled. No real shell showed a notification, no screen reader was listened to, and nobody was asked how the words strike them.

## What the losing side got right

- **(a) is six strings and no type.** This costs every author one more word for each job. If `act` proves a burden, (a)'s words with the ending first, "Failed: Extracting “a.zip”" for instance, need none.
- "Extracting “a.zip” Failed" is ordinary English, has a relative in Web and one in Pika Backup, and names the job by the words that its row had while it ran. A person who looks for "Extracting…" in a list finds it more easily.
- One gerund for running and all endings translates as one pattern. Now there are two.
- "Request Not Completed" is true also if part of the thing was done. "Action Not Performed" is less clearly so.
- **"Cancelled Extracting" is the weakest wording here.** Both briefs would have kept "Extracting “a.zip” Cancelled". English does not usually put a gerund after "cancel", and no example was found. It was preferred because the other cannot be told from a running job when it is cut, and because the button says "Cancel" and the row "Cancelling…". "Stopped Extracting “a.zip”" is better English, and does not say who stopped it.

## Consequences for other areas

- **`0030` section 4** gets an amendment: on GNOME `one` is "Failed to {act} “{archive}”", `same_operation` "Failed to {act}", `other` "Action Not Performed". Its principle, one name for one cause, stands. macOS and Windows keep the words that it quotes.
- **`0051` point 5** gets one: composed and the platform's, as ruled; on GNOME in the words of this decision. Section 1 gains `act` beside `activity`.
- **M5.A, M5.D:** each new operation that is a job answers `act` and `activity` with the *archive* as their object. For adding, that is "Update" and "Updating", or another pair, and not "Add" and "Adding".
- **M5.C:** a failed `open-entry` says "Failed to Open “a.zip”" and names the archive, not the file in it. That is so today as well, and is for that package.
- **M8:** nothing changes for macOS and Windows but one more required word in the definition.
- **Any new GNOME text about how a job ended** begins with how.

## Deferred / open

1. **The toast** has the same fault: libadwaita cuts its title at the end too, and "Extracting “family-photos…" may be all that shows, though beside "Open Folder". "Finished extracting “a.zip”" needs the `activity` in its sentence style, which the plan does not carry. *Settled by* looking at the toast of a long name in a narrow window. *Until then:* as built.
2. **Translation.** "Failed to {act}" needs an infinitive and "{activity}" a gerund in front of a name, and some languages will want whole phrases of each operation. *Settled by* the ruling on translation (`0002` Deferred 3, `0051` Deferred 3). *Until then:* composed.
3. **macOS.** Apple asks for sentence capitals and a full stop where an alert's title is a complete sentence ([Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts), as the brief for found), and "Extracting “a.zip” Has Failed" is one in title capitals. *Settled by* a motion of its own, before M8.Mac-d. *Until then:* as built.

## Revisit if

- Files' new wording is withdrawn or changed before GNOME 52, or its running status and its failure take another form.
- GNOME Shell wraps a notification's title or opens it with the body. Then the strongest reason against "Extracting “a.zip” Cancelled" is gone.
- Somebody who reads "Cancelled Extracting “a.zip”" stumbles, or takes it for something other than what they did. Try "Stopped Extracting" first.
- An operation turns up whose `act` cannot take the document's name as its object.
- A second platform wants the bare verb and finds that `act` does not fit it.

## Amendments

### 2026-12-27: by M3.Z, which built it

All of it is built. 1 is a change of form, 2 fills a gap; neither departs from the ruling.

1. **Section 1, what the rule says.** What a rule says is one sentence, which a test holds (`every_row_says_what_it_does_in_one_sentence`). So: "A job is called by what it does and what it does it to, wherever it shows, and once it has ended its heading says first how, without an auxiliary verb."
2. **Section 3, `supersede.rs`: one label cannot be both words.** `GnomeOverrideChange::Relabel` of an operation used to change its `activity`. Put into both places it would give "Failed to Extracting", and put into one it would leave a job with two unrelated names. So a job is relabelled by
   `RelabelJob { activity, act }`, and `Relabel` of an operation is refused with a diagnostic that says so. No app did it.

### 2026-12-27: by 0059 (built by M3.AH)

3. **Section 3, the last item, for KDE:** its plan gets `KdeJobPlan::act` too, and an override `RelabelJob`, as GNOME's has by amendment 2. macOS and Windows get no field, as ruled. The old text stands as history.

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

4. `{archive}` in this record is `{worked_on}` since 0065. The old text stands as history.
