# Motion 26 — The KDE binding's size limit

(Raised by `0004` "Revisit if" and its amendments 30, 31 and 34. Due before
roadmap package M3.H, the KDE realiser's settings, detail pane, notices and
filter: amendment 31 wants it argued "before it, not after".)

## Question
*`diogenes-kde-toolkit` nears the size at which `0004` promised to think again.
What was the number to protect, has that been lost, and what holds the crate to
its purpose from here on?*

`0004`, "Revisit if": "`diogenes-kde-toolkit` passes 6,000 lines or `wrappers.toml`
passes 150 units: the "private Qt binding" cost has arrived; compare honestly with
a 2,500-line shim." So it is a trigger for a comparison, not a ceiling, and nothing
enforces it: `xtask kde-check` counts the supplement's lines and not these.

Counted on 2026-12-26, `crates/diogenes-kde-toolkit/src/*.rs`:

| | |
|---|---|
| all lines (`wc -l`), as the amendments count | **5,652** of 6,000 |
| of those, code | 3,493 |
| comments (957 are documentation; 293 say `SAFETY`) | 1,553 |
| blank | 606 |
| generated units | 68 of 150 |
| the supplement, hand-written C++ (amendment 32) | 132 of 300, counted **without** comments and blank lines |
| `unsafe` in `diogenes-realise-kde` | none, in 4,132 lines |

The two limits count different things. By the supplement's rule the toolkit
would be at 3,493. By the toolkit's, a `SAFETY` comment costs as much as code.

What M3.H adds is not known. The settings dialog that `0004` D1.5 names
(`KConfigDialog` over a `KConfigSkeleton` built at run time) and `KFileWidget`
are neither generated nor wrapped yet. The last large package, M2.M, took 11 units
and some 770 lines (amendments 31, 32). 348 are left. After it come M4.D's D-Bus
endpoint and what M5 does with drag and drop.

**What the limit was for.** The brief for a hand-written shim said that "writing the
missing `qt_widgets` crate for the subset we use" is real work; the ruling granted
it: "The toolkit crate is that crate. Its size is a "Revisit if" trigger". Against
it stood that brief's own estimate for the shim, 1,500 to 2,500 lines **of C++**,
made before tabs, job views, three job dialogs and message boxes were built.

Fixed and not to be reargued: KXmlGui and QtWidgets, not QtQuick (`0004` D1);
stock KDE facilities and not rebuilt ones (D1.5); the 300 lines of C++ and their
rules (D4); the realiser executes a plan that may name any noun of the platform's
(`0001` D4), so the binding is as wide as the plans are.

## Proposition (a strawman, written to be attacked)
**A total says how much KDE we use. Limit what would be wrong at any size.**

1. The 6,000 lines are withdrawn. The 150 units stay as the trigger for asking
   again, since they are what a build costs.
2. In their place, checked by `xtask kde-check`:
   - every public function of the toolkit is called by the realiser or the
     gallery, so that nothing is wrapped in advance;
   - no more than 60 lines of code for each generated unit, on average (51 now),
     so that the crate wraps and does not become a toolkit of its own;
   - `unsafe` stays out of `diogenes-realise-kde`.
3. The comparison that `0004` asks for is made once, now, on paper, by whoever
   argues against this motion, for the settings dialog: the same dialog through
   the generated units and as a shaped entry point, in lines and in rules broken.
4. M3.H begins with the settings dialog and reports its lines before the rest.

## What a ruling must decide
1. What the limit protects: review effort, unsafe code, build time, the temptation
   to write a toolkit, or the honesty of having chosen this over a shim.
2. Whether there is still a number; what is counted (code, comments, tests); and
   what enforces it.
3. What passing it brings about: a stop, a comparison, or a sentence in a record.
4. Whether the crate is divided (jobs, dialogs, views), and if so what that is for.
5. The comparison itself: is the shim still an alternative for anything, or for one
   class such as a settings form?
6. What M3.H may do, before it starts.

## Things the advocates should weigh
- A limit that is raised when it is reached has protected nothing. One that makes
  people delete comments does harm: CLAUDE.md wants the reasons written down.
- `0004` counts what the choice costs so that the other choice can win later. If the
  number goes, what would ever reopen it?
- The upstream risk (one maintainer, frequent breaking revisions) grows with units
  and not with lines.
- The peers: the GNOME realiser has 5,047 lines and KDE's 4,132 by the same count.
  With the toolkit KDE has 9,784. Is that the price of a missing binding, or is the
  toolkit doing work that GTK's bindings do upstream?
- Maintained bindings are another trigger of `0004`. As far as was looked: CXX-Qt
  says that it does "not provide Rust bindings for QWidgets APIs"
  (<https://github.com/KDAB/cxx-qt>), and `cxx-kde-frameworks` extends CXX-Qt
  (<https://github.com/KDE/cxx-kde-frameworks>). Which frameworks that one covers was
  not established. Look before arguing that nothing has changed.
- Could the wrappers be generated? `0004` generates the raw declarations and the
  callback signatures already. Lines that nobody writes are not what was feared.
