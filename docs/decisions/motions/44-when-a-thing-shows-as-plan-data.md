# Motion 44 — When a thing shows: data in the plan, or a sentence beside it?

(Raised by M3.J, whose matcher holds the whole plan against the accessibility tree: `docs/research/plan-against-accessibility.md`, "The whole plan, by one matcher"; `0001` amendment 33. With it goes a finding of M3.K, that both Linux realisers hold a rule about the selection.
Due before M8 builds two more realisers from the same sentences.)

## Question
*GNOME's plan has ten texts for the line under a job's name. Which of them stands there when is said in the documentation of `GnomeJobRowPlan`, in English, and once more in the realiser, in Rust. A machine that compares plan and app can read neither, so it cannot see that a text is missing.
Do such conditions become data in the plan, do they stay sentences, or something between; and if data, what is the vocabulary, and who works out which case it is?*

It needs lasting shape: it touches all four plan types, what "a realiser holds no rules" means, and what `0001` calls its oracle.

## What the code does (read, at commit `8162fb8`)

### What is data already

| | |
|---|---|
| `<P>PlanCondition` | the width of the window, and on KDE whether the menu bar is hidden. Three members on GNOME, two on KDE and Windows, one on macOS |
| `PlanPlaceholderCondition` | `NoDocument`, `While(ObservableId)`. **One type for all four plans**, "because it is about the store and not about a toolkit"; "the first whose condition holds is shown" (`crates/diogenes-plan/src/condition.rs`) |
| `shown_when: ObservableId` of a notice; `when_disabled: Hidden` | the definition's own observables |
| `GnomeJobsWindowShown` | one fact of the session, with one member |

### What is a sentence
The matcher needed a special case for each: **29 on GNOME and 23 on KDE**, the largest class of 46 and 55. By what the sentence is about (my sorting of the tables in `xtask/src/verify/against_plan_gnome.rs` and `against_plan_kde.rs`):

| About | GNOME | KDE | For example |
|---|---|---|---|
| **facts that the store has** | **21** | **17** | |
| – the document, its listing, the filter | 8 | 6 | the page for an empty folder; the banner over what was read in part |
| – the selection | 1 | 1 | "{count} Items Selected" |
| – a job: its line, its button, its end | 3 | 2 | "Waiting for another task on the same disk" |
| – a job's question | 5 | 4 | the text for too few bytes, for too few files, for one |
| – a setting | 2 | 2 | locked; nothing can be stored |
| – a refusal; a fact without a value | 2 | 2 | which heading; no row |
| **what somebody has opened** | 7 | 4 | an expander, a list of choices, the search bar, a tab's menu |
| **how texts are put together** | 1 | 2 | several sentences in one label; the colon |

One row can stand for many texts: that of a job's line for 15 kinds of thing on GNOME, that of its end for 20.

**What it costs the matcher.** For a thing marked `Presence::When` it knows the case, since the scenario says it (`Situation`), and it notices what is missing. For one marked `Presence::Perhaps` it notices only that a text is *wrong*: **55 kinds of 110 on GNOME, 42 of 88 on KDE**, nearly all of them the lines, ends and questions of a job and the refusals. Hand-written scenarios cover those one by one.

### The same rule in two realisers
- **The line of a job.** `GnomeJobWords::line` (`crates/diogenes-realise-gnome/src/job/words.rs:96`) tries six things in an order: told to stop, cleaning up, waiting for an answer, queued, making folders, bytes. The order is in the plan as asides ("unless it was told to cancel or waits for an answer"). KDE's `waits_for` (`crates/diogenes-realise-kde/src/job/mod.rs:319`) has a part of the same order.
- **A hole that nobody could see.** `JobState::Stalled` has no words in any plan, and no line of either realiser names it (found by the gallery, and by the second reading for all four). A sentence that is not there is not missed; a member of an `enum` would be.
- **The selection.** `GnomePartRealisation::UtilityPane` and KDE's `InfoPanel` have `several_selected`, and no plan says whether the part is about the selection at all. GNOME counts the selected rows whatever the part describes (`facts.rs:168`). KDE reads the *definition* for it (`describes_now`, `facts.rs:233`). The archiver's part is about the selection, so nothing is seen of it today.
- **How a value is broken.** "One line in the panel, several in Properties" is a sentence over `KdeFactPlan`, and an `enum KdeFactsPlace` in the realiser.

### Where it is decided once already
Next to these there are cases that the shared code settles and every view reads: `JobAccountCounts::standing` ("The only place that decides how loud an end is"), `JobRoomLacking::of` ("The engine asks by the same function"), `StoreView::contents_doubt`, `StoreView::listing`, `DetailPart::describes_now`. No plan refers to any of them by a value; its documentation names them.

## What has been ruled
- **`0001` D3.2:** "every node that varies at run time carries a condition or a policy value (D4)". **D4.2:** "Run-time variation is a condition or a policy, not a rule." **D4.3:** a run-time fact enters as "a new condition variant … or a declared `Observable<bool>`", in one of these "two ways only".
- **`0018` item 6:** "What a node's documentation says of every one of its kind is part of the plan. A tree view's selection mode is not a field, because it **never varies**." `0020` section 5 repeats: "What does not vary is said in the documentation". **`0001` amendment 29** quotes this without its reason. So whether a *condition* may be in the documentation was never ruled; by D3.2 it may not.
- **`0001` "Revisit if"**, three of them:
  1. "A `<P>PlanCondition` enum grows boolean combinators, or passes about eight variants … Conditions are then a rule language in disguise: give resolvers a context argument and resolve at startup".
  2. "A realiser is found re-deriving a decision (branching on an id, a label **or a count** to choose a surface). The plan vocabulary is missing a noun; add it".
  3. The accessibility comparison "needs per-control special cases on two platforms". Amendment 33: it does, by kinds and for no single control; "Whether the cost comparison is to be redone is for a judge; M3.J's advice is that it need not be."
- **`0001` "What the losing side got right":** each such fact "costs a condition variant in a shared type and a match arm in a realiser".
- **`0001` D4.4:** realisers may not name a hint. `DetailSubject` is one, which is why KDE goes through `describes_now`.
- **`0025`** item 1: the condition of a placeholder is shared data. Item 5.4: "A heading that counts the items is the platform's, from `selection_summary`".
- **`0012` E5:** what a realiser is handed of a job is in `job_view.rs` and names no archive type.
- **The owner:** nothing on this in `0019`. `VISION.md`: "Each platform's adapter owns the *idiom*."

## What the platforms do
Read on 2026-12-27; also in `docs/research/plan-against-accessibility.md`, "Conditions as data elsewhere".

| | |
|---|---|
| **Windows: named cases, exactly one at a time.** | A XAML template declares `VisualState`s in groups. "The set of visual states within each VisualStateGroup should be mutually exclusive … the control should be using exactly one", and what can be true together belongs in two groups ([VisualStateGroup](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstategroup)). The control's *code* says which by `GoToState` ([VisualStateManager](https://learn.microsoft.com/uwp/api/windows.ui.xaml.visualstatemanager)) |
| **KDE: named states in the `.rc`.** | `<State name="…">` lists actions to enable and to disable, and the program calls `KXMLGUIClient::stateChanged("…")` ([kxmlgui.xsd](https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlgui.xsd#L407), [kxmlguiclient.h](https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiclient.h#L421)). For actions only |
| **GNOME: a closed word, or an expression.** | A menu's `hidden-when` has the values "action-disabled", "action-missing", "macos-menubar" ([gtkpopovermenu.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkpopovermenu.c#L107)). For anything else a `.ui` file binds a property by a `GtkExpression` |
| **What a list of conditions can become.** | Visual Studio Code's `when` clauses began as context keys and have `!`, `&&`, `\|\|`, parentheses, comparisons and matching ([when clause contexts](https://code.visualstudio.com/api/references/when-clause-contexts)) |

macOS was not looked up. None of these is a guideline for people; they show forms that a toolkit has found bearable.

## The options

### (a) Sentences stay; the matcher keeps its tables
- **Costs:** nothing. The hole of `Stalled` is mended as a text of its own.
- **At its strongest:** the special cases are written down with their reasons, `verify` prints them, and each realiser's tests and the hand-written scenarios hold the job's lines. Ten texts with their documentation read well in one place, where a table of cases does not.
- **Strongest objection:** four realisers will have read the same English four times. Where two disagree, no check sees it; that has happened with the selection already. And D3.2 says otherwise.

### (b) A condition on every node
`shown_when: PlanStateCondition`, one shared `enum` in `condition.rs`, which the store answers: `store.holds(condition, document, job)`.

```rust
pub enum PlanStateCondition { SeveralSelected, FolderEmpty, NothingFound, Unreadable, Incomplete, InDoubt,
    SettingLocked, NothingCanBeStored, JobWaits, JobCancelling, JobCleaningUp, JobMakesFolders, JobTotalKnown, … }
```

- **Gives:** the matcher reads every one, and a reviewer sees it in `plans/`.
- **Strongest objection:** it needs some twenty members at once, more than twice "about eight". And they are not independent: "queued, unless told to cancel or waiting" wants either an order that is again a sentence, or `not` and `and`. That is the "rule language in disguise" for which `0001` has a remedy, and the remedy is to undo `0001`.

### (c) Cases: a closed `enum` for each subject, of which exactly one holds
The store works out *which case* it is, once, in a pure function beside those that are there. The plan says *what each case shows*. No node has a condition of its own.

```rust
// shared, beside `PlanPlaceholderCondition`
pub enum JobLineCase   { Cancelling, CleaningUp, WaitsForAnswer, QueuedBehindOthers, QueuedForTheDisk, QueuedBehindIdleOnes,
                         Stalled, MakingFolders { total_is_known: bool }, Bytes { total_is_known: bool }, SaysNothing }
pub enum ListCase      { Rows, NothingFound, FolderEmpty, DocumentEmpty, Unreadable }
pub enum DetailCase    { Nothing, TheDocument, OneThing, SeveralThings }
pub enum GoAheadCase   { ManyFolders, ManyFoldersSoFar, TooFewBytes, TooFewFiles }

// a plan: a field for each member (as now, so that none can be forgotten), or `Cow<'static, [(JobLineCase, PlanLabel)]>` with a check that it is total
// the store
impl StoreView<'_> { pub fn job_line(&self, job: JobId) -> JobLineCase; pub fn list_case(&self, …) -> ListCase; }
```

- **Gives:** the *order* of the cases stands in one place and is tested there. A new state is a compile error in four plans and four realisers, as `Stalled` should have been. No combinators, for each `enum` is a partition; it is the shape of XAML's groups. Neither the plan's nouns nor its words change.
- **Costs:** four to six small `enum`s, a function and a table test each, the four plan modules and rules, two realisers. The matcher needs from the scenario only which case it has made.
- **Strongest objection:** the store then decides that "waiting for an answer" outranks "queued" *on every platform*. That is a judgement about what a person should read, so idiom, and it moves out of the plan and into shared code. And several cases can stand side by side (a job's end has a sentence for each of four classes), which a partition does not say.

### (d) Resolve at run time after all
What the third "Revisit if" would have a judge weigh again: the resolver gets the context, and the checked-in plan is a snapshot of named contexts.

- **Strongest objection:** M3.J's: the same sentences would then be in the resolver, and every state of a job would want a snapshot. It answers another question.

### What none of them should take in
- **What somebody has opened** (7 and 4): an expander, a closed list, the search bar. The toolkit knows it, the matcher learns it from the gesture it has made, and no realiser decides anything by it.
- **How texts are joined** (1 and 2). It never varies, so by `0018` item 6 the documentation is its place.

### Two mends that belong here and wait for no option
Both are fields, and no conditions:

| | |
|---|---|
| **The selection** | `several_selected` becomes `Option<PlanLabel>`, and the resolver gives one only if the part's `describes` can be the selection. Then neither realiser asks what the part is about. macOS' and Windows' plans have the same field |
| **How a value breaks** | `InfoPanel` and `FormRows` get `values: KdeFactValueLines { OneLineCutInItsMiddle, AsManyAsItTakes }` |

## Proposition (a strawman, written to be attacked)

**Option (c), before M8.** What varies with the store's state is a *case*: a closed, shared `enum` for each subject, of which exactly one member holds, worked out by one pure function in the store and named by the plan, which says what each member shows. A plan's documentation goes on saying what never varies, and nothing else; `0001` amendment 29 is narrowed to that, which is what `0018` item 6 said.
There are no conditions with "and" or "not", and no `<P>PlanCondition` gains a member by this. What a person has opened, and how texts are joined, stays in sentences. The matcher then has no "perhaps" for anything that the store decides, and the last "Revisit if" of `0001` is answered: the ruling stands, and the cost comparison is not redone.

The advocate against champions (a), and says how the next `Stalled` is noticed; or (b); or a (c) in which the *plan* and not the store has the order.

## What a ruling must decide
1. Whether a condition may be a sentence at all, and what amendment 29 then says.
2. If data: conditions on nodes, or cases by subject. For cases, **which subjects**, member by member, and whether an end (several classes at once), a refusal and a setting are among them.
3. Who works out which case it is: the store, a function in `diogenes-plan` (as `place_document`, `0001` amendment 32), or each realiser from what the plan says.
4. Where the *order* of cases stands, and whether a platform may have another one: by a rule, by an override, or not.
5. Whether these `enum`s count towards "about eight variants", and what the limit is for them. Without an answer the next one is argued again.
6. How a plan spells it: a field for each member, or a list with a check that it is total.
7. How the matcher learns which case the app is in. If it asks the app, a wrong answer agrees with a wrong screen; if the scenario says it, someone has to write a scenario for each.
8. What `Stalled` says, or who writes its words (M7.E has the dead share).
9. The two mends: as above, or otherwise.
10. Whether `0001`'s cost comparison is to be redone.
11. When, and which package. M8 needs it or has to be told that it does not.

## Things the advocates should weigh
- Four realisers and one matcher read a plan. Two of the four do not exist, so half of the price of a sentence has not been paid yet.
- Is the order of a job's lines idiom, or a fact about jobs? KDE's row says "waits" in place of the activity; GNOME's says it in a line of its own. Both rank it above "queued".
- The realiser's `match` over a store's `enum` *is* a table from case to label already, and the compiler holds it to be total. What does the plan gain by naming the case, beyond the matcher?
- An override (`0001` D5) can change a word of a job's row and cannot change when it is there. Has anybody wanted to?
- Fifty-five kinds of thing sound like many. How many mistakes has the "perhaps" hidden so far? One is known: `Stalled`, and it was found by eye.

## Meanwhile
As built: the sentences count as part of the plan. A new text whose showing depends on the store's state is not added without saying in the package's report that it adds to these tables. The two mends may be done now, since every option keeps them.

## Not checked
Nothing was run or compiled. The sorting of the 29 and 23 is by reading the reasons in the tables, and a few could stand elsewhere. How many scenarios would be needed to have each case once was not counted. AppKit has not been looked at. How macOS' and Windows' plans word the same conditions was read for the selection and for `Stalled` alone.
