# Motion 18 — May "Open Anyway" end in another backend's listing?

(Referred by `0026` "Referred to litigation" row 2 and `0024` amendments 9
and 24. Due before roadmap package M6.B, which brings the second backend;
until then there is one backend and the question cannot arise.)

## Question
*A person is told that an archive describes its contents in more than one
way, and chooses "Open Anyway". The reading they agreed to turns out to break
the bound of `0022` item 1 (its entries share more bytes than is allowed).
What then?*

`0024` item 2.5 stops the backend chain at `Disputed` on every platform, so
that a backend which does not look for contradictions never quietly opens
what a careful one refused. "Open Anyway" is `ArchiveOpenOptions::reading =
Preferred`. By `0024` amendment 9 (made by one implementer), a preferred
reading that breaks the bound is `Malformed`, and `Malformed` lets the chain
go on to the next candidate, recorded as `OpenedLeniently`. With a second
backend, the person who agreed to *one reading from the careful backend* may
then be shown *whatever a different backend makes of the file*, under a
notice whose words ("describes its contents in more than one way") are about
something else.

Fixed and not to be reargued: the line of `0024` (how many places the end
records say the directory starts); `Disputed` stops the chain; the way past
is in the seal and not in `EntryCheck`; no sentence a person reads names a
backend or an offset; the ordered, overridable `BackendRule` chain of `0007`
and `0014`; the bound of `0022` item 1.

## Proposition (a strawman, written to be attacked)
**Consent is to a reading, and it does not travel down the chain.**

- Once an open carries `Preferred` or `At(_)`, the attempt is **pinned to
  the backend that reported the dispute**: `ArchiveOpenOptions` gains
  `only: Option<BackendId>`, set by the store from the `Disputed` error it is
  answering, and the chain's rule is that a pinned attempt has one candidate.
- A pinned reading that breaks the bound ends in a refusal with its own
  sentence ("This archive cannot be opened safely…"), a new
  `BackendAttemptError::Unsafe` or the existing `Malformed` with a reason,
  and no further way past for a person. A script may still name another
  backend outright through the override that `0014` already gives it.
- `OpenedLeniently` keeps one meaning: a later candidate opened what an
  earlier one called malformed, *with no dispute in play*.

## What a ruling must decide
1. Whether the chain goes on after a way past fails, and if not, where the
   pin lives (options, seal, store, the rule chain).
2. What a person is told at the second refusal, and whether there is a
   second way past.
3. What `OpenedLeniently` means, and which sentences go with which reasons
   (`0026` Deferred row 5 notes that today's notice would be untrue).
4. What a script can still do, and how it says so.
5. What is built now, with one backend, so that M6.B cannot get it wrong: a
   test with a second, careless test backend is in reach today.

## Things the advocates should weigh
- The owner's standing preference: "A good default is a default, not a
  ceiling", and heuristics "must be overridable by a caller who knows
  better". A pin is a ceiling for a person unless something else lifts it.
- Platform backends (KIO, libarchive via gnome-autoar, Apple's Archive
  framework) will be the later candidates, and none of them looks for
  contradictions: this is the parser-differential hole `0024` was litigated
  to close.
- A person who chose "Open Anyway" has already been told the file is
  suspect. Is a second, more lenient open what they asked for, or the
  opposite?
