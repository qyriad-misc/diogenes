# When a thing shows, as data (M8.Both-a; 0054)

2026-12-27. GNOME: GTK 4.24.1, libadwaita 1.10. KDE: Qt 6.12.1, KDE Frameworks 6.33.0. Debug builds, staged by `cargo xtask verify`, under `tools/headless-run`. Every picture named here was opened and looked at.

## What was built

- **A job's line.** `StoreView::job_circumstances` says which of eight things are true of a job, and ranks nothing. Each plan has a `PlanJobLineOrder`: every one of the eight told, silent, or passed over, with its reason. `Stalled` is passed over in all four, until motion 47 is ruled. The words are where they were, behind a `words_for` without a wildcard.
- **Why a list shows nothing.** `StoreView::empty_list_case` names one of five cases, and each plan has something for each or `NotTold` with a reason.
- **Two mends.** `several_selected` is there only where a part can be about the selection. In how many lines a value stands is a field of KDE's plan.
- **`verify`** reads the expected line out of the plan's steps, for a job of which the *scenario* says what it has done to it.
- All four plans have it. The GNOME and KDE realisers go by it; macOS and Windows have no realiser yet, and their plans pass the same checks (C20).

What was filled in or found is in 0054 "Amendments".

## Looked at

| What | GNOME | KDE |
|---|---|---|
| **a paused job that makes folders** | the row goes on saying "Making folders: 27899 of 150000", with its bar: a pause is passed over (`gnome-paused-while-making-folders.png`) | the row says "Extracting" and no count, and the bar stands at 19 %: a job that stands still has no line of ours (`kde-paused-while-making-folders.png`) |
| **a job that is done and cleans up** | "Cleaning up…" under the bar, and the button that cancels cannot be pressed (`gnome-done-and-cleaning-up.png`) | "Cleaning up…" in the place of "Extracting", which is new; the bar is at 100 % and "Stop" can still be pressed (`kde-done-and-cleaning-up.png`). Plasma's list is told the same |
| **a search that finds nothing in a listing that somebody stopped** | the page "No Results Found", "Try a different search", which is new there; it was an empty list (`gnome-nothing-found-in-a-stopped-listing.png`) | "No items matching the search", as before (`kde-nothing-found-in-a-stopped-listing.png`) |
| a listing that was stopped before anything had come | the titles of the columns, and nothing below them (`gnome-listing-stopped-at-once.png`) | the same, and beside it the panel says "Contents: Not known: … to its end" (`kde-listing-stopped-at-once.png`) |

**The first picture of GNOME is of a build that nobody else has.** The app has no way to pause a job there, so its button "Cancel" was made to pause for that one run. The change is in no commit. The other seven are from `verify`, whose runs do the same every time: `job-makes-many-folders`, `job-cleans-up`, `listing-is-stopped`, `listing-is-stopped-at-once`.

**A person can stop a listing on both desktops and keep the window,** and then nothing says that the list is not all of it (0054 amendment 10).

## No word has changed, but those two

- **By test.** Both realisers' tests hold the old code (`line_before`, `words_before`) and compare it with the plan in 497 situations of a real store: every state, every kind of progress, with a question or none, and with each thing that can be asked of a job. GNOME: no difference. KDE: "Cleaning up…" and nothing else. For all four plans the order is compared
  with the old `if`s over all 256 combinations of the eight.
- **By `verify`, before (`d354bb2`) and after:** every name and description in every capture, with numbers left out. GNOME, 214 captures that both have: none is gone and none is new. KDE, 217: what differs is the gallery's, by 0052, which went onto `main` in between, and what a moment decides ("Still being read", "Stalled", which of several files is asked about first).

## The whole of `verify`

At `13c13d9`: **GNOME 224 pass, KDE 244 pass**, nothing that differs and nothing not checked. At `d354bb2`, before, it was 211 and 229. The 13 and 15 more are the runs above and the lines of jobs that others had already. What the plan tells and no run brings about is "Cancelling…" on GNOME, and on KDE nothing.

CI on that commit: `ci`, `linux desktops` (three jobs) and `other hosts` (Windows and macOS) passed.

## Broken on purpose

| Broken | Caught by |
|---|---|
| a step taken out of an order | C20, in the tests of that platform and in `cargo xtask plan --check`; and `verify`'s matcher, for each step in turn (`a_step_that_is_taken_out_of_a_copy_of_the_plan_is_said`, both desktops) |
| two steps swapped (KDE: a pause and folders; Windows: a question and a queue) | `a_jobs_line_tells_what_it_told_before_there_was_an_order…`. No check of a plan can: another order is as sound |
| a ninth circumstance | the build stops in the four plans and in the store; once the four say "nothing", C20 |
| a sixth case of an empty list | the build stops in the four plans |
| a reason emptied, of a step and of a `NotTold` | C20, and the test that each rule cites something |
| `_ =>` put back, in the four `words_for` and in the store | **nothing, at first:** 415 tests of the plans and 8 of the store passed. Clippy refuses it now |
| the store: a pending "resume" ignored; "complete" taken for "every row is there" | `crates/diogenes-store/tests/circumstances.rs` |
| a heading that counts the selection in a part about the document | `a_part_that_is_only_about_the_document_has_no_heading_for_several_things` |

## Not checked

- macOS and Windows: only that the plans are whole. Nothing of it has been on a screen there.
- "Cancelling…" on GNOME is in no run: it is there for two seconds at most.
- A real stall, on any platform. That is M7.E's.
- With Orca: that KDE's view does not announce the same text twice was read, and not heard.
