# Brief 09, against: targets are data, and the build is a plan

The proposition makes the *host* the unit of truth: Nix is "the reference environment and the cross-compilation matrix", `build.rs` does "toolchain/library discovery", and the tiers are a paragraph of prose.
For this project that is the wrong axis: what has to be pinned, reviewed and promised is the *target*, meaning the vendor SDK each frontend is compiled against and the deliverable that platform's users actually receive, and neither of those is a Nix output.
I champion **targets as data, the build as a plan**: keep Cargo and `cargo xtask`, describe every target in a checked-in file that names a digest-pinned vendor SDK, resolve each (host, target) pair by a pure function into a checked-in build plan with a reason on every step, and keep Nix for what it is uniquely good at here, the Linux development and headless-verification shell.

As of 2026-12-24. "Ran" means I ran it today in the Linux sandbox; commands are in §7.

## 1. What the proposition gets right

- **Cargo workspace plus `cargo xtask` in Rust.** Rulings 0001, 0004, 0005 and 0006 already name `cargo xtask` commands, and 0001 says "the commands are not" provisional. Meson or CMake on top would reargue them (0004 D2.2: "no CMake unless the discovery probe of D6 needs it"). I do not champion either.
- **C++ and Swift compiled from `build.rs`** of the crate that needs them. 0004 D2.7 and 0006 D6.2 rule it. I keep it and change only where the build script gets its facts.
- **Separate KDE and GNOME binaries.** One Linux binary would either map GTK and Qt into one process or `dlopen` a frontend, and buys a user nothing.
- **Not Nix-only.** Nix on Windows means "Install a Linux distribution with WSL2" (<https://nix.dev/install-nix.html>).
- **Tiering honestly** is the right instinct. My complaint is that prose cannot be honest for long.

## 2. Where it is wrong for this project

### 2.1 A reference *environment* is not a reference *target*

- **A Nix build is not something a KDE or GNOME user can run.** Ran: the smoke binary built in the dev shell requests the interpreter `/nix/store/…-glibc-2.44-79/lib/ld-linux-x86-64.so.2`, and its `RUNPATH` is store paths. It starts only where those store paths exist, which is no Fedora, Ubuntu or Flatpak install a user has. A matrix built in Nix yields artefacts for Nix.
- **The shell has already set the product's floor by accident.** 0004 D6: "Supported floor … Qt 6.12, KF 6.33". Those are the versions nixos-unstable had (0004 "What was checked": "Qt 6.12.1, KF 6.33.0 … from the Nix store"). Ark on Flathub is built on `org.kde.Platform//6.11` (<https://flathub.org/api/v2/summary/org.kde.ark>). Flathub lists 518 apps on the 6.11 KDE runtime and none on 6.12 (<https://flathub.org/api/v2/runtimes>). That runtime is Qt 6.11 with KIO and KXmlGui at `v6.33.0` (<https://invent.kde.org/packaging/flatpak-kde-runtime/-/raw/qt6.11/org.kde.Sdk.json.in>). So the reference environment excludes the runtime KDE's own archive manager ships on, and nobody decided that.
- **Qt's guard against exactly this is missing from our link.** Qt's header: "if an older QtCore is found when launching an application, the application will fail to launch" (<https://codebrowser.dev/qt6/qtbase/src/corelib/global/qversiontagging.h.html>). Ran: in `tools/smoke/kde`, the CMake-linked executable needs `qt_version_tag` at version `Qt_6.12`; the Rust-linked binary made from the same static library needs only `Qt_6`. I did not find out why (probably section garbage collection). The consequence: a Rust-linked KDE frontend built against a newer Qt than the user has is not refused at launch.
- **Nix cannot be the matrix anyway.** It does not run on Windows hosts. nixpkgs' manual says of Darwin, "Cross-compilation from Linux is not currently supported" (`macos.md` §7.2). This repository's `flake.nix` says "macOS and Windows have their own toolchains and do not go through Nix", and `rust-toolchain.toml` pins rustup. The pins for most of the matrix would live outside Nix whatever this motion says. That is two sources of truth.
- **Host discovery has already failed once.** 0004 Deferred 7: "CMake discovery on a Nix-assembled prefix failed for both advocates and was not diagnosed." The smoke test's `build.rs` needs CMake's file API as a link oracle because "KF6 ships CMake package files and no pkg-config files".

### 2.2 "`xtask` does everything Cargo does not" is a build system with no model

- The rulings already require a dozen subcommands: `plan`, `package`, `bundle`, `kde-vendor`, `kde-bindings`, `kde-check`, `stage kde`, `stage-winappsdk`, `windows-identity`, `verify-windows`, `verify gnome`, `check-platform-sources`.
- Rulings keep reinventing "this artefact depends on where it was built": 0006 D6.4 (`ShortcutsSupport::NotBuilt`, `--require shortcuts`), 0004 D6 (`KdeSdkProbe`). More are queued: `Assets.car` (`actool`, Xcode only, `macos.md` §2.5), `resources.pri` (`windows.md` §6.4), compiled GSettings schemas and `.tlb` (0001 D6.2). In an imperative `xtask` each becomes another flag, found when the step runs, which is after the compile.
- **Prose tiers drift, and one sentence in they have.** The proposition promises Windows from Linux via "xwin". 0005 D8.4 rules `*-pc-windows-gnullvm`, which needs llvm-mingw and "no Microsoft SDK download" (`windows.md` §6.1); `cargo-xwin` is only W0's fallback.
- **Nobody doing the work can check the tiers.** 0005: "Nothing here was run on Windows". 0006: "Nothing here was run on a Mac".
- **It is the treatment 0001 rejected for the UI.** 0001 ruled that rules run ahead of time into checked-in plans with a `Because`, and that executors "hold no rules". The build has the same structure (declarations × platform → what happens here, and why). The proposition puts the rules inside the executor.

### 2.3 The Linux deliverables are missing

"Install trees" is not how a GNOME-assed app arrives. GNOME's criteria: "Uses the GNOME runtime on Flathub", on x86_64 and aarch64 for Circle (`gnome.md` §1.1). Flathub: "There is no network access during the build process." (<https://docs.flathub.org/docs/for-app-authors/requirements>). The KDE runtime "adds Qt and KDE Frameworks" (<https://docs.flatpak.org/en/latest/available-runtimes.html>). These SDKs are the "SDK sysroots pinned" the proposition asks for, pinned by the platform vendor.

## 3. The alternative

The base is the proposition's. Three things change. Names no ruling has fixed are proposals.

1. **Every target is a checked-in description** naming a digest-pinned vendor SDK and the deliverables built from it. This is Meson's good idea, the "cross build definition file" (<https://mesonbuild.com/Cross-compilation.html>), without Meson.
2. **`resolve_build(host, target)` is a pure function** from declared steps to a build plan. All (host × target) plans are checked in and verified in the Linux sandbox, for hosts nobody here has. The tier table is generated from them.
3. **Build scripts read; they do not discover on the release path.** `xtask` passes one resolved description. Bare `cargo build` still runs 0004 D6's probes as ruled, and the result is stamped as a host build.

```
Cargo.toml              [workspace]; default-members = crates that need no platform SDK
rust-toolchain.toml     (exists) the one toolchain pin for every host
targets/                checked in, one per (platform, SDK, arch)
  macos-arm64.toml        Apple Command Line Tools SDK, digest
  windows-x64.toml        llvm-mingw release + Windows App SDK 2.6.4 nupkg, digests (0005 D8)
  kde-flatpak-x64.toml    org.kde.Sdk//6.11 at an OSTree commit -> flatpak, install tree
  kde-nix-x64.toml        Nix closure at flake.lock -> package.nix; the dev-shell target
  gnome-flatpak-x64.toml  org.gnome.Sdk//51 at an OSTree commit
  gnome-nix-x64.toml      (and aarch64 twins)
plans/                  (0001) archiver-plans
plans/build/            generated, checked in: <host>-to-<target>.plan, MATRIX.md
lib/                    app-independent: the experiment's artefact. May not depend on app/.
  diogenes-ui-model  diogenes-ui-hints  diogenes-plan  diogenes-store (0003)
  diogenes-idiom-{macos,windows,kde,gnome}  diogenes-realise-{macos,windows,kde,gnome}
  diogenes-kde-qt6c-sys  diogenes-kde-toolkit  diogenes-kde-gallery      (0004)
  diogenes-winui-sys  diogenes-automation-com                            (0005)
  diogenes-job-proto  diogenes-job-engine  diogenes-job-host  diogenes-job   (0008)
  diogenes-archive-model  diogenes-archive  diogenes-archive-<backend>   (0007)
  diogenes-build-model    target descriptions, step table, resolve_build; pure (0001 D1.4)
app/                    the archive manager: the vector
  archiver-definition  archiver-idiom  archiver-core (state, update, effects)
  archiver-{macos,windows,kde,gnome}      composition-root binaries
  diogenes-shellext-windows               (0005)
xtask/                  executes build plans; holds no rule about hosts
nix/                    dev shell; writes the resolved description for *-nix targets (0004 D6.1)
tools/                  Linux session tooling; headless-run stays a shell script
```

```rust
// lib/diogenes-build-model: read by xtask and by build scripts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildTargetDescription {
    pub name: BuildTargetName,
    pub platform: Platform,                            // 0001 D1.3: a value, never a cfg
    pub rust_triple: String,
    pub sdk: BuildSdkPin,
    /// What the SDK's *runtime* half contains: what a user's machine will have.
    pub runtime_provides: Vec<BuildRuntimeFacility>,
    pub deliverables: Vec<BuildDeliverableKind>,       // Flatpak, InstallTree, AppBundle, …
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildSdkPin {
    /// A vendor-published tree, fetched once and verified. Usable from any host.
    Fetched { source: BuildSdkSource, digest: BuildSdkDigest },
    /// Store paths written out by nix/. Exists only where Nix runs.
    NixClosure { flake_lock: BuildSdkDigest },
    /// What 0004 D6's probes found on this machine. Development only: compiled into
    /// the binary, shown in About, refused by `xtask package` without
    /// `--allow-host-sdk <reason>`.
    Host { found_by: String, versions: Vec<BuildSdkVersionFound> },
}

#[derive(Debug, Clone, Copy)]
pub struct BuildStepDeclaration {                      // rows of a `static`, as ARCHIVER is
    pub id: BuildStepId,                               // closed enum, matched exhaustively
    pub applies_to: BuildStepScope,                    // platforms × deliverable kinds
    pub host: BuildHostRequirement,
    pub needs_network: bool,
    pub when_host_cannot: BuildStepAbsence,
}
#[derive(Debug, Clone, Copy)]
pub enum BuildHostRequirement {
    AnyHost,
    Only { hosts: BuildHostSet, because: &'static str, cites: &'static str },
}
#[derive(Debug, Clone, Copy)]
pub enum BuildStepAbsence {
    Fatal { remedy: &'static str },
    Degrades { capability: BuildCapability },          // 0006 D6.4, stated once
}

/// No environment, no file system, no clock: the same answer on every machine.
pub fn resolve_build(host: BuildHostOs, target: &BuildTargetDescription,
                     require: &[BuildCapability]) -> BuildPlanResolution;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildStepDisposition {
    Runs,
    Skipped { loses: BuildCapability, because: &'static str },
    Blocked { because: &'static str, remedy: &'static str },
}
/// Whether anybody has watched this (host, target) pair produce its deliverable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildPairEvidence { Ran { job: String, date: String }, Claimed { cites: String } }
```

| Command | Does |
|---|---|
| `cargo xtask build-plan --check` / `--write` | resolves every pair, compares with `plans/build/`, regenerates `MATRIX.md`. Also cross-checks 0007's declared platform candidates against `runtime_provides` plus bundled modules. |
| `cargo xtask build-plan --explain <target> --from <host> [--require …]` | each step, its disposition and its `because`, before anything compiles |
| `cargo xtask sdk fetch <target>` | the only steps with `needs_network`; verifies digests |
| `cargo xtask build <target>` / `package <target>` | executes the plan; sets `DIOGENES_BUILD_TARGET=<resolved description>` |

Build-script contract: if `DIOGENES_BUILD_TARGET` is set, include and library directories come from it and from nothing else. That is 0004 D6's `Manifest` probe, extended to Swift and resources. 0004's probe order is untouched.

Ran, as a size check: a dependency-free resolver with twelve declared steps and seven targets is 165 lines. Its output (for `kde-tree-x64` off Linux, `Degraded` means only that headless verification cannot run there; the `explain` lines are wrapped):

```
target \ host        Linux      Macos      Windows
macos-arm64          Degraded   Complete   Degraded
windows-x64          Complete   Complete   Complete
kde-flatpak-x64      Complete   Blocked    Blocked
kde-tree-x64         Complete   Degraded   Degraded
kde-nix-x64          Complete   Blocked    Blocked
gnome-flatpak-x64    Complete   Blocked    Blocked
gnome-tree-x64       Complete   Blocked    Blocked

explain Windows -> gnome-tree-x64
  compile-gsettings-schema   Blocked { because: "glib-compile-schemas is a tool of the SDK
      and runs where the SDK runs", remedy: "decide whether gschemas.compiled is committed
      (0001 D6.2 leaves it to this motion)" }
```

"Complete" means no declared step excludes that host. It does not mean anyone ran it; that is `BuildPairEvidence`, and today every cell outside the Linux-to-Linux rows is `Claimed`.

## 4. Failure scenarios

**F1. KDE: opening `photos.7z` on the runtime Ark ships on.**
*Proposition:* it does not say where a Linux release is built. From the reference environment, it links Qt 6.12.1 and requests a `/nix/store` interpreter, so it does not start. From "that platform's normal toolchain", the floor is whatever that machine had, and Qt's launch guard is absent from our link (§2.1), so a too-old Qt fails at a call. `diogenes-job` links QtCore and KIO core for `kde-kio-archive` (0007, 0008); a mismatch there surfaces as `JobEnd::WorkerDied` during a listing.
*Alternative:* `targets/kde-flatpak-x64.toml` pins `org.kde.Sdk//6.11`. The wrappers of 0004 D2.7 are compiled against it in CI. A vendored unit that needs 6.12 API fails at compile time, naming the unit. Moving the floor is a reviewed one-line diff to a target file.

**F2. GNOME: "Extract Here" through the `gnome-autoar` delegate (0007).**
*Proposition:* `nix/devshell.nix` lists `gnome-autoar` in `gnomeLibs`, so headless verification in the reference environment exercises the delegate. `org.gnome.Platform//51` does not contain it: `gnome-build-meta` at `gnome-51` has `gnome-autoar.bst` under `elements/core-deps/`, not `elements/sdk/` (ran, GitLab API), and Flathub's Evolution builds with `-DENABLE_AUTOAR=OFF`. In the Flatpak a GNOME user installs, 0007 passes the delegate over on every archive. It records that correctly, but the path that was verified is not the path that ships. Separately, if any `xtask` packaging step fetches, the Flathub build fails, because it has no network.
*Alternative:* the target's `runtime_provides` has no `gnome-autoar-0`. `build-plan --check` reports a declared GNOME candidate that this deliverable can never load, and requires an answer in the target file: bundle it as a module, or `absent_by_decision` with a reason. A `needs_network` step inside a Flatpak plan is a plan-time error.

**F3. macOS, release job on a Linux runner: the "Compress" Shortcuts action and the icon.**
*Proposition:* Rust compiles, the bundle is assembled, then `xtask` reaches the metadata processor and degrades or fails. 0006 handles that one artefact. `Assets.car` is the same problem (`actool` is Xcode-only, `macos.md` §2.5) and waits for someone to remember a second flag.
*Alternative:* `build-plan --explain macos-arm64 --from linux --require shortcuts,liquid-glass-icon` prints two `Blocked` lines with remedies, in the sandbox, before compiling. The `linux-to-macos-arm64` row of `MATRIX.md` says `Degraded: Shortcuts, LiquidGlassIcon` until a ruling adds a cache (0006 Deferred 4).

## 5. The judge's five questions

| Question | Answer |
|---|---|
| Top-level tool | Cargo workspace. `cargo xtask` executes resolved build plans. Nothing above Cargo. |
| Non-Rust compilation | `build.rs` of the crate that needs it (0004 D2.7, 0006 D6.2), with facts from the target description. Discovery is for development builds and is stamped. No prebuilt KDE `.so` in v1: with the sysroot as data the wrappers need only a cross C++ compiler (0004 D2.2 removed the Qt host tools). 0004's stamp makes a cache additive later. |
| Crate layout | §3. `lib/` may not depend on `app/`. Each crate carries `[package.metadata.diogenes] role`. `xtask layout --check` enforces 0001 D7 from `cargo metadata`; `--report` prints lines per role, which measures VISION's "most of it shared". |
| Packaging | macOS: `.app`, signed inside-out (0008). Windows: the directory of 0005 D8 plus the identity package. KDE and GNOME: a Flatpak on the vendor runtime is the reference deliverable; an install tree (`--prefix`, `--destdir`) against the same SDK for distributions; `package.nix` as its own target. Flathub forbids AI-written manifests, so that file is the owner's (`gnome.md` §1.1). |
| Cross tiers | The generated `MATRIX.md` with its evidence column. Promise only cells that say `Ran`. |

## 6. Costs, and evidence against my side

- **This is a small build-system-shaped thing.** It is not an engine: Cargo and 0004's stamps keep incrementality. It is still a table to maintain.
- **A vendor SDK as a cross sysroot is unproven here.** `gnome.md` §5.2: from macOS or Windows "every practical route today goes through a Linux container or VM". My `Complete` cells for `kde-tree` off Linux assume clang and lld with `--sysroot`; I did not run that. Kill criterion: an aarch64 GTK hello, cross-linked on x86_64 Linux against a fetched aarch64 `org.gnome.Sdk`, launched on aarch64. If it fails those cells become `Blocked` and nothing else changes.
- **Fetching a Flatpak runtime needs an OSTree client.** Off Linux that means a tarball exported once by a Linux job and pinned by digest.
- **The pinned libqt6c may not compile against Qt 6.11.** `kde.md` §3.1 says it was regenerated for Qt 6.12 on 2026-10-02. Then the target is the 6.12 runtime once apps ship on it (the `qt6.12` branch exists upstream). The decision is at least written down.
- **GNOME's criteria recommend "Build system is Meson, Automake, or CMake".** Neither side meets that.
- **Two SDKs per Linux platform** means verifying in one and shipping the other, unless CI also runs headless verification against the Flatpak build. The proposition has the same gap and does not show it.
- The proposition's "nothing requires Nix" survives for development. For a release I require a pinned SDK, with a recorded override.

## 7. Evidence produced

Throwaway files are under `/tmp/claude-0/s/696068242576/scratchpad/litigation/m09against/`.

- `readelf -l tools/smoke/gnome/target/debug/diogenes-smoke-gnome | grep interpreter` and `readelf -d … | grep RUNPATH`: store paths.
- `readelf -V` on `tools/smoke/kde/target/cmake/bin/diogenes-smoke-kde-cpp`: `libQt6Core.so.6` needs `Qt_6.12` and `Qt_6`. On `tools/smoke/kde/target/debug/diogenes-smoke-kde`: `Qt_6` only. `nm` on the static library shows `U qt_version_tag`. This belongs in `docs/research/kde.md`; I was not permitted to write there.
- `curl https://flathub.org/api/v2/runtimes` and `…/summary/org.kde.ark`: figures in §2.1.
- GitLab API tree listings of `GNOME/gnome-build-meta` at `gnome-51` for `elements/sdk` and `elements/core-deps`; <https://raw.githubusercontent.com/flathub/org.gnome.Evolution/master/org.gnome.Evolution.json>.
- `buildplan/main.rs`: the resolver spike; `rustc main.rs && ./main` printed the table in §3.
