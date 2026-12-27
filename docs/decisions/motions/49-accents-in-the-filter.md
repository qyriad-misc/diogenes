# Motion 49 — Does "resume" find "résumé" in the filter?

Due before: M6 closes

(Raised by M3.F for macOS and Windows and by reader A of the second reading of M3. Ruled by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*Somebody types "resume" over an archive in which there is "Résumé.pdf". Case does not count, so "Resume.pdf" would be found. This is not. Should it be, and on which platforms?*

It needs lasting shape: a field in the store's `FilterSpec` and in four plans.

## What the code does today (read)
- `FilterSpec { text, ignoring_case }` (`crates/diogenes-store/src/collection/snapshot.rs`). Text and names are compared in normal form C, letter by letter (`filter.rs`), and a test says of "e" and "é": "it is another letter, however it is written".
- All four plans have `ignoring_case: true` in the filter's node. The rule of macOS says in a comment that accents do not count there either, "which our filter has no word for".
- **The store knows already what an accent is:** `is_an_accent` and `parts_of` (`crates/diogenes-store/src/collection/order.rs:205`, `:182`), by which "é" sorts beside "e". They go by Unicode's combining classes, so they keep the vowels of Thai and leave Hangul whole.
- The search looks at each letter once (Knuth, Morris and Pratt), however text and name are made up.

## What has been ruled
- **`0047` item 9**: "Each plan says it", with its `Because`: "whether case counts when somebody types is a habit of the platform". It is about case alone.
- **`0035` section 4**: a selection by name is exact unless asked. `FilterSpec` is documented to compare "as a selection by name compares them …, so that what one finds the other finds". Whoever adds accents to one has to say what becomes of the other.
- **`0047`, on `0003` no. 64**: which marks are accents.
- The owner has said nothing of it.

## What the platforms do

| | Case | Accents | Source |
|---|---|---|---|
| **Dolphin**, filter bar, 26.12.0 | does not count, until "Match case" | **count** (`toLower().contains`, or a `QRegularExpression`) | [kfileitemmodelfilter.cpp](https://github.com/KDE/dolphin/blob/v26.12.0/src/kitemviews/private/kfileitemmodelfilter.cpp#L123) |
| **Ark**, search | does not count | **count**, by reading: a filter of `QSortFilterProxyModel` with `Qt::CaseInsensitive` | [part.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/part.cpp#L332) |
| **Files**, search in a folder, 50.5 | does not count | **count, by halves:** both sides go to form D and small letters, then `strstr`. So "cafe" finds "café", whose accent is at the end, and "resume" does not find "résumé" | [nautilus-query.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-query.c#L124) |
| **Files**, where the index answers | does not count | **do not count**: the indexer sets `FTS_ENABLE_UNACCENT` | [tracker-application.c](https://github.com/GNOME/localsearch/blob/main/src/indexer/tracker-application.c#L332), `main` |
| **macOS** | does not count | **do not count**: "similar to how searches are done generally in the system. The search is locale-aware, case and diacritic insensitive" | Apple, [localizedStandardContains](https://developer.apple.com/documentation/swift/stringprotocol/localizedstandardcontains(_:)). Of Finder's own field: not verified |
| **Windows** | does not count | **do not count**, by default: "the catalog would treat "resume" and "résumé" as if they were the same word" | Microsoft, [diacritic sensitivity](https://learn.microsoft.com/windows/win32/search/-search-sql-accentinsensitivitysearches). It is about the index; Explorer in a folder that is not indexed: not verified |

People ask Files for it: [issue 2264](https://gitlab.gnome.org/GNOME/nautilus/-/issues/2264), of 2022, is open.

**What Unicode offers.** [UTS #10](https://www.unicode.org/reports/tr10/#Searching) (18.0.0), section 11: strings that are equal at the *primary* strength match, by which also "ß" matches "ss", and in a Danish tailoring "aa" matches "å". Section 11.2 has the *asymmetric* search: "resume" finds "résumé", and "résumé" finds only what has the accents. ICU has this as `usearch`.

**What Rust has here.** The workspace has `unicode-normalization` 0.1.26 and no ICU. That is enough to leave marks out. `icu_collator` 2.4.1 compares whole strings at a chosen strength; I found no search inside a string in its documentation, and it would bring its data.

## The options
**(a) `ignoring_accents: bool` beside `ignoring_case`, on for all four.** Names and text lose their accents by `parts_of` and `is_an_accent`, and the search stays as it is.
*Gives* the file. *Against:* it departs from Dolphin, Ark and half of Files; a Swede who types "a" gets "å" too, which to them is another letter.

**(b) The same field, on where the platform has the habit**: macOS and Windows, off on KDE, and on GNOME either.
*Gives* what `0047` item 9 ruled for case, applied again. *Against:* the difference is no wish of KDE's or Files' that anybody has written down. It is what `contains` does.

**(c) Asymmetric**, by UTS #10: accents count if they were typed.
*Gives* the best answer to somebody who can type them. *Against:* "e" then matches "é" and "é" not "e", which is no equality, and the search that is there rests on one. It needs another.

**(d) As now.**
*Against:* Apple and Microsoft both document otherwise.

## Proposition (a strawman, written to be attacked)
**Option (a).** `FilterSpec` gains `ignoring_accents`, `false` by default as case is, and each plan's filter node has the field, `true` on all four. The rules of macOS and Windows cite their vendors; GNOME's cites the index that Files asks, and KDE's says openly that it departs from Dolphin and Ark, because a filter that shows one row too many costs a glance, and one that hides the file costs the file. What an accent is, the order of names has settled. Selections by name stay exact.

## What a ruling must decide
1. (a), (b), (c) or (d), with the value for each platform and what its rule cites.
2. Whether an accent that was typed counts.
3. Whether `JobWorkEntries::Matching` and the automation surfaces of `0035` get the same word, or the sentence "what one finds the other finds" goes.
4. Letters without a decomposition: "ø", "ł", "đ" stay letters. Is that said anywhere?
5. Whether the person can turn it off, as Dolphin's button does for case.

## Things the advocates should weigh
- On many keyboards "é" cannot be typed. On a French one it is a key, and there the question is another.
- What does it cost over a million names (M7.D)? Names in ASCII take the short way already.
- A filter is not a sort: nobody is misled by the order, only by what is missing.

## Meanwhile
As built: case does not count, accents do.

## Not checked
Nothing was run on any platform. Whether the search of Files merges the index and its own walk so that a person sees either answer in one folder was read only in part.
