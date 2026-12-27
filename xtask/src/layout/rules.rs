//! The dependency rules that are facts about crates, and the check that
//! holds the workspace to them (0009 D4.4; ARCHITECTURE.md, "Dependency
//! rules, and what enforces them").
//!
//! Each rule is one entry of `LAYOUT_RULES`: the rule in a sentence, the
//! decision it comes from, why it exists and what to do instead. A violation
//! prints all four with the edge or crate it found, because the person who
//! meets one has usually not read the ruling and needs to know which way to
//! go, not only that the way they went is closed.
//!
//! Three kinds of rule are *not* here, because they are not facts about
//! crates: what a pure crate's source may say (clippy's deny-lists, and the
//! `cfg` scan of `xtask plan --check`; 0001 D1.4), what a built artefact
//! links (the closure check; 0009 D7.4), and which module of a crate may
//! import what (0005 D9).
//!
//! WHAT THIS CHECK CANNOT SEE, so that nobody takes a pass for more than it
//! is:
//! - What a third-party crate is, unless its name is in GUI_CRATES: nothing in
//!   a manifest says that `gtk4` is a toolkit, so the known bindings are
//!   listed. One that is not listed, or that comes in through another crate, is
//!   seen only by the closure check, which reads what a built artefact links
//!   (0009 D7.4; roadmap M2.F).
//! - Most of what source says. It reads crate-level lint attributes, and
//!   scans named crates for re-exports (`pub use` of another crate's item),
//!   and the gallery for what it takes from `diogenes-job-proto`:
//!   textual scans, a floor and not a proof. A private `use` followed by a
//!   `pub use` of the imported name, or a lint turned off on one item, is
//!   not seen.
//! - Whether a crate's declared layer is true, beyond its name: the layer
//!   is pinned by name (`layer-as-ruled`), and a crate named for one thing
//!   that does another is a matter for review.

use std::collections::BTreeSet;
use std::fmt;

use super::graph::{CrateLayer, CratePlatform, DependencyEdge, DependencyKind, SourceFile, WorkspaceCrate, WorkspaceGraph};

/// One rule `layout --check` enforces.
#[derive(Debug)]
pub struct LayoutRule {
    /// A short name, stable across rewordings, for people and tests to refer to.
    pub id: &'static str,
    /// The rule, in a sentence.
    pub statement: &'static str,
    /// The decision and section that rules it, or a plain statement that none does.
    pub decision: &'static str,
    /// Why the rule exists: what breaks without it.
    pub because: &'static str,
    /// What to do instead of what was found.
    pub instead: &'static str,
    /// Each returned string is one thing found: it names the edge or the crate.
    find: fn(&WorkspaceGraph) -> Vec<String>,
}

/// One breach of one rule.
#[derive(Debug)]
pub struct LayoutViolation {
    pub rule: &'static LayoutRule,
    /// What was found, naming the edge or the crate.
    pub found: String,
}

impl fmt::Display for LayoutViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "rule `{}` ({})", self.rule.id, self.rule.decision)?;
        writeln!(f, "  the rule: {}", self.rule.statement)?;
        writeln!(f, "  found:    {}", self.found)?;
        writeln!(f, "  why:      {}", self.rule.because)?;
        write!(f, "  instead:  {}", self.rule.instead)
    }
}

/// Everything in the workspace that breaks a rule, in the rules' order.
pub fn violations(graph: &WorkspaceGraph) -> Vec<LayoutViolation> {
    LAYOUT_RULES
        .iter()
        .flat_map(|rule| (rule.find)(graph).into_iter().map(move |found| LayoutViolation { rule, found }))
        .collect()
}

/// Said in place of a decision where a rule makes one of the owner's
/// standing preferences mechanical and no ruling states it.
const NO_RULING: &str = "no ruling: one of CLAUDE.md's standing preferences, made mechanical by roadmap package M0.1";

pub static LAYOUT_RULES: &[LayoutRule] = &[
    LayoutRule {
        id: "crate-metadata",
        statement: "Every workspace crate says what it is: `[package.metadata.diogenes]` with a `layer` and a `platform`.",
        decision: "0009 D4.4",
        because: "Every other rule here reads a crate's role from that table, and `layout --report` tells shared code \
                  from per-platform code by it. A crate without one is held to nothing.",
        instead: "Add the table to the crate's Cargo.toml. ARCHITECTURE.md's crate table gives the layer; the platform \
                  is the one platform the code is written for, or `all`.",
        find: find_crates_without_a_role,
    },
    LayoutRule {
        id: "crate-location-and-name",
        statement: "Library crates are `crates/diogenes-<x>`; this app's crates are `apps/archiver/<x>`, named \
                    `archiver-<x>`; `plans/` (`archiver-plans`) and `xtask/` sit at the root.",
        decision: "0009 D4",
        because: "A crate's name says which side of the line between the library and the app it is on, and the rule \
                  that the library never depends on the app is checked by that name.",
        instead: "Move or rename the crate. A crate that belongs on neither side needs a ruling before it needs a directory.",
        find: find_crates_out_of_place,
    },
    LayoutRule {
        id: "layer-as-ruled",
        statement: "A crate's `layer` is the one ARCHITECTURE.md's crate table gives a crate of its name.",
        decision: "0009 D4.4; ARCHITECTURE.md \"Layout\" (the daggered layers are that file's assignments, G8)",
        because: "Most rules here apply by layer, and the layer is the crate's own word. Without this, relabelling a \
                  realiser `app` would lift the rules from it.",
        instead: "Give the crate the layer the table gives it. A new crate gets a row in ARCHITECTURE.md's table \
                  first, then one in RULED_LAYERS in xtask/src/layout/rules.rs.",
        find: find_layers_not_as_ruled,
    },
    LayoutRule {
        id: "lints-stated-once",
        statement: "Every crate takes its lint levels from the workspace: `[lints] workspace = true`.",
        decision: NO_RULING,
        because: "\"Every type implements `Debug`\" and the rest hold only where the lints that check them are on, and \
                  a crate that sets its own levels can turn them off without anyone seeing.",
        instead: "Write `[lints]` / `workspace = true` in the crate's Cargo.toml. Where one lint is wrong for one \
                  item, `#[expect(…, reason = \"…\")]` on that item says so where a reader will see it.",
        find: find_crates_with_their_own_lints,
    },
    LayoutRule {
        id: "crate-says-what-it-is-for",
        statement: "Every crate root opens with a `//!` comment saying what the crate is for and which decision defines it.",
        decision: NO_RULING,
        because: "A crate that states its purpose carries the test for whether a thing belongs in it; an empty or \
                  undocumented one invites whatever is nearest.",
        instead: "Write the crate-level doc comment: what the crate is for, the ruling that defines it, and what it \
                  must never do.",
        find: find_crates_that_do_not_say_what_they_are_for,
    },
    LayoutRule {
        id: "library-below-app",
        statement: "No `diogenes-*` crate depends on an `archiver-*` crate.",
        decision: "0009 D4.4",
        because: "The library is the experiment: it has to be able to become an application that is not this one. \
                  The KDE gallery is that test (0004 D7), and it cannot pass if the library reaches into the archiver.",
        instead: "Move what the library needs down into a `diogenes-*` crate, or have the app hand it in as a value. \
                  In a library test, use a toy definition rather than the archiver's.",
        find: find_library_depending_on_app,
    },
    LayoutRule {
        id: "ui-below-engine",
        statement: "No ui-pure, ui-toolkit or store crate, nor the KDE gallery, depends on an engine crate, except \
                    the five edges on the written allow-list; and every edge on that list exists.",
        decision: "0009 D4.4; 0012 E3",
        because: "The UI library is meant to serve applications that have no archives. Each edge into the engine \
                  puts that vocabulary into every realiser's closure; the gallery is the application with no \
                  archives, and stops being the test the day it depends on archive vocabulary. A permission no \
                  edge uses is one nobody is watching.",
        instead: "Carry what the UI needs as data through `diogenes-store`; a realiser names job types as \
                  `diogenes_store::job::…`. If the gallery's job view seems to need an archive type, that is the \
                  result of its test: see 0012 \"Deferred\" 1, and do not add the edge. A new edge needs a ruling, \
                  then a row with its reason in ALLOWED_UI_TO_ENGINE_EDGES in xtask/src/layout/rules.rs.",
        find: find_ui_depending_on_engine,
    },
    LayoutRule {
        id: "realiser-decides-nothing",
        statement: "A realiser (`diogenes-realise-*`) depends on no idiom crate and not on `diogenes-ui-hints`, and \
                    `diogenes-ui-model` does not re-export the hints.",
        decision: "0001 D4.4, D7",
        because: "A realiser that can name a rule table or a hint can branch on one, and then the checked-in plan is \
                  no longer the whole of what the platform shows. A re-export from the vocabulary, which every \
                  realiser depends on, would hand it the names by another door.",
        instead: "If a realiser seems to need a hint, the plan is missing a noun: add it to that platform's plan type \
                  in `diogenes-plan` and have the resolver fill it in. In `diogenes-ui-model`, use a hint type in a \
                  field or a signature without `pub use`-ing it.",
        find: find_realisers_that_could_decide,
    },
    LayoutRule {
        id: "shipped-binary-carries-no-idiom",
        statement: "No shipped binary reaches an idiom crate or `archiver-idiom` through normal dependencies.",
        decision: "0001 D4.4",
        because: "Idiom decisions are made once, ahead of time, and reviewed as a diff of `plans/`. A binary that \
                  links the rules could decide again at run time, where no reviewer sees it.",
        instead: "Read the resolved plan from `archiver-plans`. Only that crate's build script (the verifier) and \
                  `xtask` link the idiom crates and the overrides.",
        find: find_shipped_binaries_carrying_idiom,
    },
    LayoutRule {
        id: "xtask-can-always-regenerate",
        statement: "`xtask` does not depend on `archiver-plans`, directly or through anything it needs in order to build.",
        decision: "0001 D7",
        because: "`archiver-plans` refuses to build when a plan is stale, and `cargo xtask plan --write` is the \
                  repair. If xtask needed that crate, a stale plan could not be repaired.",
        instead: "Have xtask resolve the plan itself, from `archiver-definition`, `archiver-idiom` and the idiom \
                  crates; that is the value it writes or compares.",
        find: find_xtask_reaching_plans,
    },
    LayoutRule {
        id: "ruled-dependencies",
        statement: "A crate whose ruling lists what it may depend on depends on nothing else in the workspace; and \
                    where the ruling also closes its third-party list (std only; serde and std), on nothing else \
                    outside it, tests apart.",
        decision: "0001 D7; 0004 D2.3, D3; 0005 D9; 0007 A1; 0008 §2; 0012 \"The crates\", E2; \
                   0013 \"The engine's crate edges\"",
        because: "Those lists are what keep the vocabulary below the plans, the plans below the rules, a realiser \
                  to its plan, its store and its toolkit, the KDE toolkit free of everything of ours, the job \
                  vocabulary a view reads free of every archive type, and the data crates free of everything but \
                  data: all of theirs crosses a process boundary as bytes.",
        instead: "Depend on a listed crate, or move the type you need down into one. A test may use what it likes \
                  from outside the workspace: dev-dependencies on third-party crates are not counted. If the \
                  ruling's list is wrong, say so and have it amended; then change RULED_DEPENDENCIES in \
                  xtask/src/layout/rules.rs to match.",
        find: find_unruled_dependencies,
    },
    LayoutRule {
        id: "pure-crates",
        statement: "A pure crate (every ui-pure crate, and `diogenes-build-model`) depends only on pure workspace \
                    crates, has no build script and no target-specific dependency, and turns on the purity lints at \
                    its crate root without turning any of them off again there.",
        decision: "0001 D1.4; 0009 D4.4 (the build-script, target-table and lint-attribute facts are this check's \
                   reading of \"purity\" as a fact about a crate; no ruling lists them. What a pure crate's \
                   third-party dependencies do is not examined)",
        because: "A plan is resolved once, on whatever host, and checked in: it must come out the same everywhere. \
                  Anything that lets a pure crate observe the machine it runs on breaks that, and a platform that \
                  cannot be run here would be the last to show it.",
        instead: "Take whatever varies as a value (`Platform`, a parameter) from an impure caller; do I/O in the \
                  caller. The lint line is `#![deny(clippy::disallowed_methods, clippy::disallowed_types, \
                  clippy::disallowed_macros, clippy::iter_over_hash_type)]`; the deny-list it reads is the root \
                  clippy.toml. Where one use is right, `#[expect(…, reason = \"…\")]` on that item says so in place.",
        find: find_impurity,
    },
    LayoutRule {
        id: "engine-knows-no-toolkit-and-no-host",
        statement: "No engine crate, nor the worker, nor the Windows shell extension, depends on a ui-toolkit crate \
                    (one ruled exception: the KDE backend on the `core` units of `diogenes-kde-qt6c-sys`); and the \
                    job engine does not depend on the job host.",
        decision: "0008 §2; 0005 D8–D9; 0007 A2 and 0004 D2.8 for the exception",
        because: "A job runs by default in a worker process that links no GUI library, so that a crashed backend \
                  cannot take a window with it and a job can run with no session at all. The shell extension is \
                  loaded into File Explorer and must bring no toolkit there.",
        instead: "Give the engine what it needs from a host or a frontend as an argument or as data in \
                  `diogenes-job-proto`. This sees our own crates only; a third-party toolkit is caught by the \
                  closure check on the built worker (0009 D7.4).",
        find: find_toolkit_or_host_below_the_engine,
    },
    LayoutRule {
        id: "gui-bindings-in-toolkit-crates-only",
        statement: "Only a ui-toolkit crate, and a product binary for one platform, depends on somebody else's \
                    binding of a GUI toolkit (GUI_CRATES).",
        decision: "0001 D7; 0003 D2.6; 0008 §2; 0009 D4.4 (the list of names is this check's; 0023 item 3)",
        because: "The rules above see our own crates. An engine crate that declares `gtk4` breaks none of them, puts \
                  a toolkit into the worker, and into every other platform's build, all the same.",
        instead: "Put what needs the toolkit into that platform's `diogenes-realise-*`, and hand the caller a value. \
                  Libraries that have no windows, such as `glib` and `gio`, are not on the list.",
        find: find_gui_bindings_out_of_place,
    },
    LayoutRule {
        id: "engine-layer-re-exports-nothing",
        statement: "No `pub use` of another workspace crate's item in `diogenes-job-model`, `-archive-model`, \
                    `-job-proto`, `-archive`, `-archive-candidates`, `-job-engine` or `-job-host`.",
        decision: "0012 E1",
        because: "A re-export lets a crate use what `cargo metadata` shows no edge to, and then every rule here \
                  that reads edges is blind to it. A crate that names a type depends on the crate that declares it.",
        instead: "Depend on the declaring crate and name the type from there. A `pub use` of the crate's own \
                  modules is its own business.",
        find: find_engine_layer_reexports,
    },
    LayoutRule {
        id: "store-hands-on-job-model-only",
        statement: "The store's only `pub use` of engine-layer items is `src/job.rs`, every statement of which is \
                    `pub use diogenes_job_model::…;`; and `src/job_view.rs` (which declares `StoreJobState` and \
                    `StoreJobEnding`) and the declaration of `PromptQuestion` name neither `diogenes_job_proto` nor \
                    `diogenes_archive_model`.",
        decision: "0012 E4, E5",
        because: "What a realiser is handed about a job must be made of job-model, ui-model and store types only, \
                  or archive vocabulary reaches every realiser, and the gallery, through the store's own types.",
        instead: "Re-export job-model items in `src/job.rs` and nothing of the engine's anywhere else. Where a \
                  view type seems to need a proto or archive type, give it a presentation-shaped job-model type \
                  (0012 C5.2) and have `update` do the translating.",
        find: find_store_handing_on_more_than_job_model,
    },
    LayoutRule {
        id: "gallery-names-two-of-job-proto",
        statement: "The sources of `diogenes-kde-gallery` name `JobEvent` and `JobObserver` of `diogenes-job-proto`, \
                    and nothing else of it.",
        decision: "0052 section 4; 0012 C5.5",
        because: "The gallery is the application without archives, and is there to show that a job can be shown, and \
                  can end in every way, without a word about them. `diogenes-job-proto` names archive types in most \
                  of what it has, and the first fact of an archive's to get into every application's jobs came in \
                  through it, by a `Default` that named no archive.",
        instead: "What any application must be able to say of a job belongs in `diogenes-job-model`, where a field of \
                  an archive's type does not compile; what only an archive's job learns belongs in \
                  `ArchiveJobReport`, which the gallery never sees. If neither will do, the remedy is what is left \
                  of \"Deferred\" 1 in 0012: the stream of events in two parts.",
        find: find_gallery_naming_more_of_job_proto,
    },
    LayoutRule {
        id: "application-held-to-the-store-s-lists",
        statement: "`apps/archiver/core/clippy.toml` is a copy of `crates/diogenes-store/clippy.toml`, and \
                    `apps/archiver/core/src/application.rs` turns that list's lints on for itself.",
        decision: "0011 D8.5",
        because: "The app's `application` module runs inside the store's `update`, on the UI thread and inside \
                  its budget: a blocking call there freezes a window exactly as one in the store would. Clippy \
                  reads one clippy.toml per crate, so the app needs its own, and a copy drifts unless compared.",
        instead: "Edit crates/diogenes-store/clippy.toml and copy it over apps/archiver/core/clippy.toml. The \
                  module begins `#![deny(clippy::disallowed_methods, clippy::disallowed_types)]`; the crate's \
                  effect wiring, which may block, lives outside that module.",
        find: find_application_outside_the_store_s_lists,
    },
    LayoutRule {
        id: "store-is-platform-free",
        statement: "`diogenes-store` has no target-specific dependency, depends on no crate written for one \
                    platform, and turns on its deny-list lints at its crate root without turning any of them off \
                    again there.",
        decision: "0003 D2.6",
        because: "The store's scale test runs once, on Linux, and stands for all four frontends; that holds only if \
                  the store is the same code everywhere. And it runs on the UI thread, which a blocking call freezes.",
        instead: "What differs by platform belongs in that platform's realiser, behind the waker, sink and adapter \
                  the store already takes. The lint line is `#![deny(clippy::disallowed_methods, \
                  clippy::disallowed_types)]`; the deny-list it reads is crates/diogenes-store/clippy.toml.",
        find: find_platform_in_the_store,
    },
    LayoutRule {
        id: "platform-consistency",
        statement: "A crate for one platform depends only on crates for that platform or for all. A crate for all \
                    platforms depends on a crate for one only where that cannot put one platform's code into \
                    another's build: the crate is ui-pure; or it is for macOS or Windows and the edge is gated to \
                    that OS; or the edge is one of the written Linux edges, gated to Linux.",
        decision: "0009 D4.4 (\"a crate's `platform` matches the platforms of everything it links\"; which edges \
                   from an `all` crate count as matching is not fixed by a ruling, though 0009 D4.3 and 0001 D7 \
                   require such edges)",
        because: "The four products are separate closures. GTK in the KDE build, or a Windows backend compiled on \
                  macOS, is the mistake this catches before a linker does. KDE and GNOME share an OS, so no `cfg` \
                  can tell them apart, and each edge from shared code to one of them is written down with its ruling.",
        instead: "Depend on the crate for your own platform. From a crate for all platforms: for macOS or Windows, \
                  put the edge under `[target.'cfg(target_os = \"…\")'.dependencies]`; for KDE or GNOME, get the \
                  edge ruled and add it to RULED_LINUX_PLATFORM_EDGES in xtask/src/layout/rules.rs.",
        find: find_platform_mismatches,
    },
    LayoutRule {
        id: "empty-on-the-wrong-os",
        statement: "A ui-toolkit crate carries `#![cfg(target_os = \"…\")]` for its platform's OS at its crate root, \
                    and declares its third-party dependencies for that OS only: elsewhere it is empty and needs \
                    nothing installed.",
        decision: "0009 D4.5 (that the dependencies are gated too is this check's reading of \"empty elsewhere\"; \
                   the ruling states the attribute)",
        because: "An editor's whole-workspace check has to be clean on any host, and a product binary built for the \
                  wrong OS still compiles its realiser in order to say so. A toolkit's `-sys` crate that runs \
                  pkg-config on a host without that toolkit breaks both.",
        instead: "Put the attribute at the crate root, below the crate's doc comment, and the toolkit under \
                  `[target.'cfg(target_os = \"…\")'.dependencies]` for the same OS.",
        find: find_toolkit_crates_not_empty_elsewhere,
    },
    LayoutRule {
        id: "default-members",
        statement: "The workspace's default-members are exactly the ui-pure, store, engine and build crates \
                    (`xtask` among them), except an engine crate that links a platform library; and, of the app \
                    layer, `archiver-core` alone, by name.",
        decision: "0009 D4.6; 0013 \"Where the app's scale session runs\"",
        because: "A bare `cargo test` is the suite that runs on every host with nothing but rustup. A crate left \
                  out of it is tested nowhere by default; a crate in it that needs a platform SDK breaks it for \
                  everyone who lacks that SDK. `archiver-core` needs none, and its scripted session over 10⁶ \
                  entries guards against O(n) app code, whose author will run a bare `cargo test`.",
        instead: "Edit `default-members` in the root Cargo.toml. If an engine crate links a platform library, also \
                  list it with its reason in ENGINE_CRATES_THAT_LINK_A_PLATFORM_LIBRARY in xtask/src/layout/rules.rs. \
                  If `archiver-core` has come to need a toolkit or a system library, remove that dependency, not \
                  the crate from the list (0013). Another app crate needs a ruling, then a row in \
                  APP_CRATES_IN_THE_BARE_SUITE there.",
        find: find_default_member_mismatches,
    },
];

/// An edge from the UI side into the engine that a ruling permits.
#[derive(Debug)]
pub struct AllowedUiToEngineEdge {
    pub from: &'static str,
    pub to: &'static str,
    pub decision: &'static str,
    pub reason: &'static str,
}

/// The written allow-list of 0009 D4.4, as 0012 E3 fixes it: five edges,
/// each with its reason beside it. `layout --report` prints it, so that what
/// the UI library is allowed to know of the engine stays in view.
pub static ALLOWED_UI_TO_ENGINE_EDGES: &[AllowedUiToEngineEdge] = &[
    AllowedUiToEngineEdge {
        from: "diogenes-store",
        to: "diogenes-job-model",
        decision: "0012 E3",
        reason: "the job vocabulary views read; it names no archive type.",
    },
    AllowedUiToEngineEdge {
        from: "diogenes-store",
        to: "diogenes-job-proto",
        decision: "0012 E3; 0003 D3, D4.5",
        reason: "`Message` carries `JobEvent` and `ArchiveJobEnding`, and the store provides the one `JobObserver`.",
    },
    AllowedUiToEngineEdge {
        from: "diogenes-store",
        to: "diogenes-archive-model",
        decision: "0012 E3; 0003 A14; 0007 D2, D5, D6",
        reason: "`EntryRef`, `EntryRecord`, `ArchiveSessionFacts`, the seal, `BackendResolution`. The store is not \
                 archive-free and 0012 does not pretend it is; this is the first edge to try to delete (0012, \
                 \"Motion 11\").",
    },
    AllowedUiToEngineEdge {
        from: "diogenes-kde-gallery",
        to: "diogenes-job-model",
        decision: "0012 E3, C5.5",
        reason: "the gallery has no engine and plays the job host itself.",
    },
    AllowedUiToEngineEdge {
        from: "diogenes-kde-gallery",
        to: "diogenes-job-proto",
        decision: "0012 E3, C5.5",
        reason: "the gallery has no engine and plays the job host itself: `JobEvent` and `JobObserver`, and nothing else (0052).",
    },
];

/// The crates 0012 E1 names: the engine layer's data, trait, candidate,
/// engine and host crates. (Not the backends, and not the worker binary.)
const ENGINE_LAYER_CRATES_THAT_RE_EXPORT_NOTHING: &[&str] = &[
    "diogenes-job-model",
    "diogenes-archive-model",
    "diogenes-job-proto",
    "diogenes-archive",
    "diogenes-archive-candidates",
    "diogenes-job-engine",
    "diogenes-job-host",
];

/// A crate whose ruling closes the list of workspace crates it may depend on.
/// A name ending in `*` stands for every crate with that prefix.
#[derive(Debug)]
struct RuledDependencies {
    of: &'static str,
    /// In any dependency table.
    may_depend_on: &'static [&'static str],
    /// As build-dependencies only, in addition.
    build_only: &'static [&'static str],
    /// The third-party crates it may depend on outside tests, where the
    /// ruling closes that list too ("std", "serde + std"); `None` where the
    /// ruling says nothing of them.
    third_party: Option<&'static [&'static str]>,
    decision: &'static str,
}

const THE_VOCABULARY_THE_PLAN_AND_THE_STORE: &[&str] = &["diogenes-ui-model", "diogenes-plan", "diogenes-store"];

/// 0001 D7's table, for the crates whose "may depend on" is a closed list;
/// 0004 D2.3 and D3 for the KDE realiser and toolkit; 0012's list for the
/// engine layer and the store. The first row that fits a crate is its row,
/// so a named crate stands before the pattern it also fits.
///
/// A realiser's list ends in "the toolkit". For GNOME and macOS that is
/// third-party; for KDE it is `diogenes-kde-toolkit` and not the `-sys`
/// crate beneath it (0004 D2.3). For Windows it is our two Windows binding
/// crates: that the realiser may use `diogenes-automation-com` is not fixed
/// by a ruling (0005 D9 gives the crates, not who links them).
///
/// Not here: the app's binaries, the gallery and `xtask`, whose lists grew in
/// later rulings or end in words ("its KDE crates") and are held by the rules
/// about idiom, plans, platform and the engine.
const RULED_DEPENDENCIES: &[RuledDependencies] = &[
    RuledDependencies { of: "diogenes-ui-hints", may_depend_on: &[], build_only: &[], third_party: Some(&[]), decision: "0001 D7" },
    RuledDependencies {
        of: "diogenes-ui-model",
        may_depend_on: &["diogenes-ui-hints"],
        build_only: &[],
        third_party: None,
        decision: "0001 D7",
    },
    RuledDependencies { of: "diogenes-plan", may_depend_on: &["diogenes-ui-model"], build_only: &[], third_party: None, decision: "0001 D7" },
    RuledDependencies {
        of: "diogenes-idiom-*",
        may_depend_on: &["diogenes-ui-model", "diogenes-ui-hints", "diogenes-plan"],
        build_only: &[],
        third_party: None,
        decision: "0001 D7",
    },
    RuledDependencies {
        of: "diogenes-realise-kde",
        may_depend_on: &["diogenes-ui-model", "diogenes-plan", "diogenes-store", "diogenes-kde-toolkit"],
        build_only: &[],
        third_party: None,
        decision: "0001 D7; 0004 D2.3",
    },
    RuledDependencies {
        of: "diogenes-realise-windows",
        may_depend_on: &["diogenes-ui-model", "diogenes-plan", "diogenes-store", "diogenes-winui-sys", "diogenes-automation-com"],
        build_only: &[],
        third_party: None,
        decision: "0001 D7; 0005 D9",
    },
    RuledDependencies {
        of: "diogenes-realise-*",
        may_depend_on: THE_VOCABULARY_THE_PLAN_AND_THE_STORE,
        build_only: &[],
        third_party: None,
        decision: "0001 D7",
    },
    RuledDependencies {
        of: "archiver-definition",
        may_depend_on: &["diogenes-ui-model", "diogenes-ui-hints"],
        build_only: &[],
        third_party: None,
        decision: "0001 D7",
    },
    RuledDependencies {
        of: "archiver-idiom",
        may_depend_on: &["archiver-definition", "diogenes-idiom-*"],
        build_only: &[],
        third_party: None,
        decision: "0001 D7",
    },
    RuledDependencies {
        of: "archiver-plans",
        may_depend_on: &["diogenes-plan", "diogenes-ui-model"],
        build_only: &["archiver-definition", "archiver-idiom", "diogenes-idiom-*"],
        third_party: None,
        decision: "0001 D7",
    },
    RuledDependencies {
        of: "diogenes-kde-toolkit",
        may_depend_on: &["diogenes-kde-qt6c-sys"],
        build_only: &[],
        third_party: None,
        decision: "0004 D3",
    },
    // 0012, "The crates": "each crate declares every edge whose items it
    // names, so the list is complete". The rows below are that list, as 0013
    // ("The engine's crate edges") widens it: 0012 E1 outranks the list, so
    // an engine-layer crate or `diogenes-job` may depend on any of the three
    // data crates (job-model, archive-model, job-proto) whose types it names.
    // That is permission, not a requirement, and the data crates' own order
    // stands: the first three rows are not widened.
    RuledDependencies { of: "diogenes-job-model", may_depend_on: &[], build_only: &[], third_party: Some(&["serde"]), decision: "0012 E2" },
    RuledDependencies {
        of: "diogenes-archive-model",
        may_depend_on: &["diogenes-job-model"],
        build_only: &[],
        third_party: Some(&["serde"]),
        decision: "0007 A1; 0012 C1",
    },
    RuledDependencies {
        of: "diogenes-job-proto",
        may_depend_on: &["diogenes-job-model", "diogenes-archive-model"],
        build_only: &[],
        third_party: Some(&["serde"]),
        decision: "0008 §2; 0012 \"The crates\"",
    },
    RuledDependencies {
        of: "diogenes-archive",
        may_depend_on: &["diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\"",
    },
    // "→ archive (and the data crates it names)"; the KDE backend's edge to
    // the raw binding's `core` units is 0007 A2's.
    RuledDependencies {
        of: "diogenes-backend-kde-kio-archive",
        may_depend_on: &["diogenes-archive", "diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto", "diogenes-kde-qt6c-sys"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\"; 0007 A2",
    },
    RuledDependencies {
        of: "diogenes-backend-*",
        may_depend_on: &["diogenes-archive", "diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\"",
    },
    RuledDependencies {
        of: "diogenes-archive-candidates",
        may_depend_on: &["diogenes-archive", "diogenes-backend-*", "diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\", C3; 0013 \"The engine's crate edges\"",
    },
    RuledDependencies {
        of: "diogenes-job-engine",
        may_depend_on: &["diogenes-archive", "diogenes-archive-candidates", "diogenes-job-proto", "diogenes-job-model", "diogenes-archive-model"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\"",
    },
    RuledDependencies {
        of: "diogenes-job-host",
        may_depend_on: &["diogenes-job-engine", "diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto"],
        build_only: &[],
        third_party: None,
        decision: "0008 §2; 0012 \"The crates\"; 0013 \"The engine's crate edges\"",
    },
    RuledDependencies {
        of: "diogenes-job",
        may_depend_on: &["diogenes-job-engine", "diogenes-archive-candidates", "diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\"; 0013 \"The engine's crate edges\"",
    },
    RuledDependencies {
        of: "diogenes-store",
        may_depend_on: &["diogenes-ui-model", "diogenes-job-model", "diogenes-job-proto", "diogenes-archive-model"],
        build_only: &[],
        third_party: None,
        decision: "0012 \"The crates\", E3",
    },
];

/// The layer ARCHITECTURE.md's crate table gives each crate, by name, with
/// the two crates 0012 adds (both `engine`). The
/// first matching row is the crate's; a name ending in `*` stands for every
/// crate with that prefix. A crate matching no row is not in the table.
const RULED_LAYERS: &[(&str, CrateLayer)] = &[
    ("diogenes-ui-hints", CrateLayer::UiPure),
    ("diogenes-ui-model", CrateLayer::UiPure),
    ("diogenes-plan", CrateLayer::UiPure),
    ("diogenes-idiom-*", CrateLayer::UiPure),
    ("diogenes-store", CrateLayer::Store),
    ("diogenes-realise-*", CrateLayer::UiToolkit),
    ("diogenes-kde-qt6c-sys", CrateLayer::UiToolkit),
    ("diogenes-kde-toolkit", CrateLayer::UiToolkit),
    ("diogenes-kde-gallery", CrateLayer::ProductBinary),
    ("diogenes-winui-sys", CrateLayer::UiToolkit),
    ("diogenes-automation-com", CrateLayer::UiToolkit),
    ("diogenes-shellext-windows", CrateLayer::ProductBinary),
    ("diogenes-job-model", CrateLayer::Engine),
    ("diogenes-archive-model", CrateLayer::Engine),
    ("diogenes-archive", CrateLayer::Engine),
    ("diogenes-archive-candidates", CrateLayer::Engine),
    ("diogenes-backend-*", CrateLayer::Engine),
    ("diogenes-job-proto", CrateLayer::Engine),
    ("diogenes-job-engine", CrateLayer::Engine),
    ("diogenes-job-host", CrateLayer::Engine),
    ("diogenes-job", CrateLayer::ProductBinary),
    ("diogenes-build-model", CrateLayer::Build),
    ("diogenes-buildkit", CrateLayer::Build),
    ("archiver-definition", CrateLayer::UiPure),
    ("archiver-idiom", CrateLayer::UiPure),
    ("archiver-plans", CrateLayer::App),
    ("archiver-core", CrateLayer::App),
    ("archiver-macos", CrateLayer::ProductBinary),
    ("archiver-windows", CrateLayer::ProductBinary),
    ("archiver-kde", CrateLayer::ProductBinary),
    ("archiver-gnome", CrateLayer::ProductBinary),
    ("xtask", CrateLayer::Build),
];

/// An edge from a crate for all platforms to a crate for KDE or for GNOME
/// that a ruling requires. The two share an OS, so a `cfg` cannot say which
/// product an edge is for, and each such edge is written here instead.
#[derive(Debug)]
struct RuledLinuxPlatformEdge {
    from: &'static str,
    to: &'static str,
    /// Whether a Cargo feature must turn the edge on.
    behind_a_feature: bool,
    decision: &'static str,
}

const RULED_LINUX_PLATFORM_EDGES: &[RuledLinuxPlatformEdge] = &[
    // "the `dlopen` backends (`libarchive`, `gnome-autoar`) on every Linux
    // build": the KDE build carries it too, and 0007's candidate table, not
    // the link, decides whether it is consulted.
    RuledLinuxPlatformEdge {
        from: "diogenes-archive-candidates",
        to: "diogenes-backend-gnome-autoar",
        behind_a_feature: false,
        decision: "0009 D4.3; 0012 C3",
    },
    // The feature `kde-kio-archive`, which the worker's one feature forwards to.
    RuledLinuxPlatformEdge {
        from: "diogenes-archive-candidates",
        to: "diogenes-backend-kde-kio-archive",
        behind_a_feature: true,
        decision: "0009 D4.3; 0012 C3",
    },
];

/// The one edge from the engine side to a ui-toolkit crate that a ruling
/// permits: the KDE backend links QtCore and KIO core through the `core`
/// units of the raw KDE binding, which link no GUI library (0004 D2.8;
/// 0007 A2). That it enables `core` only is a fact about features, which
/// the closure check on the built worker sees and this check does not.
const RULED_ENGINE_TO_TOOLKIT_EDGE: (&str, &str) = ("diogenes-backend-kde-kio-archive", "diogenes-kde-qt6c-sys");

/// Product-binary crates that are not shipped, with why. 0001 D4.4's ban on
/// reaching an idiom crate is on "shipped" binaries.
///
/// Not fixed by a ruling: the gallery's layer is ARCHITECTURE.md's assignment
/// (G8). Its build script resolves its plan (0004 no. 42, G7), so the program
/// itself reaches no idiom crate either.
const PRODUCT_BINARIES_NOT_SHIPPED: &[(&str, &str)] =
    &[("diogenes-kde-gallery", "a test client, never staged or packaged (0004 D7)")];

/// Engine crates that link a platform library, and so are not default
/// members (0009 D4.6), with what they link.
///
/// Written down rather than derived: a crate's metadata has no key for it,
/// and adding one is a ruling's business.
const ENGINE_CRATES_THAT_LINK_A_PLATFORM_LIBRARY: &[(&str, &str)] =
    &[("diogenes-backend-kde-kio-archive", "QtCore and KIO core (0009 D4.3)")];

/// App-layer crates that are default members all the same, with why. The rest
/// of the layer (today `archiver-plans`) stays out: 0013 names one crate and
/// does not admit the layer.
const APP_CRATES_IN_THE_BARE_SUITE: &[(&str, &str)] =
    &[("archiver-core", "0013 puts it there by name, so that a bare `cargo test` runs the app's scale session")];

const THE_LIBRARY: &str = "diogenes-";
const THE_APP: &str = "archiver-";
const IDIOM_CRATES: &str = "diogenes-idiom-";
const REALISERS: &str = "diogenes-realise-";

const PURITY_LINTS: &[&str] =
    &["clippy::disallowed_methods", "clippy::disallowed_types", "clippy::disallowed_macros", "clippy::iter_over_hash_type"];
const STORE_LINTS: &[&str] = &["clippy::disallowed_methods", "clippy::disallowed_types"];

/// The purity list of 0001 D1.4 as 0009 D4.4 extends it.
pub fn is_pure(krate: &WorkspaceCrate) -> bool {
    krate.layer() == Some(CrateLayer::UiPure) || krate.name == "diogenes-build-model"
}

/// `a → b (a normal dependency, only on cfg(…), optional; declared in …/Cargo.toml)`
fn describe_edge(from: &WorkspaceCrate, edge: &DependencyEdge) -> String {
    let mut how = edge.kind.as_phrase().to_owned();
    if let Some(predicate) = &edge.only_on {
        how.push_str(&format!(", only on {predicate}"));
    }
    if edge.optional {
        how.push_str(", optional");
    }
    format!("{} → {} ({how}; declared in {})", from.name, edge.to, from.manifest_path())
}

/// The predicate of the target table that holds dependencies for one OS only.
fn os_gate(os: &str) -> String {
    format!("cfg(target_os = \"{os}\")")
}

/// Whether the edge is declared under exactly that table.
fn is_gated_to(edge: &DependencyEdge, os: &str) -> bool {
    let without_spaces = |text: &str| text.replace(' ', "");
    edge.only_on.as_deref().is_some_and(|predicate| without_spaces(predicate) == without_spaces(&os_gate(os)))
}

fn matches_pattern(name: &str, pattern: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => name == pattern,
    }
}

/// What is wrong with how `source`, a crate root, sets the lints of
/// `wanted`: each one that no crate-level `#![deny(…)]` or `#![forbid(…)]`
/// line names, and each one that a crate-level `#![allow(…)]` or
/// `#![expect(…)]` line turns off again. Empty when nothing is.
fn lint_problems(source: &str, wanted: &[&str]) -> Vec<String> {
    // The text of every crate-level attribute of one of these levels, from
    // its `#![level(` at the start of a line to its closing `)]`, which may be
    // lines further on.
    let crate_level = |levels: &[&str]| -> String {
        let mut attributes = String::new();
        let mut offset = 0;
        for line in source.split_inclusive('\n') {
            let indent = line.len() - line.trim_start().len();
            let rest = &source[offset + indent..];
            if levels.iter().any(|level| rest.starts_with(&format!("#![{level}("))) {
                let end = rest.find(")]").map_or(rest.len(), |close| close + 2);
                attributes.push_str(&rest[..end]);
            }
            offset += line.len();
        }
        attributes
    };
    let denied = crate_level(&["deny", "forbid"]);
    let lifted = crate_level(&["allow", "expect", "warn"]);

    let not_denied = wanted.iter().filter(|lint| !denied.contains(**lint)).map(|lint| format!("does not deny {lint}"));
    let turned_off = wanted.iter().filter(|lint| lifted.contains(**lint)).map(|lint| format!("lowers {lint} again for the whole crate"));
    not_denied.chain(turned_off).collect()
}

/// A crate's name as Rust source writes it.
fn as_rust_ident(crate_name: &str) -> String {
    crate_name.replace('-', "_")
}

/// Whether `text` names the crate `ident` as a whole word (`diogenes_archive`
/// is not named by `diogenes_archive_model`).
fn names_crate(text: &str, ident: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(ident).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + ident.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

/// What makes a line an export for `reexporting_lines`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReexportForms {
    /// `pub use` and `pub extern crate`: the letter of 0012 E1.
    Use,
    /// Those, and `pub type X = other::Y`: another way to hand a name on.
    UseOrTypeAlias,
}

/// The lines of `file` that publicly re-export something of one of the
/// crates `of` (given as Rust identifiers), each as `path:line: text`.
///
/// A textual scan of single lines, and so a floor, not a proof: it sees a
/// line that begins `pub use`, `pub extern crate` (or `pub type`) and names
/// the crate. It does not see a private `use` followed by a `pub use` of the
/// imported name, nor a crate named on a later line of a braced `pub use`.
/// `pub(crate)` and its kin hand nothing out of the crate and are not
/// counted.
fn reexporting_lines(file: &SourceFile, of: &[String], forms: ReexportForms) -> Vec<String> {
    file.text
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.trim_start();
            let exports = line.starts_with("pub use ")
                || line.starts_with("pub extern crate ")
                || (forms == ReexportForms::UseOrTypeAlias && line.starts_with("pub type "));
            exports && of.iter().any(|ident| names_crate(line, ident))
        })
        .map(|(index, line)| format!("{}:{}: `{}`", file.path, index + 1, line.trim()))
        .collect()
}

/// `source` with `//` comments removed, for rules about what a file's code
/// says. (A `//` inside a string literal is cut too; the files these rules
/// read hold declarations, not strings.)
fn without_line_comments(source: &str) -> String {
    source.lines().map(|line| line.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// What `source` takes from the crate `ident`: the first name after each `ident::`, and each of
/// those in the braces of a `use ident::{…}`. The crate itself, where no `::` follows, is `ident`:
/// under another name everything of it is at hand.
///
/// A textual scan, and so a floor: a `use` that a macro writes is not seen, nor a crate that
/// Cargo.toml gives another name.
fn names_taken_from(source: &str, ident: &str) -> Vec<String> {
    let source = without_line_comments(source);
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let first_name = |path: &str| {
        let path = path.trim_start();
        let end = path.find(|c| !is_word(c)).unwrap_or(path.len());
        // `*`, which is every name.
        if end == 0 { path.chars().take(1).collect() } else { path[..end].to_owned() }
    };

    let mut taken = Vec::new();
    for (at, _) in source.match_indices(ident) {
        let rest = &source[at + ident.len()..];
        if source[..at].chars().next_back().is_some_and(is_word) || rest.chars().next().is_some_and(is_word) {
            continue;
        }
        match rest.trim_start().strip_prefix("::").map(str::trim_start) {
            None => taken.push(ident.to_owned()),
            Some(path) => match path.strip_prefix('{') {
                None => taken.push(first_name(path)),
                // One inside another list is found as part of that: `{a::{b, c}}` gives `a` and `c`.
                Some(list) => taken.extend(list.split('}').next().unwrap_or(list).split(',').map(first_name).filter(|name| !name.is_empty())),
            },
        }
    }
    taken
}

/// The text of the declaration of the type named `name` in `source`, from
/// its `struct`/`enum` keyword to the brace that closes it (or its `;`).
fn declaration_of<'a>(source: &'a str, name: &str) -> Option<&'a str> {
    let start = ["enum", "struct"].iter().find_map(|keyword| {
        let opening = format!("{keyword} {name}");
        source.match_indices(&opening).map(|(at, _)| at).find(|at| {
            let after = source[at + opening.len()..].chars().next();
            !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
    })?;

    let mut depth = 0usize;
    for (offset, c) in source[start..].char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 && c == '}' {
                    return Some(&source[start..start + offset + 1]);
                }
            }
            ';' if depth == 0 => return Some(&source[start..start + offset + 1]),
            _ => {}
        }
    }
    Some(&source[start..])
}

fn find_crates_without_a_role(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .crates
        .values()
        .filter_map(|krate| {
            let problem = krate.role.as_ref().err()?;
            Some(format!("{} ({}): {problem}", krate.name, krate.manifest_path()))
        })
        .collect()
}

fn find_crates_out_of_place(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .crates
        .values()
        .filter_map(|krate| {
            let expected_name = if let Some(directory_name) = krate.directory.strip_prefix("crates/") {
                if !directory_name.starts_with(THE_LIBRARY) {
                    return Some(format!(
                        "{} is in {}/, and every crate under crates/ is named `diogenes-*`",
                        krate.name, krate.directory
                    ));
                }
                directory_name.to_owned()
            } else if let Some(directory_name) = krate.directory.strip_prefix("apps/archiver/") {
                format!("{THE_APP}{directory_name}")
            } else if krate.directory == "plans" {
                "archiver-plans".to_owned()
            } else if krate.directory == "xtask" {
                "xtask".to_owned()
            } else {
                return Some(format!(
                    "{} is in {}/, which is none of crates/, apps/archiver/, plans/ and xtask/",
                    krate.name, krate.directory
                ));
            };

            (krate.name != expected_name)
                .then(|| format!("the crate in {}/ is named {}, not {expected_name}", krate.directory, krate.name))
        })
        .collect()
}

fn find_layers_not_as_ruled(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .crates
        .values()
        .filter_map(|krate| {
            let declared = krate.layer()?; // a crate with no readable layer is `crate-metadata`'s
            match RULED_LAYERS.iter().find(|(pattern, _)| matches_pattern(&krate.name, pattern)) {
                None => Some(format!(
                    "{} ({}) is in no row of ARCHITECTURE.md's crate table, as RULED_LAYERS has it",
                    krate.name,
                    krate.manifest_path()
                )),
                Some((_, ruled)) if *ruled != declared => Some(format!(
                    "{} ({}) declares `layer = \"{declared}\"`, and the table gives it `{ruled}`",
                    krate.name,
                    krate.manifest_path()
                )),
                Some(_) => None,
            }
        })
        .collect()
}

fn find_crates_with_their_own_lints(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .crates
        .values()
        .filter(|krate| !krate.inherits_workspace_lints)
        .map(|krate| format!("{} does not say `[lints] workspace = true`", krate.manifest_path()))
        .collect()
}

fn find_crates_that_do_not_say_what_they_are_for(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .crates
        .values()
        .filter(|krate| {
            let first_line = krate.crate_root_source.lines().find(|line| !line.trim().is_empty());
            !first_line.is_some_and(|line| line.starts_with("//!"))
        })
        .map(|krate| format!("{} ({}) does not open with a `//!` comment", krate.name, krate.crate_root))
        .collect()
}

fn find_library_depending_on_app(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .internal_edges()
        .filter(|(from, _, to)| from.name.starts_with(THE_LIBRARY) && to.name.starts_with(THE_APP))
        .map(|(from, edge, _)| describe_edge(from, edge))
        .collect()
}

fn find_ui_depending_on_engine(graph: &WorkspaceGraph) -> Vec<String> {
    // The gallery is a product binary by layer, and the application with no
    // archives by purpose: 0012 E3 gives it allow-listed edges, so the ban is on it.
    let is_ui = |krate: &WorkspaceCrate| {
        matches!(krate.layer(), Some(CrateLayer::UiPure | CrateLayer::UiToolkit | CrateLayer::Store))
            || krate.name == "diogenes-kde-gallery"
    };
    let is_allowed = |from: &str, to: &str| ALLOWED_UI_TO_ENGINE_EDGES.iter().any(|allowed| allowed.from == from && allowed.to == to);

    let forbidden = graph
        .internal_edges()
        .filter(|(from, _, to)| is_ui(from) && to.layer() == Some(CrateLayer::Engine) && !is_allowed(&from.name, &to.name))
        .map(|(from, edge, to)| {
            format!("{}; {} is on the UI side and {} is an engine crate", describe_edge(from, edge), from.name, to.name)
        });

    let unused = ALLOWED_UI_TO_ENGINE_EDGES
        .iter()
        .filter(|allowed| !graph.internal_edges().any(|(from, _, to)| from.name == allowed.from && to.name == allowed.to))
        .map(|allowed| {
            format!(
                "the allow-list permits {} → {} ({}), and no manifest declares that edge",
                allowed.from, allowed.to, allowed.decision
            )
        });

    forbidden.chain(unused).collect()
}

fn find_realisers_that_could_decide(graph: &WorkspaceGraph) -> Vec<String> {
    let edges = graph
        .internal_edges()
        .filter(|(from, _, to)| {
            from.name.starts_with(REALISERS) && (to.name.starts_with(IDIOM_CRATES) || to.name == "diogenes-ui-hints")
        })
        .map(|(from, edge, _)| describe_edge(from, edge));

    // The other door: the vocabulary, which every realiser depends on, handing the hints on.
    let hints = [as_rust_ident("diogenes-ui-hints")];
    let reexports = graph.crates.get("diogenes-ui-model").into_iter().flat_map(|vocabulary| {
        vocabulary
            .sources
            .iter()
            .flat_map(|file| reexporting_lines(file, &hints, ReexportForms::UseOrTypeAlias))
            .map(|line| format!("{line} re-exports the hints"))
            .collect::<Vec<_>>()
    });

    edges.chain(reexports).collect()
}

fn find_shipped_binaries_carrying_idiom(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .crates
        .values()
        .filter(|krate| krate.layer() == Some(CrateLayer::ProductBinary))
        .filter(|krate| !PRODUCT_BINARIES_NOT_SHIPPED.iter().any(|(not_shipped, _)| *not_shipped == krate.name))
        .flat_map(|binary| {
            graph
                .reachable_from(&binary.name, &[DependencyKind::Normal])
                .into_iter()
                .filter(|(reached, _)| reached.starts_with(IDIOM_CRATES) || reached == "archiver-idiom")
                .map(|(_, path)| format!("{path} (normal dependencies all the way)"))
        })
        .collect()
}

fn find_xtask_reaching_plans(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .reachable_from("xtask", &[DependencyKind::Normal, DependencyKind::Build])
        .get("archiver-plans")
        .map(|path| format!("{path} (normal and build-dependencies)"))
        .into_iter()
        .collect()
}

fn find_unruled_dependencies(graph: &WorkspaceGraph) -> Vec<String> {
    let mut found = Vec::new();

    for from in graph.crates.values() {
        // The first row that matches: a named crate before the pattern it also fits.
        let Some(ruled) = RULED_DEPENDENCIES.iter().find(|ruled| matches_pattern(&from.name, ruled.of)) else { continue };

        for edge in &from.dependencies {
            if graph.crates.contains_key(&edge.to) {
                let listed = |list: &[&str]| list.iter().any(|pattern| matches_pattern(&edge.to, pattern));
                let permitted = listed(ruled.may_depend_on) || (edge.kind == DependencyKind::Build && listed(ruled.build_only));
                if !permitted {
                    let may = match (ruled.may_depend_on, ruled.build_only) {
                        ([], []) => "no crate of this workspace".to_owned(),
                        (any, []) => any.join(", "),
                        (any, build) => format!("{}; and as build-dependencies only: {}", any.join(", "), build.join(", ")),
                    };
                    found.push(format!("{}; {} lets {} depend on: {may}", describe_edge(from, edge), ruled.decision, from.name));
                }
            } else if let Some(third_party) = ruled.third_party
                && edge.kind != DependencyKind::Dev
                && !third_party.contains(&edge.to.as_str())
            {
                let may = match third_party {
                    [] => "std and nothing else".to_owned(),
                    some => format!("{} and std, and nothing else", some.join(", ")),
                };
                found.push(format!("{}; {} makes {} {may}", describe_edge(from, edge), ruled.decision, from.name));
            }
        }
    }

    found
}

fn find_impurity(graph: &WorkspaceGraph) -> Vec<String> {
    let mut found = Vec::new();

    for krate in graph.crates.values().filter(|krate| is_pure(krate)) {
        if krate.has_build_script {
            found.push(format!(
                "{} is pure and has a build script ({}/build.rs), which runs on, and can read, the building machine",
                krate.name, krate.directory
            ));
        }

        for edge in &krate.dependencies {
            if edge.only_on.is_some() {
                found.push(format!("{}; a target-specific dependency is a `cfg` on the target", describe_edge(krate, edge)));
            }
            if let Some(to) = graph.crates.get(&edge.to)
                && !is_pure(to)
            {
                found.push(format!("{}; {} is pure and {} is not", describe_edge(krate, edge), krate.name, to.name));
            }
        }

        for problem in lint_problems(&krate.crate_root_source, PURITY_LINTS) {
            found.push(format!("{} is pure and its crate root ({}) {problem}", krate.name, krate.crate_root));
        }
    }

    found
}

fn find_toolkit_or_host_below_the_engine(graph: &WorkspaceGraph) -> Vec<String> {
    let must_know_no_toolkit = |krate: &WorkspaceCrate| {
        krate.layer() == Some(CrateLayer::Engine) || matches!(krate.name.as_str(), "diogenes-job" | "diogenes-shellext-windows")
    };

    let mut found = Vec::new();
    for (from, edge, to) in graph.internal_edges() {
        let is_the_ruled_exception = (from.name.as_str(), to.name.as_str()) == RULED_ENGINE_TO_TOOLKIT_EDGE;
        if must_know_no_toolkit(from) && to.layer() == Some(CrateLayer::UiToolkit) && !is_the_ruled_exception {
            found.push(format!("{}; {} is a ui-toolkit crate", describe_edge(from, edge), to.name));
        }
        if from.name == "diogenes-job-engine" && to.name == "diogenes-job-host" {
            found.push(format!("{}; the engine knows no host", describe_edge(from, edge)));
        }
    }
    found
}

/// Rust bindings of GUI toolkits, by name or prefix.
const GUI_CRATES: &[&str] = &[
    "gtk4*", "gdk4*", "gsk4*", "libadwaita*", "gtk", "gtk-sys", "gdk", "gdk-sys", "relm4*",
    "cxx-qt*", "qmetaobject*", "qttypes*",
    "objc2-app-kit", "cocoa", "cacao",
    "winui3*", "webview2*",
];

fn find_gui_bindings_out_of_place(graph: &WorkspaceGraph) -> Vec<String> {
    let may = |krate: &WorkspaceCrate| match krate.layer() {
        Some(CrateLayer::UiToolkit) => true,
        Some(CrateLayer::ProductBinary) => krate.platform() != Some(CratePlatform::All) && krate.name != "diogenes-shellext-windows",
        _ => false,
    };
    let mut found = Vec::new();
    for krate in graph.crates.values().filter(|krate| !may(krate)) {
        for edge in krate.dependencies.iter().filter(|edge| GUI_CRATES.iter().any(|pattern| matches_pattern(&edge.to, pattern))) {
            found.push(format!("{}; {} binds a GUI toolkit", describe_edge(krate, edge), edge.to));
        }
    }
    found
}

fn find_engine_layer_reexports(graph: &WorkspaceGraph) -> Vec<String> {
    let mut found = Vec::new();

    for name in ENGINE_LAYER_CRATES_THAT_RE_EXPORT_NOTHING {
        let Some(krate) = graph.crates.get(*name) else { continue };
        let others: Vec<String> = graph.crates.keys().filter(|other| other != name).map(|other| as_rust_ident(other)).collect();

        for file in &krate.sources {
            found.extend(
                reexporting_lines(file, &others, ReexportForms::Use)
                    .into_iter()
                    .map(|line| format!("{line} re-exports another workspace crate's item from {name}")),
            );
        }
    }

    found
}

fn find_store_handing_on_more_than_job_model(graph: &WorkspaceGraph) -> Vec<String> {
    let Some(store) = graph.crates.get("diogenes-store") else { return Vec::new() };
    let mut found = Vec::new();

    let job_facade = format!("{}/src/job.rs", store.directory);
    let job_view = format!("{}/src/job_view.rs", store.directory);
    let engine_crates: Vec<String> = graph
        .crates
        .values()
        .filter(|krate| krate.layer() == Some(CrateLayer::Engine))
        .map(|krate| as_rust_ident(&krate.name))
        .collect();
    const NOT_FOR_A_VIEW: [&str; 2] = ["diogenes_job_proto", "diogenes_archive_model"];

    for file in &store.sources {
        // E4: one file re-exports engine items, and only job-model's.
        if file.path == job_facade {
            for statement in without_line_comments(&file.text).split(';').map(str::trim).filter(|statement| !statement.is_empty()) {
                if !statement.starts_with("pub use diogenes_job_model::") {
                    let first_line = statement.lines().next().unwrap_or(statement);
                    found.push(format!(
                        "{job_facade} holds `{first_line}`; every statement of that file is `pub use diogenes_job_model::…;` (E4)"
                    ));
                }
            }
        } else {
            found.extend(
                reexporting_lines(file, &engine_crates, ReexportForms::Use)
                    .into_iter()
                    .map(|line| format!("{line} re-exports an engine-layer item outside {job_facade} (E4)")),
            );
        }

        // E5: what a realiser is handed about a job names no proto or archive type.
        let code = without_line_comments(&file.text);
        if file.path == job_view {
            for ident in NOT_FOR_A_VIEW {
                if names_crate(&code, ident) {
                    found.push(format!("{job_view} names `{ident}` (E5)"));
                }
            }
        } else {
            for view_type in ["StoreJobState", "StoreJobEnding"] {
                if declaration_of(&code, view_type).is_some() {
                    found.push(format!("{} declares `{view_type}`; E5 places it in {job_view}, which is the file held to the rule", file.path));
                }
            }
        }
        if let Some(declaration) = declaration_of(&code, "PromptQuestion") {
            for ident in NOT_FOR_A_VIEW {
                if names_crate(declaration, ident) {
                    found.push(format!("the declaration of `PromptQuestion` in {} names `{ident}` (E5)", file.path));
                }
            }
        }
    }

    found
}

/// What the gallery may name of `diogenes-job-proto` (0052 section 4).
const GALLERY_NAMES_OF_JOB_PROTO: &[&str] = &["JobEvent", "JobObserver"];

fn find_gallery_naming_more_of_job_proto(graph: &WorkspaceGraph) -> Vec<String> {
    let ident = as_rust_ident("diogenes-job-proto");
    let sources = graph.crates.get("diogenes-kde-gallery").into_iter().flat_map(|gallery| &gallery.sources);
    sources
        .flat_map(|file| {
            let taken = names_taken_from(&file.text, &ident).into_iter();
            taken.filter(|name| !GALLERY_NAMES_OF_JOB_PROTO.contains(&name.as_str())).map(|name| match name == ident {
                true => format!("{} names `{ident}` itself, and so everything in it", file.path),
                false => format!("{} names `{ident}::{name}`", file.path),
            })
        })
        .collect()
}

fn find_application_outside_the_store_s_lists(graph: &WorkspaceGraph) -> Vec<String> {
    let (Some(store), Some(app)) = (graph.crates.get("diogenes-store"), graph.crates.get("archiver-core")) else {
        return Vec::new();
    };
    let mut found = Vec::new();

    let the_copy = format!("{}/clippy.toml", app.directory);
    let the_original = format!("{}/clippy.toml", store.directory);
    match (&store.clippy_config, &app.clippy_config) {
        (None, _) => found.push(format!("{the_original} does not exist, so there is no list to hold the application to")),
        (Some(_), None) => found.push(format!("{the_copy} does not exist; it is a copy of {the_original}")),
        (Some(original), Some(copy)) if original != copy => {
            let differs_at = original.lines().zip(copy.lines()).position(|(a, b)| a != b).unwrap_or(original.lines().count().min(copy.lines().count()));
            found.push(format!("{the_copy} is not a copy of {the_original}: they first differ at line {}", differs_at + 1));
        }
        (Some(_), Some(_)) => {}
    }

    let module = "src/application.rs";
    match app.source(module) {
        None => found.push(format!("{}/{module} does not exist; 0011 places the app's `StoreApplication` there", app.directory)),
        Some(file) => {
            for problem in lint_problems(&file.text, STORE_LINTS) {
                found.push(format!("{} {problem}", file.path));
            }
        }
    }

    found
}

fn find_platform_in_the_store(graph: &WorkspaceGraph) -> Vec<String> {
    let Some(store) = graph.crates.get("diogenes-store") else { return Vec::new() };
    let mut found = Vec::new();

    for edge in &store.dependencies {
        if edge.only_on.is_some() {
            found.push(format!("{}; a target-specific dependency is a platform dependency", describe_edge(store, edge)));
        }
        if let Some(platform) = graph.crates.get(&edge.to).and_then(WorkspaceCrate::platform)
            && platform != CratePlatform::All
        {
            found.push(format!("{}; {} is written for {platform}", describe_edge(store, edge), edge.to));
        }
    }

    for problem in lint_problems(&store.crate_root_source, STORE_LINTS) {
        found.push(format!("the store's crate root ({}) {problem}", store.crate_root));
    }

    found
}

fn find_platform_mismatches(graph: &WorkspaceGraph) -> Vec<String> {
    graph
        .internal_edges()
        .filter_map(|(from, edge, to)| {
            let (from_platform, to_platform) = (from.platform()?, to.platform()?);
            let to_os = to_platform.target_os()?; // a crate for all platforms fits anywhere
            if from_platform == to_platform {
                return None;
            }

            if from_platform != CratePlatform::All {
                return Some(format!(
                    "{}; {} is written for {from_platform} and {} for {to_platform}",
                    describe_edge(from, edge),
                    from.name,
                    to.name
                ));
            }

            // From a crate for all platforms to a crate for one.
            if to.layer() == Some(CrateLayer::UiPure) {
                return None; // platform is a value there: the code is about a platform and runs on every one
            }

            let gate = os_gate(to_os);
            let why_not = match to_platform {
                CratePlatform::Macos | CratePlatform::Windows => {
                    (!is_gated_to(edge, to_os)).then(|| format!("the edge is not under `{gate}`"))
                }
                CratePlatform::Kde | CratePlatform::Gnome => {
                    match RULED_LINUX_PLATFORM_EDGES.iter().find(|ruled| ruled.from == from.name && ruled.to == to.name) {
                        None => Some(format!(
                            "KDE and GNOME share an OS, so no `cfg` keeps {to_platform} code out of the other's build, \
                             and this edge is not one of the written Linux edges"
                        )),
                        Some(_) if !is_gated_to(edge, to_os) => Some(format!("the edge is not under `{gate}`")),
                        Some(ruled) if ruled.behind_a_feature && !edge.optional => {
                            Some(format!("{} puts this edge behind a Cargo feature, and it is not `optional`", ruled.decision))
                        }
                        Some(_) => None,
                    }
                }
                CratePlatform::All => unreachable!("a crate for all platforms has no target_os, and returned above"),
            };

            why_not.map(|why_not| {
                format!(
                    "{}; {} is for all platforms and {} is written for {to_platform}: {why_not}",
                    describe_edge(from, edge),
                    from.name,
                    to.name
                )
            })
        })
        .collect()
}

fn find_toolkit_crates_not_empty_elsewhere(graph: &WorkspaceGraph) -> Vec<String> {
    let mut found = Vec::new();

    for krate in graph.crates.values().filter(|krate| krate.layer() == Some(CrateLayer::UiToolkit)) {
        let Some(os) = krate.platform().and_then(CratePlatform::target_os) else {
            found.push(format!("{} is a ui-toolkit crate with `platform = \"all\"`; a toolkit belongs to one platform", krate.name));
            continue;
        };

        let attribute = format!("#![cfg(target_os = \"{os}\")]");
        if !krate.crate_root_source.lines().any(|line| line.trim() == attribute) {
            found.push(format!("{} ({}) has no `{attribute}` line", krate.name, krate.crate_root));
        }

        // Our own crates are empty or portable wherever this one is built; what
        // can fail to build on another OS is somebody else's.
        for edge in &krate.dependencies {
            let is_third_party = !graph.crates.contains_key(&edge.to);
            if edge.kind == DependencyKind::Normal && is_third_party && !is_gated_to(edge, os) {
                found.push(format!("{}; it is not under `{}`", describe_edge(krate, edge), os_gate(os)));
            }
        }
    }

    found
}

fn find_default_member_mismatches(graph: &WorkspaceGraph) -> Vec<String> {
    let links_a_platform_library =
        |name: &str| ENGINE_CRATES_THAT_LINK_A_PLATFORM_LIBRARY.iter().find(|(krate, _)| *krate == name).map(|(_, what)| *what);
    let admitted_by_name = |name: &str| APP_CRATES_IN_THE_BARE_SUITE.iter().find(|(krate, _)| *krate == name).map(|(_, why)| *why);

    let should_be: BTreeSet<&str> = graph
        .crates
        .values()
        .filter(|krate| match krate.layer() {
            Some(CrateLayer::UiPure | CrateLayer::Store | CrateLayer::Build) => true,
            Some(CrateLayer::Engine) => links_a_platform_library(&krate.name).is_none(),
            Some(CrateLayer::App) => admitted_by_name(&krate.name).is_some(),
            Some(CrateLayer::UiToolkit | CrateLayer::ProductBinary) | None => false,
        })
        .map(|krate| krate.name.as_str())
        .collect();
    let are: BTreeSet<&str> = graph.default_members.iter().map(String::as_str).collect();

    let missing = should_be.difference(&are).map(|name| {
        let krate = &graph.crates[*name];
        let why = match admitted_by_name(name) {
            Some(why) => format!(" ({why})"),
            None => String::new(),
        };
        format!(
            "{name} ({}/) is a crate of the {} layer and is not a default member, so a bare `cargo test` skips it{why}",
            krate.directory,
            krate.layer().expect("only crates with a layer should be default members")
        )
    });
    let extra = are.difference(&should_be).map(|name| {
        let why = match graph.crates.get(*name).and_then(WorkspaceCrate::layer) {
            Some(CrateLayer::Engine) => format!(
                "an engine crate that links {}",
                links_a_platform_library(name).expect("an engine crate is left out only for linking a platform library")
            ),
            Some(CrateLayer::App) => "an app crate that no ruling admits by name, as 0013 does `archiver-core`".to_owned(),
            Some(layer) => format!("a {layer} crate"),
            None => "a crate with no layer".to_owned(),
        };
        format!("{name} is a default member and is {why}; a bare `cargo test` must not need it")
    });

    missing.chain(extra).collect()
}

#[cfg(test)]
mod tests {
    //! One test per rule, and more where a rule has more than one clause.
    //!
    //! Each starts from the workspace as it is checked in, which breaks no
    //! rule, makes the one change the rule forbids, and asserts that the rule
    //! reports it and names what was changed. Starting from the real
    //! workspace is the point: the rules are tested against the crates they
    //! guard, and a rule that stops recognising them fails here.

    use std::sync::OnceLock;

    use super::*;

    fn checked_in_workspace() -> WorkspaceGraph {
        static LOADED: OnceLock<WorkspaceGraph> = OnceLock::new();
        LOADED.get_or_init(|| WorkspaceGraph::load().unwrap_or_else(|failure| panic!("{failure}"))).clone()
    }

    fn the_crate<'graph>(graph: &'graph mut WorkspaceGraph, name: &str) -> &'graph mut WorkspaceCrate {
        graph.crates.get_mut(name).unwrap_or_else(|| panic!("the workspace has a crate named {name}"))
    }

    fn add_edge(graph: &mut WorkspaceGraph, from: &str, to: &str, kind: DependencyKind) {
        add_gated_edge(graph, from, to, kind, None, false);
    }

    fn add_gated_edge(graph: &mut WorkspaceGraph, from: &str, to: &str, kind: DependencyKind, only_on: Option<&str>, optional: bool) {
        let edge = DependencyEdge { to: to.to_owned(), kind, only_on: only_on.map(str::to_owned), optional };
        the_crate(graph, from).dependencies.push(edge);
    }

    /// Puts a source file into a crate, in place of one at that path if there is one.
    fn put_source(graph: &mut WorkspaceGraph, krate: &str, path_in_crate: &str, text: &str) {
        let krate = the_crate(graph, krate);
        let path = format!("{}/{path_in_crate}", krate.directory);
        krate.sources.retain(|file| file.path != path);
        krate.sources.push(SourceFile { path, text: text.to_owned() });
    }

    fn remove_edge(graph: &mut WorkspaceGraph, from: &str, to: &str) {
        the_crate(graph, from).dependencies.retain(|edge| edge.to != to);
    }

    /// What the named rule finds in `graph`.
    fn found_by(rule: &str, graph: &WorkspaceGraph) -> Vec<String> {
        assert!(LAYOUT_RULES.iter().any(|known| known.id == rule), "there is a rule named {rule}");
        violations(graph).into_iter().filter(|violation| violation.rule.id == rule).map(|violation| violation.found).collect()
    }

    #[track_caller]
    fn assert_finds(rule: &str, graph: &WorkspaceGraph, naming: &str) {
        let found = found_by(rule, graph);
        assert!(
            found.iter().any(|one| one.contains(naming)),
            "rule `{rule}` should report something naming `{naming}`; it reported: {found:#?}"
        );
    }

    #[track_caller]
    fn assert_finds_nothing(rule: &str, graph: &WorkspaceGraph) {
        let found = found_by(rule, graph);
        assert!(found.is_empty(), "rule `{rule}` should report nothing; it reported: {found:#?}");
    }

    #[test]
    fn the_workspace_as_checked_in_breaks_no_rule() {
        let found: Vec<String> = violations(&checked_in_workspace()).iter().map(ToString::to_string).collect();
        assert!(found.is_empty(), "{}", found.join("\n\n"));
    }

    #[test]
    fn a_violation_says_the_rule_the_edge_the_decision_and_what_to_do() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-realise-gnome", "diogenes-idiom-gnome", DependencyKind::Normal);

        let said = violations(&graph)
            .into_iter()
            .find(|violation| violation.rule.id == "realiser-decides-nothing")
            .expect("the edge breaks the rule")
            .to_string();

        assert!(said.contains("rule `realiser-decides-nothing` (0001 D4.4, D7)"), "{said}");
        assert!(said.contains("diogenes-realise-gnome → diogenes-idiom-gnome"), "{said}");
        assert!(said.contains("crates/diogenes-realise-gnome/Cargo.toml"), "{said}");
        assert!(said.contains("why:"), "{said}");
        assert!(said.contains("the plan is missing a noun"), "{said}");
    }

    #[test]
    fn every_rule_has_its_own_name_and_says_why_and_what_instead() {
        let mut ids = BTreeSet::new();
        for rule in LAYOUT_RULES {
            assert!(ids.insert(rule.id), "two rules are named {}", rule.id);
            for (field, text) in [("statement", rule.statement), ("decision", rule.decision), ("because", rule.because), ("instead", rule.instead)] {
                assert!(!text.trim().is_empty(), "rule {} has an empty {field}", rule.id);
            }
        }
    }

    #[test]
    fn crate_metadata_a_crate_without_a_role_is_reported() {
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-plan").role = Err("it has no `[package.metadata.diogenes]` table".to_owned());

        assert_finds("crate-metadata", &graph, "diogenes-plan (crates/diogenes-plan/Cargo.toml): it has no");
    }

    #[test]
    fn gui_bindings_in_toolkit_crates_only_and_not_through_a_target_table() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job-engine", "gtk4", DependencyKind::Normal);
        add_gated_edge(&mut graph, "diogenes-store", "libadwaita", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), false);
        add_edge(&mut graph, "diogenes-job", "objc2-app-kit", DependencyKind::Normal);
        for crate_name in ["diogenes-job-engine → gtk4", "diogenes-store → libadwaita", "diogenes-job → objc2-app-kit"] {
            assert_finds("gui-bindings-in-toolkit-crates-only", &graph, crate_name);
        }
    }

    #[test]
    fn crate_location_and_name_a_crate_out_of_place_is_reported() {
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-plan").directory = "misc/plan".to_owned();
        assert_finds("crate-location-and-name", &graph, "diogenes-plan is in misc/plan/");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "archiver-core").directory = "crates/archiver-core".to_owned();
        assert_finds("crate-location-and-name", &graph, "archiver-core is in crates/archiver-core/");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "archiver-core").directory = "apps/archiver/heart".to_owned();
        assert_finds("crate-location-and-name", &graph, "named archiver-core, not archiver-heart");
    }

    #[test]
    fn layer_as_ruled_a_relabelled_or_unknown_crate_is_reported() {
        // Relabelling a realiser would otherwise lift the rules that apply by layer.
        let mut graph = checked_in_workspace();
        let role = the_crate(&mut graph, "diogenes-realise-gnome").role.as_mut().expect("the realiser has a role");
        role.layer = CrateLayer::App;
        assert_finds("layer-as-ruled", &graph, "diogenes-realise-gnome (crates/diogenes-realise-gnome/Cargo.toml) declares `layer = \"app\"`, and the table gives it `ui-toolkit`");

        let mut graph = checked_in_workspace();
        let mut stranger = graph.crates["diogenes-archive"].clone();
        stranger.name = "diogenes-telemetry".to_owned();
        stranger.directory = "crates/diogenes-telemetry".to_owned();
        graph.crates.insert(stranger.name.clone(), stranger);
        assert_finds("layer-as-ruled", &graph, "diogenes-telemetry (crates/diogenes-telemetry/Cargo.toml) is in no row");

        // A backend added later is an engine crate by the table's `diogenes-backend-<id>` row.
        let mut graph = checked_in_workspace();
        let mut seven_zip = graph.crates["diogenes-backend-rust-zip"].clone();
        seven_zip.name = "diogenes-backend-rust-7z".to_owned();
        seven_zip.directory = "crates/diogenes-backend-rust-7z".to_owned();
        graph.crates.insert(seven_zip.name.clone(), seven_zip);
        assert_finds_nothing("layer-as-ruled", &graph);
    }

    #[test]
    fn realiser_decides_nothing_a_re_export_of_the_hints_from_the_vocabulary_is_reported() {
        let mut graph = checked_in_workspace();
        put_source(
            &mut graph,
            "diogenes-ui-model",
            "src/action.rs",
            "use diogenes_ui_hints::ActionProminence;\n\npub use diogenes_ui_hints::SemanticIcon;\n\
             pub struct ActionRelevance {\n    pub prominence: diogenes_ui_hints::ActionProminence,\n}\n\
             pub(crate) use diogenes_ui_hints::ColumnStanding;\npub type Icon = diogenes_ui_hints::SemanticIcon;\n",
        );

        let found = found_by("realiser-decides-nothing", &graph);

        // Using a hint in a field, or importing it for the crate's own use, is the vocabulary's
        // business; handing the name on is not.
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(found[0].starts_with("crates/diogenes-ui-model/src/action.rs:3: `pub use diogenes_ui_hints::SemanticIcon;`"), "{found:#?}");
        assert!(found[1].starts_with("crates/diogenes-ui-model/src/action.rs:8: `pub type Icon"), "{found:#?}");
    }

    #[test]
    fn engine_layer_re_exports_nothing_a_pub_use_of_another_workspace_crate_is_reported() {
        // 0012 E1, in each of the seven crates it names.
        for krate in ENGINE_LAYER_CRATES_THAT_RE_EXPORT_NOTHING {
            let other = if *krate == "diogenes-job-model" { "diogenes_archive_model" } else { "diogenes_job_model" };
            let mut graph = checked_in_workspace();
            put_source(&mut graph, krate, "src/wire.rs", &format!("pub use {other}::Thing;\n"));

            assert_finds("engine-layer-re-exports-nothing", &graph, &format!("/src/wire.rs:1: `pub use {other}::Thing;`"));
            assert_finds("engine-layer-re-exports-nothing", &graph, &format!("from {krate}"));
        }
    }

    #[test]
    fn engine_layer_re_exports_nothing_a_crate_s_own_facade_and_private_imports_are_its_own_business() {
        let mut graph = checked_in_workspace();
        put_source(
            &mut graph,
            "diogenes-job-proto",
            "src/lib.rs",
            "//! The boundary.\nuse diogenes_job_model::JobId;\npub(crate) use diogenes_archive_model::EntryRef;\n\
             pub use self::event::JobEvent;\npub use crate::spec::JobSpec;\npub use serde;\n\
             pub struct JobHello { pub job: diogenes_job_model::JobId }\n",
        );
        // `diogenes_archive` is not named by `diogenes_archive_model`.
        put_source(&mut graph, "diogenes-archive-model", "src/lib.rs", "//! Data.\npub use diogenes_archive_model_helpers::X;\n");

        assert_finds_nothing("engine-layer-re-exports-nothing", &graph);
    }

    #[test]
    fn store_hands_on_job_model_only_e4_the_one_file_that_re_exports_engine_items() {
        // A re-export of an engine item anywhere but src/job.rs.
        let mut graph = checked_in_workspace();
        put_source(&mut graph, "diogenes-store", "src/message.rs", "pub use diogenes_job_model::JobId;\n");
        assert_finds("store-hands-on-job-model-only", &graph, "crates/diogenes-store/src/message.rs:1: `pub use diogenes_job_model::JobId;`");

        // In src/job.rs, anything but job-model.
        let mut graph = checked_in_workspace();
        put_source(
            &mut graph,
            "diogenes-store",
            "src/job.rs",
            "//! Job types, for realisers.\npub use diogenes_job_model::JobId;\npub use diogenes_job_proto::JobEvent;\n",
        );
        assert_finds("store-hands-on-job-model-only", &graph, "crates/diogenes-store/src/job.rs holds `pub use diogenes_job_proto::JobEvent`");

        // The file as 0012 describes it, a comment and a braced list included.
        let mut graph = checked_in_workspace();
        put_source(
            &mut graph,
            "diogenes-store",
            "src/job.rs",
            "//! Job types, for realisers.\npub use diogenes_job_model::JobId;\npub use diogenes_job_model::{\n    JobState, // what a view shows\n    JobControl,\n};\n",
        );
        assert_finds_nothing("store-hands-on-job-model-only", &graph);
    }

    #[test]
    fn store_hands_on_job_model_only_e5_what_a_realiser_is_handed_names_no_proto_or_archive_type() {
        let mut graph = checked_in_workspace();
        put_source(
            &mut graph,
            "diogenes-store",
            "src/job_view.rs",
            "pub struct StoreJobState { pub state: diogenes_job_model::JobState }\npub enum StoreJobEnding { Died(diogenes_job_proto::JobEnd) }\n",
        );
        assert_finds("store-hands-on-job-model-only", &graph, "crates/diogenes-store/src/job_view.rs names `diogenes_job_proto`");

        let mut graph = checked_in_workspace();
        put_source(
            &mut graph,
            "diogenes-store",
            "src/prompt.rs",
            "use diogenes_archive_model::EntryPath;\n\npub enum PromptQuestion {\n    Job(diogenes_job_model::JobPromptQuestion),\n    Entry { path: diogenes_archive_model::EntryPath },\n}\n",
        );
        assert_finds("store-hands-on-job-model-only", &graph, "the declaration of `PromptQuestion` in crates/diogenes-store/src/prompt.rs names `diogenes_archive_model`");

        // Declared elsewhere, the view types would escape the file the rule reads.
        let mut graph = checked_in_workspace();
        put_source(&mut graph, "diogenes-store", "src/state.rs", "pub struct StoreJobState {\n    pub end: diogenes_job_proto::JobEnd,\n}\n");
        assert_finds("store-hands-on-job-model-only", &graph, "crates/diogenes-store/src/state.rs declares `StoreJobState`");

        // As ruled: job-model types in the view file; proto named in the store's other code.
        let mut graph = checked_in_workspace();
        put_source(&mut graph, "diogenes-store", "src/job_view.rs", "pub struct StoreJobState { pub state: diogenes_job_model::JobState }\n");
        put_source(
            &mut graph,
            "diogenes-store",
            "src/prompt.rs",
            "use diogenes_job_proto::JobEvent;\n\npub enum PromptQuestion {\n    Job(diogenes_job_model::JobPromptQuestion),\n}\n\nfn on(_event: JobEvent) {}\n",
        );
        assert_finds_nothing("store-hands-on-job-model-only", &graph);
    }

    #[test]
    fn application_held_to_the_store_s_lists_a_drifted_copy_or_a_missing_attribute_is_reported() {
        let graph = checked_in_workspace();
        assert!(graph.crates["archiver-core"].clippy_config.is_some(), "the copy is checked in");
        assert_eq!(graph.crates["archiver-core"].clippy_config, graph.crates["diogenes-store"].clippy_config);

        let mut graph = checked_in_workspace();
        let copy = the_crate(&mut graph, "archiver-core").clippy_config.as_mut().expect("the copy is checked in");
        *copy = copy.replacen("std::thread::sleep", "std::thread::yield_now", 1);
        assert_finds("application-held-to-the-store-s-lists", &graph, "apps/archiver/core/clippy.toml is not a copy of crates/diogenes-store/clippy.toml: they first differ at line");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "archiver-core").clippy_config = None;
        assert_finds("application-held-to-the-store-s-lists", &graph, "apps/archiver/core/clippy.toml does not exist");

        let mut graph = checked_in_workspace();
        put_source(&mut graph, "archiver-core", "src/application.rs", "//! The application.\n\npub struct ArchiverApplication;\n");
        assert_finds("application-held-to-the-store-s-lists", &graph, "apps/archiver/core/src/application.rs does not deny clippy::disallowed_methods");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "archiver-core").sources.retain(|file| !file.path.ends_with("/application.rs"));
        assert_finds("application-held-to-the-store-s-lists", &graph, "apps/archiver/core/src/application.rs does not exist");
    }

    #[test]
    fn lints_stated_once_a_crate_with_its_own_lints_is_reported() {
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-archive").inherits_workspace_lints = false;

        assert_finds("lints-stated-once", &graph, "crates/diogenes-archive/Cargo.toml");
    }

    #[test]
    fn crate_says_what_it_is_for_a_crate_root_without_a_doc_comment_is_reported() {
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-archive").crate_root_source = "pub fn open() {}\n".to_owned();

        assert_finds("crate-says-what-it-is-for", &graph, "diogenes-archive (crates/diogenes-archive/src/lib.rs)");
    }

    #[test]
    fn library_below_app_a_library_crate_depending_on_the_app_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job-host", "archiver-core", DependencyKind::Normal);
        assert_finds("library-below-app", &graph, "diogenes-job-host → archiver-core");

        // A test that uses the archiver's definition is the library depending on the app too.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-idiom-gnome", "archiver-definition", DependencyKind::Dev);
        assert_finds("library-below-app", &graph, "diogenes-idiom-gnome → archiver-definition (a dev-dependency");
    }

    #[test]
    fn ui_below_engine_a_ui_crate_depending_on_the_engine_is_reported() {
        for ui_crate in ["diogenes-ui-model", "diogenes-realise-gnome", "diogenes-store"] {
            let mut graph = checked_in_workspace();
            add_edge(&mut graph, ui_crate, "diogenes-job-engine", DependencyKind::Normal);
            assert_finds("ui-below-engine", &graph, &format!("{ui_crate} → diogenes-job-engine"));
        }
    }

    #[test]
    fn ui_below_engine_the_five_allow_listed_edges_are_permitted_and_must_exist() {
        // 0012 E3.
        assert_eq!(ALLOWED_UI_TO_ENGINE_EDGES.len(), 5);
        for allowed in ALLOWED_UI_TO_ENGINE_EDGES {
            assert!(!allowed.reason.trim().is_empty(), "{} → {} has its reason beside it", allowed.from, allowed.to);

            let graph = checked_in_workspace();
            assert!(
                graph.internal_edges().any(|(from, _, to)| from.name == allowed.from && to.name == allowed.to),
                "the checked-in {} depends on {}",
                allowed.from,
                allowed.to
            );

            let mut graph = checked_in_workspace();
            remove_edge(&mut graph, allowed.from, allowed.to);
            assert_finds("ui-below-engine", &graph, &format!("the allow-list permits {} → {}", allowed.from, allowed.to));
        }
        assert_finds_nothing("ui-below-engine", &checked_in_workspace());
    }

    #[test]
    fn ui_below_engine_the_gallery_may_not_reach_archive_vocabulary() {
        // 0012 C5.5: the day the gallery needs this edge, the remedy is not to add it.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-kde-gallery", "diogenes-archive-model", DependencyKind::Normal);
        assert_finds("ui-below-engine", &graph, "diogenes-kde-gallery → diogenes-archive-model");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-kde-gallery", "diogenes-job-host", DependencyKind::Normal);
        assert_finds("ui-below-engine", &graph, "diogenes-kde-gallery → diogenes-job-host");
    }

    #[test]
    fn gallery_names_two_of_job_proto_a_third_is_reported_however_it_is_written() {
        const RULE: &str = "gallery-names-two-of-job-proto";
        let with = |text: &str| {
            let mut graph = checked_in_workspace();
            put_source(&mut graph, "diogenes-kde-gallery", "src/played_job.rs", text);
            graph
        };
        // The two that it has, and what only looks like the crate.
        assert_finds_nothing(RULE, &with("use diogenes_job_proto::{JobEvent, JobObserver}; // not diogenes_job_proto::JobSpec\nfn f(_: diogenes_job_proto::JobEvent) {}\nuse diogenes_job_proto_of_ours::X;"));
        for (text, names) in [
            ("use diogenes_job_proto::{JobEvent, ArchiveJobReport, JobObserver};", "diogenes_job_proto::ArchiveJobReport"),
            ("use diogenes_job_proto::{\n    JobEvent,\n    JobObserver,\n    ArchiveJobEnding as Ending,\n};", "diogenes_job_proto::ArchiveJobEnding"),
            ("use diogenes_job_proto::JobDiagnostic;", "diogenes_job_proto::JobDiagnostic"),
            ("fn none() -> Option<diogenes_job_proto :: ArchiveJobEnding> { None }", "diogenes_job_proto::ArchiveJobEnding"),
            ("use {diogenes_job_proto::JobError, std::fmt};", "diogenes_job_proto::JobError"),
            ("use diogenes_job_proto::*;", "diogenes_job_proto::*"),
            ("use diogenes_job_proto::{self, JobEvent};", "diogenes_job_proto::self"),
            ("use diogenes_job_proto as proto;", "`diogenes_job_proto` itself"),
        ] {
            assert_finds(RULE, &with(text), names);
        }
    }

    #[test]
    fn realiser_decides_nothing_a_realiser_depending_on_idiom_or_hints_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-realise-kde", "diogenes-idiom-kde", DependencyKind::Normal);
        assert_finds("realiser-decides-nothing", &graph, "diogenes-realise-kde → diogenes-idiom-kde");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-realise-macos", "diogenes-ui-hints", DependencyKind::Normal);
        assert_finds("realiser-decides-nothing", &graph, "diogenes-realise-macos → diogenes-ui-hints");
    }

    #[test]
    fn shipped_binary_carries_no_idiom_a_normal_path_to_idiom_is_reported_with_its_path() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "archiver-core", "archiver-idiom", DependencyKind::Normal);
        assert_finds("shipped-binary-carries-no-idiom", &graph, "archiver-gnome → archiver-core → archiver-idiom");
        assert_finds("shipped-binary-carries-no-idiom", &graph, "archiver-gnome → archiver-core → archiver-idiom → diogenes-idiom-");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job", "diogenes-idiom-windows", DependencyKind::Normal);
        assert_finds("shipped-binary-carries-no-idiom", &graph, "diogenes-job → diogenes-idiom-windows");
    }

    #[test]
    fn shipped_binary_carries_no_idiom_the_verifier_s_build_dependencies_are_not_a_normal_path() {
        // 0001 D7: `archiver-plans` build-depends on the overrides and the idiom crates, and every binary depends on it.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "archiver-plans", "archiver-idiom", DependencyKind::Build);
        add_edge(&mut graph, "archiver-plans", "diogenes-idiom-gnome", DependencyKind::Build);

        assert_finds_nothing("shipped-binary-carries-no-idiom", &graph);
        assert_finds_nothing("ruled-dependencies", &graph);
    }

    #[test]
    fn xtask_can_always_regenerate_a_path_from_xtask_to_the_plans_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "xtask", "archiver-plans", DependencyKind::Normal);
        assert_finds("xtask-can-always-regenerate", &graph, "xtask → archiver-plans");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-buildkit", "archiver-plans", DependencyKind::Build);
        assert_finds("xtask-can-always-regenerate", &graph, "xtask → diogenes-buildkit → archiver-plans");
    }

    #[test]
    fn ruled_dependencies_an_edge_the_ruling_does_not_list_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-plan", "diogenes-ui-hints", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "diogenes-plan → diogenes-ui-hints");
        assert_finds("ruled-dependencies", &graph, "0001 D7 lets diogenes-plan depend on: diogenes-ui-model");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-kde-toolkit", "diogenes-ui-model", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "diogenes-kde-toolkit → diogenes-ui-model");

        // What `archiver-plans` may build-depend on, it may not depend on normally.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "archiver-plans", "archiver-idiom", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "archiver-plans → archiver-idiom (a normal dependency");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-archive-model", "diogenes-job-proto", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "diogenes-archive-model → diogenes-job-proto");
    }

    #[test]
    fn ruled_dependencies_e2_the_job_model_has_no_workspace_dependency() {
        // 0012 E2: Cargo is what proves the job vocabulary names no archive type.
        for (other, kind) in [("diogenes-archive-model", DependencyKind::Normal), ("diogenes-ui-model", DependencyKind::Dev)] {
            let mut graph = checked_in_workspace();
            add_edge(&mut graph, "diogenes-job-model", other, kind);
            assert_finds("ruled-dependencies", &graph, &format!("diogenes-job-model → {other}"));
            assert_finds("ruled-dependencies", &graph, "0012 E2 lets diogenes-job-model depend on: no crate of this workspace");
        }
    }

    #[test]
    fn ruled_dependencies_the_engine_layer_and_the_store_are_held_to_0012_s_list() {
        for (from, to) in [
            ("diogenes-job-host", "diogenes-archive"), // the traits; only the data crates are open to it (0013)
            ("diogenes-job", "diogenes-archive"),
            ("diogenes-archive-candidates", "diogenes-job-engine"), // the engine reads the list, not the reverse
            ("diogenes-job", "diogenes-backend-rust-zip"), // the worker registers no backend (0012 C3)
            ("diogenes-backend-rust-zip", "diogenes-job-engine"), // a backend's tests must not need the engine (0012 C2)
            ("diogenes-archive", "diogenes-archive-candidates"),
            ("diogenes-store", "diogenes-ui-hints"),
        ] {
            let mut graph = checked_in_workspace();
            add_edge(&mut graph, from, to, DependencyKind::Normal);
            assert_finds("ruled-dependencies", &graph, &format!("{from} → {to}"));
        }
    }

    #[test]
    fn ruled_dependencies_whoever_names_a_data_crate_s_type_may_depend_on_it_in_the_data_crates_order() {
        // 0013, "The engine's crate edges": every engine-layer crate above the data crates, and the worker.
        const DATA_CRATES: [&str; 3] = ["diogenes-job-model", "diogenes-archive-model", "diogenes-job-proto"];
        let engine_layer = checked_in_workspace();
        let above_the_data = engine_layer
            .crates
            .values()
            .filter(|krate| krate.layer() == Some(CrateLayer::Engine) || krate.name == "diogenes-job")
            .filter(|krate| !DATA_CRATES.contains(&krate.name.as_str()));

        for from in above_the_data {
            for to in DATA_CRATES {
                let mut graph = checked_in_workspace();
                add_edge(&mut graph, &from.name, to, DependencyKind::Normal);
                assert_finds_nothing("ruled-dependencies", &graph);
            }
        }

        // The permission does not turn the order round.
        for (from, to) in [
            ("diogenes-job-model", "diogenes-archive-model"),
            ("diogenes-job-model", "diogenes-job-proto"),
            ("diogenes-archive-model", "diogenes-job-proto"),
        ] {
            let mut graph = checked_in_workspace();
            add_edge(&mut graph, from, to, DependencyKind::Normal);
            assert_finds("ruled-dependencies", &graph, &format!("{from} → {to}"));
        }

        // And a breach by a crate it widens says so.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job-host", "diogenes-archive", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "0013 \"The engine's crate edges\" lets diogenes-job-host depend on");
    }

    #[test]
    fn pure_crates_each_way_of_observing_the_machine_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-build-model", "diogenes-buildkit", DependencyKind::Normal);
        assert_finds("pure-crates", &graph, "diogenes-build-model → diogenes-buildkit");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-ui-model").has_build_script = true;
        assert_finds("pure-crates", &graph, "diogenes-ui-model is pure and has a build script");

        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "diogenes-idiom-windows", "windows-sys", DependencyKind::Normal, Some("cfg(windows)"), false);
        assert_finds("pure-crates", &graph, "diogenes-idiom-windows → windows-sys (a normal dependency, only on cfg(windows)");

        // The checked-in attribute spans lines; every lint on it is seen.
        let mut graph = checked_in_workspace();
        let root = &mut the_crate(&mut graph, "archiver-definition").crate_root_source;
        assert!(root.contains("#![deny(\n"), "the purity attribute is written over several lines");
        *root = root.replace("clippy::iter_over_hash_type", "");
        assert_finds("pure-crates", &graph, "archiver-definition is pure and its crate root (apps/archiver/definition/src/lib.rs) does not deny clippy::iter_over_hash_type");

        // Denied and then allowed again is not denied.
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-plan").crate_root_source.push_str("#![allow(\n    clippy::disallowed_types\n)]\n");
        assert_finds("pure-crates", &graph, "diogenes-plan is pure and its crate root (crates/diogenes-plan/src/lib.rs) lowers clippy::disallowed_types again");
    }

    #[test]
    fn ruled_dependencies_a_third_party_crate_the_ruling_does_not_list_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job-proto", "tokio", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "diogenes-job-proto → tokio");
        assert_finds("ruled-dependencies", &graph, "makes diogenes-job-proto serde and std, and nothing else");

        // A build-dependency is not a test.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-archive-model", "cc", DependencyKind::Build);
        assert_finds("ruled-dependencies", &graph, "diogenes-archive-model → cc (a build-dependency");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-ui-hints", "serde", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "0001 D7 makes diogenes-ui-hints std and nothing else");

        // serde is the one third-party crate the data crates' rulings name; a test may use what it likes;
        // and a crate whose ruling says nothing of third-party crates is not held to a list of them.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job-proto", "serde", DependencyKind::Normal);
        add_edge(&mut graph, "diogenes-job-proto", "postcard", DependencyKind::Dev);
        add_edge(&mut graph, "diogenes-plan", "databake", DependencyKind::Normal);
        assert_finds_nothing("ruled-dependencies", &graph);
    }

    #[test]
    fn ruled_dependencies_a_realiser_is_held_to_its_plan_its_store_and_its_toolkit() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-realise-gnome", "diogenes-buildkit", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "diogenes-realise-gnome → diogenes-buildkit");

        // 0004 D2.3: the KDE realiser goes through the toolkit crate, not to the raw binding beneath it.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-realise-kde", "diogenes-kde-qt6c-sys", DependencyKind::Normal);
        assert_finds("ruled-dependencies", &graph, "diogenes-realise-kde → diogenes-kde-qt6c-sys");
        assert_finds("ruled-dependencies", &graph, "0001 D7; 0004 D2.3 lets diogenes-realise-kde depend on");
    }

    #[test]
    fn engine_knows_no_toolkit_and_no_host_each_breach_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-job-engine", "diogenes-job-host", DependencyKind::Normal);
        assert_finds("engine-knows-no-toolkit-and-no-host", &graph, "diogenes-job-engine → diogenes-job-host");

        // Any engine crate: the edge is caught where it is declared, so nothing above it can reach a toolkit.
        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "diogenes-archive", "diogenes-kde-toolkit", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), true);
        assert_finds("engine-knows-no-toolkit-and-no-host", &graph, "diogenes-archive → diogenes-kde-toolkit");

        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "diogenes-job", "diogenes-kde-toolkit", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), true);
        assert_finds("engine-knows-no-toolkit-and-no-host", &graph, "diogenes-job → diogenes-kde-toolkit");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-shellext-windows", "diogenes-winui-sys", DependencyKind::Normal);
        assert_finds("engine-knows-no-toolkit-and-no-host", &graph, "diogenes-shellext-windows → diogenes-winui-sys");
    }

    #[test]
    fn engine_knows_no_toolkit_and_no_host_the_kde_backend_may_link_the_raw_binding_s_core_units() {
        // 0007 A2; 0004 D2.8.
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-backend-kde-kio-archive", "diogenes-kde-qt6c-sys", DependencyKind::Normal);

        assert_finds_nothing("engine-knows-no-toolkit-and-no-host", &graph);
        assert_finds_nothing("platform-consistency", &graph);
    }

    #[test]
    fn store_is_platform_free_each_platform_dependency_is_reported() {
        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "diogenes-store", "libc", DependencyKind::Normal, Some("cfg(unix)"), false);
        assert_finds("store-is-platform-free", &graph, "diogenes-store → libc");

        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-store", "diogenes-idiom-kde", DependencyKind::Normal);
        assert_finds("store-is-platform-free", &graph, "diogenes-idiom-kde is written for kde");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-store").crate_root_source = "//! The store.\n".to_owned();
        assert_finds("store-is-platform-free", &graph, "does not deny clippy::disallowed_methods");
        assert_finds("store-is-platform-free", &graph, "does not deny clippy::disallowed_types");

        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-store").crate_root_source.push_str("#![allow(clippy::disallowed_methods)]\n");
        assert_finds("store-is-platform-free", &graph, "lowers clippy::disallowed_methods again for the whole crate");
    }

    #[test]
    fn platform_consistency_one_platform_s_crate_depending_on_another_s_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "archiver-gnome", "diogenes-realise-kde", DependencyKind::Normal);

        assert_finds("platform-consistency", &graph, "archiver-gnome → diogenes-realise-kde");
        assert_finds("platform-consistency", &graph, "archiver-gnome is written for gnome and diogenes-realise-kde for kde");
    }

    #[test]
    fn platform_consistency_an_ungated_edge_from_an_all_crate_to_a_platform_crate_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "archiver-core", "diogenes-realise-gnome", DependencyKind::Normal);
        assert_finds("platform-consistency", &graph, "archiver-core → diogenes-realise-gnome");

        // Gated to the wrong OS is not gated.
        let mut graph = checked_in_workspace();
        remove_edge(&mut graph, "diogenes-archive-candidates", "diogenes-backend-macos-ditto");
        add_gated_edge(&mut graph, "diogenes-archive-candidates", "diogenes-backend-macos-ditto", DependencyKind::Normal, Some("cfg(target_os = \"windows\")"), false);
        assert_finds("platform-consistency", &graph, "diogenes-archive-candidates → diogenes-backend-macos-ditto");
    }

    #[test]
    fn platform_consistency_a_cfg_cannot_tell_kde_from_gnome() {
        // Gated to Linux, GTK's realiser would still be in the KDE build.
        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "archiver-core", "diogenes-realise-gnome", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), false);
        assert_finds("platform-consistency", &graph, "archiver-core → diogenes-realise-gnome");
        assert_finds("platform-consistency", &graph, "KDE and GNOME share an OS");

        // A feature nobody ruled is no better.
        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "diogenes-job-host", "diogenes-backend-kde-kio-archive", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), true);
        assert_finds("platform-consistency", &graph, "diogenes-job-host → diogenes-backend-kde-kio-archive");

        // The KDE backend is ruled to be behind a feature (0009 D4.3; 0012 C3).
        let mut graph = checked_in_workspace();
        remove_edge(&mut graph, "diogenes-archive-candidates", "diogenes-backend-kde-kio-archive");
        add_gated_edge(&mut graph, "diogenes-archive-candidates", "diogenes-backend-kde-kio-archive", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), false);
        assert_finds("platform-consistency", &graph, "puts this edge behind a Cargo feature, and it is not `optional`");
    }

    #[test]
    fn platform_consistency_the_edges_the_rulings_require_are_permitted() {
        let graph = checked_in_workspace();
        let declared = |from: &str, to: &str| graph.internal_edges().any(|(a, _, b)| a.name == from && b.name == to);

        // 0001 D7: ui-pure crates for one platform, used on every host.
        assert!(declared("xtask", "diogenes-idiom-macos") && declared("archiver-idiom", "diogenes-idiom-kde"));
        // 0009 D4.3 as 0012 C3 places it: the platform backends, by OS and by the one feature.
        assert!(declared("diogenes-archive-candidates", "diogenes-backend-macos-ditto"));
        assert!(declared("diogenes-archive-candidates", "diogenes-backend-gnome-autoar"));
        assert!(declared("diogenes-archive-candidates", "diogenes-backend-kde-kio-archive"));

        assert_finds_nothing("platform-consistency", &graph);
    }

    #[test]
    fn empty_on_the_wrong_os_a_toolkit_crate_without_its_cfg_is_reported() {
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-realise-macos").crate_root_source = "//! The macOS realiser.\n".to_owned();
        assert_finds("empty-on-the-wrong-os", &graph, "diogenes-realise-macos (crates/diogenes-realise-macos/src/lib.rs) has no `#![cfg(target_os = \"macos\")]`");

        // The right attribute for another platform's OS is the wrong attribute.
        let mut graph = checked_in_workspace();
        the_crate(&mut graph, "diogenes-kde-toolkit").crate_root_source = "//! KDE.\n#![cfg(target_os = \"windows\")]\n".to_owned();
        assert_finds("empty-on-the-wrong-os", &graph, "diogenes-kde-toolkit");
    }

    #[test]
    fn empty_on_the_wrong_os_a_toolkit_dependency_declared_for_every_os_is_reported() {
        let mut graph = checked_in_workspace();
        add_edge(&mut graph, "diogenes-realise-gnome", "gtk4", DependencyKind::Normal);
        assert_finds("empty-on-the-wrong-os", &graph, "diogenes-realise-gnome → gtk4");
        assert_finds("empty-on-the-wrong-os", &graph, "it is not under `cfg(target_os = \"linux\")`");

        let mut graph = checked_in_workspace();
        add_gated_edge(&mut graph, "diogenes-realise-gnome", "gtk4", DependencyKind::Normal, Some("cfg(target_os = \"linux\")"), false);
        assert_finds_nothing("empty-on-the-wrong-os", &graph);
    }

    #[test]
    fn default_members_a_crate_missing_from_or_wrongly_in_the_bare_suite_is_reported() {
        let mut graph = checked_in_workspace();
        graph.default_members.remove("diogenes-store");
        assert_finds("default-members", &graph, "diogenes-store (crates/diogenes-store/) is a crate of the store layer and is not a default member");

        let mut graph = checked_in_workspace();
        graph.default_members.insert("archiver-gnome".to_owned());
        assert_finds("default-members", &graph, "archiver-gnome is a default member and is a product-binary crate");

        let mut graph = checked_in_workspace();
        graph.default_members.insert("diogenes-backend-kde-kio-archive".to_owned());
        assert_finds("default-members", &graph, "an engine crate that links QtCore and KIO core");
    }

    #[test]
    fn default_members_of_the_app_layer_archiver_core_alone_is_in_the_bare_suite() {
        // 0013: by name, so that a bare `cargo test` runs the app's scale session.
        let mut graph = checked_in_workspace();
        assert!(graph.default_members.remove("archiver-core"), "the checked-in list has it");
        assert_finds("default-members", &graph, "archiver-core (apps/archiver/core/) is a crate of the app layer and is not a default member");
        assert_finds("default-members", &graph, "0013 puts it there by name");

        // The name is admitted, not the layer.
        let mut graph = checked_in_workspace();
        graph.default_members.insert("archiver-plans".to_owned());
        assert_finds("default-members", &graph, "archiver-plans is a default member and is an app crate that no ruling admits by name");
    }
}
