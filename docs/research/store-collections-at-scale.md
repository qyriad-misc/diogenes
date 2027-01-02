# The store's collections at a million entries

As of 2026-12-25. rustc 1.97.0, Linux 6.18 in a virtual machine with 4 cores and 15 GiB,
`diogenes-store` as roadmap package M1.G left it. All of it verified by experiment; other
builds ran at the time, so times are upper bounds. No toolkit is in any number.

## What `update` costs

*Run:* `cargo test -p diogenes-store --test scale -- --nocapture`, and the same with
`--release`. 10⁶ entries listed in batches of 4096, the selection changed while they
arrive, select all, six orders over a selection of 500 000 rows, an edit during a sort,
every action invoked and answered. 319 `update`s, the store timing each.

| | slowest `update` | which |
|---|---|---|
| release, 3 runs | 0.24, 0.28, 0.28 ms | `SelectionEdited` |
| debug, 3 runs | 0.34, 0.34, 0.56 ms | `SelectionEdited` |

Runs while the machine was busier gave up to 0.56 ms in release and 0.72 ms in debug.

- **The budget of 2 ms holds in a debug build too**, so `[profile.test]` stays as it is
  (0013 Deferred 5).
- **The slow one is an edit of a scattered selection**: 500 000 rows in 1000 ranges are
  some 270 000 ranges after a sort (0003 "What was checked"), and an edit copies them,
  because the publication holds the same ones. With a `Vec<Range<_>>`, whose elements are
  not `Copy`, that took 1.1 ms in release and 2.8–3.5 ms in debug. As one `memcpy` it is
  the figure above. Since then an edit copies only the block it changes (below).
- On the hosted CI runner the same test passes, in 20.7 s; its times are not printed.
  Later it did not: see "The 4 ms on the hosted runner".
- The test takes about 20 s in debug, nearly all of it making and sorting entries.

## What an entry costs

*Run:* the same; the report counts the capacity of every column.

| | bytes for each entry |
|---|---|
| the table (names of 43 letters) | 112 |
| – its name | 43, and 4 for where it ends |
| – its address for jobs: ordinal, name hash, size, CRC-32, data offset | 32 |
| – parent, kind and which facts are known | 5 |
| – a timestamp column | 12 |
| – a ratio column | 16 |
| a snapshot: order, places, folders, two prefix sums | 28 |
| the order by name that the worker keeps | 4 |

An `EntryRecord` is 720 bytes and its allocations. The size column is the size in the
address, and the name column the name, so neither is there twice. The two prefix sums are
12 of the 28 bytes (0003 Deferred 6).

## From a file to rows

*Run:* a test in a clean clone that is **not in the repository**, because no crate below
`archiver-core` may name both the store and a job host (`xtask layout --check`); M1.J's
tests can take its place. `InProcessJobHost` with `rust-zip`, `StoreInbox::observer`,
`DerivationWorkers`, and a loop that runs a turn for every wake. The zip of
`listing-job-scale.md`: 10⁶ empty files, 1000 to a folder. Release build.

| | in the archive's order | names shuffled |
|---|---|---|
| first rows shown | 0.18 s | 0.19 s |
| the job has ended | 0.95 s | 1.0 s |
| all rows shown | about 1 s | about 2 s |
| transitions | 4 | 4 |
| peak memory of the process, first listing | 235 MiB | 250 MiB |
| the same after three sorts with everything selected | 238 MiB | 262 MiB |
| a sort, all selected, until it is shown | 34–82 ms | 90–190 ms |

- Side by side and in folders differ little. In folders and shuffled, a transition has a
  splice for **every one of the 1000 folders**: an adapter must expect that many.
- The sizes in this zip are all 0 and the times all the same, so sorting by those is
  cheaper here than in life.
- A second listing in the same process peaked 30–130 MiB higher, and a fourth no higher
  than the third. Taken for the allocator keeping what threads freed; not looked into.
- The zips of `tests/corpus/` went the same way: 22 are shown and sealed and 12 refused,
  each with the names that `expected/rust-zip.txt` has.

## Not measured, and what could spoil it

- **A UI thread that stands still during a listing.** Batches wait in the store's inbox,
  which has no bound, at about 3 MB each and up to 250 in a second. A nested event loop
  that runs no turns would show it.
- Anything on Windows or macOS.
- Names in other than ASCII letters, whose sort keys take longer to make.

## One update over budget, on the hosted runner only

As of 2026-12-25. `archiver-core`'s scale session failed in CI in nearly every run from commit
11566a9 on, always in the same `update`: `Intent::PromptAnswered`, 3–5 ms in `perform` (`open`), where
this sandbox takes 0.07 ms. By experiment on `ubuntu-latest` (glibc 2.43, run 51818066490; two plain
runs of each of four commits, one run with each setting, listing updates over 0.2 ms):

| Setting | That update over 0.2 ms, at e063eda, 3c419a7, 735287b, 11566a9 |
|---|---|
| none | 0 of 2, 0 of 2, 2 of 2, 1 of 2 |
| `glibc.malloc.mxfast=0` | no, no, yes, no |
| `glibc.malloc.tcache_count=0` | no, no, no, no |
| `MALLOC_TRIM_THRESHOLD_=8000000000` | no, no, no, no (but something else was over 0.2 ms, not looked into) |

It began with 735287b, which adds two fields to a document's state and does nothing in that update but
set one of them. **What I take it for, not shown:** the allocator, handing back to the kernel (or
putting together) what the session freed on this thread before; which update pays for it depends on
the sizes of unrelated things. The session derives on the UI thread, which the app does not.

## The 4 ms on the hosted runner

As of 2026-12-25. Hosted runner `ubuntu-26.04` (glibc 2.43, `CONFIG_HZ=1000`, AMD and Intel hosts);
development machine glibc 2.39, `CONFIG_HZ=250`. From commit `11566a97` on, `ci` failed in the
archiver's scale session in 13 of 16 runs, with 2.5–5.0 ms where the budget is 2 ms. In the 13
runs before it, on the same image, it never had. Four different things were in it, and only the
last two are the machine's.

**1. A wait for the allocator, made by the test itself.** It was nearly always one place, `open`,
which has no lock, thread or system call of its own. Measured on the runner around that `update`:
4.607 ms on the clock, 0.078 ms of processor time, one voluntary context switch and no
involuntary one. So the thread was not interrupted: it waited. `strace -f` there, of one run:

```
5343 munmap(0x7fc974000000, 67108864) = 0                     <0.004460>   diogenes-free
5326 futex(0x7fc98c000030, FUTEX_WAIT_PRIVATE, 2, NULL) = 0   <0.004524>   the store's thread, in `open`
5343 futex(0x7fc98c000030, FUTEX_WAKE_PRIVATE, 1) = 1
```

The address is the lock of an allocator arena. glibc gives memory back to the arena it was
allocated from, and holds the arena's lock while it unmaps. The session made its snapshots on the
store's thread, so freeing one "elsewhere" (`collection/free.rs`) locked the arena that `open`
allocates from. In the app the derivation workers make them, in arenas of their own. **Whatever is
as large as the document must be allocated off the UI thread, not only freed off it.**

It came and went with the layout of the heap. `11566a97` and its two parents only made a
document's state some bytes larger; an extra thread, a wrapped allocator or `--nocapture` made it
go away. Putting the old arrangement back on top of the mended code did not bring it back either
(0 of 36).

**2. A wait for the address space, which the app can have too.** With 1. mended, 1 of 180 sessions
on the runner still failed: 7.1 ms in the `SelectionEdited` that comes right after a sort. That run
was not traced. What was seen in others: while one thread unmaps an old snapshot (24–67 MB, over
1 ms each), another's `mmap` or `mprotect` takes 2.0–4.9 ms, since a process has one lock for its
address space. That edit copied every range of the selection, 2 MB after a sort, and so had to ask
for memory just then. `RowRanges` is now in blocks and an edit copies one or two of 16 KiB. This
makes the wait unlikely and not impossible: any allocation may be the one that needs more
memory from the system.

**3. Another program had the processor.** On the busy development machine an input anywhere in the
session took 4.05–4.07 ms: one tick. In a loop of 300 µs of work, pinned to a processor with a busy
loop, 707 rounds went over 2 ms, and the "waiting on a runqueue" time of
`/proc/thread-self/schedstat` accounted for every one.

**4. A hypervisor had it.** Once in some 40 sessions under load: 2.35 ms on the clock, 1.00 ms of
processor time, no context switch of either kind and no time in line.

### What counts now

The rule is in the documentation of `testing::run_scale_session`: 3. and 4. are subtracted, waits
of any other kind are not. Considered and not done:

- *Processor time against the budget.* It would have hidden 1. and 2.
- *Measuring again, or failing only if it happens repeatedly.* 1. came and went with the timing.
- *A higher limit on CI.* 1. took 2.5 ms in one run and 5 ms in another, like any real pause.

`schedstat`'s first number, the time a thread has run, is brought up to date at a tick: after
300 µs of work it said 0. After `sched_yield` it said 302 (median; 301 to 325). A clock that is late
would *excuse* work, so the session tries it first and does without if it is.

### That it still fails

Beside four busy loops on four processors, and other agents' builds, ten times each. The last three
are the archiver's session, built from the pushed code with one change:

| change | failed |
|---|---|
| none (`cargo test`, a clean clone) | 0 of 10 |
| `perform` works for 3 ms | 10 of 10 |
| `perform` sleeps for 3 ms (stands for a lock or a disk) | 10 of 10 |
| `StoreUpdateScope::start_job` looks at every row | 10 of 10 |

Of the first four runs of `cargo test` one failed, in `progress_is_latest_wins_and_events_are_not`,
which took any diagnostic for a mistake, a slow `update`'s too. That is mended, and the ten are
from after it. A test that asks for no diagnostics must leave `UpdateOverBudget` out or raise the
budget.

The first attempt at the second row spun until 3 ms had gone by *on the clock*, and passed twice in
ten: interrupted, it had worked for only 1.5 ms. That is the rule doing what it says.

Not known: whether Windows' or macOS' allocators make a UI thread wait like this. There the session
subtracts nothing.

## Many files opened by one gesture

As of 2026-12-25, on the machine of the sections above. Since 0021 one `OpenRequested` holds every file of a
request, and is one `update`. Verified by experiment.

*As it was found:* a throwaway test, release build, a `RecordingApplication` that starts a listing for each; one run.

| Files | Opening them | Closing them all, in one `CloseRequested` |
|---|---|---|
| 3 | 0.03 ms | 0.02 ms |
| 50 | 0.29 ms | 0.09 ms |
| 200 | 1.8 ms | 0.38 ms |
| 500 | 7.8 ms | 0.67 ms |

It grew with the square of the number. `document_at` compared each file with every document that was open. The real
archiver had a second such loop that this test could not show: closing a document went through every job there ever was to find its
listing. A third was in its effect executor, outside any `update` and so measured by nothing: it looked for ended jobs with
every effect.

*Since 0026:* `crates/diogenes-store/tests/one_gesture.rs` and `apps/archiver/core/tests/many_documents.rs`, with `-- --nocapture`
(with `--release` where it says so). For each file, the slower of opening and closing; the best of five:

| | each of 500 | each of 8000 | so many fit in 2 ms |
|---|---|---|---|
| the archiver, release | 1.9 µs | 2.8 µs | about 1000 |
| the archiver, unoptimised | 8.1 µs | 9.7 µs | 250 |
| the archiver, release, with its loop over the jobs | 2.1 µs | 34 µs | |

A `RecordingApplication` that writes down each call takes 4 µs for each in release.

*Not measured:* what `InProcessJobHost` takes to start a thread for each, which is on the UI thread too and after the `update`.

## A selection under many folders

As of 2026-12-25. Verified by experiment: a throwaway test, release build, one run. Synthetic folders of three files, all of them
selected, then one row taken out while the publication holds the selection:

| Folders with something selected | that edit |
|---|---|
| 1 000 | 0.08 ms |
| 10 000 | 0.92 ms |
| 100 000 | 10 ms |

`CollectionSelection::by_parent` is copied whole; only the ranges under one folder share their blocks. No app shows folders yet. The
first that does needs this mended (roadmap M3.C).

## The session that could not fail

As of 2026-12-25. `Store` kept an `update` that went over its budget for the scale session only if it had a clock that knows what the
machine took away. Off Linux there is none, so nothing was kept and the session passed whatever happened, on the hosted Windows
and macOS runners too. By experiment, on Linux, with the clock made to say that it knows nothing and 3 ms of sleep in `perform`:
the session passed, with "took: 3.18 ms" in its report. It fails now. So **what this file says of a budget being held was never
shown on Windows or macOS before commit 1d83189.**

What the hosted runners said once it could fail (run 51859507020, an unoptimised build; there all of the time counts):

- **Windows** passed: a million entries, and a hundred documents.
- **macOS** failed three sessions of four. In that of a hundred documents, 16 of 200 like inputs took 2.0–5.7 ms and 4 took 12–49 ms; most were
  under 2 ms. That is a machine that gives the processor to others. But 100 documents of 32 observables take about 2 ms there in such a build,
  the whole budget, where the Linux machine takes 1. In the other two sessions it was the first open of all, 2.5 and 2.8 ms: what is
  loaded and allocated only once.

So there the rule is now that more than half of the like inputs must be over (0026 item 5), and the sessions open one document before the one
they measure.

**As of 2026-12-26 it has failed there without a cause, once**, which is what 0026 names under "Revisit if" (run 51877919208, macOS job,
commit b09b14b, which changed no code that the session runs): `Intent::OpenRequested` took 40.9 ms, of which 18.5 in the application,
and 7.6 ms, of which 0.02. "More than half of those with the same input" is weak where an input comes twice in a session, as this one
does: the archive is opened at the very start, two times, and both were held up. An input that comes some hundred times is
judged well by it. **Since then** an input that comes less than ten times in a session is over only if it was in each of five sessions
(0026, the amendment on rare inputs). If a run with that rule fails as well, it is evidence, and this note is to be corrected.

## Many documents open at once

As of 2026-12-25, the same machine. Since 0025 every input restates the observables of every open document.
`crates/diogenes-store/tests/many_documents.rs`: 100 documents of 32 observables, 100 inputs that open them and 200
about the first of them. The slowest `update` of each run, without what the machine took away:

| Build | Every value changes | None does |
|---|---|---|
| release | 0.12 ms | 0.10 ms |
| unoptimised | 0.94 ms | 0.87 ms |

Nearly all of it is the application's `derive_observables`, and most of that the lookup and the comparison.

## What the store's tests did not notice

As of 2026-12-26. `cargo mutants` 27.1.0, one change at a time, over `diogenes-store` but for `testing/`, `legible.rs` and `collection/{derivation,free,listing,order,ranges,snapshot,table}.rs`,
which were not run; `archiver-core`; and what 0021, 0024 and 0025 changed in `diogenes-ui-model`. The scale sessions were left out, since
each takes 20 s. Some 120 changes went unnoticed. Those that mattered have tests now (`causes.rs`, `several_documents.rs`,
`values.rs`, and in `flow.rs`, `invocations.rs`, `turns.rs`, `many_documents.rs`). Known to survive:

- that an action which opens something *without asking anything first* opens it beside its window (`asked_beside`, `ActionInvoked`): it
  needs an operation that costs nothing, and the store's tests may not name what makes one so. The archiver has none that opens;
- how often a derivation looks whether it is still wanted, and other things that cost time and change no answer;
- that a setting's declared default is read (no definition here has a setting; M3.B);
- fields of the archiver's declarations. A change of those is a change of `plans/`, which `plan --check` finds.

`cargo mutants` with two jobs needs some 8 GB for its copies of this workspace, and more with incremental builds: set `CARGO_INCREMENTAL=0`.

## The store after M2

As of 2026-12-26, rustc 1.97.0, Linux 6.18, 4 cores with other builds going on. By experiment. The rulings are 0040.

**The gates.** The slowest `update` with a hundred documents of 32 observables, of 2 ms: 1.0 to 1.3 ms unoptimised, 0.42 to 0.58 with `opt-level = 1`, 0.10 to 0.13 with 2. The session of a million entries took 25.7, 7.3 and 4.0 s. In CI
(run 51919606159, commit db133a5) one of 200 inputs that all do the same took 3.48 ms; the thread had not stopped to wait, and Linux said that nothing had been taken from it. So what Linux says of a thread does not account for everything a virtual
machine loses, and one try cannot tell. To falsify the rule of five sessions: an `update` that is seen over its budget at one place five times, and is not slow.

**Jobs, questions and callers.** A throwaway test, release build, a `RecordingApplication`, which writes down each call; `update` alone, one run. The largest of thousands were 4 ms, one tick of another program's, and are left out.

| | 300 documents, 500 extractions, a call for 500 files | 300, 5000, 4000 | 1000, 5000, 1000 |
|---|---|---|---|
| an extraction starts, median | 2.6 µs | 2.6 µs | 6.6 µs |
| a job asks; its question is set aside | 2.4; 1.9 µs | 2.4; 2.0 µs | 6.5; 6.1 µs |
| the document of all these jobs closes, with every question set aside | 0.08 ms | 1.0 ms | 0.9 ms |
| the call | 2.3 ms | 23 ms | 3.0 ms |
| one of its jobs ends, median | 6 µs | 27 µs | 13 µs |
| the last one ends, and the answer is given | 14 µs | 70 µs | 27 µs |
| everything closes | 2.1 ms | 20 ms | 6.0 ms |
| "Stop and Quit", with half of the extractions left | 0.1 ms | 1.3 ms | 1.4 ms |
| as many callers as the call has files wait for one job, and it ends | 0.07 ms | 1.2 ms | 0.3 ms |

- **The end of one job costs a call of thousands nothing.** What it costs is that every open document is restated (0025 item 2.2): 4300 of them are 27 µs.
- What is over 2 ms is one gesture about hundreds of things, which 0026 item 1 allows and records.
- 5000 jobs with 20 samples each, and their ends, before a sink that had fallen behind: 4 turns, 17 ms, the longest 4.8 ms. It was shown 2592 ended jobs at once, and 64 were left.

**What the store's tests did not notice.** `cargo mutants` 27.1.0, one change at a time, over `job_flow/`, `answering.rs`, `refusal.rs`, `prompt.rs`, `state.rs` and `remote/reply.rs`, before the last few commits: 327 tried, 242 noticed (7 of those by a test that never ended), 73 did not compile, 12 not noticed. Over the archiver's `application.rs`, `effects.rs` and `job_preparation.rs`: 58 tried, 34 noticed, 20 did not compile, 4 not noticed. Four of all these could have cost somebody something and have tests now: a waiting caller taken for one that has given up, who would have been told that nobody knows what came of it; a closing that takes back what others had asked of the platform; the line for the log; and that no command reaches a job that has begun, in the archiver. The others: when those who gave up are looked for, twice the number or that and two (3); the length of what is cut short (1); an app's setting, which no definition has yet (2); two changes that change nothing (2); an action that opens without asking opens beside its window (1), known since M1; and in the archiver when ended jobs are swept (2), and which verb a backend is chosen for (1), which no rule asks about yet.

## The thread that was to spare a wait

As of 2026-12-26, Linux 6.18, glibc 2.39, 4 cores. The gate of a million entries failed in CI for 2.17 ms of publishing, in which the store's thread had stopped once to wait (run 51940805346, commit 8c1792c). There the store lets go of an old
snapshot, and `collection/free.rs` started a thread for each. By experiment, a program of its own: one thread gives 64 MB back to the system, and 0.2 ms later the main thread hands on the next 64 MB, 60 times, two runs.

| | median | 90 of 100 | longest |
|---|---|---|---|
| a new thread for each | 42, 47 µs | 69, 78 µs | 2.07, 1.37 ms |
| one thread that is there, by a channel | 1.2, 1.4 µs | 2.1, 2.7 µs | 3.3, 2.9 µs |

So since then there is one thread. What I take for the reason: a new thread's stack is an `mmap`, which waits for the lock that a `munmap` holds ("A wait for the address space", above). Not shown: that it was this wait in CI. It did not come here in 36 sessions
with a limit of 0.4 ms, nor beside six busy loops. To falsify: the same failure with one thread.

## Folders that nobody listed

As of 2026-12-26 (0036 section 6), after roadmap package M3.O. Linux 6.18, 4 cores, release build, other work on the machine; one run, and a second within 5 % for all but the last two rows. *Run:*
`cargo test --release -p diogenes-store --test derivation -- --ignored --nocapture what_the_limit`: records through the derivation threads to a snapshot in the store, in folders, no archive and no toolkit. "Without" is
`JobUnlistedFolderLimit::Unlimited`. The time is until all rows are shown; the last column is the slowest `update` of the store.

| | rows | time | slowest `update` |
|---|---|---|---|
| 0036's zip: 200 entries, each 1900 folders deep | 10,200 | 0.03 s | 0.04 ms |
| the same without | 380,200 | 0.50 s | 0.02 ms |
| 0036's test 7: 20,000 such entries | 30,000 | 2.1 s | 0.02 ms |
| a tenth of that without | 3,802,000 | 8.1 s | 0.02 ms |
| 10⁶ entries in 1000 folders, no two neighbours in one | 1,001,001 | 0.72 s | 0.02 ms |
| the same without | 1,001,001 | 0.72 s | 0.02 ms |

- All of test 7 without the limit would be 38 million rows, and was not run. By the 112 bytes above for the table that is over 4 GB (reckoned).
- The 2.1 s are not rows but paths: 20,000 names of 3.8 KB, each hashed part by part and looked for from its deepest folder up. It grows with the letters in the archive's names and not with the folders it makes up.
- `update` never sees how many rows there are, with the limit or without. The limit is there for memory, for sorting, and for whoever looks at the list.

**On the desktops**, headless, with the archiver put together to show entries in folders (the shipped one shows them side by side until M3.C, and there the limit does nothing). A zip of 60 files, each 300 folders deep, with `040/d/` and `040/d/late.txt` listed after them; the limit is passed at the 34th.
The first 34 are folders to look at, the others files called `034/d/d/…/file-34.txt`; the list scrolls to its end. On both, one such file was extracted (alone, in its 300 folders), and the folder `040/d`, which brought `late.txt` and not `file-40.txt` (0036 amendment 15); on GNOME also everything, 62 files
in 18,000 folders. 0036's zip opens and shows its first screen on both. GNOME's list shortens such a name in its middle; **KDE's shortens it at its end, so that the file's own name cannot be read there**, as with any long path in the list as it is shipped. Neither realiser goes into a folder yet, so what is in the first
34 was not seen.

## The end of a job that has much to tell

As of 2026-12-26, Linux 6.18, 4 cores with other builds on them, rustc 1.97.0; the store and its test optimised, the engine not. `tests/job_ends_at_scale.rs` in the store, and
`a_million_entries_left_out_are_counted_to_the_last_and_weigh_little` in the engine, print these.

| | |
|---|---|
| A job that leaves out 1,000,000 entries of 1,000,001: its outcome on the wire | 258 KB, of which the account is 71 KB: 500 names, with a reason each |
| The same account in the store | about 120 KB |
| The most that the engine names, 500 of each of twelve causes with names of a usual length: in the store | 1.5 MB, so that 8 MiB holds five such jobs |
| The most there can be by the limits: text of an account | 3 MiB (twelve times 256 KiB) |
| The slowest `update` of 60 such ends, each with 1000 remarks for the log, of which the oldest accounts go for the newest | 0.5 ms |
| The same if the UI thread frees what is let go of | 1.7 ms |

- What an `update` still pays for is to go through 6000 names once, to know what they take.
- A recording application, which copies every end it hears of, took 2.2 ms for that alone. An app that keeps a `JobEnd` keeps all of this.
- Not measured: names of 60 KB, of which there are at most four or so for each cause; Windows and macOS.

## What somebody waits for

As of 2026-12-26, after roadmap package M3.A. rustc 1.97.0, Linux 6.18, 4 cores with other builds on them (load 3 to 4). *Run:* `cargo test --release -p diogenes-store --test derivation_times -- --ignored --nocapture`, one run; two before it were within
half as much again where the machine was busier. Records through the derivation threads to a snapshot in the store. No archive, no toolkit, nothing selected. Milliseconds from the gesture until the store has the new rows.

| 10⁶ entries | in order, side by side | shuffled, side by side | shuffled, in 1000 folders | names of 110 letters that differ in the last | names with accents, in folders |
|---|---|---|---|---|---|
| first rows of a listing | 8 | 10 | 14 | 12 | 17 |
| all rows | 900 | 1480 | 1640 | 2890 | 1580 |
| a filter that finds a handful | 102 | 111 | 66 | 286 | 103 |
| one that finds nothing | 67 | 75 | 36 | 226 | 88 |
| one that finds everything | 46 | 102 | 95 | 180 | 141 |
| no filter again | 21 | 59 | 66 | 123 | 63 |
| by name, turned round | 26 | 96 | 83 | 73 | 104 |
| by size | 160 | 238 | 123 | 188 | 135 |
| by time | 151 | 381 | 143 | 219 | 144 |
| folders first | 27 | 187 | 81 | 76 | 76 |
| a filter, 5 ms after a sort by size | 92 | 102 | 95 | 229 | 135 |
| the slowest `update` of all, publishing not included | 0.27 | 0.47 | 0.07 | 0.09 | 0.31 |

With 10⁵ entries every one of these takes 2 to 33 ms, but for all rows of a listing (0.3 s, of which 0.25 are the cadence).

- **What moved.** A sort by size took 328 to 384 ms here before numbers were sorted as numbers and not as cells. "From a file to rows" above has 34 to 82 and 90 to 190 ms for a sort: there every size was 0 and every time the same. The listing is as fast as it was.
- **The last row** is a sort that nobody wants any more. It costs the filter after it some milliseconds; the standard library's sort cannot be interrupted.
- **Rows in doubt** come within the cadence of 250 ms, and nothing is sorted for them.
- **Memory:** the process held 200 to 280 MB after the first two columns, 560 at the most in all five, one after the other. A filter adds 5 bytes for each entry for as long as it is there (reckoned: 4 for how far the text has been read, 1 for whether it is shown).
- *The 0.27 to 0.47 ms* are `Message::JobEvent`, one of some 250 in a listing, by the clock on the wall alone; not looked into. In the session of a million entries, where the clock is looked at, the slowest `update` was 0.18 to 0.59 ms, of 2.

**A selection in many folders.** The table in "A selection under many folders" is history: an edit with something selected in each of 20,000 folders is not among the slow ones. Broken on purpose, with the rows of all folders in one block, it takes 2.4 to 2.6 ms and the session fails.

**On the desktops**, headless, debug builds, a zip of 10⁶ files at the root in no order, among them 100 folders. KDE: each of its four columns clicked twice; the list was at its beginning each time (`folder 000`, or the smallest, the largest, the oldest, the newest).
**GNOME: it was not.** Three columns, twice each, and the first row shown was `some file 0000023.txt` every time. While the listing arrives, GTK puts the focus on the row that is first then; others come in before it; and by the rule of 0010 amendment 7 a focused row that is not the first is one that somebody has chosen. So the list follows it, first while the rest arrives and then
through every sort. An archive that lists its files in order does not show it. It is the adapter's to mend (`is_chosen` in `crates/diogenes-realise-gnome/src/collection/adapter.rs`): the store says nothing about focus.

**Not measured:** what a toolkit makes of a filter that changes the rows of many thousand folders (one splice for each); the filter in any window, since both desktops hold it back until M3.G and M3.H; Windows and macOS.

## How much of a folder a search shows

2027-01-01, four cores, release. The worker goes once over the table for it, from the last entry to the first, with each derivation that has a filter (0061 section 7). From the letter to the snapshot being there, 100,000 entries, the middle one of 21, with the same test on the commit before and on this (`how_long_each_letter_of_a_search_in_folders_takes` in `tests/derivation_times.rs`); three runs of each, by turns:

| Typed | 1000 folders in one: before | after | Ten deep: before | after |
|---|---|---|---|---|
| "7" | 7.3 to 7.4 ms | 7.9 to 8.5 | 5.5 to 5.6 | 6.0 to 6.3 |
| "77" | 7.4 to 7.5 | 8.0 to 8.6 | 7.8 to 8.0 | 8.0 to 8.5 |
| "777" | 7.6 to 7.7 | 7.8 to 8.2 | 7.8 to 7.9 | 7.7 to 8.0 |
| "0777" | 7.8 to 7.9 | 7.9 to 8.4 | 7.9 to 8.0 | 7.9 to 8.2 |
| "s", found in all | 5.4 to 5.5 | 6.0 to 6.3 | 5.7 to 5.9 | 6.3 to 6.5 |
| "so" | 5.8 | 6.3 to 6.5 | 6.1 to 6.2 | 6.6 to 6.8 |
| "some" | 6.3 | 6.7 to 7.1 | 6.7 to 6.8 | 7.0 to 7.3 |

Half a millisecond as a rule, and 1.2 between the slowest run after and the fastest before. All of it is on the worker.

## What a wait proves

As of 2026-12-26, the same machine. The gate of a hundred documents failed beside other builds with "it stopped 3 times to wait", for an `update` that had been told to work for 6 ms and did. Since then the session asks how long the thread neither ran nor stood in line. Beside six busy loops and a program that takes and gives back 400 MB, 40 runs of that gate
passed (60 with an earlier form of the rule), and 8 of the session of a million entries; none had an `update` that was over because it waited. An application that sleeps for 3 ms is found at once, with 3.0 ms of waiting.

The other failure under load was the test's. Its slow application worked *until* 6 ms had gone by, and in one run of 25 the machine had given it less than 2 of them.

## What the store's thread still waits for

As of 2027-01-02, Linux 6.18, glibc 2.39, 4 cores. "To falsify: the same failure with one thread", says "The thread that was to spare a wait", above. It came: the gate of a million entries, in the third session (20,000 folders, found in one list), 2.976 ms of publishing, of which the store's thread had waited 2.808 ms in one stop (`ci` 53224184793, first attempt, commit 9f122caa). The second attempt passed.

*By experiment:* `strace -f -tt -T -e trace=futex,munmap,mmap,mprotect,madvise,brk` of one run of `archiver-core --test scale`, which passed. The store's thread is 20381, the one that frees is 20440, and `0x7fa814000030` is the lock of an arena that is not the store's:

```
20381 02:18:53.431980 futex(0x7fa834003c88, FUTEX_WAKE_PRIVATE, 1)         it hands a snapshot on
20440 02:18:53.432025 <... futex resumed>)                                 the other begins to free it
20381 02:18:53.433237 futex(0x7fa814000030, FUTEX_WAIT_PRIVATE, 2, NULL)   it wants the same arena
20440 02:18:53.433881 futex(0x7fa814000030, FUTEX_WAKE_PRIVATE, 1) = 1
20381 02:18:53.434156 <... futex resumed>) = 0 <0.000905>
```

That was in the third session too. Five more times in that run it found an arena's lock taken: once it stopped, for 0.14 ms, and four times the lock was free again before it had. `strace` makes every one of these longer, so 0.9 ms is no measurement of the app. Without it, 12 runs in which every stop was printed had none at all; 12 beside four busy loops on two of the processors had one, of no length.

*What I take for the reason:* `Drop` of `SnapshotRows` and of `EntryTable` hands on the large columns, and whatever else belongs to the snapshot is given back by the store's own thread right after. It was made by a derivation worker too, so it goes back to the worker's arena, which the other thread is locking and unlocking for each column, and holds while it gives memory back to the system: 0.7 to 1.1 ms for 64 MB in this trace, and 2 to 5 on the hosted runner (above). Not shown: which piece it was, and that CI's wait was this one.

*What could be tried:* to hand on the whole snapshot, its shell included, in one piece, so that the store's thread frees nothing that it did not make. *To falsify:* the trace above without a `FUTEX_WAIT_PRIVATE, 2` of the store's thread, in ten runs.
