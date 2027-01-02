# Decision 0040: What the second reader of the store found where the parts of M2 meet: when the app has ended, whose a refusal is, what a stopping job hears; and what a timing gate may assert

## Status

Decided 2026-12-26; ruled by **a single judge without advocates**, who was also the second reader of the store and of the archiver's core as M2 left them, broke the code on purpose,
and applied the rulings. Five packages changed the store on one day; this record says which of their amendments stand and rules what they left open. What has lasting shape and two good
answers was not ruled: see "Referred to litigation".

| Item | Outcome |
|---|---|
| The amendments that change a ruling: 0013 no. 10 and 14, 0008 no. 84 and 86 | confirmed, all four |
| The amendments that fill gaps | they do, but for three, which change something and are right: 0013 no. 8, 0027 no. 5, and M2.G's on the scale session, which item 1 replaces |
| **1. What a timing gate may assert** | ruled and built: that an `update` is slow each time, in optimised code |
| **2. After the app has decided to end** | ruled and built: nothing is begun, and all that was begun is waited for |
| **3. Who hears a refusal that comes when a job ends** | ruled and built: whoever began the job, and a person only after a gesture |
| **4. A job that is stopping** | ruled and built: it is told nothing more |
| 5. What a caller leaves behind | ruled and built: nothing that grows |
| 6. What a worker may not do | ruled and built: end the app by what it says |
| 7. A job that could not be prepared (0032 item 23) | built |
| 8. Two actions that look enabled | ruled, for M3.C and M5.D |
| 9. A script's `extract` and names that are taken | ruled, for M4.B |
| 10. The name of an archive inside another | ruled, for M5.C |
| 11. A name encoding that `rust-zip` does not know | ruled, for M4.B |
| 12. A test of the engine that failed on hosted runners | mended: it was the test |
| 13. What 0033 and 0034 will meet in the store | said, not built |
| 14. How a refusal names the archive | ruled and built: by its file's name |
| "Extract Here" on a file that is not open | **referred** (1) |
| What a definition can say without the app's code | **referred** (2) |

## Decision

### The amendments that change a ruling

| Amendment | | Why |
|---|---|---|
| 0013 no. 10, `ExtractBeside` extracts | confirmed | whoever sets that policy asked for it by name, and the name leaves nothing to a heuristic. 0024 item 2.6 rules how such an archive is read. The shipped policy is unchanged |
| 0013 no. 14, a nested archive whose outer one has closed is refused | confirmed | since 0029 each thing has an answer, and "nothing to do" would be `Done` of something that is not open |
| 0008 no. 84, "what is done stays done" for `InPlaceBestEffort` too | confirmed | a fact about the code, which no test held; `a_cancelled_job_leaves_whole_files_and_nothing_else` does now |
| 0008 no. 86, a hard link finds an entry kept as `x (2)` where nothing is staged | confirmed | `a_hard_link_follows_a_typed_name` goes by every route. It takes the row out of 0032's "Deferred" |

### The amendments that fill gaps

All that the packages listed were read; those about the store and the archiver's core against the code, and those about the engine, `rust-zip` and the realisers (0028 no. 3 to 17, 0031 no. 1 to 5) for what they say. Three are more than that:

- **0013 no. 8** puts `Unattended` where C9.3's table has `Attended`, for a question that was asked of nobody. The table did not see the case. Right: otherwise the app's answer to a script could start a job that asks.
- **0027 no. 5** makes "opens are refused" into "whatever would begin something". Right, and item 2 goes further.
- **0026, by M2.G, on rare inputs** gave up on finding what is slow now and then, and had to. Item 1 replaces it, and item 5.3.

M2.G's other ruling, **when an ended job is forgotten**, is confirmed, with its numbers. That each end is shown before the job goes is held by `tests/forgetting.rs`, and 5000 that ended before a sink which had fallen behind came to four turns. The table of 0030 section 3 has two rows that item 3 corrects.
**0025 no. 10** stands, though its reason has gone (a refusal is told now): 0030 item 5.4 wants what is known before the gesture in `enabled`. But `ENTRIES_ARE_SELECTED` is then false while entries are selected. Whoever gives observables to scripts (M4.A) gives it a name that is true.

### 1. What a timing gate may assert

> **That an `update` is over its budget each time that the same work is done, in code that is compiled as it is shipped. And, where the system says so, that it once stopped to wait.**

1. **Optimised code.** The budget is stated for release builds (0003 D2.5). `diogenes-store`, `diogenes-ui-model` and `archiver-core` have `opt-level = 2` in every profile. Assertions, overflow checks and debug information stay.
2. **The same place in five sessions.** `update` is pure, so a script does the same work at the same place each time, and a machine only ever adds to it. One that is over is tried again, with the whole session, up to five times, and fails if it was over in each.
   There is no "mostly" and no difference between a frequent and a rare input any more, on any system.
3. **A wait is believed at once**, on Linux, where the system counts them. It comes and goes with the timing, and to try again would hide it.
4. Time that Linux says it gave to somebody else is subtracted, as before (0003 item 46).
5. **A gate over shape** (0026 item 1.2: sixteen times the files, less than four times the cost for each) asserts a ratio of two minima, and stays.
6. A test of anything else than time gives its threads the time they need: item 12.

It replaces 0026 item 5.3 and M2.G's amendment to it. "Revisit if" there has come true and is settled by this.

### 2. The end of the app

1. **`QuitDecided { ends: true }` is the end for the store**, and not only while jobs stop. Until the process has gone everything that would begin something is refused, `NotNow`, and another `QuitRequested` is answered alike.
2. Whether a job still runs is asked again after everything has closed, since an app can begin one when it hears of a closing. That one is told to stop and is waited for, however the quit came to be decided.
3. An app is told of no closing of a document that it has closed itself meanwhile.

### 3. Whose a refusal is, when a job ends

0030 section 3, rows 6 and 7, go by what is so when the job *ends*. They now go by how it *began*, which the store keeps with the job and which passes to a job that takes its place or follows from it.

| The job | A refusal then |
|---|---|
| was begun by a request whose caller waited for it, also if that caller has given up since | log: that caller has heard, or would have |
| follows from a gesture (0030 item 3), whoever else waits for the same job | **the person** |
| was begun by anything else: a script that did not wait, a session that is put back, a file that was seen to change | log |

And `beside` names the document that has taken the place of the one in whose window the gesture was made, if that was given up for it (0021 item 3.4). It is the same window.

### 4. A job that is stopping

0012 C8's "a pending cancel absorbs whatever comes after it" holds until the end, also once the job has said `Cancelling` and nothing is pending. The store remembers it and does not go by the last state: since 0036 a job that ran to its end says `CleaningUp` too, and that
one can still be cancelled. What a job has asked goes when somebody cancels it, whatever it said before.

### 5. What a caller leaves behind

1. A parked reply whose caller holds no `PendingOutcome` any more is let go of, now and then. That somebody asked still counts, by item 3.
2. What is said of an argument that does not fit has the first 200 characters of it, in the answer and in the log.
3. A question that an app asks about a document that has closed is about none (0027 item 2.3 says it of a job's).
4. Nothing is said to be in doubt over a list that was stopped before its first entry (0031 item 3.2).

### 6. What a worker says

No event of a job may panic in `update`. One that no job of ours sends (`BackendProbed`, until M6.C) is dropped, with a diagnostic. The worker is apart so that what it reads can take down nothing else.

### 8. Two actions that look enabled

- **"Extract All" on an archive of which nothing could be read**: an observable of the document, false exactly for `DocumentListing::Failed { nothing_listed: true, .. }`. While it is being read, or was stopped, it stays enabled (0007 no. 52). M3.C, which changes the definition and all plans.
- **"Extract Here" under `SingleFileGrant`** stays in M5.D's row. Until then the click is refused, and since 0030 that is told, with what to do.
- `open-entry` that Return invokes while it is disabled is dropped, with a diagnostic, as any action is. Nothing is lost.

### 9. A script's `extract` and a name that is taken

M4.B gives `extract` a parameter with the four values of `JobConflictPolicy`, `ask` being the default: for a script that is "skip and report", as today, and its description says so. No action binds it to the value that replaces. An action that ever does belongs to an operation that is not
`Benign`, and the definition cannot check that.

### 10. The name of an archive inside another

The store keeps it, taken from the outer document's table when the document opens, since that one can close first. `DocumentLocation` stays as it is: a name is no part of where something is. M5.C, with the first nested document that stays open.

### 11. A name encoding that `rust-zip` does not know

It looks for the places where a directory can start before it judges the option, so that a disputed archive is `Disputed` whatever encoding was asked for (0031 item 2.1's aim: a refusal invites the next candidate). An undisputed one is refused as today. M4.B, before a script can set it.

### 12. The engine's test

`a_job_that_fails_ends_when_its_threads_have` gave threads 300 ms that sleep for 50 each, and two hosted runners took longer. The job then gives up on them, by its own rule. The test has 20 s now. The app gives 3.

### 13. What 0033 and 0034 will meet

- **0033.** `update` owns the `JobEnd`, so an account can be moved out of it and need not be copied. Answers clone the ending for each caller, which is cheap while it holds counts, and must not come to hold the account. "Has something to tell" is one `match`, in `forgetting.rs`. A
  job that is put away is still to be forgotten by the same count, or a person who puts everything away keeps more than one who does not. 8 MiB of names freed at once are freed on the UI thread: `collection/free.rs` has the way out.
- **0034.** Nothing in the store stands against it: `Queued { reason }` passes through. `control_pending` of a pause that reaches a job in the queue clears when the job says `Paused`, and only then.

### 14. How a refusal names the archive

By its file's name alone, as the heading over it does. The reader made a gesture (0026 item 6.1), and in a sandbox the folder is one that nobody has seen. The log has the whole path, by the library. One inside another is "This archive" where a sentence begins with it.

## Why

**1.** Three ways were open. *Raise the limit in tests*: then the gate asserts a number that nobody ruled. *Count processor time*: it hides a lock, which was the first thing a gate ever found, and a hypervisor's theft is in it all the same. *Ask for the smallest of several tries*: that is what was
taken, and it is right for this function and not for most, because nothing it does depends on anything but its input. What it cannot see is what comes and goes, and that is why a wait is kept apart.

The unoptimised build was the larger half. The gate that failed measured 1.0 to 1.3 ms of its 2 where the shipped code takes 0.1. No rule about machines helps a gate with so little room.

**2.** The store called it decided and then forgot that. Between the decision and the end of the process lies at least the rest of the turn, and a script's extraction that came in it was begun, said to be running, and killed.

**3.** 0029 made one job many callers', and 0030 asked whether *anybody* waits. Together they silenced the person whenever a script had an interest in the same archive. That `attendance` cannot decide who is told is 0030's own argument, against its own row.

**5.** The state is to be bounded by the definition and by what is open (0003 D2.1). A script is neither.

## What was checked

2026-12-26, rustc 1.97.0, Linux 6.18, 4 cores, other agents' builds all the while. Numbers and how to repeat them: `docs/research/store-collections-at-scale.md`, "The store after M2".

- **Read whole:** `diogenes-store/src` but for `collection/`, and `archiver-core/src` but for `wall_clock.rs`; every `Intent` and `Message` through `update`, with who makes, clears and outlives each piece of state.
- **Faults**, each with a test that failed before: twelve in the store. In the tests of `quitting.rs`, `refusals.rs`, `jobs.rs`, `answers.rs`, `causes.rs`, `several_documents.rs`.
- **The gates**, broken by an application that goes through every row of a million (2.7 ms), one that works for 4 ms, one that sleeps for 3: each fails. Beside eight busy loops on four cores, the hundred documents passed 40 times of 40; 17 of those runs had an `update` that went over and was tried again or excused.
- **Mutants:** `cargo mutants` 27.1.0, one change at a time, over `job_flow/`, `answering.rs`, `refusal.rs`, `prompt.rs`, `state.rs` and `remote/reply.rs`, before the last few commits: 327 tried, 242 noticed (7 of those by a test that never ended), 73 did not compile, 12 not noticed. Over the archiver's `application.rs`, `effects.rs` and `job_preparation.rs`: 58 tried, 34 noticed, 20 did not compile, 4 not noticed. Four of all these could have cost somebody something and have tests now: a waiting caller taken for one that has given up, who would have been told that nobody knows what came of it; a closing that takes back what others had asked of the platform; the line for the log; and that no command reaches a job that has begun, in the archiver. The others: when those who gave up are looked for, twice the number or that and two (3); the length of what is cut short (1); an app's setting, which no definition has yet (2); two changes that change nothing (2); an action that opens without asking opens beside its window (1), known since M1; and in the archiver when ended jobs are swept (2), and which verb a backend is chosen for (1), which no rule asks about yet.

**Not ruled:** 0030 no. 6 (C16), which came from the alert's package while this was written and changes what was ruled.

**Not checked:** a real worker that dies under a real store; anything of this on a desktop, since no realiser changed, nor the sentences of item 14 in a window; quitting with a job on macOS.

## Referred to litigation

| Question | Why it is not decided here | Meanwhile |
|---|---|---|
| **1. How does somebody outside ask to have an archive extracted that is not open?** `extract` is done to an open document (`OperationTarget::Document`), and a file manager's "Extract Here" has files. So the app's most wanted verb has no designed way in, for a script, a service menu or a command line. Candidates: a parameter `disposition` of `open` (0013 C10.4), by which "open" can mean that nothing is opened; a second operation that takes files and answers for each, beside one that takes an open archive, so that two verbs extract; an operation whose target may be either, which every automation surface would have to spell | the verb's name and form on four platforms, which scripts keep. Before M4.B; M5.B needs it | the open policy, which only a composition root sets |
| **2. What may a definition say of a default without the app's code?** Two of `extract`'s are plain facts, "everything" and "the folder that the document is in", and both are `Computed`, so that no plan, script description or dialog can say them. And an operation has a phrase for its activity and each action has its own, but none has the bare verb, so a folder dialog's button is called after its action, "Extract To" and "Extract All", where a person would say "Extract". Candidates: constants for the two, and a phrase; a small language of defaults, which 0015 Deferred 2 wants too for parameters that depend on others; nothing, `Computed` being the way out that was meant for this | the vocabulary, which every definition will use. Before M5.D, which declares the next six operations; with 0015 Deferred 2 | `Computed`, and the dialogs' own words |

## Consequences for other areas

- **Whoever writes a `StoreApplication`** optimises its crate in the dev profile, or its scale session measures the compiler (item 1.1).
- **Realisers.** A `QuitDecided { ends: true }` is final. Nothing else that they use has changed: `JobStartError` has a new variant, and `StoreDiagnostic` too.
- **M5.B** is the first whose app refuses something at a job's end or asks after one. Items 3 and 5.3 are for it.
- **M6.C** takes `BackendProbed` out of the default arm.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **An app that starts a job at every end of a job** never lets the app quit: each is told to stop, ends, and is followed | the first app that chains jobs (M5.B, 0011 Deferred 2) | none does |
| **A call for thousands of files is one `update`** of some 5 µs for each: 4000 take 23 ms | 0026 "Revisit if", first point | recorded as a slow `update` |
| Whoever asks `PendingOutcome::jobs` holds the lock that the store needs at the end of a job, for 0.4 ms with 4000 jobs | M4.A, if an endpoint asks often | nobody asks yet |

## Revisit if

- A gate fails in five sessions at one place and nobody can make the code slow there.
- An `update` stops being pure. Then trying again proves nothing.
- An entry point is found that begins a job, waits, and tells the person nothing of what it was refused at the end.

## Amendments

### 2026-12-26: the first time that item 1.3 was put to use

1. The gate of a million entries failed in CI on the commit of this record, by a wait of 2 ms while the store published. By item 1.3 one is enough, and it was looked into and not tried again: the store started a thread for every snapshot
   that it let go of, and that can wait for the one before (`docs/research/store-collections-at-scale.md`, "The thread that was to spare a wait"). There is one thread now. The rule stands.

The message of the commit that built item 1 calls this record 0038, which was taken meanwhile.

### 2026-12-26: by M3.C

2. **Item 8** is built, as ruled: the observable is `archive-can-be-extracted`. An archive that was refused and then opened anyway can be extracted again.

### 2026-12-26: by M3.A, on item 1.3

3. **"That it once stopped to wait"** is asked by how *long* it had stopped. An `update` that is over its budget by its own work also stops for some microseconds beside other programs, and any stop at all was taken for the cause; the gate of a hundred documents failed so under load. One that is over *because* it waited still fails at once. One that
   would be over without the wait is tried again, as any slow one.
4. **An application that is slow on purpose** does a number of steps and not a time. What takes 6 ms on the clock may have been given one of them, and the gate rightly says nothing.
5. **What the gates assert, then.** Linux: that no `update` works longer than 2 ms at the same place in five sessions, and that none waits its way over 2 ms even once. Windows and macOS: the first alone, by the clock on the wall, so that a wait is found only if it is always there.

### 2026-12-26: by 0047

6. **Amendment 3** let a wait escape: an `update` that worked for 2.1 ms and waited for 3 was tried again. One that is over its budget by its own doing fails at once also if the wait alone was longer than the budget. So amendment 5 is true. Not built: M3.P.

### 2026-12-27: by M3.P, as built

7. **Amendment 6 is built.** `run_scale_session` says so too.

### 2027-01-01: after the third reading, on a test that failed now and then

8. **Item 1.2 holds in the KDE realiser's tests of facts too. This fills a gap.** `tests/facts.rs` counted every diagnostic of the store, and its store has the app's budget of 2 ms, by the clock on the wall. So one `update` that the machine held up failed a test about something else. Made to fail on purpose: 24 of the test program at once on four cores, 200 runs, 31 failures at the five places that count, and each diagnostic that was printed was "`update` took … ms … it may take 2ms", with 3 to 100 ms for an `update` that takes microseconds.
   The budget is kept and judged as item 1.2 has it: each case is a process that does the same each time, so one in which an `update` was over is run again, up to five times, and fails if the same *input* was over in each. Input and not place, since the store's diagnostic does not say the place; a case has few inputs. Every case is judged so, and not only the five that counted. Time that the machine gave to somebody else is not subtracted, and a wait is not believed at once (items 1.3 and 1.4): the running app's store has no clock for either.
   200 runs at the same load afterwards: none failed by it. With 3 ms of sleep before each `Intent::FactsWatched` the cases that have one fail, after five sessions, and say which `update` it was.

### 2027-01-02: the second time that item 1.3 was put to use

9. **The gate of a million entries failed in CI once more by a wait, and the gate is right (confirms item 1.3).** On `9f122caa` publishing took 2.98 ms, in the session that lays out in one list what it finds: 0.17 ms of work, one stop, 2.81 ms of waiting. The next run passed. By item 1.3 it was looked into and not excused, and the test was not changed. **There is such a wait in the app.** In one traced session the store's thread had just handed an old snapshot to the thread that frees, and then stood for 0.9 ms before the lock of the very arena that this thread was freeing into (`docs/research/store-collections-at-scale.md`, "What the store's thread still waits for"). So amendment 1's "There is one thread now" took one cause away and not the last. What is *not* shown is that CI's wait was this one: Linux does not say what a thread waited for, nor tells a stop of some microseconds during which the machine was taken away from a long one. To leave such a failure out, or to try again, would take a new ruling. Not mended: nobody has decided how the rest of a snapshot is to go without that lock.
