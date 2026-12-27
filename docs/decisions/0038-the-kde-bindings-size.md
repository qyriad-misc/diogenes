# Decision 0038: The KDE toolkit has no size limit; it is held by what is wrong at any size, and a fault or a missed budget reopens the choice for one class

## Status

Decided 2026-12-26; litigated (motion `motions/26-the-kde-bindings-size.md`, briefs `briefs/26-for.md`, `briefs/26-against.md`). A synthesis. The *for* brief wins on the number: it goes, and none
replaces it. From the *against* brief come the unit that is reported (crossings), the place and form of the check on kept arguments, and stored names for choices. It amends `0004` D3 and "Revisit if", and adds to what
`kde-check` checks; it leaves D1, D2 and D4 as they are.

| The motion's question | Outcome | From |
|---|---|---|
| 1. What the limit protects | the honesty of the choice against a shim, through the C++ contracts that we vouch for. Not build time, which has its own triggers | against |
| 2. A number | none on the toolkit. `kde-check` prints crossings, lines and `unsafe` blocks. The 150 units stay and are now enforced | for |
| 3. What passing a trigger brings | a recorded comparison for the class concerned, before more is built on that class. Other work goes on | both |
| 4. Dividing the crate | no | both |
| 5. The comparison | made twice, by building. Generated wins for settings. A shim is the fallback for one class at a time | both |
| 6. M3.H | may start, with the three small changes of item 6 first | both, and the judge |

## Decision

### 1. The 6,000 lines are withdrawn

In `0004` "Revisit if", the bullet "`diogenes-kde-toolkit` passes 6,000 lines or `wrappers.toml` passes 150 units: …" is replaced by:

> - `wrappers.toml` passes 150 units. `kde-check` fails there. Compare for the class that passed it, and record the result with a new number or a new route.
> - The generated ABI has no sound way to do what a class needs: every function that would do it is refused by `0038` item 3 and no true reason can be written for an exception. Compare for that class.

Everything else in that list stays, among it the five-minute build, the missed budget and "more than two memory-safety defects". Item 4 makes the last one countable. There is no limit on lines, on lines
for each unit, or on crossings. `0004` D4 and its 300 lines of C++ are untouched.

### 2. What `kde-check` prints, and limits by nothing

```rust
// xtask/src/kde/check.rs
/// Printed by `kde-check`, and limited by nothing (0038 item 2).
#[derive(Debug)]
struct ToolkitFigures {
    /// Functions of the generated ABI, the supplement and the callback registrations that the
    /// toolkit names: the C++ contracts somebody here has read and vouches for.
    crossings: usize,
    units: usize,
    code_lines: usize,
    comment_lines: usize,
    unsafe_blocks: usize,
}

/// 0004 "Revisit if", as 0038 item 1 words it. Passing it needs a recorded comparison.
const UNITS_BEFORE_A_COMPARISON: usize = 150;
```

A **crossing** is a distinct `pub fn` of `bindings.rs`, `supplement.rs` or `callback_signatures.rs` whose name occurs in the toolkit's `src/` outside comments. That includes the destructors which
`class.rs` names without calling. Today: **376** crossings, 68 units, 3,499 lines of code. A package that adds a unit appends the figures to `0004`'s amendments, as packages do now with lines.

### 3. An argument that C++ may keep (`0004` D3, new rule 8)

*The toolkit may not name a generated function that takes a `libqt_string`, `libqt_list` or `libqt_map` parameter without `const`, unless `wrappers.toml` says why that is sound.*

The generator writes `const QString&` as `const libqt_string`, and `QString&` as plain `libqt_string`. For the second it passes a local variable of its own. If C++ keeps the reference, it dangles; if
C++ writes to it, the result is lost. Views and some values are written the same way and are harmless, which is what the exception is for.

```toml
# wrappers.toml, on the unit that declares the function
[[wrapper]]
unit     = "extras-kconfig/libkcoreconfigskeleton"
# …
not_kept = { KCoreConfigSkeleton__ItemEnum__Choice_SetName = "assigns to a field, which copies" }
```

```rust
// xtask/src/kde/wrappers.rs, in Wrapper (and the same key in the build script's own reader)
/// Functions with a string, list or map parameter that is not `const`, each with
/// why C++ neither keeps nor writes to what it is given (0038 item 3).
#[serde(default)]
pub not_kept: BTreeMap<String, String>,

// xtask/src/kde/check.rs
/// A generated function that the toolkit names, whose argument C++ may keep.
#[derive(Debug)]
struct MayKeepATemporary { function: String, parameter: String, unit: String, named_at: PathBuf }
```

- It reads the vendored `.hpp`. The Rust declarations cannot be used: bindgen drops `const` from an argument passed by value.
- It is part of `kde-check`, so it needs no libclang and runs in the bare suite. A `not_kept` row for a function that the toolkit does not name is an error too.
- Message: *"`KCoreConfigSkeleton_AddItemPath` takes `reference` as something C++ may keep or write to, and the generated code gives it a variable that is gone when the call returns. Use a function that takes a
  pointer to storage of ours, or say under `not_kept` in wrappers.toml why it is neither kept nor written (0038 item 3)."*
- It does not see a kept `bool*` or `int*`. There the signature shows that the storage is the caller's; the `SAFETY` comment names who owns it and until when.

### 4. A list of the ABI's faults, so that they can be counted

`docs/research/kde-binding.md` gets a section "Faults of the generated ABI's conventions": date, function, convention, how it was found, **whether it reached `main`**, what catches it now. Only those that
reached `main` count towards `0004`'s "more than two". The first row is `KCoreConfigSkeleton_AddItem{String,Path,Password}`: found before use, did not reach `main`, caught by item 3. The count is 0. Each new
*kind* of fault gets a check, or a sentence there saying why it cannot have one.

### 5. What else holds the crate to its purpose

1. **`#![forbid(unsafe_code)]`** at the root of `diogenes-realise-kde`, `diogenes-kde-gallery` and `archiver-kde`. All three have none today outside one test, which is a crate of its own and keeps it.
2. **Nothing is wrapped in advance.** `kde-check` takes every `pub fn` and every method of a `pub trait` in the toolkit and looks for its name in the toolkit's own `src/` (beyond the definition), the
   realiser, the gallery and `apps/archiver/kde`, examples and tests left out. One that is found nowhere must have a line in its documentation that begins `For tests:` and says what the test needs it for.
   Otherwise it is an error: delete it, or make the caller. The match is by name, so it finds some and not all; review does the rest. No separate traits for tests.
3. **The toolkit wraps nouns and walks no plan.** It has no type that lists the rows of a page. `0004` D3's dependency rule stays the check for the rest.
4. **The crate is not divided.** `ownership`, `lifetime` and `callback` serve all other modules, and their `pub(crate)` constructors are the unsafe ones. Three crates would make them public.
5. **No generator for the safe wrappers.** Who owns, what is kept and what finishes twice is what a generator cannot know; it would have wrapped `AddItemPath`.

### 6. M3.H

**First**, each a commit of its own:

1. *`kde-bindings` made fast enough to run.* In the workspace `Cargo.toml`, `opt-level = 3` under `[profile.dev.package.X]` for `regex`, `regex-automata`, `regex-syntax`, `aho-corasick` and `memchr`, with the reason.
   With 76 units this took the check from 8 min 23 s to 1 min 21 s (below).
2. Items 2, 3 and 5.1.
3. Item 5.2, with `For tests:` where it is due. `KdeActionMethods::set_checkable` is called by nothing and goes, unless M3.H uses it.

**Then the settings dialog**, through generated units. The *for* brief's `settings.rs` is the shape:

| In the toolkit (`settings.rs`) | |
|---|---|
| `new_config_skeleton`, `KdeConfigSkeletonMethods::{add_item, load, value}` | the skeleton is the window's child. The variables its items refer to are ours, one heap allocation each, freed on `destroyed` |
| `new_check_box`, `new_combo_box`, `new_spin_box`, `new_line_edit`, `new_folder_requester` | one noun each |
| `lay_out_as_form`, `KdeFormMethods::add_setting` | names the control `kcfg_<setting id>`, by which `KConfigDialogManager` finds it |
| `new_config_dialog`, `KdeConfigDialogMethods::add_page` | `settingsChanged` is the one callback |

- The realiser walks the plan's pages and rows and calls these.
- **Text and folders** are items made by `AddItemProperty` over a `QVariant` that Rust owns.
- **A choice is a `KCoreConfigSkeleton::ItemEnum`** whose choices are named by the wire ids of the `ChoiceDeclaration`s. The file then holds the name. A position would change its meaning when choices are reordered.
- `KFile::Mode` comes from an `enums` row (`0004` D2.5), and casts from rows in `upcasts.rs` (D3.2).
- `tests/hazards_of_safe_code.rs` gets two cases: the window goes while the dialog is open, and a second item of a name that is taken.

**Then `KFileWidget` with options**, whose rows are the same form. The figures of item 2 are reported after each of the two. Nothing in M3.H waits for a size.

## Why

**The number did its work, and it was the wrong number.** `0004` wrote it to bring about a comparison. It has brought about two, both built and run, and they agree. What remains is whether it should do so
again, in what unit, and when.

**Lines punish reasons.** 1,555 of the 5,660 lines are comments. A `SAFETY` comment cost as much as the block it justifies, and CLAUDE.md wants the reasons written down.

**The average over units points the wrong way.** Both briefs show it independently: every unit buys 60 lines, so the settings dialog *lowers* the average while it widens the binding.

**Crossings are the right measure, and still no limit.** The *against* brief is right that the cost is contracts read and vouched for. But the number of contracts follows the nouns that plans name, and `0001` D4
lets a plan name any. A stop every 150 would fire because KDE is used, on whichever class came last. That class may be an easy one, and building two versions of it, as was done here, would say nothing about the hard
one. The brief's own table shows about ten lines for each crossing, steady from 237 to 350: the crate is not turning into something else as it grows. What says that the generated route is failing is a fault, a missed budget, or a
class with no sound way in. Each names the class to compare. A stop whose verdict is foreseeable is a formality, and a formality is what a raised limit is.

**So "what would ever reopen it?" has an answer that is not size**: the triggers of `0004`, two of which nobody was checking. Units are now enforced, and faults have a list with a count.

**The comparison found a fault, which is worth more than its verdict.** `SettingType` has `Directory` and `Text`, so the first author of this dialog would have reached for `AddItemPath`. No line limit, average or
crossing count would have objected. The declaration gives it away, so a check can.

**Shaped or generated, for settings.** The C++ version is shorter to write (about 120 to 130 lines against some 190 of Rust), and has no `addItemPath` trap. But it is a `switch` over kinds of setting: a plan interpreter in C++, which `0004` declined. It
breaks D4 (a), (b) and (c), has no measurement to admit it, and would leave 36 of the supplement's 300 lines. An explanation under a setting would be a field in a C struct, a branch in C++ and a mirror in Rust, against one row in Rust.

**Peers.** The other three platforms' wrappers are upstream's and nobody counts them. A limit on KDE's alone would be a limit on how good its plan may be.

## What was checked

By me on 2026-12-26, Qt 6.12.1 and KF 6.33.0. Scratch: `/tmp/claude-0/s/696068242576/scratchpad/litigation/judge26/`.

- **The kept reference: true, and seen.** kconfig v6.33.0 `src/core/kcoreconfigskeleton.h:417` is `T &mReference;`
  (<https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kcoreconfigskeleton.h>). `libkcoreconfigskeleton.cpp:635–639` passes `reference_QString`, a local. I ran the *against* brief's program again: AddressSanitizer reports
  `stack-use-after-return` in `reference_QString`. Upstream's `main` is still the pinned commit, so there is no fix to move to.
- **The check has something to find and starts clean.** Over the vendored `.hpp`: 67 functions have such a parameter, and the toolkit names none. In the KConfig unit it finds `AddItem{String,Path,Password,StringList,IntList}` in every overload, the
  `Item…_New` behind them, and five harmless setters of `ItemEnum::Choice`. `Choice_SetName` is `self->name = name_QString`, a copy.
- **Counts.** 3,499 code, 1,555 comment and 606 blank lines, 5,660 in all; 68 units. Crossings by the definition above: 376, of which 349 are calls and 27 are destructors named in `class.rs`.
- **The *for* brief's comparison with GTK's crates** repeats exactly: 36,227, 21,396, 19,085 and 1,114 lines of code outside `auto/`.
- **Both dialogs.** I read both spikes and both C++ versions, and looked at the *for* side's picture and logs: a Breeze `KConfigDialog` with two pages, and a restart that loads what was written. I did not run either again.
- **`ItemEnum` stores the name**: `writeConfig` writes `valueForChoice(mChoices.at(mReference).name)`, `readConfig` compares names (`kcoreconfigskeleton.cpp:617–651`, v6.33.0).
- **Why `kde-bindings` is slow, and the remedy.** `kde-binding.md` trap 14 blames the `regex` crate in a debug build. The *against* side's tree with 76 units, both at once on a busy machine:

  | `xtask kde-bindings --check` | elapsed | CPU |
  |---|---|---|
  | debug, as now | 8 min 23 s | 7 min 26 s |
  | the five crates of item 6.1 at `opt-level = 3` | **1 min 21 s** | **54 s** |

- **Maintained bindings: none.** `cxx-kde-frameworks` at `b64f939` (2026-12-25) has `kcmutils`, `kconfigwidgets` (only `KStyleManager`), `kcoreaddons`, `kcrash`, `ki18n` and `kiconthemes`
  (<https://github.com/KDE/cxx-kde-frameworks>). CXX-Qt's README: "these projects do not provide Rust bindings for QWidgets APIs" (<https://github.com/KDAB/cxx-qt/blob/main/README.md>).

**Corrections to the briefs and the motion.**

- *Against*: 350 crossings leaves out the 27 destructors, which are contracts too (who deletes what). Its limit of 500 would have been that much nearer.
- *Against*: "Nothing reopens the question" but the units is not so. `0004` has other triggers for the binding (supplement, budgets, faults, the pin, build time, upstream bindings), which the proposition does not touch. It is true that nobody counted faults.
- *Against*'s dialog has page and row types in the toolkit. That is the plan's shape for a second time; item 5.3 excludes it.
- *For*: 19 functions named by no product code; its own script gives 20 today. Two of them (`raw`, `mismatch`) are used inside the toolkit. Its conclusion about `set_checkable` holds.
- *For* stores a choice by its position, as the brief admits. Item 6 does not.
- *For* suggests that 150 units may be too high because of the 7.5 minutes. That was the build profile, not the units.
- *Motion*: "nothing enforces it" was true of the 150 units as well.

## What the losing side got right

1. **Without a number, nothing stops slow growth**, and no single addition will ever look like the one too many. If this decision goes badly, it goes badly that way. The *against* brief's answer is ready: a stop each 150
   crossings, `comparisons.toml` with the cost of both routes, and `kde-check` failing until a row is added. The figures of item 2 are kept so that it could be introduced with a history.
2. **What is counted should be contracts**, and lines or units are poor stand-ins. Adopted as the figure.
3. **The check belongs on the wrapper's own row**, with the reason beside the unit. Adopted.
4. **Code that makes the binding safer names no new class**, so any ratio to units works against it.
5. **A shaped entry point is one contract where the generated route has 29.** That is a real advantage where a class is hard to use soundly, and it is why the fallback stays by class.

## Consequences for other areas

- **`0004`.** "Revisit if" as in item 1; D3 gains rule 8; amendments 30, 31, 34 and 35 on the 6,000 lines are history.
- **Roadmap.** M3.H also owns `xtask/src/kde/`, the profile entries and the `-sys` crate's key for the length of item 6's first three commits. The risk in the roadmap about the toolkit's limit is settled.
- **M3.I (gallery).** It has a settings page of its own, so the wrappers are used by two clients. A wrapper that only the gallery calls counts as called.
- **M4.D (D-Bus).** Signatures with `QStringList&` or `QVariantMap&` out-parameters fall under item 3. `0004` Deferred 3 decides about them as before.
- **M7.C.** The clear, permute, re-apply remedy for large selections counts against nothing.
- **Every KDE package.** A second route to the same end is preferred to an exception under `not_kept`.
- **Research.** `kde-binding.md` is owed item 4's section, the reason and remedy for trap 14, and the KConfig trap.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| Whether the generator can be got to pass a `QString&` on properly | an issue upstream, by the owner's leave; it is not ours to file unasked | item 3 |
| `SettingType::Number` is `i64`; `ItemInt` and `QSpinBox` hold 32 bits | the first setting whose bounds do not fit | the realiser refuses such a row with a message that names the setting; it does not cut the number short |
| Where the remaining 54 s of `kde-bindings` go | a profile, if it passes three minutes again | nothing |
| Whether 150 units is the right number | the clean `-sys` build at 100 units, against `0004`'s five minutes | 150 |

## Revisit if

- One fault of the ABI's conventions reaches `main` that item 3 could have caught and did not, or `0004`'s "more than two" is met: compare for the class, starting from what the losing side got right, 1.
- `not_kept` has more than ten rows. Then the parameter's type says too little, and the check should read the C++ headers for `&` instead.
- Lines of code for each crossing pass 15 (9 today) without a reason in `0004`'s amendments: the toolkit is doing something other than wrapping.
- A reviewer finds wrappers that nothing uses and that the search by name missed, for the third time: make the check resolve names properly.
- KDE or Qt ships maintained bindings for KXmlGui and QtWidgets (`0004` says the same).

## Amendments

Nothing above this heading was changed.

### 2026-12-26: in the roadmap

1. **Item 6, "First",** the three commits, is a package of its own, **M3.S**, so that it can be done while the plans of M3.H are not there yet. M3.H begins when it is done.

### 2026-12-26: by M3.S, which built items 2 to 5 and the "First" of item 6

Each fills a gap; none changes what was ruled.

2. **Item 2.** The figures and the checks are in `xtask/src/kde/toolkit.rs`, beside `check.rs`, which prints and reports them. Before this package: 378 crossings (376 when the judge counted; the keyboard focus of
   `53b8bc3` and one before it added two), 68 units, 3,506 lines of code, 1,560 of comments. After it: 376, 68, 3,494 and 1,593, and 283 `unsafe` blocks.
3. **Item 3, what else is wrong with a `not_kept` row:** an empty reason, and a function that its unit does not declare with such a parameter. "Names" is meant literally: an import under another name is one.
4. **Item 5.1.** The compiler enforces the attribute and cannot notice that it is gone, so `kde-check` looks for it at the three roots.
5. **Item 5.2, what is no call:** the name in `use` or `pub use`, without which no function that `lib.rs` passes on would ever be found, and code under `#[cfg(test)]`. A method's name counts only where it is written as a call or after `::`: a field or a variable of the
   same name had hidden three (`width`, `answer`, `setup_gui`). Of 21 found, `set_checkable` went, and so did `set_default_shortcut`,
   whose one caller was a test that does as well with `set_default_shortcuts`. The other 19 say `For tests:`.
6. **Item 6.1, measured again** with 68 units on 4 cores with little else to do: 4 min 0 s before, 26 s after; on the hosted runner 2 min 50 s and 4 min 3 s before, 32 s after. The workflow `kde bindings` now runs for a change of the root `Cargo.toml` too, since the speed is stated there.

### 2026-12-27: by M3.H, the list

7. **What the list came to:** from 68 units to 76, and from 376 functions to 422. The line that is typed in, the letters and the half transparency of what an empty view says, the event that tells a screen reader of it, how far a list is scrolled, the emblem, and a rectangle.
   Three functions went: a column is no longer hidden but taken out of the model. No `not_kept` row, and no line of the supplement.
8. **What the settings came to:** 88 units and 475 functions (`kde-check` has the last figures). Two entries more in the supplement, S7 and S8, 33 lines: `KSharedConfig::Ptr` and `QSharedPointer` are the kind of argument and result that the generator projects nowhere, so a `KConfigWatcher` and a skeleton that is in no file could not be had otherwise.
   Item 6's shape stands but for two points. A choice is kept by its position **in the form** alone, as `KConfigDialogManager` does for radio buttons; in the file it is the wire id, since the store writes that. So no `ItemEnum`, and none of its `not_kept` rows. And there are no combo box, spin box, line or folder yet: nothing plans one.
   `KPageDialog_ButtonBox` ends the process if it is asked of a `KConfigDialog`, for it looks for the generator's own subclass; a protected function is called by the name of the class that was made.
9. **What the facts and the end of a job came to:** 96 units and 514 functions, and one entry more in the supplement (S9, for a constructor that is not projected). The whole of M3.H went from 376 functions to that.

### 2026-12-27: by the second reading of M3

10. **Amendment 8 is confirmed, and changes what was ruled,** which it says only in passing: it replaces the sentence of item 6 "**A choice is a `KCoreConfigSkeleton::ItemEnum`** whose choices are named by the wire ids", because of 0045. Item 6 supposed that the skeleton writes the file, where a position "would change its meaning when choices are reordered".
    0045 then ruled that the storage writes it, by `KConfigGroup` (0004 amendment 41). The skeleton is in memory alone and the file has the wire id, so no position is ever stored and that harm cannot come about.
11. **Amendment 9, the figures** that item 2 asks for are in 0004 now (amendment 43), with the two that were missing: 4,627 lines of code and 386 `unsafe` blocks after M3.H.
