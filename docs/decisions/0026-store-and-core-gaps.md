# Decision 0026: What the second reader of the store and the application core found unsaid: many files in one gesture, a listing that was overtaken, an archive opened again, whose words a failure is in

## Status

Decided 2026-12-25; ruled by **a single judge without advocates**, who was also the reviewer of M1.F, M1.G,
M1.J and of what 0021, 0024 and 0025 changed in them, and applied the rulings. The items are gaps found by
reading the code whole, by breaking it on purpose, and by timing it; not questions between two designs.

| Item | Outcome |
|---|---|
| 1. What many files in one gesture may cost | ruled: each the same however many; no number is promised |
| 2. A document that is read again | ruled: the latest listing alone is heard; it is believed when it finds nothing |
| 3. Opening again what somebody stopped reading | ruled: it is read again |
| 4. How long progress may hold a turn | ruled: as long as anything else |
| 5. What a scale session measures | ruled: publishing too; and it fails where the system tells nothing |
| 6. Whose words a failure is in, and which crate has them | ruled: the reader's; `diogenes-job-proto`, until translation |
| A scripted open of several, some refused | **referred to litigation** (1) |
| "Open Anyway" that ends in another backend's listing | **referred to litigation** (2) |
| An app that refuses what nobody waits for | **referred to litigation** (3) |

## Decision

### 1. Many files in one gesture

0021 item 3.1 stands: a request is one `update`, whatever its length.

1. **Nothing that is done for one file of a request may go through all of them**, all open documents or all
   jobs. That holds for the store, for an application's `notice` and `perform`, and for its effect executor. An
   application finds a document's listing with `StoreView::listing`, and not among `StoreView::jobs`, which
   has every job since the start.
2. No number of files is promised. A test holds the shape and not the time: with sixteen times the files, each
   costs less than four times as much (`assert_one_gesture_costs_the_same_for_each_file`, for the store and for the
   archiver).
3. This replaces 0021 amendment 11, whose "about 200" was a defect. The archiver opens about a thousand within
   2 ms now. Longer than that is recorded as any slow `update` is.

### 2. A document that is read again

1. What a listing says is heard only while it is the document's latest: its plan, its entries and its seal. The rest
   (state, progress, end) is about the job and is kept. An application need not stop the earlier one first, though it
   should.
2. A listing that completes and has sent no entries has found that there are none. If the rows shown are an earlier
   listing's, the store has the worker begin the table anew, by an `Ingest` without records.
3. `session_facts`, and with it `is_in_doubt`, go when a new listing begins and no entries are shown. If some are,
   the facts stay until the new listing has its own, since they are about what is on the screen.

### 3. Opening again what somebody stopped

An open that finds its document lists it again if its listing failed (0020 item 1.2) **or was stopped**. This is the
application's to do, as before.

### 4. Progress and the turn

The turn's budget (0003 D2.5) holds for samples of progress as for messages. They still come first. When the time is
up the rest wait for the next turn, which begins behind the job whose sample was taken last; and at least one
message is taken in every turn.

### 5. What a scale session measures

1. Beside each `update`, by itself and against the same budget, the time in which the store publishes what changed. The
   last hold on an old snapshot ends there.
2. Not the executor and not the sink. They are the application's and the realiser's, and the session has neither.
3. Where the system does not say what it took from a thread, all of the time counts, as the documentation has always
   said; and an `update` is over budget if **more than half of those with the same input** are. The code recorded nothing
   there, so on Windows and macOS the session could not fail. The second half is weaker than what holds on Linux: a wait
   that comes and goes is not found there. Without it the hosted macOS runner fails by what it takes from a thread, up to 50 ms at a
   time, and nothing there tells that from a lock.

### 6. Whose words a failure is in

1. **Whoever reads it opened an archive.** They started no job and know of no backend, delegate, listing or entry
   number that they could act on. A sentence names the app as "this app" and never as "here".
2. **A remedy is something that can be done** in the app as it is. "Reload" and "another backend" come back with the commands.
3. `JobFailure::to` is for places that are not about the archive already: a row among jobs, a notification, the log.
   A window's page does not show it, so a sentence must be understood without it.
4. **The words stay in `diogenes-job-proto`**, as 0012 C5.2 has it. See "Why" for what speaks against it.

## Why

**1.** Splitting a request over several `update`s was the other way. The first documents would then be placed in a turn
in which the rest of their request does not exist, and `asked_with`, by which a tabbed window collects them, would depend on
timing. The cost was not in the request but in four loops inside a loop.

**2.** The archiver never lists a document twice at once, so none of this could be seen in the app. But the store gives
any application the means, and an answer that is right by the caller's good conduct is the kind that breaks when M2.G re-lists after a dead
worker and M5 after a change. The epoch, which guards an old order, does not guard this: a listing has none.

An empty archive after a partial one is rare: a download that was opened too early and replaced. What it did was
bad: old rows under a new seal. The jobs of M2 would have refused each of them (0007 D5's check), with a message about an entry that "is no
longer the one that was listed".

**4.** Latest-wins bounds how many samples there are by the number of jobs, and that was taken for a bound. With 0025 an
`update` restates every open document, so a hundred listings cost a hundred times that, in one turn.

**6.4.** For the crate: only there are all the typed ends known; the store, both hosts and the command line get the same words
from it; and it depends on nothing. Against it: "Open Anyway" is a phrase of the definition's, and the sentence that promises it is
this crate's, and nothing holds them together but a person's eye; and a translator gets every text of the app
from the definition but these. The second is decisive once there are translations, and then the typed end would travel to where
the messages are. Moving the sentences before that would only move them.

## What was checked

2026-12-25, rustc 1.97.0, Linux, 4 cores. Numbers in `docs/research/store-collections-at-scale.md`.

- **Item 1.** The archiver's test failed before the fix with 2.1 µs for each of 500 files and 34 µs for each of 8000; after it 1.9
  and 2.8 µs. Release build.
- **Item 2.** Each of its rules has a test in `crates/diogenes-store/tests/several_documents.rs`; the second also one through the
  real workers.
- **Item 5.** 3 ms of sleep in `perform`, with the clock made to say that it knows nothing: the session as it was passed, and
  reported 3.18 ms. As it is, it fails, and passes without the sleep. On the hosted macOS runner it failed as soon as it could, by
  waits of 2.6–49 ms that came to 18 of 300 like inputs. Freeing a snapshot on the store's thread was noticed by neither, since the allocator kept
  the memory; it has a test of its own.
- **Item 6.** Every sentence was read; the two pages that changed were looked at again on both desktops.

**Not checked:** a request of hundreds of files on a desktop: there the windows cost far more than the store. The scale
session on a real Windows or macOS machine; on the hosted ones see the research file.

## Referred to litigation

Each is a question of lasting shape, stated so that it can be put as a motion.

| Question | Why it is not decided here | Meanwhile |
|---|---|---|
| **1. What does a script get back that opened several files, some of which were refused?** 0021 amendment 7 answers with a refusal, though the others were opened and stay open. A refusal says "it was not done" (`OperationOutcome::Refused`). A script that tries again then opens nothing new and is refused again. The candidates: a refusal that opens none; an outcome with a list, one for each file; the refusal as it is | what automation returns, on four platforms. With 0021 Deferred 3, before M4.A | the refusal, naming each file |
| **2. May "Open Anyway" end in another backend's listing?** `Preferred` can find that the reading it opens breaks the bound of 0022 item 1. By 0024 amendment 9 that is `Malformed`, and the chain goes on to a backend that does not look for contradictions. But 0024 item 2.5 stops the chain at a dispute so that this cannot happen, and the person agreed to one reading and not to whatever opens | what a refusal means; the chain's rule. Before M6.B, which brings the second backend | there is one backend |
| **3. How does an application say that it refused something nobody waits for?** `notice` returns nothing and `StoreUpdateScope` has no way to write a diagnostic. The archiver keeps the last such refusal in `ArchiverApplication::refused_open`, which nothing reads: a file manager's verb that is refused leaves no trace. The candidates: `StoreUpdateScope::refuse(OperationRefusal)`; `notice` returns an outcome; an event that a person sees (0011 Deferred 1) | the seam (0011 D2, D5). Before M5.B, whose extracting opens are the first that can be refused | kept in the application |

**Amendments of the day that are more than a gap filled**, and that somebody other than who made them should confirm: 0021
amendment 7 and 0024 amendment 9 (1 and 2 above). 0025 amendment 1: a fourth well-formedness check, which forbids `Always` to every action
that is done to a document. I think it right; it is a rule for every definition to come, and was made by one implementer. The others
fill in what the text left open, or say what could not be built as written.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **An edit of a selection under many folders** copies the map of all of them: 0.9 ms at 10⁴ folders with something selected, 10 ms at 10⁵ | M3.C, which declares the first collection in folders. `RowRanges` shares blocks; the map over it needs the same | the archiver's list is flat: one parent |
| **Jobs are never forgotten**, and a sink goes through them in every turn | M2.I and M2.M, with the job surfaces | some hundreds in an evening |
| **Starting hundreds of jobs.** `InProcessJobHost` starts a thread for each, on the UI thread, and they all run at once | M2.A's scheduling | as it is |
| **A choice that is not offered on a platform** is taken from a script there: `ParamValue::fits` is not told the platform, and 0017 item 5 says of an operation, a parameter and an action that what is not offered does not exist | whoever declares the first parameter with choices (M5.D), in `invocation.rs` | the archiver declares none |
| The notice of an archive that opened by `OpenedLeniently` says that it "describes its contents in more than one way", which nobody has found | M6.B, the first that can bring it about: a sentence for each reason | cannot happen |

## Revisit if

- A gesture of more than some hundred files turns out to be ordinary, with tabs: then the store must open them in portions, and say
  in the opening that more are to come.
- An application wants two listings of one document at once.
- The scale session fails on a hosted Windows or macOS runner without a cause, or an app is seen to wait there for what Linux
  would have shown: those need a clock of their own, which only a crate with a platform in it can supply.

## Amendments

### 2026-12-26: by M2.A

- **Deferred, "Starting hundreds of jobs"** is settled. `start` puts the job into a channel, for both hosts: no thread, no process, no
  disk and no observer on the UI thread. Four run at once, and the rest are `Queued`. Numbers: `docs/research/worker-process.md`.

### 2026-12-26: by M2.G, on ended jobs

A gap filled alone, without advocates.

- **Deferred, "Jobs are never forgotten"** is settled, in the store and not in the sinks: each would have had to decide it again. An ended job is kept
  - as long as it is the latest listing of an open document, since it says whether what is shown is all there is;
  - no longer, if nobody wants to know: a listing that was overtaken, a job that served a document that has closed;
  - otherwise with the last 64 that ended, and those that failed or have something else to tell are counted by themselves, 64 as well
    (`StoreTuning::ended_jobs_kept`). So the one failure among hundreds of files is not pushed out by the successes after it. 64 is more than a list of jobs
    is read for, and few enough to be compared in every turn. It is a default.
- **No end goes unseen.** Jobs are forgotten as a turn begins, and only those whose end the sink was shown in an earlier one, also if hundreds end
  in one turn. What still arrives about a forgotten job is treated as about one that has ended, by its number.
- A sink still goes through the jobs that run and one listing for each open document. Both are what a person has caused and not yet let go of.
- **Item 1.1** has a test for what one job says, among 500 others and among 8000 (`crates/diogenes-store/tests/many_jobs.rs`).

### 2026-12-26: by M2.G, on what the scale session makes of an input that is rare

**Ruled alone, by the implementer, without advocates**: item 5.3 did not see the case, and its "Revisit if" has come true
(`docs/research/store-collections-at-scale.md`, run 51877919208 on the hosted macOS runner). An open comes twice in a session, the machine held up both, and
"more than half" was met by chance. The end of the listing comes once, so there a single stall was enough.

- **Item 5.3, where the system says nothing of what it takes away.** An input that comes ten times or more is judged by one session, as ruled. For a rarer one,
  a session that finds it over budget decides nothing: the whole session is run again, up to five times, and fails if *the same* input was mostly over in
  *each*. Every session begins with a new store and a new application, so the sessions take the application as a function that makes one.
- **Why the session, and not the input.** Repeating the rare inputs within one session would need others that are like them, on a small document or with
  nothing open, and an input that is slow because the document is large would hide behind those. The same script meets the same input in the same state.
- **What it still finds:** all that is slow by what it does, for it is slow five times. That is shown on any system, by a store whose clock knows nothing
  (the tests in `testing/scale.rs`), beside the session that has to fail in `tests/many_documents.rs`, which runs under this rule on Windows and macOS.
- **What it finds less of:** a rare input that waits now and then, for a lock say. Where item 5.3 found it by luck, this does not. Linux does: there one session decides and
  nothing is tried again, and that has not changed.
- **What it costs:** nothing where the first session passes. One that fails for a rare input takes up to five times as long to say so.

"Revisit if" stands, for five sessions in a row.

### 2026-12-26: by 0029 and 0030, as built

Carries out what they rule.

- **"Referred to litigation", 1 and 3** are settled, by 0029 and 0030. `ArchiverApplication::refused_open` is gone.
- **Item 1.1** holds for a call that is answered file by file. The end of a job touches the replies that wait for it and no others. A test holds it, as item 1.2 has it, for a script's `open` through
  `StoreInbox::request` (`apps/archiver/core/tests/many_documents.rs`). Measured on 2026-12-26 in a release build (Linux, 4 cores, other work going on): 2.4 µs for each of 500 files, so 1.2 ms for the
  call, and 3.6 µs for each of 8000. About 800 are within the 2 ms. By `OpenRequested`, with nobody waiting: 2.2 and 3.5 µs, about 900.
- **Items 6.1 and 6.2** hold for a refusal's `message` too (0030 item 5.2). A test looks for ids, parameters and roadmap packages in those of the archiver.

### 2026-12-26: by 0040

- **Item 5.3, and the amendment "on what the scale session makes of an input that is rare",** are replaced by 0040 item 1: optimised code, and the same place in each of five sessions, on every system. "Revisit if", third point, is settled.
- **The amendment "on ended jobs"** is confirmed.

### 2026-12-26: by 0031

- **"Referred to litigation", 2, and "Deferred", row 5,** are settled: "Open Anyway" opens a reading of the backend that found the dispute, or is not offered (0031 items 1 and 2).

### 2026-12-26: by M3.A

- **"Deferred", an edit of a selection under many folders,** is settled in the store (0003 amendment 66), and held by the scale session.
