# Motion 08 — Job engine and concurrency model

## Question
Extraction of one 50 GB entry, extraction of 500 000 tiny entries, and the
same for adding — all without the application becoming unresponsive on a slow
disk or network mount, with accurate progress, pause/cancel, conflict
prompts mid-job, and crash-safe output. What is the concurrency model of the
shared core?

## Proposition
**Threads and blocking I/O, not an async runtime.** A job is a state machine
run on worker threads owned by a job engine:
- I/O-bound stages (read archive, decompress, write files) are a bounded
  pipeline with back-pressure; parallelism is chosen per job from what the
  format permits (zip entries are independently decodable; solid archives are
  not) and what the destination device rewards.
- Progress is reported in bytes *and* entries, sampled and coalesced to a
  fixed cadence before it reaches the UI thread, so half a million small
  files cannot flood the UI.
- Cancellation and pause are cooperative tokens checked at chunk granularity;
  a blocked syscall on a dead mount is handled by abandoning the worker, not
  by waiting for it.
- A job that needs a decision (overwrite? password?) parks and raises a
  *prompt* through the UI abstraction; other jobs continue.
- Output is written to temporary names and renamed into place; a cancelled or
  crashed job leaves nothing half-written under a final name.
- Platform job facilities (NSProgress, KJob/KUiServerV2JobTracker, taskbar
  progress, GNotification) are *views* of the engine's jobs, attached by the
  realisers.

## Alternatives the opposition may champion
- **Async (tokio or smol)** with spawn_blocking for file I/O: uniform
  cancellation via drop, easy composition, timeouts.
- **Platform-native job systems as the engine** on each platform (KIO jobs,
  GIO async + GTask, NSOperation/GCD, Windows thread pool/IOCP), with the
  shared core as pure logic called from them.
- **io_uring / IOCP / dispatch-IO completion-based I/O** behind a thin
  abstraction, for the many-small-files case.
- **One process per job**, for isolation and trivially robust cancellation.

## The judge must decide
The execution model; the progress/cancel/pause/prompt contract; the policy
for many-small vs one-huge; and what crash-safety guarantees are promised.
