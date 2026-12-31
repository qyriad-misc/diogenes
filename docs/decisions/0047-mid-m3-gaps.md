# Decision 0047: What the second reader of M3's amendments found: a selected folder that leaves files behind, a vowel taken for an accent, a heading that is false on four platforms; and which amendments stand

## Status

Decided 2026-12-26; ruled by **a single judge without advocates**, who wrote none of the amendments. Read at commit `5ce71b9`; amendments 19 to 29 of 0036, which were being written that evening, again at `07ba687`.
No code was changed. What must change is in a small package of its own, **M3.P**, before M3.D, E and F.

| Item | Outcome |
|---|---|
| 113 amendments read | 96 confirmed, 14 confirmed with a change, 3 overturned. A part of one goes to litigation |
| **Overturned** | 0025 no. 15 (the size and date of the archive), 0033 no. 12 (a name that lost something in decoding), 0036 no. 15 (a folder that is listed late) |
| **With a change** | 0003 no. 63, 64; 0025 no. 18, 20; 0033 no. 3; 0034 no. 5; 0036 no. 18; 0037 no. 3, 16; 0040 no. 3; 0045 no. 2, 11, 12, 13 |
| 1. A notice that comes late | ruled: no row moves under a pointer |
| 2. When an app hears of a listing | ruled: at `Listed`, by a notice of its own, with the first app that wants it |
| 3. "This Was Not Done" over what was done | ruled: words of its own, in all four plans |
| 4. One default for all platforms | **referred**: motion 36 |
| 5, 8. A folder that is listed late | ruled: whoever selects it gets all that is in it |
| 6. A name that lost something in decoding | ruled: not told |
| 7. "A read-only archive showing its notice" | ruled: M3 shows the notice that is true, M5.D the read-only one |
| 9. Case in the filter | ruled: the plan says it, and the store's default stays |
| 10. The setting for the order of names | ruled: M3.P declares it |
| 11. GNOME's list that nobody touched | the fault is there, for M3.G |

## The amendments confirmed without remark

Each was read against the decision that it amends and against the code or the test that it speaks of.

| Decision | Confirmed | What they were held against |
|---|---|---|
| 0002 | 44 to 49 | `content.rs`; `xtask/tests/nothing_held_back.rs`. No. 45 narrows what GNOME and KDE show for now, and that test keeps the rest honest. No. 47: item 7 below |
| 0003 | 62, 65 to 69 | `collection/{present,state,transition}.rs`, `testing/scale.rs` |
| 0024 | 43 | `listing.rs`, `worker.rs`, `tests/doubts.rs` |
| 0025 | 12 to 14, 16, 17, 19, 21, 22 | `fact/`, `remote/publication.rs`, the archiver's `facts.rs`. **17 was asked about: right.** Without the two fields a script reads "none" where it is "not known yet" |
| 0026 | the one by M3.A | the scale session in 20,000 folders |
| 0033 | 2, 4 to 11, 13 | `accounting.rs`, `names_told.rs`, `ledger.rs`, `job_flow/accounts.rs`, and the names of the tests in `tests/account.rs` |
| 0034 | 3, 4, 6 to 9 | `scheduling.rs`. **4 was asked about: right.** 0037 item 6 makes no exception, and a header that stalls must not take back a place that somebody has by then |
| 0035 | 1 | `entry_name.rs`, `filter.rs` |
| 0036 | 12 to 14, 16, 17, 19 to 29 | `listing.rs`, `makes.rs`, `device/`. **27 and 28 change ruled words, and are better:** the ruled ones were false of a selection. What follows from 14 is mended with item 5 |
| 0037 | 2, 4 to 15 | `job_flow/listed.rs`, `facts.rs`, `list.rs`. **12 was asked about: right.** "Entries" is our word, by 0026 item 6.1 |
| 0038 | 2 to 6 | `kde-check`, run: 376 functions, 68 units, 284 `unsafe` blocks |
| 0040 | 4, 5 | `testing/scale.rs`. 5 is what the gate is *for*; the code reaches it with the change to 3 |
| 0042 | 1 to 12 | `prompt.rs`, `invocation.rs`, `well_formed.rs`, the archiver's operation and `compute_param`. The dialogs are the package's word |
| 0045 | 1, 3 to 10 | `setting/`, `tests/settings.rs`. **1, 3, 4 and 8 were asked about: right.** 1 is stricter than the ruling, in the direction in which nothing old can come back |

Other records gained amendments in M3 that say "built", or point elsewhere (0004, 0008, 0011, 0013 to 0015, 0022, 0024 no. 41 and 42, 0028, 0030, 0032, 0041, 0043). They were read for what they say, and are not counted. One is too narrow: 0030 no. 19, with item 3.

## The amendments that are changed or overturned

### 0003 no. 63, what a filter finds: two changes of words

- "The same entries are found in folders and side by side" is so but for the parts of a path that say nothing. In a list of whole paths `./` finds `./a.txt`; in folders there is no such part, and it finds nothing. That is no fault: a person finds what they can read.
- Case: item 9.

### 0003 no. 64, the order of names: right for letters with accents, wrong for vowels that are marks

**Confirmed: `é` stands with `e`.** The owner's "Perfect" was about an order described by its digits and its case, and that description did not say that `é` came after `z`. Files and Dolphin both have it with `e`. It changes what is seen, so it goes to the owner as news and not as a question.

**Changed: a mark is an accent only if the script uses it as one.** The code takes every character with a combining class for one (`push_key` in `order.rs`). In Thai and Lao the vowels *u* and *uu* have such a class (103, 118), and the other vowels have none. In Tibetan the vowel signs have one (129, 130), and so has the sign that
joins consonants in Devanagari and Khmer (9). Those carry the word. Run:

| | order |
|---|---|
| ours | กุ้ง กุด กบ กลม กาด กิน: *kung* and *kut* first, as if they had no vowel |
| Unicode's default table (Perl's `Unicode::Collate`) | กบ กลม กาด กิน กุ้ง กุด |

So Thai names stand in an order that is nobody's. Before no. 64 they went by code point, which is what the second row has for these six. **What stands:** what counts last is a character of class 200 or more, of class 7 or 8, or of 10 to 36 (the dot below in India's scripts, the voicing marks of Japanese, and the points of Hebrew, Arabic and Syriac, which are mostly left unwritten),
and the tone marks of Thai (107) and Lao (122). Any other is a letter in its place. M3.P, with those six names in the test.

**Its last conclusion does not follow, and goes to litigation.** 0003 Deferred 1 begins "Name order should be each platform's own". The amendment finds that Files and Dolphin differ from each other more than ours from either, "so ours stays the default on both". That would be an argument if Linux were one platform.
VISION says that it is two: what a user of Files is used to is Files, 382 pairs of 3003 away, and GLib has the key. Ours stays meanwhile *because the owner approved it*. Motion 36 has it, with item 4.

### 0025 no. 15, "Only the job could say, and `ArchiveSessionFacts` has neither": **overturned**

The job does say it. `ArchiveListingSeal::archive` is a `JobArchiveFingerprint`, with the file's `size` and `modified`, and the store holds it as `DocumentArchiveState::seal` from `Listed` on. No disk is needed and no new event. Item 5.5 asked for just this: a fact that needs the disk is the job's to find.
A window called Properties that does not say how large the archive is, or when it was changed, would be the first thing somebody misses.

**What stands instead:** `DocumentPublication` gains `archive_file: Option<JobArchiveFingerprint>`, from the seal. Both sheets gain the size of the archive file and the date of its last change. Until the archive is listed they are absent, and "Contents" says why. M3.P.

*The amendment's strongest point:* a fact source that opened the file to find out would block on a dead share, and would answer for a file that has been replaced since. The fingerprint is of the file that was listed, so neither can happen.

### 0025 no. 18, when a publication is complete

With 17 and 20 it has the right shape. A gap: if the thread that makes the rows panics, or could not be started, no more come. `Message::DerivationFailed` is written to the log and nothing else is done (`state.rs`). The publication then says `Underway` for good, and Properties "Still being read". **Changed:** a listing whose derivation has failed is `NotToItsEnd`, until
the archive is listed anew. That is what the word means: "nothing more will come". M3.P.

### 0025 no. 20, "nor the comparison of headers about a selection"

True while the headers agree. Where some differ, their rows are marked, which makes a new snapshot, and what is known of the selection is worked out again, at most four times in a second. That is allowed, since it is off the UI thread. The amendment now says so.

### 0033 no. 3, the invariant

The ledger has one count now, which is right, and so the ruled invariant `entries_left_out == left_out + kept_as_chosen` compares a number with itself. It was there to notice an entry that vanishes without a word. **What does that now:** in the engine's tests, wherever a job over an archive with an index runs to its end,
`entries + entries_left_out` is what was asked for (`JobMakes::entries`). M3.P, in the helper that those tests go through (`extract/tests/support.rs`).

### 0033 no. 12, a name that lost something in decoding: **overturned**

See item 6.

### 0034 no. 5, what a listing costs that compares headers

"For a few milliseconds each" is so on a disk of one's own. On a share, 20,000 headers take some 25 s by 0037's imitation of one. A gesture that opens thirty archives there has thirty workers reading headers side by side, and beside them the next listing, for which somebody waits. The rule stands, since the limit of 32 is ruled. **Added:** M7.E measures
that case with 0037 Deferred 1. If it hurts, it is the comparisons that wait for each other, and never a listing.

### 0036 no. 15 and 18, a folder that is listed late: **15 overturned**, 18 answered

See item 5.

### 0037 no. 3 and 16

See items 2 and 1.

### 0040 no. 3, how long a wait must be

Right in its aim: a stop of microseconds proves nothing. But the code asks whether the update would have been over its budget *without* the wait (`none_over_budget`, `worked() > budget`). One that works for 2.1 ms and waits for 3 counts as slow work, is tried again, and passes if the wait does not come back. No. 5 promises that none waits its way over 2 ms even once.
**Changed:** an update that is over its budget by its own doing fails the session at once if it would have been within it without the wait, *or* if the wait alone was longer than the budget. M3.P, with a case beside `one_that_waited_too_long_is_not_tried_again_where_that_is_known`.

### 0045 no. 2, a failure after the notice of a lock

Right for a lock. The code asks `can_be_changed()`, which is also false if the storage has said meanwhile that it can store nothing. The person then reads that the administrator of this computer has set it. 0045 section 4 has ruled that out: it "would blame an administrator for a broken installation". **Changed:** only `LockedByAdministrator` is told as a lock. With
`NoStorage` it is an ordinary failure: `NotKept`, in force until the process ends. M3.P (`setting/state.rs`, `kept`).

### 0045 no. 11, the line that both desktops print

`xtask verify` excuses it for both, until "the later of" M3.G and M3.H. After the first of them, that app could lose its storage and `verify` would pass. **Changed:** each package takes its own platform's away. The first moves the row to the list of the other.

### 0045 no. 12 and 13

See items 3 and 10.

## The open questions

### 1. A notice that comes late moves the rows

*Facts.* On GNOME the notice is an `AdwBanner` among the window's top bars (`window.rs`), on KDE a `KMessageWidget` above the view (`failure.rs`). Both take their height from the list. `StoreView::own_headers` says from the start whether one can still come. A list that is shorter than its window has few headers, and few are compared in milliseconds.

> **When the notice comes while the pointer is over the list, the row under the pointer stays under it: the list is scrolled by as much as it loses at its top. If the pointer is elsewhere, the rows go down.**

- No room is kept for it, because nearly every archive would show an empty strip that means nothing. It is not held back either: it is a warning, and a pointer can lie on a list for an hour.
- What comes over the first rows is the notice and the header of the columns. A click that was meant for one of those and comes in that moment sorts the list or does nothing. What a click on the wrong *row* costs is a wrong extraction.
- Where a list cannot be scrolled so far, its rows go down.
- It holds for whatever comes above a list by itself: the failure of a listing, and M3's new notice.
- *Done when:* with a slow comparison (`seeking_gnome`, `seeking_kde`) and `tools/headless/pointer.py` over a row in the middle, the row under the pointer is the same before and after. M3.G and M3.H; macOS and Windows with M8.

If a toolkit does not let this be done without a flicker, its package says so with a picture, and shows the notice once the pointer has left the list or five seconds have gone by.

### 2. When an app hears of a listing

*Facts.* The question took `Listed` and the seal for two moments. They are one: `JobEvent::Listed` carries the seal (0037 item 1). The later moment is the end of the *job*, after the comparison, seconds later on a share, and that is when `StoreNotice::JobEnded` comes. By then the job may have been cancelled or its worker have died, though the listing stands. 0037 no. 3 sends an app that wants to know to "the document".
But an app gets a scope in which it can do something only when it is called, and nothing calls it at `Listed`, so it has no moment in which to look.

> **At `Listed`. The app that needs it first adds `StoreNotice::DocumentListed { document }`, given in the `update` that takes `Listed`.** From then on selections and rules by facts work (0037 item 4.1), so nobody has a reason to wait longer.

- It is not built now, because nothing would use it. M5.B is the first that might, then M5.C.
- `JobEnded` of a listing means "its worker is done", and says nothing about the listing once `Listed` was heard. A listing that never got there is heard of by `JobEnded` alone.
- The rows are not all there at that moment: `StoreView::has_every_row`.

### 3. "This Was Not Done" over what was done

*Facts.* That heading stands in the plans of GNOME, macOS *and Windows*. And 0045 no. 12 is mistaken about KDE. One thing has KDE's "Error"; several have "These were not done:" (`KdeRefusalsPlan::several`), and KDE is the platform whose Apply changes several settings at once. So the plan that was thought to be safe is the likeliest to say it.

> **Each plan gains words for settings that could not be saved, used when everything in the report is about a setting and at least one of them is `NotKept`.**

| | Field | English |
|---|---|---|
| GNOME, macOS | `settings_not_saved`, the heading | "Settings Not Saved" |
| Windows | the same | "Settings not saved" |
| KDE | the same, in the place of `several`; one alone does without | "These settings could not be saved:" |

It is true beside a lock that came meanwhile, too: that one could not be saved either. The bodies stay, since each says what is in force. M3.D, E and F write the words. M3.G and M3.H go by the reason.

### 4. One default for all four platforms

Not a gap. `SettingDeclaration::default` is one value, and 0045 did not ask. Dolphin, Ark and Files all put folders first, ours does not, and the owner has called that order perfect. Whether a default may be a platform's own has lasting shape and two good answers: **motion 36**, due before M3.D writes the schema.

### 5 and 8. A folder that is listed late

*Facts.* Past the limit on rows for unlisted folders, `["a/x", "a/", "a/y"]` gives the rows `a/x`, `a`, and in `a` the row `y` (the test in `listing.rs`). `everything_selected` (`worker.rs`) goes down by rows. So whoever selects `a` and extracts it gets `a/y`, and nobody says that `a/x` stayed behind. The same goes for a folder further down that has a row of its own, `a/b/c`, when `a` is listed after it (no. 14).

0036 section 6 ruled that nothing listed disappears *from the list*. That a folder stands for everything in it is older (0003 D6.3; `DerivationWorkers::resolve`; 0035 section 2 for scripts). No. 15 gave that up in half a sentence, for the one kind of archive in which nobody would notice.

> **The rows stay where they are. A selected folder stands for every entry of the snapshot whose path leads through it, wherever its row is.**

- For an extraction and for what is told of a selection alike: both go through `everything_selected`.
- Only where the limit was passed, so it costs others nothing. There it is one pass over the names, on the thread that resolves or works facts out.
- What a filter hides is still left out.
- M3.P: `collection/{worker,table}.rs`. *Done when* `a` alone gives `a/x`, `a/` and `a/y`; and `a` gives `a/b/c/x` where `a/b/c/` came before `a/`.

*The amendment's strongest point:* to move rows into a folder that turns up late would be one more way for a list to change under somebody, for archives that hardly exist: none of 981 passes the limit. That is why the rows stay.

### 6. A name that lost something in decoding

*Facts.* A name whose bytes are no UTF-8 is `caf�.txt` in our list. On macOS and Windows it is written as `caf�.txt`. `as_listed` in `names_told.rs` counts it as renamed, by a condition made for it. So the end of the job needs attention, "One item has another name here.", and the report says of `caf�.txt`: "It is now “caf�.txt”."

> **An item is told as renamed if the name that a person read in the list is not the one they will read on the disk. Where the two are the same text, nothing is told.**

0033's reason was: "A renamed one looks like a loss, and only we know that it is none." Nobody misses a file that has the name they looked for. An archive with a thousand such names would end in a thousand lines that say nothing, and teach people to close the report. The log has each, as `DestinationNameChanged`. Two names that become one that way are told as before: the job gives the second a number.
M3.P: the condition goes, and the test that holds it is turned round.

*The amendment's strongest point:* the bytes *are* others, and a program that looks for the old name will not find it. A program has the diagnostics.

### 7. "A read-only archive showing its notice"

*Facts.* The app changes no archive before M5. "This archive is read-only" over every one would be true and tell nothing. The notice that is declared, `SOME_FILES_CANNOT_BE_EXTRACTED`, is true of some.

The clause of M3 becomes: **"an archive with files in it that cannot be extracted, showing its notice"**. The mechanism is the same, `NoticePart`, so M3 proves what it was to prove. The read-only notice becomes a clause of M5.D, which declares the first operation that a read-only archive refuses. M6.O takes the encrypted half of today's notice away, so what is looked at in M3 should have a method that is not known, and not only a password.

### 9. Case in the filter

*Facts.* `FilterSpec::ignoring_case` is `false` by default. Dolphin's filter ignores case until told otherwise ([kfileitemmodelfilter.cpp](https://raw.githubusercontent.com/KDE/dolphin/master/src/kitemviews/private/kfileitemmodelfilter.cpp)), Ark's always ([part.cpp](https://raw.githubusercontent.com/KDE/ark/master/part/part.cpp)), and so does Files' search ([nautilus-query.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-query.c)). For macOS and Windows nothing was looked up.

> **Each plan says it. The node of the filter gains `ignoring_case: bool`, `true` on all four, with its `Because`. The store's default stays.**

A realiser may not decide it (0001 D4), and whether case counts when somebody types is a habit of the platform. The default of `FilterSpec` is no filter at all, and "exact unless asked" is what 0035 rules for whoever says nothing: to turn it would have the two disagree. The danger is a realiser that writes `..Default::default()` and forgets. So the field has no default in the plan,
and M3.G and M3.H each have a test that types a capital.

### 10. The setting for the order of names

**M3.P declares it, and not M3.D.** 0045 no. 13 gives it to "whoever next changes the archiver's definition". But D, E and F run side by side, each with one platform's plan, and a setting that one of them adds changes the pages of the others, and GNOME's schema with its digest. All three should find it there.

`order-of-names`, a `Choice` on the page `general` after `group-folders-first`, on all platforms: `numbers-by-value`, the default, and `digit-by-digit`. English: "Order of names"; "2 before 10", "10 before 2". An example says it better than "natural". `ArchiverApplication::arrangement` reads it.

That there are two orders and no third is confirmed. It is what the owner asked for ("a user preference to override the sort order"), and the third that one might miss, the file manager's own, is motion 36's.

### 11. GNOME's list that nobody touched

Confirmed by reading. `replace_keeping_place` takes `focused_entry()` for a person's place if `is_chosen` says so, and that says yes for any row but the first. GTK puts the focus on the row that is first when the first rows come. Once others stand before it, it is not the first, and the list follows it.
`is_chosen` infers from *where* the row is *who* put the focus there. The adapter has to know instead whether a person has moved it, by a key or a click, since the list was last untouched. M3.G. It changes nothing of 0010 amendment 7, which 0041 confirmed: it is why that does not hold.

## Faults found

Beside those in the rulings. None was mended: other agents write in this tree now.

| Where | What, and how to see it | Whose |
|---|---|---|
| `crates/diogenes-realise-gnome/src/collection/adapter.rs`, `is_chosen` | item 11: a zip of 10⁶ files at the root in no order, a click on a header | M3.G |
| `crates/diogenes-store/src/state.rs`, `Message::DerivationFailed` | a panic in a derivation thread leaves the publication `Underway` for ever (0025 no. 18, above) | M3.P |
| `apps/archiver/core/src/facts.rs`, `contradictions` | while the comparison runs, "3 found" is said though it may be more, where entries differ on two points. At the end the same count is "At least 3 found". Plain and small: `is_exact` is known there and not asked, but it wants a message | M3.P |
| `apps/archiver/definition/src/content.rs`, `SHEET_ARCHIVE` | the comment that the job "would have to say" how large the archive is: it does (0025 no. 15) | M3.P |
| `xtask/src/verify/mod.rs`, `NOISE_OF_EITHER` | one excuse for two desktops (0045 no. 11) | M3.G or M3.H, whichever is first |

## What M3.D, E, F, G and H take from this

**M3.P, before all of them** (new, S): 0003 no. 64 (`order.rs`); item 5 (`worker.rs`, `table.rs`); item 6 (`names_told.rs`); 0025 no. 15 and 18, with the two facts; 0033 no. 3; 0040 no. 3; 0045 no. 2; item 10; "3 found".

**M3.D (GNOME), M3.E (KDE), M3.F (macOS, Windows), each:**
- the filter's node has `ignoring_case: true`, with its reason (item 9);
- the refusals' plan has the words for settings that were not saved (item 3): the heading on GNOME, macOS and Windows, the line over the list on KDE;
- the settings page has **three** rows, `order-of-names` among them (item 10);
- what GNOME and KDE hold back is in no file under `plans/`: that "every part has a node" is shown by `nothing_held_back.rs` (0002 no. 45).

**M3.D besides:** motion 36 comes before the schema; if it has not been ruled, the schema has the declared default, which can change until something is released. `gnome.column.kind-said-by-icon`, and then `WHERE_THE_KIND_HAS_A_COLUMN` (0043 no. 1).

**M3.G and M3.H, each:**
- item 1, with its test under a pointer, for every notice that comes by itself;
- the filter takes `ignoring_case` from the plan, and a test types a capital;
- the alert for settings goes by the *reason*, and not by there being no operation;
- a page that says "this archive is empty" asks `has_every_row` first (0025 no. 18). One for a folder in which the filter finds nothing says that, and not that the folder is empty (0003 no. 65);
- `put_away`, and the intent that sets it (0033 no. 10); an empty field answers by `ParamValue::of_field` (0042 no. 2);
- the platform's own constants in `content.rs`, and its own line in `verify` (0045 no. 11).

**M3.G besides:** item 11; `arrangement_on` goes once there is a way out of a folder (0002 no. 44).

**M3.H besides:** an Apply of two settings that both fail, looked at: it is the case that 0045 no. 12 overlooked.

**Later:** M5.B or M5.C, item 2. M5.D, the read-only notice (item 7). M6.L and M6.M: 0036 section 2.4 wants a `GuaranteeDegraded` where nobody could count, and its no. 29 speaks of the order only. M7.E, 0034 no. 5.

## Why

**What was looked for** is an amendment that gives up what its decision was for. Four did, each in passing. A selected folder no longer stood for what is in it. A report told people what they could see for themselves. A window of properties went without the plainest property, for want of a look into the seal. And "each platform's own" order became "ours, on both". Each author
had the smallest change in view, and the promise was in another place.

**Why one package** and not a change for each of D to H: most of the changes are in the store, the engine or the definition, which D, E and F share and none of them owns.

## What was checked

2026-12-26, Linux.

- **Read:** what the table names; the store's `collection/{filter,order,listing,worker,present,snapshot,state,transition}.rs`, `fact/`, `setting/` and `job_flow/listed.rs`; `scheduling.rs`; the archiver's definition, `application.rs` and `facts.rs`; `makes.rs` and `names_told.rs`; GNOME's adapter; both realisers' `refusal.rs`.
- **Run, and passed:** `cargo test -p diogenes-store --test filtering --test facts --test doubts --test settings` (66); `cargo test -p diogenes-job-engine --lib extract` (111, 5 ignored); `cargo test -p diogenes-job-host --test places` (10); `cargo test -p diogenes-ui-model`; `cargo xtask kde-check`.
- **Tried:** a program of a few lines over `PortableNaturalOrder` for the table under 0003 no. 64, and the same names through Perl's `Unicode::Collate`. The combining classes by Python's `unicodedata`.
- **Read at the source:** what is linked, here and in motion 36.

**Not checked:** any window. That a list can be scrolled by the notice's height without a flicker is reasoned, not seen. The late folder, the wait beside slow work, the lost storage and the failed derivation were found by reading, and by tests that are there; no test was written for them. The scale sessions were not run, and no figure of a package was measured again.
The backend `rust-zip` was read only where headers are compared, and the realisers' questions of 0036 not at all. Whether Thai is right beyond the names tried: vowels that are written before their consonant are not reordered.

## Referred to litigation

| Question | Why it is not decided here | Meanwhile |
|---|---|---|
| **Whether a setting's default, and the order of names, may be each platform's own** (item 4; the last sentence of 0003 no. 64). Motion 36 | the vocabulary, which every definition will use; and the owner has spoken on both values | one default, folders not first; our own order everywhere |

## Consequences for other areas

- **Roadmap:** M3.P is new; the "run and look" of M3; M3.D to M3.H, M5.B, M5.D and M7.E.
- Amendments that point here are at the foot of 0003, 0025, 0030, 0033, 0034, 0035, 0036, 0037, 0040 and 0045.

## Revisit if

- A list that is scrolled as the notice comes is taken for one that has jumped.
- Somebody misses in the report a file whose name lost a letter.
- A late folder turns up in an archive that people really have. Then the rows should move after all.
- An app wants to act on a listing only once its headers were compared.

## Amendments

### 2026-12-27: by M3.G, on GNOME

1. **Item 1 is built without the fallback.** The row under the pointer is where it was in every frame that is drawn (`collection/steady.rs`; `docs/research/gnome.md` §14). It holds for every banner over the list, and also when one *goes* by itself, which the item does not say: the harm is the same. The search bar is not among them, since somebody opened it.
2. **Item 11 is mended.** A row is a person's place if they went to it with a key or a click, came out of it as a folder, or have anything selected. The item speaks of a sort. The same row also led an untouched list down while rows still arrived, and that is mended too.
3. **"What M3.D, E, F, G and H take from this", the page of an empty archive.** No plan had one. GNOME's has `GnomeColumnViewPlan::empty`: "Archive is Empty" and "Folder is Empty", in Files' words.

### 2026-12-27: by M3.H, on KDE

4. **Item 1 is built without the fallback,** for every message over the list, whether it comes by itself or goes. It is done before anything is painted: the page is laid out at once, and the list is scrolled by what its top has moved (`page.rs`). `verify kde` compares the row under a resting pointer.
   For it the list scrolls by pixels, which Ark's does not and Dolphin's does: scrolled by rows, a list cannot go on by the height of a message. `KdeTreeViewPlan::scrolls_by` says so, with its reason. A list that is made anew keeps the part of its first row that is out of sight.
5. **"What M3.D, E, F, G and H take from this", what opens in a search.** The plan had a yes or no for opening the folders with matches. It is a number now, `opens_folders_up_to`, 50,000 rows, found ones and folders together: Ark's `expandAll` for a million would hold the window up for a second and a half with each letter
   (`docs/research/kde-collections-at-scale.md`). Of more rows the folders stay as somebody left them.
6. **What was found stays in sight.** The plan said that the folders close again when the line is emptied. They do, but for those on the way to the row that the keyboard is on, if it is selected, and these count as opened by the person. Ark closes them all, and then "Extract" acts on something that nobody sees.

### 2026-12-27: by M3.H, on item 3

7. **The case that 0045 no. 12 overlooked was looked at:** one Apply of two settings that both fail is one box, "These settings could not be saved:", over the dialog. It goes by the reasons, as ruled. The lines do not break, and are as long as the path in them: that is `KMessageDialog`'s list (0033, "For M3.H").

### 2026-12-27: by the second reading of M3

8. **Amendment 1 holds, and changes nothing that was ruled,** though it goes further than item 1's sentence. The item is about a notice that comes, and its reason is a click on the wrong row; that reason is the same where rows go up by themselves. No ruled text says otherwise, and the item closes with "whatever comes above a list by itself".
   A list that is at its top cannot scroll back and goes up with its rows, which is the item's own exception.
9. **Amendment 5, the 50,000,** was reasoned for a list that stands still: some 80 ms of `expandAll`. While rows arrive the tree is laid out again up to four times a second, and a debug build then held the UI thread for up to **264 ms** at 49,401 rows (`docs/milestones/m3/kde.md`, "Looked at once more"). `docs/research/kde-collections-at-scale.md` had warned of just that.
   M7.C measures it in a release build. If it is over the budget, the first things to try are to open folders only when the listing has ended, or to have a smaller number until then.

### 2026-12-31: by M3.AE

10. **Down leads from KDE's search line to its list,** as Return does (`leads_to_the_view` in the plan, rule `kde.filter.down-leads-to-the-list`), because Dolphin's does. And Tab leads there in every page; in a window's first archive it had led to the toolbar. This fills a gap.
11. **Escape while the toolbar has the keyboard closes no search,** which the review of M3 asked for. In Dolphin and in Ark it does not either, and the plan says "in the line or in the list". It stays.
