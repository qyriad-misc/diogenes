# Brief for motion 42: a share says 0 % or 100 % only when it is

**Summary.** "Packed to" stays the fact on all four platforms, whole percentages stay the form, and the three cases in which a whole percentage would be false say so: "Less than 1%", "More than 99%", "More than 100%".
I sharpen the strawman where it is weakest: in a column the same three readings are written "<1%", ">99%" and ">100%", with the words as the text a screen reader gets, so nothing is cut off and, by my measurement, GNOME's column need not grow.
Which case a share is, one function in shared code says, in integers; how it is written stands in each plan with a `Because`, so that M8's two realisers have nothing left to decide.

## The proposition, sharpened

> **"Packed to" is the fact, in the column, the panel and Properties, on all four platforms. A share is written as a whole percentage, rounded to the nearest. One that would read 0 % or 100 % and is not exactly that is written "Less than 1%", "More than 99%" or "More than 100%" beside a label, and "<1%", ">99%" or ">100%" in a column, where the words are its accessible text.
> Shared code says once, in integers, which of these a share is. Each plan has the texts, and says that they are ours. No realiser rounds.**

| Strawman | Now | Why |
|---|---|---|
| words everywhere | words beside a label, signs in a column | "Less th…" would be worse than "0 %". The motion's own strongest objection |
| nothing on rounding between | to the nearest, as built | 1.6 % is nearer to 2 % than to 1 %. Only the ends tell a lie of *kind* |
| "written by the platform's formatter", on all four | by the formatter on Windows and macOS; by a pattern in the plan on GNOME and KDE | [Qt's `QLocale::percent()` gives the sign alone, and GLib has nothing](../../research/shares-that-round.md). The strawman asked for something two platforms do not have |
| `JustAbove(..)`, `JustBelow(..)` | three named cases | there are exactly three, and a name says what a pair of numbers does not |

## Why

**The fault is one of kind, not of precision.** "33 %" for 33.4 % is a rounded truth: everyone knows that a whole number has been rounded. But 0 % and 100 % are read as *statements*: "takes no room", "nothing was gained". They are also true statements in other rows, because a stored file is packed to exactly 100 %. Today one text stands for two facts, and nobody can tell which. That is `CLAUDE.md`'s "Do not collapse channels that carry meaning".

Git met the same problem and gave the ends the same protection. Its similarity index is rounded down, and "the similarity index value of 100% is **thus reserved for two equal files**" ([diff-generate-patch](https://github.com/git/git/blob/master/Documentation/diff-generate-patch.adoc)).
It is not a desktop app and no authority on idiom. I cite it for the principle: the ends are reserved for what is exact. Rounding down serves Git because its index cannot pass 100 and it guards one end. Ours can pass 100, and has three false readings.

**The upper end is ordinary.** I packed the 31 distinct `.jpg` files over 20 kB on this machine with zlib at level 6. Six came to between 99.5 % and 100 %, so they would read "100%" today. Four did not shrink at all, and would be stored: truly 100 %. Those ten rows look alike now. (A small sample, of pictures that came with software and not somebody's photographs.)

**A decimal does not mend it.** 100 MB of zeros came to 0.097 % (same run), so "0.1%" holds there. But an entry that is stored with ZIP's own encryption has 12 bytes more than its file ([APPNOTE 6.1.3](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)): at a megabyte 100.0012 %, or "100.0%", which hides that it grew. Every number of decimals has such a case. Three words have none.

**"Packed to" is the reading that never goes blind.** *Saved* turns a file that grew into a negative number, or into Ark's "--", which does not say by how much. *How many times smaller* ("221.5") gives what grew a number below 1, under a label that promises smallness. `0015` D4.2 let a ratio "exceed the whole", and left it to the label to say which is divided by which. "Packed size: 1.3 MiB / Packed to: Less than 1%" does so in two lines.
There is no platform's way to defer to: Ark has two directions in one program, File Roller has one only in its Properties, and Files has none ([research](../../research/shares-that-round.md)).

## What it looks like in code

```rust
// diogenes-store/src/value.rs, beside CellValue::Ratio
/// What a share may truthfully be said to be, in whole percent. 0 and 100 are only ever `Whole` when they are exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareReading {
    /// To the nearest.
    Whole(u128),
    /// Something, but it would round to nothing.
    LessThanOne,
    /// Less than the whole, but it would round to it.
    MoreThanNinetyNine,
    /// It grew, by so little that it would round to the whole.
    MoreThanHundred,
}

impl ShareReading {
    /// `None`: there is no whole to be a part of (0015 D4.2).
    pub fn of(part: u64, whole: u64) -> Option<Self> {
        let (part, whole) = (u128::from(part), u128::from(whole));
        if whole == 0 { return None }
        Some(match (part * 100 + whole / 2) / whole {
            0 if part > 0 => Self::LessThanOne,
            100 if part < whole => Self::MoreThanNinetyNine,
            100 if part > whole => Self::MoreThanHundred,
            nearest => Self::Whole(nearest),
        })
    }
}

// diogenes-plan/src/gnome.rs; the other three have their own, by 0001 D3.2
/// How a share is written. `{share}` is the percentage.
pub struct GnomeSharePlan {
    /// In GNOME's and KDE's plan only, whose toolkits do not write a percentage: "{number}%", for the translator to put a space into.
    pub percentage: Cow<'static, str>,
    /// Beside a label, and what a screen reader is given everywhere.
    pub in_words: GnomeShareTexts,     // "Less than {share}", "More than {share}"
    /// In a column, where numbers stand under numbers.
    pub in_a_column: GnomeShareTexts,  // "<{share}", ">{share}"
    pub because: Because,              // "Ours. No first-party app was found that marks a share which rounds to an end."
}
pub struct GnomeShareTexts { pub less_than: Cow<'static, str>, pub more_than: Cow<'static, str> }
```

I compiled that function and ran it: 0/5 → `Whole(0)`; 1300/288 000 → `LessThanOne`; 7/1000 → `Whole(1)`; 996/1000 → `MoreThanNinetyNine`; 5/5 → `Whole(100)`; 1 000 012/1 000 000 → `MoreThanHundred`; 1012/1000 → `Whole(101)`; `u64::MAX`/1 is right, too.

It stands in the store and not in a plan because it is arithmetic about a value, as its exact ordering is. `0015`'s "nothing central rounds" protects the *value*, which stays two integers for sorting and for scripts. The ruling should say that a reading of it, made for showing, is no breach.

## Two worked examples

**1. Three files of 288.0 MiB in 1.3 MiB, all selected** (the motion's capture)

| | Panel or pane, and Properties | Column "Packed To", for a row like it |
|---|---|---|
| **GNOME** | row "Packed to", subtitle "Less than 1%" | `GtkLabel` "<1%"; its accessible label is the words |
| **KDE** | "Packed to: Less than 1%" | "<1%" for `Qt::DisplayRole`, the words for [`Qt::AccessibleTextRole`](https://doc.qt.io/qt-6/qt.html#ItemDataRole-enum), "the text to be used by … screen readers" |
| **macOS** | the same words; the percentage by `NumberFormatter` | "<1%"; the words as the cell's accessibility label |
| **Windows** | the same words; the percentage by [`PercentFormatter`](https://learn.microsoft.com/uwp/api/windows.globalization.numberformatting.percentformatter) | "<1%"; the words as the cell's UI Automation name |

The formatters are only ever given a whole percentage, so how each rounds, which the motion could not find out, no longer matters.

**2. An album: `a.jpg` packed to 99.6 %, `b.jpg` stored, `c.jpg` stored and encrypted**

Today, on both desktops that are built, the column reads 100, 100, 100. On all four it would read:

| | Column | Beside a label |
|---|---|---|
| `a.jpg` | >99% | More than 99% |
| `b.jpg` | 100% | 100% |
| `c.jpg` | >100% | More than 100% |

Sorted by that column they already stand in this order, since order is exact. Today that order looks arbitrary among equal texts. Now the column explains its own sort.

## What the widths become

Measured with Inter at 13 pixels, which stands in for the platforms' fonts (none of them is on this machine):

| 999% | <1% | >99% | >100% | Less than 1% | More than 100% | header "Packed To", bold |
|---|---|---|---|---|---|---|
| 37 | 27 | 38 | 43 | 81 | 101 | 65 |

- **GNOME:** `widest_samples` adds ">100%". By `0043` a column is as wide as its widest text "or the header if that is wider". The header is, by some 20 pixels, so **no row pays anything** in English. In a language with a very short header it could be about 6.
- **KDE** (100), **Windows** (80), **macOS** (70): the signs' 43 pixels leave 27 for padding even in the narrowest. No number changes. Each is to be looked at in its real font.

Microsoft's guidelines ask of list views to "choose a width appropriate for the longest valid data", and distinguish a long date format from a short one, for "contexts that don't have sufficient space for the long format" ([User Interface Text](https://learn.microsoft.com/windows/win32/uxguide/text-ui)). Two forms of one fact by the room there is are the same idea.

## What it costs

- **Two forms of one reading.** They cannot disagree about the *case*, since both come from one `ShareReading`. They are more to translate: four short texts, and on GNOME and KDE the pattern. Until `0002` Deferred 3 is settled they are English, like every other text of ours.
- **The locale is half mended.** English loses KDE's space, which is right (CLDR: [`#,##0%`](https://github.com/unicode-org/cldr/blob/main/common/main/en.xml)). A German with our English app sees "33%" on Linux until there is a catalogue. That is a pattern in the plan waiting for a translator, and no longer a string in two realisers.
- **A plan node of its own on each platform,** saying nearly the same four times. `0001` D3.2 accepts that price. It buys an override: a platform that wants a decimal, or Ark's "Rate", changes data.
- **An accessible text for cells** that GNOME's and KDE's lists do not set today. A sign may be read as "less", or not at all, depending on the reader's settings, so this is needed and has to be verified in a tree dump.
- **It is our idea.** The research found no first-party app that does it. It stands on its reason alone.

## The strongest objections

**"In the panel 'Less than 1%' says less than Ark's 99 % or 221.5."** It says less than 221.5, yes. But "Size" and "Packed size" stand directly above with the precise answer. The share's job is the glance, and at a glance it must not be false. Two directions in one window, (d), would cost more than the digit gives.

**"Signs are programmers' notation."** They stand in a column of percentages, under a header, among numbers, which is where such a sign is read without thought. Where there is a sentence's worth of room, there are words. If the judge wants one form only, take the signs' cases with the words' widths rather than return to "0 %"; but then every list pays about 40 pixels on GNOME, and macOS and Windows need new numbers.

**"Why not cut off, so that only the lower end needs a word?"** Then 99.6 % is "99%", which is fair. But 100.001 % is still "100%", so the upper end needs its word all the same; and 1.9 % reads "1%", nearly half of what it is.

**"This is a mend, not a plan node."** The sum was written twice, alike, by two realisers that each chose the wrong ends, and two more are coming. `diogenes-plan`'s own rule, after `0001` D4.4: "If a realiser has to choose something … the plan is missing a noun: add the noun". This is that noun.

**"Explorer's 'Ratio' may mean *saved*."** It may; I found no page of Microsoft's that says. If so, our label is what prevents the confusion: "Packed To" cannot be read as "saved", where "Ratio" could. Someone should look before the Windows half is built. If that changes the ruling there, it changes one plan's label and direction, and `ShareReading` serves a share of what was saved as well, up to the files that grew.

## What the ruling should say, by the motion's numbers

1. What is left; the same on all four and in all three places.
2. "Less than 1%", "More than 99%", "More than 100%".
3. Yes: the column has the signs, with the words as accessible text.
4. GNOME samples ">100%" as well. The other three keep their pixels.
5. To the nearest.
6. The case in `diogenes-store`; the texts in each plan; one sentence in the documentation of `CellValueType::Ratio`: "0 % and 100 % are only ever said of what is exactly that."
7. Two integers, unchanged.

**Not checked:** nothing was run in the app; no screen reader was listened to; Explorer and Finder were not seen; widths are Inter's.
