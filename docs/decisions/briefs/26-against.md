# Brief 26, against: count the contracts we vouch for, and make each step cost a comparison

**Position.** The proposition is right that 6,000 lines counts the wrong thing, but its replacements do not
measure what `0004` feared, and one of them loosens as the binding grows. I built the settings dialog both ways;
the generated ABI has a function in it that leaves KConfig writing into a dead stack frame, and all of the proposition's
checks pass over it. Count instead the distinct C++ functions that the toolkit calls (**350** today), let `kde-check` stop at
**500** until another such comparison is recorded, and add one check for that class of fault.

## What the proposition gets right

- Lines are the wrong unit. A `SAFETY` comment must not cost what code costs.
- `unsafe` stays out of `diogenes-realise-kde`. It has none; make it `#![forbid(unsafe_code)]`, which the
  compiler enforces, and not a search by `xtask`.
- Nothing is wrapped in advance. I keep that, with functions that only tests need allowed (below).
- The settings dialog comes first in M3.H, and the generated route stays. My comparison confirms both.

## What the number was for

`0004` granted two things to the losing side: "Unsafe FFI over a raw binding is ours to get right and nobody
upstream tests it", and that the toolkit is "the missing `qt_widgets` crate", whose "size is a 'Revisit if'
trigger". The cost is **C++ contracts that a person here has read and vouches for**: who owns the pointer, whether
the argument is copied or kept, which overload `_New24` is. Build time has its own trigger in `0004` (a clean
build over five minutes), so keeping 150 units "since they are what a build costs" duplicates that one and leaves
this cost with none.

## The comparison `0004` asks for, run and not only on paper

The same dialog, both ways: `KConfigDialog` over a skeleton made at run time; flag, choice, number, folder and
text; a callback with every value after OK. Qt 6.12.1, KF 6.33.0, dev shell, `offscreen`, in a copy of the workspace. In
both, a test unticked the box, set the folder and pressed OK. Both read `most=7` from the file, wrote
`destination=/opt` and `open-after=false`, and reported the same five values.

| | generated units, Rust | shaped entry point, C++ |
|---|---|---|
| hand-written | 254 lines, 193 of code, and some rows in tables | 132 counted lines of C++, and a safe Rust side that I did not write |
| against its limit | 254 of the some 340 lines left | supplement 132 → **264 of 300** |
| new generated units | 8 (68 → 76) | 0 |
| new C++ functions called from Rust | 29 (350 → 379) | 1 |
| rules broken | D3.2: casts that have no row in the table yet. D2.5: two `KFile::Mode` numbers I typed by hand. Rows and one more enum mend both | D4 (a): projects no one symbol. (b): branches on the kind of setting. (c): two string literals (`kcfg_`, `kcfg_property`). And D4 admits a shaped function only on a measurement over a budget; there is none |

**Verdict: generated.** The C++ is shorter, but it is a form interpreter, which is what `0004` declined, and it would use
up most of the supplement. The shim is no longer an alternative for the whole, nor for settings.

### What building it found, which reading would not

`KCoreConfigSkeleton::addItemPath(name, QString &reference, …)` keeps the reference: the item's member is
`T &mReference` ([kcoreconfigskeleton.h 417, v6.33.0](https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/core/kcoreconfigskeleton.h#L417)).
The pinned ABI passes it a local
([libkcoreconfigskeleton.cpp 635](https://github.com/rcalixte/libqt6c/blob/08f963ecdfe31729283c4bb1b340212706f5fac3/src/extras-kconfig/libkcoreconfigskeleton.cpp#L635)):

```cpp
KCoreConfigSkeleton__ItemPath* KCoreConfigSkeleton_AddItemPath(KCoreConfigSkeleton* self, const libqt_string name, libqt_string reference) {
    QString name_QString = QString::fromUtf8(name.data, name.len);
    QString reference_QString = QString::fromUtf8(reference.data, reference.len);
    return self->addItemPath(name_QString, reference_QString);   // reference_QString dies here
}
```

`AddItemString` and `AddItemPassword` do the same. Run under AddressSanitizer: add a path, `load()`, read the item:
`stack-use-after-return … 'reference_QString' (line 637) <== Memory access … is inside this variable`. `load()`
itself reported nothing, since KConfig's library was not instrumented: such a fault is quiet. My Rust version avoids it with `AddItemProperty`
over a `QVariant` that Rust owns.

## Where the proposition goes wrong

**1. KDE, M3.H: the folder that archives are extracted to.** `SettingType` has `Directory` and `Text`, so the first engineer to
write this dialog reaches for `AddItemPath`. It is called by the realiser: check passes. It adds units: the average
improves. The `unsafe` is in the toolkit: check passes. Units are 76 of 150: passes. The result is a write through a
dangling reference whenever the settings are loaded, and no rule in the motion looks in its direction. With mine, `kde-check` fails and
names the function and the parameter.

**2. KDE, any package: the average rewards width and punishes care.** 60 lines for each unit is a *ratio*, so every
unit buys 60 more lines. This dialog adds 8 units and 193 lines of code: the average **falls** from 51 to 49 and the
allowance rises by 480. At 150 units the rule permits 9,000 lines of code, some 14,500 as `0004` counts them: two
and a half times today's crate, with no question asked. Meanwhile code that makes the binding *safer* names no new class. While the crate
had 22 units it grew from 2,246 to 2,575 lines (`git log`), which this rule would count against it. M7.C's remedy for a sort of
an archive with 5 × 10⁵ selected rows (clear, permute, re-apply) will be such code too. The cheapest way to satisfy the rule is to
vendor another unit, which is the axis on which the motion itself says that the upstream risk grows.

**3. "Called by the realiser or the gallery" is not quite the right test.** The gallery is a stub that exits with
status 1 until M3.I. Of the 65 public functions that are not trait methods, five are named by neither; among them `process_events` and
`row_qt_sees`, without which the tests against real Qt could not be written. Tests must count as callers, with the reason in the function's
documentation.

**4. Nothing reopens the question.** The motion asks "If the number goes, what would ever reopen it?" and the
proposition answers: 150 units. M3.H's largest known piece brings us to 76.

## The alternative

### A. Count crossings

A *crossing* is a distinct function of the generated ABI or the supplement that the toolkit's code calls. Splitting or merging `unsafe`
blocks does not change it, comments and safe Rust are free, and calling one function twice is one contract. It is
also the unit in which a shim is measured (its exported functions), so the comparison is of like with like.

| toolkit at | units | code lines | crossings |
|---|---|---|---|
| M1.M's first with rows (`9515d06`) | 22 | 1,327 | 92 |
| before M2.N (`3fc5485`) | 48 | 2,516 | 237 |
| after M2.N (`0261d2a`) | 57 | 2,958 | 285 |
| after M2.M (`8c15b85`) | 68 | 3,476 | 347 |
| today | 68 | 3,499 | **350** |

About ten lines of code for each, steady since 237. That is what a wrapper should look like, and it answers "does it
become a toolkit of its own" better than an average over units.

### B. A step is paid for with a comparison

```rust
// xtask/src/kde/check.rs
/// How many C++ functions the toolkit may call beyond the last comparison before another is due.
/// Two and a half packages like M2.M, which took 62.
const CROSSINGS_BETWEEN_COMPARISONS: usize = 150;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct KdeRouteComparison {
    crossings_then: usize,
    class: String,        // the C++ class whose need led to it
    generated: RouteCost, // code lines, crossings, units
    shaped: RouteCost,
    rules_broken: Vec<String>,
    verdict: KdeRoute,    // Generated | Shaped
    record: String,       // the decision or amendment that holds it
}
```

```toml
# crates/diogenes-kde-toolkit/comparisons.toml
[[comparison]]
crossings_then = 350
class          = "KConfigDialog"
generated      = { code_lines = 193, crossings = 29, units = 8 }
shaped         = { code_lines = 132, crossings = 1,  units = 0 }
rules_broken   = ["shaped: 0004 D4 (a), (b), (c), and no measurement"]
verdict        = "Generated"
record         = "this ruling"
```

At 500, `kde-check` fails: *"the toolkit calls 501 C++ functions, 151 more than when the generated route was last compared
with a hand-written one (KConfigDialog, at 350). Compare them for the class that brought it here, and record it in
comparisons.toml."* It is not a ceiling. It is a stop whose price is stated, and it cannot be raised by editing a
number without writing down a comparison.

**Is that a limit raised when reached?** In part: 6,000 lines is some 370 crossings at today's proportions, and 500 is more. But what
`0004` attached to the number was a comparison, that is now made, and the next one is dated. The proposition drops the
obligation; this renews it. The 150 is a judgement, chosen to fire after M3.H and before the binding has doubled.

### C. Refuse what may be kept

In the generated headers a `const QString&` crosses as `const libqt_string`; a `QString&` crosses as a `libqt_string` without
`const`, and so do some views and values. The compiled header therefore tells which functions are *suspect*. Of the vendored units' functions, 67 are, and
**the toolkit calls none of them**, so the check can be strict from its first day:

```toml
# wrappers.toml, on the unit that owns the function
not_kept = { KCoreConfigSkeleton__ItemEnum__Choice_SetName = "sets a field: copied" }
```

`kde-check` fails when the toolkit calls a function with a `libqt_string`, `libqt_list` or `libqt_map` parameter that is not `const` and has
no such row. Of the dialog's 29 new crossings it flags one, the harmless one above; it flags all of
`AddItemString`, `AddItemPath` and `AddItemPassword`. It does not see a kept `bool*` (`AddItemBool`), which at least shows in the
signature that the caller owns the storage. That stays with review and the `SAFETY` comment.

### D. The rest

- **No division of the crate.** `lifetime`, `ownership` and `callback` are what every other module stands on; three crates would make
  their `pub(crate)` constructors public, which are exactly the unsafe ones.
- **M3.H may start now**: the dialog through the generated units, text and folders over `QVariant`, casts by rows added to
  `upcasts.rs`. It reports its crossings when done.
- The 150 units stay as `0004` has them, for the upstream risk.

## Answers to the ruling's questions

1. It protects the honesty of having chosen this over a shim, through the contracts nobody upstream tests.
2. There is a number: 350 crossings now, 500 at the next stop. `kde-check` counts it.
3. Passing it brings a comparison for one class, recorded, before the change lands.
4. Not divided.
5. The shim is no alternative for the settings form. Shaped entries remain what D4 makes them: single functions, on a measurement.
6. The dialog first, with check C in place before it.

**Nothing upstream has changed this.** `cxx-kde-frameworks` at `b64f939` (2026-12-25) has modules for KCMUtils, KCoreAddons, KCrash, KI18n,
KIconThemes and, of KConfigWidgets, `KStyleManager`; none for KXmlGui or KConfig
(<https://github.com/KDE/cxx-kde-frameworks>). The peers' figures say the same: the toolkit does what GTK's bindings do upstream, and that
is the price of the missing one. It should be counted in the coin it is paid in.

## Limits of this evidence

- My dialog is throwaway: one page, no group headings, no managed (locked-down) settings, not looked at in a real session.
- `kde-bindings --write` with the 76 units took 7½ minutes in a debug build on a shared machine; `kde-binding.md` has one to
  two with 47. Units do cost something, and this is where.
- Crossings are counted by a text search for `sys::name(…)`. `kde-check` should take the names from the checked-in declarations.
- To repeat: `/tmp/claude-0/s/696068242576/scratchpad/litigation/m26a/`: `dangle/` (the sanitizer run, `b.sh`),
  `ws/crates/diogenes-kde-toolkit/src/settings_dialog.rs` and `tests/settings.rs`, the end of `ws/crates/diogenes-kde-qt6c-sys/supplement/dio_kde_supplement.cpp`,
  and `cross.py`.
