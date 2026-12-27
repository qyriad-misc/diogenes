# Motion 61, brief FOR option (c), sharpened

**Summary.** A number that limits how much of the content a person gets to see, or says when they see it, is an idiom decision and belongs in the plan with its own `Because`; a number that only spaces or sizes things is how a realiser carries one out, and belongs in one sourced file, `measures.rs`.
The line can be drawn by the *toolkit call* the number goes into, so a machine can hold most of it and an author can apply it alone.
The number that raised this motion shows why it matters: "30" is right in one text size only, and what should have been written down is the rule that it stands for, "never wider than what fits the narrowest screen GNOME asks us to support".

## What I changed in the strawman, and why

| Strawman | Sharpened | Why |
|---|---|---|
| "how much of something a person sees, or when" | the same, plus a list of the calls that *limit* and of those that *space* | answers "the line needs judgement" |
| a `Because` | **its own** `Because`, on a small node of measures | the nearest `because` speaks for a node (`0018` item 6). A number put straight into `GnomeJobRowPlan` would borrow a citation that contradicts it (below) |
| "characters, lines, a share, milliseconds; pixels last" | text is limited in characters *and* by what fits; pixels only for the size of a dialog or a list, and for a number the platform itself publishes | `0043`'s reason is about text in fonts and locales |
| `xtask layout --check` refuses literals | the scan of source beside `xtask/src/plan/purity.rs` does | `layout`'s rules are "facts about crates" by its own module comment. `purity.rs` already parses source with `syn` |
| macOS and Windows begin "with the fields filled in" | they begin with `measures.rs` and the scan. Each field comes before the package that *shows* the thing | Mac-a is "Window without a document" and Win-a is "Bindings and staging": neither shows a job |

**The test, in one sentence:** *if another value would leave a person with more or less of the content in sight, or sooner or later, it is the plan's; if only the look would change, it is the table's.*

## The evidence

### 1. The missing place for a reason has already cost us, four times

- **The job row cites a file that says something else.** `gnome.job.row` cites Files' [`nautilus-progress-info-widget.blp`](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-info-widget.blp). That file has `max-width-chars: 40` and `ellipsize: middle` for the name. We wrap at 30. `--explain` shows the citation, and nothing shows the difference.
- **The columns dialog is "like Files'" by `0056` section 3, and is not.** The motion's table gives no source for our 400 pixels. Files' dialog "Visible Columns" has `content-width: 360` and `content-height: 480` ([`nautilus-column-chooser.blp`](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-column-chooser.blp)). A field with a `cites` would have made its author look. (The research file for this motion does not have this either.)
- **The jobs scroll beyond 480 pixels.** GNOME's guidelines ask apps that suit a phone to scale down to 360×294 ([adaptive.rst](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/guidelines/adaptive.rst)). 480 cannot fit there. Files' 270 ([`nautilus-progress-indicator.blp`](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-indicator.blp)) can. I do not know that this is why Files chose it.
- **The wrap at 30 is right at one text size.** I measured it:

*Run on 2026-12-27:* GTK 4.24.1, Adwaita Sans 11, `tools/headless-run --desktop gnome`, a Python replica of `row_label()` with the three texts of the realiser's own test, `gtk-xft-dpi` multiplied. The widest natural width of the three, in pixels. **Not our app.** (`litigation/61for/exp.py` in the session's scratch directory.)

| Text size | 24 characters | 30 | 34 | Room, by our test |
|---|---|---|---|---|
| 1.0 | 216 | **269** | 306 | 274 |
| 1.15 | 258 | **330** | 373 | 274 |
| 1.25 (GNOME's "Large", [`DPI_FACTOR_LARGE`](https://gitlab.gnome.org/GNOME/gnome-control-center/-/blob/main/panels/universal-access/cc-ua-macros.h)) | 288 | **359** | 408 | 274 |

At 1.0 this agrees with `6c1922d` (268 and 304) to within two pixels. At 1.15 "30" already wants more than "34" did when it cut off "Open Folder". By the mechanism that the commit describes, the button should be cut off again there. I have not looked at the app in that state. The test passes because it runs at one size.
**So the constant hides its intent.** "Intent over correctness" is the owner's first preference, and this is a clean case: 30 is the outcome, and "fits 360" is the purpose.

### 2. "When" is plainly the platform's idiom

| Platform | When a job is shown | Source |
|---|---|---|
| KDE | after 500 ms | [`kwidgetjobtracker.cpp`](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L79) |
| GNOME | if elapsed plus remaining time is over 2 s, first asked after 1.5 s | [`nautilus-progress-indicator.c`](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-progress-indicator.c), `OPERATION_MINIMUM_TIME`, `schedule_operations_start` |
| Windows | feedback for what takes 2 s or longer; no progress *bar* for what takes about 5 s or less | [Progress Bars](https://learn.microsoft.com/windows/win32/uxguide/progress-bars), which says of itself that it was written for Windows 7 and not updated |
| macOS | I found no number | to be looked at on the runner |

These are different behaviours, each with a first-party source: the very kind of fact the plans exist for.
KDE's plan states it already, in the documentation of `WindowJobTracker`. The job surfaces of GNOME, macOS and Windows state no delay, and in GNOME's `job/*.rs` I found none. Without a field, whoever writes Win-f decides it in a `Duration::from_millis`.

### 3. The line is mostly in the calls

I searched GNOME's realiser for calls that limit (`max_width_chars`, `width_chars`, `max_content_height`, `maximum_size`, `content_width`, `content_height`, …), leaving out tests. Five take a constant: `job/row.rs:55` and `:234`, `search.rs:31`, `location.rs:120`, `column_commands.rs:144`. **Those are five of the six rows that this brief gives to GNOME's plan.** The sixth, 32 folders, is a `usize` that no layout call sees.
The other limiting calls take their value from the plan or from something measured by its order (`report.rs:86`, `facts.rs:274`, `collection/cell.rs:95,144,145`). So the code already draws this line nearly everywhere, and the five are the exceptions.

## The design

```rust
// diogenes-plan/src/gnome.rs
/// How wide running text gets before it breaks. Both limits hold, and the smaller wins.
pub struct GnomeTextRun {
    /// Longer lines are hard to read.
    pub most_characters: u32,
    /// And never wider than what is left in a window this wide, in the user's font and text size.
    /// The realiser measures what is left, and again when either changes, as for columns (0043).
    pub fits_window_of: u32,
}

/// Limits of the jobs' list, in the popover and in its window. Their own node, so that their reason is
/// not that of the row (0018 item 6). The room between things is not here: `measures.rs` of the realiser.
pub struct GnomeJobListLimits {
    pub words: GnomeTextRun,
    /// Beyond this height the rows scroll, in application pixels.
    pub scrolls_beyond: u32,
    pub because: Because,
}
```

```rust
// diogenes-idiom-gnome/src/standard.rs
const JOB_LIST_LIMITS: GnomeRule = GnomeRule::new(
    "gnome.job.list-limits",
    "The words of a job wrap at 30 characters or where a window of 360 pixels ends, and the list scrolls when it is taller than Files'.",
    "no source found; by looking: at 34 characters and 360 pixels \"Open Folder\" was cut off (GTK 4.24.1, 6c1922d). \
     Differs from Files 50.5, which has 40 characters on one line, cut in the middle: ours are sentences and wrap. 270 is Files'",
);
// node: GnomeJobListLimits { words: GnomeTextRun { most_characters: 30, fits_window_of: 360 }, scrolls_beyond: 270, .. }
```

```rust
// diogenes-realise-gnome/src/measures.rs: the whole of what the realiser may choose
/// Files' popover has 6 (`nautilus-progress-indicator.blp`, 50.5). Ours has twice that: no source found.
pub const BETWEEN_ROWS: i32 = 12;
pub const BETWEEN_LINES: i32 = 6;
```

**The check** has two lists of names per toolkit:

- *A call that limits* accepts no literal and no constant, not even one of `measures`. Its message says: "this decides how much a person sees; it is a field of the plan (this ruling)".
- *A call that spaces* accepts 0, a value, or `measures::NAME`.
- `Duration::from_millis` and `from_secs` outside tests accept a plan's field or `measures::waits::NAME`, where each has a line saying why nobody sees it as such.

**It cannot see** a constant that is passed through a variable or a function, a count such as 32, or whether a citation is true. It is a floor, as `layout` says of its own source scans.

**An app that knows better** is served too. The rule tables are a parameter of the resolver, so it can pass another value today. A constant in a realiser cannot be reached at all, which is against "heuristics must be overridable by a caller who knows better".

## Worked example 1: a leftover under a long path, on a narrow screen

An extraction to `/run/media/…/Photographs of the summer/` was killed. Its row says so and offers "Open Folder".

- **GNOME.** At normal size the words wrap at 30 characters, as today. At Large the realiser finds that 30 want 359 pixels where 274 are left, and wraps earlier. The button stays whole. `--explain gnome.job.list-limits` says why, and that Files does otherwise.
- **KDE.** Running jobs are in Plasma's own window or in the row at the bottom. Where KDE lays the text out, there is no number of ours, and the plan has no field. Nothing is invented for symmetry.
- **macOS.** `progress_window: width: 400` is already in the plan. What a long path does there (wrap, or one line cut in the middle) is written nowhere. That becomes a field before Mac-d, which has the jobs, and its value is confirmed on the runner.
- **Windows.** The same gap before Win-f, with `progress_frame: width: 440`. The answer cannot be GNOME's or Files': WinUI's [`TextTrimming`](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.texttrimming) has no cut in the middle. So it is a decision per platform. The room between text and edge is the table's, and starts from Microsoft's 8, 12 and 16 epx ([Content layout and spacing](https://learn.microsoft.com/windows/apps/design/basics/content-basics)).

## Worked example 2: a small archive is extracted in 800 ms

- **KDE.** The row comes at 500 ms. The plan's documentation says so for every such row, which `0018` item 6 makes part of the plan. The constant carries it out and stays, with a pointer.
- **GNOME.** Files would show nothing, since the operation takes less than two seconds. Our plan is silent. A `shown_after_ms` forces the question, and "at once, unlike Files, because …" is an allowed answer.
- **Windows.** Microsoft's old guide would show no bar. The field cites it and says how old it is.
- **macOS.** "no source found; by looking: …", from the runner.

On all four the author has to give an answer, and a reader can find it in the plan's diff.

## The motion's table, row by row

| Number | Side | Note |
|---|---|---|
| wrap at 30 | plan | with `fits_window_of: 360` |
| scroll at 480 | plan | to Files' 270, looked at with six jobs first |
| search entry, 500 px | plan | it limits how much of what was typed is seen. As `most_characters`; "no source found". That the entry also has a look does not change this: if a number does both, the plan has it |
| 32 folders, 7 characters | plan | 7 cites Files' constant |
| columns dialog, 400 px | plan | to Files' 360; the widths of the report and of the facts are in the plan already |
| KDE's list keeps 80 px | plan | as two rows and the header, which is what its comment says it is |
| KDE's 500 ms | plan, as now | by documentation |
| 200 ms after KDE's window; `0062`'s 150 ms | `measures::waits` | they wait for another event, and no person is meant to notice |
| 12, 6, 2, 128 | `measures` | |
| the step of 1 | neither | the setting is a whole number, and 1 is the smallest change of one. No platform differs (`0055`) |

That is six numbers for GNOME and one for KDE, not the "some fifteen" and eight of option (a).

**What a `Because` says for a number found by looking:** `no source found; by looking: <what went wrong, at which size, with which version>`, and, if the first-party app has another number, `Differs from <app>: <its number>, because …`. This begins with the existing `NO_SOURCE`, so `is_sourced()` is false and the count that the idiom crates' tests pin (GNOME: 123 rules, 19 without a source) changes in the diff. No new type is needed.

**Where the test goes.** The realiser keeps one, about what it owes for *any* plan: at text sizes 1.0, 1.25 and 2.0, no row wants more than is left. `xtask verify gnome`, which runs the app against the plan, looks at the button. So no GTK test has to know the number 30.

## The costs, and why they are worth paying

- **Changing the 30 takes longer**: a rule, a regenerated plan and its diff, where it was one line. This is real. But only seven numbers pay it, and the look and the measurement are the larger part of the work. In return the change is seen in `outline.txt`, beside the other platforms'.
- **Measuring what is left is new code in GNOME's realiser**, and I have not built it. `columns.rs:104` already listens for the font and the text size for the same purpose.
- **Two lists of call names per toolkit** have to be kept. A name that is missing lets a number through silently.
- **`measures.rs` is a small table of choices in a realiser.** I concede that a person can see 12 against 6. What makes it tolerable is that nothing becomes unreachable or late by it, and that each entry says whence it comes.

## Objections

**"Then it is a rule table by another name; `0001` D4.4 forbids it."** D4.4 forbids *idiom decisions*. A plan that says "a row, with this and that in it" has decided. `0018` item 6 lets a node's documentation carry what holds for all of its kind, and the plan's documentation will name `measures.rs`. If the judge reads D4.4 more strictly, the consistent alternative is (a), not (d).

**"Consistency wants (a): every visible number."** (a) removes judgement by treating unlike things alike. A margin has no meaning beyond itself, and a `Because` for each 12 would mostly read "no source found". That devalues the phrase where it is a warning. "Do not collapse channels that carry meaning" cuts against it.

**"(b) is simpler: put all of them in the table."** Then a delay that differs between KDE and Files, with sources for both, would sit in two realisers, out of `--explain`, out of the plan's diff and beyond an override. The columns dialog shows what happens to a number with no such place.

**"The plans of macOS and Windows would be full of guesses."** The guess is made in any case. In the plan it is labelled as one, and it is made before the package that needs it, as M8.Both-c does for the rows of facts, "so a realiser would have to read the definition and choose the capitals".

**"A number in a plan can be false for years."** So can one in a realiser. `against_plan_gnome.rs` compares the app with the plan, and has nothing to compare a private constant with.

## What I ask the judge to rule

1. Option (c), with the one-sentence test and the two lists of calls.
2. The table above. 270 and 360 are adopted once somebody has looked at them with six jobs and with eight columns; if they are kept otherwise, the `Because` says why.
3. Running text: characters and "fits". Pixels: only sizes of dialogs and lists, and numbers that the platform publishes.
4. Limits have a node, and so a `Because`, of their own.
5. Before Mac-a and Win-a: an empty `measures.rs` in each realiser (Windows' with 8, 12 and 16) and the scan. Before Mac-d and Win-f: when a job shows, and how its words are cut.

## Not checked

Our app at a larger text size; 270 and 360 in our app; the scan, which I did by hand with `grep` and did not write; anything on macOS or Windows. KDE's realiser has wrappers with other names, so its list of calls has to be made by whoever builds the scan.
