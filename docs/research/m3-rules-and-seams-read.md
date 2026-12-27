# M3, read for its rules and its seams

As of 2026-12-27. Commit read: `4e49793300ca657bc5c54d0dac625c1ac624d065`, and every line number is of that commit. Six commits came to `main` while this was written
(`6c1922d` to `4e1e650`); of the files named here they change GNOME's `job/row.rs`, `settings.rs`, `standard.rs`, plan type and plan by a few lines each, and `against_plan_gnome.rs` by one.

| Area | Wrong | Not of this desktop | Rough | A question | The three worst |
|---|---|---|---|---|---|
| 1. Rules in the realisers | 0 | 0 | 6 | 0 | R1, R4, R2 |
| 2. `Because`s | 3 | 1 | 3 | 0 | W3, W4, D1 |
| 3. An archive in the framework | 0 | 0 | 2 | 2 | R11, Q1, R10 |
| 4. The store | 0 | 0 | 1 | 2 | Q3, Q4, R12 |
| 5. Seams | 5 | 0 | 4 | 0 | W1, W2, W6 |
| 6. The owner's preferences | 1 | 0 | 3 | 0 | W9, R19, R17 |
| 7. The checks | 1 | 0 | 5 | 0 | W10, R20, R23 |
| **All** | **10** | **1** | **24** | **4** | W1, W2, W3 |

## What was read, and what was not run

**Nothing was built and nothing was run**: no `cargo`, no app, no clone. Everything below is *read in the source*. Where it says what a person would see, that follows from the source and nobody has seen it.

Read closely: the realisers of GNOME and KDE without their tests (of GNOME not `name_order`, `width`, `waker` and most of `setting_storage`); in `diogenes-kde-toolkit` the formats, icons, panels, file and message dialogs and the job's row;
`crates/diogenes-plan/src/{gnome,kde}.rs` from the windows on; every rule row of the four `standard.rs` (its id, statement and citation; the citations themselves only where a finding says so); `xtask/src/verify/{mod,accessibility,against_plan}.rs` and most of `against_plan_gnome.rs`. In part: the store, `apps/archiver/core`, the job crates, the gallery, `against_plan_kde.rs`.

Read elsewhere: kjobwidgets 6.33.0; Apple's release notes for macOS 11.3; Microsoft's page on the Items View. The findings of `docs/milestones/m3` and of the earlier readings are not repeated.

## Wrong

**W1. GNOME: a file that has no path here is refused without a word.** `crates/diogenes-realise-gnome/src/shell.rs:159-178`: for a `GFile` without a path there is only a `g_warning!`. If none of the files has one, `open` returns before `hold()` and without a window, so an app started for it should end with nothing on the screen.
KDE's half is `crates/diogenes-realise-kde/src/arrivals.rs:46-53`: a line on stderr, and then an empty window.
Expected: whoever made the gesture is told (0030). The sentence exists already ("Copy it here first."), in the log.
How often this happens depends on the desktop: a share mounted through GVfs has a path only while its FUSE mount is there. Not tried. *Mend now.*

**W2. GNOME: one chosen file without a path throws the whole choice away.** `crates/diogenes-realise-gnome/src/gather.rs:102-107` returns `None` from within the loop. That is what a dismissed dialog gives, so the command does nothing. The log has a line about that one file.
KDE cannot get there, because its dialog offers `file:` only (`crates/diogenes-kde-toolkit/src/file_dialog.rs:23-46`). *Mend now*, with W1: the others go ahead, and the refusal names the one.

**W3. KDE: the row in the window does not say that a job is paused or stalled, and the plan says that it does.** `kde.job.leaves-a-pause-to-the-tracker` and `kde.job.leaves-a-stall-to-the-tracker` (`crates/diogenes-idiom-kde/src/standard.rs:799,814`) keep our line silent, "for KDE's own trackers say that it does".
What they cite writes "Stalled" into the tracker's *label* ([kstatusbarjobtracker.cpp](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kstatusbarjobtracker.cpp), `speed()`), and the label is shown only in the mode `LabelOnly` (`setMode`). Our row asks for `ProgressOnly` (`crates/diogenes-kde-toolkit/src/job.rs:240`).
So in our window a paused job is "Extracting", over a bar that stands. The reason holds for `KWidgetJobTracker` alone, which has a window of its own; for Plasma's notification it was not looked up.
*Litigate*, with motion 47 on a stalled job: **what does a job's row in KDE's window say when the job stands still?** (a) our own line there and silence for the other surfaces; (b) our own line everywhere; (c) as now, with a true reason.

**W4. "No shortcut uses Alt", in two plans that have shortcuts with Alt.** `gnome.action.no-alt-shortcuts` (`crates/diogenes-idiom-gnome/src/standard.rs:92`) beside `<Alt>Return` and `<Alt>Up` (`plans/gnome/outline.txt:15,26`).
`windows.action.no-alt-shortcuts` (`crates/diogenes-idiom-windows/src/standard.rs:76`) beside Alt+Enter and Alt+Shift+P (`plans/windows/outline.txt:23,33`).
The rule means the keys that an app names itself; the platform's own have their rows. `--explain` shows a person the sentence as it stands. *Mend now*: "No shortcut of the app's own uses Alt with a letter, …"; the Windows chord Alt+Shift+P then wants a look, for it is one.

**W5. macOS: what an open panel lets one choose, cited from the list of keyboard shortcuts.** `macos.gather.open-lists-documents` (`crates/diogenes-idiom-macos/src/standard.rs:398-402`) has `KEYBOARDS` as its source, the guidelines' "Standard keyboard shortcuts" (line 34). By its title and its section that page is about keys. *Mend now*: a source on `NSOpenPanel`'s content types, or "no source found".

**W6. KDE: the field that says "Return does not go ahead" is read by nobody but the check that relies on it.** `KdeMessageBoxPlan::dangerous` (`crates/diogenes-plan/src/kde.rs:1394`) occurs nowhere in the realiser or the toolkit.
Which button Return presses follows from the *kind*: `Question` gives the first action, `Warning` the last (`crates/diogenes-kde-toolkit/src/message_dialog.rs:20-27`). Conformance C4 looks at `dangerous` alone (`crates/diogenes-idiom-kde/src/conformance.rs:303-330`).
A plan with `Question` and `dangerous: true` therefore passes, and Return destroys. **No plan has that today**: the resolver gives `Warning` wherever it says `dangerous` (`resolve/asking.rs:77-80,276-284,353-358,400-404`). An authored fragment could.
*Mend now*: the realiser takes the default button from `dangerous`; or C4 asks for both to agree.

**W7. `ARCHITECTURE.md` describes in the present tense what does not exist, and the realisers do not say so either.** `ARCHITECTURE.md:419`: "`GnomeAutomationEndpoint` serves the designed interface on `GApplication`'s own connection". There is no such type; it is M4.E. It is not in the table "Decided and not built" (line 435). The paragraph on dragging and copying out ("One provider serves both") is of the same kind.
Both realisers promise that a noun without code is "never passed over in silence" (`lib.rs:32-33` and `lib.rs:31-32`), and `automation`, which all plans have, is passed over by both `unwritten.rs`. Line 462 has "the conformance properties C1–C17"; there are twenty. *Mend now*: three rows or a tense in the document, one line in each `unwritten.rs`.

**W8. KDE: the plan says how a box is titled, and the realiser titles it otherwise.** `crates/diogenes-plan/src/kde.rs:1916`: "Each box is titled with the job's activity." `crates/diogenes-realise-kde/src/job/ending.rs:25-26` gives a failed job an empty title, "KDE's title for an error".
What the documentation of a plan type says is part of the plan (0001 amendment 29). *Mend now*, in the text: except a failure, which has KDE's own.

**W9. Three failures of the journal that nobody hears of.** `crates/diogenes-job-host/src/journal.rs`:
line 99, `let _ = file.lock_shared();`; line 145, `let _ = std::thread::Builder::new()…spawn(…)`, "Without a thread nothing is swept this time", with `told` at hand; and at 243 the removal of an unfinished journal.
CLAUDE.md: never swallow an error into a fallback without recording it. The worker does complain when it cannot take the same lock (`crates/diogenes-job/src/hosted.rs:194-196`). What follows is debris that stays and that no log explains. *Mend now.*

**W10. `verify`, "the dialogs that came", passes when none came.** `xtask/src/verify/against_plan_gnome.rs:404-430` and `against_plan_kde.rs:413-437` compare the dialogs that are in the captures. With none, the line is a pass: "each is the whole of the one that the plan has: ", and then nothing.
A planned dialog that no scenario brings up is not named by this line. On KDE a dialog whose title the plan does *not* have is skipped (`else { continue }`), where GNOME reports it as a difference.
*Mend now*: none at all is NOT CHECKED; name the entries of `DIALOGS` that never came; make KDE report the unknown one, or say why it cannot.

## Not of this desktop

**D1. Windows: a list that shows one folder at a time has no "Up".** The plan has `OneFolder`, and neither its commands nor its keys have a way to the parent, nor do `docs/research/windows*.md` or the idiom crate mention one. GNOME's plan has it (`gnome.catalog.go-up`).
The breadcrumb leads up by pointer. That File Explorer has Alt+Up is from memory: Microsoft's documentation search gave it for Storage Explorer only. *Later package*: M8.Win-c, with a source.

## Rough

### Rules in the realisers

**Where the line was drawn.** What a field of the plan or the documentation of its type states is the plan's, and a literal that carries it out is not counted. How a toolkit is made to do it (an idle, a debounce, a key that the documentation names) is mechanism. What is neither in a field nor in the documentation, and **a person could see the difference**, is a rule. By that:

| Realiser | Rules | Which |
|---|---|---|
| GNOME | 11 | "Special File"; "Yes"; the patterns of a date and of a percentage; the widest search entry; the width of the columns dialog; its two icons; how many folders the path names and how short; a job row's spacing, wrap and tallest; what a list is sorted by when its column goes; "?" for a number; the step of a number setting |
| KDE | 7 | "✓", and nothing for a special file; the sentence for a job when quitting; the search bar's margin and icon; a page's picture and the least height of a list; the emblem of a link; the space between groups of settings; "?" for a number |
| `diogenes-kde-toolkit` | 1 | which button Return presses goes by the kind of box (W6) |

**R1. What a cell says.** An encrypted file is "Yes" on GNOME (`crates/diogenes-realise-gnome/src/collection/format.rs:97`) and "✓" on KDE (`crates/diogenes-realise-kde/src/collection/cells.rs:53`); a device or a pipe is "Special File" (`:92`) and nothing at all (`:49`). `"{number}%"` (`:170`) and `%x %H:%M` (`:130-131`) are GNOME's too. No plan has any of it, so no `--explain` and no conformance check sees it. The module says that its words are English until there is a design for translation.
*Litigate*: **who says how a value reads in a cell?** (a) a small table of words in each plan; (b) phrases of the definition; (c) the realiser, and the plan's documentation says so.

**R2. GNOME: measures the plan does not have.** `search.rs:87` `WIDEST: i32 = 500` ("the plan does not say"); `column_commands.rs:144` `content_width(400)` and `:170-171` `go-up-symbolic`, `go-down-symbolic`; `location.rs:15,17`; `job/row.rs:17-25` ("The plan says that there is a row and not what room it has"); `settings.rs:237`.
That such a number matters was shown while this was written: `6c1922d` changes the wrap from 34 to 30, because 34 cut off a button at 360 pixels. *Litigate* with R3: **are measures that no guideline gives the plan's?** (a) fields, with a reason each; (b) constants of the realiser, in one table that is named in the plan's documentation; (c) as now.

**R3. KDE: the same.** `search.rs:19-21`, `page.rs:33,36`, `settings/dialog.rs:26`, `collection/cells.rs:27`.

**R4. KDE: a sentence put together by the realiser.** `crates/diogenes-realise-kde/src/prompt/mod.rs:302-307`: `format!("{activity} “{}”", …)`, joined with `", "` at `:226`. GNOME takes this from `job_presentation.one`, and KDE's own plan has it for another box as `KdeGoAheadPlan::about`. Not reached today: `plans/kde/outline.txt:214` has `quit_with_jobs: none`. The store composes it a third time (Q3). *Later*: with whoever next gives KDE that question; or remove the code.

**R5. A sorted column that is put away.** GNOME sorts anew, by the default or by the name (`crates/diogenes-realise-gnome/src/collection/arrangement.rs:188-196`, 0043 section 5). KDE leaves the list sorted by what is no longer there. Two answers, neither in a plan. *Litigate*, small: (a) a field of both lists; (b) the store does it, for all four; (c) as now, and written down.

**R6. "?" where a number should be.** `crates/diogenes-realise-gnome/src/prompt/job.rs:215`, `crates/diogenes-realise-kde/src/prompt/job.rs:157`: "needed ? , free ?". The comment says the engine asks by the same function, so it should not happen. If it does, no log line says so. *Mend now*: one critical line each.

### `Because`s

**R7. A rule whose reason is itself.** `gnome.column.shown` (`standard.rs:1560`), `kde.column.shown` (`:1768`), `macos.column.shown` (`:1514`): "A column that most people need is there from the start." with "no source found; it is what the standing says". It repeats the hint of the definition. *Mend now* or leave: say whose hint it is, and in which file it is changed.

**R8. macOS: the weakest of three sources is the one cited.** `macos.start.open-panel` and `macos.part.no-window-without-a-document` (`standard.rs:238,362`) cite the release notes of macOS 11.3. These speak of SwiftUI's `DocumentGroup` apps, and ours is to be AppKit.
`docs/research/macos-idiom-rules.md:78-95` has better: AppKit's own note for 10.8 (for apps with documents in iCloud) and Apple's sample of a viewer, which does just this. *Mend now*: cite the sample. What a Mac does is for M8.Mac to see.

**R9. Windows: the status line's source is about something else.** `windows.status.items-and-selected` (`standard.rs:260-266`) cites a UI Automation page on counting items in an Items View. That page says it applies to Windows 7 only, and it documents a property for assistive technology, no status bar and no sum of sizes. The comment above the rule names `System.StatusBarSelectedItemCount`, which fits. *Mend now*: cite that.

### An archive in the framework

**R10. A sentence for a person that knows what an app is about.** `crates/diogenes-store/src/invocation.rs:310`: "These are from an archive that is open. Name that archive, or describe the files." Another app would say it, too. *Mend now*, or with Q3.

**R11. What the second app does not exercise.** The gallery is KDE's alone. **GNOME has no second app**; only toy plans in tests stand in for one. On KDE the gallery never has: a document that cannot be read and its way past; a listing in doubt or cut short; leftovers of an earlier run; a share or a flag in a column; a script; a search that finds nothing in what was read. It does have all four of a job's questions, accounts and ends, settings, the filter, notices, the panel and a question of its own.
What is not on that second list is unproven for any app but this one. *Later package*: M8, before a third realiser copies the assumptions.

### The store

**R12. Two things in `update` that are not of its input.** `crates/diogenes-store/src/state.rs:377` stores `std::thread::current().id()` in what is published; `collection/free.rs:28-45` may start a thread, from the drop of a large value. Both are documented and neither changes an answer. A second store fed the same messages has another value in `published_on`. *Not a fault after all*, unless a replay is ever compared field by field.

### Seams

**R13. KDE: two more fields that are ignored without a word.** `KdeSettingsPlan::face` (`crates/diogenes-plan/src/kde.rs:1489`) is never read, and the toolkit sets `Auto` (`settings_form.rs:40`): `List` would do nothing. `KdePartRealisation::InfoPanel { host: _, … }` (`crates/diogenes-realise-kde/src/facts.rs:159-160`) always makes a dock: `Splitter` would do nothing.
The plan has `Auto` and `DockWidget`, so nothing is wrong on screen. *Mend now*: remove the variants, or report them. A test would find the next one: every field of a plan type is read by its realiser or is on a list with a reason.

**R14. Whom an ended job serves is worked out twice outside the store.** `crates/diogenes-realise-gnome/src/job/mod.rs:261-266` ("by the rule of the store (0027 item 1.3), which does not say it of a job that has ended") and `crates/diogenes-realise-kde/src/job/ending.rs:151-160`. Two more realisers would copy it. *Mend now*, or M8.Both-b, which works there: a method of `StoreView`.

**R15. The order of the four classes, twice.** `CLASSES` in `crates/diogenes-realise-gnome/src/job/ending.rs:11` and `crates/diogenes-realise-kde/src/job/ending.rs:95`. A fifth class compiles and is then never told, on either. *Mend now*: `JobAccountClass::ALL` beside the type (`crates/diogenes-job-model/src/account.rs:90`), with a `match` that keeps it whole.

**R16. By which column a row is known is guessed in six places.** "The one with its icon, or the first": GNOME `window.rs:620`, `collection/arrangement.rs:44`, `collection/columns.rs:150,171`; KDE `collection/columns.rs:123,158`; and in both it means a list without icons is known by whatever comes first. *Later*: a field `identifying` of the list.

### The owner's preferences

**R17. Types without `Debug`.** The lint sees public types only. `JobQueueState<T>` (`crates/diogenes-job-engine/src/pipeline/queue.rs:29`), `ChunkPoolState` (`pipeline/extract/lane.rs:133`), and in tests `CountedData` (`tests/support.rs:470`) and `Job` (`crates/diogenes-job-host/tests/equivalence.rs:175`). *Mend now.*

**R18. Short aliases as the name of a thing.** `crates/diogenes-realise-kde/src/prompt/mod.rs:31-32` `Dialog`, `Window`; `menu_bar.rs:18` `Window` again, for **another type**; `actions.rs:67` `Collection` and `page.rs:38` `Actions`, both for `KActionCollection`; `prompt/job.rs:99` `Asked`. In the store `job_flow/mod.rs:351-352` and `remote/reply.rs:21`. *Mend now*, the two `Window`s first.

**R19. Linux: what a disk says of itself is dropped if it cannot be read.** `crates/diogenes-job-engine/src/device/linux.rs:14-16` (also `:105,119,134`): `.ok()`, `.unwrap_or_default()`. Without free space there is no question whether there is enough room, and without the mount no choice for a disk that seeks. That a plan is made without them is right; that nobody can tell why is not. *Mend now*: the report says what it could not read.

### The checks

**R20. A surface of which nothing was found can agree.** About half of the kinds of text may be absent without a difference: rows with `Presence::Perhaps`, directly or through `BY_THE_JOB`, `BY_THE_END`, `BY_THE_REFUSAL`, `BY_THE_DOUBT` (`xtask/src/verify/against_plan_gnome.rs:34-37`, `against_plan_kde.rs:37-40`). `compare_surface` (`against_plan.rs:693-752`) counts what agreed and does not mind if that is none.
0054 section 7 takes `BY_THE_JOB` away, and M8.Both-a is at it. *Mend now*, apart from that: none found is NOT CHECKED.

**R21. A file dialog that was not looked at leaves no line.** `compare_file_dialogs` (`xtask/src/verify/gnome.rs:465-479`, `kde.rs:424`) passes over what does not begin with a file dialog or cannot be invoked there. *Mend now*: a line that names them.

**R22. Whatever stands in a source file counts as a planned word.** `said_without_widgets` (`against_plan.rs:270-315`) takes every string in the engine, the store, the core and the definition: those of tests, assertions and the log as well. So a sentence of the log that reaches the screen passes "words that nobody planned". *Later*: take the sentences by constructor, not by file.

**R23. A frozen window passes.** `NOISE_OF_EITHER` (`xtask/src/verify/mod.rs:437-440`) excuses every line that has "`update` took ", however long it took. *Mend now*: excuse up to a bound, say a second.

**R24. A capture that cannot be read is not missed.** `dumps_below` (`against_plan.rs:1114-1133`) takes what opens, is UTF-8 and begins with "# application "; the rest is left out without a line. *Mend now.*

**What no check sees**, by reading them all: icons; text that is cut off; one thing over another; widths; the order of rows and the times in them; which button Return presses; where the keyboard is; and a field of the plan that no code reads (W6, W7, R13).

## Questions

**Q1. One kind of document, one list.** Both shells take the first browser scene for any document ("With two kinds, and a scene for each, this could not choose", `crates/diogenes-realise-gnome/src/shell.rs:226-237`, `crates/diogenes-realise-kde/src/shell.rs:165-175`), and a window has the first list its plan has. *Owner or later*: **is that a limit of the framework?** (a) yes, and `assert_well_formed` refuses a second; (b) no, and M8 makes the store say the kind; (c) as now, until an app needs it.

**Q2. The word `{archive}`.** It is the name of the framework's argument for a document, with `StoreJobState::archive`, `about_an_archive` (`crates/diogenes-realise-kde/src/wording.rs:35`) and `ExtractAfterDrop`, `ExtractOnPaste` (`crates/diogenes-plan/src/gnome.rs:895-912`) beside it; statements of rules in all four `standard.rs` say "archive". 0052 calls the store an archive app's store and defers its other half. *Litigate* when that is taken up: **what are they called in a framework?** (a) `{document}` and neutral names now, while there are two realisers; (b) with the split of the store; (c) never, and the README says so.

**Q3. Whose words are a refusal's?** The store writes whole English sentences for people: `setting/flow.rs:79-120` ("“…” is set by the administrator of this computer, and cannot be changed here."), `job_flow/quitting.rs:70-97`, `answering.rs:43`, `invocation.rs:310,332,496`. No plan has them, and no platform can say them its own way.
For a locked setting there is a text of the plan as well, so one state has two. The plan's clause for a setting that was not saved is put after the store's "could not be saved: ", an agreement between two crates that only a table in `verify` holds.
*Litigate*: (a) the store refuses with data and each plan has the words, as 0051 did for jobs; (b) the store's words stay, as phrases of the definition; (c) as now for scripts, with plan words where a person is told.

**Q4. The same file by two paths.** An open document is found by its exact path (`crates/diogenes-store/src/document/mod.rs:169-171`), and the realisers make a path absolute and no more. Through a link, or on Windows and macOS in other capitals, the same archive should open a second window. No ruling was found that says so. *Litigate*, small: (a) by the file's identity, as the system gives it; (b) by a resolved path; (c) by the path, and written down.

## What was attacked and held

- **Text from outside** goes through `legible_text` everywhere it was followed to a widget, on both.
- **Unwritten nouns** other than those in W7 and R13 are reported: dragging, copying, selection mode, a progress in the header bar, dialogs as scenes.
- No `todo!` or `unimplemented!` can be reached from a plan. No realiser depends on an idiom crate. KDE's realiser has `#![forbid(unsafe_code)]`.
- `words_for` and `empty_list_case` match without a wildcard, so a new case does not compile unanswered.
- **The rename in the tables of `verify`** (`ab10ee7`) had not been silent: a place with nothing in it is NOT CHECKED, which fails (`against_plan_gnome.rs:478-481`). A test holds that every kind of text has a row and every row a kind.
- `apps/archiver/core/src/application.rs` refuses relative paths and keeps names that are not UTF-8.
- No clock is read inside `update`; time is taken around it, in `store.rs`.
- Of the `expect`s in the job engine on what an archive says, three were looked at (`crates/diogenes-backend-rust-zip/src/session.rs:499`, `end.rs:373`, and `pipeline/extract/questions.rs:198` of the engine). Each has a reason beside it; that none can be reached was not proven. They would end the worker, not the app.

## What was not checked

- Anything on a screen. W1, W2, W3 and Q4 want one run each.
- The citations of the other rules: some 600 rows; about ten were opened. macOS and Windows were sampled.
- GNOME's `setting_storage`, `name_order` and `width`; the bindings and unsafe code of the KDE toolkit; the emitters.
- Whether every message of the store has a test that would fail without it. All are named in the tests, `FactsNotDerived` and `UnlistedFoldersWithoutRows` only indirectly. The wildcard arms of the store one by one. Compile-time claims about `Send`.
- The job crates and `xtask` beyond searches for swallowed errors, `Debug`, aliases and paths. No accident of Windows was found there, and that is no proof.
- `verify`'s scenarios themselves: what each does, and whether `PLACES` is whole.
