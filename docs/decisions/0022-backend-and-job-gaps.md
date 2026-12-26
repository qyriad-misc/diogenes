# Decision 0022: What the second reader of the zip backend and the list job found: archives that lie, a crash that was none, an announcement before its reason

## Status

Decided 2026-12-25; ruled by a **single judge without advocates**, who was also the reviewer of
M1.H and M1.I and applied the rulings. The items are gaps found by reading and attacking that
code, not questions between two designs. What has lasting shape was not decided: it is listed
under "Referred".

| Item | Outcome |
|---|---|
| 1. What a small archive may cost | ruled: entries may share, up to the length of the file |
| 2. One archive, two readings | ruled: six more cases of 0007's "My ZIP isn't your ZIP" are refused or reported |
| 3. A backend that seals another listing | ruled: `Failed`, not a panic |
| 4. `BackendAttempting` before `presence` | ruled: the code is right; amends 0007 D4.2 |
| 5. Smaller points | ruled |
| Anomalies by the million; anomalies there is no word for; a way past a refusal; foreign code before it is known to be foreign | **referred to litigation** |

## Decision

### 1. Entries may share bytes, but not more than the file has

A zip's directory can point any number of entries at one header, and at one piece of data. A
listing reads both: the header, and the data of a symlink, which is its target. `rust-zip`
adds up the bytes of the headers and of the link targets as it opens. When they come to more
than the length of the file, the archive is `Malformed`, and the text says that its entries lie
on top of each other.

- An archive whose entries share nothing can never reach that.
- Neither can one that keeps a single copy of equal files. A header is about as long as the
  record that points to it, and the record is in the file too.
- Data that is not a link's target is not counted, because a listing does not read it. M2.E, which
  does, needs its own answer (0008's planner sees the sizes; nothing compares them with the file).

### 2. What must agree

0007 D3 has the directory decide, and `rust-zip` refuses an archive whose end records contradict
each other or the directory. The same principle, applied where it was not:

| What the archive does | Ruling |
|---|---|
| The end record gives the *place* of one directory and the *length* of another | `Malformed` |
| Two zip64 end records, one at the locator's place and one straight before the locator | `Malformed` |
| The last thing that looks like an end record is wrong, and a directory is where it says, or a zip64 locator before it | refused for what is wrong with it. An earlier end record is not used instead |
| A digital signature in the directory (APPNOTE.TXT 4.3.13) that does not reach the directory's end | `Malformed` |
| The entry's own header has a valid Unicode Path field with another name than the directory gives | `LocalNameDisagrees` |
| Flag bit 13, "values in the Local Header are masked" | is ignored. It means something only where the directory is encrypted (4.4.4), and that is refused |

Something in a comment that only looks like an end record, and leads nowhere, is still passed over.

### 3. A false seal is the backend's failure, and nothing crashed

If the seal a backend returns is not of the entries it gave, the job fails with
`NoBackendAccepted`, the backend last in the list with `BackendRefusal::Failed { what }`. `what`
has both counts and digests. The engine does not panic to be counted as a crash.

### 4. `BackendAttempting` announces the first call to a candidate

0007 D4.2 has the engine skip a candidate that is "excluded or `NotOffered`", and *otherwise* emit
`BackendAttempting` and `open`. It is emitted before `presence`, whose answer decides `NotOffered` and
`NeedsWorkerIsolation`. So the diagnostic says "this candidate's code runs from here on", and not
"this candidate is about to open the file".

- Excluded candidates and those with no code in this build are not announced: nothing of theirs is
  called. Delegates in the chain of a `List` job likewise.
- A reader of the events may see `BackendAttempting` followed by `BackendPassedOver` with
  `NotOffered`.

### 5. Smaller points

| Point | Ruling |
|---|---|
| What is a duplicate name | entries whose *stored bytes* are equal, as `EntryPath` has it ("only the bytes identify the entry"). Two that are only shown alike are a matter for `DestinationNameClaims`, whose question it is whether they collide |
| `CON`, `x.` and `a:b` are no hazards | right as it is. A hazard leads elsewhere; these are changed by `destination_name`, which reports it (0016 item 3). Tested by name |
| "50 ms per batch" (0008 §3) | looked at when an entry comes, so a few entries wait if the disk stops answering between two. The job says `Stalled` then |
| A folder opened as an archive | an `Io` error of opening whose text says that it is a folder. Windows' own words are "Access is denied" |

## Why

**1.** The alternative was to cap each cost by itself: read a shared header once, report a target
once. That needs memory for what was seen, and still lets a file of 47-byte records become 64 KiB
strings in the store. The sum needs one number, and it is an exact statement: entries that do not
overlap cannot exceed it. Info-ZIP's `unzip` refuses overlapping components for the same reason, but
refuses *any* overlap (it does so for `overlap.zip`), which would cost people the archives of tools
that share on purpose.

**2.** Three of these were seen to show different files in different readers (below). For the other
three, two zip64 end records, the Unicode Path field and bit 13, that is reasoning and not observation:
the archive states two things, and no reader was found here that goes by the second. The rule
for a later end record is not "any broken one refuses", because the comment may hold anything; it is
refused when a less strict reader would get somewhere with it.

**3.** The panic was there so that the health ledger would count a strike (0007 D4.6). It was the
wrong lever twice. The person would be told that a process had stopped unexpectedly with exit code
101, which had not happened, and not what had. And inside the app a panic is a crash of the app in
any build that aborts on one. A backend whose failures of its own should count against it is a
question for the ledger, which sees the refusal.

**4.** `presence` "finds and loads the facility" (0007 D3): it runs foreign initialisers. If the
worker dies there and nothing was announced, the host blames the last candidate that was, which had
already refused and is innocent; and the guilty one is tried again. 0014 item 1.1 asks for the
announcement before each *probe* for this reason. The other remedy, a second diagnostic for looking,
would leave the ledger to join two that always mean the same.

## What was checked

2026-12-25, rustc 1.97.0, Linux, Go 1.27.5, Python 3.13.18. More in
`docs/research/zip-listing-scale.md`.

- **Item 1, before:** 12 000 entries sharing one 64 KiB target, 630 KB: 786 MB of targets, 3.5 s.
  Sharing a header of 128 KiB, 695 KB: 3.0 s. **After:** refused at the tenth and the sixth entry.
  12 000 entries sharing a short header list as before.
- **Item 2:** `two-directories.zip`: Go lists `first.txt`, Python `second-archive.txt`.
  `two-ends-one-split.zip`: both list the entry of the second archive, `rust-zip` listed the first.
  `entry-after-signature.zip`: Go lists two of three, as `rust-zip` did; Python refuses.
  `zip64-two-ends.zip`: Go and Python 3.12 and 3.13 all go by the locator, by their code and by running
  them, so today none of them would be led to the second record. For the Unicode Path field in the
  local header, and for bit 13, no reader that goes by the local header was run. (The commit that made
  these changes says that Go or Python shows something else in *every* case. That is wrong for these
  three.)
- **No real archive lost:** 498 archives on this machine, of which Python opens 497: 495 are listed
  alike, stored names, sizes and checksums. The other two are Go's test files, made to be wrong.
- **APPNOTE.TXT** read for 4.3.11, 4.3.13, 4.4.4 bit 13:
  <https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT>.

- **Windows and macOS:** the bare suite, these crates' tests in it, passed on GitHub's hosted runners with
  the code of these rulings (commit 7179faf, run 51840679982). Before that the same tests passed for
  `x86_64-pc-windows-gnullvm` under Wine 11.0.

**Not checked:** the app itself, with the new fixtures, on Windows and macOS, where there is none yet.

## Referred to litigation

| Question | Why it is not decided here | Meanwhile |
|---|---|---|
| **1. Should an anomaly that can hold for every entry be one value for the archive?** `LocalNameDisagrees { ordinal }` is pushed once for each. A 47 MB archive of 10⁶ such entries makes 56 MB of them, held by the session, the resolution and each copy of the event. They travel in one `Planned`, and a frame is 16 MiB. The candidates: a count and the first few; a flag on the entry's record; a bound with a count of the rest | the wire format, and what the UI can point at. With 0016 Deferred 1 | one for each |
| **2. Which other lies have a name?** There is no `ArchiveAnomaly` for data after the archive, for bytes between entries that no record points to, for an own header with another size, method or checksum, nor for entries that share data within item 1's limit. `rust-zip` knows the first and says nothing; its documentation says so | the wire format. M2.E needs the third | nothing is said |
| **3. How does a person who knows better open an archive that is refused as contradictory?** 0007 relies on a more lenient candidate, recorded as `OpenedLeniently`. On Windows the chain for zip is `rust-zip` alone, so there is none; and Go's `test-badbase.zip`, whose directory length is merely wrong, shows that not every contradiction is an attack. A field of `ArchiveOpenOptions` is the obvious place, and it is in every seal | a wire format and part of an entry's identity | refused, with the reason |
| **4. How is foreign code known to be foreign before it is loaded?** 0007 D4.8 refuses it in process by what `presence` answers, and `presence` is what loads it into the app. The engine calls `presence` first in the app's own process, so the refusal comes after the risk. `BackendCodeKind` could be asked of the backend apart, or stand in the `ArchiveCandidateRow` | a trait's signature, or the candidate set's. Needed before M6.B lands | no foreign backend exists |

## Consequences for other areas

- **0007 D4.2** amended by item 4; **D3** by items 1 and 2.
- **M2.A.** A worker that hosts a false seal reports an outcome and does not die.
- **M2.E.** Reading data must bound what entries that share it unpack to. Item 1 does not.
- **M6.C.** The ledger decides whether `Failed` counts.

## Revisit if

- An honest archive is refused under item 1 or 2. Item 1's text begins "its entries lie on top of
  each other"; item 2's name both places.
- A backend's `presence` is made to load nothing: then item 4's reason goes.

## Amendments

### 2026-12-25: by 0024

Appended after 0024 (contradictory archives) was decided. Nothing above was changed.

- **Item 2.** Row 1 (the place of one directory and the length of another) and row 3 (a later end record that is
  wrong) are `Disputed` where two places are led to. Row 2 (two zip64 end records) is refused only if they lead to
  two; otherwise it is an `EndRecordWrong`. Row 5 (the Unicode Path field) is a flag on the entry and a count. Rows
  4 and 6 stand.
- **"What must agree"** is thereby narrower: an end record whose *numbers* are false, with one directory, is opened.
- **Referred, 1 to 3,** are settled. 4 is not.

### 2026-12-26: by M2.E

- **"M2.E. Reading data must bound what entries that share it unpack to."** Done: 0024 amendment 32. Item 1 counts what is read of a link's target, which for a
  deflated one is its packed size; what may come of that is 0024 amendment 31.

### 2026-12-26: by 0037

- **Item 1, what is read of the entries' own headers.** The refusal stands where two entries' stretches overlap, or where links' headers and targets exceed the file. Elsewhere no own header is read to open an archive; they are compared afterwards, and when
  they come to more than the file's length the comparison stops and says so (0037 items 2.2 and 3.4). Not built: roadmap M3.N.

### 2026-12-26: by M3.N

- **Item 1** as 0037 has it is built. `headers-longer-than-file.zip` of the corpus was refused by it and is listed now.
