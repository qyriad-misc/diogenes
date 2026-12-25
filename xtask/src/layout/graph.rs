//! The workspace as `layout` sees it: each crate's declared role and its
//! declared dependency edges, read from `cargo metadata` (0009 D4.4).
//!
//! `--no-deps` is deliberate. The rules are about what the workspace's own
//! manifests declare, which that output holds in full, and it needs neither
//! the network nor a lock file, so the check runs on any host at any time.
//! What a built artefact actually links is a different question with a
//! different check (0009 D7.4).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::failure::CommandFailure;

/// `[package.metadata.diogenes] layer`: what kind of code a crate is
/// (0009 D4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CrateLayer {
    UiPure,
    UiToolkit,
    Store,
    Engine,
    App,
    ProductBinary,
    Build,
}

impl CrateLayer {
    pub const EVERY: [CrateLayer; 7] = [
        CrateLayer::UiPure,
        CrateLayer::UiToolkit,
        CrateLayer::Store,
        CrateLayer::Engine,
        CrateLayer::App,
        CrateLayer::ProductBinary,
        CrateLayer::Build,
    ];

    /// The spelling in a manifest.
    pub fn as_written(self) -> &'static str {
        match self {
            CrateLayer::UiPure => "ui-pure",
            CrateLayer::UiToolkit => "ui-toolkit",
            CrateLayer::Store => "store",
            CrateLayer::Engine => "engine",
            CrateLayer::App => "app",
            CrateLayer::ProductBinary => "product-binary",
            CrateLayer::Build => "build",
        }
    }

    fn from_written(written: &str) -> Option<CrateLayer> {
        Self::EVERY.into_iter().find(|layer| layer.as_written() == written)
    }
}

impl fmt::Display for CrateLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_written())
    }
}

/// `[package.metadata.diogenes] platform`: which platform a crate's code is
/// written for (0009 D4.4).
///
/// Not `diogenes-ui-model`'s `Platform`: that one is a value a definition is
/// resolved for and has no `All`. This one classifies crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CratePlatform {
    All,
    Macos,
    Windows,
    Kde,
    Gnome,
}

impl CratePlatform {
    pub const EVERY: [CratePlatform; 5] = [
        CratePlatform::All,
        CratePlatform::Macos,
        CratePlatform::Windows,
        CratePlatform::Kde,
        CratePlatform::Gnome,
    ];

    /// The spelling in a manifest.
    pub fn as_written(self) -> &'static str {
        match self {
            CratePlatform::All => "all",
            CratePlatform::Macos => "macos",
            CratePlatform::Windows => "windows",
            CratePlatform::Kde => "kde",
            CratePlatform::Gnome => "gnome",
        }
    }

    fn from_written(written: &str) -> Option<CratePlatform> {
        Self::EVERY.into_iter().find(|platform| platform.as_written() == written)
    }

    /// The `target_os` a crate for this platform is compiled for, or `None`
    /// for `All`. KDE and GNOME share one, which is why a `cfg` cannot tell
    /// them apart and the worker's KDE backend is a Cargo feature (0009 D4.3).
    pub fn target_os(self) -> Option<&'static str> {
        match self {
            CratePlatform::All => None,
            CratePlatform::Macos => Some("macos"),
            CratePlatform::Windows => Some("windows"),
            CratePlatform::Kde | CratePlatform::Gnome => Some("linux"),
        }
    }
}

impl fmt::Display for CratePlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_written())
    }
}

/// What a crate declares itself to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CrateRole {
    pub layer: CrateLayer,
    pub platform: CratePlatform,
}

/// Which table of a manifest an edge was declared in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DependencyKind {
    Normal,
    Build,
    Dev,
}

impl DependencyKind {
    /// As it reads in a sentence: "a normal dependency".
    pub fn as_phrase(self) -> &'static str {
        match self {
            DependencyKind::Normal => "a normal dependency",
            DependencyKind::Build => "a build-dependency",
            DependencyKind::Dev => "a dev-dependency",
        }
    }
}

/// One dependency a manifest declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdge {
    /// The package depended on, in this workspace or not.
    pub to: String,
    pub kind: DependencyKind,
    /// The predicate of the `[target.'…'.dependencies]` table the edge is
    /// in, as written (`cfg(target_os = "macos")`), if it is in one.
    pub only_on: Option<String>,
    /// Whether a Cargo feature must turn the edge on.
    pub optional: bool,
}

/// One `.rs` file of a crate, for the rules that are stated in source
/// (a crate-level attribute, a re-export).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Relative to the workspace root, with `/` separators.
    pub path: String,
    pub text: String,
}

/// One member of the workspace.
#[derive(Debug, Clone)]
pub struct WorkspaceCrate {
    pub name: String,
    /// Its directory relative to the workspace root, with `/` separators.
    pub directory: String,
    /// `Err` holds what is wrong with its `[package.metadata.diogenes]`.
    pub role: Result<CrateRole, String>,
    pub has_build_script: bool,
    /// Whether its manifest says `[lints] workspace = true`.
    pub inherits_workspace_lints: bool,
    /// Its crate root (`src/lib.rs`, or `src/main.rs` for a binary), relative
    /// to the workspace root.
    pub crate_root: String,
    /// The text of that file: some rules are stated there, as crate-level
    /// attributes.
    pub crate_root_source: String,
    /// Every `.rs` file under its `src/`, the crate root among them, in path
    /// order.
    pub sources: Vec<SourceFile>,
    /// The text of the `clippy.toml` in its directory, if it has one: the
    /// deny-list clippy reads for this crate in place of the root's.
    pub clippy_config: Option<String>,
    pub dependencies: Vec<DependencyEdge>,
}

impl WorkspaceCrate {
    pub fn manifest_path(&self) -> String {
        format!("{}/Cargo.toml", self.directory)
    }

    /// The crate's source file at `path_in_crate` (`src/job.rs`), if there is one.
    pub fn source(&self, path_in_crate: &str) -> Option<&SourceFile> {
        let path = format!("{}/{path_in_crate}", self.directory);
        self.sources.iter().find(|file| file.path == path)
    }

    pub fn layer(&self) -> Option<CrateLayer> {
        self.role.as_ref().ok().map(|role| role.layer)
    }

    pub fn platform(&self) -> Option<CratePlatform> {
        self.role.as_ref().ok().map(|role| role.platform)
    }
}

/// A chain of crates, each depending on the next: how one crate reaches
/// another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyPath(pub Vec<String>);

impl fmt::Display for DependencyPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(" → "))
    }
}

/// The workspace: its members, their declared edges, and which of them a
/// bare `cargo test` covers.
#[derive(Debug, Clone)]
pub struct WorkspaceGraph {
    pub root: PathBuf,
    pub crates: BTreeMap<String, WorkspaceCrate>,
    /// Names of the workspace's `default-members`.
    pub default_members: BTreeSet<String>,
}

impl WorkspaceGraph {
    /// Every declared edge whose both ends are members of the workspace.
    pub fn internal_edges(&self) -> impl Iterator<Item = (&WorkspaceCrate, &DependencyEdge, &WorkspaceCrate)> {
        self.crates.values().flat_map(move |from| {
            from.dependencies
                .iter()
                .filter_map(move |edge| self.crates.get(&edge.to).map(|to| (from, edge, to)))
        })
    }

    /// The shortest chain of edges of the given kinds from `from` to each
    /// workspace crate it reaches, itself excluded.
    pub fn reachable_from(&self, from: &str, along: &[DependencyKind]) -> BTreeMap<String, DependencyPath> {
        let mut reached: BTreeMap<String, DependencyPath> = BTreeMap::new();
        let mut frontier = VecDeque::from([DependencyPath(vec![from.to_owned()])]);

        while let Some(path) = frontier.pop_front() {
            let here = path.0.last().expect("a path is never empty");
            let Some(current) = self.crates.get(here) else { continue };

            for edge in &current.dependencies {
                let is_new = edge.to != from && !reached.contains_key(&edge.to);
                if along.contains(&edge.kind) && self.crates.contains_key(&edge.to) && is_new {
                    let mut longer = path.0.clone();
                    longer.push(edge.to.clone());
                    reached.insert(edge.to.clone(), DependencyPath(longer.clone()));
                    frontier.push_back(DependencyPath(longer));
                }
            }
        }

        reached
    }

    /// Reads the workspace that this `xtask` was built from.
    pub fn load() -> Result<WorkspaceGraph, CommandFailure> {
        // `xtask/` sits directly under the workspace root (0009 D4).
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest directory has a parent: the workspace root")
            .to_path_buf();
        Self::load_from(&root)
    }

    pub fn load_from(root: &Path) -> Result<WorkspaceGraph, CommandFailure> {
        // Cargo sets `CARGO` for what it runs, so that the same cargo answers.
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let manifest = root.join("Cargo.toml");

        let could_not_run = |problem: String| CommandFailure::CouldNotRun {
            doing: "reading the workspace with `cargo metadata --no-deps`".to_owned(),
            problem,
            remedy: format!(
                "run `cargo metadata --no-deps --format-version 1 --manifest-path {}` and fix what it reports",
                manifest.display()
            ),
        };

        let output = Command::new(&cargo)
            .args(["metadata", "--no-deps", "--format-version", "1", "--manifest-path"])
            .arg(&manifest)
            .output()
            .map_err(|error| could_not_run(format!("{} would not start: {error}", Path::new(&cargo).display())))?;

        if !output.status.success() {
            return Err(could_not_run(format!(
                "cargo ended with {}:\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim_end()
            )));
        }

        let metadata: CargoMetadata = serde_json::from_slice(&output.stdout)
            .map_err(|error| could_not_run(format!("its output was not the JSON this reads: {error}")))?;

        Self::from_cargo_metadata(root, metadata).map_err(could_not_run)
    }

    fn from_cargo_metadata(root: &Path, metadata: CargoMetadata) -> Result<WorkspaceGraph, String> {
        let name_of: BTreeMap<&str, &str> =
            metadata.packages.iter().map(|package| (package.id.as_str(), package.name.as_str())).collect();

        let default_members = metadata
            .workspace_default_members
            .iter()
            .map(|id| {
                name_of
                    .get(id.as_str())
                    .map(|name| (*name).to_owned())
                    .ok_or_else(|| format!("default member {id} is not among the packages cargo listed"))
            })
            .collect::<Result<BTreeSet<String>, String>>()?;

        let mut crates = BTreeMap::new();
        for package in &metadata.packages {
            let manifest_path = Path::new(&package.manifest_path);
            let directory_path = manifest_path.parent().ok_or_else(|| format!("{} has no directory", package.manifest_path))?;
            let directory = relative_to_root(root, directory_path)?;

            // The crate root: the library if there is one, else the first binary.
            let is_library = |target: &&CargoTarget| target.kind.iter().any(|kind| kind.ends_with("lib") || kind == "proc-macro");
            let is_binary = |target: &&CargoTarget| target.kind.iter().any(|kind| kind == "bin");
            let crate_root = package
                .targets
                .iter()
                .find(is_library)
                .or_else(|| package.targets.iter().find(is_binary))
                .ok_or_else(|| format!("{} has neither a library nor a binary target", package.name))?;
            let crate_root_source = std::fs::read_to_string(&crate_root.src_path)
                .map_err(|error| format!("could not read {}: {error}", crate_root.src_path))?;

            let manifest_text = std::fs::read_to_string(manifest_path)
                .map_err(|error| format!("could not read {}: {error}", package.manifest_path))?;
            let manifest: toml::Table = manifest_text
                .parse()
                .map_err(|error| format!("{} is not TOML this reads: {error}", package.manifest_path))?;
            let inherits_workspace_lints = manifest
                .get("lints")
                .and_then(|lints| lints.get("workspace"))
                .and_then(toml::Value::as_bool)
                .unwrap_or(false);

            let dependencies = package
                .dependencies
                .iter()
                .map(|dependency| {
                    let kind = match dependency.kind.as_deref() {
                        None | Some("normal") => DependencyKind::Normal,
                        Some("build") => DependencyKind::Build,
                        Some("dev") => DependencyKind::Dev,
                        Some(other) => return Err(format!("{}: unknown dependency kind `{other}`", package.name)),
                    };
                    Ok(DependencyEdge {
                        to: dependency.name.clone(),
                        kind,
                        only_on: dependency.target.clone(),
                        optional: dependency.optional,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;

            crates.insert(
                package.name.clone(),
                WorkspaceCrate {
                    name: package.name.clone(),
                    directory,
                    role: read_role(package.metadata.as_ref()),
                    has_build_script: package.targets.iter().any(|target| target.kind.iter().any(|kind| kind == "custom-build")),
                    inherits_workspace_lints,
                    crate_root: relative_to_root(root, Path::new(&crate_root.src_path))?,
                    crate_root_source,
                    sources: rust_sources_under(root, &directory_path.join("src"))?,
                    clippy_config: match std::fs::read_to_string(directory_path.join("clippy.toml")) {
                        Ok(text) => Some(text),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                        Err(error) => return Err(format!("could not read {}/clippy.toml: {error}", directory_path.display())),
                    },
                    dependencies,
                },
            );
        }

        Ok(WorkspaceGraph { root: root.to_path_buf(), crates, default_members })
    }
}

/// A path under the workspace root, as it is written in a message: relative,
/// with `/` separators on every host.
fn relative_to_root(root: &Path, path: &Path) -> Result<String, String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| format!("{} is not under the workspace root {}", path.display(), root.display()))?;
    Ok(relative.components().map(|component| component.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

/// Every `.rs` file under `directory`, in path order. A directory that does
/// not exist holds none.
fn rust_sources_under(root: &Path, directory: &Path) -> Result<Vec<SourceFile>, String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("could not list {}: {error}", directory.display())),
    };

    let mut sources = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| format!("could not list {}: {error}", directory.display()))?.path();
        if path.is_dir() {
            sources.extend(rust_sources_under(root, &path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            // Lossily: a generated or vendored file need not be UTF-8 for the rules to read it.
            let bytes = std::fs::read(&path).map_err(|error| format!("could not read {}: {error}", path.display()))?;
            sources.push(SourceFile { path: relative_to_root(root, &path)?, text: String::from_utf8_lossy(&bytes).into_owned() });
        }
    }
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(sources)
}

/// Reads `[package.metadata.diogenes]`. The error is the whole of what is
/// wrong, worded for the violation that will quote it.
fn read_role(metadata: Option<&serde_json::Value>) -> Result<CrateRole, String> {
    let table = metadata
        .and_then(|metadata| metadata.get("diogenes"))
        .and_then(serde_json::Value::as_object)
        .ok_or("it has no `[package.metadata.diogenes]` table")?;

    let layers = CrateLayer::EVERY.map(CrateLayer::as_written).join("\" | \"");
    let platforms = CratePlatform::EVERY.map(CratePlatform::as_written).join("\" | \"");

    if let Some(unknown) = table.keys().find(|key| !matches!(key.as_str(), "layer" | "platform")) {
        return Err(format!("its `[package.metadata.diogenes]` has the key `{unknown}`; the table holds `layer` and `platform` only"));
    }

    let layer = match table.get("layer").map(|layer| layer.as_str()) {
        None => return Err(format!("its `[package.metadata.diogenes]` has no `layer` (one of \"{layers}\")")),
        Some(written) => written
            .and_then(CrateLayer::from_written)
            .ok_or_else(|| format!("its `layer` is {}, which is not one of \"{layers}\"", table["layer"]))?,
    };
    let platform = match table.get("platform").map(|platform| platform.as_str()) {
        None => return Err(format!("its `[package.metadata.diogenes]` has no `platform` (one of \"{platforms}\")")),
        Some(written) => written
            .and_then(CratePlatform::from_written)
            .ok_or_else(|| format!("its `platform` is {}, which is not one of \"{platforms}\"", table["platform"]))?,
    };

    Ok(CrateRole { layer, platform })
}

/// The part of `cargo metadata --format-version 1` this reads. Field names
/// are Cargo's.
#[derive(Debug, Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
    workspace_default_members: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct CargoPackage {
    name: String,
    id: String,
    manifest_path: String,
    metadata: Option<serde_json::Value>,
    dependencies: Vec<CargoDependency>,
    targets: Vec<CargoTarget>,
}

#[derive(Debug, Deserialize)]
struct CargoDependency {
    name: String,
    kind: Option<String>,
    target: Option<String>,
    optional: bool,
}

#[derive(Debug, Deserialize)]
struct CargoTarget {
    kind: Vec<String>,
    src_path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role_of(metadata: serde_json::Value) -> Result<CrateRole, String> {
        read_role(Some(&metadata))
    }

    #[test]
    fn a_role_is_read_as_written() {
        let role = role_of(serde_json::json!({ "diogenes": { "layer": "ui-toolkit", "platform": "kde" } }));
        assert_eq!(role, Ok(CrateRole { layer: CrateLayer::UiToolkit, platform: CratePlatform::Kde }));
    }

    #[test]
    fn what_is_wrong_with_a_role_is_said_in_full() {
        let missing = read_role(None).unwrap_err();
        assert!(missing.contains("no `[package.metadata.diogenes]` table"), "{missing}");

        let bad_layer = role_of(serde_json::json!({ "diogenes": { "layer": "gui", "platform": "kde" } })).unwrap_err();
        assert!(bad_layer.contains("\"gui\"") && bad_layer.contains("\"ui-toolkit\""), "{bad_layer}");

        let no_platform = role_of(serde_json::json!({ "diogenes": { "layer": "engine" } })).unwrap_err();
        assert!(no_platform.contains("no `platform`") && no_platform.contains("\"gnome\""), "{no_platform}");

        let extra = role_of(serde_json::json!({ "diogenes": { "layer": "engine", "platform": "all", "tier": 1 } })).unwrap_err();
        assert!(extra.contains("`tier`"), "{extra}");
    }
}
