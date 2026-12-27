# Decision 0055: A share never reads as an end it has not reached, and it says so with a digit before a sign

## Status

Decided 2026-12-27; litigated (motion 42; briefs `42-for.md`, `42-against.md`). Mostly the brief against; the way the locale is mended is the judge's.
Clarifies `0015` D4.2, amends the samples of `0043` section 3. Built on GNOME and KDE on 2026-12-27 with roadmap M3.X.

| Question of the motion | Ruling |
|---|---|
| 1. Left, saved, or how many times smaller | what is **left**, "Packed to", on all four platforms and in all three places |
| 2. 0.45 %, 99.6 %, 100.001 % | "0.5%", "99.6%", ">100%" |
| 3. May the column differ from the panel? | no. One text everywhere |
| 4. Widths | GNOME gets two more samples. The pixels of the other three stay |
| 5. Rounded or cut off | rounded to the nearest |
| 6. Where the rule lives | in what `CellValueType::Ratio` means, and in one function of `diogenes-store`. No node in any plan |
| 7. What a script gets | two integers, as now |

## Decision

### 1. The rule

It is added to the documentation of `CellValueType::Ratio`. What stands there stays:

> It never reads as 0 % or 100 % unless it is exactly that. It is a whole percentage, rounded to the nearest. Where that would be 0 or 100 and is not exact, it has one decimal: "0.5%", "99.6%", "100.4%". Where the decimal would not help either, it says on which side it lies: "<0.1%", ">99.9%", ">100%". `ShareReading::of` in `diogenes-store` decides this; nobody else rounds.

### 2. The function

In `crates/diogenes-store/src/value.rs`, exported beside `CellValue`:

```rust
/// A percentage as it is to be written. How many decimals it has is part of what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharePercent {
    /// No decimal: 33 is "33%".
    Whole(u128),
    /// One decimal, always written: 996 is "99.6%".
    Tenths(u128),
}

/// What a share reads as. It never reads as 0 % or 100 % unless it is exactly that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareReading {
    /// This, rounded to the nearest if need be: "33%", "0.5%".
    Is(SharePercent),
    /// Something, but less than this: "<0.1%".
    Below(SharePercent),
    /// More than this, by less than can be written: ">99.9%", ">100%".
    Above(SharePercent),
}

impl ShareReading {
    /// `None`: there is no whole to be a part of, so nothing is known (0015 D4.2).
    pub fn of(part: u64, whole: u64) -> Option<Self> {
        let (part, whole) = (u128::from(part), u128::from(whole));
        if whole == 0 {
            return None;
        }
        let nearest = |steps: u128| (part * steps + whole / 2) / whole;

        let percent = nearest(100);
        let is_exact = part * 100 == percent * whole;
        if is_exact || !matches!(percent, 0 | 100) {
            return Some(Self::Is(SharePercent::Whole(percent)));
        }
        Some(match nearest(1000) {
            0 => Self::Below(SharePercent::Tenths(1)),
            1000 if part < whole => Self::Above(SharePercent::Tenths(999)),
            1000 => Self::Above(SharePercent::Whole(100)),
            tenths => Self::Is(SharePercent::Tenths(tenths)),
        })
    }
}

impl SharePercent {
    /// For a formatter: 99.6, and the 1 decimal to write it with. It is rounded already.
    pub fn number_and_decimals(self) -> (f64, u8) {
        match self {
            Self::Whole(percent) => (percent as f64, 0),
            Self::Tenths(tenths) => (tenths as f64 / 10.0, 1),
        }
    }
}
```

`CellValue::Ratio` does not change: two integers, exact order and equality, the same for a script. A *reading* made for showing is not the rounding that `0015` D4.2 forbids. That sentence protects the value.

**Tests:** the table below, and over every share with a whole up to some thousands and a part up to an eighth more: "0%" and "100%" only where exact, every sign true, and what is shown never goes down as the share goes up.

| Share | Reads |
|---|---|
| 0 of 5 · 5 of 5 | 0% · 100% |
| 13 of 2880 (1.3 of 288.0 MiB) | 0.5% |
| 4 of 10,000 | <0.1% |
| 1 of 3 · 994 of 1000 | 33% · 99% |
| 996 of 1000 · 9996 of 10,000 | 99.6% · >99.9% |
| 1,000,012 of 1,000,000 | >100% |
| 1004 of 1000 · 1006 of 1000 | 100.4% · 101% |
| 5 of 0 | nothing (`Absent`) |

### 3. What a realiser does

It writes the number with exactly the given decimals, as a percentage in the user's locale, and puts "<" or ">" directly before the whole of it, without a space. It does nothing else.

| | How |
|---|---|
| **GNOME** | `g_strdup_printf("%'.*f", decimals, number)`, as `grouped` does for counts, then the pattern of section 4 |
| **KDE** | `QLocale::toString(double, 'f', decimals)` and `QLocale::percent()` for the sign, joined by the pattern of section 4. Both are bound already; `KdeLocaleFormat` gets one method for it |
| **macOS** | `NumberFormatter`, style percent, `minimumFractionDigits` and `maximumFractionDigits` both the given decimals, `usesGroupingSeparator` on; fed the number / 100 |
| **Windows** | `PercentFormatter` with `FractionDigits` the given decimals, `IsGrouped` on, and as `NumberRounder` an `IncrementNumberRounder` of 1/100 or 1/1000; fed the number / 100. `FractionDigits` is only a *minimum*, so without the rounder a binary remainder could be shown |

These are called from the one place that each realiser has for values, so column, panel or pane, and Properties cannot differ. A figure above 2^53 is written as the nearest `f64`; the expected text in GNOME's test for `u64::MAX` of 1 becomes "1844674407370955161600%".

### 4. The locale, mended as far as it can be

Digits, decimal mark and grouping are the locale's from now on. Whether a space stands before the sign belongs to the locale's *pattern*, which neither GLib nor Qt has.

- GNOME and KDE each have **one named constant**, the English pattern `{number}%`, with a comment that it is waiting for the catalogue (`0002` Deferred 3) and that a translator will put the space in.
- So **KDE loses its space** in English. "33 %" was Ark's, which writes it in every language, while Filelight writes none in any. There is no way of KDE's to follow, and English has none.
- macOS and Windows get the pattern from their formatters.

### 5. Widths

- **GNOME:** `widest_samples` for `Ratio` is 999 of 100, **9999 of 10,000** (">99.9%") and **1004 of 1000** ("100.4%"), written by `text` itself. The sentence about more than 999 % stays.
- **KDE 100, Windows 80, macOS 70** pixels stay. They are to be looked at with ">99.9%" and "100.4%" when each is seen.

### 6. A screen reader

It is given the text that is shown. Whoever builds this listens to, or logs, what Orca says for "<0.1%" and ">100%" and writes it into `docs/research/shares-that-round.md`; M8 does the same for VoiceOver and Narrator. If a reader leaves the sign out at its default setting, that platform's cell gets "less than" or "more than" as its accessible text, and only there.

## Why

**The fault is one of kind.** Both briefs agree, and the brief for says it best: "33 %" is a rounded truth, while "0 %" and "100 %" are statements, and they are true ones in other rows. One text for two facts is a collapsed channel. The three cases must be told apart from the exact ends, and every form considered here does that.

**The digit tells more in less room.** This decided it. Of 35 JPEG files on this machine, eight packed to between 99.5 % and the whole. With words, or with the brief for's ">99%", all eight read alike. With a digit they read 99.5, 99.6, 99.6, 99.9 (four times) and >99.9. "Hardly" becomes "how much", in a column that a person asked for because they wanted to know.

**One text for all three places.** "More than 99%" does not fit macOS' 70 or Windows' 80 pixels. The brief for saw this and gave the column signs and the panel words. That is one fact in two spellings in one window, with four texts on each platform to translate, to gain a word in the place where, as the motion says, one can see through the lie anyway.

**It is no idiom, so it is in no plan.** A plan's `Because` records why *this platform* does something. Here it would have said, four times, that no platform does. `0054` section 1 leaves "what never varies" in a type's documentation, and this never varies. `0001` D4.4 is kept: a realiser has nothing left to choose, since the function has chosen and `0003` D5.5 gives it the writing.

**"Packed to" stays.** It alone can say that something grew, and by how much. No platform has a settled word against it: Ark has two directions in one program.

## What was checked

- **The function above was compiled and run** on the table and on 3,518,438 shares (wholes to 2500, parts to an eighth more), written with `format!`: "0%" and "100%" only where exact, never "0.0%" or "100.0%", every sign true, every number within half a step. The brief against's own form was run too, and never goes down as the share goes up. Its result holds.
- **Widths**, with Pillow and Inter, tabular digits, at 14.67 px (13 px): header "Packed To" bold 74 (65); "999%" 43 (38); ">99.9%" 56 (50); "100.4%" 56 (50); "More than 99%" 107 (95); "More than 100%" 117 (104). So GNOME's column should not grow in English. Inter stands in for the platforms' fonts.
- **JPEG files** over 20 kB on this machine, 35 distinct, raw deflate at level 6: eight from 99.548 to 99.975 %, four a little above 100 %, which an archiver would store. The brief for had six and four of 31. Pictures that came with software, not somebody's photographs.
- **Deflate cannot go below 0.097 %:** its limit is 1032:1 ([zlib](https://zlib.net/zlib_tech.html)), and 100 MB of zeros came to 0.0972 %. So **"<0.1%" cannot occur for a deflated entry**; other methods can reach it.
- **Ark's list** saves, cuts off, and writes "--" for what grew: true ([archivemodel.cpp, 26.12.0](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/archivemodel.cpp#L88)). **Disk Usage Analyzer** writes `%6.2lf%%`: true ([baobab-progress-cell.vala, 50.0](https://gitlab.gnome.org/GNOME/baobab/-/blob/50.0/src/baobab-progress-cell.vala#L148)).
- **CLDR English** is `#,##0%`, and its `miscPatterns` have nothing for "less than" ([en.xml](https://github.com/unicode-org/cldr/blob/main/common/main/en.xml)). **Qt** has `percent()`, the sign, and no pattern ([qlocale.h](https://github.com/qt/qtbase/blob/dev/src/corelib/text/qlocale.h)).
- **Windows:** `FractionDigits` is "the minimum number of digits" ([docs](https://learn.microsoft.com/uwp/api/windows.globalization.numberformatting.percentformatter.fractiondigits)); a `NumberRounder` "manipulates the input prior to it being formatted" ([docs](https://learn.microsoft.com/uwp/api/windows.globalization.numberformatting.percentformatter.numberrounder)); an increment may be 1/n ([docs](https://learn.microsoft.com/uwp/api/windows.globalization.numberformatting.incrementnumberrounder.increment)). The brief against knew the first and left out the remedy.
- **NVDA** reads "<" as "less" and ">" as "greater" at level "some" ([symbols.dic](https://github.com/nvaccess/nvda/blob/master/source/locale/en/symbols.dic)), its default (`symbolLevel` 100). **Orca's** default level is "most" ([speech_manager.py](https://gitlab.gnome.org/GNOME/orca/-/blob/main/src/orca/speech_manager.py)); what the synthesiser then says was not found out.
- **Git** reserves 100 % for equal files, as the brief for quotes ([source](https://github.com/git/git/blob/master/Documentation/diff-generate-patch.adoc)).

**Slips.** The motion: nested archives pack "far below" 0.1 %; not by deflate. The brief for: "Every number of decimals has such a case. Three words have none" is true, but a sign after the last decimal has none either. The brief against: it blames the words for a jump between 100.4 % and 100.6 %, and has the same jump, only shorter; and "100.4 %" is as wide as what it calls its longest text. None of them changes the outcome.

**Not checked:** our app, any real platform font, any screen reader, Explorer, Finder, and the formatters of macOS and Windows as they run.

## What the losing side got right

- **Words are understood by everybody**, and are read aloud as they are meant. "<" is a notation. If people stumble over it, the words are ready, and `ShareReading` already has the cases to hang them on.
- **A sign needs an accessible text if a reader drops it.** Section 6 is its point, made to wait for evidence.
- **"This is the noun the plan is missing."** `docs/research/kde-first-window.md` says the same of how *all* values are written. For this one rule the answer is no. For dates, sizes and flags, where platforms do differ, it is not answered here.
- **An override.** With a plan node, a platform that wants Ark's "Rate" changes data. Here it needs a new ruling.
- **Two precisions in one column look uneven:** "0.5%" stands for 0.45 and "1%" for 0.6. With words the numbers are all of one kind.
- It alone faced the missing percent pattern on the two Linux toolkits with something to build. Section 4 is that pattern, as a constant and not as a node.

## Consequences for other areas

- **`diogenes-ui-model`:** the documentation of `CellValueType::Ratio`. **`diogenes-store`:** the two types and their tests.
- **`diogenes-realise-gnome`** (`collection/format.rs`) and **`diogenes-realise-kde`** (`collection/cells.rs`): the sums go, the module comments say the new rule, the expected texts change. KDE's comment no longer cites Ark for the ratio. A capture of the motion's three files, on both, shows "0.5%".
- **`0015` D4.2:** "nothing central rounds" is about the value. **`0043` section 3:** the row `Ratio` has three samples.
- **M8, both realisers:** call `ShareReading::of`; no arithmetic on a `Ratio` of their own.
- **Any other `Ratio`, in any app,** follows this, whatever its label.
- **`0002` Deferred 3:** the catalogue must hold a percent pattern for GNOME and KDE.
- **Motion 48** (titles by platform) may rename the column. It may not turn the direction round without reopening this.

## Deferred / open

1. **What Explorer's "Ratio" means**, and whether Finder or Archive Utility shows one. *Settled by* somebody looking on a Windows machine and a Mac, with 100 MB of zeros and with random bytes. *Until then* "Packed to" on both.
2. **What screen readers say for the signs.** *Settled by* section 6. *Until then* the shown text.
3. **The space before the sign on GNOME and KDE** in languages that want one. *Settled by* the catalogue. *Until then* the English pattern.
4. **Whether a plan should say how values are written at all** (dates, sizes, flags). *Settled by* the first of them that somebody wants to override or that a platform is found to do otherwise. *Until then* as built.

## Revisit if

- Explorer's "Ratio" means *saved*: then "Packed to 30%" stands beside its "70%", and the label and direction on Windows need another look. The function serves either.
- Someone who sees "<0.1%" or ">100%" does not understand it, or takes it for a fault.
- A platform's first-party app is seen to write small shares in a way of its own: that is an idiom with evidence, and gets a node.
- The mixture of "99%" and "99.6%" in one column is taken for a fault: then one decimal throughout, as Disk Usage Analyzer has two, is the next thing to try.
- ">99.9%" or "100.4%" is cut off in a real font at 70 or 80 pixels.

## Amendments

### 2026-12-27: by M3.X, which built it

All of it is built that is not M8's. 1 to 3 fill gaps; none departs from the ruling.

1. **Section 2, one method more.** `ShareReading::sign_and_percent` gives "<", ">" or nothing, and the percentage. Without it each of four realisers would choose the sign for itself, by the same three arms.
2. **Section 4, KDE.** The pattern stands beside `KdeLocaleFormat::percentage` in `diogenes-kde-toolkit`, which is also what asks Qt for the sign. It is still one named constant.
3. **Section 6, listened to by its logs.** Orca 51.1 hands "<0.1%" and ">100%" over as they are shown, and Speech Dispatcher 0.12.1 makes "less 0 .1 percent" and "greater 100 percent" of them at Orca's own setting, "most", and at "some". So no reader leaves the sign out by default, and **no cell gets another accessible text**.
   It says "less" and not "less than". Only at "none" are the signs gone, and then the percent sign is too (`docs/research/shares-that-round.md`).
   *2026-12-27, by the short second reading (M3.AB):* "no reader leaves the sign out by default" is more than was tried. It holds of Orca, by its logs, and of NVDA, whose tables the judge read. VoiceOver and Narrator are M8's to hear. So "no cell gets another accessible text" is said of GNOME and KDE.
4. **The table and its "0 of 0".** `ShareReading::of(0, 0)` is `None`, as `5 of 0`: an empty file has no share, and its cell is empty.
   *2026-12-27, by the short second reading (M3.AB):* the table of section 2 has "5 of 0" and never had "0 of 0", so this adds a line to it and corrects none. And the sentence above these items, "1 to 3 fill gaps", was written before 4 and 5: they do too.
5. **For M8,** what this record asks of it is with what else is to be looked at there: `docs/research/macos-idiom-rules.md` and `docs/research/windows-idiom-rules.md`.

### 2026-12-27: by the short second reading at the end of M3

6. **Amendments 3 and 4 hold, and each says more than was so** (the lines under them). 1, 2 and 5 hold. (Reader D.)
