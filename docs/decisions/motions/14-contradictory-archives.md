# Motion 14 — An archive that contradicts itself: refuse it, or open it and say so

## Question
A ZIP file can describe its contents more than once (end records, the central
directory, each entry's own header, zip64 records, Unicode Path fields), and
the descriptions can disagree. Different readers then show different people
different files, which is how a scanner is shown one archive and a user
extracts another. `0007` D3 has the central directory decide, and `0022`
(a single judge's ruling, 2026-12-25) extended that: `rust-zip` now **refuses**
an archive whose end records contradict each other or the directory, and
reports a per-entry `LocalNameDisagrees` where an entry's own header names it
differently. `0022` then referred three questions it could not decide alone,
because each fixes a wire format or part of an entry's identity:

1. **One anomaly per entry does not scale.** `LocalNameDisagrees { ordinal }`
   is pushed once per entry. A 47 MB archive of 10⁶ such entries makes 56 MB
   of anomalies, held by the session, the resolution and each copy of the
   event; they travel in one `Planned`, and a frame is 16 MiB (`0014` Deferred
   1, `0016` Deferred 1).
2. **Which other contradictions have a name.** There is no `ArchiveAnomaly`
   for data after the archive, for bytes between entries that no record points
   to, for an own header that gives another size, method or checksum, nor for
   entries that share data within `0022` item 1's limit. `rust-zip` knows the
   first and says nothing. M2.E (zip reading) needs the third.
3. **How a person who knows better opens what is refused.** `0007` relies on
   a more lenient candidate later in the chain, recorded as
   `ArchiveReported::OpenedLeniently`. On Windows the zip chain is `rust-zip`
   alone, so there is none. And not every contradiction is an attack: Go's
   own test file `test-badbase.zip` merely has a wrong directory length, and
   today it cannot be opened at all.

The owner's standing preferences bear directly (`CLAUDE.md`): "A good default
is a default, not a ceiling. Heuristics … must be overridable by a caller who
knows better"; "Never swallow an error into a fallback without recording that
it happened"; "Error and diagnostic messages are a feature."

Fixed and not to be reargued: the backend roles and the ordered, overridable
`BackendRule` chain (`0007`, `0014`, `0016`); `DestinationRoot::enter` as the
containment guarantee for extraction (`0016`); the store's state bounded by
the definition and not by document size (`0003`); `0022` items 1 (shared
bytes bounded by the file's length) and 3–5.

## Proposition (a strawman, written to be attacked)
**Refusal stays the default, and leniency is an explicit, recorded option.**

- `ArchiveOpenOptions` gains `contradictions: ContradictionPolicy`, with
  `Refuse` (the default) and `DirectoryDecides`. Under `DirectoryDecides` the
  backend opens what it would have refused, lists what the central directory
  it chose says, and reports each contradiction as an archive-level anomaly.
  The option is part of the seal, so a lenient listing is never mistaken for a
  strict one.
- The UI reaches it through the failure itself: the unreadable-archive page
  (`0020`) of a contradictory archive offers "Open Anyway" beside its remedy.
  Automation passes the option by name. Nothing remembers the choice.
- Anomalies that can hold for every entry stop being a list: they become one
  archive-level value with a count and the first few ordinals
  (`LocalNamesDisagree { count, first: [ordinal; ≤8] }`), and the entry's
  record carries a flag bit so the list can still point at each one.
- The named contradictions are exactly: trailing data after the archive;
  unreferenced bytes between entries; an own header that disagrees on size,
  method or checksum; entries that share data. Each is an anomaly, none is a
  refusal, and extraction of an entry whose own header disagrees fails for
  that entry with the reason.

## Alternatives the opposition may champion
- **Open by default, and say so loudly.** An archive *manager* that will not
  show a file's contents is less useful than the tools the user will reach
  for next, and those tools are more lenient and say nothing. The danger of a
  contradictory archive is in trusting one view of it; a viewer that lists the
  directory's view under a standing notice ("this archive describes its
  contents in more than one way; other programs may show different files")
  informs where a refusal only obstructs. Refusal is then kept for what
  cannot be listed at all, and the strict behaviour is the option (for
  scripts, scanners and the paranoid).
- **Show the disagreement itself.** Where two directories exist, offer both
  as the document's alternative readings instead of choosing; the user is the
  only party who can say which was meant.
- **Leniency belongs to the chain, not to an option.** A second, lenient
  `rust-zip` candidate (same code, other policy) later in the chain keeps
  `0007`'s mechanism (`OpenedLeniently`, with who refused and why) and adds no
  field to every seal; a user "who knows better" overrides the chain, which is
  already the ruled way to know better.
- **Per-entry anomalies stay per entry**, but bounded: the first N with a
  count of the rest, and no flag on the record; or the reverse, only the flag
  on the record and nothing at archive level beyond a count.
- A different set of named contradictions, argued from what real archives
  in the wild contain (the corpus has 498 real archives; `docs/research/zip-listing-scale.md`).

## The judge must decide
1. For each kind of contradiction `0022` names: refused, opened with an
   anomaly, or opened in silence, **by default**; and what the user and a
   script can each do to get the other behaviour. The exact Rust types, where
   the choice lives (open options, the candidate chain, both), and whether it
   is part of a listing's seal and an entry's identity.
2. What the user is shown: the words and the place of the warning or the
   refusal, in the vocabulary's existing terms (`NoticePart`, the unreadable
   part of `0020`, `ArchiveReported`), on all four platforms, without the
   backend's name appearing in a sentence meant for a person.
3. The representation of anomalies that can hold for every entry: the wire
   type, its bound, and how a row in the list can show that it is affected.
4. The list of named anomalies to add now, and which of them M2.E's
   extraction turns into a per-entry failure.
5. What changes in M1's code now, and which roadmap packages carry the rest.
