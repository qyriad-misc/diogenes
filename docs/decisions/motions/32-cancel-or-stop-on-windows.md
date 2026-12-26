# Motion 32 — Does a running extraction's button on Windows say "Cancel" or "Stop"?

(Referred by `0041` "Referred to litigation" row 3; it touches `0027` item 4.2, `0028` item 7 and
Deferred 3, and the rule for a job's row on Windows. Due before M8.Win-e.)

## Question
*What a person has left after pressing the button depends on where the job writes. Should the button
say so, and can it know?*

Microsoft, read for this motion:

- "Label the button Cancel if canceling returns the environment to its previous state (leaving no
  side effect); otherwise, label the button Stop to indicate that it leaves the partially completed
  operation intact. You can change the button label from Cancel to Stop in the middle of the
  operation if at some point it isn't possible to return the environment to its previous state."
  ([progress bars](https://learn.microsoft.com/en-us/windows/win32/uxguide/progress-bars)). `0041` quotes
  the first sentence from another page and not the second.
- Of "Stop": "Any work in progress or side effects are not discarded." Its key is Esc, as is Cancel's
  ([UI text](https://learn.microsoft.com/en-us/windows/win32/uxguide/text-ui)).

Both pages are of the older guide for desktop apps. Whether the current guidance for Windows 11 says anything of
it was **not found out**, nor what Explorer's button says: `docs/research/windows.md` §7.3 has "Cancel" "as remembered".

What the code does on 2026-12-26 (read; there is no Windows frontend):

- The plan's row and progress frame say "Cancel" for every job (`WindowsJobRowPlan::cancel`). "Entry
  failed" says "Stop".
- What is left is decided by the commit unit: one new folder (`JobCommitUnit::StagedRoot`) leaves
  nothing; files that are merged into a folder that is there (`PerFile`) stay, whole (`0028` item 7).
- The unit is known when the job says `Planned`: `JobExecutionPlan::commit`. The store receives that event and drops the
  plan (`JobEvent::Planned { plan: _, resolution }`, in `job_flow/mod.rs`). So nothing in a view can tell.
- `PerFile` has left nothing until its first file is in place, which is Microsoft's "in the middle".

Fixed and not to be reargued: what a cancel keeps (`0008` §5, `0028` item 7); that the control is
`JobControl::Cancel` whatever it is called (`0012` C8); the words on the other three platforms, unless
the ruling finds that the store's new fact serves them too.

## Proposition (a strawman, written to be attacked)
**The button says "Stop" from the moment at which something stays.**

```rust
// diogenes-store, job_view.rs
pub struct StoreJobState { /* … */
    /// What is left if it is stopped now.
    pub if_stopped: StoreJobRemains,     // Nothing | WhatIsDone
}
// diogenes-plan, windows.rs
pub struct WindowsJobRowPlan { /* … */ pub cancel: PlanLabel, pub stop: PlanLabel }
```

1. The store takes it from the plan's commit unit and the number of entries done.
2. The label changes once in a job, from "Cancel" to "Stop", and never back.
3. Escape, where it stops, presses it under either name. "Entry failed" follows the same fact.

## What a ruling must decide
1. "Cancel" always, "Stop" always, one word for each job, or one that changes while it runs.
2. Whether the store learns what a stop leaves, and in what words that crosses 0012 E5.
3. Whether it answers `0028` Deferred 3 ("Whether “Stop” should say what it costs") at once, on all four platforms.
4. What a progress frame for several jobs says on its title bar's close button, which stops them all.
5. What a screen reader and UI Automation make of a button that is renamed while it has the focus.

## Things the advocates should weigh
- The guide's words suit a merge exactly. They mislead in the other case: for one new folder "Stop" would say that the
  work stays, and it is deleted.
- A label that changes while the pointer is on its way to it. The width of the button changes with it, unless the plan fixes that.
- "Cancelling…" and "Cleaning up…" (`0041` item 13) follow the press. After "Stop", "Cancelling…" reads oddly.
- One word that is slightly wrong, everywhere and always, is what nearly every program has. The cost is a person who expects their folder to be as it was.
- KDE has KIO's "Cancel" and our "Stop" in the row; GNOME has "Cancel" in the row and "Stop" in one dialog. The same question is there, and nobody has raised it.
