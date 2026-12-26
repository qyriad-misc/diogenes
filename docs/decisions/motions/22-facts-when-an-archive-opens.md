# Motion 22 — Which facts are known when an archive opens?

(Referred by `0032` "Referred to litigation" row 2, and before it by `0016`
Deferred 1; `0031` "Consequences" adds a condition. Due before roadmap package
M6.A, whose row wants it settled. Better before M3.C, which puts an archive's
anomalies among its properties and would have to say "not known yet"; and before
M5.C, whose double click on one entry is the gesture that pays the most.
`0032` says "before M3's preview". The roadmap has no preview in M3.)

## Question
*A job opens an archive to take one file out of it. What must it find out about
all the others first? And which statements about an archive as a whole may come
later than its first row, or never in that job?*

Today `ArchiveSession::facts` is complete when `open` returns, and travels in
`Planned` before the first entry (`0007` D2, `0016` Deferred 1). `rust-zip`
therefore reads the directory **and the header in front of every entry**, in
every job. Measured in `docs/research/zip-reading.md`:

| | `open` | then the one entry's contents |
|---|---|---|
| 1 000 000 entries of 16 bytes, on tmpfs | 226–293 ms | 10 µs |
| 20 000 entries of 64 KiB, ext4, not in the page cache | 0.9 and 1.1 s | 0.4 and 6 ms |
| the same on a disk that seeks, reckoned at 10 ms each | minutes | |

Counted for this motion: 1000 stored entries of 64 KiB cost 1036 reads to open,
then 4 to look up one record.

**What the headers are read for** is more than the one fact that the reports
name. By the code (`session.rs`, `sharing.rs`):

| Comes from the own headers | Used for |
|---|---|
| `OwnHeadersDisagree`, a count | the standing notice of `0024` item 3 (if a *name* differs); the job's diagnostic |
| `PrependedData` | a property |
| `EntriesShareData`, and **which entries lie beyond the bound** of `0024` amendment 32 | such an entry cannot be read, by whoever tries. The amendment wants it settled at `open`, "so that it does not matter who reads first" |
| the bound of `0022` item 1 (headers and link targets) | the archive is refused |
| `data_offset` | **the entry's identity**: it is a field of `EntryCheck` (`0007` D5), and so of the seal's digest, and the order in which files are extracted |

So a *listing* needs every header even if no fact did, unless `data_offset`
leaves the check. A *later job* needs only those of its entries, but for the two
bounds.

For a compressed tar, `anomalies`, `methods[].entries` and `apple_double` are
about all entries, so `open` would decode everything before the first row, in
each job (`0016` Deferred 1). No tar is read yet.

Fixed and not to be reargued: the line of `0024` between an archive that is
opened and one that is `Disputed`; that readings of a disputed archive are
**tried before they are offered** (`0031` item 1), at most four; a seal is
reproducible (`0007` D5); a small archive's cost stays bounded (`0022` item 1);
nothing is reported as absent that was not looked for (`0007` D6's
`NotReportedByBackend`).

## Proposition (a strawman, written to be attacked)
**Opening finds out what is needed to read. A listing finds out what is true of
all, and says it at its end.**

```rust
pub struct ArchiveSessionFacts { format, independence, modifiability, encryption, reports, compares_descriptions,
                                 anomalies /* of the end records only */ }
/// What only somebody who has seen every entry can say.
pub struct ArchiveListingFindings { methods, apple_double, anomalies /* of entries */ }
// JobCommitReport::listing carries both the seal and the findings.
```

1. `open` of a zip reads the end records and the directory, and no own header.
2. `list` reads each header as it comes to the entry, so that every record has
   its check. The findings follow the last row; the notice over the contents can
   appear then.
3. A job that is pinned to a seal reads the headers of the entries it was asked
   for. That the archive is the listed one is what the fingerprint says.
4. The two bounds are worked out from the directory alone, taking the header's
   place for the data's. That is not exact, and is said to be so.
5. A disputed archive is still read in full for each reading before it is offered.

## What a ruling must decide
1. Which facts belong to opening, which to a finished listing, and the types.
2. Whether `data_offset` stays in `EntryCheck`, and what replaces it if not.
3. Whether a later job may trust what the listing found, by the seal; and what a
   job does that has no listing ("Extract Here" on a file nobody opened).
4. Where the bound on shared data is decided, so that every session refuses the
   same entries.
5. What a person and a script see while a finding is not known yet, and whether
   a notice may appear over rows that they are already reading.
6. What `BackendFactsPredicate::CarriesAppleDouble` means before a listing has
   ended (`0007` D4 has rules by facts).
7. What is built now, for zip, and what M6.A does for tar.

## Things the advocates should weigh
- `0024`'s notice exists so that a list is not taken for the only truth. At the
  end of a long listing it comes after somebody has already acted.
- "Extract everything" reads every header anyway, just before its data. Reading
  them all first is then a second round of seeks, not wasted knowledge.
- What a disputed archive costs: up to four times one open. (`0032` says five; the
  index of the chosen reading is kept since, as `0031` item 1.3 has it.) `0031`
  accepts it, since only such archives pay.
- `0031` rests on `read_index` being one piece of code for trying and opening.
  Splitting it brings back "what was offered does not open".
- The disk that seeks is reckoned and not measured. If the numbers are the
  argument, say what would falsify them.
