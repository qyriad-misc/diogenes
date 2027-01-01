# Decision 0054: The store says what is true, the plan says what is told first, and a silence is written down

## Status

Decided 2026-12-27; litigated (motion 44, `briefs/44-for.md`, `briefs/44-against.md`). A synthesis: the order is the brief against's, the total functions and the list's cases are the brief for's.
Narrows `0001` amendment 29. Leaves motion 47 open. Nothing is built.

## Decision

### 1. What may be a sentence

A condition on the store's state that **picks among texts**, or between a text and silence, is data. Which form it has follows from the facts and not from taste:

| The facts | Form | Who has the order |
|---|---|---|
| can hold **together** (a job is stalled and asks something) | an ordered list in the plan over a closed `enum` of circumstances | the plan, for each platform |
| **exclude each other by what they mean** (a folder is empty, or a search found nothing) | a closed `enum` of cases; the store says which; the plan has something for each | nobody: there is none |

If facts exclude each other only because somebody ranked them, they are of the first kind.

These stay sentences in a type's documentation:

- what never varies, and how texts are joined;
- what somebody has opened, which the toolkit knows;
- a **lone yes-or-no** of the store's (a setting is locked, nothing can be stored, a fact has no value, a question is set aside). The sentence must link the store's method or the `enum` member that answers it;
- which heading and lines a **refusal** has, for now (Deferred 2).

`0001` amendment 29 then ends: "…and what a node's documentation says of all of its kind, **and that never varies**, is part of the plan (0018 item 6). Conditions are 0054's."

### 2. A job's line

**The circumstances**, in `diogenes-ui-model`, new module `circumstance.rs`. The store and the plan both depend on that crate, and neither on the other. No type of the job model is named, so `0001` amendment 30 holds.

```rust
/// What can be true of a job that has not ended. Several can be at once. In no order.
pub enum JobCircumstance { CleaningUp, ToldToStop, AsksSomething, Queued, Stalled, StandsStill, MakesFolders, HasAmounts }
impl JobCircumstance { pub const ALL: &'static [Self]; }   // made by one macro with the enum, as `closed_keys!` does
/// A set of them.
pub struct JobCircumstances(/* private */);                // `holds(JobCircumstance) -> bool`, `FromIterator`, `Debug` lists the members
```

**The facts**, in `diogenes-store`: `StoreView::job_circumstances(&self, job: JobId) -> Option<JobCircumstances>`; `None` if there is no such job or it has ended. It ranks nothing.

| Member | Holds if |
|---|---|
| `CleaningUp` | the state is `CleaningUp` |
| `ToldToStop` | the state is `Cancelling`, or a `Cancel` is pending |
| `AsksSomething` | `is_waiting_for_an_answer`. **Not** by `AwaitingDecision`: the store's own list of open questions is what the words go by today |
| `Queued`, `Stalled` | the state is that |
| `StandsStill` | KDE's `is_to_stand_still`, moved here: a pending `Pause` counts, a pending `Resume` counts against it, otherwise the state is `Paused` |
| `MakesFolders` | `folders_being_made()` is `Some` |
| `HasAmounts` | there is progress, and `bytes.total` is not `Known(0)` |

The states are read by one `match` over `JobState` **without a wildcard**, so that a new state does not compile until somebody has said what it means here.

**The order**, in `diogenes-plan`, new module `job_line.rs`, shared by the four plans as `PlanPlaceholderCondition` is:

```rust
/// What a job's line says. The first step that is not passed over and whose circumstance holds decides.
pub struct PlanJobLineOrder { pub steps: Cow<'static, [PlanJobLineStep]> }
pub struct PlanJobLineStep { pub circumstance: JobCircumstance, pub answer: PlanJobLineAnswer, pub because: Because }
pub enum PlanJobLineAnswer {
    /// The words that this plan has for it.
    Told,
    /// No line, and nothing that comes later either.
    Silent,
    /// Known, and not told: what comes later is told instead. These stand last.
    PassedOver,
}
impl PlanJobLineOrder { pub fn told(&self, now: JobCircumstances) -> Option<JobCircumstance>; }

/// The words for one circumstance, borrowed from a plan's fields. It is no part of a plan.
pub enum PlanJobLineWords<'a> {
    One(&'a PlanLabel),
    ByQueueReason { at_once: &'a PlanLabel, same_device: &'a PlanLabel, unfinished: &'a PlanLabel },
    ByWhetherTheTotalIsKnown { known: &'a PlanLabel, unknown: &'a PlanLabel },
}
```

`told` is, with `place_document`, the second function that evaluates a datum of the plan so that realisers hold no rules (`0001` amendment 32).

**The words stay in the fields they are in.** Each plan gains one field, `line: PlanJobLineOrder` (`GnomeJobRowPlan`, `MacosJobRowPlan`, `WindowsJobRowPlan`; on KDE `KdePlan::job_line`, beside `queued`), and one function, a `match` without a wildcard:

```rust
impl GnomeJobPresentationPlan { pub const fn words_for(&self, told: JobCircumstance) -> Option<PlanJobLineWords<'_>>; }
```

(likewise on the other two presentation plans, and on `KdePlan`.) So a new circumstance does not compile in four plan modules, and then fails a check on four platforms.

**The four orders.** Each step has its `because`.

| | Steps | Passed over |
|---|---|---|
| **GNOME, macOS, Windows** | `CleaningUp`, `ToldToStop`, `AsksSomething`, `Queued`, `MakesFolders`, `HasAmounts`, all `Told` | `StandsStill`: the amounts stay. `Stalled`: motion 47 |
| **KDE** | `ToldToStop` **Silent** (it is shown no more, `KdeJobPlan`), `CleaningUp` Told, `AsksSomething` Told, `Queued` Told, `StandsStill` **Silent** (the tracker says it), `MakesFolders` Told | `HasAmounts`: `KJob` has them. `Stalled`: KDE's trackers say "Stalled"; motion 47 |

On KDE no line means an empty `infoMessage`, and the job's `activity` in our row, as now.

**One text is new.** `KdePlan` gains `cleaning_up: PlanLabel`, "Cleaning up…". `0027` amendment 37 left it out because KDE shows no *cancelled* job; a job that has *done* everything cleans up too, and its row goes on saying "Extracting". This is the only line that changes on a screen.

A realiser has `line.told(view.job_circumstances(id)?)`, then `words_for`, then fills in the numbers. `GnomeJobWords::line` loses its order, `waits_for` and the filter in `making_folders` go. A button or a bar that goes by one circumstance (Cancel, once told to stop or cleaning up) asks the same set, and its documentation names the member.

**The check**, a new conformance property in each idiom crate (C18, or the next number free when it is built): every member of `JobCircumstance::ALL` stands in `steps` exactly once; what is `PassedOver` stands last; what is `Told` has words, and none of them is empty; what is not `Told` has none. `undeclared.rs` is unchanged, for the labels are.

### 3. Why a list shows nothing

In `diogenes-ui-model`, the same module:

```rust
/// Why there is nothing to see in a list. Exactly one holds, by what they mean.
pub enum EmptyListCase { DocumentIsEmpty, FolderIsEmpty, NotAllWasRead, NothingFound, NothingFoundInWhatWasRead }
```

In the store, one function over the snapshot that the view has installed. `None`: there are rows, or nobody can tell yet.

```rust
pub fn empty_list_case(&self, document: DocumentId, shown: &CollectionSnapshot, folder: Option<EntryId>) -> Option<EmptyListCase>;
```

`folder` is the one that is open, and `None` in an outline. With `shown.child_count(folder) == 0`:

| `listing` | Something is searched for (`shown.filter()` has text) | Nothing is |
|---|---|---|
| `Complete`, and `has_every_row` | `NothingFound` | `FolderIsEmpty` if `folder` is `Some`, else `DocumentIsEmpty` |
| `Complete` without every row, or `Underway` | `None` | `None` |
| `Stopped`, `Failed` | `NothingFoundInWhatWasRead` | `NotAllWasRead` |
| `None` (rows from elsewhere, as in the gallery) | `NothingFound` | `None` |

A plan has something for each:

```rust
// diogenes-plan, shared
pub enum PlanTold<T> { Told(T), NotTold(Because) }
```

The fields stand where their neighbours do. Beside `nothing_found`, which stays as it is: `nothing_found_in_what_was_read: PlanTold<_>` with the type of `nothing_found`. The list has the other three, `document_is_empty`, `folder_is_empty` and `not_all_was_read`, each `PlanTold<_>`: in

- `GnomeEmptyListPlan`, of `PlanLabel`, in place of `document` and `folder`; the icon is shared;
- `KdeViewWithoutRowsPlan`, new, of `KdeViewPlaceholderPlan`, as the tree view's `empty`;
- `MacosTableWithoutRowsPlan`, new, of `PlanLabel`, as `MacosTablePlan::empty`;
- `WindowsListWithoutRowsPlan`, new, of `WindowsEmptyListPlan`, as the list's `empty`, in place of `empty_folder`.

Each plan has one function from `EmptyListCase` to what is shown, without a wildcard.

| | GNOME | KDE | macOS | Windows |
|---|---|---|---|---|
| `DocumentIsEmpty` | as now | as now | not told: Finder says nothing, as remembered | "This folder is empty." |
| `FolderIsEmpty` | as now | not told: a tree has no open folder | not told: the same | "This folder is empty." |
| `NothingFound` | as now | as now | as now | as now |
| `NothingFoundInWhatWasRead` | **the same page as `NothingFound`** | as now, the same text | the same page | the same text |
| `NotAllWasRead` | not told | not told | not told | not told |

- **`NothingFoundInWhatWasRead`** has the words of `NothingFound` everywhere: an empty list without a word leaves somebody waiting for rows that never come. That more may be in the archive is what the notice `incomplete` says beside it, if reading failed. This changes GNOME's screen, and is a mend.
- **`NotAllWasRead`** is not told, with the reason that the notice about an archive that could not be read speaks. If somebody *stopped* the listing no notice speaks (Deferred 3).
- **While rows for the last letter are still to come,** GNOME says nothing and KDE leaves the last answer standing. That difference stays. It is a lone yes-or-no, so both plans' documentation of `nothing_found` says which, naming `filter_requested`.

### 4. The other subjects: no new `enum`

| | |
|---|---|
| Whom the details are about | `DetailDescribes` is the case already |
| Room, and many folders | the job's question names its doubt already, and `JobRoomLacking::of` the kind |
| How a job ended | the ending's three kinds, and `JobAccountClass` with one or many. Several stand side by side, in the order of the plan's documentation, which never varies |

For these the matcher's tables name the member of the type that exists, and no plan type changes.

### 5. The limits

Neither `enum` counts towards the "about eight variants" of `0001`, which is for `<P>PlanCondition`, a condition on any node. Theirs are:

- **A list of steps** may not need a circumstance twice, a pair of them, or a "not". If one does, stop and litigate.
- **A case** whose documentation needs "unless" is not a case but a circumstance.

No `and`, no `or`, no `not`, anywhere.

### 6. Overrides

A platform's order is a row of its rule table, so whoever passes altered tables can change it. There is no arm in `<P>OverrideChange` until an app wants one.

### 7. The matcher

- `Situation` gains `job: &'static [JobCircumstance]` and `empty: Option<EmptyListCase>` (in place of `nothing_found`, `empty_folder`, `empty_archive`). **The scenario writes what it has caused**: "queued, then told to stop". The app is never asked.
- It reads `steps` out of the printed plan and finds the expected line by its own few lines, as `holds` does with the plan's other conditions. It does not call `told`, so that a fault there is seen.
- `BY_THE_JOB` goes for the texts of a line on both desktops: with a job in the situation its line is `When`, and a missing one is an error. The rows for a list's pages become `When` too.
- `verify` prints, beside the words that no run has shown, each circumstance that is `Told` and each case that is told which no scenario has caused. That is a list and no failure.

### 8. The two mends, for all four plans

- `several_selected: Option<PlanLabel>`. The resolver gives `Some` only if the part's `describes` can be the selection. Both realisers then show the heading if it is there and more than one row is selected, and KDE's line loses its `describes_now`. (`picture_of_one` keeps its own: that is about one thing.)
- On KDE `InfoPanel` and `FormRows` get `values: KdeFactValueLines { OneLineCutInItsMiddle, AsManyAsItTakes }`, and `KdeFactsPlace` goes.

### 9. When, and who

One package before **M8.Mac-b** and **M8.Win-c**, in this order, each step a commit that builds: the mends; section 2; section 3; the matcher. It owns `circumstance.rs`, `job_line.rs`, the four plan modules and idiom crates, `plans/`, the two functions of the store, `job/` and the list's pages of both realisers, and `verify`'s tables. Done when:

1. a table test in the store has each row of the tables in sections 2 and 3;
2. a test for each plan compares its order with the lines of today over the combinations of the facts (KDE: but for `CleaningUp`);
3. on GNOME and KDE somebody has looked at: a paused job that makes folders, a job that is done and cleans up, and a search that finds nothing in a listing that was stopped;
4. `verify` goes red if a step is taken out of a copy of a plan.

`0001`'s cost comparison is **not** redone: resolving at run time would carry the same conditions. Its last "Revisit if" is answered by this record.

## Why

**The order is idiom, and it already differs.** KDE drops a job that was told to stop, and GNOME says "Cancelling…". KDE silences the count of a job that stands still, and GNOME lets the amounts stay. The store's own documentation says that the facts overlap ("The job may well be at work meanwhile"). `VISION.md` gives idiom to the platform, and `0025` item 1 has the order of placeholders in the plan already.

**One winner loses information.** If the store answers `Stalled` and a platform has no words for that, it is not told what else is true. GNOME's "1.2 GB of 4 GB" would vanish as soon as a share stops answering, which no one decided. With facts, "known and not told" falls through to the next true thing. This settled it: the brief for's sketch writes `NotSaid` for `Stalled` until motion 47, and that is a change for the worse on three platforms.

**But the compiler should notice, where it can.** The brief against gave up the plan's named fields for a list, and with them the compile error. Nothing forces that: the list needs only the *order*, and the words can stay in fields behind a total function. A forgotten circumstance then stops the build in four places, and an order that leaves it out fails a check.

**A list's reasons are different.** No one ranks "this folder is empty" against "the search found nothing". An ordered list there would be ceremony. A case that has a name is what was missing: two authors read "where a filter finds nothing" and built two rules.

**Why now.** Two of the four realisers are not written. Each would read the same English again, by agents who cannot look at the result.

## What was checked

- **Both rankings, against the code and by experiment.** `GnomeJobWords::line` and KDE's `waits_for`, `making_folders` and `is_told_to_stop` were transcribed over the real `diogenes-job-model`, with the orders of section 2, and compared in 504 combinations (nine states, four pending commands, a question or none, seven kinds of progress; many cannot occur). GNOME: no difference. KDE: 42, every one of them `CleaningUp`, the new text. This tests the transcription and not the app.
- **What a single winner costs GNOME:** in 5 of the 7 kinds of progress a stalled job has a line today that it would lose.
- **The list.** `GnomeEmptyPages::of` wants `DocumentListing::Complete`; KDE's `say_why_it_is_empty` does not, and says why in a comment. The difference is real. It is a little smaller than the brief for has it: if the index *broke off* GNOME shows its banner over the empty list, and only a *stopped* listing is without any word.
- **KDE has no words for `CleaningUp`**, and `is_told_to_stop` says in its comment that a job that is done cleans up too. True, by reading.
- **The engine** (`pipeline/control.rs`, `state`): a question comes before a stall only once the job is parked. Otherwise the stall is reported while the question is open. The brief against is right, and "the engine puts it first already" is half of it.
- **`diogenes-store` does not depend on `diogenes-plan`** (`Cargo.toml`), so the motion's placement could not compile. Both briefs saw it.
- **XAML**: states in a group "should be mutually exclusive"; what holds together goes "in different groups"; of triggers in conflict "the first one declared in the markup file takes precedence" ([VisualStateGroup](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstategroup), read 2026-12-27). It has both forms of section 1, and for overlapping conditions the order is in the markup.
- **libadwaita**: "If multiple breakpoints can be used for the current size, the last one is always picked" ([adw-breakpoint-bin.c](https://github.com/GNOME/libadwaita/blob/main/src/adw-breakpoint-bin.c)).
- **KDE's tracker** writes " Stalled " at speed 0 ([kstatusbarjobtracker.cpp, 6.33.0](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kstatusbarjobtracker.cpp#L240)), and `KJob` has a timer of 5 s for that ([kjob.cpp](https://github.com/KDE/kcoreaddons/blob/v6.33.0/src/lib/jobs/kjob.cpp#L376)).

**Not checked:** the types above were not compiled. Nothing was run on a desktop. Finder's and File Explorer's silence and words are as the plans already cite them.

## What the losing side got right

Of the store as the one who decides (option c):

- **One order in one place is easier to read and to test than four.** Three of the four are the same today. If they are still the same when all four apps are finished, and motion 47 did not part them, the freedom was not worth its nodes.
- **Whoever wants to know when "Cleaning up…" shows** now reads a field, a list and the store's function. One comment said it before.
- **The scenarios do not write themselves.** On the first day the gain is the compiler's and the check's.
- It alone found that the Linux realisers differ on a search in a partly read archive, by writing out the cases. That method is why section 3 has cases.

Of the ordered list alone (option e): fewer types. It would have left the list's pages to "an ordered list like that one" without saying what stands in it.

Of sentences (option a): ten texts with their documentation read well. The documentation stays on the fields, and only its "unless" goes.

## Consequences for other areas

- **Motion 47** decides for each platform whether `Stalled` is `Told`, where in the order, and with which words. It moves a step and adds a field, and touches neither the store nor the other platforms. Its point 4 is answered in form.
- **M8.Mac-b, M8.Win-c** use `empty_list_case`; **M8.Mac-d, M8.Win-e** use `job_circumstances` and `told`. None of them writes an order.
- **Any new `JobState`** must be given a meaning in `job_circumstances`.
- **Any new text that depends on the store's state** follows section 1. "Shown when…" in prose, without a link to what answers it, is a fault in review.
- **`0001`** amendment 29 is narrowed, and amendment 32 gains a second function. **`0002`** D10.4 gains a property. **`0027`** amendment 37 gains KDE's text.
- **`ARCHITECTURE.md`:** "a realiser holds no rules" now covers what is told first.

## Deferred / open

1. **What `Stalled` says.** *Settled by* motion 47. *Until then* passed over on all four, in writing.
2. **Refusals**: which heading and which lines. Nobody has worked the cases out. *Settled by* writing them out from both realisers, as was done here for lists; if the two differ anywhere, they become cases. *Until then* sentences, and `Perhaps` in the matcher.
3. **A listing that somebody stopped has no notice**, so that a list that is short, or empty, does not say so. *Settled by* finding out, on GNOME and KDE, how a person can stop one while the document stays open. If they can, `incomplete` should cover it. *Until then* `NotAllWasRead` is not told.
4. **Whether KDE should clear its answer while rows are still to come**, as GNOME does. *Settled by* typing in a slow, large archive with Orca on: KDE's view announces each change. *Until then* as built.

## Revisit if

- An order needs a circumstance twice, a pair, or a "not".
- All four orders are the same once four apps and motion 47 are done: then one order in the store is enough.
- `JobCircumstance` grows past about twelve, or members are added that no plan tells.
- A realiser is found that asks the set for more than one member to choose a text.
- A person sees a line flicker between two circumstances, as with a stall that comes and goes: then the facts need a duration, which no order can give.
- An app wants another order than its platform: add the arm to the overrides.

## Amendments

### 2026-12-27: by M8.Both-a, which built it

What was built and seen is in `docs/milestones/m8/when-a-thing-shows.md`. 1 to 9 fill gaps, and none changes what was ruled. 10 answers Deferred 3 in part and builds nothing.

1. **Section 2, "The check", is C20.** C18 and C19 were 0056's by then. `diogenes_plan::job_line_faults` does it for all four, as `setting_default_faults` does C17. It asks one thing more: that each step has a reason. For section 3 C20 asks the same of what a plan does *not* tell.
2. **Section 2, "without a wildcard", is held by clippy.** With `_ => return None` in all four `words_for` and in the store's `match`, every test passed (tried). `clippy::wildcard_enum_match_arm` is denied on those functions, on the function of section 3 in each plan, on both functions of the store, and where the two
   realisers pick a job's words.
3. **Section 6, a row of the rule table.** The order is a table by itself (`jobs.line`; on KDE `job_line`), a row for each step with a rule of its own, so that `plan --explain` has a sentence for each. The resolver puts it into the row. The row's piece in the table has `PlanJobLineOrder::NO_STEPS` until then, and C20 fails if it stays.
4. **Section 2, the facts: fewer situations than the experiment had.** The store has no question open of a job that is to stop, and asks nothing more of one that says `Cancelling`. With the three reasons of a queue there are 497 situations that it can be brought into (`diogenes_store::testing::JobSituation`). In each the lines are what they were before, but
   for `CleaningUp` on KDE: the tests of both realisers hold the old code and compare.
5. **Section 3, "one function from `EmptyListCase`",** is on the plan of a *window*, for its fields stand in two parts, the list and what searches it: `page_without_rows` on GNOME and macOS, `text_without_rows` on KDE and Windows. It gives `None` where a window has no such part. A page is lent as `GnomePageWithoutRows` or `MacosPageWithoutRows`, which are no part of a plan.
6. **Section 3, KDE, the announcement.** The view compares the text that it says and no longer the reason. Two cases have one text, and a screen reader need not hear it twice.
7. **Section 3, macOS and Windows, "while rows for the last letter are still to come".** Their documentation of `nothing_found` does not say what happens meanwhile, since nobody has decided it: M8.Mac-b and M8.Win-c choose, and write it there as GNOME's and KDE's have it.
8. **Section 7, a line's texts are `Presence::InAJobsLine(…)`** and not `When`, whose condition cannot see the plan. Where one circumstance has several texts (three queues; a total that is known or not) one of them has to be there. A circumstance counts as brought about in a run whose line *told* it. No run brings about `ToldToStop` on GNOME: the host
   ends a worker that does not hear it two seconds later, which is too short to look for certain.
9. **Section 8, KDE.** The rule for facts by themselves is a rule with a value now (`KdeFactFormRule`), so that whoever alters the tables can change how their lines break.
10. **Deferred 3, whether a person can stop a listing and keep the document: they can, on both desktops,** by "Cancel" in the popover for jobs and by "Stop" in the row under the list. The rows that came stay, and nothing over them says that there are more (`verify`'s run `listing-is-stopped`). If none had come, the list is empty without a
    word on both (`listing-is-stopped-at-once`). By that entry `incomplete` should then cover it. It is not built: the words would be new on the screen, "Some Files Are Not Listed" was written for a failure whose reason is in the job's row, and here there is no such row.

### 2026-12-31: by M3.AE

11. **Section 8, KDE: a fact may say otherwise than its part** how its lines break (`KdeFactPlan::value: Option<KdeFactValueLines>`). `values` on the part stays as ruled and holds for every fact that says nothing. It was needed because the panel has values of both kinds (0025 no. 60). It adds to the section and replaces nothing.
12. **Section 2, KDE: two reasons were not true.** The rules for a pause and for a stall said that KDE's tracker tells of them. Its word for both, "Stalled", takes the place of the bar, and our row asks for the bar, so nobody reads it until they click on that. The rules are `kde.job.has-no-line-for-a-pause-yet` and `kde.job.has-no-line-for-a-stall-yet` now, and say so. What a row should say is motion 47's; what it says is the same as before.

### 2027-01-01: by M3.AS, for 0075

13. **A fact says a second thing for itself in KDE's plan: where its value stands** (`KdeFactPlan::place`, beside its label or below it). It adds to no. 11 and replaces nothing.
