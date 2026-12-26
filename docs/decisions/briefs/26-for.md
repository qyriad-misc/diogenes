# Brief 26, for: limit what would be wrong at any size

**Position.** The 6,000 lines should go, because the line total counts reasons, repays deleting them, and measures how much of KDE the plans name; what it stood in for can be checked directly. I keep the proposition's shape and three of its rules, drop its 60-lines-per-unit average, which rewards the wrong thing, and add a check for a memory hazard I found in the very classes M3.H needs. I also built the settings dialog the motion wants compared: through the generated units it is 204 lines of Rust code in the toolkit and none of C++, against about 120 lines of C++ that break three of `0004` D4's rules.

## What I changed, and why

| Strawman | Here | Why |
|---|---|---|
| 6,000 withdrawn, 150 units kept | the same; `kde-check` also **prints** lines of code, comments, units and `unsafe`, and limits none of them | a figure can be watched without being a gate |
| every public function is called by the realiser or gallery | called by product code, **or** in a trait that says it is for tests | as written it fails today for good reasons: tests need `row_qt_sees`, `ask_to_close_tab` |
| ≤ 60 code lines per unit | **dropped** | see below |
| no `unsafe` in the realiser | `#![forbid(unsafe_code)]` in the realiser, gallery and `archiver-kde` | the compiler enforces it; today nothing does |
| – | **new:** the toolkit may not call a generated function that takes a non-`const` string or list, unless a list says why | such a parameter may be a C++ `T&` that Qt keeps; the ABI hands it a temporary |
| the opponent makes the comparison | made here, and run | it need not wait |

**Why the average goes.** It is an allowance that grows with units, and units are what the build pays for. My spike needed `libkfile`, a unit wanted for one enum; that alone would buy 60 lines of anything. The spike came to 23 lines a unit, so it would have *lowered* the average from 51 to 48 and left room for some 900 lines that wrap nothing. A rule that passes more easily after adding a unit is pointed the wrong way.

## What the number protected, and what protects it now

`0004` says what the trigger was for: "the 'private Qt binding' cost has arrived". That cost has parts:

| Part | Is a line total its measure? | What holds it |
|---|---|---|
| unsafe FFI "nobody upstream tests" (`0004`, "What the losing side got right" 2) | No. A `SAFETY` comment counts as much as the block it justifies | the lint `undocumented_unsafe_blocks`; the hazard tests; `forbid` above it; the new check |
| build time, upstream churn | No, both grow with units | 150 units; `0004`'s five minutes for a clean `-sys` build |
| becoming a toolkit of its own | Weakly | it may depend only on the `-sys` crate (checked now); nothing uncalled; D3.5 has each wrapper name the C++ overload it means |
| honesty about having chosen this over a shim | Only as a reminder to compare | the comparison below, and the per-class triggers that stay |

By my count today the crate has 5,660 lines, of which 3,499 are code. The remaining 2,161 are comments and blank lines. An author 340 lines short has a cheap way out that improves nothing: delete reasons. CLAUDE.md asks for the opposite ("the reasoning behind them written down").

**Is the toolkit doing what GTK's bindings do upstream?** Yes, and it is small beside them. I counted code lines (neither blank nor comment) of the crates the GNOME realiser uses, outside their generated `auto/` folders:

| Crate | Hand-written code |
|---|---|
| `glib` 0.22.11 | 36,227 |
| `gio` 0.22.11 | 21,396 |
| `gtk4` 0.11.5 | 19,085 |
| `libadwaita` 0.9.2 | 1,114 |
| **`diogenes-kde-toolkit`** | **3,499** |

Those crates cover far more than one app, so this is no measure of thrift. It does show what sort of thing the toolkit is. About 850 of its lines (ownership, callbacks, casts, lifetimes, strings, threads) are the counterpart of `glib`'s object layer and do not grow with KDE's class list. The rest grows with the nouns in `KdePlan`, which `0001` D4 allows to be any of the platform's. Capping it caps the plans.

**Has upstream arrived?** No. `cxx-kde-frameworks` at `b64f939` (2026-12-25) has modules for KCMUtils, KConfigWidgets (only `KStyleManager`), KCoreAddons, KCrash, KI18n and KIconThemes: no KXmlGui, KIO, KJobWidgets or KWidgetsAddons (<https://github.com/KDE/cxx-kde-frameworks>). CXX-Qt still says it does "not provide Rust bindings for QWidgets APIs" (<https://github.com/KDAB/cxx-qt/blob/main/README.md>). That trigger of `0004` stays, unmet.

## The comparison, run

In a scratch copy I vendored nine more units at the pinned commit, wrote `settings.rs` for the toolkit, and an example that plays the realiser: two pages, and each of the five `SettingType`s (flag, choice, number, folder, text).

Run under `tools/headless-run --desktop kde` (Qt 6.12.1, KF 6.33.0): a Breeze `KConfigDialog` with KDE's page list, search field, Defaults, Apply and Help. The labels are the accessible names of the text field and the spin button. I cleared the check box, typed `cp866` and pressed OK. The callback reported both; `kde-settingsrc` held exactly those two keys, under `[Settings]`; a restart loaded them. (`settings.rs`, the example, `shaped.cpp`, logs and screenshots: `/tmp/claude-0/s/696068242576/scratchpad/litigation/26for/`.)

| | generated units | one shaped entry point |
|---|---|---|
| hand-written C++ | 0 | about 120 lines (compiled, not run) |
| Rust in the toolkit | 204 lines of code: 184 in `settings.rs`, 20 table rows | a wrapper still, not written: structs, strings, a callback, lifetimes |
| Rust that walks the plan's rows | 47, safe, the example's data included | filling the C structs |
| new units | 9 (16,846 generated lines of `.cpp`) | 0 |
| which control shows a setting | Rust, from the plan | a `switch` in C++ |
| `0004` D4 | nothing to ask | breaks (a) one symbol for each function, (b) no branch of its own, (c) no string literal (`"kcfg_"`, `"kcfg_property"`, `"text"`) |
| the supplement's 300 | stays 132 | about 250 |

The literals could be passed in as arguments. The `switch` could not go: it *is* the function. The Extract dialog's option rows would then need the same `switch` in another container.

What decides it is where the next change lands. A setting with an explanation under it is one more row in Rust, or a new field in a C struct, a new C++ branch and a new Rust mirror. That is `0004`'s own reason, now with numbers.

**The shim as a whole.** The brief for it estimated 1,500–2,500 lines of C++, before tabs, job views, three job dialogs and message boxes existed. One dialog costs some 120 of them. The shim would save the cast and class tables and the address-keyed callbacks; it would not save the Rust that owns, lends and checks. I see no class for which it wins today. It stays the named fallback for **one** class at a time, by the triggers that remain.

### What the comparison found

`KCoreConfigSkeleton::addItemString(name, QString &reference, …)` keeps the reference: the item's member is `T &mReference` (kconfig v6.33.0, `src/core/kcoreconfigskeleton.h:417`). The generated function builds a `QString` on its own stack and passes that (`libkcoreconfigskeleton.cpp:837–843` at the pin):

```cpp
QString reference_QString = QString::fromUtf8(reference.data, reference.len);
...
return self->addItemString(name_QString, reference_QString, defaultValue_QString, key_QString);
```

Every later `load()` would write through a dangling reference. I read this and did not run it. The spike avoids it with `addItemProperty`, whose variable is a `QVariant*` on the heap.

This counts against my side: a hand-written shim would not have this fault, and it is the kind `0004` says to count. But no line limit would have caught it, and one check can. The declaration gives it away, since a kept `QString&` crosses as `libqt_string reference` where an input is `const libqt_string`. In the 68 vendored units, 67 functions take such a parameter. The toolkit calls none of them, so the rule holds from its first day.

## The design

```rust
// xtask/src/kde/check.rs, beside the supplement's rules
/// Printed by `kde-check`, and limited by nothing (0004, as this ruling amends it).
#[derive(Debug)]
struct ToolkitFigures { code: usize, comments: usize, blank: usize, units: usize, unsafe_blocks: usize }

/// A public item of the toolkit that no product crate names.
#[derive(Debug)]
struct UncalledWrapper { file: PathBuf, line: usize, name: String }

/// A generated function whose string or list parameter is not `const`, called by the toolkit.
/// C++ may keep what it is given, and is given a temporary.
#[derive(Debug)]
struct MayKeepATemporary { function: String, called_at: PathBuf }

/// The exceptions, each with why C++ does not keep it.
const COPIES_WHAT_IT_IS_GIVEN: &[(&str, &str)] = &[];
```

```rust
// diogenes-realise-kde, diogenes-kde-gallery, archiver-kde: crate root
#![forbid(unsafe_code)]

// diogenes-kde-toolkit: what only a test may want, and says so
pub trait KdeTabWidgetTestMethods: KdeQtHandle<Class = sys::QTabWidget> {
    fn ask_to_close_tab(&self, ui: KdeUiThread, index: usize) -> Result<(), KdeQtObjectGone>;
}
```

I tried "nothing uncalled" by name over the crate's 211 public functions and trait methods. **19 are named by no product code.** Most serve tests. `KdeActionMethods::set_checkable` is called by nothing at all. The rule already finds something that 6,000 lines did not. Matching by name misses a dead `show` beside a live one; that is a floor under review, not a replacement for it.

**What reopens the choice:** everything in `0004` "Revisit if" but the line count, among them 150 units, the five-minute build, more than two memory defects from the ABI's conventions, a missed budget, a pin that no longer compiles, and upstream bindings. Passing one means a written comparison for the class concerned before more is built on it, not a stop to all work.

**The crate is not divided.** Jobs, dialogs and views share one ownership model, one callback table and one cast table. Dividing it would make `KdeQtOwned::from_raw` and its like public, which today are `pub(crate)`. That widens the unsafe surface to make a number smaller.

**M3.H** begins with the settings dialog, then `KFileWidget`, and appends the printed figures to `0004` after each.

## Two worked examples

**1. A setting: "Open the folder afterwards".** One `SettingDeclaration` of type `Flag`.

- **KDE.** The plan has a page and a row; the realiser calls `new_check_box` and `add_setting`; `KConfigDialog` supplies Apply and Defaults. All of it goes through the toolkit, because no one else publishes these wrappers.
- **GNOME.** Stored in `GSettings` (`0010` D6), shown through `libadwaita`, whose wrappers are upstream's: 47,896 generated lines of code that nobody here counts.
- **Windows.** A `WindowsFrame` with one `WholeClient` island (`0005`), through `windows-bindgen` output.
- **macOS.** A settings window through `objc2-app-kit`, generated and upstream's.

Same declaration and the same kind of realiser code. Only KDE's wrappers are in our tree, so only KDE has a limit on how many platform nouns its plan may use. Peers should not differ in that.

**2. Extract, with its options.** The plan says `KdeGatheringDialog::FileWidgetWithOptions { file, options }`, as Ark's dialog is.

- **KDE.** `KFileWidget` is one more unit (`extras-kio/libkfilewidget`, present at the pin). Its rows are the form, combo box and check box of example 1, already wrapped. Under a line limit the tempting saving would be a plain `QFileDialog` and a second question, which is worse KDE.
- **GNOME, Windows, macOS.** Each presents the same parameters as its own plan says, through bindings that no limit of ours touches.

## Costs

1. **Nothing stops slow growth any more.** Each addition can be justified and the sum still be large. True. The sum is then the plans', and is argued where it arises, in a plan's `Because`. The printed figures keep it in sight.
2. **M3.H will be bigger than what was left.** The spike adds 291 lines by the old count, which would just fit in the 340. The detail pane, notices, filter and `KFileWidget` would not.
3. **Units may hurt before 150.** `kde-bindings --write` took 7.5 minutes with 77 units (6.4 of CPU, on a busy machine), where the research file records one to two at 47. Few people run it, but CI runs `--check`. M3.H should fix the allow-list or build that tool optimised; if neither helps, 150 is too high.
4. **Two more checks to maintain**, both textual.
5. **The spike is not the feature.** It has no explanations or group titles, and stores a choice by its position, which a reordering would break.

## Objections

**"A limit raised when it is reached has protected nothing."** Agreed, which is why I raise none. `0004` wrote a trigger for a comparison, not a ceiling. It fired, the comparison is above, and the choice held. Setting 9,000 now would be the failure this describes.

**"Without the number nothing reopens the choice."** `0004`'s other triggers remain, and each names something that has gone wrong. A line total can only say that something has been built.

**"Then count code only, as the supplement does."** Better than today, and it would end the harm to comments. But 3,499 of 6,000 leaves room for 2,500 lines of anything, dead wrappers included, and still counts nouns. The supplement's 300 is another matter: hand-written C++ is itself the cost there, and `0004` D4 stays as it is.

**"Generate the wrappers."** Not now. The lines that matter are where a generator cannot know: which reference Qt keeps, who deletes the dialog, that Escape finishes one twice. A generator would have wrapped `AddItemString`.
