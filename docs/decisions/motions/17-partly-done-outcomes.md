# Motion 17 — What a caller gets back when an operation over several things did some of them

(Referred by `0026` "Referred to litigation" row 1, with `0021` Deferred 3 and
its amendment 7. Due before roadmap package M4.A, which gives the first
automation surface its replies.)

## Question
*A script opens five archives in one call. Three open; one is not an archive
and one does not exist. What does the script get back, on each platform's
automation surface, and what does `OperationOutcome` look like so that it
can?*

Today (`0021` amendment 7, made by one implementer): those that can be are
opened and stay open, and the outcome is `OperationOutcome::Refused`, naming
each file that was not. `0026` objects: a refusal says "it was not done". A
script that tries the call again opens nothing new and is refused again, and
one that treats a refusal as "nothing happened" is wrong about three windows.

This is not only about `open`. `extract` of a selection in which some entries
fail, a drop of several files of which some are refused, Compress with one
unreadable source: every operation whose parameter is a list has it. The
job's own events already say per-entry what happened (`0008` §3); the
*operation's* outcome does not.

Fixed and not to be reargued: an operation's outcome is typed and the same
value answers a person's gesture and a script (`0002`, `0011` D2); an
unattended origin never raises a prompt (`0012` C8); a job's end is
`JobEnd` with its diagnosis (`0008`, `0024`); what a scripted `open` of
several *waits for* is `0021` Deferred 3's other half and may be ruled here
if the answer needs it.

## Proposition (a strawman, written to be attacked)
**All or nothing for what nobody watches; a list for what somebody does.**

- `OperationOutcome` gains `PartlyDone { done: Vec<…>, not_done:
  Vec<(…, OperationRefusal)> }`, typed by the operation's list parameter, and
  an operation declares whether it can end so (`OperationDeclaration::
  may_end_partly`). Well-formedness rejects the declaration on an operation
  with no list parameter.
- A person's gesture gets `PartlyDone`: the three windows open and one
  message names the other two (as the realisers show today).
- A script's call is **atomic by default**: the store checks every item
  before it does any, and refuses the whole call, doing none, if one would be
  refused. A caller that wants the rest says so with a declared parameter
  (`on_refusal: Stop | Continue`), and then gets `PartlyDone`.
- Each automation surface maps `PartlyDone` to its own habit and the plan
  says how: an AppleScript error with a `partial result` (the `error`
  statement has that parameter; the constant is recalled as
  `kOSAErrorPartialResult` and was not looked up), a D-Bus reply whose
  out-arguments are the two lists, a COM `S_FALSE` with an out collection, a
  non-zero exit status and one line per item on a CLI. Every one of these is
  from memory: check them.

## What a ruling must decide
1. The outcome's type, and whether "some were done" is a third thing or a
   kind of completion or a kind of refusal.
2. Whether a script's call over several things is atomic by default, and
   whether that can even be had for `open` (a file's fitness is known only by
   reading it) and for jobs (an entry fails in the middle).
3. What a caller that retries should see, and how it tells "already open"
   from "opened now".
4. How each of the four automation surfaces says it, with sources for each
   platform's convention.
5. What changes now (the archiver's `open`), what with M4.A, and what waits.

## Things the advocates should weigh
- What Finder, Files, Dolphin and Explorer's scripting surfaces do when a
  multi-file verb partly fails; and what `open(1)`, `xdg-open`, `gio open`
  and `Start-Process` return. Cite, do not recall.
- An outcome that needs a per-platform encoding is a place where the central
  definition and each platform's idiom meet: say who owns the mapping.
- "Intent over correctness": a `Refused` that opened three windows states
  the wrong intent even if every caller copes.
