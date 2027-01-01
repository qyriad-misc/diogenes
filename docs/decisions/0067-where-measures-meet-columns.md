# Decision 0067: A realiser has no number for a faulty plan, the plan says how many rows KDE looks at by Qt's name for it, and on macOS and Windows a column whose format has a widest text is planned as that now

## Status

Decided 2026-12-31; litigated (motion 65; briefs `briefs/65-for.md`, `briefs/65-against.md`). A synthesis, nearer to the brief against. From the brief for: the least height of −1, the answer about `window.rs`, and the words for `0043`, `0062` and `0064` that both sides accept.
Amends `0043` section 3, `0062` sections 1, 2, 3, 6 and "Consequences", and `0064` sections 2, 3, 5 and "Consequences". **It overrules one sentence of `0062`**, "Until then their numbers stay" (section 2 below). M3.AI's part is built, see "Amendments"; M3.AM's is not.

| The motion asks | Ruling |
|---|---|
| 1. The fallback of 16 characters | goes. The column is as wide as its title, the fault is reported, and conformance refuses such a plan (section 1) |
| 2. Widths on macOS and Windows | four of seven kinds of value become `WidestOfFormat` now. The rest stay as numbers whose type says "estimated", and that variant ends with M8 (section 2) |
| 3. How many rows are looked at | part of what a person sees, so it stays in the plan, and an app may set it. KDE's rule says "Qt's default" and has no number (section 3) |
| 4. `narrowest_screen` | its documentation says less (section 4) |
| 5. The ten seconds; the table | mechanism. The marks in the source are the list; no second one in a record (section 5) |
| 6. Empty realiser crates; the 1 | "nothing to look at yet". The 1 becomes −1, which the check allows (sections 5 and 6) |

## Decision

### 1. A widest text that does not exist

```rust
// diogenes-plan/src/columns.rs, re-exported at the root
/// Whether a format can say which text is the widest that it ordinarily writes for such a value.
/// `false`: a name, a kind and a count can always be longer, so no plan may ask for the widest.
pub const fn has_a_widest_text(value: CellValueType) -> bool {
    match value {
        CellValueType::ByteCount | CellValueType::Timestamp | CellValueType::Ratio | CellValueType::Flag => true,
        CellValueType::Text | CellValueType::Kind | CellValueType::Count => false,
    }
}
```

It is in the plan crate and not on `CellValueType`: the vocabulary knows nothing of widths (`0002`; `0043` "Consequences").

- **Conformance C22**, in all four idiom crates: *no column asks for the widest text of a value that has none.* (C21 is `0065`'s.) The message names the part, the column and the value, and says "write `Characters(n)`", on macOS and Windows "write `EstimatedPt(n)`" or "`EstimatedEpx(n)`". Each crate has a test that breaks a plan.
- **A test in each realiser**, over all seven values: `widest_samples(value).is_some() == has_a_widest_text(value)`.
- **The words, in `0043` section 3 and `0062` section 3:** "`None`: there is no such text. C22 refuses a plan that asks for it. If one is run all the same, it is reported and the column is as wide as its title. A realiser has no number of its own (`0064`, `0067`)."
- **GNOME**, `collection/cell.rs`: `WITHOUT_A_WIDEST` and the arm that uses it go; the arm below, `(self.measured.get(), NO_REQUEST, 1)`, does it. The message ends "… there is no widest one; it is as wide as its title. Mend the rule and regenerate the plan."
- **KDE:** the header's `sectionSizeHint` alone, which is `0062`'s formula without samples.

The `Characters(16)` that `0062` section 2 has the *resolver* give, where the table of widths has no row, stays: it is in a plan, and a diagnostic goes with it.

### 2. macOS and Windows

```rust
// diogenes-plan/src/windows.rs; WindowsColumnPlan::width and WindowsColumnWidthRule::width have this type
/// How wide a column is until the user changes it.
pub enum WindowsColumnWidth {
    /// The widest text that the column's format ordinarily writes, in the font, text size and locale of the list, or the title if that is wider.
    /// It does not depend on the rows. As on GNOME (0043) and KDE (0062).
    WidestOfFormat,
    /// A width in effective pixels that nobody has seen in a window. M8.Win-c looks, and takes this variant out.
    EstimatedEpx(u32),
}

// diogenes-plan/src/macos.rs, likewise
pub enum MacosColumnWidth {
    WidestOfFormat,
    /// A width in points that nobody has seen in a window. M8.Mac-b looks, and takes this variant out.
    EstimatedPt(u32),
}
```

| Value | Windows | macOS |
|---|---|---|
| `ByteCount`, `Timestamp`, `Ratio`, `Flag` | `WidestOfFormat` | `WidestOfFormat` |
| `Text`, `Kind`, `Count` | `EstimatedEpx` 160, 140, 80 | `EstimatedPt` 150, 130, 70 |
| the identifying column | `EstimatedEpx(340)` | `EstimatedPt(320)`, and takes the extra width |

The numbers are today's. `WindowsColumnRule::width` becomes `Option<WindowsColumnWidth>`, and `MacosColumnRule::takes_extra_width_from` `Option<MacosColumnWidth>`.
Because of `*.column.width-by-value`, on both: "A column is as wide as the widest text its format writes; where there is none, its width is an estimate." Windows cites Microsoft's "default column widths appropriate for the longest data" as today, and both cite this record.

- **`0062`, "Consequences", M8:** the sentence "are dates whole … Until then their numbers stay, in points and effective pixels, and are called estimates" is replaced by: "The four kinds with a widest text are `WidestOfFormat` (`0067`). M8.Win-c and M8.Mac-b look whether that is right with the control's own margins, and replace every `Estimated…` by what holds there, `Characters(n)` or what the toolkit does by itself. Neither is done while the variant exists."
  The question about `autoresizesOutlineColumn` stands.
- **`0064` section 2**, the row of `_px`, `_pt`, `_epx`, gets: "`EstimatedPt` and `EstimatedEpx` of a column are the one exception. They go with M8.Mac-b and M8.Win-c. No other is added."
- **For M8.Win-c:** `LVM_GETSTRINGWIDTH` gives the text alone, and Microsoft says that padding has to be added or it is cut. `LVSCW_AUTOSIZE` fits what the rows hold and is not this. Measure again when the text size, the DPI, the font or the locale changes.

### 3. How many rows KDE looks at

```rust
// diogenes-plan/src/kde.rs; the rest of KdeColumnWidth is as in 0062 section 1
Contents {
    /// How many rows are looked at, those in view first. It decides which names out of sight the column is already wide enough for.
    rows_looked_at: KdeRowsLookedAt,
    /// … (as in 0062)
    least_characters: u32,
},

pub enum KdeRowsLookedAt {
    /// What `QHeaderView::resizeContentsPrecision` is when nobody sets it: 1000 in Qt 6.12. The realiser sets nothing.
    ToolkitsDefault,
    /// `QHeaderView::setResizeContentsPrecision(rows)`. 0: only what is in view.
    AtMost { rows: u32 },
}
```

- The rule for the identifying column is `Contents { rows_looked_at: KdeRowsLookedAt::ToolkitsDefault, least_characters: 16 }`.
- **`0062` section 6, the gate:** if one measurement takes more than 16 ms, the *rule* becomes `AtMost { rows }` with the reason and the time that was measured, and not less than 200. Never a marked number in the realiser. Below 200, `0062`'s "Revisit if" holds.
- There is no variant for "all rows". An app that wants it adds one, and with it the cost, in sight.
- The binding is there (`QHeaderView_SetResizeContentsPrecision`). The realiser must not use `QHeaderView::saveState` and `restoreState`: they carry this number too. It does not today.

### 4. `narrowest_screen`

`0064` section 2, the documentation of `GnomePlan::narrowest_screen`:

> The smallest screen we measure by. What says that it fits it (`FitsNarrowestScreen`, the window for jobs) does so whole. The list of a document is usable there and may scroll sideways (0043). Of the rest nothing is promised.

### 5. What `0064`'s table left out

**The motion's table is the classification**, with these answers. `0064` section 3 gets a pointer to it.

| Number | Answer |
|---|---|
| least height of 1, `job/window.rs:46` | **−1**, which undoes libadwaita's 200 and says "as high as its content". No mark |
| `MARK_SIZE` 16 | `gtk::IconSize::Normal`. M3.AM looks at a doubtful row once, beside today's |
| 12 in `window.rs:528` | `groups_px`: each button stands by itself. Nothing moves |
| 10 s for settings, both | mechanism, marked "a storage that hangs would hold the process for ever". Saying the number to a person does not make it a preference; the sentence is the plan's, and is filled from the constant |
| `PATIENCE_MS` | mechanism; becomes a `Duration`, so that the check sees it, and is turned into milliseconds at the call |
| 60 frames; the counts of rows and objects | mechanism, marked for the reader, though the check cannot see them |

M3.AM goes through every number in both realisers and gives it one of the four kinds: in the plan, by the toolkit's name, or marked where it stands. **It appends no table to a record:** `plan --report` prints the marks and cannot go stale. Only a number that fits no kind, or a choice for which `0064` has no field, comes back as a question.

### 6. The check

- `0064` section 5, its last item: "A realiser crate that has an item of code and no list fails. One without an item is printed as having nothing to look at yet." An item is one in `syn::File::items` of `lib.rs`. So the first `mod` of Mac-a and of Win-a needs its list.
- `property("spacing", …)`, and the same for every other name in the list, counts as that call.
- 0 and −1 stay the only numbers allowed.

### Who builds what

| Package | Builds |
|---|---|
| **M3.AI** | `has_a_widest_text`; section 3; for KDE C22, the test and the fallback |
| **M3.AM** | the rest: C22 on the other three, GNOME's fallback and test, section 2 with `plans/macos` and `plans/windows`, sections 4 to 6 |
| **M8.Win-c, M8.Mac-b** | the look, the test over seven values in their realisers, the end of `Estimated…` |

## Why

**1. A number for a fault hides the fault.** Both briefs agree, and so do I. Sixteen characters look right, and a faulty plan that looks right is the one that ships. But as wide as the title is useless for reading ("Fo…"), so it may only be the answer for a plan that nobody checked. Nothing checks this today: `format.rs:243` says that it "is held in `diogenes-idiom-gnome`", and there one test pins the standard table, with no override. C22 sees the resolved plan with the app's overrides in it. The proposition as written had no such thing; both advocates added it.

**2. `0062` asked a question that does not need a screen, at least on Windows.** It said: look whether dates are whole with larger text; if not, try `WidestOfFormat` first. Windows' text goes to 225 %, and an American date alone needs 170 of the 150 effective pixels at 150 %. No fixed number holds a text that grows to more than twice its width. So the condition is met, and its own remedy follows. `0064` section 7 allows it: "Relations can be stated now, since they are true unseen."

*On macOS the case is weaker, and I say so.* Today's 180 points held every date I measured, and I found no public way for an app to follow the text size there. The relation is chosen for what `0043` says of locales, and so that the two realisers begin from one meaning. Nobody loses by it: neither exists.

*Why not all seven.* `Characters(n)` for text, kind and count would be a new choice without a look, which `0064` section 7 forbids; and how the name's column behaves on macOS is open.

*Why a variant and not a sentence.* `width: u32` hides that nobody has seen it. A sentence in a record is not met by the person who writes the realiser; a variant is, and deleting it makes the compiler name every place. It is no second channel for a rule's source, which `0064` refused: it says which *unit* is there on sufferance.

**3. Which rows are looked at is seen.** One long name in row 600 of 2000: the column is 436 wide with Qt's thousand and the name is whole; with 200 or 500 it is 420 and the name is cut. The first question of `0064` that fits a *smaller* number is then "somebody would rather have another", which is the third kind and not the fourth. So the proposition would have put a chosen number into a realiser, by the record that says there is none, and exactly when the gate fails.
The brief for is right that a field with 1000 says that a designer chose it, and nobody did. `ToolkitsDefault` meets that: it writes no number and gives Qt's name. And the owner's preference is plain: heuristics "must be overridable by a caller who knows better". `0062` had given that choice, and the reason to take it back does not hold against a variant that costs one line in the realiser.

**5. One list.** A dated table of every number is wrong after the next commit. The marks are the list, where the number is.

## What was checked

On 2026-12-31, at `18f517c`. Our code was read and not run. Scripts: `litigation/65judge/` in the session's scratch directory.

**Run**

| What | Found |
|---|---|
| The width of the name, `max(asked, left)`, PySide6 6.12.1, offscreen, Fusion, 9 pt, view of 616, one name of 70 characters in row 600; left over: 420 | 2000 and 100,000 rows: at 0, 200 and 500 rows **420, cut**; at 1000 and all rows **436, whole**. In a list of 100 rows every setting but 0 is the same |
| Its time with 100,000 rows (Python's model, not ours) | 200: 1.0 ms; 1000: 5.0 ms; all: 506 ms |
| A column without its 16 characters, GTK 4 and libadwaita 1.10, the brief for's replica, run again | as it says: 30 and 58 wide in place of 144 at 100 %, 44 and 86 at 150 %; the same at row 2000 |
| `AdwWindow` with a least height of nothing, 1 and −1 | 200, 88, **88** |
| Dates at 12 epx in Selawik, without margins | "12/28/2026 10:58 PM": 114 at 100 %, 142 at 125 %, **170 at 150 %**, 227 at 200 %, 256 at 225 %. "28.12.2026 22:58": 133 at 150 %, **177 at 200 %**. A short American one, "1/8/2026 9:05 AM": 143 at 150 %, 191 at 200 % |
| Dates at 13 pt in Inter, *in place of* Apple's font, CLDR's medium date and short time, eight locales | at most 160 in American English and 175 in Brazilian Portuguese, against 180 |

**Read**

- Qt 6.12.1: the default of 1000 ([qheaderview_p.h](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview_p.h#L88)); `sizeHintForColumn` takes the rows in view first and then goes both ways ([qtreeview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qtreeview.cpp#L2947)); 0 is the visible area, −1 everything, and the number is part of the saved state ([qheaderview.cpp](https://github.com/qt/qtbase/blob/v6.12.1/src/widgets/itemviews/qheaderview.cpp#L1323)).
- libadwaita 1.10.0: 360×200 by `gtk_widget_set_size_request` ([adw-window.c](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-window.c#L344)); `.normal-icons` is 16 px ([_common.scss](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss#L34)).
- Windows: 100 to 225 %; "DirectWrite, GDI, and XAML SwapChainPanels do not natively support text scaling", "Don't specify absolute sizes for your controls" ([Text scaling](https://learn.microsoft.com/windows/apps/develop/input/text-scaling)). The padding: [LVM_GETSTRINGWIDTH](https://learn.microsoft.com/windows/win32/controls/lvm-getstringwidth).
- macOS: people report in Apple's forums that `preferredFont(forTextStyle:)` does not follow the text size of the settings and that no API gives it ([818858](https://developer.apple.com/forums/thread/818858), [746501](https://developer.apple.com/forums/thread/746501)). Seen as a search's summary, not in Apple's documentation.
- Ours: no property about the widths of columns in any `conformance.rs`; the pinned test in `resolve_toy.rs` has no overrides; `xtask/src/plan/platforms.rs` runs conformance on the plan with them; both stubs have no item.

**Misstatements**

- **For: "Which rows Qt looks at is a cost", and the difference "is mostly covered by the rest of `0062`".** Its own list had a name of 298 in a column of 381, where it is covered. With one a little longer it is not. The brief does say that a person can see it, "a little".
- **For: "the exception costs nobody anything meanwhile".** It costs M8.Win-c a change of the plan's type after it has seen what arithmetic says today.
- **Against: "an estimate that arithmetic already refutes"** is true of dates on Windows. For macOS it admits that it measured nothing, and my figures do not refute 180.
- **Against: the 1 "gets a mark".** Not needed; −1 is allowed and says it better.
- **Motion: `0043` "has a test that no plan asks for" such a text.** `0043` asked for one; what there is looks at the standard table alone.

**Not checked:** our app on any desktop; Breeze; real Segoe UI or San Francisco; the time with our model; `IconSize::Normal` inside a cell; whether Finder's dates get shorter in a narrow column; the check and C22, which nobody has written; anything on macOS or Windows.

## What the losing side got right

- **It is smaller.** Two enums, a function and a property are more than none. If `AtMost` is never used and nobody misses it, its field was not worth having.
- **Nobody chose the thousand.** That is why no number stands in the plan.
- **An app's real wish is how much of a name is safe**, and that is `least_characters`. If an app asks for "never cut, whatever it costs", it wants a promise with a name, and not a larger count.
- **An exception needs an end with a consequence.** "Neither package is done while …" is the brief for's.
- **Two units in one table**, half relation and half estimate, are untidy, and M8 opens every row again anyway. That is the price of section 2.
- **On macOS even the shape is unknown.** If AppKit turns out to do something better by itself, `WidestOfFormat` there was written too early.

## Consequences for other areas

- **`0043`, `0062`, `0064`** get amendments that point here, with the words above. `0064`'s "`0043`, `0062`: unchanged" is no longer true. **`0002`** D10.4 gains C22.
- **Roadmap:** the "not settled" notes at M3.AM, M8.Win-c and M8.Mac-b go. M3.AM's files gain `macos.rs` and `windows.rs` of the plan, their rules and resolvers, `facts.rs`, `window.rs`, `job/notification.rs`, `setting_storage.rs` and KDE's `settings/storage.rs`. M3.AI waits for nothing more here.
- **M8.Win-c, M8.Mac-b:** their formatters need `widest_samples`, as GNOME's and KDE's have.
- **Any new `CellValueType`** has to answer `has_a_widest_text`; the match has no `_`.
- **`docs/research/`:** `kde-idiom-rules.md` should be given the table of precisions, `windows-idiom-rules.md` the dates at larger text, `gnome.md` that −1 undoes `AdwWindow`'s least size.

## Deferred / open

1. **Whether Qt's thousand holds the gate with our model.** *Settled by* M3.AI's measurement in a release build. Until then: `ToolkitsDefault`.
2. **Text, kind, count and the name on macOS and Windows.** *Settled by* M8.Mac-b and M8.Win-c, looking, on Windows also at 150 and 225 %. Until then: `Estimated…`.
3. **Whether `WidestOfFormat` is what a date's column does on macOS**, where Finder may write shorter dates in a narrower column. *Settled by* looking at Finder in M8.Mac-b. Until then: as ruled.
4. **The numbers inside `diogenes-kde-toolkit`** (Dolphin's 1.3 and 0.5 in `tree_view.rs`), which the check does not read. *Settled by* M3.AM's list: if there are more than these, the check reads that crate too. Until then: their source stands beside them.

## Revisit if

- An app overrides `rows_looked_at`, or somebody reports that a long name is whole in one list and cut in another: then the promise may be wrong, and not the count.
- `EstimatedEpx` or `EstimatedPt` is still there when M8 closes, or is used for a kind of value that is not in the table of section 2.
- A platform writes a count with a widest form, or a size without one: then `has_a_widest_text` moves into the idiom crates.
- Somebody meets a column as wide as its title in a program that was shipped: then C22 is not run where it should be.
- Qt changes its default, or `sizeHintForColumn` no longer begins with the rows in view.

## Amendments

Nothing above this heading was changed but the last sentence of the first paragraph.

### 2026-12-31: by M3.AI, as built on KDE

1. **"Deferred" 1 is settled: `ToolkitsDefault` stays.** Qt's thousand rows take a median of 10 to 11 ms with our model in a release build, if every row has the same icon while they are measured (`0062`, amendment 6, which has what is over 16). It departs from nothing.
   *2027-01-01 (third reading):* the gate of 16 ms in `0062` section 6 is held on the median, and 9 of 144 measurements were over it, the longest 20.9 ms. So "it departs from nothing" holds for this record and not for `0062` (its amendment 6, and the line under it).
2. **Section 1 on KDE is built as written:** `has_a_widest_text`, C22, the test over seven values and the fallback. C22 says nothing of a column that no collection declares; that cannot be shown and is reported elsewhere. This fills a gap.
