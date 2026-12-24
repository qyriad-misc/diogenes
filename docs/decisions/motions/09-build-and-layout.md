# Motion 09 — Repository layout, build orchestration and cross-compilation

## Question
One codebase, four frontends, platform-language shims (C++ for Qt, generated
Swift for App Intents), generated static artifacts, app bundles/packages for
four platforms, and the stretch goal of cross-compiling *from and to* each
platform. What drives the build, and how is the repository laid out? See the
cross-compilation sections of each platform research file and
`docs/research/linux-dev-environment.md`.

## Proposition
- **A Cargo workspace is the build's centre of gravity.** Crates, roughly:
  archive formats/backends; job engine; app domain logic; the app-independent
  UI abstraction; the app's central definition; one app-independent realiser
  per platform; one thin binary per platform (KDE and GNOME are separate
  binaries with separate dependency closures); an `xtask` crate.
- **`cargo xtask`** (plain Rust, no shell scripts) does everything Cargo does
  not: generate static artifacts from the central definition, assemble
  `.app` bundles / MSIX-or-zip / install trees, sign, run headless UI tests.
- **C++ and Swift are compiled from `build.rs`** of the crate that needs them,
  with toolchain/library discovery that fails with a precise message.
- **Nix is the reference environment and the cross-compilation matrix**
  (dev shells per target; toolchains and SDK sysroots pinned), but nothing
  *requires* Nix: on each platform, `cargo xtask` with that platform's normal
  toolchain works.
- Cross-compilation support is tiered and stated honestly: e.g. Windows and
  macOS targets from Linux are expected to work (xwin / SDK stubs); Linux
  GTK/Qt targets from macOS/Windows go through Nix or a container; what
  cannot be done off-platform (e.g. App Intents metadata) degrades with a
  clear message.

## Alternatives the opposition may champion
- **Meson as the top-level build** (first-class cross files, native handling
  of C++/Swift/Rust mixes, install/dist rules, wraps), with Cargo as a
  subordinate. The owner wrote the Meson migration of a large C++ project
  and knows what it buys.
- **Nix as the only supported build**, embracing it fully rather than keeping
  a second path alive.
- **CMake/ECM for the KDE frontend** (KDE's own build system, used the way
  KDE apps use it, with Corrosion pulling in Rust) and native build tools per
  platform — "be native in the build too".
- **A single binary on Linux** that selects GNOME or KDE at run time.
- A different crate decomposition.

## The judge must decide
The top-level build tool; where non-Rust compilation lives; the crate layout
(with names); the packaging story per platform; and the cross-compilation
tiers that will be promised.
