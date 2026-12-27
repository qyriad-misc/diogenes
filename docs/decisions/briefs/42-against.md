# Brief against motion 42: a share that rounds to nothing

**Summary.** The proposition is right that no share may read as an end it has not reached, and wrong to mend that with English words in four plans: the words are too long for the place where they are most needed, they throw away the one digit that would inform, and they present as each platform's idiom something the proposition itself calls no platform's.
I champion **one decimal where a whole number would be false, and a sign only where that decimal would be false too**: "0.5 %", "99.6 %", "100.4 %", and at the very edge "<0.1 %", ">99.9 %", ">100 %".
The rule is written once, beside `CellValueType::Ratio`, as one function in integers; no plan gets a node, no catalogue gets a phrase, the column and the panel say the same thing, and no column width has to change.

## What the proposition gets right

- **"Packed to" stays**, everywhere. It alone can say that something grew. I do not argue for (c), (d) or (e).
- **All three cases need an answer,** 100.001 % included, and exact 0 % and 100 % stay as they are.
- **Which case a share is must be decided once, in integers.** I take that over.
- **The number is written in the user's locale,** and today's fixed signs are a fault by themselves.
- **The words are never false,** and are pleasant to hear read aloud. Any alternative has to be just as true. Plain (b) is not, as the motion says: 0.04 % would be "0.0 %". Mine is.

So the dispute is about three things: words or digits, what fits, and where the rule lives.

## 1. The words do not fit where the lie is worst

The motion says that in the panel one can see through "0 %", because "1.3 MiB" stands beside it, but that in the column one cannot. So the column matters most, and there the words fail.

I measured the texts with Pillow. The fonts are Inter, which stands in for GNOME's interface font, and Liberation Sans, which stands in for the others. **They are stand-ins, not the platforms' real fonts, and nothing was realised in a window**; the proportions are what matters.

| Text | Inter, 14.67 px | Inter, 13 px | Liberation Sans, 13.33 px |
|---|---|---|---|
| the header "Packed To", bold | **74** | 65 | 66 |
| 999% (GNOME's sample today) | 42 | 37 | 34 |
| 99.6% | 45 | 40 | 38 |
| >99.9 % (my longest near an end) | 59 | 53 | 49 |
| Less than 1 % | 95 | 85 | 84 |
| More than 99% | 107 | 95 | 90 |
| More than 100 % | 117 | 104 | 101 |

- **My longest text is narrower than the column's own header** in all three. GTK "takes the header into account" (`0043` section 3), so on GNOME I expect the column not to grow at all.
- **The proposition's is wider than the header in all three.** The plans give this column 70 on macOS, 80 on Windows and 100 on KDE (`COLUMN_WIDTHS` in each `standard.rs`), before any padding. "More than 99%" is over 70 and 80 in every font measured. On KDE "More than 100 %" is over 100 in every one.

The motion sees this, and asks in question 3 whether the column may say "<1 %" beside the panel's "Less than 1 %". That would be one fact written in two ways in one window. It also gives up the words exactly where they were needed. If the sign is good enough for the column, it is good enough for the panel, and the words have no work left.

## 2. The words discard what the reader came for

The motion supposes, unmeasured, that photographs pack to 98 to 100 %, so that the upper end "is what most people will meet". If so, the proposition's commonest output is "More than 99 %", row after row. It answers "did packing gain anything?" with "hardly", and to "how much?" it says nothing. "99.6 %" answers both, in five characters, as a number among numbers.

It also makes a jump that no reader can explain. With whole numbers in between, rounded as they are today (question 5 is open), 100.4 % is "More than 100 %" and 100.6 % is "101 %". The smaller growth gets the longer and vaguer text.

There is precedent for the digits and, by the research, none for the words. GNOME's own Disk Usage Analyzer writes shares with two decimals (`"%6.2lf%%"`, [baobab-progress-cell.vala](https://gitlab.gnome.org/GNOME/baobab/-/blob/50.0/src/baobab-progress-cell.vala#L148)), and Ark's Properties write their ratio with one ([propertiesdialog.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/propertiesdialog.cpp)). For "Less than 1 %" the research found nobody, though it did not search widely. I do not rest on that: the reason is that the digit is shorter *and* says more.

## 3. Four plans for a rule that no platform has

`VISION.md`: "Each platform's adapter owns the *idiom*." A plan node with a `Because` is for what a platform does its own way. The proposition's `Because` would say "that they are ours and no platform's". So four rule tables would carry the same words with the same reason, and that reason is that they do not belong there. A later reader would take the four nodes for a finding about platforms. That collapses the very channel that `Because` exists to keep.

What is at stake is not an idiom but what the type *means*: **a percentage never reads as an end that it has not reached.** That holds for any `Ratio` in any app, so it belongs in the documentation of `CellValueType::Ratio`, which already says "a quarter is 25 %".

The words also cost a translation. There is no catalogue on GNOME, macOS or Windows yet (`0002` Deferred 3), so a German user would read "Less than 1 %" inside an otherwise localised number. A sign and digits need no catalogue.

## The alternative

**The rule, for the documentation of `CellValueType::Ratio`:**

> Rounded to the nearest whole percentage. Where that would be 0 or 100 and the share is not exactly that, to the nearest tenth. Where the tenth would be an end too, the bound that it lies beyond: "<0.1 %", ">99.9 %", ">100 %".

```rust
// diogenes-store/src/value.rs, beside CellValue. All four realisers depend on this crate already.

/// A percentage as it is to be written: how many decimals is part of what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadPercent { Whole(u128), Tenths(u128) }

/// What a share reads as. Never an end (0 %, 100 %) that it has not reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareReading { Is(ReadPercent), Below(ReadPercent), Above(ReadPercent) }

/// `None`: there is no whole, so nothing is known (`CellValue::Absent`).
pub fn read_share(part: u64, whole: u64) -> Option<ShareReading> {
    use {ReadPercent::*, ShareReading::*};
    let (part, whole) = (u128::from(part), u128::from(whole));
    if whole == 0 { return None; }
    let nearest = |steps: u128| (part * steps + whole / 2) / whole;

    let percent = nearest(100);
    let exact = part * 100 == percent * whole;
    if exact || (percent != 0 && percent != 100) { return Some(Is(Whole(percent))); }

    Some(match nearest(1000) {
        0 => Below(Tenths(1)),
        1000 if part < whole => Above(Tenths(999)),
        1000 => Above(Whole(100)),
        tenths => Is(Tenths(tenths)),
    })
}
```

A realiser then has one thing to do, and it is its own job: write a number with 0 or 1 decimals as a percentage in the user's locale, and put "<" or ">" before the whole of it.

| | Way to write it |
|---|---|
| Windows | `PercentFormatter` with [`FractionDigits`](https://learn.microsoft.com/uwp/api/windows.globalization.numberformatting.percentformatter.fractiondigits) of 0 or 1 (it is a *minimum*, so the value passed is already the rounded one) |
| macOS | `NumberFormatter`, style percent, minimum and [`maximumFractionDigits`](https://developer.apple.com/documentation/foundation/numberformatter/maximumfractiondigits) alike |
| KDE | `QLocale::toString` with the decimals, and [`QLocale::percent()`](https://doc.qt.io/qt-6/qlocale.html#percent) for the sign |
| GNOME | the C library's `printf` family, as `grouped` in `format.rs` does for counts |

On KDE and GNOME the toolkit has no percent *pattern*: `QLocale::percent()` is the sign alone and GLib has nothing (`docs/research/shares-that-round.md`). So whether there is a space must come from somewhere else on those two. **This is equally true of the proposition,** whose "platform's formatter" does not exist on two of its four platforms. It is a separate mend.

**I ran the function** in a scratch file over 4,956,300 shares (every whole up to 3000, every part up to a tenth more than the whole). "0 %" and "100 %" came out only where exact, every "<" and ">" was true, and what is shown never went down as the share went up. Samples:

| Share | Today | Proposition | This |
|---|---|---|---|
| 1.3 MiB of 288.0 MiB | 0 % | Less than 1 % | **0.5 %** |
| 0.04 % | 0 % | Less than 1 % | <0.1 % |
| 99.6 % | 100 % | More than 99 % | **99.6 %** |
| 99.96 % | 100 % | More than 99 % | >99.9 % |
| 1,000,012 of 1,000,000 bytes | 100 % | More than 100 % | >100 % |
| 100.4 % | 100 % | More than 100 % | **100.4 %** |
| stored as it is | 100 % | 100 % | 100 % |

**Widths:** GNOME adds ">99.9 %" to the samples of `Ratio` in `widest_samples`, written by `text` itself. The pixels of the other three stay until somebody has seen them there.

## Where the proposition goes wrong and this does not

**1. macOS, an archive of holiday pictures, "Packed To" switched on.** The column is 70 wide. If the pictures pack to 99.6 %, every row should say "More than 99%", which measures 90 to 107, so every row is cut off. What survives is "More tha…", which has lost the number, the only part that mattered. Widening the column takes the room from the names, for a text that is the same in each row. With mine the rows read "99.6%", "98%", "99.7%". They fit, and one can see which picture gained something.

**2. KDE, the same archive, sorted by "Packed To".** The sort is exact (`0015` D4.2). Under the proposition everything from 99.5 % up to the whole reads alike, so a long run of rows has an order that nothing on the screen explains, and the list looks unsorted or the sort broken. With tenths the order can be seen, down to a tenth.

**3. GNOME, small files stored with ZIP's own encryption.** Each is 12 bytes larger ([APPNOTE 6.1.3](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT)). A file of 3000 bytes is at 100.4 %, one of 2000 at 100.6 %. Rounding as today, the proposition writes "More than 100 %" and "101 %" in neighbouring rows, as though they were different kinds of thing, and the first makes the whole column wider for everybody (`0043` section 3). Mine writes "100.4 %" and "101 %", within the header's width.

## What can be said against this

- **"The sign is no word."** True, and it is read out less well than a sentence. But it is not lost: NVDA's English table has "<" as "less" and ">" as "greater", at level "some" ([symbols.dic](https://github.com/nvaccess/nvda/blob/master/source/locale/en/symbols.dic)), and "some" is its default ([configSpec.py](https://github.com/nvaccess/nvda/blob/master/source/config/configSpec.py), `symbolLevel` 100). Its German table says "kleiner als". I did not check Orca, VoiceOver or Narrator. And the sign appears only within a twentieth of a percent of an end, where the proposition uses words within half a percent.
- **"Tenths and wholes are mixed in one column."** Yes, and on purpose: the decimal is there only where the whole number would be false. "33.3 %" would be a digit that nobody needs.
- **"This too centralises, and `0015` D4.2 says that nothing central rounds."** Both sides touch that sentence, since the proposition has shared code say which case a share is. Its reason there is that equality and order stay exact, and they do: `CellValue` keeps its two integers, and so does a script. The ruling should say so in an amendment, for whichever side wins.
- **"`0015` D4.5: a type is no formatting instruction."** The rule adds no member and no knob to the type. It says what must not be misread.
- **"It cannot be overridden by a plan."** Correct, for now. The day a platform is *seen* to write shares its own way, that is an idiom with evidence and earns its node and its `Because`. If Explorer's "Ratio" turns out to mean *saved*, that touches the label and the direction, and this function serves either.

## Answers to the motion's questions

1. Left, on all four platforms and in all three places.
2. 0.45 % is "0.5 %"; 99.6 % is "99.6 %"; 100.001 % is ">100 %".
3. The column says what the panel says.
4. GNOME gets one more sample. The others' pixels stay.
5. Rounded to the nearest. Cutting off would make 1.9 % "1 %" to save a case that a function handles once.
6. A sentence in the documentation of `CellValueType::Ratio`, and one tested function in `diogenes-store`. No node in any plan.
7. Two integers, as now.
