//! Reading the checked-in target descriptions, and what satisfied their inputs.

use std::path::Path;

use diogenes_build_model::{BuildInputPin, BuildInputProvenance, BuildPinnedInput, BuildTargetDescription, BuildTargetFile, BuildTargetName};
use serde::Deserialize;

use crate::BuildFileError;

/// The names in `targets/`, sorted: every `.toml` but `evidence.toml`.
pub fn described_targets(repository: &Path) -> Result<Vec<BuildTargetName>, BuildFileError> {
    let directory = repository.join("targets");
    let failed = |problem: std::io::Error| BuildFileError::new("list", &directory, problem);
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&directory).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if path.extension().is_some_and(|extension| extension == "toml")
            && let Some(stem) = path.file_stem().and_then(|stem| stem.to_str())
            && stem != "evidence"
        {
            names.push(BuildTargetName(stem.to_owned()));
        }
    }
    names.sort();
    Ok(names)
}

/// One target, by its name.
pub fn read_target(repository: &Path, name: &BuildTargetName) -> Result<BuildTargetDescription, BuildFileError> {
    let path = repository.join("targets").join(format!("{name}.toml"));
    let text = std::fs::read_to_string(&path).map_err(|error| BuildFileError::new("read", &path, error))?;
    let file: BuildTargetFile = toml::from_str(&text).map_err(|error| BuildFileError::new("understand", &path, error))?;
    Ok(file.named(name.clone()))
}

/// How a pinned input was satisfied in a build inside the Nix dev shell.
///
/// It says what `flake.lock` pins, and takes the shell's word that it is that shell: one
/// entered with `nix-shell` against another `<nixpkgs>` sets the same variable and would
/// not be told apart.
pub fn provenance_in_devshell(repository: &Path, input: &BuildPinnedInput) -> Result<BuildInputProvenance, BuildFileError> {
    let BuildInputPin::NixClosure { flake_lock_node } = &input.pin else {
        return Ok(BuildInputProvenance::AsPinned { pin: input.pin.clone() });
    };

    #[derive(Debug, Deserialize)]
    struct FlakeLock {
        nodes: std::collections::BTreeMap<String, FlakeLockNode>,
    }
    #[derive(Debug, Deserialize)]
    struct FlakeLockNode {
        locked: Option<FlakeLocked>,
    }
    #[derive(Debug, Deserialize)]
    struct FlakeLocked {
        #[serde(rename = "narHash")]
        nar_hash: String,
        rev: String,
    }

    let path = repository.join("flake.lock");
    let text = std::fs::read_to_string(&path).map_err(|error| BuildFileError::new("read", &path, error))?;
    let mut lock: FlakeLock = serde_json::from_str(&text).map_err(|error| BuildFileError::new("understand", &path, error))?;
    match lock.nodes.remove(flake_lock_node).and_then(|node| node.locked) {
        Some(locked) => Ok(BuildInputProvenance::FromNix { flake_lock_nar_hash: locked.nar_hash, version: locked.rev }),
        None => Err(BuildFileError::new("find what a target is pinned to in", &path, format!("it locks no node called `{flake_lock_node}`"))),
    }
}
