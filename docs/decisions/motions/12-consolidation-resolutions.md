# Motion 12 — The consolidation's provisional resolutions (C1–C5, C7, C8)

## Question
Reading decisions 0001–0009 together turned up places where two rulings do
not fit and neither says how to resolve it. `ARCHITECTURE.md`, section
"Unresolved conflicts", lists them with the passages and a provisional
resolution each. C6 is litigated separately (Motion 11). This motion covers
the rest in one sitting; they are small, but they are baked into the seam
types everything else is written against.

## Proposition
Adopt the provisional resolutions as written in `ARCHITECTURE.md`:

- **C1** (`diogenes-archive-model` ↔ `diogenes-job-proto` cycle): the path,
  fingerprint, access-grant and independence types are declared in the data
  crate under their ruled names and re-exported by proto.
- **C2** (`diogenes-archive` ↔ `diogenes-job-engine` cycle):
  `JobStageContext` is declared in `diogenes-archive` and constructed by the
  engine.
- **C3** (how `run_job` receives backends): a third argument, a registry of
  candidates declared in `diogenes-archive`, built by whoever hosts the job.
- **C4** (the store must implement `JobObserver`): the trait is declared in
  `diogenes-job-proto` and re-exported by the host crate.
- **C5** (the UI library depends on archive vocabulary through
  store → job-proto → archive-model): keep the edge, allow-listed; revisit if
  the KDE gallery has to fabricate archive values.
- **C7** (two intents can carry "open"): keep both, with distinct roles —
  `OpenRequested` for a location the platform hands over outside our verbs,
  `OperationRequested` for a designed verb.
- **C8** (realisers told to hold a `JobHandle` they cannot reach): a platform
  job facility is a view of job state in the store; its cancel or pause
  dispatches an intent.

## What the opposition should do
For each item, either concede it in a sentence or propose a specific better
resolution and say what the provisional one will cost later. In particular:
whether C1 and C5 together are a sign that `diogenes-job-proto` should be
split into a generic job protocol and an archive-specific layer *now*, while
there is no code, rather than after the KDE gallery complains; whether C3's
registry should be data (ids resolved by the worker) rather than objects;
and whether C7's two "open" paths can be one.

## The judge must decide
A ruling per item (C1, C2, C3, C4, C5, C7, C8), each with final type names
and the crate each lives in, written so that the M0 seam work can proceed
without asking.
