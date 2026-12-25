# What a lower platform floor would cost

As of 2026-12-25. Written to answer two questions from the project owner. The
Windows part rests on Microsoft's documentation read that day and on decision
0005; nothing was run on an older Windows. The KDE part is mostly "not yet
known", with the experiment that would settle it; it has since been run, and
"Result" at the end says what came of it.

## Windows: below Windows 11 22H2

Decision 0005 D8.3 sets the floor at Windows 11 22H2 (build 22621) for one
stated reason, `DWMWA_SYSTEMBACKDROP_TYPE`, and says "nothing else here
depends on the exact build."

What the documentation says:

- The Windows App SDK itself runs much further back: version 2 supports
  Windows 10 from 1809 (build 17763) through every Windows 11 release.
  ([supported releases](https://learn.microsoft.com/windows/apps/windows-app-sdk/support),
  [versioning overview](https://learn.microsoft.com/windows/apps/get-started/versioning-overview))
- `DWMWA_SYSTEMBACKDROP_TYPE`, the DWM attribute our Win32 frame uses for its
  backdrop, is "supported starting with Windows 11 Build 22621".
  ([DWMWINDOWATTRIBUTE](https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute))
- Mica "requires Windows 11 and falls back to a solid theme color on Windows
  10".
  ([developer FAQ](https://learn.microsoft.com/windows/apps/get-started/windows-developer-faq))

So, by feature:

| Running on | What is lost |
|---|---|
| Windows 11 21H2 (22000) | The documented backdrop attribute; the frame would show a solid colour unless another route to Mica is used. Nothing else known. |
| Windows 10 (1809 and later) | Mica (solid colour instead). The Windows 11 context menu does not exist there, so our verb appears in the ordinary context menu through the registry route 0005 already plans for the no-identity case. App Actions do not exist. The WinUI controls still draw in their current style, inside a Windows 10 window frame. |

What is not known, because nothing here was tried: whether the islands,
the self-contained runtime layout and the package identity of the spikes
behave on those versions as they did on build 26100.

The real cost is verification, not features. The only Windows this project
can run is the hosted runner (Server 2025, build 26100;
`docs/research/hosted-runners.md`) and the owner has no Windows machine in
regular use. A floor below what can be run is a claim nobody has checked,
and the vision makes Windows correctness a requirement. Windows 10 is also
out of general support for Home and Pro editions (the support table linked
above lists its remaining dates as LTSC only).

## KDE: Qt 6.11 as well as 6.12

Decision 0004's floor of Qt 6.12 / KF 6.33 is provisional and comes from what
the development shell happens to provide, not from a need. It matters because
the KDE runtime on Flathub is at Qt 6.11 with Frameworks 6.33, and no
application there is on 6.12 yet (0009, "What was checked").

How supporting both works: a binary built against Qt 6.12 demands the
`Qt_6.12` symbol version and will not start on 6.11 (0009's consolidation
notes; verified for our smoke binary). A binary built against 6.11 runs on
both. So "both" means building against 6.11, and the cost is exactly whatever
our code uses that is new in 6.12.

What that is, is **not known**: the vendored C interface was generated and
has only ever been compiled against Qt 6.12 headers (the binding's review
lists "older Qt/KF" as not run). The experiment is cheap, since Qt 6.11.3 is
already in the Nix store through the second nixpkgs pin: compile the vendored
subset and the toolkit crate against it and run the toolkit's tests. If it
compiles untouched, the floor can move to 6.11 at no cost. If a few units
fail, the cost is those wrappers, behind a version check or regenerated from
6.11 headers. Until that is run, the honest answer is "probably little;
unmeasured".

## Result: Qt 6.11 works untouched

As of 2026-12-25. Verified by experiment, at commit `c5d1250` and the
shell described below, in the Linux sandbox. **Verdict: the KDE floor can be
Qt 6.11.** No wrapper, binding or line of toolkit code had to change.

### What it was tried with

`nix develop .#kde-floor` is the dev shell with `qt6` and `kdePackages` taken
from the second, already locked, Nixpkgs (`nixos-26.05`): **Qt 6.11.3 and KDE
Frameworks 6.26.0**, with the dev shell's own GCC 16.2, CMake 4.5 and Rust.
33 MB had to be downloaded.

The Frameworks are **not** the 6.33 of the Flathub runtime but older, which is a
second variable; see the row on headers below.

### What was run

| Built against | Run on | What | Outcome |
|---|---|---|---|
| Qt 6.11.3, KF 6.26 | the same | `diogenes-kde-qt6c-sys` with `core`, then with `core,gui`: all units (47 at that commit) and the supplement compiled | no error |
| Qt 6.11.3, KF 6.26 | the same | `cargo test -p diogenes-kde-toolkit -p diogenes-realise-kde -p archiver-kde` | all pass |
| Qt 6.12.1, KF 6.33 (the ordinary dev shell) | the same | the same tests, for comparison | all pass |
| Qt 6.11.3 headers, KF 6.33 headers | not run | the `-sys` crate again, through a `DIOGENES_KDE_SDK` manifest that names both. `g++ -M` on the main window's unit showed headers of these two versions only | no error |
| Qt 6.11.3, KF 6.26 | the same | `kde-empty-window` and `kde-window-with-rows` under `tools/headless-run --desktop kde`, looked at | the usual windows |
| Qt 6.11.3, KF 6.26 | the same | the app: `cargo xtask stage kde`, then `diogenes` from the stage with a small ZIP under `tools/headless-run --desktop kde`, looked at | toolbar, hamburger menu and the archive's entries |
| Qt 6.11.3, KF 6.26 | the same | `cargo xtask verify kde`, on the later `0ecd719` | 22 pass, 0 differ, 0 not checked |
| Qt 6.11.3, KF 6.26 | Qt 6.12.1, KF 6.33 | the same `toolkit_against_qt` and `kde-window-with-rows` executables (built at `e063eda`), not rebuilt, with `LD_LIBRARY_PATH` naming the newer libraries | all pass; the usual window |

The row on headers is as near to Flathub's pair as this machine gets without building
the Frameworks: Nixpkgs' KF 6.33 libraries are built against Qt 6.12 and cannot
be loaded with 6.11, so nothing was linked with that pair. `org.kde.Sdk//6.11`
itself was not used.

One difference was seen in the pictures: a selected row is a plain rectangle where
the ordinary dev shell draws a rounded one. The same executable on the newer
libraries draws it rounded, so it is the older Breeze style's and not ours.

That the program under test ran on 6.11, and not only the session's KWin (which
is always on 6.11.3): `kde-empty-window` prints `qt_built: "6.11.3", qt_running:
"6.11.3", frameworks_built: "6.26.0", frameworks_running: "6.26.0"`, `ldd` names
the same store paths, and the accessibility dump has `toolkit=Qt 6.11.3` for the
program as well as for KWin.

**Symbol versions.** `readelf -V` on both examples and on `archiver-kde`: `Qt_6.11` and `Qt_6` from
libQt6Core, `Qt_6` from every other Qt library, nothing higher.

### One set of declarations serves both

`kde-bindings` never reads Qt's headers: its input is the vendored C headers,
under `-nostdinc`. So there is no second output to compare. Qt's classes are
opaque there, and the only structures with a layout are libqt6c's own
(`libqt_string`, `libqt_list`, `libqt_map`).

What could differ is the *value* of an enumerator, which upstream copied from
Qt 6.12. Checked by compiling the real headers with debug information and reading
the enums back with gdb: all 379 constants of the 24 enums in `bindings.rs` have
the same value in Qt 6.11.3 / KF 6.26 and in Qt 6.12.1 / KF 6.33.

### To repeat it

```sh
CARGO_TARGET_DIR=target/kde-floor nix develop .#kde-floor -c \
    cargo test -p diogenes-kde-toolkit -p diogenes-realise-kde
```

The separate target directory keeps the two Qts from rebuilding each other's
objects. `cargo xtask stage kde` and `cargo xtask verify kde` work in that shell
too, but still call what they stage `kde-nix-x86_64`, whose description says
Qt 6.12. On hosted runners the job "kde on its oldest Qt" of
`.github/workflows/linux-desktops.yml` runs the tests and `verify kde` there.

**A wrapper that fails there is one of two things.** The generator wraps whole
classes, so a unit fails as soon as its class has a method that is new. New in Qt
6.12: the floor is at stake. New in the Frameworks between 6.27 and 6.33: only
this shell is too old, the product's floor being 6.33.
