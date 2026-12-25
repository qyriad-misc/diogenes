# Windows spikes for decision 0005

Throwaway experiments, not product code. Decision 0005
(`docs/decisions/0005-windows-frontend.md`, D11) rules that six questions are
answered on real Windows before the Windows frontend is built. This workspace
asks them; `docs/research/windows-spikes.md` records the answers (all six
have run; the primary route stands).

It is a separate Cargo workspace (its own `[workspace]`), so it never joins
the product workspace.

## The questions

| Spike | Binary | The question |
|---|---|---|
| W0 hello | `w0-hello`, `w0-hello-subdir` | Does a Rust Win32 frame get WinUI content on screen and into the UI Automation tree through `DesktopWindowXamlSource`, with no `Application::Start`, the runtime self-contained? In an MSVC build and in a gnullvm build cross-compiled on Linux? With the runtime beside the exe and in a `winappsdk\` subdirectory? |
| W1 seam | `w1-seam` | Across the boundary between Win32 and island: Tab both ways, an accelerator fired from each band, Alt and KeyTips with focus in the list, a live light/dark switch, a DPI change, Mica continuity. |
| W2 list | `w2-list` | The comctl32 v6 virtual list-view at 10⁶ rows: scrolling, select-all time, re-applying 5 × 10⁵ fragmented selection ranges, what UI Automation reports, how the undocumented dark theme looks. |
| W3 drag | `w3-drag` | `LVN_BEGINDRAG` → `SHDoDragDrop` with virtual file contents: are contents asked for only on drop, and does the source's UI stay live while a slow producer feeds them? |
| W4 prompt | `w4-prompt` | A prompt as an owned frame whose client area is one island: modality, focus on open, Enter and Esc, typing in a `PasswordBox`. |
| W5 identity | `w5-identity`, `shellext/` | An identity package registered with a self-signed certificate: is identity reported, is its verb in File Explorer's Windows 11 context menu, and is a run with the `<msix>` manifest element but no registered package unaffected? |

## Layout

| Path | What |
|---|---|
| `tools/` | `stage-winappsdk` (NuGet → `.winmd`, reg-free WinRT manifest section, staged runtime) and `gen-bindings` (windows-bindgen). Both run on any host. |
| `winui-sys/` | Generated bindings (`src/bindings.rs`) and the filter that selects them (`winui.filter`). Nothing hand-written. |
| `manifest/` | The generated `activatableClass` manifest section and the list of runtime files to stage. |
| `spike/` | Shared scaffolding (`src/*.rs`) and one binary per spike (`src/bin/`). `build.rs` composes and embeds each binary's manifest. |
| `driver/` | `spike-driver`: launches a spike on a desktop, injects input, screenshots, dumps the UI Automation tree. One scenario per spike in `src/scenarios/`. |
| `shellext/` | W5's File Explorer command: an `IExplorerCommand` COM server as a `cdylib`. |
| `identity/` | W5's identity package manifest and the scripts that pack, sign, register and remove it. |

## Running

Nothing here can be launched in the Linux sandbox except under Wine, and a
Wine result is never evidence about Windows. The real runs happen on a hosted
runner, through `.github/workflows/spike-windows.yml`:

```sh
gh api -X POST repos/qyriad-misc/diogenes/actions/workflows/spike-windows.yml/dispatches \
  -f ref=main -f 'inputs[spike]=w0'          # or 'all', or 'w1 w2'
gh api 'repos/qyriad-misc/diogenes/actions/runs?per_page=5'
gh api repos/qyriad-misc/diogenes/actions/runs/<run>/artifacts
gh api repos/qyriad-misc/diogenes/actions/artifacts/<id>/zip > out.zip
```

On a Windows machine, from this directory:

```powershell
cargo build --release -p spike -p spike-shellext -p spike-driver -p spike-tools
cargo run --release -p spike-tools --bin stage-winappsdk -- --runtime-out .winappsdk/runtime-x64
target/release/spike-driver.exe w0 --msvc target/release --runtime .winappsdk/runtime-x64 --out out/w0
```

The driver takes over the keyboard and mouse while it runs. W1 changes the
system's app theme and display scale and puts them back; W3 drops two files
on the desktop and deletes them; W5 needs an elevated session (it trusts a
throwaway certificate machine-wide, registers a package, and removes both).

Each spike binary also runs by hand; its flags are in the module comment of
the matching file under `spike/src/` (`hello.rs`, `seam.rs`, `listbench.rs`,
`drag.rs`, `prompt.rs`).

## Type-checking and cross-building from Linux

```sh
rustup target add x86_64-pc-windows-msvc x86_64-pc-windows-gnullvm
cargo check --target x86_64-pc-windows-msvc          # needs no linker and no SDK
# with llvm-mingw's bin directory on PATH:
RUSTFLAGS='-C target-feature=+crt-static' cargo build --release -p spike --target x86_64-pc-windows-gnullvm
```

## Regenerating the bindings and the manifest section

```sh
cargo run -p spike-tools --bin stage-winappsdk -- --manifest-fragment manifest/winappsdk-2.6.4-activation.xml
cargo run -p spike-tools --bin gen-bindings
```

The first command downloads three NuGet packages (95 MB, pinned by SHA-256 in
`tools/src/bin/stage-winappsdk.rs`) into `.winappsdk/` and extracts their
`.winmd` files; the second runs `windows-bindgen` 0.104 over them with
`winui-sys/winui.filter`. Both outputs are committed.
