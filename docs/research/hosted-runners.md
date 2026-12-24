# Hosted runners as the macOS and Windows test rigs

As of 2026-12-24. Everything here is **verified by experiment**: the manual
workflow `.github/workflows/runner-probe.yml` was dispatched on this
repository (run 51657278933) and its logs and artifacts were read from the
Linux development sandbox.

## Why this matters

The development sandbox is Linux without hardware virtualisation, so macOS and
Windows builds cannot be launched there. Decisions 0005 and 0006 make hosted
runners the place where those frontends are run and looked at. This file
records what the runners actually are.

## What `macos-latest` is

| Fact | Value |
|---|---|
| Image | `macos-26-arm64`, version 20261215.0569.1 |
| OS | macOS 26.7.3 (25G342), arm64 |
| Xcode (selected) | 26.6 (17F113); 26.0 through 26.6 are installed side by side |
| SDK (`xcrun --show-sdk-version`) | 26.5 |
| Swift | 6.3.3, target `arm64-apple-macosx26.0` |
| Rust | 1.100.1 preinstalled |
| GUI session | yes: `launchctl managername` prints `Aqua` |
| Screen capture | `screencapture -x` works without any permission step; 1024×768 |

![macOS runner desktop](assets/hosted-runner-macos-26.png)

- `macos-latest` is macOS **26**, not 27. Anything that depends on macOS 27
  behaviour needs a different label; whether one exists was not checked.
- The job waited about five minutes in the queue before starting; the Windows
  job started within seconds. One observation, not a measurement.

## What `windows-latest` is

| Fact | Value |
|---|---|
| Image | `windows-2025-vs2026`, release 20261213.340 |
| OS | Windows Server 2025 Datacenter, 10.0.26100 |
| Rust | 1.100.1; targets `x86_64-pc-windows-msvc`, `i686-pc-windows-msvc`, `x86_64-pc-windows-gnu` |
| Windows App Runtime | only the inbox `Microsoft.WindowsAppRuntime.CBS` 1.6 and 1.8 packages are registered; no 2.x runtime |
| Interactive session | yes: `[Environment]::UserInteractive` is `True` |
| Screen capture | `Graphics.CopyFromScreen` works; 1024×768 |

![Windows runner desktop](assets/hosted-runner-windows-2025.png)

- It is Windows **Server** 2025, not Windows 11 client. Same 26100 code base
  and the same shell is visible in the screenshot, but client-only behaviour
  (and anything gated on client SKUs) is not covered by a pass here.
- The desktop shows a "Test Mode" watermark.
- No Windows App SDK 2.x runtime is installed, which is consistent with
  decision 0005's choice of a self-contained runtime: a build that relied on
  an installed framework package would not start here.

## Reading results from the sandbox

- `gh` reports its token as invalid, but REST calls for this repository work
  through the session's proxy. GraphQL does not, so `gh workflow run` and
  `gh run view` fail; use the REST routes.
- Dispatch: `gh api -X POST repos/<o>/<r>/actions/workflows/<file>/dispatches -f ref=main`
- Runs and jobs: `gh api 'repos/<o>/<r>/actions/runs?per_page=5'`, `.../runs/<id>/jobs`
- A job's log as text: `gh api repos/<o>/<r>/actions/jobs/<job-id>/logs`
- Artifacts: `.../runs/<id>/artifacts`, then `gh api .../actions/artifacts/<id>/zip > file.zip`

## Not checked

- Accessibility (AX / UI Automation) access from a test process, and
  Automation (Apple events to our own app) permission on macOS.
  `docs/research/macos.md` reports from documentation that Accessibility and
  screen capture are pre-granted and Automation is not; only screen capture
  is confirmed here.
- Whether a larger display size can be set.
- Minutes consumed. The repository is private, so runs are metered.
