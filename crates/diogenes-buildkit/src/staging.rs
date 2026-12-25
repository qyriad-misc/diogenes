//! Laying a product out as it is installed (0009 D7.1).

use std::fs;
use std::path::{Path, PathBuf};

use crate::BuildFileError;

/// The staged tree of one target. It is made from nothing each time, so that what a row
/// of the product table no longer installs is not there either.
#[derive(Debug)]
pub struct StagedTree {
    root: PathBuf,
}

impl StagedTree {
    /// Empties `root`, a directory only `xtask stage` writes.
    pub fn begin(root: &Path) -> Result<Self, BuildFileError> {
        match fs::remove_dir_all(root) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(BuildFileError::new("empty", root, error)),
        }
        fs::create_dir_all(root).map_err(|error| BuildFileError::new("create", root, error))?;
        Ok(Self { root: root.to_owned() })
    }

    /// Copies a file to `installed_as`, relative to the tree; its permissions go with it.
    pub fn install(&self, source: &Path, installed_as: &Path) -> Result<PathBuf, BuildFileError> {
        let to = self.root.join(installed_as);
        if let Some(directory) = to.parent() {
            fs::create_dir_all(directory).map_err(|error| BuildFileError::new("create", directory, error))?;
        }
        fs::copy(source, &to).map_err(|error| BuildFileError::new("install from", source, format!("{error} (to {})", to.display())))?;
        Ok(to)
    }
}
