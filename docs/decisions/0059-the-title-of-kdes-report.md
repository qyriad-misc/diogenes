# Decision 0059: On KDE a box about a job is titled with what came of it, and the report with what is in it

## Status

Decided 2026-12-27; litigated (motion 58; briefs `briefs/58-for.md`, `briefs/58-against.md`). A synthesis. The brief against wins the failure, the refusal and what a cancelled job left behind; the brief for wins the report, which has one title however it comes. The case of an archive without a name, and the one place for the failure's title, are the judge's.
Amends `0033` amendment 24, `0030` section 4 (the clause on `KdeRefusalsPlan::title`) and `0057` section 3 (the last item, for KDE). Built on 2026-12-31 with roadmap M3.AH.

| Point of the motion | Ruling |
|---|---|
| 1. Which titles? | the table in section 1. The refusals of `0030` go with the failure |
| 2. Who says "KDE's own title"? | the plan's documentation, and a named variant in the toolkit crate in place of `""`. No field: it is left for one case, in which there is nothing of ours to say |
| 3. The amendments | section 5 |

## Decision

### 1. The words

| The box | Title | If the archive has no name that may be shown |
|---|---|---|
| a job failed | "Could Not {act} {archive}" | "Could Not {act}" |
| one thing was refused, of an operation that is a job | the same | the same |
| several were refused, all of one such operation | "Could Not {act}" | |
| any other refusal: a mixture, a setting, no operation (an open while the app quits) | KDE's own: "Error" | |
| a cancelled job left something behind | "Unfinished Files from {archive}" | "Unfinished Files" |
| the report, by its button or by itself | "Details for {archive}" | "Details" |

So: "Could Not Extract backup.zip — Diogenes". KDE adds the app's name. The archive's name has no quotation marks in a title, as in "Properties for {document}". The texts in the boxes, their kinds and their icons stay as they are.
"Name Cannot Be Used" (`plan.name_taken.refused_title`) is no box about an ended job, and stays.

No box about a job that has ended, or that never began, is titled with its `activity`.

### 2. The plan

```rust
// diogenes-plan/src/kde.rs

/// The title of a box that is about one archive.
pub struct KdeTitleOfAnArchive {
    /// With its `{archive}`.
    pub named: PlanLabel,
    /// For one that has no name to show, being inside another (0006 D1.2).
    pub nameless: PlanLabel,
}

/// What a box is called that says that something was not done: a job that failed, or what was refused before it began.
/// One cause has one name (0030 section 4), so both take it from here.
pub struct KdeNotDonePlan {
    /// "Could Not {act} {archive}", and "Could Not {act}", which is also for several things of one operation.
    pub title: KdeTitleOfAnArchive,
    pub because: Because,            // kde.job.box-says-what-came-of-it
}

pub struct KdePlan           { /* … */ pub not_done: KdeNotDonePlan, }
pub struct KdeJobEndingsPlan { /* … */ pub left_behind_title: KdeTitleOfAnArchive, }
pub struct KdeJobReportPlan  { /* … */ pub title: KdeTitleOfAnArchive, }
pub struct KdeJobPlan {
    /* … */
    /// The same act as `activity`, as a bare verb: "Extract". In a title, so without an access key.
    pub act: PlanLabel,
}
```

The derives are those of the types beside them.

- **Resolver:** `act` is made as `activity` is, `self.plain_title(act)`, from `OperationRuns::AsJob::act`. No definition changes.
- **Rules:** a new one, `kde.job.box-says-what-came-of-it`: "A box about a job says in its title what came of it and to which archive, and never what the job was called while it ran." It cites this decision and <https://develop.kde.org/hig/text_and_labels/#window-titles>. `kde.job.report-is-a-list-in-a-message-box` gains the same guideline as a citation, for "echo its label".
- **Overrides:** `KdeOverrideChange::RelabelJob { activity, act }`, and `Relabel` of an operation is refused with a diagnostic that names it. It is what GNOME has, for the same reason (`0057` amendment 2).
- **The translators' notes** on the archiver's `PHRASE_EXTRACT` and `PHRASE_OPEN` say `after "Failed to"`. They gain `or "Could Not"`.
- `undeclared.rs` and the outline take in every new label.

### 3. The realiser

```rust
// diogenes-kde-toolkit/src/message_dialog.rs
/// What stands in the title bar of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeNoticeTitle<'a> {
    /// KDE's own for the notice's kind, "Error" or "Information": `setCaption` with an empty text.
    OfItsKind,
    Ours(&'a str),
}
```

- `new_notice_dialog` takes it in place of `title: &str`. `KdeRefusalWords::title` becomes an `Option<String>`, and `None` is `OfItsKind`.
- `KdeWording` gets one function that fills a `KdeTitleOfAnArchive` from the archive's name, which is `KdePageTitle::of(…).name` and so has been through `legible_text`, and takes `nameless` if that is empty. `[*]` is made harmless by `set_message_caption` already.
- `job/ending.rs`: `activity_of` goes; the job's `act` is found in the same way. If the plan has no such job, which would be a mistake of ours, the title is `OfItsKind`, and `report` says so.
- `refusal.rs`: the search for the common operation stays, and yields `act`.
- `put_report` has one title for both of its callers.

### 4. What is checked

In `kde_every_end_of_a_job_is_told`, of structure and not of English:

- each `named` contains `{archive}` and each `nameless` does not;
- both of `not_done` contain `{act}`;
- none of the six contains `{activity}`. The message says why: *"a box about a job that has ended is titled “…”, which is what the job was called while it ran"*.

In `xtask/src/verify`, the texts of `KdeJobPlan::act` are already gathered by field name; the comment "Only GNOME's plan has them" goes. The special case for "Error" stays, for the refusals that still have it. "Information" gets none.

### 5. Documentation and amendments

- `KdeJobEndingsPlan`: "Each box is titled with the job's activity" becomes "The box of a failure is titled by `KdePlan::not_done`, that of what was left behind by `left_behind_title`, and the report by its own `title`."
- `KdeRefusalsPlan`: "Its title is `KdePlan::not_done`'s, if all are of one operation that is a job. Otherwise it is KDE's own for an error." On `line`, "since the title does not name it" becomes "since a title may be cut".
- `0033` amendment 24, `0030` section 4 and `0057` section 3 each get an amendment that points here.

### 6. Done when

The tests that quote the titles are changed, the plans and baked test plans are written again, and these were looked at on KDE: a worker killed during an extraction, with a window and without; a refusal; the report by its button and by itself; a cancelled job that left something; and one of them with an archive's name of 50 characters. Until then: as built, with the documentation made true (A11).

## Why

**"Extracting" goes.** Nobody defended it: it is false at the moment it is shown.

**A failure and a refusal: our texts need a heading, and "Error" is none.** The brief for says that the text carries what happened, so that a title could only repeat it. That is true of Ark ("Extraction failed because the disk is full.") and not of us. In the box of `kde-worker-gone.png` the text is "The part of the app that does this stopped unexpectedly (signal 9)", and nothing in the box says what "this" is. The same holds for "This is done to what is selected, and there is nothing to select from here" and "Reading failed: …". These sentences are shared, and on the other platforms stand under a heading that names the act. KDE's box has one place for such a heading, its title. To leave it at "Error" is to show half of what was written. The owner's rule is "say what happened, to what, and what the user can do".

The brief for answers that a vague text should be mended. Under GNOME's "Failed to Extract “a.zip”" a text that names the act again says it twice, and the store's few sentences are about whatever operation was asked for. Who words these is motion 63's question, and this ruling does not wait for it.

**KDE's libraries do not speak against it.** `KDialogJobUiDelegate` is handed a widget and a string. It says "Error" because it does not know the operation, and we do. KDE's apps that know it do say it: Partition Manager's error box over a failed mount is titled "Could Not Mount File System.", marked `@title:window`. So this is KDE's idiom and not GNOME's, and "Could not open archive" is what our own KDE plan says over an archive that cannot be read.

**A box without a window is found by its title.** Such a box is opened without being activated. With "Error — Diogenes" twice in the task bar, two failed archives cannot be told apart. The motion held exactly this against "Information" for the report.

**What was left behind.** By the same guideline the title says what is in the box. It costs one label, and "Information" is what our own panel is called.

**The report: one title for one box.** Its content is the same whether somebody pressed "Details" or it came by itself, so by "briefly describing its visible content" its title is the same. The brief against wants "Finished Extracting torn.zip" where it comes by itself. But a report comes by itself only if something needs attention (`JobEndStanding::NeedsAttention`), and in a task bar those words say that all is well, which is a reason not to look. "Details for torn.zip" claims nothing, and the first line in the box says what is wrong.

**Why the archive in the title and in the text.** The title is for the task bar and may be cut. The text is for whoever reads the box, and is the same `line` that a list of refusals has.

**Why one `not_done`.** `0030` ruled one name for one cause. GNOME holds two fields equal by a check; with one field there is nothing to check.

## What was checked

2026-12-27, by reading sources at the tags named, our code, and the captures.

| Claim | Found |
|---|---|
| `setCaption("")` gives "Error" or "Information" | yes, by the dialog's type ([kmessagedialog.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagedialog.cpp#L207)) |
| KDE's jobs show an error without a title | yes ([kdialogjobuidelegate.cpp](https://invent.kde.org/frameworks/kjobwidgets/-/blob/v6.33.0/src/kdialogjobuidelegate.cpp#L63)). It has a widget, a kind and a text, and no name of the operation |
| Ark's failed extraction has no title | yes ([part.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L1254)). Its texts name the act: "Extraction failed because the disk is full.", "Extraction failed: Incorrect password" ([cliinterface.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/cliinterface.cpp#L836)), "There was an error while extracting …" ([batchextract.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/batchextract.cpp#L137)) |
| "No KDE app titles a message box so" (the motion, on option c) | **false.** Partition Manager: "Could Not Mount File System.", "Could Not Unmount File System." ([partitionmanagerwidget.cpp](https://invent.kde.org/system/partitionmanager/-/blob/v26.12.0/src/gui/partitionmanagerwidget.cpp#L426)), "Could Not Save Report." ([applyprogressdialog.cpp](https://invent.kde.org/system/partitionmanager/-/blob/v26.12.0/src/gui/applyprogressdialog.cpp#L423)). KMail: "Sending Message Failed" ([kmcomposerwin.cpp](https://invent.kde.org/pim/kmail/-/blob/v26.12.0/src/editor/kmcomposerwin.cpp#L2142)). Kate: "Export Failed" ([template.cpp](https://invent.kde.org/utilities/kate/-/blob/v26.12.0/addons/template/template.cpp#L697)). Okular: "LaTeX rendering failed" ([annotwindow.cpp](https://invent.kde.org/graphics/okular/-/blob/v26.12.0/part/annotwindow.cpp#L562)). Gwenview: "Import Finished", over a question ([importdialog.cpp](https://invent.kde.org/graphics/gwenview/-/blob/v26.12.0/importer/importdialog.cpp#L123)). None of them names the thing in the title |
| The guidelines on window titles | as quoted by the motion and both briefs ([text and labels](https://develop.kde.org/hig/text_and_labels/#window-titles)). They add: "keep it as short as possible while retaining distinctiveness" |
| Breeze cuts a title in its middle | yes, `Qt::ElideMiddle` ([breezedecoration.cpp](https://invent.kde.org/plasma/breeze/-/blob/v6.6.0/kdecoration/breezedecoration.cpp#L702)). So "Could Not Extract" survives a long name |
| The worker's box does not say what failed | yes, in `docs/milestones/m3/kde-worker-gone.png` and `crates/diogenes-job-proto/src/failure.rs:50` |
| All refusals say what was refused | no: `crates/diogenes-store/src/invocation.rs:379,496`. The brief for found the first of these too |
| `act` is declared by every job | yes, since `0057` (`crates/diogenes-ui-model/src/operation.rs:116`); KDE's resolver passes it over |

**Misstated or missed in the briefs.** The brief against counts "This app is quitting…" among the texts that its titles would help. That refusal has no operation (`quitting.rs:33`), and is "Error" under both. Neither brief saw that an archive inside another has no name to show, so that "Could Not Extract " would end in nothing. The brief against's type for job endings has no place for that; its table has, for refusals. It also did not see that `Relabel` would leave a job with two unrelated words.

**Seen beside it:** `put_report` fills `{archive}` in the report's *text* without that care, and would say "Not everything in “” is as you asked." of an archive inside another. (Read, not run.)

**Not checked:** nothing was compiled or run. None of the new titles was seen on a screen, nor how Plasma's task bar cuts a long one.

## What the losing side got right

- **The box that KIO shows for the same full disk says "Error", and so does Ark's.** A person who has both sees two habits.
- "Error" and "Information" are translated by KDE already. "Could Not {act} {archive}" is composed, and will translate badly in some languages.
- (b) was one field. This is a word for each job, a node, a struct and an override.
- Where the text does name the act ("Extracting this takes 5 GB, and … Nothing was extracted."), our title repeats it.
- From the brief against, on the report: "Details for torn.zip" says to somebody who pressed nothing neither that a job has ended nor what the details are of. It is the weakest title here.

## Consequences for other areas

- **`0057`:** its `act` is now used by two platforms. "Could Not {act}" and "Failed to {act}" need the same form of the verb in English, with the same open question for translation.
- **M5.A, M5.D:** a new operation's `act` takes the archive as its object on KDE as well: "Could Not Update a.zip".
- **M5.C:** the first archive inside another shows the nameless titles. The report's text needs the same care (above).
- **Motion 62:** the new labels use `{archive}` like those beside them, and are renamed with them.
- **Motion 63:** whoever rewords refusals and failures may count on a heading that names the act on every platform, KDE included, for each operation that is a job, and on none where there is no single operation.
- **GNOME, macOS, Windows:** nothing changes.

## Deferred / open

1. **The report that comes by itself.** *Settled by* showing somebody the task bar with "Details for torn.zip" after an extraction from Dolphin, and asking what they think has happened. *Until then:* one title. If it fails, give that case a title that says that something is amiss, and not "Finished".
2. **Translation** of the composed titles: with `0002` Deferred 3. *Until then:* composed.
3. **The report's width** (R6 of `m3-kde-looked-at.md`) is not ruled here. It is a fault to be looked at.

## Revisit if

- Motion 63 has every failure and refusal name its act in its text. Then the strongest reason against "Error" is gone, and (b) as proposed is the cheaper choice.
- KDE's guidelines come to say how a message box about an error is titled, or `KMessageDialog` gains a heading of its own.
- Somebody takes "Unfinished Files from a.zip" for files that are in the archive.
- An operation turns up whose `act` cannot take the document's name as its object.

## Amendments

Nothing above this heading was changed.

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

1. `{archive}` in this record is `{worked_on}` since 0065, and `KdeTitleOfAnArchive` is `KdeTitleOfWorkedOn`. If M3.AH has built them as they are here, they go with the rest. The old text stands as history.
   *2027-01-01 (third reading):* the condition is settled. M3.AH built them as they are here, as `{archive}` and `KdeTitleOfAnArchive`, so M3.AL renames them with the rest. M3.AH appended nothing to this record, and one thing that it did is said nowhere: **`RelabelJob` takes the access key off both words** (`crates/diogenes-idiom-kde/src/supersede.rs`). Section 2 says so of `act` in a plan; for an app's own words, and for `activity`, this fills a gap. Neither word is on a button. GNOME's keeps what the app gives.

### 2026-12-31: by 0070 (built on 2027-01-01: roadmap M3.AN)

2. **Section 1** is unchanged, and M3.AH is built as it is. The box about a cancelled job comes only if something is *unfinished*, so "Unfinished Files from {archive}" stays true. If the job left finished things as well, the box's text says so first, and the page's message does not say it too. Finished things alone never bring a box: the page's message has them, or without a page the log, until M8.Both-b writes them down (0070 sections 4 and 5).
