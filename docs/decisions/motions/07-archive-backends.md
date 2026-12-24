# Motion 07 — Archive backend abstraction, capability model and selection

## Question
VISION.md asks for native-Rust backends *and* platform archive facilities
(KArchive/KIO, gnome-autoar/libarchive, macOS libarchive/AppleArchive,
Windows facilities — see the "archive facilities" sections of each platform
research file), "intelligently select[ed] (or mix[ed]) … based on what's
actually available and working". What are the types?

## Proposition
- A **`Backend`** is a *provider* that can be probed: it reports, per format,
  a **capability set** (list, read-entry-random-access, read-stream-only,
  create, append, delete, update-in-place, encryption read/write, preserves:
  unix modes / symlinks / xattrs / resource forks / NTFS streams / timestamps
  precision / filename encodings) and a **health** result from an actual
  self-test, not from mere presence.
- Operations are expressed against narrow traits — **reader** (enumerate
  entries, open entry stream), **writer** (begin archive, add entry from
  stream, finish), **editor** (optional; in-place modification) — so a
  streaming-only tar backend and a random-access zip backend are both honest
  about what they are.
- A **planner** chooses, per *operation*, the backend whose capabilities fit
  best (so listing may use one backend and extraction another: "mixing"),
  using a scored preference that is **data, inspectable and overridable** by
  the user and by automation; every choice and every fallback is recorded and
  can be shown ("why was this backend used?").
- Native-Rust backends are always compiled in and are the floor; platform
  backends are optional, discovered at run time (dlopen / D-Bus / helper
  process), isolated so that a crash or hang in one cannot take down the app,
  and demoted when their self-test fails.
- Entry metadata is a **superset model with explicit unknowns**: paths are
  raw bytes plus a decoded form plus the encoding guess; anything a backend
  cannot report is "not reported", never a default.

## Alternatives the opposition may champion
- **libarchive everywhere as the one real backend** (it exists on all four
  platforms), with Rust-native code only where libarchive is weak; fewer
  moving parts, battle-tested.
- **A VFS-style abstraction** (archive as a mounted read/write filesystem
  tree with handles), which is how KIO and GVfs think, instead of
  reader/writer/editor.
- **No planner**: a fixed priority list per format; "intelligent selection"
  is over-engineering for a vehicle app.
- **Out-of-process for all backends**, native ones included, for uniform
  isolation and cancellation.

## The judge must decide
The trait set and capability vocabulary; how selection/mixing works and how
it is made inspectable; the isolation model for platform backends; and the
path/metadata model (Windows and macOS filename semantics included).
