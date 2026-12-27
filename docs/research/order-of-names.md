# The order of names: ours, and what file managers do

As of 2026-12-26. GLib 2.90.1 with glibc 2.44's `en_US.UTF-8`, Qt 6.12.1 with ICU 78.3, Linux. Macs and Windows were not
run. Written by roadmap package M3.A; the ruling it serves is 0003 Deferred 1 and 0045 Deferred 2.

## What each platform offers as a *key*

The store sorts by keys and not by comparing (0003 Deferred 1): a comparator called through a foreign interface some twenty million times is too slow.

| | What the file manager uses | A key for the same order |
|---|---|---|
| GNOME | Files sorts by `g_utf8_collate_key_for_filename` ([nautilus-file.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file.c), read) | that function. 1.0 µs for a name of 21 letters, 120 bytes (measured) |
| KDE | Dolphin has a `QCollator` with numbers by value ([kfileitemmodel.cpp](https://raw.githubusercontent.com/KDE/dolphin/master/src/kitemviews/kfileitemmodel.cpp), read) | **none.** `QCollatorSortKey` can only be compared with another; its bytes are private (`qcollator.h` of 6.12.1, read). ICU has a function for it, which would be a second library in the binding |
| macOS, Windows | not looked at | I believe `UCGetCollationKey` and `LCMapStringEx` with `LCMAP_SORTKEY` give one. Not checked, neither that they agree with Finder and Explorer |

Our own takes 0.13 µs for such a name, and 0.6 µs for one of 26 letters with accents (release, beside other work).

## How far apart they are

Verified by experiment: 78 names made to be awkward, sorted by GLib's key, by `QCollator` (en_US, numeric, case-insensitive, as Dolphin sets it up) and by ours; then every pair that stands the
other way round, of 3003.

| | differ in |
|---|---|
| Files and Dolphin | 423 pairs |
| Files and ours | 382 |
| Dolphin and ours | 105 |

**The two Linux file managers are further from each other than ours is from either.** So there is no "the platform's order" that a Linux user would miss in general; there is one for each desktop.

What the pairs are:

- **Punctuation.** Dolphin looks at it last, ours takes it as ASCII has it. `file (2).txt`, `file 2.txt`, `file-2.txt`, `file.txt` stand in different orders in each of the three. Files puts `.txt` before everything (`file.txt`, `file2.txt`, `file 2.txt`), and `~tilde`, `#hash` and `_underscore` among the letters.
- **`ø`** is beside `o` in both, and after `z` in ours: it is no `o` with a mark in Unicode's decomposition.
- **Scripts.** Hangul comes first in Files, before digits. In ours scripts come in Unicode's order.
- **Letters with accents, `ß`, Cyrillic, numbers and versions** (`v1.2.9`, `v1.2.10`; `3.2`, `3.14`) go one way in all three, since ours has `é` with `e`. `ё`, `й` and `йод` too.

A letter that a language counts as its own (Swedish `ä` after `z`) is right in neither of the two in an English session, and never in ours.

## What people can choose elsewhere

Dolphin has three choices for the order of names: by number values, and letter by letter with case or without (`Choice::NaturalSorting`, `CaseInsensitiveSorting`, `CaseSensitiveSorting` in the file above, read). Whether Files has any was not looked up.

To falsify: sort the same names in the running file managers, which was not done, and with locales of other languages.

## Marks that are letters

As of 2026-12-27, Unicode's combining classes by Python's `unicodedata` and by the crate `unicode-normalization`. What counts last in our order are marks on a letter, and which marks are that no property says. By the class
(0047, on 0003 no. 64): 200 and more, 7, 8, 10 to 36, and the tones of Thai (107) and Lao (122). Not the vowels *u* and *uu* of Thai (103) and Lao (118), the vowel signs of Tibetan (129 to 132), nor the sign that joins consonants in India's scripts and Khmer (9).

So กบ กลม กาด กิน กุ้ง กุด is the order, as in Unicode's default table (Perl's `Unicode::Collate`), and before that the last two were first. Not looked at: vowels that Thai and Lao write before their consonant, which Unicode's table puts behind it and ours does not.

## Macs and Windows

As of 2026-12-27, from documentation; nothing was run. It corrects the last row of the first table in part.

- **macOS.** The Finder's order is `localizedStandardCompare:`, by Apple ([QA1159](https://developer.apple.com/library/archive/qa/qa1159/_index.html), which is no longer updated). It compares two strings and gives no key.
  That page says that before 10.6 the Finder used `UCCompareTextDefault`. Whether `UCGetCollationKey` gives the order of today's Finder is not known; its page could not be read without JavaScript.
- **Windows.** `LCMapStringEx` gives a key with `LCMAP_SORTKEY`, whose bytes `memcmp` compares, and takes `SORT_DIGITSASNUMBERS`
  ([Microsoft](https://learn.microsoft.com/windows/win32/intl/handling-sorting-in-your-applications)). `StrCmpLogicalW` takes digits as numbers and ignores case, but gives no key, and its result "can change from release to release"
  ([Microsoft](https://learn.microsoft.com/windows/win32/api/shlwapi/nf-shlwapi-strcmplogicalw)). Explorer is said to use it; that page does not say so. That the two agree is not known.

**What a comparison would take** (0048, "Deferred" 2). It needs no window, so the hosted runners of the workflow `other hosts` can do it:

1. The 78 names of the experiment above, which are not checked in. They have to be made again as a file, and the figures above with them.
2. A small program for each host: on macOS every pair through `localizedStandardCompare:`, on Windows through `StrCmpLogicalW` and by the key of `LCMapStringEx`. It prints the pairs that stand the other way round in ours, and in the key.
3. It would show what the *functions* do. That Finder and Explorer do the same on their screens is Apple's word for the one, and has to be looked at for the other.
