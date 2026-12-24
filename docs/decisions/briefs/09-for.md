# Motion 09 — brief FOR: a Cargo workspace at the centre, `cargo xtask` around it, Nix as the pinned supplier of inputs

**Summary.** The step this build cannot do without is a Rust function call (`resolve_<p>(&ARCHIVER)` and the artifact emitters of decision 0001), so whatever sits on top must first build and run a Rust host program from this workspace; Cargo plus an `xtask` crate is the smallest thing that does that on Linux, macOS and Windows alike, and every alternative adds a layer above it without removing it. The non-Rust code that rulings 0004 and 0006 left us is a vendored, machine-generated C++ subset with a counted supplement and one Swift runtime file, which `build.rs` compiles with typed, loud discovery: too little to justify a second build language, and packaged in four ways that no one of Meson, CMake/ECM or Nix covers. I sharpen the proposition in seven places, chiefly by making the build's unit `(Platform, arch)` instead of a Rust triple, by drawing the `build.rs`/`xtask` line as a rule, and by turning "tiered and stated honestly" into a table whose every row names its evidence.

Checked 2026-12-24. `docs/research/linux-dev-environment.md` ("dev-env" below) landed while this was being written; I read it then, and the Nix files, `tools/headless-run` and `tools/smoke/` before it.

## What already binds

Six of the eight rulings already specify parts of this proposition, and I do not reargue them. 0001 D5: `cargo xtask plan` is "an ordinary host program", the `plans/` crate's build script "is a verifier, never a generator", dependency rules are "checked from `cargo metadata`". 0004 D2: "no CMake unless the discovery probe of D6 needs it", "`build.rs` compiles each listed unit", the install layout "is reproduced by xtask, since ECM is not used". 0005 D8–D10: three `xtask` commands; gnullvm cross-built from Linux. 0006: Swift "is compiled from the macOS binary's build into a static library"; "No nib, no Xcode project". 0007 and 0008: a toolkit-free worker binary in each platform closure.

**Conflicts the alternatives would force.** Meson-native Rust: 0001 D5.5 and 0004 D2.7 are Cargo build scripts (O1). CMake/ECM for KDE: 0004 D2.2. One Linux binary: 0004 D1.1 ("anywhere in the KDE closure") and 0008 ("per platform closure") presume one closure per platform.

## What I changed in the proposition, and why

1. **The unit of the build is `(Platform, arch)`, not a triple.** KDE and GNOME are both `x86_64-unknown-linux-gnu`. `Platform` is already a value (0001 D1.3); `xtask` takes it as one. *Why:* a tool keyed on triples (`--target`, a Meson cross file, `pkgsCross`) cannot name the difference the vision insists on.
2. **`build.rs` versus `xtask` is a rule.** A build script produces only what the linker needs for its own crate, into `OUT_DIR`, from the tree plus a discovered SDK. It never writes the source tree and never fetches. Whatever writes checked-in files (always a `--write`/`--check` pair) or combines several crates' outputs is `xtask`. *Why:* 0001's "verifier, never a generator", generalised.
3. **"The crate that needs them" is named.** C++: `diogenes-kde-qt6c-sys/build.rs` (0004). Swift: the macOS *binary* crate's `build.rs`, through an app-independent helper, because the generated declarations are app content and the runtime is library content (0001 D6.1, 0006 D6.1).
4. **Cargo's `target/` is an object cache; `target/stage/<platform>-<arch>/` is what you run.** (This respells 0004 D1.3's `target/kde-stage`.) `xtask` builds each product binary in its own Cargo invocation, stages it under its installed name, and **checks the linked artefact's closure**. *Why:* "A hazard Cargo has", below.
5. **"No shell scripts" is scoped.** Nothing in the build, stage or package path is shell: that path must run on a Windows host. `tools/headless-run` (bash; Linux session plumbing) stays, called by `xtask verify {gnome,kde}`.
6. **Nix's scope is stated.** It is the reference environment for every *Linux-hosted* row of the matrix and the Linux packages, not the whole matrix: Nix "is currently supported on" Linux and macOS [N1], and nixpkgs says of Darwin, "Cross-compilation from Linux is not currently supported" [N2]. The compiler on every development host is rustup's (dev-env §4; commit 749a1cb: "only two of them will ever see the Nix dev shell").
7. **Tiers are a table with definitions; `cargo xtask doctor` prints this host's rows.** A tier is raised only by a recorded run.

## The argument

**The centre of a build belongs where its dependency graph is.** Ours is Cargo's: features, target-`cfg` dependencies, proc macros, build scripts. In this tree's GNOME smoke test, 17 of the 66 packages in the lockfile ran a build script (counted in `tools/smoke/gnome/target/debug/build/`: eleven GTK-stack `-sys` crates, `system-deps`, `libc`, …). A tool above Cargo has two choices. It can reimplement that graph: Meson's manual says "if a `build.rs` file is present it needs to be converted manually to Meson code" [M1], and marks Cargo wraps "experimental … no backwards or forwards compatibility guarantees" [M2]. Or it can run `cargo build` as an opaque step. That is what GNOME's own Rust apps do (Loupe's `src/meson.build` is a `custom_target` with `build_always_stale: true` whose command is `cargo build` [L1]) and what Corrosion does for CMake [CR]. In that shape the outer tool contributes configure probing and install rules, nothing else.

**The outer layer must be a Rust program anyway.** `xtask plan` links the idiom crates and calls them; the same emitters produce the `.rc`, sdef, manifests and schemas. Meson, CMake or Nix could do that only by building and running a workspace binary, and a binary that exists can also copy files into a tree.

**Cargo alone is not enough, and says so.** A bundle needs binaries from several packages; artifact dependencies and `--artifact-dir` are still unstable, and Cargo's unstable list has no post-build hook [C1]. So an orchestrator is needed; the question is its language. Rust: it must run on Windows without bash or Python (an xtask "doesn't require any other binaries besides `cargo` and `rustc`" [X1]), and its failures can be typed values that carry a remedy.

**Install rules are four different problems.** Meson "does not have native support for building OSX packages" [M4]; ECM knows KDE; Flatpak knows Flatpak; 0005 already gave its manifest and identity package to `xtask`. No candidate owns more than one of our four. `xtask` owning all four puts "what is in the product" in one place.

### A hazard Cargo has, which the layout must handle on purpose

0004 D2.8 gives `diogenes-kde-qt6c-sys` features `core` and `gui`; the worker must get `core` only. Cargo: "When building multiple packages in a workspace (such as with `--workspace` or multiple `-p` flags), the features of the dependencies of all of those packages are unified … you will need to build them via separate cargo invocations" [C2]. *Verified by experiment* (cargo 1.97.0, a three-crate toy in `/tmp/claude-0/s/696068242576/scratchpad/litigation/09for/unify`): `cargo build -p toy-app -p toy-worker` and `--workspace` both gave the worker the `gui` feature; `cargo build -p toy-worker` alone did not. A bare `cargo build --workspace` would therefore compile the GUI units into the job worker's dependency, silently, under any top-level tool that calls Cargo. Sharpening 4 is the remedy. (Splitting the `-sys` crate would guarantee it structurally; that amends 0004 D2.8 and I do not ask for it.)

## Shape

```
Cargo.toml              [workspace]; default-members = platform-free crates + xtask,
                        so a bare `cargo test` is the suite that runs on every host
rust-toolchain.toml     the one compiler pin (exists)
.cargo/config.toml      [alias] xtask = "run --package xtask --"; nothing target-specific
flake.nix default.nix shell.nix use-flake.nix
nix/                    devshell.nix (exists); cross-windows.nix, cross-macos.nix; package.nix
plans/                  crate archiver-plans (0001): generated, checked in, verifying build.rs
crates/                 app-independent, `diogenes-*`
  diogenes-ui-hints  diogenes-ui-model  diogenes-plan          pure (0001 D1.4)
  diogenes-idiom-{macos,windows,kde,gnome}                      pure
  diogenes-store                                                0003
  diogenes-archive-proto  diogenes-archive  diogenes-archive-<backend>   0007
  diogenes-job-proto  diogenes-job-engine  diogenes-job-host  diogenes-job (bin)   0008
  diogenes-kde-qt6c-sys  diogenes-kde-toolkit  diogenes-realise-kde  diogenes-kde-gallery
  diogenes-realise-gnome
  diogenes-winui-sys  diogenes-realise-windows  diogenes-automation-com  diogenes-shellext-windows
  diogenes-realise-macos        (0006's `crates/diogenes-macos`; holds swift/ runtime + header)
  diogenes-buildkit             host/target/tier types, toolchain probes, staging, closure check
apps/archiver/          this app, `archiver-*`
  definition/ idiom/ core/      archiver-definition, archiver-idiom, archiver-core (AppState, update)
  macos/ windows/ kde/ gnome/   archiver-<platform>: one thin binary each, the composition root
xtask/
tools/                  headless-run, smoke/ (exist)
```

Two renamings: 0004's binary crate `diogenes-kde` becomes `archiver-kde`, and 0006's `diogenes-macos` becomes `diogenes-realise-macos`. *Why:* 0001 ruled the library/app split, and a composition root for the archiver is app code wherever a tool prints its name. `diogenes`, the file a user sees, is named at staging.

```rust
// crates/diogenes-buildkit: a dependency of xtask and a build-dependency of build scripts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildHostOs { Linux, Macos, Windows }

/// What is being built. Two of the four platforms share every Rust triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildTarget { pub platform: Platform, pub arch: BuildTargetArch }   // Platform: diogenes-ui-model

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CrossBuildTier {
    /// The platform's normal toolchain on the platform. Everything; releases come from here.
    Native,
    /// Built off-platform on every change, and the result is launched somewhere (runner, Wine).
    CrossChecked,
    /// Built off-platform into something that runs, minus the capabilities listed as holes.
    CrossWithHoles,
    /// xtask runs the Native build inside a pinned Linux environment, and says that it did.
    Delegated,
    /// Fails, with the reason and the nearest route that works.
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CrossBuildRoute {
    Native,
    CrossToolchain { linker: PathBuf, sysroot: Option<PathBuf>, found_by: ToolchainProbe },
    DelegatedToLinuxEnvironment { runner: LinuxEnvironmentRunner },   // NixBuilder | Container | Wsl2
}

/// A capability the artefact lacks because of where it was built. Never silent: printed by
/// the build, compiled in (0006 D6.4's pattern), listed by `xtask doctor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildHole {
    ShortcutsNotBuilt { missing_tool: String },
    AppIconFromCommittedAssetsCar { inputs_hash: String },
    IdentityPackageUnsigned,
    NotNotarised,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolchainProbeFailure {      // every failed probe is printed, as 0004 D6 already rules
    pub probe: &'static str, pub looked_for: String, pub reason: String, pub remedy: String,
}

/// One linked file of a product, and what it is allowed to load.
#[derive(Debug, Clone, Copy)]
pub struct ProductBinary {
    pub cargo_package: &'static str,            // "archiver-kde", "diogenes-job"
    pub cargo_features: &'static [&'static str],
    pub installed_as: &'static str,             // "bin/diogenes", "libexec/diogenes-job"
    pub may_load: LinkedLibraryRule,            // checked on ELF NEEDED / Mach-O load commands / PE imports
}
```

```rust
// apps/archiver/macos/build.rs: the only place Swift is compiled.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") { return; }
    // diogenes-realise-macos has `links = "diogenes_intents_runtime"` and publishes where its
    // checked-in runtime and header are; Cargo hands that to direct dependents as DEP_* [C3].
    let runtime = SwiftIntentsRuntimeSource::from_dependency_metadata();
    let declarations =
        diogenes_idiom_macos::emit_app_intents_swift(&archiver_plans::MACOS_PLAN, &ARCHIVER);
    match diogenes_buildkit::swift::compile_static_library(&runtime, &declarations) {
        Ok(library) => library.emit_link_directives(),
        Err(absence) => absence.report_as_hole_or_fail(/* DIOGENES_REQUIRE=shortcuts => fail */),
    }
}
```

```
cargo xtask doctor                      this host's rows of the tier table, each probe, each hole
cargo xtask build|stage|verify|package <platform> [--arch A]
cargo xtask check                       dependency rules, platform-source allow-list, plan --check, linked closures
ruled and unchanged: plan, kde-vendor, kde-bindings, kde-check, stage-winappsdk, windows-identity,
                     verify-windows, bundle --require shortcuts
```

A degraded build says so in the form CLAUDE.md asks for:

```
warning: Shortcuts actions are not built for macos-aarch64 on this host (linux-x86_64).
  needed:  swiftc and appintentsmetadataprocessor, found through `xcrun` (Xcode)
  found:   no `xcrun` on PATH
  effect:  the bundle works; the app reports ShortcutsSupport::NotBuilt and says why in its log
  to get them: build on macOS with Xcode. Releases pass `--require shortcuts`, which makes this an error.
```

### Tiers to promise

| Host → target | Tier | Route | Evidence today |
|---|---|---|---|
| Linux → GNOME, KDE (same arch) | Native | Nix dev shell, or a distro's `-dev` packages | smoke tests built and screenshotted (dev-env §7, §10); 0004 measured 17 units via `cc` in 26 s |
| macOS → macOS | Native | Xcode | nothing run (0006 S1–S3 pending) |
| Windows → Windows | Native | MSVC build tools | nothing run (0005 W0 pending) |
| Linux → Windows (`*-pc-windows-gnullvm`) | CrossChecked | llvm-mingw, pinned by a `cross-windows` dev shell; `raw-dylib`, so no SDK import libraries | windows-rs CI cross-builds this way (`windows.md` §2.4); a gnullvm WinUI app *launching* is unknown until W0 |
| macOS → Windows | CrossChecked after one recorded run | the same llvm-mingw | none |
| Linux → macOS | CrossWithHoles | `rust-lld` + an SDK in `SDKROOT` (objc2's documented recipe, `macos.md` §7.1). The user fetches the SDK; we never redistribute it; its licence question is recorded, not answered | none. Holes: Shortcuts, notarisation; the icon comes from a committed `Assets.car`. Releases are Native only (0006 D6.4, until its Deferred 4 says otherwise) |
| Linux x86_64 → Linux aarch64 | Delegated (aarch64 builder or runner) | a true cross needs a pkg-config sysroot (GNOME) or a 0004 D6 manifest plus cross C++ (KDE) | unknown; not promised higher until run |
| macOS or Windows → GNOME, KDE | Delegated | `xtask` runs the Native build in the pinned Linux environment (Nix builder VM, container, WSL2) | `gnome.md` §5.2, `kde.md` §6.3: what works today is a Linux container or VM |
| Windows → macOS | Unsupported | — | the Linux recipe is untried there |

### Packaging

| Platform | Artefact | Notes |
|---|---|---|
| macOS | `Diogenes.app`, then a `.dmg` | `Info.plist` and sdef from `plans/macos/`; `Contents/Helpers/diogenes-job` signed before the app (0008); `codesign` and `notarytool` on a Mac. `rcodesign` only for off-Mac development bundles (last release 2024-11, `macos.md` §2.5) |
| Windows | the `Diogenes/` directory of 0005 D8, zipped; `identity/Diogenes.msix` in signed builds | an installer is not promised here; until one exists, registering identity is a documented command |
| KDE | install tree under `--prefix`/`--destdir`; a Nix package | directory names are ECM's (`DATAROOTDIR/kxmlgui5`, `…/applications`, `…/metainfo`, `LIBDIR/libexec` [K1]), asserted by a test against that table |
| GNOME | the same, and a Flatpak manifest on `org.gnome.Platform` | `buildsystem: simple` [F2] running `cargo xtask package gnome --prefix /app`, offline, sources from `flatpak-cargo-generator` [F3]. Sandbox posture is the GNOME frontend's question |

**Committed binaries** (0001 Deferred 5): commit a compiled artefact only when its compiler exists on fewer hosts than can build its consumer (`Assets.car`: `actool`, Xcode only), with the hash of its inputs beside it, checked on the host that has the tool. `gschemas.compiled` and `.mo` are made at stage time, never committed. **Codecs** (0007 Deferred 1): the floor stays pure Rust; a C codec crate is admitted when it passes the two cross rows in CI. The rule is the row, not a taste.

## Two worked examples

**1. Someone on a Linux machine adds "Test archive": an operation, an action, an automation verb.** They edit `archiver-definition` and run `cargo xtask plan --write`. All four plans change on that host; the diff is the review.

- *macOS.* `plans/macos/` gains an sdef command and an intent node. `cargo xtask build macos` cross-links; the binary's `build.rs` finds no `xcrun`, prints the warning above and compiles in `ShortcutsSupport::NotBuilt`; `xtask stage macos` assembles a development `.app`. On a Mac the same command emits the Swift declaration into `OUT_DIR`, `swiftc` rebuilds the static library, and `xtask bundle` runs the metadata processor before signing. (Nothing in this row has been run; seeing it needs the hosted runner.)
- *Windows.* `plans/windows/` gains a DISPID and an App Action entry. `cargo xtask build windows` targets gnullvm; 0005's tier 1 runs the classic-chrome exe under Wine and drives the verb through the automation server or its `--self-test` stand-in. The WinUI command bar is seen only on the runner (tier 2), and the commit says so.
- *KDE.* `plans/kde/diogenesui.rc` gains the action and its `version` goes up by one (0001 D6.4). No C++ recompiles: `wrappers.toml` is unchanged, so every stamp holds. `xtask stage kde` puts the `.rc` in `target/stage/kde-x86_64/share/kxmlgui5/diogenes/`; `xtask verify kde` runs `tools/headless-run --desktop kde` and looks for the action in `org.kde.KMainWindow.actions` and the screenshot.
- *GNOME.* The action should surface as a `GAction` (that frontend has no ruling yet). `xtask verify gnome` dumps `org.gtk.Actions.List` and the AT-SPI tree from a headless session, as the smoke test already does.

**2. Extracting a 40 GB archive: the worker binary and its closure.** 0008 runs this in `diogenes-job`; 0007 lets the KDE worker use KIO. So each platform ships two linked files with *different* permitted closures.

- *KDE.* `xtask build kde` runs Cargo twice: `-p archiver-kde`, then `-p diogenes-job --features kde-kio-archive`. The closure check reads the worker's ELF `NEEDED` list: `libQt6Core` and `libKF6KIOCore` allowed; `libQt6Widgets` or `libQt6Gui` an error naming the library and the `cargo tree -i` command that finds the edge. That is the failure the unification experiment predicts.
- *GNOME.* `-p diogenes-job`, no features. libarchive and gnome-autoar arrive by `dlopen` at run time (0007 D7) and must not appear in `NEEDED`. Staged at `libexec/diogenes-job`; in the Flatpak, `/app/libexec`.
- *macOS.* The worker goes to `Contents/Helpers/`; its Mach-O load commands are checked for AppKit; it is signed first so the app's seal covers it.
- *Windows.* `diogenes-job.exe` sits beside `diogenes.exe`; its PE imports are checked against an allow-list with no comctl32 and no UI DLL in it.

"No GUI toolkit linked" becomes a test that reads the artefact, on any host, in all three object formats.

## Costs, and why they are worth paying

1. **We own four packagers** (signing order, the identity package, ECM's directory names, a Flatpak manifest), and their bugs. Each is already specified by a ruling; no alternative owns more than one.
2. **`build.rs` discovery of KF6 is weaker than CMake's.** Only 4 `KF6*.pc` files exist in the shell, none for KXmlGui or KIO; the smoke test had to read CMake's file API to learn a link line; and link arguments such as rpaths do not propagate from a `-sys` crate to the binary (dev-env §7). 0004 D6 answers with a manifest the Nix shell writes and link names fixed in `wrappers.toml`; rpaths are the environment's job (the Nix linker wrapper adds them, dev-env §4). Bounded, and already accepted by 0004, which asks for its probe order to be re-examined against dev-env.
3. **Two ways to supply inputs** (not two builds: the Nix shell and the Nix package run the same `cargo xtask`). One seam: a sandboxed Nix *package* build cannot use rustup, so it takes a Nix-provided toolchain read from the same file (fenix's `fromToolchainFile`, dev-env §4; not set up).
4. **`xtask` must compile before anything happens,** even inside an offline Flatpak build; heavy tools (`codesign`, `swiftc`) are run, not linked. Distribution packagers meet `cargo xtask package --destdir`, not CMake or Meson, and will ask why.
5. **Cargo's unification and shared `target/`** need sharpening 4; the closure check is what catches a lapse.

## Objections

**O1. Meson: first-class cross files, real C++/Swift/Rust mixing, install and dist.** A cross file does describe a C toolchain better than environment variables, and the owner knows what Meson buys. But look at what it would be handed here. Rust: either experimental Cargo wraps with every `build.rs` hand-converted [M1][M2], including the two that 0001 and 0004 specify; or a `cargo build` custom target, which Meson's policy counts as mixing build systems: "even if a project using them works today there are no guarantees that it will work in any future version" [M3]. C++: units `cc` compiles once each (0004: 17 in 26 s). Swift: one file plus generated declarations. Install: the two Linux trees [M4]. We would keep Meson cross files *and* Cargo's target configuration for every row, and still write `xtask`. Revisit if hand-written non-Rust code outgrows 0004's counted supplement.

**O2. Nix only.** Nix has no native Windows support [N1], and 0005 W0 wants a native MSVC build on a Windows runner. 0006 D6.4 makes releases depend on Xcode found through `xcrun`, outside any store. The "second path" is the only path on two of four peer platforms. Embrace Nix fully where the proposition puts it: the Linux rows.

**O3. CMake/ECM for KDE, "native in the build too".** Ruled out by 0004 D2.2. On principle: the vision's test is what a long-time *user* can tell, and a user cannot observe the tool that made the install tree. Dev-env §7 built one KXmlGui window twice, driven by CMake + ECM and driven by Cargo (whose build script ran CMake only as compiler and probe): `cmp` found the screenshots identical. The install tree is checkable against ECM's own table [K1] and Ark's `CMakeLists.txt` [K2]. With no moc, `.ui` or `.kcfg` (0004), CMake would have nothing to do but call Cargo [CR].

**O4. One Linux binary choosing at run time.** It links both toolkits, or `dlopen`s one and is two artefacts anyway, plus a guess about the session. A Flatpak "must be built against a runtime" [F1]; the GNOME runtime "adds the libraries and components used by the GNOME platform" and the KDE one "adds Qt and KDE Frameworks" [F4], so one binary would bundle the other toolkit itself. The vision says two platforms; two binaries is that sentence, in the build.

**O5. "`xtask` becomes a bespoke build system."** The guard is sharpening 2: Cargo keeps the fine-grained graph; `xtask` steps are few, coarse, idempotent and stamped by input hash (0006 D6.5). Revisit if it ever needs a scheduler.

## What the judge is asked to rule

Cargo workspace plus `xtask` on top; non-Rust compilation in `build.rs` under sharpening 2; the layout and names above; `target/stage/` with one Cargo invocation per product binary and the linked-closure check; the packaging table; the tier table with `xtask doctor`; Nix for the Linux-hosted rows, rustup everywhere.

## Sources

- [M1] Meson, "Using Rust with Meson": <https://mesonbuild.com/Rust.html>
- [M2] Meson, wrap manual, "Cargo wraps": <https://mesonbuild.com/Wrap-dependency-system-manual.html>
- [M3] Meson, "policy on mixing multiple build systems in one build directory": <https://mesonbuild.com/Mixing-build-systems.html>
- [M4] Meson, "Creating OSX packages": <https://mesonbuild.com/Creating-OSX-packages.html>
- [L1] Loupe `src/meson.build`: <https://gitlab.gnome.org/GNOME/loupe/-/blob/main/src/meson.build>
- [CR] Corrosion README and usage ("`cargo build` invocation"): <https://github.com/corrosion-rs/corrosion>
- [C1] Cargo, unstable features (`-Z bindeps`, `--artifact-dir`, feature-unification): <https://doc.rust-lang.org/nightly/cargo/reference/unstable.html>
- [C2] Cargo, dependency resolution, "Features": <https://doc.rust-lang.org/nightly/cargo/reference/resolver.html>
- [C3] Cargo, build scripts, the `links` manifest key: <https://doc.rust-lang.org/nightly/cargo/reference/build-scripts.html>
- [X1] cargo-xtask: <https://github.com/matklad/cargo-xtask>
- [N1] Nix manual, supported platforms: <https://github.com/NixOS/nix/blob/master/doc/manual/source/installation/supported-platforms.md>
- [N2] Nixpkgs manual, Darwin platform notes: <https://github.com/NixOS/nixpkgs/blob/master/doc/stdenv/platform-notes.chapter.md>
- [F1] Flatpak, basic concepts, "Runtimes": <https://docs.flatpak.org/en/latest/basic-concepts.html>
- [F2] flatpak-builder manifest reference, `buildsystem`: <https://github.com/flatpak/flatpak-builder/blob/main/doc/flatpak-manifest.xml>
- [F3] flatpak-cargo-generator: <https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo>
- [F4] Flatpak, available runtimes: <https://docs.flatpak.org/en/latest/available-runtimes.html>
- [K1] ECM `KDEInstallDirs6`: <https://api.kde.org/ecm/kde-module/KDEInstallDirs6.html>
- [K2] Ark `CMakeLists.txt`: <https://invent.kde.org/utilities/ark/-/blob/master/CMakeLists.txt>
- In-tree: `docs/research/{windows,macos,kde,gnome,linux-dev-environment}.md` at the sections cited; decisions 0001–0008; `tools/smoke/`; commits 749a1cb, 9f1b6a9.
- Verified by experiment: feature unification across `-p` and `--workspace` (cargo 1.97.0), as described above.
