# Brief for motion 44: the store says which case it is, the plan says what each case shows, and saying nothing has to be written down

**Summary.** Where a platform has several texts for one place and the store's state picks among them, the choice becomes a *case*: a closed, shared `enum`, worked out by one pure function in the store and mapped to that platform's words by one total function beside each plan.
This makes a forgotten state a compile error in four plan modules before a realiser is touched. It would have shown `Stalled`, and drawing up the lists showed me two more disagreements between the Linux realisers that nobody had recorded.
It should be done before M8, because the two realisers that do not exist yet would otherwise be written from the same English that the first two have already read differently.

## The proposition, sharpened

I defend option (c). Six things differ from the strawman.

| Strawman | Now | Why |
|---|---|---|
| the `enum`s stand "beside `PlanPlaceholderCondition`", in `diogenes-plan` | in **`diogenes-ui-model`** | the store has to name them, and it does not depend on `diogenes-plan` (`crates/diogenes-store/Cargo.toml`; `0001` D7). Both depend on `ui-model`. `DetailDescribes`, a case of just this kind, is there already (`scene.rs`). The cases name no job type, so the edge that `0001` amendment 30 keeps closed stays closed |
| the plan "says what each member shows" | the fields stay as they are, and **one total function in each plan module** maps a case to them | `plans/` hardly changes, and the realiser has no `match` over cases left to get wrong. `place_document` is the precedent (`0001` amendment 32) |
| – | a platform that says nothing in a case writes **`NotSaid { why }`** | silence was the fault. Now it is a value that `plan --report` can print |
| ten job cases, two of them with a `bool` | thirteen flat ones, with `Paused` | `Paused` was missing from the motion's own list. KDE's realiser treats it apart today (`is_to_stand_still`) |
| ends are left open | an end is **several groups** and not one partition | see "Several at once" |
| no "perhaps" for anything that the store decides | none where the store **picks among texts**. A lone yes-or-no keeps its sentence, which must name the store's method that answers it | a `bool` has no order, and nothing to be forgotten. See "What stays a sentence" |

## What it looks like

I compiled the job half of this in a scratch crate against the real `diogenes-job-model`, with a stand-in for `PlanLabel` and a shortened plan type. Nothing was built in the repository.

```rust
// diogenes-ui-model/src/case.rs. A small macro gives each `ALL`, for the report and the matcher.
/// The one thing that is said of a job that has not ended. Exactly one holds.
pub enum JobLineCase {
    CleaningUp, Cancelling, WaitsForAnswer,
    QueuedAtOnce, QueuedForTheDevice, QueuedBehindUnfinished,
    Paused, Stalled,
    MakingFolders, MakingFoldersOfAnUnknownTotal, Bytes, BytesOfAnUnknownTotal,
    NothingToSay,
}
/// Why there are no rows to see.
pub enum ListCase { HasRows, NotKnownYet, NothingFound, NothingFoundInWhatWasRead, FolderEmpty, DocumentEmpty }
pub enum DetailCase { Nothing, TheDocument, OneThing, SeveralThings }
pub enum GoAheadCase { ManyFolders, ManyFoldersSoFar, TooFewBytes, TooFewFiles }

// diogenes-plan: shared, as `PlanPlaceholderCondition` is
pub enum PlanCaseWords<'a> { Says(&'a PlanLabel), NotSaid { why: &'static str } }

// diogenes-plan/src/gnome.rs. No wildcard, by a lint or by review.
impl GnomeJobPresentationPlan {
    pub const fn line(&self, case: JobLineCase) -> PlanCaseWords<'_> {
        match case {
            JobLineCase::CleaningUp => Says(&self.row.cleaning_up),
            JobLineCase::WaitsForAnswer => Says(&self.waiting),
            JobLineCase::Stalled => NotSaid { why: "motion 47" },
            /* the others */
        }
    }
}

// diogenes-store: the order, once, with a table test
impl StoreView<'_> {
    pub fn job_line(&self, job: JobId) -> Option<JobLineCase>;     // `None`: no such job, or it has ended
    pub fn list_case(&self, document: DocumentId, collection: CollectionId, within: Option<EntryId>) -> ListCase;
}
```

A realiser then has one line, `plan.job_presentation.line(case)`, and fills in the numbers.

**Run:** 440 combinations of state, pending command, open question and progress. The function gives GNOME's line of today in 395. In the other 45 it says `Paused`, `Stalled` or `WaitsForAnswer`: the first two are states GNOME has no words for, and the third is `AwaitingDecision` before the store has the question. With the arm for `Stalled` taken out, the compiler says "pattern `JobLineCase::Stalled` not covered".

## Worked example 1: a job that is done, and cleans up

An archive makes many folders that it does not list, and some entries were left out. After the last file the engine takes the empty folders back (`0036` section 5.4). That can take a while: in `0036`'s measurements, taking back the 380,000 folders of one zip took 17 s.

| | What its plan has | Today | With cases |
|---|---|---|---|
| GNOME | "Cleaning up…" | said (`words.rs`, `stopping`) | the same, by `line(CleaningUp)` |
| KDE | **nothing** | the row goes on saying "Extracting", or "Making folders…" if that is still the last snapshot | `KdePlan::line` does not compile until somebody writes a text, or `NotSaid` with a reason |
| macOS | "Cleaning up…" | not built | M8 calls `line`, and has no order to work out |
| Windows | "Cleaning up…" | not built | the same |

The record explains part of KDE's silence: `0027` amendment 37 says "KDE shows a *cancelled* job nowhere". That is no reason for a job that was not cancelled, and KDE's own source knows the difference ("Not by `CleaningUp`: a job that has done everything does that too", `job/mod.rs:332`).
This is by reading, and by running copies of both functions. I have not watched it on a screen, and did not establish that the engine ever sends the "Making folders" combination.

`Stalled` is the same story, and stays motion 47's to word. This ruling gives it a place: after a question, which the engine puts first already, and before the amounts.

## Worked example 2: a search in an archive that was read in part

Somebody stops the listing of a large archive, or its index breaks off. They search in what is there, and nothing matches.

| | What is decided, and where | What they see |
|---|---|---|
| GNOME | `GnomeEmptyPages::of` (`window.rs:453`) wants `DocumentListing::Complete` | an empty list **without a word** |
| KDE | `say_why_it_is_empty` (`adapter.rs:443`) reasons that "of a listing that ended early no more rows come either" | "No items matching the search" |
| macOS | `nothing_found`: "No Results" | whatever M8 reads into "nothing found" |
| Windows | "No items match your search." | the same |

Both plans say only "where a filter finds nothing". Two careful authors read that sentence and wrote two rules, and **no plan, test or special case records that they differ**.
Nor is it clear which is right: "no items match" is a little false when half the archive was never read. With cases the state has a name, `NothingFoundInWhatWasRead`, and each platform must say something, or say why not.

The same list shows a difference that is *meant*. An empty archive says "Archive is empty" on KDE, and nothing on macOS (`docs/research/macos-idiom-rules.md`, item 7). Today the macOS plan has that as an absence. It becomes `NotSaid { why: "Finder says nothing either, as remembered" }`, and the next reader can tell it from an oversight.

So the motion's question, "How many mistakes has the 'perhaps' hidden so far? One is known", has a better answer: at least three, and two of them were found by nothing more than writing out the cases.

## The principle

A condition in a sentence has two properties that a plan is there to prevent. Each reader evaluates it again, and what it leaves out is invisible.
`0001` D3.2 says so already: "every node that varies at run time carries a condition or a policy value". `0018` item 6 excuses what **never varies**, and amendment 29 quoted it without the reason. This proposition restores the ruling; it adds no new one.

It is not a rule language. No case refers to another, nothing is combined, and the plan evaluates nothing. It is the form that XAML settled on: states in a group are "mutually exclusive", and "the control should be using exactly one of the visual states from each of its defined VisualStateGroup groups at all times" ([VisualStateGroup](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstategroup)). Control logic picks the state by name ([VisualStateManager](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.visualstatemanager)). I claim no authority from that, only that a toolkit has lived with it.

### Several at once
The same page says what to do when two things hold together: "make sure that the two states are in different groups". A job's end is one group of `Completed`, `Cancelled`, `Failed`, and one for each of the four `JobAccountClass`es, with the cases none, one and many. The plan's fields have that shape today (`left_out_one`, `left_out_many`, …). How the sentences are joined never varies, so it stays in the documentation.

### What stays a sentence
- What somebody has opened, and how texts are joined, as the motion has it.
- **A lone yes-or-no of the store's**: a setting is locked, nothing can be stored, a fact has no value. The sentence must name the store's method, so that four readers call one thing.
- **Refusals, for now.** They pick among headings and so want cases too, but by the reason and the number of what was refused. I have not worked that partition out and will not pretend to. It is a debt with a name.

By M3.J's counts, cases reach up to 39 of the 55 "perhaps" on GNOME (lines 15, ends 20, doubts 4) and 30 of the 42 on KDE (9, 17, 4). "Up to", because a few of those rows are buttons and leftovers, which go by facts that the store names already.

## Answers to what a ruling must decide

1. A condition on the store's state that picks among texts may not be a sentence. Amendment 29 then ends: "…of all of its kind, **and that never varies**, is part of the plan."
2. Cases, for: a job's line, its end (five groups), its doubt, why a list is empty, whom the details are about. Refusals later; a lone yes-or-no never.
3. The store works it out. `diogenes-plan` cannot, as it may not name a job's state.
4. The order is in that one function. No platform has another until one needs it; see the first objection.
5. They do not count towards "about eight". That limit is for conditions *on nodes*, which multiply. The limit here is another: if a case's documentation needs "unless", or two cases can hold at once, it is two groups.
6. A field for each text, and a total function. A list would need a check for what the compiler does here.
7. **The scenario says the case, and never the app.** `verify` calls the plan's function with it and compares. Cases that no run reached are printed, as unseen words are today.
8. Motion 47 writes the words. Until then `NotSaid { why: "motion 47" }`.
9. Both mends as proposed.
10. The cost comparison is not redone. Resolving at run time would carry the same sentences.
11. One package, before M8.Mac-b and M8.Win-c, which need `ListCase`; the job half before M8.Mac-d and M8.Win-e.

## What it costs

- **Five small types, five functions and five table tests; a total function for each subject in four plan modules; edits in two realisers and in `verify`'s tables.** Real work, for a fault that nobody outside has reported.
- **An indirection.** Whoever wants to know when "Cleaning up…" shows reads the plan's function and then the store's. Today one doc comment says it, though only as well as its author remembered.
- **Scenarios do not write themselves.** The matcher becomes strict only for the cases a run brings about. Without more runs, the gain on the first day is the compiler's and not the matcher's.
- **Shared code takes on a judgement**, below.

They are worth paying now because the price of the other way rises. A sentence costs one reading for each realiser, and two of four are still to be written, by agents who cannot run them.

## Objections

**"Which fact outranks which is idiom, and you move it into shared code."** This is the best one. But the order is shared today, only not in one place: the plans of GNOME, macOS and Windows have the same clause word for word, "unless it was told to cancel or waits for an answer", and KDE's has "A question that is open goes before it". `JobQueueReason` already fixes an order in the job model, for all platforms.
What *is* idiom stays with the platform: the words, whether anything is said, and where. KDE takes a cancelled job off the screen, and its plan says so as `NotSaid`. If a platform ever wants another order, that is a datum in its plan which the function takes as an argument, just as `place_document` takes `DocumentPlacementPlan`. Adding it breaks nothing.

**"The realiser's `match` over the store's `enum` is total already."** It is not. GNOME's `line` tests `CleaningUp`, `Cancelling` and `Queued`, and everything else falls through to the amounts. That is how `Stalled` got past the compiler. One could make both matches total, but then four realisers hold four orders, and "a realiser holds no rules" is not true.

**"Somebody will map a new `JobState` onto an old case and be done."** They can. They then do it on purpose, in one function with a table test, and not by leaving two or four files alone.

**"Mend `Stalled` and keep the tables" (option a).** That mends the instance. The next one is found as this one was: by eye, in a gallery, on a platform that somebody can run. For macOS and Windows there is no such eye yet.

**"A condition on every node is simpler" (option b).** It needs some twenty members that are not independent, and so `not` and `and`, or an order in prose. The motion says this itself.

**"The realiser and the matcher call the same function, so they agree in error."** They share the plan's table, which *is* the plan. They do not share the case: the app gets it from the store, the matcher from the scenario. A wrong order in the store therefore shows as a wrong screen.

## Not checked

Nothing was run on any desktop, and the two disagreements were found by reading at `f27432b`. `ListCase`, `DetailCase`, `GoAheadCase` and the groups of an end were not compiled. KDE's third way of telling, its own trackers, says "Stalled" by itself (motion 47), which its plan would have to state as the reason for its `NotSaid`. AppKit was not looked at for a comparable form.
