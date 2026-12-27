# Decision 0009: Build and layout — a Cargo workspace driven by `cargo xtask`; targets are checked-in data; tiers are generated and carry their evidence

## Status

Decided 2026-12-24; litigated (briefs: `briefs/09-for.md`, `briefs/09-against.md`).

Outcome: **synthesis.** Both briefs keep the proposition's base (Cargo workspace, `cargo xtask`
in Rust, C++ and Swift from `build.rs`, two Linux binaries, not Nix-only) and neither champions
Meson, CMake/ECM, Nix-only or a single Linux binary; rulings 0001, 0004, 0005 and 0006 had
already fixed most of that. What was contested is the model around it. The *for* side wins the
mechanics (the `build.rs`/`xtask` line, the staged tree, one Cargo invocation per product binary,
the linked-closure check, the layout and names). The *against* side wins the model (a target is a
checked-in description that names what it is compiled against; host capability is a declared
table resolved by a pure function; a tier is not promised until someone has watched it run) and
the point that the Linux deliverables were missing.

This record fixes the names 0001–0008 left "provisional on motion 09". Where it respells a path
an earlier record used, that is listed under "Consequences".

## Decision

### D1. What drives the build

1. **A Cargo workspace is the build's graph; `cargo xtask` (Rust, no shell) is the only
   orchestrator.** Nothing sits above Cargo: no Meson, no CMake/ECM as a top level, no
   Corrosion. CMake may run only where 0004 D6's `CMakePackage` probe runs it.
2. **Nothing requires Nix.** On every host, `cargo xtask …` with rustup and that platform's
   toolchain is the build. Nix supplies inputs (D11); it is not a second build.
3. **One product per platform; KDE and GNOME are separate binaries with separate closures.**
   No run-time-selected Linux binary.
4. **No shell in the build, stage or package path** (it must run on a Windows host).
   `tools/headless-run` (bash; Linux session plumbing) stays and is called by `xtask verify`.

### D2. The line between a build script and `xtask`

A **build script** produces only what the linker needs for its own crate, into `OUT_DIR`, from
the working tree plus an SDK it is *told about or probes for*. It never writes the source tree,
never fetches, never reads another crate's `OUT_DIR`. Anything that writes checked-in files
(always as a `--write`/`--check` pair), fetches, or combines several crates' outputs is `xtask`.
This is 0001 D5.5's "verifier, never a generator", generalised.

**Build scripts read; they discover only when nobody told them.** When `xtask` drives a build it
passes the resolved SDK in the form each consumer already understands (0004 D6.1's
`DIOGENES_KDE_SDK=<manifest>`; `PKG_CONFIG_LIBDIR`/`PKG_CONFIG_SYSROOT_DIR` for the GTK `-sys`
crates; `SDKROOT` for macOS; `CARGO_TARGET_<TRIPLE>_LINKER`), plus
`DIOGENES_BUILD_PROVENANCE=<file.json>` (D7.5). A bare `cargo build` sets none of these; the
probes of 0004 D6 then run as ruled, loudly, and the result is stamped as a host build.

### D3. Where non-Rust code is compiled

| Code | Compiled by | Notes |
|---|---|---|
| Vendored libqt6c units + supplement (C++17) | `crates/diogenes-kde-qt6c-sys/build.rs`, `cc`, per 0004 D2.7 | no Qt host tool; no prebuilt `.so` (D12.3) |
| App Intents runtime + generated declarations (Swift) | `apps/archiver/macos/build.rs`, through `diogenes_buildkit::swift::compile_static_library` | the runtime and header are checked in under `crates/diogenes-realise-macos/swift/`, which publishes their location through `links = "diogenes_intents_runtime"` metadata; absence is a `BuildCapability::Shortcuts` hole or, when required, an error (0006 D6.4) |
| Windows manifest and resources | `apps/archiver/windows/build.rs`, as linker arguments | the reg-free WinRT class list is checked-in data (Consequences, 0005) |
| `Metadata.appintents`, `Assets.car`, code signatures, compiled schemas, `.mo` | `xtask` steps (D6) | they combine outputs or need tools that are not compilers of one crate |

Every failed toolchain probe prints `probe / looked for / reason / remedy`
(`diogenes_buildkit::ToolchainProbeFailure`); when all probes fail, the error lists all of them.

### D4. Repository layout and crate names

```
Cargo.toml              [workspace]; default-members = every crate that needs no platform SDK, + xtask
                        [workspace.package] rust-version = the channel in rust-toolchain.toml
rust-toolchain.toml     the compiler pin for every rustup host (exists)
.cargo/config.toml      [alias] xtask = "run --package xtask --". Nothing target-specific, ever.
flake.nix flake.lock default.nix shell.nix use-flake.nix        (exist)
nix/                    devshell.nix (exists), package.nix; nothing else decides anything
targets/                one TOML file per build target (D5); evidence.toml (D6.4)
plans/                  crate `archiver-plans` (0001): generated, checked in, verifying build.rs
crates/                 app-independent; every crate is named `diogenes-*`
  diogenes-ui-hints  diogenes-ui-model  diogenes-plan                      0001; pure
  diogenes-idiom-{macos,windows,kde,gnome}                                  0001; pure
  diogenes-store                                                            0003
  diogenes-realise-{macos,windows,kde,gnome}                                0001 D4
  diogenes-kde-qt6c-sys  diogenes-kde-toolkit  diogenes-kde-gallery         0004
  diogenes-winui-sys  diogenes-automation-com  diogenes-shellext-windows    0005
  diogenes-archive-model                                                    0007's data-only crate (serde + std)
  diogenes-archive                                                          0007: traits, resolution
  diogenes-backend-<id>          one crate per backend, named by 0007's id verbatim:
                                 -rust-zip -rust-tar -libarchive -kde-kio-archive
                                 -gnome-autoar -macos-ditto -windows-tar-exe
  diogenes-job-proto  diogenes-job-engine  diogenes-job-host  diogenes-job  0008
  diogenes-build-model           pure: target descriptions, step table, `resolve_build` (D5, D6)
  diogenes-buildkit              I/O: probes, SDK fetch, cc/swift helpers, staging, closure check.
                                 A dependency of xtask and a build-dependency of build scripts.
apps/archiver/          this app; every crate is named `archiver-*`
  definition/  idiom/  core/     archiver-definition, archiver-idiom, archiver-core (this app's
                                 state, `update`, effect wiring)
  macos/ windows/ kde/ gnome/    archiver-<platform>: the composition-root binary for that platform
xtask/                  crate `xtask`; app-specific (it links archiver-definition, per 0001 D7)
packaging/              hand-maintained packaging inputs that are not plan artifacts (D9)
tools/                  headless-run, headless/, smoke/, sandbox/ (exist)
docs/
```

1. **Realisers are `diogenes-realise-<platform>`; composition roots are `archiver-<platform>`.**
   0004 called the KDE binary `diogenes-kde` and 0006 called the macOS realiser
   `diogenes-macos`; the same word meant two different roles. Both are respelled.
2. **The file a user runs is named at staging, not by Cargo.** The Cargo bin target of
   `archiver-<platform>` is named `archiver-<platform>`; `xtask stage` installs it as `diogenes`
   (`diogenes.exe`, `Diogenes.app/Contents/MacOS/diogenes`). Reason: KDE and GNOME share a
   triple, and two bin targets called `diogenes` collide in one Cargo output directory.
3. **Backends are crates, not features.** `diogenes-job` takes the macOS and Windows backends
   as `[target.'cfg(target_os = …)'.dependencies]`, the `dlopen` backends (`libarchive`,
   `gnome-autoar`) on every Linux build (0007's per-platform candidate table, not the link,
   decides whether they are consulted), and has exactly **one** Cargo feature,
   `kde-kio-archive`, because that backend links QtCore/KIO core and a `cfg` cannot tell KDE
   from GNOME. `diogenes-kde-qt6c-sys` keeps 0004 D2.8's `core`/`gui` features.
4. **Roles are metadata, checked mechanically.** Every workspace crate carries

   ```toml
   [package.metadata.diogenes]
   layer    = "ui-pure" | "ui-toolkit" | "store" | "engine" | "app" | "product-binary" | "build"
   platform = "all" | "macos" | "windows" | "kde" | "gnome"
   ```

   `cargo xtask layout --check` enforces, from `cargo metadata`: 0001 D7's table and D4.4's
   bans; 0001 D1.4's purity list (`ui-pure` crates and `diogenes-build-model`); no
   `diogenes-*` crate depends on an `archiver-*` crate; no `ui-pure`/`ui-toolkit`/`store` crate
   depends on an `engine` crate except edges on a written allow-list with a reason (initially
   one: `diogenes-store → diogenes-job-proto`, from 0003 D5; see "Consequences"); 0004 D3's
   toolkit rule; a crate's `platform` matches the platforms of everything it links.
   `cargo xtask layout --report` prints lines of Rust per (layer, platform): the number VISION's
   "a developer should find most of it shared" is judged by.
5. **Wrong-OS behaviour.** `ui-toolkit` library crates carry a crate-level
   `#![cfg(target_os = "…")]` and are empty elsewhere. A product binary built for the wrong OS
   compiles to a `main` that prints which platform it is for and the `cargo xtask build …`
   command to use, and exits 2. So an editor's whole-workspace check is clean on any host.
6. **`default-members`** are the `ui-pure`, `store`, `engine` (except backends that link a
   platform library) and `build` crates plus `xtask`. A bare `cargo test` is therefore the
   suite that runs on every host, and includes 0003's scale test. **`cargo build --workspace`
   and multi-`-p` builds of product binaries are not supported** (D7.2 says why).

### D5. A build target is a checked-in description

The unit of the build is not a Rust triple (KDE and GNOME share every triple) and not a host.
It is a **target**: `(platform, arch, what it is compiled against)`, one file in `targets/`.

```toml
# targets/kde-flatpak-x86_64.toml
platform     = "kde"
arch         = "x86_64"
rust_triple  = "x86_64-unknown-linux-gnu"
deliverables = ["flatpak", "install-tree"]

[[input]]                                  # everything the target is compiled against
id     = "kde-sdk"
pin    = { flatpak-runtime = { sdk = "org.kde.Sdk", branch = "6.11", commit = "<ostree commit>" } }

[runtime]                                  # what a user of this deliverable has
provides = ["Qt 6.11", "KF 6.33", "libarchive"]
absent_by_decision = []                    # e.g. { facility = "gnome-autoar-0", reason = "…" }
```

```rust
// crates/diogenes-build-model. Pure: no environment, file system, clock or process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildHostOs { Linux, Macos, Windows }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildTargetArch { X86_64, Aarch64 }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildTargetDescription {
    pub name: BuildTargetName,                    // the file stem
    pub platform: Platform,                       // diogenes-ui-model; a value, never a cfg
    pub arch: BuildTargetArch,
    pub rust_triple: String,
    pub inputs: Vec<BuildPinnedInput>,            // { id: BuildInputId, pin: BuildInputPin }
    pub runtime: BuildRuntimeDescription,         // provides / absent_by_decision
    pub deliverables: Vec<BuildDeliverableKind>,  // InstallTree, Flatpak, NixPackage, AppBundle,
}                                                 // DiskImage, AppDirectory, IdentityPackage

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildInputPin {
    /// A published archive, fetched by `xtask sdk fetch` and verified. One digest per build
    /// host where the archive differs by host (a cross toolchain), one otherwise (a nupkg).
    Fetched { source: BuildInputSource, version: String, digests: BuildInputDigests },
    /// A vendor Flatpak SDK at an OSTree commit.
    FlatpakRuntime { sdk: String, branch: String, commit: String },
    /// Whatever `flake.lock` pins. Exists only where Nix runs.
    NixClosure { flake_lock_node: String },
    /// Supplied by the person building; we pin a version and never redistribute (the macOS SDK).
    UserSupplied { version: String, licence_note: String },
}

/// How an input was actually satisfied in one build. Compiled into the binary (D7.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildInputProvenance {
    AsPinned { pin: BuildInputPin },
    FromNix { flake_lock_nar_hash: String, version: String },
    /// Found on this machine by a probe. Development only: `xtask package` refuses it
    /// without `--allow-host-sdk <reason>`, and the reason is recorded.
    FromHost { found_by: String, version: String },
}
```

1. **Targets checked in with this decision's first implementation:** `gnome-nix-x86_64`,
   `kde-nix-x86_64` (the dev shell; inputs are `NixClosure`), `gnome-flatpak-x86_64`
   (`org.gnome.Sdk//51`), `kde-flatpak-x86_64` (`org.kde.Sdk//6.11`), `windows-x86_64` and
   `windows-aarch64` (`*-pc-windows-gnullvm`, 0005 D8.4; inputs: llvm-mingw, the Windows App
   SDK 2.6.4 nupkg), `macos-aarch64` (input: the macOS SDK, `UserSupplied`). aarch64 Linux
   twins are added when first built.
2. **A platform name where a target is expected** (`cargo xtask stage kde`, as 0004 wrote it)
   means *this host's development target for that platform*: `<platform>-nix-<arch>` inside the
   dev shell (`DIOGENES_DEVSHELL=1`), otherwise a synthesised host target whose inputs all
   resolve `FromHost`. The command prints which it chose.
3. **The floor of a Linux platform is declared, not inherited from the dev shell.** It is the
   `[runtime]` of that platform's `-flatpak` target. The dev shell may be newer; `xtask doctor`
   prints both and the difference. (For KDE this is subject to 0004 Deferred 6; see
   "Consequences".)
4. **A target's `[runtime]` is cross-checked against 0007.** `xtask check` fails when a backend
   candidate declared for the platform names a facility the target neither `provides` nor lists
   under `absent_by_decision` with a reason.
5. Digests are written by `xtask sdk fetch <target> --write-pin` on first fetch and reviewed as
   a diff; a later fetch that disagrees is an error naming both digests.

### D6. Host capability is a declared table, resolved by a pure function

```rust
// crates/diogenes-build-model
/// Closed; the executor in xtask matches it exhaustively, so a step cannot exist without
/// a declaration or a declaration without an executor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildStepId {
    CheckPlans, FetchInputs, CompileProductBinary, CheckLinkedClosure, StageTree,
    CompileIntentsSwift, ProcessIntentsMetadata, CompileAssetCatalog,
    AssembleAppBundle, Codesign, Notarise, AssembleDiskImage,
    StageWindowsAppRuntime, PackIdentityPackage, SignIdentityPackage,
    CompileGSettingsSchemas, CompileTranslations, AssembleFlatpak, VerifyByRunning,
}

#[derive(Debug, Clone, Copy)]
pub struct BuildStepDeclaration {              // rows of one `static` table
    pub id: BuildStepId,
    pub applies_to: BuildStepScope,            // platforms × deliverable kinds
    pub host: BuildHostRequirement,
    pub needs_network: bool,                   // true for FetchInputs only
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
    Degrades { loses: BuildCapability },
    /// The whole build must run inside a Linux environment (D10).
    Delegates,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildCapability {
    Shortcuts, LiquidGlassIconBuiltHere, ReleaseSignature, Notarised,
    SignedIdentityPackage, VerifiedByRunning,
}

/// The same answer on every machine, for any host: this is what lets the Linux sandbox say
/// what a Windows or macOS host will do.
pub fn resolve_build(host: BuildHostOs, target: &BuildTargetDescription,
                     require: &[BuildCapability]) -> BuildPlanResolution;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlanResolution {
    pub route: BuildRoute,
    pub steps: Vec<(BuildStepId, BuildStepDisposition)>,
    pub holes: Vec<BuildCapability>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildRoute { Native, Cross, Delegated, Unsupported { because: &'static str, nearest: &'static str } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildStepDisposition {
    Runs,
    Skipped { loses: BuildCapability, because: &'static str },
    Blocked { because: &'static str, remedy: &'static str },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildPairEvidence {
    /// Somebody watched this (host, target, deliverable) produce its artefact and launched it.
    Ran { on: String, date: String, commit: String, saw: String },
    Claimed { cites: String },
}
```

1. **Static first, probes second.** `resolve_build` says what a *kind* of host can ever do.
   `xtask doctor` then runs the probes of every step that `Runs` on *this* machine and reports
   each `ToolchainProbeFailure`. `xtask explain` never probes and works for any `--from`.
2. **A required capability that resolves to a hole is an error before anything compiles**
   (`--require shortcuts` is 0006 D6.4's flag, now one case of a general one). `xtask package`
   always requires the capabilities a release of that deliverable needs.
3. **A `needs_network` step anywhere but `FetchInputs` is a test failure**, so an offline
   packaging sandbox (Flatpak, Nix) cannot meet one.
4. **Evidence is data.** `targets/evidence.toml` holds `Ran` records, appended by the person or
   CI job that ran the pair. `cargo xtask matrix --write` generates `docs/build-matrix.md`
   (route, holes and evidence for every host × target) from the step table, `targets/*.toml`
   and that file; `--check` is part of `xtask check`. Per-pair plans are *not* checked in; a
   snapshot test in `diogenes-build-model` pins the resolution of every pair.
5. A hole is never silent: it is printed by the build in the form below, compiled in (D7.5),
   and readable at run time the way 0006 D6.4 and 0005 D8.2 already require.

   ```
   warning: Shortcuts actions are not built for macos-aarch64 on this host (linux-x86_64).
     needed:  swiftc and appintentsmetadataprocessor, found through `xcrun` (Xcode)
     found:   no `xcrun` on PATH
     effect:  the bundle works; the app reports ShortcutsSupport::NotBuilt and says why in its log
     to get them: build on macOS with Xcode. Releases pass `--require shortcuts`, which makes this an error.
   ```

### D7. How a product is built

1. **Cargo's output is an object cache; the staged tree is what runs.** Each target builds into
   its own `--target-dir target/build/<target>/` and is staged to `target/stage/<target>/`,
   laid out as installed (`bin/diogenes`, `libexec/diogenes-job`, `share/…`; `Diogenes.app/`;
   `Diogenes/`). Tests, `headless-run` and people run from the stage. (This respells 0004
   D1.3's `target/kde-stage`.)
2. **One Cargo invocation per product binary** (`cargo build -p <package> [--features …]`),
   never `--workspace` and never several `-p`. Cargo unifies features across every package
   named in one invocation; built together, the worker would get `diogenes-kde-qt6c-sys/gui`.
3. **The product is a table**, `static ARCHIVER_PRODUCT` in `xtask`:

   ```rust
   #[derive(Debug, Clone, Copy)]
   pub struct ProductBinary {
       pub cargo_package: &'static str,             // "archiver-kde", "diogenes-job"
       pub cargo_features: &'static [&'static str], // ["kde-kio-archive"] for the KDE worker
       pub installed_as: InstalledPath,             // Bin("diogenes"), Libexec("diogenes-job")
       pub may_load: LinkedLibraryRule,             // allow-list or deny-list of library names
   }
   #[derive(Debug, Clone, Copy)]
   pub struct ProductDataFile {                     // one row per installed data file
       pub source: ProductDataSource,               // a `plans/<platform>/` artifact or a checked-in asset
       pub installed_in: InstallDirKind,            // Applications, Metainfo, KxmlguiRc, Icons, Locale,
   }                                                // DbusServices, GSettingsSchemas, …
   ```

   `stage`, `package`, the Flatpak build and the Nix package all install from these rows.
4. **The linked closure is checked on the artefact**, on any host, by reading ELF `NEEDED` /
   Mach-O load commands / PE imports (the `object` crate): the worker may not load a GUI
   library (0008); `dlopen` backends may not appear at link time (0007 D7); and for every
   deliverable other than `NixPackage`, `PT_INTERP` and `RUNPATH` may not contain a store path.
   A violation names the library and the `cargo tree -i` command that finds the edge.
5. **Every product binary knows how it was built.**
   ```rust
   #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
   pub struct BuildProvenance {
       pub target: BuildTargetName, pub built_on: BuildHostOs, pub built_by: BuildRouteTaken,
       pub rustc: String, pub inputs: Vec<(BuildInputId, BuildInputProvenance)>,
       pub holes: Vec<BuildCapability>,
   }
   /// A build that happened took one of these; `BuildRoute::Unsupported` never gets this far.
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
   pub enum BuildRouteTaken { Native, Cross, InsideLinuxEnvironment }
   ```
   `xtask` writes it and passes its path; the product binary's build script embeds it; About
   and the diagnostic log show it. A bare `cargo build` embeds "host build, inputs unpinned".
6. **The worker is found relative to the executable** (0008). The relative path is an input of
   the build (`InstallLayout`, defaults per platform: ECM's `LIBDIR/libexec` for KDE, `libexec`
   for GNOME, `../Helpers` on macOS, the same directory on Windows), compiled in; a bare
   `cargo build` uses "beside the executable". `DIOGENES_JOB_WORKER` overrides, as ruled.

### D8. Commands

| Command | Does |
|---|---|
| `cargo xtask doctor [<target>]` | this host's route, holes and probe results for each target; pins vs what was found |
| `cargo xtask explain <target> [--from <host>] [--require <cap>…]` | each step, its disposition and its `because`; pure, before anything compiles |
| `cargo xtask matrix --write` / `--check` | `docs/build-matrix.md` |
| `cargo xtask sdk fetch <target> [--write-pin]` | the only networked step |
| `cargo xtask build` / `stage` / `verify` / `package <target>` | execute the resolution; `package` takes `--deliverable`, `--prefix`, `--destdir`, `--libexecdir`, `--require`, `--allow-host-sdk <reason>` |
| `cargo xtask layout --check` / `--report` | D4.4 |
| `cargo xtask check` | everything checkable without a toolkit: `plan --check`, `layout --check`, `matrix --check`, `check-platform-sources`, `kde-vendor --check`, `kde-bindings --check`, `kde-check`, D5.4 |

Ruled earlier and unchanged: `plan …` (0001), `kde-vendor`, `kde-bindings`, `kde-check` (0004),
`stage-winappsdk`, `windows-identity` (0005), `check-platform-sources` (0006).
`bundle --require shortcuts` (0006) is `package macos-aarch64 --require shortcuts`, and
`verify-windows` (0005) is `verify windows-*`'s tier-2 driver; the old spellings stay as aliases.

### D9. Packaging

| Platform | Deliverables | How |
|---|---|---|
| macOS | `Diogenes.app`; `.dmg` | `Info.plist`, sdef from `plans/macos/`; `Contents/Helpers/diogenes-job` signed before the app (0008); `Metadata.appintents` processed before signing (0006). Releases: `codesign` + `notarytool` on a Mac. `rcodesign` is for off-Mac development bundles only. |
| Windows | the `Diogenes/` directory of 0005 D8, zipped; `identity/Diogenes.msix` in signed builds | No installer is promised by this record; until one exists, registering identity is a documented command. |
| KDE | install tree (`--prefix`, `--destdir`); Nix package; Flatpak on `org.kde.Platform` | Directory names are ECM's `KDEInstallDirs6` defaults, asserted by a test against that table, overridable per directory. |
| GNOME | Flatpak on `org.gnome.Platform` (the reference deliverable: it is how a GNOME app arrives); install tree; Nix package | `packaging/flatpak/` holds a manifest for **local and CI builds only**: `buildsystem: simple`, offline, vendored crates, running `cargo xtask package gnome-flatpak-<arch> --prefix /app`. |

1. **A Flathub submission is not something this repository or an agent produces.** Flathub:
   "Flathub manifests must not contain AI-generated or AI-assisted content"; submitters "must
   disclose any AI-generated code". The in-tree manifest says at its top that it is not a
   Flathub manifest. Whether to list on Flathub, and writing that manifest, is the owner's.
2. Sandbox permissions of the Flatpaks are the GNOME and KDE frontends' question, not this
   record's.
3. `nix/package.nix` runs the same `cargo xtask package <platform>-nix-<arch> --destdir $out`
   with vendored crates, following the trio `default.nix` already describes. It is its own
   target because its artefact runs only where the store exists.
4. The KDE and GNOME builds both install `bin/diogenes`; installing both into one prefix is not
   supported. Separate prefixes, Flatpaks and Nix outputs coexist.

### D10. Cross-compilation tiers

A cell may be called **promised** only when its evidence is `Ran`. Until then the matrix says
**expected**, and so does any prose. Today every cell is `Claimed`: there is no product yet.

| Host → target | Route | Holes | Evidence today |
|---|---|---|---|
| Linux → `gnome-nix`, `kde-nix` (same arch) | Native | none; not redistributable (store interpreter) | smoke tests built, launched and screenshotted in the sandbox (`linux-dev-environment.md` §7, §10) |
| Linux → `gnome-flatpak`, `kde-flatpak` | Native, inside the vendor SDK | none | not run (Deferred 1, 2) |
| Linux → host-SDK install tree (a distribution's `-dev` packages) | Native | inputs `FromHost`, stamped | not run |
| macOS → `macos-aarch64` | Native (Xcode) | none; releases come from here | not run (0006 S1–S3) |
| Windows → `windows-*` | Native: the same gnullvm triple with llvm-mingw's Windows-hosted toolchain. `--triple *-pc-windows-msvc` is a development and comparison build, stamped as such | none | not run (0005 W0) |
| Linux → `windows-*` | Cross (llvm-mingw, fetched by pin or from Nix; `raw-dylib`, no Microsoft SDK) | `VerifiedByRunning` beyond Wine tier 1; `SignedIdentityPackage` without a certificate | windows-rs CI builds this way; a gnullvm WinUI app launching is W0 |
| macOS → `windows-*` | Cross, same pin | same | none |
| Linux → `macos-aarch64` | Cross (`rust-lld` + user-supplied SDK in `SDKROOT`) | `Shortcuts`, `LiquidGlassIconBuiltHere` (uses the committed `Assets.car`), `ReleaseSignature`, `Notarised`, `VerifiedByRunning` | none |
| Windows → `macos-aarch64` | Unsupported; nearest: a Linux environment | — | — |
| macOS or Windows → any Linux target | Delegated: the Native build run inside a Linux environment (Nix Linux builder, container, WSL2). v1 prints the exact commands; it does not launch the environment | none | none |
| Linux x86_64 → Linux aarch64 | Delegated to an aarch64 builder or runner. A true cross link is Deferred 4 | — | none |

### D11. Nix's scope, and the compiler

1. Nix is: the **reference development and headless-verification environment for both Linux
   platforms** (exists, verified); the `NixPackage` deliverable; and, on Linux hosts, one
   *supplier* of cross inputs (Wine and Xvfb for 0005's tier 1; an LLVM mingw-w64 toolchain).
   It is **not the matrix and not the pin of record** for anything a non-Linux host builds.
2. Pins of record: `rust-toolchain.toml` (the compiler, on every rustup host); `flake.lock`
   (the Linux development closure); `targets/*.toml` (everything a target is compiled
   against). An input satisfied from Nix instead of its fetched pin is recorded `FromNix`.
3. Packaging sandboxes with no rustup (Flatpak, the Nix package) use a compiler at least
   `rust-version`; Cargo enforces the lower bound and the provenance records what was used.

### D12. Questions earlier rulings sent here

1. **Committed binaries (0001 Deferred 5).** A compiled artefact is committed only when its
   compiler exists on fewer hosts than can build its consumer; the hash of its inputs sits
   beside it and is checked on a host that has the tool. Today that is `Assets.car` (`actool`,
   Xcode only). `gschemas.compiled` and `.mo` are produced at stage or package time and never
   committed. `.tlb`, if 0005's automation server needs one, is built by llvm-mingw's `widl`
   on every host if that works (Deferred 6); otherwise it falls under the rule.
2. **Codecs (0007 Deferred 1).** The floor's codecs are pure Rust. A crate that compiles C is
   admitted to the floor when a recorded run shows it building in the Linux → Windows and
   Linux → macOS rows with no input beyond those targets' pins. Until such a record exists,
   none is.
3. **A prebuilt KDE `.so` per architecture (0004):** no. With no Qt host tools the wrappers
   need only a C++ compiler and a described SDK, and D12.1 forbids committing what every
   consumer's host can compile.

## Why

**The centre belongs where the dependency graph is, and the outer layer must be a Rust program
anyway.** The step no alternative can remove is a Rust function call: `resolve_<p>(&ARCHIVER)`
and the artifact emitters of 0001. Meson would either re-express every build script by hand
(its manual says so, and marks Cargo wraps experimental) or run `cargo build` as an opaque
custom target, at which point it contributes configure probing and install rules for two of
four platforms. CMake/ECM has no moc, `.ui` or `.kcfg` to process (0004) and would only call
Cargo. Nix does not run on Windows hosts and nixpkgs does not cross-compile to Darwin from
Linux. Each alternative adds a layer above Cargo and `xtask` without removing either, and
several rulings would have to be reopened to admit one. Neither advocate asked for that.

**Why targets are data.** The proposition made the *host environment* the unit of truth. The
*against* brief showed, with facts that check out, what that costs here: the dev shell's
binaries request a store interpreter and run nowhere else; the shell had set KDE's floor (Qt
6.12) by being what nixos-unstable shipped, above the runtime every KDE app on Flathub uses
today, Ark included; the GNOME shell contains `gnome-autoar` and the GNOME runtime does not, so
the delegate verified in the sandbox is not the one a Flatpak user gets. None of these is a
build failure. Each is a fact about *what the product is compiled against and delivered on*
that nothing in the tree stated. A checked-in target file states it, makes changing it a
reviewed diff, and lets a check compare it with what 0007 declares. This is Meson's cross
file, kept; Meson, declined.

**Why a declared step table and a pure resolver.** Rulings 0004, 0005 and 0006 each
independently invented "this artefact depends on where it was built" (`KdeSdkProbe`,
`WindowsIdentity::Absent`, `ShortcutsSupport::NotBuilt`), and more are queued (`Assets.car`,
compiled schemas, signatures). The agents doing this work can run one host of three. A pure
function from (host, target) to dispositions is the only form in which the sandbox can answer
"what will a Windows host do, and why" and in which a tier cannot drift from the code, because
the executor matches the same enum. It is the shape 0001 chose for idiom rules, for the same
reason. The *against* brief's spike was 165 lines; the cost is a table. What is not adopted is
checking in a plan per pair: the matrix file plus a snapshot test gives the review surface
without two dozen generated files changing on every new step.

**Why the mechanics are the *for* brief's.** Its `build.rs`/`xtask` rule makes 0001's
"verifier, never a generator" general. Its feature-unification finding is real (reproduced)
and would have put GUI units in the worker under *any* top-level tool; separate invocations
plus a check on the linked artefact is the remedy, and "no GUI toolkit linked" becomes a test
that reads the file. Its observation that no candidate tool owns more than one of the four
install problems is why `xtask` owns all four from one table.

**Why per-target build directories.** Two targets for one platform differ in the headers their
C++ and `-sys` crates saw. A shared Cargo directory would be correct only if every build script
in the graph declared every relevant environment variable. A directory per target costs disk
and removes the question.

**Why "promised" needs `Ran`.** CLAUDE.md: "If you could not verify, say that instead of
implying you did." A tier table is a claim of verification.

## What was checked

Run in the Linux sandbox on 2026-12-24; throwaway files under
`/tmp/claude-0/s/696068242576/scratchpad/litigation/09judge/`.

- **Cargo feature unification** (cargo 1.97.0, three-crate toy): `cargo build --workspace` and
  `cargo build -p toy-app -p toy-worker` both gave the worker's dependency the `gui` feature;
  `-p toy-worker` alone did not. The *for* brief's experiment reproduces.
- **Dev-shell binaries are tied to the store.** `readelf -l` on both smoke binaries: interpreter
  `/nix/store/…-glibc-2.44-79/lib/ld-linux-x86-64.so.2`; `RUNPATH` is store paths. As the
  *against* brief says.
- **Qt's version tag is dropped from a Rust-driven link, and the cause is section GC.**
  `readelf -V`: the CMake-linked smoke executable needs `Qt_6.12` and `Qt_6` from
  `libQt6Core.so.6`; the Rust-linked one needs `Qt_6` only (the *against* brief's observation).
  New here: rebuilding the Rust one with `-Clink-arg=-Wl,--no-gc-sections` restores `Qt_6.12`
  and a `.qtversion` section, so rustc's `--gc-sections` is what removes it. Also new: with
  default flags, declaring `static qt_version_tag: c_char` in an `extern "C"` block and taking
  its address once (`std::hint::black_box(&raw const qt_version_tag)`) makes the binary need
  `qt_version_tag@Qt_6.12`, in debug and release. That is the fix (Consequences, 0004).
- **Flathub** (`https://flathub.org/api/v2/summary/org.kde.ark`,
  `https://flathub.org/api/v2/runtimes`): Ark is on `org.kde.Platform/x86_64/6.11`, built for
  x86_64 and aarch64; 518 apps on the 6.11 KDE runtime, 155 on 6.10, none on 6.12; 598 on
  `org.gnome.Platform//51`. File Roller is on GNOME runtime 50.
- **KDE runtime 6.11 carries Frameworks 6.33.0**
  (`https://invent.kde.org/packaging/flatpak-kde-runtime/-/raw/qt6.11/org.kde.Sdk.json.in`);
  a `qt6.12` branch exists upstream.
- **`gnome-autoar` is not in the GNOME SDK**: GitLab tree listing of `GNOME/gnome-build-meta`
  at `gnome-51`: `gnome-autoar.bst` is under `elements/core-deps/`; `elements/sdk/` has
  `libadwaita.bst` and no autoar.
- **Flathub requirements** (<https://docs.flathub.org/docs/for-app-authors/requirements>):
  "There is no network access during the build process."; "Flathub manifests must not contain
  AI-generated or AI-assisted content."; "Submitters must disclose any AI-generated code,
  documentation, packaging, or other material"; runtimes "must be the latest version at that
  time of submission."
- **Meson** (<https://mesonbuild.com/Rust.html>): "if a `build.rs` file is present it needs to
  be converted manually to Meson code." Wrap manual: Cargo wraps are "experimental and [have]
  no backwards or forwards compatibility guarantees". Mixing build systems: "no guarantees
  that it will work in any future version". "Meson does not have native support for building
  OSX packages".
- **Cargo** (<https://doc.rust-lang.org/nightly/cargo/reference/unstable.html>): artifact
  dependencies (`-Z bindeps`), `--artifact-dir` and `feature-unification` are all still
  unstable; no post-build hook is listed.
- **Nix** (<https://nix.dev/manual/nix/latest/installation/supported-platforms>): Linux and
  macOS only. nixpkgs `doc/stdenv/platform-notes.chapter.md`: "Cross-compilation from Linux is
  not currently supported" (Darwin). nixpkgs at the locked revision `23bf3288d87f` has
  `pkgsCross.mingw-ucrt-x86_64-llvm` with `rust.rustcTarget = "x86_64-pc-windows-gnullvm"` and
  an aarch64 twin (`lib/systems/examples.nix`); whether they are in the binary cache was not
  checked.
- **gnullvm** (<https://doc.rust-lang.org/nightly/rustc/platform-support/windows-gnullvm.html>):
  both architectures are Tier 2 with host tools; an LLVM-based C toolchain such as llvm-mingw
  is required for anything but pure Rust.
- **ECM** (<https://api.kde.org/ecm/kde-module/KDEInstallDirs6.html>): `KXMLGUIDIR` =
  `DATAROOTDIR/kxmlgui5`; `LIBEXECDIR` = `LIBDIR/libexec` off Windows; `APPDIR`,
  `METAINFODIR`, `DBUSSERVICEDIR` as the *for* brief lists them.
- **`apple-codesign`**: 0.29.0, 2024-11-29, still the newest (crates.io API).
- **The sandbox can plausibly build a Flatpak:** user and mount namespaces work
  (`unshare --user --map-root-user true`), `https://dl.flathub.org/repo/summary.idx` answers
  200, and an llvm-mingw release asset URL answers 200. No Flatpak or Windows build was run.
- The *for* brief's count (17 of 66 packages in the GNOME smoke test ran a build script) is
  right (`Cargo.lock` and `target/debug/build/`).

**Corrections.** (a) The motion's "xwin" for Windows from Linux contradicts 0005 D8.4, which
rules gnullvm with llvm-mingw; the *against* brief caught it and the *for* brief corrected it
silently. (b) The *for* brief's packaging table offers a Flatpak manifest without mentioning
that Flathub forbids AI-assisted manifests, which its own research file records. (c) The
*against* brief's "a matrix built in Nix yields artefacts for Nix" is true of the dev shell's
binaries but understates that a Nix package is a real deliverable for this owner, and nixpkgs
*can* supply the gnullvm cross toolchain. (d) Its "probably section garbage collection" is now
confirmed. I found no false statement of fact in either brief among those checked. Not
checked: Loupe's `meson.build`, Corrosion's README, the objc2 cross-compiling recipe (none was
run), the claim that llvm-mingw ships `widl`.

## What the losing side got right

Each side lost something; these are the first things to revisit.

**The *for* brief, on what was not adopted from it:**

- **A declared build model is one more thing that can be wrong.** A resolver that says
  `Complete` for a pair nobody ran is prose with types. The answer here is the evidence column
  and the executor matching the same enum; if the table and reality still drift, the simpler
  design (`xtask doctor` over probes, a hand-kept tier table) was the right one.
- **`xtask` is at risk of becoming a bespoke build system.** The guard is D2: Cargo keeps the
  fine-grained graph; `xtask` steps are few, coarse and idempotent. If it ever needs a
  scheduler or its own incremental state beyond input-hash stamps, stop and re-argue.
- **An install tree is what distributions consume**, and a Flatpak carries a sandbox posture
  nobody has decided. Making the Flatpak the GNOME reference deliverable before the GNOME
  frontend is ruled is a bet.
- **A shared Cargo directory is cheaper** than one per target, and correct if build scripts
  declare their inputs.

**The *against* brief, on what was not adopted from it:**

- **Checked-in per-pair build plans** would show, in a diff readable in the sandbox, exactly
  what a change does on a host nobody here has. The matrix file is coarser.
- **A vendor SDK as a cross sysroot** (clang + lld `--sysroot` against a fetched Flatpak SDK)
  would turn the "Delegated" rows into real cross builds from macOS and Windows. It is
  unproven, as that brief says, and its kill criterion is Deferred 4.
- **Two SDKs per Linux platform means verifying in one and shipping the other.** This record
  keeps that gap and only makes it visible (D5.3, D5.4). Closing it means running headless
  verification on the Flatpak build.

**The alternatives nobody championed:**

- **Meson**: a cross file describes a toolchain better than environment variables, and the
  owner knows what Meson buys. If hand-written non-Rust code outgrows 0004's counted
  supplement and 0006's one runtime file, the balance changes.
- **CMake/ECM, "native in the build too"**: distribution packagers of KDE software expect
  `cmake --install`. We reproduce ECM's directories and assert them by test; a packager will
  still ask why.
- **GNOME's own criteria recommend** "Build system is Meson, Automake, or CMake" and "Builds
  Flatpak in Builder out of the box". This project meets neither.

## Consequences for other areas

- **0001.** Names in D7 are final. `plans/` stays at the repository root. D7's rules and D4.4's
  bans are `xtask layout --check`. `xtask package` runs `plan --check` first (the `CheckPlans`
  step) and refuses under `DIOGENES_STALE_PLANS=warn`.
- **0003.** The store is in `default-members`; its scale test is in the bare `cargo test`.
  **A tension this motion surfaces, not resolves:** realisers and the gallery depend on
  `diogenes-store` (0001 D7), the store provides 0008's `JobObserver` (0003 D5), and
  `diogenes-job-proto` depends on the archive data crate (0007). So the app-independent UI
  library transitively depends on archive vocabulary. The edge is on `layout --check`'s
  allow-list with that reason, and `layout --report` shows it. Whether job vocabulary should
  be split from archive vocabulary is for 0003/0008 to say; 0004 D7's gallery is the test.
- **0004.** The binary crate is `archiver-kde`. `target/kde-stage` is `target/stage/<target>/`.
  `xtask` writes the D6 manifest from the target description (the Nix shell also may); D6's
  probe order is unchanged. **The KDE toolkit crate must reference `qt_version_tag`** on its
  initialisation path (see "What was checked"), and at startup compare the Qt and KF versions
  it was built against (from `BuildProvenance`) with the running ones, reporting a mismatch in
  words before any other Qt call. **Deferred 6 (the floor) must include `org.kde.Sdk//6.11`**:
  the provisional floor of Qt 6.12 excludes every KDE runtime on Flathub today. No prebuilt
  `.so`.
- **0005.** Crates as its D9. The shipped triple is gnullvm on every host, subject to W0. The
  reg-free WinRT activatable-class list is checked-in data written by
  `stage-winappsdk --write` (a build script may not fetch or read a staged directory); the
  staged files themselves are a `Fetched` input of the Windows targets. Wine and Xvfb go into
  the dev shell for tier 1.
- **0006.** The realiser crate is `diogenes-realise-macos`; D6.1's paths become
  `crates/diogenes-realise-macos/swift/…` and `…/src/intents_abi.rs`. Swift is compiled in
  `apps/archiver/macos/build.rs`. `Assets.car` is committed under D12.1. Deferred 4 (a cache
  of Mac-built Swift artefacts) would remove the `Shortcuts` hole from the Linux row; it
  remains deferred and would enter as a `Fetched` input.
- **0007.** Data crate: `diogenes-archive-model`. Backends: `diogenes-backend-<id>`. Deferred 1
  is settled by D12.2. Each target's `[runtime]` must account for every declared candidate
  (D5.4): the GNOME Flatpak target must say whether `gnome-autoar` is bundled as a module or
  absent by decision.
- **0008.** One worker per target, with the closure rule checked on the artefact (D7.4) and
  the placement of D7.6. The host-equivalence suite runs under `xtask verify` wherever a
  target can be launched, including Wine.
- **The GNOME frontend (not yet ruled).** It inherits a Flatpak reference deliverable, must
  rule the sandbox posture (`gnome.md` §7.4) and the autoar question, and gets
  `xtask verify gnome` (0001 Deferred 1).
- **CI.** Hosted runners (`hosted-runners.md`) are where `Ran` records for macOS and Windows
  come from. A job that produces one appends to `targets/evidence.toml` in the same change.
- **Research.** This record was not permitted to write elsewhere. For `docs/research/kde.md`:
  the `qt_version_tag` finding, its cause and the Rust-side fix; the Flathub runtime counts.
  For `linux-dev-environment.md`: namespaces and Flathub reachability in the sandbox; the
  nixpkgs gnullvm cross examples.

## Deferred / open

1. **A Flatpak built in the sandbox.** Experiment: add `flatpak` and `flatpak-builder` to a
   separate dev shell, install `org.gnome.Sdk//51`, build the GNOME smoke test offline with
   `buildsystem: simple`, run it under `tools/headless-run`. If the sandbox cannot, the same on
   a hosted Linux runner. Until then: the `-flatpak` targets are checked in, `Claimed`, and
   Linux verification is against the `-nix` targets.
2. **Does the vendored libqt6c subset compile against `org.kde.Sdk//6.11`?** (0004 Deferred 6,
   extended.) A cheaper first signal: Qt 6.11.3 is already in the store through the
   `nixos-26.05` input. If it does not compile: the KDE Flatpak target moves to the 6.12
   runtime when Flathub has it, and the floor is then a written decision in that file. Until
   then 0004's provisional floor stands.
3. **Fetched llvm-mingw vs the nixpkgs gnullvm toolchain on NixOS.** A prebuilt llvm-mingw will
   not run on NixOS unpatched. Experiment as part of 0005 W0: build the W0 hello both ways,
   compare. Until then the Linux row accepts either and records which.
4. **A true cross link against a vendor SDK.** The *against* brief's kill criterion: an aarch64
   GTK hello cross-linked on x86_64 Linux against a fetched aarch64 `org.gnome.Sdk`, launched
   on aarch64. If it works, repeat from macOS. Until then those rows are Delegated.
5. **Automating delegation** (launching the Linux environment from macOS or Windows). Until
   someone needs it, `xtask` prints the commands.
6. **`.tlb` from `widl`.** Settled by trying it when 0005's automation server is built.
7. **A Windows installer**, and off-Windows signing of the identity package. Not decided here.
8. **`nix/package.nix`'s toolchain** (a Nixpkgs `rustc` at or above `rust-version`, or one read
   from `rust-toolchain.toml`): the owner's conventions decide when the package is written.

## Revisit if

- A recorded run contradicts a row `resolve_build` calls `Runs`, twice: the model is not
  earning its keep; fall back to probes and a hand-kept table.
- `xtask` grows a scheduler, a dependency graph of its own, or more than one generated file
  that people edit around.
- Hand-written C++ or Swift passes the budgets of 0004 D4 or 0006 D6: re-argue Meson.
- A distribution packager, or the owner packaging for one, finds `cargo xtask package
  --destdir` unworkable in that distribution's tooling: re-argue a thin CMake/Meson front for
  the install step only.
- The dev shell and a `-flatpak` target disagree in a way that reaches a user (a verified
  feature absent from the delivered build): move headless verification onto the Flatpak build.
- Per-target build directories make a full four-target build exceed the sandbox's disk or
  patience: share directories per (platform, SDK kind) and audit build-script inputs.
- Cargo stabilises artifact dependencies or per-package feature resolution: D7.2 and the
  one-feature rule of D4.3 can be simplified.
- Flathub's policy on AI-assisted manifests changes, or the owner decides to submit: D9.1.
- `layout --report` shows the shared fraction falling release over release: the experiment's
  own measure is failing, whatever the build does.

## Consolidation notes

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed. No later ruling amends this record, so this is not
an "Amendments" section: it records one citation correction, what the respellings touched,
and what this record's layout rules ran into. Items under "Provisional" are **not
rulings**: they are what `ARCHITECTURE.md` adopts so that work is not blocked, under the
same identifier there.

### Corrections of reference

- D4.4 and "Consequences", 0003, give "0003 D5" as the source of the
  `diogenes-store → diogenes-job-proto` edge and of the store's `JobObserver`. The
  observer is 0003 **D4.5**; the job types also appear in 0003 D3's `Message`.

### Where each respelling is recorded

`diogenes-kde` → `archiver-kde` and `target/kde-stage` → `target/stage/<target>/`: 0004
"Amendments" 1–2. `diogenes-macos` → `diogenes-realise-macos` and the Swift paths: 0006
"Amendments" 1–2. `bundle --require shortcuts` → `package macos-aarch64 --require
shortcuts`: 0006 "Amendments" 3. `verify-windows` → `verify windows-*`: 0005 "Amendments"
3. The data crate → `diogenes-archive-model`, and backends as crates: 0007 "Amendments"
1–2. The final names of 0001 D7, and the added `archiver-core`: 0001 "Amendments" 13.

### Provisional, pending a ruling

- **C1, C2.** With the crates as named in D4, the types as written in 0007 and 0008 form
  two dependency cycles (`diogenes-archive-model` ↔ `diogenes-job-proto` through
  `JobWirePath` and `JobArchiveFingerprint`; `diogenes-archive` ↔ `diogenes-job-engine`
  through `JobStageContext`). Each is broken by declaring the shared type in the lower
  crate under its ruled name.
- **C3.** D4.3 has `diogenes-job` take the backends; 0008 §2 has the engine depend on
  them; neither says how `run_job` receives them, nor how `InProcessJobHost` in the app's
  process gets the floor.
- **C4.** D4.4's allow-list has one edge, `diogenes-store → diogenes-job-proto`. For the
  store to implement `JobObserver` (0003 D4.5) under that list, the trait declaration is
  treated as living in `diogenes-job-proto`.
- **C5.** The tension this record surfaced under "Consequences", 0003 (the UI library
  transitively depends on archive vocabulary) stays as this record left it: on the
  allow-list, visible in `layout --report`, to be tested by 0004 D7's gallery.
- **G1.** "The GNOME frontend (not yet ruled)" is still not ruled, and no motion for it
  exists. The first milestone needs it.
- **G6.** No crate in D4 is the command-line interface that 0002 D2 and 0005 D8.2 assume.
- **G8.** D4.4's `layer` is not stated for every crate (the gallery, the Windows
  automation and shell-extension crates, the `-sys` crates, the archive crates). The
  assignments `ARCHITECTURE.md` makes are marked there.

### Owed to research

The `qt_version_tag` finding and the Flathub runtime counts (for `kde.md`), and namespaces,
Flathub reachability and the nixpkgs gnullvm cross examples (for
`linux-dev-environment.md`), have not yet been written there.

## Amendments

Appended 2026-12-25, after 0011 (the store-application seam) and 0012 (the consolidation
conflicts) were decided. Nothing above this heading was changed; "No later ruling amends
this record" under "Consolidation notes" was true when written. Where an item settles an
entry under "Provisional" there, that entry is history.

1. **D4, two crates are added**, both layer `engine`: `diogenes-job-model` and
   `diogenes-archive-candidates` (0012 "The crates"). `diogenes-archive-model` is serde +
   std + `diogenes-job-model`. This settles **C1** and, with `JobStageContext` in
   `diogenes-archive`, **C2**.
2. **D4.3, who takes the backends.** The `cfg` rows and the feature `kde-kio-archive` live
   in `diogenes-archive-candidates`. `diogenes-job` keeps exactly one feature of that name,
   which forwards; `archiver-kde` depends on the crate and enables it directly (0012 C3).
   This settles **C3**.
3. **D4.4, the allow-list** has five edges, each with its reason: the store to job-model,
   job-proto and archive-model; the gallery to job-model and job-proto (0012 E3). This
   settles **C4** and **C5**.
4. **D4.4, what `layout --check` enforces** gains 0012's E1–E5 (no re-exports in the engine
   layer; job-model has no workspace dependency; the allow-list; the store's `src/job.rs`;
   `src/job_view.rs` and `PromptQuestion`), and the comparison of
   `apps/archiver/core/clippy.toml` with the store's (0011 D8.5).
5. **D4, "`update`" in the description of `archiver-core`** is
   `impl StoreApplication for ArchiverApplication`; nothing in an app crate is named
   `update` (0011 D1).
6. **G6.** Whatever is ruled for the command line must let it state its `RequestOrigin` and
   must have a spelling that invokes an action; a bare path is `OpenRequested`
   (0012 "For other areas").

### 2026-12-25: by 0013

Appended after 0013 (the seam reconciliation) was decided. Numbering continues.

7. **D4.6, `default-members`** also contains `archiver-core`, by name: it meets D4's "every
   crate that needs no platform SDK", and 0011 D8.4's scale session must run in a plain
   `cargo test`. `archiver-plans` stays out (0013, "Where the app's scale session runs").
8. **D4.4.** The engine-layer edges `layout --check` permits include, for every such crate
   and `diogenes-job`, the data crates it names (0013, "The engine's crate edges").

### 2026-12-25: by 0010

Appended after 0010 (the GNOME frontend) was decided. Numbering continues.

9. **"Consequences", "The GNOME frontend (not yet ruled)".** It is ruled: 0010. This settles
   **G1** under "Provisional". The sandbox permissions are 0010 D7.2; the floor is the
   GNOME 51 runtime (0010 D7.1).
10. **D5.4, the GNOME Flatpak target** lists `gnome-autoar` under `absent_by_decision`, with
    0010 D7.4's reason.

### 2026-12-25: by 0016

Appended after 0016 (gaps in the archive traits) was decided. Numbering continues.

11. **D4.3, "the `dlopen` backends … on every Linux build".** `diogenes-backend-libarchive` is
    linked on macOS as well; an App Store build excludes the candidate by rule (0016 item 5).

### 2026-12-25: by 0019 D14 and the experiment it asked for

Appended after the KDE frontend was built against Qt 6.11. Numbering continues.

12. **D5.3 and Deferred 2.** The vendored subset compiles against Qt 6.11 untouched, and the
    KDE floor is Qt 6.11, KF 6.33 (0004, amendments 23–25). That was the cheaper first signal;
    `org.kde.Sdk//6.11` itself is M9.E's to build in.

### 2026-12-25: by 0023

Appended after 0023 (gaps in the tooling; a single judge) was decided. Numbering continues.

13. **D4.4** gains a rule: a known binding of a GUI toolkit is a dependency of ui-toolkit crates and
    single-platform product binaries only (0023 item 3).
14. **D4.6, "the suite that runs on every host".** It gates `main` on Linux, Windows and macOS
    (0023 item 4).
15. **D6, `BuildRoute` and `BuildStepDisposition`** have a variant `NotYetResolved` until M9.A.
    **D6.4**: evidence of a run of the staged tree names no deliverable, and promises none
    (0023 item 5).
16. **D6 against D10.** `resolve_build` cannot give the row "Linux x86_64 → Linux aarch64", since a
    `BuildHostOs` has no processor. Referred to litigation by 0023, before M9.A.

### 2026-12-26: by M2.F

Appended by the package that wrote the worker's closure check. "(gap)": the text left it open.

17. **D7.4 and D8, where the worker is held to it** (gap). `stage` does it for what it stages, which is Linux alone until M9. The worker needs no
    toolkit to be built, so `cargo xtask check` has a ninth constituent that builds it for the machine it runs on and reads it. It has no name of its own among the
    commands. CI runs it through `cargo test` of `xtask`, on Linux, Windows and macOS, until `check` as a whole can pass.
18. **D7.4, "the worker may not load a GUI library"** (gap), how far that is followed. On Linux through every library, on Windows through the program and the DLLs beside
    it, on macOS through the program alone: what the system's own libraries load there is in no file that can be read on any host. On Windows `shell32.dll` and `ole32.dll` are
    allowed, although each loads `user32.dll` for itself, since they are also the way to services that are no window.

### 2026-12-26: by 0032

Appended after 0032 (gaps of the job side) was decided. Numbering continues.

19. **Item 18** is confirmed. `stage` and the closure check have one list of what the worker may not load on Linux (0032 item 21).
20. **D12.2.** `tools/fuzz` compiles C++. It is no part of the workspace or of any product (0032 item 18).

### 2026-12-27: by M3.D

21. **D6, `CompileGSettingsSchemas`** runs inside a Linux environment as the other steps do, with GLib's own compiler and `--strict`: without that it leaves out a schema with a mistake in it and succeeds. The staged tree has the source and `gschemas.compiled`.
