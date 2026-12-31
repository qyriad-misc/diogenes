# The Linux dev environment: Nix shell, headless sessions, and what did not work

As of **2026-12-24**. Everything tagged [ran] was run that day in the cloud
sandbox: Ubuntu 24.04, x86_64, 4 cores, 15 GB RAM, running as root, kernel
`6.18.44-fc` (Firecracker; no KVM, no `/dev/dri`, no `/dev/udmabuf`, no loadable
modules), Nix 2.35.4 with flakes, outbound HTTPS through a filtering proxy.
[read] means "read in the named source at the named version". Anything else
says how sure it is.

This is an operations note. What makes an application GNOME-native or
KDE-native is in `gnome.md` and `kde.md`; this file is about getting the two
toolkits onto a machine, building against them, and looking at the result
where there is no display.

## 0. How to use it

```sh
nix develop                      # the pinned shell (flake.lock)
nix-shell use-flake.nix -A devShell   # the same, without flakes
nix-shell                        # unlocked: whatever <nixpkgs> is
nix develop .#kde-floor          # the same shell with Qt 6.11, KDE's floor (platform-floors.md)

tools/smoke/run                  # rebuild both smoke tests, regenerate tools/smoke/out/

tools/headless-run --desktop gnome --screenshot out.png --a11y-dump out.txt -- ./my-gtk-app
tools/headless-run --desktop kde   --screenshot out.png --dbus-dump out.txt -- ./my-kde-app
tools/headless-run --desktop kde -- cargo test       # just an environment; exit status passes through
tools/headless-run --help
```

`tools/headless-run` and `tools/smoke/run` enter the shell themselves
(`nix develop -c`) when they are not already inside it, so they can be called
from anywhere. Inside the shell they start in about a second.

Several captures in one run:

```sh
tools/headless-run --desktop gnome --session-dir /tmp/s1 --keep-running -- ./app &
# wait for the line "headless-run: session /tmp/s1" on its stdout, then:
tools/headless-run --attach /tmp/s1 --screenshot a.png
tools/headless-run --attach /tmp/s1 -- gdbus call --session --dest org.example.App ...
tools/headless-run --attach /tmp/s1 -- gsettings set org.gnome.desktop.interface color-scheme prefer-dark
tools/headless-run --attach /tmp/s1 --settle-seconds 1 --screenshot b.png
tools/headless-run --stop /tmp/s1
```

The reference screenshots are `tools/smoke/out/gnome.png` and
`tools/smoke/out/kde.png` (checked in; the rest of `out/` is regenerated).

## 1. Versions obtained [ran]

From `nixos-unstable` at `23bf3288d87f` (committed 2026-12-16):

| Thing | Version | How read |
|---|---|---|
| GTK 4 | 4.24.1 | `pkg-config --modversion gtk4`; the smoke app prints the same at run time |
| libadwaita | 1.10.0 | `pkg-config --modversion libadwaita-1`; printed at run time |
| GLib | 2.90.1 | pkg-config |
| gnome-autoar | 0.5.2 | `pkg-config --modversion gnome-autoar-0` |
| libarchive | 3.8.10 | pkg-config |
| gsettings-desktop-schemas, adwaita-icon-theme, adwaita-fonts | 51.0 | store path names |
| xdg-desktop-portal / -gtk | 1.22.1 / 1.15.3 | store path names |
| at-spi2-core | 2.62.1 | `pkg-config --modversion atspi-2` |
| Qt | 6.12.1 | `qVersion()` printed by the smoke app |
| KDE Frameworks (incl. extra-cmake-modules, breeze-icons) | 6.33.0 | `KCOREADDONS_VERSION_STRING` printed by the smoke app; CMake "Found KF6 ... 6.33.0" |
| Breeze, plasma-integration | 6.8.4 | store path names |
| GCC / CMake / Ninja | 16.2.0 / 4.5.0 / 1.13.2 | `--version` |
| sway / grim | 1.12 / 1.5.0 | store path names |
| D-Bus | 1.16.4 | `dbus-daemon --version` |
| Python (pygobject, pyatspi) | 3.14.10 | `python3 --version` |
| rustup (Nixpkgs) | 1.29.3 | `rustup --version` |

From `nixos-26.05` at `d2459b10f99a` (committed 2026-12-21), used only for
the nested compositor (section 6.3): KWin 6.6.6 with Qt 6.11.3, Breeze 6.6.6,
breeze-icons 6.26.0 (`supportInformation` over D-Bus; store path names).

Rust: 1.97.0 from rustup, pinned by `rust-toolchain.toml` (section 4). Crates
the smoke tests resolved to: `gtk4` 0.11.5, `libadwaita` 0.9.2 (features
`v4_18` / `v1_7` compile, so the bindings accept these libraries), `cmake`
0.1.58, `serde_json` 1.0.157.

`nixos-26.11` (stable, `a70507a5bf7d`) was compared and has identical versions
of everything above except KDE Frameworks 6.32.0. Unstable was chosen for the
newer Frameworks; both are fully in `cache.nixos.org`. [ran: `nix eval` of the
`.version` of each package on both revisions]

## 2. What is where

| Path | Role |
|---|---|
| `flake.nix`, `flake.lock` | Lock two Nixpkgs revisions; expose `devShells.<system>.default`. Both inputs are `flake = false`: the flake only pins, evaluation is plain `import`. |
| `default.nix` | Unlocked entry point (`<nixpkgs>`; `nixos-26.05` tarball for the KWin pin). Evaluates to `{ devShell, kwinNestedPrefix }` until there is a package. |
| `shell.nix` | `(import ./default.nix args).devShell`, for `nix-shell`. |
| `use-flake.nix` | `default.nix` with the revisions from `flake.lock`, for non-flake commands. |
| `nix/devshell.nix` | The shell, callPackage-style. |
| `nix/kwin-nested.nix` | The old-KWin prefix, callPackage'd from the *older* package set. |
| `nix/nixpkgs-config.nix` | `allowAliases = false`, `checkMeta = true`. |
| `rust-toolchain.toml` | The Rust pin, for every host. |
| `tools/headless-run` | The session wrapper. |
| `tools/headless/a11y-dump.py`, `dbus-dump.py` | AT-SPI tree and session-bus dumps (PyGObject). |
| `tools/smoke/` | Environment smoke tests, clearly not product code. |
| `tools/sandbox/dev-node-watch.py` | Diagnostic for section 9. |

Not wired in: the owner's `qpkgs` (`stdlib.makePackage`, `clangLldStdenv`).
There is no package to make yet, and evaluating qpkgs needs the
`pipe-operators` experimental feature, which this sandbox's `nix.conf` does not
enable. `devshell.nix` takes `stdenv` as a parameter and uses
`mkShell.override { inherit stdenv; }`, so swapping the stdenv is one argument.
The Nix files use tabs and no `with`; they do not use `|>`.

## 3. Nix findings

**`github:` flake references cannot be *resolved* here, but can be *fetched*.**
`nix flake lock` asks `https://api.github.com/repos/.../commits/<ref>`, which
the proxy answers with 403. Fetching a locked revision goes to
`github.com/<owner>/<repo>/archive/<rev>.tar.gz` and works. So `flake.lock` was
written by hand: `git ls-remote https://github.com/NixOS/nixpkgs
refs/heads/nixos-unstable` for the revision, `nix flake prefetch --json
github:NixOS/nixpkgs/<rev>` for `narHash` and `lastModified`. Nix accepts the
result without rewriting it. To bump: repeat those two commands and edit the
`locked` block. [ran]

**`nix develop` takes its own bash from the flake registry, not from this
flake.** Because the `nixpkgs` input is `flake = false`, `nix develop` falls
back to the registry's `nixpkgs` for `bashInteractive` (seen as "unpacking
'https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst'" on first use).
That is one unpinned download of one package; it does not affect what is in
the shell. [ran] [I did not look for a way to turn it off.]

**The merged runtime prefix is what makes applications look right.** Under Nix
every KF6 module, theme, icon set and plugin is its own store path. Building
needs none of them to be merged: Nixpkgs' CMake hook exports
`NIXPKGS_CMAKE_PREFIX_PATH` and the pkg-config wrapper exports
`PKG_CONFIG_PATH`. Running does: Qt looks for plugins under each
`QT_PLUGIN_PATH` entry, KDE for `ui_standards.rc`, colour schemes and icon
themes under `XDG_DATA_DIRS`, D-Bus for service files likewise. Nixpkgs solves
this per package with `wrapQtAppsHook` / `wrapGAppsHook`; a dev shell has
nothing to wrap. `devshell.nix` builds one `buildEnv`
(`DIOGENES_RUNTIME_PREFIX`), the same thing a NixOS system profile is, and the
shell hook puts its `share`, `lib/qt-6/plugins`, `lib/qt-6/qml`,
`lib/girepository-1.0` and `etc/xdg` at the front of the respective variables.

**Nixpkgs' `dbus-daemon` wants `/etc/dbus-1/session.conf`,** which only NixOS
generates. `dbus-run-session` in the shell fails with "Failed to open
"/etc/dbus-1/session.conf"". Pass `--config-file=$DIOGENES_DBUS_SESSION_CONF`
(the stock file from the dbus package; it searches `XDG_DATA_DIRS` for
services). [ran] This also bites indirectly: Nixpkgs' `sway` wrapper runs
`dbus-run-session` when `DBUS_SESSION_BUS_ADDRESS` is unset, so the bus has to
exist before sway starts.

**Nixpkgs' default `bash` has no `compgen`** (non-interactive build, no
programmable completion). Scripts with `#!/usr/bin/env bash` run with that
bash inside the shell. [ran: `compgen: command not found` in an early version
of `headless-run`]

**`makeFontsConf` is not hermetic outside NixOS.** See section 5, fonts.

**OpenGL was never needed.** GTK is told to draw with cairo, Qt Widgets are
raster, sway composites with pixman, the nested KWin with QPainter. No Mesa
environment variables are set and nixGL is not used.

## 4. Rust toolchain

**Choice: rustup, with `rust-toolchain.toml` as the pin; the shell provides
`rustup` itself.** Reasons: the project has four host platforms and two of
them (Windows, macOS) will never see the Nix shell, so a Nix-only pin would
not be the pin; cross-compilation needs `std` for other targets, which rustup
installs with one line in the same file and Nixpkgs' `rustc` does not have
without building it; and the sandbox already ships rustup. On a machine with
rustup already on `PATH`, the shell's copy shadows it and shares `~/.rustup`;
that worked without incident. [ran] A pure-Nix alternative that reads the same
file is fenix's `fromToolchainFile`; not set up.

`1.97.0` is what the sandbox had as `stable`. Naming it exactly made rustup
download it again as a separate toolchain (15 s, 1.5 GB in `~/.rustup`). [ran]

**rust-lld breaks run-time library lookup under Nix.** Since Rust 1.90, rustc
on `x86_64-unknown-linux-gnu` links with its bundled `rust-lld`
(<https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable/>). It still
invokes `cc`, which in the shell is Nixpkgs' gcc wrapper, but passes
`-fuse-ld=lld` with its own linker directory, which bypasses Nixpkgs'
`ld` wrapper. That wrapper is what adds a `RUNPATH` entry for every store
library linked. Symptom [ran]: the first build of the GNOME smoke test
linked, then failed to start with `error while loading shared libraries:
libadwaita-1.so.0: cannot open shared object file`; `readelf -p .comment`
showed `Linker: LLD 22.1.6`, `readelf -d` showed no store paths in `RUNPATH`.

Fix, in the shell's environment:

```
CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-Clinker-features=-lld
```

(the opt-out the blog post names; documented at
<https://doc.rust-lang.org/rustc/codegen-options/index.html#linker-features>).
After it: 13 `RUNPATH` entries, `ldd` finds everything, the binary runs outside
the shell. [ran] Scoped to the host triple so cross targets are untouched.
Caveats: cargo ignores target rustflags when `RUSTFLAGS` is set (pass the flag
there too); changing it rebuilds everything; linking is GNU ld again, which is
slower. Not tried: a clang + lld stdenv (the owner's usual one), whose wrapped
lld should give both.

## 5. Every environment variable that mattered

Set by the shell (`nix/devshell.nix`), for building and for running by hand:

| Variable | Why |
|---|---|
| `NIXPKGS_CMAKE_PREFIX_PATH`, `PKG_CONFIG_PATH`, `QMAKE` (Nixpkgs hooks, not ours) | How CMake finds `KF6*Config.cmake` and Qt, how gtk4-rs' build scripts find GTK, how qmake-based tools find Qt. |
| `CARGO_TARGET_<host>_RUSTFLAGS=-Clinker-features=-lld` | Section 4. |
| `XDG_DATA_DIRS` ← runtime prefix `share` + `GSETTINGS_SCHEMAS_PATH` | Icon themes, colour schemes, `ui_standards.rc`, D-Bus services; GSettings schemas (Nixpkgs moves each package's schemas to `share/gsettings-schemas/<name>`, and glib's setup hook collects those in `GSETTINGS_SCHEMAS_PATH`). |
| `QT_PLUGIN_PATH`, `QML2_IMPORT_PATH` ← runtime prefix | Platform plugins (wayland, xcb), the Plasma platform theme, the Breeze style, KIO workers, image formats. Without it Qt reports style `fusion`. |
| `GI_TYPELIB_PATH` ← runtime prefix | `Atspi-2.0.typelib` for the dump scripts. |
| `XDG_CONFIG_DIRS` ← runtime prefix `etc/xdg` | KDE's system-level defaults. |
| `DIOGENES_*` | Store paths that `headless-run` composes a session from: `RUNTIME_PREFIX`, `GNOME_FONTS_CONF`, `KDE_FONTS_CONF`, `GDK_PIXBUF_MODULE_FILE`, `DBUS_SESSION_CONF`, `KWIN_NESTED_PREFIX`, `QT_LIBEXEC` (where `moc`, `rcc`, `uic` live; they are not on `PATH`, CMake finds them itself). `DIOGENES_DEVSHELL=1` marks the shell. |

Set by `tools/headless-run`, per session:

| Variable | Why | Evidence |
|---|---|---|
| `XDG_RUNTIME_DIR` (0700), `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` → session dir | Isolation. `HOME` is deliberately left alone: cargo and rustup live there. | [ran] |
| `DBUS_SESSION_BUS_ADDRESS` | Private bus, started with the explicit config file. | [ran] |
| `LANG=C.UTF-8` if unset or `C` | Qt: "Detected locale "C" ... Qt depends on a UTF-8 locale". | [ran] |
| `LANG=en_US.UTF-8`, with `LOCPATH` naming a locale the dev shell compiles (1.5 s, once) | GLib has every capital before the small letters in "C.UTF-8" (for GNOME since 2026-12-31, when names there began to stand as in Files). QLocale has the date "25 12 2026" for "C" and takes every format from the name of the locale. A `LANG` that is not "C" is kept: `LANG=de_DE.UTF-8 tools/headless-run …` | [ran] |
| `WLR_BACKENDS=headless`, `WLR_RENDERER=pixman`, `WLR_LIBINPUT_NO_DEVICES=1`, `WLR_HEADLESS_OUTPUTS=1` | sway without GPU, seat or input devices. Runs as root. | [ran] |
| `GSK_RENDERER=cairo` | GTK without GL. The `ngl`/`vulkan` renderers were not tried. | [ran] |
| `QT_QUICK_BACKEND=software`, `LIBGL_ALWAYS_SOFTWARE=1` | Precaution for Qt Quick; nothing here exercises it. | not verified |
| `QT_FORCE_STDERR_LOGGING=1` | Nixpkgs' Qt has journald support and logs there when stderr is not a terminal; KWin's log was empty until this was set. | [ran] |
| `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1` | Qt builds its AT-SPI tree only when a screen reader has announced itself. | [ran: with it and the a11y bus up, the tree is there] |
| `XDG_CURRENT_DESKTOP`, `XDG_SESSION_DESKTOP`, `XDG_SESSION_TYPE=wayland` | Desktop identity; for KDE it is what selects the `kde` platform theme. | [ran] |
| KDE: `KDE_FULL_SESSION=true`, `KDE_SESSION_VERSION=6`; `QT_QPA_PLATFORMTHEME` and `QT_STYLE_OVERRIDE` unset | As a Plasma session has them. Which of the first two Qt needs was not isolated (`kde.md` §6.2 has the same gap). | [ran, together] |
| `QT_QPA_PLATFORM=wayland`, `GDK_BACKEND=wayland`; `DISPLAY` unset | No silent fallback to an inherited X display. | [ran] |
| `FONTCONFIG_FILE` | Pinned fonts, below. | [ran] |
| GNOME: `GDK_PIXBUF_MODULE_FILE` | librsvg's loader cache, so SVG icons load through gdk-pixbuf. GTK 4.24 may no longer need it for symbolic icons; not tested without. | not isolated |
| GNOME: `GSETTINGS_BACKEND=keyfile` | No dconf daemon; settings live in `$XDG_CONFIG_HOME/glib-2.0/settings/keyfile`, are shared between processes, and `gsettings set` from `--attach` changes a running app. | [ran: live switch to dark and back] |
| GNOME: `XDG_DESKTOP_PORTAL_DIR`, `portals.conf` with `default=gtk` | The settings portal, section 6.2. | [ran] |
| KDE: `portals.conf` with `default=none` | Qt registers with the portal at startup, which activates it; the GTK backend answering in a KDE session would be wrong. | [ran] |
| `DIOGENES_HEADLESS_SESSION=<dir>` | The marker cleanup kills by. | [ran] |

Only for the nested KWin process (it is from another Nixpkgs): `QT_PLUGIN_PATH`,
`XDG_DATA_DIRS`, `XDG_CONFIG_DIRS` pointing into its own prefix,
`QML2_IMPORT_PATH` unset, its own `XDG_CONFIG_HOME`/`XDG_CACHE_HOME`,
`KWIN_COMPOSE=Q`, `QT_LOGGING_RULES=js.debug=true;kwin_scripting.debug=true`.

**Fonts.** GNOME: Adwaita Sans and Adwaita Mono (GNOME 48+), Cantarell, Noto
(serif and fallback), Noto Color Emoji. KDE: Noto Sans, Hack, Noto Color Emoji.
Nixpkgs' `makeFontsConf` was used first and looked fine, because the interface
fonts are requested by name. But outside NixOS it also searches
`/usr/share/fonts`, `/usr/local/share/fonts`, the Nix profiles, and includes the
host's `/etc/fonts/conf.d`; on this image `sans-serif` resolved to Inter and
`monospace` to DejaVu Sans Mono, 117 host font files were visible, and the
hinting rules were Ubuntu's. [ran: `fc-match`, `fc-list : file`] The shell now
writes its own file: pinned directories, fontconfig's own `conf.d`, and
explicit aliases for `sans-serif`, `sans`, `system-ui`, `serif`, `monospace`.
`fc-list` shows no font outside the store. Trap when testing: `fc-match
sans-serif` parses as family `sans` plus a style; write `fc-match 'sans\-serif'`.

## 6. The headless session

### 6.1 What was tried

| Candidate | Result | Notes |
|---|---|---|
| **sway 1.12, headless backend, pixman, + grim** | **Chosen.** Works as root, no GPU. | IPC (`swaymsg -t get_tree`) reports each window's rectangle, which is what makes a window-only screenshot possible; `output ... scale 2` gives real HiDPI rendering. [ran] |
| labwc 0.20.2, same backend, + grim | Works. | No way to ask for window geometry, so only whole-output screenshots. Dropped for that reason alone. [ran] |
| Xvfb + `xwd -root \| magick xwd:- out.png` | Works for both toolkits. | GTK on X11 without a compositing manager draws square corners and no shadow, and does not use the settings portal (it wants XSettings), so the window shows minimise and maximise buttons: not what GNOME looks like. KDE content renders the same as on Wayland, with no decoration (KWin's X11 session is gone: `kdePackages.kwin-x11` "was removed as it is EOL upstream" in this Nixpkgs). Xvfb, `xwd`, `xprop` are still in the shell for comparisons. [ran] |
| `kwin_wayland --virtual` (6.8.4) | **Does not composite here.** | Section 6.3. [ran] |
| `kwin_wayland` 6.8.4 nested in a wlroots compositor | Same failure. | "Configured compositor not supported by Platform", then nothing is drawn. [ran] |
| **`kwin_wayland` 6.6.6 nested in sway, `KWIN_COMPOSE=Q`** | **Works; used for KDE.** | Section 6.3. [ran] |
| weston 16 `--backend=headless` | Not pursued. | Starts with a "no-op renderer"; `weston-screenshooter` hung. A pixman renderer option probably exists; sway already worked. [ran, shallowly] |
| `QT_QPA_PLATFORM=offscreen` | Runs, but reports style `fusion`. | The offscreen platform did not load the Plasma platform theme by itself (`kde.md` §6.1 set `QT_QPA_PLATFORMTHEME=kde` explicitly). No outside screenshot possible. [ran] |
| `mutter --headless --virtual-monitor` | **Not tried.** | Mutter alone has no screenshot interface; that is gnome-shell's (`org.gnome.Shell.Screenshot`), which would have to run too. GNOME windows draw their own frame, so the compositor matters much less than on KDE. |

### 6.2 GNOME: the settings portal is not optional [read][ran]

GTK 4.24.1 on Wayland initialises its desktop settings in
`gdk/wayland/gdksettings-wayland.c`
(<https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gdk/wayland/gdksettings-wayland.c>,
read through the GitHub mirror `GNOME/gtk` at tag `4.24.1`; function
`gdk_wayland_display_init_settings`): it asks
`org.freedesktop.portal.Settings`, and if that fails it logs "Failed to use
Settings portal, falling back to defaults". There is no GSettings fallback in
that file any more; the table of `org.gnome.desktop.*` keys there is only used
to translate what the portal returns.

Consequence, seen [ran]: with the GSettings schemas installed and
`gsettings get org.gnome.desktop.wm.preferences button-layout` answering
`'appmenu:close'`, a libadwaita window on a compositor without a portal still
showed minimise, maximise and close, GTK's built-in default. With
`xdg-desktop-portal` and the GTK backend in the session, it shows the close
button only, as on GNOME, and `gsettings set ... color-scheme prefer-dark`
from another process switches the running window to the dark style.

So `headless-run --desktop gnome` puts `xdg-desktop-portal` and
`xdg-desktop-portal-gtk` on the bus (activated on first use; the bus's
activation environment is updated with `WAYLAND_DISPLAY` after sway is up,
because the GTK backend needs a display). GNOME itself uses
`xdg-desktop-portal-gnome`, which needs gnome-shell; the GTK backend serves
the same GSettings keys. [Not compared against a real GNOME session.]

### 6.3 KDE: KWin 6.8 needs a render device; KWin 6.6 does not [read][ran]

What happens with 6.8.4 in the sandbox: `kwin_wayland --virtual` starts,
clients connect and report platform `wayland`, D-Bus and AT-SPI work, but
`supportInformation` says "Compositing is not active", nothing is ever drawn,
and `org.kde.KWin.ScreenShot2.CaptureActiveWindow` crashes KWin with SIGSEGV in
`KWin::RenderDevice::eglContext()` called from
`ScreenShotManager::takeScreenShot` (gdb backtrace). `kde.md` §6.1 saw the same
crash and guessed at Mesa; the cause is more specific:

- `src/compositor.cpp` (v6.8.4), `attemptOpenGLCompositing`: no render device
  → "Found no render device!" (this is the line in KWin's log).
- `src/core/gpumanager.cpp`: render devices are DRM render nodes found through
  udev, plus one *software* device that is only created if `/dev/udmabuf`
  opens.
- `src/backends/virtual/virtual_backend.cpp` and
  `src/backends/wayland/wayland_backend.cpp`: `supportedCompositors()` returns
  OpenGL only.
- `src/plugins/screenshot/screenshot.cpp`: dereferences the primary device
  without a null check; hence the crash rather than an error.
- The QPainter backends (`virtual_qpainter_backend.cpp`,
  `wayland_qpainter_backend.cpp`) exist at tags v6.3.6, v6.4.5, v6.5.5,
  v6.6.5, v6.7.5 and are gone at v6.8.0. (Checked by HTTP status of
  `raw.githubusercontent.com/KDE/kwin/<tag>/src/backends/...`.)

The sandbox kernel has `# CONFIG_UDMABUF is not set` (`/proc/config.gz`), no
`/dev/dri`, and no module loading. So no KWin ≥ 6.8 can composite here,
whatever Mesa is installed. On a machine with a GPU or with udmabuf, 6.8
should work, and `ScreenShot2` (which needs
`KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1` for an unlisted caller) would be the
direct way to take screenshots; that path is **not verified** anywhere.

What works: KWin **6.6.6** from `nixos-26.05`, run *nested* as a Wayland
client of sway with `KWIN_COMPOSE=Q`. `supportInformation` then reports
"Compositing is active", `compositingMode: 4`, decoration plugin
`org.kde.breeze`. The application connects to KWin's socket and gets a real
Breeze title bar; grim screenshots sway's output. A compositor and its
clients share a protocol, not libraries, so KWin 6.6 / Qt 6.11 hosting an
application on Qt 6.12 / KF 6.33 is not a mismatch. What *is* borrowed from
the older release is the decoration's exact look (Breeze 6.6 rather than 6.8)
and KWin's behaviour. Details that cost time:

- The old KWin must not see the shell's `QT_PLUGIN_PATH` and `XDG_DATA_DIRS`
  (plugins for a newer Qt); it gets its own prefix (`nix/kwin-nested.nix`).
- With only kwin, breeze, breeze-icons, kdecoration, qtsvg and qtwayland in
  that prefix, KWin segfaulted at startup; adding frameworkintegration,
  plasma-integration, kconfig and kcoreaddons fixed it. Which one matters was
  not narrowed down.
- `--width`/`--height` are logical and multiplied by `--scale`. For HiDPI the
  sway output and KWin are given the same scale, so that KWin's buffers map
  1:1 to device pixels and its coordinates equal sway's.
- Window geometry: KWin has no non-interactive D-Bus call for it.
  `headless-run` loads a three-line KWin script
  (`org.kde.kwin.Scripting.loadScript`, then `run` on `/Scripting/Script<N>`)
  that `print()`s `workspace.activeWindow.frameGeometry`, and reads the line
  back from KWin's stderr (logging category `js`).
- Do not move the `nixpkgs-kwin-qpainter` input past 26.05 without checking
  that its KWin is still older than 6.8; `kwin-nested.nix` asserts it.

`--no-kwin` puts the KDE window directly on sway: content only, no title bar.
It is not meaningfully faster (5.4 s against 5.8 s for a full capture run).

### 6.4 Other things the session does, and why

- **The AT-SPI bus is started before the application** (one `GetAddress` call
  to `org.a11y.Bus`, which activates `at-spi-bus-launcher`). A real session
  starts it at login. Qt looks for it when the application starts and does not
  activate it: when the only thing that used to start it (the GTK portal
  backend, by accident) was removed from the KDE session, the Qt application
  vanished from the accessibility tree. [ran]
- **KDE dark mode needs the whole colour scheme in `kdeglobals`,** not just
  `ColorScheme=BreezeDark`. With only the name, the palette goes dark (the
  platform theme loads the named file) but the menu bar and toolbar text stay
  dark-on-dark: KColorScheme reads the colour groups from `kdeglobals` and
  falls back to Breeze Light where they are missing. `--dark` copies
  `BreezeDark.colors` into the session's `kdeglobals`, which is what System
  Settings does. [ran; the explanation is inferred from the symptom, I did not
  read the KColorScheme source]
- **`--size` is logical, screenshots are device pixels** (`--size 900x700
  --scale 2` gives an 1800x1400 output).
- **Cleanup kills by marker, not by process group.** Every process started in
  the session, including services the bus activated, inherits
  `DIOGENES_HEADLESS_SESSION=<dir>`; cleanup kills the processes whose
  `/proc/<pid>/environ` contains exactly that. (`grep -z` on the file, not a
  pipeline into `grep -q`: under `pipefail` the early exit of grep made the
  match look like a failure, and sessions leaked until that was fixed.)
- **Messages that are noise:** `qt.qpa.services: Failed to register with host
  portal ... App info not found` (no installed .desktop file);
  `qt.accessibility.atspi: ... does not implement "GetApplicationBusAddress"`;
  `Unsupported return type ... QPixmap in method "grab"` during a D-Bus dump
  (Qt's automatic export skipping methods it cannot marshal);
  `dbus-daemon: Failed to set fd limit to 65536`.

### 6.5 What the dumps look like

`--a11y-dump`: one line per accessible, `role "name" desc='…' keys='…' [states] (actions)
{interfaces} @x,y WxH`, at most 40 children per node by default. Both
100 000-row lists are capped that way: GTK's `GtkColumnView` exposes only
realised rows; Qt's `QTreeView` reports 299 963 children (one per cell).
`--dbus-dump`: every object path and non-standard interface of the bus names
owned by the command's process tree, with signatures. Smoke-test results: the
GTK app exports `org.gtk.Actions`, `org.gtk.Application`,
`org.freedesktop.Application` at `/org/example/DiogenesSmokeGnome` and
`org.gtk.Actions` per window; the KDE app exports `/MainApplication`,
`/diogenes_smoke_kde/MainWindow_1` (`org.kde.KMainWindow`-style interfaces
named after the app's domain) and one object per standard action. Driving
through D-Bus was checked once each way (`org.gtk.Actions.Activate extract`
printed the app's "activated" line). [ran]

Input injection (clicks, keys) was **not** set up. AT-SPI actions and D-Bus
actions work; pointer and keyboard events would need `swaymsg seat ... cursor`
or a virtual-pointer client, neither tried, and under the nested KWin they
would have to reach KWin's clients.

## 7. Qt 6 + KF6 from a cargo build script [ran]

`tools/smoke/kde` builds the same C++ twice: with CMake + ECM, and from
`build.rs` with a Rust `main` calling one `extern "C"` function. The two
binaries render pixel-identically (`cmp` on the screenshots).

The question was how a build script should discover Qt and KF6 when every
module is its own store path. Findings:

- **pkg-config is not enough.** Qt ships `.pc` files (77 in the shell). KDE
  Frameworks mostly do not: 4 `KF6*.pc` files exist among the modules in the
  shell (`pkg-config --list-all`), and none for KXmlGui, KIO, KConfigWidgets.
- **Hand-collecting include and lib directories is not robust.** Each KF6
  CMake target carries usage requirements (transitive libraries, definitions,
  include directories) that only CMake evaluates.
- **So let CMake resolve, and ask it what it decided.** `build.rs` writes
  CMake file-API queries (`codemodel-v2`, `toolchains-v1`;
  <https://cmake.org/cmake/help/latest/manual/cmake-file-api.7.html>) into the
  build directory, runs CMake through the `cmake` crate building only the
  static shim library, and reads back (a) the link command fragments of an
  ordinary executable target in the same `CMakeLists.txt` that links the shim,
  and (b) the C++ compiler's implicit link libraries. CMake finds everything
  through `NIXPKGS_CMAKE_PREFIX_PATH`, exactly as for a plain KDE project;
  `find_package(ECM)`, `find_package(KF6 ... COMPONENTS ...)`, AUTOMOC and
  AUTORCC behave as usual, and moc/rcc are found by Qt's own CMake files.
- Two things the link line does not say and the script adds: the C++ runtime
  (rustc drives the link, not `g++`; without `stdc++` the error is `undefined
  reference to symbol '_ZdlPvm@@CXXABI_1.3.9' ... DSO missing from command
  line`), and `+whole-archive` for the shim (Qt resource and meta-object
  registration objects are referenced by nobody). The shim also calls
  `Q_INIT_RESOURCE` explicitly.
- Fragments are translated to `rustc-link-search` + `rustc-link-lib` where
  they are libraries, because those propagate from a library crate to the
  final link and `rustc-link-arg` does not. `-Wl,-rpath,...` fragments go
  through `rustc-link-arg`, which only works because the smoke test is a
  single crate; a `-sys` style crate will need another way to hand them to the
  binary (under Nix the linker wrapper adds the store paths anyway, given
  section 4's flag).
- The `.rc` file is embedded with `qrc` at
  `:/kxmlgui5/<component>/<file>`, where KXmlGui looks before the disk, so
  nothing needs installing.

Not evaluated here: `cxx-qt-build` (finds Qt by running `qmake`; the shell
exports `QMAKE`) and the `cmake-package` crate that `cxx-kde-frameworks` uses;
`kde.md` §3 describes both. The file-API approach is independent of which
binding style the KDE frontend ends up with: it answers "what do I link",
not "how do I call it".

## 8. What did not work (summary)

1. `nix flake lock` / `nix flake update` with `github:` inputs: proxy returns
   403 for `api.github.com`. Lock by hand (section 3).
2. `dbus-run-session` from Nixpkgs without `--config-file` (section 3).
3. Running a rustup-built binary that links Nix libraries, until rust-lld was
   turned off (section 4).
4. `kwin_wayland` 6.8.4 in any mode: no compositing without a DRM node or
   udmabuf; crashes on screenshot (section 6.3).
5. `kwin_wayland` 6.8.4 with `KWIN_COMPOSE=Q`: QPainter backends removed.
6. KWin 6.6.6 with a minimal plugin prefix: segfault at startup (section 6.3).
7. A GNOME-looking window without a settings portal (section 6.2).
8. A Qt accessibility tree without the AT-SPI bus already running (section 6.4).
9. KDE dark mode from `ColorScheme=BreezeDark` alone (section 6.4).
10. `makeFontsConf` as a hermetic font set (section 5).
11. weston headless + `weston-screenshooter` in its default configuration.
12. `compgen` in Nixpkgs' non-interactive bash; `tr | grep -q` under
    `pipefail` (section 6.4).
13. Python: `Atspi.Action.get_name()` cannot be reached (an Action is also an
    Accessible, whose `get_name` shadows it); the deprecated
    `get_action_name()` is what works. `Gio.UnixFDList.append()` keeps its own
    duplicate of the descriptor open for the object's lifetime, so a reader
    waiting for end-of-file on the other end of a pipe never returns.

## 9. A hazard in the sandbox: `/dev/null` replaced by a regular file

Twice in the first half hour (18:54 and 18:57:28 UTC), `/dev/null` turned out
to be an ordinary file (`-rw-r--r-- root`). Everything runs as root here, so
nothing stops that. Effects: a cargo build died with a bare "No such file or
directory (os error 2)" (in the window where the node did not exist), and the
next Nix sandbox build failed with hundreds of "/dev/null: Permission denied"
(the build user cannot write a root-owned 0644 file). Repair:

```sh
mknod -m 666 /dev/null.new c 1 3 && mv -f /dev/null.new /dev/null
```

**Cause: not found.** Both times it happened within seconds of the start of a
from-scratch `cargo build` inside `nix develop`, once right after a Nix
sandbox build. Under `strace -f` (unlink/rename/execve) the same build made no
`/dev/null` call at all and did not break it; three more untraced from-scratch
builds and two forced Nix rebuilds did not reproduce it; and it did not recur
in the following ninety minutes of heavier use. Other agents were running
commands in the same VM at the time, so it may not have been this work at all.
`tools/sandbox/dev-node-watch.py` (fanotify on `/dev` plus the process
connector, logs the PID and command line of whoever creates or deletes a
device node) was left running for the rest of the session and saw nothing.
`tools/headless-run` warns when `/dev/null` is not a character device.

## 10. Time and disk [ran]

| Step | Time | Size |
|---|---|---|
| Cold `nix develop` (first version of the shell: 811 store paths) | 29 s | 900 MiB downloaded, 3.7 GiB unpacked |
| Adding the KWin 6.6 closure later | 16 s | about 1 GiB more |
| Dev shell closure now (`nix path-info -S`) | | 4.7 GiB, about 1 200 store paths |
| Both Nixpkgs source trees | 20 s each to fetch | about 0.5 GiB each in the store |
| `rustup toolchain install 1.97.0` | 15 s | 1.5 GB in `~/.rustup` |
| Warm `nix develop -c true` | 1.8 s | |
| GNOME smoke test, debug build from scratch | 60 to 90 s | 706 MB `target/` |
| KDE smoke test, CMake + cargo | about 20 s | 139 MB `target/` |
| `headless-run` with all three captures, called from outside the shell | 5.5 to 6.5 s, either desktop | of which about 2 s is entering the shell and 2 s is the default settle time |
| `tools/smoke/run`, everything already built | 30 s | |

Downloads used `--option http-connections 12`; no 429 or 503 from the proxy
was seen at that setting. The cold figure for the *current* shell in one go
was not measured; expect about 45 s.

## 11. Not done, not known

- No input injection (section 6.5).
- No run on a real GNOME or Plasma session to compare screenshots against.
- KWin ≥ 6.8 on a host with a GPU or udmabuf, and `ScreenShot2`: unverified.
- `aarch64-linux` is listed in the flake and never evaluated beyond
  `nix flake show`.
- `xdg-desktop-portal-kde`, `kio-extras` (the `archive:` KIO workers), Ark,
  File Roller, Nautilus are not in the shell. They are in the binary cache;
  add them to `kdeRuntime`/`gnomeRuntime` in `nix/devshell.nix` when the
  backend work needs them.
- The GNOME session has no gvfs and no dconf; file-chooser and trash
  behaviour will differ from a real session until that matters.

## 12. Pointer and keyboard input does work

As of 2026-12-25, same versions; corrects sections 6.5 and 11 ("No input injection"). Verified
by experiment, GNOME session only (sway): clicks on a row and on a column header of a GTK
window did what they do for a user.

- `swaymsg seat seat0 cursor set X Y` and `cursor press button1` report success and reach nobody: the
  headless seat has no devices ("capabilities": 0), so GTK has no pointer to hear from.
- A client of `zwlr_virtual_pointer_manager_v1` adds one. It must **stay connected**: the seat has a
  pointer for only as long as the client runs, and GTK needs a moment to notice it. What worked is
  some forty lines of Rust with `wayland-client` 0.31 and `wayland-protocols-wlr` 0.3: bind the
  manager, `create_virtual_pointer`, wait 300 ms, then `motion_absolute(time, x, y, 1280, 800)`,
  `frame`, `button(0x110, pressed)`, `frame`, …, with 60 ms and a round trip between. It is run with
  `headless-run --attach`; coordinates are of the output, and the screenshot's log line says where the
  window is. `wlrctl`, one command per process, was not tried for that reason.
- `wtype -s 60000 &` (it is in Nixpkgs) holds a virtual keyboard for a minute. Without a keyboard on
  the seat no window is active, and AT-SPI reports nothing as `focused`.

*It is checked in since 2026-12-26:* `tools/headless/pointer.py`, in Python and without a library, since the shell has no
binding for Wayland and seven messages are all that it takes. `--help` in its head says how.

**It works on KDE too**, which was not known (verified by experiment, 2026-12-26; KWin 6.6.6 inside sway 1.12, Qt 6.12.1): sway
passes the pointer on to the nested KWin, which takes it for a real one. So what was held to be impossible here is
not: KWin opens menus and the hamburger menu, headers sort, rows are selected, and a file is chosen in the file dialog
of either desktop and opened. `DIOGENES_HEADLESS_SWAY_DISPLAY` is the display to connect to, and not `WAYLAND_DISPLAY`.

- A client's new object ids must be consecutive. One that was skipped ends the connection with "invalid arguments for
  wl_display#1.sync", which names the wrong thing.
- **The keyboard works on KDE as well**, later the same day (verified by experiment, same versions):
  `tools/headless/keyboard.py`, for either desktop. The nested KWin takes the *numbers* of the keys and reads them
  with a map of its own, and `wtype` makes numbers up. With the kernel's numbers for a US keyboard, sent
  through `zwp_virtual_keyboard_v1`, these did in our app what they do for a person: Ctrl+Tab, Ctrl+N, Ctrl+O,
  Ctrl+W, Ctrl+Q, Escape and Return in a dialog, and a path typed into the file dialog. It was run on KDE only.
- A menu closes when the seat loses its pointer, that is when `pointer.py` ends. To photograph one, let that wait
  in the background and take the screenshot meanwhile.
- A drag was not tried on either.

### `verify kde` beside a compiler

As of 2026-12-27, KDE Frameworks 6.26.0 (`.#kde-floor`), by experiment. KDE's file dialog watches the folders above the one it shows, `/tmp` among them, and prints `kf.kio.widgets.kdirmodel: No node found for item that was just removed`
for a file that comes and goes there while it is open. A linker that runs anywhere on the machine makes such files (`/tmp/cc*.o`, `/tmp/cc*.res`). So two of three runs of `cargo xtask verify kde` said "139 pass, 1 differ", each time in another scenario of those that press Ctrl+E. With
`TMPDIR=/var/tmp/<a folder of one's own>` in front of `nix develop` the same commit gave 140 of 140. To falsify: link something in a loop beside `verify kde`, with and without `TMPDIR`.
