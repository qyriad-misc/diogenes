# Decision 0023: What the tooling's review found unsaid: what `verify` holds, whose words are KDE's, which hosts gate `main`

## Status

Decided 2026-12-25; ruled by **a single judge without advocates**, who was also the reviewer of
M1.P and M1.E and applied the rulings. The items are gaps found by breaking the app on purpose and
seeing what the checks said (`docs/research/plan-against-accessibility.md`, "What it did not
notice"), not questions between two designs.

| Item | Outcome |
|---|---|
| 1. What a pass of `verify` stands for | ruled: the plan, the picture, what is printed, and three things done over the bus |
| 2. Where KDE's own words come from | ruled: a table, not the running app |
| 3. "Links no toolkit", of somebody else's crates | ruled: a list of names in `layout --check` |
| 4. Which hosts the bare suite gates on | ruled: Linux, Windows and macOS |
| 5. Three things the build model has and 0009 has not | ruled: accepted, two of them until M9.A |
| What a build host is | **referred to litigation** |

## Decision

### 1. What a pass of `verify` stands for

0001 Deferred 1 asks for the plan against the accessibility tree. That is not enough for "it was
run and looked at": the tree is made from widgets, not from pixels, and says nothing of what a
click does. `verify` holds, in each of its two runs:

1. **the plan against the tree and the exported actions**, as before; also that no action is disabled
   which the definition says is always possible;
2. **the tree against the picture**: the picture is of the window, with a title bar where the
   compositor draws one, and wherever the tree has words the picture has something. Not that it is
   right: that needs eyes, and `verify` prints for what;
3. **what the app prints**: any line that is not on the desktop's written list of known ones is a
   difference. A line gets on that list with the reason why it is no fault of the app's, never
   to make a run pass;
4. **what it does over the free D-Bus surface**: Open shows the planned file dialog, and Quit ends the
   process with status 0.

What a plan has and `verify` neither compares nor captures is named in its output, each time.

### 2. Where KDE's own words come from

The plan names KDE's standard actions and does not word them. `verify` has their words in a table
(`KDE_ACTION_WORDS`), as it has the menus' titles. Asking the running app compares it with itself.
The table fails when KDE changes a word; that comes with a change of `flake.lock`, whose author is
who should see it.

### 3. "Links no toolkit", of somebody else's crates

`layout --check` refuses a dependency on a known binding of a GUI toolkit from any crate but a
ui-toolkit crate and a product binary of one platform. A list of names is a floor: the closure
check (0009 D7.4) stays the proof, and has no worker to look at before M2.A.

### 4. Which hosts the bare suite gates on

0009 D4.6 calls it "the suite that runs on every host". It runs in `ci` on Linux and in
`other hosts` on Windows and macOS, with the whole-workspace clippy of D4.5, and a failure on any is
a failure of `main`. The second runs one commit at a time and then the newest:
runners with macOS are scarce. A job that never got one ("cancelled") is no failure and no pass.

### 5. Three things the build model has and 0009 has not

- `BuildRoute::NotYetResolved` and `BuildStepDisposition::NotYetResolved`, each naming a roadmap
  package. Accepted until M9.A writes the last row, which removes them: "nobody has worked it out"
  is neither "unsupported" nor "blocked", and saying either would be false.
- `BuildEvidenceRecord::deliverable` may be left out, for a run of the staged tree. Accepted for
  good. Such a record promises nothing of a package: a cell of the matrix, which is about a
  deliverable, stays "expected" (0009 D10).

## Referred to litigation

**What is a build host?** 0009 D6 has `resolve_build(host: BuildHostOs, …)`, and D10 has a row that
depends on the host's *processor* ("Linux x86_64 → Linux aarch64: Delegated"). The function cannot
give that row. `xtask stage` compares processors outside the model, so `explain --from` and the
matrix would claim that any Linux builds any Linux target natively. The question: is a host
`(system, processor)`, so that every requirement in the step table is about pairs; or is the
processor a property of the *route*, decided once before the table; or does the table stay as it
is and D10's row become a note of the matrix? It is to be answered before M9.A writes the rows of
macOS and Windows, which are written in terms of whatever a host is.

## Consequences for other areas

- **0001 Deferred 1**, **0009 D4.4, D4.6, D6, D6.4, D8**: amended.
- **Whoever adds an action KDE words** adds its words to `KDE_ACTION_WORDS`; a unit test asks for them.
- **M4.H** takes the portal's line out of KDE's list of known ones when it installs the `.desktop` file.
- **Owed by M9.B, not by M1.P:** 0009 D2 has `xtask` tell each build script its SDK
  (`DIOGENES_KDE_SDK` and its kin). Today the dev shell's environment does.

## Revisit if

- The list of known lines grows past what a person reads: then a line should be judged by its level
  (`-CRITICAL`, `qt.…warning`) and not by its words.
- GTK gives the items of a popover menu their names: the comparison by keys goes
  (`plan-against-accessibility.md`).
