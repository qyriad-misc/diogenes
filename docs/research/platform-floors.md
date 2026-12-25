# What a lower platform floor would cost

As of 2026-12-25. Written to answer two questions from the project owner. The
Windows part rests on Microsoft's documentation read that day and on decision
0005; nothing was run on an older Windows. The KDE part is mostly "not yet
known", with the experiment that would settle it.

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
