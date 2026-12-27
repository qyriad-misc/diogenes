# Brief against motion 44's proposition (c)

**Summary.** The proposition is right that a condition should be data, and wrong about which half of it is shared: the store knows *what is true* of a job, but which of several true things a person reads first, and which of them a platform leaves to its toolkit, is idiom.
I champion **(e), "facts from the store, order from the plan"**: the store says which of a closed set of circumstances hold, the plan has an ordered list of them with what each says, and the first that holds is shown. That is the shape `PlanPlaceholderCondition` already has.
It needs one new `enum`, not "one for each subject", and it makes `Stalled` a compile error and then a failed check on each platform; the proposition's own sketch leaves out `Paused`, which is a hole of the same kind.

## What the proposition gets right

- A condition may not be a sentence. `0001` D3.2 says "every node that varies at run time carries a condition or a policy value"; `0018` item 6 excuses only what never varies. Amendment 29 should be narrowed as proposed. I do not defend (a).
- No `and`, no `not`. A list of twenty flags on nodes, (b), is a rule language on its way.
- It should be done before M8, and the two mends should be done whatever wins.
- What somebody has opened, and how texts are joined, stay out. The cost comparison of `0001` need not be redone.

## The error: these facts are not a partition

"Exactly one member holds" is made true by ranking, and the ranking is the decision. The store's own documentation says the facts overlap: of `is_waiting_for_an_answer`, "The job may well be at work meanwhile" (`crates/diogenes-store/src/application.rs:994`). A job can have a question open and be stalled in another thread, or be paused with 12 of 38 folders made.

The two realisers that exist **already rank and select differently**:

| | GNOME, `job/words.rs:86`–`132` | KDE, `job/mod.rs:111`, `235`, `247`, `319` |
|---|---|---|
| told to stop | "Cancelling…" | no line: the job is taken away from KDE at once, which its plan requires (`KdeJobPlan`: "is shown no more from then on") |
| cleaning up | has words, and wins over "told to stop" | no words in the plan |
| paused | not looked at: the line below it is shown | hides "Making folders", and shows no line of its own |
| amounts | the last line | not in our words: they go to `KJob` |

The motion sees this as its strongest objection and leaves it open. It is not hypothetical, and a shared winner does not merely move a judgement into shared code; it loses information. Once the store has answered `Stalled`, a platform that has no word for that cannot show the *next* true thing, because it was not told what that is.

XAML, the precedent the motion leans on, says the same. Its next sentence after "exactly one" is: "Whenever there's a case where a control is intended to be simultaneously in two states, make sure that the two states are in different groups." And where conditions choose the state by themselves (`StateTriggers`) and two of equal score hold, "the first one declared in the markup file takes precedence" ([VisualStateGroup](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstategroup), read 2026-12-27).
libadwaita: "If multiple breakpoints can be used for the current size, the last one is always picked" ([AdwBreakpointBin](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.BreakpointBin.html)). In both, the conditions may overlap and **the order is in the view's own declaration**. These are precedents of form, not guidelines for people.

So is `0025` item 1, which binds us: placeholders "are tried in the order of the plan, and the first whose condition holds is shown" (`crates/diogenes-plan/src/condition.rs`). (c) would give the plan two opposite answers to "who has the order?", in neighbouring types.

## Where (c) goes wrong

**1. KDE Plasma: a paused extraction that says it is working.** Somebody extracts an archive of many folders and presses Pause in Plasma's notification at 12 of 38.
Today `making_folders` filters on `is_to_stand_still` ("Not of one that stands still"), so our row says "Extracting" and no count. The motion's `JobLineCase` has ten members and **`Paused` is not among them**. By its definition the case is `MakingFolders { total_is_known: true }`, KDE's plan says "Making folders: 12 of 38", and the row goes on claiming it.
Nothing goes red: the match is total over an `enum` that omitted a state. Totality over a hand-picked list is not totality over `JobState`.

Adding `Paused` to the `enum`, or answering `SaysNothing` for it, moves the fault to **GNOME**, whose plan has no words for a pause and whose line then shows how far the job is. (Our GNOME app offers no pause button today, so there this is a fault in waiting.) GNOME would have only "nothing" to show, or the case must carry everything ranked beneath it.

*Under (e):* KDE's list has `StandsStill => Nothing` above `MakesFolders`. GNOME passes `StandsStill` over, with a reason, and its line falls through to the amounts. Both are what is built today.

**2. GNOME: a dead share that takes the numbers away.** Motion 47 is held, and one of its options is to say nothing of our own, as Files does: Nautilus leaves its last amounts standing ([motion 47](../motions/47-what-a-stalled-job-says.md) has the source). (c) forces an answer now, since every plan must say what `Stalled` shows. If GNOME answers "nothing", the line "1.2 GB of 4 GB" *vanishes* when the NAS stops answering, which neither Files nor our app does. To keep it, `Stalled` needs the payload of `Bytes`, and of `MakingFolders`.
On **KDE** the toolkit speaks already: its trackers write "Stalled" at speed 0 ([kwidgetjobtracker.cpp](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L446), [kstatusbarjobtracker.cpp](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kstatusbarjobtracker.cpp#L240)). On **macOS**, Apple asks for feedback when a process stalls. So one platform may put `Stalled` high, one low, and two pass it over.

*Under (e):* each is a line in that platform's rule, and motion 47 can be decided later for each platform without touching the store. Until then all four pass it over **in writing**.

**3. macOS and Windows: a judgement no rule can reach.** Should a stalled job with an open question say "Waiting for your answer" or "“nas” is not answering"? The engine cannot settle it: it reports `AwaitingDecision` only once the job is parked, and otherwise the stall (`pipeline/control.rs:287`). Under (c) the answer is an `if` in `diogenes-store`. It has no `Because`, does not appear in `plans/`, and neither a platform rule nor an override (`0001` D5) can change it. `VISION.md`: "Each platform's adapter owns the *idiom*."

## The alternative

```rust
// diogenes-ui-model: the store and the plan both depend on it, and neither on the other.
/// What can be true of a job that has not ended. Several can be at once. In no order.
pub enum JobCircumstance { ToldToStop, CleaningUp, AsksSomething, Queued, Stalled, StandsStill, MakesFolders, HasAmounts }

// diogenes-store: facts, and no ranking.
impl StoreView<'_> { pub fn job_circumstances(&self, job: JobId) -> JobCircumstances; }   // a set
/// No wildcard: a new `JobState` does not compile until somebody has said what it means here.
fn circumstance_of(state: &JobState) -> Option<JobCircumstance> {
    match state {
        JobState::Queued { .. } => Some(JobCircumstance::Queued),
        JobState::Stalled { .. } => Some(JobCircumstance::Stalled),
        JobState::Paused { .. } => Some(JobCircumstance::StandsStill),
        JobState::Cancelling => Some(JobCircumstance::ToldToStop),
        JobState::CleaningUp => Some(JobCircumstance::CleaningUp),
        JobState::AwaitingDecision { .. } => Some(JobCircumstance::AsksSomething),
        JobState::Planning | JobState::Running | JobState::Committing => None,
    }
}   // `control_pending`, open questions and the progress snapshot add the rest

// diogenes-plan, beside `PlanPlaceholderCondition`
pub struct PlanJobLines {
    /// The first whose circumstance holds is shown.
    pub in_order: Cow<'static, [PlanJobLine]>,
    /// Known, and not told here; what comes later in the order is told instead.
    pub passed_over: Cow<'static, [PlanJobSilence]>,           // { circumstance, because }
}
pub struct PlanJobLine { pub circumstance: JobCircumstance, pub says: PlanJobSays, pub because: Because }
pub enum PlanJobSays {
    Words(PlanLabel),
    ByQueueReason { at_once: PlanLabel, same_device: PlanLabel, unfinished: PlanLabel },
    Amounts { of_a_known_total: PlanLabel, of_an_unknown_total: PlanLabel },
    /// No line, and nothing below it either.
    Nothing,
}
impl PlanJobLines { pub fn line(&self, holds: impl Fn(JobCircumstance) -> bool) -> Option<&PlanJobLine>; }
```

The one shared function evaluates a datum of the plan, "so that realisers go on holding no rules". That is what `0001` amendment 32 allowed for `place_document`.
(The proposition's placement needs mending in any case: `diogenes-store` does not depend on `diogenes-plan`, so `StoreView` cannot return a type that lies "beside `PlanPlaceholderCondition`".)

What today's code becomes:

| | in order | passed over |
|---|---|---|
| GNOME | CleaningUp, ToldToStop, AsksSomething, Queued, MakesFolders, HasAmounts | Stalled, StandsStill |
| KDE | ToldToStop → Nothing, AsksSomething, Queued, StandsStill → Nothing, MakesFolders | Stalled, CleaningUp, HasAmounts |

I transcribed the ranking of both realisers and both lists into a small program and compared them over all 256 combinations of the eight facts (many cannot occur): the lists give the same line every time. That tests my transcription, not the app.

**How the next `Stalled` is noticed**, in three steps:
1. A new `JobState` fails to compile in `circumstance_of`.
2. If it becomes a `JobCircumstance`, a conformance check on each plan fails until that member stands exactly once in `in_order` or `passed_over`. It is a check and not the compiler; the motion offers the same for its list form.
3. A platform's silence is then a line with a reason in `plans/`, which a reviewer can disagree with. That KDE's plan has no words for `CleaningUp`, where the other three have them, would stand there from the first day; neither motion 44 nor 47 lists it as a gap.

**What the matcher does.** Its scenario states facts it has caused ("queued; then cancelled"), and it finds the expected line from the order printed in the plan, as its `holds` already evaluates the plan's other conditions (`against_plan_gnome.rs:249`). The app is never asked which case it is in. Under (c) the scenario's author must know the store's ranking to name the winner, so the test repeats the rule it is testing.

## Which subjects: fewer than proposed

"A closed `enum` for each subject" invents types where answers exist:

- **The detail pane:** `DetailDescribes` (`ui-model/src/scene.rs:286`) is already the case; the `Option<PlanLabel>` mend settles the count.
- **Room:** `JobRoomLacking` is already the case, by `0036`. Many folders is another question's doubt.
- **A list's pages:** they are conditions of the placeholder kind, so they go into an ordered list like that one, not into a `ListCase` that ranks them in the store.
- **A job's end:** a sentence for each `JobAccountClass` that occurred. It is a set, as the motion admits, and already an `enum` with an order. A partition cannot express it.
- **Refusals and settings:** leave them until a second platform disagrees.

For room and ends the matcher's table names the member of the existing `enum`, and the scenario says which occurred. No plan type changes.

## What this costs, and the best reply to it

- One `enum`, one set, one list type, four resolver rules, two realisers. The plan's named fields for a job's line become a list, so forgetting one is caught by a check and not by the compiler. (c) with a field for each member is stronger *there*.
- Eight members is at the edge of "about eight". That limit guards against combinators in `<P>PlanCondition`; here order replaces `not`. My limit: if a list needs the same circumstance twice, or a pair of them, stop and litigate.
- **"The platforms mostly agree, so share the order."** They do agree that a question outranks a queue. Then let the four rules call one helper that returns the common order; a platform departs from it with a `Because`. Sharing a default costs nothing. Fixing it in the store costs every platform its say, and this project exists to keep that.

## Ruling asked for

1. A condition is data; amendment 29 covers only what never varies.
2. A job's line is an ordered list in the plan over `JobCircumstance`; the store reports facts and never a winner.
3. Every circumstance is told or passed over with a reason, checked for each platform.
4. No new `enum` for detail, room or ends. A list's pages follow `0025` item 1.
5. `Stalled` is passed over on all four until motion 47 is decided.
6. Both mends now; the rest before M8. `0001`'s cost comparison is not redone.
