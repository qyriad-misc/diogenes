# Brief for motion 14: refuse a contradictory archive, and let whoever knows better say so

**Position.** An archive whose records lead to different sets of files is refused by default on all four
platforms, and a typed, recorded option, `contradictions: DirectoryDecides`, opens it by one written rule, in
one click or one script parameter. The option must be ours and not the next backend's, because the next backend
does not know better: run on our own fixtures, libarchive opens most of them without a word, one with a third set
of files, and cannot open the innocent one at all. Contradictions about single entries never refuse the archive;
they become one bounded value plus a mark on the entry, so a million of them cost a few bytes each and not a frame.

## What I changed in the proposition, and why

| Strawman | Sharpened | Why |
|---|---|---|
| Refusal is the default | **A contradiction stops the chain**; damage (`Malformed`) does not | Otherwise it is the default only on Windows (below). *This amends 0007 D4.2* |
| `DirectoryDecides` lists "the central directory it chose" | The choice is a stated rule | "It chose" is not something a seal can reproduce |
| The page offers "Open Anyway" | Only where the failure says that it would help | On a truncated file it would be a lie |
| An entry whose own header disagrees fails to extract | It fails under `Refuse`. Under `DirectoryDecides` it is read by the directory, and its checksum must match | One option, one meaning, from listing to extraction |
| Four new anomalies | The same four; the third is merged with `LocalNameDisagrees` | One fact: "the entry's own header says otherwise" |

**The conflict with a ruling, openly.** 0007 D4.2 continues the chain on any refusal and records
`OpenedLeniently`. 0016 "Revisit if" foresaw "a candidate wants to stop the chain for a fourth reason". This is
that reason. The chain itself, its order, its rules and its overrides stay.

## Why the chain cannot be the way out

0022 noticed that Windows has no lenient candidate. The other half of the problem is what happens where there is
one. I ran the candidates' library on the corpus (libarchive 3.8.10, zip reader alone; Python 3.13.18
`zipfile`; Go 1.27.5 `archive/zip`; Info-ZIP `unzip -Z1`):

| Fixture, refused by `rust-zip` | libarchive | Others |
|---|---|---|
| `two-ends-one-split.zip` | the **first** archive's 3 files, no error | Go, Python, unzip: `the-other-archive.txt` |
| `two-ends.zip` | `the-other-archive.txt`, no error | the same |
| `count-too-small.zip`, `zip64-disagrees.zip`, `cut-comment.zip` | 3 files, no error | Python the same |
| `two-directories.zip` | fails: "Damaged Zip archive" | Go `first.txt`; Python and unzip `second-archive.txt` |
| Go's `test-badbase.zip`, the innocent one | **fails: "Damaged Zip archive"** | Go 2 files, both readable; Python and unzip 1 |

1. **The default would differ by platform.** Once M6.B lands, GNOME, KDE and macOS open `two-ends.zip` by
   falling through; Windows refuses it. "The four platforms are peers" (VISION).
2. **It can be silent.** `rust-zip` refuses the first row as `Unsupported(MultiVolume)`, and
   `job-engine/src/resolve.rs` turns only `Malformed` into `OpenedLeniently`. The user would see the files nobody else
   shows, and no anomaly.
3. **It does not help the honest case.** No candidate in any shipped chain is known to open `test-badbase.zip`.
4. **It is not "lenient", it is unobservant.** `cdlh.zip` lists as `evil.txt` there, by the entry's own header.
   A later candidate cannot report what it did not look at.

A second `rust-zip` candidate with another policy fixes 1–3 only if it is *not* in the default order; then it is
an option spelled as a backend. Identity would have to come from a different `BackendId`, health strikes would count
twice for one piece of code, and a person would "choose a backend" to say something about an *archive*.

## Why refusal is the right default

- **It costs honest users almost nothing.** Of 498 real archives here, the two refused are Go's test files
  (`zip-listing-scale.md`). Elsewhere: uv's author checked the top 15,000 PyPI packages and found three
  distributions with ZIP encoding errors
  (<https://astral.sh/blog/uv-security-advisory-cve-2025-54368>); PyPI, by its own criteria, found 13,460 of
  13,468 wheel-publishing projects without issues
  (<https://blog.pypi.org/posts/2025-08-07-wheel-archive-confusion-attacks/>). Wheels are machine-made and
  cleaner than archives at large, so this is evidence and not proof.
- **What is caught is mostly deliberate.** The study of 50 parsers says a service may reject malformed ZIPs
  "without affecting legitimate users, as malformed files are usually intentionally crafted", *and* names the
  legitimate exceptions, self-extractors and APK signatures (§7.2,
  <https://www.usenix.org/system/files/usenixsecurity25-you.pdf>). The exceptions are what this proposition
  opens with an anomaly.
- **This exact shape is shipped.** uv refuses by default and has `UV_INSECURE_NO_ZIP_VALIDATION=1` for those who know better
  (same advisory). Against me: libzip's strictness is opt-in (`ZIP_CHECKCONS`,
  <https://libzip.org/documentation/zip_open.html>). A library serves callers with their own policy; an app is the
  last to speak before a person trusts what is on the screen.
- **A list looks like an answer.** The danger is not in seeing a list, but in dragging from it. A refusal comes
  *before* any extract, preview or script has used the wrong reading.

## The types

```rust
// diogenes-archive-model, format.rs
pub struct ArchiveOpenOptions {
    pub name_encoding: Option<EntryNameEncoding>,
    pub contradictions: ArchiveContradictionPolicy,
}
#[derive(Default, ..)]
pub enum ArchiveContradictionPolicy {
    #[default] Refuse,
    /// Go by `rust-zip`'s written rule, and report every contradiction met.
    DirectoryDecides,
}

/// Where an archive leads two readers to two sets of files.
pub struct ArchiveContradiction { pub kind: ArchiveContradictionKind, pub what: String, pub at: Option<u64> }
pub enum ArchiveContradictionKind { TwoEnds, EndRecordsDisagree, DirectoryPlace, EntryCount, DirectoryCutByRecord, CommentCutOff }

// diogenes-archive, error.rs: the fourth that stops the chain
BackendAttemptError::Contradictory(ArchiveContradiction)
// diogenes-job-proto, error.rs
JobError::ArchiveContradictsItself { archive: JobWirePath, by: BackendCandidate, contradiction: ArchiveContradiction }
// diogenes-job-model, prompt.rs: 0020's "then the failure needs a kind", at its smallest
JobFailure::way_past: Option<JobFailureWayPast>          // enum { AcceptContradictions }
```

**The rule of `DirectoryDecides`**, in this order: the last end record that leads to a directory; for zip64, the
record at the locator's place; the directory at its *stated* place if one is there, else by its length (what Go
does); records as found, whatever the count says. So `test-badbase.zip` lists both its files.

**Still refused under it**, because there is nothing to choose or because it is a question of cost: a missing or
damaged directory, encrypted headers, a truly split archive, and 0022 item 1's overlap bound.

**Seal and identity.** The option is in the seal, beside `name_encoding`, for the same reason: the same bytes list
differently (0007 D5). `JobArchiveFingerprint::zip_central_directory` already pins *which* directory. A pinned
job repeats the seal's options, so extraction reads what was listed. `EntryCheck` and the digest do not
change. `JobKind::Extract` and `Test` gain the options for archives nobody listed (0014 Deferred 5).

**A user who overrides the chain** (a `UserSetting` or `JobOverride` rule that puts libarchive first) still gets
it first. The stop is by whoever is asked and finds the contradiction.

### Anomalies that can hold for every entry

```rust
pub enum ArchiveAnomaly {
    DuplicateNames { count: u64 },
    PrependedData { bytes: u64 },
    OpenedLeniently { refused_by: BackendCandidate, text: String },
    // new; `LocalNameDisagrees { ordinal }` goes
    OwnHeadersDisagree { on: EntryHeaderFields, count: u64, first: Vec<u64> /* ≤ 8 */ },
    TrailingData { bytes: u64 },
    UnreferencedData { places: u64, bytes: u64 },
    SharedData { count: u64 },
    ContradictionAccepted { contradiction: ArchiveContradiction },   // ≤ one of each kind
}
pub struct EntryHeaderFields { pub name: bool, pub size: bool, pub method: bool, pub checksum: bool }
pub struct EntryRecord { /* … */ pub own_header_disagrees: EntryHeaderFields }
```

The list of anomalies is bounded by the number of kinds and the length of the chain. The million-entry case goes from 56 MB in one
`Planned` frame to under 100 bytes there, and four flags in each record, which already travel in bounded batches. The
count serves the sentence; `first` serves a script and a log; the flag serves the row. Only a count, and nobody
can find the entries; only flags, and the document cannot say it without scanning.

A size or checksum of zero in a header with flag bit 3 is *not* a disagreement: the values follow the data.
With that rule I compared every own header of the 498 archives Python opens here (153,532 entries): **no entry**
disagreed on name, method, size or checksum (one, in `test-badbase.zip`, has no header where Python looks). Trailing data: three files, a gap: one, all four Go's test data. So
naming these will not cry wolf. (Scan by a throwaway script; its file set is not identical to the research
note's.)

| Contradiction | By default | Other behaviour |
|---|---|---|
| Ends, zip64, directory place, count, signature, cut comment | refused, chain stops | `DirectoryDecides` |
| Own header: name | opens, anomaly, row marked; extracts under the listed name | – |
| Own header: size, method, checksum | opens, anomaly, row marked; **that entry fails to extract** | `DirectoryDecides`: read by the directory, checksum verified |
| Trailing, unreferenced, shared data | opens, anomaly | – |

## What a person sees

`UnreadablePart` gains `way_past: Option<ActionId>` and `accepted: MessageKey`. Like the rest of that part it is
read per document from the store, so it does not wait for 0017's Motion A, as a `NoticePart` with its app-wide
observable would. `way_past` performs a new operation, `OpenAnyway`, on the document that failed; by 0020 item
1.2 that lists the same document again. It is offered only if `failure.way_past` is `Some`.

> **Could Not Open Archive**
> This archive describes its contents in two ways that do not match. Other apps may show different files in it.
> If you trust where it came from, you can open it anyway. Otherwise, get it again.

After: *"This archive describes its contents in more than one way. Other apps may show different files."* It
lasts as long as the document is open. No sentence names a backend; offsets and backend go to the log, the event and
automation. "Open Anyway" is Apple's own label for this kind of override
(<https://support.apple.com/en-us/102445>).

### Worked example 1: `test-badbase.zip`, an honest archive with a wrong number

| | Refused | After "Open Anyway": 2 files |
|---|---|---|
| **GNOME** | status page; "Open…" stays suggested, "Open Anyway" below it, plain | `AdwBanner`. The HIG: banners "communicate persistent states" (<https://developer.gnome.org/hig/patterns/feedback/banners.html>) |
| **KDE** | `KMessageWidget`, `Error`, two actions; it makes a button for each (<https://api.kde.org/kmessagewidget.html>) | the same, `Warning`, not closable |
| **macOS** | the alert of 0020, with "Open Anyway" as its second, non-default button; the window stays if it is pressed | the line under the title bar (`macos.part.notice`) |
| **Windows** | `InfoBar`, `Error`; "Open Anyway" is its `ActionButton`, since Open is on the command bar already (more buttons would need custom content, <https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/infobar>) | `InfoBar`, `Warning`, `IsClosable=false` |

Under the chain alternative, this user is stuck on all four.

### Worked example 2: `two-ends-one-split.zip`, made to deceive

A mail scanner built on Python sees `the-other-archive.txt`. Today's design, once libarchive lands, shows
Linux users three other files with no warning, and Windows users "split archive". Under the proposition all
four say the same thing, before anything can be dragged out. (`rust-zip` must report this as `TwoEnds` when an earlier end
record also leads to a directory, not as `MultiVolume`.) Whoever opens it anyway sees what Go, Python and unzip see,
under a standing notice.

**Automation** passes `contradictions` as a `ParamType::Choice` of the *Open* operation: an AppleScript
parameter, a D-Bus argument, a COM argument, `--contradictions directory-decides`. Without it, a script gets
`ArchiveContradictsItself` as a typed error, which a scanner can act on, rather than a success with a remark nobody reads.

## Costs, and why they are worth paying

- **A wire change in every seal, in `EntryRecord` and in `JobFailure`.** Cheapest now: no worker process, frame or
  other backend exists yet (M2.A, M6.B).
- **0007 D4.2 is amended.** One more stop reason, already foreseen.
- **An extra click for the honest archive.** Once per opening, since nothing is remembered. Remembering would
  need a key an attacker cannot meet, and the case is too rare to earn one.
- **Two rule sets in `find_directory`.** The strict checks run anyway; the policy decides whether a finding is
  returned or kept. The corpus gets a second expected file for the lenient reading.

## Objections

**"A viewer that refuses is less useful than the tool reached for next, which says nothing."** It is one button
from the contents, and says more than that tool. The user who leaves had the choice; the user of a banner over a
plausible list has already been given an answer. And the default also governs scripts, "Extract Here" and previews,
where there is no banner to see.

**"Then people will learn to click through."** Habituation needs repetition. At two test files in 498
archives there is none. A design that warned about prepended or trailing data would have it, which is why those do
not refuse.

**"Show both readings."** It asks the person to judge between two lists without saying what would decide it, needs
two seals in one document, and does not generalise: a wrong count has no second list. The contradiction's
text and place are in the event for whoever investigates. It can be added later as a third policy value.

**"Per-entry disagreements are lies too; why not refuse?"** Because the rest of the archive is sound, and the damage can be
confined to the entry: marked in the list, and stopped at extraction, where it would matter.

## What changes when

- **M1, now:** the option, the stop, `Contradictory`, `OwnHeadersDisagree` with the flag, `TrailingData`; the lenient
  rule; the words in `failure.rs`; `way_past` on GNOME and KDE. The own headers are read already, so comparing
  three more fields costs no I/O.
- **M1.C/D's successors:** the macOS and Windows nodes. **M2.E:** the per-entry failure, `SharedData`,
  `UnreferencedData` (both need each entry's extent). **M2.H, M4:** the parameter of Open. **M3:** the row's mark, as an
  emblem on the kind icon with an accessible description, never by colour alone. **M6.B:** libarchive
  states that it does not observe contradictions.

## Not verified

No UI above was run. libarchive was called through its C API with default options, the zip reader alone, not through a backend of
ours. `kde-kio-archive` and macOS's own libarchive were not tried on these fixtures.
